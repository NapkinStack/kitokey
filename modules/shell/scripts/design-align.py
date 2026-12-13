"""Each token of the accepted v5 prototype against `ui/tokens.css`'s, resolved to its value, light and dark (D177).
Run from `modules/shell`:

    python3 -I scripts/design-align.py [<prototype tokens> <tokens.css>]

The prototype's tokens are `tests/v5-tokens.css`, its two `:root` blocks as v5 writes them; the head's are
`ui/tokens.css`. It prints each difference and fails on one; a token `KEPT` names is printed with its reason and
not counted. A prototype name the map leaves out is compared under its own name.

Written on 2026-11-27 for #1298 outside the repository, brought in by D177: the code follows v5 (the decider,
2026-12-12).
"""
import os
import re
import sys

# Prototype names (v5) -> tokens.css roles (D120).
MAP = {
    "--bg-canvas": "--color-canvas", "--bg-surface": "--color-surface", "--bg-sunken": "--color-sunken",
    "--bg-raised": "--color-raised", "--bg-hover": "--color-hover", "--bg-pressed": "--color-pressed",
    "--bg-tint": "--color-tint", "--border-subtle": "--color-divider", "--border-control": "--color-edge",
    "--text-primary": "--color-text", "--text-secondary": "--color-text-soft", "--text-tertiary": "--color-text-faint",
    "--accent": "--color-accent", "--accent-hover": "--color-accent-hover", "--on-accent": "--color-on-accent",
    "--success": "--color-success", "--warning": "--color-warning", "--warning-bg": "--color-warning-ground",
    "--record": "--color-record", "--private": "--color-private", "--private-bg": "--color-private-ground",
    "--track-me": "--color-voice-you", "--track-others": "--color-voice-others", "--scrim": "--color-scrim",
    "--display": "--font-display", "--focus": "--color-accent",
}

# The tokens the head keeps apart from v5, each with its reason (D177, the decider's choice (a), 2026-12-13).
KEPT = {
    "--text-tertiary": "WCAG 2.2 SC 1.4.3 asks 4.5:1; v5's #6B7385 gives 4.44 on --color-canvas, 4.25 on "
                       "--color-sunken and 4.24 on --color-tint in the light theme; the head's #5F6777 gives 5.07 "
                       "at least (tests/look.rs)",
}

DECL = r"(--[\w-]+):\s*([^;]+);"
HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def decls(text):
    return dict(re.findall(DECL, text))


def resolve(env, value):
    for _ in range(6):
        value = re.sub(r"var\((--[\w-]+)\)", lambda m: env.get(m.group(1), m.group(0)), value)
    return value.replace(" ", "").lower()


def themes(text):
    """The light declarations (every top-level `:root` block) and the dark ones over them."""
    light = {}
    for block in re.findall(r"(?:^|\n):root \{([^}]*)\}", text):
        light.update(decls(block))
    dark = {**light, **decls(re.search(r':root\[data-theme="dark"\] \{([^}]*)\}', text).group(1))}
    return light, dark


def differences(proto_text, tokens_text):
    """Each difference: (theme, prototype name, head name, prototype value, head value)."""
    p_light, p_dark = themes(proto_text)
    t_light, t_dark = themes(tokens_text)
    found = []
    for name in p_light:
        target = MAP.get(name, name)
        for theme, pe, te in (("light", p_light, t_light), ("dark", p_dark, t_dark)):
            a = resolve(pe, pe[name])
            b = resolve(te, f"var({target})") if target in te else "ABSENT"
            if a != b:
                found.append((theme, name, target, a, b))
    return found


def main(proto_path, tokens_path):
    with open(proto_path, encoding="utf-8") as proto, open(tokens_path, encoding="utf-8") as tokens:
        found = differences(proto.read(), tokens.read())
    counted = 0
    for theme, name, target, a, b in found:
        if name in KEPT:
            print(f"kept  {theme:5} {name:18} prototype={a} head({target})={b}: {KEPT[name]}")
            continue
        counted += 1
        print(f"{theme:5} {name:18} prototype={a:30} head({target})={b}")
    print(f"{counted} difference(s)")
    return 1 if counted else 0


if __name__ == "__main__":
    args = sys.argv[1:] or [os.path.join(HERE, "tests", "v5-tokens.css"), os.path.join(HERE, "ui", "tokens.css")]
    sys.exit(main(*args))
