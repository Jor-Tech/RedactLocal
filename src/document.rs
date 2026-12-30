pub mod docx;
mod labels;
mod origin;
mod related;
use crate::i18n::tr;
use crate::{
    ai::{Engine, Model},
    detect::{self, Hit, Settings, Tags, value_key},
};
use anyhow::{Context, Result, ensure};
use eframe::egui::{ColorImage, Pos2, Rect, pos2};
use mupdf::{
    Colorspace, Device, IRect, ImageFormat, InsertFontOptions, Matrix, Pixmap, TextPageFlags,
    pdf::{PdfDocument, PdfPage, PdfRedactOptions, PdfWriteOptions},
};
pub use origin::{Method, Origin, Reader};
use std::{
    collections::{BTreeMap, HashSet},
    io::Write,
    ops::Range,
    path::{Path, PathBuf},
    process::Stdio,
    sync::Arc,
};
#[derive(Clone)]
pub enum Source {
    Pdf(Arc<Vec<u8>>),
    Text(String),
    // A Word PDF is for review only. Never serialize it as a user export.
    Word(Arc<Vec<u8>>),
    WordText(String),
}
impl Source {
    pub fn page_bytes(&self) -> Option<&Arc<Vec<u8>>> {
        match self {
            Self::Pdf(data) | Self::Word(data) => Some(data),
            Self::Text(_) | Self::WordText(_) => None,
        }
    }

    pub fn export_extension(&self) -> Option<&'static str> {
        match self {
            Self::Pdf(_) | Self::Word(_) => Some("pdf"),
            Self::Text(_) => Some("txt"),
            // A text-only fallback or edited draft has no layout to preserve.
            Self::WordText(_) => None,
        }
    }

    pub fn is_paged(&self) -> bool {
        self.page_bytes().is_some()
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub origin: Origin,
    pub check: Option<handwriting::checks::Flag>,
    pub page: usize,
    pub hit: Hit,
    // Keep the entire detected span available when reopening the editor.
    pub original: Range<usize>,
    pub value: String,
    pub label: String,
    pub boxes: Vec<Rect>,
    pub on: bool,
    // Keep an exact rectangle until the user explicitly applies a text edit.
    pub drawn: bool,
    // Cropped OCR and disjoint lines have their own offset space.
    pub fragment: Option<Arc<Page>>,
}
impl Mark {
    pub fn text_page<'a>(&'a self, review: &'a Review) -> &'a Page {
        self.fragment.as_deref().unwrap_or(&review.pages[self.page])
    }
}

#[derive(Default, Clone, Debug, PartialEq)]
pub struct Page {
    tesseract_start: Option<usize>,
    ink_readers: Vec<(Range<usize>, Reader)>,
    pub text: String,
    glyphs: Vec<(usize, usize, usize, Rect)>,
    pub ocr: bool,
    pub handwriting: bool,
    handwriting_start: Option<usize>,
    pub raw_reading: Option<String>,
    fields: Vec<handwriting::checks::Field>,
    pub warning: Option<Warning>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Warning {
    Empty,
    TextOnly,
    Skipped,
    Missing,
    Handwriting,
}
impl Warning {
    pub fn message(&self) -> &'static str {
        match self {
            Self::Empty => tr(
                "Automatische OCR vond geen tekst. Controleer de pagina handmatig.",
                "Automatic OCR found no text. Check the page manually.",
            ),
            Self::TextOnly => tr(
                "OCR vond geen tekst. Tekstlaag gebruikt.",
                "OCR found no text. Using the text layer.",
            ),
            Self::Skipped => tr(
                "OCR overgeslagen. Controleer Tesseract en de taalbestanden voor Nederlands en Engels.",
                "OCR skipped. Check Tesseract and the Dutch and English language files.",
            ),
            Self::Handwriting => tr(
                "Handschrift niet volledig gelezen. Controleer de pagina en de OCR-modellen.",
                "Could not read all handwriting. Check the page and the OCR models.",
            ),
            Self::Missing => tr(
                "Niet alle waarden konden worden geplaatst. Controleer de pagina.",
                "Some matches could not be located. Check the page.",
            ),
        }
    }
}
pub struct Review {
    pub source: Source,
    pub pages: Arc<Vec<Page>>,
    pub marks: Vec<Mark>,
}
fn rect(r: mupdf::Rect) -> Rect {
    Rect::from_min_max(pos2(r.x0, r.y0), pos2(r.x1, r.y1))
}
fn bounds(r: Rect) -> mupdf::Rect {
    mupdf::Rect::new(r.left(), r.top(), r.right(), r.bottom())
}
impl Page {
    fn add_checked_fields(&self, hits: &mut Vec<Hit>, cfg: &Settings) {
        for field in &self.fields {
            if cfg.off.contains(field.kind) {
                continue;
            }
            // Keep the existing PII category and word boundaries of recognized names.
            if field.kind == "HANDMATIG"
                && hits
                    .iter()
                    .any(|h| h.start < field.span.end && h.end > field.span.start)
            {
                continue;
            }
            hits.push(Hit {
                start: field.span.start,
                end: field.span.end,
                kind: field.kind,
                score: 80,
            });
        }
        *hits = detect::resolve(&self.text, cfg, std::mem::take(hits));
    }

