"""Windows setup for the current user or all users, with private OCR libraries."""
from pathlib import Path
import os
import re
import shutil
import struct
import subprocess
from build import ROOT, output, run


def ocr(dest, licenses):
    dest.mkdir()
    ucrt = Path(os.environ["UCRT_ROOT"])
    tools = ucrt / "bin"
    pending = ["tesseract.exe"]
    while pending:
        name = pending.pop()
        if (dest / name).exists():
            continue
        shutil.copy2(tools / name, dest)
        imports = output(tools / "objdump.exe", "-p", tools / name)
        for dll in re.findall(r"DLL Name:\s*(\S+)", imports):
            if (tools / dll).is_file():
                pending.append(dll)
    shutil.copytree(ucrt / "share/licenses", licenses / "msys2")


def package(stage, binary, version, prefix):
    png = (ROOT / "assets/redactlocal.png").read_bytes()
    # ICO directory entry for the original 256x256 PNG.
    icon = struct.pack("<HHHBBBBHHII", 0, 1, 1, 0, 0, 0, 0, 1, 32, len(png), 22)
    (binary / "RedactLocal.ico").write_bytes(icon + png)
    compiler = Path(os.environ["ProgramFiles(x86)"]) / "Inno Setup 6/ISCC.exe"
    run(shutil.which("iscc") or compiler, f"/DSource={binary}", f"/DVersion={version}",
        f"/O{prefix.parent}", f"/F{prefix.name}-setup", ROOT / "packaging/windows.iss")
    check_installer(str(prefix) + "-setup.exe", stage)


def check_installer(setup, stage):
    import winreg

    silent = ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]

    def check_uninstall_commands(mode, installed):
        shared = mode == "/ALLUSERS"
        hive = winreg.HKEY_LOCAL_MACHINE if shared else winreg.HKEY_CURRENT_USER
        key = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Jor-Tech.RedactLocal_is1"
        with winreg.OpenKey(hive, key, 0, winreg.KEY_READ | winreg.KEY_WOW64_64KEY) as handle:
            normal = winreg.QueryValueEx(handle, "UninstallString")[0]
            quiet = winreg.QueryValueEx(handle, "QuietUninstallString")[0]
        exe = f'"{installed / "unins000.exe"}"'
        expected = exe + (" /RedactLocalSharedPrompt /SILENT" if shared else "")
        if normal.casefold() != expected.casefold() or quiet.casefold() != (exe + " /SILENT").casefold():
            raise RuntimeError(f"Unexpected {mode} uninstall commands: {normal!r}, {quiet!r}")

    def exercise(mode, installed, shortcut=None):
        print(f"Testing {mode} installation in {installed}", flush=True)
        args = [] if shortcut else ["/DIR=" + str(installed)]
        run(setup, *silent, mode, *args, timeout=180)
        app = installed / "redactlocal.exe"
        try:
            check_uninstall_commands(mode, installed)
            run(app, "--check-package", timeout=90)
            if shortcut and not shortcut.is_file():
                raise RuntimeError(f"Missing Start menu shortcut: {shortcut}")
        finally:
            run(installed / "unins000.exe", *silent, timeout=90)
        if app.exists() or (shortcut and shortcut.exists()):
            raise RuntimeError(f"{mode} uninstall failed")

    # Only use the real default folders on a disposable hosted Windows runner.
    if os.getenv("RUNNER_ENVIRONMENT") != "github-hosted":
        exercise("/CURRENTUSER", stage / "Installed")
        return

    personal = Path(os.environ["LOCALAPPDATA"]) / "Programs/RedactLocal"
    shared = Path(os.environ["ProgramFiles"]) / "RedactLocal"
    menu = Path("Microsoft/Windows/Start Menu/Programs/RedactLocal.lnk")
    user_link = Path(os.environ["APPDATA"]) / menu
    shared_link = Path(os.environ["ProgramData"]) / menu
    if any(p.exists() for p in (personal, shared, user_link, shared_link)):
        raise RuntimeError("Expected a clean Windows runner")

    # Even on an elevated runner the wrong mode must stop before copying files.
    invalid = subprocess.run([setup, *silent, "/CURRENTUSER", "/DIR=" + str(shared)],
                             timeout=90)
    if invalid.returncode == 0 or (shared / "redactlocal.exe").exists():
        raise RuntimeError("Per-user setup accepted Program Files")
    exercise("/CURRENTUSER", personal, user_link)
    exercise("/ALLUSERS", shared, shared_link)
