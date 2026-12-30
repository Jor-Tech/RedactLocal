pub mod storage;
use crate::detect::Hit;
use crate::i18n::tr;
pub use crate::platform::cache;
use crate::platform::{self, BUNDLED};
use anyhow::{Context, Result, ensure};
use ort::{session::Session, value::Tensor};
use sha2::{Digest, Sha256};
#[cfg(test)]
use std::process::Command;
use std::{path::PathBuf, sync::OnceLock};
use tokenizers::{Tokenizer, TruncationParams};

const PIIRANHA_ROOT: &str = "https://huggingface.co/onnx-community/piiranha-v1-detect-personal-information-ONNX/resolve/888e40cc88efa70f39a47ce2d5ea789b5e997278/";
const PIIRANHA_FILES: [(&str, &str); 3] = [
    (
        "tokenizer.json",
        "8d5a786a62a72797fcd2f23663c3f8665bc81e6f10043004c66490810b3d0d82",
    ),
    (
        "config.json",
        "d126d9d716c7c148865abc94aaf95bb9a773d12c612dbe701ffdb5dc1028738b",
    ),
    (
        "onnx/model_quantized.onnx",
        "d5f4d139371b9eeab687d705604e928c46a28a8169654323888bb3160e839076",
    ),
];
const WIKI_ROOT: &str = "https://huggingface.co/jdp8/wikineural-multilingual-ner/resolve/e9fdd4c79eb897324cd42cae23b59cc0af72b91d/";
const WIKI_FILES: [(&str, &str); 3] = [
    (
        "tokenizer.json",
        "7d76a4d25ebe8f217654f1039bd991bfc96e7c2cd36e6d28aff941783ed1e9c8",
    ),
    (
        "config.json",
        "a451932c391b213e4a8008386edd924cbf323228d650c797d3626702c8883056",
    ),
    (
        "onnx/model_quantized.onnx",
        "d3056cff0950957a293bfa01d7e5ccac3590ef1620455893a7ddb8af53ad6947",
    ),
];
const TROCR_ROOT: &str = "https://huggingface.co/Xenova/trocr-small-handwritten/resolve/02bea33ca09a70e2e2d91140a7e6e1a729606a5b/";
const TROCR_FILES: [(&str, &str); 3] = [
    (
        "tokenizer.json",
        "68bcb5468c854362a615f3d2ff6a5e4091a85f4c8198993ed9a30afe0b143737",
    ),
    (
        "onnx/encoder_model_quantized.onnx",
        "2f29edbd925f8a49c9c7d1349895f960cf09d2efdc76fe23f957048d476e0d03",
    ),
    (
        "onnx/decoder_model_quantized.onnx",
        "40166e4f975b3cecd24bb422db80eb06912777c8e8a56ab44f6bd771ec5df553",
    ),
];
const PADDLE_ROOT: &str = "https://huggingface.co/PaddlePaddle/PP-OCRv6_medium_rec_onnx/resolve/50c7eacafc52fa7bcf4194e8cd08e46f8558504b/";
const PADDLE_FILES: [(&str, &str); 2] = [
    (
        "inference.yml",
        "991b700facf5b50a7de193468207d5f4255b538dde0d312ae3b7c7a9b6873129",
    ),
    (
        "inference.onnx",
        "9c09abf0957f7968c7586464b7397b84ad2387a0497a351af40e9acc71b673ba",
    ),
];

const SMALL_ROOT: &str = "https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx/resolve/b8f84f0b80c529de40b4fbb3544b84fa7233a513/";
const SMALL_FILES: [(&str, &str); 2] = [
    (
        "inference.yml",
        "ab078671bb49f06228eadccd34f1bb501e157f7a047095ffb943ba81512c77d1",
    ),
    (
        "inference.onnx",
        "5435fd747c9e0efe15a96d0b378d5bd157e9492ed8fd80edf08f30d02fa24634",
    ),
];
const GLM_ROOT: &str = "https://huggingface.co/ggml-org/GLM-OCR-GGUF/resolve/65a42de1148dbed2297e922b5dbc7d9b70c36578/";
const GLM_RUNTIME: &str = "https://github.com/ggml-org/llama.cpp/releases/download/b13759/llama-b13759-bin-ubuntu-x64.tar.gz";
const GLM_FILES: [(&str, &str); 3] = [
    (
        "GLM-OCR-Q8_0.gguf",
        "45bc244a6446aff850521dc41f18bc8d7105ad5f0c2c8c28af04e7cc4f4d50b1",
    ),
    (
        "mmproj-GLM-OCR-Q8_0.gguf",
        "9c4b58e33e316ed142eb5dcb41abec3844d3e6e5dc361ffb782c3fa9d175141f",
    ),
    (
        "runtime.tgz",
        "4971de8851e40a2cc83d5ef77eac2f8757a36dfe4aea43cddb50bfc48c9b08f9",
    ),
];

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Fast,
    #[default]
    Balanced,
    HighAccuracy,
}

