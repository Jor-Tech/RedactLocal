"""Build the native release, exercise its bundled dependencies, then wrap it."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / "target"
DIST = TARGET / "dist"
WINDOWS = sys.platform == "win32"
MAC = sys.platform == "darwin"
EXE = ".exe" if WINDOWS else ""
ARCH = {"AMD64": "x64", "x86_64": "x64", "arm64": "arm64"}[platform.machine()]
OS = "windows" if WINDOWS else "macos" if MAC else "linux"
NAME = f"RedactLocal-{OS}-{ARCH}"

# Pinned CPU distributions, independent of the optional model weights.
ORT = {
    "linux-x64": "1fa4dcaef22f6f7d5cd81b28c2800414350c10116f5fdd46a2160082551c5f9b",
    "win-x64": "0b38df9af21834e41e73d602d90db5cb06dbd1ca618948b8f1d66d607ac9f3cd",
    "osx-x86_64": "d10359e16347b57d9959f7e80a225a5b4a66ed7d7e007274a15cae86836485a6",
    "osx-arm64": "b4d513ab2b26f088c66891dbbc1408166708773d7cc4163de7bdca0e9bbb7856",
}


def run(*args, **kwargs):
    subprocess.run(args, check=True, **kwargs)


def output(*args, **kwargs):
    return subprocess.check_output(args, encoding="utf-8", errors="replace", **kwargs).strip()


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def fetch(url, digest):
    dest = TARGET / "downloads" / url.split("/")[-1]
    dest.parent.mkdir(exist_ok=True)
    if not dest.is_file() or sha(dest) != digest:
        run("curl", "-q", "--proto", "=https", "-fsSL", "--retry", "3", "-o", dest, url)
    if sha(dest) != digest:
        raise ValueError(f"Incorrect SHA-256 for {url}")
    return dest


def sign(file):
    run("codesign", "--force", "--sign", "-", "--timestamp=none", file)


def onnx(binary, licenses):
    target = ("osx-" + platform.machine()) if MAC else ("win-" if WINDOWS else "linux-") + ARCH
    folder = f"onnxruntime-{target}-1.23.2"
    archive = folder + (".zip" if WINDOWS else ".tgz")
    src = fetch("https://github.com/microsoft/onnxruntime/releases/download/v1.23.2/" + archive,
                ORT[target])
    if MAC:
        library = "libonnxruntime.1.23.2.dylib"
        dest = binary.parent / "Frameworks/libonnxruntime.dylib"
    elif WINDOWS:
        library = "onnxruntime.dll"
        dest = binary / library
    else:
        library = "libonnxruntime.so.1.23.2"
        dest = binary / "libonnxruntime.so"
    dest.parent.mkdir(exist_ok=True)
    files = {"lib/" + library: dest, "LICENSE": licenses / "onnxruntime.txt",
             "ThirdPartyNotices.txt": licenses / "onnxruntime-third-party.txt"}
    # Only read the expected files. Apple's tarballs have a leading "./".
    with (zipfile.ZipFile(src) if WINDOWS else tarfile.open(src)) as package:
        for name, path in files.items():
            entry = ("./" if MAC else "") + folder + "/" + name
            with (package.open(entry) if WINDOWS else package.extractfile(entry)) as f:
                path.write_bytes(f.read())
    if MAC:
        sign(dest)
    return sha(dest)


def compile_reader(binary, licenses):
    build = (TARGET / "glm-build").resolve()
    run("cmake", "-S", "packaging", "-B", build, "-DCMAKE_BUILD_TYPE=Release",
        *(["-A", "x64"] if WINDOWS else []))
    run("cmake", "--build", build, "--config", "Release", "--target", "redactlocal-glm",
        "--parallel", os.getenv("CMAKE_BUILD_PARALLEL_LEVEL", "3"))
    with tempfile.TemporaryDirectory() as tmp:
        run("cmake", "--install", build, "--config", "Release", "--component", "reader",
            "--prefix", tmp)
        shutil.copy2(Path(tmp) / "bin" / ("redactlocal-glm" + EXE), binary)
        shutil.copytree(Path(tmp) / "licenses", licenses, dirs_exist_ok=True)


def rust(binary, licenses, digest, version):
    env = dict(os.environ, REDACTLOCAL_ORT_SHA256=digest, REDACTLOCAL_PACKAGE_VERSION=version)
    build_dir = Path(env.setdefault("CARGO_TARGET_DIR", str(TARGET / "package-cargo")))
    flags = ["--release", "--features", "bundled", "--locked"]
    run("cargo", "build", *flags, env=env)
    shutil.copy2(build_dir / "release" / ("redactlocal" + EXE), binary)
    metadata = json.loads(output("cargo", "metadata", "--locked", "--format-version=1",
                                 "--filter-platform", output("rustc", "-vV").split("host: ")[1].splitlines()[0]))
    mupdf = next(p for p in metadata["packages"] if p["name"] == "mupdf-sys")
    shutil.copy2(Path(mupdf["manifest_path"]).parent / "mupdf/COPYING", licenses / "MuPDF.txt")
    # Run the test binary inside the staged layout so it cannot use system OCR.
    messages = output("cargo", "test", *flags, "--no-run", "--message-format=json",
                      env=env)
    tests = next(x["executable"] for x in map(json.loads, messages.splitlines())
                 if x.get("executable") and x["profile"]["test"])
    test = binary / ("package-tests" + EXE)
    shutil.copy2(tests, test)
    run(test)
    run(test, "--ignored", "--exact", *["document::tests::" + name for name in
        ["crop_ocr_maps_words_back_to_original_pdf", "expand_scan_by_whole_words",
         "adjust_scanned_pdf_and_export", "ocr",
         "word_image_only_uses_ocr_without_exporting_transcriptions"]])
    if os.getenv("TEST_MODELS") == "yes":
        with tempfile.TemporaryDirectory() as cache:
            isolated = dict(env, REDACTLOCAL_CACHE=cache, REDACTLOCAL_FETCH_TEST_MODELS="1")
            run(test, "--ignored", "--exact", "document::handwriting::package_readers", env=isolated)
            run(test, "--ignored", "--exact", "ai::inference", "ai::multilingual_names", env=isolated)
    test.unlink()


def main():
    os.chdir(ROOT)
    if len(sys.argv) != 3 or sys.argv[1] != f"{OS}-{ARCH}":
        raise SystemExit(f"Expected build.py {OS}-{ARCH} VERSION")
    version = sys.argv[2]
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
        raise SystemExit("Expected a numeric X.Y.Z version")
    DIST.mkdir(exist_ok=True)
    if MAC:
        import macos as native
    elif WINDOWS:
        import windows as native
    else:
        import linux as native
    with tempfile.TemporaryDirectory(dir=TARGET, prefix="Release test ") as temp:
        stage = Path(temp)
        binary = stage / ("RedactLocal.app/Contents/MacOS" if MAC else "RedactLocal")
        binary.mkdir(parents=True)
        resources = binary.parent / "Resources" if MAC else binary / "resources"
        shutil.copytree(TARGET / "ocr-data", resources)
        licenses = resources / "licenses"
        for name in ("LICENSE", "THIRD_PARTY_NOTICES.md", "THIRD_PARTY_LICENSES.txt", "PRIVACY.md", "SECURITY.md"):
            shutil.copyfile(ROOT / name, licenses / name)
        compile_reader(binary, licenses)
        native.ocr(binary.parent / "Helpers" if MAC else binary / "ocr", licenses)
        digest = onnx(binary, licenses)
        rust(binary, licenses, digest, version)
        run(binary / ("redactlocal" + EXE), "--check-package", timeout=90)
        native.package(stage, binary, version, DIST / NAME)


if __name__ == "__main__":
    main()
