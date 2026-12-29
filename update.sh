#!/usr/bin/env bash
# Update a RedactLocal checkout and rebuild the per-user installation.
set -euo pipefail

die() { printf 'RedactLocal: %s\n' "$*" >&2; exit 1; }

# Parse the whole function before Git potentially replaces this script.
main() {
    (( $# <= 1 )) || die "Run ./update.sh --help for usage."
    case ${1:-} in
        --help|-h)
            echo 'Usage: ./update.sh [--skip-deps]'
            echo 'Update main from origin, build the release and install it for this user.'
            echo '  --skip-deps  Skip APT and Rust setup, as in install.sh.'
            return ;;
        ''|--skip-deps) ;;
        *) die "Unknown option: $1" ;;
    esac
    (( EUID != 0 )) || die "Run as your desktop user, without sudo."
    command -v git >/dev/null || die "Install Git to update RedactLocal."

    cd -- "$(dirname -- "$0")"
    local root changes target
    root=$(git rev-parse --show-toplevel 2>/dev/null) ||
        die "Run update.sh from a Git clone of RedactLocal."
    [[ $root == "$(pwd -P)" ]] || die "The script must be in the repository root."
    [[ $(git symbolic-ref --quiet --short HEAD) == main ]] ||
        die "Switch to the main branch before updating."
    changes=$(git status --porcelain --untracked-files=normal)
    [[ -z $changes ]] ||
        die "Local changes found. Run git status and save your work on another branch or stash it before updating."

    echo 'Fetching RedactLocal from origin/main…'
    git fetch --no-tags origin refs/heads/main ||
        die "Could not fetch origin/main. Check your connection and repository access."
    target=$(git rev-parse --verify 'FETCH_HEAD^{commit}')
    git merge-base --is-ancestor HEAD "$target" ||
        die "Local main contains commits not on origin/main. Resolve the difference before updating."
    git merge --ff-only --no-overwrite-ignore "$target"

    # Even a current checkout can have an older installed build, e.g. after
    # a failed installation or a manual git pull. Always retry the installer.
    printf 'Installing RedactLocal at %s…\n' "$(git rev-parse --short HEAD)"
    exec ./install.sh "$@"
}

main "$@"