    pub fn boxes(&self, a: usize, b: usize) -> Vec<Rect> {
        let mut out: Vec<Rect> = vec![];
        let mut prev = None;
        let i = self.glyphs.partition_point(|g| g.1 <= a);
        for &(start, _, line, r) in &self.glyphs[i..] {
            if start >= b {
                break;
            }
            if prev == Some(line) {
                let last = out.last_mut().unwrap();
                *last = last.union(r)
            } else {
                out.push(r)
            }
            prev = Some(line);
        }
        out
    }
    // Anchor a text drag to the nearest actual glyph. For scans, the
    // stored glyph is a complete OCR word. Whitespace has no rectangle.
    pub fn drag_range(&self, from: Pos2, to: Pos2) -> Option<Range<usize>> {
        let nearest = |point| {
            self.glyphs
                .iter()
                .enumerate()
                .map(|(i, g)| (i, g.3.distance_sq_to_pos(point)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
        };
        let (a, distance) = nearest(from)?;
        if distance > 6.0 * 6.0 {
            return None;
        }
        let (b, _) = nearest(to)?;
        Some(self.glyphs[a.min(b)].0..self.glyphs[a.max(b)].1)
    }

    fn inside(&self, area: Rect) -> Option<(Range<usize>, Option<Arc<Page>>)> {
        let mut runs: Vec<Range<usize>> = vec![];
        for (i, g) in self.glyphs.iter().enumerate() {
            if area.contains(g.3.center()) {
                if let Some(run) = runs.last_mut().filter(|run| run.end == i) {
                    run.end += 1;
                } else {
                    runs.push(i..i + 1);
                }
            }
        }
        let first = runs.first()?;
        if runs.len() == 1 {
            return Some((
                self.glyphs[first.start].0..self.glyphs[first.end - 1].1,
                None,
            ));
        }
        // A rectangle across columns can skip intervening text in PDF
        // reading order. Never turn that gap into a redaction.
        let mut local = Page {
            ocr: self.ocr,
            ..Default::default()
        };
        for run in runs {
            if !local.text.is_empty() {
                local.text.push('\n');
            }
            let base = local.text.len();
            let start = self.glyphs[run.start].0;
            let end = self.glyphs[run.end - 1].1;
            local.text.push_str(&self.text[start..end]);
            let first_line = self.glyphs[run.start].2;
            let row = local.glyphs.last().map_or(0, |g| g.2 + 1);
            for &(a, b, line, rect) in &self.glyphs[run] {
                local.glyphs.push((
                    base + (a - start),
                    base + (b - start),
                    row + (line - first_line),
                    rect,
                ));
            }
        }
        Some((0..local.text.len(), Some(Arc::new(local))))
    }
    #[cfg(test)]
    fn extract(page: &PdfPage) -> Result<Self> {
        Self::extract_layer(page, false)
    }
    fn extract_layer(page: &PdfPage, word: bool) -> Result<Self> {
        let mut p = Page::default();
        let mut row = 0;
        let t = page.to_text_page(TextPageFlags::empty())?;
        for block in t.blocks() {
            if block.r#type() != mupdf::text_page::TextBlockType::Text {
                continue;
            }
            for line in block.lines() {
                row += 1;
                if !p.text.is_empty() {
                    p.text.push('\n')
                }
                for c in line.chars() {
                    let Some(ch) = c.char() else { continue };
                    let r = rect(c.quad().into());
                    // Word can retain discretionary breaks inside email addresses.
                    // Drop these before assigning byte offsets and glyph positions.
                    if word
                        && (matches!(ch, '\u{200b}' | '\u{feff}' | '\u{ad}' | '\u{2060}')
                            || (!ch.is_whitespace() && (!r.is_positive() || !r.is_finite())))
                    {
                        continue;
                    }
                    let a = p.text.len();
                    p.text.push(ch);
                    if !ch.is_whitespace() && r.is_positive() {
                        p.glyphs.push((a, p.text.len(), row, r))
                    }
                }
            }
        }
        Ok(p)
    }
    // On mixed pages keep searchable text. Only add OCR words outside that layer.
    fn supplement(&mut self, ocr: Page) {
        self.tesseract_start = Some(self.text.len());
        self.ocr = true;
        let original = self.glyphs.len();
        let base = self.glyphs.last().map_or(0, |g| g.2 + 1);
        let mut previous = None;
        for (a, b, line, area) in ocr.glyphs {
            if self.glyphs[..original]
                .iter()
                .any(|g| area.contains(g.3.center()))
            {
                previous = None;
                continue;
            }
            self.text
                .push(if previous == Some(line) { ' ' } else { '\n' });
            let offset = self.text.len();
            self.text.push_str(&ocr.text[a..b]);
            self.glyphs
                .push((offset, self.text.len(), base + line, area));
            previous = Some(line);
        }
    }
    fn ocr(page: &PdfPage) -> Result<Self> {
        let scale = scale_for(page, 300. / 72.)?;
        let pix = page.to_pixmap(
            &Matrix::new_scale(scale, scale),
            &Colorspace::device_rgb(),
            false,
            true,
        )?;
        Self::read_words(&pix, scale, false)
    }

    // Only the requested crop is sent to local Tesseract. A small white
    // border improves recognition without including neighbouring text.
    pub fn ocr_region(
        bytes: &[u8],
        index: usize,
        area: Rect,
        progress: crate::Progress<'_>,
    ) -> Result<Self> {
        let doc = PdfDocument::from_bytes(bytes)?;
        let page = doc.load_pdf_page(index as i32)?;
        let area = rect(page.bounds()?).intersect(area);
        ensure!(area.is_positive(), tr("Leeg vlak", "Empty area"));
        let scale = (300.0_f32 / 72.).min(3200. / area.width().max(area.height()));
        let crop = IRect::new(
            (area.left() * scale).floor() as i32,
            (area.top() * scale).floor() as i32,
            (area.right() * scale).ceil() as i32,
            (area.bottom() * scale).ceil() as i32,
        );
        let mut pix = Pixmap::new(
            &Colorspace::device_rgb(),
            crop.x0 - 12,
            crop.y0 - 12,
            crop.x1 - crop.x0 + 24,
            crop.y1 - crop.y0 + 24,
            false,
        )?;
        pix.clear_with(255)?;
        {
            let device = Device::from_pixmap_with_clip(&pix, crop)?;
            page.run(&device, &Matrix::new_scale(scale, scale))?;
        }
        progress(1, 3)?;
        let mut local = Self::read_words(&pix, scale, true)?;
        for g in &mut local.glyphs {
            g.3 = g.3.intersect(area);
        }
        local.glyphs.retain(|g| g.3.is_positive());
        ensure!(
            !local.glyphs.is_empty(),
            tr(
                "Geen tekst herkend in de selectie.",
                "No text recognized in this selection."
            )
        );
        Ok(local)
    }

    fn read_words(pix: &Pixmap, scale: f32, crop: bool) -> Result<Self> {
        let mut png = vec![];
        pix.write_to(&mut png, ImageFormat::PNG)?;
        let mut child = crate::platform::tesseract()
            .args([
                "stdin",
                "stdout",
                "-l",
                "nld+eng",
                "--dpi",
                "300",
                "--psm",
                if crop { "6" } else { "3" },
                "tsv",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .context(tr(
                "Installeer Tesseract met Nederlands en Engels",
                "Install Tesseract with Dutch and English language data",
            ))?;
        let write = child.stdin.take().unwrap().write_all(&png);
        let output = child.wait_with_output()?;
        write?;
        ensure!(
            output.status.success(),
            tr(
                "OCR niet beschikbaar. Controleer de taalbestanden.",
                "OCR unavailable. Check the language files."
            )
        );
        let mut p = Page {
            tesseract_start: Some(0),
            ocr: true,
            ..Default::default()
        };
        let mut row = 0;
        let mut prev = None;
        for line in std::str::from_utf8(&output.stdout)?.lines().skip(1) {
            let cols: Vec<_> = line.splitn(12, '\t').collect();
            if cols.len() != 12 || cols[0] != "5" || cols[11].trim().is_empty() {
                continue;
            }
            let id = (cols[2], cols[3], cols[4]);
            if prev != Some(id) {
                row += 1;
                if prev.is_some() {
                    p.text.push('\n')
                }
                prev = Some(id)
            } else {
                p.text.push(' ')
            }
            let px = |i: usize| -> Result<f32> { Ok(cols[i].parse::<f32>()? / scale) };
            let (x, y) = (
                px(6)? + pix.x() as f32 / scale,
                px(7)? + pix.y() as f32 / scale,
            );
            let a = p.text.len();
            p.text.push_str(cols[11].trim());
            let r = Rect::from_min_max(pos2(x, y), pos2(x + px(8)?, y + px(9)?)).expand(1.0);
            p.glyphs.push((a, p.text.len(), row, r));
        }
        if p.glyphs.is_empty() {
            p.warning = Some(Warning::Empty)
        }
        Ok(p)
    }
}
/// A draft changes only the preview until confirmed. Selection units are
/// characters for plain text and glyphs (whole words for OCR) for PDFs.
pub struct TextSelection {
    pub index: usize,
    pub pending: Option<Mark>,
    pub transcription: Option<String>,
    pub kind: &'static str,
    pub all: bool,
    pub whole_words: bool,
    pub printed: bool,
    pub similar: bool,
    pub preview: Option<Occurrence>,
    cached: Option<OccurrenceSearch>,
    // UTF-8 boundaries, including the end, only needed during a plain-text edit.
    text_offsets: Option<Vec<usize>>,
    scope: Range<usize>,
    original: Range<usize>,
    initial: Range<usize>,
    selected: Range<usize>,
}

impl TextSelection {
    pub fn new(review: &Review, index: usize) -> Option<Self> {
        Self::draft(review, index, None)
    }

    pub fn add(review: &Review, mark: Mark) -> Option<Self> {
        Self::draft(review, review.marks.len(), Some(mark))
    }

    fn draft(review: &Review, index: usize, pending: Option<Mark>) -> Option<Self> {
        let m = pending.as_ref().unwrap_or_else(|| &review.marks[index]);
        let page = m.text_page(review);
        let glyphs = &page.glyphs;
        let text_offsets = (!review.source.is_paged()).then(|| {
            page.text
                .char_indices()
                .map(|(i, _)| i)
                .chain([page.text.len()])
                .collect::<Vec<_>>()
        });
        let units = |a, b| match &text_offsets {
            Some(offsets) => {
                offsets.partition_point(|&i| i < a)..offsets.partition_point(|&i| i < b)
            }
            None => glyphs.partition_point(|g| g.1 <= a)..glyphs.partition_point(|g| g.0 < b),
        };
        let original = units(m.original.start, m.original.end);
        let selected = units(m.hit.start, m.hit.end);
        if !m.on || m.original.is_empty() || selected.is_empty() {
            return None;
        }
        // Use the contiguous free text on this page. Neighbouring active
        // text marks own their glyphs, even when OCR shares a word boundary.
        let mut scope = 0..text_offsets.as_ref().map_or(glyphs.len(), |o| o.len() - 1);
        for (i, other) in review.marks.iter().enumerate() {
            if i == index
                || !other.on
                || other.page != m.page
                || other.hit.start == other.hit.end
                || m.fragment.is_some()
                || other.fragment.is_some()
            {
                continue;
            }
            let occupied = units(other.hit.start, other.hit.end);
            if pending.is_some() && occupied.start < selected.end && occupied.end > selected.start {
                return None;
            }
            if occupied.is_empty() {
                continue;
            }
            if occupied.start < selected.start {
                scope.start = scope.start.max(occupied.end.min(selected.start));
            }
            if occupied.end > selected.end {
                scope.end = scope.end.min(occupied.start.max(selected.end));
            }
        }
        Some(Self {
            index,
            kind: m.hit.kind,
            transcription: if m.origin.ink() && m.boxes.len() == 1 {
                Some(m.value.clone())
            } else {
                None
            },
            all: false,
            whole_words: false,
            printed: true,
            similar: false,
            preview: None,
            cached: None,
            text_offsets,
            pending,
            scope,
            original,
            initial: selected.clone(),
            selected,
        })
    }

    pub fn modified(&self, r: &Review) -> bool {
        let mark = self.mark(r);
        self.pending.is_some()
            || self.selected != self.initial
            || mark.hit.kind != self.kind
            || self.all
            || self
                .transcription
                .as_ref()
                .is_some_and(|text| text != &mark.value)
    }

    fn bytes(&self, page: &Page, units: &Range<usize>) -> Range<usize> {
        match &self.text_offsets {
            Some(offsets) => offsets[units.start]..offsets[units.end],
            None => page.glyphs[units.start].0..page.glyphs[units.end - 1].1,
        }
    }

    pub fn range(&self, page: &Page) -> Range<usize> {
        self.bytes(page, &self.selected)
    }

    pub fn parts<'a>(&self, page: &'a Page) -> [&'a str; 3] {
        let all = self.bytes(page, &self.scope);
        let chosen = self.range(page);
        [
            &page.text[all.start..chosen.start],
            &page.text[chosen.clone()],
            &page.text[chosen.end..all.end],
        ]
    }

    pub fn word_level(&self, page: &Page) -> bool {
        page.ocr
            && page.glyphs[self.scope.clone()]
                .iter()
                .any(|g| page.text[g.0..g.1].chars().nth(1).is_some())
    }

    // The main text view uses document-relative character indices. Keep the
    // selection inside the same free span as the sidebar editor.
    pub fn select_in_text(&mut self, chars: Range<usize>) {
        let start = chars.start.max(self.scope.start);
        let end = chars.end.min(self.scope.end);
        if self.text_offsets.is_some() && start < end {
            self.selected = start..end;
        }
    }

    // The sidebar uses character offsets relative to the editable span.
    pub fn select(&mut self, page: &Page, chars: Range<usize>) {
        if self.text_offsets.is_some() {
            self.select_in_text(self.scope.start + chars.start..self.scope.start + chars.end);
            return;
        }
        let all = self.bytes(page, &self.scope);
        let offset = |n| {
            page.text[all.clone()]
                .char_indices()
                .nth(n)
                .map_or(all.end, |(i, _)| all.start + i)
        };
        let (a, b) = (offset(chars.start), offset(chars.end));
        if a >= b {
            return;
        }
        let glyphs = &page.glyphs[self.scope.clone()];
        let first = glyphs.partition_point(|g| g.1 <= a);
        let end = glyphs.partition_point(|g| g.0 < b);
        if first < end {
            self.selected = self.scope.start + first..self.scope.start + end;
        }
    }

    pub fn can_reset(&self) -> bool {
        !self.original.is_empty()
            && self.scope.start <= self.original.start
            && self.original.end <= self.scope.end
    }

    pub fn reset(&mut self) {
        // A later edit to another mark may now occupy some of the original.
        if self.can_reset() {
            self.selected = self.original.clone();
        }
    }

    pub fn can_step(&self, start: bool, right: bool) -> bool {
        match (start, right) {
            (true, false) => self.selected.start > self.scope.start,
            (false, true) => self.selected.end < self.scope.end,
            _ => self.selected.len() > 1,
        }
    }

    pub fn step(&mut self, start: bool, right: bool) {
        if self.can_step(start, right) {
            let edge = if start {
                &mut self.selected.start
            } else {
                &mut self.selected.end
            };
            if right {
                *edge += 1;
            } else {
                *edge -= 1;
            }
        }
    }

    pub fn boxes(&self, page: &Page) -> Vec<Rect> {
        let bytes = self.range(page);
        page.boxes(bytes.start, bytes.end)
    }

    fn mark<'a>(&'a self, review: &'a Review) -> &'a Mark {
        self.pending
            .as_ref()
            .unwrap_or_else(|| &review.marks[self.index])
    }

    pub fn apply(mut self, review: &mut Review) -> Result<usize> {
        // Finish the only fallible work before changing any mark.
        self.occurrence_count(review)?;
        let m = self.mark(review);
        let page = m.text_page(review);
        let mut range = self.range(page);
        let value = self
            .transcription
            .as_deref()
            .map(str::trim)
            .unwrap_or(&page.text[range.clone()])
            .to_owned();
        ensure!(
            !value.trim().is_empty(),
            tr("Selecteer tekst.", "Select text.")
        );
        let kind = self.kind;
        let key = value_key(&value);
        let label =
            if let Some(other) = review.marks.iter().find(|other| {
                !other.drawn && other.hit.kind == kind && value_key(&other.value) == key
            }) {
                other.label.clone()
            } else if m.drawn
                || m.hit.kind != kind
                || review
                    .marks
                    .iter()
                    .enumerate()
                    .any(|(i, other)| i != self.index && other.label == m.label)
            {
                review.new_label(kind, 1)
            } else {
                m.label.clone()
            };
        let boxes = if self.transcription.is_some() {
            m.boxes.clone()
        } else {
            self.boxes(page)
        };
        if let Some(mark) = self.pending.take() {
            // A user can select the same text again after unchecking it.
            if let Some(i) = review.marks.iter().position(|old| {
                !old.on
                    && !old.drawn
                    && old.page == mark.page
                    && old.boxes == boxes
                    && same_source(&old.fragment, &mark.fragment)
                    && old.hit.start == range.start
                    && old.hit.end == range.end
            }) {
                self.index = i;
            } else {
                review.marks.push(mark);
            }
        }
        let m = &mut review.marks[self.index];
        if self.transcription.is_some() {
            range = 0..value.len();
            m.original = range.clone();
            m.fragment = Some(Arc::new(Page::corrected(
                value.clone(),
                boxes[0],
                m.origin.reader,
            )));
        }
        m.check = None;
        m.on = true;
        m.drawn = false;
        m.value = value;
        m.hit.start = range.start;
        m.hit.end = range.end;
        m.hit.kind = kind;
        m.label = label.clone();
        m.boxes = boxes;
        if self.all
            && let Some(OccurrenceSearch {
                mut matches,
                suggestions,
                ..
            }) = self.cached
        {
            matches.extend(
                suggestions
                    .into_iter()
                    .filter(|s| s.selected)
                    .map(|s| s.hit),
            );
            review.mark_occurrences(matches, kind, &label);
        }
        Ok(self.index)
    }
}

fn same_source(a: &Option<Arc<Page>>, b: &Option<Arc<Page>>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        _ => false,
    }
}

struct OccurrenceSearch {
    query: Option<String>,
    printed: bool,
    similar: bool,
    suggestions: Vec<related::Suggestion>,
    selection: Range<usize>,
    whole_words: bool,
    matches: Vec<Occurrence>,
}

pub fn search_pattern(term: &str, whole_words: bool) -> Result<regex::Regex> {
    let mut pattern = term
        .split_whitespace()
        .map(regex::escape)
        .collect::<Vec<_>>()
        .join(r"\s+");
    ensure!(!pattern.is_empty(), tr("Selecteer tekst.", "Select text."));
    if whole_words {
        // Require non-word neighbours even for selections starting or
        // ending with punctuation (e.g. +31). Keep delimiters unconsumed.
        pattern = format!(r"\b{{start-half}}{pattern}\b{{end-half}}");
    }
    regex::RegexBuilder::new(&pattern)
        .case_insensitive(true)
        .build()
        .context(tr("Selecteer een kortere tekst.", "Select a shorter text."))
}

#[derive(Clone)]
pub struct Occurrence {
    pub page: usize,
    pub boxes: Vec<Rect>,
    pub range: Range<usize>,
    fragment: Option<Arc<Page>>,
}

impl Review {
    fn occurrences(
        &self,
        re: &regex::Regex,
        skip: Option<(&Mark, Range<usize>)>,
    ) -> Vec<Occurrence> {
        self.collect_occurrences(|text| re.find_iter(text).map(|m| m.range()).collect(), skip)
    }

    fn collect_occurrences(
        &self,
        find: impl Fn(&str) -> Vec<Range<usize>>,
        skip: Option<(&Mark, Range<usize>)>,
    ) -> Vec<Occurrence> {
        // A region and the page text can share the same redaction area
        // with different offsets. Multiple hits in one OCR word also map
        // to a single area. Count each physical selection only once.
        let mut areas = HashSet::new();
        let mut unique = |index: usize, boxes: &[Rect]| {
            let key: Vec<_> = boxes
                .iter()
                .map(|b| [b.left(), b.top(), b.right(), b.bottom()].map(f32::to_bits))
                .collect();
            !key.is_empty() && areas.insert((index, key))
        };
        if let Some((m, span)) = &skip {
            unique(m.page, &m.text_page(self).boxes(span.start, span.end));
        }
        // A corrected full field supersedes the earlier reading at that location.
        let mut corrected = vec![Vec::new(); self.pages.len()];
        for mark in &self.marks {
            if mark.fragment.as_ref().is_some_and(|p| p.handwriting) {
                corrected[mark.page].extend(mark.boxes.iter().copied());
            }
        }
        let mut matches = Vec::new();
        let mut search = |index: usize, p: &Page, fragment: &Option<Arc<Page>>| {
            for range in find(&p.text) {
                if let Some((source, span)) = &skip
                    && source.page == index
                    && same_source(&source.fragment, fragment)
                    && range.start < span.end
                    && range.end > span.start
                {
                    continue;
                }
                let boxes = p.boxes(range.start, range.end);
                if fragment.is_none()
                    && boxes.len() == 1
                    && corrected[index].contains(&boxes[0])
                    && p.reader(range.start).ink()
                {
                    continue;
                }
                if self.source.is_paged() && !unique(index, &boxes) {
                    continue;
                }
                matches.push(Occurrence {
                    page: index,
                    boxes,
                    range,
                    fragment: fragment.clone(),
                });
            }
        };
        for (index, p) in self.pages.iter().enumerate() {
            search(index, p, &None);
        }
        // A cropped OCR result is kept outside the original page text.
        let mut seen = HashSet::new();
        for m in self.marks.iter().chain(skip.iter().map(|(m, _)| *m)) {
            if let Some(fragment) = &m.fragment
                && seen.insert(Arc::as_ptr(fragment))
            {
                search(m.page, fragment, &m.fragment);
            }
        }
        matches
    }

