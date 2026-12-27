"""Every schema a contract holds: that it is one, that the comparator decides its own
harmless changes and refuses its breaks, and that it says what its page says."""

import copy
import json
import re
import sys
from pathlib import Path

import jsonschema
import pytest

CONTRACTS = Path(__file__).parent.parent
sys.path.insert(0, str(CONTRACTS / "scripts"))
import compat

SCHEMAS = sorted(CONTRACTS.glob("*/v*/*.schema.json"))
NAMES = [path.relative_to(CONTRACTS).as_posix() for path in SCHEMAS]


def objects(schema, at=()):
    """Every object a schema describes, with where it is: each kind of a union, and the objects inside."""
    if isinstance(schema, dict):
        if schema.get("type") == "object" and "properties" in schema:
            yield at
        for key, value in schema.items():
            yield from objects(value, (*at, key))
    elif isinstance(schema, list):
        for number, value in enumerate(schema):
            yield from objects(value, (*at, number))


def places(schema, wanted, at=()):
    """Where in a schema something is said that `wanted` recognises."""
    if isinstance(schema, dict):
        if wanted(schema):
            yield at
        for key, value in schema.items():
            yield from places(value, wanted, (*at, key))
    elif isinstance(schema, list):
        for number, value in enumerate(schema):
            yield from places(value, wanted, (*at, number))


def within(schema, at):
    for step in at:
        schema = schema[step]
    return schema


def verdict(tmp_path, merged, changed):
    """What the module's comparator says of a change: nothing when it is compatible."""
    for name, schema in (("merged", merged), ("changed", changed)):
        (tmp_path / f"{name}.schema.json").write_text(json.dumps(schema))
    return compat.judged(tmp_path / "merged.schema.json", tmp_path / "changed.schema.json")


def tells(schema, at):
    """Whether an object is told from the others of its union by a constant, as the rule asks."""
    return any("const" in within(schema, at)["properties"][name] for name in within(schema, at).get("required", []))


@pytest.mark.parametrize("path", SCHEMAS, ids=NAMES)
def test_a_schema_is_one_and_the_comparator_decides_its_harmless_changes(path, tmp_path):
    schema = json.loads(path.read_text())
    jsonschema.Draft202012Validator.check_schema(schema)
    assert verdict(tmp_path, schema, schema) is None
    harmless = {}
    for at in objects(schema):
        added, required = copy.deepcopy(schema), copy.deepcopy(schema)
        within(added, at)["properties"]["added_later"] = {"type": "string"}
        within(required, at)["properties"]["added_later"] = {"type": "number"}
        within(required, at).setdefault("required", []).append("added_later")
        harmless |= {f"a field added at {at}": added, f"a field added and required at {at}": required}
    for name, values in schema.get("$defs", {}).items():
        if len(values.get("enum", [])) > 1:
            fewer = copy.deepcopy(schema)
            fewer["$defs"][name]["enum"].pop()
            harmless[f"a value of {name} no longer written"] = fewer
    for number in range(len(schema.get("oneOf", [])) - 1):
        fewer = copy.deepcopy(schema)
        fewer["oneOf"].pop(number)
        harmless[f"kind {number} no longer written"] = fewer
    # Where a schema leaves room for kinds it does not name, a kind added is one of those, named.
    for number, kind in enumerate(schema.get("oneOf", [])):
        for name, said in kind["properties"].items():
            if "enum" in said.get("not", {}):
                more = copy.deepcopy(schema)
                more["oneOf"][number]["properties"][name]["not"]["enum"].append("added later")
                more["oneOf"].insert(
                    0, {"type": "object", "properties": {name: {"const": "added later"}}, "required": [name]}
                )
                harmless["a kind added"] = more
    refused = {what: why for what, changed in harmless.items() if (why := verdict(tmp_path, schema, changed))}
    # At least one object walked, two changes made of it: a schema the walk found nothing in fails here.
    assert len(harmless) >= 2 and not refused, refused


@pytest.mark.parametrize("path", SCHEMAS, ids=NAMES)
def test_the_comparator_refuses_a_schemas_breaks_wherever_they_are(path, tmp_path):
    schema = json.loads(path.read_text())
    breaks = {}
    for at in objects(schema):
        for name in [
            name
            for name in within(schema, at).get("required", [])
            if "const" not in within(schema, at)["properties"][name]
        ]:
            optional, retyped = copy.deepcopy(schema), copy.deepcopy(schema)
            within(optional, at)["required"].remove(name)
            within(retyped, at)["properties"][name] = {"type": "boolean"}
            breaks |= {f"{name} no longer required at {at}": optional, f"{name} of another type at {at}": retyped}
        for name, said in within(schema, at)["properties"].items():
            if "const" in said:
                loosened = copy.deepcopy(schema)
                within(loosened, at)["properties"][name] = {"type": "string"}
                breaks[f"{name} no longer fixed at {at}"] = loosened
    for name, values in schema.get("$defs", {}).items():
        wider = copy.deepcopy(schema)
        wider["$defs"][name] = {"enum": [*values["enum"], "another"]} if "enum" in values else {}
        breaks[f"{name} allowed more"] = wider
    # A bound taken away, one at a time, and a list of types allowed one more.
    for at in places(schema, lambda said: isinstance(said, dict) and "oneOf" not in said):
        for bound in ("minimum", "minLength", "minItems", "minProperties", "items", "anyOf", "not"):
            if bound in within(schema, at):
                unbounded = copy.deepcopy(schema)
                within(unbounded, at).pop(bound)
                breaks[f"{bound} removed at {at}"] = unbounded
        if isinstance(within(schema, at).get("type"), list):
            wider = copy.deepcopy(schema)
            within(wider, at)["type"] = [*within(schema, at)["type"], "boolean"]
            breaks[f"a type allowed more at {at}"] = wider
    breaks = {what: changed for what, changed in breaks.items() if changed != schema}
    let_through = [what for what, changed in breaks.items() if verdict(tmp_path, schema, changed) is None]
    assert len(breaks) > 5 and not let_through, let_through


