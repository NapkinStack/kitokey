"""The list of the models Kitokey offers, as another module reads it (D266): `models-list/v1`, held by the file
itself, which the shell provides and which this test reads — the one place outside `contracts/` it opens."""

import json
from pathlib import Path
from urllib.parse import urlsplit

import jsonschema

CONTRACTS = Path(__file__).parent.parent
VERSION = CONTRACTS / "models-list/v1"
SCHEMA = json.loads((VERSION / "models.schema.json").read_text(encoding="utf-8"))
READS = jsonschema.Draft202012Validator(SCHEMA)
ADDRESS = json.loads((VERSION / "address.json").read_text(encoding="utf-8"))
# https://raw.githubusercontent.com/<owner>/<repository>/<branch>/<the file, from the repository's root>
SERVED = urlsplit(ADDRESS["address"]).path.split("/", 4)
LIST = CONTRACTS.parent / SERVED[4]


def test_the_address_is_the_list_on_main_and_its_signature_is_beside_it():
    assert set(ADDRESS) == {"address"}
    parts = urlsplit(ADDRESS["address"])
    assert (parts.scheme, parts.netloc, parts.query, parts.fragment) == ("https", "raw.githubusercontent.com", "", "")
    assert SERVED[1:4] == ["NapkinStack", "kitokey", "main"]
    assert LIST.is_file()
    assert LIST.with_name(LIST.name + ".minisig").is_file()


def test_the_list_in_the_repository_is_what_the_version_says():
    assert [error.message for error in READS.iter_errors(json.loads(LIST.read_text(encoding="utf-8")))] == []


def test_the_version_says_where_every_name_of_the_list_is():
    """Every `address` and every `id` the list holds is at a place the version names: a consumer that reads
    those places misses no model."""
    listed = json.loads(LIST.read_text(encoding="utf-8"))
    named = [entry["address"] for entry in listed["whisper"] + listed["llm"]]
    named += [voices[file]["address"] for voices in listed["voices"] for file in ("segmentation", "embedding")]
    named += [model["id"] for models in listed["services"].values() for model in models]
    held = []
    json.loads(
        LIST.read_text(encoding="utf-8"),
        object_pairs_hook=lambda pairs: held.extend(value for name, value in pairs if name in ("address", "id")),
    )
    assert sorted(held) == sorted(named) and named


def test_the_page_shows_the_example_and_the_address():
    page = (VERSION / "README.md").read_text(encoding="utf-8")
    example = json.loads((VERSION / "examples/models.json").read_text(encoding="utf-8"))
    assert "$schema" not in example and READS.is_valid(example)
    assert example in [json.loads(line) for line in page.splitlines() if line.startswith("{")]
    assert ADDRESS["address"] not in page, "the address is written once, in address.json"
