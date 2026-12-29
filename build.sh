#!/bin/sh
set -eu
cd -- "$(dirname -- "$0")"
if ! command -v clang >/dev/null && command -v gcc >/dev/null; then
    export BINDGEN_EXTRA_CLANG_ARGS="${BINDGEN_EXTRA_CLANG_ARGS:--I$(gcc -print-file-name=include)}"
fi
exec cargo build --release --locked
