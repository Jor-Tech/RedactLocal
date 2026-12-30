use super::*;
const REVIEW_ORANGE: Color32 = Color32::from_rgb(234, 107, 12);
const REVIEW_TEXT: Color32 = Color32::from_rgb(157, 65, 5);
const REVIEW_BG: Color32 = Color32::from_rgb(255, 243, 224);
pub(super) const SEARCH_HIT: Color32 = Color32::from_rgba_premultiplied(100, 87, 10, 100);
pub(super) const SEARCH_CURRENT: Color32 = Color32::from_rgba_premultiplied(125, 74, 13, 125);

pub(super) struct Search {
    kind: &'static str,
    whole_words: bool,
    pattern: Option<Result<regex::Regex>>,
    hits: Option<Vec<document::Occurrence>>,
    text_ranges: Vec<std::ops::Range<usize>>,
    current: usize,
    reveal: bool,
}
impl Default for Search {
    fn default() -> Self {
        Self {
            kind: "HANDMATIG",
            whole_words: false,
            pattern: None,
            hits: None,
            text_ranges: Vec::new(),
            current: 0,
            reveal: false,
        }
    }
}

fn category_label(kind: &str, automatic: bool) -> &str {
    if automatic && kind == "HANDMATIG" {
        tr("Zonder categorie", "Uncategorized")
    } else {
        category(kind)
    }
}
fn category_picker(ui: &mut Ui, id: &str, kind: &mut &'static str, automatic: bool) {
    ui.horizontal(|ui| {
        ui.label(muted(tr("Categorie", "Category")));
        ComboBox::from_id_salt(id)
            .width(180.)
            .height(260.)
            .selected_text(title(category_label(kind, automatic), 14., color(kind)))
            .show_ui(ui, |ui| {
                for option in std::iter::once("HANDMATIG").chain(detect::CATEGORIES.lines()) {
                    ui.selectable_value(kind, option, category_label(option, automatic));
                }
            });
    });
}

fn whole_words(ui: &mut Ui, enabled: &mut bool) -> Response {
    ui.checkbox(enabled, tr("Alleen hele woorden", "Whole words only"))
        .on_hover_text(tr(
            "‘Jan’ telt mee, ‘Jansen’ en ‘Jan2’ niet.",
            "Matches ‘Jan’, but skips ‘Jansen’ and ‘Jan2’.",
        ))
}

// egui cursors count characters, including newlines but not visual wraps.
// Keep the anchor in text coordinates so scrolling doesn't move the start.
fn dragged_chars(
    ui: &Ui,
    response: &Response,
    pos: Pos2,
    galley: &text::Galley,
) -> Option<text::CCursorRange> {
    let anchor = response.id.with("anchor");
    if response.drag_started()
        && let Some(origin) = ui.input(|i| i.pointer.press_origin())
    {
        ui.data_mut(|d| d.insert_temp(anchor, galley.cursor_from_pos(origin - pos)));
    }
    if !response.dragged() && !response.drag_stopped() {
        return None;
    }
    let from = ui.data(|d| d.get_temp::<text::CCursor>(anchor))?;
    let pointer = response.interact_pointer_pos()?;
    let visible = ui.clip_rect().intersect(response.rect);
    if !visible.is_positive() {
        return None;
    }
    let to = visible.clamp(pointer);
    if response.dragged() && (pointer.y < visible.top() || pointer.y > visible.bottom()) {
        ui.scroll_to_rect(Rect::from_center_size(to, vec2(1., 26.)), None);
    }
    ui.ctx().request_repaint();
    Some(text::CCursorRange::two(
        from,
        galley.cursor_from_pos(to - pos),
    ))
}

// A click targets the glyph under the pointer. A caret would snap the
// right half of the last letter to the next mark or the end of the line.
fn text_hit_at(r: &Review, galley: &text::Galley, point: Pos2) -> Option<usize> {
    let mut chars = 0;
    for row in &galley.rows {
        if row.rect().contains(point) {
            let column = row
                .glyphs
                .partition_point(|g| g.max_x() <= point.x - row.pos.x);
            row.glyphs.get(column)?;
            let byte = text_selection::text_cursor_state::byte_index_from_char_index(
                &r.pages[0].text,
                chars + column,
            );
            return r
                .marks
                .iter()
                .position(|m| m.on && (m.hit.start..m.hit.end).contains(&byte));
        }
        chars += row.char_count_including_newline();
    }
    None
}

fn paint_match(painter: &Painter, rect: Rect, current: bool) {
    if !painter.clip_rect().intersects(rect) {
        return;
    }
    if current {
        painter.rect(
            rect,
            3.,
            SEARCH_CURRENT,
            Stroke::new(2., Color32::from_rgb(183, 76, 0)),
            StrokeKind::Outside,
        );
    } else {
        painter.rect_filled(rect, 2., SEARCH_HIT);
    }
}

impl Search {
    fn paint_text_matches(&mut self, ui: &Ui, origin: Pos2, galley: &text::Galley) {
        if self.hits.is_none() || self.text_ranges.is_empty() {
            return;
        }
        let mut start = 0;
        let mut first = 0;
        for row in &galley.rows {
            let end = start + row.char_count_excluding_newline();
            while first < self.text_ranges.len() && self.text_ranges[first].end <= start {
                first += 1;
            }
            if first == self.text_ranges.len() {
                break;
            }
            let bounds = row.rect().translate(origin.to_vec2());
            if end > start && (self.reveal || ui.is_rect_visible(bounds)) {
                for (i, span) in self.text_ranges.iter().enumerate().skip(first) {
                    if span.start >= end {
                        break;
                    }
                    // A phrase may span several wrapped rows or a hard newline.
                    let mut rect = bounds.shrink2(vec2(0., 2.));
                    rect.min.x += row.x_offset(span.start.saturating_sub(start));
                    rect.max.x = bounds.left() + row.x_offset(span.end.min(end) - start);
                    let current = i == self.current;
                    if current && self.reveal {
                        ui.scroll_to_rect(rect.expand(6.), Some(Align::Center));
                        self.reveal = false;
                    }
                    paint_match(ui.painter(), rect, current);
                }
            }
            start += row.char_count_including_newline();
        }
    }

    fn refresh(&mut self, query: &str, review: &Review, changed: bool) {
        if query.trim().is_empty() {
            *self = Self::default();
            return;
        }
        if changed || self.pattern.is_none() {
            self.current = 0;
            self.reveal = true;
            self.pattern = Some(document::search_pattern(query, self.whole_words));
            self.hits = None;
            self.text_ranges.clear();
        }
        if self.hits.is_none()
            && let Some(Ok(pattern)) = &self.pattern
        {
            let hits = review.find_all(pattern);
            self.current = self.current.min(hits.len().saturating_sub(1));
            self.reveal &= !hits.is_empty();
            if !review.source.is_paged() {
                // Regex offsets are bytes, egui rows count Unicode characters.
                // Convert in one pass per search, independently of line wrapping.
                let s = &review.pages[0].text;
                let (mut byte, mut chars) = (0, 0);
                self.text_ranges.clear();
                for hit in &hits {
                    let start = chars + s[byte..hit.range.start].chars().count();
                    chars = start + s[hit.range.clone()].chars().count();
                    byte = hit.range.end;
                    self.text_ranges.push(start..chars);
                }
            }
            self.hits = Some(hits);
        }
    }
}

impl App {
    fn sidebar_search(&mut self, ui: &mut Ui, r: &mut Review) {
        let id = Id::new("sidebar-query");
        let mut step = 0;
        if ui.is_enabled()
            && ui.memory(|m| m.has_focus(id) || m.had_focus_last_frame(id))
            && !self.query.is_empty()
        {
            ui.input_mut(|input| {
                if input.consume_key(Modifiers::NONE, Key::Escape) {
                    self.clear_search();
                } else if input.consume_key(Modifiers::NONE, Key::ArrowUp)
                    || input.consume_key(Modifiers::SHIFT, Key::Enter)
                {
                    step = -1;
                } else if input.consume_key(Modifiers::NONE, Key::ArrowDown)
                    || input.consume_key(Modifiers::NONE, Key::Enter)
                {
                    step = 1;
                }
            });
        }
        let input = ui.add(
            TextEdit::singleline(&mut self.query)
                .id(id)
                .desired_width(f32::INFINITY)
                .margin(8)
                .hint_text(tr("Zoek of voeg tekst toe", "Find or add text")),
        );
        self.search.refresh(&self.query, r, input.changed());
        if self.search.pattern.is_none() {
            return;
        }
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 4.;
            category_picker(ui, "search-category", &mut self.search.kind, false);
            ui.horizontal(|ui| {
                if whole_words(ui, &mut self.search.whole_words).changed() {
                    self.search.refresh(&self.query, r, true);
                }
                if let Some(hits) = &self.search.hits {
                    let n = hits.len();
                    let noun = if n == 1 {
                        tr("vindplaats", "match")
                    } else {
                        tr("vindplaatsen", "matches")
                    };
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(title(
                            format!("{n} {noun}"),
                            14.,
                            if n == 0 { SUB } else { TEAL },
                        ))
                        .on_hover_text(tr(
                            "In het hele document, inclusief bestaande markeringen.",
                            "Across the document, including existing highlights.",
                        ));
                    });
                }
            });
        });
        self.navigate_search(ui, step, r.source.is_paged());
        if self.search.pattern.is_none() {
            return;
        }
        let current = self
            .search
            .hits
            .as_ref()
            .and_then(|hits| hits.get(self.search.current))
            .filter(|hit| !self.hide && hit.page == self.page);
        let covered = current.is_some_and(|hit| !r.can_add_hit(hit, self.search.kind));
        let mut add_all = false;
        let mut add_one = false;
        ui.columns(2, |cols| {
            let width = cols[0].available_width();
            let label = if covered {
                tr("Gemarkeerd", "Highlighted")
            } else {
                tr("+  Deze", "+  This")
            };
            add_one = cols[0]
                .add_enabled(
                    current.is_some() && !covered,
                    Button::new(title(label, 14., WHITE))
                        .min_size(vec2(width, 35.))
                        .fill(TEAL)
                        .corner_radius(8),
                )
                .on_hover_text(tr(
                    "Markeer de oranje vindplaats en ga naar de volgende ongemarkeerde vindplaats",
                    "Highlight the orange match and jump to the next unmarked match",
                ))
                .clicked();
            add_all = self.add_all_button(&mut cols[1]);
        });
        if add_one && let Some(hit) = current.cloned() {
            // Adding an existing search occurrence leaves the search results valid.
            self.record_undo(r);
            r.add_matches(vec![hit], self.search.kind);
            if let Some(hits) = &self.search.hits
                && let Some(next) = r.next_unmarked_hit(hits, self.search.current)
            {
                self.search.current = next;
                self.search.reveal = true;
                self.page = hits[next].page;
                self.selected = None;
            }
            self.origin_filter = OriginFilter::All;
            if self.filter != self.search.kind {
                self.filter.clear();
            }
            ui.memory_mut(|m| m.request_focus(id));
        }
        if let Some(Err(e)) = &self.search.pattern {
            ui.colored_label(ui.visuals().error_fg_color, e.to_string());
        }
        if add_all
            && let Some(hits) = self.search.hits.take()
            && !hits.is_empty()
        {
            self.snapshot(r);
            let kind = self.search.kind;
            r.add_matches(hits, kind);
            self.show_category(kind);
        }
    }

    fn add_all_button(&self, ui: &mut Ui) -> bool {
        let enabled = self
            .search
            .hits
            .as_ref()
            .is_some_and(|hits| !hits.is_empty());
        ui.add_enabled(
            enabled,
            Button::new(title(tr("+  Alle", "+  All"), 14., INK))
                .min_size(vec2(ui.available_width(), 35.))
                .fill(WHITE)
                .corner_radius(8),
        )
        .on_hover_text(tr(
            "Markeer alle vindplaatsen in de brontekst",
            "Highlight all occurrences in the source text",
        ))
        .clicked()
    }

    fn navigate_search(&mut self, ui: &mut Ui, mut step: i32, pdf: bool) {
        let Some(hits) = &self.search.hits else {
            return;
        };
        let n = hits.len();
        if n == 0 {
            return;
        }
        let mut clear = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.;
            for (delta, icon, tip) in [
                (
                    -1,
                    "\u{f106}",
                    tr("Vorige vindplaats (↑)", "Previous match (↑)"),
                ),
                (
                    1,
                    "\u{f107}",
                    tr("Volgende vindplaats (↓)", "Next match (↓)"),
                ),
            ] {
                if ui
                    .add(Button::new(icon).min_size(vec2(32., 28.)))
                    .on_hover_text(tip)
                    .clicked()
                {
                    step = delta;
                }
            }
            if step != 0 {
                self.search.current =
                    (self.search.current as i64 + i64::from(step)).rem_euclid(n as i64) as usize;
                self.search.reveal = true;
            }
            let hit = &hits[self.search.current];
            if self.search.reveal {
                self.page = hit.page;
                self.selected = None;
            }
            ui.add_space(4.);
            let mut position = format!("{} {} {n}", self.search.current + 1, tr("van", "of"));
            if pdf {
                position.push_str(&format!("   ·   p. {}", hit.page + 1));
            }
            ui.label(title(position, 14., INK));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                clear = ui
                    .small_button("\u{f00d}")
                    .on_hover_text(tr("Zoekopdracht wissen", "Clear search"))
                    .clicked();
            });
        });
        if clear {
            self.clear_search();
        }
    }

    fn clear_search(&mut self) {
        self.query.clear();
        self.search = Search::default();
    }

    fn remove_marks(&mut self, r: &mut Review, indices: &[usize]) {
        self.snapshot(r);
        self.selected = self
            .selected
            .and_then(|selected| match indices.binary_search(&selected) {
                Ok(_) => None,
                Err(before) => Some(selected - before),
            });
        let mut i = 0;
        let mut pending = indices.iter().copied().peekable();
        r.marks.retain(|_| {
            let keep = pending.next_if_eq(&i).is_none();
            i += 1;
            keep
        });
        self.drag = None;
        if !r.marks.iter().any(|m| m.hit.kind == self.filter) {
            self.filter.clear();
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum PdfTool {
    #[default]
    Box,
    Text,
    Handwriting,
}

impl PdfTool {
    fn for_mark(m: &Mark) -> Self {
        if m.origin.is_box() {
            Self::Box
        } else if m.origin.ink() {
            Self::Handwriting
        } else {
            Self::Text
        }
    }
    fn icon(self) -> &'static str {
        match self {
            Self::Box => "\u{f096}",
            Self::Text => "\u{f246}",
            Self::Handwriting => "\u{f040}",
        }
    }
}

#[derive(Default, PartialEq, Eq, Clone, Copy)]
pub(super) enum OriginFilter {
    #[default]
    All,
    Auto,
    Manual,
    Text,
    Ink,
    Boxes,
    Review,
}
impl OriginFilter {
    fn label(self) -> &'static str {
        match self {
            Self::All => tr("Alle typen", "All types"),
            Self::Auto => tr("Automatisch gedetecteerd", "Automatically detected"),
            Self::Manual => tr("Handmatig toegevoegd", "Manually added"),
            Self::Text => tr("Alleen tekst", "Text only"),
            Self::Ink => tr("Alleen handschrift", "Handwriting only"),
            Self::Boxes => tr("Alleen tekenvlakken", "Drawn boxes only"),
            Self::Review => tr("Handmatig controleren", "Needs review"),
        }
    }
    fn matches(self, m: &Mark) -> bool {
        let auto = m.origin.method == document::Method::Automatic;
        match self {
            Self::All => true,
            Self::Auto => auto,
            Self::Manual => !auto,
            Self::Ink => m.origin.ink(),
            Self::Boxes => m.origin.is_box(),
            Self::Text => PdfTool::for_mark(m) == PdfTool::Text,
            Self::Review => m.check.is_some(),
        }
    }
}