impl Profile {
    pub fn reader(self) -> Engine {
        if self == Self::Fast {
            Engine::Small
        } else {
            Engine::Paddle
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Fast => "Fast",
            Self::Balanced => "Balanced",
            Self::HighAccuracy => "High accuracy",
        }
    }
}

const LINES_ROOT: &str = "https://huggingface.co/PaddlePaddle/PP-OCRv6_small_det_onnx/resolve/28fe5895c24fd108c19eb3e8479f4ab385fbfc62/";
const LINES_FILES: [(&str, &str); 1] = [(
    "inference.onnx",
    "d73e0058b7a8086bbd57f3d10b8bcd4ff95363f67e06e2762b5e814fe9c9410e",
)];

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Handwriting {
    pub profile: Profile,
    pub trocr: bool,
    pub paddle: bool,
    pub lines: bool,
}

impl Handwriting {
    // TrOCR alone can hallucinate English text on Dutch forms.
    pub fn automatic(self) -> bool {
        self.lines && self.paddle
    }

    pub fn enabled(self) -> bool {
        self.trocr || self.paddle
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    Piiranha,
    WikiNeural,
    TrOcr,
    Paddle,
    Small,
    Glm,
    Lines,
}
impl Engine {
    pub fn name(self) -> &'static str {
        match self {
            Self::Piiranha => "Piiranha",
            Self::WikiNeural => "WikiNeural",
            Self::TrOcr => "TrOCR",
            Self::Small => "PP-OCRv6 Small",
            Self::Glm => "GLM-OCR",
            Self::Paddle => tr(
                "PP-OCRv6 · Handschriftlezer",
                "PP-OCRv6 · Handwriting reader",
            ),
            Self::Lines => tr("PP-OCRv6 · Regeldetectie", "PP-OCRv6 · Line detection"),
        }
    }

    fn folder(self) -> &'static str {
        match self {
            Self::Piiranha => "piiranha",
            Self::WikiNeural => "wikineural",
            Self::TrOcr => "trocr",
            Self::Small => "ppocrv6-small",
            Self::Glm => "glm-ocr",
            Self::Paddle => "ppocrv6",
            Self::Lines => "ppocrv6-det",
        }
    }
    pub fn model_card(self) -> String {
        self.root()
            .trim_end_matches('/')
            .replace("/resolve/", "/tree/")
    }

    fn root(self) -> &'static str {
        match self {
            Self::Piiranha => PIIRANHA_ROOT,
            Self::WikiNeural => WIKI_ROOT,
            Self::TrOcr => TROCR_ROOT,
            Self::Small => SMALL_ROOT,
            Self::Glm => GLM_ROOT,
            Self::Paddle => PADDLE_ROOT,
            Self::Lines => LINES_ROOT,
        }
    }
    fn files(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Piiranha => &PIIRANHA_FILES,
            Self::WikiNeural => &WIKI_FILES,
            Self::TrOcr => &TROCR_FILES,
            Self::Small => &SMALL_FILES,
            Self::Glm if BUNDLED => &GLM_FILES[..2],
            Self::Glm => &GLM_FILES,
            Self::Paddle => &PADDLE_FILES,
            Self::Lines => &LINES_FILES,
        }
    }
}
const LIB_HASH: &str = "13ab8084954fa4a47c777880180b90810d6020f021441395712b48a75b74c68b";
const LIB: &str = "onnxruntime-linux-x64-1.23.2/lib/libonnxruntime.so.1.23.2";
// An explicit cache isolates the installation. Otherwise the launcher
// can also supply models bundled with a local copy of RedactLocal.
#[derive(Clone)]
pub struct Installation {
    pub engine: Engine,
    root: PathBuf,
}

