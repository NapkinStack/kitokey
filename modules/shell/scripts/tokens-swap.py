#!/usr/bin/env python3
"""D120, criterion 1, its mechanical part: each value `ui/window.css` writes out that is EQUAL to a token of its
scale is read from that token instead, so that no pixel moves.

What it does, each time it runs (it is re-run on the default branch rather than merged, as window.css moves):
- adds the 4 px grid's two half steps to `ui/tokens.css`, `--sp-1-5: 6px` and `--sp-2-5: 10px` (Tailwind's
  scale has 1.5 and 2.5; a `.` is not a name's character in CSS unescaped, so `-5`), once;
- in each declaration `tests/look.rs` counts (its `SIZED` properties), writes a literal equal to a token of the
  property's own scale as that token: a margin, a padding or a gap the space scale (`--sp-*`), a radius the radius
  scale (`--r-*`), a font size the type scale (`--fs-*`), a duration or a delay the duration scale (`--d-*`,
  `.2s` being `200ms`); a negative one as `calc(-1 * var(--…))`;
- leaves alone what has no equal token (it stays counted, for the visible changes that follow), the comments,
  and what a `var()` already reads;
- writes the count that remains to `tests/look-outside-tokens.txt`, then makes `design-system/` again with
  `scripts/design-export.py`.

    python3 scripts/tokens-swap.py          # from modules/shell
"""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
WINDOW = HERE / "ui" / "window.css"
TOKENS = HERE / "ui" / "tokens.css"
RATCHET = HERE / "tests" / "look-outside-tokens.txt"

# tests/look.rs's lists, the same words.
SIZED = {
    "font", "font-size", "border-radius", "border-top-left-radius", "border-top-right-radius",
    "border-bottom-left-radius", "border-bottom-right-radius", "box-shadow", "transition", "transition-duration",
    "transition-delay", "animation", "animation-duration", "animation-delay", "margin", "margin-top",
    "margin-right", "margin-bottom", "margin-left", "padding", "gap", "row-gap", "column-gap",
}
PLAIN = {"0", "1px", "2px", "100%", "50%"}
HALF_STEPS = {"--sp-1-5": ("6px", "--sp-1"), "--sp-2-5": ("10px", "--sp-2")}
WORD = re.compile(r"[^\s,()/]+")


def blanked(css: str) -> str:
    """The style with its comments as spaces, each offset where it was."""
    return re.sub(r"/\*.*?\*/", lambda found: re.sub(r"[^\n]", " ", found[0]), css, flags=re.S)


def with_half_steps(tokens: str) -> str:
    for name, (value, after) in HALF_STEPS.items():
        if f"{name}:" in tokens:
            continue
        tokens, done = re.subn(rf"({re.escape(after)}: [^;]+;)", rf"\1 {name}: {value};", tokens, count=1)
        if not done:
            sys.exit(f"tokens.css: {after} not found, {name} not added")
    return tokens


def scales(tokens: str) -> dict[str, dict[str, str]]:
    """Each scale, its value → its name, as tokens.css's first :root writes them."""
    found: dict[str, dict[str, str]] = {"sp": {}, "r": {}, "fs": {}, "d": {}}
    for name, family, value in re.findall(r"(--(sp|r|fs|d)-[\w-]+)\s*:\s*([^;]+);", blanked(tokens)):
        found[family].setdefault(value.strip().lower(), name)
    return found


def family(prop: str) -> str:
    if prop.startswith(("margin", "padding")) or prop.endswith("gap"):
        return "sp"
    if "radius" in prop:
        return "r"
    if prop in ("font", "font-size"):
        return "fs"
    return "d"


def as_ms(word: str) -> str | None:
    found = re.fullmatch(r"(\d*\.?\d+)(ms|s)", word)
    return found and f"{float(found[1]) * (1000 if found[2] == 's' else 1):g}ms"


def token_for(prop: str, word: str, scale: dict[str, dict[str, str]]) -> str | None:
    negative, bare = word.startswith("-"), word.lstrip("-")
    if bare in PLAIN or not re.fullmatch(r"\d*\.?\d+[a-z%]+", bare) or float(re.match(r"\d*\.?\d+", bare)[0]) == 0:
        return None
    kind = family(prop)
    name = scale[kind].get(as_ms(bare) if kind == "d" else bare)
    if name is None:
        return None
    return f"calc(-1 * var({name}))" if negative else f"var({name})"


