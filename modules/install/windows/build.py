"""Run on Windows by scripts/release.sh: Kitokey-<version>-windows-x64.zip from the artefacts
each module's release left — the seven programs side by side in one folder, where the shell looks
for them (D53). No installer, no signature: the colleague unpacks it and opens kitokey.exe; the
Store's package is msix.py's (D54).

Usage: build.py <artefacts> <version> <out>
"""
import os
import sys
import zipfile

import llm
import notices as owed

sys.path.append(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "scripts"))
import programs

PROGRAMS = ("shell/kitokey.exe", "capture/kitokey-capture.exe",
            "transcription/kitokey-transcription.exe", "transcription/kitokey-voices.exe", "summary/kitokey-summary.exe", "export/kitokey-export.exe", "send/kitokey-send.exe")

artefacts, version, out = sys.argv[1:4]
laid = llm.laid(artefacts)
# No program the shell starts is missing (D245).
programs.refuse("windows", os.path.join(artefacts, PROGRAMS[0]), [os.path.basename(name) for name in PROGRAMS] + [name for _, name in laid])
path = os.path.join(out, f"Kitokey-{version}-windows-x64.zip")
with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as archive:
    for program in PROGRAMS:
        archive.write(os.path.join(artefacts, program), f"Kitokey/{program.split('/')[1]}")
    # What the programs owe the authors of what they ship, beside them (D102).
    for source, name in owed.files(artefacts):
        archive.write(source, f"Kitokey/{name}")
    # kitokey-llm and what it loads, beside the shell, which starts it (ADR-0020).
    for source, name in laid:
        archive.write(source, f"Kitokey/{name}")
print(path)