impl Installation {
    pub fn path(&self) -> PathBuf {
        self.root.join(self.engine.folder())
    }

    fn complete(&self) -> bool {
        (BUNDLED || self.root.join(LIB).is_file())
            && self
                .engine
                .files()
                .iter()
                .all(|(f, _)| self.path().join(f).is_file())
    }

    pub fn uninstall(&self) -> Result<()> {
        let mut models = cached_models()?;
        let dir = self.path();
        // Preflight every path before deleting any file. Never recursively
        // remove a cache tree or follow links to a different installation.
        let paths: Vec<_> = self
            .engine
            .files()
            .iter()
            .map(|(name, _)| dir.join(name))
            .collect();
        let onnx = dir.join("onnx");
        let nested = (!matches!(
            self.engine,
            Engine::Paddle | Engine::Small | Engine::Glm | Engine::Lines
        ))
        .then_some(&onnx);
        for path in std::iter::once(&dir).chain(nested) {
            ensure!(
                path.symlink_metadata()?.is_dir(),
                tr(
                    "De modelmap is geen gewone map.",
                    "The model directory is not a regular directory."
                )
            );
        }
        for path in &paths {
            ensure!(
                path.symlink_metadata()?.is_file(),
                tr("Geen gewoon modelbestand.", "Not a regular model file.")
            );
        }
        match self.engine {
            Engine::Small => cached_ocr()?.small = None,
            Engine::Paddle => cached_ocr()?.paddle = None,
            Engine::Lines => cached_ocr()?.detector = None,
            Engine::TrOcr => cached_ocr()?.english = None,
            _ => {}
        }
        for slot in models.iter_mut() {
            if slot
                .as_ref()
                .is_some_and(|model| model.engine == self.engine)
            {
                *slot = None;
            }
        }
        for path in paths {
            std::fs::remove_file(&path).with_context(|| {
                format!(
                    "{} · {}",
                    tr(
                        "Kon modelbestand niet verwijderen",
                        "Could not remove model file"
                    ),
                    path.display()
                )
            })?;
        }
        // Only empty directories may go. Leave unrelated user files intact.
        if let Some(path) = nested {
            let _ = std::fs::remove_dir(path);
        }
        let _ = std::fs::remove_dir(dir);
        Ok(())
    }
}

pub fn installed(engine: Engine) -> Option<Installation> {
    let extra = std::env::var_os("REDACTLOCAL_BUNDLED_CACHE")
        .filter(|_| std::env::var_os("REDACTLOCAL_CACHE").is_none())
        .map(PathBuf::from);
    std::iter::once(cache())
        .chain(extra)
        .map(|root| Installation { engine, root })
        .find(Installation::complete)
}

// Keep the preference separate from the model cache and from document
// settings. Only an explicit opt-in for an installed model can enable it.
pub fn model_choices() -> (bool, bool, Handwriting) {
    let saved = crate::config_dir()
        .and_then(|dir| std::fs::read_to_string(dir.join("models")))
        .unwrap_or_default();
    let enabled = |engine: Engine| {
        saved.lines().any(|id| id == engine.folder()) && installed(engine).is_some()
    };
    let profile = if saved.lines().any(|id| id == "profile-fast") {
        Profile::Fast
    } else if saved.lines().any(|id| id == "profile-high") {
        Profile::HighAccuracy
    } else {
        Profile::Balanced
    };
    (
        enabled(Engine::Piiranha),
        enabled(Engine::WikiNeural),
        Handwriting {
            trocr: enabled(Engine::TrOcr),
            profile,
            paddle: enabled(profile.reader()),
            lines: enabled(Engine::Lines),
        },
    )
}