pub struct Drag {
    start: Pos2,
    target: Option<(usize, usize, Rect, bool)>,
}
impl App {
    fn select_mark(&mut self, r: &Review, index: usize) {
        let m = &r.marks[index];
        self.selected = Some(index);
        self.page = m.page;
        if r.source.is_paged() {
            self.pdf_tool = PdfTool::for_mark(m);
        }
        if !self.matches(m) {
            self.show_category(m.hit.kind);
        }
    }

    fn record_undo(&mut self, r: &Review) {
        if self.undo.len() >= 40 {
            self.undo.remove(0);
        }
        self.undo.push((r.marks.clone(), self.cfg.allowed.clone()));
        self.redo.clear();
        self.copy_notice = None;
    }
    pub(super) fn snapshot(&mut self, r: &Review) {
        self.record_undo(r);
        // A review change may add or remove a region with its own OCR text.
        self.search.hits = None;
    }
    pub(super) fn history(&mut self, r: &mut Review, back: bool) {
        let (from, to) = if back {
            (&mut self.undo, &mut self.redo)
        } else {
            (&mut self.redo, &mut self.undo)
        };
        if let Some((old, allowed)) = from.pop() {
            self.copy_notice = None;
            to.push((
                std::mem::replace(&mut r.marks, old),
                std::mem::replace(&mut self.cfg.allowed, allowed),
            ));
            self.search.hits = None;
            self.selected = None
        }
    }
    fn toggle_exception(&mut self, r: &mut Review, value: &str) {
        let key = detect::value_key(value);
        let restore = self.cfg.allowed_keys().contains(&key);
        self.snapshot(r);
        if restore {
            self.cfg.allowed = self
                .cfg
                .allowed
                .lines()
                .filter(|line| detect::value_key(line) != key)
                .collect::<Vec<_>>()
                .join("\n");
        } else {
            if !self.cfg.allowed.is_empty() && !self.cfg.allowed.ends_with('\n') {
                self.cfg.allowed.push('\n');
            }
            self.cfg.allowed.push_str(value.trim());
        }
        // Rectangles can contain unrelated material such as signatures.
        for mark in &mut r.marks {
            if !mark.drawn && detect::value_key(&mark.value) == key {
                mark.on = restore;
            }
        }
    }

    fn confirm_delete(&mut self, ctx: &Context, r: &mut Review, index: usize) {
        let Some(m) = r.marks.get(index) else {
            self.pending_delete = None;
            return;
        };
        let key = detect::value_key(&m.value);
        let matching: Vec<_> = if m.drawn || key.is_empty() {
            vec![index]
        } else {
            r.marks
                .iter()
                .enumerate()
                .filter(|(_, other)| !other.drawn && detect::value_key(&other.value) == key)
                .map(|(i, _)| i)
                .collect()
        };
        let prompt = Modal::new(Id::new("delete-mark")).show(ctx, |ui| {
            ui.set_width(368.);
            ui.label(title(
                tr("Markering verwijderen?", "Delete highlight?"),
                20.,
                INK,
            ));
            let kind = if m.drawn {
                tr("Getekend vlak", "Drawn box")
            } else {
                category(m.hit.kind)
            };
            let mut description = kind.to_owned();
            if r.source.is_paged() {
                description.push_str(&format!("   ·   p. {}", m.page + 1));
            }
            if !self.hide && !m.value.is_empty() {
                description.push_str("   ·   ");
                description.push_str(&m.value.replace('\n', " "));
            }
            ui.add(Label::new(title(description, 15., TEAL)).truncate());
            if matching.len() > 1 {
                ui.radio_value(
                    &mut self.delete_all,
                    false,
                    tr("Alleen deze markering", "Only this highlight"),
                );
                ui.radio_value(
                    &mut self.delete_all,
                    true,
                    format!(
                        "{} ({})",
                        tr(
                            "Alle markeringen van deze tekst",
                            "All highlights of this text"
                        ),
                        matching.len()
                    ),
                );
                if self.delete_all {
                    ui.label(muted(tr(
                        "Dit geldt voor alle categorieën, ook voor uitgevinkte markeringen.",
                        "Includes unchecked highlights and other categories.",
                    )));
                }
            }
            ui.label(tr(
                "Na verwijderen kan de inhoud zichtbaar zijn bij export.",
                "After removal, the content may be visible on export.",
            ));
            ui.add_space(5.);
            ui.horizontal(|ui| {
                let cancel = button(ui, tr("Annuleren", "Cancel"), false).clicked();
                let remove = destructive_button(ui, tr("Verwijderen", "Delete")).clicked();
                (cancel, remove)
            })
            .inner
        });
        let (cancel, remove) = prompt.inner;
        if remove {
            if self.delete_all {
                self.remove_marks(r, &matching);
            } else {
                self.remove_marks(r, &[index]);
            }
        }
        if cancel || remove || prompt.should_close() {
            self.pending_delete = None;
            self.delete_all = false;
        }
    }

