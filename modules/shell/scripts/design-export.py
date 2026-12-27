"""Writes Kitokey's design system out of its code (D120, criterion 5): `design-system/`, from `ui/tokens.css` and
`ui/components.css`, which stay the one source; the recording bar's pattern from `ui/window.css`'s bar rules (D167). Run from `modules/shell`:

    python3 scripts/design-export.py

It writes:
- `design-system/tokens.css`, `ui/tokens.css` as it is;
- `design-system/tokens.json`, the tokens in the W3C Design Tokens format (DTCG), the dark theme in each colour's
  `$extensions["com.kitokey"].dark`;
- `design-system/project/`, what Claude Design's « Design System » reads as it is (`editing: code`): its index
  `design-system.json`, `tokens.json` in lists (each token's CSS variable `--<name>`, the names components.css
  reads), `README.md` (the brand book), `fonts/`, and per component its `README.md` and `preview.html`, with
  `components/bundle.css` = `ui/components.css`.

Made again after any change of tokens.css or components.css: `tests/design.rs` fails until it is. The commit
named is the one the export is made from (`HEAD`), its date the date written: the same code, the same files.

    python3 scripts/design-export.py --check

makes the export in a folder of its own and compares it with `design-system/`, file by file, the stamp alone
excepted (the commit, its date, the branch, `lastChange`): it names each file that differs and fails (D148).
"""

import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
UI = HERE / "ui"
OUT = HERE / "design-system"
FONT = "bricolage-latin-600-700.woff2"

# What each role says (PDR-0008), for the page and the W3C file.
USAGE = {
    "color-canvas": "The window's ground.",
    "color-surface": "A card, a panel, a field: what sits on the canvas.",
    "color-sunken": "A well in a surface: a search field, a track.",
    "color-raised": "A dialog, a menu: what floats above.",
    "color-hover": "A secondary control under the pointer.",
    "color-pressed": "A secondary control pressed.",
    "color-tint": "The accent's ground: a chosen card, an information banner.",
    "color-divider": "A line that divides, and only that.",
    "color-edge": "A control's edge, 3:1 on each ground.",
    "color-text": "The words.",
    "color-text-soft": "Secondary words: a hint, a date, a detail.",
    "color-text-faint": "Tertiary words, on any ground at 4.5:1.",
    "color-accent": "Links, focus, the primary action; « Vous ».",
    "color-accent-hover": "The primary action under the pointer.",
    "color-on-accent": "Words on the accent.",
    "color-success": "Ready, sent, saved: success alone, never a voice.",
    "color-success-ground": "A success chip's ground, opaque: its words keep 4.5:1 on any page.",
    "color-warning": "A warning's icon and words.",
    "color-warning-ground": "A warning's ground.",
    "color-record": "A recording: its live dot. Red says a recording or a deletion, nothing else.",
    "color-destructive": "A deletion's button, always confirmed, « Annuler » focused.",
    "color-on-destructive": "Words on a deletion's button.",
    "color-private": "« Confidentielle », with the lock: its pill, its banner. Nowhere else.",
    "color-private-ground": "The ground of « Confidentielle »'s banner.",
    "color-voice-you": "« Vous »: the microphone, in the waveform, the meters, the transcript.",
    "color-voice-others": "« Les autres »: the call's sound; teal in light, golden amber in dark.",
    "color-scrim": "Behind a modal dialog.",
}


def git(*args: str) -> str:
    return subprocess.run(["git", *args], cwd=HERE, capture_output=True, text=True, check=True).stdout.strip()


def rules(css: str) -> list[tuple[str, str]]:
    """Each rule's selector and body, comments aside; a rule inside `@media` keeps the query in its selector."""
    css = re.sub(r"/\*.*?\*/", "", css, flags=re.S)
    found = []
    for rule in css.split("}"):
        if "{" in rule:
            selector, body = rule.rsplit("{", 1)
            found.append((" ".join(selector.split()), body))
    return found


def declarations(body: str) -> dict[str, str]:
    return {name.strip(): value.strip() for name, value in (one.split(":", 1) for one in body.split(";") if ":" in one)}


def themes(css: str) -> tuple[dict[str, str], dict[str, str]]:
    """The custom properties, light (`:root`) and dark (Settings' dark laid over them), without their `--`."""
    light, dark = {}, {}
    for selector, body in rules(css):
        into = light if selector == ":root" else dark if selector == ':root[data-theme="dark"]' else None
        if into is not None:
            into.update({name[2:]: value for name, value in declarations(body).items() if name.startswith("--")})
    return light, {**light, **dark}


