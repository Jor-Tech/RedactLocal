//! One application language for the GUI and its background jobs.
//! Detector settings, document text and exported identifiers are independent.
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

// UI tests that skip startup use Dutch labels. The app always calls init()
// before creating a window, starting a scan or loading demo text.
static ENGLISH: AtomicBool = AtomicBool::new(!cfg!(test));

pub fn english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

pub fn tr(nl: &'static str, en: &'static str) -> &'static str {
    if english() { en } else { nl }
}

fn language_path() -> io::Result<PathBuf> {
    Ok(crate::config_dir()?.join("language"))
}

fn read(path: &Path) -> bool {
    !fs::read_to_string(path).is_ok_and(|s| s.trim() == "nl")
}

fn write(path: &Path, english: bool) -> io::Result<()> {
    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(path, if english { "en" } else { "nl" })
}

pub fn init() {
    ENGLISH.store(
        language_path().map_or(true, |path| read(&path)),
        Ordering::Relaxed,
    );
}

pub fn choose(english: bool) -> io::Result<()> {
    ENGLISH.store(english, Ordering::Relaxed);
    write(&language_path()?, english)
}

#[test]
fn preference_roundtrip() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("redactlocal/language");
    assert!(read(&path));
    write(&path, true)?;
    assert!(read(&path));
    write(&path, false)?;
    assert!(!read(&path));
    fs::write(&path, "unknown")?;
    assert!(read(&path));
    Ok(())
}
