//! Locate text on the rendered page, including ink outside the PDF text layer.
//! The detector also finds print. Keep existing digital text and compare OCR
//! readings before adding a new searchable field.
use super::*;

const SIDE: usize = 1280;
const MAX_FIELDS: usize = 300;

pub(in crate::document) struct Scanner {
    models: Handwriting,
    reader: glm::SecondReader,
}

impl Scanner {
    pub(in crate::document) fn new(models: Handwriting) -> Self {
        Self {
            models,
            reader: Default::default(),
        }
    }
    fn fields(&self, page: &PdfPage) -> Result<Vec<Rect>> {
        let bounds = rect(page.bounds()?);
        let scale = scale_for(page, SIDE as f32 / bounds.width().max(bounds.height()))?;
        let dimension = |v: f32| ((scale * v / 32.).round() as usize).clamp(1, SIDE / 32) * 32;
        let (w, h) = (dimension(bounds.width()), dimension(bounds.height()));
        let pix = render_crop(page, bounds, w, h)?;
        let mut input = vec![0f32; 3 * w * h];
        // Pinned PP-OCRv6 small detector uses BGR, CHW and ImageNet normalization.
        for (i, pixel) in pix.samples().chunks_exact(3).enumerate() {
            for c in 0..3 {
                input[c * w * h + i] = (f32::from(pixel[2 - c]) / 255. - [0.485, 0.456, 0.406][c])
                    / [0.229, 0.224, 0.225][c];
            }
        }
        let mut cache = crate::ai::cached_ocr()?;
        let detector = if let Some(model) = cache.detector.as_mut() {
            model
        } else {
            let dir = crate::ai::verified_root(Engine::Lines)?;
            cache.detector.insert(
                Session::builder()?
                    .with_intra_threads(4)?
                    .commit_from_file(dir.join("inference.onnx"))?,
            )
        };
        let output = detector.run(ort::inputs![Tensor::from_array(([1, 3, h, w], input))?])?;
        let (shape, scores) = output[0].try_extract_tensor::<f32>()?;
        ensure!(
            shape.len() == 4
                && shape[0] == 1
                && shape[1] == 1
                && shape[2] == h as i64
                && shape[3] == w as i64,
            "Invalid PP-OCRv6 detection map"
        );
        fields(scores, w, h, bounds)
    }

    pub(in crate::document) fn scan(
        &self,
        page: &PdfPage,
        result: &mut Page,
        native: usize,
        progress: impl Fn(usize, usize) -> Result<()>,
    ) -> Result<()> {
        let Ok(fields) = self.fields(page) else {
            result.warning = Some(Warning::Handwriting);
            return Ok(());
        };
        let original = result.glyphs.len();
        let mut incomplete = false;
        for (index, area) in fields.iter().copied().enumerate() {
            progress(index, fields.len())?;
            if covered(&result.glyphs[..native], area) {
                continue;
            }
            let Ok(mut line) = paddle::automatic(page, area, self.models) else {
                incomplete = true;
                continue;
            };
            let label = result.label_left_of(area);
            let fields = line.check(page, area, self.models.profile, &self.reader, &label);
            result.add_field(original, area, line, fields);
        }
        if incomplete {
            result.warning = Some(Warning::Handwriting);
        }
        Ok(())
    }
}