# The fields a page says may be absent: `stopped`, while a session is recording; a segment's
# `track` and `voice`, in a transcript written before they were; a `silent`'s `nothing`, said by
# a capture that knows it (#361); a `device`'s `headset`, said by a capture that listens (D88); a
# `complete`'s `made`, in a transcript written before it was (D93); its `made_in`, `cost` and
# `currency`, said only when the producer knows them (D97); its `ran_on`, said when the engine said
# where it ran (D185); a `failed`'s `retry_after`, said when the
# destination said it (posting/v1); a segment's `given`, when a person gave its voice (#1244); a format's
# `actions`, absent when it has none (summarising/v1, D129) — posting's payload's `actions` stays required by
# its own refused example.
OPTIONAL = {
    "actions",
    "stopped",
    "track",
    "voice",
    "nothing",
    "headset",
    "made",
    "made_in",
    "cost",
    "currency",
    "ran_on",
    "retry_after",
    "given",
}
SHOWN_AS_LINES = {
    "transcript/v1/line.schema.json",
    "recording/v1/event.schema.json",
    "summarising/v1/event.schema.json",
    "exporting/v1/event.schema.json",
    "posting/v1/event.schema.json",
}
EXAMPLES = {
    "transcript/v1/line.schema.json": (
        [
            {
                "type": "header",
                "contract": "transcript/v1",
                "engine": "whisper.cpp",
                "model": "large-v3-turbo",
                "language": "fr",
                "context": "Quatre personnes.",
            },
            {
                "type": "header",
                "contract": "transcript/v1",
                "engine": "whisper.cpp",
                "model": "large-v3-turbo",
                "language": None,
                "context": None,
            },
            {
                "type": "segment",
                "speaker": "others",
                "start": 0.0,
                "end": 3.2,
                "text": "Du coup j'ai besoin que l'on confirme la date.",
            },
            {
                "type": "segment",
                "speaker": "me",
                "track": "local",
                "voice": None,
                "start": 3.4,
                "end": 5.1,
                "text": "Première semaine de juin, je pense.",
            },
            {
                "type": "segment",
                "speaker": "others",
                "track": "remote",
                "voice": "2",
                "start": 6.0,
                "end": 7.0,
                "text": "x",
            },
            {"type": "segment", "speaker": "me", "start": 7.0, "end": 8.0, "text": "Written before the track."},
            {
                "type": "segment",
                "speaker": "others",
                "track": "remote",
                "voice": "#3",
                "given": "2026-11-26T10:02:00+01:00",
                "start": 8.0,
                "end": 9.0,
                "text": "A voice a person gave.",
            },
            {"type": "covered", "speaker": "me", "until": 30.0},
            {"type": "complete", "duration": 1912.4},
            {"type": "complete", "duration": 1912.4, "made": "2026-11-13T09:42:10+01:00"},
            {"type": "complete", "duration": 1912.4, "made": "2026-11-13T09:42:10+01:00", "made_in": 40.2},
            {"type": "complete", "duration": 1912.4, "made_in": 0, "cost": 0.0021, "currency": "USD"},
            {"type": "complete", "duration": 1912.4, "cost": 1.2e-6, "currency": "EUR"},
            {"type": "complete", "duration": 1912.4, "made_in": 207.5, "ran_on": "Vulkan0"},
            {"type": "complete", "duration": 1912.4, "ran_on": "processor"},
            {"type": "a type of a later version", "anything": 1},
        ],
        [
            {"type": "segment", "speaker": "room", "start": 0.0, "end": 3.2, "text": "x"},
            {"type": "segment", "speaker": "me", "start": "0.0", "end": 3.2, "text": "x"},
            {"type": "segment", "speaker": "me", "start": -1, "end": 3.2, "text": "x"},
            {"type": "segment", "speaker": "me", "start": 0.0, "end": -1, "text": "x"},
            {"type": "segment", "speaker": "me", "start": 0.0, "end": 3.2, "text": "on two\nlines"},
            {"type": "segment", "speaker": "me", "start": 0.0, "end": 3.2, "text": ""},
            {"type": "segment", "speaker": "me", "start": 0.0, "end": 3.2, "text": "ends on a line feed\n"},
            {"type": "segment", "speaker": "me", "start": 0.0, "end": 3.2, "text": "\n"},
            {"type": "segment", "speaker": "me", "start": 0.0, "end": 3.2, "text": "a carriage\rreturn"},
            {"type": "segment", "speaker": "me", "start": 0.0, "end": 3.2, "text": None},
            {"type": "segment", "speaker": "me", "track": "room", "start": 0.0, "end": 3.2, "text": "x"},
            {"type": "segment", "speaker": "me", "track": None, "start": 0.0, "end": 3.2, "text": "x"},
            {"type": "segment", "speaker": "me", "voice": "", "start": 0.0, "end": 3.2, "text": "x"},
            {"type": "segment", "speaker": "me", "voice": "two\nlines", "start": 0.0, "end": 3.2, "text": "x"},
            {"type": "segment", "speaker": "me", "voice": 2, "start": 0.0, "end": 3.2, "text": "x"},
            {"type": "segment", "speaker": "me", "track": "both", "start": 0.0, "end": 3.2, "text": "x"},
            {"type": "segment", "speaker": "me", "track": "remote", "start": 0.0, "end": 3.2, "text": "x"},
            {"type": "segment", "speaker": "others", "track": "local", "start": 0.0, "end": 3.2, "text": "x"},
            {"type": "segment", "speaker": "me", "voice": True, "start": 0.0, "end": 3.2, "text": "x"},
            {"type": "segment", "speaker": "me", "voice": ["1"], "start": 0.0, "end": 3.2, "text": "x"},
            {"type": "segment", "speaker": "me", "voice": "a\rb", "start": 0.0, "end": 3.2, "text": "x"},
            {
                "type": "segment",
                "speaker": "me",
                "given": "2026-11-26T10:02:00+01:00",
                "start": 0.0,
                "end": 3.2,
                "text": "x",
            },
            {"type": "segment", "speaker": "me", "voice": "1", "given": "", "start": 0.0, "end": 3.2, "text": "x"},
            {"type": "segment", "speaker": "me", "voice": "1", "given": None, "start": 0.0, "end": 3.2, "text": "x"},
            {
                "type": "segment",
                "speaker": "me",
                "voice": "1",
                "given": 1763023330,
                "start": 0.0,
                "end": 3.2,
                "text": "x",
            },
            {
                "type": "segment",
                "speaker": "me",
                "voice": "1",
                "given": "2026-11-26T10:02:00+01:00\n",
                "start": 0.0,
                "end": 3.2,
                "text": "x",
            },
            {"type": "covered", "speaker": "anyone", "until": 30.0},
            {"type": "complete", "duration": -1},
            {"type": "complete", "duration": 1.0, "made": ""},
            {"type": "complete", "duration": 1.0, "made": None},
            {"type": "complete", "duration": 1.0, "made": 1763023330},
            {"type": "complete", "duration": 1.0, "made": "2026-11-13T09:42:10+01:00\n"},
            {"type": "complete", "duration": 1.0, "made": "2026-11-13T09:42:10+01:00\r"},
            {"type": "complete", "duration": 1.0, "made_in": -1},
            {"type": "complete", "duration": 1.0, "made_in": "40 s"},
            {"type": "complete", "duration": 1.0, "made_in": None},
            {"type": "complete", "duration": 1.0, "cost": 0.002},
            {"type": "complete", "duration": 1.0, "currency": "USD"},
            {"type": "complete", "duration": 1.0, "cost": -0.002, "currency": "USD"},
            {"type": "complete", "duration": 1.0, "cost": "0.002", "currency": "USD"},
            {"type": "complete", "duration": 1.0, "cost": 0.002, "currency": "usd"},
            {"type": "complete", "duration": 1.0, "cost": 0.002, "currency": "US"},
            {"type": "complete", "duration": 1.0, "cost": 0.002, "currency": "USD\n"},
            {"type": "complete", "duration": 1.0, "ran_on": ""},
            {"type": "complete", "duration": 1.0, "ran_on": "Vulkan0\n"},
            {"type": "complete", "duration": 1.0, "ran_on": None},
            {"type": "complete", "duration": 1.0, "ran_on": 0},
            {
                "type": "header",
                "contract": "transcript/v2",
                "engine": "e",
                "model": "m",
                "language": None,
                "context": None,
            },
            {
                "type": "header",
                "contract": "transcript/v1",
                "engine": 7,
                "model": "m",
                "language": None,
                "context": None,
            },
            {"speaker": "me", "start": 0.0, "end": 3.2, "text": "x"},
            "a line that is no object",
        ],
    ),
    "recording/v1/event.schema.json": (
        [
            {"event": "unavailable", "source": "me", "reason": "the system names no default device"},
            {"event": "unavailable", "source": "others", "reason": "the system names no default output"},
            {
                "event": "started",
                "folder": "<sessions-folder>/2026-10-13_14-05",
                "sources": {"me": "unavailable", "others": "Speaker"},
            },
            {"event": "silent", "source": "others"},
            {"event": "silent", "source": "me", "nothing": True},
            {"event": "silent", "source": "others", "nothing": False},
            {"event": "heard", "source": "others"},
            {"event": "level", "source": "me", "level": 0.42},
            {"event": "device", "source": "me", "device": "Headset Microphone"},
            {"event": "device", "source": "others", "device": None},
            {"event": "device", "source": "me", "device": "Headset Microphone", "headset": True},
            {"event": "device", "source": "me", "device": "Digital Microphone", "headset": False},
            {"event": "stopped", "folder": "<sessions-folder>/2026-10-13_14-05", "seconds": 1912.4},
            {"event": "microphone_gone"},
            {"event": "microphone_back"},
            {"event": "microphone", "name": "alsa_input.analog-stereo", "description": "Digital Microphone"},
            {"event": "kept", "folder": "<sessions-folder>/2026-10-13_14-05", "source": "me", "as": "flac"},
            {"event": "kept", "folder": "<sessions-folder>/2026-10-13_14-05", "source": "others", "as": "wav"},
            {"event": "kept", "folder": "<sessions-folder>/2026-10-13_14-05", "source": "others", "as": "both"},
            {"event": "an event of a later version"},
        ],
        [
            {"event": "kept", "folder": "f", "source": "local", "as": "flac"},
            {"event": "kept", "folder": "f", "source": "me", "as": "neither"},
            {"event": "kept", "folder": "f", "source": "me"},
            {"event": "kept", "source": "me", "as": "flac"},
            {"event": "kept", "folder": "f", "as": "flac"},
            {"event": "microphone", "name": 3, "description": "Digital Microphone"},
            {"event": "microphone", "name": "", "description": "Digital Microphone"},
            {"event": "microphone", "name": "alsa_input.analog-stereo", "description": ""},
            {"event": "microphone", "name": "alsa_input.analog-stereo", "description": None},
            {"event": "silent", "source": "local"},
            {"event": "heard", "source": "room"},
            {"event": "unavailable", "source": "anyone", "reason": "r"},
            {"event": "started", "folder": "f", "sources": {"others": "Speaker"}},
            "a line that is no object",
            {"event": "silent"},
            {"event": "silent", "source": "me", "nothing": "yes"},
            {"event": "started", "folder": "f", "sources": {"me": "Digital Microphone"}},
            {"event": "started", "sources": {"me": "a", "others": "b"}},
            {"event": "stopped", "folder": "f", "seconds": "1912.4"},
            {"event": "stopped", "folder": "f", "seconds": -1},
            {"event": "level", "source": "me"},
            {"event": "level", "source": "me", "level": 1.5},
            {"event": "level", "source": "me", "level": -0.1},
            {"event": "level", "source": "room", "level": 0.5},
            {"event": "level", "level": 0.5},
            {"event": "device", "source": "me"},
            {"event": "device", "device": "Headset Microphone"},
            {"event": "device", "source": "room", "device": "Headset Microphone"},
            {"event": "device", "source": "me", "device": 7},
            {"event": "device", "source": "me", "device": "Headset Microphone", "headset": "yes"},
            {"event": "device", "source": "me", "device": "Headset Microphone", "headset": None},
            {"source": "me"},
        ],
    ),
    "transcript/v1/test.schema.json": (
        [
            {"event": "failed", "code": "provider.no_times"},
            {"event": "failed", "code": "provider.refused_request"},
            {"event": "failed", "code": "a code of a later version"},
            {"event": "an event of a later version"},
        ],
        [
            "a line that is no object",
            {"code": "provider.no_times"},
            {"event": "failed"},
            {"event": "failed", "code": ""},
            {"event": "failed", "code": "provider.no_times\n"},
            {"event": "failed", "code": 429},
        ],
    ),
    "summarising/v1/event.schema.json": (
        [
            {"event": "sending", "host": "openrouter.ai", "model": "anthropic/claude-sonnet-5.5", "characters": 48210},
            {"event": "sending", "host": "local", "model": "mistral", "characters": 31},
            {"event": "written", "file": "<session-folder>/minutes.md"},
            {"event": "answered", "host": "local", "model": "mistral"},
            {
                "event": "proposed",
                "voices": {"remote/1": {"name": "Claire", "line": {"speaker": "me", "start": 42.18}}},
            },
            {
                "event": "proposed",
                "voices": {"local/a/b": {"name": "É" * 60, "line": {"speaker": "others", "start": 0}}},
            },
            {"event": "proposed", "voices": {}},
            {"event": "failed", "code": "provider.refused_key"},
            {"event": "failed", "code": "settings.invalid"},
            {"event": "failed", "code": "a code of a later version"},
            {"event": "an event of a later version"},
        ],
        [
            "a line that is no object",
            {"host": "openrouter.ai"},
            {"event": "sending", "host": "openrouter.ai", "model": "m"},
            {"event": "sending", "host": "", "model": "m", "characters": 1},
            {"event": "sending", "host": "h", "model": "", "characters": 1},
            {"event": "answered", "host": "h", "model": ""},
            {"event": "sending", "host": "h", "model": "m", "characters": 1.5},
            {"event": "sending", "host": "h", "model": "m", "characters": -1},
            {"event": "written"},
            {"event": "written", "file": ""},
            {"event": "answered", "host": "h"},
            {"event": "answered", "model": "m"},
            {"event": "failed"},
            {"event": "failed", "code": ""},
            {"event": "failed", "code": "provider.refused_key\n"},
            {"event": "failed", "code": 401},
            # A name with no line, or half of one (D252): never proposed.
            {"event": "proposed"},
            {"event": "proposed", "voices": []},
            {"event": "proposed", "voices": {"remote/1": None}},
            {"event": "proposed", "voices": {"remote/1": "Claire"}},
            *(
                {"event": "proposed", "voices": {"remote/1": said}}
                for said in (
                    {"name": "Claire"},
                    {"name": "Claire", "line": None},
                    {"name": "Claire", "line": {}},
                    {"name": "Claire", "line": {"speaker": "me"}},
                    {"name": "Claire", "line": {"start": 42.18}},
                    {"name": "Claire", "line": {"speaker": "Claire", "start": 42.18}},
                    {"name": "Claire", "line": {"speaker": "me", "start": -0.01}},
                    {"name": "Claire", "line": {"speaker": "me", "start": "42.18"}},
                    {"line": {"speaker": "me", "start": 42.18}},
                    {"name": "", "line": {"speaker": "me", "start": 42.18}},
                    {"name": " ", "line": {"speaker": "me", "start": 42.18}},
                    {"name": "a" * 61, "line": {"speaker": "me", "start": 42.18}},
                    {"name": "Claire\n", "line": {"speaker": "me", "start": 42.18}},
                )
            ),
            *(
                {"event": "proposed", "voices": {voice: {"name": "Claire", "line": {"speaker": "me", "start": 42.18}}}}
                for voice in ("1", "others/1", "remote/", "remote", "remote/1\n2")
            ),
        ],
    ),
    "exporting/v1/input.schema.json": (
        [
            {
                "to": "<documents>/meeting.pdf",
                "name": "Réunion du 20 nov. 2026",
                "transcript": "Transcription",
                "me": "Moi",
                "others": "Les autres",
                "time": "Heure",
                "speaker": "Qui",
                "text": "Texte",
            },
        ],
        [
            "an input that is no object",
            {"to": "/tmp/m.pdf"},
            {
                "to": "",
                "name": "n",
                "transcript": "t",
                "me": "m",
                "others": "o",
                "time": "t",
                "speaker": "s",
                "text": "t",
            },
            {
                "to": "/tmp/m.pdf",
                "name": "two\nlines",
                "transcript": "t",
                "me": "m",
                "others": "o",
                "time": "t",
                "speaker": "s",
                "text": "t",
            },
            {
                "to": "/tmp/m.pdf",
                "name": "n",
                "transcript": "t",
                "me": "m",
                "others": "o",
                "time": "t",
                "speaker": "s",
                "text": 3,
            },
        ],
    ),
    "exporting/v1/event.schema.json": (
        [
            {"event": "written", "file": "<documents>/meeting.pdf", "bytes": 48213},
            {"event": "written", "file": "C:\\Users\\someone\\meeting.docx", "bytes": 0},
            {"event": "failed", "code": "file.unwritable"},
            {"event": "failed", "code": "pdf.no_font"},
            {"event": "failed", "code": "a code of a later version"},
            {"event": "an event of a later version"},
        ],
        [
            "a line that is no object",
            {"file": "/tmp/m.pdf", "bytes": 1},
            {"event": "written", "file": "/tmp/m.pdf"},
            {"event": "written", "bytes": 1},
            {"event": "written", "file": "", "bytes": 1},
            {"event": "written", "file": "/tmp/m.pdf\n", "bytes": 1},
            {"event": "written", "file": "/tmp/m.pdf", "bytes": -1},
            {"event": "written", "file": "/tmp/m.pdf", "bytes": 1.5},
            {"event": "failed"},
            {"event": "failed", "code": ""},
            {"event": "failed", "code": "file.unwritable\n"},
            {"event": "failed", "code": 2},
        ],
    ),
    "session-audio/v1/session.schema.json": (
        [
            {
                "contract": "session-audio/v1",
                "started": "2026-10-13T14:05:12+02:00",
                "sources": {"me": {"device": "Digital Microphone"}, "others": {"device": "Speaker"}},
            },
            {
                "contract": "session-audio/v1",
                "started": "2026-10-13T14:05:12+02:00",
                "stopped": "2026-10-13T14:37:04+02:00",
                "sources": {"me": {"device": "unavailable"}, "others": {"device": "Speaker"}},
            },
        ],
        [
            {
                "contract": "session-audio/v2",
                "started": "2026-10-13T14:05:12+02:00",
                "sources": {"me": {"device": "a"}, "others": {"device": "b"}},
            },
            {
                "contract": "session-audio/v1",
                "started": "2026-10-13T14:05:12+02:00\n",
                "sources": {"me": {"device": "a"}, "others": {"device": "b"}},
            },
            {
                "contract": "session-audio/v1",
                "started": "",
                "sources": {"me": {"device": "a"}, "others": {"device": "b"}},
            },
            {
                "contract": "session-audio/v1",
                "started": "2026-10-13T14:05:12+02:00",
                "sources": {"me": {"device": "a"}},
            },
            {
                "contract": "session-audio/v1",
                "started": "2026-10-13T14:05:12+02:00",
                "sources": {"me": {}, "others": {"device": "b"}},
            },
            {
                "contract": "session-audio/v1",
                "started": "2026-10-13T14:05:12+02:00",
                "stopped": 1,
                "sources": {"me": {"device": "a"}, "others": {"device": "b"}},
            },
            {
                "contract": "session-audio/v1",
                "started": "2026-10-13T14:05:12\r+02:00",
                "sources": {"me": {"device": "a"}, "others": {"device": "b"}},
            },
            {
                "contract": "session-audio/v1",
                "started": "2026-10-13T14:05:12+02:00",
                "sources": {"others": {"device": "b"}},
            },
            {
                "contract": "session-audio/v1",
                "started": "2026-10-13T14:05:12+02:00",
                "sources": {"me": {"device": None}, "others": {"device": "b"}},
            },
            "a record that is no object",
        ],
    ),
    "session-audio/v2/session.schema.json": (
        [
            {
                "contract": "session-audio/v2",
                "started": "2026-10-14T14:05:12+02:00",
                "tracks": {"local": {"device": "Digital Microphone"}, "remote": {"device": "Speaker"}},
            },
            {
                "contract": "session-audio/v2",
                "started": "2026-10-14T14:05:12+02:00",
                "stopped": "2026-10-14T15:05:12+02:00",
                "tracks": {"remote": {"device": "Speaker"}},
            },
            {
                "contract": "session-audio/v2",
                "started": "2026-10-14T14:05:12+02:00",
                "tracks": {
                    "local": {
                        "device": "Digital Microphone",
                        "changed": [
                            {"at": 312.5, "device": "Headset Microphone"},
                            {"at": 1290.0, "device": None},
                            {"at": 1302.5, "device": "Digital Microphone"},
                        ],
                    },
                    "remote": {"device": "Speaker", "changed": []},
                },
            },
        ],
        [
            {
                "contract": "session-audio/v1",
                "started": "2026-10-14T14:05:12+02:00",
                "tracks": {"remote": {"device": "Speaker"}},
            },
            {"contract": "session-audio/v2", "started": "2026-10-14T14:05:12+02:00", "tracks": {}},
            {
                "contract": "session-audio/v2",
                "started": "2026-10-14T14:05:12+02:00",
                "tracks": {"local": {"name": "Speaker"}},
            },
            {
                "contract": "session-audio/v2",
                "started": "2026-10-14T14:05:12+02:00\n",
                "tracks": {"remote": {"device": "Speaker"}},
            },
            {
                "contract": "session-audio/v2",
                "started": "2026-10-14T14:05:12+02:00",
                "sources": {"me": {"device": "a"}, "others": {"device": "b"}},
            },
            {"contract": "session-audio/v2", "started": "", "tracks": {"remote": {"device": "Speaker"}}},
            {
                "contract": "session-audio/v2",
                "started": "2026-10-14T14:05:12\r+02:00",
                "tracks": {"remote": {"device": "Speaker"}},
            },
            {
                "contract": "session-audio/v2",
                "started": "2026-10-14T14:05:12+02:00",
                "tracks": {"room": {"device": "a mixer"}},
            },
            {
                "contract": "session-audio/v2",
                "started": "2026-10-14T14:05:12+02:00",
                "tracks": {"local": {"device": "a"}, "remote": None},
            },
            {
                "contract": "session-audio/v2",
                "started": "2026-10-14T14:05:12+02:00",
                "tracks": {"remote": {"device": None}},
            },
            {
                "contract": "session-audio/v2",
                "started": "2026-10-14T14:05:12+02:00",
                "tracks": {"local": {"device": "a", "changed": {"at": 1.0, "device": "b"}}},
            },
            {
                "contract": "session-audio/v2",
                "started": "2026-10-14T14:05:12+02:00",
                "tracks": {"local": {"device": "a", "changed": [{"device": "b"}]}},
            },
            {
                "contract": "session-audio/v2",
                "started": "2026-10-14T14:05:12+02:00",
                "tracks": {"local": {"device": "a", "changed": [{"at": "1.0", "device": "b"}]}},
            },
            {
                "contract": "session-audio/v2",
                "started": "2026-10-14T14:05:12+02:00",
                "tracks": {"local": {"device": "a", "changed": [{"at": 1.0}]}},
            },
            {
                "contract": "session-audio/v2",
                "started": "2026-10-14T14:05:12+02:00",
                "tracks": {"local": {"device": "a", "changed": [{"at": 1.0, "device": 7}]}},
            },
            "a record that is no object",
        ],
    ),
    "session-audio/v2/clock.schema.json": (
        [
            {"track": "remote", "sample": 0, "at": 0.021},
            {"track": "local", "sample": 480000, "at": 10.0341},
            {"track": "local", "sample": 0, "at": -0.004},
            {"track": "remote", "silence": [96000, 240000]},
            {"track": "local", "silence": [0, 2048]},
        ],
        [
            {"track": "room", "sample": 0, "at": 0.0},
            {"track": "local", "sample": -1, "at": 0.0},
            {"track": "local", "sample": 1.5, "at": 0.0},
            {"track": "local", "sample": 0, "at": "0.0"},
            {"track": "remote", "silence": [96000]},
            {"track": "remote", "silence": [96000, 240000, 3]},
            {"track": "remote", "silence": [-1, 3]},
            {"track": "remote", "silence": [96000, 240000], "sample": 96000, "at": 2.0},
            {"sample": 0, "at": 0.0},
            "a line that is no object",
        ],
    ),
}