def hex_of(value: str) -> str:
    """`#RRGGBB` as it is; `rgb(r g b / a)` as `#RRGGBBAA`."""
    value = value.strip()
    if value.startswith("#"):
        return value.upper()
    found = re.fullmatch(r"rgb\(\s*(\d+)\s+(\d+)\s+(\d+)\s*/\s*([\d.]+)\s*\)", value)
    if not found:
        raise ValueError(f"no colour the export can write: {value}")
    r, g, b, a = int(found[1]), int(found[2]), int(found[3]), float(found[4])
    return f"#{r:02X}{g:02X}{b:02X}{round(a * 255):02X}"


def alias_or_hex(value: str) -> str:
    """A role's value for the page: `{name}` for `var(--name)`, else its colour."""
    found = re.fullmatch(r"var\(--([A-Za-z0-9_.-]+)\)", value.strip())
    return "{" + found[1] + "}" if found else hex_of(value)


def shadow_of(value: str) -> str:
    """A box-shadow with its colours as `#RRGGBBAA`."""
    return re.sub(r"rgb\([^)]*\)", lambda found: hex_of(found[0]), value)


def shadow_dtcg(value: str) -> list[dict]:
    """A box-shadow as the W3C format writes one: a layer each, offsets, blur, spread, colour, inset."""
    layers = []
    for layer in re.split(r",(?![^(]*\))", value):
        colour = re.search(r"rgb\([^)]*\)", layer)[0]
        words = layer.replace(colour, " ").split()
        inset = "inset" in words
        lengths = [word for word in words if word != "inset"]
        lengths += ["0"] * (4 - len(lengths))
        layers.append({"color": hex_of(colour), "offsetX": lengths[0], "offsetY": lengths[1],
                       "blur": lengths[2], "spread": lengths[3], "inset": inset})
    return layers


def expand(value: str, light: dict[str, str]) -> str:
    """A value with the `var(--…)` it reads written out: the page takes no var()."""
    return re.sub(r"var\(--([A-Za-z0-9_.-]+)\)", lambda found: expand(light[found[1]], light), value)


def tokens(css: str) -> dict:
    light, dark = themes(css)
    colours, shadows, families = [], [], {}
    scales = {"spacing": [], "radius": [], "fontSize": [], "duration": [], "easing": []}
    prefix = {"sp-": "spacing", "r-": "radius", "fs-": "fontSize", "d-": "duration", "ease-": "easing"}
    for name, value in light.items():
        if name == "color-scheme":
            continue
        if value.startswith("#"):
            colours.append({"name": name, "value": {"light": value.upper(), "dark": value.upper()},
                            "usage": "A primitive of the palette: read through a role, never by a component."})
        elif name.startswith("color-"):
            colours.append({"name": name, "value": {"light": alias_or_hex(value), "dark": alias_or_hex(dark[name])},
                            "usage": USAGE[name]})
        elif re.fullmatch(r"e\d", name):
            shadows.append({"name": name, "value": {"light": shadow_of(value), "dark": shadow_of(dark[name])},
                            "usage": "An elevation: e1 a card, e2 a toast, e3 a dialog."})
        elif name.startswith("font-"):
            families[name[len("font-"):]] = expand(value, light)
        elif family := next((family for start, family in prefix.items() if name.startswith(start)), None):
            scales[family].append({"name": name, "value": value})
        # Else one of the window's older names (--ground, --ink…): no component reads them, the export leaves them out.
    return {"colours": colours, "shadows": shadows, "families": families, "scales": scales, "light": light, "dark": dark}


def project_tokens(read: dict, ref: str) -> dict:
    return {
        "name": "Kitokey",
        "version": 1,
        "meta": {"source": "github", "repo": "NapkinStack/kitokey", "ref": ref,
                 "paths": {"tokens": ["modules/shell/ui/tokens.css"], "components": ["modules/shell/ui/components.css"]}},
        "color": {"themes": [{"id": "light", "name": "Clair"}, {"id": "dark", "name": "Sombre"}], "tokens": read["colours"]},
        "shadow": {"tokens": read["shadows"]},
        "spacing": {"tokens": read["scales"]["spacing"]},
        "radius": {"tokens": read["scales"]["radius"]},
        "fontSize": {"tokens": read["scales"]["fontSize"]},
        "duration": {"tokens": read["scales"]["duration"]},
        "easing": {"tokens": read["scales"]["easing"]},
        "type": {"fonts": [{"family": "Bricolage Grotesque", "file": f"fonts/{FONT}", "weight": "600 700"}],
                 "families": read["families"], "groups": []},
    }