    fn selection_editor(&mut self, ui: &mut Ui, review: &mut Review) {
        let edit = self.edit.as_mut().unwrap();
        let adding = edit.pending.is_some();
        let mark = edit
            .pending
            .as_ref()
            .unwrap_or_else(|| &review.marks[edit.index]);
        let fragment = mark.fragment.clone();
        let page = fragment.as_deref().unwrap_or(&review.pages[mark.page]);
        let previous = mark.hit.kind;
        let drawn = mark.drawn;
        let origin_page = mark.page;
        let checking = mark.check.is_some();
        ui.spacing_mut().item_spacing.y = 6.;
        ui.horizontal(|ui| {
            ui.label(title(PdfTool::for_mark(mark).icon(), 17., TEAL));
            ui.label(title(mark.origin.heading(adding), 18., INK));
        });
        let detail = mark.origin.description();
        ui.label(muted(if review.source.is_paged() {
            format!("p. {} · {detail}", mark.page + 1)
        } else {
            detail
        }));
        if let Some(flag) = &mark.check {
            Frame::new()
                .fill(REVIEW_BG)
                .corner_radius(8)
                .inner_margin(9)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(title(
                        tr("Handmatig controleren", "Review handwriting"),
                        15.,
                        REVIEW_TEXT,
                    ));
                    ui.label(flag.message());
                    if flag.unavailable {
                        ui.label(muted(tr(
                            "Geen tweede lezing beschikbaar.",
                            "Second reading unavailable.",
                        )));
                    }
                });
        }
        category_picker(
            ui,
            "selection_category",
            &mut edit.kind,
            mark.origin.method == document::Method::Automatic,
        );
        let valid = if let Some(text) = &mut edit.transcription {
            if !checking {
                ui.label(title(
                    tr("Handschrift controleren", "Check handwriting"),
                    16.,
                    INK,
                ));
            }
            ui.label(muted(tr(
                "Vergelijk de tekst met de scan. Het hele vlak blijft afgedekt, ook na een correctie.",
                "Compare the text with the scan. The entire box stays covered after a correction.",
            )));
            let response = ui.add(
                TextEdit::singleline(text)
                    .desired_width(f32::INFINITY)
                    .margin(8),
            );
            if ui
                .data_mut(|d| d.remove_temp::<bool>(Id::new("focus_edge")))
                .is_some()
            {
                response.request_focus();
            }
            if let Some(other) = mark.check.as_ref().and_then(|f| f.alternative.as_ref()) {
                // Decide which buttons to show before mutating the draft.
                let current = text.clone();
                for (name, reading) in [("GLM-OCR", other), ("PP-OCRv6", &mark.value)] {
                    if reading != &current {
                        ui.label(title(name, 14., INK));
                        ui.add(Label::new(reading).truncate())
                            .on_hover_text(reading);
                        if ui
                            .link(tr("Deze lezing gebruiken", "Use this reading"))
                            .clicked()
                        {
                            text.clone_from(reading);
                        }
                    }
                }
            }
            if let Some(raw) = &page.raw_reading
                && raw != text
            {
                ui.label(muted(tr(
                    "Eerste lezing zonder correctie",
                    "Original reading before correction",
                )));
                ui.add(Label::new(raw).truncate()).on_hover_text(raw);
                if ui
                    .link(tr("Oorspronkelijke tekst gebruiken", "Use original text"))
                    .clicked()
                {
                    text.clone_from(raw);
                }
            }
            !text.trim().is_empty()
        } else {
            Self::adjust_range(ui, review, edit, page, drawn)
        };
        let mut count = 1;
        let mut valid = valid;
        if edit.transcription.is_some() {
            ui.separator();
            ui.checkbox(&mut edit.all, tr("Alle vindplaatsen", "All occurrences"));
            if edit.all {
                ui.indent("handwritten-options",|ui|{
                    whole_words(ui,&mut edit.whole_words);
                    ui.checkbox(&mut edit.printed,tr("Ook gedrukte tekst meenemen","Include printed text"));
                    ui.checkbox(&mut edit.similar,tr("Vergelijkbare schrijfwijzen zoeken","Find similar spellings"))
                        .on_hover_text(tr("Vergelijk hele woorden met één of twee afwijkende tekens. Alleen aangevinkte voorstellen worden meegenomen.","Compare whole words with one or two character differences. Only checked suggestions will be included."));
                });
            }
            if let Err(e) = edit.occurrence_count(review) {
                if valid {
                    ui.colored_label(ui.visuals().error_fg_color, e.to_string());
                }
                valid = false;
            }
            if edit.all && valid {
                let mut preview = None;
                if edit.similar {
                    let short = edit.transcription.as_deref().is_none_or(|s| {
                        !(5..=64).contains(&detect::value_key(s).chars().count())
                            || s.split_whitespace().count() > 8
                    });
                    let options = edit.suggestions();
                    if short {
                        ui.label(muted(tr(
                            "Gebruik 5–64 tekens en maximaal 8 woorden.",
                            "Use 5–64 characters and up to 8 words.",
                        )));
                    } else if options.is_empty() {
                        ui.label(muted(tr(
                            "Geen vergelijkbare schrijfwijzen.",
                            "No similar spellings.",
                        )));
                    } else {
                        Frame::new()
                            .fill(REVIEW_BG)
                            .corner_radius(8)
                            .inner_margin(8)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(title(
                                    format!(
                                        "{} · {}",
                                        options.len(),
                                        tr("Mogelijke overeenkomsten", "Possible matches")
                                    ),
                                    14.,
                                    REVIEW_TEXT,
                                ));
                                ui.label(muted(tr(
                                    "Vink alleen juiste voorstellen aan.",
                                    "Check only the correct suggestions.",
                                )));
                                ScrollArea::vertical()
                                    .id_salt("variants")
                                    .max_height(122.)
                                    .show(ui, |ui| {
                                        for option in options {
                                            let hit = &option.hit;
                                            ui.horizontal(|ui| {
                                                ui.checkbox(&mut option.selected, "");
                                                let value = hit.text(review);
                                                let label =
                                                    format!("p. {} · {}", hit.page + 1, value);
                                                if ui
                                                    .add(
                                                        Label::new(title(label, 14., REVIEW_TEXT))
                                                            .truncate()
                                                            .sense(Sense::click()),
                                                    )
                                                    .on_hover_text(format!(
                                                        "{}\n{}",
                                                        value,
                                                        tr("Toon in de PDF", "Show in PDF")
                                                    ))
                                                    .on_hover_cursor(CursorIcon::PointingHand)
                                                    .clicked()
                                                {
                                                    preview = Some(hit.clone());
                                                }
                                            });
                                        }
                                    });
                            });
                    }
                }
                if let Some(hit) = preview {
                    edit.preview = Some(hit);
                    ui.data_mut(|d| d.insert_temp(Id::new("preview_scroll"), true));
                }
                let (ink, printed, pages) = edit.breakdown(review);
                count = ink + printed;
                ui.label(title(
                    format!(
                        "{} {} · {} {}",
                        count,
                        if count == 1 {
                            tr("vindplaats", "match")
                        } else {
                            tr("vindplaatsen", "matches")
                        },
                        pages,
                        if pages == 1 {
                            tr("pagina", "page")
                        } else {
                            tr("pagina’s", "pages")
                        }
                    ),
                    15.,
                    TEAL,
                ));
                ui.label(muted(format!(
                    "{ink} {} · {printed} {}",
                    tr("handgeschreven", "handwritten"),
                    tr("gedrukt", "printed")
                )));
            } else {
                edit.preview = None;
            }
            if edit.preview.is_some()
                && ui
                    .link(tr("Terug naar selectie", "Back to selection"))
                    .clicked()
            {
                edit.preview = None;
                ui.data_mut(|d| d.insert_temp(Id::new("reveal"), true));
            }
            self.page = edit.preview.as_ref().map_or(origin_page, |hit| hit.page);
        }
        let mut cancel =
            ui.is_enabled() && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        let mut apply = false;
        let apply_label = if count > 1 {
            if crate::i18n::english() {
                format!("Highlight {count}")
            } else {
                format!("{count} markeren")
            }
        } else if adding {
            tr("Toevoegen", "Add").to_owned()
        } else if checking {
            tr("Bevestigen", "Confirm").to_owned()
        } else {
            tr("Toepassen", "Apply").to_owned()
        };
        ui.horizontal(|ui| {
            apply = ui
                .add_enabled_ui(valid, |ui| button(ui, &apply_label, true).clicked())
                .inner;
            cancel |= button(ui, tr("Annuleren", "Cancel"), false).clicked();
        });
        if cancel {
            self.page = edit
                .pending
                .as_ref()
                .unwrap_or_else(|| &review.marks[edit.index])
                .page;
            self.edit = None;
        } else if apply {
            self.snapshot(review);
            let edit = self.edit.take().unwrap();
            let kind = edit.kind;
            let show = adding || edit.all || kind != previous;
            let reviewing = self.origin_filter == OriginFilter::Review && checking;
            match edit.apply(review) {
                Ok(index) => self.select_mark(review, index),
                Err(e) => {
                    self.error = e.to_string();
                    return;
                }
            }
            if show {
                self.show_category(kind);
            }
            if reviewing {
                self.origin_filter = OriginFilter::Review;
            }
            ui.data_mut(|d| {
                d.insert_temp(Id::new("scroll"), true);
                d.insert_temp(Id::new("reveal"), true);
            });
        }
    }

    fn adjust_range(
        ui: &mut Ui,
        review: &Review,
        edit: &mut document::TextSelection,
        page: &document::Page,
        drawn: bool,
    ) -> bool {
        ui.label(muted(tr(
            "Sleep of gebruik de pijlen om de selectie aan te passen.",
            "Drag or use the arrows to adjust the selection.",
        )));
        if drawn {
            ui.label(muted(tr(
                "Na toepassen wordt alleen de geselecteerde tekst gelakt.",
                "Applying replaces the box with the selected text only.",
            )));
        }
        if edit.word_level(page) {
            ui.label(muted(tr(
                "Bij OCR selecteer je hele woorden.",
                "OCR selects whole words.",
            )));
        }
        let max_height = (ui.available_height() - 245.).max(60.);
        Frame::new()
            .fill(BG)
            .corner_radius(8)
            .inner_margin(10)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ScrollArea::vertical()
                    .id_salt(("adjust", edit.index))
                    .animated(false)
                    .max_height(max_height)
                    .show(ui, |ui| {
                        let mut job = egui::text::LayoutJob::default();
                        let parts = edit.parts(page);
                        for (i, part) in parts.iter().enumerate() {
                            job.append(
                                part,
                                0.,
                                TextFormat {
                                    font_id: FontId::proportional(17.),
                                    line_height: Some(26.),
                                    background: if i == 1 { TEAL } else { Color32::TRANSPARENT },
                                    color: if i == 1 { WHITE } else { SUB },
                                    ..Default::default()
                                },
                            );
                        }
                        let (pos, galley, response) = Label::new(job)
                            .wrap()
                            .selectable(false)
                            .sense(Sense::click_and_drag())
                            .layout_in_ui(ui);
                        ui.painter().galley(pos, galley.clone(), INK);
                        // Centre the original hit, then follow whichever edge
                        // the user adjusts. Free scrolling stays independent.
                        if let Some(start) =
                            ui.data_mut(|d| d.remove_temp::<bool>(Id::new("focus_edge")))
                        {
                            let n = parts[0].chars().count()
                                + if start {
                                    0
                                } else {
                                    parts[1].chars().count().saturating_sub(1)
                                };
                            let edge = galley
                                .pos_from_cursor(text::CCursor::new(n))
                                .translate(pos.to_vec2());
                            if !ui.clip_rect().contains_rect(edge) {
                                ui.scroll_to_rect(edge, Some(Align::Center));
                            }
                        }
                        let response = response.on_hover_cursor(CursorIcon::Text);
                        if let Some(range) = dragged_chars(ui, &response, pos, &galley) {
                            edit.select(page, range.as_sorted_char_range());
                            ui.data_mut(|d| {
                                d.insert_temp(
                                    Id::new("selection_edge"),
                                    range.primary.index < range.secondary.index,
                                )
                            });
                        }
                    });
            });
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.;
            for (start, label) in [(true, tr("Begin", "Start")), (false, tr("Einde", "End"))] {
                if !start {
                    ui.add_space(10.);
                }
                ui.label(muted(label));
                for (right, icon, tip) in [
                    (false, "\u{f104}", tr("Naar links", "Move left")),
                    (true, "\u{f105}", tr("Naar rechts", "Move right")),
                ] {
                    if ui
                        .add_enabled(
                            edit.can_step(start, right),
                            Button::new(icon).min_size(vec2(29., 28.)),
                        )
                        .on_hover_text(tip)
                        .clicked()
                    {
                        edit.step(start, right);
                        ui.data_mut(|d| {
                            d.insert_temp(Id::new("focus_edge"), start);
                            d.insert_temp(Id::new("selection_edge"), start);
                        });
                    }
                }
            }
        });
        if ui
            .add_enabled(
                edit.can_reset(),
                Link::new(tr(
                    "Oorspronkelijke selectie herstellen",
                    "Restore original selection",
                )),
            )
            .on_disabled_hover_text(tr(
                "Een andere markering overlapt de oorspronkelijke selectie.",
                "Another mark overlaps the original selection.",
            ))
            .clicked()
        {
            edit.reset();
            ui.data_mut(|d| {
                d.insert_temp(Id::new("focus_edge"), true);
                d.insert_temp(Id::new("reveal"), true);
            });
        }
        ui.separator();
        let mut valid = !edit.parts(page)[1].trim().is_empty();
        ui.horizontal(|ui| {
            ui.checkbox(&mut edit.all, tr("Alle vindplaatsen", "All occurrences"))
                .on_hover_text(tr(
                    "Zoek in het hele document. Hoofdletters en extra witruimte tellen niet mee. Exacte markeringen krijgen deze categorie en worden aangevinkt. Grotere vlakken blijven behouden.",
                    "Search the whole document. Ignore case and extra whitespace. Exact marks are checked and assigned this category. Larger areas are preserved.",
                ));
            if edit.all {
                match edit.occurrence_count(review) {
                    Ok(n) => {
                        ui.label(title(format!("× {n}"), 14., TEAL));
                    }
                    Err(e) => {
                        valid = false;
                        ui.colored_label(ui.visuals().error_fg_color, e.to_string());
                    }
                }
            }
        });
        if edit.all {
            ui.indent("word-boundaries", |ui| {
                whole_words(ui, &mut edit.whole_words);
            });
        }
        valid
    }

    fn show_category(&mut self, kind: &str) {
        self.origin_filter = OriginFilter::All;
        if self.filter != kind {
            self.filter.clear();
        }
        self.clear_search();
    }

    fn copy_button(&mut self, ui: &mut Ui, r: &Review) {
        let now = ui.input(|i| i.time);
        let (label, fill, ink) = match self.copy_notice {
            Some((until, label)) if until > now => {
                ui.ctx()
                    .request_repaint_after(Duration::from_secs_f64(until - now));
                (label, TEAL, WHITE)
            }
            _ => (tr("\u{f0c5}   Kopieer", "\u{f0c5}   Copy"), WHITE, INK),
        };
        let word = matches!(r.source, Source::Word(_));
        let can_copy = !word || r.has_word_text();
        let response = ui
            .add_enabled(can_copy,
                Button::new(title(label, 14., ink))
                    .min_size(vec2(122., 35.))
                    .fill(fill)
                    .corner_radius(8)
                    .stroke(Stroke::new(1., if fill == WHITE { LINE } else { TEAL })),
            )
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_disabled_hover_text(tr(
                "Dit Word-document bevat geen selecteerbare tekst.",
                "This Word document has no selectable text.",
            ))
            .on_hover_text(if word { tr(
                "Kopieer de afgeschermde tekst van alle pagina’s, zonder afbeeldingen of OCR-tekst.",
                "Copy redacted text from all pages, excluding images and OCR transcriptions.",
            ) } else { tr(
                "Kopieer de geanonimiseerde tekst",
                "Copy the redacted text",
            ) });
        if response.clicked() {
            let text = match r.clipboard_text(self.tags) {
                Ok(text) => text,
                Err(error) => {
                    self.copy_notice = None;
                    self.error = error.to_string();
                    return;
                }
            };
            // On X11 the clipboard owner must stay alive after the click.
            if self.clipboard.is_none() {
                self.clipboard = arboard::Clipboard::new().ok();
            }
            let message = match &mut self.clipboard {
                Some(clipboard) => clipboard
                    .set_text(text)
                    .ok()
                    .map(|()| tr("\u{f00c}   Gekopieerd!", "\u{f00c}   Copied!")),
                // Native Wayland without XWayland uses egui's asynchronous
                // clipboard. It reports dispatch only, not write success.
                #[cfg(target_os = "linux")]
                None if std::env::var_os("WAYLAND_DISPLAY").is_some() => {
                    ui.ctx().copy_text(text);
                    Some(tr("Verzonden", "Copy sent"))
                }
                None => None,
            };
            self.copy_notice = message.map(|label| (now + 2.5, label));
            if message.is_none() {
                self.error = tr(
                    "Kopiëren naar het klembord is mislukt. Probeer het opnieuw.",
                    "Could not copy to the clipboard. Please try again.",
                )
                .into();
                self.clipboard = None;
            }
            ui.ctx().request_repaint();
        }
    }

    pub fn workspace(&mut self, ctx: &Context, r: &mut Review, blocked: bool) -> bool {
        let mut keep = true;
        let pdf = r.source.is_paged();
        let word = matches!(r.source, Source::Word(_));
        let active = r.marks.iter().filter(|m| m.on).count();
        let name = self
            .file
            .as_ref()
            .and_then(|p| p.file_name())
            .unwrap_or(tr("Geplakte tekst", "Pasted text").as_ref())
            .to_string_lossy()
            .to_string();
        let issues = r.pages.iter().filter(|p| p.warning.is_some()).count();
        let editing = self.edit.is_some();
        let blocked = blocked || self.pending_delete.is_some();
        let confirming_export = ctx
            .data(|d| d.get_temp::<bool>(Id::new("confirm")))
            .unwrap_or(false);
        if !blocked
            && !editing
            && !confirming_export
            && self.drag.is_none()
            && !ctx.wants_keyboard_input()
        {
            if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Z)) {
                self.history(r, true)
            }
            if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Y)) {
                self.history(r, false)
            }
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Delete))
                && let Some(i) = self.selected
            {
                self.pending_delete = Some(i);
            }
        }
        let blocked = blocked || self.pending_delete.is_some();
        TopBottomPanel::top("actions")
            .frame(
                Frame::new()
                    .fill(WHITE)
                    .inner_margin(Margin::symmetric(22, 12))
                    .stroke(Stroke::new(1., LINE)),
            )
            .show(ctx, |ui| {
                if blocked || editing {
                    ui.disable()
                }
                ui.horizontal(|ui| {
                    if button(ui, tr("\u{f060}   Nieuw", "\u{f060}   New"), false).clicked() {
                        if self.changed(r) {
                            self.leave = Some(Leave::New);
                        } else {
                            self.clear();
                            keep = false
                        }
                    }
                    ui.add_space(5.);
                    ui.add_sized(
                        [
                            ui.available_width()
                                - if word {
                                    600.
                                } else if pdf {
                                    510.
                                } else {
                                    555.
                                },
                            32.,
                        ],
                        Label::new(title(name, 16., INK)).truncate(),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if r.source.export_extension().is_some() {
                            let caption = if word {
                                tr("\u{f019}   PDF exporteren", "\u{f019}   Export PDF")
                            } else {
                                tr("\u{f019}   Exporteren", "\u{f019}   Export")
                            };
                            if button(ui, caption, true).clicked() {
                                self.request_export(ctx, r);
                            }
                        }
                        let old_tags = self.tags;
                        ComboBox::from_id_salt("output")
                            .width(134.)
                            .selected_text(if self.tags {
                                tr("Vervanglabels", "Labels")
                            } else {
                                tr("Zwarte vlakken", "Black boxes")
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut self.tags,
                                    false,
                                    tr("Zwarte vlakken", "Black boxes"),
                                );
                                ui.selectable_value(
                                    &mut self.tags,
                                    true,
                                    tr("Vervanglabels", "Labels"),
                                );
                            });
                        if !pdf || word {
                            if old_tags != self.tags {
                                self.copy_notice = None;
                            }
                            self.copy_button(ui, r);
                        }
                        if button(
                            ui,
                            if self.hide {
                                tr("\u{f06e}   Controle", "\u{f06e}   Review")
                            } else {
                                tr("\u{f070}   Voorbeeld", "\u{f070}   Preview")
                            },
                            false,
                        )
                        .clicked()
                        {
                            self.hide = !self.hide
                        }
                    });
                });
            });
        SidePanel::right("results")
            .exact_width(323.)
            .resizable(false)
            .frame(Frame::new().fill(WHITE).inner_margin(17).stroke(Stroke::new(1., LINE)))
            .show(ctx, |ui| {
                if blocked {
                    ui.disable()
                }
                if editing {
                    if self.edit.as_ref().is_some_and(|e|e.transcription.is_some()) {
                        ScrollArea::vertical().id_salt("ink_editor").auto_shrink([false,false]).show(ui,|ui|self.selection_editor(ui,r));
                    } else {
                        self.selection_editor(ui,r);
                    }
                    return;
                }
                ui.horizontal(|ui| {
                    ui.label(title(tr("Gevonden gegevens", "Detected information"), 19., INK));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(title(format!("{active} / {}", r.marks.len()), 15., TEAL));
                    });
                });
                ui.label(muted(tr("Vinkje voor één vindplaats. Oogje voor alle gelijke waarden.", "Check one occurrence. Use the eye for all matching values.")));
                ui.add_space(3.);
                let pending = r.marks.iter().filter(|m|m.check.is_some() && m.on).count();
                if pending>0 {
                    let caption = format!("{}  ·  {}   ›", pending,tr("Handmatig controleren","Review handwriting"));
                    if ui.add_enabled(!self.hide,Button::new(title(caption,14.,REVIEW_TEXT)).fill(REVIEW_BG).min_size(vec2(ui.available_width(),30.))).clicked() {
                        let start=self.selected.map_or(0, |i|i+1).min(r.marks.len());
                        if let Some(i)=(start..r.marks.len()).chain(0..start).find(|&i|r.marks[i].on && r.marks[i].check.is_some()) {
                            self.clear_search();
                            self.filter.clear();
                            self.select_mark(r,i);
                            self.edit=document::TextSelection::new(r,i);
                            ui.data_mut(|d| {
                                d.insert_temp(Id::new("reveal"),true);
                                d.insert_temp(Id::new("scroll"),true);
                            });
                            ui.ctx().request_repaint();
                        }
                    }
                }
                self.sidebar_search(ui, r);
                ui.horizontal(|ui|{
                    ComboBox::from_id_salt("origin_filter")
                        .width(190.)
                        .height(320.)
                        .selected_text(self.origin_filter.label())
                        .show_ui(ui,|ui|{
                            for option in [OriginFilter::All,OriginFilter::Auto,OriginFilter::Manual,OriginFilter::Text,OriginFilter::Ink,OriginFilter::Boxes,OriginFilter::Review] {
                                if pdf || matches!(option,OriginFilter::All|OriginFilter::Auto|OriginFilter::Manual) {
                                    ui.selectable_value(&mut self.origin_filter,option,option.label());
                                }
                            }
                        }).response.on_hover_text(tr("Filter op herkomst of type","Filter by origin or type"));
                    let count=r.marks.iter().filter(|m|self.matches(m)).count();
                    ui.label(muted(format!("{} / {}", count,r.marks.len()))).on_hover_text(tr("Zichtbaar na filteren","Visible after filtering"));
                });
                ui.horizontal(|ui| {
                    ComboBox::from_id_salt("filter")
                        .width(145.)
                        .selected_text(if self.filter.is_empty() { tr("Alle categorieën", "All categories") } else { category(&self.filter) })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.filter, String::new(), tr("Alle categorieën", "All categories"));
                            for k in detect::CATEGORIES.lines().chain(["HANDMATIG"]) {
                                if r.marks.iter().any(|m| m.hit.kind == k) {
                                    ui.selectable_value(&mut self.filter, k.to_owned(), category(k));
                                }
                            }
                        });
                    for (label, on) in [(tr("Alles", "All"), true), (tr("Geen", "None"), false)] {
                        if ui.link(label).clicked() {
                            self.snapshot(r);
                            for m in &mut r.marks {
                                if self.matches(m) {
                                    m.on = on
                                }
                            }
                        }
                    }
                });
                ui.separator();
                ScrollArea::vertical().id_salt("hits").auto_shrink([false, false]).show(ui, |ui| {
                    let allowed = self.cfg.allowed_keys();
                    let mut visible = 0;
                    for i in 0..r.marks.len() {
                        let m = &r.marks[i];
                        if !self.matches(m) {
                            continue;
                        }
                        visible += 1;
                        let selected = self.selected == Some(i);
                        let mut checked = m.on;
                        let mut pick = false;
                        let editable = m.on && !self.hide && (!pdf || !m.boxes.is_empty()) && !m.original.is_empty();
                        let mut adjust = false;
                        let mut toggle_exception = false;
                        let value = if m.hit.kind == "HANDMATIG" && m.hit.start == m.hit.end {
                            tr("Getekend vlak", "Drawn box").to_owned()
                        } else {
                            m.value.replace('\n', " ")
                        };
                        let shown = if self.hide && m.on { if self.tags { &m.label } else { "████████" } } else { &value };
                        let row = Frame::new()
                            .inner_margin(9)
                            .fill(if m.check.is_some() && checked { REVIEW_BG } else if selected { PALE } else { BG })
                            .stroke(if m.check.is_some() && checked {Stroke::new(if selected {2.} else {1.},REVIEW_ORANGE)} else {Stroke::NONE})
                            .corner_radius(9)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.;
                                    ui.spacing_mut().button_padding = vec2(4., 3.);
                                    ui.checkbox(&mut checked, "").on_hover_text(tr("Alleen deze vindplaats lakken", "Redact this occurrence only"));
                                    ui.vertical(|ui| {
                                        ui.set_width(if pdf || editable { 143. } else { 170. });
                                        ui.spacing_mut().item_spacing.y = 3.;
                                        ui.horizontal(|ui|{
                                            let tip=m.origin.description();
                                            let icon=ui.add(Label::new(title(PdfTool::for_mark(m).icon(),13.,color(m.hit.kind))).sense(Sense::click())).on_hover_text(&tip);
                                            pick |= icon.clicked();
                                            let label=format!("{}{}", category_label(m.hit.kind,m.origin.method==document::Method::Automatic), if pdf { format!(" · p. {}", m.page + 1) } else { String::new() });
                                            pick |= ui.add(Label::new(title(&label,12.,color(m.hit.kind))).truncate().sense(Sense::click())).on_hover_text(format!("{label}\n{tip}")).clicked();
                                        });
                                        if let Some(flag)=&m.check {
                                            ui.label(title(tr("Controleren","Needs review"),12.,REVIEW_TEXT)).on_hover_text(flag.message());
                                        }
                                        let resp = ui
                                            .add(Label::new(title(shown, 15., if checked { INK } else { SUB })).truncate().sense(Sense::click()))
                                            .on_hover_text(shown)
                                            .on_hover_cursor(CursorIcon::PointingHand);
                                        pick |= resp.clicked();
                                        adjust = editable && resp.double_clicked();
                                    });
                                    // Pin the actions to the right so toggling an exception
                                    // never moves the trash button underneath the pointer.
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if ui.add(Button::new("\u{f1f8}").min_size(vec2(25.,26.)))
                                            .on_hover_text(tr("Deze markering verwijderen (Delete)", "Delete this highlight (Delete)")).clicked() {
                                            self.pending_delete = Some(i);
                                        }
                                        if !m.drawn && !m.value.trim().is_empty() {
                                            let excepted = !allowed.is_empty() && allowed.contains(&detect::value_key(&m.value));
                                            let (icon,tip) = if excepted {
                                                ("\u{f070}", tr("Uitzondering opheffen en alle gelijke waarden weer lakken", "Remove exception and redact all matching values again"))
                                            } else {
                                                ("\u{f06e}", tr("Alle gelijke waarden zichtbaar houden, ook bij opnieuw scannen", "Keep all matching values visible, including on rescan"))
                                            };
                                            toggle_exception = ui.add(Button::new(icon).selected(excepted).min_size(vec2(25.,26.))).on_hover_text(tip).clicked();
                                        }
                                        if editable {
                                            adjust |= ui.add(Button::new("\u{f040}").min_size(vec2(25.,26.))).on_hover_text(m.origin.heading(false)).clicked();
                                        }
                                        if m.drawn && m.on && m.original.is_empty() && !self.hide &&
                                            ui.small_button("OCR").on_hover_text(tr("Herken tekst in dit vlak", "Recognize text inside this box")).clicked() {
                                            pick = true;
                                            self.read_region(r, m.page, m.boxes[0], Some(i));
                                        }
                                    });
                                });
                            })
                            .response;
                        if selected && ui.data_mut(|d| d.remove_temp::<bool>(Id::new("scroll"))).is_some() {
                            row.scroll_to_me(Some(Align::Center))
                        }
                        if adjust {
                            self.edit = document::TextSelection::new(r, i);
                            ui.data_mut(|d| d.insert_temp(Id::new("focus_edge"), true));
                            ui.ctx().request_repaint();
                        }
                        if pick || adjust {
                            self.select_mark(r,i);
                            ui.data_mut(|d| d.insert_temp(Id::new("reveal"), true));
                        }
                        if checked != m.on {
                            self.snapshot(r);
                            r.marks[i].on = checked;
                        }
                        if toggle_exception {
                            self.toggle_exception(r, &value);
                        }
                    }
                    if visible == 0 {
                        let message = if self.search.hits.as_ref().is_some_and(|hits| !hits.is_empty()) {
                            tr("Geen bestaande markeringen voor deze zoekopdracht.",
                               "No existing highlights for this search.")
                        } else {
                            tr("Geen resultaten. Controleer het document of voeg zelf een term toe.",
                               "No matches. Check the document or add a term.")
                        };
                        ui.label(muted(message));
                    }
                });
            });
        CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(19))
            .show(ctx, |ui| {
                if blocked {
                    ui.disable()
                }
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(!editing && !self.undo.is_empty(), Button::new("\u{f0e2}"))
                        .on_hover_text(tr("Ongedaan maken", "Undo"))
                        .clicked()
                    {
                        self.history(r, true)
                    }
                    if ui
                        .add_enabled(!editing && !self.redo.is_empty(), Button::new("\u{f01e}"))
                        .on_hover_text(tr("Opnieuw", "Redo"))
                        .clicked()
                    {
                        self.history(r, false)
                    }
                    if pdf {
                        ui.separator();
                        if ui
                            .add_enabled(!editing && self.page > 0, Button::new("\u{f104}"))
                            .clicked()
                        {
                            self.page -= 1
                        }
                        ui.label(title(
                            format!("{}  /  {}", self.page + 1, r.pages.len()),
                            14.,
                            INK,
                        ));
                        if ui
                            .add_enabled(
                                !editing && self.page + 1 < r.pages.len(),
                                Button::new("\u{f105}"),
                            )
                            .clicked()
                        {
                            self.page += 1
                        }
                        if r.pages[self.page].ocr {
                            ui.label(title("OCR", 12., TEAL));
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button("+").clicked() {
                                self.zoom = (self.zoom + 0.2).min(4.)
                            }
                            if ui.button(format!("{:.0}%", self.zoom * 100.)).clicked() {
                                self.zoom = 1.
                            }
                            if ui.button("−").clicked() {
                                self.zoom = (self.zoom - 0.2).max(0.4)
                            }
                        });
                    } else {
                        ui.label(title(
                            if self.hide && matches!(r.source, Source::WordText(_)) {
                                tr("Kopieervoorbeeld", "Copy preview")
                            } else if self.hide {
                                tr("Exportvoorbeeld", "Export preview")
                            } else {
                                tr("Tekst controleren", "Review text")
                            },
                            16.,
                            INK,
                        ));
                        if ui.add_enabled(!editing, Link::new(tr("Tekst bewerken", "Edit text"))).clicked() {
                            keep = false;
                            self.typing = true
                        }
                    }
                });
                if word {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(muted(tr(
                            "Word · Export als PDF met behoud van opmaak. Controleer alle pagina’s.",
                            "Word · PDF export preserves the layout. Check every page.",
                        )));
                        if ui.add_enabled(!editing && r.has_word_text(), Link::new(tr("Alleen tekst bewerken", "Edit text only"))).clicked() {
                            self.leave = Some(Leave::EditWord);
                        }
                    });
                } else if matches!(r.source, Source::WordText(_)) {
                    ui.label(muted(tr(
                        "Word · Alleen tekst. Kopieer de afgeschermde tekst of open het origineel opnieuw voor PDF-export.",
                        "Word · Text only. Copy the redacted text or reopen the original for PDF export.",
                    )));
                }
                if let Some(warning) = &r.pages[self.page].warning {
                    ui.colored_label(Color32::DARK_RED, warning.message());
                }
                if pdf {
                    self.pdf_tools(ui, editing);
                    self.canvas(ui, r)
                } else {
                    if !self.hide {
                        ui.label(muted(if editing {
                            tr("Sleep om de selectie aan te passen. Bevestig rechts.", "Drag to adjust the selection. Confirm in the sidebar.")
                        } else {
                            tr(
                                "Sleep om tekst te markeren. Klik op een markering om die te bewerken.",
                                "Drag to highlight text. Click a highlight to edit it.",
                            )
                        }));
                    }
                    self.text_view(ui, r)
                }
            });
        if let Some(i) = self.pending_delete {
            self.confirm_delete(ctx, r, i);
        } else if ctx
            .data(|d| d.get_temp::<bool>(Id::new("confirm")))
            .unwrap_or(false)
        {
            self.export_dialog(ctx, r, active, issues);
        }
        keep
    }
    fn export_dialog(&mut self, ctx: &Context, r: &Review, active: usize, issues: usize) {
        let dialog =
            Modal::new(Id::new("confirm-export"))
                .frame(card())
                .show(ctx, |ui| {
                    ui.set_width(400.);
                    ui.label(title(tr("Controleer de export", "Review export"), 20., INK));
                    if active == 0 {
                        ui.colored_label(REVIEW_TEXT, tr(
                    "Er zijn geen markeringen actief. De kopie bevat niet-afgeschermde gegevens.",
                    "No active highlights. The copy will contain unredacted information.",
                ));
                    }
                    if issues > 0 {
                        let list = r
                            .pages
                            .iter()
                            .enumerate()
                            .filter(|(_, p)| p.warning.is_some())
                            .map(|(i, _)| (i + 1).to_string())
                            .collect::<Vec<_>>()
                            .join(", ");
                        ScrollArea::vertical()
                            .id_salt("export-warnings")
                            .max_height(66.)
                            .show(ui, |ui| {
                                ui.colored_label(REVIEW_TEXT, format!("{} — {list}", tr(
                        "Controleer deze pagina’s op niet-afgeschermde gegevens",
                        "Check these pages for unredacted information")));
                            });
                    }
                    ui.add_space(6.);
                    ui.horizontal(|ui| {
                        let cancel = button(ui, tr("Terug", "Back"), false).clicked();
                        let save = ui
                            .with_layout(Layout::right_to_left(Align::Center), |ui| {
                                button(ui, tr("Toch opslaan", "Save anyway"), true).clicked()
                            })
                            .inner;
                        (cancel, save)
                    })
                    .inner
                });
        let (cancel, save) = dialog.inner;
        if cancel || save || dialog.should_close() {
            ctx.data_mut(|d| d.remove::<bool>(Id::new("confirm")));
            if save {
                self.save(r);
            } else {
                self.after_export = None;
            }
        }
    }

    fn matches(&self, m: &Mark) -> bool {
        self.origin_filter.matches(m)
            && (self.filter.is_empty() || self.filter == m.hit.kind)
            && match &self.search.pattern {
                None => true,
                Some(Ok(re)) => re.is_match(&m.value),
                Some(Err(_)) => false,
            }
    }
}
impl App {
    fn text_layout(&self, r: &Review) -> text::LayoutJob {
        let mut job = text::LayoutJob::default();
        let page = &r.pages[0];
        let s = &page.text;
        let mut pos = 0;
        let mut hits: Vec<_> = r
            .marks
            .iter()
            .chain(self.edit.as_ref().and_then(|edit| edit.pending.as_ref()))
            .enumerate()
            .filter(|(_, m)| m.on)
            .map(|(i, m)| {
                let draft = self.edit.as_ref().filter(|e| e.index == i);
                let range = draft.map_or_else(|| m.hit.start..m.hit.end, |e| e.range(page));
                (i, m, range, draft.is_some())
            })
            .collect();
        hits.sort_by_key(|(_, _, range, _)| range.start);
        let format = TextFormat {
            font_id: FontId::proportional(17.),
            line_height: Some(27.),
            color: INK,
            ..Default::default()
        };
        for (i, m, range, draft) in hits {
            let (a, b) = (range.start, range.end);
            if a >= pos || (!self.hide && b > pos) {
                if a > pos {
                    job.append(&s[pos..a], 0., format.clone())
                }
                let c = if draft { TEAL } else { color(m.hit.kind) };
                let selected = draft || self.selected == Some(i);
                let v = if self.hide {
                    if self.tags { &m.label } else { "████" }
                } else {
                    &s[a.max(pos)..b]
                };
                job.append(
                    v,
                    0.,
                    TextFormat {
                        background: if selected { c } else { c.gamma_multiply(0.13) },
                        color: if selected { WHITE } else { c },
                        ..format.clone()
                    },
                );
            }
            pos = pos.max(b);
        }
        job.append(&s[pos..], 0., format);
        job
    }

