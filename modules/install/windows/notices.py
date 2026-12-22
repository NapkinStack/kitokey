"""What a package of Kitokey owes the authors of what it ships (D102), as Windows' zip and package
lay it beside the programs: Kitokey's LICENSE, where the MPL crates' sources are, and each
program's THIRD-PARTY-NOTICES.html, which its module's release left in the artefacts, named by the
program; and kitokey-voices', which transcription's release left beside its own (D245), and kitokey-llm's, which scripts/release.sh left in the artefacts' llm/ (ADR-0020). mac/build.sh,
deb/build.sh and kitokey.spec lay the same names; scripts/test.sh reads them all.
"""
import os

HERE = os.path.dirname(os.path.abspath(__file__))
# The repository's LICENSE, and install's own notices.
LICENSE = os.path.join(HERE, "..", "..", "..", "LICENSE")
MPL = os.path.join(HERE, "..", "notices", "MPL-SOURCES.txt")
# Each module's page, by the program it ships.
PAGES = (("shell", "kitokey"), ("capture", "kitokey-capture"),
         ("transcription", "kitokey-transcription"), ("summary", "kitokey-summary"),
         ("export", "kitokey-export"), ("send", "kitokey-send"))


def files(artefacts):
    """(the file to read, its name in the package), for each one owed."""
    owed = [(LICENSE, "LICENSE.txt"), (MPL, "MPL-SOURCES.txt")]
    owed += [(os.path.join(artefacts, module, "THIRD-PARTY-NOTICES.html"), f"THIRD-PARTY-NOTICES-{program}.html")
             for module, program in PAGES]
    owed.append((os.path.join(artefacts, "transcription", "THIRD-PARTY-NOTICES-kitokey-voices.html"), "THIRD-PARTY-NOTICES-kitokey-voices.html"))
    owed.append((os.path.join(artefacts, "llm", "THIRD-PARTY-NOTICES-kitokey-llm.txt"), "THIRD-PARTY-NOTICES-kitokey-llm.txt"))
    return owed
