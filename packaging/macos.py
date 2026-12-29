"""Relocate Homebrew OCR libraries and create a drag-to-Applications DMG."""
from pathlib import Path
import os
import plistlib
import re
import shutil
import struct
from build import ARCH, TARGET, output, run, sign


def ocr(dest, licenses):
    dest.mkdir()
    frameworks = dest.parent / "Frameworks"
    frameworks.mkdir()
    brew = Path(output("brew", "--prefix"))
    seen = {}

    def copy_macho(source, target):
        source = source.resolve(strict=True)
        if target in seen:
            if source != seen[target]:
                raise RuntimeError(f"Conflicting dylibs for {target}")
            return
        seen[target] = source
        shutil.copyfile(source, target)
        target.chmod(0o755)
        for notice in source.parent.parent.glob("LICEN[CS]E*"):
            if notice.is_file():
                shutil.copyfile(notice, licenses / f"{source.name}-{notice.name}")
        rpaths = [source.parent, brew / "lib"]
        for item in re.findall(r"cmd LC_RPATH\s+cmdsize \d+\s+path (.*?) \(offset", output("otool", "-l", source)):
            rpaths.append(Path(item.replace("@loader_path", str(source.parent))))
        changes = []
        if target.suffix == ".dylib":
            changes.extend(["-id", "@rpath/" + target.name])
        for line in output("otool", "-L", source).splitlines()[1:]:
            dep = line.strip().split(" (compatibility")[0]
            if dep.startswith(("/usr/lib/", "/System/Library/")):
                continue
            path = Path(dep.replace("@loader_path", str(source.parent)))
            if dep.startswith("@rpath/"):
                path = next(p / path.name for p in rpaths
                            if (p / path.name).exists())
            if path.resolve() == source:
                continue
            bundled = frameworks / path.name
            copy_macho(path, bundled)
            relative = os.path.relpath(bundled, target.parent)
            changes.extend(["-change", dep, "@loader_path/" + relative])
        if changes:
            run("install_name_tool", *changes, target)
        sign(target)

    if ARCH == "x64":
        prefix = TARGET / "intel-ocr/install"
        shutil.copytree(prefix / "licenses", licenses / "intel-ocr")
    else:
        prefix = Path(output("brew", "--prefix", "tesseract"))
    copy_macho(prefix / "bin/tesseract", dest / "tesseract")


def package(stage, binary, version, prefix):
    app = binary.parents[1]
    resources = binary.parent / "Resources"
    png = Path("assets/redactlocal.png").read_bytes()
    (resources / "RedactLocal.icns").write_bytes(
        struct.pack(">4sI4sI", b"icns", len(png) + 16, b"ic08", len(png) + 8) + png)
    info = dict(CFBundleExecutable="redactlocal", CFBundleName="RedactLocal",
                CFBundleDisplayName="RedactLocal", CFBundleIdentifier="com.jor-tech.redactlocal",
                CFBundlePackageType="APPL", CFBundleIconFile="RedactLocal.icns",
                CFBundleVersion=version, CFBundleShortVersionString=version,
                NSHighResolutionCapable=True)
    (binary.parent / "Info.plist").write_bytes(plistlib.dumps(info))
    sign(binary / "redactlocal-glm")
    sign(app)
    run("codesign", "--verify", "--deep", "--strict", app)
    (stage / "Applications").symlink_to("/Applications")
    dmg = prefix.with_suffix(".dmg")
    run("hdiutil", "create", "-volname", "RedactLocal", "-srcfolder", stage,
        "-format", "UDZO", "-ov", dmg)
    mount = stage.parent / "mounted-release"
    run("hdiutil", "attach", "-readonly", "-nobrowse", "-mountpoint", mount, dmg)
    try:
        run(mount / "RedactLocal.app/Contents/MacOS/redactlocal", "--check-package", timeout=90)
    finally:
        run("hdiutil", "detach", mount)
