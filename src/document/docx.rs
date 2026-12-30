//! Treat a Word package as an input only. Never copy relationships, tracked
//! revisions, media, hyperlinks or metadata into a redacted document.
use crate::i18n::tr;
use anyhow::{Context, Result, ensure};
use quick_xml::{NsReader, escape::resolve_predefined_entity, events::Event, name::ResolveResult};
use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
};
use zip::ZipArchive;

const WORD: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const STRICT: &str = "http://purl.oclc.org/ooxml/wordprocessingml/main";
const MAIN: &str = "word/document.xml";
const MAX_XML: u64 = 32 * 1024 * 1024;

fn load(path: &Path) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    const MAX_FILE: u64 = 128 * 1024 * 1024;
    File::open(path)?
        .take(MAX_FILE + 1)
        .read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= MAX_FILE,
        tr("DOCX is groter dan 128 MB.", "DOCX exceeds 128 MB.")
    );
    Ok(bytes)
}

pub fn open(path: &Path) -> Result<super::Source> {
    let bytes = load(path)?;
    // Validate the selected XML against the same snapshot that will be rendered.
    let text = read_parts(&bytes)?;
    let limits = rdocx::PackageReadLimits {
        max_entries: 10_000,
        max_part_uncompressed_bytes: 128 * 1024 * 1024,
        max_total_uncompressed_bytes: 256 * 1024 * 1024,
    };
    // Use the bundled fonts and the final revision view on every platform.
    // No original package or intermediate PDF is written to the filesystem.
    let rendered = rdocx::Document::from_bytes_with_limits(&bytes, limits)
        .and_then(|document| document.to_pdf());
    match rendered {
        Ok(pdf) => Ok(super::Source::Word(std::sync::Arc::new(pdf))),
        Err(_) if !text.trim().is_empty() => Ok(super::Source::WordText(text)),
        Err(_) => anyhow::bail!(tr(
            "De Word-opmaak kon niet worden geladen en er is geen leesbare tekst.",
            "Could not render the Word document and no readable text was found."
        )),
    }
}

#[cfg(test)]
fn read(path: &Path) -> Result<String> {
    let text = read_parts(&load(path)?)?;
    ensure!(!text.trim().is_empty(), "Empty Word text");
    Ok(text)
}

fn read_parts(bytes: &[u8]) -> Result<String> {
    let mut archive = ZipArchive::new(std::io::Cursor::new(bytes)).context(tr(
        "Dit is geen leesbaar DOCX-bestand. Verwijder eerst eventuele wachtwoordbeveiliging.",
        "Cannot read this DOCX file. Remove any password protection first.",
    ))?;
    ensure!(archive.len() <= 10_000, "Too many DOCX parts");
    let mut names = Vec::new();
    for name in archive.file_names_raw() {
        let Ok(name) = std::str::from_utf8(name) else {
            continue;
        };
        let Some(part) = name
            .strip_prefix("word/")
            .and_then(|n| n.strip_suffix(".xml"))
        else {
            continue;
        };
        let numbered = |prefix| {
            part.strip_prefix(prefix)
                .is_some_and(|id| id.bytes().all(|b| b.is_ascii_digit()))
        };
        let order = if numbered("header") {
            0
        } else if name == MAIN {
            1
        } else if matches!(part, "footnotes" | "endnotes") {
            2
        } else if numbered("footer") {
            3
        } else {
            continue;
        };
        names.push((order, name.to_owned()));
    }
    names.sort();
    ensure!(
        names.iter().any(|(_, n)| n == MAIN),
        "Missing word/document.xml"
    );
    let mut budget = MAX_XML;
    let mut result = String::new();
    for (_, name) in names {
        let file = archive.by_name(&name)?;
        ensure!(file.size() <= budget, "DOCX XML exceeds 32 MB");
        let mut xml = String::new();
        file.take(budget + 1).read_to_string(&mut xml)?;
        budget = budget
            .checked_sub(xml.len() as u64)
            .context("DOCX XML exceeds 32 MB")?;
        let text = extract(&xml, name == MAIN)?;
        if !text.trim().is_empty() {
            if !result.is_empty() {
                result.push_str("\n\n");
            }
            result.push_str(&text);
        }
    }
    Ok(result)
}