    fn text_view(&mut self, ui: &mut Ui, r: &Review) {
        ScrollArea::vertical()
            .id_salt("review-text")
            .show(ui, |ui| {
                card().inner_margin(32).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.set_min_height(360.);
                    let job = self.text_layout(r);
                    if self.hide {
                        ui.label(job);
                    } else {
                        self.interactive_text(ui, r, job);
                    }
                });
            });
    }

    fn interactive_text(&mut self, ui: &mut Ui, r: &Review, job: text::LayoutJob) {
        let page = &r.pages[0];
        let s = &page.text;
        let (origin, mut galley, response) = Label::new(job)
            .wrap()
            .selectable(false)
            .sense(Sense::click_and_drag())
            .layout_in_ui(ui);
        let reveal = ui
            .data_mut(|d| d.remove_temp::<bool>(Id::new("reveal")))
            .is_some();
        let edge = ui.data_mut(|d| d.remove_temp::<bool>(Id::new("selection_edge")));
        if reveal || edge.is_some() {
            let span = self.edit.as_ref().map(|edit| edit.range(page)).or_else(|| {
                let m = r.marks.get(self.selected?)?;
                Some(m.hit.start..m.hit.end)
            });
            if let Some(span) = span {
                let index = if edge == Some(false) {
                    s[..span.end].chars().count().saturating_sub(1)
                } else {
                    s[..span.start].chars().count()
                };
                let rect = galley
                    .pos_from_cursor(text::CCursor::new(index))
                    .translate(origin.to_vec2());
                ui.scroll_to_rect(rect, reveal.then_some(Align::Center));
            }
        }

        if ui.is_enabled() {
            if let Some(drag) = dragged_chars(ui, &response, origin, &galley) {
                let chars = drag.as_sorted_char_range();
                if let Some(edit) = &mut self.edit {
                    edit.select_in_text(chars);
                    ui.data_mut(|d| {
                        d.insert_temp(
                            Id::new("focus_edge"),
                            drag.primary.index < drag.secondary.index,
                        )
                    });
                } else {
                    self.selected = None;
                    text_selection::visuals::paint_text_selection(
                        &mut galley,
                        ui.visuals(),
                        &drag,
                        None,
                    );
                    if response.drag_stopped() {
                        use text_selection::text_cursor_state::byte_index_from_char_index as byte;
                        let span = byte(s, chars.start)..byte(s, chars.end);
                        let raw = &s[span.clone()];
                        let value = raw.trim();
                        if !value.is_empty() {
                            let start = span.start + raw.len() - raw.trim_start().len();
                            self.add_selection(ui, r, start..start + value.len());
                        }
                    }
                }
            } else if response.hovered() {
                let target = response
                    .hover_pos()
                    .filter(|_| self.edit.is_none())
                    .and_then(|p| text_hit_at(r, &galley, (p - origin).to_pos2()));
                ui.ctx().set_cursor_icon(if target.is_some() {
                    CursorIcon::PointingHand
                } else {
                    CursorIcon::Text
                });
                if self.edit.is_none() && response.clicked() {
                    self.selected = target;
                    if let Some(i) = target {
                        if !self.matches(&r.marks[i]) {
                            self.show_category(r.marks[i].hit.kind);
                        }
                        self.edit = document::TextSelection::new(r, i);
                        ui.data_mut(|d| d.insert_temp(Id::new("focus_edge"), true));
                    }
                    ui.ctx().request_repaint();
                }
            }
        }
        ui.painter().galley(origin, galley.clone(), INK);
        if self.edit.is_none() && !response.dragged() {
            self.search.paint_text_matches(ui, origin, &galley);
        }
    }

    fn add_selection(&mut self, ui: &Ui, r: &Review, range: std::ops::Range<usize>) {
        let mark = r.manual_text(self.page, range, None);
        self.edit = document::TextSelection::add(r, mark);
        if self.edit.is_none() {
            self.error = tr(
                "Bewerk de overlappende markering met het potlood of vink deze eerst uit.",
                "Edit the overlapping highlight with the pencil or uncheck it first.",
            )
            .into();
        }
        ui.data_mut(|d| d.insert_temp(Id::new("focus_edge"), true));
    }

    fn pdf_tools(&mut self, ui: &mut Ui, editing: bool) {
        ui.horizontal(|ui| {
            ui.add_enabled_ui(!editing && !self.hide, |ui| {
                ui.selectable_value(&mut self.pdf_tool, PdfTool::Box, tr("\u{f096}  Vlak tekenen", "\u{f096}  Draw box")).on_hover_text(tr(
                    "Sleep om het hele gebied af te schermen. Versleep de rechteronderhoek om het te vergroten.",
                    "Drag to redact the entire area. Drag the bottom right corner to resize.",
                ));
                ui.selectable_value(&mut self.pdf_tool, PdfTool::Text, tr("\u{f246}  Tekst selecteren", "\u{f246}  Select text")).on_hover_text(tr(
                    "Klik op een markering om deze te selecteren. Dubbelklik om de tekst te bewerken. Sleep om nieuwe tekst te selecteren of trek een vlak voor OCR.",
                    "Click a highlight to select it. Double-click to edit its text. Drag to select new text or draw a rectangle for OCR.",
                ));
                if self.cfg.handwriting.enabled() || self.pdf_tool==PdfTool::Handwriting {
                    ui.selectable_value(&mut self.pdf_tool, PdfTool::Handwriting, tr("\u{f040}  Handschrift", "\u{f040}  Handwriting")).on_hover_text(tr(
                        "Trek een vlak om één handgeschreven woord of regel. Controleer de tekst voordat je het hele vlak markeert.",
                        "Draw a box around one handwritten word or line. Check the reading before highlighting the entire box.",
                    ));
                }
            });
            if self.edit.is_some() {
                ui.label(muted(tr("Voorbeeld", "Preview")));
            } else if self.pdf_tool == PdfTool::Handwriting && !self.cfg.handwriting.enabled() {
                ui.label(muted(tr("Lezer uit","Reader off")));
            } else if self.pdf_tool == PdfTool::Handwriting && !self.hide && ui.available_width() > 235. {
                ui.label(muted(tr("Trek een vlak om één regel", "Draw a box around one line")));
            } else if self.pdf_tool == PdfTool::Text && !self.hide && ui.available_width() > 200. {
                ui.label(muted(tr("Sleep over de tekst", "Drag across text")));
            }
        });
    }
    fn select_text(&mut self, ui: &mut Ui, r: &Review, resp: &Response, tx: emath::RectTransform) {
        let paint = ui.painter_at(*tx.to());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::Text);
        }
        if resp.drag_started()
            && let Some(p) = ui.input(|i| i.pointer.press_origin())
        {
            self.selected = None;
            self.drag = Some(Drag {
                start: tx.inverse() * p,
                target: None,
            });
        }
        if let (Some(d), Some(p)) = (
            &self.drag,
            resp.interact_pointer_pos()
                .or_else(|| ui.input(|i| i.pointer.latest_pos())),
        ) {
            let point = tx.inverse() * tx.to().clamp(p);
            let page = &r.pages[self.page];
            if self.pdf_tool == PdfTool::Text
                && let Some(range) = page.drag_range(d.start, point)
            {
                for area in page.boxes(range.start, range.end) {
                    paint.rect_filled(tx.transform_rect(area), 1., TEAL.gamma_multiply(0.35));
                }
                if resp.drag_stopped() {
                    self.add_selection(ui, r, range);
                }
            } else {
                let area = Rect::from_two_pos(d.start, point).intersect(*tx.from());
                let outline = tx.transform_rect(area);
                paint.rect_stroke(outline, 1., Stroke::new(1.5, TEAL), StrokeKind::Inside);
                paint.text(
                    outline.left_top(),
                    Align2::LEFT_BOTTOM,
                    if self.pdf_tool == PdfTool::Handwriting {
                        tr("Handschrift", "Handwriting")
                    } else {
                        "OCR"
                    },
                    font(13.),
                    TEAL,
                );
                if resp.drag_stopped() {
                    if area.width() > 2. && area.height() > 2. {
                        if self.pdf_tool == PdfTool::Handwriting && !self.cfg.handwriting.enabled()
                        {
                            self.error = tr(
                                "Schakel eerst een handschriftlezer in bij Lokale modellen.",
                                "Enable a handwriting reader under Local models first.",
                            )
                            .into();
                        } else {
                            self.read_region(r, self.page, area, None);
                        }
                    } else {
                        self.error = tr(
                            "Trek een vlak om de tekst voor OCR.",
                            "Draw a rectangle around the text for OCR.",
                        )
                        .into();
                    }
                }
            }
        }
        if resp.drag_stopped() {
            self.drag = None;
            ui.ctx().request_repaint();
        }
    }
    fn paint_matches(&mut self, ui: &Ui, painter: &Painter, tx: emath::RectTransform) {
        let Some(hits) = &self.search.hits else {
            return;
        };
        let first = hits.partition_point(|hit| hit.page < self.page);
        for (i, hit) in hits
            .iter()
            .enumerate()
            .skip(first)
            .take_while(|(_, hit)| hit.page == self.page)
        {
            let current = i == self.search.current;
            if current && self.search.reveal {
                self.search.reveal = false;
                ui.scroll_to_rect(
                    tx.transform_rect(hit.boxes[0]).expand(6.),
                    Some(Align::Center),
                );
            }
            if self.hide {
                continue;
            }
            for area in &hit.boxes {
                let rect = tx.transform_rect(*area).expand(1.);
                paint_match(painter, rect, current);
            }
        }
    }

    fn canvas(&mut self, ui: &mut Ui, r: &mut Review) {
        let Some(bytes) = r.source.page_bytes() else {
            return;
        };
        let labels = if self.hide && self.tags {
            match r.areas(self.page) {
                Ok(areas) => Some(areas),
                Err(e) => {
                    ui.label(e.to_string());
                    return;
                }
            }
        } else {
            None
        };
        if self
            .texture
            .as_ref()
            .is_none_or(|(i, _, _)| *i != self.page)
            || labels != self.preview_labels
        {
            let rendered = match &labels {
                Some(areas) => document::render_labels(
                    bytes,
                    matches!(r.source, Source::Word(_)),
                    self.page,
                    areas,
                ),
                None => document::render(bytes, self.page),
            };
            match rendered {
                Ok((im, b)) => {
                    self.preview_labels = labels;
                    self.texture = Some((
                        self.page,
                        ui.ctx().load_texture("page", im, TextureOptions::LINEAR),
                        b,
                    ))
                }
                Err(e) => {
                    ui.label(e.to_string());
                    return;
                }
            }
        }
        let (_, tex, b) = self.texture.as_ref().unwrap();
        let (tex, b) = (tex.id(), *b);
        let w = (ui.available_width() - 20.).min(830.) * self.zoom;
        ScrollArea::both()
            .id_salt(("pdf", self.page))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    let (view, resp) =
                        ui.allocate_exact_size(b.size() * (w / b.width()), Sense::click_and_drag());
                    let paint = ui.painter_at(view);
                    paint.image(
                        tex,
                        view,
                        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                        WHITE,
                    );
                    let tx = emath::RectTransform::from_to(b, view);
                    let to_pdf = tx.inverse();
                    let mut target = None;
                    let pointer = resp
                        .interact_pointer_pos()
                        .or_else(|| resp.hover_pos())
                        .or_else(|| ui.input(|i| i.pointer.latest_pos()));
                    let origin = if resp.drag_started() {
                        ui.input(|i| i.pointer.press_origin())
                    } else {
                        pointer
                    };
                    for (i, m) in r
                        .marks
                        .iter()
                        .chain(self.edit.as_ref().and_then(|e| e.pending.as_ref()))
                        .enumerate()
                        .filter(|(_, m)| m.on && m.page == self.page)
                    {
                        let draft = self
                            .edit
                            .as_ref()
                            .filter(|e| e.index == i)
                            .map(|e| e.boxes(m.text_page(r)));
                        let boxes = draft.as_ref().unwrap_or(&m.boxes);
                        if draft.is_some()
                            && let Some(start) =
                                ui.data_mut(|d| d.remove_temp::<bool>(Id::new("selection_edge")))
                            && let Some(area) = if start { boxes.first() } else { boxes.last() }
                        {
                            let point = if start {
                                area.left_center()
                            } else {
                                area.right_center()
                            };
                            ui.scroll_to_rect(
                                Rect::from_center_size(tx * point, vec2(16., 32.)),
                                None,
                            );
                        }
                        for (j, &area) in boxes.iter().enumerate() {
                            let a = tx.transform_rect(area);
                            if self.selected == Some(i)
                                && ui
                                    .data_mut(|d| d.remove_temp::<bool>(Id::new("reveal")))
                                    .is_some()
                            {
                                ui.scroll_to_rect(a, Some(Align::Center));
                            }
                            let c = if m.check.is_some() {
                                REVIEW_ORANGE
                            } else if draft.is_some() {
                                TEAL
                            } else {
                                color(m.hit.kind)
                            };
                            if self.hide {
                                if !self.tags {
                                    paint.rect_filled(a, 0., Color32::BLACK);
                                }
                            } else {
                                paint.rect(
                                    a,
                                    1.,
                                    c.gamma_multiply(0.22),
                                    Stroke::new(if self.selected == Some(i) { 2. } else { 1. }, c),
                                    StrokeKind::Inside,
                                );
                                if self.edit.is_none()
                                    && self.pdf_tool == PdfTool::Box
                                    && self.selected == Some(i)
                                {
                                    paint.rect_filled(
                                        Rect::from_center_size(a.max, vec2(8., 8.)),
                                        2.,
                                        c,
                                    );
                                }
                                if let Some(p) = origin.filter(|&p| a.expand(4.).contains(p)) {
                                    target = Some((i, j, area, p.distance(a.max) < 9.))
                                }
                            }
                        }
                    }
                    if let Some(edit) = &self.edit {
                        if !self.hide
                            && let Some(hit) = &edit.preview
                            && hit.page == self.page
                        {
                            for (i, area) in hit.boxes.iter().enumerate() {
                                let rect = tx.transform_rect(*area).expand(1.);
                                if i == 0
                                    && ui
                                        .data_mut(|d| {
                                            d.remove_temp::<bool>(Id::new("preview_scroll"))
                                        })
                                        .is_some()
                                {
                                    ui.scroll_to_rect(rect, Some(Align::Center));
                                }
                                paint_match(&paint, rect, true);
                            }
                        }
                        return;
                    }
                    self.paint_matches(ui, &paint, tx);
                    if self.hide {
                        return;
                    }
                    if resp.clicked() || (self.pdf_tool == PdfTool::Box && resp.drag_started()) {
                        let previous = self.selected;
                        self.selected = target.map(|t| t.0);
                        if let Some(i) = self.selected {
                            if resp.clicked() {
                                self.select_mark(r, i);
                            }
                            ui.data_mut(|d| d.insert_temp(Id::new("scroll"), true));
                            if previous == Some(i) && resp.double_clicked() {
                                self.edit = document::TextSelection::new(r, i);
                                ui.data_mut(|d| d.insert_temp(Id::new("focus_edge"), true));
                            }
                        }
                        ui.ctx().request_repaint();
                    }
                    if self.pdf_tool != PdfTool::Box {
                        self.select_text(ui, r, &resp, tx);
                        if target.is_some() && resp.hovered() && self.drag.is_none() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        return;
                    }
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(match target {
                            Some((_, _, _, true)) => CursorIcon::ResizeNwSe,
                            Some(_) => CursorIcon::Move,
                            None => CursorIcon::Crosshair,
                        })
                    }
                    if resp.drag_started()
                        && let Some(p) = ui.input(|i| i.pointer.press_origin())
                    {
                        self.snapshot(r);
                        self.drag = Some(Drag {
                            start: to_pdf * p,
                            target,
                        });
                    }
                    if let (Some(d), Some(p)) = (&self.drag, pointer) {
                        let point = to_pdf * view.clamp(p);
                        if let Some((i, j, old, resize)) = d.target {
                            let new = if resize {
                                Rect::from_min_max(old.min, point.max(old.min + vec2(2., 2.)))
                            } else {
                                let delta =
                                    (point - d.start).max(b.min - old.min).min(b.max - old.max);
                                old.translate(delta)
                            };
                            if let Some(area) = r.marks.get_mut(i).and_then(|m| m.boxes.get_mut(j))
                            {
                                *area = new.intersect(b)
                            }
                            if resp.drag_stopped() {
                                r.relink(i);
                                self.search.hits = None;
                            }
                        } else {
                            let area = Rect::from_two_pos(d.start, point).intersect(b);
                            paint.rect_filled(
                                tx.transform_rect(area),
                                1.,
                                TEAL.gamma_multiply(0.45),
                            );
                            if resp.drag_stopped() && area.width() > 1. && area.height() > 1. {
                                self.selected = Some(r.draw(self.page, area));
                                self.show_category("HANDMATIG");
                                ui.data_mut(|d| d.insert_temp(Id::new("scroll"), true));
                                ui.ctx().request_repaint();
                            }
                        }
                    }
                    if resp.drag_stopped() {
                        self.drag = None
                    }
                });
            });
    }
}
#[test]
fn sidebar_counts_before_adding() -> Result<()> {
    let ctx = Context::default();
    setup(&ctx);
    let mut r = Review::analyze(
        Source::Text("Jan, Jansen en JAN".into()),
        &Settings::default(),
        false,
        |_, _| Ok(()),
    )?;
    r.marks.clear();
    let mut app = App::default();
    let mut frame = |app: &mut App, events| {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900., 640.))),
                events,
                ..Default::default()
            },
            |ctx| {
                app.workspace(ctx, &mut r, false);
            },
        )
        .shapes
    };
    let shows = |shapes: Vec<epaint::ClippedShape>, text: &str| {
        assert!(shapes.iter().any(|s| matches!(&s.shape, Shape::Text(label) if label.galley.text()==text && s.clip_rect.contains_rect(label.visual_bounding_rect()))), "Missing or clipped {text}");
    };
    click_label("Zoek of voeg tekst toe", |events| frame(&mut app, events));
    shows(
        frame(&mut app, vec![Event::Text("Jan".into())]),
        "3 vindplaatsen",
    );
    click_label("Alleen hele woorden", |events| frame(&mut app, events));
    shows(frame(&mut app, vec![]), "2 vindplaatsen");
    click_label("Alleen hele woorden", |events| frame(&mut app, events));
    shows(frame(&mut app, vec![]), "3 vindplaatsen");
    click_label("Jan", |events| frame(&mut app, events));
    let end = Event::Key {
        key: Key::End,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    };
    shows(
        frame(&mut app, vec![end, Event::Text("sen".into())]),
        "1 vindplaats",
    );
    shows(
        frame(&mut app, vec![Event::Text("x".into())]),
        "0 vindplaatsen",
    );
    click_label("+  Alle", |events| frame(&mut app, events));
    assert!(app.error.is_empty() && app.undo.is_empty() && r.marks.is_empty());
    Ok(())
}