def swapped_value(prop: str, value: str, scale: dict[str, dict[str, str]]) -> str:
    out, at = [], 0
    reads = [(found.start(), found.end()) for found in re.finditer(r"var\([^)]*\)", value)]
    for found in WORD.finditer(value):
        if any(start <= found.start() < end for start, end in reads):
            continue
        token = token_for(prop, found[0], scale)
        if token:
            out += [value[at:found.start()], token]
            at = found.end()
    return "".join(out) + value[at:]


def swapped(css: str, scale: dict[str, dict[str, str]]) -> str:
    plain, edits = blanked(css), []
    for body in re.finditer(r"\{([^{}]*)\}", plain):
        start = body.start(1)
        for one in re.finditer(r"([^;]+)", body[1]):
            if ":" not in one[0]:
                continue
            prop, value = one[0].split(":", 1)
            prop = prop.strip().lower()
            if prop not in SIZED:
                continue
            at = start + one.start() + len(one[0]) - len(value)
            original = css[at:at + len(value)]
            if "/*" in original:  # a comment inside the value: left for a hand
                continue
            new = swapped_value(prop, original, scale)
            if new != original:
                edits.append((at, at + len(value), new))
    for begin, end, new in reversed(edits):
        css = css[:begin] + new + css[end:]
    return css


def count(css: str) -> int:
    """tests/look.rs's `outside_the_tokens`, its count alone; the test checks the two agree."""
    found = 0
    for body in re.finditer(r"([^{}]*)\{([^{}]*)\}", blanked(css)):
        for one in body[2].split(";"):
            if ":" not in one:
                continue
            prop, value = (part.strip() for part in one.split(":", 1))
            value = value.lower()
            if prop.startswith("--"):
                found += 1
                continue
            for word in re.split(r"[\s,()/]+", value):
                hexed = word.startswith("#") and len(word) in (4, 5, 7, 9) and all(c in "0123456789abcdef" for c in word[1:])
                found += hexed or word in ("rgb", "rgba", "hsl", "hsla", "color-mix")
            if prop not in SIZED:
                continue
            bare = value
            while "var(" in bare:
                at = bare.find("var(")
                end = bare.find(")", at)
                bare = bare[:at] + " " + (bare[end + 1:] if end >= 0 else "")
            for word in filter(None, re.split(r"[\s,()/]+", bare)):
                digits = word.rstrip("abcdefghijklmnopqrstuvwxyz%")
                number, unit = digits.lstrip("-"), word[len(digits):]
                try:
                    zero = float(number) == 0.0
                except ValueError:
                    continue
                if (unit or prop == "font-size") and word.lstrip("-") not in PLAIN and not zero:
                    found += 1
    return found


def expanded(css: str, tokens: str) -> str:
    """The style with each scale's `var()` written as its value and each duration in ms: two styles that expand
    alike draw alike, no element setting a scale's token for itself."""
    value = {name: v.strip() for name, _, v in re.findall(r"(--(sp|r|fs|d)-[\w-]+)\s*:\s*([^;]+);", blanked(tokens))}
    css = re.sub(r"calc\(-1 \* var\((--[\w-]+)\)\)", lambda found: "-" + value[found[1]], css)
    css = re.sub(r"var\((--(?:sp|r|fs|d)-[\w-]+)\)", lambda found: value[found[1]], css)
    return re.sub(r"(?<![\w.-])(\d*\.?\d+)s\b", lambda found: f"{float(found[1]) * 1000:g}ms", css)


def main() -> None:
    tokens = with_half_steps(TOKENS.read_text())
    before = WINDOW.read_text()
    after = swapped(before, scales(tokens))
    if expanded(after, tokens) != expanded(before, tokens):
        sys.exit("window.css: the swapped style does not expand to the one it was: nothing written")
    TOKENS.write_text(tokens)
    WINDOW.write_text(after)
    RATCHET.write_text(f"{count(after)}\n")
    print(f"window.css: {count(before)} values outside tokens.css, {count(after)} now")
    subprocess.run([sys.executable, str(HERE / "scripts" / "design-export.py")], check=True, cwd=HERE)


if __name__ == "__main__":
    main()
