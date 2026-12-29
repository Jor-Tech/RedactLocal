//! Only the active download cache belongs to this user. Never sweep a whole
//! directory, a launcher-provided fallback, or a shared runtime.
use super::{Engine, cached_models, cached_ocr, verify};
use crate::i18n::{english, tr};
use anyhow::{Context, Result, ensure};
use std::fs;
use std::path::{Path, PathBuf};

const ENGINES: [Engine; 7] = [
    Engine::Piiranha,
    Engine::WikiNeural,
    Engine::TrOcr,
    Engine::Paddle,
    Engine::Small,
    Engine::Lines,
    Engine::Glm,
];

#[derive(Clone, PartialEq, Eq)]
struct File {
    path: PathBuf,
    hash: &'static str,
    bytes: u64,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Inventory {
    pub root: PathBuf,
    pub count: usize,
    pub bytes: u64,
    files: Vec<File>,
}

// Do not traverse redirected directories (including Windows junctions).
fn metadata(path: &Path) -> Result<Option<fs::Metadata>> {
    let meta = match path.symlink_metadata() {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e).with_context(|| path.display().to_string()),
    };
    #[cfg(windows)]
    let linked = {
        use std::os::windows::fs::MetadataExt;
        meta.file_attributes() & 0x400 != 0 // FILE_ATTRIBUTE_REPARSE_POINT
    };
    #[cfg(not(windows))]
    let linked = meta.is_symlink();
    ensure!(
        !linked,
        "{} · {}",
        tr("Gekoppeld pad overgeslagen", "Refusing a linked path"),
        path.display()
    );
    Ok(Some(meta))
}

fn directory(path: &Path) -> Result<bool> {
    let Some(meta) = metadata(path)? else {
        return Ok(false);
    };
    ensure!(
        meta.is_dir(),
        "{} · {}",
        tr("Ongeldige map", "Invalid folder"),
        path.display()
    );
    Ok(true)
}

fn regular(path: &Path) -> Result<Option<u64>> {
    let Some(meta) = metadata(path)? else {
        return Ok(None);
    };
    ensure!(
        meta.is_file(),
        "{} · {}",
        tr("Geen gewoon bestand", "Not a regular file"),
        path.display()
    );
    Ok(Some(meta.len()))
}

fn check_root(root: &Path) -> Result<bool> {
    ensure!(
        root.is_absolute()
            && root.parent().is_some()
            && !root
                .components()
                .any(|c| c == std::path::Component::ParentDir),
        "{}",
        tr("Ongeldige opslagmap", "Invalid storage folder")
    );
    // The parent can be a standard OS alias (e.g. /var on macOS). Check the
    // app-specific directory itself and every directory below it.
    #[cfg(windows)]
    if let Some(parent) = root.parent()
        && parent
            .file_name()
            .is_some_and(|s| s.eq_ignore_ascii_case("RedactLocal"))
        && !directory(parent)?
    {
        return Ok(false);
    }
    directory(root)
}

impl Inventory {
    pub fn scan() -> Result<Self> {
        Self::at(super::cache())
    }

    fn at(root: PathBuf) -> Result<Self> {
        let mut result = Self {
            root,
            count: 0,
            bytes: 0,
            files: Vec::new(),
        };
        if !check_root(&result.root)? {
            return Ok(result);
        }
        for engine in ENGINES {
            let dir = result.root.join(engine.folder());
            if !directory(&dir)? {
                continue;
            }
            let mut found = 0;
            for &(name, hash) in engine.files() {
                let path = dir.join(name);
                if path.parent() != Some(&dir) && !directory(path.parent().unwrap())? {
                    continue;
                }
                if let Some(bytes) = regular(&path)? {
                    result.bytes += bytes;
                    found += 1;
                    result.files.push(File { path, hash, bytes });
                }
            }
            if found == engine.files().len() {
                result.count += 1;
            }
        }
        Ok(result)
    }

    pub fn empty(&self) -> bool {
        self.files.is_empty()
    }

    pub fn size(&self) -> String {
        let (divisor, unit) = if self.bytes >= 1_000_000_000 {
            (1e9, "GB")
        } else if self.bytes >= 1_000_000 {
            (1e6, "MB")
        } else if self.bytes >= 1000 {
            (1e3, "kB")
        } else {
            return format!("{} B", self.bytes);
        };
        let size = format!("{:.2} {unit}", self.bytes as f64 / divisor);
        if english() {
            size
        } else {
            size.replace('.', ",")
        }
    }

    pub fn summary(&self) -> String {
        format!(
            "{} {}  ·  {}",
            self.count,
            if self.count == 1 {
                "model"
            } else {
                tr("modellen", "models")
            },
            self.size()
        )
    }