pub fn save_model_choices(
    piiranha: bool,
    wiki: bool,
    handwriting: Handwriting,
) -> std::io::Result<()> {
    use std::io::Write;
    let dir = crate::config_dir()?;
    std::fs::create_dir_all(&dir)?;
    let mut file = tempfile::NamedTempFile::new_in(&dir)?;
    match handwriting.profile {
        Profile::Fast => writeln!(file, "profile-fast")?,
        Profile::HighAccuracy => writeln!(file, "profile-high")?,
        Profile::Balanced => {}
    }
    for (enabled, engine) in [
        (piiranha, Engine::Piiranha),
        (wiki, Engine::WikiNeural),
        (handwriting.trocr, Engine::TrOcr),
        (handwriting.paddle, handwriting.profile.reader()),
        (handwriting.lines, Engine::Lines),
    ] {
        if enabled {
            writeln!(file, "{}", engine.folder())?;
        }
    }
    file.persist(dir.join("models"))?;
    Ok(())
}

// Reuse verified models across scans. Never store input, output or document data here.
pub struct LineModel {
    pub session: Session,
    pub alphabet: Vec<char>,
}

#[derive(Default)]
pub struct OcrModels {
    pub paddle: Option<LineModel>,
    pub small: Option<LineModel>,
    pub detector: Option<Session>,
    pub english: Option<(Session, Session, Tokenizer)>,
}

pub fn cached_ocr() -> Result<std::sync::MutexGuard<'static, OcrModels>> {
    static MODELS: std::sync::LazyLock<std::sync::Mutex<OcrModels>> =
        std::sync::LazyLock::new(Default::default);
    MODELS.lock().map_err(|_| {
        anyhow::anyhow!(tr(
            "Start de app opnieuw voor handschriftherkenning.",
            "Restart the app to recognize handwriting."
        ))
    })
}

pub fn cached_models() -> Result<std::sync::MutexGuard<'static, [Option<Model>; 2]>> {
    static MODELS: std::sync::Mutex<[Option<Model>; 2]> = std::sync::Mutex::new([None, None]);
    MODELS.lock().map_err(|_| {
        anyhow::anyhow!(tr(
            "Start de app opnieuw voor AI-detectie",
            "Restart the app to use AI detection"
        ))
    })
}

fn verify(path: &std::path::Path, expected: &str) -> Result<()> {
    let mut hash = Sha256::new();
    std::io::copy(&mut std::fs::File::open(path)?, &mut hash)?;
    ensure!(
        format!("{:x}", hash.finalize()) == expected,
        tr(
            "Controle van download mislukt",
            "Download verification failed"
        )
    );
    Ok(())
}
pub fn download(engine: Engine, progress: impl Fn(usize, usize)) -> Result<()> {
    ensure!(
        BUNDLED || cfg!(all(target_os = "linux", target_arch = "x86_64")),
        tr(
            "Gebruik het installatiepakket voor dit platform",
            "Use the release package for this platform"
        )
    );
    let dir = cache();
    // Compressed transfer sizes of the pinned revisions. Include the shared
    // runtime only if it needs downloading. Verification is still mandatory.
    let runtime_missing = !BUNDLED && verify(&dir.join(LIB), LIB_HASH).is_err();
    let total = match engine {
        Engine::Piiranha => 16_335_516 + 1_822 + 317_144_829,
        Engine::WikiNeural => 2_919_460 + 1_167 + 178_451_271,
        Engine::TrOcr => 4_494_727 + 23_082_942 + 40_159_904,
        Engine::Small => 150_579 + 21_159_378,
        Engine::Glm => 950_433_408 + 484_403_648 + if BUNDLED { 0 } else { 24_869_709 },
        Engine::Paddle => 150_580 + 76_554_979,
        Engine::Lines => 9_880_512,
    } + if runtime_missing { 8_309_231 } else { 0 };
    let mut completed = 0;
    std::fs::create_dir_all(dir.join(engine.folder()))?;
    let tmp = tempfile::tempdir_in(&dir)?;
    let fetch = |url: &str, hash: &str, offset: usize| -> Result<PathBuf> {
        let file = tmp.path().join("part");
        let mut curl = platform::command("curl")
            .args([
                "-q",
                "-fsSL",
                "--proto",
                "=https",
                "--max-time",
                "900",
                "-o",
            ])
            .arg(&file)
            .arg(url)
            .spawn()?;
        let status = loop {
            if let Some(status) = curl.try_wait()? {
                break status;
            }
            if let Ok(metadata) = file.metadata() {
                progress(offset + metadata.len() as usize, total);
            }
            std::thread::sleep(std::time::Duration::from_millis(150));
        };
        ensure!(status.success(), tr("Download mislukt", "Download failed"));
        verify(&file, hash)?;
        Ok(file)
    };
    for (name, sha) in engine.files() {
        progress(completed, total);
        let dest = dir.join(engine.folder()).join(name);
        if verify(&dest, sha).is_err() {
            let url = if *name == "runtime.tgz" {
                GLM_RUNTIME.to_owned()
            } else {
                format!("{}{name}", engine.root())
            };
            std::fs::create_dir_all(dest.parent().unwrap())?;
            std::fs::rename(fetch(&url, sha, completed)?, &dest)?
        }
        completed += dest.metadata()?.len() as usize;
    }
    progress(completed, total);
    if !runtime_missing {
        return Ok(());
    }
    let archive = fetch(
        "https://github.com/microsoft/onnxruntime/releases/download/v1.23.2/onnxruntime-linux-x64-1.23.2.tgz",
        "1fa4dcaef22f6f7d5cd81b28c2800414350c10116f5fdd46a2160082551c5f9b",
        completed,
    )?;
    ensure!(
        platform::command("tar")
            .arg("xzf")
            .arg(archive)
            .arg("-C")
            .arg(tmp.path())
            .arg(LIB)
            .status()?
            .success(),
        tr("Uitpakken mislukt", "Extraction failed")
    );
    std::fs::create_dir_all(dir.join(LIB).parent().unwrap())?;
    std::fs::rename(tmp.path().join(LIB), dir.join(LIB))?;
    progress(total, total);
    Ok(())
}
pub fn init_runtime(dir: &std::path::Path) -> Result<()> {
    static LOADED: OnceLock<()> = OnceLock::new();
    if LOADED.get().is_none() {
        let (path, hash) = if BUNDLED {
            (
                platform::runtime(),
                option_env!("REDACTLOCAL_ORT_SHA256").context("Missing ONNX package digest")?,
            )
        } else {
            (dir.join(LIB), LIB_HASH)
        };
        verify(&path, hash).context(tr(
            "Controle van ONNX Runtime mislukt",
            "ONNX Runtime verification failed",
        ))?;
        ort::init_from(path)?.commit();
        let _ = LOADED.set(());
    }
    Ok(())
}

