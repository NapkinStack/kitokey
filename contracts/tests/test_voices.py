"""The voices a step tells apart (D198, ADR-0023): `voices/v1`'s `voices.json`, its page in the form of
`transcript/v1`'s, and its three example files, each valid. What it refuses is in test_schemas.py."""

import json
from pathlib import Path

import jsonschema

CONTRACTS = Path(__file__).parent.parent
VERSION = CONTRACTS / "voices/v1"
PAGE = (VERSION / "README.md").read_text(encoding="utf-8")


def flat(text):
    return " ".join(text.split())


def test_the_version_holds_its_schema_its_page_and_three_examples_each_valid():
    reads = jsonschema.Draft202012Validator(json.loads((VERSION / "voices.schema.json").read_text(encoding="utf-8")))
    examples = sorted(path.name for path in (VERSION / "examples").glob("*.json"))
    assert examples == ["number-kept.json", "one-voice.json", "told.json"]
    for name in examples:
        example = json.loads((VERSION / "examples" / name).read_text(encoding="utf-8"))
        assert "$schema" not in example, name
        assert reads.is_valid(example), name
        # Each one is the one its page shows.
        assert json.dumps(example, ensure_ascii=False) in [
            json.dumps(json.loads(line), ensure_ascii=False) for line in PAGE.splitlines() if line.startswith("{")
        ], name


def test_the_examples_are_the_three_states_of_one_file():
    told = json.loads((VERSION / "examples/told.json").read_text(encoding="utf-8"))
    one = json.loads((VERSION / "examples/one-voice.json").read_text(encoding="utf-8"))
    kept = json.loads((VERSION / "examples/number-kept.json").read_text(encoding="utf-8"))
    assert told["hint"] >= 2 and told["told"] and {"engine", "model", "made", "aligned_on"} <= set(told)
    assert {segment["track"] for segment in told["told"]} == {"remote"}
    assert one["hint"] == 1 and one["told"] == [] and "engine" not in one
    assert set(kept) == {"contract", "hint"}


def test_the_page_says_what_the_schema_cannot():
    page = flat(PAGE)
    for heading in ("## What it carries", "## What it never does", "## Examples", "**Legend**", "**For a machine**"):
        assert heading in PAGE, heading
    assert "A segment is known by its `start` on `remote`" in page
    assert "A file made on another transcript is not read." in page
    assert "a `given` voice in `transcript.jsonl` first, a person's word; then this file, when `aligned_on` is" in page
    assert "It never names a segment of `local`" in page
    assert "It never writes or keeps a voice's embedding" in page
    assert "It never starts with `#`" in page
    assert "the voice's number, `1`, `2`…, counted in the order the voices first speak" in page