# The names a person gave a meeting's speakers (#1205): the shell's file, read by the shell and by summary.
EXAMPLES["session-audio/v3/speakers.schema.json"] = (
    [
        {},
        {"me": "Camille"},
        {"me": "Camille", "others": "Hugo"},
        {"others": "Jiří Novák"},
        {"voices": {"remote/1": "Léa", "local/a": "Camille"}},
        {"voices": {"remote/a/b": "Léa", "remote/" + "v" * 65: "Hugo"}},
        {"me": "x" * 60},
    ],
    [
        "a file that is no object",
        {"me": ""},
        {"me": "   "},
        {"others": "   "},
        {"me": "deux\nlignes"},
        {"others": "x" * 61},
        {"me": "x" * 61},
        {"voices": {"remote/1": "x" * 61}},
        {"me": 3},
        {"me": None},
        {"voices": "Léa"},
        {"voices": {"remote": "Léa"}},
        {"voices": {"elsewhere/1": "Léa"}},
        {"voices": {"remote/1": ""}},
        {"voices": {"other/1": "Léa"}},
        {"voices": {"remote/": "Léa"}},
        {"voices": {"remote/1": "   "}},
        {"voices": {"remote/deux\nlignes": "Léa"}},
    ],
)

# A meeting's own models (D91): the shell's file, said in session-audio/v3 and read for a meeting of
# any version.
EXAMPLES["session-audio/v3/models.schema.json"] = (
    [
        {},
        {"transcription": {"engine": "whisper", "model": "ggml-large-v3-turbo-q8_0.bin"}},
        {"transcription": {"engine": "speechanalyzer"}},
        {
            "transcription": {
                "engine": "service",
                "provider": "https://api.groq.com/openai/v1",
                "model": "whisper-large-v3",
            }
        },
        {"minutes": {"provider": "http://localhost:11434/v1", "model": "qwen3:8b"}},
        {
            "transcription": {"engine": "whisper", "model": "ggml-small-q8_0.bin"},
            "minutes": {"provider": "https://openrouter.ai/api/v1", "model": "anthropic/claude-sonnet"},
        },
    ],
    [
        "a file that is no object",
        {"transcription": {"engine": "whisper"}},
        {"transcription": {"engine": "whisper", "model": ""}},
        {"transcription": {"engine": "whisper", "model": "ggml-small.bin\n"}},
        # A Whisper model is named by its file alone: never a path, absolute or relative, nor a folder.
        {"transcription": {"engine": "whisper", "model": "/etc/passwd"}},
        {"transcription": {"engine": "whisper", "model": "../../x.bin"}},
        {"transcription": {"engine": "whisper", "model": "C:\\m\\x.bin"}},
        {"transcription": {"engine": "whisper", "model": ".."}},
        {"transcription": {"engine": "whisper", "model": "."}},
        {"transcription": {"engine": "service", "model": "whisper-1"}},
        {"transcription": {"engine": "service", "provider": "https://api.openai.com/v1"}},
        {"transcription": {"engine": "another", "model": "m"}},
        {"transcription": {"model": "ggml-small-q8_0.bin"}},
        {"transcription": "ggml-small-q8_0.bin"},
        {"minutes": {"provider": "http://localhost:11434/v1"}},
        {"minutes": {"model": "qwen3:8b"}},
        {"minutes": {"provider": "", "model": "qwen3:8b"}},
        {"minutes": {"provider": "http://localhost:11434/v1", "model": 8}},
    ],
)