def dtcg(read: dict) -> dict:
    """The W3C Design Tokens format: a group per kind, aliases `{color.<name>}`."""
    def colour(value: str) -> str:
        return "{color." + value[1:] if value.startswith("{") else value
    colours = {}
    for token in read["colours"]:
        light, dark = (colour(token["value"][theme]) for theme in ("light", "dark"))
        colours[token["name"]] = {"$type": "color", "$value": light, "$description": token["usage"]}
        if dark != light:
            colours[token["name"]]["$extensions"] = {"com.kitokey": {"dark": dark}}
    def dimension(family: str) -> dict:
        return {token["name"]: {"$type": "dimension", "$value": token["value"]} for token in read["scales"][family]}
    shadows = {}
    for token in read["shadows"]:
        name = token["name"]
        shadows[name] = {"$type": "shadow", "$value": shadow_dtcg(read["light"][name]),
                         "$extensions": {"com.kitokey": {"dark": shadow_dtcg(read["dark"][name])}}}
    return {
        "color": colours,
        "shadow": shadows,
        "spacing": dimension("spacing"),
        "radius": dimension("radius"),
        "fontSize": dimension("fontSize"),
        "duration": {token["name"]: {"$type": "duration", "$value": token["value"]} for token in read["scales"]["duration"]},
        "easing": {token["name"]: {"$type": "cubicBezier",
                                   "$value": [float(n) for n in re.findall(r"[\d.]+", token["value"])]}
                   for token in read["scales"]["easing"]},
        "fontFamily": {key: {"$type": "fontFamily", "$value": [face.strip().strip('"') for face in value.split(",")]}
                       for key, value in read["families"].items()},
    }


BOOK = """# Kitokey — design system

Exported from the code by `modules/shell/scripts/design-export.py`, from commit `{sha}` ({date}). The code is the
source: `modules/shell/ui/tokens.css` and `ui/components.css`. A design explored here comes back as a pull request on
those two files, never as an edit of this export.

## Principles

- **A colour is a role, and says one thing** (PDR-0008). « Vous » is the accent's blue (`color-voice-you`); « Les
  autres » teal in the light theme, golden amber in the dark one (`color-voice-others`). Red says a recording — its
  live dot, `color-record` — or a deletion — its button, `color-destructive`, always confirmed with « Annuler »
  focused —, and nothing else. Violet with the lock says « Confidentielle » (`color-private`), and nothing else.
  Green says success alone (`color-success`), never a voice.
- **A component reads roles and scales**, never a primitive (`gray-*`, `slate-*`, `blue-*`…) nor a value.
- **Words reach 4.5:1** on what they are written on, an edge, a voice's trace and the focus ring 3:1 (WCAG 2.2),
  in both themes; `tests/look.rs` holds each pair.
- **A control is 32 px high** (`sp-8`), on the 4 px grid (`sp-1` to `sp-8`).
- **Titles in Bricolage Grotesque** (`font-display`, weights 600 to 700, SIL OFL 1.1); every other word in the
  system's face (`font-text`).
- **The platform's own controls first**: a native radio in its label, the platform's modal `<dialog>`.

## The themes

`Clair` and `Sombre`: each role names its value in both. The window follows the system's theme unless Settings
choose one.

## Left out of this export

The window's older names (`--ground`, `--ink`, `--soft`…), which no component reads: they go as each screen comes
over to the components (cycle 12, D121 to D125).
"""

# Lucide's icons the previews draw (ISC, `ui/LUCIDE-LICENSE`), as the page draws them: no file fetched.
def svg(*shapes: str) -> str:
    return ('<svg viewBox="0 0 24 24" aria-hidden="true">' + "".join(
        shape if shape.startswith("<") else f'<path d="{shape}"/>' for shape in shapes) + "</svg>")


