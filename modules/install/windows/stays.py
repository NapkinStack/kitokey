"""The folders docs/privacy.md and docs/support.md say stay on Windows after Kitokey is removed (D286).

stays.py: prints them, one a line, as `%LOCALAPPDATA%\\Kitokey`; fails when the two pages, or a page's two
languages, do not name the same. windows/trial.ps1 compares them with what does stay.
"""
import pathlib
import re
import sys

DOCS = pathlib.Path(__file__).resolve().parents[3] / "docs"
HALVES = ("## English", "## Français")


def named(text):
    """The folders each language's half names."""
    english, french = (text.index(f"\n{half}\n") for half in HALVES)
    return {half: set(re.findall(r"`(%(?:LOCAL)?APPDATA%\\[^`]+)`", part))
            for half, part in zip(HALVES, (text[english:french], text[french:]))}


def agreed(pages):
    """The folders every page names in both languages; ValueError when one differs, or names none."""
    said = {f"{page}, {half[3:]}": folders for page, text in pages.items() for half, folders in named(text).items()}
    first = next(iter(said.values()))
    if not first or any(folders != first for folders in said.values()):
        raise ValueError("the pages do not name the same folders: "
                         + " · ".join(f"{where}: {', '.join(sorted(folders)) or 'none'}" for where, folders in said.items()))
    return sorted(first)


if __name__ == "__main__":
    try:
        print("\n".join(agreed({page: (DOCS / page).read_text(encoding="utf-8") for page in ("privacy.md", "support.md")})))
    except ValueError as error:
        sys.exit(str(error))
