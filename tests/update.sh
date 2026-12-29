#!/usr/bin/env bash
# Real Git history and installer, isolated from GitHub and the user's installation.
set -euo pipefail

root=$(cd -- "$(dirname -- "$0")/.." && pwd -P)
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
cd "$tmp"
export HOME="$tmp/home" XDG_DATA_HOME="$tmp/user data" CARGO_HOME="$tmp/cargo"
export XDG_CONFIG_HOME="$tmp/config" GIT_CONFIG_NOSYSTEM=1 GIT_ALLOW_PROTOCOL=file
export GIT_CONFIG_GLOBAL="$tmp/gitconfig"
export PATH="$tmp/bin:$PATH"
mkdir -p "$HOME" bin upstream/assets
printf '#!/bin/sh\necho "rustc 1.93.1"\n' > bin/rustc
printf '#!/bin/sh\nexit 1\n' > bin/cargo
printf '#!/bin/sh\nexit 1\n' > bin/sudo
printf '#!/bin/sh\necho amd64 installed\n' > bin/dpkg-query
chmod +x bin/*
cp "$root"/{update.sh,install.sh,uninstall.sh,LICENSE,THIRD_PARTY_NOTICES.md,THIRD_PARTY_LICENSES.txt,PRIVACY.md,SECURITY.md} upstream/
cp "$root/assets/redactlocal.png" upstream/assets/
echo '/target/' > upstream/.gitignore
cat > upstream/build.sh <<'EOF'
#!/bin/sh
set -eu
[ -z "${FAIL_BUILD:-}" ] || exit 42
mkdir -p "$CARGO_TARGET_DIR/release"
cp version "$CARGO_TARGET_DIR/release/redactlocal"
EOF
chmod +x upstream/build.sh
git init -q -b main upstream
git config --global user.name 'Update test'
git config --global user.email 'update@example.org'
echo first > upstream/version
git -C upstream add .
git -C upstream commit -qm first
git clone -q upstream 'working copy'

repo="$tmp/working copy"
app="$XDG_DATA_HOME/redactlocal/redactlocal"
update() { "$repo/update.sh" "$@"; }
reject_update() {
    local before
    before=$(git -C "$repo" rev-parse HEAD)
    if update --skip-deps; then echo 'Unexpected update success' >&2; exit 1; fi
    [[ $(git -C "$repo" rev-parse HEAD) == "$before" ]]
    grep -Fxq second "$app"
}

# Update the running script too. The newly fetched installer must run.
echo second > upstream/version
echo '# New updater' >> upstream/update.sh
echo 'echo updated > "$HOME/installer-ran"' >> upstream/install.sh
git -C upstream commit -qam second
update
grep -Fxq updated "$HOME/installer-ran"
grep -Fxq second "$app"
[[ $(git -C "$repo" rev-parse HEAD) == "$(git -C upstream rev-parse HEAD)" ]]

echo third > upstream/version
git -C upstream commit -qam third
echo local > "$repo/version"
reject_update
grep -Fxq local "$repo/version"
echo second > "$repo/version"
git -C "$repo" switch -qc feature
reject_update
git -C "$repo" switch -q main
git -C "$repo" remote set-url origin "$tmp/unavailable"
reject_update
git -C "$repo" remote set-url origin "$tmp/upstream"

# A failed build leaves the old app installed. Retrying must build even
# though the checkout already matches the remote.
if FAIL_BUILD=1 update --skip-deps; then exit 1; else [[ $? == 42 ]]; fi
grep -Fxq third "$repo/version"
grep -Fxq second "$app"
update --skip-deps
grep -Fxq third "$app"
echo local > "$repo/version"
git -C "$repo" commit -qam local
if update --skip-deps; then exit 1; fi
grep -Fxq local "$repo/version"
grep -Fxq third "$app"
echo 'Updater checks passed.'
