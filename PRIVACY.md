# Privacy in RedactLocal

## What stays on your computer

RedactLocal processes PDFs, Word documents (.docx), page images, pasted text, search terms and corrections locally. The detector, Tesseract and optional models run on your computer. There is no RedactLocal account, analytics service, cloud OCR or automatic update check.

The app reads the file you choose and writes an export where you save it. Word documents are rendered in memory. The intermediate PDF can contain metadata and links. RedactLocal builds a new PDF from the redacted page pixels. The exported PDF contains no original Word package, source metadata or selectable text layer. Copying redacted Word text to the clipboard omits images and OCR transcriptions. Review the export, including headers, footers, pictures and any visible comments or revisions. Visible information that was missed or left unmarked can still be read.

Copying a result places text on the system clipboard. Clipboard history, file previews, backups and cloud-synced folders follow your operating system's settings. Local processing cannot prevent them from retaining a copy.

App preferences store the interface language, handwriting profile and enabled models. Search terms, custom terms and document text are not saved in these preferences. Models are cached for reuse. OCR helpers can use temporary directories and local interprocess communication. Closing the app normally releases those resources. A crash can leave temporary files. Removing models or settings does not securely erase documents or exports.

| Platform | Preferences | Downloaded models |
| --- | --- | --- |
| Linux | `~/.config/redactlocal/` | `~/.cache/redactlocal/` |
| macOS | `~/Library/Application Support/RedactLocal/` | `~/Library/Caches/RedactLocal/` |
| Windows | `%LOCALAPPDATA%\RedactLocal\Config` | `%LOCALAPPDATA%\RedactLocal\Models` |

These are default locations. Environment overrides can change them. See **Settings → Local models → Storage management** for the current model location and removal controls. **Settings → General → Reset settings** resets preferences. Uninstalling normally preserves both.

## When the app goes online

- **Download** requests the selected model from Hugging Face and its file hosts. Source installations may also retrieve supporting software from GitHub. Downloads use pinned files and SHA-256 checks.
- **Check for updates** asks the GitHub API for the latest public release. The app keeps the result for this session. Release notes render as text, without loading linked images.
- **View releases**, source and licence links open in your browser. The browser may use your existing login. The Windows installer can offer to open Microsoft's runtime download if a prerequisite is missing.
- Building, installing from source or running `update.sh` can contact package registries, GitHub and operating system package servers.

These services can see connection metadata such as your IP address and the requested resource. RedactLocal does not attach document content or file names to model or update requests.

## Before sharing

Inspect every page and the exported file. Check for missed handwriting, metadata, comments, attachments, form fields and other hidden data. RedactLocal does not guarantee anonymisation. Use synthetic data for reports and screenshots. See the [security policy](SECURITY.md) for private reporting.
