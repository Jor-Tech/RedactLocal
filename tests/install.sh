#!/usr/bin/env bash
# Exercise installation and removal without downloading or installing packages.
set -euo pipefail
root=$(cd -- "$(dirname -- "$0")/.." && pwd -P)
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
cd "$tmp"
export HOME="$tmp/home" XDG_DATA_HOME="$tmp/user data" CARGO_HOME="$tmp/cargo"
export PATH="$tmp/bin:$PATH"
app="$XDG_DATA_HOME/redactlocal"
entry="$XDG_DATA_HOME/applications/redactlocal.desktop"
mkdir -p bin repo/assets "$HOME/.config/redactlocal" "$HOME/.cache/redactlocal" "$XDG_DATA_HOME/applications"
cp "$root"/{install.sh,uninstall.sh,LICENSE,THIRD_PARTY_NOTICES.md,THIRD_PARTY_LICENSES.txt,PRIVACY.md,SECURITY.md} repo/
cp "$root/assets/redactlocal.png" repo/assets/
echo nl > "$HOME/.config/redactlocal/language"
echo model > "$HOME/.cache/redactlocal/model"

# Simulate missing packages, multiple architectures and an old compiler.
cat > bin/dpkg-query <<'EOF'
#!/bin/sh
case "$3" in
    tesseract-ocr-nld) exit 1 ;;
    libxkbcommon-x11-0) printf 'amd64 installed\ni386 installed\n' ;;
    libgl1) printf 'amd64 config-files\ni386 installed\n' ;;
    wdutch) printf 'all installed\n' ;;
    *) printf 'amd64 installed\n' ;;
esac
EOF
cat > bin/sudo <<'EOF'
#!/bin/sh
echo "$*" >> "$HOME/packages"
EOF
cat > bin/rustc <<'EOF'
#!/bin/sh
if [ "${RUSTUP_TOOLCHAIN:-}" = stable ]; then echo 'rustc 1.93.1'; else echo 'rustc 1.80.0'; fi
EOF
cat > bin/rustup <<'EOF'
#!/bin/sh
echo "$*" > "$HOME/toolchain"
EOF
cat > repo/build.sh <<'EOF'
#!/bin/sh
set -eu
mkdir -p "$CARGO_TARGET_DIR/release"
echo "${BUILD:-first}" > "$CARGO_TARGET_DIR/release/redactlocal"
EOF
printf '#!/bin/sh\nexit 1\n' > bin/curl
touch bin/apt-get bin/cargo
chmod +x bin/* repo/build.sh

printf '[Desktop Entry]\nExec=%s/repo/start.sh\n' "$tmp" > "$entry"
repo/install.sh
grep -Fxq 'apt-get install -y --no-remove libgl1 tesseract-ocr-nld' "$HOME/packages"
grep -Fxq 'toolchain install stable --profile minimal' "$HOME/toolchain"
grep -Fxq "Exec=\"$app/redactlocal\" %f" "$entry"
grep -Fxq "Icon=$app/redactlocal.png" "$entry"
cmp repo/assets/redactlocal.png "$app/redactlocal.png"
[[ -x $app/redactlocal && -x $app/uninstall.sh ]]

export RUSTUP_TOOLCHAIN=stable
for notice in LICENSE THIRD_PARTY_NOTICES.md THIRD_PARTY_LICENSES.txt PRIVACY.md SECURITY.md; do
    cmp "$root/$notice" "$app/$notice"
done
BUILD=second repo/install.sh --skip-deps
grep -Fxq second "$app/redactlocal"
grep -Fxq 'cleanup-v1' "$app/.managed"
cat > "$app/redactlocal" <<'EOF'
#!/bin/sh
echo "$*" >> "$HOME/prompts"
exit 1
EOF
# Simulate cancellation in a terminal. Silent removal must skip the prompt
# even when a terminal is attached.
if command -v script >/dev/null; then
    if script -qec '"$XDG_DATA_HOME/redactlocal/uninstall.sh"' /dev/null </dev/null; then exit 1; fi
    [[ -x $app/redactlocal && -e $entry ]]
    grep -Fxq -- '--uninstall-options' "$HOME/prompts"
    script -qec '"$XDG_DATA_HOME/redactlocal/uninstall.sh" --silent' /dev/null </dev/null
    [[ $(wc -l < "$HOME/prompts") == 1 ]]
else
    "$app/uninstall.sh" --silent
fi
[[ ! -e $app && ! -e $entry ]]
BUILD=third repo/install.sh --skip-deps
"$app/uninstall.sh" </dev/null
[[ ! -e $app && ! -e $entry ]]
repo/uninstall.sh
grep -Fxq nl "$HOME/.config/redactlocal/language"
grep -Fxq model "$HOME/.cache/redactlocal/model"

echo 'unrelated' > "$entry"
if repo/install.sh --skip-deps; then exit 1; fi
grep -Fxq unrelated "$entry"
mkdir "$app"
echo 'user file' > "$app/redactlocal"
if repo/uninstall.sh; then exit 1; fi
grep -Fxq 'user file' "$app/redactlocal"
echo 'Installer checks passed.'