pub(super) fn verified_root(engine: Engine) -> Result<PathBuf> {
    let dir = installed(engine)
        .context(tr(
            "Installeer het model via Instellingen",
            "Install the model in Settings",
        ))?
        .root;
    init_runtime(&dir)?;
    let root = dir.join(engine.folder());
    for (name, hash) in engine.files() {
        verify(&root.join(name), hash)
            .context(tr("Installeer het model opnieuw", "Reinstall the model"))?;
    }
    Ok(root)
}
pub struct Model {
    engine: Engine,
    session: Session,
    tokenizer: Tokenizer,
}
impl Model {
    pub fn load(engine: Engine) -> Result<Self> {
        ensure!(
            matches!(engine, Engine::Piiranha | Engine::WikiNeural),
            "OCR requires an image"
        );
        let root = verified_root(engine)?;
        let session = Session::builder()?
            .with_intra_threads(4)?
            .commit_from_file(root.join(engine.files()[2].0))?;
        let mut tokenizer =
            Tokenizer::from_file(root.join("tokenizer.json")).map_err(anyhow::Error::from_boxed)?;
        tokenizer
            .with_truncation(Some(TruncationParams {
                max_length: 256,
                stride: 48,
                ..Default::default()
            }))
            .map_err(anyhow::Error::from_boxed)?;
        Ok(Self {
            engine,
            session,
            tokenizer,
        })
    }
    pub fn predict(&mut self, s: &str) -> Result<Vec<Hit>> {
        const PII: [&str; 18] = [
            "ACCOUNT_NUMBER",
            "ADDRESS",
            "ADDRESS",
            "CREDIT_CARD",
            "DATE_OF_BIRTH",
            "NATIONAL_ID",
            "EMAIL_ADDRESS",
            "FIRST_NAME",
            "NATIONAL_ID",
            "PASSWORD",
            "BSN",
            "ADDRESS",
            "LAST_NAME",
            "KVK_NUMBER",
            "PHONE_NUMBER",
            "USERNAME",
            "ADDRESS",
            "",
        ];
        // WikiNeural uses BIO labels. Standalone locations and miscellaneous
        // entities are outside the scope of this name detector.
        const WIKI: [&str; 9] = ["", "PERSON", "PERSON", "COMPANY", "COMPANY", "", "", "", ""];
        let labels: &[&str] = match self.engine {
            Engine::Piiranha => &PII,
            Engine::WikiNeural => &WIKI,
            Engine::TrOcr | Engine::Paddle | Engine::Small | Engine::Glm | Engine::Lines => {
                anyhow::bail!("OCR requires an image")
            }
        };
        let enc = self
            .tokenizer
            .encode(s, true)
            .map_err(anyhow::Error::from_boxed)?;
        let mut hits = vec![];
        for window in std::iter::once(&enc).chain(enc.get_overflowing()) {
            let tensor = |data: &[u32]| {
                Tensor::from_array((
                    [1, data.len()],
                    data.iter().map(|&x| i64::from(x)).collect::<Vec<_>>(),
                ))
            };
            let ids = tensor(window.get_ids())?;
            let mask = tensor(window.get_attention_mask())?;
            let outputs = match self.engine {
                Engine::TrOcr | Engine::Paddle | Engine::Small | Engine::Glm | Engine::Lines => anyhow::bail!("OCR requires an image"),
                Engine::Piiranha => self.session.run(ort::inputs!["input_ids"=>ids,"attention_mask"=>mask])?,
                Engine::WikiNeural => self.session.run(ort::inputs!["input_ids"=>ids,"attention_mask"=>mask,"token_type_ids"=>tensor(window.get_type_ids())?])?,
            };
            let (_, logits) = outputs[0].try_extract_tensor::<f32>()?;
            ensure!(
                logits.len() == window.len() * labels.len(),
                tr("Onverwacht modelresultaat", "Unexpected model output")
            );
            let mut previous: Option<Hit> = None;
            for (scores, &(a, b)) in logits.chunks_exact(labels.len()).zip(window.get_offsets()) {
                let index = scores
                    .iter()
                    .enumerate()
                    .max_by(|a, b| a.1.total_cmp(b.1))
                    .unwrap()
                    .0;
                let kind = labels[index];
                if a >= b || kind.is_empty() {
                    if let Some(h) = previous.take() {
                        hits.push(h)
                    }
                    continue;
                }
                if let Some(h) = previous.as_mut().filter(|h| {
                    h.kind == kind
                        && (a <= h.end
                            || (self.engine == Engine::WikiNeural
                                && index.is_multiple_of(2)
                                && s[h.end..a].trim().is_empty()))
                }) {
                    h.end = h.end.max(b);
                    continue;
                }
                if let Some(h) = previous.replace(Hit {
                    start: a,
                    end: b,
                    kind,
                    score: 82,
                }) {
                    hits.push(h)
                }
            }
            hits.extend(previous);
        }
        for h in &mut hits {
            let v = h.value(s);
            h.start += v.len() - v.trim_start().len();
            h.end = h.start + v.trim().len()
        }
        hits.retain(|h| h.end > h.start);
        Ok(hits)
    }
}
#[test]
#[ignore = "Requires downloaded Piiranha"]
fn inference() -> Result<()> {
    let mut m = Model::load(Engine::Piiranha)?;
    let s = "My name is John Smith and my email address is jane@example.com, please call me at +1 415 555 1234.".to_string();
    let h = m.predict(&s)?;
    assert!(
        h.iter()
            .any(|v| v.kind == "PHONE_NUMBER" && v.value(&s).contains("555"))
    );
    assert!(
        crate::detect::scan(&s, &Default::default(), h)?
            .iter()
            .any(|v| v.kind == "EMAIL_ADDRESS" && v.value(&s) == "jane@example.com")
    );
    Ok(())
}