# session-audio/v3's documents are v2's, named v3: what changes is the file a stopped track is kept
# in, which no schema reads; a document named v2 is refused by v3's schema.
for _name in ("session.schema.json", "clock.schema.json"):
    _allowed, _refused = json.loads(
        json.dumps(EXAMPLES[f"session-audio/v2/{_name}"]).replace("session-audio/v2", "session-audio/v3")
    )
    EXAMPLES[f"session-audio/v3/{_name}"] = (_allowed, _refused)
EXAMPLES["session-audio/v3/session.schema.json"][1].append(EXAMPLES["session-audio/v2/session.schema.json"][0][0])

# exporting/v1's input: each of its fields refused when it alone is missing, and when it holds a line break.
_INPUT = EXAMPLES["exporting/v1/input.schema.json"][0][0]
EXAMPLES["exporting/v1/input.schema.json"][1].extend(
    [{key: value for key, value in _INPUT.items() if key != name} for name in _INPUT]
    + [{**_INPUT, name: f"{value}\n"} for name, value in _INPUT.items()]
)

# exporting/v1's `dates` (D117), added in place: optional, and each item as the format `ics` reads it.
_DATE = {
    "id": "a1",
    "date": "2026-11-27",
    "what": "Envoyer le devis, v2; vite",
    "who": "Léa",
    "passage": "Léa :\nvendredi.",
}
EXAMPLES["exporting/v1/input.schema.json"][0].extend(
    [
        {**_INPUT, "dates": [_DATE]},
        {
            **_INPUT,
            "dates": [{"id": "a3", "date": "2026-12-31", "what": "Clore"}, {**_DATE, "who": None, "passage": None}],
        },
        {**_INPUT, "dates": [{**_DATE, "id": "0-" + "a" * 62}]},
    ]
)
EXAMPLES["exporting/v1/input.schema.json"][1].extend(
    [
        {**_INPUT, "dates": []},
        {**_INPUT, "dates": "2026-11-27"},
        {**_INPUT, "dates": [_DATE, "a1"]},
    ]
    + [
        {**_INPUT, "dates": [{key: value for key, value in _DATE.items() if key != name}]}
        for name in ("id", "date", "what")
    ]
    + [
        {**_INPUT, "dates": [{**_DATE, name: value}]}
        for name, value in [
            ("id", "A1"),
            ("id", "-a"),
            ("id", ""),
            ("id", "a" * 65),
            ("id", "a 1"),
            ("date", "27/11/2026"),
            ("date", "2026-1-27"),
            ("date", "2026-11-27T10:00"),
            ("date", 20261127),
            ("what", ""),
            ("what", "deux\nlignes"),
            ("what", None),
            ("who", ""),
            ("who", "deux\rlignes"),
            ("who", 3),
            ("passage", ""),
            ("passage", ["a"]),
        ]
    ]
)

