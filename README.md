# <img src="assets/redactlocal.png" width="40" height="40" alt=""> RedactLocal

[Downloads](https://github.com/Jor-Tech/RedactLocal/releases) · [Sample PDFs](#try-a-sample-pdf) · [What's new](CHANGELOG.md) · [Privacy](PRIVACY.md) · [Security](SECURITY.md) · [Contributing](CONTRIBUTING.md) · [AGPL-3.0](LICENSE)

RedactLocal is a Rust desktop app that finds personally identifiable information (PII) in PDFs, scanned pages, Word documents (.docx) and plain text. Review the suggested highlights, correct them and export a copy with black boxes or numbered labels. The app processes documents locally and supports Dutch and English in the same document. Downloading optional models and manually checking for updates require internet access.

![RedactLocal showing eight highlights in a fictional appointment letter, with review controls in the sidebar](docs/pdf.png)

## Getting started

### Install a release

Choose the package for your computer on [GitHub Releases](https://github.com/Jor-Tech/RedactLocal/releases). Each release includes a `SHA256SUMS` file for checking downloads.

| System | Package | Installation |
| --- | --- | --- |
| Linux x64 | `RedactLocal-linux-x64.AppImage` | Make it executable with `chmod +x RedactLocal-linux-x64.AppImage` and open it. If FUSE is unavailable, run `./RedactLocal-linux-x64.AppImage --appimage-extract-and-run`. |
| Ubuntu / Debian x64 | `RedactLocal-linux-x64.deb` | Run `sudo apt install ./RedactLocal-linux-x64.deb`. Remove with `sudo apt remove redactlocal`. |
| Windows x64 | `RedactLocal-windows-x64-setup.exe` | Choose the installation scope at startup. Uninstall through Installed apps in Windows Settings. |
| macOS Intel | `RedactLocal-macos-x64.dmg` | Open the disk image and drag RedactLocal to Applications. |
| macOS Apple Silicon | `RedactLocal-macos-arm64.dmg` | Use this native build for M-series Macs. Drag the app to Applications. |

On Windows, choose **Install for me only** to use `%LOCALAPPDATA%\Programs\RedactLocal` without administrator approval. Choose **Install for all users** to use `%ProgramFiles%\RedactLocal` and a shared Start menu shortcut. Windows may ask for administrator approval. For unattended installs, specify `/CURRENTUSER` or `/ALLUSERS`. Keep the same scope when upgrading. To switch scopes, uninstall the previous copy first to avoid duplicate entries. Settings and downloaded models remain separate for each Windows account.

Windows needs the [Microsoft Visual C++ v14 x64 runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist?view=msvc-170). If the runtime is missing, Setup offers to open the [official Microsoft download](https://aka.ms/vc14/vc_redist.x64.exe). Install the runtime and retry Setup. For unattended deployments, provision the runtime first.

Packages include Tesseract, Dutch and English language data, word lists, ONNX Runtime and a local llama.cpp reader. Enable optional PII and handwriting models under **Settings → Local models**. Model weights download separately using curl. The x64 GLM reader targets CPUs with AVX2, FMA, F16C and BMI2. Linux packages are built on Ubuntu 22.04 and need a compatible desktop and system libraries.

The Windows installer has no publisher signature. The macOS app has a local ad hoc signature and has not been notarized by Apple. The operating system may warn or block installation. Verify the source and checksums before running a download.

To update, install the new package or replace the AppImage or Mac app. Preferences and model downloads are stored separately. The scripts below manage Linux source installations only.

### Check for updates

Open **Settings → Updates** to see your installed version. Select **Check for updates** to fetch the latest stable release and its notes from GitHub. The tab keeps the result and time of the last check until you quit. **View releases** opens the [releases page](https://github.com/Jor-Tech/RedactLocal/releases) in your browser.

RedactLocal only checks when you ask. It sends no documents or account credentials and never installs updates automatically. If no public release is available, the app explains this and offers a browser link.

### Clean up before uninstalling

You can choose separately whether to delete downloaded AI and OCR models and whether to reset your preferences. Both are kept by default, so you can reuse them after reinstalling. Close other copies of RedactLocal first.

- **Windows, personal installation** — Confirm that you want to uninstall RedactLocal. If there is data to clean up and you are running the uninstaller without elevation, select the items you want to delete and click **Remove selected**. **Keep all** or closing the second window continues the uninstall and keeps your data.
- **Windows, shared installation** — Uninstalling through Windows Settings shows one RedactLocal confirmation for all users. Choose **Continue** to remove the app and keep each account’s models and preferences. Choose **Cancel** to clean up your own data first in RedactLocal Settings. Starting the shared uninstaller directly from the installation folder shows an information message before the standard confirmation. Elevated and silent uninstallers always leave account data alone.
- **macOS, Linux AppImage and Debian packages** — Use the controls in Settings before removing the app or package. Removing the package alone keeps your downloads and preferences.
- **Linux from source** — Use the interactive uninstaller described below.

Upgrades and unattended removals keep downloads and preferences. Cleanup leaves your documents and unrelated files alone.

### Install from source on Linux

On an x86-64 Ubuntu or Debian desktop, run the installer from the repository root as your regular user.

```sh
./install.sh
```

The installer uses `sudo` only for APT. It installs missing build tools, desktop libraries, Tesseract, the English and Dutch OCR data and local word lists. If a suitable Rust toolchain is missing, it uses rustup to install stable Rust for your account, downloading the installer from [rustup.rs](https://rustup.rs/) if necessary. The first build needs internet access and may take several minutes.

Open **RedactLocal** from the applications menu. The installer copies the release binary, icon, uninstaller, licence files and privacy documentation into `~/.local/share/redactlocal/` and adds `~/.local/share/applications/redactlocal.desktop`. If you set `XDG_DATA_HOME`, it replaces `~/.local/share` in both paths. The installed app runs independently of the checkout and uses system OCR. Optional language models remain available through **Settings → Local models**.

### Update a Linux source installation from GitHub

Run this command in your RedactLocal Git checkout as your regular user.

```sh
./update.sh
```

The updater fetches `main` from the checkout’s `origin` remote, advances the local branch by fast-forward and runs the updated installer. It checks dependencies, builds the release and refreshes the installed app, icon and menu entry. Restart RedactLocal to use the new version. Preferences and downloaded models stay in place.

The updater requires a clean `main` branch and access to the GitHub repository. It stops if you have local changes, untracked files or local commits missing from the remote. If the build fails, the previous installation remains available. Run `./update.sh` again after fixing the problem. It runs the installer even if the source is already current.

Use `./update.sh --skip-deps` to skip APT and Rust setup. To build and install the local source without fetching changes from GitHub, use `./install.sh` or `./install.sh --skip-deps`.

### Uninstall a Linux source installation

Close the app and run the following command from the repository root.

```sh
./uninstall.sh
```

If you removed the checkout, run `"${XDG_DATA_HOME:-$HOME/.local/share}/redactlocal/uninstall.sh"` instead. Both commands remove the installed executable, icon, menu entry and uninstaller. In a terminal, choose whether to remove downloaded models and preferences, then confirm to proceed. Cancelling leaves the installation in place. Run `./uninstall.sh --silent` to skip the questions and keep both. Without a terminal or with an older installed binary, the script also keeps both. The source checkout, build files, Rust and shared system packages stay in place.

### Run from source on Linux

For development, install Rust 1.93 or later (tested with Rust 1.93.1) and run the following commands from the repository root. The file picker uses your desktop session’s portal.

```sh
sudo apt install build-essential pkg-config clang libclang-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev curl xdg-utils tesseract-ocr tesseract-ocr-nld tesseract-ocr-eng wdutch wbritish
./build.sh
./start.sh
```

The interface defaults to English. Choose **Nederlands** or **English** under **Settings → General → Language** (**Instellingen → Algemeen → Taal** in Dutch). The change takes effect immediately and the app remembers your choice. Detection and export labels stay the same.

Try `./start.sh --demo` with fictional data, or pass a file path to open a document directly.

### Open a file or paste text

- Click **Choose file**, press **Ctrl+O** or drag a single local PDF, DOCX or UTF-8 TXT file onto the window. Release it when **Drop to open** appears. PDFs and Word documents scan automatically. TXT files open in the text editor.
- On Linux, drag and drop uses X11 or XWayland. In a Wayland session without XWayland, use **Choose file**.
- Choose **Paste text** and click **Paste from clipboard**, right-click inside the editor and choose **Paste**, or use Ctrl+V (Cmd+V on macOS). The field grows with the text and scrolls for longer passages. Click **Scan text** or press **Ctrl+Enter** to scan.
- **Clear** empties the editor for another paste. **Back** discards the text and returns to the start screen. Both leave the clipboard and source files untouched.

### Review a Word document

Try the [Dutch sample form](tests/docs/RedactLocal-testformulier.docx) with fictional contact details. Check that both occurrences of `zoe.vandijk@example.org` are highlighted, including the one split across two text styles in the table. Use **Preview** to check the redactions and the layout before exporting.

Open a **.docx** file to review its pages, tables and pictures. RedactLocal uses [rdocx](https://github.com/tensorbee/rdocx) locally with embedded and bundled fonts. No office suite or online conversion service is required. Layout, page breaks and reading order can differ from Word. Check every page against the original. If the renderer cannot load the layout and readable text is available, the app opens a text-only review instead.

Use the same selection, drawing, search and handwriting tools as for PDFs. Pages without selectable text use OCR automatically. Enable Tesseract on pages with a text layer to scan images on mixed pages.

**Export PDF** saves the reviewed pages as an image-only PDF. This is the only file export for Word documents. It preserves the layout shown in the preview, including pictures and tables. RedactLocal applies black boxes or replacement labels directly to the page pixels. Text in the resulting PDF is no longer selectable or searchable.

**Copy** puts the redacted text from all pages on the clipboard, using the active highlights and selected output style. It omits images, OCR transcriptions and formatting. If the document has no selectable text, **Copy** is disabled.

**Edit text only** opens the original text without the page layout or highlights. Rescan after editing. In text-only review you can copy the redacted text. Reopen the original Word file to export a PDF.

Open unencrypted DOCX files up to 128 MB with up to 32 MB of selected XML. The layout renderer limits uncompressed data to 128 MB per part and 256 MB total. Save older .doc files as .docx first.

### Try a sample PDF

These five PDFs contain fictional data. Pick a document, download it from GitHub with **Download raw file** and open it in RedactLocal with **Choose file**.

| Sample | What to check |
| --- | --- |
| [Contact details (Dutch)](tests/pdfs/account-nl.pdf) | Is `noor@example.org` highlighted in both places? |
| [Account access (US English)](tests/pdfs/account-us.pdf) | Does the highlight include the entire email address, including `+desk`? |
| [Contract (Dutch)](tests/pdfs/contract-nl.pdf) | Are the names and email addresses covered on both pages? |
| [Bank transfer (English)](tests/pdfs/bank-form-en.pdf) | Are all groups of digits in the IBAN covered? |
| [Visit summary (English)](tests/pdfs/health-report-en.pdf) | Can you spot the patient ID and add a highlight if needed? |

Review each page and use **Select text** to add any missing highlights. Choose **Black boxes** and **Export**. Open the copy in a PDF viewer, check the covered areas and search for the original values to see if they still appear in the text layer.

## Review and correct highlights

Click a result in the sidebar to jump to its location in the text or PDF. Click a highlight in any PDF tool to select its row. The toolbar follows the selected highlight and switches to **Draw box**, **Select text** or **Handwriting**. You can then switch tools yourself. Hover over the small icon beside a category to see how the highlight was added and which reader supplied its text. The editor shows the same information.

Use **All types** to filter by origin, text, handwriting, drawn boxes or items needing review. Combine this with the category and text filters. The **All** and **None** links apply to the visible list. Filtering alone leaves export coverage unchanged.

| Control | Effect |
| --- | --- |
| Checkbox | Include or exclude this occurrence from redaction. |
| Eye | Uncheck all matching text values and add a **Keep visible** exception for this document. Click the crossed-out eye to remove the exception and check the matches again. Drawn boxes stay in place. |
| Pencil | Adjust the selected text or its category for a checked highlight. You can also double-click its value in the sidebar. |
| Trash or **Delete** | Remove the selected highlight after confirmation. For repeated text, choose **All highlights of this text** to remove the entire group. |

Group deletion includes unchecked highlights and all categories. It ignores case and extra whitespace. Delete hand-drawn boxes individually. Removing highlights can expose the original content in the exported copy. Use **Ctrl+Z** to undo and **Ctrl+Y** to redo.

Under **Settings**, choose detection categories, add custom terms under **Always redact** or manage exceptions under **Keep visible**. Custom terms take priority. Click **Done** to keep your corrections. **Rescan** replaces manual changes only after the new scan succeeds.

After changes, **New**, opening another file, **Rescan** and closing the window ask whether to cancel, discard or **Export first**. Cancelling or failing to export leaves the review open. Finish an open edit before exporting. A successful export records the current state for this warning. Undoing or redoing changes back to that state removes the warning. A redacted copy cannot restore the editable session.

### Find and highlight repeated text

Type in **Find or add text** in the right sidebar. Choose a **Category** for new highlights and optionally enable **Whole words only**. The live count includes existing highlights and matches outside the current category filter.

In pasted text, TXT files, Word documents and PDFs, matches appear in yellow. The current match has an orange outline and scrolls into view. These temporary colors disappear in **Preview** and never affect the copied or exported text.

- Use the sidebar arrows to move between matches throughout the document. With the search field focused, use **↑** or **Shift+Enter** to go back and **↓** or **Enter** to go forward.
- **+ This** highlights the orange match and jumps to the next unmarked match, wrapping around to the start of the document if needed. The search term, category and whole-word setting stay in place. Once all matches are covered, the last addition stays selected and the button reads **Highlighted**. The arrows still let you review every match.
- **+ All** highlights every match in the document. The button is disabled if there are no matches. **Ctrl+Z** undoes the entire action.
- Press **Esc** in the search field or click **×** to clear the search.

Search ignores case, extra spaces and line breaks. By default it also finds text inside words. With **Whole words only**, `Jan` matches `JAN,` but skips `Jansen` and `Jan2`. On scanned pages, search can only find text that optical character recognition (OCR) has already identified.

### Select and edit pasted text

After **Paste text → Scan text**, drag across a passage in **Review text**. Choose a **Category** in the sidebar and click **Add**. This also works for TXT files and Word documents in text-only review. To mark repeated text, enable **All occurrences** and optionally **Whole words only**.

Click any active highlight in the text to edit it. Drag across the desired passage in the main view or sidebar, or use the **Start** and **End** arrows. You can extend a selection across lines up to the next active highlight. The preview updates as you adjust it. Choose **Apply** to save or **Cancel** to discard your changes. To edit the original document instead, use **Edit text**.

### Adjust a PDF selection

Open the pencil editor and drag across the full passage you want to redact. To extend the selection, use the left arrow at **Start** or the right arrow at **End**. The opposite arrows shrink it. You can select across lines up to the next active text highlight or the page boundary. The PDF updates as you edit.

**Apply** changes only the current occurrence by default. **Cancel** or **Esc** keeps the previous highlight. **Restore original selection** is available when the original span does not overlap another active highlight.

To add missed text, choose **Select text** above the PDF, drag over the passage, review the selection in the sidebar, choose a **Category** and click **Add**. Selection works by character in a text layer and by word with OCR. If the drag starts outside recognized text, draw a rectangle to run local OCR on that area. Check the result before adding it.

When adding or editing a selection, enable **All occurrences** to highlight the same text throughout the document. The count includes the current selection. The same search rules apply, so select a complete word or phrase when using **Whole words only**. Matches share a category and replacement label. The app rechecks exact matches and preserves larger redacted areas. **Ctrl+Z** reverses the batch in one step.

### Cover a signature, photo or other area

Choose **Draw box** and drag over the entire area. Move the box or drag its bottom-right corner to resize it. The sidebar updates the associated text from the PDF text layer or prior OCR. If no text appears, click **OCR** next to the box to read that area locally.

The whole box stays covered until you use the pencil to apply a text selection. Check that the new selection covers everything you intend to remove. For a separate OCR crop or disconnected lines of text, the editor is limited to the text inside the box.

### Read handwriting in a PDF

On the home screen, **General** opens the language and category settings. **Local models** shows the PII models, Tesseract settings and handwriting mode. Select this card to manage all three.

Choose a profile in **Settings → Local models → Read handwriting**. The app remembers your choice. Existing installations start on **Balanced** and retain their reader and line detection settings.

| Profile | Local readers | When to use it |
| --- | --- | --- |
| Fast | [PP-OCRv6 Small](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx) (21 MB) | Quickly review many pages. Expect more transcription errors. |
| Balanced | PP-OCRv6 Medium (77 MB) | Everyday Dutch and English handwriting. |
| High accuracy | Medium plus [GLM-OCR Q8](https://huggingface.co/ggml-org/GLM-OCR-GGUF) and [llama.cpp](https://github.com/ggml-org/llama.cpp/releases/tag/b13759) (1.46 GB extra) | Compare a second reading of uncertain lines, numeric dates and Dutch postcodes. This can take considerably longer. |

Download the models shown for your profile. The GLM reader starts on demand and exits after the scan or manual selection. Packaged builds pass each cropped line through private pipes. Linux source installations use a private Unix socket. Both run offline. If unavailable, the first reading remains visible with a warning for fields requiring a second reading.

**Orange highlights** are marked for manual review. Use **Review handwriting** in the sidebar to jump to the next active case. Compare the reading with the PDF. For a conflicting full-field reading, you can choose the GLM suggestion or edit the value yourself. **Confirm** clears the warning and preserves the redaction area. Checked orange highlights are redacted during export even before confirmation.

All profiles flag uncertain readings, impossible or incomplete numeric dates and suspicious Dutch postcode formats. Dates use day/month/year or year/month/day. Recognized birth date labels also trigger plausibility checks for future dates or ages over roughly 125 years. Postcodes are checked for four digits starting with 1–9 and two letters. These checks cannot verify whether a valid date or address belongs to the right person.

For **automatic handwriting recognition**, enable the selected **PP-OCRv6** reader and **PP-OCRv6 · Line detection** under **Settings → Local models**. If the detector is missing, choose **Download** (10 MB) next to **Line detection**. The status changes from **Selection only** to **All pages + selection**. Open a PDF or rescan it. The detector checks every page, including forms with a text layer. It skips areas already covered by digital text and checks additional readings against the existing OCR. Dutch and English rules, custom terms and any enabled PII models apply to the recognized text. Matches appear as editable highlights and the new text is searchable. The interface language does not affect recognition.

Automatic scanning takes extra time. Disable **Line detection** to keep the manual tool only. **TrOCR** can assist PP-OCRv6 with English cursive. On its own, TrOCR is available for manual selections.

For **manual recognition**, choose **Handwriting** above the PDF and draw a tight box around one handwritten word or line. This works even if the automatic scan missed the writing or read it incorrectly. Check the suggestion in the sidebar, correct any mistakes, choose a category and click **Add**. Use the pencil to correct the transcription later.

For handwritten highlights, **All occurrences** searches the corrected transcription as you type. The count includes the current selection. Use **Whole words only** to keep “Jan” out of “Jansen”. Turn off **Include printed text** to restrict matches to handwriting readings. The source indicates how the text was read. A handwriting reader can also recognize print.

**Find similar spellings** lists possible OCR variations separately. Click a suggested spelling to preview the location, then check only those you want to include. Applying the batch preserves the individual readings and assigns the chosen category and label. Changing the query or search options clears these choices. Suggestions compare whole tokens, allowing one character edit for 5–11 characters and up to two for 12–64 characters, with a limit of eight words. Text that was never recognized cannot be found.

**The whole manually drawn box is redacted**, even if you shorten the text. Draw a smaller box if you only want to redact part of a line. The confirmed transcription becomes searchable in the current review. Searching cannot discover handwriting that has never been transcribed.

The app reads the selected area locally. It compares two line widths and ignores solid horizontal rules near the edges. For long words in block capitals, it can suggest a single visually similar letter using the bundled Dutch and English word lists (system lists in `/usr/share/dict` for Linux source installs). If both models are enabled, TrOCR can refine a less certain reading when the two readings closely agree. Click **Use original text** to restore the initial PP-OCRv6 reading if the suggestion is wrong.

Handwriting recognition can misread or invent words and digits. Check names and numbers carefully. If a line is hard to read, use **Draw box** to redact it without a transcription. Automatic highlights can cover adjacent words when there is no clear gap in the ink. Skewed or faint lines, tightly spaced fields and incorrect embedded text layers can cause misses. Check every page before sharing, even if there is no warning.

### Export a copy

Choose **Black boxes** or **Labels**, check **Preview** and click **Export**. RedactLocal writes to a temporary file and saves the copy when the operation finishes. Choose a new name if the destination already exists.

PDF replacement labels use a standard 10-point size and extend into blank space when available. They shrink only when space is limited. The label preview uses the same PDF drawing operations as export.

For pasted text, TXT files and Word documents, **Copy** puts the redacted text on the clipboard using the selected output style. A green check and **Copied!** confirm a successful write. On native Wayland without XWayland, **Copy sent** means the app submitted the request but could not verify the write.

**Check the exported document before sharing it.** PDF previews can differ between viewers. MuPDF removes content inside the marked areas. On OCR pages, matching part of a word can remove the whole word. For PDF inputs, attachments, metadata, form fields and other hidden information are not systematically removed.

![English text review with fictional contact details and numbered labels selected for export](docs/demo.png)

## How detection works

The [Rust detection engine](src/detect.rs) covers 28 categories. Its rules and name lists were adapted from an earlier Python implementation. The [rules](assets/rules.tsv) and [additional patterns](assets/extra.tsv) specify the category, capture group, priority and pattern. Priority determines the sort order and does not measure confidence.

- The scanner uses country-specific IBAN lengths, modulo 97, the Dutch BSN checksum, the Luhn algorithm and surrounding text to classify numbers. It intentionally flags some suspicious or invalid numbers for review.
- It merges overlapping spans, preserves UTF-8 offsets and searches the document for repeated names without rerunning every rule or model. The same category and value receive the same replacement label.
- Tesseract runs automatically on pages without a text layer. For pages that mix text and images, you can also enable Tesseract on all pages. The optional handwriting detector operates independently. Always review pages with warnings manually.
- Dutch and English rules run together. OCR uses `nld+eng`. The rules cover senders, chat names, email addresses containing apostrophes, employers and addresses with UK or Dutch postcodes. See the [independent text evaluation](evaluation/README.md) for results and limitations.

### Optional local models

**Settings → Local models** groups the controls by task.

| Task | What the controls do |
| --- | --- |
| Read printed text | Tesseract reads scanned PDFs. The checkbox extends recognition to pages with a text layer. The description updates to show which pages will be scanned. |
| Read handwriting | PP-OCRv6 reads handwritten lines. Its separate line detector finds them automatically on each page. TrOCR can help with English cursive. |
| Detect personal data | Piiranha adds matches such as addresses and account numbers. WikiNeural finds people and organizations. |

The two PII detection models take effect on the next scan. With both off, RedactLocal uses rules and name lists for detection. The handwriting tool is available immediately after enabling either handwriting model. ONNX Runtime runs the local models except GLM-OCR, which uses llama.cpp. Neither requires Python or spaCy.

- [Piiranha](https://huggingface.co/iiiorg/piiranha-v1-detect-personal-information) detects additional personal information, including names and parts of addresses. Its model card lists [CC BY-NC-ND 4.0](https://creativecommons.org/licenses/by-nc-nd/4.0/).
- [Babelscape’s WikiNeural](https://huggingface.co/Babelscape/wikineural-multilingual-ner) detects people and organizations. The app downloads [jdp8’s quantized ONNX version](https://huggingface.co/jdp8/wikineural-multilingual-ner) separately. The original model card lists [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/).

**Use Piiranha and WikiNeural only for noncommercial purposes under their respective terms.** Review the licence and choose **Download and enable** to activate the selected model as soon as the download is verified. Uncheck it to disable it. Your saved choices persist across restarts. The app works without either model.

Each model row links to its licence and pinned source. The downloaded Piiranha, WikiNeural and GLM-OCR conversions do not list separate licences. For these entries the interface identifies the terms of the base model. Read the [model notices](THIRD_PARTY_NOTICES.md#optional-model-downloads) before use. The project licence does not cover downloaded weights.

Automatic page scanning uses [PP-OCRv6 Small text detection](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_det_onnx) (10 MB) to locate lines. For Dutch and English handwriting, the app uses the recognition component of [PaddlePaddle PP-OCRv6 Medium](https://huggingface.co/PaddlePaddle/PP-OCRv6_medium_rec_onnx) (77 MB). For English cursive, it also supports [Microsoft TrOCR Small Handwritten](https://huggingface.co/microsoft/trocr-small-handwritten), fine-tuned on the IAM handwriting dataset. The optional [quantized ONNX version](https://huggingface.co/Xenova/trocr-small-handwritten) is about 68 MB plus the shared runtime.

To remove a model, click **Uninstall** beside it, check the path and confirm. The app disables the model, releases its session and deletes its files. Current highlights, other models and the shared ONNX Runtime stay in place. Use **Download** to reinstall it later.

### Preferences and model storage

**Settings → Local models → Storage management** shows the number of complete model downloads, the size of known files (including partial sets) and their location. **Open storage folder** opens the directory. **Remove all models** asks for confirmation and covers all handwriting profiles. The app verifies the files before deletion. Unexpected contents or linked model paths stop cleanup. Shared ONNX Runtime files and models in the launcher's fallback directory are excluded.

**Settings → General → Reset settings** restores English, the Balanced profile, rule-based detection, all categories and default OCR behavior. It clears saved language and model preferences. Downloads, existing highlights, custom terms and exceptions stay in place.

| Platform | Preferences | Optional models |
| --- | --- | --- |
| Linux | `~/.config/redactlocal/` | `~/.cache/redactlocal/` |
| Windows | `%LOCALAPPDATA%\RedactLocal\Config` | `%LOCALAPPDATA%\RedactLocal\Models` |
| macOS | `~/Library/Application Support/RedactLocal/` | `~/Library/Caches/RedactLocal/` |

An absolute `XDG_CONFIG_HOME` overrides the preferences parent directory. The `language` file stores the interface language. The `models` file stores the handwriting profile and lists enabled models and contains no search terms or document data. At startup, the app enables only models that are still installed.

The [model code](src/ai.rs) verifies downloads with SHA-256. The PII models use 256-token windows with a 48-token overlap and stay loaded for later scans. [Handwriting recognition](src/document/handwriting.rs) loads each ONNX model on first use and reuses it across scans. Uninstalling a model releases its cached session. When launched with `./start.sh`, the app also checks `.runtime` for each missing model. Setting `REDACTLOCAL_CACHE` limits the search to that directory.

## Building and publishing releases

The [release workflow](.github/workflows/release.yml) builds on four native GitHub runners. Use **Actions → Release RedactLocal → Run workflow** to test a revision. Choose **all** for a complete set of packages and checksums or a single platform to retest one build. Manual runs never publish a release, even when run against a tag.

Each build runs the Rust test suite and five OCR tests for PDFs and Word documents using the bundled Tesseract engine, loads ONNX Runtime, checks the GLM executable, then checks the packaged application again. Windows also tests unattended installation and removal. To test real model inference, select **Test all optional models** on a manual run. This downloads about 2.2 GB per runner into temporary storage. The test uses generated text and checks both PII models, TrOCR, both PP-OCRv6 readers, line detection and repeated GLM calls. Observe the noncommercial conditions for the two PII models. The test data and model cache stay out of release artifacts.

To prepare a release, update the version in `Cargo.toml` and the lockfile. Write a matching section in [CHANGELOG.md](CHANGELOG.md), for example `## v0.1.3`, with meaningful user-facing bullet points. Run the verification commands below. The preflight rejects missing, duplicate, empty and placeholder entries and checks the third-party inventory before the four platform builds start.

Push a reviewed `vX.Y.Z` tag matching the package version to publish. After the builds succeed, the workflow checks the five filenames, writes SHA-256 checksums, verifies the tag still points to the built revision and publishes the extracted changelog entry as the GitHub release body. The Updates tab displays it in its original language. Only the publish job receives write access.

For each release, use the matching GitHub tag to get the source and build scripts. Preserve the licence and attribution files when redistributing the app. Review any native libraries bundled by your build, including their source distribution requirements.

For a local Linux package build, install the [workflow dependencies](.github/workflows/release.yml), Python 3, CMake 3.22+ and Rust. Run `bash packaging/data.sh` followed by `python3 packaging/build.py linux-x64 0.1.3` from the repository root. Packages appear under `target/dist/`. The build verifies the pinned archives for ONNX Runtime, llama.cpp and the AppImage tool. On Intel Macs, the workflow builds Tesseract, Leptonica and libpng from verified sources to avoid rebuilding Homebrew’s full dependency tree. RedactLocal passes rendered PNG images to Tesseract on every platform. The Rust package build uses a separate Cargo directory by default to keep `./start.sh` usable.

## Verification

```sh
cargo test --release --locked
cargo clippy --locked --all-targets -- -D warnings
cargo fmt --check
./tests/install.sh
./tests/update.sh
python3 -m unittest discover -s tests -p test_release.py
python3 packaging/notices.py
python3 packaging/release_notes.py 0.1.3
```

The installer and updater tests use temporary directories and local substitutes for package management, Rust setup and compilation. The updater test uses two local Git repositories to check fast-forward updates, local changes, failed fetches and recovery after a failed build.

The first three optional tests require Tesseract, Piiranha or WikiNeural as appropriate. The last command checks export using the [sample PDFs](#try-a-sample-pdf). To try your own synthetic PDFs, point `REDACT_FIXTURES` to a folder outside the repository.

```sh
cargo test --release document::tests::ocr -- --ignored
cargo test --release ai::inference -- --ignored
cargo test --release ai::multilingual_names -- --ignored
REDACT_FIXTURES=tests/pdfs cargo test --release --locked document::tests::originals -- --ignored --nocapture
```

To test handwriting recognition and redaction, install TrOCR, save the [public example image](https://huggingface.co/datasets/Xenova/transformers.js-docs/resolve/main/handwriting.jpg) and run the following command. This single example checks the integration. It does not measure accuracy on your handwriting.

```sh
REDACT_HANDWRITING_SAMPLE=/path/to/handwriting.jpg cargo test --release handwriting_example -- --ignored
```

With both PII models, both handwriting readers and the line detector installed, run the following test to check automatic detection, editing and export on a mixed PDF using the same sample.

```sh
REDACT_HANDWRITING_SAMPLE=/path/to/handwriting.jpg cargo test --release automatic_handwriting_pdf -- --ignored
```

To check local samples with both handwriting models installed, set `REDACT_HANDWRITING_CASES` to a private JSON file containing an array of entries like `["/path/to/line.png", [10, 5, 400, 60], "Expected text"]`. Coordinates are left, top, right and bottom in pixels. Run `cargo test --release handwriting_cases -- --ignored`. The test embeds each image in an in-memory PDF, checks the selected rectangle and compares the reading without regard to case. Keep private samples outside version control.

The [original examples](tests/original.json), [additional cases](tests/extra.json), demo and screenshots use illustrative test data. Values that look like account numbers, credentials or identity numbers are detection examples. Never use real customer data in a test or issue.

In a historical test of these 28 short examples, Rust matched all 30 values and categories exactly. An earlier Python ruleset without spaCy or Piiranha matched 19 of 30. These development cases do not predict accuracy on unseen documents.

The PDF export test checks that the page count stays the same and that no highlighted value longer than four bytes remains in the text layer of its original page. A result of `remaining=0` does not tell you whether the detector missed anything. A separate automated test generates a synthetic scan, redacts an email address and runs OCR on the result.

An earlier local test found 291 highlights on 19 pages in five different reference PDFs. No highlighted values longer than four bytes remained in the text layer of their respective pages after export. Those reference PDFs are outside this repository.

## Licence and third-party components

RedactLocal is free software under the [GNU Affero General Public License, version 3 only](LICENSE) (AGPL-3.0-only). It comes without warranty. You may use, modify and redistribute it under those terms. Commercial use of RedactLocal itself is allowed. Optional models have separate terms.

Copyright © 2026 RedactLocal contributors.

The app uses eframe and egui for its interface and MuPDF for PDF processing. See [Third-party notices](THIRD_PARTY_NOTICES.md) and [licence texts](THIRD_PARTY_LICENSES.txt) for the locked dependencies, fonts and other components. Native packages include further notices under `resources/licenses` or `Contents/Resources/licenses` on macOS.
