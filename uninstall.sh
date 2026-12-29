#!/usr/bin/env bash
# Remove only files owned by the per-user RedactLocal installer.
set -euo pipefail

die() { printf 'RedactLocal: %s\n' "$*" >&2; exit 1; }
silent=false
(( $# <= 1 )) || die "Run ./uninstall.sh --help for usage."
case ${1:-} in
    --silent) silent=true ;;
    '') ;;
    --help|-h)
        echo 'Usage: ./uninstall.sh [--silent]'
        echo 'Remove the installed app, icon and menu entry for this user.'
        echo 'In a terminal, optionally remove downloaded models and preferences.'
        echo 'With --silent or without a terminal, keep both.'
        exit 0 ;;
    *) die "Run ./uninstall.sh --help for usage." ;;
esac
(( EUID != 0 )) || die "Run as your desktop user, without sudo."

data=${XDG_DATA_HOME:-"$HOME/.local/share"}
[[ $data == /* ]] || die 'XDG_DATA_HOME must be absolute.'
app="$data/redactlocal"
menu="$data/applications"
entry="$menu/redactlocal.desktop"
[[ ! -L $app ]] || die "Refusing to follow a symbolic link: $app"
if [[ ! -e $app ]]; then
    echo 'RedactLocal is not installed for this user.'
    exit 0
fi
[[ -f $app/.managed && ! -L $app/.managed ]] &&
    grep -Fxq 'RedactLocal v1' "$app/.managed" || die "Unmanaged installation: $app"

# Older binaries would open the main window for an unknown argument.
if [[ $silent == false && -t 0 && -t 1 && -x $app/redactlocal && ! -L $app/redactlocal ]] &&
    grep -Fxq 'cleanup-v1' "$app/.managed"; then
    "$app/redactlocal" --uninstall-options ||
        die 'Uninstall cancelled or cleanup incomplete. The app is still installed.'
else
    echo 'Preferences and downloaded models were kept.'
fi

if [[ -f $entry && ! -L $entry ]] && grep -Fxq 'X-RedactLocal-Managed=true' "$entry"; then
    rm -- "$entry"
    if command -v update-desktop-database >/dev/null; then
        update-desktop-database "$menu" || echo 'Could not refresh the menu cache.' >&2
    fi
elif [[ -e $entry || -L $entry ]]; then
    echo "Keeping an unmanaged shortcut: $entry"
fi

# Never recursively delete an application directory or a user cache.
{
    rm -f -- "$app"/{LICENSE,THIRD_PARTY_NOTICES.md,THIRD_PARTY_LICENSES.txt,PRIVACY.md,SECURITY.md}
    rm -f -- "$app/redactlocal" "$app/redactlocal.png" "$app/uninstall.sh" "$app/.managed"
    rmdir -- "$app" 2>/dev/null || echo "Kept other files in $app."
    echo 'RedactLocal uninstalled. Shared dependencies were kept.'
}
