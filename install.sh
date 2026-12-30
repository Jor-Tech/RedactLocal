#!/usr/bin/env bash
# Build and install RedactLocal for the current desktop user.
set -euo pipefail

die() { printf 'RedactLocal: %s\n' "$*" >&2; exit 1; }
usage() {
    echo 'Usage: ./install.sh [--skip-deps]'
    echo 'Install or update RedactLocal for this user. Run without sudo.'
    echo '  --skip-deps  Use existing tools and libraries. Skip APT and Rust setup.'
}

(( $# <= 1 )) || die "Run ./install.sh --help for usage."
case ${1:-} in
    --help|-h) usage; exit 0 ;;
    --skip-deps) setup=false ;;
    '') setup=true ;;
    *) die "Unknown option: $1" ;;
esac
(( EUID != 0 )) || die "Run as your desktop user, without sudo."
[[ $(uname -s) == Linux && $(uname -m) == x86_64 ]] || die "Requires x86-64 Linux."

root=$(cd -- "$(dirname -- "$0")" && pwd -P)
data=${XDG_DATA_HOME:-"$HOME/.local/share"}
app="$data/redactlocal"
menu="$data/applications"
entry="$menu/redactlocal.desktop"
# The desktop Exec field has its own quoting rules. Allow spaces, but
# refuse control characters and characters that require double escaping.
[[ $data == /* && $data != *[[:cntrl:]]* && $data != *'"'* &&
   $data != *'$'* && $data != *'\'* && $data != *$'\x60'* ]] ||
    die "Use an absolute XDG_DATA_HOME without control characters or shell escapes."

# Only upgrade our own installation or the old launcher for this checkout.
[[ ! -L $app && ! -L $entry ]] || die "Refusing to replace a symbolic link."
if [[ -e $app ]]; then
    [[ -f $app/.managed && ! -L $app/.managed ]] &&
        grep -Fxq 'RedactLocal v1' "$app/.managed" || die "Unmanaged installation: $app"
fi
if [[ -e $entry ]]; then
    [[ -f $entry ]] && {
        grep -Fxq 'X-RedactLocal-Managed=true' "$entry" ||
        grep -Fxq "Exec=$root/start.sh" "$entry" ||
        grep -Fxq "Exec=$root/target/release/redactlocal" "$entry"
    } || die "Unrelated desktop entry: $entry"
fi

install_packages() {
    command -v apt-get >/dev/null && command -v dpkg-query >/dev/null ||
        die "Automatic dependency setup requires Ubuntu or Debian. See --skip-deps."
    local packages=(
        build-essential pkg-config clang libclang-dev python3 libxkbcommon-dev libxkbcommon-x11-0
        libwayland-dev libgl-dev libgl1 libegl1 libx11-dev libxcursor-dev libxi-dev libxrandr-dev
        ca-certificates curl tar gzip xwayland xdg-utils desktop-file-utils
        xdg-desktop-portal xdg-desktop-portal-gtk
        tesseract-ocr tesseract-ocr-eng tesseract-ocr-nld wdutch wbritish
    )
    local missing=() pkg
    for pkg in "${packages[@]}"; do
        # Multiarch systems can report both i386 and amd64 for one package.
        # Only the native or architecture-independent installation counts.
        if ! dpkg-query -W -f='${Architecture} ${db:Status-Status}\n' "$pkg" 2>/dev/null |
            grep -Ex '(amd64|all) installed' >/dev/null; then
            missing+=("$pkg")
        fi
    done
    if (( ${#missing[@]} )); then
        command -v sudo >/dev/null || die "Install sudo or provision dependencies manually."
        printf 'Installing missing packages: %s\n' "${missing[*]}"
        sudo apt-get update
        sudo apt-get install -y --no-remove "${missing[@]}"
    fi
}

# Locked dependencies currently require at least Rust 1.93.
rust_ready() {
    local version
    command -v cargo >/dev/null && version=$(rustc --version 2>/dev/null) || return 1
    version=${version#rustc }
    [[ $(printf '%s\n' 1.93.0 "${version%% *}" | sort -V | head -n 1) == 1.93.0 ]]
}

cargo_bin=${CARGO_HOME:-"$HOME/.cargo"}/bin
if [[ -x $cargo_bin/cargo ]]; then export PATH="$cargo_bin:$PATH"; fi
if $setup; then
    install_packages
    if ! rust_ready; then
        echo 'Setting up a stable Rust toolchain for this user.'
        if command -v rustup >/dev/null; then
            rustup toolchain install stable --profile minimal
        else
            installer=$(mktemp)
            trap 'rm -f -- "$installer"' EXIT
            curl --proto '=https' --proto-redir '=https' --tlsv1.2 -fsSL https://sh.rustup.rs -o "$installer"
            sh "$installer" -y --profile minimal --default-toolchain stable --no-modify-path
            rm -f -- "$installer"
            trap - EXIT
            export PATH="$cargo_bin:$PATH"
        fi
        export RUSTUP_TOOLCHAIN=stable
    fi
fi
rust_ready || die "Rust 1.93 or newer and Cargo are required."

echo 'Building RedactLocal…'
export CARGO_TARGET_DIR="$root/target"
"$root/build.sh"

# Stage and validate everything before replacing any installed file.
mkdir -p -- "$menu"
stage=$(mktemp -d "$data/.redactlocal.XXXXXXXX")
trap 'rm -f -- "$stage"/{.managed,redactlocal,redactlocal.png,uninstall.sh,redactlocal.desktop,LICENSE,THIRD_PARTY_NOTICES.md,THIRD_PARTY_LICENSES.txt,PRIVACY.md,SECURITY.md}; rmdir -- "$stage"' EXIT
install -m 755 "$root/target/release/redactlocal" "$stage/redactlocal"
install -m 755 "$root/uninstall.sh" "$stage/uninstall.sh"
install -m 644 "$root/assets/redactlocal.png" "$stage/redactlocal.png"
for notice in LICENSE THIRD_PARTY_NOTICES.md THIRD_PARTY_LICENSES.txt PRIVACY.md SECURITY.md; do
    install -m 644 "$root/$notice" "$stage/$notice"
done
printf 'RedactLocal v1\ncleanup-v1\n' > "$stage/.managed"
cat > "$stage/redactlocal.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=RedactLocal
Comment=Review and redact personal information in PDFs and text locally
Comment[nl]=Controleer en lak persoonsgegevens in PDF's en tekst lokaal
Exec="${app//%/%%}/redactlocal" %f
Icon=$app/redactlocal.png
Terminal=false
Categories=Office;
Keywords=PDF;PII;Redaction;Privacy;OCR;
StartupWMClass=redactlocal
X-RedactLocal-Managed=true
EOF
if command -v desktop-file-validate >/dev/null; then
    desktop-file-validate "$stage/redactlocal.desktop"
fi
mkdir -p -- "$app"
for file in .managed LICENSE THIRD_PARTY_NOTICES.md THIRD_PARTY_LICENSES.txt PRIVACY.md SECURITY.md redactlocal.png uninstall.sh redactlocal; do
    mv -fT -- "$stage/$file" "$app/$file"
done
mv -fT -- "$stage/redactlocal.desktop" "$entry"
if command -v update-desktop-database >/dev/null; then
    update-desktop-database "$menu" || echo 'Could not refresh the menu cache.' >&2
fi
echo "Installed in $app. Open RedactLocal from the applications menu."
printf 'To uninstall, run %q\n' "$app/uninstall.sh"
