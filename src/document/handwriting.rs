use super::*;
use ort::{session::Session, value::Tensor};
use tokenizers::Tokenizer;

pub(super) mod checks;
mod glm;
pub(super) mod lines;
mod paddle;
use crate::ai::{Handwriting, Profile};

const SIZE: usize = 384;

impl Page {
    // Handwriting recognition reads a line, not word coordinates. Keep the exact user-drawn
    // rectangle as a single unit, even if the transcription is corrected.
    pub fn handwriting_region(
        bytes: &[u8],
        index: usize,
        area: Rect,
        models: crate::ai::Handwriting,
        progress: crate::Progress<'_>,
    ) -> Result<Self> {
        let doc = PdfDocument::from_bytes(bytes)?;
        let page = doc.load_pdf_page(index as i32)?;
        let area = rect(page.bounds()?).intersect(area);
        ensure!(area.is_positive(), tr("Leeg vlak", "Empty area"));
        progress(1, 5)?;
        if models.paddle {
            let mut reading = paddle::recognize(&page, area, models, progress)?;
            let fields = reading.check(&page, area, models.profile, &Default::default(), "");
            let mut line = Self::corrected(reading.text, area, reading.reader);
            line.fields = fields;
            line.raw_reading = reading.raw;
            Ok(line)
        } else {
            ensure!(
                models.trocr,
                tr("Schakel handschrift in.", "Enable handwriting recognition.")
            );
            Ok(Self::corrected(
                english_reading(&page, area)?,
                area,
                Reader::Ink {
                    profile: None,
                    trocr: true,
                    glm: false,
                },
            ))
        }
    }

    pub(super) fn handwritten(text: String, area: Rect) -> Self {
        Self {
            glyphs: vec![(0, text.len(), 0, area)],
            text,
            ocr: true,
            handwriting: true,
            ..Default::default()
        }
    }
}

fn render_crop(page: &PdfPage, area: Rect, width: usize, height: usize) -> Result<Pixmap> {
    let mut pix = Pixmap::new(
        &Colorspace::device_rgb(),
        0,
        0,
        width as i32,
        height as i32,
        false,
    )?;
    pix.clear_with(255)?;
    {
        let device = Device::from_pixmap(&pix)?;
        let x = width as f32 / area.width();
        let y = height as f32 / area.height();
        page.run(
            &device,
            &Matrix::new(x, 0., 0., y, -area.left() * x, -area.top() * y),
        )?;
    }
    Ok(pix)
}

fn check_ink(rgb: &[u8]) -> Result<()> {
    // A generative recognizer can return plausible text even on blank paper.
    // Ignore isolated specks by requiring contrast across at least 0.1% of the crop.
    let mut histogram = [0usize; 256];
    for pixel in rgb.chunks_exact(3) {
        let gray = pixel.iter().map(|&v| usize::from(v)).sum::<usize>() / 3;
        histogram[gray] += 1;
    }
    let mut total = 0;
    for bin in &mut histogram {
        total += *bin;
        *bin = total;
    }
    let tail = total / 1000;
    let dark = histogram.partition_point(|&n| n <= tail);
    let light = histogram.partition_point(|&n| n < total - tail);
    ensure!(
        light.saturating_sub(dark) > 12,
        tr(
            "Geen handschrift zichtbaar. Kies een ander vlak.",
            "No visible writing. Select another area."
        )
    );
    Ok(())
}

// Each recognition step has thousands of classes. Find the maximum over
// independent lanes so LLVM can vectorize the reduction. Use the same signed
// bit order as f32::total_cmp and keep the last equal maximum, like max_by.
fn best_class(scores: &[f32]) -> usize {
    let ordered = |v: f32| {
        let bits = v.to_bits() as i32;
        bits ^ (((bits >> 31) as u32 >> 1) as i32)
    };
    let (chunks, rest) = scores.as_chunks::<8>();
    let mut lanes = [i32::MIN; 8];
    for chunk in chunks {
        for i in 0..8 {
            lanes[i] = lanes[i].max(ordered(chunk[i]));
        }
    }
    let peak = lanes
        .into_iter()
        .chain(rest.iter().copied().map(ordered))
        .max()
        .unwrap();
    scores.iter().rposition(|&s| ordered(s) == peak).unwrap()
}

#[test]
fn best_class_preserves_ties_and_total_order() {
    let scores = [
        f32::NEG_INFINITY,
        -2.,
        -0.,
        0.,
        -0.,
        0.,
        2.,
        1.,
        2.,
        f32::INFINITY,
        f32::NAN,
        -f32::NAN,
        f32::NAN,
    ];
    for end in 1..=scores.len() {
        let row = &scores[..end];
        let reference = row
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .unwrap()
            .0;
        assert_eq!(best_class(row), reference);
    }
}

