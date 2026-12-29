//! Release packages resolve their own tools relative to the executable.
//! Keep the existing system tools and paths for Linux source installs.
use std::{
    io,
    path::{Path, PathBuf},
    process::Command,
};

pub const BUNDLED: bool = cfg!(feature = "bundled");

pub fn config_dir() -> std::io::Result<PathBuf> {
    let dir = |name| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    let base = dir("XDG_CONFIG_HOME").map(|p| p.join("redactlocal"));
    #[cfg(target_os = "linux")]
    let base = base.or_else(|| dir("HOME").map(|p| p.join(".config/redactlocal")));
    #[cfg(target_os = "macos")]
    let base =
        base.or_else(|| dir("HOME").map(|p| p.join("Library/Application Support/RedactLocal")));
    #[cfg(windows)]
    let base = base.or_else(|| dir("LOCALAPPDATA").map(|p| p.join("RedactLocal").join("Config")));
    base.ok_or_else(|| std::io::ErrorKind::NotFound.into())
}

pub fn cache() -> PathBuf {
    if let Some(dir) = std::env::var_os("REDACTLOCAL_CACHE") {
        return dir.into();
    }
    #[cfg(windows)]
    return PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
        .join("RedactLocal")
        .join("Models");
    #[cfg(target_os = "macos")]
    return PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
        .join("Library/Caches/RedactLocal");
    #[cfg(target_os = "linux")]
    return PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".cache/redactlocal");
}

fn bin() -> PathBuf {
    std::env::current_exe()
        .expect("executable path")
        .parent()
        .unwrap()
        .to_owned()
}

fn resources() -> PathBuf {
    if cfg!(target_os = "macos") {
        bin().parent().unwrap().join("Resources")
    } else {
        bin().join("resources")
    }
}

pub fn runtime() -> PathBuf {
    if cfg!(target_os = "macos") {
        bin()
            .parent()
            .unwrap()
            .join("Frameworks/libonnxruntime.dylib")
    } else if cfg!(windows) {
        bin().join("onnxruntime.dll")
    } else {
        bin().join("libonnxruntime.so")
    }
}

pub fn dictionary(name: &str) -> PathBuf {
    if BUNDLED {
        resources().join("dict").join(name)
    } else {
        PathBuf::from("/usr/share/dict").join(name)
    }
}

pub fn command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut cmd = cmd;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
        cmd
    }
    #[cfg(not(windows))]
    cmd
}

pub fn glm() -> Command {
    command(bin().join(format!("redactlocal-glm{}", std::env::consts::EXE_SUFFIX)))
}

pub fn tesseract() -> Command {
    if !BUNDLED {
        return command("tesseract");
    }
    let dir = if cfg!(target_os = "macos") {
        bin().parent().unwrap().join("Helpers")
    } else {
        bin().join("ocr")
    };
    let mut cmd = command(dir.join(format!("tesseract{}", std::env::consts::EXE_SUFFIX)));
    cmd.current_dir(resources())
        .env("TESSDATA_PREFIX", "tessdata");
    #[cfg(target_os = "linux")]
    cmd.env("LD_LIBRARY_PATH", dir);
    cmd
}

// Explorer's command line can fall back to Documents for a path containing
// '/'. Also handle paths supplied by a save dialog or REDACTLOCAL_CACHE.
fn explorer_command(path: &Path) -> Command {
    let mut cmd = command("explorer.exe");
    let native = match path.to_str() {
        Some(s) => PathBuf::from(s.replace('/', "\\")),
        // Preserve non-Unicode names and let PathBuf join with native separators.
        None => path.components().collect(),
    };
    cmd.arg(native);
    cmd
}

fn open_command(path: &Path) -> io::Result<Command> {
    let path = std::path::absolute(path)?;
    // Fail before launching the file manager if the destination disappeared.
    std::fs::metadata(&path)?;
    if cfg!(windows) {
        return Ok(explorer_command(&path));
    }
    let mut cmd = command(if cfg!(target_os = "macos") {
        "/usr/bin/open"
    } else {
        "xdg-open"
    });
    cmd.arg(path);
    Ok(cmd)
}

