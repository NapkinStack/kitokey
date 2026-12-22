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
from e2e.look import LAYOUT_AUDIT, axe_violations, rings_in, shot, tokens
from e2e.page import TOAST_WATCH, choose, press, tab_for, technical
from e2e.report import check
from e2e.standins import LLM_MARKER, LLM_MODEL, WORK, own_engine
from e2e.window import Window, session, stop_from_small, wait_for

# The voices step's two files, as the shipped list names them.
VOICES_FILES = [address.rsplit("/", 1)[-1] for address in
                (json.loads((Path(__file__).resolve().parents[2] / "registry/models.json").read_text())["voices"][0][part]["address"] for part in ("segmentation", "embedding"))]


def engine_cards_drawn(now: dt.datetime) -> None:
    """CS. D122: one engine card, the same structure wherever an engine is offered — a fieldset per job,
    its legend the job, a native radio per card in its label, its state on the card (ready, to download,
    a key missing), « Auto » first in Settings and the first run, « Par défaut » first in a
    meeting's Refaire; a confidential meeting offered no online engine; each choice said to its caller
    with the card's state. Drawn by engineCards() itself, in its three scopes, from models_offered."""
    print("CS. the engine card: one structure in its three scopes, « Auto » first, its state on the card, no online engine for a confidential meeting (D122)")

    meetings = WORK / "engine-cards"
    session(meetings / "2026-11-26_10-00", now - dt.timedelta(hours=2), 30, {"local.wav": 1000})
    session(meetings / "2026-11-26_11-00", now - dt.timedelta(hours=1), 30, {"local.wav": 1000})
    (meetings / "2026-11-26_11-00" / "confidential").write_bytes(b"")
    service = {"name": "OpenRouter", "address": "https://openrouter.ai/api/v1", "models": ["mistralai/mistral-small"]}
    # Each scope drawn by engineCards() into the page, from the shell's own answer; each choice its
    # caller is told, recorded.
    mount = """
        const done = arguments[arguments.length - 1]; const service = arguments[0];
        (async () => {
          const core = window.__TAURI__.core;
          const next = await core.invoke('models_offered', { name: null });
          const meeting = await core.invoke('models_offered', { name: '2026-11-26_10-00' });
          const kept = await core.invoke('models_offered', { name: '2026-11-26_11-00' });
          const host = document.createElement('div'); host.id = 'cs-cards'; document.body.append(host);
          window.csTold = [];
          const draw = (key, options) => {
            const cards = engineCards({ words, ...options });
            cards.box.dataset.cs = key;
            cards.onChange((told) => window.csTold.push([key, told.value, told.state]));
            host.append(cards.box);
          };
          draw('settings-write', { job: 'write', offered: next, scope: 'settings', services: [service] });
          draw('settings-transcribe', { job: 'transcribe', offered: next, scope: 'settings', services: [] });
          draw('meeting-write', { job: 'write', offered: meeting, scope: 'meeting', services: [service] });
          draw('confidential-write', { job: 'write', offered: kept, scope: 'meeting', services: [service] });
          draw('first', { job: 'write', offered: next, scope: 'first', services: [] });
          draw('first-transcribe', { job: 'transcribe', offered: next, scope: 'first', services: [service] });
          return [next.auto_writing.model, next.auto_hearing.bytes];
        })().then(done, (why) => done(String(why)));"""
    # One structure, read the same way in every scope: the e2e's one reader of the card.
    read = """
        const box = document.querySelector(`fieldset[data-cs="${arguments[0]}"]`);
        if (!box) return null;
        return { job: box.dataset.job, legend: box.querySelector(':scope > legend')?.textContent ?? null,
          cards: [...box.children].filter((c) => c.classList.contains('engine-card')).map((c) => {
            const radio = c.querySelector(':scope > label > input[type=radio]');
            return { engine: c.dataset.engine, job: c.dataset.job, state: c.dataset.state, at: c.dataset.where,
              name: c.querySelector(':scope > label .name')?.textContent ?? null,
              where: c.querySelector(':scope > label .where')?.textContent ?? null,
              said: c.querySelector(':scope > label .state')?.textContent ?? null,
              facts: c.querySelector(':scope > label .facts')?.textContent ?? null,
              marked: c.querySelector(':scope > label .default') !== null,
              details: c.querySelector(':scope > details > summary') !== null,
              radio: radio ? [radio.name, radio.value, radio.checked, radio.disabled] : null };
          }) };"""
    # A data folder of the scenario's own: the Whisper models here are what it puts there, never what an
    # earlier scenario of the run left in the shared one (the attest of a09a184 found the default model
    # there, fetched by another scenario).
    data = WORK / "data-engine-cards"
    # Kitokey's own engine's model there (D219): « Auto » ready to write.
    window = Window(meetings, "fr_FR.UTF-8", 'reminder = false\n', env=own_engine(data))
    models = data / "kitokey" / "models"
    with window as browser:
        wait_for(browser, lambda b: b.execute_script("return typeof words === 'object' && words !== null"), 10)
        auto = browser.execute_async_script(mount, service)
        check("the scopes drawn by engineCards(), from models_offered", isinstance(auto, list), auto)
        cards = {key: browser.execute_script(read, key) for key in ("settings-write", "settings-transcribe", "meeting-write", "confidential-write", "first", "first-transcribe")}
        every = [card for key in cards if cards[key] for card in cards[key]["cards"]]
        groups = [{card["radio"][0] for card in cards[key]["cards"]} for key in cards if cards[key]]
        check("each scope one group of radios of its own: one name in a scope, none shared between two",
              all(len(names) == 1 for names in groups) and len(set().union(*groups)) == len(groups), groups)
        check("one structure in every scope: a fieldset per job, its legend, a native radio in each card's label, its state on the card, « Détails » behind",
              all(cards.values()) and all(c["legend"] for c in cards.values()) and every
              and all(card["radio"] and card["radio"][0].startswith(f"engine-{card['job']}-") and not card["radio"][3] and card["name"] and card["state"] in ("ready", "download", "setup")
                      and card["at"] in ("here", "online") and card["said"] and card["details"] for card in every),
              cards)
        write = cards["settings-write"]["cards"]
        check("Settings naming no writer: « Auto » first and chosen, ready with Kitokey's own engine's model here, said on its card, its place said, no model named (D145, D219)",
              write[0]["engine"] == "auto" and write[0]["radio"][1:3] == ["", True] and write[0]["state"] == "ready" and write[0]["at"] == "here"
              and write[0]["where"] == "Sur cet ordinateur" and write[0]["said"] == "Prêt",
              write[:1])
        check("then Kitokey's own engine, on this computer, and the service set up, online — no other engine of this computer (D219)",
              [c["engine"] for c in write[1:]] == ["local", "service"] and [c["at"] for c in write[1:]] == ["here", "online"],
              write)
        # Kitokey's own engine's marker is the address of no server: behind « Détails », its model and size alone — in the
        # first run's cards, in Settings', and in Refaire's « Par défaut » when Settings name that engine (D145, D219).
        # Cards built aside, never put in the page: the choices told below stay those of the cards above.
        shown = browser.execute_async_script("""
            const done = arguments[arguments.length - 1];
            (async () => {
              const core = window.__TAURI__.core;
              const next = await core.invoke('models_offered', { name: null });
              const meeting = await core.invoke('models_offered', { name: '2026-11-26_10-00' });
              const own = { ...meeting, minutes_provider: meeting.auto_writing.provider, minutes_model: meeting.auto_writing.model };
              const built = [...['first', 'settings'].map((scope) => [scope, next]), ['meeting', own]]
                .map(([scope, offered]) => engineCards({ words, job: 'write', offered, scope, services: [] }).box);
              done(built.map((box) => [...box.querySelectorAll('.engine-card')].map((card) => card.querySelector(':scope > details')?.textContent ?? '')));
            })().catch((why) => done(String(why)));""")
        check("no engine card's « Détails » shows Kitokey's own engine's marker, the address of no server: its model, behind it (D145, D219)",
              isinstance(shown, list) and all(any(LLM_MODEL in text for text in scope) for scope in shown)
              and not any(LLM_MARKER in text for scope in shown for text in scope),
              shown)
        # Settings' cards drawn again in a dialog as Refaire's, so that the layout audit (D157) reads them as it reads that
        # dialog: none of the text a card draws over another, its spans measured too.
        browser.execute_script("""
            const dialog = document.createElement('dialog'); dialog.className = 'dialog redo-dialog'; dialog.id = 'cs-audit';
            const copy = document.querySelector('#cs-cards [data-cs="settings-write"]').cloneNode(true);
            // A group of its own: radios sharing a name in one document are one group, and the copy's checked one would
            // uncheck Settings' own.
            for (const radio of copy.querySelectorAll('input[type=radio]')) radio.name += '-audit';
            dialog.append(copy);
            document.body.append(dialog); dialog.showModal();
            // Its pop ended before it is measured: from opacity 0, its first frame is what the audit leaves out (#1713).
            dialog.getAnimations({ subtree: true }).forEach((a) => a.finish());""")
        audit = browser.execute_script(LAYOUT_AUDIT)
        browser.execute_script("const d = document.getElementById('cs-audit'); d.close(); d.remove()")
        check("Settings' writing cards: the layout audit finds nothing drawn over anything else nor a card's part out of line"
              " with its siblings' (D157)",
              audit["boxes"] > 0 and not audit["overlaps"] and not audit["cards"],
              {"boxes": audit["boxes"], "overlaps": audit["overlaps"], "cards": audit["cards"]})
        hear = cards["settings-transcribe"]["cards"]
        check("to transcribe, no Whisper model in the scenario's folder: « Auto » the default one, to download at its size",
              hear[0]["engine"] == "auto" and hear[0]["state"] == "download" and hear[0]["said"] == "À télécharger · 874 Mo".replace(" ", " ")
              and hear[0]["radio"][2] and isinstance(auto, list) and auto[1] == 874_188_075,
              hear)
        (models / "ggml-large-v3-turbo-q8_0.bin").write_bytes(b"\0" * 16)
        browser.execute_async_script("""
            const done = arguments[arguments.length - 1];
            window.__TAURI__.core.invoke('models_offered', { name: null }).then((offered) => {
              const cards = engineCards({ words, job: 'transcribe', offered, scope: 'settings', services: [] });
              cards.box.dataset.cs = 'settings-transcribe-here';
              document.getElementById('cs-cards').append(cards.box);
              done(true);
            }, (why) => done(String(why)));""")
        here = (browser.execute_script(read, "settings-transcribe-here") or {"cards": []})["cards"]
        check("then the default Whisper model put in the scenario's folder: « Auto » ready, said « Prêt », its place said, no model named (D145)",
              here and here[0]["engine"] == "auto" and here[0]["state"] == "ready" and here[0]["said"] == "Prêt"
              and here[0]["where"] == "Sur cet ordinateur",
              here[:1])
        own = cards["meeting-write"]["cards"]
        check("a meeting that chose none: « Par défaut » first, marked and chosen, then the engines",
              own[0]["marked"] and own[0]["radio"][1:3] == ["", True] and sum(c["marked"] for c in own) == 1 and any(c["at"] == "online" for c in own),
              own)
        kept = cards["confidential-write"]["cards"]
        check("a confidential meeting is offered no online engine (D60)", kept and all(c["at"] == "here" for c in kept), kept)
        first = cards["first"]["cards"]
        check("the first run: three cards by kind, « Auto » first and marked, then this computer, then online — its key missing",
              [c["radio"][1] for c in first] == ["", "local", "online"] and first[0]["marked"] and first[0]["radio"][2]
              and [c["state"] for c in first] == ["ready", "ready", "setup"] and first[1]["at"] == "here" and first[2]["at"] == "online",
              first)
        # #1355: the « Service en ligne » card says what leaves for its job — the text to write, the audio to transcribe.
        online = {key: next((c["facts"] for c in (cards[key] or {"cards": []})["cards"] if c["engine"] == "online"), None) for key in ("first", "first-transcribe")}
        check("the first run's online card says what leaves for its job: the text alone to write, the audio to transcribe — never « jamais le son » there",
              online["first"] == "Plus rapide. Seul le texte part, jamais le son."
              and online["first-transcribe"] is not None and "L’audio part" in online["first-transcribe"] and "jamais le son" not in online["first-transcribe"],
              online)
        # Each card chosen in turn, as a click on its radio: its caller told the card's value and state.
        browser.execute_script("""for (const box of document.querySelectorAll('#cs-cards fieldset'))
            for (const radio of box.querySelectorAll('input[type=radio]')) radio.click();""")
        told = browser.execute_script("return window.csTold")
        expected = [[key, card["radio"][1], card["state"]] for key in cards for card in cards[key]["cards"] if not card["radio"][2]]
        check("each choice tells its caller the card's value and its state, once", sorted(map(tuple, told)) == sorted(map(tuple, expected)), (told, expected))


