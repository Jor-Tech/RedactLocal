//! Optional, unconfirmed OCR alternatives. Use whole tokens and a small edit
//! budget. Suggestions never enter the export until individually opted in.
use super::*;
use std::sync::LazyLock;

pub struct Suggestion {
    pub hit: Occurrence,
    pub selected: bool,
}

impl Occurrence {
    pub fn source<'a>(&'a self, review: &'a Review) -> &'a Page {
        self.fragment.as_deref().unwrap_or(&review.pages[self.page])
    }
    pub fn text<'a>(&'a self, review: &'a Review) -> &'a str {
        &self.source(review).text[self.range.clone()]
    }
    pub fn ink(&self, review: &Review) -> bool {
        self.source(review).reader(self.range.start).ink()
    }
    fn overlaps(&self, other: &Self) -> bool {
        self.page == other.page
            && (self.boxes == other.boxes
                || (same_source(&self.fragment, &other.fragment)
                    && self.range.start < other.range.end
                    && other.range.start < self.range.end))
    }
}

static TOKEN: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"\w+(?:['’./-]\w+)*").unwrap());

fn variants(text: &str, needle: &str, words: usize, size: usize) -> Vec<Range<usize>> {
    let budget = if size >= 12 { 2 } else { 1 };
    let mut result = Vec::new();
    let mut window = std::collections::VecDeque::with_capacity(words);
    for token in TOKEN.find_iter(text) {
        window.push_back(token.start());
        if window.len() < words {
            continue;
        }
        let span = window.pop_front().unwrap()..token.end();
        let value = &text[span.clone()];
        if value.len() > 4 * (size + budget)
            || value.contains(['\n', '\r'])
            || size.abs_diff(value.chars().count()) > budget + 3
        {
            continue;
        }
        let candidate = value_key(value);
        if candidate != needle
            && size.abs_diff(candidate.chars().count()) <= budget
            && strsim::osa_distance(needle, &candidate) <= budget
        {
            result.push(span);
            window.clear();
        }
    }
    result
}

impl TextSelection {
    pub fn suggestions(&mut self) -> &mut [Suggestion] {
        self.cached.as_mut().map_or(&mut [], |s| &mut s.suggestions)
    }

    pub fn breakdown(&self, review: &Review) -> (usize, usize, usize) {
        let mut pages = HashSet::from([self.mark(review).page]);
        let (mut ink, mut printed) = (1, 0);
        if let Some(search) = &self.cached {
            for hit in search.matches.iter().chain(
                search
                    .suggestions
                    .iter()
                    .filter(|s| s.selected)
                    .map(|s| &s.hit),
            ) {
                pages.insert(hit.page);
                if hit.ink(review) {
                    ink += 1;
                } else {
                    printed += 1;
                }
            }
        }
        (ink, printed, pages.len())
    }