fn english_reading(page: &PdfPage, area: Rect) -> Result<String> {
    let pix = render_crop(page, area, SIZE, SIZE)?;
    let rgb = pix.samples();
    check_ink(rgb)?;
    let mut cache = crate::ai::cached_ocr()?;
    let (encoder, decoder, tokenizer) = if let Some(model) = cache.english.as_mut() {
        model
    } else {
        let dir = crate::ai::verified_root(Engine::TrOcr)?;
        let session = |name| -> Result<Session> {
            Ok(Session::builder()?
                .with_intra_threads(4)?
                .commit_from_file(dir.join("onnx").join(name))?)
        };
        let encoder = session("encoder_model_quantized.onnx")?;
        let decoder = session("decoder_model_quantized.onnx")?;
        let tokenizer =
            Tokenizer::from_file(dir.join("tokenizer.json")).map_err(anyhow::Error::from_boxed)?;
        cache.english.insert((encoder, decoder, tokenizer))
    };
    let pixels = (0..3)
        .flat_map(|ch| {
            rgb[ch..]
                .iter()
                .step_by(3)
                .map(|v| f32::from(*v) / 127.5 - 1.)
        })
        .collect::<Vec<_>>();
    let image = Tensor::from_array(([1, 3, SIZE, SIZE], pixels))?;
    let encoded = encoder.run(ort::inputs!["pixel_values" => image])?;
    // This export has no KV cache and uses token 2 for both start and end.
    let mut ids = vec![2i64];
    for _ in 0..64 {
        let tokens = Tensor::from_array(([1, ids.len()], ids.clone()))?;
        let decoded = decoder
            .run(ort::inputs!["input_ids" => tokens, "encoder_hidden_states" => &encoded[0]])?;
        let (shape, scores) = decoded[0].try_extract_tensor::<f32>()?;
        ensure!(shape.len() == 3 && shape[2] > 0, "Invalid TrOCR output");
        let next = best_class(&scores[scores.len() - shape[2] as usize..]) as i64;
        if next == 2 {
            let tokens = ids[1..].iter().map(|&id| id as u32).collect::<Vec<_>>();
            let text = tokenizer
                .decode(&tokens, true)
                .map_err(anyhow::Error::from_boxed)?;
            if !text.trim().is_empty() {
                return Ok(text.trim().replace(" .", ".").replace(" ,", ","));
            }
            break;
        }
        ids.push(next);
    }
    anyhow::bail!(tr(
        "Geen regel herkend. Probeer een kleiner vlak of kies Vlak tekenen.",
        "No line recognized. Try a smaller area or use Draw box."
    ))
}

#[cfg(test)]
fn example_pdf() -> Result<(Vec<u8>, Rect)> {
    sample_pdf(&std::env::var("REDACT_HANDWRITING_SAMPLE")?)
}

#[cfg(test)]
fn sample_pdf(path: &str) -> Result<(Vec<u8>, Rect)> {
    let img = mupdf::Image::from_file(path)?;
    let mut doc = PdfDocument::new();
    let mut page = doc.new_page(mupdf::Size::A5)?;
    let area = Rect::from_min_size(
        pos2(40., 65.),
        eframe::egui::vec2(img.width() as f32 * 0.6, img.height() as f32 * 0.6),
    );
    page.insert_image(
        &mut doc,
        mupdf::Rect::new(
            area.left(),
            page.bounds()?.height() - area.bottom(),
            area.right(),
            page.bounds()?.height() - area.top(),
        ),
        mupdf::PageImageSource::Image(&img),
        Default::default(),
    )?;
    let mut bytes = vec![];
    doc.write_to(&mut bytes)?;
    Ok((bytes, area))
}

#[test]
#[ignore = "Requires both models and REDACT_HANDWRITING_SAMPLE"]
fn english_cursive_with_margins() -> Result<()> {
    let (bytes, area) = example_pdf()?;
    for crop in [
        area,
        area.expand(2.),
        Rect::from_min_max(pos2(39., 60.8), pos2(348.6, 125.2)),
    ] {
        let p = Page::handwriting_region(
            &bytes,
            0,
            crop,
            crate::ai::Handwriting {
                profile: crate::ai::Profile::Balanced,
                lines: false,
                trocr: true,
                paddle: true,
            },
            &|_, _| Ok(()),
        )?;
        assert_eq!(p.text, "Mr. Brown commented icily.", "{crop:?}");
        assert_eq!(p.boxes(0, p.text.len()), [crop]);
    }
    Ok(())
}