// Connected components of the DB probability map. Expand each shrunken text
// kernel by 1.4 * area / perimeter and map back to PDF points, not screen pixels.
fn fields(scores: &[f32], w: usize, h: usize, bounds: Rect) -> Result<Vec<Rect>> {
    let mut active: Vec<bool> = scores.iter().map(|&v| v > 0.2).collect();
    let mut stack = Vec::new();
    let mut boxes = Vec::new();
    for seed in 0..scores.len() {
        if !active[seed] {
            continue;
        }
        active[seed] = false;
        stack.push(seed);
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
        let (mut sum, mut count) = (0., 0);
        while let Some(i) = stack.pop() {
            let (x, y) = (i % w, i / w);
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x + 1);
            y1 = y1.max(y + 1);
            sum += scores[i];
            count += 1;
            for row in y.saturating_sub(1)..=(y + 1).min(h - 1) {
                for col in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                    let j = row * w + col;
                    if active[j] {
                        active[j] = false;
                        stack.push(j);
                    }
                }
            }
        }
        let (dx, dy) = ((x1 - x0) as f32, (y1 - y0) as f32);
        if dx < 4. || dy < 3. || sum < 0.45 * count as f32 {
            continue;
        }
        let margin = 0.7 * dx * dy / (dx + dy);
        let kernel = Rect::from_min_max(pos2(x0 as f32, y0 as f32), pos2(x1 as f32, y1 as f32));
        boxes.push(kernel.expand(margin));
        ensure!(boxes.len() <= 3000, "Too many text regions");
    }
    // A name can be split into multiple kernels. Join nearby words on the
    // same baseline but leave separate columns and adjacent rows alone.
    boxes.sort_by(|a, b| a.left().total_cmp(&b.left()));
    let mut rows: Vec<Rect> = vec![];
    for area in boxes {
        if let Some(row) = rows.iter_mut().find(|r| {
            let height = area.height().min(r.height());
            (r.center().y - area.center().y).abs() < 0.35 * height
                && area.left() - r.right() < height
                && area.height().max(r.height()) < 2. * height
        }) {
            *row = row.union(area);
        } else {
            rows.push(area);
        }
    }
    ensure!(rows.len() <= MAX_FIELDS, "Too many text lines");
    rows.sort_by(|a, b| {
        a.top()
            .total_cmp(&b.top())
            .then_with(|| a.left().total_cmp(&b.left()))
    });
    let map = |p: Pos2| {
        bounds.min
            + eframe::egui::vec2(
                p.x * bounds.width() / w as f32,
                p.y * bounds.height() / h as f32,
            )
    };
    Ok(rows
        .into_iter()
        .map(|r| Rect::from_min_max(map(r.min), map(r.max)).intersect(bounds))
        .collect())
}

// Check horizontal coverage, not just the presence of a printed label at
// one end of a field. Do not let a label suppress the adjacent handwriting.
fn covered(glyphs: &[(usize, usize, usize, Rect)], area: Rect) -> bool {
    let mut spans: Vec<_> = glyphs
        .iter()
        .map(|g| g.3)
        .filter(|r| area.contains(r.center()))
        .map(|r| r.intersect(area))
        .collect();
    spans.sort_by(|a, b| a.left().total_cmp(&b.left()));
    let mut right = area.left();
    let mut width = 0.;
    for span in spans {
        width += (span.right() - span.left().max(right)).max(0.);
        right = right.max(span.right());
    }
    width >= 0.75 * area.width()
}

