//! Recognition for one selected line. No page detection or remote inference.
use super::*;
use image::{
    Rgb, RgbImage,
    imageops::{FilterType, resize},
};
use std::sync::OnceLock;

const HEIGHT: usize = 48;
const MAX_WIDTH: usize = 1600;
const CLASSES: usize = 18710;

// The pinned export ends with one character per YAML sequence entry. Parse
// just this verified table, preserving order (including the quoted apostrophe).
fn alphabet(config: &str) -> Result<Vec<char>> {
    let (_, entries) = config
        .split_once("  character_dict:\n")
        .context("Missing PP-OCRv6 alphabet")?;
    let mut chars = vec!['\0']; // CTC blank
    for line in entries.lines() {
        let entry = line
            .strip_prefix("  - ")
            .context("Invalid PP-OCRv6 alphabet")?;
        let value = match entry {
            "''''" => "'",
            s if s.starts_with('\'') && s.ends_with('\'') && s.len() > 2 => &s[1..s.len() - 1],
            s => s,
        };
        ensure!(value.chars().count() == 1, "Invalid PP-OCRv6 character");
        chars.push(value.chars().next().unwrap());
    }
    chars.push(' ');
    ensure!(chars.len() == CLASSES, "Invalid PP-OCRv6 alphabet length");
    Ok(chars)
}

struct Reading {
    text: String,
    score: f32,
    spaces: Vec<f32>,
}

fn decode(output: &[f32], alphabet: &[char]) -> Reading {
    let mut text = String::new();
    let mut score = 0.;
    let mut count = 0;
    let mut previous = 0;
    let mut spaces = vec![];
    let steps = output.len() / alphabet.len();
    for (step, row) in output.chunks_exact(alphabet.len()).enumerate() {
        let index = best_class(row);
        let confidence = row[index];
        if index != 0 && index != previous {
            let ch = alphabet[index];
            if ch == ' ' && !text.is_empty() && !text.ends_with(' ') {
                spaces.push((step as f32 + 0.5) / steps as f32);
            }
            text.push(ch);
            if ch != ' ' {
                score += confidence;
                count += 1;
            }
        }
        previous = index;
    }
    spaces.truncate(text.split_whitespace().count().saturating_sub(1));
    Reading {
        spaces,
        text: text.trim().to_owned(),
        score: score / count.max(1) as f32,
    }
}

fn read(
    session: &mut Session,
    alphabet: &[char],
    crop: &RgbImage,
    width: usize,
) -> Result<Reading> {
    let scaled = resize(crop, width as u32, HEIGHT as u32, FilterType::Triangle);
    let stride = width.max(320);
    let mut input = vec![0f32; 3 * HEIGHT * stride];
    for (x, y, pixel) in scaled.enumerate_pixels() {
        for channel in 0..3 {
            input[(channel * HEIGHT + y as usize) * stride + x as usize] =
                f32::from(pixel[2 - channel]) / 127.5 - 1.;
        }
    }
    let input = Tensor::from_array(([1, 3, HEIGHT, stride], input))?;
    let output = session.run(ort::inputs![input])?;
    let (shape, scores) = output[0].try_extract_tensor::<f32>()?;
    ensure!(
        shape.len() == 3 && shape[0] == 1 && shape[2] == CLASSES as i64,
        "Invalid PP-OCRv6 output"
    );
    let mut reading = decode(scores, alphabet);
    for space in &mut reading.spaces {
        *space *= stride as f32 / width as f32;
    }
    Ok(reading)
}

// A form rule can be darker than the ink. Remove long solid rules only
// close to the crop edges, never changing the selected redaction rectangle.
fn remove_rules(crop: &mut RgbImage) {
    let (w, h) = crop.dimensions();
    for y in 0..h {
        if y >= h / 5 && y < h - h / 5 {
            continue;
        }
        let dark = (0..w)
            .filter(|&x| crop[(x, y)].0.iter().all(|&v| v < 170))
            .count();
        if dark * 4 >= w as usize * 3 {
            for x in 0..w {
                crop[(x, y)] = Rgb([255; 3]);
            }
        }
    }
}