#[test]
#[ignore = "Requires TrOCR and the model card example in REDACT_HANDWRITING_SAMPLE"]
fn handwriting_example() -> Result<()> {
    let (bytes, area) = example_pdf()?;
    let p = Page::handwriting_region(
        &bytes,
        0,
        area,
        crate::ai::Handwriting {
            profile: crate::ai::Profile::Balanced,
            lines: false,
            trocr: true,
            paddle: false,
        },
        &|_, _| Ok(()),
    )?;
    assert_eq!(p.boxes(0, p.text.len()), [area]);
    assert_eq!(p.text, "Mr. Brown commented icily.");
    let mut review = Review {
        source: Source::Pdf(Arc::new(bytes)),
        pages: Arc::new(vec![Page::default()]),
        marks: vec![],
    };
    let mark = review.manual_text(0, 0..p.text.len(), Some(Arc::new(p)));
    let mut edit = TextSelection::add(&review, mark).unwrap();
    edit.transcription = Some("Brown".into());
    edit.apply(&mut review)?;
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("handwriting.pdf");
    review.export(&path, false, |_, _| Ok(()))?;
    let (image, bounds) = render(&std::fs::read(path)?, 0)?;
    let scale = image.width() as f32 / bounds.width();
    let inside = area.shrink(2.);
    for y in (inside.top() * scale).ceil() as usize..(inside.bottom() * scale).floor() as usize {
        for x in (inside.left() * scale).ceil() as usize..(inside.right() * scale).floor() as usize
        {
            assert_eq!(image[(x, y)], eframe::egui::Color32::BLACK);
        }
    }
    Ok(())
}

#[test]
fn blank_handwriting_crop_is_rejected_before_inference() {
    let mut pixels = vec![240; SIZE * SIZE * 3];
    pixels[..12].fill(0);
    assert!(
        check_ink(&pixels)
            .unwrap_err()
            .to_string()
            .contains("handschrift")
    );
}

#[test]
fn handwriting_correction_preserves_area_and_search() -> Result<()> {
    let mut review = Review {
        source: Source::Pdf(Arc::new(vec![])),
        pages: Arc::new(vec![Page::default()]),
        marks: vec![],
    };
    let area = Rect::from_min_max(pos2(40., 65.), pos2(250., 98.));
    let line = Page::handwritten("Jan".into(), area);
    let mark = review.manual_text(0, 0..line.text.len(), Some(Arc::new(line)));
    let mut edit = TextSelection::add(&review, mark).unwrap();
    edit.transcription = Some(" Zoë van Dam ".into());
    edit.kind = "PERSON";
    assert!(review.marks.is_empty());
    let index = edit.apply(&mut review)?;
    let mark = &review.marks[index];
    assert_eq!(mark.value, "Zoë van Dam");
    assert_eq!(mark.hit.kind, "PERSON");
    assert_eq!(mark.boxes, [area]);
    assert!(review.find_all(&search_pattern("Jan", true)?).is_empty());
    let hits = review.find_all(&search_pattern("Zoë", true)?);
    assert_eq!(hits[0].boxes, [area]);
    let moved = area.translate(eframe::egui::vec2(4., 7.));
    review.marks[index].boxes[0] = moved;
    review.relink(index);
    let mut edit = TextSelection::new(&review, index).unwrap();
    assert_eq!(edit.transcription.as_deref(), Some("Zoë van Dam"));
    edit.transcription = Some("Z".into());
    edit.apply(&mut review)?;
    assert_eq!(review.marks[index].boxes, [moved]);
    assert_eq!(review.marks[index].original, 0..1);
    Ok(())
}

