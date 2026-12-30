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

## Additional notices

| Component | Text IDs |
| --- | --- |
| Font Awesome | b3be3b1d93bc |
| FreeType | e47346ea9025 |
| Lato | 774fa79d867f |
| MuPDF / brotli | 2a57418d6b10 |
| MuPDF / curl | 527bb5c0928f |
| MuPDF / extract | 5537d2d539c9 |
| MuPDF / freeglut | e3f60dc306b4 |
| MuPDF / freetype | 594cbe9628b6 |
| MuPDF / gumbo-parser | 283ea6cc2997 |
| MuPDF / han | 9f6ffa4d4ceb |
| MuPDF / harfbuzz | a1f6a3476be9 |
| MuPDF / jbig2dec | 07ede01aae3d, 5537d2d539c9 |
| MuPDF / lcms2 | af538ba334dc |
| MuPDF / mujs | 651fdbdc7205 |
| MuPDF / noto | 9f6ffa4d4ceb |
| MuPDF / openjpeg | 70cccf30560b |
| MuPDF / tesseract | 283ea6cc2997 |
| MuPDF / zint | 8ff549fb971d |
| MuPDF / zlib | cc9738e2c084 |
| MuPDF / zxing-cpp | 6dc0e068dcf3 |
| Word / Caladea | 283ea6cc2997 |
| Word / Carlito | ef122dba594c |
| Word / Gelasio | 3d8c6a1a8a40 |
| Word / Liberation | dc1f3e30afd2 |
| Word / Noto | 4ec79597bc83 |
| Word / Selawik | fd68c2920a3c |

## Rust dependency inventory

All 488 locked packages are listed, including build tools and platform alternatives.
Look up the IDs in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt).
Where a package offers a choice, its supplied alternatives may appear together.
Run `python3 packaging/notices.py --write` after reviewing dependency changes.