    pub fn occurrence_count(&mut self, review: &Review) -> Result<usize> {
        if !self.all {
            self.cached = None;
            self.preview = None;
            return Ok(1);
        }
        if let Some(search) = &self.cached
            && search.selection == self.selected
            && search.whole_words == self.whole_words
            && search.query == self.transcription
            && search.similar == self.similar
            && search.printed == self.printed
        {
            return Ok(1
                + search.matches.len()
                + search.suggestions.iter().filter(|s| s.selected).count());
        }
        self.preview = None;
        self.cached = None;
        let source = self.mark(review);
        let page = source.text_page(review);
        let span = self.range(page);
        let query = self
            .transcription
            .as_deref()
            .unwrap_or(&page.text[span.clone()]);
        let re = search_pattern(query, self.whole_words)?;
        if self.whole_words && self.transcription.is_none() {
            ensure!(
                re.find_at(&page.text, span.start)
                    .is_some_and(|m| m.range() == span),
                tr("Selecteer een heel woord.", "Select a whole word.")
            );
        }
        let skip = Some((source, span));
        let include = |hit: &Occurrence| self.printed || hit.ink(review);
        let mut matches = review.occurrences(&re, skip.clone());
        matches.retain(include);
        let mut suggestions = vec![];
        if self.similar && self.transcription.is_some() {
            let needle = value_key(query);
            let size = needle.chars().count();
            let words = needle.split_whitespace().count();
            if (5..=64).contains(&size) && words <= 8 {
                let mut hits =
                    review.collect_occurrences(|text| variants(text, &needle, words, size), skip);
                hits.retain(|hit| include(hit) && !matches.iter().any(|exact| hit.overlaps(exact)));
                hits.sort_by_key(|h| h.page);
                suggestions = hits
                    .into_iter()
                    .map(|hit| Suggestion {
                        hit,
                        selected: false,
                    })
                    .collect();
            }
        }
        let count = 1 + matches.len();
        self.cached = Some(OccurrenceSearch {
            selection: self.selected.clone(),
            query: self.transcription.clone(),
            whole_words: self.whole_words,
            similar: self.similar,
            printed: self.printed,
            matches,
            suggestions,
        });
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn line(value: &str, ink: bool) -> Page {
        let area = Rect::from_min_max(pos2(10., 10.), pos2(105., 25.));
        let mut page = Page {
            text: value.into(),
            glyphs: vec![(0, value.len(), 0, area)],
            ..Default::default()
        };
        if ink {
            page.handwriting_start = Some(0);
            page.ink_readers.push((
                0..value.len(),
                Reader::Ink {
                    profile: Some(crate::ai::Profile::Fast),
                    trocr: false,
                    glm: false,
                },
            ));
        }
        page
    }

    fn sample() -> Review {
        Review {
            source: Source::Pdf(Arc::new(vec![])),
            pages: Arc::new(vec![
                line("Berendscn", true),
                line("BERENDSEN", true),
                line("Berendsen", false),
                line("Berendsem", true),
                line("Berends", true),
                line("Berendsenhof", false),
                line("Berendsën", false),
            ]),
            marks: vec![],
        }
    }

    #[test]
    fn corrected_query_printed_toggle_and_confirmed_variants() -> Result<()> {
        let mut r = sample();
        let mut m = r.manual_text(0, 0..9, None);
        m.origin.method = Method::Automatic;
        r.marks.push(m);
        let mut edit = TextSelection::new(&r, 0).unwrap();
        edit.kind = "LAST_NAME";
        edit.all = true;
        edit.whole_words = true;
        edit.similar = true;
        assert_eq!(edit.occurrence_count(&r)?, 1);
        edit.transcription = Some("Berendsen".into());
        assert_eq!(edit.occurrence_count(&r)?, 3);
        assert_eq!(edit.breakdown(&r), (2, 1, 3));
        assert_eq!(edit.suggestions().len(), 2);
        assert!(edit.suggestions().iter().all(|s| !s.selected));
        edit.suggestions()[0].selected = true;
        assert_eq!(edit.occurrence_count(&r)?, 4);
        edit.printed = false;
        assert_eq!(edit.occurrence_count(&r)?, 2);
        assert_eq!(edit.suggestions().len(), 1);
        assert!(!edit.suggestions()[0].selected);
        edit.printed = true;
        edit.whole_words = false;
        assert_eq!(edit.occurrence_count(&r)?, 4);
        edit.whole_words = true;
        assert_eq!(edit.occurrence_count(&r)?, 3);
        edit.suggestions()[0].selected = true;
        assert_eq!(edit.breakdown(&r), (3, 1, 4));
        edit.apply(&mut r)?;
        assert_eq!(r.marks.len(), 4);
        assert_eq!(r.marks[0].origin.method, Method::Automatic);
        assert!(r.marks[0].origin.description().contains("Small"));
        assert_eq!(r.marks[3].value, "Berendsem");
        assert_eq!(r.marks[3].origin.method, Method::Search);
        assert!(r.marks[3].origin.ink());
        assert!(!r.marks[2].origin.ink());
        assert!(
            r.marks
                .iter()
                .all(|m| m.on && m.hit.kind == "LAST_NAME" && m.label == r.marks[0].label)
        );
        assert!(r.find_all(&search_pattern("Berendscn", true)?).is_empty());
        assert_eq!(r.find_all(&search_pattern("Berendsen", true)?).len(), 3);
        Ok(())
    }

    #[test]
    fn handwritten_crop_and_automatic_hits_are_counted_once() -> Result<()> {
        let mut r = sample();
        let crop = Page::handwritten("Berendsen".into(), r.pages[1].glyphs[0].3);
        let mark = r.manual_text(1, 0..9, Some(Arc::new(crop)));
        let mut draft = TextSelection::add(&r, mark).unwrap();
        draft.all = true;
        draft.whole_words = true;
        draft.similar = true;
        assert_eq!(draft.occurrence_count(&r)?, 2);
        assert!(!draft.suggestions().is_empty());
        draft.apply(&mut r)?;
        assert_eq!(r.marks.len(), 2);
        assert_eq!(r.marks[0].origin.method, Method::Selection);
        assert_eq!(r.marks[1].page, 2);
        let mut edit = TextSelection::new(&r, 0).unwrap();
        edit.all = true;
        edit.whole_words = true;
        edit.apply(&mut r)?;
        assert_eq!(r.marks.len(), 2);
        Ok(())
    }

    #[test]
    fn variants_respect_unicode_and_word_boundaries() {
        let text = "Bérendsen Berends Berendsem\nVan Dyk Van Dijk";
        assert_eq!(
            variants(text, "berendsen", 1, 9)
                .into_iter()
                .map(|r| &text[r])
                .collect::<Vec<_>>(),
            ["Bérendsen", "Berendsem"]
        );
        assert!(variants("Van\nDijk", "van dijk", 2, 8).is_empty());
        assert_eq!(variants("Van Djjk", "van dijk", 2, 8).pop(), Some(0..8));
    }
}
