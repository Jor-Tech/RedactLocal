use super::*;

// Test-only bridge. Gold annotations never enter the detector.
#[test]
#[ignore = "Run via evaluation/compare.py"]
fn corpus() -> Result<()> {
    let Some(dir) = std::env::var_os("REDACT_EVAL").map(PathBuf::from) else {
        return Ok(());
    };
    let texts: Vec<String> = serde_json::from_slice(&std::fs::read(dir.join("input.json"))?)?;
    for (ai, wiki, file) in [
        (false, false, "rules.json"),
        (false, true, "wiki.json"),
        (true, false, "piiranha.json"),
        (true, true, "hybrid.json"),
    ] {
        if (ai || wiki) && std::env::var_os("REDACT_EVAL_MODELS").is_none() {
            continue;
        }
        let cfg = Settings {
            ai,
            wiki,
            ..Default::default()
        };
        eprintln!("Evaluating {file} on {} texts", texts.len());
        let start = std::time::Instant::now();
        let mut results = Vec::new();
        for text in &texts {
            let review = Review::analyze(Source::Text(text.clone()), &cfg, false, |_, _| Ok(()))?;
            results.push(
                review
                    .marks
                    .iter()
                    .filter(|m| m.on)
                    .map(|m| {
                        (
                            text[..m.hit.start].chars().count(),
                            text[..m.hit.end].chars().count(),
                        )
                    })
                    .collect::<Vec<_>>(),
            );
        }
        eprintln!("Completed {file} in {:?}", start.elapsed());
        std::fs::write(dir.join(file), serde_json::to_vec(&results)?)?;
    }
    Ok(())
}