#[test]
fn sidebar_add_and_remove_matching_text() -> Result<()> {
    let ctx = Context::default();
    setup(&ctx);
    let mut r = Review::analyze(
        Source::Text("Jan, Jansen en JAN".into()),
        &Settings::default(),
        false,
        |_, _| Ok(()),
    )?;
    r.marks.clear();
    let mut app = App {
        query: "Jan".into(),
        ..Default::default()
    };
    let click = |app: &mut App, r: &mut Review, label: &str| {
        click_label(label, |events| {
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
        });
    };
    click(&mut app, &mut r, "Handmatig");
    click(&mut app, &mut r, "Voornaam");
    click(&mut app, &mut r, "Alleen hele woorden");
    click(&mut app, &mut r, "+  Alle");
    assert_eq!(r.marks.len(), 2);
    assert_eq!(r.masked(true), "<FIRST_NAME_01>, Jansen en <FIRST_NAME_01>");
    assert!(app.query.is_empty());
    assert_eq!(app.undo.len(), 1);
    // Different case, category, checked state and filter must not change
    // which equal values the confirmation covers.
    r.marks[1].on = false;
    r.marks[1].hit.kind = "PERSON";
    let longer = r.manual_text(0, 5..11, None);
    r.marks.push(longer);
    app.selected = Some(2);
    app.filter = "FIRST_NAME".into();
    click(&mut app, &mut r, "\u{f1f8}");
    click(&mut app, &mut r, "Alle markeringen van deze tekst (2)");
    click(&mut app, &mut r, "Annuleren");
    assert_eq!(r.marks.len(), 3);
    assert!(!app.delete_all);
    click(&mut app, &mut r, "\u{f1f8}");
    click(&mut app, &mut r, "Alle markeringen van deze tekst (2)");
    click(&mut app, &mut r, "Verwijderen");
    assert_eq!(r.marks.len(), 1);
    assert_eq!(r.marks[0].value, "Jansen");
    assert_eq!(app.selected, Some(0));
    assert!(app.filter.is_empty());
    click(&mut app, &mut r, "\u{f0e2}");
    assert_eq!(r.marks.len(), 3);
    assert!(!r.marks[1].on);
    Ok(())
}

