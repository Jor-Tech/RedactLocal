"""Both Linux formats carry the same private OCR installation."""
from pathlib import Path
import os
import re
import shutil
import subprocess
from build import fetch, output, run


def ocr(dest, licenses):
    dest.mkdir()
    tesseract = shutil.which("tesseract")
    shutil.copy2(tesseract, dest)
    libs = output("ldd", tesseract)
    if "not found" in libs:
        raise RuntimeError(libs)
    paths = [tesseract]
    for name, path in re.findall(r"(\S+) => (/\S+)", libs):
        # Keep the host glibc and loader together. Only Tesseract gets this library path.
        if re.fullmatch(r"lib(c|m|pthread|dl|rt|resolv|util|mvec|anl)\.so\.\d+", name):
            continue
        shutil.copy2(path, dest / name)
        paths.append(path)
        paths.append(path[4:] if path.startswith("/usr/") else "/usr" + path)
    # Query ownership in one pass, including pre-usrmerge paths.
    owners = subprocess.run(["dpkg-query", "-S", *paths],
                            text=True, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    for line in owners.stdout.splitlines():
        package = line.split(":")[0]
        notice = Path("/usr/share/doc") / package / "copyright"
        if notice.is_file():
            shutil.copyfile(notice, licenses / (package + ".txt"))


def package(stage, binary, version, prefix):
    desktop = stage / "redactlocal.desktop"
    desktop.write_text("""[Desktop Entry]
Type=Application
Name=RedactLocal
Comment=Review and redact personal information locally
Exec=redactlocal
Icon=redactlocal
Terminal=false
Categories=Office;
StartupWMClass=redactlocal
""")
    run("desktop-file-validate", desktop)
    deb = stage / "deb"
    (deb / "DEBIAN").mkdir(parents=True)
    (deb / "DEBIAN/control").write_text(f"""Package: redactlocal
Version: {version}
Architecture: amd64
Maintainer: RedactLocal <noreply@github.com>
Section: utils
Priority: optional
Depends: libc6 (>= 2.35), libgcc-s1, libstdc++6, libxkbcommon0, libxkbcommon-x11-0, libgl1, libegl1, libx11-6, libxcursor1, libxi6, libxrandr2, libwayland-client0, curl, ca-certificates, xdg-utils
Recommends: xdg-desktop-portal, xdg-desktop-portal-gtk, xwayland
Description: Local PDF and text redaction with Dutch and English OCR
""")
    for tree in [deb, stage / "RedactLocal.AppDir"]:
        usr = tree / "usr"
        (usr / "bin").mkdir(parents=True)
        shutil.copytree(binary, usr / "lib/redactlocal")
        (usr / "bin/redactlocal").symlink_to("../lib/redactlocal/redactlocal")
        for file, target in [(desktop, "applications"), ("assets/redactlocal.png", "icons/hicolor/256x256/apps")]:
            folder = usr / "share" / target
            folder.mkdir(parents=True)
            shutil.copy2(file, folder)
    pkg = prefix.with_suffix(".deb")
    run("dpkg-deb", "--root-owner-group", "-Zxz", "-z3", "--build", deb, pkg)
    run("dpkg-deb", "-x", pkg, stage / "installed")
    run(stage / "installed/usr/bin/redactlocal", "--check-package", timeout=90)

    app = stage / "RedactLocal.AppDir"
    shutil.copy2(desktop, app)
    shutil.copy2("assets/redactlocal.png", app)
    (app / "AppRun").symlink_to("usr/lib/redactlocal/redactlocal")
    tool = fetch("https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage",
                 "ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0")
    tool.chmod(0o755)
    # Reuse the pinned tool's own x64 runtime instead of downloading "continuous".
    runtime = stage / "runtime"
    runtime.write_bytes(tool.read_bytes()[:int(output(tool, "--appimage-offset"))])
    image = prefix.with_suffix(".AppImage")
    run(tool, "--appimage-extract-and-run", "--runtime-file", runtime, "-n", app, image,
        env=dict(os.environ, ARCH="x86_64"))
    run(image, "--appimage-extract-and-run", "--check-package", timeout=90)
