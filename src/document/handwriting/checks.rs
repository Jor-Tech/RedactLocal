//! Validate the reading, never guess missing digits or silently rewrite PII.
use super::*;
use regex::Regex;
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reason {
    Uncertain,
    Date,
    Postcode,
    Disagreement,
    Unavailable,
}

#[derive(PartialEq, Debug, Clone)]
pub struct Flag {
    reason: Reason,
    pub alternative: Option<String>,
    pub unavailable: bool,
}

impl Flag {
    pub fn message(&self) -> &'static str {
        match self.reason {
            Reason::Uncertain => tr(
                "Onzekere lezing. Vergelijk met de scan.",
                "Uncertain reading. Compare with the scan.",
            ),
            Reason::Date => tr(
                "Controleer dag, maand en jaartal.",
                "Check the day, month and year.",
            ),
            Reason::Postcode => tr(
                "Controleer de vier cijfers en twee letters van de postcode.",
                "Check the four digits and two letters of the Dutch postcode.",
            ),
            Reason::Disagreement => tr("De twee lezingen verschillen.", "The two readings differ."),
            Reason::Unavailable => tr(
                "GLM-OCR kon dit veld niet controleren.",
                "GLM-OCR could not verify this field.",
            ),
        }
    }
}

#[derive(PartialEq, Debug, Clone)]
pub(in crate::document) struct Field {
    pub span: Range<usize>,
    pub kind: &'static str,
    pub flag: Option<Flag>,
}

fn valid_date(value: &str, birth: bool) -> bool {
    let parts: Vec<_> = value.split(['.', '/', '-']).map(str::trim).collect();
    let [a, b, c] = parts.as_slice() else {
        return false;
    };
    let (d, m, y) = if a.len() == 4 {
        (*c, *b, *a)
    } else {
        (*a, *b, *c)
    };
    if y.len() != 4 || d.len() > 2 || m.len() > 2 {
        return false;
    }
    let (Ok(day), Ok(month), Ok(year)) = (d.parse::<u32>(), m.parse::<u32>(), y.parse::<u32>())
    else {
        return false;
    };
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let days = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return false,
    };
    if year == 0 || day == 0 || day > days {
        return false;
    }
    if birth {
        let days_before = |y: u32| {
            let n = y - 1;
            n * 365 + n / 4 - n / 100 + n / 400
        };
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
            / 86400;
        let ordinal =
            [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334][month as usize - 1] + day - 1
                + u32::from(leap && month > 2);
        let today = days_before(1970) + now as u32;
        let date = days_before(year) + ordinal;
        return date <= today && today - date <= 125 * 366;
    }
    true
}

fn valid_postcode(value: &str) -> bool {
    static VALID: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^[1-9][0-9]{3}\s*[A-Za-z]{2}$").unwrap());
    VALID.is_match(value)
}

// Numeric shapes also catch common OCR substitutions. Do not treat standalone
// years, telephone numbers or arbitrary words as Dutch postcodes.
static DATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b[0-9oil]{1,4}\s*[./-]\s*[0-9oil]{1,2}\s*[./-]\s*[0-9oil]{1,4}\b").unwrap()
});
static BIRTH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:geboortedatum|geboren op|date of birth|birth date|dob)\b[:\s]*").unwrap()
});
static POST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b[0-9oil](?:[. ]?[0-9oil]){3}[\s.-]*(?:[a-z][. ]?[a-z0-9]|[0-9][a-z])\b")
        .unwrap()
});
static CODE_LABEL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(?:postcode|postal code|post code)\b[:\s]*").unwrap());