fn extract(xml: &str, main: bool) -> Result<String> {
    let mut reader = NsReader::from_str(xml);
    reader.config_mut().expand_empty_elements = true;
    let mut text = String::new();
    let mut depth = 0usize;
    let mut skip = None;
    let mut in_text = false;
    let mut run = None;
    let mut body = false;
    let mut root = false;
    loop {
        let (ns, event) = reader.read_resolved_event()?;
        let word = matches!(&ns, ResolveResult::Bound(n) if n.0 == WORD.as_bytes() || n.0 == STRICT.as_bytes());
        match event {
            Event::Start(e) => {
                depth += 1;
                ensure!(depth <= 256, "Excessive DOCX nesting");
                let local = e.local_name();
                let tag = local.as_ref();
                if depth == 1 {
                    ensure!(
                        !root && word && (!main || tag == b"document"),
                        "Invalid Word XML root"
                    );
                    root = true;
                }
                if skip.is_some() {
                    continue;
                }
                // Paragraph tab stops are formatting, not inserted tab characters.
                if (word && matches!(tag, b"del" | b"moveFrom" | b"pPr" | b"rPrChange"))
                    || (!word && tag == b"Fallback")
                {
                    skip = Some(depth);
                } else if word {
                    match tag {
                        b"body" if depth == 2 => body = true,
                        b"r" => run = Some(depth),
                        b"vanish" | b"webHidden" if run.is_some() => {
                            let mut hidden = true;
                            for attr in e.attributes() {
                                let attr = attr?;
                                if attr.key.local_name().as_ref() == b"val" {
                                    hidden =
                                        !matches!(attr.value.as_ref(), b"0" | b"off" | b"false");
                                }
                            }
                            if hidden {
                                skip = run;
                            }
                        }
                        b"t" => in_text = true,
                        b"tab" | b"ptab" => text.push('\t'),
                        b"br" | b"cr" => text.push('\n'),
                        b"noBreakHyphen" => text.push('-'),
                        _ => {}
                    }
                }
            }
            Event::End(e) => {
                if run == Some(depth) {
                    run = None;
                }
                if skip == Some(depth) {
                    skip = None;
                } else if skip.is_none() && word {
                    match e.local_name().as_ref() {
                        b"t" => in_text = false,
                        b"p" => text.push('\n'),
                        b"tc" => {
                            if text.ends_with('\n') {
                                text.pop();
                            }
                            text.push('\t');
                        }
                        b"tr" => {
                            if text.ends_with('\t') {
                                text.pop();
                            }
                            text.push('\n');
                        }
                        _ => {}
                    }
                }
                depth = depth.checked_sub(1).context("Unmatched Word element")?;
            }
            Event::Text(t) if in_text && skip.is_none() => text.push_str(&t.decode()?),
            Event::CData(t) if in_text && skip.is_none() => text.push_str(&t.decode()?),
            Event::GeneralRef(r) if in_text && skip.is_none() => {
                if let Some(ch) = r.resolve_char_ref()? {
                    text.push(ch);
                } else {
                    text.push_str(
                        resolve_predefined_entity(&r.decode()?).context("Unknown XML entity")?,
                    );
                }
            }
            Event::DocType(_) => anyhow::bail!("DOCTYPE is not supported in Word documents"),
            Event::Eof => break,
            _ => {}
        }
    }
    ensure!(depth == 0 && root && (!main || body), "Incomplete Word XML");
    if text.ends_with('\n') {
        text.pop();
    }
    Ok(text)
}

impl super::Page {
    fn native_text(&self) -> &str {
        let end = self
            .tesseract_start
            .or(self.handwriting_start)
            .unwrap_or(self.text.len());
        &self.text[..end]
    }
}

impl super::Review {
    pub fn has_word_text(&self) -> bool {
        self.pages
            .iter()
            .any(|page| !page.native_text().trim().is_empty())
    }