def disclosures_alike(now: dt.datetime) -> None:
    """DS. D156, criterion 2 (design audit F5): every `details > summary` — an engine card's « Détails » in Settings,
    « Détails de la réunion » on a meeting's page — leads with the same disclosure glyph, Lucide's chevron, the browser's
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
        wait_for(browser, lambda b: b.execute_script(summaries), 10)
        in_settings = browser.execute_script(summaries)
        gaps = []
        for key in ["recording", "listening", "sharing", "storage", "general"]:
            browser.execute_script("document.querySelector(`#settings [role=tab][data-key=${arguments[0]}]`)?.click()", key)
            wait_for(browser, lambda b: (b.execute_script(apart) or [""])[0] == f"settings-panel-{key}", 3)
            gaps.append(browser.execute_script(apart))
        check("Settings: each tab's sections 16 px apart, one from the next (D156, v5's p-settings)",
              len(gaps) == 5 and all(g is not None for g in gaps) and any(g[1] for g in gaps)
              and all(space == 16 for g in gaps for space in g[1]), gaps)
        browser.execute_script("location.hash = arguments[0]", f"#/meeting/{meeting.name}")
        wait_for(browser, lambda b: b.find_elements(By.ID, "meeting-details"), 10)
        tab_for(browser, "meeting-details")
        on_page = browser.execute_script(summaries)
        seen = in_settings + on_page
        check("every details > summary, an engine card's in Settings and « Détails de la réunion », leads with the one disclosure glyph, no marker of the browser's (D156)",
              bool(in_settings) and any(where == "meeting-details-summary" for where, *_ in on_page)
              and all(glyph == "glyph disclosure" and tag == "svg" and shown != "list-item" for _, glyph, tag, shown in seen), seen)


LISTENING_AT_REST = """const out = [], seen = (e) => e.checkVisibility() && !e.closest('[hidden]');
const root = document.getElementById('settings-panel-listening');
if (!root) return null;
const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
for (let n = walker.nextNode(); n; n = walker.nextNode()) {
  const p = n.parentElement, text = n.textContent.trim();
  if (!text || !p || p.closest('select, script, style') || !seen(p)) continue;
  out.push(text);
}
for (const s of root.querySelectorAll('select')) if (seen(s) && s.selectedOptions[0]) out.push(s.selectedOptions[0].textContent.trim());
for (const f of root.querySelectorAll('input:not([type=checkbox]):not([type=radio]), textarea')) if (seen(f) && f.value) out.push(f.value);
return out"""


def rest_technical(text: str, ids: set[str]) -> list[str]:
    """What of a sentence read at rest is technical (D149, D123's oracle on #1397): `technical`'s address, port, domain
    and engine's name, a path, an id the engines offered hold."""
    found = technical(text)
    if re.search(r"https?://|\blocalhost\b|(?:^|[\s«(])(?:~?/[\w.-]+){2,}|\b[A-Za-z]:\\", text):
        found.append("address or path")
    found += [f"id {one}" for one in sorted(ids) if one in text]
    return [f"{one}: {text}" for one in found]


def fields_ringed(now: dt.datetime) -> None:
    """RF. D169: every field and every choice card of Settings — a select, a check box, an engine card, a segmented
    control, a kind tile — focused by the keyboard at 1100 px, light then dark: its family's ring (RINGS, D162) and no
    ring cut by its container nor reaching a neighbour (the shot's box check, D157). Settings has no text area (the
    meeting's context has one, not read here); 1080 px high, as D155's sweep, each tab read
    from its top: RINGS' « covered » is a corner no element answers for, so one scrolled out of the window."""
    print("RF. Settings' fields and choice cards focused at 1100 px, both themes (D169): each ringed as a button, whole, apart")
    meetings = WORK / "fields-ringed"
    meetings.mkdir()
    kinds = {"select": "#settings select", "checkbox": "#settings input[type=checkbox]", "card": "#settings .engine-card input",
             "seg": "#settings .seg input", "tile": "#settings .kinds .tile input"}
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
            for tab in ("recording", "listening", "sharing", "storage", "general"):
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
    """EC. D149, Settings › « Écoute et rédaction » as v5 draws it: a section « Moteurs »; listening one choice among
    three (Auto, Sur cet ordinateur, Service en ligne), a segmented control of native radios; writing one row of three
    engine cards, the same three; under each, while Auto is chosen, « Aujourd'hui, Auto utilise un moteur sur cet
    ordinateur. »; the meetings' language behind its own disclosure, its value in its summary, saved at once. At rest
    the tab shows no select, no engine id, no address, no path. Each of today's choices still reachable: a Whisper
    model, Kitokey's own engine (D219), a service, the downloads, Auto chosen back as no engine in settings.toml."""
    print("EC. Settings › Écoute et rédaction (D149): « Moteurs », a choice of three per job, nothing technical at rest, each engine still chosen and saved")

    meetings = WORK / "settings-engine-cards"
    meetings.mkdir()
    data = WORK / "data-settings-engine-cards"
    # Kitokey's own engine's model here (D219): « Sur cet ordinateur » can be saved to write.
    engine = own_engine(data)
    models = data / "kitokey" / "models"
    # At rest as v5 draws it: Auto's model here, ready (its download, an empty state, is not the page at rest).
    (models / "ggml-large-v3-turbo-q8_0.bin").write_bytes(b"\0" * 16)
    (models / "ggml-small.bin").write_bytes(b"\0" * 16)
    # Each job's choice as the page holds it: its group, its radios' values in order, the one checked, and its line.
    read = """
        const one = (group, today) => { const g = document.getElementById(group); if (!g) return null;
          const radios = [...g.querySelectorAll('input[type=radio]')];
          const t = document.getElementById(today);
          return { tag: g.tagName.toLowerCase(), cls: g.className, role: g.getAttribute('role'), shown: g.getClientRects().length > 0,
            values: radios.map((r) => r.value), ids: radios.map((r) => r.id), checked: radios.find((r) => r.checked)?.value ?? null,
            names: radios.map((r) => (r.closest('label')?.innerText ?? '').replace(/\\s+/g, ' ').trim()),
            marks: radios.map((r) => [...(r.closest('label')?.querySelectorAll('svg') ?? [])].some((m) => m.getClientRects().length > 0)),
            named: (g.getAttribute('aria-labelledby') ?? '').split(/\\s+/).filter(Boolean)
              .map((id) => document.getElementById(id)?.textContent.trim() ?? '').join(' ').trim(),
            title: document.getElementById('transcription-title')?.textContent.trim() ?? null,
            today: t && t.getClientRects().length > 0 ? t.textContent.trim() : null }; };
        const panel = document.getElementById('settings-panel-listening');
        return { hear: one('transcription-where', 'transcription-today'), write: one('engine-cards-write', 'minutes-today'),
          headings: [...(panel?.querySelectorAll('h2') ?? [])].map((h) => h.textContent.trim()),
          selects: [...(panel?.querySelectorAll('select') ?? [])].filter((s) => s.getClientRects().length > 0 && !s.closest('[hidden]')).map((s) => s.id),
          advanced: [...(panel?.querySelectorAll('[aria-expanded]') ?? [])].filter((t) => t.getClientRects().length > 0 && /Avancé|Advanced/.test(t.textContent)).map((t) => t.id) };"""
    shown = lambda browser, element_id: browser.execute_script("return document.getElementById(arguments[0])?.getClientRects().length > 0", element_id)
    # A radio chosen as a person does, by its click; the page drawn again since read off a mark on the group.
    picked = "const r = document.getElementById(arguments[0]); if (!r) return false; r.click(); return true"
    marked = "const g = document.getElementById(arguments[0]); if (g) g.dataset.before = 'yes'"
    settled = ("const g = document.getElementById(arguments[0]); if (!g || g.dataset.before) return false;"
               " return g.querySelector('input[type=radio]:checked')?.value === arguments[1]")
    drawn_with = lambda browser, group, value: wait_for(browser, lambda b: b.execute_script(settled, group, value), 5)
    keys = lambda browser, *sent: ActionChains(browser).send_keys(*sent).perform()
    window = Window(meetings, "fr_FR.UTF-8", 'reminder = false\n', env=engine)
    with window as browser:
        browser.set_window_size(1440, 900)
        browser.execute_script("location.hash = '#/settings/listening'")
        drawn = wait_for(browser, lambda b: ((b.execute_script(read) or {}).get("hear") or {}).get("shown") and ((b.execute_script(read) or {}).get("write") or {}).get("shown"), 10)
        at_rest = browser.execute_script(read)
        hear, write = at_rest["hear"] or {}, at_rest["write"] or {}
        check("« Écoute et rédaction »: its section is « Moteurs », « Modèles » gone (D149, the audit's M1)",
              drawn and "Moteurs" in at_rest["headings"] and "Modèles" not in at_rest["headings"], at_rest["headings"])
        check("listening: one choice of three, a segmented control of native radios — Auto, Sur cet ordinateur, Service en ligne —, Auto chosen",
              hear.get("cls") == "seg" and hear.get("role") == "radiogroup" and hear.get("values") == ["auto", "here", "online"]
              and hear.get("names") == ["Auto", "Sur cet ordinateur", "Service en ligne"] and hear.get("checked") == "auto", hear)
        # The group named by its title (WAI-ARIA APG Radio Group, WCAG 4.1.2: axe has no rule naming a radiogroup), and the
        # chosen segment marked by its check, not by colour alone (WCAG 1.4.1) — ines's mS3 and mS1 on #1592.
        check("listening: the segmented control named by its title « Transcription » (aria-labelledby resolved, not empty)",
              bool(hear.get("named")) and hear.get("named") == hear.get("title") == "Transcription", [hear.get("named"), hear.get("title")])
        check("listening: the chosen segment alone shows its check — Auto's drawn, the two others' not (1.4.1, not colour alone)",
              hear.get("marks") == [True, False, False], hear.get("marks"))
        check("writing: one row of three engine cards — Auto, Sur cet ordinateur, Service en ligne —, Auto chosen",
              write.get("tag") == "fieldset" and write.get("values") == ["auto", "here", "online"]
              and [n.split(" ")[0] for n in write.get("names", [])] == ["Auto", "Sur", "Service"] and write.get("checked") == "auto", write)
        today = "Aujourd’hui, Auto utilise un moteur sur cet ordinateur."
        check("under each, Auto chosen: « Aujourd’hui, Auto utilise un moteur sur cet ordinateur. », no model named",
              hear.get("today") == today and write.get("today") == today, [hear.get("today"), write.get("today")])
        # Nothing technical at rest: no list, no engine id, no address, no path; no « Avancé » shown while Auto is chosen.
        ids = {"ggml-small", "ggml-large", LLM_MODEL, "Qwen3-8B", "kitokey-llm", "large-v3", "whisper", "127.0.0.1"}
        said = [one for text in browser.execute_script(LISTENING_AT_REST) or [] for one in rest_technical(text, ids)]
        check("at rest: no select, no engine id, no address, no path in the tab, no « Avancé » shown (D149)",
              drawn and at_rest["selects"] == [] and said == [] and at_rest["advanced"] == [], [at_rest["selects"], said, at_rest["advanced"]])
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
        written = lambda: window.file.read_text() if window.file.exists() else ""
        keys_of = lambda: sorted(line.split(" = ")[0] for line in written().splitlines() if " = " in line)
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
        # Listening on this computer: its list of models and the downloads; a Whisper model saved, then Auto back.
        browser.execute_script(picked, "transcription-here")
        here = wait_for(browser, lambda b: shown(b, "model") and shown(b, "offered-toggle"), 3)
        check("« Sur cet ordinateur » chosen to listen: the model's list and the downloads shown, its line gone",
              here and (browser.execute_script(read)["hear"] or {}).get("today") is None, browser.execute_script(read)["hear"])
        browser.execute_script(marked, "transcription-where")
        choose(browser, "model", str(models / "ggml-small.bin"))
        saved = wait_for(browser, lambda b: "ggml-small.bin" in written(), 5)
        again = drawn_with(browser, "transcription-where", "here")
        check("a Whisper model chosen: saved as Settings' model, « Sur cet ordinateur » chosen once drawn again", saved and again,
              [written(), browser.execute_script(read)["hear"]])
        # An arrow only passing through Auto saves nothing (ines, #1592): Auto saved clears the job's engine (main.rs), and
        # the native radios check as the focus moves (WAI-ARIA APG: selection follows focus only where it costs nothing).
        def through_auto(group, here, kept):
            browser.execute_script("document.getElementById(arguments[0])?.focus()", here)
            ActionChains(browser).send_keys(Keys.ARROW_LEFT).perform()
            on_auto = wait_for(browser, lambda b: (b.execute_script(read)[group] or {}).get("checked") == "auto", 2)
            ActionChains(browser).send_keys(Keys.ARROW_RIGHT).perform()
            back_ = wait_for(browser, lambda b: (b.execute_script(read)[group] or {}).get("checked") == "here", 2)
            time.sleep(1)
            return on_auto and back_ and all(k in written() for k in kept)
        passed = through_auto("hear", "transcription-here", ["ggml-small.bin"])
        check("listening: ← to Auto then → back by the keyboard, the Whisper model still saved, nothing cleared (#1592)", passed, [keys_of(), written()])
        # Auto reached by an arrow and left there, the focus gone from the choice: saved, as the page shows it.
        browser.execute_script("document.getElementById('transcription-here')?.focus()")
        ActionChains(browser).send_keys(Keys.ARROW_LEFT).perform()
        ActionChains(browser).send_keys(Keys.TAB).perform()
        left = wait_for(browser, lambda b: "model" not in keys_of() and "engine" not in keys_of(), 5)
        check("listening: Auto reached by ← and the focus taken away by Tab: saved, no `model` in settings.toml (#1592)", left, [keys_of(), written()])
        browser.execute_script(picked, "transcription-here")
        choose(browser, "model", str(models / "ggml-small.bin"))
        wait_for(browser, lambda b: "ggml-small.bin" in written(), 5)
        drawn_with(browser, "transcription-where", "here")
        browser.execute_script(marked, "transcription-where")
        browser.execute_script(picked, "transcription-auto")
        auto = wait_for(browser, lambda b: "model" not in keys_of() and "engine" not in keys_of(), 5)
        back = drawn_with(browser, "transcription-where", "auto")
        check("Auto chosen back to listen: no `model`, no `engine` in settings.toml, Auto chosen", auto and back, [keys_of(), written()])
        browser.execute_script(picked, "transcription-online")
        online = wait_for(browser, lambda b: shown(b, "transcription-service") and shown(b, "transcription-advanced"), 3)
        check("« Service en ligne » chosen to listen: the services and their « Avancé » shown", online,
              [shown(browser, "transcription-service"), shown(browser, "transcription-advanced")])
        held = browser.execute_script("return [...(document.getElementById('transcription-advanced-panel')?.querySelectorAll('input, select, button') ?? [])].map((c) => c.id)")
        check("« Avancé » holds only the own server: its address, its model, its agreement, its « Enregistrer »",
              held == ["transcription-provider", "transcription-model", "transcription-own-agreed", "transcription-own-save"], held)
        browser.execute_script(picked, "transcription-auto")
        wait_for(browser, lambda b: (b.execute_script(read)["hear"] or {}).get("checked") == "auto", 5)
        # Writing on this computer: Kitokey's own engine saved; then Auto back; a service offered.
        browser.execute_script(picked, "minutes-here")
        here = wait_for(browser, lambda b: shown(b, "minutes-save"), 3)
        check("« Sur cet ordinateur » chosen to write: Kitokey's own engine with « Enregistrer », its line gone, no list of models (D219)",
              here and (browser.execute_script(read)["write"] or {}).get("today") is None, browser.execute_script(read)["write"])
        browser.execute_script(marked, "engine-cards-write")
        browser.execute_script(TOAST_WATCH)
        press(browser, "minutes-save")
        saved = wait_for(browser, lambda b: f'minutes_model = "{LLM_MODEL}"' in written() and f'minutes_provider = "{LLM_MARKER}"' in written(), 5)
        again = drawn_with(browser, "engine-cards-write", "here")
        check("Kitokey's own engine saved to write, by its marker, « Sur cet ordinateur » chosen once drawn again (D219)", saved and again,
              [written(), browser.execute_script(read)["write"]])
        passed = through_auto("write", "minutes-here", [f'minutes_model = "{LLM_MODEL}"', f'minutes_provider = "{LLM_MARKER}"'])
        check("writing: ← to Auto then → back by the keyboard, Kitokey's own engine still saved (#1592)", passed, [keys_of(), written()])
        browser.execute_script("document.getElementById('minutes-here')?.focus()")
        ActionChains(browser).send_keys(Keys.ARROW_LEFT).perform()
        ActionChains(browser).send_keys(Keys.SPACE).perform()
        spaced = wait_for(browser, lambda b: "minutes_model" not in keys_of() and "minutes_provider" not in keys_of(), 5)
        check("writing: Auto reached by ← and Space pressed on it: saved, no `minutes_provider` in settings.toml (#1592)", spaced, [keys_of(), written()])
        browser.execute_script(picked, "minutes-here")
        press(browser, "minutes-save")
        wait_for(browser, lambda b: f'minutes_model = "{LLM_MODEL}"' in written(), 5)
        drawn_with(browser, "engine-cards-write", "here")
        browser.execute_script(marked, "engine-cards-write")
        browser.execute_script(picked, "minutes-auto")
        auto = wait_for(browser, lambda b: "minutes_model" not in keys_of() and "minutes_provider" not in keys_of(), 5)
        back = drawn_with(browser, "engine-cards-write", "auto")
        check("Auto chosen back to write: no `minutes_provider`, no `minutes_model` in settings.toml, Auto chosen", auto and back, [keys_of(), written()])
        browser.execute_script(picked, "minutes-online")
        online = wait_for(browser, lambda b: shown(b, "minutes-service") and shown(b, "minutes-advanced"), 3)
        check("« Service en ligne » chosen to write: the services and their « Avancé » shown", online,
              [shown(browser, "minutes-service"), shown(browser, "minutes-advanced")])
        held = browser.execute_script("return [...(document.getElementById('minutes-advanced-panel')?.querySelectorAll('input, select, button') ?? [])].map((c) => c.id)")
        check("writing's « Avancé » holds only the own server: its address, its model, its « Enregistrer »",
              held == ["minutes-address", "minutes-model", "minutes-own-save"], held)
        browser.execute_script(picked, "minutes-auto")
        wait_for(browser, lambda b: (b.execute_script(read)["write"] or {}).get("checked") == "auto", 5)
        # The choice the user leaves stays over a drawing: « Sur cet ordinateur » chosen, not saved, Settings drawn again.
        browser.execute_script(picked, "transcription-here")
        browser.execute_script(marked, "transcription-where")
        browser.execute_script("refresh()")
        kept = drawn_with(browser, "transcription-where", "here") and wait_for(browser, lambda b: shown(b, "model"), 3)
        check("« Sur cet ordinateur » chosen, Settings drawn again: still chosen, its list shown", kept, browser.execute_script(read)["hear"])
        browser.execute_script(picked, "transcription-auto")
        wait_for(browser, lambda b: (b.execute_script(read)["hear"] or {}).get("checked") == "auto", 5)
        # The voices (D223): where they are told apart, one card and no choice — no engine online does it (until D239).
        voice = """
            const g = document.getElementById('engine-cards-voices'); if (!g) return null;
            const text = (e) => (e && e.checkVisibility() ? e.innerText.replace(/\\s+/g, ' ').trim() : null);
            const own = g.closest('section') ?? g.parentElement;
            return { tag: g.tagName, named: document.getElementById(g.getAttribute('aria-labelledby'))?.textContent.trim() ?? null,
              cards: [...g.querySelectorAll('.engine-card')].map((c) => ({ name: text(c.querySelector('.name')), where: text(c.querySelector('.where')),
                model: text(c.querySelector('.model b')), mark: text(c.querySelector('.default')), state: c.dataset.state, said: text(c.querySelector('.state')) })),
              controls: g.querySelectorAll('input, button, select, a').length, auto: /\\bAuto\\b/.test(g.textContent),
              asked: !!own?.querySelector('#voices-told') };"""
        voices = browser.execute_script(voice) or {}
        alone = voices.get("cards") or []
        check("the voices: a group named « Voix », their question under it, one card and nothing to choose — no radio, no button, no « Auto » (D223)",
              [voices.get(key) for key in ("tag", "named", "controls", "auto", "asked")] == ["FIELDSET", "Voix", 0, False, True] and len(alone) == 1, voices)
        check("the voices' card: « Sur cet ordinateur », « Rien ne quitte cet ordinateur. », its model named, no « Par défaut »",
              [[c.get(key) for key in ("name", "where", "model", "mark")] for c in alone]
              == [["Sur cet ordinateur", "Rien ne quitte cet ordinateur.", "3D-Speaker CAM++", None]], alone)
        # Two files make the voices' model: « Prêt » is said with both here, never with one.
        states = [[c.get("state"), c.get("said")] for c in alone]
        for name in VOICES_FILES:
            (models / name).write_bytes(b"\0" * 16)
            browser.execute_script("document.getElementById('engine-cards-voices')?.setAttribute('data-before', 'yes'); refresh()")
            wait_for(browser, lambda b: b.execute_script("const g = document.getElementById('engine-cards-voices'); return !!g && !g.dataset.before"), 5)
            states += [[c.get("state"), c.get("said")] for c in (browser.execute_script(voice) or {}).get("cards", [])]
        check("the voices' card: to download with no file here, still so with one of the two, « Prêt » with both",
              [state for state, _ in states] == ["download", "download", "ready"] and (states[0][1] or "").startswith("À télécharger · ") and states[2][1] == "Prêt", states)
        found = axe_violations(browser)
        check("fr, light: « Écoute et rédaction » at rest, no violation of axe's WCAG 2.2 A and AA rules", found == [], found)
        shot(browser, "d149-listening-1440-light")
        # The engines unread (models_offered refused): the choices as before D149, the way on this computer or a
        # service, nothing hidden behind a choice of « Auto » that cannot be drawn (D122).
        browser.execute_async_script("const done = arguments[arguments.length - 1]; const invoke = window.__TAURI__.core.invoke;"
                                     " Promise.all([invoke('settings_shown'), invoke('minutes_shown')])"
                                     ".then(([shown, minutes]) => { showSettings(shown, minutes, words, null); done(true); }, (why) => done(String(why)))")
        bare = wait_for(browser, lambda b: b.execute_script("return !document.getElementById('transcription-auto') && !document.getElementById('minutes-auto')"
                                                             " && !!document.getElementById('transcription-here') && !!document.getElementById('minutes-here')"), 5)
        check("models_offered refused: no « Auto », each job's way on this computer or a service still offered", bare,
              browser.execute_script("return ['transcription-auto', 'minutes-auto', 'transcription-here', 'minutes-here'].map((id) => !!document.getElementById(id))"))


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