# posting/v1 (D110): the input, the output's lines, and what a generic webhook receives.
_SEND = {"address": "https://discord.com/api/webhooks/1/abc", "name": "Réunion du 20 nov. 2026"}
EXAMPLES["posting/v1/input.schema.json"] = (
    [_SEND, {"address": "http://192.168.1.2/", "name": "n"}],
    [
        "an input that is no object",
        {"address": "https://example.com/hook"},
        {"name": "n"},
        {"address": "", "name": "n"},
        {"address": "https://example.com/hook\n", "name": "n"},
        {"address": "https://example.com/hook", "name": "two\nlines"},
        {"address": 3, "name": "n"},
    ],
)
# posting/v1's `confirmed_confidential` (D118), added in place: optional, a boolean, false when absent.
EXAMPLES["posting/v1/input.schema.json"][0].extend(
    [{**_SEND, "confirmed_confidential": True}, {**_SEND, "confirmed_confidential": False}]
)
EXAMPLES["posting/v1/input.schema.json"][1].extend(
    [{**_SEND, "confirmed_confidential": value} for value in ("true", 1, 0, None, "")]
)
EXAMPLES["posting/v1/event.schema.json"] = (
    [
        {"event": "sent"},
        {"event": "checked"},
        {"event": "failed", "code": "address.refused"},
        {"event": "failed", "code": "destination.busy", "retry_after": 2},
        {"event": "failed", "code": "a code of a later version"},
        {"event": "an event of a later version"},
    ],
    [
        "a line that is no object",
        {"code": "address.refused"},
        {"event": "failed"},
        {"event": "failed", "code": ""},
        {"event": "failed", "code": "network.unreachable\n"},
        {"event": "failed", "code": 401},
        {"event": "failed", "code": "destination.busy", "retry_after": -1},
        {"event": "failed", "code": "destination.busy", "retry_after": 1.5},
        {"event": "failed", "code": "destination.busy", "retry_after": "2"},
    ],
)
EXAMPLES["posting/v1/payload.schema.json"] = (
    [
        {"title": "Point hebdo", "summary": "## Résumé\n\nFixé.\n", "actions": ["Écrire la note — Léa — vendredi"]},
        {"title": "Réunion du 20 nov. 2026", "summary": "", "actions": []},
    ],
    [
        "a body that is no object",
        {"summary": "", "actions": []},
        {"title": "t", "actions": []},
        {"title": "t", "summary": ""},
        {"title": "", "summary": "", "actions": []},
        {"title": "two\nlines", "summary": "", "actions": []},
        {"title": "t", "summary": "", "actions": "one"},
        {"title": "t", "summary": "", "actions": [""]},
        {"title": "t", "summary": "", "actions": [3]},
    ],
)
# posting/v1's `parts` (D132), added in place: optional, the parts a person chose — the title always sent, never
# one of them —, with `dates` shaped as exporting/v1's and `dates_title`, their heading in the person's language.
_DATE = {"id": "a1", "date": "2026-11-27", "what": "Envoyer le devis", "who": "Léa", "passage": "Léa : vendredi."}
EXAMPLES["posting/v1/input.schema.json"][0].extend(
    [
        {**_SEND, "parts": ["summary"]},
        {**_SEND, "parts": ["actions", "key_points", "summary", "dates"]},
        {
            **_SEND,
            "parts": ["dates"],
            "dates": [_DATE, {"id": "a3", "date": "2026-12-01", "what": "Relire", "who": None}],
        },
        {**_SEND, "parts": ["dates"], "dates": [_DATE], "dates_title": "Dates"},
        {**_SEND, "dates_title": "Échéances"},
    ]
)
EXAMPLES["posting/v1/input.schema.json"][1].extend(
    [
        {**_SEND, "parts": []},
        {**_SEND, "parts": "summary"},
        {**_SEND, "parts": ["title"]},
        {**_SEND, "parts": ["transcript"]},
        {**_SEND, "parts": ["summary", "summary"]},
        {**_SEND, "dates": []},
        {**_SEND, "dates": [{**_DATE, "date": "27/11/2026"}]},
        {**_SEND, "dates": [{"date": "2026-11-27", "what": "x"}]},
        {**_SEND, "dates": [{"id": "a1", "date": "2026-11-27", "who": "Léa"}]},
        {**_SEND, "dates": [{**_DATE, "what": "deux\nlignes"}]},
        {**_SEND, "dates_title": ""},
        {**_SEND, "dates_title": "deux\nlignes"},
    ]
)
# The webhook's `key_points` and `dates` (D132): sent when they are chosen, a receiver ignoring them as before.
EXAMPLES["posting/v1/payload.schema.json"][0].extend(
    [
        {"title": "t", "summary": "", "actions": [], "key_points": ["Budget : 12 k€"]},
        {"title": "t", "summary": "", "actions": [], "key_points": [], "dates": []},
        {"title": "t", "summary": "", "actions": [], "dates": [{"date": "2026-11-27", "what": "x", "who": None}]},
        {"title": "t", "summary": "", "actions": [], "dates": [{"date": "2026-11-27", "what": "x", "who": "Léa"}]},
    ]
)
EXAMPLES["posting/v1/payload.schema.json"][1].extend(
    [
        {"title": "t", "summary": "", "actions": [], "key_points": [""]},
        {"title": "t", "summary": "", "actions": [], "key_points": "one"},
        {"title": "t", "summary": "", "actions": [], "dates": [{"what": "x", "who": None}]},
        {"title": "t", "summary": "", "actions": [], "dates": [{"date": "2026-11-27", "what": "x"}]},
        {"title": "t", "summary": "", "actions": [], "dates": [{"date": "2026-11-27", "what": "", "who": None}]},
        {"title": "t", "summary": "", "actions": [], "dates": [{"date": "1 déc.", "what": "x", "who": None}]},
    ]
)