INFO = svg('<circle cx="12" cy="12" r="10"/>', "M12 16v-4", "M12 8h.01")
LOCK = svg('<rect width="18" height="11" x="3" y="11" rx="2" ry="2"/>', "M7 11V7a5 5 0 0 1 10 0v4")
ALERT = svg("m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3", "M12 9v4", "M12 17h.01")
CHECK = svg("M20 6 9 17l-5-5")
DRIVE = svg("M10 16h.01", "M2.212 11.577a2 2 0 0 0-.212.896V18a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-5.527a2 2 0 0 0-.212-.896L18.55 5.11A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z", "M21.946 12.013H2.054", "M6 16h.01")
GLOBE = svg('<circle cx="12" cy="12" r="10"/>', "M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20", "M2 12h20")
REDO = svg("M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8", "M3 3v5h5")
FILE = svg("M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z", "M14 2v5a1 1 0 0 0 1 1h5", "M10 9H8", "M16 13H8", "M16 17H8")

COMPONENTS = {
    "Button": ("Buttons", 150, """A button does one thing, said in its words. Primary for the one action a view is for; secondary on
the surface; ghost, words alone; icon, a square whose name is in `aria-label` and its tooltip; destructive for a
deletion, red (`color-destructive`), always confirmed in a dialog whose « Annuler » is focused. 32 px high; small, 28 px, on a compact surface such as the
recording bar (D168).
""", """<div style="display:flex;flex-wrap:wrap;gap:12px;padding:16px;background:var(--color-canvas)">
  <button type="button" class="button primary">Enregistrer</button>
  <button type="button" class="button secondary">Ouvrir le dossier</button>
  <button type="button" class="button ghost">Annuler</button>
  <button type="button" class="button destructive">Mettre à la corbeille</button>
  <button type="button" class="button primary" disabled>Démarrage…</button>
  <button type="button" class="button secondary small">Jouer un son de test</button>
</div>"""),
    "Banner": ("Feedback", 210, """A banner says what holds for the whole page, with its icon: information (`color-tint`), « Confidentielle »
(`color-private-ground`, the lock), a warning (`color-warning-ground`). Never red. It always carries its tone class.
""", """<div style="display:grid;gap:12px;padding:16px;background:var(--color-canvas)">
  <div class="banner info">""" + INFO + """<p>Vous pourrez la restaurer depuis la corbeille de votre système.</p></div>
  <div class="banner private">""" + LOCK + """<p>Cette réunion reste sur cet ordinateur</p></div>
  <div class="banner warning">""" + ALERT + """<p>Rédigé par une IA : relisez-le avant de le partager.</p></div>
</div>"""),
    "Dialog": ("Overlays", 250, """A dialog asks one question: the platform's modal `<dialog>`, its title in the titles' face, the safe
answer first and focused, Escape answering no, the focus back where it was. A deletion's answer is destructive.
""", """<div style="padding:16px;background:var(--color-canvas)">
  <div class="dialog" role="group" aria-label="Mettre cette réunion à la corbeille ?">
    <h2>Mettre cette réunion à la corbeille ?</h2>
    <p>Vous pourrez la restaurer depuis la corbeille de votre système.</p>
    <div class="actions"><button type="button" class="button secondary">Annuler</button><button type="button" class="button destructive">Mettre à la corbeille</button></div>
  </div>
</div>"""),
    "EngineCard": ("Choices", 640, """An engine card offers an engine for a job: a native radio in its label, its name, where it runs, its
state (ready, to download, to install, to set up), its details folded. A group per job, in a fieldset whose
legend names the job. A state that asks something stays selectable. In Settings (D223), two cards per step, « On this
computer » and « Online service or your server »: what leaves, the model under the name; a step done here alone has one
card, no radio.
""", """<div style="padding:16px;background:var(--color-canvas)">
  <fieldset class="engine-cards"><legend>Moteur de rédaction</legend>
    <div class="engine-card" data-state="ready" data-where="here"><label><input type="radio" name="w" checked><span class="name">Auto</span><span class="default chip accent">Par défaut</span><span class="where">Aujourd’hui Qwen3 8b</span><span class="state chip success">Prêt</span></label><details><summary>Détails</summary><p class="detail">qwen3:8b</p></details></div>
    <div class="engine-card" data-state="download" data-where="here"><label><input type="radio" name="w"><span class="name">Sur cet ordinateur</span><span class="where">Sur cet ordinateur</span><span class="state chip neutral">À télécharger · 5,2 Go</span></label><details><summary>Détails</summary><p class="detail">qwen3:8b</p></details></div>
    <div class="engine-card" data-state="setup" data-where="online"><label><input type="radio" name="w"><span class="name">Service en ligne</span><span class="where">En ligne</span><span class="state chip neutral">À configurer</span></label><details><summary>Détails</summary></details></div>
  </fieldset>
  <fieldset class="engine-cards two" aria-label="Transcription">
    <div class="engine-card" data-state="download" data-where="here"><label><input type="radio" name="t" checked><span class="name">Sur cet ordinateur</span><span class="default chip accent">Par défaut</span><span class="where">Rien de vos réunions ne part pour cette étape.</span><span class="state chip neutral">À télécharger · 488 Mo</span></label><div class="model"><b>Whisper small</b></div></div>
    <div class="engine-card" data-state="setup" data-where="online"><label><input type="radio" name="t"><span class="name">Service en ligne ou votre serveur</span><span class="where">Le son et le contexte de la réunion partent.</span><span class="state chip neutral">À configurer</span></label></div>
  </fieldset>
  <fieldset class="engine-cards two" aria-label="Voix">
    <div class="engine-card" data-state="ready" data-where="here"><label><input type="radio" name="v" checked><span class="name">Sur cet ordinateur</span><span class="default chip accent">Par défaut</span><span class="where">Rien de vos réunions ne part pour cette étape.</span><span class="state chip success">Prêt</span></label><div class="model"><b>3D-Speaker CAM++</b></div></div>
    <div class="engine-card" data-state="setup" data-where="online"><label><input type="radio" name="v"><span class="name">Service en ligne ou votre serveur</span><span class="where">Seul le son de l’appel part, jamais celui de votre micro.</span><span class="state chip neutral">À configurer</span></label></div>
  </fieldset>
</div>"""),
    "Chip": ("Feedback", 90, """A chip says a short fact on an item, in one of five tones: neutral; accent, « Par défaut »; success, ready
or sent (`color-success-ground`, opaque); private, « Confidentielle » with the lock; warning, what is missing. Always
with its tone class. 24 px high.
""", """<div style="display:flex;flex-wrap:wrap;gap:12px;padding:16px;background:var(--color-canvas)">
  <span class="chip neutral">Transcription</span>
  <span class="chip accent">Par défaut</span>
  <span class="chip success">""" + CHECK + """Prêt</span>
  <span class="chip private">""" + LOCK + """Confidentielle</span>
  <span class="chip warning">""" + ALERT + """Échec compte rendu</span>
</div>"""),
    "OptionCard": ("Choices", 230, """An option card is one choice among a few: a native radio in its label, its icon on a tile, its title and
a sentence. Chosen, it is edged in the accent on the tint. The radios give the group and the arrow keys.
""", """<div style="padding:16px;background:var(--color-canvas)">
  <div class="option-cards" role="radiogroup" aria-label="Moteur de rédaction">
    <label class="option-card"><input type="radio" name="o" checked><span class="tile">""" + DRIVE + """</span><span><span class="title">Sur cet ordinateur</span><span class="says">Rien de vos réunions ne part pour cette étape.</span></span></label>
    <label class="option-card"><input type="radio" name="o"><span class="tile">""" + GLOBE + """</span><span><span class="title">En ligne</span><span class="says">Le texte et le contexte partent.</span></span></label>
  </div>
</div>"""),
    "Progress": ("Feedback", 170, """A progress says what is being made and how long is left, with its cancel; at rest, what no longer
matches and why. Then the three steps in a row, joined by a line: each a disc with its pictogram (a check once done), its
name, its state in words, and beside it what makes it again (D232, D263).
""", """<div style="padding:16px;background:var(--color-canvas)">
  <div class="progress" data-tone="stale">
    <div class="task">""" + REDO + """<b>Le compte rendu a été fait sur une autre version de la transcription.</b></div>
    <ol class="steps">""" + "".join(
        f'<li class="stage" data-state="{state}"><span class="tile"><span class="disc">{glyph}</span><span class="told"><span class="name">{name}</span><small class="state">{said}</small></span>{again}</span></li>'
        for state, glyph, name, said, again in (
            ("done", CHECK.replace("<svg", '<svg class="glyph"'), "Transcription", "faite", ""),
            ("done", CHECK.replace("<svg", '<svg class="glyph"'), "Voix", "faites", ""),
            ("stale", REDO.replace("<svg", '<svg class="glyph"'), "Compte rendu", "à refaire", '<button type="button" class="button secondary small">Refaire</button>'),
        )) + """</ol>
  </div>
</div>"""),
    "Toast": ("Feedback", 90, """A toast says an action's outcome once, at the window's foot, and is gone after 5 s (`role=status`): the
text's colour on the surface's, so that it stands out in both themes. It pops in, unless the system asks for less
motion.
""", """<div style="padding:16px;background:var(--color-canvas)">
  <div class="toast" role="status" style="position:static">""" + CHECK + """<span>Copié</span></div>
</div>"""),
    "Tabs": ("Navigation", 140, """Tabs split a page into its parts, one shown at a time (WAI-ARIA's Tabs, automatic activation): drawn as
segments — the list a sunken band, each tab its words, the chosen one raised on the surface with e1 and edged, so
that its state is seen by more than a shade (WCAG 1.4.11). The chosen tab
is the only stop of Tab; ← → Home End move and choose; its panel comes next in Tab's order. Settings' six parts use
them (D123), in a column beside their panels (`.tabs-beside`, D246) where the pane is 800 px wide or more: ↑ ↓ then move.
""", """<div style="padding:16px;background:var(--color-canvas)">
  <div class="tabs" role="tablist" aria-label="Réglages">
    <button type="button" class="tab" role="tab" aria-selected="true" tabindex="0">Enregistrement</button>
    <button type="button" class="tab" role="tab" aria-selected="false" tabindex="-1">Moteurs</button>
    <button type="button" class="tab" role="tab" aria-selected="false" tabindex="-1">Partage</button>
  </div>
  <div class="tab-panel" role="tabpanel"><p style="margin:0;color:var(--color-text-soft)">Testez votre micro et le son de la réunion avant d’enregistrer.</p></div>
</div>"""),
}