#[test]
fn exception_toggle_is_document_wide_and_undoable() -> Result<()> {
    let mut app = App::default();
    let mut r = Review::analyze(
        Source::Text("Jan JAN Jansen".into()),
        &Settings::default(),
        false,
        |_, _| Ok(()),
    )?;
    r.marks.clear();
    let mut drawing = r.manual_text(0, 0..3, None);
    drawing.drawn = true;
    r.marks = vec![
        r.manual_text(0, 0..3, None),
        r.manual_text(0, 4..7, None),
        r.manual_text(0, 8..14, None),
        drawing,
    ];
    app.cfg.allowed = "Piet".into();
    r.marks[1].on = false;
    let states = |r: &Review| r.marks.iter().map(|m| m.on).collect::<Vec<_>>();
    app.toggle_exception(&mut r, "Jan");
    assert_eq!(states(&r), [false, false, true, true]);
    assert_eq!(app.cfg.allowed, "Piet\nJan");
    app.history(&mut r, true);
    assert_eq!(states(&r), [true, false, true, true]);
    assert_eq!(app.cfg.allowed, "Piet");
    app.history(&mut r, false);
    app.cfg.allowed.push_str("\n JAN ");
    app.toggle_exception(&mut r, "JAN");
    assert_eq!(states(&r), [true, true, true, true]);
    assert_eq!(app.cfg.allowed, "Piet");
    Ok(())
}

