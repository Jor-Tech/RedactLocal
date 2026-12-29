"""Extract a single reviewed release body. Never synthesize notes from Git history."""
import re
import sys
from pathlib import Path


def extract(changelog, version):
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
        raise ValueError("Expected X.Y.Z")
    text = re.sub(r"<!--.*?-->", "", changelog, flags=re.S)
    sections = re.split(r"^##[ \t]+([^\n]+)$", text, flags=re.M)
    bodies = [body.strip() for heading, body in zip(sections[1::2], sections[2::2])
              if heading.strip() == "v" + version]
    if len(bodies) != 1:
        raise ValueError(f"Expected exactly one '## v{version}' section in CHANGELOG.md")
    body = bodies[0]
    if re.search(r"\b(TODO|TBD|FIXME|PLACEHOLDER)\b", body, re.I) or not any(
        re.match(r"^[-*] +", line) and len(re.findall(r"\w+", line)) >= 4
        for line in body.splitlines()
    ):
        raise ValueError(f"Write user-facing bullet points for v{version} before release")
    return body + "\n"


if __name__ == "__main__":
    root = Path(__file__).resolve().parents[1]
    result = extract((root / "CHANGELOG.md").read_text(encoding="utf-8"), sys.argv[1])
    path = root / "target/release-notes.md"
    path.parent.mkdir(exist_ok=True)
    path.write_text(result, encoding="utf-8")