#[test]
#[ignore = "Requires downloaded WikiNeural"]
fn multilingual_names() -> Result<()> {
    let mut model = Model::load(Engine::WikiNeural)?;
    for text in [
        "Vandaag sprak ik met Angela Merkel over het plan.",
        "Yesterday I spoke to Angela Merkel about the plan.",
    ] {
        let hits = model.predict(text)?;
        assert!(
            hits.iter()
                .any(|h| h.kind == "PERSON" && h.value(text) == "Angela Merkel"),
            "{hits:?}"
        );
    }
    Ok(())
}
#[cfg(test)]
mod uninstall_tests {
    use super::*;
    use std::fs;

    fn fixture(base: &std::path::Path, engine: Engine) -> Result<Installation> {
        let model = Installation {
            engine,
            root: base.to_owned(),
        };
        for (name, _) in engine.files() {
            fs::create_dir_all(model.path().join(name).parent().unwrap())?;
            fs::write(model.path().join(name), b"temporary test file")?;
        }
        let lib = base.join(LIB);
        fs::create_dir_all(lib.parent().unwrap())?;
        fs::write(lib, b"shared library")?;
        Ok(model)
    }

    #[test]
    fn handwriting_profiles_roundtrip() -> Result<()> {
        if std::env::var_os("REDACTLOCAL_PROFILE_TEST").is_none() {
            let dir = tempfile::tempdir()?;
            let status = Command::new(std::env::current_exe()?)
                .args([
                    "--exact",
                    "ai::uninstall_tests::handwriting_profiles_roundtrip",
                ])
                .env("REDACTLOCAL_PROFILE_TEST", "1")
                .env("XDG_CONFIG_HOME", dir.path().join("config"))
                .env("REDACTLOCAL_CACHE", dir.path().join("cache"))
                .status()?;
            ensure!(status.success());
            return Ok(());
        }
        let cache = cache();
        for engine in [Engine::Paddle, Engine::Lines, Engine::Small, Engine::Glm] {
            fixture(&cache, engine)?;
        }
        for profile in [Profile::Balanced, Profile::Fast, Profile::HighAccuracy] {
            let models = Handwriting {
                profile,
                paddle: true,
                lines: true,
                trocr: false,
            };
            save_model_choices(false, false, models)?;
            assert_eq!(model_choices().2, models);
        }
        for engine in [Engine::Glm, Engine::Small] {
            installed(engine).unwrap().uninstall()?;
            assert!(installed(engine).is_none());
        }
        assert!(installed(Engine::Paddle).is_some());
        Ok(())
    }

