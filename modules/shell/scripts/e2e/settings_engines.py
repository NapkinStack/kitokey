"""The window's e2e: settings_engines (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import json
import re
import time
from pathlib import Path
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import axe_violations, rings_in, shot, shot_themed, tokens
from e2e.page import choose, model_said, press, tab_for, technical
from e2e.report import check
from e2e.standins import LLM_MARKER, LLM_MODEL, WORK, own_engine
from e2e.window import Window, session, stop_from_small, wait_for

# The voices step's two files, as the shipped list names them.
VOICES_FILES = [entry["address"].rsplit("/", 1)[1] for entry in
                (json.loads((Path(__file__).resolve().parents[2] / "registry/models.json").read_text())["voices"][0][part] for part in ("segmentation", "embedding"))]


def disclosures_alike(now: dt.datetime) -> None:
    """DS. D156, criterion 2 (design audit F5): every `details > summary` — « Détails de la réunion » on a
    meeting's page, none in Settings since D223 — leads with the same disclosure glyph, Lucide's chevron, the browser's
    marker gone; Settings' sections 16 px apart in each tab (v5: `p-settings`, GNOME's boxed lists). In French."""
    print("DS. One disclosure glyph in Settings and on a meeting's page; Settings' sections 16 px apart (D156)")
    meetings = WORK / "disclosures"
    meeting = meetings / "2026-10-18_12-00"
    session(meeting, now - dt.timedelta(hours=1), 10, {"local.wav": 1000})
    (meeting / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":"fr","context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.5,"end":1.5,"text":"Bonjour."}\n{"type":"complete","duration":2.0}\n')
    # Each summary of the page shown: its first element's classes, how it is laid out (a list item draws the browser's
    # marker), and where it is.
    summaries = ("return [...document.querySelectorAll('details > summary')].filter((s) => s.getClientRects().length > 0)"
                 ".map((s) => [s.closest('[id]')?.id ?? null, s.firstElementChild?.getAttribute('class') ?? null,"
                 " s.firstElementChild?.tagName.toLowerCase() ?? null, getComputedStyle(s).display])")
    # The space between each section and the next in the tab shown, by their boxes.
    apart = ("const p = [...document.querySelectorAll('#settings [role=tabpanel]')].find((x) => !x.hidden); if (!p) return null;"
             " const g = [...p.querySelectorAll('.group')].filter((x) => x.getClientRects().length > 0);"
             " return [p.id, g.slice(1).map((x, i) => Math.round(x.getBoundingClientRect().top - g[i].getBoundingClientRect().bottom))]")
    with Window(meetings, "fr_FR.UTF-8", "reminder = false\n") as browser:
        browser.execute_script("location.hash = '#/settings/listening'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "engine-cards-transcribe"), 10)
        in_settings = browser.execute_script(summaries)
        gaps = []
        for key in ["recording", "listening", "after", "sharing", "storage", "general"]:
            browser.execute_script("document.querySelector(`#settings [role=tab][data-key=${arguments[0]}]`)?.click()", key)
            wait_for(browser, lambda b: (b.execute_script(apart) or [""])[0] == f"settings-panel-{key}", 3)
            gaps.append(browser.execute_script(apart))
        check("Settings: each tab's sections 16 px apart, one from the next (D156, v5's p-settings)",
              len(gaps) == 6 and all(g is not None for g in gaps) and any(g[1] for g in gaps)
              and all(space == 16 for g in gaps for space in g[1]), gaps)
        browser.execute_script("location.hash = arguments[0]", f"#/meeting/{meeting.name}")
        wait_for(browser, lambda b: b.find_elements(By.ID, "meeting-details"), 10)
        tab_for(browser, "meeting-details")
        on_page = browser.execute_script(summaries)
        seen = in_settings + on_page
        check("no details > summary in Settings; « Détails de la réunion » leads with the one disclosure glyph, no marker of the browser's (D156)",
              in_settings == [] and any(where == "meeting-details-summary" for where, *_ in on_page)
              and all(glyph == "glyph disclosure" and tag == "svg" and shown != "list-item" for _, glyph, tag, shown in seen), seen)


LISTENING_AT_REST = """const out = [], seen = (e) => e.checkVisibility() && !e.closest('[hidden]');
const root = document.getElementById('settings-panel-listening');
if (!root) return null;
const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
for (let n = walker.nextNode(); n; n = walker.nextNode()) {
  const p = n.parentElement, text = n.textContent.trim();
  if (!text || !p || p.closest('select, script, style') || !seen(p)) continue;
  out.push([text, p.matches('.engine-card .model > b')]);
}
for (const s of root.querySelectorAll('select')) if (seen(s) && s.selectedOptions[0]) out.push([s.selectedOptions[0].textContent.trim(), false]);
for (const f of root.querySelectorAll('input:not([type=checkbox]):not([type=radio]), textarea')) if (seen(f) && f.value) out.push([f.value, false]);
return out"""


def rest_technical(text: str, ids: set[str], model: bool = False) -> list[str]:
    """What of a sentence read at rest is technical (D149, D123's oracle on #1397): `technical`'s address, port, domain
    and engine's name, a path, an id the engines offered hold. A card's model (`model`) is said by its name — « Qwen3 8B »,
    D218's screen 1 —, never by its id."""
    found = [one for one in technical(text) if not (model and one == "engine")]
    if re.search(r"https?://|\blocalhost\b|(?:^|[\s«(])(?:~?/[\w.-]+){2,}|\b[A-Za-z]:\\", text):
        found.append("address or path")
    found += [f"id {one}" for one in sorted(ids) if one in text]
    return [f"{one}: {text}" for one in found]


def fields_ringed(now: dt.datetime) -> None:
    """RF. D169: every field and every choice card of Settings — a select, a check box, an engine card,
    a kind tile — focused by the keyboard at 1100 px, light then dark: its family's ring (RINGS, D162) and no
    ring cut by its container nor reaching a neighbour (the shot's box check, D157). Settings has no text area (the
    meeting's context has one, not read here); 1080 px high, as D155's sweep, each tab read
    from its top: RINGS' « covered » is a corner no element answers for, so one scrolled out of the window."""
    print("RF. Settings' fields and choice cards focused at 1100 px, both themes (D169): each ringed as a button, whole, apart")
    meetings = WORK / "fields-ringed"
    meetings.mkdir()
    kinds = {"select": "#settings select", "checkbox": "#settings input[type=checkbox]", "card": "#settings .engine-card input",
             "tile": "#settings .kinds .tile input"}
    first = ("return [...document.querySelectorAll(arguments[0])].find((e) => e.getClientRects().length && !e.disabled"
             " && getComputedStyle(e).visibility !== 'hidden' && e.tabIndex >= 0) ? true : false")
    focus = ("const e = [...document.querySelectorAll(arguments[0])].find((e) => e.getClientRects().length && !e.disabled"
             " && getComputedStyle(e).visibility !== 'hidden' && e.tabIndex >= 0); e.scrollIntoView({block: 'center'}); e.focus()")
    unfold = ("document.querySelectorAll('#settings details:not([open])').forEach((d) => { d.open = true; });"
              " document.querySelectorAll('#settings .disclose-advanced[aria-expanded=false]').forEach((b) => b.click())")
    with Window(meetings, "fr_FR.UTF-8") as browser:
        browser.set_window_size(1100, 1080)
        browser.find_element(By.ID, "settings-link").click()
        wait_for(browser, lambda b: b.find_elements(By.ID, "settings-tab-listening"))
        for theme in ("light", "dark"):
            forced = (theme == "dark") != browser.execute_script("return matchMedia('(prefers-color-scheme: dark)').matches")
            shown, off = set(), {}
            for tab in ("recording", "listening", "after", "sharing", "storage", "general"):
                browser.execute_script("document.getElementById(arguments[0])?.click()", f"settings-tab-{tab}")
                time.sleep(0.4)
                browser.execute_script(unfold)
                time.sleep(0.3)
                if forced:
                    browser.execute_script("document.documentElement.style.cssText = arguments[0] + '; color-scheme: ' + arguments[1]", tokens(theme), theme)
                    time.sleep(0.3)
                browser.execute_script("document.querySelectorAll('*').forEach((e) => { e.scrollTop = 0; }); scrollTo(0, 0)")
                got = rings_in(browser, "#settings")
                # A corner no element answers for lies outside the window, scrolled past (a panel taller than it): no
                # cover to judge there, D155's sweep reads the same controls at 1920 px. Every other fault kept.
                kept = [[name, family, *[f for f in faults if not (isinstance(f, list) and len(f) == 2 and f[0] == "covered" and all(e is None for e in f[1]))]]
                        for name, family, *faults in got["off"]]
                kept = [k for k in kept if len(k) > 2]
                if kept:
                    off[tab] = kept
                for kind, selector in kinds.items():
                    if kind in shown or not browser.execute_script(first, selector):
                        continue
                    ActionChains(browser).send_keys(Keys.SHIFT).perform()
                    browser.execute_script(focus, selector)
                    time.sleep(0.3)
                    shot(browser, f"d169-{kind}-{theme}")
                    shown.add(kind)
                if forced:
                    browser.execute_script("document.documentElement.style.cssText = ''")
            check(f"{theme}: Settings' fields and choice cards, each focused by the keyboard at 1100 px, ringed as their family (D169, criterion 2; D162)",
                  not off and shown == set(kinds), [sorted(set(kinds) - shown), off])


def settings_engine_cards(now: dt.datetime) -> None:
    """EC. D223, Settings › Engines as D218 drew it (screens 1 and 10): three blocks, each its title and what it does;
    two cards, « Sur cet ordinateur » and « Service en ligne ou votre serveur », native radios in a
    named group, the model said once on its card, every button outside the card's label. No « Auto », no minutes' model in
    the transcription's block; an address or a model's id under « Avancé » alone. The voices' « Sur cet
    ordinateur » is « Prêt » only with both its files here. This computer chosen back clears a service only on a
    deliberate gesture, never as an arrow passes (#1592). The meetings' language its own disclosure."""
    print("EC. Settings › Moteurs (D223): three blocks and their cards, the model said once, a service set up in place, no « Auto »")

    meetings = WORK / "settings-engine-cards"
    meetings.mkdir()
    data = WORK / "data-settings-engine-cards"
    engine = own_engine(data)
    models = data / "kitokey" / "models"
    # At rest as D218 drew it: each step's recommended model here.
    (models / "ggml-large-v3-turbo-q8_0.bin").write_bytes(b"\0" * 16)
    (models / "ggml-small.bin").write_bytes(b"\0" * 16)
    read = """
        const seen = (e) => !!e && e.checkVisibility() && !e.closest('[hidden]');
        const text = (e) => (seen(e) ? e.innerText.replace(/\\s+/g, ' ').trim() : null);
        const panel = document.getElementById('settings-panel-listening');
        const block = (job) => { const g = document.getElementById(`engine-cards-${job}`); if (!g) return null;
          const by = (g.getAttribute('aria-labelledby') ?? '').split(/\\s+/).filter(Boolean);
          const s = g.closest('section');
          return { tag: g.tagName, title: text(s?.querySelector('h2')), says: text(s?.querySelector('h2 + .says')), named: by.map((id) => document.getElementById(id)?.textContent.trim() ?? '').join(' '),
            cards: [...g.querySelectorAll('.engine-card')].map((c) => { const r = c.querySelector('input[type=radio]');
              return { at: c.dataset.where, state: c.dataset.state, name: text(c.querySelector('.name')), where: text(c.querySelector('.where')),
                mark: text(c.querySelector('.default')), said: text(c.querySelector('.state')), tone: c.querySelector('.state')?.className ?? null,
                model: text(c.querySelector('.model b')), buttons: [...c.querySelectorAll('button')].filter(seen).map(text),
                nested: c.querySelectorAll('label button, label a, label select').length,
                radio: r ? [r.checked, r.disabled] : null, top: Math.round(c.getBoundingClientRect().top) }; }) }; };
        const within = (job, selector) => document.getElementById(`engine-cards-${job}`)?.closest('section')?.querySelectorAll(selector).length ?? null;
        return { transcribe: block('transcribe'), voices: block('voices'), write: block('write'),
          order: [...(panel?.querySelectorAll('.engine-cards') ?? [])].map((e) => e.id),
          titles: [...(panel?.querySelectorAll('h2') ?? [])].map(text),
          asked: within('voices', '#voices-told'), writer: ['transcribe', 'voices', 'write'].map((job) => within(job, '[data-by=engine]')),
          fields: [...(panel?.querySelectorAll('select, input[type=url], input[type=text], input[type=password]') ?? [])].filter(seen).map((e) => e.id),
          refresh: [...(panel?.querySelectorAll('button') ?? [])].filter((b) => /Actualiser la liste|Refresh/.test(b.textContent)).length,
          auto: [...(panel?.querySelectorAll('label, option, p, span, button') ?? [])].filter((e) => /\\bAuto\\b/.test(e.textContent)).length,
          advanced: [...(panel?.querySelectorAll('[aria-expanded]') ?? [])].filter((t) => seen(t) && /Avancé|Advanced/.test(t.textContent)).map((t) => t.id) };"""
    page = lambda browser: browser.execute_script(read) or {}
    cards = lambda browser, job: (page(browser).get(job) or {}).get("cards") or [{}, {}]
    checked = lambda browser, job: [(card.get("radio") or [None])[0] for card in cards(browser, job)]
    shown = lambda browser, element_id: browser.execute_script("const e = document.getElementById(arguments[0]); return !!e && e.checkVisibility()", element_id)
    picked = "const r = document.getElementById(arguments[0]); if (!r) return false; r.click(); return true"
    pressed = "const b = document.getElementById(arguments[0]); if (!b) return false; b.focus(); b.click(); return true"
    keys = lambda browser, *sent: ActionChains(browser).send_keys(*sent).perform()
    marked = "const g = document.getElementById(arguments[0]); if (g) g.dataset.before = 'yes'"
    settled = ("const g = document.getElementById(arguments[0]); if (!g || g.dataset.before) return false;"
               " return g.querySelector('input[type=radio]:checked')?.value === arguments[1]")
    drawn_with = lambda browser, group, value: wait_for(browser, lambda b: b.execute_script(settled, group, value), 5)
    window = Window(meetings, "fr_FR.UTF-8", 'reminder = false\n', env=engine)
    with window as browser:
        browser.set_window_size(1440, 900)
        browser.execute_script("location.hash = '#/settings/listening'")
        drawn = wait_for(browser, lambda b: all(page(b).get(job) for job in ("transcribe", "voices", "write")), 10)
        rest = page(browser)
        blocks = {job: rest.get(job) or {} for job in ("transcribe", "voices", "write")}
        pairs = {job: block.get("cards") or [{}, {}] for job, block in blocks.items()}
        check("three blocks, in order — Transcription, Voix, Compte rendu —, each its title, a group named by it; alone in the tab (D246)",
              drawn and rest.get("order") == ["engine-cards-transcribe", "engine-cards-voices", "engine-cards-write"]
              and [b.get("title") for b in blocks.values()] == [b.get("named") for b in blocks.values()] == ["Transcription", "Voix", "Compte rendu"]
              and all(b.get("tag") == "FIELDSET" for b in blocks.values()) and rest.get("titles") == ["Transcription", "Voix", "Compte rendu"], [rest.get("order"), rest.get("titles"), blocks])
        check("under each title, what the step does", [b.get("says") for b in blocks.values()]
              == ["Change le son en texte.", "Distingue les voix des autres.", "Écrit le compte rendu à partir de la transcription."], [b.get("says") for b in blocks.values()])
        check("in each block, two cards on one line, « Sur cet ordinateur » and « Service en ligne ou votre serveur »",
              all([c.get("name") for c in pair] == ["Sur cet ordinateur", "Service en ligne ou votre serveur"] and pair[0]["top"] == pair[1]["top"] for pair in pairs.values()), pairs)
        check("« Sur cet ordinateur » checked, marked « Par défaut », « Rien de vos réunions ne part pour cette étape. », in each",
              all((pair[0].get("radio") or [None])[0] is True and pair[0].get("mark") == "Par défaut" and pair[0].get("where") == "Rien de vos réunions ne part pour cette étape."
                  for pair in pairs.values()), pairs)
        check("what leaves with a service: the sound and its context to transcribe, the call's sound alone for the voices, the text and its context for the minutes",
              [pair[1].get("where") for pair in pairs.values()] == ["Le son et le contexte de la réunion partent.", "Seul le son de l’appel part, jamais celui de votre micro.", "Le texte et le contexte partent."], pairs)
        check("a service not set up: « À configurer », neutral, and « Configurer… », never « Clé manquante »",
              all(pair[1].get("said") == "À configurer" and "neutral" in (pair[1].get("tone") or "") and pair[1].get("buttons") == ["Configurer…"] for pair in pairs.values()), pairs)
        check("the model on its card: Whisper large v3 turbo and the minutes' own, here, « Prêt »; 3D-Speaker CAM++, not fetched, to download",
              [[pair[0].get("model"), pair[0].get("state")] for pair in pairs.values()]
              == [["Whisper large v3 turbo", "ready"], ["3D-Speaker CAM++", "download"], [model_said(browser, LLM_MODEL), "ready"]], pairs)
        check("no button within a card's label: nothing interactive nested in the radio's name",
              all(c.get("nested") == 0 for pair in pairs.values() for c in pair), pairs)
        check("the voices' files not here: « Télécharger » alone on this computer's card, the meeting's page's (#1795); their question in the same block",
              rest.get("asked") == 1 and pairs["voices"][0].get("buttons") == ["Télécharger"], [rest.get("asked"), pairs["voices"]])
        check("no « Auto » and no « Actualiser la liste » in the tab; the minutes' engine in the minutes' block alone",
              drawn and [rest.get("auto"), rest.get("refresh"), rest.get("writer")] == [0, 0, [0, 0, 1]], [rest.get("auto"), rest.get("refresh"), rest.get("writer")])
        ids = {"ggml-small", "ggml-large", LLM_MODEL, LLM_MODEL.rsplit("-Q", 1)[0], "kitokey-llm", "large-v3", "whisper.cpp", "127.0.0.1"}
        said = [one for text, model in browser.execute_script(LISTENING_AT_REST) or [] for one in rest_technical(text, ids, model)]
        check("at rest: no field, no list, no address, no path, no model's id, no « Avancé »; an engine's name on its card alone",
              drawn and rest.get("fields") == [] and said == [] and rest.get("advanced") == [], [rest.get("fields"), said, rest.get("advanced")])
        found = axe_violations(browser)
        check("fr, light: Settings › Moteurs at rest, no violation of axe's WCAG 2.2 A and AA rules", drawn and found == [], found)
        shot(browser, "d223-engines-fr-light")

        # Two files make the voices' model: « Prêt » is said with both here, never with one.
        beside = "const s = document.getElementById('voices-fetch-from'); return s && s.checkVisibility() ? s.textContent.replace(/\\s+/g, ' ').trim() : null"
        told = lambda b: [*(cards(b, "voices")[0].get(key) for key in ("state", "said")), b.execute_script(beside)]
        wait_for(browser, lambda b: told(b)[2], 5)
        absent = told(browser)
        seen = []
        for file in VOICES_FILES:
            (models / file).write_bytes(b"\0" * 16)
            browser.execute_script("window.drawnBefore = true; location.reload()")
            wait_for(browser, lambda b: b.execute_script("return !window.drawnBefore && makings !== null") and page(b).get("voices"), 10)
            seen.append(told(browser))
        check("the voices' card: « À télécharger » with no file here, 34 Mo beside its button alone; still to download with one of the two; « Prêt », no button, with both",
              [absent, *seen] == [["download", "À télécharger", "34 Mo"], ["download", "À télécharger", seen[0][2]], ["ready", "Prêt", None]] and seen[0][2], [absent, *seen])

        written = lambda: window.file.read_text() if window.file.exists() else ""
        # The meetings' language: its own disclosure, its value in its summary; pressed by the keyboard, the focus kept.
        lang = ("const t = document.getElementById('meetings-language-toggle'), s = document.getElementById('meetings-language');"
                " return t ? [t.tagName, t.getAttribute('aria-expanded'), t.textContent.replace(/\\s+/g, ' ').trim(), !!s && s.getClientRects().length > 0,"
                " document.activeElement === t] : null")
        folded = browser.execute_script(lang)
        check("the meetings' language behind its own disclosure, folded, its value in its summary: « Langue des réunions · Détection automatique »",
              folded is not None and folded[:4] == ["BUTTON", "false", "Langue des réunions · Détection automatique", False], folded)
        browser.execute_script("document.getElementById('meetings-language-toggle')?.focus()")
        keys(browser, Keys.ENTER)
        opened = wait_for(browser, lambda b: (b.execute_script(lang) or [None, None])[1] == "true", 3)
        unfolded = browser.execute_script(lang)
        check("Enter on it: unfolded, its list shown, the focus kept on it", opened and unfolded[3] and unfolded[4], unfolded)
        choose(browser, "meetings-language", "fr")
        saved = wait_for(browser, lambda b: 'meeting_language = "fr"' in written(), 5)
        after = wait_for(browser, lambda b: ((b.execute_script(lang) or [None] * 3)[2] or "").endswith("· Français"), 5)
        saves = browser.execute_script("return [...document.querySelectorAll('#settings-panel-listening button')].filter((b) => b.getClientRects().length > 0"
                                       " && /^(Enregistrer|Save)$/.test(b.textContent.trim())).map((b) => b.id)")
        check("a language chosen: saved at once, its summary says it, no « Enregistrer » shown", saved and after and saves == [],
              [written(), browser.execute_script(lang), saves])
        browser.execute_script("document.getElementById('meetings-language-toggle')?.focus()")
        keys(browser, Keys.SPACE)
        refolded = wait_for(browser, lambda b: (b.execute_script(lang) or [None, None])[1] == "false", 3)
        check("Space on it: folded again", refolded, browser.execute_script(lang))
        # « Changer de modèle »: the list opens under it, « Recommandé » its first line; the focus on the button, as the
        # minutes' (WAI-ARIA APG, Disclosure).
        browser.execute_script(pressed, "transcription-change")
        opened = wait_for(browser, lambda b: shown(b, "model"), 3)
        menu = browser.execute_script("const m = document.getElementById('model'); return m ? [m.options[0]?.textContent ?? '', document.activeElement?.id ?? null,"
                                      " document.getElementById('transcription-change')?.getAttribute('aria-expanded') ?? null] : null") or ["", None, None]
        check("« Changer de modèle »: the list opened, « Recommandé » its first line, the focus kept on the button, said unfolded",
              opened and menu[0].startswith("Recommandé") and menu[1:] == ["transcription-change", "true"], menu)
        if opened:
            choose(browser, "model", str(models / "ggml-small.bin"))
        saved = wait_for(browser, lambda b: "ggml-small.bin" in written() and cards(b, "transcribe")[0].get("model") == "Whisper small", 5)
        check("another model chosen: saved at once, and named on the card", saved, [written(), cards(browser, "transcribe")[0]])
        # « Recommandé » leads whatever is chosen, and whatever its name: ggml-base comes before it by name.
        (models / "ggml-base.bin").write_bytes(b"\0" * 16)
        browser.execute_script("refresh()")
        listed = lambda b: b.execute_script("return [...document.querySelectorAll('#model option')].map((o) => o.textContent.replace(/ \\(.*/, ''))")
        led = wait_for(browser, lambda b: len(listed(b)) == 3, 5)
        check("« Recommandé » the list's first line, another chosen and one named before it on the disk", led and listed(browser)[0].startswith("Recommandé"), listed(browser))

        # « Configurer… »: the card chosen, its form in place, the focus on its first field; no address but under « Avancé ».
        for job, path, own_fields in (("transcribe", "transcription", ["transcription-provider", "transcription-model", "transcription-own-agreed", "transcription-own-save"]),
                                      ("write", "minutes", ["minutes-address", "minutes-model", "minutes-own-save"])):
            before = written()
            browser.execute_script(pressed, f"{path}-setup")
            form = wait_for(browser, lambda b: shown(b, f"{path}-away") and b.execute_script("return document.activeElement?.id") == f"{path}-service", 3)
            check(f"{path}: « Configurer… » chooses the card and opens its form in place, the focus on its first field, nothing saved yet",
                  form and checked(browser, job) == [False, True] and written() == before,
                  [checked(browser, job), browser.execute_script("return document.activeElement?.id"), written()])
            fields = page(browser).get("fields")
            check(f"{path}: the form asks no address and no model's id outside « Avancé »", form and not set(own_fields) & set(fields or []), fields)
            held = browser.execute_script("return [...(document.getElementById(arguments[0])?.querySelectorAll('input, select, button') ?? [])].map((c) => c.id)", f"{path}-advanced-panel")
            check(f"{path}: « Avancé » holds only the own server, its « Enregistrer » last", held == own_fields, held)
            # The choice the user leaves stays over a drawing: the service chosen, not saved, Settings drawn again.
            browser.execute_script(marked, f"engine-cards-{job}")
            browser.execute_script("refresh()")
            kept = drawn_with(browser, f"engine-cards-{job}", "online") and wait_for(browser, lambda b: shown(b, f"{path}-away"), 3)
            check(f"{path}: the service's card chosen, Settings drawn again: still chosen, its form shown, nothing saved", kept and written() == before, [checked(browser, job), written()])
        found = axe_violations(browser)
        check("fr, light: both services' forms open, no violation of axe's WCAG 2.2 A and AA rules", shown(browser, "minutes-away") and found == [], found)
        shot(browser, "d223-engines-services-to-set-up-fr-light")
        # The engines unread (models_offered refused): each step's two cards still there (D122).
        browser.execute_async_script("const done = arguments[arguments.length - 1]; const invoke = window.__TAURI__.core.invoke;"
                                     " document.getElementById('engine-cards-write').dataset.before = 'yes';"
                                     " Promise.all([invoke('settings_shown'), invoke('minutes_shown')])"
                                     ".then(([shown, minutes]) => { showSettings(shown, minutes, words, null); done(true); }, (why) => done(String(why)))")
        bare = wait_for(browser, lambda b: b.execute_script("const g = document.getElementById('engine-cards-write'); return !!g && !g.dataset.before")
                        and all(len(checked(b, job)) == 2 for job in ("transcribe", "write")), 5)
        check("models_offered refused: each step's two cards still offered", bare, [checked(browser, job) for job in ("transcribe", "write")])

    # A service chosen by name in the file stays chosen, and leaves only on a deliberate gesture (#1592).
    # Mistral lists no model by what it does: Settings ask it nothing as they open (D251), and nothing leaves the run.
    service = "https://api.mistral.ai/v1"
    chosen = (f'engine = "service"\ntranscription_provider = "{service}"\ntranscription_model = "voxtral-mini-transcribe-3"\ntranscription_agreed = "api.mistral.ai"\n'
              f'minutes_provider = "{service}"\nminutes_model = "mistralai/mistral-small"\n')
    window = Window(meetings, "en_GB.UTF-8", "reminder = false\n" + chosen, env=engine)
    with window as browser:
        browser.set_window_size(1440, 900)
        browser.execute_script("location.hash = '#/settings/listening'")
        drawn = wait_for(browser, lambda b: page(b).get("transcribe") and page(b).get("write"), 10)
        shot_themed(browser, "d223-engines-en-dark", "dark")
        written = lambda: window.file.read_text()
        held = lambda b, where: ActionChains(b).move_to_element(b.find_element(By.CSS_SELECTOR, where)).click_and_hold().pause(0.5).release().perform()
        for job, path in (("transcribe", "transcription"), ("write", "minutes")):
            away = cards(browser, job)[-1]
            check(f"{path}: a service the person named: its card checked, « Ready », its model said on it (en, dark)",
                  drawn and checked(browser, job) == [False, True] and away.get("said") == "Ready" and bool(away.get("model")), away)
            kept = lambda path=path: f'{path}_provider = "{service}"' in written()
            browser.execute_script("document.getElementById(arguments[0])?.focus()", f"{path}-online")
            keys(browser, Keys.ARROW_LEFT)
            passed = wait_for(browser, lambda b: checked(b, job) == [True, False], 2)
            keys(browser, Keys.ARROW_RIGHT)
            back = wait_for(browser, lambda b: checked(b, job) == [False, True], 2)
            time.sleep(1)
            check(f"{path}: ← to « On this computer » then → back: the service still saved, nothing cleared (#1592)", passed and back and kept(), written())
            # Left by Tab for the card's own button, or by a press on it: what the page shows is saved, the press still heard
            # — here « Set up… » of the other card, whose press chooses the service back: nothing cleared.
            browser.execute_script("document.getElementById(arguments[0])?.focus()", f"{path}-online")
            keys(browser, Keys.ARROW_LEFT)
            wait_for(browser, lambda b: checked(b, job) == [True, False], 2)
            press(browser, f"{path}-setup")
            time.sleep(1)
            check(f"{path}: ← to « On this computer », then « Set up… » pressed: the service chosen back, still saved", kept() and checked(browser, job) == [False, True], [checked(browser, job), written()])
            # WebKit gives a pressed label or radio no focus: the press alone says nothing, its release chooses (#1592).
            for part, named in (("label .where", "its words"), ("input", "its radio")):
                browser.execute_script("document.getElementById(arguments[0])?.focus()", f"{path}-online")
                keys(browser, Keys.ARROW_LEFT)
                wait_for(browser, lambda b: checked(b, job) == [True, False], 2)
                held(browser, f"#engine-cards-{job} [data-where=online] {part}")
                time.sleep(1)
                check(f"{path}: ← to « On this computer », then the service's card pressed on {named}, held 0.5 s: the service chosen back, still saved",
                      kept() and checked(browser, job) == [False, True], [checked(browser, job), written()])
            browser.execute_script("document.getElementById(arguments[0])?.focus()", f"{path}-online")
            keys(browser, Keys.ARROW_LEFT)
            wait_for(browser, lambda b: checked(b, job) == [True, False], 2)
            # A press the system took back before (a scroll by touch) holds nothing up.
            browser.execute_script("const c = document.querySelector(arguments[0]); for (const e of ['pointerdown', 'pointercancel']) c.dispatchEvent(new PointerEvent(e, {bubbles: true}))",
                                   f"#engine-cards-{job} .engine-card")
            keys(browser, Keys.TAB)
            gone = wait_for(browser, lambda b: not kept() and checked(b, job) == [True, False], 5)
            at = browser.execute_script("return document.activeElement?.id ?? null")
            check(f"{path}: ← to « On this computer », a press taken back, then Tab to the card's button: saved, no service named in settings.toml, the focus on « Change model » (#1592)",
                  gone and f"{path}_model" not in written() and at == f"{path}-change", [at, written()])
            # Clicked: the same, at once. The service named again in the file first.
            window.file.write_text("reminder = false\n" + chosen)
            browser.execute_script("refresh()")
            again = wait_for(browser, lambda b: checked(b, job) == [False, True], 5)
            browser.execute_script(picked, f"{path}-here")
            gone = wait_for(browser, lambda b: not kept() and checked(b, job) == [True, False], 5)
            check(f"{path}: « On this computer » clicked: saved at once, no service named in settings.toml", again and gone and f"{path}_model" not in written(), written())
            # Checked by the arrow, then pressed: chosen too, though no change comes.
            window.file.write_text("reminder = false\n" + chosen)
            browser.execute_script("refresh()")
            again = wait_for(browser, lambda b: checked(b, job) == [False, True], 5)
            browser.execute_script("document.getElementById(arguments[0])?.focus()", f"{path}-online")
            keys(browser, Keys.ARROW_LEFT)
            waits = wait_for(browser, lambda b: checked(b, job) == [True, False], 2) and kept()
            held(browser, f"#engine-cards-{job} [data-where=here] label .where")
            gone = wait_for(browser, lambda b: not kept() and checked(b, job) == [True, False], 5)
            check(f"{path}: ← to « On this computer », then its card pressed: saved", again and waits and gone, written())
        check("what was agreed to is kept", 'transcription_agreed = "api.mistral.ai"' in written(), written())

    # The card's promise follows the host, never the card: a server of the person's own on this computer sends nothing
    # out; one whose name only starts as this computer's does (`providers::local`, #859).
    nothing = "Rien de vos réunions ne part pour cette étape."
    for address, promised in (("http://127.0.0.1:9/v1", [nothing, nothing]), ("https://localhost.example/v1", ["Le son et le contexte de la réunion partent.", "Le texte et le contexte partent."])):
        own = (f'reminder = false\nengine = "service"\ntranscription_provider = "{address}"\ntranscription_model = "whisper-1"\n'
               f'transcription_agreed = "localhost.example"\nminutes_provider = "{address}"\nminutes_model = "m"\n')
        window = Window(meetings, "fr_FR.UTF-8", own, env=engine)
        with window as browser:
            browser.execute_script("location.hash = '#/settings/listening'")
            wait_for(browser, lambda b: page(b).get("transcribe") and page(b).get("write"), 10)
            got = [[checked(browser, job), cards(browser, job)[-1].get("where")] for job in ("transcribe", "write")]
            check(f"a server of one's own saved, {address}: its card checked in both blocks, {promised}", got == [[[False, True], one] for one in promised], got)
    # Kitokey's own engine as a version before D223 saved it, by its marker: this computer, as with no choice at all.
    window = Window(meetings, "fr_FR.UTF-8", f'reminder = false\nminutes_provider = "{LLM_MARKER}"\nminutes_model = "{LLM_MODEL}"\n', env=engine)
    with window as browser:
        browser.execute_script("location.hash = '#/settings/listening'")
        wait_for(browser, lambda b: page(b).get("write"), 10)
        got = cards(browser, "write")
        check("the minutes' engine saved by its marker: « Sur cet ordinateur » checked, « Prêt », its model on the card",
              checked(browser, "write") == [True, False] and [got[0].get("said"), got[0].get("model")] == ["Prêt", model_said(browser, LLM_MODEL)], got)

    # OpenAI chosen to transcribe before it was withdrawn (#1802): this computer hears, said above the cards until put away.
    openai = "https://api.openai.com/v1"
    heard = ('reminder = false\nengine = "service"\n' f'transcription_provider = "{openai}"\ntranscription_model = "whisper-1"\ntranscription_agreed = "api.openai.com"\n'
             f'minutes_provider = "{openai}"\nminutes_model = "gpt-x"\nminutes_agreed = "api.openai.com"\n')
    told = "const e = document.getElementById('transcription-withdrawn'); return e && e.checkVisibility() ? e.querySelector('[role=status]')?.textContent ?? '' : null"
    for lang, dark, sentence in (("fr_FR.UTF-8", False, "OpenAI n’est plus proposé pour la transcription\u00a0: {} le remplace, sur cet ordinateur."),
                                 ("en_US.UTF-8", True, "OpenAI is no longer offered for transcription. {} takes its place, on this computer.")):
        window = Window(meetings, lang, heard + ('appearance = "dark"\n' if dark else ""), env=engine)
        with window as browser:
            browser.execute_script("location.hash = '#/settings/listening'")
            wait_for(browser, lambda b: page(b).get("transcribe") and page(b).get("write"), 10)
            said, model = browser.execute_script(told), cards(browser, "transcribe")[0].get("model")
            check(f"{lang}: OpenAI withdrawn, what hears in its place is named, this computer's card checked", said == sentence.format(model) and checked(browser, "transcribe") == [True, False],
                  [said, model, checked(browser, "transcribe")])
            check(f"{lang}: OpenAI withdrawn, the minutes stay its own and the file is as it was", checked(browser, "write") == [False, True] and heard in window.file.read_text(),
                  [checked(browser, "write"), window.file.read_text()])
            level = browser.execute_script("const at = (e) => e.getBoundingClientRect(); const s = at(document.querySelector('#transcription-withdrawn .says')), b = at(document.getElementById('transcription-withdrawn-seen')),"
                                           " h = at(document.getElementById('transcription-title')); return [Math.abs(s.left - h.left) <= 1, b.left >= s.right, b.top < s.bottom && b.bottom > s.top]")
            check(f"{lang}: the withdrawal starts where the block's title does, « OK » beside it", level == [True, True, True], level)
            found = axe_violations(browser)
            check(f"{lang}: the withdrawal said, no violation of axe's WCAG 2.2 A and AA rules", found == [], found)
            shot(browser, f"i1802-withdrawn-{lang[:2]}-{'dark' if dark else 'light'}")
            # Typed by hand: refused with why, nothing saved.
            press(browser, "transcription-setup")
            press(browser, "transcription-advanced")
            wait_for(browser, lambda b: shown(b, "transcription-provider"), 3)
            browser.find_element(By.ID, "transcription-provider").send_keys(openai)
            browser.find_element(By.ID, "transcription-model").send_keys("whisper-1")
            press(browser, "transcription-own-agreed")
            press(browser, "transcription-own-save")
            answer = "return document.getElementById('transcription-said')?.textContent ?? ''"
            refused = wait_for(browser, lambda b: ("OpenAI n’est plus proposé" if lang.startswith("fr") else "OpenAI is no longer offered") in b.execute_script(answer), 5)
            check(f"{lang}: OpenAI's address typed by hand to transcribe is refused with why, nothing saved", refused and heard in window.file.read_text(),
                  [browser.execute_script(answer), window.file.read_text()])
            press(browser, "transcription-withdrawn-seen")
            gone = wait_for(browser, lambda b: b.execute_script(told) is None and "whisper-1" not in window.file.read_text(), 5)
            focus = browser.execute_script("return document.activeElement?.id")
            check(f"{lang}: put away, it is said no more, OpenAI out of the transcription alone, the focus on this computer's card",
                  gone and focus == "transcription-here" and 'minutes_model = "gpt-x"' in window.file.read_text(), [browser.execute_script(told), focus, window.file.read_text()])
    # Chosen otherwise while it is said: a server of one's own, then in another window a model of this computer. Kept in the
    # file, and OpenAI never written back over it.
    asked_to_transcribe = 'transcription_provider = "https://api.openai.com/v1"'
    for way in ("a service", "a model"):
        window = Window(meetings, "fr_FR.UTF-8", heard, env=engine)
        with window as browser:
            browser.execute_script("location.hash = '#/settings/listening'")
            before = wait_for(browser, lambda b: page(b).get("transcribe") and b.execute_script(told) is not None, 10)
            if way == "a service":
                press(browser, "transcription-setup")
                press(browser, "transcription-advanced")
                wait_for(browser, lambda b: shown(b, "transcription-provider"), 3)
                browser.find_element(By.ID, "transcription-provider").send_keys("http://127.0.0.1:9/v1")
                browser.find_element(By.ID, "transcription-model").send_keys("whisper-own")
                press(browser, "transcription-own-save")
                kept = ['engine = "service"', 'transcription_provider = "http://127.0.0.1:9/v1"', 'transcription_model = "whisper-own"']
            else:
                press(browser, "transcription-change")
                wait_for(browser, lambda b: shown(b, "model"), 3)
                choose(browser, "model", str(models / "ggml-small.bin"))
                kept = ['engine = "whisper"', "ggml-small.bin"]
            written_ = wait_for(browser, lambda b: all(line in window.file.read_text() for line in kept) and asked_to_transcribe not in window.file.read_text(), 5)
            gone = wait_for(browser, lambda b: page(b).get("transcribe") and b.execute_script(told) is None, 5)
            check(f"OpenAI withdrawn, {way} chosen while it is said: kept in the file, said no more", before and written_ and gone, [browser.execute_script(told), window.file.read_text()])
    # Its model not here, as for most who had a service transcribe: named all the same, and offered to download.
    bare_data = WORK / "data-openai-no-model"
    for lang, appearance in (("fr_FR.UTF-8", "light"), ("en_US.UTF-8", "dark")):
        window = Window(meetings, lang, heard + f'appearance = "{appearance}"\n', env=own_engine(bare_data))
        with window as browser:
            browser.execute_script("location.hash = '#/settings/listening'")
            offer = wait_for(browser, lambda b: page(b).get("transcribe") and b.execute_script("const e = document.querySelector('#model-state #model-fetch'); return !!e && e.checkVisibility()"), 10)
            card, said = cards(browser, "transcribe")[0], browser.execute_script(told)
            check(f"{lang}: OpenAI withdrawn, this computer's model not here: named as what takes its place, its card to download, the download offered",
                  offer and card.get("state") == "download" and bool(card.get("model")) and card["model"] in (said or ""), [offer, card, said])
            shot(browser, f"i1802-withdrawn-no-model-{lang[:2]}-{appearance}")


def bar_offers_no_engine_nor_language(now: dt.datetime) -> None:
    """CV. D125: the compact bar offers no engine and no language — at rest and while it records, its
    options hold the context and the microphone under one disclosure, never « Avancé »'s models (D91,
    gone with D122: a meeting's engine is chosen in Refaire) nor the meeting's language (D99, gone: it is
    the meeting's page's, D65)."""
    print("CV. the compact bar: no engine and no language in its options, at rest and recording (D125)")
    # What the opened options hold that chooses an engine or a language: by id, by class, by a list.
    chooses = ("const o = document.getElementById('small-options'); if (!o || o.hidden) return null;"
               " const shown = [...o.querySelectorAll('*')].filter((x) => x.getClientRects().length);"
               " return shown.filter((x) => /^small-(advanced|language|models)/.test(x.id) || x.closest('.models-advanced, .small-advanced, .small-language')"
               "   || (x.tagName === 'SELECT' && x.id !== 'small-microphone-choice')).map((x) => x.id || x.className || x.tagName);")
    opened = lambda b: b.execute_script("const o = document.getElementById('small-options'); return o !== null && !o.hidden")
    meetings = WORK / "bar-no-engine"
    meetings.mkdir()
    window = Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n', small=True)
    # A choice for the next meeting kept by a Kitokey before D125, beside the settings as it kept them:
    # removed at start, never read, so never applied to a recording without being shown (lina's point on #1299).
    (window.file.parent / "next-models.json").write_text(json.dumps({"minutes": {"provider": "http://127.0.0.1:9/v1", "model": "stale:1b"}}))
    (window.file.parent / "next-language.txt").write_text("de\n")
    with window as browser:
        wait_for(browser, lambda b: b.find_elements(By.ID, "small-record") and b.find_element(By.ID, "small-record").is_displayed(), 10)
        left = [name for name in ("next-models.json", "next-language.txt") if (window.file.parent / name).exists()]
        check("started: the bar's next choices an earlier Kitokey kept are removed, nothing left behind", left == [], left)
        browser.execute_script("document.getElementById('small-more').click()")
        wait_for(browser, opened, 3)
        time.sleep(1)
        rest = browser.execute_script(chooses)
        check("at rest, the bar's options choose no engine and no language", rest == [], rest)
        press(browser, "small-record")
        wait_for(browser, lambda b: b.find_element(By.ID, "small-stop").is_displayed(), 8)
        if not browser.execute_script("const o = document.getElementById('small-options'); return o !== null && !o.hidden"):
            browser.execute_script("document.getElementById('small-more').click()")
        wait_for(browser, opened, 3)
        time.sleep(1)
        live = browser.execute_script(chooses)
        check("recording, the bar's options choose no engine and no language", live == [], live)
        made = [folder for folder in meetings.iterdir() if (folder / "session.json").is_file()]
        check("a choice kept for the next meeting before D125 is not taken by the recording: no models.json, no language",
              len(made) == 1 and not (made[0] / "models.json").exists() and not (made[0] / "language").exists(),
              [(folder.name, sorted(p.name for p in folder.iterdir())) for folder in made])
        stop_from_small(browser)