fn normalized(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

pub(super) fn inspect(
    text: &str,
    label: &str,
    score: f32,
    changed: bool,
    high: bool,
    second: impl FnOnce() -> Option<String>,
) -> Vec<Field> {
    let uncertain = score < 0.90 || changed || text.contains(['|', '�']);
    let mut fields = vec![];
    let numeric = |s: &str| s.bytes().filter(u8::is_ascii_digit).count() >= 3;
    let after_birth = BIRTH.find(label).is_some_and(|b| b.end() == label.len());
    let after_code = CODE_LABEL
        .find(label)
        .is_some_and(|b| b.end() == label.len());
    for m in DATE.find_iter(text).filter(|m| numeric(m.as_str())) {
        let birth = (after_birth && m.start() == 0)
            || BIRTH
                .find(&text[..m.start()])
                .is_some_and(|b| b.end() == m.start());
        let kind = if birth { "DATE_OF_BIRTH" } else { "DATE" };
        fields.push((
            m.range(),
            kind,
            (!valid_date(m.as_str(), birth)).then_some(Reason::Date),
        ));
    }
    for m in POST.find_iter(text).filter(|m| numeric(m.as_str())) {
        if !fields
            .iter()
            .any(|(r, _, _)| r.start < m.end() && m.start() < r.end)
        {
            fields.push((
                m.range(),
                "ADDRESS",
                (!valid_postcode(m.as_str())).then_some(Reason::Postcode),
            ));
        }
    }
    for (label, kind, reason) in [
        (&*BIRTH, "DATE_OF_BIRTH", Reason::Date),
        (&*CODE_LABEL, "ADDRESS", Reason::Postcode),
    ] {
        if let Some(prefix) = label.find(text) {
            let value = &text[prefix.end()..];
            if value.contains(|c: char| c.is_ascii_digit())
                && !fields.iter().any(|(r, _, _)| r.start == prefix.end())
            {
                fields.push((prefix.end()..text.len(), kind, Some(reason)));
            }
        }
    }
    if fields.is_empty() {
        let compact: String = text.split_whitespace().collect();
        if after_birth && numeric(text) {
            fields.push((0..text.len(), "DATE_OF_BIRTH", Some(Reason::Date)));
        } else if (after_code && numeric(text))
            || (compact.len() == 5
                && compact.as_bytes()[..4].iter().all(u8::is_ascii_digit)
                && compact.as_bytes()[4].is_ascii_alphabetic())
        {
            fields.push((0..text.len(), "ADDRESS", Some(Reason::Postcode)));
        } else if compact.len() == 8 && compact.bytes().all(|c| c.is_ascii_digit()) {
            fields.push((0..text.len(), "DATE", Some(Reason::Date)));
        } else if uncertain {
            fields.push((0..text.len(), "HANDMATIG", Some(Reason::Uncertain)));
        } else {
            return vec![];
        }
    }
    let other = high.then(second).flatten();
    let unavailable = high && other.is_none();
    let different = other.filter(|s| normalized(s) != normalized(text));
    fields
        .into_iter()
        .map(|(span, kind, invalid)| {
            let reason = invalid.or_else(|| {
                if different.is_some() {
                    Some(Reason::Disagreement)
                } else if uncertain {
                    Some(Reason::Uncertain)
                } else if unavailable {
                    Some(Reason::Unavailable)
                } else {
                    None
                }
            });
            // Only offer an editable alternative when it describes the entire selection.
            let flag = reason.map(|reason| Flag {
                reason,
                unavailable,
                alternative: different.clone().filter(|_| span == (0..text.len())),
            });
            Field { span, kind, flag }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inspect(
        text: &str,
        score: f32,
        changed: bool,
        high: bool,
        second: impl FnOnce() -> Option<String>,
    ) -> Vec<Field> {
        super::inspect(text, "", score, changed, high, second)
    }

    #[test]
    fn separate_form_labels() {
        for (text, label, kind) in [
            ("01/01/2999", "Geboortedatum:", "DATE_OF_BIRTH"),
            ("1234", "Postal code", "ADDRESS"),
        ] {
            let fields = super::inspect(text, label, 0.98, false, false, || panic!());
            assert_eq!(fields[0].kind, kind);
            assert!(fields[0].flag.is_some());
        }
    }

    #[test]
    fn handwritten_calendar_and_dutch_postcode() {
        for text in [
            "31-04-1990",
            "29/02/1900",
            "12-13-1987",
            "01-01-85",
            "Geboortedatum: 01-01-2999",
            "Date of birth 12-O3-1993",
            "DOB: 01011980",
            "Postcode 123",
            "12.34AB",
            "1234 B",
            "0123 AB",
            "1O21yk",
            "5659 J0",
            "2010V6",
        ] {
            let fields = inspect(text, 0.99, false, false, || panic!());
            assert!(fields.iter().any(|f| f.flag.is_some()), "{text}");
        }
        for text in [
            "29-02-2000",
            "1985-01-31",
            "Geboortedatum 7/7/1988",
            "1234 AB",
            "5357 mF",
            "1021yk",
        ] {
            let fields = inspect(text, 0.99, false, false, || panic!());
            assert_eq!(fields.len(), 1, "{text}");
            assert!(fields[0].flag.is_none(), "{text}");
        }
        for text in [
            "2020",
            "Boonstra",
            "Kerkstraat 12",
            "06 12345678",
            "Postcode",
        ] {
            assert!(
                inspect(text, 0.99, false, true, || panic!()).is_empty(),
                "{text}"
            );
        }
    }

    #[test]
    fn selective_second_reading_and_fallback() {
        let flags = inspect("1234 AB", 0.98, false, true, || Some("1234ab".into()));
        assert!(flags[0].flag.is_none());
        let flags = inspect("1234 AB", 0.98, false, true, || Some("1234 AD".into()));
        let flag = flags[0].flag.as_ref().unwrap();
        assert_eq!(flag.reason, Reason::Disagreement);
        assert_eq!(flag.alternative.as_deref(), Some("1234 AD"));
        let flags = inspect("Van Dyk", 0.75, false, true, || None);
        assert!(flags[0].flag.as_ref().unwrap().unavailable);
        let flags = inspect("31-02-1992", 0.98, false, true, || {
            Some("31-02-1992".into())
        });
        assert_eq!(flags[0].flag.as_ref().unwrap().reason, Reason::Date);
    }

    #[test]
    fn invalid_field_is_protected_until_reviewed() -> Result<()> {
        let area = Rect::from_min_max(pos2(10., 10.), pos2(120., 48.));
        let mut page = Page::handwritten("1234 A8".into(), area);
        page.fields = inspect(&page.text, 0.98, false, true, || Some("1234 AB".into()));
        let mut hits = vec![];
        page.add_checked_fields(&mut hits, &Settings::default());
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].kind, "ADDRESS");
        let mut excluded = Settings::default();
        excluded.off.insert("ADDRESS".into());
        let mut skipped = vec![];
        page.add_checked_fields(&mut skipped, &excluded);
        assert!(skipped.is_empty());
        let mut doc = PdfDocument::new();
        doc.new_page(mupdf::Size::A5)?;
        let mut bytes = vec![];
        doc.write_to(&mut bytes)?;
        let mut review = Review {
            source: Source::Pdf(Arc::new(bytes)),
            pages: Arc::new(vec![Page::default()]),
            marks: vec![],
        };
        let mark = review.manual_text(0, 0..page.text.len(), Some(Arc::new(page)));
        assert!(mark.check.is_some() && mark.on);
        review.marks.push(mark);
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("unconfirmed.pdf");
        review.export(&path, false, |_, _| Ok(()))?;
        let (image, bounds) = render(&std::fs::read(path)?, 0)?;
        let scale = image.width() as f32 / bounds.width();
        let center = area.center() * scale;
        assert_eq!(
            image[(center.x as usize, center.y as usize)],
            eframe::egui::Color32::BLACK
        );
        let mut edit = TextSelection::new(&review, 0).unwrap();
        edit.transcription = review.marks[0].check.as_ref().unwrap().alternative.clone();
        edit.apply(&mut review)?;
        let mark = &review.marks[0];
        assert!(mark.check.is_none() && mark.on);
        assert_eq!(mark.boxes, [area]);
        assert_eq!(mark.value, "1234 AB");
        Ok(())
    }
}