# summarising/v1's `--format` (D129): a format a person made, read from a file — the bounds of minutes/v5's
# front matter; never one of the six structures' names, which keep their own sections.
_SECTIONS = [
    {"id": "contexte", "about": "Le contexte du client, en deux phrases."},
    {"id": "suites", "about": "Ce que chacun fera, qui et pour quand."},
]
EXAMPLES["summarising/v1/format.schema.json"] = (
    [
        {"structure": "client_weekly", "sections": _SECTIONS, "actions": "suites"},
        {"structure": "notes", "sections": [{"id": "points", "about": "Every point raised."}]},
        {"structure": "six", "sections": [{"id": f"s{n}", "about": "x"} for n in range(6)]},
    ],
    [
        "a format that is no object",
        {"sections": _SECTIONS},
        {"structure": "client_weekly"},
        {"structure": "general", "sections": _SECTIONS},
        {"structure": "interview", "sections": _SECTIONS},
        {"structure": "Client Weekly", "sections": _SECTIONS},
        {"structure": "ClientWeekly", "sections": _SECTIONS},
        {"structure": "one_to_one", "sections": _SECTIONS},
        {"structure": "stand_up", "sections": _SECTIONS},
        {"structure": "client_call", "sections": _SECTIONS},
        {"structure": "project_review", "sections": _SECTIONS},
        {"structure": "a" * 41, "sections": _SECTIONS},
        {"structure": "notes", "sections": []},
        {"structure": "notes", "sections": [{"id": f"s{n}", "about": "x"} for n in range(7)]},
        {"structure": "notes", "sections": [{"id": "Points", "about": "x"}]},
        {"structure": "notes", "sections": [{"about": "x"}]},
        {"structure": "notes", "sections": [{"id": "points"}]},
        {"structure": "notes", "sections": [{"id": "points", "about": ""}]},
        {"structure": "notes", "sections": [{"id": "points", "about": "two\nlines"}]},
        {"structure": "notes", "sections": [{"id": "points", "about": "x" * 201}]},
        {"structure": "notes", "sections": _SECTIONS, "actions": "Suites"},
        {"structure": "notes", "sections": _SECTIONS, "actions": ""},
    ],
)

# The voices a step told apart (D198, ADR-0023): its three example files, then what it refuses.
_VOICES = CONTRACTS / "voices/v1/examples"
_TOLD = json.loads((_VOICES / "told.json").read_text(encoding="utf-8"))
_ONE = json.loads((_VOICES / "one-voice.json").read_text(encoding="utf-8"))
_KEPT = json.loads((_VOICES / "number-kept.json").read_text(encoding="utf-8"))
_SEGMENT = {"track": "remote", "start": 0.0, "voice": "1"}
EXAMPLES["voices/v1/voices.schema.json"] = (
    [
        _TOLD,
        _ONE,
        _KEPT,
        # An engine that needs no number: no hint given.
        {**_TOLD, "hint": None},
        {**_TOLD, "cost": 0.02, "currency": "EUR"},
        {**_TOLD, "told": [{**_SEGMENT, "voice": "12"}]},
    ],
    [
        "a file that is no object",
        {"hint": 2},
        {"contract": "voices/v2", "hint": 2},
        {"contract": "voices/v1"},
        {**_KEPT, "hint": 0},
        {**_KEPT, "hint": 2.5},
        {**_KEPT, "hint": "2"},
        # A segment of `local` named: `me` is never told apart.
        {**_TOLD, "told": [{**_SEGMENT, "track": "local"}]},
        {**_TOLD, "told": [{"start": 0.0, "voice": "1"}]},
        # A person's label: a producer never writes one.
        {**_TOLD, "told": [{**_SEGMENT, "voice": "#Léa"}]},
        {**_TOLD, "told": [{**_SEGMENT, "voice": "#1"}]},
        {**_TOLD, "told": [{**_SEGMENT, "voice": ""}]},
        {**_TOLD, "told": [{**_SEGMENT, "voice": "deux\nlignes"}]},
        # A label is the voice's number, counted from 1: a service's own labels are renumbered (ADR-0023).
        {**_TOLD, "told": [{**_SEGMENT, "voice": "Voix A"}]},
        {**_TOLD, "told": [{**_SEGMENT, "voice": "0"}]},
        {**_TOLD, "told": [{**_SEGMENT, "voice": "01"}]},
        {**_TOLD, "told": [{**_SEGMENT, "voice": "1a"}]},
        {**_TOLD, "told": [{**_SEGMENT, "voice": "1\n"}]},
        {**_TOLD, "told": [{**_SEGMENT, "voice": 1}]},
        {**_TOLD, "told": [{**_SEGMENT, "voice": None}]},
        {**_TOLD, "told": [{**_SEGMENT, "start": -1}]},
        {**_TOLD, "told": [{"track": "remote", "voice": "1"}]},
        # A `told` beside no `made`, or no transcript it was aligned on.
        {key: value for key, value in _TOLD.items() if key != "made"},
        {key: value for key, value in _TOLD.items() if key != "aligned_on"},
        {**_KEPT, "made": "2026-12-15T10:43:51+01:00"},
        {**_KEPT, "engine": "sherpa-onnx", "model": "m"},
        {key: value for key, value in _TOLD.items() if key != "model"},
        {key: value for key, value in _TOLD.items() if key != "engine"},
        {**_TOLD, "cost": 0.02},
        {**_TOLD, "currency": "EUR"},
        {**_TOLD, "currency": "eur", "cost": 1},
        {**_TOLD, "made_in": -1},
        {**_TOLD, "told": "1"},
        # A field of one line holding a line break (ines, #1699 i15).
        {**_TOLD, "aligned_on": "2026-12-15T10:42:07+01:00\n"},
        {**_TOLD, "made": "2026-12-15T10:43:51+01:00\r"},
        {**_TOLD, "engine": "sherpa-onnx\nx"},
        {**_TOLD, "model": "a\nb"},
        {**_TOLD, "ran_on": "processor\n"},
        # A voice's embedding is never kept in a file (#1230; ines, #1699): refused by its name, the objects
        # left open so that a field added stays compatible (ADR-0005).
        {**_TOLD, "told": [{**_SEGMENT, "embedding": [0.1]}]},
        {**_TOLD, "embedding": [0.1]},
        {**_KEPT, "embedding": None},
    ],
)
# The list of the models offered (D266): its example, then what it refuses.
_LIST = json.loads((CONTRACTS / "models-list/v1/examples/models.json").read_text(encoding="utf-8"))
_FILE = "https://huggingface.co/a/b/resolve/main/x.bin"
EXAMPLES["models-list/v1/models.schema.json"] = (
    [
        _LIST,
        # A field the version does not name: the shell's own, skipped.
        {**_LIST, "whisper": [{"address": _FILE, "bytes": 1}]},
        {**_LIST, "whisper": [{"address": "https://example.org/x.bin"}]},
        {**_LIST, "llm": [], "voices": [], "services": {}},
    ],
    [
        "a file that is no object",
        {**_LIST, "version": 2},
        *(
            {**_LIST, "whisper": [{"address": wrong}]}
            for wrong in (
                "",
                "x.bin",
                1,
                "http://example.org/x.bin",
                " https://example.org/x.bin",
                "https://example.org",
                "https://example.org/",
                "https:///x.bin",
                "https://example.org?u=/x.bin",
                "https://example.org#/x.bin",
                "https://example.org/a?u=/x.bin",
                "https://example.org/a#/x.bin",
                f"{_FILE}?download=true",
                f"{_FILE}#x",
                f"{_FILE}/",
                f"{_FILE}\n",
                f"{_FILE}\r",
                "https://example.org/a\nb/x.bin",
            )
        ),
        {**_LIST, "whisper": [{"bytes": 1}]},
        {**_LIST, "llm": [{"address": "x.gguf"}]},
        {**_LIST, "llm": [{}]},
        {**_LIST, "voices": [{"segmentation": {"address": _FILE}}]},
        {**_LIST, "voices": [{"embedding": {"address": _FILE}}]},
        {**_LIST, "voices": [{"segmentation": {}, "embedding": {"address": _FILE}}]},
        {**_LIST, "voices": [{"segmentation": {"address": _FILE}, "embedding": {}}]},
        {**_LIST, "services": [{"models": [{"id": "m"}]}]},
        {**_LIST, "services": {"Mistral": {"id": "m"}}},
        *(
            {**_LIST, "services": {"Mistral": [wrong]}}
            for wrong in ({}, {"id": ""}, {"id": 1}, {"id": "m\n"}, {"id": "a\rb"})
        ),
    ],
)
# What a voices.json holds only once made, or once an engine was asked (D198): absent before.
OPTIONAL_IN = {"voices/v1/voices.schema.json": {"aligned_on", "engine", "model", "told"}}