    #[test]
    fn model_choices_survive_restart() -> Result<()> {
        // Use separate processes so tests never write the user's preferences or
        // change the environment of the other tests running at the same time.
        let Ok(stage) = std::env::var("REDACTLOCAL_MODEL_PREFS_TEST") else {
            let dir = tempfile::tempdir()?;
            let config = dir.path().join("config");
            let cache = dir.path().join("cache");
            fixture(&cache, Engine::Piiranha)?;
            let wiki = fixture(&cache, Engine::WikiNeural)?;
            let handwriting = fixture(&cache, Engine::TrOcr)?;
            let paddle = fixture(&cache, Engine::Paddle)?;
            let lines = fixture(&cache, Engine::Lines)?;
            for stage in ["enable", "change", "missing"] {
                if stage == "missing" {
                    wiki.uninstall()?;
                    handwriting.uninstall()?;
                    paddle.uninstall()?;
                    lines.uninstall()?;
                }
                let status = Command::new(std::env::current_exe()?)
                    .args([
                        "--exact",
                        "ai::uninstall_tests::model_choices_survive_restart",
                    ])
                    .env("REDACTLOCAL_MODEL_PREFS_TEST", stage)
                    .env("XDG_CONFIG_HOME", &config)
                    .env("REDACTLOCAL_CACHE", &cache)
                    .status()?;
                assert!(status.success());
                let saved = fs::read_to_string(config.join("redactlocal/models"))?;
                assert_eq!(
                    saved,
                    if stage == "enable" {
                        "piiranha\ntrocr\nppocrv6\nppocrv6-det\n"
                    } else {
                        "wikineural\ntrocr\nppocrv6\nppocrv6-det\n"
                    }
                );
            }
            return Ok(());
        };
        use eframe::egui;
        let mut app = crate::App::with_preferences();
        assert_eq!(
            (app.cfg.ai, app.cfg.wiki, app.cfg.handwriting),
            (
                stage == "change",
                false,
                Handwriting {
                    trocr: stage == "change",
                    paddle: stage == "change",
                    profile: Profile::Balanced,
                    lines: stage == "change"
                }
            )
        );
        if stage == "missing" {
            return Ok(());
        }
        app.settings = true;
        app.cfg.custom = "private term".into();
        app.cfg.allowed = "private exception".into();
        let ctx = egui::Context::default();
        crate::style::setup(&ctx);
        if stage == "enable" {
            // Simulate the completion of both verified downloads in this isolated profile.
            for engine in [Engine::Piiranha, Engine::WikiNeural] {
                let (tx, rx) = std::sync::mpsc::channel();
                let mut job = crate::Job::new("download", |_| anyhow::bail!("unused"));
                job.rx = rx;
                tx.send(Ok(crate::Done::Installed(engine))).unwrap();
                app.job = Some(job);
                app.poll_job(&ctx);
                assert!(app.cfg.ai);
                assert_eq!(app.cfg.wiki, engine == Engine::WikiNeural);
                assert_eq!(
                    model_choices(),
                    (app.cfg.ai, app.cfg.wiki, app.cfg.handwriting)
                );
            }
        }
        let mut frame = |events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1210., 815.),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| app.preferences(ctx),
            )
            .shapes
        };
        frame(vec![]);
        frame(vec![]);
        frame(vec![]);
        let mut click = |label| crate::click_label(label, &mut frame);
        click("Lokale modellen");
        if stage == "enable" {
            click("PP-OCRv6 · Handschriftlezer");
            click("PP-OCRv6 · Regeldetectie");
            click("TrOCR");
        }
        // Scroll to the noncommercial models, including their licence rows.
        frame(vec![egui::Event::PointerMoved(egui::pos2(480., 420.))]);
        frame(vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0., -400.),
            modifiers: Default::default(),
        }]);
        for _ in 0..30 {
            frame(vec![]);
        }
        if stage == "change" {
            crate::click_label("Piiranha", &mut frame);
        }
        crate::click_label("WikiNeural", &mut frame);
        assert!(app.error.is_empty());
        assert_eq!(
            (app.cfg.ai, app.cfg.wiki),
            (stage == "enable", stage == "change")
        );
        Ok(())
    }

    #[test]
    fn uninstall_is_confirmed_and_scoped_to_one_model() -> Result<()> {
        use eframe::egui;
        let temp = tempfile::tempdir()?;
        let model = fixture(temp.path(), Engine::Piiranha)?;
        let other = fixture(temp.path(), Engine::WikiNeural)?;
        let unrelated = model.path().join("notes.txt");
        fs::write(&unrelated, b"keep")?;
        let ctx = egui::Context::default();
        crate::style::setup(&ctx);
        let mut app = crate::App {
            settings: true,
            uninstall: Some(model.clone()),
            ..Default::default()
        };
        app.cfg.ai = true;
        app.cfg.wiki = true;
        let click = |app: &mut crate::App, label: &str| {
            crate::click_label(label, |events| {
                ctx.run(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(900., 640.),
                        )),
                        events,
                        ..Default::default()
                    },
                    |ctx| app.confirm_uninstall(ctx),
                )
                .shapes
            });
        };
        click(&mut app, "Annuleren");
        assert!(app.uninstall.is_none() && app.job.is_none() && app.cfg.ai && model.complete());
        app.uninstall = Some(model.clone());
        click(&mut app, "Deïnstalleren");
        let done = app
            .job
            .take()
            .unwrap()
            .rx
            .recv_timeout(std::time::Duration::from_secs(30))??;
        assert!(matches!(done, crate::Done::Uninstalled));
        assert!(!app.cfg.ai && app.cfg.wiki);
        for (file, _) in model.engine.files() {
            assert!(!model.path().join(file).exists());
        }
        assert!(other.complete() && unrelated.is_file());
        other.uninstall()?;
        assert!(!other.path().exists() && temp.path().join(LIB).is_file());
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn uninstall_rejects_linked_model_directory() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let model = fixture(temp.path(), Engine::Piiranha)?;
        let actual = temp.path().join("unrelated");
        fs::rename(model.path(), &actual)?;
        std::os::unix::fs::symlink(&actual, model.path())?;
        assert!(model.uninstall().is_err());
        assert!(model.complete());
        Ok(())
    }
}
