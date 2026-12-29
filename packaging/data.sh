#!/usr/bin/env bash
# Collect only architecture-independent data. Never copy a user's model cache.
set -euo pipefail
out=target/ocr-data
mkdir -p "$out"/{licenses,dict,tessdata/configs}
cp /usr/share/dict/{dutch,british-english} "$out/dict/"
cp /usr/share/tesseract-ocr/*/tessdata/{eng,nld}.traineddata "$out/tessdata/"
cp /usr/share/tesseract-ocr/*/tessdata/configs/tsv "$out/tessdata/configs/"
for package in wdutch wbritish tesseract-ocr tesseract-ocr-eng tesseract-ocr-nld; do
    cp "/usr/share/doc/$package/copyright" "$out/licenses/$package.txt"
done
cp /usr/share/common-licenses/{Apache-2.0,GPL-2,GPL-3,LGPL-2.1} "$out/licenses/"
cp assets/LICENSE-* "$out/licenses/"