@pytest.mark.parametrize("path", SCHEMAS, ids=NAMES)
def test_a_schema_allows_what_its_page_shows_and_refuses_what_its_page_refuses(path):
    allowed, refused = EXAMPLES[path.relative_to(CONTRACTS).as_posix()]
    reads = jsonschema.Draft202012Validator(json.loads(path.read_text()))
    assert [line for line in allowed if not reads.is_valid(line)] == []
    assert [line for line in refused if reads.is_valid(line)] == []
    # Every field an example of a named kind carries is one its kind requires — the examples
    # carry no other: without any one of them, the line is refused.
    schema = json.loads(path.read_text())
    for kind in schema.get("oneOf", [schema]):
        fixed = {name: said["const"] for name, said in kind["properties"].items() if "const" in said}
        # A kind is known by its constants, or else by the fields it requires; the kind left
        # open for what a later version may add is no kind of its own.
        if any("not" in said for said in kind.get("properties", {}).values()):
            continue
        named = set(kind.get("required", [])) if not fixed else set()
        lines = [
            line
            for line in allowed
            if isinstance(line, dict) and (fixed.items() <= line.items() if fixed else named and named <= set(line))
        ]
        assert not (fixed or named) or lines, f"no example of {fixed or named}"
        for line in lines:
            kept = [
                name
                for name in line
                if name not in OPTIONAL | OPTIONAL_IN.get(path.relative_to(CONTRACTS).as_posix(), set())
                and reads.is_valid({key: value for key, value in line.items() if key != name})
            ]
            assert kept == [], f"{fixed}: allowed without {kept}"
            nullable = {name for other in lines for name, value in other.items() if value is None}
            nulled = [name for name in line if name not in nullable and reads.is_valid({**line, name: None})]
            assert nulled == [], f"{fixed}: allowed with {nulled} null"
    # The page's own examples — its lines of JSON — are lines the schema allows, where the
    # page shows its documents as lines; the others' examples are copied above.
    if path.relative_to(CONTRACTS).as_posix() not in SHOWN_AS_LINES:
        return
    page = (path.parent / "README.md").read_text()
    shown = [json.loads(line) for line in page.splitlines() if line.startswith("{") and line.endswith("}")]
    assert len(shown) >= 2 and [line for line in shown if not reads.is_valid(line)] == []


def shown(page, heading):
    """Each block of a contract's page that follows a paragraph starting with `heading`."""
    text = (CONTRACTS / page).read_text()
    assert heading in text, f"{page} does not show {heading!r}"
    return re.findall(r"```\w*\n(.*?)```", text.split(heading, 1)[1].split("\n\nValid", 1)[0], re.DOTALL)


def test_recording_v1_shows_a_microphone_that_waits_then_is_taken_and_let_go_repeatedly():
    reads = jsonschema.Draft202012Validator(json.loads((CONTRACTS / "recording/v1/event.schema.json").read_text()))
    lines = [
        json.loads(line) for line in shown("recording/v1/README.md", "Valid — a microphone that waits")[0].splitlines()
    ]
    assert [line for line in lines if not reads.is_valid(line)] == []
    me = [
        line["device"] if line["event"] == "device" else line["event"] for line in lines if line.get("source") == "me"
    ]
    assert me[0] == "unavailable"
    assert [name is None for name in me[1:]] == [False, True, False, True]


def test_session_audio_v2_shows_a_track_gained_late_opening_on_zeros_its_clock_names():
    session, clock = shown("session-audio/v2/README.md", "Valid, a microphone that waited")
    schema = json.loads((CONTRACTS / "session-audio/v2/session.schema.json").read_text())
    record = json.loads(session)
    assert list(jsonschema.Draft202012Validator(schema).iter_errors(record)) == []
    changed = record["tracks"]["local"]["changed"]
    assert [change["device"] is None for change in changed] == [True, False, True, False]
    reads = jsonschema.Draft202012Validator(json.loads((CONTRACTS / "session-audio/v2/clock.schema.json").read_text()))
    lines = [json.loads(line) for line in clock.splitlines()]
    assert [line for line in lines if not reads.is_valid(line)] == []
    local = [line for line in lines if line["track"] == "local"]
    assert local[0]["silence"][0] == 0
    assert local[1]["sample"] == local[0]["silence"][1]
    # A gap over 1.5 s: zeros that stop 0.5 to 1.5 s short of the clock, placed again by the next point.
    points = [line for line in local if "sample" in line]
    behind = [line["at"] - line["sample"] / 48000 for line in points]
    assert 0.5 <= behind[2] - behind[1] <= 1.5
    assert points[2]["sample"] == [line for line in local if "silence" in line][-1]["silence"][1]
    # A gap under 1.5 s: no silence at all, the point alone says it.
    assert "sample" in local[-2] and "sample" in local[-1]
    assert changed[2]["at"] < local[-1]["at"] and local[-1]["at"] - local[-2]["at"] > 1