pub(super) struct Line {
    pub reader: Reader,
    pub text: String,
    pub score: f32,
    pub raw: Option<String>,
    pub words: Vec<(usize, usize, Rect)>,
}

impl Line {
    pub(super) fn check(
        &mut self,
        page: &PdfPage,
        area: Rect,
        profile: Profile,
        reader: &glm::SecondReader,
        label: &str,
    ) -> Vec<checks::Field> {
        checks::inspect(
            &self.text,
            label,
            self.score,
            self.raw.is_some(),
            profile == Profile::HighAccuracy,
            || {
                let crop = render_line(page, area).ok()?;
                let result = reader.read(&crop);
                if let Reader::Ink { glm, .. } = &mut self.reader {
                    *glm = result.is_some();
                }
                result
            },
        )
    }
}

// The model emits steps rather than precise character coordinates. Split
// only where a predicted space also has a visible vertical gap in the ink.
// Otherwise keep the words together to avoid leaving exposed strokes.
fn word_boxes(
    crop: &RgbImage,
    area: Rect,
    text: &str,
    spaces: &[f32],
) -> Vec<(usize, usize, Rect)> {
    let (w, h) = crop.dimensions();
    let breaks: Vec<_> = text.match_indices(' ').map(|(i, _)| i).collect();
    if breaks.len() != spaces.len() || spaces.is_empty() {
        return vec![(0, text.len(), area)];
    }
    let mut gaps = vec![];
    let mut start = 0;
    for x in 0..w {
        if (0..h).any(|y| crop[(x, y)].0.iter().any(|&v| v < 185)) {
            if start > 0 && x - start >= 2 {
                gaps.push((start + x) as f32 / (2. * w as f32));
            }
            start = x + 1;
        }
    }
    let mut boxes = vec![];
    let mut left = area.left();
    let mut from = 0;
    let padding = area.height() * 0.06;
    for (i, &space) in spaces.iter().enumerate() {
        let Some(&gap) = gaps
            .iter()
            .min_by(|a, b| (*a - space).abs().total_cmp(&(*b - space).abs()))
        else {
            break;
        };
        let split = area.left() + area.width() * gap;
        if (gap - space).abs() * area.width() > area.height() * 0.18
            || split - left < 3. * padding
            || area.right() - split < 3. * padding
        {
            continue;
        }
        boxes.push((
            from,
            breaks[i],
            Rect::from_min_max(pos2(left, area.top()), pos2(split + padding, area.bottom())),
        ));
        from = breaks[i] + 1;
        left = split - padding;
    }
    boxes.push((
        from,
        text.len(),
        Rect::from_min_max(pos2(left, area.top()), area.max),
    ));
    boxes
}

fn render_line(page: &PdfPage, area: Rect) -> Result<RgbImage> {
    let width = (HEIGHT as f32 * area.width() / area.height())
        .round()
        .clamp(16., MAX_WIDTH as f32) as usize;
    let pix = render_crop(page, area, 2 * width, 2 * HEIGHT)?;
    let mut crop = RgbImage::from_raw(pix.width(), pix.height(), pix.samples().to_vec())
        .context("Invalid RGB crop")?;
    remove_rules(&mut crop);
    check_ink(crop.as_raw())?;
    Ok(crop)
}

pub(super) fn recognize(
    page: &PdfPage,
    area: Rect,
    models: Handwriting,
    progress: crate::Progress<'_>,
) -> Result<Line> {
    let crop = render_line(page, area)?;
    recognize_crop(page, area, models, &crop, progress)
}