fn key(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

impl Page {
    // A printed form label is often a different detector region, or comes
    // from the native text layer. Use only a nearby label on this baseline.
    fn label_left_of(&self, area: Rect) -> String {
        let mut left: Vec<_> = self
            .glyphs
            .iter()
            .filter(|g| {
                let r = g.3;
                r.right() <= area.left() + 0.1 * area.height()
                    && area.left() - r.right() <= 12. * area.height()
                    && (r.center().y - area.center().y).abs() <= 0.45 * area.height()
            })
            .collect();
        left.sort_by(|a, b| a.3.left().total_cmp(&b.3.left()));
        let mut label = String::new();
        let mut end = None;
        for g in left {
            if end.is_some_and(|last| last != g.0) {
                label.push(' ');
            }
            label.push_str(&self.text[g.0..g.1]);
            end = Some(g.1);
        }
        label
    }

    fn add_field(
        &mut self,
        original: usize,
        area: Rect,
        line: paddle::Line,
        mut fields: Vec<checks::Field>,
    ) {
        let text = &line.text;
        let existing: String = self.glyphs[..original]
            .iter()
            .filter(|g| area.contains(g.3.center()))
            .map(|g| &self.text[g.0..g.1])
            .collect();
        if key(text) == key(&existing) {
            if fields.is_empty() {
                return;
            }
            // Reuse the OCR positions when the two engines read the same field.
            let mut matched = self.glyphs[..original]
                .iter()
                .filter(|g| area.contains(g.3.center()));
            if let Some(first) = matched.next() {
                let last = matched.next_back().unwrap_or(first);
                let span = first.0..last.1;
                if key(&self.text[span.clone()]) == key(text) {
                    let exact = self.text[span.clone()].eq_ignore_ascii_case(text);
                    for mut field in fields {
                        field.span = if exact {
                            field.span.start + span.start..field.span.end + span.start
                        } else {
                            span.clone()
                        };
                        if field.flag.is_some() {
                            self.ink_readers.push((field.span.clone(), line.reader));
                        }
                        self.fields.push(field);
                    }
                    return;
                }
            }
        }
        if !self.text.is_empty() {
            self.text.push('\n');
        }
        let offset = self.text.len();
        for field in &mut fields {
            field.span.start += offset;
            field.span.end += offset;
        }
        self.fields.extend(fields);
        self.ink_readers
            .push((offset..offset + text.len(), line.reader));
        self.handwriting_start.get_or_insert(offset);
        self.text.push_str(text);
        let row = self.glyphs.last().map_or(0, |g| g.2 + 1);
        for (start, end, r) in line.words {
            self.glyphs.push((offset + start, offset + end, row, r));
        }
        self.ocr = true;
        if matches!(self.warning, Some(Warning::Empty | Warning::TextOnly)) {
            self.warning = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::Handwriting;

    #[test]
    fn detector_maps_rows_to_offset_page_and_keeps_columns_separate() -> Result<()> {
        let bounds = Rect::from_min_max(pos2(10., 20.), pos2(210., 140.));
        let mut scores = vec![0.; 100 * 60];
        for (x, y) in [(0, 0), (24, 0), (70, 0), (0, 40)] {
            for j in y..y + 6 {
                scores[j * 100 + x..j * 100 + x + 16].fill(0.9);
            }
        }
        scores[5999] = 0.99;
        let regions = fields(&scores, 100, 60, bounds)?;
        assert_eq!(regions.len(), 3);
        assert_eq!(regions[0].min, bounds.min);
        assert!(regions[0].contains(pos2(80., 26.)));
        assert!(regions[1].contains(pos2(165., 26.)));
        assert!(regions[2].contains(pos2(30., 106.)));
        assert!(regions.iter().all(|r| bounds.contains_rect(*r)));
        Ok(())
    }

    #[test]
    fn keep_distinct_locations_and_corrected_values_searchable() -> Result<()> {
        let first = Rect::from_min_max(pos2(10., 12.), pos2(80., 30.));
        let next = first.translate(eframe::egui::vec2(0., 40.));
        let mut page = Page {
            text: "Joë  de Boer".into(),
            glyphs: vec![(0, 13, 0, first)],
            ..Default::default()
        };
        let line = |r| paddle::Line {
            reader: Reader::Ink {
                profile: Some(Profile::Balanced),
                trocr: false,
                glm: false,
            },
            text: "JOË DE BOER".into(),
            score: 1.,
            raw: None,
            words: vec![(0, 12, r)],
        };
        assert!(covered(&page.glyphs, first));
        assert!(!covered(
            &page.glyphs,
            first.union(first.translate(eframe::egui::vec2(90., 0.)))
        ));
        page.add_field(1, first, line(first), vec![]);
        assert!(page.handwriting_start.is_none());
        page.add_field(1, next, line(next), vec![]);
        let review = Review {
            source: Source::Pdf(Arc::new(vec![])),
            pages: Arc::new(vec![page]),
            marks: vec![],
        };
        let found = review.find_all(&search_pattern("Joë de Boer", true)?);
        assert_eq!(found.len(), 2);
        assert_eq!(found[1].boxes, [next]);
        Ok(())
    }

    #[test]
    fn page_scans_require_detector_and_multilingual_reader() {
        for lines in [true, false] {
            for paddle in [true, false] {
                for trocr in [true, false] {
                    let models = Handwriting {
                        profile: crate::ai::Profile::Balanced,
                        lines,
                        paddle,
                        trocr,
                    };
                    assert_eq!(models.automatic(), lines && paddle);
                    assert_eq!(models.enabled(), trocr || paddle);
                }
            }
        }
    }

    #[test]
    #[ignore = "Requires PP-OCRv6 reader and detector, TrOCR, both PII models and REDACT_HANDWRITING_SAMPLE"]
    fn automatic_handwriting_pdf() -> Result<()> {
        let (bytes, _) = example_pdf()?;
        let mut doc = PdfDocument::from_bytes(&bytes)?;
        let mut page = doc.load_pdf_page(0)?;
        let (f, _, _) = page.insert_font(&mut doc, &InsertFontOptions::new("Helvetica"))?;
        page.insert_contents(
            &mut doc,
            format!("BT {f} 12 Tf 35 560 Td (Contact test@example.org) Tj ET").as_bytes(),
            true,
        )?;
        let mut mixed = vec![];
        doc.write_to(&mut mixed)?;
        let source = Source::Pdf(Arc::new(mixed));
        let mut cfg = Settings {
            ai: true,
            wiki: true,
            handwriting: Handwriting {
                profile: crate::ai::Profile::Balanced,
                lines: false,
                paddle: true,
                trocr: true,
            },
            ..Default::default()
        };
        let baseline = Review::analyze(source.clone(), &cfg, false, |_, _| Ok(()))?;
        assert!(!baseline.pages[0].text.contains("Brown"));
        cfg.handwriting.lines = true;
        let scan = Review::analyze(Source::Pdf(Arc::new(bytes)), &cfg, false, |_, _| Ok(()))?;
        let name = scan
            .marks
            .iter()
            .find(|m| m.hit.kind == "PERSON" && m.value == "Brown")
            .context("Missing name on image-only page")?;
        assert!(name.boxes[0].contains(pos2(144., 98.)));
        assert!(!name.boxes[0].contains(pos2(230., 98.)));
        let mut review = Review::analyze(source, &cfg, false, |_, _| Ok(()))?;
        assert_eq!(
            review
                .marks
                .iter()
                .filter(|m| m.value == "test@example.org")
                .count(),
            1
        );
        let matches = review.find_all(&search_pattern("Brown", true)?);
        assert_eq!(matches.len(), 1);
        let index = review
            .marks
            .iter()
            .position(|m| m.hit.kind == "PERSON" && m.value == "Brown")
            .context("Missing handwritten name")?;
        let area = review.marks[index].boxes[0];
        assert_eq!(matches[0].boxes, [area]);
        assert!(area.contains(pos2(92., 80.)) && area.contains(pos2(144., 98.)));
        assert!(!area.contains(pos2(54., 88.)));
        let mut edit = TextSelection::new(&review, index).unwrap();
        assert_eq!(edit.transcription.as_deref(), Some("Brown"));
        edit.transcription = Some("Browne".into());
        edit.apply(&mut review)?;
        assert_eq!(review.marks[index].boxes, [area]);
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("export.pdf");
        review.export(&path, false, |_, _| Ok(()))?;
        let (image, bounds) = render(&std::fs::read(path)?, 0)?;
        let scale = image.width() as f32 / bounds.width();
        for x in (92. * scale) as usize..(144. * scale) as usize {
            for y in (80. * scale) as usize..(98. * scale) as usize {
                assert_eq!(image[(x, y)], eframe::egui::Color32::BLACK);
            }
        }
        Ok(())
    }
}