    pub fn find_all(&self, re: &regex::Regex) -> Vec<Occurrence> {
        let mut hits = self.occurrences(re, None);
        // Insert regional OCR hits into the same page order as the text layer.
        if self.source.is_paged() {
            hits.sort_by(|a, b| {
                let (ra, rb) = (a.boxes[0], b.boxes[0]);
                a.page
                    .cmp(&b.page)
                    .then_with(|| ra.top().total_cmp(&rb.top()))
                    .then_with(|| ra.left().total_cmp(&rb.left()))
            });
        }
        hits
    }

    pub fn add_matches(&mut self, matches: Vec<Occurrence>, kind: &'static str) {
        let Some(first) = matches.first() else { return };
        let page = first.fragment.as_deref().unwrap_or(&self.pages[first.page]);
        let key = value_key(&page.text[first.range.clone()]);
        let label = self
            .marks
            .iter()
            .find(|m| !m.drawn && m.hit.kind == kind && value_key(&m.value) == key)
            .map(|m| m.label.clone())
            .unwrap_or_else(|| self.new_label(kind, 1));
        self.mark_occurrences(matches, kind, &label);
    }

    // Use the same overlap rules for a single orange hit and the entire result set.
    fn match_status(
        &self,
        hit: &Occurrence,
        indices: impl Iterator<Item = usize>,
    ) -> (Option<usize>, bool) {
        let source = hit.fragment.as_deref().unwrap_or(&self.pages[hit.page]);
        let range = &hit.range;
        let boxes = &hit.boxes;
        let mut exact = None;
        let mut covered = false;
        for index in indices {
            let m = &self.marks[index];
            if m.page != hit.page {
                continue;
            }
            let same = same_source(&hit.fragment, &m.fragment);
            let exact_range = same && range.start == m.hit.start && range.end == m.hit.end;
            let mirrored = !same
                && m.boxes == hit.boxes
                && value_key(&m.value) == value_key(&source.text[range.clone()]);
            if !m.drawn && (exact_range || mirrored) {
                if exact.is_none() || m.on {
                    exact = Some(index);
                }
            } else if m.on && !covered {
                // Text documents have no rectangles. Compare their byte
                // ranges instead, so one mark never covers the whole file.
                covered = match &self.source {
                    Source::Text(_) | Source::WordText(_) => {
                        m.hit.start <= range.start && range.end <= m.hit.end
                    }
                    Source::Pdf(_) | Source::Word(_) => boxes
                        .iter()
                        .all(|b| m.boxes.iter().any(|a| a.contains_rect(*b))),
                };
            }
        }
        (exact, covered)
    }

    pub fn can_add_hit(&self, hit: &Occurrence, kind: &str) -> bool {
        let (exact, covered) = self.match_status(hit, 0..self.marks.len());
        if let Some(i) = exact {
            let m = &self.marks[i];
            !m.on
                || m.hit.kind != kind
                || hit
                    .boxes
                    .iter()
                    .any(|area| !m.boxes.iter().any(|b| b.contains_rect(*area)))
        } else {
            !covered
        }
    }

    fn marks_by_page(&self) -> Vec<Vec<usize>> {
        let mut by_page = vec![Vec::new(); self.pages.len()];
        for (i, m) in self.marks.iter().enumerate() {
            by_page[m.page].push(i);
        }
        by_page
    }

    pub fn next_unmarked_hit(&self, hits: &[Occurrence], current: usize) -> Option<usize> {
        if !self.source.is_paged() {
            // Search hits are disjoint and in byte order. Sweep active marks
            // once, including adjacent or overlapping marks covering one hit.
            let mut active: Vec<_> = self.marks.iter().filter(|m| m.on).collect();
            active.sort_unstable_by_key(|m| m.hit.start);
            let mut marks = active.into_iter().peekable();
            let mut end = 0;
            let mut wrap = None;
            for (i, hit) in hits.iter().enumerate() {
                end = end.max(hit.range.start);
                while let Some(m) = marks.next_if(|m| m.hit.start <= end) {
                    end = end.max(m.hit.end);
                }
                if end < hit.range.end {
                    if i > current {
                        return Some(i);
                    }
                    if i < current {
                        wrap.get_or_insert(i);
                    }
                }
            }
            return wrap;
        }
        let by_page = self.marks_by_page();
        // Check physical coverage regardless of category. An exact match can
        // still be recategorized manually, even when it is already covered.
        (current + 1..hits.len()).chain(0..current).find(|&i| {
            let hit = &hits[i];
            hit.boxes.iter().any(|area| {
                !by_page[hit.page].iter().any(|&index| {
                    let mark = &self.marks[index];
                    mark.on && mark.boxes.iter().any(|b| b.contains_rect(*area))
                })
            })
        })
    }

    fn mark_occurrences(&mut self, matches: Vec<Occurrence>, kind: &'static str, label: &str) {
        // Index only existing marks. The regex already produces disjoint
        // matches within each text source.
        let by_page = self.marks_by_page();
        for hit in matches {
            let (exact, covered) = self.match_status(&hit, by_page[hit.page].iter().copied());
            let Occurrence {
                page,
                range,
                boxes,
                fragment,
            } = hit;
            let source = fragment.as_deref().unwrap_or(&self.pages[page]);
            if let Some(i) = exact {
                let m = &mut self.marks[i];
                m.on = true;
                m.hit.kind = kind;
                m.label = label.into();
                // A previously moved highlight may no longer cover the text.
                for area in boxes {
                    if !m.boxes.iter().any(|b| b.contains_rect(area)) {
                        m.boxes.push(area);
                    }
                }
            } else if !covered {
                for &index in &by_page[page] {
                    let m = &mut self.marks[index];
                    if !m.drawn
                        && m.on
                        && same_source(&fragment, &m.fragment)
                        && range.start <= m.hit.start
                        && range.end >= m.hit.end
                        && m.boxes
                            .iter()
                            .all(|b| boxes.iter().any(|a| a.contains_rect(*b)))
                    {
                        m.on = false;
                    }
                }
                let value = source.text[range.clone()].to_owned();
                self.marks.push(Mark {
                    origin: Origin {
                        method: Method::Search,
                        reader: source.reader(range.start),
                    },
                    check: None,
                    page,
                    original: range.clone(),
                    value,
                    boxes,
                    fragment,
                    drawn: false,
                    on: true,
                    hit: Hit {
                        start: range.start,
                        end: range.end,
                        kind,
                        score: 101,
                    },
                    label: label.into(),
                });
            }
        }
    }
}

fn scale_for(page: &PdfPage, wanted: f32) -> Result<f32> {
    let b = page.bounds()?;
    let side = b.width().max(b.height());
    ensure!(
        side.is_finite() && side > 0. && b.width() > 0. && b.height() > 0.,
        tr("Ongeldige pagina", "Invalid page")
    );
    Ok(wanted.min(5000. / side))
}
fn redact_page(
    doc: &mut PdfDocument,
    i: usize,
    areas: &[(Rect, String)],
    tags: bool,
    word: bool,
) -> Result<PdfPage> {
    let mut page = doc.load_pdf_page(i as i32)?;
    if areas.is_empty() {
        return Ok(page);
    }
    for (r, _) in areas {
        page.add_redact_annotation(bounds(*r))?;
    }
    let opts = PdfRedactOptions {
        black_boxes: !tags,
        ..PdfRedactOptions::pymupdf_default()
    };
    ensure!(
        page.apply_redactions_with_options(opts)?,
        "{} {}",
        tr("Lakken mislukt op pagina", "Redaction failed on page"),
        i + 1
    );
    if tags {
        if word {
            // Cover remaining vector strokes behind the label too. Paint all
            // backgrounds before drawing any labels, including overlapping ones.
            let inv = page
                .ctm()?
                .invert()
                .context("Invalid Word page transform")?;
            let mut commands = String::from("q 1 g\n");
            for (r, _) in areas {
                let (x, y) = inv.transform_xy(r.left(), r.top());
                let (right, bottom) = inv.transform_xy(r.right(), r.bottom());
                commands.push_str(&format!(
                    "{x:.4} {y:.4} {:.4} {:.4} re f\n",
                    right - x,
                    bottom - y
                ));
            }
            commands.push_str("Q\n");
            page.insert_contents(doc, commands.as_bytes(), true)?;
        }
        labels::draw(doc, &mut page, areas)?;
    }
    Ok(page)
}
pub fn render_labels(
    bytes: &[u8],
    word: bool,
    i: usize,
    areas: &[(Rect, String)],
) -> Result<(ColorImage, Rect)> {
    let mut doc = PdfDocument::from_bytes(bytes)?;
    let page = redact_page(&mut doc, i, areas, true, word)?;
    render_page(&page)
}

pub fn render(bytes: &[u8], i: usize) -> Result<(ColorImage, Rect)> {
    let doc = PdfDocument::from_bytes(bytes)?;
    let page = doc.load_pdf_page(i as i32)?;
    render_page(&page)
}
fn render_page(page: &PdfPage) -> Result<(ColorImage, Rect)> {
    let size = rect(page.bounds()?);
    let z = scale_for(page, 2000. / size.width().max(size.height()))?;
    let p = page.to_pixmap(
        &Matrix::new_scale(z, z),
        &Colorspace::device_rgb(),
        false,
        true,
    )?;
    Ok((
        ColorImage::from_rgb([p.width() as usize, p.height() as usize], p.samples()),
        size,
    ))
}
impl Review {
    pub fn analyze(
        source: Source,
        cfg: &Settings,
        force_ocr: bool,
        progress: impl Fn(usize, usize) -> Result<()>,
    ) -> Result<Self> {
        let pdf = source
            .page_bytes()
            .map(|bytes| PdfDocument::from_bytes(bytes))
            .transpose()?;
        let n = if let Some(d) = &pdf {
            ensure!(
                !d.needs_password()?,
                tr("Ontgrendel de PDF eerst.", "Unlock the PDF first.")
            );
            d.page_count()? as usize
        } else {
            1
        };
        ensure!(n > 0, tr("Leeg document", "Empty document"));
        // Reserve work units for model preparation and final placement so even
        // a single page reports useful milestones before and after OCR.
        let total_work = 10 + 100 * n;
        progress(0, total_work)?;
        // Keep the verified tokenizer and ONNX session warm across scans.
        let mut cache = if cfg.ai || cfg.wiki {
            Some(crate::ai::cached_models()?)
        } else {
            None
        };
        let mut models = Vec::new();
        if let Some(slots) = cache.as_mut() {
            for (slot, (enabled, engine)) in slots
                .iter_mut()
                .zip([(cfg.ai, Engine::Piiranha), (cfg.wiki, Engine::WikiNeural)])
            {
                if enabled {
                    if slot.is_none() {
                        *slot = Some(Model::load(engine)?);
                    }
                    models.push(slot.as_mut().unwrap());
                    progress(4 * models.len(), total_work)?;
                }
            }
        }
        let scanner = cfg
            .handwriting
            .automatic()
            .then(|| handwriting::lines::Scanner::new(cfg.handwriting));
        let mut pages = vec![];
        let mut predictions = vec![];
        let mut people = std::collections::BTreeSet::new();
        for i in 0..n {
            let page_progress = |step: usize| progress(8 + i * 100 + step, total_work);
            page_progress(0)?;
            let p = match &source {
                Source::Text(s) | Source::WordText(s) => Page {
                    text: s.clone(),
                    ..Default::default()
                },
                Source::Pdf(_) | Source::Word(_) => {
                    let page = pdf.as_ref().unwrap().load_pdf_page(i as i32)?;
                    let mut p = Page::extract_layer(&page, matches!(source, Source::Word(_)))?;
                    let native = p.glyphs.len();
                    page_progress(4)?;
                    if p.text.trim().is_empty() || force_ocr {
                        match Page::ocr(&page) {
                            Ok(ocr) if !ocr.text.trim().is_empty() || p.text.trim().is_empty() => {
                                if p.text.trim().is_empty() {
                                    p = ocr
                                } else {
                                    p.supplement(ocr);
                                }
                            }
                            Ok(_) => p.warning = Some(Warning::TextOnly),
                            Err(_) => p.warning = Some(Warning::Skipped),
                        }
                    }
                    if let Some(scan) = &scanner {
                        page_progress(15)?;
                        scan.scan(&page, &mut p, native, |line, total| {
                            page_progress(30 + 54 * line / total)
                        })?;
                    }
                    p
                }
            };
            // Keep the original text's context and offsets intact. A model must
            // never bridge the last printed word and an unrelated ink field.
            let reading_done = if scanner.is_some() && pdf.is_some() {
                84
            } else if pdf.is_some() {
                55
            } else {
                5
            };
            page_progress(reading_done)?;
            let boundary = p.handwriting_start.unwrap_or(p.text.len());
            let mut hits = vec![];
            let mut completed = 0;
            let steps = (models.len() + 1)
                * if boundary > 0 && boundary < p.text.len() {
                    2
                } else {
                    1
                };
            let mut detected = || {
                completed += 1;
                page_progress(reading_done + (100 - reading_done) * completed / steps)
            };
            for range in [0..boundary, boundary..p.text.len()] {
                let offset = range.start;
                let text = &p.text[range];
                if text.trim().is_empty() {
                    continue;
                }
                let mut ai = Vec::new();
                for model in &mut models {
                    ai.extend(model.predict(text)?);
                    detected()?;
                }
                for mut hit in detect::scan(text, cfg, ai)? {
                    hit.start += offset;
                    hit.end += offset;
                    hits.push(hit);
                }
                detected()?;
            }
            for h in &hits {
                if h.kind == "PERSON"
                    && h.value(&p.text).len() >= 3
                    && h.value(&p.text).len() <= 100
                {
                    people.insert(h.value(&p.text).to_owned());
                }
            }
            predictions.push(hits);
            pages.push(p);
        }
        let mut marks = vec![];
        let mut tags = Tags::default();
        let repeats = if people.is_empty() {
            None
        } else {
            Some(regex::Regex::new(&format!(
                r"(?i)\b(?:{})\b",
                people
                    .iter()
                    .map(|x| regex::escape(x))
                    .collect::<Vec<_>>()
                    .join("|")
            ))?)
        };
        for (i, (page, mut hits)) in pages.iter_mut().zip(predictions).enumerate() {
            if let Some(re) = &repeats {
                for m in re.find_iter(&page.text) {
                    hits.push(Hit {
                        start: m.start(),
                        end: m.end(),
                        kind: "PERSON",
                        score: 85,
                    })
                }
                hits = detect::resolve(&page.text, cfg, hits);
            }
            if !page.fields.is_empty() {
                page.add_checked_fields(&mut hits, cfg);
            }
            let first = marks.len();
            for h in hits {
                let check = page
                    .fields
                    .iter()
                    .filter(|f| f.span.start < h.end && f.span.end > h.start)
                    .find_map(|f| {
                        let mut flag = f.flag.clone()?;
                        if f.span != (h.start..h.end) {
                            flag.alternative = None;
                        }
                        Some(flag)
                    });
                let value = h.value(&page.text).to_owned();
                let boxes = page.boxes(h.start, h.end);
                if page.handwriting_start.is_some_and(|start| h.start >= start)
                    && boxes.len() == 1
                    && let Some(previous) = marks[first..].iter_mut().find(|m: &&mut Mark| {
                        value_key(&m.value) == value_key(&value)
                            && m.boxes.len() == 1
                            && boxes[0].contains(m.boxes[0].center())
                    })
                {
                    if check.is_some() {
                        previous.check = check;
                        previous.origin.reader = page.reader(h.start);
                        previous.boxes[0] = previous.boxes[0].union(boxes[0]);
                    }
                    continue;
                }
                if pdf.is_some() && boxes.is_empty() {
                    page.warning = Some(Warning::Missing)
                }
                marks.push(Mark {
                    origin: Origin {
                        method: Method::Automatic,
                        reader: page.reader(h.start),
                    },
                    check,
                    page: i,
                    label: tags.assign(h.kind, &value),
                    drawn: false,
                    fragment: None,
                    original: h.start..h.end,
                    hit: h,
                    value,
                    boxes,
                    on: true,
                });
            }
        }
        progress(total_work, total_work)?;
        Ok(Self {
            source,
            pages: Arc::new(pages),
            marks,
        })
    }
}
impl Review {
    // Deleting an earlier row must not cause two different redactions to
    // receive the same label when the user adds a new one.
    fn new_label(&self, kind: &str, first: usize) -> String {
        let width = if kind == "VLAK" { 1 } else { 2 };
        let used: HashSet<_> = self.marks.iter().map(|m| m.label.as_str()).collect();
        (first..)
            .map(|n| format!("<{kind}_{n:0width$}>"))
            .find(|label| !used.contains(label.as_str()))
            .unwrap()
    }

