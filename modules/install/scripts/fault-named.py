"""A fault made on purpose (D262): a packaged kitokey-transcription, given a model whisper.cpp stops on, says where in one
line (D267); the symbols kept with that package give the place its function, its file and its line.

Usage: fault-named.py <kitokey-transcription> <the symbols' .zip>
"""
import json
import os
import re
import struct
import subprocess
import sys
import tempfile

program, symbols = (os.path.abspath(path) for path in sys.argv[1:3])
# A sound with nothing in it: its sizes unknown, as a file still being written.
EMPTY = b"RIFF\xff\xff\xff\xffWAVEfmt " + struct.pack("<IHHIIHH", 16, 1, 2, 48000, 288000, 6, 24) + b"data\xff\xff\xff\xff"
# A model's header, ggml's, whose last number names a form of numbers whisper.cpp does not know: it stops on its own check.
HEADER = (0x67676D6C, 51865, 1500, 384, 6, 4, 448, 384, 6, 4, 80, 999)
# A meeting as capture leaves one (contract session-audio/v2).
SESSION = {"contract": "session-audio/v2", "started": "2026-12-24T10:00:00+01:00", "stopped": "2026-12-24T10:01:00+01:00",
           "tracks": {"local": {"device": "Mic"}, "remote": {"device": "Speakers"}}}

with tempfile.TemporaryDirectory() as folder:
    model = os.path.join(folder, "model.bin")
    for name, content in (("session.json", json.dumps(SESSION).encode()), ("local.wav", EMPTY), ("remote.wav", EMPTY), ("clock.jsonl", b""),
                          ("model.bin", struct.pack("<12i", *HEADER))):
        with open(os.path.join(folder, name), "wb") as file:
            file.write(content)
    ended = subprocess.run([program, folder, "--model", model], capture_output=True, timeout=120,
                           env={**os.environ, "KITOKEY_LOG_DIR": os.path.join(folder, "logs")})
said = re.search(rb"^kitokey-fault: 1 kind=abort code=\S+ module=(\S+) offset=(0x[0-9a-f]+)", ended.stderr, re.M)
if not said:
    sys.exit(f"fault-named: no place said, ended with {ended.returncode}: {ended.stderr[-600:].decode(errors='replace')}")
module, offset = (part.decode() for part in said.groups())
print(f"{module} {offset}")
named = subprocess.run([sys.executable, os.path.join(os.path.dirname(os.path.abspath(__file__)), "symbols.py"), "name", symbols,
                        module, offset], capture_output=True, text=True, timeout=600)
print(named.stdout + named.stderr)
# whisper.cpp's own code, its file and its line: the place that asked for the stop.
if named.returncode or not re.search(r"^.*(?:whisper|ggml)\S*\.(?:c|cpp|h):[1-9]", named.stdout, re.M):
    sys.exit("fault-named: the symbols do not give whisper.cpp's function, file and line")