# The patterns (D167): a whole surface made of the components, as Polaris, Primer and Fluent show one beside them. The
# recording bar's preview carries the bar's own rules as `ui/window.css` writes them: one changed, the export is stale.
BAR_PARTS = ("#small", "small-window", ".small-", ".check-", ".mark", ".handle", ".trace", ".next-context", ".disclose-advanced")


def bar_rules() -> str:
    """The recording bar's rules of `ui/window.css`, outside any `@media`, each on its line, its spaces collapsed."""
    css = (UI / "window.css").read_text(encoding="utf-8")
    return "\n".join(f"{selector} {{ {' '.join(body.split())} }}" for selector, body in rules(css)
                     if "@" not in selector and any(part in selector for part in BAR_PARTS))


MARK = ('<svg class="mark" viewBox="0 0 24 24" aria-hidden="true"><circle class="rest" cx="12" cy="12" r="5"/>'
        '<circle class="live dot" cx="12" cy="12" r="6"/></svg>')
BAR_ROW = """<div class="bar-row">
    <span class="handle{live}">""" + MARK + """</span>
    <span class="bar-separator"></span>
    {body}
  </div>"""
IDLE = BAR_ROW.format(live="", body="""<button type="button" class="record" aria-label="Enregistrer"><span class="record-dot"></span></button>
    <span class="next-context"><input class="next-context-text" placeholder="Sujet de l’appel, participants" aria-label="Sujet de l’appel, participants"></span>""")