// The detector sometimes includes wide margins around cursive writing.
// Retry uncertain lines at a larger text scale only if the border is blank.
// Preserve the outer redaction bounds even when recognition uses less paper.
pub(super) fn automatic(page: &PdfPage, area: Rect, models: Handwriting) -> Result<Line> {
    let crop = render_line(page, area)?;
    let first = recognize_crop(page, area, models, &crop, &|_, _| Ok(()));
    if first
        .as_ref()
        .is_ok_and(|r| r.raw.is_some() || r.score >= 0.9)
    {
        return first;
    }
    let (w, h) = crop.dimensions();
    let border = crop
        .enumerate_pixels()
        .filter(|(_, _, p)| p.0.iter().any(|&v| v < 185))
        .map(|(x, y, _)| x.min(w - 1 - x).min(y).min(h - 1 - y))
        .min()
        .unwrap_or(0);
    if border * 100 < h * 10 || area.width() < 2. * area.height() {
        return first;
    }
    let margin = if border * 100 >= h * 14 { 0.15 } else { 0.10 };
    let tighter = area.shrink(area.height() * margin);
    if let Ok(mut other) = recognize(page, tighter, models, &|_, _| Ok(()))
        && first
            .as_ref()
            .map_or(true, |r| other.raw.is_some() || other.score > r.score)
    {
        for (_, _, r) in &mut other.words {
            r.min.y = area.top();
            r.max.y = area.bottom();
        }
        if let Some(word) = other.words.first_mut() {
            word.2.min.x = area.left();
        }
        if let Some(word) = other.words.last_mut() {
            word.2.max.x = area.right();
        }
        return Ok(other);
    }
    first
}

fn recognize_crop(
    page: &PdfPage,
    area: Rect,
    models: Handwriting,
    crop: &RgbImage,
    progress: crate::Progress<'_>,
) -> Result<Line> {
    let width = crop.width() as usize / 2;
    let mut cache = crate::ai::cached_ocr()?;
    let slot = if models.profile == Profile::Fast {
        &mut cache.small
    } else {
        &mut cache.paddle
    };
    let model = if let Some(model) = slot.as_mut() {
        model
    } else {
        let dir = crate::ai::verified_root(models.profile.reader())?;
        slot.insert(crate::ai::LineModel {
            alphabet: alphabet(&std::fs::read_to_string(dir.join("inference.yml"))?)?,
            session: Session::builder()?
                .with_intra_threads(4)?
                .commit_from_file(dir.join("inference.onnx"))?,
        })
    };
    // Compact writing and widely spaced block capitals need different spacing.
    progress(2, 5)?;
    let mut best = read(&mut model.session, &model.alphabet, crop, width)?;
    progress(3, 5)?;
    let compact = read(&mut model.session, &model.alphabet, crop, width * 3 / 4)?;
    drop(cache);
    progress(4, 5)?;
    if compact.score > best.score {
        best = compact;
    }
    ensure!(
        best.text.chars().any(char::is_alphanumeric),
        tr(
            "Geen duidelijke tekst. Selecteer één geschreven regel zonder rand.",
            "No clear text. Select one handwritten line without borders."
        )
    );
    let mut text = suggest(&best.text);
    // A generative English reading must be corroborated by the line recognizer.
    // Never let an unrelated sentence replace Dutch block lettering.
    let mut trocr = false;
    if models.trocr
        && text == best.text
        && best.score < 0.96
        && text.split_whitespace().count() >= 2
        && text.chars().any(|c| c.is_lowercase())
        && !text.chars().any(|c| c.is_numeric())
        && let Ok(other) = english_reading(page, area)
        && agrees(&text, &other)
    {
        text = other;
        trocr = true;
    }
    let raw = (text != best.text).then_some(best.text);
    let words = word_boxes(crop, area, &text, &best.spaces);
    Ok(Line {
        reader: Reader::Ink {
            profile: Some(models.profile),
            trocr,
            glm: false,
        },
        text,
        raw,
        words,
        score: best.score,
    })
}

// Only offer a unique visual substitution for long alphabetic words.
// Don't insert/delete characters, spellcheck names in title case or modify IDs.
fn block_letters(word: &str) -> bool {
    word.len() >= 8
        && word.bytes().all(|c| c.is_ascii_alphabetic())
        && word.bytes().filter(u8::is_ascii_lowercase).count() <= 1
}

fn corrected(word: &str, words: &HashSet<String>) -> String {
    if !block_letters(word) {
        return word.to_owned();
    }
    let lower = word.to_ascii_lowercase();
    if words.contains(&lower) {
        return word.to_ascii_uppercase();
    }
    let mut result = None;
    for (i, c) in lower.char_indices() {
        let alternatives = match c {
            'o' => "dc",
            'd' | 'c' => "o",
            'i' => "ltj",
            'l' | 't' | 'j' => "i",
            'u' => "v",
            'v' => "u",
            _ => continue,
        };
        for other in alternatives.chars() {
            let mut candidate = lower.clone();
            candidate.replace_range(i..i + 1, &other.to_string());
            if words.contains(&candidate) {
                if result.is_some() {
                    return word.to_owned();
                }
                result = Some(candidate.to_ascii_uppercase());
            }
        }
    }
    result.unwrap_or_else(|| word.to_owned())
}

