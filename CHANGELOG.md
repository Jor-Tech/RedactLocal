# RedactLocal changelog

## Unreleased

## v0.1.3

### Word documents

- Open a DOCX file locally without installing an office suite. Review text, tables and pictures with the same selection, search and OCR tools you use for PDFs.
- Choose **Export PDF** to keep the layout shown in the preview. RedactLocal builds a new PDF from the redacted page images. The exported text is no longer selectable or searchable. Check every page against the original because fonts and page breaks can differ from Word.
- Use **Copy** to copy redacted Word text from all pages. Images, formatting and OCR transcriptions are omitted. If the page layout cannot be loaded, you can still review and copy any readable text.

### Other improvements

- Paste text with **Paste from clipboard** or right-click in the text editor and choose **Paste**.
- Replacement labels use a consistent size where space allows. Preview and export use the same label placement.
- **Download and enable** activates Piiranha and WikiNeural individually after each download is verified. Both models remain limited to noncommercial use.
- Try the fictional Dutch Word form and five Dutch and English sample PDFs linked in the README.

### Building from source

- Building RedactLocal now requires Rust 1.93 or later. The Linux installer checks this automatically.

## v0.1.2

### Added

- Open **Settings → Updates** to check GitHub for a new stable release, read the release notes or open the download page. The app only checks when you ask.
- View licence terms and the download source beside each local model. Piiranha and WikiNeural require noncommercial use and stay off after download until you enable them.

### Improved

- Switch between settings tabs without moving the window or the Done button. Long lists and release notes scroll independently.
- Windows now shows uninstall guidance for the selected installation scope. A shared uninstall keeps each user's settings and models.
- Installers include the RedactLocal licence and a searchable inventory of third-party notices.

### Fixed

- Opening the model storage folder on Windows now takes you to the actual Models folder in File Explorer.

### Installation

- Windows requires the Microsoft Visual C++ v14 x64 runtime. If it is missing, Setup directs you to Microsoft's installer. Existing models and preferences remain on your device.
