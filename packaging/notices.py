"""Generate a reproducible inventory from Cargo.lock, including target-specific crates."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
EXTRA = ROOT / "packaging/notices"
NOTICE = re.compile(r"^(?:licen[cs]e|copying|unlicense|notices?)(?:[-._].*)?$", re.I)
FONT_FILES = ["Hack-Regular.txt", "OFL.txt", "UFL.txt", "emoji-icon-font-mit-license.txt"]
# Fail on unknown terms. Exact package and expression changes also change the inventory.
SIMPLE = {"0BSD", "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "BSD-2-Clause",
          "BSD-3-Clause", "BSL-1.0", "CC0-1.0", "ISC", "MIT", "MIT-0", "Unicode-3.0",
          "Unlicense", "Zlib"}


def permitted(name, expression):
    if name in {"mupdf", "mupdf-sys"}:
        return expression == "AGPL-3.0"
    if name == "encoding_rs":
        return expression == "(Apache-2.0 OR MIT) AND BSD-3-Clause"
    if name == "epaint_default_fonts":
        return expression == "(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0"
    if name == "r-efi" and expression == "MIT OR Apache-2.0 OR LGPL-2.1-or-later":
        return True
    if expression in {"Apache-2.0 AND MIT", "(MIT OR Apache-2.0) AND Unicode-3.0"}:
        return True
    return bool(expression) and all(t.strip() in SIMPLE for t in re.split(r" OR |/", expression))


def files(root):
    return sorted(p for p in root.iterdir() if p.is_file() and NOTICE.match(p.name))


def generate():
    data = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version=1"], cwd=ROOT))
    packages = sorted(data["packages"], key=lambda p: (p["name"], p["version"]))
    roots = {p["name"]: Path(p["manifest_path"]).parent for p in packages}
    # The pinned MuPDF binding includes the unmodified GNU AGPL v3 text.
    if (ROOT / "LICENSE").read_text(encoding="utf-8").strip() != (roots["mupdf"] / "LICENSE").read_text(encoding="utf-8").strip():
        raise ValueError("Check LICENSE against the full AGPL version 3 text")
    rows, texts = [], {}

    def add(path):
        text = "\n".join(line.rstrip() for line in path.read_text(encoding="utf-8-sig").splitlines()).strip()
        if not text:
            raise ValueError(f"Empty notice in {path}")
        key = hashlib.sha256(text.encode()).hexdigest()[:12]
        if texts.setdefault(key, text) != text:
            raise ValueError("Duplicate notice identifier")
        return key

    def ids(paths):
        return ", ".join(sorted(set(map(add, paths))))

    for p in packages:
        name, version, license_id = p["name"], p["version"], p["license"]
        if p["id"] in data["workspace_members"]:
            if name != "redactlocal" or license_id != "AGPL-3.0-only":
                raise ValueError("Check the project licence in Cargo.toml")
            continue
        if p["source"] != "registry+https://github.com/rust-lang/crates.io-index" or not permitted(name, license_id):
            raise ValueError(f"Review source and licence of {name} {version} ({license_id})")
        root = Path(p["manifest_path"]).parent
        notices = files(root)
        if not notices:
            # Several monorepos omit their top-level licence from the .crate archive.
            if name == "mupdf-sys":
                notices = [root / "mupdf/COPYING"]
            elif name == "clipboard-win":
                notices = [roots["error-code"] / "LICENSE"]
            elif name == "hexf-parse":
                notices = [EXTRA / "CC0-1.0.txt"]
            elif name == "dispatch" or "madsmtm/objc2" in (p["repository"] or ""):
                notices = [EXTRA / "objc2-MIT.txt"]
                if name != "dispatch":
                    notices.append(EXTRA / "objc2.md")
            elif "Apache-2.0" in license_id:
                notices = [EXTRA / "Apache-2.0.txt"]
            else:
                raise ValueError(f"Missing licence text for {name} {version}")
        if name == "epaint_default_fonts":
            notices.extend(root / "fonts" / f for f in FONT_FILES)
        rows.append(f"| [{name}](https://crates.io/crates/{name}/{version}) | {version} | {license_id} | {ids(notices)} |")

    mupdf = roots["mupdf-sys"] / "mupdf"
    other = {"FreeType": [EXTRA / "FreeType.txt"],
             "Lato": [ROOT / "assets/LICENSE-Lato"],
             "Font Awesome": [ROOT / "assets/LICENSE-FontAwesome"]}
    fonts = roots["oxml-layout"] / "fonts"
    for family in ("Caladea", "Carlito", "Gelasio", "Liberation", "Noto", "Selawik"):
        other["Word / " + family] = [fonts / ("LICENSE-" + family)]
    for folder in ("thirdparty", "resources/fonts"):
        for sub in sorted((mupdf / folder).iterdir()):
            if sub.is_dir() and files(sub):
                other["MuPDF / " + sub.name] = files(sub)
    header = (ROOT / "packaging/notices.md").read_text(encoding="utf-8").rstrip()
    index = [header, "", "## Additional notices", "", "| Component | Text IDs |", "| --- | --- |"]
    index.extend(f"| {k} | {ids(v)} |" for k, v in sorted(other.items()))
    index.extend(["", "## Rust dependency inventory", "",
                  f"All {len(rows)} locked packages are listed, including build tools and platform alternatives.",
                  "Look up the IDs in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt).",
                  "Where a package offers a choice, its supplied alternatives may appear together.",
                  "Run `python3 packaging/notices.py --write` after reviewing dependency changes.", "",
                  "| Crate | Version | Declared licence | Text IDs |", "| --- | --- | --- | --- |", *rows])
    bundle = "".join(f"===== {k} =====\n\n{v}\n\n" for k, v in sorted(texts.items()))
    return {"THIRD_PARTY_NOTICES.md": "\n".join(index) + "\n",
            "THIRD_PARTY_LICENSES.txt": bundle.rstrip() + "\n"}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="Update tracked notices after review")
    args = parser.parse_args()
    for name, content in generate().items():
        dest = ROOT / name
        if args.write:
            dest.write_bytes(content.encode())
        elif not dest.is_file() or dest.read_text(encoding="utf-8") != content:
            raise SystemExit(f"{name} is missing or stale. Review the changes, then run with --write.")
    print("Third-party licence inventory checked.")