#[test]
fn manual_pdf_review() {
    let ctx = Context::default();
    setup(&ctx);
    let mut app = App {
        zoom: 1.,
        ..Default::default()
    };
    let mut review = Review {
        source: Source::Pdf(Arc::new(vec![])),
        pages: Arc::new(vec![document::Page::default()]),
        marks: vec![],
    };
    app.texture = Some((
        0,
        ctx.load_texture(
            "mock",
            ColorImage::filled([16, 16], WHITE),
            Default::default(),
        ),
        Rect::from_min_size(Pos2::ZERO, vec2(500., 700.)),
    ));
    let frame = |app: &mut App, r: &mut Review, events: Vec<Event>| {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(650., 650.))),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            CentralPanel::default().show(ctx, |ui| app.canvas(ui, r));
        });
    };
    frame(&mut app, &mut review, vec![]);
    let drag = |app: &mut App, r: &mut Review, a: Pos2, b: Pos2| {
        let click = |pos, pressed| Event::PointerButton {
            pos,
            pressed,
            button: PointerButton::Primary,
            modifiers: Default::default(),
        };
        frame(app, r, vec![Event::PointerMoved(a), click(a, true)]);
        frame(app, r, vec![Event::PointerMoved(b)]);
        frame(app, r, vec![click(b, false)]);
    };
    drag(&mut app, &mut review, pos2(110., 110.), pos2(230., 160.));
    assert_eq!(review.marks.len(), 1);
    let first = review.marks[0].boxes[0];
    drag(&mut app, &mut review, pos2(230., 160.), pos2(285., 200.));
    assert_eq!(review.marks.len(), 1);
    let resized = review.marks[0].boxes[0];
    assert!(resized.width() > first.width() && resized.height() > first.height());
    drag(&mut app, &mut review, pos2(170., 130.), pos2(390., 300.));
    assert!(review.marks[0].boxes[0].min.x > resized.min.x);
    app.history(&mut review, true);
    assert_eq!(review.marks[0].boxes[0], resized);
    app.history(&mut review, false);
    assert_ne!(review.marks[0].boxes[0], resized);
}