LIVE = BAR_ROW.format(live=" live", body="""<span class="time">12:04</span>
    <span class="bar-space"></span>
    <button type="button" class="stop" aria-label="Arrêter"><span class="stop-square"></span></button>""")
PATTERNS = {
    "RecordingBar": ("Patterns", 520, """The recording bar is Kitokey's small window: one row on the surface, its options under it once opened,
the panel « Vérifier le son » in place of both, and its lines (a toast, the last meeting) growing it. Its rules are
`ui/window.css`'s own, under `#small`; its row and its controls are drawn by them, its buttons by the components.

## States

- **Idle**: the handle's mark in `--accent`, the record button's ring and dot in `--red`, the context's field on `--surface` edged by `--edge`, its placeholder naming it.
- **Recording**: the handle's dot in `--red`, the time in `--color-text`, each side's meter in `--accent` (you) or `--color-voice-others` (the others), the stop button on `--color-sunken`, the lock pressed in `--ok`.
- **Paused**: none. A recording stops; it never pauses, so the bar draws no such state.
- **Check panel open**: the panel on `--surface` in place of the row, each side's meter in `--accent` or `--color-voice-others`, its two buttons at the small size, the test sound secondary on `--color-surface`, the recording's start primary in `--color-accent`.
- **Error**: the last meeting's failure said in two lines in `--color-text`, the rest in its tooltip, « Ouvrir » beside it in `--accent`.
""", """<style>
""" + "{rules}" + """
</style>
<div style="display:grid;gap:16px;padding:16px;background:var(--color-canvas);font-family:var(--font-text)">
  <div id="small">
  """ + IDLE + """
    <div class="small-rest">
      <div class="small-microphone"><button type="button" class="button ghost disclose"><span class="named">Micro par défaut</span></button></div>
      <div class="small-check"><button type="button" class="button secondary with-icon">Vérifier le son</button><span class="says">Avant la réunion.</span></div>
    </div>
    <div class="bar-lines"><div class="toast" role="status">""" + CHECK + """<span>Copié</span></div>
      <p class="small-last failed"><span id="small-last-said">La transcription n’a pas abouti.</span><button type="button" class="button ghost">Ouvrir</button></p></div>
  </div>
  <div id="small">
  """ + LIVE + """
  </div>
  <div id="small"><div class="check-sound" style="position:static;width:100%">
    <div class="check-actions"><button type="button" class="button secondary small with-icon">Jouer un son de test</button><button type="button" class="button primary small with-icon"><span class="dot"></span>Enregistrer</button></div>
  </div></div>
</div>"""),
}