    pub fn word_original_text(&self) -> String {
        self.pages
            .iter()
            .map(|page| page.native_text())
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    /// Build a new PDF solely from opaque, redacted RGB pages. Never transfer
    /// PDF objects, including resources, structure trees and annotations.
    pub(super) fn write_word_pdf(
        &self,
        bytes: &[u8],
        out: &mut impl Write,
        tags: bool,
        progress: &impl Fn(usize, usize) -> Result<()>,
    ) -> Result<()> {
        use mupdf::{
            Colorspace, Matrix, PageImageSource, Size,
            pdf::{PdfDocument, PdfWriteOptions},
        };
        let mut source = PdfDocument::from_bytes(bytes)?;
        let mut clean = PdfDocument::new();
        let n = self.pages.len();
        ensure!(
            source.page_count()? as usize == n,
            "Word page count changed"
        );
        for i in 0..n {
            progress(i, n + 1)?;
            let page = super::redact_page(&mut source, i, &self.areas(i)?, tags, true)?;
            let size = page.bounds()?;
            let scale = super::scale_for(&page, 200. / 72.)?;
            let pixels = page.to_pixmap(
                &Matrix::new_scale(scale, scale),
                &Colorspace::device_rgb(),
                false,
                false,
            )?;
            // MuPDF otherwise keeps each raw RGB image until write_to (about
            // 11 MB per A4 page). Compress each page losslessly before adding it.
            let mut encoder =
                flate2::write::ZlibEncoder::new(mupdf::Buffer::new(), flate2::Compression::fast());
            ensure!(
                pixels.stride() as usize == pixels.width() as usize * 3,
                "Unexpected RGB row size"
            );
            encoder.write_all(pixels.samples())?;
            let data = encoder.finish()?;
            let mut image = clean.new_dict()?;
            image.dict_put("Type", clean.new_name("XObject")?)?;
            image.dict_put("Subtype", clean.new_name("Image")?)?;
            image.dict_put("Width", clean.new_int(pixels.width() as i32)?)?;
            image.dict_put("Height", clean.new_int(pixels.height() as i32)?)?;
            image.dict_put("ColorSpace", clean.new_name("DeviceRGB")?)?;
            image.dict_put("BitsPerComponent", clean.new_int(8)?)?;
            image.dict_put("Filter", clean.new_name("FlateDecode")?)?;
            let xref = clean.add_stream(&data, Some(&image), true)?.as_indirect()?;
            let mut dest = clean.new_page(Size::new(size.width(), size.height()))?;
            dest.insert_image(
                &mut clean,
                dest.bounds()?,
                PageImageSource::ExistingXref(xref),
                Default::default(),
            )?;
        }
        progress(n, n + 1)?;
        let mut opts = PdfWriteOptions::default();
        opts.set_compress(true).set_compress_images(true);
        clean.write_to_with_options(out, opts)?;
        Ok(())
    }

    /// Build clipboard text from the same pages the user reviewed. Source XML
    /// can have a different reading order and cannot safely use these offsets.
    pub(super) fn word_text(&self, tags: bool) -> Result<String> {
        let mut pages = Vec::new();
        for (i, page) in self.pages.iter().enumerate() {
            let areas = self.areas(i)?;
            // Exclude the supplemental OCR/handwriting layer and any images.
            let end = page.native_text().len();
            let mut out = String::new();
            let mut pos = 0;
            let mut previous = None;
            for &(start, stop, _, glyph) in page.glyphs.iter().take_while(|g| g.0 < end) {
                let covering = areas
                    .iter()
                    .position(|(r, _)| r.intersect(glyph).is_positive());
                let gap = &page.text[pos..start];
                if covering.is_none() || previous != covering || gap.contains('\n') {
                    out.push_str(gap);
                    if let Some(index) = covering {
                        out.push_str(if tags {
                            &areas[index].1
                        } else {
                            "████"
                        });
                    }
                }
                if covering.is_none() {
                    out.push_str(&page.text[start..stop]);
                }
                previous = covering;
                pos = stop;
            }
            out.push_str(&page.text[pos..end]);
            if !out.trim().is_empty() {
                pages.push(out);
            }
        }
        ensure!(
            !pages.is_empty(),
            tr(
                "Dit Word-document bevat geen selecteerbare tekst.",
                "This Word document has no selectable text."
            )
        );
        Ok(pages.join("\n\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Review, Settings, Source};
    use zip::{ZipWriter, write::SimpleFileOptions};

    #[test]
    fn sample_form_redacts_email_in_table_and_body() -> Result<()> {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/docs/RedactLocal-testformulier.docx");
        let review = Review::analyze(open(&path)?, &Settings::default(), false, |_, _| Ok(()))?;
        assert!(matches!(review.source, Source::Word(_)));
        let email = "zoe.vandijk@example.org";
        assert_eq!(
            review
                .marks
                .iter()
                .filter(|m| m.on && m.value == email && !m.boxes.is_empty())
                .count(),
            2
        );
        let text = review.clipboard_text(true)?;
        assert!(!text.contains(email));
        assert_eq!(text.matches("<EMAIL_ADDRESS_01>").count(), 2);
        Ok(())
    }

    #[test]
    fn word_exports_only_redacted_pdf_and_copies_reviewed_text() -> Result<()> {
        use super::super::{Page, render};
        use mupdf::{MetadataName, pdf::PdfDocument};
        use rdocx::{Document, Length};
        let dir = tempfile::tempdir()?;
        let original = dir.path().join("Word.docx");
        let mut word = Document::new();
        word.set_title("SecretTitle771");
        word.set_author("SecretAuthor772");
        let url = word.add_hyperlink_relationship("mailto:hidden@example.org");
        word.add_paragraph("Public ").add_hyperlink("Link", &url);
        word.add_paragraph("Email: anouk")
            .add_run("@\u{200b}example.org")
            .bold(true);
        let mut table = word.add_table(1, 2);
        table.cell(0, 0).unwrap().set_text("Table");
        table.cell(0, 1).unwrap().set_text("PrivateCell");
        word.add_picture(
            include_bytes!("../../assets/redactlocal.png"),
            "logo.png",
            Length::emu(457200),
            Length::emu(457200),
        );
        word.add_paragraph("Second page").page_break_before(true);
        word.add_paragraph("anouk@example.org");
        std::fs::write(&original, word.to_bytes()?)?;
        let mut review =
            Review::analyze(open(&original)?, &Settings::default(), false, |_, _| Ok(()))?;
        let Source::Word(source) = review.source.clone() else {
            panic!("Word layout missing")
        };
        assert_eq!(review.pages.len(), 2);
        let input = PdfDocument::from_bytes(&source)?;
        let first = input.load_pdf_page(0)?;
        assert!(!first.images()?.is_empty());
        assert_eq!(input.metadata(MetadataName::Title)?, "SecretTitle771");
        assert!(first.links()?.next().is_some());
        assert_eq!(
            review
                .marks
                .iter()
                .filter(|m| m.value == "anouk@example.org")
                .count(),
            2,
            "{:?}",
            review.pages.iter().map(|p| &p.text).collect::<Vec<_>>()
        );
        let mark = review
            .marks
            .iter()
            .find(|m| m.value == "anouk@example.org" && m.page == 0)
            .unwrap();
        let sample = mark.boxes[0].center();
        let cell = review.find_all(&super::super::search_pattern("PrivateCell", true)?);
        assert_eq!(cell.len(), 1);
        let drawn = review.draw(0, cell[0].boxes[0]);
        // Fragment offsets can refer to an entirely different text layer.
        review.link_crop(
            drawn,
            Page {
                text: "Wrong reading".into(),
                ..Default::default()
            },
        );
        let unchecked = review
            .marks
            .iter()
            .position(|m| m.page == 1 && m.value == "anouk@example.org")
            .unwrap();
        review.marks[unchecked].on = false;
        assert_eq!(
            review
                .clipboard_text(false)?
                .matches("anouk@example.org")
                .count(),
            1
        );
        review.marks[unchecked].on = true;
        for tags in [false, true] {
            let path = dir.path().join(format!("{tags}.docx"));
            assert!(review.export(&path, tags, |_, _| Ok(())).is_err());
            assert!(!path.exists());
            let saved = review.clipboard_text(tags)?;
            for expected in [
                "Public",
                "Link",
                "Table",
                "Second page",
                if tags {
                    "<EMAIL_ADDRESS_01>"
                } else {
                    "████"
                },
            ] {
                assert!(saved.contains(expected), "{saved}");
            }
            for private in [
                "PrivateCell",
                "anouk",
                "example.org",
                "Wrong reading",
                "SecretTitle",
                "SecretAuthor",
            ] {
                assert!(!saved.contains(private), "{saved}");
            }
            let path = dir.path().join(format!("{tags}.pdf"));
            review.export(&path, tags, |_, _| Ok(()))?;
            let bytes = std::fs::read(path)?;
            let output = PdfDocument::from_bytes(&bytes)?;
            assert_eq!(output.page_count()?, 2);
            for key in [MetadataName::Title, MetadataName::Author] {
                assert!(output.metadata(key).unwrap_or_default().is_empty());
            }
            for index in 0..2 {
                let page = output.load_pdf_page(index)?;
                assert_eq!(page.bounds()?, input.load_pdf_page(index)?.bounds()?);
                assert!(Page::extract(&page)?.text.is_empty());
                assert_eq!(page.images()?.len(), 1);
                assert_eq!(page.links()?.count(), 0);
                assert_eq!(page.annotations().count(), 0);
            }
            let (image, bounds) = render(&bytes, 0)?;
            let pixel = image[(
                (sample.x * image.width() as f32 / bounds.width()) as usize,
                (sample.y * image.height() as f32 / bounds.height()) as usize,
            )];
            if !tags {
                assert_eq!(pixel, eframe::egui::Color32::BLACK);
            }
            assert!(
                image
                    .pixels
                    .iter()
                    .any(|p| p.g() > p.r().saturating_add(50)),
                "Logo lost"
            );
        }
        let cancel = dir.path().join("cancel.pdf");
        assert!(
            review
                .export(&cancel, false, |i, _| {
                    ensure!(i == 0, "Cancel");
                    Ok(())
                })
                .is_err()
        );
        assert!(!cancel.exists());
        Ok(())
    }

    #[test]
    fn word_text_fallback_only_copies_reviewed_text() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let original = dir.path().join("Formulier.DOCX");
        let mut zip = ZipWriter::new(File::create(&original)?);
        for (part, xml) in [
            (
                "header1.xml",
                "<x:hdr><x:p><x:r><x:t>Kop &amp; résumé</x:t></x:r></x:p></x:hdr>",
            ),
            (
                "document.xml",
                r#"<x:document><x:body>
            <x:p><x:r><x:t>Mail: zo</x:t></x:r><x:r><x:t>e&#64;example.org</x:t></x:r></x:p>
            <x:p><x:pPr><x:tabs><x:tab x:pos="600"/></x:tabs></x:pPr><x:r><x:rPr><x:vanish/></x:rPr><x:t>Hidden</x:t></x:r><x:del><x:r><x:delText>Deleted</x:delText></x:r></x:del><x:r><x:instrText>SecretLink</x:instrText><x:t>&lt;test&gt;</x:t></x:r></x:p>
            <x:tbl><x:tr><x:tc><x:p><x:r><x:t>Code</x:t></x:r></x:p></x:tc><x:tc><x:p><x:r><x:t>Zoë</x:t></x:r></x:p></x:tc></x:tr></x:tbl>
            </x:body></x:document>"#,
            ),
            (
                "footer1.xml",
                "<x:ftr><x:p><x:r><x:t>Voet</x:t></x:r></x:p></x:ftr>",
            ),
            (
                "comments.xml",
                "<x:comments><x:t>CommentSecret</x:t></x:comments>",
            ),
            ("media/image.png", "image"),
        ] {
            zip.start_file(format!("word/{part}"), SimpleFileOptions::default())?;
            zip.write_all(
                xml.replacen('>', &format!(" xmlns:x=\"{WORD}\">"), 1)
                    .as_bytes(),
            )?;
        }
        zip.finish()?;
        let text = read(&original)?;
        assert_eq!(
            text,
            "Kop & résumé\n\nMail: zoe@example.org\n<test>\nCode\tZoë\n\nVoet"
        );
        let mut review = Review::analyze(
            Source::WordText(text),
            &Settings::default(),
            false,
            |_, _| Ok(()),
        )?;
        assert!(review.marks.iter().any(|m| m.value == "zoe@example.org"));
        let hits = review.find_all(&super::super::search_pattern("Zoë", true)?);
        assert_eq!(hits.len(), 1);
        review.add_matches(hits, "PERSON");
        for tags in [true, false] {
            assert_eq!(review.source.export_extension(), None);
            for ext in ["pdf", "docx", "txt"] {
                let path = dir.path().join(format!("copy.{ext}"));
                assert!(review.export(&path, tags, |_, _| Ok(())).is_err());
                assert!(!path.exists());
            }
            let saved = review.clipboard_text(tags)?;
            assert!(!saved.contains("zoe@") && !saved.contains("Zoë"));
            assert!(saved.contains(if tags {
                "<EMAIL_ADDRESS_01>"
            } else {
                "████"
            }));
            for secret in [
                "zoe@",
                "Zoë",
                "Deleted",
                "SecretLink",
                "CommentSecret",
                "Hidden",
            ] {
                assert!(!saved.contains(secret));
            }
            assert!(review.export(&original, tags, |_, _| Ok(())).is_err());
            assert!(read(&original)?.contains("zoe@example.org"));
        }
        Ok(())
    }

    #[test]
    fn word_rejects_empty_broken_and_unsafe_input() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("empty.docx");
        std::fs::write(&path, rdocx::Document::new().to_bytes()?)?;
        assert!(read(&path).is_err());
        assert!(extract(&format!(r#"<document xmlns="{WORD}"><body>"#), true).is_err());
        assert!(
            extract(
                &format!(r#"<!DOCTYPE document><document xmlns="{WORD}"><body/></document>"#),
                true
            )
            .is_err()
        );
        std::fs::write(&path, "not a zip")?;
        assert!(read(&path).is_err());
        Ok(())
    }
}