#[test]
#[ignore = "Requires both handwriting models and REDACT_HANDWRITING_CASES"]
fn handwriting_cases() -> Result<()> {
    let path = std::env::var("REDACT_HANDWRITING_CASES")?;
    let cases: Vec<(String, [f32; 4], String)> = serde_json::from_slice(&std::fs::read(path)?)?;
    assert!(!cases.is_empty());
    let mut failures = Vec::new();
    for (index, (path, [x0, y0, x1, y1], expected)) in cases.iter().enumerate() {
        let image = mupdf::Image::from_file(path)?;
        let mut doc = PdfDocument::new();
        let mut page = doc.new_page(mupdf::Size::A4)?;
        let scale = (page.bounds()?.width() / image.width() as f32)
            .min(page.bounds()?.height() / image.height() as f32);
        let bottom = page.bounds()?.height();
        page.insert_image(
            &mut doc,
            mupdf::Rect::new(
                0.,
                bottom - image.height() as f32 * scale,
                image.width() as f32 * scale,
                bottom,
            ),
            mupdf::PageImageSource::Image(&image),
            Default::default(),
        )?;
        let mut bytes = Vec::new();
        doc.write_to(&mut bytes)?;
        let area = Rect::from_min_max(
            pos2(*x0 * scale, *y0 * scale),
            pos2(*x1 * scale, *y1 * scale),
        );
        let p = Page::handwriting_region(
            &bytes,
            0,
            area,
            crate::ai::Handwriting {
                profile: crate::ai::Profile::Balanced,
                lines: false,
                paddle: true,
                trocr: true,
            },
            &|_, _| Ok(()),
        )?;
        assert_eq!(p.boxes(0, p.text.len()), [area]);
        if p.text.to_lowercase() != expected.to_lowercase() {
            failures.push(index);
        }
    }
    assert!(
        failures.is_empty(),
        "Incorrect readings at indices {failures:?}"
    );
    Ok(())
}

#[test]
#[ignore = "Requires PP-OCRv6 Small, Medium, GLM and REDACT_POSTCODE_LINE with a Dutch postcode"]
fn handwritten_profiles_pdf() -> Result<()> {
    let (bytes, area) = sample_pdf(&std::env::var("REDACT_POSTCODE_LINE")?)?;
    for profile in [Profile::Fast, Profile::Balanced, Profile::HighAccuracy] {
        let models = Handwriting {
            profile,
            paddle: true,
            lines: true,
            trocr: false,
        };
        let page = Page::handwriting_region(&bytes, 0, area, models, &|_, _| Ok(()))?;
        assert_eq!(page.boxes(0, page.text.len()), [area]);
        let field = page.fields.first().context("missing postcode")?;
        assert_eq!(field.kind, "ADDRESS");
        assert!(!field.flag.as_ref().is_some_and(|f| f.unavailable));
        if profile == Profile::HighAccuracy {
            let review = Review::analyze(
                Source::Pdf(Arc::new(bytes.clone())),
                &Settings {
                    handwriting: models,
                    ..Default::default()
                },
                false,
                |_, _| Ok(()),
            )?;
            let mark = review
                .marks
                .iter()
                .find(|m| m.hit.kind == "ADDRESS")
                .context("No automatic postcode mark")?;
            assert!(mark.on && !mark.boxes.is_empty());
            assert!(!mark.check.as_ref().is_some_and(|f| f.unavailable));
        }
    }
    Ok(())
}

#[cfg(feature = "bundled")]
#[test]
#[ignore = "Requires all optional models in the release test cache"]
fn package_readers() -> Result<()> {
    // CI uses an empty temporary cache only when a maintainer opts in.
    // Regular test runs never initiate model downloads.
    if std::env::var_os("REDACTLOCAL_FETCH_TEST_MODELS").is_some() {
        ensure!(std::env::var_os("REDACTLOCAL_CACHE").is_some());
        for engine in [
            Engine::Piiranha,
            Engine::WikiNeural,
            Engine::TrOcr,
            Engine::Paddle,
            Engine::Small,
            Engine::Lines,
            Engine::Glm,
        ] {
            crate::ai::download(engine, |_, _| {}).with_context(|| engine.name())?;
        }
    }
    // A generated line tests native inference and the pipe transport without
    // distributing any document samples. Accuracy is tested on separate data.
    let mut doc = PdfDocument::new();
    let mut page = doc.new_page(mupdf::Size::A5)?;
    let (font, _, _) = page.insert_font(&mut doc, &InsertFontOptions::new("Helvetica"))?;
    page.insert_contents(
        &mut doc,
        format!("BT {font} 24 Tf 30 460 Td (Amsterdam) Tj ET").as_bytes(),
        true,
    )?;
    let base = page.bounds()?.height() - 460.;
    let area = Rect::from_min_max(pos2(24., base - 25.), pos2(164., base + 8.));
    ensure!(!english_reading(&page, area)?.is_empty());
    for profile in [Profile::Fast, Profile::Balanced] {
        let models = Handwriting {
            profile,
            paddle: true,
            lines: true,
            trocr: false,
        };
        let mut result = Page::default();
        lines::Scanner::new(models).scan(&page, &mut result, 0, |_, _| Ok(()))?;
        ensure!(
            result.text.to_lowercase().contains("amsterdam"),
            "PP-OCRv6 {profile:?}"
        );
    }
    let pixels = render_crop(&page, area, 420, 99)?;
    let rgb = image::RgbImage::from_raw(420, 99, pixels.samples().to_vec()).context("RGB")?;
    glm::check_package(&rgb)
}