    pub fn remove(&self, progress: impl Fn(usize, usize)) -> Result<()> {
        // Re-scan before changing anything. A download or path substitution
        // since confirmation must not expand the deletion set.
        let unchanged = || -> Result<()> {
            ensure!(
                Self::at(self.root.clone())? == *self,
                "{}",
                tr(
                    "De modelmap is gewijzigd. Controleer je keuze opnieuw.",
                    "Model storage changed. Review your selection again."
                )
            );
            Ok(())
        };
        unchanged()?;
        let total = self.files.len() * 2;
        for (i, file) in self.files.iter().enumerate() {
            verify(&file.path, file.hash).with_context(|| {
                format!(
                    "{} · {}",
                    tr(
                        "Bestand niet herkend. Niets verwijderd",
                        "Unrecognized file. Nothing removed"
                    ),
                    file.path.display()
                )
            })?;
            progress(i + 1, total);
        }
        unchanged()?;
        *cached_models()? = Default::default();
        *cached_ocr()? = Default::default();
        for (i, file) in self.files.iter().enumerate() {
            let parent = file.path.parent().unwrap();
            let folder = parent
                .strip_prefix(&self.root)?
                .components()
                .next()
                .unwrap();
            ensure!(
                check_root(&self.root)?
                    && directory(&self.root.join(folder))?
                    && directory(parent)?
                    && regular(&file.path)? == Some(file.bytes),
                "{}",
                file.path.display()
            );
            fs::remove_file(&file.path).with_context(|| {
                format!(
                    "{} · {}",
                    tr("Verwijderen mislukt", "Removal failed"),
                    file.path.display()
                )
            })?;
            progress(self.files.len() + i + 1, total);
        }
        for file in &self.files {
            let dir = file.path.parent().unwrap();
            let _ = fs::remove_dir(dir);
            if dir.file_name().is_some_and(|s| s == "onnx") {
                let _ = fs::remove_dir(dir.parent().unwrap());
            }
        }
        Ok(())
    }
}

fn settings() -> Result<Vec<PathBuf>> {
    let root = crate::config_dir()?;
    let mut files = vec![];
    if check_root(&root)? {
        for name in ["language", "models"] {
            let path = root.join(name);
            if regular(&path)?.is_some() {
                files.push(path);
            }
        }
    }
    Ok(files)
}

#[cfg(any(windows, target_os = "linux", test))]
pub fn has_settings() -> Result<bool> {
    Ok(!settings()?.is_empty())
}

pub fn reset_settings() -> Result<()> {
    let files = settings()?;
    // Validate both files before removing either. Leave unfamiliar formats
    // (including preferences written by a future version) untouched.
    for file in &files {
        let recognized = regular(file)?.is_some_and(|len| len <= 4096)
            && fs::read_to_string(file).is_ok_and(|value| {
                if file.ends_with("language") {
                    matches!(value.trim(), "en" | "nl")
                } else {
                    value.lines().all(|id| {
                        matches!(id, "profile-fast" | "profile-high")
                            || ENGINES.iter().any(|e| e.folder() == id)
                    })
                }
            });
        ensure!(
            recognized,
            "{} · {}",
            tr(
                "Onbekend instellingenbestand. Instellingen behouden",
                "Unrecognized preferences file. Settings kept"
            ),
            file.display()
        );
    }
    for file in files {
        fs::remove_file(&file).with_context(|| file.display().to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_counts_whole_models_and_sizes_partial_downloads() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().join("models");
        let scan = || Inventory::at(root.clone());
        assert!(scan()?.empty());
        fs::create_dir_all(root.join("ppocrv6-det"))?;
        fs::create_dir_all(root.join("piiranha/onnx"))?;
        fs::write(root.join("piiranha/onnx/notes.txt"), "keep")?;
        let runtime = root.join(super::super::LIB);
        fs::create_dir_all(runtime.parent().unwrap())?;
        fs::write(runtime, "keep")?;
        assert!(scan()?.empty());
        fs::write(root.join("ppocrv6-det/inference.onnx"), "abc")?;
        let snapshot = scan()?;
        assert_eq!((snapshot.count, snapshot.bytes), (1, 3));
        fs::write(root.join("piiranha/onnx/model_quantized.onnx"), "1234")?;
        assert!(snapshot.remove(|_, _| panic!()).is_err());
        let inventory = scan()?;
        assert_eq!((inventory.count, inventory.bytes), (1, 7));
        assert!(inventory.remove(|_, _| panic!()).is_err());
        assert!(inventory == scan()?);
        assert!(root.join("piiranha/onnx/notes.txt").exists());
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn cleanup_rejects_redirects() -> Result<()> {
        use std::os::unix::fs::symlink;
        let tmp = tempfile::tempdir()?;
        let outside = tmp.path().join("elsewhere");
        fs::create_dir(&outside)?;
        for name in [
            "",
            "piiranha",
            "piiranha/onnx",
            "piiranha/onnx/model_quantized.onnx",
        ] {
            let dir = tempfile::tempdir()?;
            let root = dir.path().join("cache");
            let link = if name.is_empty() {
                root.clone()
            } else {
                root.join(name)
            };
            fs::create_dir_all(link.parent().unwrap())?;
            symlink(&outside, &link)?;
            assert!(Inventory::at(root).is_err());
        }
        Ok(())
    }
}