| Crate | Version | Declared licence | Text IDs |
| --- | --- | --- | --- |
| [ab_glyph](https://crates.io/crates/ab_glyph/0.2.33) | 0.2.33 | Apache-2.0 | 4bf96504d6e8 |
| [ab_glyph_rasterizer](https://crates.io/crates/ab_glyph_rasterizer/0.1.10) | 0.1.10 | Apache-2.0 | 4bf96504d6e8 |
| [adler2](https://crates.io/crates/adler2/2.0.1) | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | 1bc86297d032, 30fefc3a7d6a, a21c914647d3 |
| [ahash](https://crates.io/crates/ahash/0.8.17) | 0.8.17 | MIT OR Apache-2.0 | 954f335b8baf, d03325792f3d |
| [aho-corasick](https://crates.io/crates/aho-corasick/1.1.5) | 1.1.5 | Unlicense OR MIT | 154c1af2b38e, 65314a6c9668, ca2abdf69588 |
| [android-activity](https://crates.io/crates/android-activity/0.6.1) | 0.6.1 | MIT OR Apache-2.0 | 1847e0e06981, 4bf96504d6e8, faca03d76db6 |
| [android-properties](https://crates.io/crates/android-properties/0.2.2) | 0.2.2 | MIT | 2493da6dbf29 |
| [android_system_properties](https://crates.io/crates/android_system_properties/0.1.7) | 0.1.7 | MIT OR Apache-2.0 | af6e2a74133b, dd0815108f8e |
| [anyhow](https://crates.io/crates/anyhow/1.0.105) | 1.0.105 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [arboard](https://crates.io/crates/arboard/3.7.0) | 3.7.0 | MIT OR Apache-2.0 | 4bf96504d6e8, b98db07f2ff2 |
| [arrayref](https://crates.io/crates/arrayref/0.3.9) | 0.3.9 | BSD-2-Clause | 112d1beb5fcb |
| [arrayvec](https://crates.io/crates/arrayvec/0.7.9) | 0.7.9 | MIT OR Apache-2.0 | 92c666480f81, 954f335b8baf |
| [as-raw-xcb-connection](https://crates.io/crates/as-raw-xcb-connection/1.0.1) | 1.0.1 | MIT OR Apache-2.0 | 283ea6cc2997, 5de94d6e6075 |
| [ashpd](https://crates.io/crates/ashpd/0.11.1) | 0.11.1 | MIT | 28f22dc50ebc |
| [async-broadcast](https://crates.io/crates/async-broadcast/0.7.2) | 0.7.2 | MIT OR Apache-2.0 | 48d36a6709db, a7c537a25fc8 |
| [async-channel](https://crates.io/crates/async-channel/2.5.0) | 2.5.0 | Apache-2.0 OR MIT | 30fefc3a7d6a, 954f335b8baf |
| [async-executor](https://crates.io/crates/async-executor/1.14.1) | 1.14.1 | Apache-2.0 OR MIT | 30fefc3a7d6a, 954f335b8baf |
| [async-fs](https://crates.io/crates/async-fs/2.3.0) | 2.3.0 | Apache-2.0 OR MIT | 30fefc3a7d6a, 954f335b8baf |
| [async-io](https://crates.io/crates/async-io/2.6.0) | 2.6.0 | Apache-2.0 OR MIT | 30fefc3a7d6a, 954f335b8baf |
| [async-lock](https://crates.io/crates/async-lock/3.5.0) | 3.5.0 | Apache-2.0 OR MIT | 30fefc3a7d6a, 954f335b8baf |
| [async-net](https://crates.io/crates/async-net/2.0.0) | 2.0.0 | Apache-2.0 OR MIT | 30fefc3a7d6a, 954f335b8baf |
| [async-process](https://crates.io/crates/async-process/2.6.0) | 2.6.0 | Apache-2.0 OR MIT | 30fefc3a7d6a, 954f335b8baf |
| [async-recursion](https://crates.io/crates/async-recursion/1.2.0) | 1.2.0 | MIT OR Apache-2.0 | 30fefc3a7d6a, 954f335b8baf |
| [async-signal](https://crates.io/crates/async-signal/0.2.15) | 0.2.15 | Apache-2.0 OR MIT | 30fefc3a7d6a, 954f335b8baf |
| [async-task](https://crates.io/crates/async-task/4.8.0) | 4.8.0 | Apache-2.0 OR MIT | 30fefc3a7d6a, 954f335b8baf |
| [async-trait](https://crates.io/crates/async-trait/0.1.92) | 0.1.92 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [atomic-waker](https://crates.io/crates/atomic-waker/1.1.2) | 1.1.2 | Apache-2.0 OR MIT | 20746cc8a2fd, 30fefc3a7d6a, 954f335b8baf |
| [autocfg](https://crates.io/crates/autocfg/1.5.2) | 1.5.2 | Apache-2.0 OR MIT | 954f335b8baf, 99afaa30c178 |
| [base64](https://crates.io/crates/base64/0.13.1) | 0.13.1 | MIT/Apache-2.0 | 6a8da4c78c72, 954f335b8baf |
| [base64](https://crates.io/crates/base64/0.23.1) | 0.23.1 | MIT OR Apache-2.0 | 2ff8d9734312, 954f335b8baf |
| [bindgen](https://crates.io/crates/bindgen/0.72.1) | 0.72.1 | BSD-3-Clause | 0f3a69e2be47 |
| [bit-set](https://crates.io/crates/bit-set/0.8.0) | 0.8.0 | Apache-2.0 OR MIT | 4c4e6eed8b86, 7e1b38c60796 |
| [bit-vec](https://crates.io/crates/bit-vec/0.8.0) | 0.8.0 | Apache-2.0 OR MIT | 4c4e6eed8b86, 7e1b38c60796 |
| [bitflags](https://crates.io/crates/bitflags/1.3.2) | 1.3.2 | MIT/Apache-2.0 | 14435fbcd271, 954f335b8baf |
| [bitflags](https://crates.io/crates/bitflags/2.13.2) | 2.13.2 | MIT OR Apache-2.0 | 14435fbcd271, 954f335b8baf |
| [block-buffer](https://crates.io/crates/block-buffer/0.10.4) | 0.10.4 | MIT OR Apache-2.0 | 5ff5253f2cb9, e8541ea93f02 |
| [block-buffer](https://crates.io/crates/block-buffer/0.12.3) | 0.12.3 | MIT OR Apache-2.0 | 775a3e20a9af, e8541ea93f02 |
| [block2](https://crates.io/crates/block2/0.5.1) | 0.5.1 | MIT | 1aa0a3422448, 20712cc56fa0 |
| [block2](https://crates.io/crates/block2/0.6.2) | 0.6.2 | MIT | 1aa0a3422448, 20712cc56fa0 |
| [blocking](https://crates.io/crates/blocking/1.7.0) | 1.7.0 | Apache-2.0 OR MIT | 30fefc3a7d6a, 954f335b8baf |
| [bumpalo](https://crates.io/crates/bumpalo/3.20.4) | 3.20.4 | MIT OR Apache-2.0 | 5662394bebb1, 954f335b8baf |
| [bytemuck](https://crates.io/crates/bytemuck/1.25.2) | 1.25.2 | Zlib OR Apache-2.0 OR MIT | 0e3cbff251c1, 943f36fd309f, dfbd1c2a36dc |
| [bytemuck_derive](https://crates.io/crates/bytemuck_derive/1.12.1) | 1.12.1 | Zlib OR Apache-2.0 OR MIT | 0e3cbff251c1, 943f36fd309f, dfbd1c2a36dc |
| [byteorder-lite](https://crates.io/crates/byteorder-lite/0.1.0) | 0.1.0 | Unlicense OR MIT | 154c1af2b38e, ca2abdf69588 |
| [calloop](https://crates.io/crates/calloop/0.13.0) | 0.13.0 | MIT | 13c0147abe1c |
| [calloop](https://crates.io/crates/calloop/0.14.5) | 0.14.5 | MIT | 13c0147abe1c |
| [calloop-wayland-source](https://crates.io/crates/calloop-wayland-source/0.3.0) | 0.3.0 | MIT | e7ed841a425b |
| [calloop-wayland-source](https://crates.io/crates/calloop-wayland-source/0.4.2) | 0.4.2 | MIT | e7ed841a425b |
| [castaway](https://crates.io/crates/castaway/0.2.4) | 0.2.4 | MIT | 936b4d7e9de4 |
| [cc](https://crates.io/crates/cc/1.14.0) | 1.14.0 | MIT OR Apache-2.0 | 84e1bbfebd74, 954f335b8baf |
| [cexpr](https://crates.io/crates/cexpr/0.6.0) | 0.6.0 | Apache-2.0/MIT | 954f335b8baf, bd06f57a824a |
| [cfg-if](https://crates.io/crates/cfg-if/1.0.5) | 1.0.5 | MIT OR Apache-2.0 | 84e1bbfebd74, 954f335b8baf |
| [cfg_aliases](https://crates.io/crates/cfg_aliases/0.2.2) | 0.2.2 | MIT | 48513346d335, bc56efd19e4d |
| [cgl](https://crates.io/crates/cgl/0.3.2) | 0.3.2 | MIT / Apache-2.0 | 3bfacc197ff2, 537db9073524, 954f335b8baf |
| [chrono](https://crates.io/crates/chrono/0.4.46) | 0.4.46 | MIT OR Apache-2.0 | ce4a94c006fa |
| [clang-sys](https://crates.io/crates/clang-sys/1.9.1) | 1.9.1 | Apache-2.0 | 283ea6cc2997 |
| [clipboard-win](https://crates.io/crates/clipboard-win/5.5.0) | 5.5.0 | BSL-1.0 | 8d8291caf1ce |
| [codespan-reporting](https://crates.io/crates/codespan-reporting/0.12.0) | 0.12.0 | Apache-2.0 | 283ea6cc2997 |
| [color_quant](https://crates.io/crates/color_quant/1.1.0) | 1.1.0 | MIT | a24abca538cd |
| [compact_str](https://crates.io/crates/compact_str/0.9.1) | 0.9.1 | MIT | 66316831909c |
| [concurrent-queue](https://crates.io/crates/concurrent-queue/2.5.0) | 2.5.0 | Apache-2.0 OR MIT | 30fefc3a7d6a, 954f335b8baf |
| [const-oid](https://crates.io/crates/const-oid/0.10.3) | 0.10.3 | Apache-2.0 OR MIT | e8541ea93f02, ea753cf1e3ec |
| [constant_time_eq](https://crates.io/crates/constant_time_eq/0.6.2) | 0.6.2 | CC0-1.0 OR MIT-0 OR Apache-2.0 | 6d489af62926, 85ad950cce87, ee3c852dd133 |
| [core-foundation](https://crates.io/crates/core-foundation/0.9.4) | 0.9.4 | MIT OR Apache-2.0 | 3bfacc197ff2, 954f335b8baf |
| [core-foundation-sys](https://crates.io/crates/core-foundation-sys/0.8.7) | 0.8.7 | MIT OR Apache-2.0 | 3bfacc197ff2, 954f335b8baf |
| [core-graphics](https://crates.io/crates/core-graphics/0.23.2) | 0.23.2 | MIT OR Apache-2.0 | 3bfacc197ff2, 954f335b8baf |
| [core-graphics-types](https://crates.io/crates/core-graphics-types/0.1.3) | 0.1.3 | MIT OR Apache-2.0 | 3bfacc197ff2, 954f335b8baf |
| [core_detect](https://crates.io/crates/core_detect/1.0.0) | 1.0.0 | MIT/Apache-2.0 | 57895cdbc8fe, 954f335b8baf |
| [core_maths](https://crates.io/crates/core_maths/0.1.1) | 0.1.1 | MIT | 9ebf8c4cc0b7 |
| [cpufeatures](https://crates.io/crates/cpufeatures/0.2.17) | 0.2.17 | MIT OR Apache-2.0 | 6334e52844d6, e8541ea93f02 |
| [cpufeatures](https://crates.io/crates/cpufeatures/0.3.2) | 0.3.2 | MIT OR Apache-2.0 | e8541ea93f02, ea753cf1e3ec |
| [crc32fast](https://crates.io/crates/crc32fast/1.5.6) | 1.5.6 | MIT OR Apache-2.0 | 6dc0e068dcf3, 9599127e421e |
| [crossbeam-deque](https://crates.io/crates/crossbeam-deque/0.8.8) | 0.8.8 | MIT OR Apache-2.0 | 5a7d13c6710c, 954f335b8baf |
| [crossbeam-epoch](https://crates.io/crates/crossbeam-epoch/0.9.21) | 0.9.21 | MIT OR Apache-2.0 | 5a7d13c6710c, 954f335b8baf |
| [crossbeam-utils](https://crates.io/crates/crossbeam-utils/0.8.23) | 0.8.23 | MIT OR Apache-2.0 | 5a7d13c6710c, 954f335b8baf |
| [crunchy](https://crates.io/crates/crunchy/0.2.4) | 0.2.4 | MIT | e35e8f8a37b5 |
| [crypto-common](https://crates.io/crates/crypto-common/0.1.7) | 0.1.7 | MIT OR Apache-2.0 | 692b1604961d, e8541ea93f02 |
| [crypto-common](https://crates.io/crates/crypto-common/0.2.2) | 0.2.2 | MIT OR Apache-2.0 | dec912e37f88, e8541ea93f02 |
| [cursor-icon](https://crates.io/crates/cursor-icon/1.2.0) | 1.2.0 | MIT OR Apache-2.0 OR Zlib | 0e4063eaaed0, 3d51f0acff0e, 756c9f923fd9 |
| [darling](https://crates.io/crates/darling/0.20.11) | 0.20.11 | MIT | cc8f3c8ab396 |
| [darling_core](https://crates.io/crates/darling_core/0.20.11) | 0.20.11 | MIT | cc8f3c8ab396 |
| [darling_macro](https://crates.io/crates/darling_macro/0.20.11) | 0.20.11 | MIT | cc8f3c8ab396 |
| [dary_heap](https://crates.io/crates/dary_heap/0.3.9) | 0.3.9 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [derive_builder](https://crates.io/crates/derive_builder/0.20.2) | 0.20.2 | MIT OR Apache-2.0 | 2d149f984363, 6dc0e068dcf3 |
| [derive_builder_core](https://crates.io/crates/derive_builder_core/0.20.2) | 0.20.2 | MIT OR Apache-2.0 | 2d149f984363, 6dc0e068dcf3 |
| [derive_builder_macro](https://crates.io/crates/derive_builder_macro/0.20.2) | 0.20.2 | MIT OR Apache-2.0 | 2d149f984363, 6dc0e068dcf3 |
| [digest](https://crates.io/crates/digest/0.10.7) | 0.10.7 | MIT OR Apache-2.0 | 9c5127ab88e8, e8541ea93f02 |
| [digest](https://crates.io/crates/digest/0.11.3) | 0.11.3 | MIT OR Apache-2.0 | c8d7f4fd612a, e8541ea93f02 |
| [dispatch](https://crates.io/crates/dispatch/0.2.0) | 0.2.0 | MIT | 20712cc56fa0 |
| [dispatch2](https://crates.io/crates/dispatch2/0.3.1) | 0.3.1 | Zlib OR Apache-2.0 OR MIT | 1aa0a3422448, 20712cc56fa0 |
| [displaydoc](https://crates.io/crates/displaydoc/0.2.7) | 0.2.7 | MIT OR Apache-2.0 | 30fefc3a7d6a, 954f335b8baf |
| [dlib](https://crates.io/crates/dlib/0.5.3) | 0.5.3 | MIT | 10e5daea68c3 |
| [document-features](https://crates.io/crates/document-features/0.2.12) | 0.2.12 | MIT OR Apache-2.0 | 431b0387e5da, c274f80372d9 |
| [downcast-rs](https://crates.io/crates/downcast-rs/1.2.1) | 1.2.1 | MIT/Apache-2.0 | 32979a7dea17, 7e1b38c60796 |
| [dpi](https://crates.io/crates/dpi/0.1.2) | 0.1.2 | Apache-2.0 AND MIT | 6dc0e068dcf3, e07664cb9e31 |
| [ecolor](https://crates.io/crates/ecolor/0.32.3) | 0.32.3 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [eframe](https://crates.io/crates/eframe/0.32.3) | 0.32.3 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [egui](https://crates.io/crates/egui/0.32.3) | 0.32.3 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [egui-wgpu](https://crates.io/crates/egui-wgpu/0.32.3) | 0.32.3 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [egui-winit](https://crates.io/crates/egui-winit/0.32.3) | 0.32.3 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [egui_glow](https://crates.io/crates/egui_glow/0.32.3) | 0.32.3 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [either](https://crates.io/crates/either/1.19.0) | 1.19.0 | MIT OR Apache-2.0 | 954f335b8baf, fdd1c2117bcf |
| [emath](https://crates.io/crates/emath/0.32.3) | 0.32.3 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [encoding_rs](https://crates.io/crates/encoding_rs/0.8.44) | 0.8.44 | (Apache-2.0 OR MIT) AND BSD-3-Clause | 283ea6cc2997, 7dc2f6402447, b1d6d97b0476 |
| [endi](https://crates.io/crates/endi/1.1.1) | 1.1.1 | MIT | 30fefc3a7d6a |
| [enumflags2](https://crates.io/crates/enumflags2/0.7.12) | 0.7.12 | MIT OR Apache-2.0 | 632c2870a923, de561d2b653a |
| [enumflags2_derive](https://crates.io/crates/enumflags2_derive/0.7.12) | 0.7.12 | MIT OR Apache-2.0 | 12a9724e2927, e3efb29e4942 |
| [epaint](https://crates.io/crates/epaint/0.32.3) | 0.32.3 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [epaint_default_fonts](https://crates.io/crates/epaint_default_fonts/0.32.3) | 0.32.3 | (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0 | 1b7cf37d5c48, 283ea6cc2997, 52fdffecb23a, 9f6ffa4d4ceb, c655c7118399 |
| [equivalent](https://crates.io/crates/equivalent/1.0.3) | 1.0.3 | Apache-2.0 OR MIT | 4428cd87371a, 954f335b8baf |
| [errno](https://crates.io/crates/errno/0.3.15) | 0.3.15 | MIT OR Apache-2.0 | 7f91c2a4eddb, 954f335b8baf |
| [error-code](https://crates.io/crates/error-code/3.4.0) | 3.4.0 | BSL-1.0 | 8d8291caf1ce |
| [esaxx-rs](https://crates.io/crates/esaxx-rs/0.1.10) | 0.1.10 | Apache-2.0 | 283ea6cc2997 |
| [euclid](https://crates.io/crates/euclid/0.22.14) | 0.22.14 | MIT OR Apache-2.0 | 3bfacc197ff2, 954f335b8baf |
| [event-listener](https://crates.io/crates/event-listener/5.4.2) | 5.4.2 | Apache-2.0 OR MIT | 30fefc3a7d6a, 954f335b8baf |
| [event-listener-strategy](https://crates.io/crates/event-listener-strategy/0.5.4) | 0.5.4 | Apache-2.0 OR MIT | 30fefc3a7d6a, 954f335b8baf |
| [fancy-regex](https://crates.io/crates/fancy-regex/0.14.0) | 0.14.0 | MIT | ffaf97e3da9e |
| [fancy-regex](https://crates.io/crates/fancy-regex/0.16.2) | 0.16.2 | MIT | ffaf97e3da9e |
| [fastrand](https://crates.io/crates/fastrand/2.5.0) | 2.5.0 | Apache-2.0 OR MIT | 30fefc3a7d6a, 954f335b8baf |
| [fax](https://crates.io/crates/fax/0.2.7) | 0.2.7 | MIT | 153e780a0397 |
| [fdeflate](https://crates.io/crates/fdeflate/0.3.7) | 0.3.7 | MIT OR Apache-2.0 | 4bf96504d6e8, 77949ead506e |
| [find-msvc-tools](https://crates.io/crates/find-msvc-tools/0.1.18) | 0.1.18 | MIT OR Apache-2.0 | 84e1bbfebd74, 954f335b8baf |
| [flate2](https://crates.io/crates/flate2/1.1.11) | 1.1.11 | MIT OR Apache-2.0 | 1b7402ea003f, 954f335b8baf |
| [fnv](https://crates.io/crates/fnv/1.0.7) | 1.0.7 | Apache-2.0 / MIT | 954f335b8baf, c48b7333c00b |
| [foldhash](https://crates.io/crates/foldhash/0.1.5) | 0.1.5 | Zlib | b1181a40b2a7 |
| [font-types](https://crates.io/crates/font-types/0.11.3) | 0.11.3 | MIT OR Apache-2.0 | 140a47d703c2, 163aebd02543 |
| [font-types](https://crates.io/crates/font-types/0.12.7) | 0.12.7 | MIT OR Apache-2.0 | af2a770a058a, f03893164caa |
| [fontdb](https://crates.io/crates/fontdb/0.23.0) | 0.23.0 | MIT | c80c671db143 |
| [foreign-types](https://crates.io/crates/foreign-types/0.5.0) | 0.5.0 | MIT/Apache-2.0 | 6dc0e068dcf3, c9067b1cc20b |
| [foreign-types-macros](https://crates.io/crates/foreign-types-macros/0.2.4) | 0.2.4 | MIT/Apache-2.0 | 6dc0e068dcf3, c9067b1cc20b |
| [foreign-types-shared](https://crates.io/crates/foreign-types-shared/0.3.1) | 0.3.1 | MIT/Apache-2.0 | 6dc0e068dcf3, c9067b1cc20b |
| [form_urlencoded](https://crates.io/crates/form_urlencoded/1.2.3) | 1.2.3 | MIT OR Apache-2.0 | 33ed9a8ecf55, 954f335b8baf |
| [futures-channel](https://crates.io/crates/futures-channel/0.3.34) | 0.3.34 | MIT OR Apache-2.0 | 27480f391bd9, b420d8add23b |
| [futures-core](https://crates.io/crates/futures-core/0.3.34) | 0.3.34 | MIT OR Apache-2.0 | 27480f391bd9, b420d8add23b |
| [futures-io](https://crates.io/crates/futures-io/0.3.34) | 0.3.34 | MIT OR Apache-2.0 | 27480f391bd9, b420d8add23b |
| [futures-lite](https://crates.io/crates/futures-lite/2.7.0) | 2.7.0 | Apache-2.0 OR MIT | 20746cc8a2fd, 30fefc3a7d6a, 954f335b8baf |
| [futures-macro](https://crates.io/crates/futures-macro/0.3.34) | 0.3.34 | MIT OR Apache-2.0 | 27480f391bd9, b420d8add23b |
| [futures-task](https://crates.io/crates/futures-task/0.3.34) | 0.3.34 | MIT OR Apache-2.0 | 27480f391bd9, b420d8add23b |
| [futures-util](https://crates.io/crates/futures-util/0.3.34) | 0.3.34 | MIT OR Apache-2.0 | 27480f391bd9, b420d8add23b |
| [generic-array](https://crates.io/crates/generic-array/0.14.7) | 0.14.7 | MIT | ad4fcfaf8d5b |
| [gethostname](https://crates.io/crates/gethostname/1.1.0) | 1.1.0 | Apache-2.0 | 954f335b8baf |
| [getrandom](https://crates.io/crates/getrandom/0.3.4) | 0.3.4 | MIT OR Apache-2.0 | 73af2019a565, e7330bf53074 |
| [getrandom](https://crates.io/crates/getrandom/0.4.4) | 0.4.4 | MIT OR Apache-2.0 | 94b1870d380c, e7330bf53074 |
| [gif](https://crates.io/crates/gif/0.14.2) | 0.14.2 | MIT OR Apache-2.0 | 1b6f7ab81ae2, 954f335b8baf |
| [gl_generator](https://crates.io/crates/gl_generator/0.14.0) | 0.14.0 | Apache-2.0 | 283ea6cc2997 |
| [glob](https://crates.io/crates/glob/0.3.4) | 0.3.4 | MIT OR Apache-2.0 | 14435fbcd271, 954f335b8baf |
| [glow](https://crates.io/crates/glow/0.16.0) | 0.16.0 | MIT OR Apache-2.0 OR Zlib | 30fefc3a7d6a, 5ae1feeaf0ff, 954f335b8baf |
| [glutin](https://crates.io/crates/glutin/0.32.3) | 0.32.3 | Apache-2.0 | 1fc3bc7f4a1b |
| [glutin-winit](https://crates.io/crates/glutin-winit/0.5.0) | 0.5.0 | MIT | 77ef4dd0b88b |
| [glutin_egl_sys](https://crates.io/crates/glutin_egl_sys/0.7.1) | 0.7.1 | Apache-2.0 | 1fc3bc7f4a1b |
| [glutin_glx_sys](https://crates.io/crates/glutin_glx_sys/0.6.1) | 0.6.1 | Apache-2.0 | 1fc3bc7f4a1b |
| [glutin_wgl_sys](https://crates.io/crates/glutin_wgl_sys/0.6.1) | 0.6.1 | Apache-2.0 | 1fc3bc7f4a1b |
| [half](https://crates.io/crates/half/2.7.1) | 2.7.1 | MIT OR Apache-2.0 | 1847e0e06981, 4bf96504d6e8 |
| [harfrust](https://crates.io/crates/harfrust/0.12.0) | 0.12.0 | MIT | 31b628c2f6d7 |
| [hashbrown](https://crates.io/crates/hashbrown/0.15.5) | 0.15.5 | MIT OR Apache-2.0 | 954f335b8baf, ae9791f02f2b |
| [hashbrown](https://crates.io/crates/hashbrown/0.17.2) | 0.17.2 | MIT OR Apache-2.0 | 954f335b8baf, ae9791f02f2b |
| [heck](https://crates.io/crates/heck/0.5.0) | 0.5.0 | MIT OR Apache-2.0 | 033a9383ff21, 954f335b8baf |
| [hermit-abi](https://crates.io/crates/hermit-abi/0.5.3) | 0.5.3 | MIT OR Apache-2.0 | 30fefc3a7d6a, 954f335b8baf |
| [hex](https://crates.io/crates/hex/0.4.3) | 0.4.3 | MIT OR Apache-2.0 | 6dc0e068dcf3, 9dde4a6ad496 |
| [hexf-parse](https://crates.io/crates/hexf-parse/0.2.1) | 0.2.1 | CC0-1.0 | 6d489af62926 |
| [hybrid-array](https://crates.io/crates/hybrid-array/0.4.16) | 0.4.16 | MIT OR Apache-2.0 | a1aa15c3898d, e8541ea93f02 |
| [hypher](https://crates.io/crates/hypher/0.1.7) | 0.1.7 | MIT OR Apache-2.0 | 1847e0e06981, 85ad950cce87 |
| [iana-time-zone](https://crates.io/crates/iana-time-zone/0.1.65) | 0.1.65 | MIT OR Apache-2.0 | 3444712f3370, 793420c92f3c |
| [iana-time-zone-haiku](https://crates.io/crates/iana-time-zone-haiku/0.1.2) | 0.1.2 | MIT OR Apache-2.0 | 3444712f3370, 793420c92f3c |
| [icu_collections](https://crates.io/crates/icu_collections/2.3.0) | 2.3.0 | Unicode-3.0 | cde87abe221f |
| [icu_locale_core](https://crates.io/crates/icu_locale_core/2.4.0) | 2.4.0 | Unicode-3.0 | cde87abe221f |
| [icu_locale_fallback](https://crates.io/crates/icu_locale_fallback/2.3.0) | 2.3.0 | Unicode-3.0 | cde87abe221f |
| [icu_locale_fallback_data](https://crates.io/crates/icu_locale_fallback_data/2.3.0) | 2.3.0 | Unicode-3.0 | cde87abe221f |
| [icu_normalizer](https://crates.io/crates/icu_normalizer/2.3.0) | 2.3.0 | Unicode-3.0 | cde87abe221f |
| [icu_normalizer_data](https://crates.io/crates/icu_normalizer_data/2.3.0) | 2.3.0 | Unicode-3.0 | cde87abe221f |
| [icu_properties](https://crates.io/crates/icu_properties/2.3.0) | 2.3.0 | Unicode-3.0 | cde87abe221f |
| [icu_properties_data](https://crates.io/crates/icu_properties_data/2.3.0) | 2.3.0 | Unicode-3.0 | cde87abe221f |
| [icu_provider](https://crates.io/crates/icu_provider/2.4.0) | 2.4.0 | Unicode-3.0 | cde87abe221f |
| [icu_segmenter](https://crates.io/crates/icu_segmenter/2.3.0) | 2.3.0 | Unicode-3.0 | cde87abe221f |
| [icu_segmenter_data](https://crates.io/crates/icu_segmenter_data/2.3.0) | 2.3.0 | Unicode-3.0 | cde87abe221f |
| [ident_case](https://crates.io/crates/ident_case/1.0.1) | 1.0.1 | MIT/Apache-2.0 | 1847e0e06981 |
| [idna](https://crates.io/crates/idna/1.1.0) | 1.1.0 | MIT OR Apache-2.0 | 7a8093fb4a93, 954f335b8baf |
| [idna_adapter](https://crates.io/crates/idna_adapter/1.2.2) | 1.2.2 | Apache-2.0 OR MIT | 0d8a0aecbcba, 954f335b8baf |
| [image](https://crates.io/crates/image/0.25.10) | 0.25.10 | MIT OR Apache-2.0 | 4bf96504d6e8, 77949ead506e |
| [indexmap](https://crates.io/crates/indexmap/2.15.0) | 2.15.0 | Apache-2.0 OR MIT | 4f2ac128e429, 954f335b8baf |
| [itertools](https://crates.io/crates/itertools/0.13.0) | 0.13.0 | MIT OR Apache-2.0 | 954f335b8baf, fdd1c2117bcf |
| [itertools](https://crates.io/crates/itertools/0.14.0) | 0.14.0 | MIT OR Apache-2.0 | 954f335b8baf, fdd1c2117bcf |
| [itoa](https://crates.io/crates/itoa/1.0.19) | 1.0.19 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [jni](https://crates.io/crates/jni/0.22.5) | 0.22.5 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [jni-macros](https://crates.io/crates/jni-macros/0.22.5) | 0.22.5 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [jni-sys](https://crates.io/crates/jni-sys/0.3.1) | 0.3.1 | MIT OR Apache-2.0 | 3a771adcf280, 6dc0e068dcf3 |
| [jni-sys](https://crates.io/crates/jni-sys/0.4.1) | 0.4.1 | MIT OR Apache-2.0 | 3a771adcf280, 6dc0e068dcf3 |
| [jni-sys-macros](https://crates.io/crates/jni-sys-macros/0.4.1) | 0.4.1 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [jobserver](https://crates.io/crates/jobserver/0.1.36) | 0.1.36 | MIT OR Apache-2.0 | 84e1bbfebd74, 954f335b8baf |
| [jpeg-encoder](https://crates.io/crates/jpeg-encoder/0.6.0) | 0.6.0 | MIT OR Apache-2.0 | 041f184d92c8, 4d022727ea39 |
| [js-sys](https://crates.io/crates/js-sys/0.3.107) | 0.3.107 | MIT OR Apache-2.0 | 84e1bbfebd74, 954f335b8baf |
| [khronos_api](https://crates.io/crates/khronos_api/3.1.0) | 3.1.0 | Apache-2.0 | 283ea6cc2997 |
| [kurbo](https://crates.io/crates/kurbo/0.13.2) | 0.13.2 | Apache-2.0 OR MIT | 0e297345cbd9, 283ea6cc2997 |
| [libc](https://crates.io/crates/libc/0.2.191) | 0.2.191 | MIT OR Apache-2.0 | 85ad950cce87, c96302294382 |
| [libloading](https://crates.io/crates/libloading/0.8.9) | 0.8.9 | ISC | bbf1ea3140c4 |
| [libloading](https://crates.io/crates/libloading/0.9.1) | 0.9.1 | ISC | bbf1ea3140c4 |
| [libm](https://crates.io/crates/libm/0.2.16) | 0.2.16 | MIT | 5f5535fee8ec |
| [libredox](https://crates.io/crates/libredox/0.1.25) | 0.1.25 | MIT | 7dbbefcddfaa |
| [linux-raw-sys](https://crates.io/crates/linux-raw-sys/0.12.1) | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 2f213ec6b135, 30fefc3a7d6a, 954f335b8baf |
| [linux-raw-sys](https://crates.io/crates/linux-raw-sys/0.4.15) | 0.4.15 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 2f213ec6b135, 30fefc3a7d6a, 954f335b8baf |
| [litemap](https://crates.io/crates/litemap/0.8.3) | 0.8.3 | Unicode-3.0 | cde87abe221f |
| [litrs](https://crates.io/crates/litrs/1.1.0) | 1.1.0 | MIT OR Apache-2.0 | 85ad950cce87, da6604db16c0 |
| [lock_api](https://crates.io/crates/lock_api/0.4.14) | 0.4.14 | MIT OR Apache-2.0 | 8d1f81ea4e87, 954f335b8baf |
| [log](https://crates.io/crates/log/0.4.35) | 0.4.35 | MIT OR Apache-2.0 | 14435fbcd271, 954f335b8baf |
| [macro_rules_attribute](https://crates.io/crates/macro_rules_attribute/0.2.3) | 0.2.3 | Apache-2.0 OR MIT OR Zlib | 5ebb9a84cad5, 7e8d5ce7222b, 87bdea8dbd05 |
| [macro_rules_attribute-proc_macro](https://crates.io/crates/macro_rules_attribute-proc_macro/0.2.3) | 0.2.3 | Apache-2.0 OR MIT OR Zlib | 5ebb9a84cad5, 7e8d5ce7222b, 87bdea8dbd05 |
| [matrixmultiply](https://crates.io/crates/matrixmultiply/0.3.11) | 0.3.11 | MIT/Apache-2.0 | 954f335b8baf, ba688422eec3 |
| [memchr](https://crates.io/crates/memchr/2.8.4) | 2.8.4 | Unlicense OR MIT | 154c1af2b38e, 65314a6c9668, ca2abdf69588 |
| [memmap2](https://crates.io/crates/memmap2/0.9.12) | 0.9.12 | MIT OR Apache-2.0 | b733dbc79d3d, c18ee669bac9 |
| [memoffset](https://crates.io/crates/memoffset/0.9.1) | 0.9.1 | MIT | 3234ac558162 |
| [minimal-lexical](https://crates.io/crates/minimal-lexical/0.2.1) | 0.2.1 | MIT/Apache-2.0 | 30fefc3a7d6a, 7d4bef28325e, 7e1b38c60796 |
| [miniz_oxide](https://crates.io/crates/miniz_oxide/0.8.9) | 0.8.9 | MIT OR Zlib OR Apache-2.0 | 4bf96504d6e8, 7427abc63036, ac9859ce4e9a, eac3911cc3d4 |
| [miniz_oxide](https://crates.io/crates/miniz_oxide/0.9.1) | 0.9.1 | MIT OR Zlib OR Apache-2.0 | 4bf96504d6e8, 7427abc63036, ac9859ce4e9a, eac3911cc3d4 |
| [monostate](https://crates.io/crates/monostate/0.1.18) | 0.1.18 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [monostate-impl](https://crates.io/crates/monostate-impl/0.1.18) | 0.1.18 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [moxcms](https://crates.io/crates/moxcms/0.8.2) | 0.8.2 | BSD-3-Clause OR Apache-2.0 | 2aa92cada643, 836a9c1227c6 |
| [multiversion_no_op](https://crates.io/crates/multiversion_no_op/1.0.0) | 1.0.0 | Apache-2.0 OR MIT | 283ea6cc2997, 7dc2f6402447 |
| [mupdf](https://crates.io/crates/mupdf/0.8.0) | 0.8.0 | AGPL-3.0 | 5537d2d539c9 |
| [mupdf-sys](https://crates.io/crates/mupdf-sys/0.8.0) | 0.8.0 | AGPL-3.0 | 5537d2d539c9 |
| [naga](https://crates.io/crates/naga/25.0.1) | 25.0.1 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [ndarray](https://crates.io/crates/ndarray/0.17.2) | 0.17.2 | MIT OR Apache-2.0 | 4592fdb8ac55, 954f335b8baf |
| [ndk](https://crates.io/crates/ndk/0.9.0) | 0.9.0 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [ndk-context](https://crates.io/crates/ndk-context/0.1.1) | 0.1.1 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [ndk-sys](https://crates.io/crates/ndk-sys/0.6.0+11769913) | 0.6.0+11769913 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [nix](https://crates.io/crates/nix/0.32.0) | 0.32.0 | MIT | b9b039b5058c |
| [nohash-hasher](https://crates.io/crates/nohash-hasher/0.2.0) | 0.2.0 | Apache-2.0 OR MIT | 283ea6cc2997, 53df29ad4e72 |
| [nom](https://crates.io/crates/nom/7.1.3) | 7.1.3 | MIT | e9f8a16f9ed6 |
| [num-complex](https://crates.io/crates/num-complex/0.4.6) | 0.4.6 | MIT OR Apache-2.0 | 14435fbcd271, 954f335b8baf |
| [num-integer](https://crates.io/crates/num-integer/0.1.47) | 0.1.47 | MIT OR Apache-2.0 | 14435fbcd271, 954f335b8baf |
| [num-traits](https://crates.io/crates/num-traits/0.2.19) | 0.2.19 | MIT OR Apache-2.0 | 14435fbcd271, 954f335b8baf |
| [num_enum](https://crates.io/crates/num_enum/0.7.6) | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87, 882b129495bc |
| [num_enum_derive](https://crates.io/crates/num_enum_derive/0.7.6) | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87, 882b129495bc |
| [objc-sys](https://crates.io/crates/objc-sys/0.3.5) | 0.3.5 | MIT | 1aa0a3422448, 20712cc56fa0 |
| [objc2](https://crates.io/crates/objc2/0.5.3) | 0.5.3 | MIT | 1aa0a3422448, 20712cc56fa0 |
| [objc2](https://crates.io/crates/objc2/0.6.5) | 0.6.5 | MIT | 1aa0a3422448, 20712cc56fa0 |
| [objc2-app-kit](https://crates.io/crates/objc2-app-kit/0.2.2) | 0.2.2 | MIT | 1aa0a3422448, 20712cc56fa0 |
| [objc2-app-kit](https://crates.io/crates/objc2-app-kit/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 1aa0a3422448, 20712cc56fa0 |
| [objc2-cloud-kit](https://crates.io/crates/objc2-cloud-kit/0.2.2) | 0.2.2 | MIT | 1aa0a3422448, 20712cc56fa0 |
| [objc2-contacts](https://crates.io/crates/objc2-contacts/0.2.2) | 0.2.2 | MIT | 1aa0a3422448, 20712cc56fa0 |
| [objc2-core-data](https://crates.io/crates/objc2-core-data/0.2.2) | 0.2.2 | MIT | 1aa0a3422448, 20712cc56fa0 |
| [objc2-core-foundation](https://crates.io/crates/objc2-core-foundation/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 1aa0a3422448, 20712cc56fa0 |
| [objc2-core-graphics](https://crates.io/crates/objc2-core-graphics/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 1aa0a3422448, 20712cc56fa0 |
| [objc2-core-image](https://crates.io/crates/objc2-core-image/0.2.2) | 0.2.2 | MIT | 1aa0a3422448, 20712cc56fa0 |
| [objc2-core-location](https://crates.io/crates/objc2-core-location/0.2.2) | 0.2.2 | MIT | 1aa0a3422448, 20712cc56fa0 |
| [objc2-encode](https://crates.io/crates/objc2-encode/4.1.0) | 4.1.0 | MIT | 1aa0a3422448, 20712cc56fa0 |
| [objc2-foundation](https://crates.io/crates/objc2-foundation/0.2.2) | 0.2.2 | MIT | 1aa0a3422448, 20712cc56fa0 |
| [objc2-foundation](https://crates.io/crates/objc2-foundation/0.3.2) | 0.3.2 | MIT | 1aa0a3422448, 20712cc56fa0 |
| [objc2-io-surface](https://crates.io/crates/objc2-io-surface/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 1aa0a3422448, 20712cc56fa0 |
| [objc2-link-presentation](https://crates.io/crates/objc2-link-presentation/0.2.2) | 0.2.2 | MIT | 1aa0a3422448, 20712cc56fa0 |
| [objc2-metal](https://crates.io/crates/objc2-metal/0.2.2) | 0.2.2 | MIT | 1aa0a3422448, 20712cc56fa0 |
| [objc2-quartz-core](https://crates.io/crates/objc2-quartz-core/0.2.2) | 0.2.2 | MIT | 1aa0a3422448, 20712cc56fa0 |
| [objc2-symbols](https://crates.io/crates/objc2-symbols/0.2.2) | 0.2.2 | MIT | 1aa0a3422448, 20712cc56fa0 |
| [objc2-ui-kit](https://crates.io/crates/objc2-ui-kit/0.2.2) | 0.2.2 | MIT | 1aa0a3422448, 20712cc56fa0 |
| [objc2-uniform-type-identifiers](https://crates.io/crates/objc2-uniform-type-identifiers/0.2.2) | 0.2.2 | MIT | 1aa0a3422448, 20712cc56fa0 |
| [objc2-user-notifications](https://crates.io/crates/objc2-user-notifications/0.2.2) | 0.2.2 | MIT | 1aa0a3422448, 20712cc56fa0 |
| [once_cell](https://crates.io/crates/once_cell/1.21.4) | 1.21.4 | MIT OR Apache-2.0 | 30fefc3a7d6a, 954f335b8baf |
| [orbclient](https://crates.io/crates/orbclient/0.3.55) | 0.3.55 | MIT | ba096b9958e5 |
| [ordered-stream](https://crates.io/crates/ordered-stream/0.2.0) | 0.2.0 | MIT OR Apache-2.0 | 30fefc3a7d6a, 954f335b8baf |
| [ort](https://crates.io/crates/ort/2.0.0-rc.11) | 2.0.0-rc.11 | MIT OR Apache-2.0 | 283ea6cc2997, b2653abd3fa1 |
| [ort-sys](https://crates.io/crates/ort-sys/2.0.0-rc.11) | 2.0.0-rc.11 | MIT OR Apache-2.0 | 283ea6cc2997, b2653abd3fa1 |
| [owned_ttf_parser](https://crates.io/crates/owned_ttf_parser/0.25.3) | 0.25.3 | Apache-2.0 | 4bf96504d6e8 |
| [oxml-chart](https://crates.io/crates/oxml-chart/0.17.1) | 0.17.1 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [oxml-core](https://crates.io/crates/oxml-core/0.17.1) | 0.17.1 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [oxml-drawing](https://crates.io/crates/oxml-drawing/0.17.1) | 0.17.1 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [oxml-layout](https://crates.io/crates/oxml-layout/0.17.1) | 0.17.1 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [oxml-media](https://crates.io/crates/oxml-media/0.17.1) | 0.17.1 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [oxml-opc](https://crates.io/crates/oxml-opc/0.17.1) | 0.17.1 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [oxml-pdf](https://crates.io/crates/oxml-pdf/0.17.1) | 0.17.1 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [oxml-sml](https://crates.io/crates/oxml-sml/0.17.1) | 0.17.1 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [parking](https://crates.io/crates/parking/2.2.1) | 2.2.1 | Apache-2.0 OR MIT | 30fefc3a7d6a, 954f335b8baf, c43e20176655 |
| [parking_lot](https://crates.io/crates/parking_lot/0.12.5) | 0.12.5 | MIT OR Apache-2.0 | 8d1f81ea4e87, 954f335b8baf |
| [parking_lot_core](https://crates.io/crates/parking_lot_core/0.9.12) | 0.9.12 | MIT OR Apache-2.0 | 8d1f81ea4e87, 954f335b8baf |
| [paste](https://crates.io/crates/paste/1.0.15) | 1.0.15 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [pastey](https://crates.io/crates/pastey/0.2.3) | 0.2.3 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [pdf-writer](https://crates.io/crates/pdf-writer/0.15.0) | 0.15.0 | MIT OR Apache-2.0 | 1847e0e06981, 85ad950cce87 |
| [percent-encoding](https://crates.io/crates/percent-encoding/2.3.2) | 2.3.2 | MIT OR Apache-2.0 | 7a8093fb4a93, 954f335b8baf |
| [pin-project](https://crates.io/crates/pin-project/1.2.0) | 1.2.0 | Apache-2.0 OR MIT | 30fefc3a7d6a, 4bf96504d6e8 |
| [pin-project-internal](https://crates.io/crates/pin-project-internal/1.2.0) | 1.2.0 | Apache-2.0 OR MIT | 30fefc3a7d6a, 4bf96504d6e8 |
| [pin-project-lite](https://crates.io/crates/pin-project-lite/0.2.19) | 0.2.19 | Apache-2.0 OR MIT | 30fefc3a7d6a, 4bf96504d6e8 |
| [piper](https://crates.io/crates/piper/0.2.5) | 0.2.5 | MIT OR Apache-2.0 | 30fefc3a7d6a, 954f335b8baf |
| [pkg-config](https://crates.io/crates/pkg-config/0.3.34) | 0.3.34 | MIT OR Apache-2.0 | 84e1bbfebd74, 954f335b8baf |
| [plain](https://crates.io/crates/plain/0.2.3) | 0.2.3 | MIT/Apache-2.0 | 077bcad73a0b, 954f335b8baf |
| [png](https://crates.io/crates/png/0.18.1) | 0.18.1 | MIT OR Apache-2.0 | 80cdd90699e4, 954f335b8baf |
| [polling](https://crates.io/crates/polling/3.12.0) | 3.12.0 | Apache-2.0 OR MIT | 30fefc3a7d6a, 954f335b8baf |
| [pollster](https://crates.io/crates/pollster/0.4.0) | 0.4.0 | Apache-2.0/MIT | 954f335b8baf, d495abbfe409 |
| [polycool](https://crates.io/crates/polycool/0.4.0) | 0.4.0 | MIT OR Apache-2.0 | 0e297345cbd9, 283ea6cc2997 |
| [portable-atomic](https://crates.io/crates/portable-atomic/1.15.0) | 1.15.0 | Apache-2.0 OR MIT | 30fefc3a7d6a, 4bf96504d6e8 |
| [portable-atomic-util](https://crates.io/crates/portable-atomic-util/0.2.8) | 0.2.8 | Apache-2.0 OR MIT | 30fefc3a7d6a, 4bf96504d6e8 |
| [potential_utf](https://crates.io/crates/potential_utf/0.1.6) | 0.1.6 | Unicode-3.0 | cde87abe221f |
| [ppv-lite86](https://crates.io/crates/ppv-lite86/0.2.21) | 0.2.21 | MIT OR Apache-2.0 | b2a541f10560, f0a559a11420 |
| [proc-macro-crate](https://crates.io/crates/proc-macro-crate/3.5.0) | 3.5.0 | MIT OR Apache-2.0 | 1bc86297d032, 30fefc3a7d6a |
| [proc-macro2](https://crates.io/crates/proc-macro2/1.0.107) | 1.0.107 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [profiling](https://crates.io/crates/profiling/1.0.18) | 1.0.18 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [pulldown-cmark](https://crates.io/crates/pulldown-cmark/0.13.6) | 0.13.6 | MIT | bef062f5b1d5 |
| [pxfm](https://crates.io/crates/pxfm/0.2.2) | 0.2.2 | BSD-3-Clause OR Apache-2.0 | 2aa92cada643, 836a9c1227c6 |
| [quick-error](https://crates.io/crates/quick-error/2.0.1) | 2.0.1 | MIT/Apache-2.0 | 6dc0e068dcf3, cf798811e9a0 |
| [quick-xml](https://crates.io/crates/quick-xml/0.41.0) | 0.41.0 | MIT | 12bfa73c9eac |
| [quote](https://crates.io/crates/quote/1.0.47) | 1.0.47 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [r-efi](https://crates.io/crates/r-efi/5.3.0) | 5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | 283ea6cc2997 |
| [r-efi](https://crates.io/crates/r-efi/7.2.0) | 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | 283ea6cc2997 |
| [rand](https://crates.io/crates/rand/0.9.5) | 0.9.5 | MIT OR Apache-2.0 | cc367a7134c2, fee4d7ce394c |
| [rand_chacha](https://crates.io/crates/rand_chacha/0.9.0) | 0.9.0 | MIT OR Apache-2.0 | cc367a7134c2, fee4d7ce394c |
| [rand_core](https://crates.io/crates/rand_core/0.9.5) | 0.9.5 | MIT OR Apache-2.0 | 179c83ef07a5, cc367a7134c2 |
| [raw-window-handle](https://crates.io/crates/raw-window-handle/0.6.2) | 0.6.2 | MIT OR Apache-2.0 OR Zlib | 4bf96504d6e8, 81976b4834c3, aa69fda6dd94 |
| [rawpointer](https://crates.io/crates/rawpointer/0.2.1) | 0.2.1 | MIT/Apache-2.0 | 954f335b8baf, fdd1c2117bcf |
| [rayon](https://crates.io/crates/rayon/1.12.0) | 1.12.0 | MIT OR Apache-2.0 | 954f335b8baf, 9e0027807b0c |
| [rayon-cond](https://crates.io/crates/rayon-cond/0.4.0) | 0.4.0 | Apache-2.0/MIT | 954f335b8baf, 99afaa30c178 |
| [rayon-core](https://crates.io/crates/rayon-core/1.13.0) | 1.13.0 | MIT OR Apache-2.0 | 954f335b8baf, 9e0027807b0c |
| [rdocx](https://crates.io/crates/rdocx/0.19.0) | 0.19.0 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [rdocx-html](https://crates.io/crates/rdocx-html/0.19.0) | 0.19.0 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [rdocx-layout](https://crates.io/crates/rdocx-layout/0.19.0) | 0.19.0 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [rdocx-oxml](https://crates.io/crates/rdocx-oxml/0.19.0) | 0.19.0 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [read-fonts](https://crates.io/crates/read-fonts/0.39.2) | 0.39.2 | MIT OR Apache-2.0 | 140a47d703c2, 163aebd02543 |
| [read-fonts](https://crates.io/crates/read-fonts/0.41.0) | 0.41.0 | MIT OR Apache-2.0 | af2a770a058a, f03893164caa |
| [redox_syscall](https://crates.io/crates/redox_syscall/0.4.1) | 0.4.1 | MIT | fde59e25bf53 |
| [redox_syscall](https://crates.io/crates/redox_syscall/0.5.18) | 0.5.18 | MIT | fde59e25bf53 |
| [redox_syscall](https://crates.io/crates/redox_syscall/0.9.5) | 0.9.5 | MIT | fde59e25bf53 |
| [regex](https://crates.io/crates/regex/1.13.2) | 1.13.2 | MIT OR Apache-2.0 | 14435fbcd271, 954f335b8baf |
| [regex-automata](https://crates.io/crates/regex-automata/0.4.19) | 0.4.19 | MIT OR Apache-2.0 | 14435fbcd271, 954f335b8baf |
| [regex-syntax](https://crates.io/crates/regex-syntax/0.8.12) | 0.8.12 | MIT OR Apache-2.0 | 14435fbcd271, 954f335b8baf |
| [renderdoc-sys](https://crates.io/crates/renderdoc-sys/1.1.0) | 1.1.0 | MIT OR Apache-2.0 | 1d0205011bca, 954f335b8baf |
| [rfd](https://crates.io/crates/rfd/0.15.4) | 0.15.4 | MIT | 1a6dd9555214 |
| [rustc-hash](https://crates.io/crates/rustc-hash/1.1.0) | 1.1.0 | Apache-2.0/MIT | 30fefc3a7d6a, 954f335b8baf |
| [rustc-hash](https://crates.io/crates/rustc-hash/2.1.5) | 2.1.5 | Apache-2.0 OR MIT | 30fefc3a7d6a, 85ad950cce87 |
| [rustc_version](https://crates.io/crates/rustc_version/0.4.1) | 0.4.1 | MIT OR Apache-2.0 | 8d1f81ea4e87, 954f335b8baf |
| [rustix](https://crates.io/crates/rustix/0.38.44) | 0.38.44 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 2f213ec6b135, 30fefc3a7d6a, 954f335b8baf |
| [rustix](https://crates.io/crates/rustix/1.1.6) | 1.1.6 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 2f213ec6b135, 30fefc3a7d6a, 954f335b8baf |
| [rustversion](https://crates.io/crates/rustversion/1.0.23) | 1.0.23 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [ryu](https://crates.io/crates/ryu/1.0.23) | 1.0.23 | Apache-2.0 OR BSL-1.0 | 85ad950cce87, 8d8291caf1ce |
| [scoped-tls](https://crates.io/crates/scoped-tls/1.0.1) | 1.0.1 | MIT/Apache-2.0 | 84e1bbfebd74, 954f335b8baf |
| [scopeguard](https://crates.io/crates/scopeguard/1.2.0) | 1.2.0 | MIT OR Apache-2.0 | 1a6aa2616e74, 954f335b8baf |
| [semver](https://crates.io/crates/semver/1.0.28) | 1.0.28 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [serde](https://crates.io/crates/serde/1.0.230) | 1.0.230 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [serde_core](https://crates.io/crates/serde_core/1.0.230) | 1.0.230 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [serde_derive](https://crates.io/crates/serde_derive/1.0.230) | 1.0.230 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [serde_json](https://crates.io/crates/serde_json/1.0.157) | 1.0.157 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [serde_repr](https://crates.io/crates/serde_repr/0.1.21) | 0.1.21 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [sha2](https://crates.io/crates/sha2/0.10.9) | 0.10.9 | MIT OR Apache-2.0 | 4031faf6212e, e8541ea93f02 |
| [sha2](https://crates.io/crates/sha2/0.11.3) | 0.11.3 | MIT OR Apache-2.0 | 535a6aa345e8, e8541ea93f02 |
| [shlex](https://crates.io/crates/shlex/1.3.0) | 1.3.0 | MIT OR Apache-2.0 | a759ce38c686, cc5ba5589dfb |
| [shlex](https://crates.io/crates/shlex/2.0.1) | 2.0.1 | MIT OR Apache-2.0 | a759ce38c686, cc5ba5589dfb |
| [signal-hook-registry](https://crates.io/crates/signal-hook-registry/1.4.9) | 1.4.9 | MIT OR Apache-2.0 | 954f335b8baf, aaac889d0a4a |
| [simd-adler32](https://crates.io/crates/simd-adler32/0.3.10) | 0.3.10 | MIT | 627eff66d6c4 |
| [simd_cesu8](https://crates.io/crates/simd_cesu8/1.2.1) | 1.2.1 | Apache-2.0 OR MIT | 30fefc3a7d6a, 954f335b8baf |
| [simdutf8](https://crates.io/crates/simdutf8/0.1.5) | 0.1.5 | MIT OR Apache-2.0 | 1847e0e06981, 4bf96504d6e8 |
| [skrifa](https://crates.io/crates/skrifa/0.42.1) | 0.42.1 | MIT OR Apache-2.0 | 140a47d703c2, 163aebd02543 |
| [slab](https://crates.io/crates/slab/0.4.12) | 0.4.12 | MIT | 12c7116c4425 |
| [slotmap](https://crates.io/crates/slotmap/1.1.1) | 1.1.1 | Zlib | 0825a545d3d5 |
| [smallvec](https://crates.io/crates/smallvec/1.16.6) | 1.16.6 | MIT OR Apache-2.0 | 7f194ae45c25, 954f335b8baf |
| [smithay-client-toolkit](https://crates.io/crates/smithay-client-toolkit/0.19.2) | 0.19.2 | MIT | 13c0147abe1c |
| [smithay-client-toolkit](https://crates.io/crates/smithay-client-toolkit/0.20.0) | 0.20.0 | MIT | 13c0147abe1c |
| [smithay-clipboard](https://crates.io/crates/smithay-clipboard/0.7.3) | 0.7.3 | MIT | d501c719f881 |
| [smol_str](https://crates.io/crates/smol_str/0.2.2) | 0.2.2 | MIT OR Apache-2.0 | 30fefc3a7d6a, 954f335b8baf |
| [spm_precompiled](https://crates.io/crates/spm_precompiled/0.1.4) | 0.1.4 | Apache-2.0 | 283ea6cc2997 |
| [stable_deref_trait](https://crates.io/crates/stable_deref_trait/1.2.1) | 1.2.1 | MIT OR Apache-2.0 | 5e05b024f653, 954f335b8baf |
| [static_assertions](https://crates.io/crates/static_assertions/1.1.0) | 1.1.0 | MIT OR Apache-2.0 | 283ea6cc2997, 95a6a71a30f3 |
| [strict-num](https://crates.io/crates/strict-num/0.1.1) | 0.1.1 | MIT | d6629d8c4e7d |
| [strsim](https://crates.io/crates/strsim/0.11.1) | 0.11.1 | MIT | 8fd8980cab89 |
| [strum](https://crates.io/crates/strum/0.26.3) | 0.26.3 | MIT | 26da0e99dd33 |
| [strum_macros](https://crates.io/crates/strum_macros/0.26.4) | 0.26.4 | MIT | 26da0e99dd33 |
| [subsetter](https://crates.io/crates/subsetter/0.2.6) | 0.2.6 | MIT OR Apache-2.0 | 1847e0e06981, 85ad950cce87, 964bdfcb8d8f |
| [syn](https://crates.io/crates/syn/2.0.119) | 2.0.119 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [syn](https://crates.io/crates/syn/3.0.10) | 3.0.10 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [synstructure](https://crates.io/crates/synstructure/0.14.0) | 0.14.0 | MIT | 3a036676ec8c |
| [tempfile](https://crates.io/crates/tempfile/3.27.0) | 3.27.0 | MIT OR Apache-2.0 | 7bdd5c5e8ad0, 954f335b8baf |
| [termcolor](https://crates.io/crates/termcolor/1.4.1) | 1.4.1 | Unlicense OR MIT | 154c1af2b38e, 65314a6c9668, ca2abdf69588 |
| [thiserror](https://crates.io/crates/thiserror/1.0.69) | 1.0.69 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [thiserror](https://crates.io/crates/thiserror/2.0.21) | 2.0.21 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [thiserror-impl](https://crates.io/crates/thiserror-impl/1.0.69) | 1.0.69 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [thiserror-impl](https://crates.io/crates/thiserror-impl/2.0.21) | 2.0.21 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [tiff](https://crates.io/crates/tiff/0.11.3) | 0.11.3 | MIT | 8aaaf39c2b50 |
| [tiny-skia](https://crates.io/crates/tiny-skia/0.12.0) | 0.12.0 | BSD-3-Clause | b6300e2c10f1 |
| [tiny-skia-path](https://crates.io/crates/tiny-skia-path/0.12.0) | 0.12.0 | BSD-3-Clause | b6300e2c10f1 |
| [tinystr](https://crates.io/crates/tinystr/0.8.5) | 0.8.5 | Unicode-3.0 | cde87abe221f |
| [tinyvec](https://crates.io/crates/tinyvec/1.13.3) | 1.13.3 | Zlib OR Apache-2.0 OR MIT | 283ea6cc2997, 943f36fd309f, bccaa8b6c09f |
| [tokenizers](https://crates.io/crates/tokenizers/0.22.2) | 0.22.2 | Apache-2.0 | 283ea6cc2997 |
| [tokio](https://crates.io/crates/tokio/1.54.2) | 1.54.2 | MIT | 3e1bef82aa0d |
| [toml_datetime](https://crates.io/crates/toml_datetime/1.1.3+spec-1.1.0) | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | 4498464c2864, 9b689eac99cd |
| [toml_edit](https://crates.io/crates/toml_edit/0.25.21+spec-1.1.0) | 0.25.21+spec-1.1.0 | MIT OR Apache-2.0 | 4498464c2864, 9b689eac99cd |
| [toml_parser](https://crates.io/crates/toml_parser/1.1.7+spec-1.1.0) | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 | 4498464c2864, 9b689eac99cd |
| [tracing](https://crates.io/crates/tracing/0.1.45) | 0.1.45 | MIT | c1e08ee9a728 |
| [tracing-attributes](https://crates.io/crates/tracing-attributes/0.1.32) | 0.1.32 | MIT | c1e08ee9a728 |
| [tracing-core](https://crates.io/crates/tracing-core/0.1.37) | 0.1.37 | MIT | c1e08ee9a728 |
| [ttf-parser](https://crates.io/crates/ttf-parser/0.25.1) | 0.25.1 | MIT OR Apache-2.0 | 0b3a181cccee, 954f335b8baf |
| [type-map](https://crates.io/crates/type-map/0.5.1) | 0.5.1 | MIT/Apache-2.0 | 6e9587a31f8b, c0867657d24d |
| [typed-path](https://crates.io/crates/typed-path/0.13.0) | 0.13.0 | MIT OR Apache-2.0 | 30fefc3a7d6a, 85ad950cce87 |
| [typenum](https://crates.io/crates/typenum/1.20.1) | 1.20.1 | MIT OR Apache-2.0 | 65dc2a869ff7, 87ebb37988ef, db11fec99467 |
| [uds_windows](https://crates.io/crates/uds_windows/1.2.1) | 1.2.1 | MIT | 8e1c6bd583a7 |
| [unicase](https://crates.io/crates/unicase/2.10.0) | 2.10.0 | MIT OR Apache-2.0 | 05f344491a7d, 954f335b8baf |
| [unicode-bidi](https://crates.io/crates/unicode-bidi/0.3.18) | 0.3.18 | MIT OR Apache-2.0 | 033a9383ff21, 954f335b8baf |
| [unicode-ident](https://crates.io/crates/unicode-ident/1.0.27) | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | 30fefc3a7d6a, 361d79129578, 85ad950cce87 |
| [unicode-linebreak](https://crates.io/crates/unicode-linebreak/0.1.5) | 0.1.5 | Apache-2.0 | 283ea6cc2997 |
| [unicode-normalization-alignments](https://crates.io/crates/unicode-normalization-alignments/0.1.12) | 0.1.12 | MIT/Apache-2.0 | 033a9383ff21, 954f335b8baf |
| [unicode-segmentation](https://crates.io/crates/unicode-segmentation/1.14.0) | 1.14.0 | MIT OR Apache-2.0 | 033a9383ff21, 954f335b8baf |
| [unicode-width](https://crates.io/crates/unicode-width/0.2.3) | 0.2.3 | MIT OR Apache-2.0 | 033a9383ff21, 954f335b8baf |
| [unicode_categories](https://crates.io/crates/unicode_categories/0.1.1) | 0.1.1 | MIT OR Apache-2.0 | 6dc0e068dcf3, 74748a5e2be1 |
| [url](https://crates.io/crates/url/2.5.9) | 2.5.9 | MIT OR Apache-2.0 | 7a8093fb4a93, 954f335b8baf |
| [urlencoding](https://crates.io/crates/urlencoding/2.1.3) | 2.1.3 | MIT | 5df9b8726f15 |
| [utf8_iter](https://crates.io/crates/utf8_iter/1.1.0) | 1.1.0 | Apache-2.0 OR MIT | 283ea6cc2997, 7dc2f6402447 |
| [utf_types](https://crates.io/crates/utf_types/1.0.0) | 1.0.0 | Apache-2.0 OR MIT | 283ea6cc2997, 7dc2f6402447 |
| [uuid](https://crates.io/crates/uuid/1.29.3) | 1.29.3 | Apache-2.0 OR MIT | 11cd7e6caed4, 954f335b8baf |
| [version_check](https://crates.io/crates/version_check/0.9.5) | 0.9.5 | MIT/Apache-2.0 | 954f335b8baf, ed2fda479dac |
| [wasip2](https://crates.io/crates/wasip2/1.0.4+wasi-0.2.12) | 1.0.4+wasi-0.2.12 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 2f213ec6b135, 30fefc3a7d6a, 954f335b8baf |
| [wasm-bindgen](https://crates.io/crates/wasm-bindgen/0.2.130) | 0.2.130 | MIT OR Apache-2.0 | 84e1bbfebd74, 954f335b8baf |
| [wasm-bindgen-futures](https://crates.io/crates/wasm-bindgen-futures/0.4.80) | 0.4.80 | MIT OR Apache-2.0 | 84e1bbfebd74, 954f335b8baf |
| [wasm-bindgen-macro](https://crates.io/crates/wasm-bindgen-macro/0.2.130) | 0.2.130 | MIT OR Apache-2.0 | 84e1bbfebd74, 954f335b8baf |
| [wasm-bindgen-macro-support](https://crates.io/crates/wasm-bindgen-macro-support/0.2.130) | 0.2.130 | MIT OR Apache-2.0 | 84e1bbfebd74, 954f335b8baf |
| [wasm-bindgen-shared](https://crates.io/crates/wasm-bindgen-shared/0.2.130) | 0.2.130 | MIT OR Apache-2.0 | 84e1bbfebd74, 954f335b8baf |
| [wayland-backend](https://crates.io/crates/wayland-backend/0.3.17) | 0.3.17 | MIT | b5c6626f6831 |
| [wayland-client](https://crates.io/crates/wayland-client/0.31.15) | 0.31.15 | MIT | b5c6626f6831 |
| [wayland-csd-frame](https://crates.io/crates/wayland-csd-frame/0.3.0) | 0.3.0 | MIT | 0e4063eaaed0 |
| [wayland-cursor](https://crates.io/crates/wayland-cursor/0.31.14) | 0.31.14 | MIT | b5c6626f6831 |
| [wayland-protocols](https://crates.io/crates/wayland-protocols/0.32.13) | 0.32.13 | MIT | b5c6626f6831 |
| [wayland-protocols-experimental](https://crates.io/crates/wayland-protocols-experimental/20250721.0.1) | 20250721.0.1 | MIT | b5c6626f6831 |
| [wayland-protocols-misc](https://crates.io/crates/wayland-protocols-misc/0.3.12) | 0.3.12 | MIT | b5c6626f6831 |
| [wayland-protocols-plasma](https://crates.io/crates/wayland-protocols-plasma/0.3.12) | 0.3.12 | MIT | b5c6626f6831 |
| [wayland-protocols-wlr](https://crates.io/crates/wayland-protocols-wlr/0.3.12) | 0.3.12 | MIT | b5c6626f6831 |
| [wayland-scanner](https://crates.io/crates/wayland-scanner/0.31.11) | 0.31.11 | MIT | b5c6626f6831 |
| [wayland-sys](https://crates.io/crates/wayland-sys/0.31.11) | 0.31.11 | MIT | b5c6626f6831 |
| [web-sys](https://crates.io/crates/web-sys/0.3.107) | 0.3.107 | MIT OR Apache-2.0 | 84e1bbfebd74, 954f335b8baf |
| [web-time](https://crates.io/crates/web-time/1.1.0) | 1.1.0 | MIT OR Apache-2.0 | 32ae0b6c9e4c, b7bb0c98ad20 |
| [webbrowser](https://crates.io/crates/webbrowser/1.2.8) | 1.2.8 | MIT OR Apache-2.0 | 82d2cc0ccece, 8e71c7516506 |
| [weezl](https://crates.io/crates/weezl/0.1.12) | 0.1.12 | MIT OR Apache-2.0 | 603c83c4c200, 954f335b8baf |
| [wgpu](https://crates.io/crates/wgpu/25.0.2) | 25.0.2 | MIT OR Apache-2.0 | 4bf96504d6e8, 6bb9475b5441 |
| [wgpu-core](https://crates.io/crates/wgpu-core/25.0.2) | 25.0.2 | MIT OR Apache-2.0 | 4bf96504d6e8, 6bb9475b5441 |
| [wgpu-core-deps-windows-linux-android](https://crates.io/crates/wgpu-core-deps-windows-linux-android/25.0.0) | 25.0.0 | MIT OR Apache-2.0 | 283ea6cc2997 |
| [wgpu-hal](https://crates.io/crates/wgpu-hal/25.0.2) | 25.0.2 | MIT OR Apache-2.0 | 4bf96504d6e8, 6bb9475b5441 |
| [wgpu-types](https://crates.io/crates/wgpu-types/25.0.0) | 25.0.0 | MIT OR Apache-2.0 | 10b693f40602, 93322bf14207 |
| [winapi](https://crates.io/crates/winapi/0.3.9) | 0.3.9 | MIT/Apache-2.0 | 2d0114559617, 6dc0e068dcf3 |
| [winapi-i686-pc-windows-gnu](https://crates.io/crates/winapi-i686-pc-windows-gnu/0.4.0) | 0.4.0 | MIT/Apache-2.0 | 283ea6cc2997 |
| [winapi-util](https://crates.io/crates/winapi-util/0.1.11) | 0.1.11 | Unlicense OR MIT | 65314a6c9668, 739620ea44ad, ca2abdf69588 |
| [winapi-x86_64-pc-windows-gnu](https://crates.io/crates/winapi-x86_64-pc-windows-gnu/0.4.0) | 0.4.0 | MIT/Apache-2.0 | 283ea6cc2997 |
| [windows-core](https://crates.io/crates/windows-core/0.62.2) | 0.62.2 | MIT OR Apache-2.0 | 783829b43aac, ff82c90f8494 |
| [windows-implement](https://crates.io/crates/windows-implement/0.60.2) | 0.60.2 | MIT OR Apache-2.0 | 783829b43aac, ff82c90f8494 |
| [windows-interface](https://crates.io/crates/windows-interface/0.59.3) | 0.59.3 | MIT OR Apache-2.0 | 783829b43aac, ff82c90f8494 |
| [windows-link](https://crates.io/crates/windows-link/0.100.0) | 0.100.0 | MIT OR Apache-2.0 | 783829b43aac, ff82c90f8494 |
| [windows-link](https://crates.io/crates/windows-link/0.101.0) | 0.101.0 | MIT OR Apache-2.0 | 783829b43aac, ff82c90f8494 |
| [windows-link](https://crates.io/crates/windows-link/0.2.1) | 0.2.1 | MIT OR Apache-2.0 | 783829b43aac, ff82c90f8494 |
| [windows-result](https://crates.io/crates/windows-result/0.4.1) | 0.4.1 | MIT OR Apache-2.0 | 783829b43aac, ff82c90f8494 |
| [windows-strings](https://crates.io/crates/windows-strings/0.5.1) | 0.5.1 | MIT OR Apache-2.0 | 783829b43aac, ff82c90f8494 |
| [windows-sys](https://crates.io/crates/windows-sys/0.101.0) | 0.101.0 | MIT OR Apache-2.0 | 783829b43aac, ff82c90f8494 |
| [windows-sys](https://crates.io/crates/windows-sys/0.52.0) | 0.52.0 | MIT OR Apache-2.0 | 783829b43aac, ff82c90f8494 |
| [windows-sys](https://crates.io/crates/windows-sys/0.59.0) | 0.59.0 | MIT OR Apache-2.0 | 783829b43aac, ff82c90f8494 |
| [windows-sys](https://crates.io/crates/windows-sys/0.61.2) | 0.61.2 | MIT OR Apache-2.0 | 783829b43aac, ff82c90f8494 |
| [windows-targets](https://crates.io/crates/windows-targets/0.52.6) | 0.52.6 | MIT OR Apache-2.0 | 783829b43aac, ff82c90f8494 |
| [windows_aarch64_gnullvm](https://crates.io/crates/windows_aarch64_gnullvm/0.52.6) | 0.52.6 | MIT OR Apache-2.0 | 783829b43aac, ff82c90f8494 |
| [windows_aarch64_msvc](https://crates.io/crates/windows_aarch64_msvc/0.52.6) | 0.52.6 | MIT OR Apache-2.0 | 783829b43aac, ff82c90f8494 |
| [windows_i686_gnu](https://crates.io/crates/windows_i686_gnu/0.52.6) | 0.52.6 | MIT OR Apache-2.0 | 783829b43aac, ff82c90f8494 |
| [windows_i686_gnullvm](https://crates.io/crates/windows_i686_gnullvm/0.52.6) | 0.52.6 | MIT OR Apache-2.0 | 783829b43aac, ff82c90f8494 |
| [windows_i686_msvc](https://crates.io/crates/windows_i686_msvc/0.52.6) | 0.52.6 | MIT OR Apache-2.0 | 783829b43aac, ff82c90f8494 |
| [windows_x86_64_gnu](https://crates.io/crates/windows_x86_64_gnu/0.52.6) | 0.52.6 | MIT OR Apache-2.0 | 783829b43aac, ff82c90f8494 |
| [windows_x86_64_gnullvm](https://crates.io/crates/windows_x86_64_gnullvm/0.52.6) | 0.52.6 | MIT OR Apache-2.0 | 783829b43aac, ff82c90f8494 |
| [windows_x86_64_msvc](https://crates.io/crates/windows_x86_64_msvc/0.52.6) | 0.52.6 | MIT OR Apache-2.0 | 783829b43aac, ff82c90f8494 |
| [winit](https://crates.io/crates/winit/0.30.13) | 0.30.13 | Apache-2.0 | 6dc0e068dcf3 |
| [winnow](https://crates.io/crates/winnow/1.0.5) | 1.0.5 | MIT | 8793aa4141de |
| [wit-bindgen](https://crates.io/crates/wit-bindgen/0.57.1) | 0.57.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 2f213ec6b135, 30fefc3a7d6a, 954f335b8baf |
| [write-fonts](https://crates.io/crates/write-fonts/0.48.1) | 0.48.1 | MIT OR Apache-2.0 | 140a47d703c2, 163aebd02543 |
| [writeable](https://crates.io/crates/writeable/0.6.4) | 0.6.4 | Unicode-3.0 | cde87abe221f |
| [x11-dl](https://crates.io/crates/x11-dl/2.21.0) | 2.21.0 | MIT | 30fefc3a7d6a |
| [x11rb](https://crates.io/crates/x11rb/0.13.2) | 0.13.2 | MIT OR Apache-2.0 | 283ea6cc2997, a0b5ebe9ffb2 |
| [x11rb-protocol](https://crates.io/crates/x11rb-protocol/0.13.2) | 0.13.2 | MIT OR Apache-2.0 | 283ea6cc2997, a0b5ebe9ffb2 |
| [xcursor](https://crates.io/crates/xcursor/0.3.12) | 0.3.12 | MIT | a946b53db313 |
| [xkbcommon-dl](https://crates.io/crates/xkbcommon-dl/0.4.2) | 0.4.2 | MIT | bddfa77a3498 |
| [xkeysym](https://crates.io/crates/xkeysym/0.2.1) | 0.2.1 | MIT OR Apache-2.0 OR Zlib | 25b0aac9b4bf, 92cae7c2e9ac, cfbf6a2ee585 |
| [xml-rs](https://crates.io/crates/xml-rs/0.8.29) | 0.8.29 | MIT | 06250c7066bc |
| [yoke](https://crates.io/crates/yoke/0.8.4) | 0.8.4 | Unicode-3.0 | cde87abe221f |
| [yoke-derive](https://crates.io/crates/yoke-derive/0.8.4) | 0.8.4 | Unicode-3.0 | cde87abe221f |
| [zbus](https://crates.io/crates/zbus/5.19.0) | 5.19.0 | MIT | a0e7d0739e03 |
| [zbus_macros](https://crates.io/crates/zbus_macros/5.19.0) | 5.19.0 | MIT | a0e7d0739e03 |
| [zbus_names](https://crates.io/crates/zbus_names/4.3.5) | 4.3.5 | MIT | a0e7d0739e03 |
| [zcheapstr](https://crates.io/crates/zcheapstr/1.4.0) | 1.4.0 | MIT | 36c68b249eb6 |
| [zerocopy](https://crates.io/crates/zerocopy/0.8.66) | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | 47248d1ec833, 98ed0ad9db8a, a03d4daa4f46 |
| [zerocopy-derive](https://crates.io/crates/zerocopy-derive/0.8.66) | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | 47248d1ec833, 98ed0ad9db8a, a03d4daa4f46 |
| [zerofrom](https://crates.io/crates/zerofrom/0.1.8) | 0.1.8 | Unicode-3.0 | cde87abe221f |
| [zerofrom-derive](https://crates.io/crates/zerofrom-derive/0.1.8) | 0.1.8 | Unicode-3.0 | cde87abe221f |
| [zeroize](https://crates.io/crates/zeroize/1.9.2) | 1.9.2 | Apache-2.0 OR MIT | 283ea6cc2997, 836ed921bbad |
| [zeroize_derive](https://crates.io/crates/zeroize_derive/1.5.0) | 1.5.0 | Apache-2.0 OR MIT | 1038b7737a0a, 283ea6cc2997 |
| [zerotrie](https://crates.io/crates/zerotrie/0.2.5) | 0.2.5 | Unicode-3.0 | cde87abe221f |
| [zerovec](https://crates.io/crates/zerovec/0.11.9) | 0.11.9 | Unicode-3.0 | cde87abe221f |
| [zerovec-derive](https://crates.io/crates/zerovec-derive/0.11.7) | 0.11.7 | Unicode-3.0 | cde87abe221f |
| [zip](https://crates.io/crates/zip/9.10.1) | 9.10.1 | MIT | 6ac8711fb340 |
| [zlib-rs](https://crates.io/crates/zlib-rs/0.6.10) | 0.6.10 | Zlib | 6ddf0fba55d4 |
| [zmij](https://crates.io/crates/zmij/1.0.23) | 1.0.23 | MIT | 30fefc3a7d6a |
| [zune-core](https://crates.io/crates/zune-core/0.5.5) | 0.5.5 | MIT OR Apache-2.0 OR Zlib | 283ea6cc2997, 4ae441972cdd, b8cba0284c86 |
| [zune-jpeg](https://crates.io/crates/zune-jpeg/0.5.15) | 0.5.15 | MIT OR Apache-2.0 OR Zlib | 283ea6cc2997, 4ae441972cdd, b8cba0284c86 |
| [zvariant](https://crates.io/crates/zvariant/5.15.1) | 5.15.1 | MIT | a0e7d0739e03 |
| [zvariant_derive](https://crates.io/crates/zvariant_derive/5.15.1) | 5.15.1 | MIT | a0e7d0739e03 |
| [zvariant_utils](https://crates.io/crates/zvariant_utils/4.2.0) | 4.2.0 | MIT | 30fefc3a7d6a |
