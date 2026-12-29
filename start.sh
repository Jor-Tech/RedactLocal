#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
local_runtime="$root/.runtime"
if [ -d "$local_runtime" ]; then
    export REDACTLOCAL_BUNDLED_CACHE="$local_runtime"
fi
if [ -x "$local_runtime/usr/bin/tesseract" ]; then
    export PATH="$local_runtime/usr/bin:$PATH"
    export TESSDATA_PREFIX="$local_runtime/usr/share/tesseract-ocr/5/tessdata"
    export LD_LIBRARY_PATH="$local_runtime/usr/lib/x86_64-linux-gnu${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
fi
if [ ! -x "$root/target/release/redactlocal" ]; then
    "$root/build.sh"
fi
exec "$root/target/release/redactlocal" "$@"