def test_recording_v1_shows_listening_in_lines_a_recording_says_and_neither_start_nor_stop():
    reads = jsonschema.Draft202012Validator(json.loads((CONTRACTS / "recording/v1/event.schema.json").read_text()))
    lines = [json.loads(line) for line in shown("recording/v1/README.md", "Valid — listening")[0].splitlines()]
    assert [line for line in lines if not reads.is_valid(line)] == []
    # Only what a recording says too, of its sources: no folder, so no `started`, no `stopped`.
    assert {line["event"] for line in lines} == {"device", "level"}
    assert [line["source"] for line in lines if line["event"] == "device"][:2] == ["me", "others"]


def test_transcript_v1_tells_a_request_refused_from_a_service_that_failed():
    page = (CONTRACTS / "transcript/v1/README.md").read_text()
    section = page.split("## A test of a service", 1)[1].split("\n## ", 1)[0]
    rows = [
        [cell.strip() for cell in line.strip("|").split("|")] for line in section.splitlines() if line.startswith("| `")
    ]
    codes = {code.strip("`"): (cause, does) for code, cause, does in rows}
    assert len(codes) == len(rows)
    # The statuses with no code of their own are refusals of the request, and trying again changes nothing.
    cause, does = codes["provider.refused_request"]
    assert "HTTP 405 to 499, but 408, 425 and 429" in cause
    assert "model" in does and "this computer" in does and "again later" not in does
    # What failed is no refusal, and may pass later; the codes named before are said as they were.
    cause, does = codes["provider.failed"]
    assert "refus" not in cause and does == "Try again later"
    for code, status in (
        ("provider.refused_key", "HTTP 401 or 403"),
        ("provider.no_credit", "HTTP 402"),
        ("provider.unknown_model", "HTTP 404"),
        ("provider.no_times", "HTTP 400"),
        ("provider.too_many", "HTTP 429"),
        ("provider.down", "HTTP 500 to 599"),
    ):
        assert status in codes[code][0], code
    # A meeting's transcript says it too, and a reader that does not know the code still ends on a failure.
    flat = " ".join(section.split())
    assert "A transcript a service was asked for says its cause as a test does" in flat
    assert "no line where a test has none, a refusal in the service's own words (HTTP 400) included" in flat
    assert "With a line or without, it ends in failure" in flat
    assert "A consumer reads a code this page does not list as no code" in flat
    # What passes later is no refusal, and each redirection named keeps its code.
    assert "HTTP 408 and 425 among them" in codes["provider.failed"][0]
    assert "HTTP 300, 301, 302, 303, 307 or 308" in codes["provider.redirected"][0]


def test_recording_v1_shows_listening_say_whether_me_is_a_headset_s():
    reads = jsonschema.Draft202012Validator(json.loads((CONTRACTS / "recording/v1/event.schema.json").read_text()))
    heading = "Valid — listening on a Bluetooth headset's microphone"
    lines = [json.loads(line) for line in shown("recording/v1/README.md", heading)[0].splitlines()]
    assert [line for line in lines if not reads.is_valid(line)] == []
    # `me`'s first device says it is a headset's; `others`' says nothing of it.
    assert lines[0] == {**lines[0], "event": "device", "source": "me", "headset": True}
    assert lines[1]["event"] == "device" and "headset" not in lines[1]


def test_recording_v1_shows_a_track_left_as_wav_kept_later_in_lines_of_its_own():
    reads = jsonschema.Draft202012Validator(json.loads((CONTRACTS / "recording/v1/event.schema.json").read_text()))
    page = (CONTRACTS / "recording/v1/README.md").read_text()
    lines = [json.loads(line) for line in shown("recording/v1/README.md", "Valid — what `keep` prints")[0].splitlines()]
    assert [line for line in lines if not reads.is_valid(line)] == []
    # One line a track, and no line of a recording: nothing here started, nor stopped.
    assert {line["event"] for line in lines} == {"kept"}
    assert len({(line["folder"], line["source"]) for line in lines}) == len(lines)
    # What a track can end as, and never neither: each is shown, and each is said on the page.
    schema = json.loads((CONTRACTS / "recording/v1/event.schema.json").read_text())
    kept = [kind for kind in schema["oneOf"] if kind["properties"]["event"].get("const") == "kept"]
    assert [kind["properties"]["as"]["enum"] for kind in kept] == [["flac", "wav", "both"]]
    assert {line["as"] for line in lines} == {"flac", "wav", "both"}
    # The command is named, and what `record` promises at its end is said for that run.
    section = page.split("## Keeping later", 1)[1].split("\n## ", 1)[0]
    assert "`kitokey-capture keep <sessions-folder>`" in section
    assert "for that run" in page.split("**The tracks final**", 1)[1].split("\n\n", 1)[0]
    # What a consumer leans on while it runs, once it is stopped, and beside another: its lines wrap where they may.
    said = " ".join(section.split())
    assert "the track's WAV, its FLAC, or both, never neither, each whole" in said
    assert "removes the `.flac.part` being written, and ends well, with no `kept` for the track it leaves" in said
    assert "**One program at a time on a session**, `record` at its end included" in said
    # `both` is not always a FLAC equal to its WAV: the WAV is the track, on the page and in the schema.
    assert "or a FLAC found there, not read back equal to it, no other made: the WAV is the track" in said
    assert "The WAV is the track" in kept[0]["properties"]["as"]["description"]
    audio = " ".join((CONTRACTS / "session-audio/v3/README.md").read_text().split())
    assert (
        "- **Later**: a track still WAV after that run may be kept as FLAC by another, `recording/v1`'s `keep`" in audio
    )
    assert "in the same order and under the same rules" in audio.split("- **Later**", 1)[1]
    # What it takes, and nothing else; its end; and who deletes a session waits for it.
    assert (
        "in each session of `session-audio/v3` whose `session.json` says `stopped`, each track that has a WAV" in said
    )
    assert (
        "**Nothing else is touched**: a session of an earlier version, one still recording or ended by a crash" in said
    )
    assert (
        "**Its end is told by its exit status alone**: a success, it went through the folder or stopped as asked"
        in said
    )
    assert "**Whoever deletes a session, or its audio, stops it first and waits for its end**" in said
    assert "only `keep`, when someone starts it, may later take a WAV left there to its FLAC" in " ".join(page.split())
    assert "Nor is `capture.lock`" in audio
    # A FLAC that is not its WAV: both pages say that the WAV alone is the track, and `capture` makes none.
    both = audio.split("- **Both there**", 1)[1].split("- **Killed at any point**", 1)[0]
    assert "does not read back equal to the WAV beside it" in both and "`capture` makes none" in both
    assert "The WAV alone is then the track, never removed for that FLAC" in both
    assert "one found there that is not its WAV is `session-audio/v3`'s to tell (*Both there*)" in said


def test_session_audio_v3_shows_a_meetings_own_models_its_schema_allows():
    reads = jsonschema.Draft202012Validator(json.loads((CONTRACTS / "session-audio/v3/models.schema.json").read_text()))
    documents = [
        json.loads(block) for block in shown("session-audio/v3/README.md", "Valid, a meeting whose own models")
    ]
    assert documents and [document for document in documents if not reads.is_valid(document)] == []
    # Both steps chosen: who hears, with a model of this computer named by its file alone, and who writes.
    assert {"transcription", "minutes"} <= documents[0].keys()
    assert "/" not in documents[0]["transcription"]["model"]
    # The page names the file, and v1's and v2's pages say a meeting of theirs may hold it too.
    for version in ("v1", "v2", "v3"):
        assert "| `models.json` |" in (CONTRACTS / f"session-audio/{version}/README.md").read_text()


def test_posting_v1_shows_a_generic_webhooks_body_its_schema_allows_its_actions_those_of_its_summary():
    reads = jsonschema.Draft202012Validator(json.loads((CONTRACTS / "posting/v1/payload.schema.json").read_text()))
    bodies = [json.loads(block) for block in shown("posting/v1/README.md", "Valid — a generic webhook received")]
    assert len(bodies) == 1 and reads.is_valid(bodies[0])
    # Its actions are the items of its section of actions, each without its bullet; and no word of
    # the transcript or of the front matter but the title.
    body = bodies[0]
    section = body["summary"].split("## Actions\n", 1)[1]
    assert body["actions"] == [line[2:] for line in section.splitlines() if line.startswith("- ")]
    assert set(body) == {"title", "summary", "actions"} and "---" not in body["summary"]
