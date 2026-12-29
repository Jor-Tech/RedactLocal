"""Evaluate the full text pipelines against a pinned, independently labelled split."""
import hashlib
import json
import os
import subprocess
import sys
import tempfile
from collections import Counter, defaultdict
from pathlib import Path

import pyarrow.parquet as pq


DIGESTS = {
    "test": "578ce3d52b621dec093be0e685d85183ffa7f238756f3d59b4aa18a865ab0919",
    "validation": "447da873078dae51b6685c23c6d8a2a1d8375ffc923267108efed216eaaa6b1a",
}


def records(path):
    if hashlib.sha256(path.read_bytes()).hexdigest() != DIGESTS.get(path.stem):
        raise ValueError(f"Expected a pinned validation.parquet or test.parquet file: {path}")
    for row in pq.read_table(path).to_pylist():
        if row["lang"] not in ("nl", "en"):
            continue
        text = row["text"]
        offsets = []
        end = 0
        for word in row["tokenized_text"]:
            start = text.index(word, end)
            assert not text[end:start].strip()
            end = start + len(word)
            offsets.append((start, end))
        assert not text[end:].strip()
        gold = [(offsets[e["start"]][0], offsets[e["end"]][1], e["label"])
                for e in row["ner"]]
        yield row["lang"], text, gold


def rust_engines(texts, models):
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        (root / "input.json").write_text(json.dumps(texts))
        env = dict(os.environ, REDACT_EVAL=folder)
        env.pop("REDACT_EVAL_MODELS", None)
        if models:
            env["REDACT_EVAL_MODELS"] = "1"
        subprocess.run(["cargo", "test", "--release", "--locked", "--offline",
                        "benchmark::corpus", "--", "--ignored", "--nocapture"],
                       env=env, check=True)
        for key in (("rules", "wiki", "piiranha", "hybrid") if models else ("rules",)):
            yield key, json.loads((root / (key + ".json")).read_text())


def score(rows, predictions, debug=False):
    totals = defaultdict(Counter)
    for (lang, text, gold), spans in zip(rows, predictions, strict=True):
        def chars(a, b):
            assert 0 <= a < b <= len(text)
            return {i for i in range(a, b) if not text[i].isspace()}

        hidden = set().union(*(chars(a, b) for a, b in spans))
        labelled = set()
        c = totals[lang]
        c["documents"] += 1
        for a, b, label in gold:
            entity = chars(a, b)
            assert entity
            labelled.update(entity)
            full = entity <= hidden
            c["total"] += 1
            c["full"] += full
            c["total " + label] += 1
            c["full " + label] += full
            if debug and not full:
                print(lang, label, repr(text[max(0, a-12):b+10]))
        c["hidden"] += len(hidden)
        c["labelled"] += len(labelled)
        c["matched"] += len(labelled & hidden)
    for lang, c in sorted(totals.items()):
        print(lang, c)
        print(f"Full entities {c['full']/c['total']:.2%}, "
              f"character precision {c['matched']/c['hidden']:.2%}, "
              f"character recall {c['matched']/c['labelled']:.2%}")


if __name__ == "__main__":
    path = Path(sys.argv[1])
    dataset = list(records(path))
    if path.stem == "test":
        validation = {s for _, s, _ in records(path.with_name("validation.parquet"))}
        dataset = [row for row in dataset if row[1] not in validation]
        assert len(dataset) == len(set(row[1] for row in dataset)) == 228
    docs = [s for _, s, _ in dataset]
    for engine, output in rust_engines(docs, "--models" in sys.argv):
        print(engine)
        score(dataset, output, "--debug" in sys.argv and Path(sys.argv[1]).stem == "validation")