pub fn open(path: &Path) -> io::Result<()> {
    open_command(path)?.spawn().map(|_| ())
}

pub fn check_package() -> anyhow::Result<()> {
    use anyhow::ensure;
    use std::io::Write;
    use std::process::Stdio;
    ensure!(BUNDLED, "Not a release package");
    for file in [
        "LICENSE",
        "THIRD_PARTY_NOTICES.md",
        "THIRD_PARTY_LICENSES.txt",
        "MuPDF.txt",
        "llama.cpp.txt",
        "onnxruntime.txt",
        "onnxruntime-third-party.txt",
        "LICENSE-FontAwesome",
        "LICENSE-Lato",
        "wdutch.txt",
        "wbritish.txt",
        "tesseract-ocr.txt",
        "tesseract-ocr-eng.txt",
        "tesseract-ocr-nld.txt",
    ] {
        let path = resources().join("licenses").join(file);
        ensure!(
            std::fs::metadata(&path).is_ok_and(|f| f.is_file() && f.len() > 0),
            "Missing licence notice: {file}"
        );
    }
    crate::ai::init_runtime(&cache())?;
    ensure!(!ort::info().is_empty());
    ensure!(glm().arg("--version").status()?.success(), "GLM helper");
    for name in ["dutch", "british-english"] {
        ensure!(std::fs::read_to_string(dictionary(name))?.lines().count() > 10000);
    }
    ensure!(crate::App::tesseract_available(), "OCR languages");
    // Run the same bilingual TSV pipeline on an empty image, without user files.
    let mut child = tesseract()
        .args(["stdin", "stdout", "-l", "nld+eng", "--psm", "6", "tsv"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(b"P5\n128 64\n255\n")?;
    stdin.write_all(&[255; 8192])?;
    drop(stdin);
    let output = child.wait_with_output()?;
    ensure!(
        output.status.success() && output.stdout.starts_with(b"level\tpage_num"),
        "OCR TSV"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;

    #[test]
    fn explorer_receives_one_native_argument_for_storage_and_exports() {
        for (input, expected) in [
            (
                r"C:\Users\Jan\AppData\Local\RedactLocal/Models",
                r"C:\Users\Jan\AppData\Local\RedactLocal\Models",
            ),
            (r"D:/AI modellen/Privé", r"D:\AI modellen\Privé"),
            (r"C:\Users\Jan Vis/Uitvoer", r"C:\Users\Jan Vis\Uitvoer"),
            (
                r"C:\Users\Jan Vis\Uitvoer/dossier 1.pdf",
                r"C:\Users\Jan Vis\Uitvoer\dossier 1.pdf",
            ),
            (
                r"\\server\share/Uitvoer/tekst.txt",
                r"\\server\share\Uitvoer\tekst.txt",
            ),
            (r"C:\Users\Jan\Documents", r"C:\Users\Jan\Documents"),
        ] {
            let cmd = explorer_command(Path::new(input));
            assert_eq!(cmd.get_program(), OsStr::new("explorer.exe"));
            // Path equality on Windows would hide the difference between '/' and '\'.
            assert!(cmd.get_args().eq([OsStr::new(expected)]), "{cmd:?}");
        }
    }

    #[test]
    fn open_checks_destination_and_preserves_native_file_and_folder_names() -> io::Result<()> {
        let temp = tempfile::tempdir()?;
        let folder = temp.path().join("Uitvoer privé");
        let file = folder.join("Kopie met spaties.pdf");
        std::fs::create_dir(&folder)?;
        assert_eq!(
            open_command(&file).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        std::fs::write(&file, b"")?;
        for path in [&file, &folder] {
            let cmd = open_command(path)?;
            let opener = if cfg!(windows) {
                "explorer.exe"
            } else if cfg!(target_os = "macos") {
                "/usr/bin/open"
            } else {
                "xdg-open"
            };
            assert_eq!(cmd.get_program(), OsStr::new(opener));
            assert!(cmd.get_args().eq([path.as_os_str()]), "{cmd:?}");
        }
        Ok(())
    }
}
