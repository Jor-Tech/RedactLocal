//! One offline GLM-OCR process per scan. Document data travels only over
//! private pipes (release packages) or a private socket (Linux source build).
use super::*;
use image::{ImageEncoder, RgbImage, codecs::png::PngEncoder};
use serde_json::json;
use std::{cell::OnceCell, process::Child, time::Duration};

#[derive(Default)]
pub(super) struct SecondReader(OnceCell<Option<Runner>>);

impl SecondReader {
    pub fn read(&self, image: &RgbImage) -> Option<String> {
        self.0
            .get_or_init(|| Runner::start().ok())
            .as_ref()?
            .read(image)
            .ok()
    }
}

#[cfg(any(not(target_os = "linux"), feature = "bundled"))]
mod pipe;
#[cfg(any(not(target_os = "linux"), feature = "bundled"))]
use pipe::Runner;
#[cfg(all(target_os = "linux", not(feature = "bundled")))]
mod socket;
#[cfg(all(target_os = "linux", not(feature = "bundled")))]
use socket::Runner;

fn model_args(root: &Path) -> Vec<std::ffi::OsString> {
    let mut args = vec![
        "-m".into(),
        root.join("GLM-OCR-Q8_0.gguf").into_os_string(),
        "--mmproj".into(),
        root.join("mmproj-GLM-OCR-Q8_0.gguf").into_os_string(),
    ];
    args.extend(
        [
            "--offline",
            "--no-webui",
            "--no-warmup",
            "--no-cache-prompt",
            "--cache-ram",
            "0",
            "-np",
            "1",
            "-c",
            "2048",
            "-ngl",
            "0",
            "-t",
            if cfg!(windows) && std::thread::available_parallelism().is_ok_and(|n| n.get() <= 2) {
                "2"
            } else {
                "4"
            },
            "--image-max-tokens",
            "160",
        ]
        .map(std::ffi::OsString::from),
    );
    #[cfg(windows)]
    args.extend(["--poll", "0", "--poll-batch", "0"].map(std::ffi::OsString::from));
    args
}

impl Runner {
    fn read(&self, image: &RgbImage) -> Result<String> {
        let mut png = Vec::new();
        PngEncoder::new(&mut png).write_image(
            image.as_raw(),
            image.width(),
            image.height(),
            image::ExtendedColorType::Rgb8,
        )?;
        let payload = json!({"temperature":0,"seed":2026,"max_tokens":48,"messages":[{
        "role":"user","content":[
            {"type":"image_url","image_url":{"url":format!("data:image/png;base64,{}",base64::encode(png))}},
            {"type":"text","text":"Text Recognition:"}
        ]}]});
        let response = self.infer(serde_json::to_vec(&payload)?)?;
        let choice = &response["choices"][0];
        let text = choice["message"]["content"].as_str().unwrap_or("").trim();
        ensure!(
            choice["finish_reason"] == "stop"
                && text.chars().any(char::is_alphanumeric)
                && !text.contains(char::is_control)
                && text.chars().count() <= 160,
            "Invalid GLM reading"
        );
        Ok(text.to_owned())
    }
}

#[cfg(all(test, feature = "bundled"))]
pub(super) fn check_package(image: &RgbImage) -> Result<()> {
    let reader = Runner::start().context("Starting the packaged GLM reader")?;
    for _ in 0..2 {
        let text = reader
            .read(image)
            .context("Reading the generated GLM test line")?;
        ensure!(
            text.to_lowercase().contains("amsterdam"),
            "Unexpected GLM transcription"
        );
    }
    Ok(())
}

#[test]
#[ignore = "Requires GLM-OCR and REDACT_GLM_LINE with a known transcription"]
fn offline_second_reading() -> Result<()> {
    let image = image::open(std::env::var("REDACT_GLM_LINE")?)?.to_rgb8();
    let runner = Runner::start()?;
    for _ in 0..2 {
        assert_eq!(runner.read(&image)?, std::env::var("REDACT_GLM_EXPECT")?);
    }
    Ok(())
}