    pub fn manual_text(
        &self,
        page: usize,
        span: Range<usize>,
        fragment: Option<Arc<Page>>,
    ) -> Mark {
        let source = fragment.as_deref().unwrap_or(&self.pages[page]);
        let hit = Hit {
            start: span.start,
            end: span.end,
            kind: "HANDMATIG",
            score: 101,
        };
        let value = hit.value(&source.text).to_owned();
        let label = self
            .marks
            .iter()
            .find(|m| {
                m.hit.kind == "HANDMATIG" && !m.drawn && !m.original.is_empty() && m.value == value
            })
            .map(|m| m.label.clone())
            .unwrap_or_else(|| self.new_label("HANDMATIG", self.marks.len() + 1));
        Mark {
            origin: Origin {
                method: Method::Selection,
                reader: source.reader(span.start),
            },
            check: source
                .fields
                .iter()
                .find_map(|f| f.flag.clone())
                .filter(|_| source.handwriting),
            page,
            boxes: source.boxes(span.start, span.end),
            original: span,
            hit,
            value,
            label,
            fragment,
            on: true,
            drawn: false,
        }
    }

    fn drawing(&self, page: usize, area: Rect, index: usize) -> Mark {
        let (span, fragment) = self.pages[page].inside(area).unwrap_or((0..0, None));
        let mut mark = self.manual_text(page, span, fragment);
        mark.origin.method = Method::Box;
        mark.drawn = true;
        mark.boxes = vec![area];
        // Drawn regions are independent, even when they contain identical text.
        mark.label = self
            .marks
            .get(index)
            .map(|m| m.label.clone())
            .unwrap_or_else(|| self.new_label("VLAK", index + 1));
        mark
    }

    pub fn draw(&mut self, page: usize, area: Rect) -> usize {
        let index = self.marks.len();
        self.marks.push(self.drawing(page, area, index));
        index
    }

    pub fn relink(&mut self, index: usize) {
        let m = &self.marks[index];
        if m.drawn {
            self.marks[index] = self.drawing(m.page, m.boxes[0], index);
        } else if m.fragment.as_ref().is_some_and(|p| p.handwriting) {
            self.marks[index].fragment = Some(Arc::new(Page::corrected(
                m.value.clone(),
                m.boxes[0],
                m.origin.reader,
            )));
        }
    }

    pub fn link_crop(&mut self, index: usize, text: Page) {
        let mark = &mut self.marks[index];
        // Reading a box must never shrink its redaction or move it.
        mark.origin = Origin {
            method: Method::BoxOcr,
            reader: Reader::Tesseract,
        };
        mark.original = 0..text.text.len();
        mark.hit.start = 0;
        mark.hit.end = text.text.len();
        mark.value = text.text.clone();
        mark.fragment = Some(Arc::new(text));
    }

    pub fn clipboard_text(&self, tags: bool) -> Result<String> {
        match self.source {
            Source::Word(_) => self.word_text(tags),
            Source::Text(_) | Source::WordText(_) => Ok(self.masked(tags)),
            Source::Pdf(_) => anyhow::bail!("Clipboard text unavailable for PDF input"),
        }
    }