#[test]
fn pasted_text_drag_click_edit_and_export() -> Result<()> {
    let ctx = Context::default();
    setup(&ctx);
    let source = "Één contact: test@example.org\nZoë, Zoë en Zoëven.";
    let mut r = Review::analyze(
        Source::Text(source.into()),
        &Settings::default(),
        false,
        |_, _| Ok(()),
    )?;
    r.marks.retain(|m| m.hit.kind == "EMAIL_ADDRESS");
    assert_eq!(r.marks.len(), 1);
    let mut app = App {
        tags: true,
        ..Default::default()
    };
    let frame = |app: &mut App, r: &mut Review, events| {
        ctx.run(
            RawInput {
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
    let click = |app: &mut App, r: &mut Review, label| {
        click_label(label, |events| frame(app, r, events));
    };
    let point = |app: &mut App, r: &mut Review, offset: usize| {
        frame(app, r, vec![]);
        frame(app, r, vec![])
            .into_iter()
            .find_map(|s| match s.shape {
                Shape::Text(t) if t.pos.x < 300. && t.galley.text() == source => {
                    let index = source[..offset].chars().count();
                    Some(
                        t.pos
                            + t.galley
                                .pos_from_cursor(text::CCursor::new(index))
                                .center()
                                .to_vec2(),
                    )
                }
                _ => None,
            })
            .expect("Text review should show the original text")
    };
    let press = |pos, pressed| Event::PointerButton {
        pos,
        pressed,
        button: PointerButton::Primary,
        modifiers: Modifiers::NONE,
    };
    let gesture = |app: &mut App, r: &mut Review, a: Pos2, b: Pos2| {
        frame(app, r, vec![Event::PointerMoved(a), press(a, true)]);
        frame(app, r, vec![Event::PointerMoved(b)]);
        frame(app, r, vec![press(b, false)]);
    };

    let second = source.find(", Zoë").unwrap() + 2;
    let a = point(&mut app, &mut r, second);
    let b = point(&mut app, &mut r, second + "Zoë".len());
    gesture(&mut app, &mut r, b, a);
    assert_eq!(
        app.edit.as_ref().unwrap().range(&r.pages[0]),
        second..second + "Zoë".len()
    );
    assert_eq!(r.marks.len(), 1);
    click(&mut app, &mut r, "Handmatig");
    click(&mut app, &mut r, "Voornaam");
    click(&mut app, &mut r, "Alle vindplaatsen");
    click(&mut app, &mut r, "Alleen hele woorden");
    assert_eq!(app.edit.as_mut().unwrap().occurrence_count(&r)?, 2);
    click(&mut app, &mut r, "Toevoegen");
    assert_eq!(r.marks.len(), 3);
    assert_eq!(r.marks[1].hit.start, second);
    assert_eq!(r.marks[1].hit.kind, "FIRST_NAME");
    assert_eq!(r.marks[1].label, r.marks[2].label);
    assert_eq!(r.masked(false), "Één contact: ████\n████, ████ en Zoëven.");

    // Even the right half of the last letter should open this occurrence.
    let last = b - vec2(1., 0.);
    gesture(&mut app, &mut r, last, last);
    assert_eq!(app.edit.as_ref().unwrap().index, 1);
    let end = point(&mut app, &mut r, second + "Zoë en".len());
    gesture(&mut app, &mut r, a, end);
    assert_eq!(app.edit.as_ref().unwrap().parts(&r.pages[0])[1], "Zoë en");
    assert_eq!(r.marks[1].value, "Zoë");
    click(&mut app, &mut r, "Toepassen");
    assert_eq!(r.marks[1].value, "Zoë en");
    assert_eq!(r.marks[2].value, "Zoë");
    let dir = tempfile::tempdir()?;
    let file = r.export(&dir.path().join("redacted.txt"), false, |_, _| Ok(()))?;
    assert_eq!(
        std::fs::read_to_string(file)?,
        "Één contact: ████\n████, ████ Zoëven."
    );
    click(&mut app, &mut r, "\u{f0e2}");
    assert_eq!(r.marks[1].value, "Zoë");

    let email = point(&mut app, &mut r, source.find('@').unwrap());
    gesture(&mut app, &mut r, email, email);
    assert_eq!(app.edit.as_ref().unwrap().index, 0);
    click(&mut app, &mut r, "Annuleren");
    assert!(app.edit.is_none());
    click(&mut app, &mut r, "\u{f040}");
    assert_eq!(app.edit.as_ref().unwrap().index, 0);
    click(&mut app, &mut r, "Annuleren");
    app.hide = true;
    gesture(&mut app, &mut r, a, b);
    assert!(app.edit.is_none());
    assert_eq!(app.undo.len(), 1);
    Ok(())
}

#[test]
fn plain_text_selection_uses_utf8_boundaries_and_respects_neighbors() -> Result<()> {
    use document::TextSelection;
    let text = "é 💚 Zoë\nβeta 🏠";
    let mut r = Review::analyze(
        Source::Text(text.into()),
        &Settings::default(),
        false,
        |_, _| Ok(()),
    )?;
    let beta = text.find('β').unwrap();
    let zoe = text.find('Z').unwrap();
    r.marks = vec![
        r.manual_text(0, 0.."é".len(), None),
        r.manual_text(0, zoe..beta - 1, None),
        r.manual_text(0, text.find('🏠').unwrap()..text.len(), None),
    ];
    let mut edit = TextSelection::new(&r, 1).unwrap();
    let p = &r.pages[0];
    assert_eq!(edit.parts(p), [" 💚 ", "Zoë", "\nβeta "]);
    edit.step(false, false);
    assert_eq!(edit.parts(p)[1], "Zo");
    edit.step(false, true);
    edit.step(true, false);
    edit.step(true, false);
    assert_eq!(edit.parts(p)[1], "💚 Zoë");
    edit.select(p, 3..11);
    assert_eq!(edit.parts(p)[1], "Zoë\nβeta");
    edit.select_in_text(0..text.len());
    assert_eq!(edit.parts(p)[1], " 💚 Zoë\nβeta ");
    edit.reset();
    assert_eq!(edit.parts(p)[1], "Zoë");
    assert!(TextSelection::add(&r, r.manual_text(0, 0..beta, None)).is_none());
    edit.select(p, 0..1);
    assert!(edit.apply(&mut r).is_err());
    assert_eq!(r.marks[1].value, "Zoë");
    Ok(())
}
#[test]
fn pasted_search_previews_and_skips_active_marks() -> Result<()> {
    let ctx = Context::default();
    setup(&ctx);
    let source = "€ Zoë\nBos, Zoë Bosman, ZOË BOS en Zoë Bos";
    let mut r = Review::analyze(
        Source::Text(source.into()),
        &Settings::default(),
        false,
        |_, _| Ok(()),
    )?;
    r.marks.clear();
    let mut app = App::default();
    let frame = |app: &mut App, r: &mut Review, events| {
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
    let click = |app: &mut App, r: &mut Review, label: &str| {
        click_label(label, |events| frame(app, r, events));
    };
    let count = |shapes: &[epaint::ClippedShape], color| {
        shapes
            .iter()
            .filter(|s| matches!(&s.shape, Shape::Rect(rect) if rect.fill == color))
            .count()
    };
    let key = |key| Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    click(&mut app, &mut r, "Zoek of voeg tekst toe");
    let preview = frame(&mut app, &mut r, vec![Event::Text("Zoë Bos".into())]);
    assert_eq!(count(&preview, SEARCH_CURRENT), 2);
    assert_eq!(count(&preview, SEARCH_HIT), 3);
    assert_eq!(app.search.text_ranges[0], 2..9);
    assert_eq!(r.masked(true), source);
    frame(&mut app, &mut r, vec![key(Key::ArrowUp)]);
    assert_eq!(app.search.current, 3);
    frame(&mut app, &mut r, vec![key(Key::Enter)]);
    assert_eq!(app.search.current, 0);
    click(&mut app, &mut r, "Alleen hele woorden");
    click(&mut app, &mut r, "\u{f107}");
    assert_eq!(app.search.current, 1);
    click(&mut app, &mut r, "\u{f106}");
    assert!(r.marks.is_empty() && app.undo.is_empty());
    let hits = app.search.hits.as_ref().unwrap();
    assert_eq!(hits.len(), 3);
    r.add_matches(vec![hits[1].clone()], "PERSON");
    click(&mut app, &mut r, "+  Deze");
    assert_eq!(app.search.current, 2);
    assert_eq!(app.undo.len(), 1);
    assert_eq!(r.marks[1].value, "Zoë\nBos");
    assert!(r.masked(false).ends_with("Zoë Bosman, ████ en Zoë Bos"));
    r.marks[0].on = false;
    click(&mut app, &mut r, "+  Deze");
    assert_eq!(app.search.current, 1);
    click(&mut app, &mut r, "+  Deze");
    assert_eq!(app.search.current, 1);
    assert_eq!(r.masked(false), "€ ████, Zoë Bosman, ████ en ████");
    assert!(app.search.whole_words);
    assert_eq!(app.query, "Zoë Bos");
    app.hide = true;
    let preview = frame(&mut app, &mut r, vec![]);
    assert_eq!(
        count(&preview, SEARCH_CURRENT) + count(&preview, SEARCH_HIT),
        0
    );
    app.hide = false;
    frame(&mut app, &mut r, vec![key(Key::Escape)]);
    assert!(app.query.is_empty());
    Ok(())
}

#[test]
fn pasted_search_scrolls_to_distant_match() -> Result<()> {
    let ctx = Context::default();
    setup(&ctx);
    let mut r = Review::analyze(
        Source::Text(format!("Start\n{}End", "regel\n".repeat(90))),
        &Settings::default(),
        false,
        |_, _| Ok(()),
    )?;
    let mut app = App {
        query: "End".into(),
        ..Default::default()
    };
    let mut visible = false;
    for _ in 0..60 {
        let out = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900., 640.))),
                ..Default::default()
            },
            |ctx| {
                app.workspace(ctx, &mut r, false);
            },
        );
        visible = out.shapes.iter().any(|s| {
            matches!(&s.shape, Shape::Rect(rect)
            if rect.fill == SEARCH_CURRENT && s.clip_rect.contains_rect(rect.rect))
        });
        if visible {
            break;
        }
    }
    assert!(visible);
    Ok(())
}

#[test]
fn provenance_tracks_selection_filter_and_history() -> Result<()> {
    use document::{Method, Origin, Reader};
    let mut r = Review {
        source: Source::Pdf(Arc::new(vec![])),
        pages: Arc::new(vec![document::Page::default()]),
        marks: vec![],
    };
    let mut app = App::default();
    let area = Rect::from_min_size(pos2(20., 40.), vec2(80., 16.));
    let i = r.draw(0, area);
    app.select_mark(&r, i);
    assert!(app.pdf_tool == PdfTool::Box && OriginFilter::Boxes.matches(&r.marks[i]));
    let m = &mut r.marks[i];
    m.origin = Origin {
        method: Method::Automatic,
        reader: Reader::Ink {
            profile: Some(ai::Profile::HighAccuracy),
            trocr: false,
            glm: true,
        },
    };
    m.drawn = false;
    m.value = "Berendsen".into();
    m.hit.kind = "PERSON";
    app.select_mark(&r, i);
    assert!(
        app.pdf_tool == PdfTool::Handwriting && r.marks[i].origin.description().contains("GLM-OCR")
    );
    app.origin_filter = OriginFilter::Ink;
    app.filter = "PERSON".into();
    app.search.pattern = Some(document::search_pattern("Berend", false));
    assert!(app.matches(&r.marks[i]));
    app.filter = "ADDRESS".into();
    assert!(!app.matches(&r.marks[i]));
    app.origin_filter = OriginFilter::Manual;
    app.filter.clear();
    assert!(!app.matches(&r.marks[i]));
    app.snapshot(&r);
    r.marks[i].origin = Origin {
        method: Method::Search,
        reader: Reader::Tesseract,
    };
    assert!(app.matches(&r.marks[i]));
    app.select_mark(&r, i);
    assert!(app.pdf_tool == PdfTool::Text && OriginFilter::Text.matches(&r.marks[i]));
    app.history(&mut r, true);
    assert!(OriginFilter::Auto.matches(&r.marks[i]) && OriginFilter::Ink.matches(&r.marks[i]));
    app.history(&mut r, false);
    assert!(OriginFilter::Manual.matches(&r.marks[i]));
    Ok(())
}
