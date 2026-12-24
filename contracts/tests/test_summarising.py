"""summarising/v1's `--format` (D129): a format a person made, its sections and their `about` in the person's
own words, written as minutes/v5; the six structures and no structure as before. What a schema cannot say
is the page's: the ids each once, `actions` one of them, the two options never together.

And its `--names` (D252): a name proposed for a voice, with the line of the transcript it was read in."""

import copy
import json
import sys
from pathlib import Path

CONTRACTS = Path(__file__).parent.parent
sys.path.insert(0, str(CONTRACTS / "scripts"))
import compat

PAGE = (CONTRACTS / "summarising" / "v1" / "README.md").read_text(encoding="utf-8")
EVENT = json.loads((CONTRACTS / "summarising/v1/event.schema.json").read_text(encoding="utf-8"))
FLAT = " ".join(PAGE.split())


def test_a_format_a_person_made_is_read_from_a_file_and_written_as_minutes_v5():
    bullet = FLAT.split("**Minutes in a format a person made** (D129)", 1)[1].split(" - **", 1)[0]
    assert "`--format <file>`" in bullet
    assert "`format.schema.json`" in bullet
    assert "writes `minutes/v5`" in bullet
    assert "each `about` as the person wrote them, in their language" in bullet


def test_a_format_it_cannot_read_is_a_wrong_argument_and_nothing_is_written():
    bullet = FLAT.split("**Minutes in a format a person made** (D129)", 1)[1].split(" - **", 1)[0]
    for wrong in (
        "with `--structure`",
        "a file it cannot read",
        "not the schema's",
        "an `id` twice",
        "`actions` that names no section",
    ):
        assert wrong in bullet, wrong
    assert "is a wrong argument: nothing is written" in bullet


def test_the_six_structures_and_no_structure_are_as_before():
    assert "Without `--structure`, it writes `minutes/v4` as before" in FLAT
    assert "A name it does not know is a wrong argument" in FLAT
    assert "The six structures keep their names: a format never takes one" in FLAT


def proposed():
    return next(kind for kind in EVENT["oneOf"] if kind["properties"]["event"].get("const") == "proposed")


def test_the_page_says_how_names_are_asked_for_and_what_is_answered():
    bullet = FLAT.split("**Names proposed** (D252)", 1)[1].split(" - **", 1)[0]
    assert "`kitokey-summary --names <session-folder> --provider <address> --model <name>`" in bullet
    assert "It writes nothing in the folder" in bullet
    assert "of this computer: any other is refused as `settings.invalid`, and nothing is sent" in bullet
    assert "A voice `speakers.json` names is not asked about" in bullet
    row = next(line for line in PAGE.splitlines() if line.startswith("| `proposed` |"))
    assert "a voice that nothing names is absent" in row
    assert "the line holds the name" in row


def test_the_page_shows_a_name_with_its_line_and_no_name_at_all():
    lines = [json.loads(line) for line in PAGE.splitlines() if line.startswith('{"event":"proposed"')]
    assert any(line["voices"] for line in lines) and any(line["voices"] == {} for line in lines)


def test_a_name_proposed_is_one_speakers_json_takes_as_it_is():
    speakers = json.loads((CONTRACTS / "session-audio/v3/speakers.schema.json").read_text(encoding="utf-8"))
    typed, offered = speakers["properties"]["voices"], proposed()["properties"]["voices"]
    assert offered["propertyNames"] == typed["propertyNames"]
    name = {
        key: value
        for key, value in offered["additionalProperties"]["properties"]["name"].items()
        if key != "description"
    }
    assert name == typed["additionalProperties"]


def test_the_names_proposed_are_an_addition_alone(tmp_path):
    """The version without them, as consumers were written for, against the one with them, both ways."""
    before = copy.deepcopy(EVENT)
    before["oneOf"].remove(proposed())
    before["oneOf"][-1]["properties"]["event"]["not"]["enum"].remove("proposed")
    for name, schema in (("before", before), ("after", EVENT)):
        (tmp_path / f"{name}.schema.json").write_text(json.dumps(schema))
    assert compat.judged(tmp_path / "before.schema.json", tmp_path / "after.schema.json") is None
    assert compat.judged(tmp_path / "after.schema.json", tmp_path / "before.schema.json") is not None