    pub fn masked(&self, tags: bool) -> String {
        let s = &self.pages[0].text;
        let mut out = String::new();
        let mut pos = 0;
        let mut active: Vec<_> = self.marks.iter().filter(|m| m.on).collect();
        active.sort_by_key(|m| m.hit.start);
        for m in active {
            if m.hit.start >= pos {
                out.push_str(&s[pos..m.hit.start]);
                out.push_str(if tags { &m.label } else { "████" })
            }
            pos = pos.max(m.hit.end)
        }
        out.push_str(&s[pos..]);
        out
    }
    pub fn counts(&self) -> BTreeMap<&'static str, usize> {
        let mut map = BTreeMap::new();
        for m in self.marks.iter().filter(|m| m.on) {
            *map.entry(m.hit.kind).or_default() += 1
        }
        map
    }
    pub fn areas(&self, i: usize) -> Result<Vec<(Rect, String)>> {
        let mut areas = Vec::new();
        for m in self.marks.iter().filter(|m| m.on && m.page == i) {
            ensure!(
                !m.boxes.is_empty(),
                "{} {}",
                tr(
                    "Controleer ontbrekende markering op pagina",
                    "Check missing highlight on page"
                ),
                i + 1
            );
            for &r in &m.boxes {
                ensure!(
                    r.is_finite() && r.is_positive(),
                    tr("Ongeldige markering", "Invalid redaction")
                );
                areas.push((r, m.label.clone()));
            }
        }
        Ok(areas)
    }
    pub fn export(
        &self,
        path: &Path,
        tags: bool,
        progress: impl Fn(usize, usize) -> Result<()>,
    ) -> Result<PathBuf> {
        let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))?;
        match &self.source {
            Source::Word(bytes) => {
                ensure!(
                    path.extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf")),
                    tr(
                        "Exporteer Word-documenten als PDF.",
                        "Export Word documents as PDF."
                    )
                );
                self.write_word_pdf(bytes, &mut tmp, tags, &progress)?;
            }
            Source::WordText(_) => anyhow::bail!(tr(
                "De paginaopmaak ontbreekt. Kopieer de afgeschermde tekst.",
                "Page layout unavailable. Copy the redacted text instead."
            )),
            Source::Text(_) => tmp.write_all(self.masked(tags).as_bytes())?,
            Source::Pdf(bytes) => {
                let mut doc = PdfDocument::from_bytes(bytes)?;
                for i in 0..self.pages.len() {
                    progress(i, self.pages.len() + 1)?;
                    let areas = self.areas(i)?;
                    redact_page(&mut doc, i, &areas, tags, false)?;
                }
                progress(self.pages.len(), self.pages.len() + 1)?;
                let mut opts = PdfWriteOptions::default();
                opts.set_garbage_level(4).set_compress(true);
                doc.write_to_with_options(&mut tmp, opts)?;
            }
        }
        tmp.as_file().sync_all()?;
        progress(self.pages.len() + 1, self.pages.len() + 1)?;
        tmp.persist_noclobber(path).context(tr(
            "Kies een nieuwe bestandsnaam. Bestaande bestanden blijven behouden.",
            "Choose a new file name. Existing files are preserved.",
        ))?;
        Ok(path.to_path_buf())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    impl Review {
        fn add_all(&mut self, term: &str) -> Result<usize> {
            let matches = self.find_all(&search_pattern(term, false)?);
            let count = matches.len();
            self.add_matches(matches, "HANDMATIG");
            Ok(count)
        }
    }

    fn sample(scanned: bool) -> Result<Source> {
        sample_with_lines(scanned, 0)
    }
    fn sample_with_lines(scanned: bool, lines: usize) -> Result<Source> {
        let prefix = "(Other text) Tj 0 -18 Td ".repeat(lines);
        let mut doc = PdfDocument::new();
        let mut page = doc.new_page(mupdf::Size::A5)?;
        let (f, _, _) = page.insert_font(&mut doc, &InsertFontOptions::new("Helvetica"))?;
        page.insert_contents(&mut doc, format!("BT {f} 16 Tf 30 460 Td {prefix}(Mail test@example.org) Tj 0 -45 Td (Visible text) Tj ET").as_bytes(), true)?;
        if scanned {
            let pix = page.to_pixmap(
                &Matrix::new_scale(3., 3.),
                &Colorspace::device_rgb(),
                false,
                true,
            )?;
            let mut copy = PdfDocument::new();
            let mut p = copy.new_page(mupdf::Size::A5)?;
            p.insert_image(
                &mut copy,
                p.bounds()?,
                mupdf::PageImageSource::Pixmap(&pix),
                Default::default(),
            )?;
            doc = copy;
        }
        let mut bytes = vec![];
        doc.write_to(&mut bytes)?;
        Ok(Source::Pdf(Arc::new(bytes)))
    }
    fn wide_match(scanned: bool) -> Result<Review> {
        let mut r = Review::analyze(sample(scanned)?, &Settings::default(), false, |_, _| Ok(()))?;
        let text = r.pages[0].text.clone();
        r.marks.clear();
        assert_eq!(r.add_all(&text)?, 1);
        Ok(r)
    }

    fn narrow_match(scanned: bool) -> Result<Review> {
        let mut r = Review::analyze(sample(scanned)?, &Settings::default(), false, |_, _| Ok(()))?;
        r.marks.clear();
        assert_eq!(r.add_all("example")?, 1);
        Ok(r)
    }

    #[test]
    fn drawing_keeps_coverage_until_text_edit() -> Result<()> {
        let mut r = wide_match(false)?;
        r.marks.clear();
        let p = &r.pages[0];
        let first = p.boxes(0, 21)[0].expand(2.);
        let second = p.boxes(22, p.text.len())[0].expand(2.);
        let i = r.draw(0, first);
        assert_eq!(r.marks[i].value, "Mail test@example.org");
        assert_eq!(r.marks[i].boxes, [first]);
        r.marks[i].boxes = vec![second];
        r.relink(i);
        assert_eq!(r.marks[i].value, "Visible text");
        let mut edit = TextSelection::new(&r, i).unwrap();
        edit.select(&r.pages[0], 22..29);
        assert_eq!(r.marks[i].boxes, [second]);
        edit.apply(&mut r)?;
        assert!(!r.marks[i].drawn);
        assert_eq!(r.marks[i].value, "Visible");
        assert_eq!(r.marks[i].boxes, r.pages[0].boxes(22, 29));
        let blank = r.draw(0, Rect::from_min_max(pos2(0., 0.), pos2(10., 10.)));
        assert!(TextSelection::new(&r, blank).is_none());
        Ok(())
    }

    #[test]
    fn drawn_column_skips_unselected_line_ends() -> Result<()> {
        let mut r = wide_match(false)?;
        r.marks.clear();
        let area = Rect::from_min_max(pos2(26., 110.), pos2(61., 200.));
        let i = r.draw(0, area);
        let m = &r.marks[i];
        assert!(
            m.value.contains('\n') && !m.value.contains("example"),
            "{m:?}"
        );
        let draft = TextSelection::new(&r, i).unwrap();
        let boxes = draft.boxes(m.text_page(&r));
        assert_eq!(boxes.len(), 2);
        assert!(boxes.iter().all(|b| b.right() < 70.));
        draft.apply(&mut r)?;
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("column.pdf");
        r.export(&path, false, |_, _| Ok(()))?;
        let pdf = PdfDocument::from_bytes(&std::fs::read(path)?)?;
        let text = Page::extract(&pdf.load_pdf_page(0)?)?.text;
        assert!(
            text.contains("example.org") && text.contains("text"),
            "{text}"
        );
        Ok(())
    }

    #[test]
    fn drag_selects_only_one_occurrence_and_rejects_overlap() -> Result<()> {
        let mut r = wide_match(false)?;
        r.marks.clear();
        let p = &r.pages[0];
        let from = p.boxes(5, 6)[0].center();
        let to = p.boxes(20, 21)[0].center();
        let range = p.drag_range(to, from).unwrap();
        assert_eq!(range, 5..21);
        assert_eq!(p.drag_range(from, to), Some(range.clone()));
        let mark = r.manual_text(0, range, None);
        let edit = TextSelection::add(&r, mark.clone()).unwrap();
        assert!(r.marks.is_empty());
        edit.apply(&mut r)?;
        assert_eq!(r.marks[0].value, "test@example.org");
        assert!(TextSelection::add(&r, mark).is_none());
        Ok(())
    }

    #[test]
    #[ignore = "Requires Tesseract nld+eng"]
    fn crop_ocr_maps_words_back_to_original_pdf() -> Result<()> {
        let source = sample(true)?;
        let Source::Pdf(bytes) = &source else {
            unreachable!()
        };
        let area = Rect::from_min_max(pos2(24., 112.), pos2(243., 148.));
        let local = Page::ocr_region(bytes, 0, area, &|_, _| Ok(()))?;
        assert!(
            local.text.contains("test@example.org") && !local.text.contains("Visible"),
            "{local:?}"
        );
        let mut r = Review {
            source,
            pages: Arc::new(vec![Page::default()]),
            marks: vec![],
        };
        let drawing = r.draw(0, area);
        r.link_crop(drawing, local.clone());
        assert_eq!(r.marks[drawing].boxes, [area]);
        assert_eq!(r.marks[drawing].value, local.text);
        assert!(TextSelection::new(&r, drawing).is_some());
        r.marks.clear();
        let m = r.manual_text(0, 0..local.text.len(), Some(Arc::new(local)));
        let mut selection = TextSelection::add(&r, m).unwrap();
        selection.step(true, true);
        selection.apply(&mut r)?;
        let mark = &r.marks[0];
        assert_eq!(mark.value, "test@example.org");
        assert!(mark.boxes[0].left() > 55. && area.contains_rect(mark.boxes[0]));
        assert!(TextSelection::new(&r, 0).is_some());
        let dir = tempfile::tempdir()?;
        let out = dir.path().join("crop.pdf");
        r.export(&out, false, |_, _| Ok(()))?;
        let pdf = PdfDocument::from_bytes(&std::fs::read(out)?)?;
        let after = Page::ocr(&pdf.load_pdf_page(0)?)?;
        assert!(
            !after.text.contains("example") && after.text.contains("Visible"),
            "{}",
            after.text
        );
        Ok(())
    }

    #[test]
    fn expand_past_both_ends_and_restore_after_reopening() -> Result<()> {
        let mut r = narrow_match(false)?;
        let p = &r.pages[0];
        let mut edit = TextSelection::new(&r, 0).unwrap();
        assert_eq!(
            edit.parts(p),
            ["Mail test@", "example", ".org\nVisible text"]
        );
        edit.step(true, false);
        edit.step(false, true);
        assert_eq!(edit.parts(p)[1], "@example.");
        edit.select(p, 5..29);
        assert_eq!(edit.parts(p)[1], "test@example.org\nVisible");
        assert_eq!(edit.boxes(p).len(), 2);
        edit.apply(&mut r)?;
        let dir = tempfile::tempdir()?;
        for tags in [false, true] {
            let path = dir.path().join(format!("expand-{tags}.pdf"));
            r.export(&path, tags, |_, _| Ok(()))?;
            let pdf = PdfDocument::from_bytes(&std::fs::read(path)?)?;
            let text = Page::extract(&pdf.load_pdf_page(0)?)?.text;
            assert!(text.contains("Mail") && text.contains("text"), "{text}");
            for hidden in ["test@", "example", ".org", "Visible"] {
                assert!(!text.contains(hidden), "{text}");
            }
            assert_eq!(text.contains(&r.marks[0].label), tags);
        }
        let mut again = TextSelection::new(&r, 0).unwrap();
        assert_eq!(again.parts(&r.pages[0])[1], "test@example.org\nVisible");
        again.reset();
        assert_eq!(again.parts(&r.pages[0])[1], "example");
        again.apply(&mut r)?;
        assert_eq!(r.marks[0].value, "example");
        assert_eq!(r.marks[0].boxes.len(), 1);
        Ok(())
    }

    #[test]
    fn adjacent_text_marks_keep_their_own_boundaries() -> Result<()> {
        let mut r = narrow_match(false)?;
        assert_eq!(r.add_all("Mail")?, 1);
        assert_eq!(r.add_all("Visible")?, 1);
        let mut edit = TextSelection::new(&r, 0).unwrap();
        assert_eq!(edit.parts(&r.pages[0]), ["test@", "example", ".org"]);
        edit.select(&r.pages[0], 0..100);
        assert!(!edit.can_step(true, false));
        assert!(!edit.can_step(false, true));
        edit.apply(&mut r)?;
        assert_eq!(r.marks[0].value, "test@example.org");
        assert!(r.marks[1].on && r.marks[2].on);
        r.marks[1].on = false;
        let edit = TextSelection::new(&r, 0).unwrap();
        assert_eq!(edit.parts(&r.pages[0])[0], "Mail ");
        Ok(())
    }

    #[test]
    #[ignore = "Requires Tesseract nld+eng"]
    fn expand_scan_by_whole_words() -> Result<()> {
        let mut r = narrow_match(true)?;
        let p = &r.pages[0];
        let mut edit = TextSelection::new(&r, 0).unwrap();
        assert_eq!(edit.parts(p)[1], "test@example.org");
        edit.step(true, false);
        edit.step(false, true);
        assert_eq!(edit.parts(p)[1], "Mail test@example.org\nVisible");
        assert_eq!(edit.boxes(p).len(), 2);
        edit.apply(&mut r)?;
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("expand-ocr.pdf");
        r.export(&path, false, |_, _| Ok(()))?;
        let (after, bounds) = render(&std::fs::read(path)?, 0)?;
        let scale = after.height() as f32 / bounds.height();
        for area in &r.marks[0].boxes {
            let rect = area.shrink(1.);
            for row in
                (rect.top() * scale).ceil() as usize..(rect.bottom() * scale).floor() as usize
            {
                for col in
                    (rect.left() * scale).ceil() as usize..(rect.right() * scale).floor() as usize
                {
                    assert_eq!(after[(col, row)].r(), 0);
                }
            }
        }
        Ok(())
    }

    #[test]
    fn adjust_inside_word() -> Result<()> {
        let mut r = wide_match(false)?;
        let mut edit = TextSelection::new(&r, 0).unwrap();
        edit.select(&r.pages[0], 10..17);
        assert_eq!(edit.parts(&r.pages[0])[1], "example");
        edit.apply(&mut r)?;
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("substring.pdf");
        r.export(&path, false, |_, _| Ok(()))?;
        let pdf = PdfDocument::from_bytes(&std::fs::read(path)?)?;
        let text = Page::extract(&pdf.load_pdf_page(0)?)?.text;
        assert!(
            text.contains("test@") && text.contains(".org") && !text.contains("example"),
            "{text}"
        );
        Ok(())
    }

    #[test]
    fn adjust_multiline_pdf_and_export() -> Result<()> {
        let mut r = wide_match(false)?;
        let p = &r.pages[0];
        assert_eq!(r.marks[0].boxes.len(), 2);
        let mut edit = TextSelection::new(&r, 0).unwrap();
        edit.select(p, 5..21);
        assert_eq!(edit.parts(p)[1], "test@example.org");
        assert_eq!(edit.boxes(p).len(), 1);
        assert!(edit.boxes(p)[0].left() > r.marks[0].boxes[0].left());
        edit.apply(&mut r)?;
        assert_eq!(r.marks[0].value, "test@example.org");
        let dir = tempfile::tempdir()?;
        for tags in [false, true] {
            let path = dir.path().join(format!("trim-{tags}.pdf"));
            r.export(&path, tags, |_, _| Ok(()))?;
            let pdf = PdfDocument::from_bytes(&std::fs::read(path)?)?;
            let text = Page::extract(&pdf.load_pdf_page(0)?)?.text;
            assert!(
                text.contains("Mail") && text.contains("Visible text") && !text.contains("example"),
                "{text}"
            );
            assert_eq!(text.contains(&r.marks[0].label), tags);
        }
        let mut again = TextSelection::new(&r, 0).unwrap();
        again.reset();
        again.apply(&mut r)?;
        assert_eq!(r.marks[0].boxes.len(), 2);
        Ok(())
    }

    #[test]
    #[ignore = "Requires Tesseract nld+eng"]
    fn adjust_scanned_pdf_and_export() -> Result<()> {
        let mut r = wide_match(true)?;
        let p = &r.pages[0];
        let mut edit = TextSelection::new(&r, 0).unwrap();
        assert!(edit.word_level(p));
        let offset = p.text.find("example").unwrap();
        edit.select(p, offset..offset + 2);
        assert_eq!(edit.parts(p)[1], "test@example.org");
        assert!(!edit.can_step(true, true));
        edit.apply(&mut r)?;
        let dir = tempfile::tempdir()?;
        let out = dir.path().join("trim-scan.pdf");
        r.export(&out, false, |_, _| Ok(()))?;
        let Source::Pdf(input) = &r.source else {
            unreachable!()
        };
        let output = std::fs::read(out)?;
        let (before, bounds) = render(input, 0)?;
        let (after, _) = render(&output, 0)?;
        assert_eq!(before.size, after.size);
        let pixels = |area: Rect| {
            let scale = before.height() as f32 / bounds.height();
            let x = (area.left() * scale).ceil() as usize..(area.right() * scale).floor() as usize;
            let y = (area.top() * scale).ceil() as usize..(area.bottom() * scale).floor() as usize;
            y.flat_map(move |row| x.clone().map(move |col| (col, row)))
        };
        // OCR can transcribe a word differently next to a solid black
        // rectangle. Check the actual pixels of the adjacent word instead.
        let adjacent = r.pages[0].glyphs[0].3;
        let redacted = r.marks[0].boxes[0].shrink(1.);
        assert!(pixels(adjacent).any(|p| before[p].r() < 80));
        assert!(pixels(adjacent).all(|p| before[p] == after[p]));
        assert!(pixels(redacted).any(|p| before[p].r() > 240));
        assert!(pixels(redacted).all(|p| after[p].r() == 0));
        let pdf = PdfDocument::from_bytes(&output)?;
        let text = Page::ocr(&pdf.load_pdf_page(0)?)?.text;
        assert!(
            text.contains("Visible") && !text.contains("example"),
            "{text}"
        );
        Ok(())
    }

    fn text_pdf(text: &str) -> Review {
        let mut p = Page {
            text: text.into(),
            ..Default::default()
        };
        for (i, c) in text.char_indices().filter(|(_, c)| !c.is_whitespace()) {
            p.glyphs.push((
                i,
                i + c.len_utf8(),
                0,
                Rect::from_min_max(pos2(i as f32, 0.), pos2(i as f32 + 1., 1.)),
            ));
        }
        Review {
            source: Source::Pdf(Arc::new(vec![])),
            pages: Arc::new(vec![p]),
            marks: vec![],
        }
    }

    #[test]
    fn whole_words_respect_unicode_boundaries_and_selection_changes() -> Result<()> {
        let text = "Jan Jansen jan, (JAN) Jan2 éJan Jan_ Jané Jan-Jan Jan";
        let mut r = text_pdf(text);
        let mut edit = TextSelection::add(&r, r.manual_text(0, 0..3, None)).unwrap();
        edit.all = true;
        assert!(!edit.whole_words);
        assert_eq!(edit.occurrence_count(&r)?, 11);
        edit.whole_words = true;
        assert_eq!(edit.occurrence_count(&r)?, 6);
        edit.step(false, false);
        assert!(edit.occurrence_count(&r).is_err());
        edit.reset();
        edit.whole_words = false;
        assert_eq!(edit.occurrence_count(&r)?, 11);
        edit.whole_words = true;
        edit.apply(&mut r)?;
        assert_eq!(r.marks.len(), 6);
        assert!(r.marks.iter().all(|m| m.value.eq_ignore_ascii_case("jan")));
        let mut r = text_pdf("Zoë de Vries Zoë   de\nVries Zoë de Vriesen");
        let mut edit =
            TextSelection::add(&r, r.manual_text(0, 0.."Zoë de Vries".len(), None)).unwrap();
        edit.all = true;
        edit.whole_words = true;
        edit.apply(&mut r)?;
        assert_eq!(r.marks.len(), 2);
        Ok(())
    }

    #[test]
    fn labels_remain_unique_after_row_removal() -> Result<()> {
        let mut r = text_pdf("Jan Max Sam");
        r.add_all("Jan")?;
        r.add_all("Max")?;
        r.marks.remove(0);
        r.add_all("Sam")?;
        assert_ne!(r.marks[0].label, r.marks[1].label);
        let area = r.pages[0].boxes(0, 3)[0];
        let first = r.draw(0, area);
        r.draw(0, area);
        r.marks.remove(first);
        let last = r.draw(0, area);
        r.relink(first);
        assert_ne!(r.marks[first].label, r.marks[last].label);
        Ok(())
    }

    #[test]
    fn repeated_unicode_selection_is_local() -> Result<()> {
        let mut r = text_pdf("Zoë Zoë\nZoë Zoë");
        assert_eq!(r.add_all("Zoë Zoë")?, 2);
        let original = r.marks[1].clone();
        let mut edit = TextSelection::new(&r, 0).unwrap();
        edit.select(&r.pages[0], 4..7);
        edit.step(false, false);
        assert_eq!(edit.parts(&r.pages[0])[1], "Zo");
        edit.step(false, true);
        edit.apply(&mut r)?;
        assert_eq!(r.marks[0].value, "Zoë");
        assert_eq!(r.marks[0].hit.start, 5);
        assert_eq!(r.marks[0].boxes[0].left(), 5.);
        assert_ne!(r.marks[0].label, r.marks[1].label);
        assert_eq!(r.marks[1].value, original.value);
        assert_eq!(r.marks[1].boxes, original.boxes);
        Ok(())
    }

    fn repeated_pdf() -> Result<Review> {
        let mut doc = PdfDocument::new();
        for _ in 0..2 {
            let mut page = doc.new_page(mupdf::Size::A5)?;
            let (f, _, _) = page.insert_font(&mut doc, &InsertFontOptions::new("Helvetica"))?;
            page.insert_contents(&mut doc,format!("BT {f} 16 Tf 30 460 Td (Delta A.7) Tj 0 -35 Td (DELTA   A.7) Tj 0 -35 Td (delta) Tj 0 -25 Td (a.7) Tj 0 -35 Td (Delta Ax7) Tj ET").as_bytes(),true)?;
        }
        let mut bytes = vec![];
        doc.write_to(&mut bytes)?;
        let mut r = Review::analyze(
            Source::Pdf(Arc::new(bytes)),
            &Settings::default(),
            false,
            |_, _| Ok(()),
        )?;
        r.marks.clear();
        Ok(r)
    }

    #[test]
    fn file_drop_accepts_one_pdf_docx_or_text_file() -> Result<()> {
        use eframe::egui::*;
        let ctx = Context::default();
        crate::style::setup(&ctx);
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("Sample file.PDF");
        let text = temp.path().join("Plak tekst.TxT");
        let Source::Pdf(bytes) = sample(false)? else {
            unreachable!()
        };
        std::fs::write(&path, bytes.as_ref())?;
        std::fs::write(&text, "Voorbeeldtekst")?;
        let mut app = crate::App::default();
        let drop_files = |app: &mut crate::App, paths: &[&Path]| {
            let input = RawInput {
                dropped_files: paths
                    .iter()
                    .map(|p| DroppedFile {
                        path: Some(p.to_path_buf()),
                        ..Default::default()
                    })
                    .collect(),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| app.handle_drop(ctx));
        };
        let hover = ctx.run(
            RawInput {
                hovered_files: vec![HoveredFile {
                    path: Some(path.clone()),
                    ..Default::default()
                }],
                ..Default::default()
            },
            |ctx| app.handle_drop(ctx),
        );
        assert!(hover.shapes.iter().any(
            |s| matches!(&s.shape,Shape::Text(t) if t.galley.text()=="Laat los om te openen")
        ));
        assert!(app.job.is_none());
        drop_files(&mut app, &[&text]);
        assert!(app.typing && app.text == "Voorbeeldtekst");
        drop_files(&mut app, &[&path, &text]);
        assert!(app.job.is_none() && !app.error.is_empty() && app.text == "Voorbeeldtekst");
        app.error.clear();
        let unsupported = temp.path().join("other.png");
        std::fs::write(&unsupported, b"png")?;
        drop_files(&mut app, &[&unsupported]);
        assert!(app.job.is_none() && !app.error.is_empty());
        app.error.clear();
        let word = temp.path().join("Sample.DoCx");
        let mut doc = rdocx::Document::new();
        doc.add_paragraph("test@example.org");
        std::fs::write(&word, doc.to_bytes()?)?;
        drop_files(&mut app, &[&word]);
        let finish = |app: &mut crate::App| -> Result<()> {
            let crate::Done::Scan(review) = app
                .job
                .take()
                .unwrap()
                .rx
                .recv_timeout(std::time::Duration::from_secs(30))??
            else {
                panic!("Expected scan")
            };
            app.scanned(review);
            Ok(())
        };
        finish(&mut app)?;
        assert_eq!(app.file.as_ref(), Some(&word));
        assert!(matches!(app.rev.as_ref().unwrap().source, Source::Word(_)));
        assert!(app.word_draft.is_none());
        assert!(
            app.rev
                .as_ref()
                .unwrap()
                .marks
                .iter()
                .any(|m| m.value == "test@example.org")
        );
        app.leave = Some(crate::Leave::EditWord);
        crate::click_label("Naar teksteditor", |events| {
            ctx.run(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| app.confirm_leave(ctx),
            )
            .shapes
        });
        assert!(app.rev.is_none());
        assert_eq!(app.text.trim(), "test@example.org");
        app.text = "edited@example.org".into();
        app.scan(None);
        finish(&mut app)?;
        app.rescan();
        finish(&mut app)?;
        assert_eq!(app.file.as_ref(), Some(&word));
        assert!(
            matches!(&app.rev.as_ref().unwrap().source, Source::WordText(text) if text=="edited@example.org")
        );
        app.clear();
        drop_files(&mut app, &[&path]);
        assert_eq!(app.file.as_ref(), Some(&path));
        let result = app
            .job
            .take()
            .unwrap()
            .rx
            .recv_timeout(std::time::Duration::from_secs(30))??;
        assert!(
            matches!(result,crate::Done::Scan(r) if r.pages[0].text.contains("test@example.org"))
        );
        Ok(())
    }

    #[test]
    fn search_preview_navigates_without_redacting() -> Result<()> {
        use eframe::egui::*;
        let ctx = Context::default();
        crate::style::setup(&ctx);
        let mut r = repeated_pdf()?;
        let mut app = crate::App {
            zoom: 1.,
            ..Default::default()
        };
        let frame = |app: &mut crate::App, r: &mut Review, events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900., 640.))),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    app.workspace(ctx, r, false);
                },
            )
            .shapes
        };
        let click = |app: &mut crate::App, r: &mut Review, label: &str| {
            crate::click_label(label, |events| frame(app, r, events));
        };
        let key = |key| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let visible = |shapes: &[epaint::ClippedShape], color| {
            shapes
                .iter()
                .filter(|s| matches!(&s.shape, Shape::Rect(rect) if rect.fill==color))
                .count()
        };
        click(&mut app, &mut r, "Zoek of voeg tekst toe");
        let preview = frame(&mut app, &mut r, vec![Event::Text("Delta A.7".into())]);
        assert_eq!(visible(&preview, crate::workspace::SEARCH_CURRENT), 1);
        assert_eq!(visible(&preview, crate::workspace::SEARCH_HIT), 3);
        frame(&mut app, &mut r, vec![key(Key::ArrowUp)]);
        assert_eq!(app.page, 1);
        let last = frame(&mut app, &mut r, vec![]);
        assert_eq!(visible(&last, crate::workspace::SEARCH_CURRENT), 2);
        frame(&mut app, &mut r, vec![key(Key::Enter)]);
        assert_eq!(app.page, 0);
        frame(&mut app, &mut r, vec![key(Key::Escape)]);
        assert!(app.query.is_empty());
        click(&mut app, &mut r, "Zoek of voeg tekst toe");
        frame(&mut app, &mut r, vec![Event::Text("Delta A.7".into())]);
        click(&mut app, &mut r, "\u{f106}");
        assert_eq!(app.page, 1);
        click(&mut app, &mut r, "\u{f107}");
        assert_eq!(app.page, 0);
        assert!(r.marks.is_empty() && app.undo.is_empty());
        app.hide = true;
        let output = frame(&mut app, &mut r, vec![]);
        for c in [
            crate::workspace::SEARCH_CURRENT,
            crate::workspace::SEARCH_HIT,
        ] {
            assert_eq!(visible(&output, c), 0);
        }
        app.hide = false;
        click(&mut app, &mut r, "\u{f00d}");
        assert!(app.query.is_empty() && r.marks.is_empty());
        click(&mut app, &mut r, "Zoek of voeg tekst toe");
        frame(&mut app, &mut r, vec![Event::Text("Delta A.7".into())]);
        click(&mut app, &mut r, "Handmatig");
        click(&mut app, &mut r, "Organisatie");
        click(&mut app, &mut r, "Alleen hele woorden");
        click(&mut app, &mut r, "\u{f106}");
        click(&mut app, &mut r, "+  Deze");
        assert_eq!(r.marks.len(), 1);
        assert_eq!(r.marks[0].page, 1);
        assert_eq!(r.marks[0].boxes.len(), 2);
        assert_eq!(r.marks[0].hit.kind, "COMPANY");
        assert_eq!(app.query, "Delta A.7");
        assert_eq!(app.page, 0);
        let preview = frame(&mut app, &mut r, vec![]);
        assert_eq!(visible(&preview, crate::workspace::SEARCH_CURRENT), 1);
        assert!(
            preview.iter().any(
                |s| matches!(&s.shape, Shape::Text(t) if t.galley.text()=="1 van 6   ·   p. 1")
            )
        );
        click(&mut app, &mut r, "+  Deze");
        assert_eq!(r.marks.len(), 2);
        assert_eq!(r.marks[1].page, 0);
        assert_eq!(r.marks[0].label, r.marks[1].label);
        assert_eq!(app.undo.len(), 2);
        frame(&mut app, &mut r, vec![key(Key::ArrowUp)]);
        click(&mut app, &mut r, "Gemarkeerd");
        assert_eq!(app.undo.len(), 2);
        click(&mut app, &mut r, "\u{f0e2}");
        assert_eq!(r.marks.len(), 1);
        assert_eq!(app.query, "Delta A.7");

        click(&mut app, &mut r, "+  Alle");
        assert_eq!(r.marks.len(), 6);
        assert!(app.query.is_empty());
        assert_eq!(app.undo.len(), 2);

        // Leave two gaps, with active highlights of a different category in between.
        r.marks[1].on = false;
        r.marks[4].on = false;
        click(&mut app, &mut r, "Zoek of voeg tekst toe");
        frame(&mut app, &mut r, vec![Event::Text("Delta A.7".into())]);
        click(&mut app, &mut r, "+  Deze");
        assert_eq!(app.page, 1);
        click(&mut app, &mut r, "+  Deze");
        assert!(r.marks.iter().all(|m| m.on));
        assert_eq!(r.marks.len(), 6);
        assert_eq!(r.marks[2].hit.kind, "COMPANY");
        click(&mut app, &mut r, "Gemarkeerd");
        assert_eq!(app.undo.len(), 4);
        assert_eq!(app.page, 1);
        assert_eq!(app.query, "Delta A.7");
        Ok(())
    }

    #[test]
    fn next_unmarked_hit_checks_actual_coverage() -> Result<()> {
        let mut r = repeated_pdf()?;
        let hits = r.find_all(&search_pattern("delta A.7", true)?);
        r.draw(0, hits[1].boxes[0].expand(2.));
        r.draw(0, hits[2].boxes[0]);
        assert_eq!(r.next_unmarked_hit(&hits, 0), Some(2));
        r.draw(0, hits[2].boxes[1]);
        assert_eq!(r.next_unmarked_hit(&hits, 0), Some(3));
        r.marks[0].on = false;
        assert_eq!(r.next_unmarked_hit(&hits, 0), Some(1));
        assert_eq!(r.next_unmarked_hit(&hits[..1], 0), None);
        Ok(())
    }

    #[test]
    fn sidebar_search_reuses_pdf_marks_and_labels_across_pages() -> Result<()> {
        let mut r = repeated_pdf()?;
        let pattern = search_pattern("delta A.7", true)?;
        for kind in ["HANDMATIG", "COMPANY"] {
            let hits = r.find_all(&pattern);
            assert_eq!(hits.len(), 6);
            r.add_matches(hits, kind);
            assert_eq!(r.marks.len(), 6);
            assert!(
                r.marks
                    .iter()
                    .all(|m| m.on && m.hit.kind == kind && m.label == r.marks[0].label)
            );
            assert_eq!(r.marks.iter().filter(|m| m.boxes.len() == 2).count(), 2);
            r.marks[0].on = false;
        }
        Ok(())
    }

    #[test]
    fn bulk_selection_recounts_relabels_and_exports() -> Result<()> {
        let mut r = repeated_pdf()?;
        let initial = r.manual_text(0, 0..9, None);
        assert_eq!(initial.value, "Delta A.7");
        let mut edit = TextSelection::add(&r, initial).unwrap();
        assert_eq!(edit.occurrence_count(&r)?, 1);
        edit.kind = "COMPANY";
        edit.all = true;
        assert_eq!(edit.occurrence_count(&r)?, 6);
        for _ in 0..3 {
            edit.step(false, false);
        }
        assert_eq!(edit.occurrence_count(&r)?, 8);
        edit.reset();
        assert_eq!(edit.occurrence_count(&r)?, 6);
        assert!(r.marks.is_empty());
        edit.apply(&mut r)?;
        assert_eq!(r.marks.len(), 6);
        assert!(
            r.marks
                .iter()
                .all(|m| m.on && m.hit.kind == "COMPANY" && m.label == "<COMPANY_01>")
        );
        assert_eq!(r.marks.iter().filter(|m| m.boxes.len() == 2).count(), 2);
        let dir = tempfile::tempdir()?;
        for tags in [true, false] {
            let path = dir.path().join(format!("{tags}.pdf"));
            r.export(&path, tags, |_, _| Ok(()))?;
            let pdf = PdfDocument::from_bytes(&std::fs::read(path)?)?;
            for i in 0..2 {
                let text = Page::extract(&pdf.load_pdf_page(i)?)?.text;
                assert_eq!(text.to_lowercase().matches("delta").count(), 1, "{text}");
                assert!(
                    text.contains("Delta Ax7") && !text.to_lowercase().contains("a.7"),
                    "{text}"
                );
                assert_eq!(text.contains("<COMPANY_01>"), tags, "{text}");
            }
        }
        r.marks[2].on = false;
        let mut edit = TextSelection::new(&r, 0).unwrap();
        assert!(!edit.all);
        edit.all = true;
        edit.kind = "PERSON";
        edit.apply(&mut r)?;
        assert_eq!(r.marks.len(), 6);
        assert!(
            r.marks
                .iter()
                .all(|m| m.on && m.hit.kind == "PERSON" && m.label == "<PERSON_01>")
        );
        Ok(())
    }

    #[test]
    fn bulk_selection_counts_shared_areas_once() -> Result<()> {
        let mut r = repeated_pdf()?;
        let fragment = Arc::new(r.pages[0].clone());
        let mark = r.manual_text(0, 0..9, Some(fragment));
        let mut edit = TextSelection::add(&r, mark).unwrap();
        edit.all = true;
        assert_eq!(edit.occurrence_count(&r)?, 6);
        edit.apply(&mut r)?;
        assert_eq!(r.marks.len(), 6);

        let i = r
            .marks
            .iter()
            .position(|m| m.page == 1 && m.hit.start == 0)
            .unwrap();
        r.marks[i].on = false;
        let mut edit = TextSelection::add(&r, r.manual_text(1, 0..9, None)).unwrap();
        edit.all = true;
        edit.kind = "COMPANY";
        assert_eq!(edit.occurrence_count(&r)?, 6);
        assert_eq!(edit.apply(&mut r)?, i);
        assert_eq!(r.marks.len(), 6);
        assert!(r.marks.iter().all(|m| m.on && m.hit.kind == "COMPANY"));
        Ok(())
    }

    #[test]
    fn bulk_selection_preserves_larger_redactions() -> Result<()> {
        let mut r = repeated_pdf()?;
        let larger = r.manual_text(1, 0..9, None);
        r.marks.push(larger.clone());
        let mut edit = TextSelection::add(&r, r.manual_text(0, 0..5, None)).unwrap();
        edit.kind = "COMPANY";
        edit.all = true;
        assert_eq!(edit.occurrence_count(&r)?, 8);
        edit.apply(&mut r)?;
        assert_eq!(r.marks.len(), 8);
        assert_eq!(r.marks[0].boxes, larger.boxes);
        assert_eq!(r.marks[0].value, larger.value);
        assert_eq!(r.marks[0].hit.kind, "HANDMATIG");
        assert!(r.marks[0].on);
        Ok(())
    }

    #[test]
    fn text_tool_preview_add_edit_and_undo() -> Result<()> {
        use eframe::egui::*;
        let ctx = Context::default();
        crate::style::setup(&ctx);
        let mut r = wide_match(false)?;
        r.marks.clear();
        let mut pages = (*r.pages).clone();
        pages.push(pages[0].clone());
        r.pages = Arc::new(pages);
        let mut app = crate::App {
            zoom: 1.,
            ..Default::default()
        };
        let frame = |app: &mut crate::App, r: &mut Review, events| {
            ctx.run(
                RawInput {
                    // Leave time between separate button presses. The two
                    // PDF clicks below are only two frames apart.
                    predicted_dt: 0.12,
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900., 640.))),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    TopBottomPanel::top("brand")
                        .exact_height(62.)
                        .show(ctx, |_| {});
                    app.workspace(ctx, r, false);
                },
            )
            .shapes
        };
        let press = |pos, pressed| Event::PointerButton {
            pos,
            pressed,
            button: PointerButton::Primary,
            modifiers: Default::default(),
        };
        let click = |app: &mut crate::App, r: &mut Review, label: &str| {
            frame(app, r, vec![]);
            let pos = frame(app, r, vec![])
                .into_iter()
                .find_map(|s| match s.shape {
                    Shape::Text(t) if t.galley.text() == label => {
                        Some(t.visual_bounding_rect().center())
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("Missing {label}"));
            frame(app, r, vec![Event::PointerMoved(pos), press(pos, true)]);
            frame(app, r, vec![press(pos, false)]);
            pos
        };
        click(&mut app, &mut r, "\u{f246}  Tekst selecteren");
        assert!(app.pdf_tool == crate::workspace::PdfTool::Text);
        let shapes = frame(&mut app, &mut r, vec![]);
        let (_, tex, bounds) = app.texture.as_ref().unwrap();
        let view = shapes
            .into_iter()
            .find_map(|s| match s.shape {
                Shape::Mesh(m) if m.texture_id == tex.id() => Some(m.calc_bounds()),
                _ => None,
            })
            .unwrap();
        let tx = emath::RectTransform::from_to(*bounds, view);
        let a = tx * r.pages[0].boxes(5, 6)[0].center();
        let b = tx * r.pages[0].boxes(20, 21)[0].center();
        let drag = |app: &mut crate::App, r: &mut Review| {
            frame(app, r, vec![Event::PointerMoved(a), press(a, true)]);
            frame(app, r, vec![Event::PointerMoved(b)]);
            frame(app, r, vec![press(b, false)]);
        };
        drag(&mut app, &mut r);
        assert!(r.marks.is_empty());
        assert_eq!(
            app.edit.as_ref().unwrap().pending.as_ref().unwrap().value,
            "test@example.org"
        );
        click(&mut app, &mut r, "Annuleren");
        assert!(app.edit.is_none() && r.marks.is_empty());
        drag(&mut app, &mut r);
        click(&mut app, &mut r, "Handmatig");
        click(&mut app, &mut r, "E-mailadres");
        click(&mut app, &mut r, "Alle vindplaatsen");
        assert!(app.edit.as_ref().unwrap().all);
        click(&mut app, &mut r, "Alleen hele woorden");
        assert!(app.edit.as_ref().unwrap().whole_words);
        click(&mut app, &mut r, "Toevoegen");
        assert_eq!(r.marks.len(), 2);
        assert!(r.marks.iter().all(|m| m.hit.kind == "EMAIL_ADDRESS"));
        assert_eq!(r.marks[0].value, "test@example.org");
        click(&mut app, &mut r, "\u{f040}");
        assert!(app.edit.is_some());
        click(&mut app, &mut r, "Annuleren");
        click(&mut app, &mut r, "\u{f0e2}");
        assert!(r.marks.is_empty());
        click(&mut app, &mut r, "\u{f01e}");
        assert_eq!(r.marks.len(), 2);
        // A click in text mode must select an existing mark even when
        // a sidebar search hides the row. Double-click opens the editor.
        for _ in 0..4 {
            frame(&mut app, &mut r, vec![]);
        }
        app.query = "unrelated".into();
        let pos = a.lerp(b, 0.5);
        let select = |app: &mut crate::App, r: &mut Review| {
            frame(app, r, vec![Event::PointerMoved(pos), press(pos, true)]);
            frame(app, r, vec![press(pos, false)]);
        };
        select(&mut app, &mut r);
        assert_eq!(app.selected, Some(0));
        assert!(app.query.is_empty() && app.edit.is_none());
        select(&mut app, &mut r);
        assert!(app.edit.is_some());
        click(&mut app, &mut r, "Annuleren");
        let eye = click(&mut app, &mut r, "\u{f06e}");
        assert!(r.marks.iter().all(|m| !m.on));
        assert_eq!(app.cfg.allowed, "test@example.org");
        let crossed_eye = click(&mut app, &mut r, "\u{f070}");
        assert!(eye.distance(crossed_eye) < 3.);
        assert!(r.marks.iter().all(|m| m.on));
        assert!(app.cfg.allowed.is_empty());
        click(&mut app, &mut r, "\u{f1f8}");
        assert_eq!(app.pending_delete, Some(0));
        click(&mut app, &mut r, "Annuleren");
        assert_eq!(r.marks.len(), 2);
        assert!(app.pending_delete.is_none());
        frame(
            &mut app,
            &mut r,
            vec![Event::Key {
                key: Key::Delete,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
        );
        assert_eq!(app.pending_delete, Some(0));
        click(&mut app, &mut r, "Verwijderen");
        assert_eq!(r.marks.len(), 1);
        assert_eq!(r.marks[0].page, 1);
        assert!(app.selected.is_none());
        click(&mut app, &mut r, "\u{f0e2}");
        assert_eq!(r.marks.len(), 2);
        click(&mut app, &mut r, "\u{f01e}");
        assert_eq!(r.marks.len(), 1);
        // An unchecked mark can also be removed from the list.
        r.marks[0].on = false;
        click(&mut app, &mut r, "\u{f1f8}");
        click(&mut app, &mut r, "Verwijderen");
        assert!(r.marks.is_empty());
        click(&mut app, &mut r, "\u{f0e2}");
        assert_eq!(r.marks.len(), 1);
        assert!(!r.marks[0].on);
        Ok(())
    }

    #[test]
    fn sidebar_drag_updates_preview_and_supports_undo() -> Result<()> {
        use eframe::egui::*;
        let ctx = Context::default();
        crate::style::setup(&ctx);
        let mut app = crate::App {
            zoom: 1.,
            ..Default::default()
        };
        // The match starts below the sidebar viewport on this page.
        let mut r = Review::analyze(
            sample_with_lines(false, 18)?,
            &Settings::default(),
            false,
            |_, _| Ok(()),
        )?;
        r.marks.clear();
        assert_eq!(r.add_all("example")?, 1);
        let original = r.marks[0].clone();
        let context = r.pages[0].text.clone();
        let frame = |app: &mut crate::App, r: &mut Review, events| {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1050., 720.))),
                events,
                ..Default::default()
            };
            ctx.run(input, |ctx| {
                app.workspace(ctx, r, false);
            })
            .shapes
        };
        let find = |app: &mut crate::App, r: &mut Review, label: &str| {
            frame(app, r, vec![]);
            frame(app, r, vec![])
                .into_iter()
                .find_map(|s| match s.shape {
                    Shape::Text(t) if t.galley.text() == label => Some(t),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("Missing {label}"))
        };
        let press = |pos, pressed| Event::PointerButton {
            pos,
            pressed,
            button: PointerButton::Primary,
            modifiers: Default::default(),
        };
        let click = |app: &mut crate::App, r: &mut Review, label: &str| {
            let pos = find(app, r, label).visual_bounding_rect().center();
            assert!(pos.x < 1050.);
            frame(app, r, vec![Event::PointerMoved(pos), press(pos, true)]);
            frame(app, r, vec![press(pos, false)]);
        };
        click(&mut app, &mut r, "\u{f040}");
        assert!(app.edit.is_some());
        let source = find(&mut app, &mut r, &context);
        let at = |n| {
            source.pos
                + source
                    .galley
                    .pos_from_cursor(text::CCursor::new(n))
                    .center()
                    .to_vec2()
        };
        let address = context.find("test@").unwrap();
        let (a, b) = (at(address), at(address + "test@example.org".len()));
        frame(
            &mut app,
            &mut r,
            vec![Event::PointerMoved(a), press(a, true)],
        );
        frame(&mut app, &mut r, vec![Event::PointerMoved(b)]);
        frame(&mut app, &mut r, vec![press(b, false)]);
        let preview = app.edit.as_ref().unwrap().boxes(&r.pages[0]);
        assert_eq!(preview.len(), 1);
        assert!(preview[0].contains_rect(original.boxes[0]));
        assert!(preview[0].width() > original.boxes[0].width());
        assert_eq!(r.marks[0].boxes, original.boxes);
        click(&mut app, &mut r, "Toepassen");
        assert_eq!(r.marks[0].value, "test@example.org");
        assert_eq!(r.marks[0].boxes, preview);
        click(&mut app, &mut r, "\u{f040}");
        click(&mut app, &mut r, "Oorspronkelijke selectie herstellen");
        assert_eq!(app.edit.as_ref().unwrap().parts(&r.pages[0])[1], "example");
        click(&mut app, &mut r, "Annuleren");
        assert_eq!(r.marks[0].boxes, preview);
        click(&mut app, &mut r, "\u{f0e2}");
        assert_eq!(r.marks[0].boxes, original.boxes);
        click(&mut app, &mut r, "\u{f01e}");
        assert_eq!(r.marks[0].boxes, preview);
        Ok(())
    }
    #[test]
    #[ignore = "Requires Tesseract nld+eng"]
    fn word_image_only_uses_ocr_without_exporting_transcriptions() -> Result<()> {
        use mupdf::{Colorspace, ImageFormat, Matrix, pdf::PdfDocument};
        use rdocx::{Document, Length};
        let Source::Pdf(input) = sample(false)? else {
            unreachable!()
        };
        let pdf = PdfDocument::from_bytes(&input)?;
        let page = pdf.load_pdf_page(0)?;
        let dims = page.bounds()?;
        let pixels = page.to_pixmap(
            &Matrix::new_scale(3., 3.),
            &Colorspace::device_rgb(),
            false,
            false,
        )?;
        let mut png = Vec::new();
        pixels.write_to(&mut png, ImageFormat::PNG)?;
        let mut doc = Document::new();
        doc.add_picture(
            &png,
            "scan.png",
            Length::emu((dims.width() * 12700.) as i64),
            Length::emu((dims.height() * 12700.) as i64),
        );
        let dir = tempfile::tempdir()?;
        let original = dir.path().join("scan.docx");
        std::fs::write(&original, doc.to_bytes()?)?;
        let review = Review::analyze(
            docx::open(&original)?,
            &Settings::default(),
            false,
            |_, _| Ok(()),
        )?;
        assert!(matches!(review.source, Source::Word(_)));
        assert!(review.pages[0].ocr);
        assert!(
            review.marks.iter().any(|m| m.value == "test@example.org"),
            "{}",
            review.pages[0].text
        );
        assert!(!review.has_word_text());
        assert!(review.clipboard_text(false).is_err());
        let target = dir.path().join("image.docx");
        assert!(review.export(&target, false, |_, _| Ok(())).is_err());
        assert!(!target.exists());
        let pdf = review.export(&dir.path().join("image.pdf"), false, |_, _| Ok(()))?;
        let output = PdfDocument::from_bytes(&std::fs::read(pdf)?)?;
        let ocr = Page::ocr(&output.load_pdf_page(0)?)?;
        assert!(
            !ocr.text.contains("example") && ocr.text.contains("Visible"),
            "{}",
            ocr.text
        );
        Ok(())
    }

    #[test]
    fn word_toolbar_offers_copy_and_pdf_only_and_keeps_safety_warning() -> Result<()> {
        use eframe::egui::*;
        let Source::Pdf(bytes) = sample(false)? else {
            unreachable!()
        };
        let mut r = Review::analyze(Source::Word(bytes), &Settings::default(), false, |_, _| {
            Ok(())
        })?;
        let ctx = Context::default();
        crate::setup(&ctx);
        let mut app = crate::App {
            zoom: 1.,
            ..Default::default()
        };
        let frame = |app: &mut crate::App, r: &mut Review, events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900., 640.))),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    app.workspace(ctx, r, false);
                },
            )
            .shapes
        };
        let visible = |shapes: &[epaint::ClippedShape], label: &str| {
            shapes.iter().any(|s| {
            matches!(&s.shape, Shape::Text(t) if t.galley.text()==label && s.clip_rect.contains(t.visual_bounding_rect().center()))
        })
        };
        frame(&mut app, &mut r, vec![]);
        let toolbar = frame(&mut app, &mut r, vec![]);
        assert!(visible(&toolbar, "\u{f0c5}   Kopieer"));
        assert!(visible(&toolbar, "\u{f019}   PDF exporteren"));
        assert_eq!(r.source.export_extension(), Some("pdf"));
        let text = r.clipboard_text(false)?;
        assert!(
            text.contains("Visible text") && !text.contains("example.org"),
            "{text}"
        );
        for m in &mut r.marks {
            m.on = false;
        }
        assert!(r.clipboard_text(true)?.contains("test@example.org"));
        app.after_export = Some(crate::Leave::New);
        crate::click_label("\u{f019}   PDF exporteren", |events| {
            frame(&mut app, &mut r, events)
        });
        let confirm = frame(&mut app, &mut r, vec![]);
        assert!(visible(&confirm, "Controleer de export"));
        crate::click_label("Terug", |events| frame(&mut app, &mut r, events));
        assert!(app.after_export.is_none());
        assert!(!ctx.data(|d| d.get_temp::<bool>(Id::new("confirm")).unwrap_or(false)));
        let mut fallback = Review::analyze(
            Source::WordText("test@example.org".into()),
            &Settings::default(),
            false,
            |_, _| Ok(()),
        )?;
        frame(&mut app, &mut fallback, vec![]);
        let toolbar = frame(&mut app, &mut fallback, vec![]);
        assert!(visible(&toolbar, "\u{f0c5}   Kopieer"));
        assert!(!visible(&toolbar, "\u{f019}   PDF exporteren"));
        assert!(!visible(&toolbar, "\u{f019}   Exporteren"));
        Ok(())
    }

    #[test]
    fn single_page_scan_reports_intermediate_progress() -> Result<()> {
        let steps = std::cell::RefCell::new(Vec::new());
        Review::analyze(sample(false)?, &Settings::default(), false, |i, n| {
            assert!(n > 0 && i <= n);
            steps.borrow_mut().push(100 * i / n);
            Ok(())
        })?;
        let steps = steps.into_inner();
        assert_eq!(steps.first(), Some(&0));
        assert_eq!(steps.last(), Some(&100));
        assert!(steps.is_sorted() && steps.iter().any(|i| (1..100).contains(i)));
        Ok(())
    }

    #[test]
    fn label_preview_matches_export_and_uses_blank_space() -> Result<()> {
        let mut doc = PdfDocument::new();
        let mut page = doc.new_page(mupdf::Size::A5)?;
        let (f, _, _) = page.insert_font(&mut doc, &InsertFontOptions::new("Helvetica"))?;
        page.insert_contents(&mut doc, format!("BT {f} 14 Tf 30 460 Td (Jan) Tj 0 -35 Td (test@example.org) Tj 0 -35 Td (ID: ABC remaining) Tj ET").as_bytes(), true)?;
        let mut bytes = vec![];
        doc.write_to(&mut bytes)?;
        let mut review = Review::analyze(
            Source::Pdf(Arc::new(bytes.clone())),
            &Settings::default(),
            false,
            |_, _| Ok(()),
        )?;
        review.marks.clear();
        for (term, kind) in [
            ("Jan", "DATE_OF_BIRTH"),
            ("test@example.org", "EMAIL_ADDRESS"),
            ("ABC", "NATIONAL_ID"),
        ] {
            let hits = review.find_all(&search_pattern(term, false)?);
            review.add_matches(hits, kind);
        }
        let (preview, _) = render_labels(&bytes, false, 0, &review.areas(0)?)?;
        let temp = tempfile::tempdir()?;
        let path = review.export(&temp.path().join("labels.pdf"), true, |_, _| Ok(()))?;
        let output = std::fs::read(path)?;
        let (export, _) = render(&output, 0)?;
        assert!(preview.pixels == export.pixels);
        let pdf = PdfDocument::from_bytes(&output)?;
        let page = pdf.load_pdf_page(0)?;
        let result = Page::extract(&page)?;
        assert!(result.text.contains("remaining"));
        let find = |s: &str| {
            let i = result
                .text
                .find(s)
                .unwrap_or_else(|| panic!("Missing {s} in {}", result.text));
            result.boxes(i, i + s.len())[0]
        };
        let narrow = find("<DATE_OF_BIRTH_01>");
        let wide = find("<EMAIL_ADDRESS_01>");
        assert!((narrow.height() - wide.height()).abs() < 0.1 && narrow.height() > 10.);
        assert!(find("<NATIONAL_ID_01>").right() <= find("remaining").left());
        Ok(())
    }

    #[test]
    fn roundtrip() -> Result<()> {
        let rev = Review::analyze(sample(false)?, &Settings::default(), false, |_, _| Ok(()))?;
        let dir = tempfile::tempdir()?;
        for tags in [true, false] {
            let out = dir.path().join(format!("{tags}.pdf"));
            rev.export(&out, tags, |_, _| Ok(()))?;
            let doc = PdfDocument::from_bytes(&std::fs::read(&out)?)?;
            let text = Page::extract(&doc.load_pdf_page(0)?)?.text;
            assert!(
                !text.contains("example") && text.contains("Visible text"),
                "{text}"
            );
            assert_eq!(text.contains("<EMAIL_ADDRESS_01>"), tags, "{text}");
            assert!(rev.export(&out, tags, |_, _| Ok(())).is_err());
        }
        let out = dir.path().join("cancel.pdf");
        assert!(
            rev.export(&out, false, |i, _| {
                ensure!(i == 0, "cancel");
                Ok(())
            })
            .is_err()
        );
        assert!(!out.exists());
        Ok(())
    }
    #[test]
    #[ignore = "Requires Tesseract nld+eng"]
    fn ocr() -> Result<()> {
        let rev = Review::analyze(sample(true)?, &Settings::default(), false, |_, _| Ok(()))?;
        assert!(
            rev.pages[0].ocr && rev.marks.iter().any(|m| m.value.contains("example")),
            "{} {}",
            rev.pages[0].text,
            rev.pages[0].warning.as_ref().map_or("", Warning::message)
        );
        let dir = tempfile::tempdir()?;
        let out = dir.path().join("scan.pdf");
        rev.export(&out, false, |_, _| Ok(()))?;
        let pdf = PdfDocument::from_bytes(&std::fs::read(out)?)?;
        let text = Page::ocr(&pdf.load_pdf_page(0)?)?.text;
        assert!(
            !text.contains("example") && text.contains("Visible"),
            "{text}"
        );
        Ok(())
    }
    #[test]
    #[ignore = "Point REDACT_FIXTURES at a private folder of reference PDFs"]
    fn originals() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut files = 0;
        for item in std::fs::read_dir(std::env::var("REDACT_FIXTURES")?)? {
            let path = item?.path();
            if path.extension().is_none_or(|x| x != "pdf") {
                continue;
            }
            files += 1;
            let rev = Review::analyze(
                Source::Pdf(Arc::new(std::fs::read(&path)?)),
                &Settings::default(),
                false,
                |_, _| Ok(()),
            )?;
            for tags in [false, true] {
                let out = dir.path().join(format!("{files}-{tags}.pdf"));
                rev.export(&out, tags, |_, _| Ok(()))?;
                let pdf = PdfDocument::from_bytes(&std::fs::read(out)?)?;
                assert_eq!(pdf.page_count()? as usize, rev.pages.len());
                let mut leftover = 0;
                for i in 0..pdf.page_count()? {
                    let text = Page::extract(&pdf.load_pdf_page(i)?)?.text;
                    leftover += rev
                        .marks
                        .iter()
                        .filter(|m| {
                            m.page == i as usize && m.value.len() > 4 && text.contains(&m.value)
                        })
                        .count();
                }
                eprintln!(
                    "{:?} labels={tags} pages={} detections={} remaining={leftover}",
                    path.file_name(),
                    rev.pages.len(),
                    rev.marks.len()
                );
                assert_eq!(leftover, 0);
            }
        }
        assert!(files > 0);
        Ok(())
    }
}

mod handwriting;