fn suggest(text: &str) -> String {
    static WORDS: OnceLock<HashSet<String>> = OnceLock::new();
    if !text.split_whitespace().any(block_letters) {
        return text.to_owned();
    }
    let words = WORDS.get_or_init(|| {
        let mut words = HashSet::new();
        for name in ["dutch", "british-english"] {
            let path = crate::platform::dictionary(name);
            if let Ok(data) = std::fs::read_to_string(path) {
                words.extend(
                    data.lines()
                        .filter(|s| s.len() >= 8 && s.bytes().all(|b| b.is_ascii_lowercase()))
                        .map(str::to_owned),
                );
            }
        }
        words
    });
    text.split(' ')
        .map(|s| corrected(s, words))
        .collect::<Vec<_>>()
        .join(" ")
}

fn agrees(line: &str, english: &str) -> bool {
    let words = line.split_whitespace().count();
    if english.chars().any(|c| c.is_numeric()) || words != english.split_whitespace().count() {
        return false;
    }
    let similarity = strsim::normalized_levenshtein(&line.to_lowercase(), &english.to_lowercase());
    // On longer cursive lines a few lost strokes can affect several words.
    // Require agreement on word boundaries and most initials in that case.
    similarity >= 0.80
        || (words >= 3
            && similarity >= 0.72
            && line
                .split_whitespace()
                .zip(english.split_whitespace())
                .filter(|(a, b)| a.chars().next() == b.chars().next())
                .count()
                * 4
                >= words * 3)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ctc_repeats_need_a_blank() {
        let symbols = ['\0', 'é', ' '];
        let scores: Vec<_> = [0, 1, 1, 0, 1, 2, 1]
            .into_iter()
            .flat_map(|i| {
                let mut row = [0.; 3];
                row[i] = 1.;
                row
            })
            .collect();
        let reading = decode(&scores, &symbols);
        assert_eq!(reading.text, "éé é");
        assert_eq!(reading.score, 1.);
    }

    #[test]
    fn corrections_are_limited_to_unique_substitutions() {
        let words = ["document", "documenten", "geregeld", "locaties"]
            .map(String::from)
            .into_iter()
            .collect();
        assert_eq!(corrected("OOCUMENT", &words), "DOCUMENT");
        assert_eq!(corrected("DOCUMENt", &words), "DOCUMENT");
        for unchanged in [
            "DOOUMENTEN2",
            "Oocument",
            "OOCU.MENT",
            "DOO",
            "DOCUMENTTE",
            "D0CUMENT",
        ] {
            assert_eq!(corrected(unchanged, &words), unchanged);
        }
        let ambiguous = ["documents", "cocuments"]
            .map(String::from)
            .into_iter()
            .collect();
        assert_eq!(corrected("OOCUMENTS", &ambiguous), "OOCUMENTS");
    }

    #[test]
    fn unrelated_english_guesses_are_rejected() {
        assert!(!agrees("DUTCH WORDS", "Appearances today"));
        assert!(!agrees("reference letters", "reference letter5"));
        assert!(agrees("Please reply soom", "Please reply soon"));
    }

    #[test]
    fn remove_edge_rule_but_keep_ink() {
        let mut crop = RgbImage::from_pixel(100, 50, Rgb([255; 3]));
        for x in 0..100 {
            crop[(x, 49)] = Rgb([0; 3]);
            crop[(x, 25)] = Rgb([0; 3]);
        }
        crop[(20, 1)] = Rgb([0; 3]);
        remove_rules(&mut crop);
        assert_eq!(crop[(5, 49)], Rgb([255; 3]));
        assert_eq!(crop[(5, 25)], Rgb([0; 3]));
        assert_eq!(crop[(20, 1)], Rgb([0; 3]));
    }
}
