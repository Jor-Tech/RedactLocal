# Third-party notices

RedactLocal uses AGPL-3.0-only. See [LICENSE](LICENSE) and the [source repository](https://github.com/Jor-Tech/RedactLocal). For an official installer, download the source archive for the matching tag from [Releases](https://github.com/Jor-Tech/RedactLocal/releases).
Third-party material retains its own terms. This inventory includes dependencies from several platforms, even when a particular build omits them. Platform packages also include native notices in their licenses directory.

## Word and PDF processing and local inference

- [rdocx](https://github.com/tensorbee/rdocx) renders Word documents locally. We use its Apache-2.0 option. The bundled oxml-layout fonts retain their own licences. Caladea uses Apache-2.0. Carlito, Gelasio, Liberation, Noto and Selawik use the SIL Open Font License 1.1. See the individual entries below.
- The encoding_rs notices include the BSD-3-Clause terms for WHATWG data.
- [MuPDF](https://mupdf.com/) by Artifex Software and [mupdf-rs](https://github.com/messense/mupdf-rs) use AGPL v3. This product includes software developed by the FreeType Project (https://freetype.org/) and is based in part on the work of the Independent JPEG Group.
- [Tesseract](https://github.com/tesseract-ocr/tesseract) and its English and Dutch language data use Apache-2.0. Packages include the Debian notices for the OpenTaal Dutch and SCOWL British English word lists and the licences collected for the OCR libraries.
- [ONNX Runtime](https://github.com/microsoft/onnxruntime) and [llama.cpp](https://github.com/ggml-org/llama.cpp) use MIT. See the accompanying runtime and third-party notices. The optional Linux source-build runtimes come directly from their upstream releases.
- [egui](https://github.com/emilk/egui) includes Hack, Ubuntu Light, Noto Emoji and the emoji icon font. Their texts appear with `epaint_default_fonts`. RedactLocal also embeds Lato and Font Awesome.
- The [objc2 workspace](https://github.com/madsmtm/objc2) and dispatch use the upstream MIT notice for Steven Sheldon where applicable. See also the Apple SDK notes in the text bundle. Windows uses a separately installed Microsoft Visual C++ runtime under Microsoft's terms.

## Optional model downloads

Weights are downloaded directly from the selected repository. RedactLocal does not grant additional rights in them. A base model licence alone does not establish permission to redistribute a conversion. The last three converted repositories below did not declare separate licences at the pinned revisions. Verify your intended use with the rights holders if needed.

| Model | Terms | Download source |
| --- | --- | --- |
| PP-OCRv6 | Apache-2.0 | [Small reader](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx), [Medium reader](https://huggingface.co/PaddlePaddle/PP-OCRv6_medium_rec_onnx), [line detector](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_det_onnx) |
| Microsoft TrOCR | MIT on the ONNX model card | [Xenova](https://huggingface.co/Xenova/trocr-small-handwritten) |
| [GLM-OCR](https://huggingface.co/zai-org/GLM-OCR) | MIT for the base model | [ggml-org GGUF](https://huggingface.co/ggml-org/GLM-OCR-GGUF) |
| [Piiranha](https://huggingface.co/iiiorg/piiranha-v1-detect-personal-information) | [CC BY-NC-ND 4.0](https://creativecommons.org/licenses/by-nc-nd/4.0/) for the base model. Noncommercial use only. No sharing adapted material under these terms. | [onnx-community](https://huggingface.co/onnx-community/piiranha-v1-detect-personal-information-ONNX) |
| [Babelscape WikiNeural](https://huggingface.co/Babelscape/wikineural-multilingual-ner) | [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/) for the base model. Noncommercial use only. Share adaptations under the applicable ShareAlike terms. | [jdp8](https://huggingface.co/jdp8/wikineural-multilingual-ner) |
