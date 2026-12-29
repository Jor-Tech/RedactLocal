use crate::i18n::tr;
use anyhow::{Context, Result};
use regex::Regex;
use std::{
    collections::{HashMap, HashSet},
    sync::LazyLock,
};

pub const CATEGORIES: &str = include_str!("../assets/categories.txt");
pub fn value_key(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

#[derive(Default, Clone)]
pub struct Settings {
    pub off: HashSet<String>,
    pub custom: String,
    pub allowed: String,
    pub ai: bool,
    pub wiki: bool,
    pub handwriting: crate::ai::Handwriting,
}
impl Settings {
    pub fn allowed_keys(&self) -> HashSet<String> {
        self.allowed
            .lines()
            .filter(|v| !v.trim().is_empty())
            .map(value_key)
            .collect()
    }
}
#[derive(PartialEq, Clone, Debug)]
pub struct Hit {
    pub start: usize,
    pub end: usize,
    pub kind: &'static str,
    pub score: u8,
}
impl Hit {
    pub fn value<'a>(&self, s: &'a str) -> &'a str {
        &s[self.start..self.end]
    }
}
struct Rule {
    kind: &'static str,
    group: usize,
    weight: u8,
    re: fancy_regex::Regex,
}
static RULES: LazyLock<Vec<Rule>> = LazyLock::new(|| {
    include_str!("../assets/rules.tsv")
        .lines()
        .chain(include_str!("../assets/extra.tsv").lines())
        .map(|line| {
            let mut f = line.splitn(4, '\t');
            Rule {
                kind: f.next().unwrap(),
                group: f.next().unwrap().parse().unwrap(),
                weight: f.next().unwrap().parse().unwrap(),
                re: fancy_regex::Regex::new(f.next().unwrap())
                    .unwrap_or_else(|e| panic!("{line} {e}")),
            }
        })
        .collect()
});
macro_rules! re {
    ($s:literal) => {{
        static R: LazyLock<Regex> = LazyLock::new(|| Regex::new($s).unwrap());
        &*R
    }};
}
fn digits(s: &str) -> Vec<u32> {
    s.chars().filter_map(|c| c.to_digit(10)).collect()
}
fn luhn(d: &[u32]) -> bool {
    d.iter().any(|&v| v != d[0])
        && d.iter()
            .rev()
            .enumerate()
            .map(|(i, &n)| {
                if i % 2 == 0 {
                    n
                } else if n >= 5 {
                    2 * n - 9
                } else {
                    2 * n
                }
            })
            .sum::<u32>()
            % 10
            == 0
}
fn bsn(d: &[u32]) -> bool {
    (8..=9).contains(&d.len())
        && d.iter().any(|&v| v > 0)
        && d.iter()
            .rev()
            .enumerate()
            .map(|(i, v)| if i == 0 { 10 * v } else { (i as u32 + 1) * v })
            .sum::<u32>()
            % 11
            == 0
}
fn ibans(s: &str, out: &mut Vec<Hit>) {
    for m in re!(r"(?i-u:\b(?:NL|DE|AT|ES|BE|FR|GB|IE|IT|CH|PT|LU|PL|DK|NO|SE|FI|GR|RO|CZ|BG|TR|MT|CY|LT|SK|HU|HR|SI|EE|LV|IS|LI|UA|IL|AE|SA)\d{2})").find_iter(s) {
        let code = m.as_str()[..2].to_ascii_uppercase();
        let len = match code.as_str() {
            "NL" | "FI" => 18,
            "AT" | "LU" | "LT" | "EE" => 20,
            "BE" => 16,
            "ES" | "SE" | "RO" | "CZ" | "SK" | "SA" => 24,
            "FR" | "IT" | "GR" => 27,
            "CH" | "HR" | "LV" | "LI" => 21,
            "PT" => 25,
            "PL" | "CY" | "HU" => 28,
            "NO" => 15,
            "TR" | "IS" => 26,
            "MT" => 31,
            "SI" => 19,
            "UA" => 29,
            "IL" | "AE" => 23,
            _ => 22,
        };
        let mut buf = Vec::new();
        for (i, c) in s[m.start()..].char_indices() {
            if c.is_ascii_alphanumeric() {
                buf.push(c.to_ascii_uppercase() as u8)
            } else if !matches!(c, ' ' | '\u{a0}' | '-' | '\u{202f}') {
                break;
            }
            if buf.len() == len {
                let end = m.start() + i + 1;
                let rem = buf[4..]
                    .iter()
                    .chain(&buf[..4])
                    .fold(0u32, |r, &v| if v.is_ascii_digit() { (r * 10 + (v - b'0') as u32) % 97 } else { (r * 100 + (v - b'A' + 10) as u32) % 97 });
                if rem == 1 || (!s[end..].starts_with(|c: char| c.is_ascii_alphanumeric()) && buf.iter().filter(|v| v.is_ascii_digit()).count() >= 10) {
                    out.push(Hit {
                        start: m.start(),
                        end,
                        kind: "IBAN",
                        score: if rem == 1 { 100 } else { 74 },
                    });
                }
                break;
            }
        }
    }
}
fn names(s: &str, out: &mut Vec<Hit>) {
    static FIRST: LazyLock<HashSet<&str>> =
        LazyLock::new(|| include_str!("../assets/first_names.txt").lines().collect());
    static LAST: LazyLock<HashSet<&str>> =
        LazyLock::new(|| include_str!("../assets/last_names.txt").lines().collect());
    static COMMON: LazyLock<HashSet<&str>> = LazyLock::new(|| {
        include_str!("../assets/common_words_exclude.txt")
            .lines()
            .collect()
    });
    let words: Vec<_> = re!(r"\b\p{L}[\p{L}’'-]*\b").find_iter(s).collect();
    for (i, w) in words.iter().enumerate() {
        let key = w.as_str().to_lowercase();
        if !FIRST.contains(key.as_str()) {
            continue;
        }
        let mut end = w.end();
        let mut prev = end;
        for next in words.iter().skip(i + 1).take(4) {
            if s[prev..next.start()].trim() != "" || s[prev..next.start()].contains('\n') {
                break;
            }
            prev = next.end();
            let word = next.as_str().to_lowercase();
            if matches!(
                word.as_str(),
                "der" | "den" | "de" | "van" | "ter" | "ten" | "von"
            ) {
                continue;
            }
            if LAST.contains(word.as_str())
                || LAST.contains(s[w.end()..prev].trim().to_lowercase().as_str())
                || next.as_str().starts_with(char::is_uppercase)
                || next.start() - w.end() > 4
            {
                end = prev
            }
            break;
        }
        if end > w.end() {
            out.push(Hit {
                start: w.start(),
                end,
                kind: "PERSON",
                score: 93,
            })
        } else if w.as_str().starts_with(char::is_uppercase)
            && (!COMMON.contains(key.as_str())
                || matches!(key.as_str(), "mark" | "frank" | "iris" | "karin" | "rob"))
        {
            out.push(Hit {
                start: w.start(),
                end,
                kind: "FIRST_NAME",
                score: 68,
            })
        }
    }
}
pub fn find(s: &str, term: &str) -> Result<Vec<(usize, usize)>> {
    let pat = Regex::new(&format!("(?i){}", regex::escape(term.trim())))?;
    Ok(pat
        .find_iter(s)
        .filter(|m| !m.is_empty())
        .map(|m| (m.start(), m.end()))
        .collect())
}
pub fn scan(s: &str, cfg: &Settings, mut hits: Vec<Hit>) -> Result<Vec<Hit>> {
    ibans(s, &mut hits);
    names(s, &mut hits);
    for rule in RULES.iter() {
        for result in rule.re.captures_iter(s) {
            let cap = result.context(tr(
                "Patroonlimiet bereikt. Splits de tekst.",
                "Pattern limit reached. Split the text into smaller sections.",
            ))?;
            let Some(m) = cap.get(rule.group) else {
                continue;
            };
            let raw = m.as_str();
            let value = raw.trim();
            let start = m.start() + raw.len() - raw.trim_start().len();
            let mut kind = rule.kind;
            let mut score = rule.weight;
            if value.is_empty() {
                continue;
            }
            match kind {
                "DATE"
                    if re!(
                        r"(?i)(?:geboren op|geboortedatum|birth date|date of birth|dob)[ :]*$"
                    )
                    .is_match(&s[..start]) =>
                {
                    kind = "DATE_OF_BIRTH";
                    score = 99
                }
                "PASSWORD" | "USERNAME" if value.starts_with("(bijv") => continue,
                "PHONE_NUMBER" => {
                    let n = digits(value).len();
                    if !(8..=15).contains(&n) || value.parse::<std::net::Ipv4Addr>().is_ok() {
                        continue;
                    }
                }
                "CREDIT_CARD" if !luhn(&digits(value)) => {
                    if rule.group == 0 {
                        continue;
                    }
                    score = 70
                }
                "IP_ADDRESS"
                    if value.contains(':') && value.parse::<std::net::Ipv6Addr>().is_err() =>
                {
                    continue;
                }
                "NATIONAL_ID"
                    if bsn(&digits(value)) && value.chars().all(|c| c.is_ascii_digit()) =>
                {
                    kind = "BSN";
                    score = 89
                }
                "BSN" if !bsn(&digits(value)) => score = 76,
                "PERSON"
                    if matches!(
                        value.to_lowercase().as_str(),
                        "klantenservice"
                            | "team"
                            | "support"
                            | "p.o. box"
                            | "collega"
                            | "allen"
                            | "allemaal"
                            | "sir"
                            | "madam"
                    ) =>
                {
                    continue;
                }
                "AMOUNT"
                    if !value.contains(|c: char| c.is_ascii_digit()) && !value.starts_with('(') =>
                {
                    continue;
                }
                _ => {}
            }
            hits.push(Hit {
                start,
                end: start + value.len(),
                kind,
                score,
            });
        }
    }
    for term in cfg.custom.lines().map(str::trim).filter(|s| !s.is_empty()) {
        for (start, end) in find(s, term)? {
            hits.push(Hit {
                start,
                end,
                kind: "PERSON",
                score: 101,
            })
        }
    }
    Ok(resolve(s, cfg, hits))
}
// Join intersecting ranges so a lower ranked prediction never loses an exposed tail.
pub fn resolve(s: &str, cfg: &Settings, mut hits: Vec<Hit>) -> Vec<Hit> {
    let allowed = cfg.allowed_keys();
    hits.sort_by_key(|h| (h.start, std::cmp::Reverse(h.end)));
    let mut groups: Vec<Hit> = vec![];
    for h in hits {
        if let Some(last) = groups.last_mut().filter(|l| h.start < l.end) {
            let rank = |v: &Hit| {
                (
                    v.score > 100,
                    matches!(
                        v.kind,
                        "IBAN"
                            | "EMAIL_ADDRESS"
                            | "ACCOUNT_NUMBER"
                            | "BSN"
                            | "DATE_OF_BIRTH"
                            | "KVK_NUMBER"
                            | "CREDIT_CARD"
                            | "API_KEY"
                            | "URL"
                    ),
                    v.score,
                    v.end - v.start,
                )
            };
            if rank(&h) > rank(last) {
                last.kind = h.kind;
                last.score = h.score
            }
            last.end = last.end.max(h.end)
        } else {
            groups.push(h)
        }
    }
    groups.retain(|h| {
        h.score > 100
            || (!cfg.off.contains(h.kind)
                && (allowed.is_empty() || !allowed.contains(&value_key(h.value(s)))))
    });
    groups
}
#[derive(Default)]
pub struct Tags {
    counts: HashMap<&'static str, usize>,
    labels: HashMap<(&'static str, String), String>,
}
impl Tags {
    pub fn assign(&mut self, kind: &'static str, value: &str) -> String {
        self.labels
            .entry((kind, value.to_lowercase()))
            .or_insert_with(|| {
                let n = self.counts.entry(kind).or_default();
                *n += 1;
                format!("<{kind}_{n:02}>")
            })
            .clone()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn labeled() {
        for path in [
            include_str!("../tests/original.json"),
            include_str!("../tests/extra.json"),
        ] {
            let data: Vec<serde_json::Value> = serde_json::from_str(path).unwrap();
            let mut failed = 0;
            for item in data {
                let s = item["text"].as_str().unwrap();
                let got: Vec<_> = scan(s, &Settings::default(), vec![])
                    .unwrap()
                    .iter()
                    .map(|h| (h.kind, h.value(s)))
                    .collect();
                let want: Vec<_> = item["expected"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|e| (e["type"].as_str().unwrap(), e["value"].as_str().unwrap()))
                    .collect();
                if got != want {
                    eprintln!("{s:?} {got:?} expected {want:?}");
                    failed += 1
                }
            }
            assert_eq!(failed, 0);
        }
    }
}
#[cfg(test)]
mod regression {
    use super::*;
    #[test]
    fn settings_and_ranges() -> Result<()> {
        let mut cfg = Settings {
            allowed: "a@example.org".into(),
            custom: "Ægir".into(),
            ..Default::default()
        };
        cfg.off.insert("PHONE_NUMBER".into());
        let s = "📌 Ægir 06 12345678 en A@example.org";
        let hits = scan(s, &cfg, vec![])?;
        assert_eq!(
            hits.iter().map(|h| h.value(s)).collect::<Vec<_>>(),
            ["Ægir"]
        );
        let h = resolve(
            "0123456789",
            &cfg,
            vec![
                Hit {
                    start: 0,
                    end: 6,
                    kind: "PERSON",
                    score: 90,
                },
                Hit {
                    start: 4,
                    end: 10,
                    kind: "PERSON",
                    score: 80,
                },
            ],
        );
        assert_eq!((h[0].start, h[0].end), (0, 10));
        Ok(())
    }
    #[test]
    fn duplicate_values() -> Result<()> {
        let s = "Één 📄 a@example.org\nTwee A@example.org";
        let r = crate::document::Review::analyze(
            crate::document::Source::Text(s.into()),
            &Settings::default(),
            false,
            |_, _| Ok(()),
        )?;
        assert_eq!(
            r.masked(true),
            "Één 📄 <EMAIL_ADDRESS_01>\nTwee <EMAIL_ADDRESS_01>"
        );
        Ok(())
    }
    #[test]
    fn more_context() -> Result<()> {
        for (s, k, v) in [
            (
                "Mijn IBAN is NL91ABNA0417164300.",
                "IBAN",
                "NL91ABNA0417164300",
            ),
            (
                "Mijn nummer is +31 (0)6 1234 5678.",
                "PHONE_NUMBER",
                "+31 (0)6 1234 5678",
            ),
            ("De afspraak staat op 2026-12-17.", "DATE", "2026-12-17"),
            (
                "Stuur naar robin.van.dijk+werk@example.nl.",
                "EMAIL_ADDRESS",
                "robin.van.dijk+werk@example.nl",
            ),
            (
                "Met vriendelijke groet,\nM. de Jong",
                "PERSON",
                "M. de Jong",
            ),
            (
                "Postbus 123, 3500 AA Utrecht",
                "ADDRESS",
                "Postbus 123, 3500 AA Utrecht",
            ),
            ("Bedrag € 12,99", "AMOUNT", "€ 12,99"),
            ("Mijn mobiel is 06-12345678.", "PHONE_NUMBER", "06-12345678"),
            ("Geboren op 20 maart 1985", "DATE_OF_BIRTH", "20 maart 1985"),
            ("Contact: María Pérez", "PERSON", "María Pérez"),
            ("KvK-nummer: 01234567", "KVK_NUMBER", "01234567"),
            ("USER IP 192.168.10.10", "IP_ADDRESS", "192.168.10.10"),
        ] {
            let hits = scan(s, &Settings::default(), vec![])?;
            assert!(
                hits.iter().any(|h| h.kind == k && h.value(s) == v),
                "{s} {hits:?}"
            );
        }
        Ok(())
    }
}

#[test]
fn bilingual_context() -> Result<()> {
    for (text, want, category) in [
        ("[14:03] Zoë-Marthe: call me", "Zoë-Marthe", "PERSON"),
        (
            "Van: Noël Hämmer <noel@example.org>",
            "Noël Hämmer",
            "PERSON",
        ),
        (
            "From: bríana o'neil <b.o'neil@example.net>",
            "b.o'neil@example.net",
            "EMAIL_ADDRESS",
        ),
        (
            "Postadres gewijzigd naar rozenlaan 31, 1234 ab den haag.",
            "rozenlaan 31, 1234 ab den haag",
            "ADDRESS",
        ),
        (
            "Send to 12 Elm Close, SW1A 1AA London.",
            "12 Elm Close, SW1A 1AA London",
            "ADDRESS",
        ),
        ("Werkgever: Example Services", "Example Services", "COMPANY"),
        ("Hi team,\nThanks!", "", ""),
    ] {
        let hits = scan(text, &Settings::default(), vec![])?;
        if want.is_empty() {
            assert!(hits.is_empty(), "{hits:?}");
        } else {
            assert!(
                hits.iter()
                    .any(|h| h.kind == category && h.value(text) == want),
                "{hits:?}"
            );
        }
    }
    Ok(())
}
