# Independent evaluation of text detection

These results are a historical comparison. The earlier Python implementation used spaCy with `xx_ent_wiki_sm` and Piiranha disabled. The [Rust benchmark](../src/benchmark.rs) runs the desktop scanner with all categories enabled and no custom terms or exceptions. Each optional model runs alongside the Rust rules.

## Test results

A repeat run with the v0.1.2 rules alone fully covered 620 of 703 labelled items in Dutch and 897 of 1,026 in English. This matches the updated rules row below. The other configurations are historical measurements.

The initial Rust version predates the rule changes described below. The original Python and early Rust baselines are historical records. The included script evaluates the current Rust code. Character precision and recall combine both languages.

| Scanner | Full coverage (NL) | Full coverage (EN) | Full coverage (overall) | Character precision | Character recall |
|---|---:|---:|---:|---:|---:|
| Python + spaCy | 75.8% | 70.0% | 1251/1729 (72.4%) | 70.0% | 81.6% |
| Initial Rust version | 57.5% | 57.8% | 997/1729 (57.7%) | 83.4% | 63.1% |
| Initial Rust version + Piiranha | 59.6% | 59.2% | 1026/1729 (59.3%) | 84.3% | 69.5% |
| Updated Rust rules | 88.2% | 87.4% | 1517/1729 (87.7%) | 87.8% | 91.0% |
| Rules + Piiranha | 88.9% | 88.0% | 1528/1729 (88.4%) | 87.5% | 91.8% |
| Rules + WikiNeural | 91.0% | 89.9% | 1562/1729 (90.3%) | 87.3% | 94.8% |
| Rules + both models | 91.7% | 90.1% | 1569/1729 (90.7%) | 87.0% | 95.2% |

### Fully covered items by category

| Category | Labeled | Python + spaCy | Rules | Rules + Piiranha | Rules + WikiNeural | Rules + both |
|---|---:|---:|---:|---:|---:|---:|
| Person | 651 | 462 | 545 | 551 | 579 | 581 |
| Organization | 166 | 71 | 102 | 102 | 113 | 113 |
| Address | 202 | 85 | 201 | 201 | 201 | 201 |
| Email | 354 | 283 | 314 | 319 | 314 | 319 |
| Phone | 206 | 205 | 205 | 205 | 205 | 205 |
| Date of birth | 89 | 89 | 89 | 89 | 89 | 89 |
| IBAN | 61 | 56 | 61 | 61 | 61 | 61 |

The updated rules accounted for the largest improvement. Adding WikiNeural fully covered 34 more names and 11 more organizations. Adding Piiranha alongside WikiNeural covered two more names and five more email addresses. For noncommercial use where names matter, start with the rules and WikiNeural. Even with both models enabled, 160 items remained partly or fully visible. Pay particular attention to names and organizations during review. The scanner missed full coverage for 70 names and 53 organizations.

These results apply to the scanner configurations and text types tested. A direct comparison of spaCy and WikiNeural would require identical preprocessing and rules. Future independent evaluations should include other sources and document types.

## Method

We used [Nobody PII Synthetic](https://huggingface.co/datasets/naeyn/nobody-pii-synth-de/tree/f78fcbcad638f5e7f69bfe55a8ebd508e32c3731), a third-party dataset. We examined 225 Dutch and English validation texts to identify missed patterns and refine the rules. Of the 229 Dutch and English test texts, we excluded one exact duplicate of a validation text. The final set contained 102 Dutch and 126 English texts with 1,729 labeled items across seven categories.

- **Full coverage** measures the share of labeled items for which the proposed highlights cover every non-whitespace character. A single visible character counts as a miss. Multiple highlights may cover one item together. The predicted category need not match the label.
- **Character precision** measures the share of highlighted characters that carry a label. **Character recall** measures the share of labeled characters covered by highlights. Both metrics ignore whitespace and count overlapping characters only once.
- Organizations count toward the scores. RedactLocal detects more categories than the dataset labels. Highlighting amounts, ordinary dates and references can reduce character precision even when users want to redact them.
- The synthetic texts reuse templates. Some Dutch and English examples include German headers. We used the language labels provided by the dataset and did not check for overlap with model training data. This evaluation covers seven categories and excludes OCR, PDF export and category accuracy. Always review documents manually.

## Evaluate the current version

Run from the repository root with Rust, curl and uv installed. The default benchmark uses the built-in rules only. It needs no external Python project, spaCy model or PII model. The two public data files must be kept together so the test can remove validation duplicates.

```sh
cargo fetch --locked
uv venv --python 3.12 target/bench
uv pip install --python target/bench/bin/python 'pyarrow==26.0.1'
base=https://huggingface.co/datasets/naeyn/nobody-pii-synth-de/resolve/f78fcbcad638f5e7f69bfe55a8ebd508e32c3731/data
curl -fsSL "$base/validation.parquet" -o target/validation.parquet
curl -fsSL "$base/test.parquet" -o target/test.parquet
target/bench/bin/python evaluation/compare.py target/validation.parquet
target/bench/bin/python evaluation/compare.py target/test.parquet
```

For the additional model comparisons, review the [terms](../THIRD_PARTY_NOTICES.md#optional-model-downloads), install both optional PII models and append `--models` to the last two commands. Use the same model cache as the app. The benchmark explicitly selects models for this run independently of your saved UI choices.

The benchmark sends only texts to Rust via a local temporary directory. The script compares the returned offsets against the held-out labels. Use `--debug` on validation data only. Keep the dataset, models and test environment outside version control.
