# Contributing to RedactLocal

Start with the [Linux development instructions](README.md#run-from-source-on-linux). Use a topic branch and keep changes focused. Contributions to RedactLocal are licensed under AGPL-3.0-only. Submit only material you have the right to contribute. Keep existing third-party notices.

## Reproduce safely

Use invented names, example.org addresses and synthetic documents. Keep real files in a private folder outside the repository. Never attach a real document to an issue or pull request. Inspect images and metadata before sharing. Use [private reporting](SECURITY.md) for security issues.

## Before opening a pull request

- Run the commands in [Verification](README.md#verification). Exercise both Dutch and English UI text. Test the smallest supported window and the relevant PDF or paste workflow.
- Include a regression test for bug fixes. For detection changes describe false positives and missed matches. Keep holdout examples separate from tuning data. See [the evaluation guide](evaluation/README.md).
- Add a user-facing bullet under `## Unreleased` in [CHANGELOG.md](CHANGELOG.md). Use a new section if needed. Maintainers move reviewed bullets to one `## vX.Y.Z` section before tagging.
- Review new dependencies and their distribution terms. Run `cargo fetch --locked` and `python3 packaging/notices.py --write`, then review both generated files. For model changes verify the precise revision, model card, conversion rights and checksum. Keep model weights outside Git and installers.
- Describe changes and tests in the pull request. Use English for project documentation.

## Release checklist

Check the licence inventory and required notices on every target. Verify that the tagged source and build instructions match the packages. Review corresponding source requirements for native dependencies, including OCR libraries. Test the Windows prerequisite and both uninstall scopes. Check that private vulnerability reporting is enabled before announcing a public release. See [the release workflow](README.md#building-and-publishing-releases).