COVER = """<!-- @dsCard group="Kitokey" height=220 -->
<div style="display:grid;gap:8px;place-content:center;height:220px;background:var(--color-canvas);color:var(--color-text);font-family:var(--font-text)">
  <div style="font:700 32px var(--font-display)">Kitokey</div>
  <div style="color:var(--color-text-soft)">Design system — exported from the code</div>
  <div style="display:flex;gap:8px">
    <span style="width:24px;height:24px;border-radius:999px;background:var(--color-voice-you)"></span>
    <span style="width:24px;height:24px;border-radius:999px;background:var(--color-voice-others)"></span>
    <span style="width:24px;height:24px;border-radius:999px;background:var(--color-private)"></span>
    <span style="width:24px;height:24px;border-radius:999px;background:var(--color-record)"></span>
  </div>
</div>
"""


def change(sha: str, date: str) -> dict:
    """Who made the export: in CI, the run and who started it; on a workstation, the commit alone and nobody — a
    published file names no person."""
    note = "Exported from ui/tokens.css and ui/components.css by scripts/design-export.py."
    if os.environ.get("GITHUB_ACTIONS") == "true":
        # GitHub always names the actor; a runner, or CI reproduced on a workstation, may not (#1580): nobody then.
        by = {"by": actor} if (actor := os.environ.get("GITHUB_ACTOR")) else {}
        return {**by, "at": date, "via": f"CI · NapkinStack/kitokey@{sha}", "note": note}
    return {"at": date, "via": f"local · {sha}", "note": note}


def migrated() -> str:
    """The screens' raw values (D148): the surfaces of `ui/window.css` already migrated, as `tests/look-migrated.txt`
    names them, and how to list the values still written outside `tokens.css`."""
    surfaces = [line.split("\t") for line in (HERE / "tests" / "look-migrated.txt").read_text(encoding="utf-8").splitlines()
                if line.strip() and not line.startswith("#")]
    listed = "".join(f"- {name} (`{prefixes.strip()}`)\n" for name, prefixes in surfaces)
    return ("\n## The screens' raw values\n\n"
            "`ui/window.css` still writes values outside `tokens.css`; `tests/look-outside-tokens.txt` counts them, a ratchet "
            "that only goes down, and `cargo test --test look only_the_tokens_hold_a_value -- --nocapture` in modules/shell "
            "lists each one. These surfaces are migrated: they write none, and `tests/look.rs` fails on one.\n\n" + listed)


def write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8", newline="\n")


def export(out: Path) -> None:
    project = out / "project"
    css = (UI / "tokens.css").read_text(encoding="utf-8")
    sha = git("rev-parse", "HEAD")
    date = git("show", "-s", "--format=%cI", "HEAD")
    branch = git("rev-parse", "--abbrev-ref", "HEAD")
    read = tokens(css)
    if project.exists():
        shutil.rmtree(project)
    out.mkdir(exist_ok=True)
    shutil.copyfile(UI / "tokens.css", out / "tokens.css")
    write(out / "tokens.json", json.dumps(dtcg(read), indent=2, ensure_ascii=False) + "\n")
    write(out / "README.md", f"# design-system/\n\nKitokey's design system as `scripts/design-export.py` writes it from `ui/tokens.css` and `ui/components.css`, at commit `{sha}`. "
          "`tokens.css`: the code's own. `tokens.json`: the W3C Design Tokens format. `project/`: what Claude Design reads as it is. Never edited by hand.\n"
          + migrated())
    write(project / "tokens.json", json.dumps(project_tokens(read, f"{branch}@{sha}"), indent=2, ensure_ascii=False) + "\n")
    write(project / "README.md", BOOK.format(sha=sha, date=date))
    (project / "fonts").mkdir(parents=True, exist_ok=True)
    shutil.copyfile(UI / FONT, project / "fonts" / FONT)
    shutil.copyfile(UI / "BRICOLAGE-OFL.txt", project / "fonts" / "BRICOLAGE-OFL.txt")
    (project / "components").mkdir(parents=True, exist_ok=True)
    shutil.copyfile(UI / "components.css", project / "components" / "bundle.css")
    for name, (group, height, about, markup) in COMPONENTS.items():
        write(project / "components" / name / "README.md", f"# {name}\n\n{about}")
        write(project / "components" / name / "preview.html", f'<!-- @dsCard group="{group}" height={height} -->\n{markup}\n')
    for name, (group, height, about, markup) in PATTERNS.items():
        write(project / "components" / name / "README.md", f"# {name}\n\n{about}")
        write(project / "components" / name / "preview.html", f'<!-- @dsCard group="{group}" height={height} -->\n{markup.replace("{rules}", bar_rules())}\n')
    write(project / "components" / "Cover" / "preview.html", COVER)
    index = {
        "v": 3, "layout": "files", "editing": "code", "createdOnFiles": {"v": 1, "at": date},
        "title": "Kitokey", "namespace": "Kitokey", "libraries": [], "sections": {}, "groups": [], "assetGroups": {},
        "blobs": {}, "docs": {"readme": "project/README.md", "sections": []},
        "lastChange": change(sha, date),
    }
    write(project / "design-system.json", json.dumps(index, indent=2, ensure_ascii=False) + "\n")


def unstamped(path: Path, data: bytes) -> bytes:
    """A file of the export without its stamp: the commit, its date and the branch it was made on (D148)."""
    if path.suffix not in (".md", ".json", ".html", ".css", ".txt"):
        return data
    text = data.decode("utf-8").replace("\r\n", "\n")
    if path.name == "design-system.json":
        index = json.loads(text)
        index.pop("lastChange", None)
        index.pop("createdOnFiles", None)
        text = json.dumps(index, indent=2, ensure_ascii=False)
    elif path.as_posix() == "project/tokens.json":
        listed = json.loads(text)
        listed.get("meta", {}).pop("ref", None)
        text = json.dumps(listed, indent=2, ensure_ascii=False)
    elif path.name == "README.md" and path.parent.name in ("", "project"):
        text = re.sub(r"\b[0-9a-f]{40}\b", "<commit>", text)
        # git writes a commit dated in UTC with `Z` (GitHub's merge commit, which CI checks out), any other `+01:00`.
        text = re.sub(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:Z|[+-]\d\d:\d\d)", "<date>", text)
    return text.encode("utf-8")


def files(root: Path) -> dict[Path, bytes]:
    return {path.relative_to(root): path.read_bytes() for path in sorted(root.rglob("*")) if path.is_file()}


def check() -> int:
    """The export made again beside the one kept: each file that differs, is missing or is one too many, named."""
    with tempfile.TemporaryDirectory() as folder:
        made = Path(folder) / "design-system"
        export(made)
        new, kept = files(made), files(OUT)
    differ = sorted(
        str(path) for path in new.keys() | kept.keys()
        if path not in new or path not in kept or unstamped(path, new[path]) != unstamped(path, kept[path])
    )
    if not differ:
        print("design-system/ is what the code makes")
        return 0
    print(f"design-system/ is not what the code makes (D148), {len(differ)} {'files differ' if len(differ) > 1 else 'file differs'}:")
    for path in differ:
        print(f"  design-system/{path}")
    print("Make it again in modules/shell: python3 scripts/design-export.py, then commit design-system/")
    return 1


if __name__ == "__main__":
    if sys.argv[1:] == ["--check"]:
        sys.exit(check())
    if sys.argv[1:]:
        sys.exit("design-export.py takes no argument but --check")
    export(OUT)
