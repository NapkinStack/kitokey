"""The window's end-to-end scenario: Kitokey started with `--window` by tauri-driver, the page
read as WebKitGTK shows it, over WebDriver. Sessions are made here; nothing is recorded.

    python3 scripts/e2e_window.py <kitokey-binary> <work-folder>

Prints one line per check, `ok` or `FAIL`, and exits 1 on any failure.
"""

from __future__ import annotations
import datetime as dt
import json
import math
import os
import shutil
import struct
import subprocess
import sys
import time
import traceback
import wave
from pathlib import Path
from selenium.common.exceptions import NoSuchWindowException, StaleElementReferenceException, TimeoutException
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from selenium.webdriver.support.expected_conditions import staleness_of
from selenium.webdriver.support.select import Select
from selenium.webdriver.support.wait import WebDriverWait
from e2e.announcements import meeting_told_once, page_said_once, toast_kinds, toasts_said
from e2e.bar import announced, bar_after_stop, bar_is_a_pill, bar_opened, bar_window, recording_found, recording_found_not_forgotten
from e2e.confidential import confidential_every_way, confidential_kept, confidential_locked, confidential_sent
from e2e.context import context_before_start, context_gaps, context_written
from e2e.downloads import cancelled_at_once, fetch_shown_in_place, models_on_the_page, own_models
from e2e.engines import engines_ran_on, kitokey_llm_fetched, kitokey_llm_written, models_advanced
from e2e.first_run import first_run, first_run_ready
from e2e.first_run_screens import first_run_screens
from e2e.focus import focus_kept, focus_swept_en, focus_swept_fr
from e2e.formats import formats_managed, formats_redone
from e2e.keys import gestures_answer, keys_first_surfaces, keys_keep_place, keys_taught, menus_answer_keys
from e2e.lifecycle import ends_on_sigterm
from e2e.look import GROUND, TOKEN_COLOUR, buttons_fit, played_to, shot, shot_themed
from e2e.looks import axe_first_surfaces, empty_pictured, gallery_shown, pages_seen, window_looks
from e2e.meeting_actions import meeting_exported, meeting_named, meeting_renamed, meeting_trashed
from e2e.meeting_head import meeting_actions_bar, meeting_icon_tooltips, meta_line_a_chip
from e2e.meeting_page import channel_added_from_page, page_estimate, page_one_bar, steps_named
from e2e.meeting_panes import meeting_details, meeting_tabs, sidebar_folded, two_panes
from e2e.microphone import microphone_chosen, microphone_latest_answer, microphone_rollback
from e2e.minutes import minutes_checked, minutes_copied, summaries_to_a_folder
from e2e.models_catalogue import list_refreshed, model_offered, models_guided, models_listed, speech_offered, transcription_guided
from e2e.page import BAR_H, BAR_W, REDO_DIALOG, TAB_OF, TOAST_WATCH, advanced_unfolded, choose, free, group, kept_versions, open_details, press, redo_choose, redo_open, redo_pick, rows, said_in_place, show_tab, tester_click, toast_now, week_of
from e2e.palette import dates_mentioned, palette_used
from e2e.player import cloud_chip_left, player_drawn, player_when_it_plays, ring_on_row, waveform_at_first_opening, waveform_drawn
from e2e.pointer import press_on_the_page_left
from e2e.previous import previous_summary_back, previous_transcript_back, versions_kept, versions_tidied
from e2e.redo import redo_choice_starts_nothing, redo_from_the_bar, redo_offers_the_services_models, redo_says_what_follows, redo_says_what_is_wrong
from e2e.report import FAILED, LINES, check, lines_seen, section, timed
from e2e.search import actions_rows, found_by_what_was_said, titled_from_highlight
from e2e.services import destinations_kept, example_tried, key_kept_to_its_host, service_named, summary_sent
from e2e.settings import app_language, appearance_chosen, meeting_language, settings_folded, settings_narrow_without_model, settings_tabbed, settings_version, text_size_kept, unsaved_choice_kept, zoomed_with_keys
from e2e.settings_engines import bar_offers_no_engine_nor_language, disclosures_alike, engine_cards_drawn, fields_ringed, settings_engine_cards
from e2e.silence import nothing_silent
from e2e.sound import heard_checked, sound_checked
from e2e.standins import BY_OWN_ENGINE, LLM_MARKER, LLM_MODEL, TEST_CAUSES, WORK, own_engine
from e2e.store import store_shots
from e2e.transcript import agreement_kept_drawn_again, corrections_gated, lines_play_from_their_time, marks_coloured, transcript_corrected, word_after_a_gap, words_folded
from e2e.trial import trial_left, trial_over
from e2e.voices import speakers_by_line, speakers_named, voices_number_asked, voices_on_the_lines
from e2e.window import Window, playable, read, session, wait_for

def redo_offered(browser, step: str) -> list[str]:
    """The cards Refaire's dialog offers for a step, opened if it is not: their names."""
    return (redo_open(browser, step) or {}).get("names", [])


# The run's own output, made by e2e.sh: the window's sound goes there, never to the speakers.
QUIET = os.environ.get("PULSE_SINK", "")


# What WirePlumber remembers of an application's sound, by its name: the user's own Kitokey
# shares it, so a run that changes a volume there changes theirs.
REMEMBERED = Path(os.environ.get("XDG_STATE_HOME") or Path.home() / ".local" / "state") / "wireplumber" / "stream-properties"


def remembered() -> str | None:
    """The volume the system keeps for Kitokey's sound, as its line says it."""
    if not REMEMBERED.exists():
        return None
    return next((line for line in REMEMBERED.read_text().splitlines() if line.startswith("Output/Audio:application.name:kitokey=")), None)


def same_volume(one: str | None, other: str | None) -> bool:
    """The same volume remembered: the level, the mute and each channel's level the user hears — never
    the layout of the last stream that played: a mono meeting at the same level writes one channel,
    `MONO`, where a stereo one wrote two (#1411). Every channel at one level, that level is compared;
    else each channel's, by its name — a balance swapped is heard (#1467). The system writes the
    line's keys in no fixed order."""
    def heard(line: str | None):
        said = line and json.loads(line.split("=", 1)[1])
        if not said:
            return said
        levels = said.get("channelVolumes", [])
        channels = levels[0] if len(set(levels)) == 1 else list(zip(said.get("channelMap", []), levels))
        return (said.get("volume"), said.get("mute"), channels)
    return heard(one) == heard(other)


def main() -> int:
    now = dt.datetime.now().astimezone()
    began = time.monotonic()
    # Each scenario main() plays, timed (#862). In the shard that plays main()'s own scenarios alone
    # (KITOKEY_E2E_PART=main, scripts/e2e_sharded.sh), the others are the other shards'.
    import e2e_only

    inline = os.environ.get("KITOKEY_E2E_PART", "") == "main"
    for name in e2e_only.scenarios(Path(__file__).read_text()):
        globals()[name] = (lambda now: None) if inline else timed(globals()[name])
    # A partial run (pytest's -k, scripts/e2e_only.py): the scenarios KITOKEY_E2E_ONLY names, alone,
    # said first — never read as a full run: e2e.sh says it again, and never passes it.
    if os.environ.get("KITOKEY_E2E_ONLY", "").strip():
        try:
            played = e2e_only.chosen(Path(__file__).read_text(), os.environ["KITOKEY_E2E_ONLY"])
        except SystemExit as refused:
            # On the output the evidence keeps, as every line of the run.
            print(refused)
            return 1
        print(f"partial run: {', '.join(played)}")
        for name in played:
            globals()[name](now)
        return 1 if FAILED else 0
    with section("H. the window, in French: the meetings by week, what each holds and weighs"):
        sessions = WORK / "sessions"
        # Sessions this week, last week, earlier this month when there is room for one, two months
        # ago; one whose start is written with an offset of hours alone; one whose start is no instant.
        this, last, months = now - dt.timedelta(seconds=30), now - dt.timedelta(days=7), now - dt.timedelta(days=61)
        earlier = (week_of(now) - dt.timedelta(days=8)).replace(hour=12)
        hours_only = (now - dt.timedelta(days=3)).astimezone(dt.timezone(dt.timedelta(hours=2)))
        session(
            sessions / "a", last, 42, {"me.wav": 100_000_000, "others.wav": 100_000_000, "transcript.jsonl": 7000, "minutes.md": 500}, "v1"
        )
        session(sessions / "b", this, None, {"local.wav": 2000})
        session(sessions / "c", months, 35, {"transcript.jsonl": 3000})
        session(sessions / "e", earlier, 20, {"transcript.jsonl": 1000})
        session(sessions / "f", hours_only, 10, {"local.wav": 999_999})
        record = json.loads((sessions / "f" / "session.json").read_text())
        for key in ("started", "stopped"):
            record[key] = record[key].replace("+02:00", "+02")
        (sessions / "f" / "session.json").write_text(json.dumps(record))
        (sessions / "g").mkdir(parents=True)
        (sessions / "g" / "session.json").write_text(json.dumps({"contract": "session-audio/v2", "started": "yesterday", "tracks": {}}))
        (sessions / "not-a-session").mkdir()
        expected = sorted(
            [
                (this, "Interrompu"),
                (last, "42 min|Compte rendu|Transcription"),
                (months, "35 min|Transcription|Audio supprimé"),
                (earlier, "20 min|Transcription|Audio supprimé"),
                (hours_only, "10 min"),
            ],
            key=lambda pair: pair[0],
            reverse=True,
        )
        expected = [(group(day.astimezone(), now), holds) for day, holds in expected]
        expected.append(("Sans date", "Interrompu|Audio supprimé"))

        with Window(sessions, "fr_FR.UTF-8") as browser:
            check("the sidebar is named in French", browser.find_element(By.ID, "sidebar").get_attribute("aria-label") == "Réunions")
            lang = browser.execute_script("return document.documentElement.lang")
            check("the page says it is in French", lang == "fr", lang)
            sections = browser.find_element(By.TAG_NAME, "nav").get_attribute("aria-label")
            check("its sections are named in French for a screen reader", sections == "Navigation", sections)
            listed = rows(browser)
            shot(browser, "1-sessions")
            granted = browser.find_element(By.ID, "record").get_attribute("title")
            check("the shortcut is said as a person reads it, in the recording's tooltip, never in GTK's notation (#312, D89)",
                  granted.startswith("Démarrer un enregistrement (") and "<" not in granted and "Press" not in granted, granted)
            # The header's gesture, as the board has it — never pressed here: no recorder is played.
            said = browser.find_element(By.ID, "record").text
            check("the header offers to start a recording", said == "Démarrer un enregistrement", said)
            # Compact rows (D89, boards 2 and 4): no relief; what each holds an icon, its word its name and tooltip.
            drawn = browser.execute_script(
                "return [document.querySelectorAll('#groups .relief').length, [...document.querySelectorAll('#groups .mark')].map(m =>"
                " [m.getAttribute('role'), m.title === m.getAttribute('aria-label'), m.textContent, m.querySelectorAll('svg.glyph').length])]")
            check("the list's rows: no relief, each mark an icon named, its tooltip its name (D89)", drawn[0] == 0 and drawn[1]
                  and all(mark == ["img", True, "", 1] for mark in drawn[1]), drawn)
            # A meeting with its audio and no transcript offers one — never asked here: no engine is played.
            browser.execute_script("location.hash = '#/meeting/f'")
            offered = wait_for(browser, lambda b: b.find_elements(By.ID, "make-transcript"), 5)
            check("a meeting without its transcript offers it on its page", offered)
            browser.execute_script("location.hash = '#/'")
            wait_for(browser, lambda b: b.find_element(By.ID, "list").is_displayed(), 5)
            check(
                "every session, newest first, each under its week; the one with no readable day last",
                [(heading, holds) for heading, _, holds in listed] == expected,
                listed,
            )
            check("a session with no readable day is named by its folder", listed[-1][1] == "g", listed[-1])
            total = browser.find_element(By.ID, "weight").text
            # No bar under it (#775): it showed the audio against the text, and read as a disk full.
            check("what they weigh, on one line, no bar under it (#775)", total == "201 Mo · 6 réunions" and not browser.find_elements(By.ID, "bar"), total)
            # The theme is the system's: the page's ground is that of the theme the system shows.
            dark = browser.execute_script("return matchMedia('(prefers-color-scheme: dark)').matches")
            ground = browser.execute_script("return getComputedStyle(document.body).backgroundColor")
            check(f"the ground of the system's {'dark' if dark else 'light'} theme", ground == GROUND["dark" if dark else "light"], ground)
            # Every action from the keyboard: the first stop of Tab is the section's link.
            browser.find_element(By.TAG_NAME, "body").send_keys(Keys.TAB)
            focused = browser.execute_script("return document.activeElement.id")
            check("Tab reaches the window's first action, in the sidebar: the button that folds it (D61)", focused == "fold", focused)
            # A session recorded meanwhile is shown when the window comes forward again.
            session(sessions / "d", now - dt.timedelta(minutes=5), 3, {"local.wav": 1000, "remote.wav": 1000})
            browser.execute_script("window.dispatchEvent(new Event('focus'))")
            came = wait_for(browser, lambda b: len(rows(b)) == 7)
            check("a new session is listed when the window comes forward", came, rows(browser))

    with section("J. one meeting: its minutes beside its transcript, searched"):
        meetings = WORK / "meetings"
        session(meetings / "m", now - dt.timedelta(hours=3), 16, {})
        # Its sound plays (D121 criterion 5: no player's card otherwise), both tracks, each 3998 bytes (659 frames and its
        # header); the header says how long, never how heavy (D145).
        playable(meetings / "m", ("local", "remote"), 659)
        lines = [
            {"type": "header", "contract": "transcript/v1", "engine": "whisper.cpp", "model": "ggml-large-v3-turbo-q8_0", "language": "fr", "context": None},
            {"type": "segment", "speaker": "others", "track": "remote", "voice": None, "start": 8.0, "end": 11.5, "text": "Bonjour Claire, on peut commencer."},
            {"type": "segment", "speaker": "me", "track": "local", "voice": "1", "start": 1.0, "end": 7.2, "text": "Bonjour à tous, merci d’être là."},
            {"type": "segment", "speaker": "me", "track": "local", "voice": "2", "start": 15.0, "end": 19.0, "text": "La version de test sera prête le 12 novembre."},
            {"type": "complete", "duration": 960.0},
        ]
        (meetings / "m" / "transcript.jsonl").write_text("".join(json.dumps(line, ensure_ascii=False) + "\n" for line in lines))
        (meetings / "m" / "minutes.md").write_text(
            "---\ncontract: minutes/v1\nmade: 2026-10-13T12:21:00+02:00\nprovider: openrouter.ai\nmodel: claude-sonnet\ncontext: null\n---\n\n"
            # Numbered, as a small local model writes them (#261): the page names them.
            "## 1.\n\nL’ouverture est fixée au lundi 16 novembre.\n\n"
            "## 2.\n\n- Mettre à jour le planning — Marc — aujourd’hui\n- Couper deux serveurs de test — Julien — avant vendredi\n\n"
            "## 3.\n\n- Un serveur est gardé pour la démonstration du 20.\n"
        )
        session(meetings / "n", now - dt.timedelta(days=1), 5, {"local.wav": 100})
        (meetings / "n" / "minutes.md").write_text("Not minutes.\n")
        (meetings / "n" / "transcript.jsonl").write_text(
            json.dumps(lines[0]) + "\n" + json.dumps({"type": "segment", "speaker": "me", "track": "local", "voice": None, "start": 1.0, "end": 2.0, "text": "Une autre réunion."}) + "\n"
        )
        with Window(meetings, "fr_FR.UTF-8") as browser:
            # The newest meeting's shape, read by `#/` beside the list (D61), kept before it is forgotten below (D158).
            check("the meeting drawn beside the list has its shape read (D61, D158)",
                  wait_for(browser, lambda b: b.execute_script("return peaksRead.size") > 0))
            # Who spoke is drawn from the transcript until the sound's shape is read, and for good when no track reads
            # (#1201): that read answered « none » by a double of invoke (CZ's pattern, #1400), so #1077's turns are read
            # on a meeting whose sound plays, not raced by its waveform. #1201's shape stays held by store_shots.
            browser.execute_script(
                "const t = window.__TAURI__, core = t.core;"
                " const held = Object.assign(Object.create(Object.getPrototypeOf(core)), core, { invoke: (asked, rest, options) =>"
                "   asked === 'peaks_of' ? Promise.resolve(null) : core.invoke(asked, rest, options) });"
                " const top = Object.assign({}, t, { core: held }); try { window.__TAURI__ = top; } catch (x) {}"
                " if (window.__TAURI__ !== top) Object.defineProperty(window, '__TAURI__', { configurable: true, writable: true, value: top });"
                # `#/` drew the newest meeting, this one, beside the list (D61) before the double, and its shape is read
                # once for the page's life (D158): forgotten, so the meeting opened below reads it through the double.
                " peaksRead.clear();")
            browser.find_element(By.TAG_NAME, "body").send_keys(Keys.TAB, Keys.TAB)
            focused = browser.execute_script("return document.activeElement.id")
            check("Tab reaches the sidebar's gesture after the button that folds it (D61)", focused == "record", focused)
            browser.find_element(By.ID, "record").send_keys(Keys.TAB)
            focused = browser.execute_script("return document.activeElement.id")
            check("then the search of the meetings", focused == "find", focused)
            browser.find_element(By.ID, "find").send_keys(Keys.TAB)
            focused = browser.execute_script("return document.activeElement.className")
            check("then the first meeting", "session" in focused, focused)
            check("settings readable, meetings listed: no banner (#770)", browser.execute_script("return document.getElementById('settings-banner-live').childElementCount") == 0)
            browser.execute_script("[...document.querySelectorAll('#groups .session')].at(-1).focus()")
            browser.switch_to.active_element.send_keys(Keys.TAB)
            focused = browser.execute_script("return document.activeElement.id")
            check("after the meetings, freeing space, beside the weights", focused == "free-link", focused)
            # The whole of the sidebar's order, exactly (D89): no stop added, moved or skipped.
            browser.execute_script("document.getElementById('fold').focus()")
            order = ["fold"]
            for _ in range(16):
                ActionChains(browser).send_keys(Keys.TAB).perform()
                stop = browser.execute_script("const e = document.activeElement; return document.getElementById('sidebar').contains(e) ? (e.classList.contains('session') ? 'meeting' : e.id) : null")
                if stop is None:
                    break
                order.append(stop)
            # The list is one stop however many meetings it holds (D147 K4, roving tabindex): ↑ ↓ J K move inside it.
            meetings_listed = len(browser.find_elements(By.CSS_SELECTOR, "#groups .session"))
            check("Tab through the sidebar: fold, record, find, the list once (of several meetings), freeing space, the recording bar, Réglages — exactly",
                  meetings_listed > 1 and order == ["fold", "record", "find", "meeting", "free-link", "small-link", "settings-link"], (meetings_listed, order))
            drawn = browser.execute_script("return [...document.querySelectorAll('#groups .session')].map(s => [...s.querySelectorAll('.mark')].map(m => m.getAttribute('aria-label')))")
            check("a meeting with its minutes and transcript marks both, at its row's end (D89)", ["Compte rendu", "Transcription"] in drawn, drawn)
            shot(browser, "1-sessions-drawn")
            browser.find_elements(By.CSS_SELECTOR, ".session")[0].click()
            shown = wait_for(browser, lambda b: b.find_element(By.ID, "meeting").is_displayed() and b.find_elements(By.CSS_SELECTOR, ".lines li"))
            check("a click on a meeting opens it, marked in the list (D61)", shown
                  and browser.find_elements(By.CSS_SELECTOR, ".session")[0].get_attribute("aria-current") == "page")
            heard_here = lines_seen(browser, "#meeting .made .maker")
            check("a meeting heard here says so, by the model's name", heard_here == ["Transcrit par Whisper large v3 turbo, sur cet ordinateur"], heard_here)
            shot(browser, "2-session")
            minutes = browser.find_element(By.CSS_SELECTOR, ".minutes")
            titles = [h.text for h in minutes.find_elements(By.CSS_SELECTOR, ".body h2")]
            check("the minutes' three sections, named by the page whatever the model titled them", titles == ["Points saillants", "Actions", "Points clés"], titles)
            items = [li.text for li in minutes.find_elements(By.CSS_SELECTOR, ".body li")]
            actions = browser.execute_script("return [...document.querySelectorAll('#meeting .minutes table.actions tbody tr')].map(r => [...r.cells].map(c => c.textContent))")
            check(
                "the minutes as written: each action a row, Qui · Quoi · Pour quand (D46), each key point",
                actions == [["Marc", "Mettre à jour le planning", "aujourd’hui"], ["Julien", "Couper deux serveurs de test", "avant vendredi"]]
                and items == ["Un serveur est gardé pour la démonstration du 20."],
                (actions, items),
            )
            drawn = browser.execute_script(
                "const s = document.querySelector('#meeting .relief'); return [s.getAttribute('aria-label'),"
                " ...['local', 'remote'].map(t => [...s.querySelectorAll('rect.' + t)].map(r => ['x', 'width', 'y', 'height'].map(a => +r.getAttribute(a))))]"
            )
            label, here, remote = drawn
            # Each segment a bar on its side's lane (#1077): here above the middle, remote below; speech in the first
            # sixtieth of the meeting on each side, none of here's in its last.
            check(
                "who spoke is drawn over the meeting, each segment a bar: here on the upper lane, remote on the lower (#1077)",
                label.startswith("Temps de parole") and here and remote
                and all(y + height <= 44 for _, _, y, height in here) and all(y >= 44 for _, _, y, _ in remote)
                and min(x for x, *_ in here) < 1100 / 60 and min(x for x, *_ in remote) < 1100 / 60
                and max(x + width for x, width, *_ in here) < 1100 * 59 / 60,
                drawn,
            )
            maker = lines_seen(browser, "#meeting .minutes .maker")[0]
            check(
                "when the minutes were made, then who wrote them and where (D93) — the model as people say it, the day without its year",
                maker.startswith("Compte rendu du 13 oct. à ") and maker.endswith(" · Claude Sonnet, via openrouter.ai") and "2026" not in maker,
                maker,
            )
            named = browser.execute_script(
                "return ['anthropic/claude-sonnet-4-5', 'mistral:7b-instruct-q4_K_M', 'llama3.1:8b-fp16', 'org/model/', 'gpt-4o-mini',"
                " 'claude-sonnet-4-5-20250929', 'openai/gpt-4o-2024-08-06', 'llama3.1:latest', 'model-q4_K_M.gguf', 'q4_K_M', 'qwen3:14b-q8_0'].map(modelSaid)"
            )
            check(
                "a model as people say it: a version with its point, no date, tag, file or quantisation, a name even after a last slash",
                named == ["Claude Sonnet 4.5", "Mistral 7b Instruct", "Llama3.1 8b", "Model", "GPT 4o Mini", "Claude Sonnet 4.5", "GPT 4o", "Llama3.1", "Model", "q4_K_M", "Qwen3 14b"],
                named,
            )
            said = browser.execute_script(
                "return [...document.querySelectorAll('.lines li')].map(li => [li.querySelector('.at'), li.querySelector('.who'), li.querySelector('.text')].map(c => c.textContent).join(' | '))"
            )
            check(
                "the transcript in the meeting's order, each line with its side and voice",
                said
                == [
                    "00:01 | Vous · voix 1 | Bonjour à tous, merci d’être là.",
                    "00:08 | Les autres | Bonjour Claire, on peut commencer.",
                    "00:15 | Vous · voix 2 | La version de test sera prête le 12 novembre.",
                ],
                said,
            )
            show_tab(browser, "transcript")
            search = browser.find_element(By.ID, "search")
            search.send_keys("ETRE")
            visible = browser.execute_script(
                "return [...document.querySelectorAll('.lines li')].filter(li => !li.hidden).map(li => li.querySelector('.text').textContent)"
            )
            check("a search finds what was said, whatever its accents and case", visible == ["Bonjour à tous, merci d’être là."], visible)
            search.clear()
            search.send_keys("zzz")
            none = [p.text for p in browser.find_elements(By.CSS_SELECTOR, ".transcript .none") if p.is_displayed()]
            check("a search that finds nothing says so", none == ["Aucun résultat."], none)
            search.clear()
            search.send_keys("voix")
            none = [p.text for p in browser.find_elements(By.CSS_SELECTOR, ".transcript .none") if p.is_displayed()]
            check("a search looks at what was said, not at who or when", none == ["Aucun résultat."], none)
            check("the folder can be opened from the meeting, in « Détails » (D121 4b)", browser.execute_script(
                "const f = document.getElementById('open-folder'); return f && f.closest('#meeting-details') ? f.textContent : null") == "Ouvrir le dossier")
            # D89: the meeting's header — its title at 24 px (D152), its actions on its right; each card's actions icons, each with its tooltip and its name.
            head = browser.execute_script(
                "const h = document.querySelector('#meeting h1'), o = document.getElementById('meeting-actions');"
                " return [parseFloat(getComputedStyle(h).fontSize), o.getBoundingClientRect().top < h.getBoundingClientRect().bottom && o.getBoundingClientRect().bottom > h.getBoundingClientRect().top && o.getBoundingClientRect().left > h.getBoundingClientRect().right]")
            check("the meeting's title is 24 px, its bar of actions on the same line, at its right (D89, D121, D152)", head == [24, True], head)
            bar = browser.execute_script(
                TOKEN_COLOUR + "const b = document.querySelector('#meeting .meeting-head'), h = document.querySelector('#meeting h1'), l = document.querySelector('#meeting .lasts'), s = getComputedStyle(b);"
                " const line = token('--line');"
                " const on = b.querySelector('.named .on'), gap = parseFloat(getComputedStyle(b.querySelector('.meeting-title')).rowGap);"
                " const r = document.createRange(); r.selectNodeContents(h); const tops = [...new Set([...r.getClientRects()].map(x => Math.round(x.top)))];"
                " const hr = h.getBoundingClientRect(), lr = l.getBoundingClientRect(), lines = tops.length, each = hr.height / lines;"
                " const rs = [...r.getClientRects()], last = rs[rs.length - 1];"
                " const beside = lr.left > last.right && Math.abs(lr.bottom - hr.bottom) < 6;"
                " const under = !beside && lr.top >= hr.bottom - 1 && lr.top - hr.bottom <= gap + 1 && Math.abs(lr.left - hr.left) < 2;"
                " const most = 56 + (on ? on.getBoundingClientRect().height + gap : 0) + (lines - 1) * each + (under ? lr.height + gap : 0);"
                " const height = b.getBoundingClientRect().height;"
                " return [on ? height <= most + 0.5 : height === 56, s.borderBottomColor === line && s.borderBottomWidth === '1px', [...l.children].map(c => c.textContent),"
                " beside || under, [...b.querySelectorAll('.chip')].filter(c => !c.hidden).map(c => c.textContent), height, most, lines, beside]")
            # D89's 56 px when the date is the title. A title — the user's or Kitokey's (D127, criterion 3) — has the date's
            # line above it and may wrap: the bar then grows by that line, the title's further lines (measured) and, when
            # they no longer fit beside its last line, the line of its length — just under the title, at its
            # left, nothing between (the coordinator's rule for #1418: 60fb99ff's layout, no CSS change).
            check("the header: a bar of 56 px over its divider — grown only by the date's line, a wrapped title's lines and its length's —, that beside the title's last line or just under it, no file size, no chip at rest (D89, D127, D145, board 4)",
                  bar[:5] == [True, True, ["16 min"], True, []], bar)
            # D160, criterion 1: one way to redo — each card's header exactly one « Refaire… », an icon button of 32 px with
            # its name and tooltip; the header's bar none.
            on_cards = browser.execute_script(
                "return ['minutes', 'transcript'].map((kind) => { const c = document.querySelector(`#meeting .card.${kind}`); if (!c) return null;"
                " const named = [...c.querySelectorAll('button')].filter((b) => (b.getAttribute('aria-label') ?? b.textContent.trim()) === 'Refaire…');"
                " const b = named[0], r = b?.getBoundingClientRect();"
                " return {count: named.length, top: !!b && !!b.closest('.top') && b.closest('.card') === c, icon: !!b?.querySelector('svg'), words: b?.textContent.trim() ?? null,"
                " tip: b?.hasAttribute('title') ? 'native' : ((e) => { const t = e?.closest('.tipped')?.querySelector(':scope > .tooltip'); return t ? t.textContent.replace(/\\s+/g, ' ').trim() : null; })(b), size: r && r.width ? [Math.round(r.width), Math.round(r.height)] : null}; })")
            bar_redo = browser.execute_script("const b = document.getElementById('meeting-actions');"
                                              " return [!!document.getElementById('redo-open'), [...(b?.querySelectorAll('button') ?? [])].filter((e) => /^Refaire/.test(e.getAttribute('aria-label') ?? e.textContent.trim())).length]")
            check("each card's header exactly one « Refaire… », an icon button named and its tooltip, 32 px where shown; the bar none (D160)",
                  all(c and c["count"] == 1 and c["top"] and c["icon"] and c["words"] == "" and c["tip"] == "Refaire…" for c in on_cards)
                  and any(c["size"] == [32, 32] for c in on_cards) and bar_redo == [False, 0], [on_cards, bar_redo])
            actions = browser.execute_script(
                "const tip = (e) => { const t = e?.closest('.tipped')?.querySelector(':scope > .tooltip'); return t ? t.textContent.replace(/\\s+/g, ' ').trim() : null; }; return ['copy-minutes', 'copy-transcript'].map(id => document.getElementById(id)).map(e => [e.id, e.textContent.trim(), e.getAttribute('aria-label'), e.hasAttribute('title') ? 'native' : tip(e),"
                " e.classList.contains('icon-button') && e.querySelectorAll('svg.glyph').length === 1])")
            searched = browser.execute_script("return !!document.getElementById('search').previousElementSibling?.matches('svg.glyph')")
            check("the transcript's search holds its icon, as the sidebar's (D89)", searched)
            # Its tooltip also says its shortcut (D128a, as CX checks); its name stays the action alone.
            check("each secondary action of a card: an icon button, its tooltip and its name (D89, D128a)", actions == [
                ["copy-minutes", "", "Copier le compte rendu", "Copier le compte rendu Ctrl+Maj+C", True],
                ["copy-transcript", "", "Copier la transcription", "Copier la transcription", True]], actions)
            # D89, board 4: the meeting's settings in one row of 32 px controls, in « Détails » (D121 4b); the context opened from it.
            open_details(browser)
            row = browser.execute_script(
                "const r = document.querySelector('#meeting .settings-row'); if (!r) return null;"
                " return [...r.children].map(e => [e.id || e.querySelector('select, input')?.id, Math.round(e.getBoundingClientRect().top), Math.round(e.getBoundingClientRect().height)])")
            tops = {top for _, top, _ in row or []}
            check("the meeting's settings: context, spoken language, the folder, on one row of 32 px (D89), in « Détails » (D121 4b, v5)",
                  row is not None and [id_ for id_, _, _ in row] == ["context-toggle", "meeting-language", "open-folder"]
                  and len(tops) == 1 and {height for _, _, height in row} == {32}, row)
            # « Confidentielle »: a toggle pill of the header (D121 4b, mock-up v5), what it means read with it (D89).
            drawn = browser.execute_script(
                "const b = document.getElementById('confidential-switch'), d = document.getElementById(b.getAttribute('aria-describedby'));"
                " return [b.tagName, b.getAttribute('aria-pressed'), b.textContent.trim(), d?.textContent, !!d && !b.contains(d)]")
            check("« Confidentielle »: a toggle pill, named by its word, « Rien ne quitte cet ordinateur » its description (D89, D121 4b)",
                  drawn == ["BUTTON", "false", "Confidentielle", "Rien ne quitte cet ordinateur", True], drawn)
            listed = browser.execute_script(
                "const p = document.getElementById('meeting-language'), s = getComputedStyle(p);"
                " return [s.webkitAppearance || s.appearance, !!p.nextElementSibling?.matches('svg.glyph.chevron')]")
            check("the spoken language: its value and a chevron, the system's box not drawn (D89, board 4)", listed == ["none", True], listed)
            toggle = browser.find_element(By.ID, "context-toggle")
            closed = toggle.get_attribute("aria-expanded") == "false" and not browser.find_element(By.ID, "context-text").is_displayed()
            toggle.click()
            opened = wait_for(browser, lambda b: b.find_element(By.ID, "context-text").is_displayed(), 2)
            check("the context closed in its row, opened by it, the focus in its field (D89)",
                  closed and opened and toggle.get_attribute("aria-expanded") == "true" and browser.execute_script("return document.activeElement.id") == "context-text",
                  (closed, toggle.get_attribute("aria-expanded")))
            # « Plus »: a menu button, its words and its icon (D121) — Enter opens it on its first item, Escape closes it, the focus back on it.
            more = browser.find_element(By.ID, "more-open")
            # Its words shown, it needs no tooltip (D121): the attribute itself read, Selenium's `title` being the property, "" when none.
            labelled = browser.execute_script("return ['aria-label', 'title', 'aria-haspopup', 'aria-expanded'].map((a) => arguments[0].getAttribute(a))", more)
            browser.execute_script("arguments[0].focus()", more)
            ActionChains(browser).send_keys(Keys.ENTER).perform()
            menu = wait_for(browser, lambda b: b.find_element(By.ID, "more-menu").is_displayed(), 2)
            expanded = more.get_attribute("aria-expanded")
            items = browser.execute_script("return [...document.querySelectorAll('#more-menu [role=menuitem]')].map(e => e.textContent)")
            first = browser.execute_script("return [document.activeElement.getAttribute('role'), document.activeElement.textContent, document.getElementById('more-menu').getAttribute('role')]")
            ActionChains(browser).send_keys(Keys.ESCAPE).perform()
            back = wait_for(browser, lambda b: not b.find_element(By.ID, "more-menu").is_displayed(), 2)
            check("« Plus »: a menu of the rarer actions, named « Plus d’actions », opened by Enter on its first, Escape closes it, the focus back on its button (D89, D121)",
                  labelled == ["Plus d’actions", None, "menu", "false"] and menu and items == ["Renommer cette réunion", "Mettre à la corbeille"]
                  and first == ["menuitem", "Renommer cette réunion", "menu"] and back and browser.execute_script("return document.activeElement.id") == "more-open"
                  and more.get_attribute("aria-expanded") == "false" and expanded == "true", (labelled, items, first, expanded))
            more.click()
            wait_for(browser, lambda b: b.find_element(By.ID, "more-menu").is_displayed(), 2)
            browser.find_element(By.CSS_SELECTOR, "#more-menu [role=menuitem]").click()
            naming = wait_for(browser, lambda b: b.execute_script("return document.activeElement.id") == "naming", 2)
            ActionChains(browser).send_keys(Keys.ESCAPE).perform()
            check("its « Renommer cette réunion » opens the name's field, Escape leaves it as it was (D89)",
                  naming and wait_for(browser, lambda b: b.find_elements(By.ID, "rename"), 2) and not browser.find_element(By.ID, "more-menu").is_displayed())
            browser.find_elements(By.CSS_SELECTOR, ".session")[1].click()
            wait_for(browser, lambda b: b.find_element(By.ID, "meeting").is_displayed() and b.find_elements(By.CSS_SELECTOR, ".minutes .none"))
            kept = browser.execute_script("return document.getElementById('search') && document.getElementById('search').value")
            check("another meeting opens without the last one's search", not kept, kept)
            notes = [p.text for p in browser.find_elements(By.CSS_SELECTOR, "#meeting .none") if p.is_displayed()]
            check("minutes that cannot be read are said so", notes == ["Cette version de Kitokey ne sait pas lire ce fichier."], notes)
            chips = browser.find_element(By.CSS_SELECTOR, "#meeting .meeting-head").text
            check("minutes that cannot be read claim nothing in the header: their card says them (D89)", "Compte rendu" not in chips, chips)
            show_tab(browser, "transcript")  # unreadable minutes open on their own tab (D121 4b)
            being = [p.text for p in browser.find_elements(By.CSS_SELECTOR, ".transcript .note")]
            check("a transcript without its end says it is being written", being == ["Transcription en cours : la suite arrive."], being)  # U+00A0 read as a space

            browser.execute_script("location.hash = '#/meeting/' + encodeURIComponent('gone')")
            listed = wait_for(browser, lambda b: b.execute_script("return location.hash") == "#/")
            drawn = wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.name") == "m", 5)
            check("a meeting that is not there goes back to the list, the last meeting beside it (D61)", listed and drawn,
                  browser.execute_script("return document.getElementById('meeting').dataset.name"))

    with section("K. the settings: each choice saved at once, the user's file kept"):
        models = WORK / "data" / "kitokey" / "models"
        models.mkdir(parents=True, exist_ok=True)
        for name in ("ggml-large-v3-turbo-q8_0.bin", "ggml-small.bin"):
            (models / name).write_bytes(b"x" * 1000)
        chosen = WORK / "chosen"
        chosen.mkdir()
        window = Window(chosen, "fr_FR.UTF-8", "# mine\n")
        with window as browser:
            browser.find_element(By.ID, "settings-link").click()
            wait_for(browser, lambda b: b.find_element(By.ID, "settings").is_displayed() and b.find_elements(By.ID, "model"))
            check("the settings open from the sidebar's foot, an icon named Réglages", browser.find_element(By.ID, "settings-link").get_attribute("aria-label") == "Réglages")
            shot(browser, "4-settings")
            browser.execute_script("window.scrollTo(0, document.body.scrollHeight)")
            shot(browser, "4-settings-end")
            browser.execute_script("window.scrollTo(0, 0)")
            checked = browser.execute_script("return document.querySelector('input[name=after]:checked').value")
            check("out of the box, the transcript follows", checked == "transcript", checked)
            offered = [o.text for o in browser.find_elements(By.CSS_SELECTOR, "#model option")]
            names = [text.split(" (")[0] for text in offered]
            # The services are no longer in this list: « Un service », a step of its own (D95, BG).
            check("the models on this computer are offered, by the names people say", names == ["Whisper large v3 turbo", "Whisper small"], names)
            # Its state and size after it, in brackets, never after a « — » (D124): each file here is 1000 bytes.
            check("each model's option says it installed and its size in brackets, no « — » (D124)",
                  offered == ["Whisper large v3 turbo (installé, 1 ko)", "Whisper small (installé, 1 ko)"], offered)
            ready = browser.find_element(By.ID, "model-state").text
            check("the transcription model's state is said at the page's end", "Prêt" in ready and "hors connexion" in ready, ready)
            # Each change is saved, then the page is drawn again: the next acts on the new one.
            # The page drawn again under the driver — the window coming back to the front draws it anew,
            # the desktop being in use —: the gesture made again on the new one.
            def changed(act):
                for _ in range(5):
                    # The page's mark, taken without choosing its tab (D123): « reminder » is in « Enregistrement », and a
                    # lookup that chose it would hide the field `act` was given (« keep-other », in « Confidentialité »).
                    before = browser.execute_script("return document.getElementById('reminder')")
                    try:
                        act()
                        break
                    except StaleElementReferenceException:
                        time.sleep(0.2)
                WebDriverWait(browser, 5).until(staleness_of(before))

            # Back to Settings from another page: its last drawing stays in the hidden page until the
            # new one replaces it — waited for, so that nothing is clicked or read on the old one.
            def to_settings():
                old = browser.find_elements(By.ID, "reminder")
                browser.execute_script("location.hash = '#/settings/general'")
                if old:
                    WebDriverWait(browser, 5).until(staleness_of(old[0]))
                wait_for(browser, lambda b: b.find_elements(By.ID, "developer"))

            # A refusal is said on the page drawn after the save: waited for, never read too soon.
            def not_saved():
                wait_for(browser, lambda b: b.find_elements(By.ID, "not-saved") and b.find_element(By.ID, "not-saved").text, 5)
                return browser.find_element(By.ID, "not-saved").text

            changed(lambda: browser.find_element(By.CSS_SELECTOR, "input[name=after][value=nothing]").click())
            changed(lambda: Select(browser.find_element(By.ID, "keep")).select_by_value("30"))
            changed(lambda: Select(browser.find_element(By.ID, "model")).select_by_visible_text(
                next(o.text for o in browser.find_elements(By.CSS_SELECTOR, "#model option") if o.text.startswith("Whisper small"))
            ))
            # The user changes the file by hand while Kitokey runs: the next save keeps it.
            window.file.write_text(window.file.read_text().replace("keep_audio = 30", "keep_audio = 90 # by hand"))
            changed(lambda: browser.find_element(By.ID, "reminder").click())
            changed(lambda: advanced_unfolded(browser).click())
            # Drawn again by the switch: « Avancé » still unfolded — read, never pressed (D95).
            unfolded = read(browser, lambda b: b.find_element(By.ID, "general-advanced").get_attribute("aria-expanded"))
            check("the developer mode turned on: Settings drawn again, « Avancé » still unfolded (D95)", unfolded == "true", unfolded)
            # When an application takes the microphone (D30, board 4): offer to record by default;
            # nothing chosen here, then the offer again, each written.
            offer_on = read(browser, lambda b: Select(b.find_element(By.ID, "offer")).first_selected_option.get_attribute("value")) == "offer"
            changed(lambda: Select(browser.find_element(By.ID, "offer")).select_by_value("nothing"))
            offer_off = "offer = false" in window.file.read_text()
            changed(lambda: Select(browser.find_element(By.ID, "offer")).select_by_value("offer"))
            offer_again = "offer = true" in window.file.read_text()
            changed(lambda: Select(browser.find_element(By.ID, "offer")).select_by_value("nothing"))
            # Started with the user's session (D32): on from the first start, the desktop's own entry;
            # off, then turned off by the desktop's tools, then on again, each read from the entry.
            entry = window.file.parent.parent / "autostart" / "com.napkinstack.Kitokey.desktop"
            switch = lambda: browser.find_element(By.ID, "autostart")
            start_on = read(browser, lambda b: switch().is_selected()) and entry.is_file() and "Exec=kitokey\n" in entry.read_text()
            changed(lambda: switch().click())
            start_off = not read(browser, lambda b: switch().is_selected()) and not entry.exists() and "autostart = false" in window.file.read_text()
            entry.write_text("[Desktop Entry]\nType=Application\nExec=kitokey\nX-GNOME-Autostart-enabled=false\n")
            browser.execute_script("location.hash = '#/'")
            wait_for(browser, lambda b: b.find_element(By.ID, "list").is_displayed(), 10)
            to_settings()
            tools_off = not read(browser, lambda b: switch().is_selected())
            changed(lambda: switch().click())
            start_again = read(browser, lambda b: switch().is_selected()) and "TryExec=kitokey\n" in entry.read_text() and "autostart = true" in window.file.read_text()
            check("the session starts Kitokey from its first start; turned off here or by the desktop's tools, on again",
                  start_on and start_off and tools_off and start_again, (start_on, start_off, tools_off, start_again))
            text = window.file.read_text()
            check(
                "each choice is in the settings file, the user's lines kept, a change by hand too",
                'after = "nothing"' in text
                and "reminder = false" in text
                and "developer = true" in text
                and offer_on and offer_off and offer_again and "offer = false" in text
                and "keep_audio = 90 # by hand" in text
                and f'model = "{models / "ggml-small.bin"}"' in text
                and text.startswith(f'sessions = "{chosen}"\n')
                and "# mine" in text,
                text,
            )
            # On, the developer mode offers the logs' level and their folder (D29).
            check("the developer mode offers the logs' level and their folder",
                  browser.find_elements(By.ID, "log-level") and browser.find_elements(By.ID, "open-logs"))
            changed(lambda: Select(browser.find_element(By.ID, "log-level")).select_by_value("debug"))
            check("the logs' level chosen is in the file", 'log = "debug"' in window.file.read_text(), window.file.read_text())
            changed(lambda: Select(browser.find_element(By.ID, "log-level")).select_by_value("info"))
            check("the usual level chosen again is in the file", 'log = "info"' in window.file.read_text(), window.file.read_text())
            changed(lambda: advanced_unfolded(browser).click())
            check("the developer mode turned off again is said so in the file, and hides its rows",
                  "developer = false" in window.file.read_text() and not browser.find_elements(By.ID, "log-level"), window.file.read_text())
            failed = browser.find_element(By.ID, "not-saved").is_displayed()
            check("nothing said failed", not failed)
            # Any number of days, when the list has not the one wanted.
            choose(browser, "keep", "other")
            typed = browser.find_element(By.ID, "keep-other")
            changed(lambda: (typed.send_keys("45"), typed.send_keys(Keys.ENTER)))
            kept = window.file.read_text()
            offered = read(browser, lambda b: [o.text for o in b.find_elements(By.CSS_SELECTOR, "#keep option")])
            check("any number of days can be typed, and is offered after", "keep_audio = 45" in kept and "45 jours" in offered, (kept, offered))
            choose(browser, "keep", "other")
            typed_days = browser.find_element(By.ID, "keep-other")
            typed_days.send_keys("0", Keys.ENTER)
            refused = wait_for(browser, lambda b: b.find_element(By.ID, "not-saved").is_displayed(), 5)
            check(
                "a number that is no number of days is said, nothing saved",
                refused and "« 0 » n’est pas un nombre de jours" in browser.find_element(By.ID, "not-saved").text and "keep_audio = 45" in window.file.read_text(),  # U+00A0 read as a space
                browser.find_element(By.ID, "not-saved").text,
            )
            # The shortcut: the keys the desktop granted, or that it granted none; its keyboard
            # settings offered where they can be opened — never opened here.
            keys = browser.find_element(By.ID, "shortcut").text
            offered = bool(browser.find_elements(By.ID, "shortcut-settings"))
            gnome = "gnome" in os.environ.get("XDG_CURRENT_DESKTOP", "").lower().split(":")
            seen = "none granted" if keys == "Aucun raccourci défini" else "keys granted"
            check(
                f"the shortcut is shown as the desktop granted it ({seen} here), and where it changes",
                keys != "" and offered == (gnome and shutil.which("gnome-control-center") is not None),
                f"{keys!r}, settings offered: {offered}",
            )
            # The sessions' folder: typed, made when it is not there, and what the list reads.
            elsewhere = WORK / "elsewhere" / "Kitokey"
            # Its name as heard, the whole path (#1232); what is drawn may be cut in its middle.
            spoken = browser.execute_script("return document.getElementById('sessions-shown-path')?.textContent ?? null")
            # In the home folder, from it: its word, then the folder.
            check("the sessions' folder is shown as people say it", spoken == "Dossier personnel / chosen", spoken)

            def folder_field():
                # A click on the folder as said makes it a path to type.
                browser.find_element(By.ID, "sessions-shown").click()
                return browser.find_element(By.ID, "sessions")

            typed = lambda field, text: (browser.execute_script("arguments[0].select()", field), field.send_keys(text, Keys.ENTER))  # noqa: E731
            folder = folder_field()
            # The path to type said from the home, « ~ » then the folder, as the shell reads it back (`settings::from_home`, #1232, #1304).
            check("a click makes it the path, to type, from the home", folder.get_attribute("value") == "~" + "/" + chosen.relative_to(WORK).as_posix(), folder.get_attribute("value"))
            changed(lambda: typed(folder, str(elsewhere)))
            text = window.file.read_text()
            check("a folder typed is made, and in the settings file", elsewhere.is_dir() and f'sessions = "{elsewhere}"' in text, text)
            folder = folder_field()
            changed(lambda: typed(folder, "Kitokey"))
            said = not_saved()
            check("a folder that is not a whole path is said, and nothing changes", said.startswith("Non enregistré") and window.file.read_text() == text, said)
            browser.execute_script("location.hash = '#/'")
            # The pane names no folder (D150): a meeting put in the folder chosen is what the list shows.
            session(elsewhere / "2026-10-20_09-00", now - dt.timedelta(days=1), 5, {"local.wav": 1000})
            browser.execute_script("return refresh()")
            hrefs = "return [...document.querySelectorAll('#groups .session')].map((r) => r.getAttribute('href'))"
            listed = wait_for(browser, lambda b: any(h.endswith("/2026-10-20_09-00") for h in b.execute_script(hrefs)), 5)
            check("the list reads the folder chosen: a meeting put there is listed", listed, browser.execute_script(hrefs))
            browser.find_element(By.ID, "settings-link").click()
            wait_for(browser, lambda b: b.find_elements(By.ID, "reminder"))
            browser.execute_script("location.hash = '#/'")
            to_settings()
            # A file broken by hand is never written over: the change is said not saved.
            # Developer mode off, the sentences alone, read whole; on, the raw text under each, without
            # the file's path (D47).
            held = window.file.read_text()
            lines = [line for line in held.splitlines() if not line.startswith("keep_audio")] + ["keep_audio = 0"]
            broken = "\n".join(lines) + "\n"
            # Which setting, on which line, and what to do (#783) — never settings.rs's own sentence.
            # WebDriver's `.text` reads U+00A0 as a space.
            which = lambda line: f"Ligne {line} : « keep_audio » vaut « always » ou un nombre de jours, de 1 à 36\u202f500. Corrigez-le."  # noqa: E731
            refused = f"Non enregistré : le fichier de réglages est illisible. {which(len(lines))}"
            locked_said = f"Le fichier de réglages est illisible : Kitokey n’y touchera pas tant qu’il n’est pas corrigé. {which(len(lines))}"
            unreadable = lambda: browser.find_element(By.ID, "settings-unreadable").text  # noqa: E731
            window.file.write_text(broken)
            changed(lambda: browser.find_element(By.ID, "reminder").click())
            said = not_saved()
            check("a file that cannot be read is not written over", said == refused and window.file.read_text() == broken, said)
            check("developer mode off, a settings file that cannot be read is said in a sentence, no raw text", unreadable() == locked_said, unreadable())
            window.file.write_text(held)
            browser.execute_script("window.dispatchEvent(new Event('focus'))")
            wait_for(browser, lambda b: not b.find_element(By.ID, "reminder").get_attribute("disabled"), 5)
            changed(lambda: advanced_unfolded(browser).click())
            check("developer mode on again, to read a failure", "developer = true" in window.file.read_text(), window.file.read_text())
            held = window.file.read_text()
            lines = [line for line in held.splitlines() if not line.startswith("keep_audio")] + ["keep_audio = 0"]
            window.file.write_text("\n".join(lines) + "\n")
            raw = f'settings.toml, line {len(lines)}: keep_audio is "always" or a number of days'
            # The file's line has moved with developer mode written: the sentences name the new one.
            refused = f"Non enregistré : le fichier de réglages est illisible. {which(len(lines))}"
            locked_said = f"Le fichier de réglages est illisible : Kitokey n’y touchera pas tant qu’il n’est pas corrigé. {which(len(lines))}"
            changed(lambda: browser.find_element(By.ID, "reminder").click())
            said = not_saved()
            check("developer mode on, the raw text is under the sentence of the command that failed, without its path", said == f"{refused}\n{raw}", said)
            check("developer mode on, the raw text is under the settings file's sentence too", unreadable() == f"{locked_said}\n{raw}", unreadable())
            # Started with that file unreadable (#770): the folder it names is not known, so its meetings
            # are not listed — a banner says so on every page but Réglages, and leads there; the list
            # never says « Aucune réunion ». The file fixed, the banner goes and the meeting is listed.
            session(elsewhere / "kept", now - dt.timedelta(hours=1), 10, {"transcript.jsonl": 100})
            window.__exit__()
            browser = window.__enter__()  # noqa: PLW2901 — Kitokey quit and started again: its window reopened on purpose
            banner = ("const b = document.getElementById('settings-banner');"
                      "return b && b.getClientRects().length > 0 ? [document.getElementById('settings-banner-said').textContent,"
                      " document.getElementById('settings-banner-link').textContent, document.getElementById('settings-banner-link').getAttribute('href')] : null")
            empty_said = "const e = document.getElementById('empty'); return e.getClientRects().length > 0 ? e.textContent : null"
            shown = wait_for(browser, lambda b: b.execute_script(banner) is not None, 10)
            check("started with the settings unreadable: a banner says the meetings are not shown, and leads to Réglages",
                  shown and browser.execute_script(banner)
                  == ["Les réglages ne peuvent pas être lus : vos réunions ne sont pas affichées.", "Réglages", "#/settings"],
                  browser.execute_script(banner))
            check("started with the settings unreadable: the list never says no meeting", browser.execute_script(empty_said) is None,
                  browser.execute_script(empty_said))
            browser.execute_script("window.bannerBefore = document.getElementById('settings-banner')")
            said_before = browser.execute_script(banner)
            browser.find_element(By.ID, "settings-banner-link").click()
            there = wait_for(browser, lambda b: b.find_elements(By.ID, "settings-unreadable") and b.find_element(By.ID, "settings-unreadable").is_displayed(), 5)
            check("the banner's link opens Réglages, which says why; the banner is not shown twice there",
                  there and browser.execute_script(banner) is None, browser.execute_script(banner))
            browser.execute_script("location.hash = '#/'")
            kept_shown = wait_for(browser, lambda b: b.execute_script(banner) is not None, 5)
            check("back on the list: the banner still there", kept_shown, browser.execute_script(banner))
            same = browser.execute_script("const b = document.getElementById('settings-banner');"
                                          " return b === window.bannerBefore && b.parentElement.id === 'settings-banner-live'")
            check("back from Réglages: the same node, the same words — not put in anew, so not said again (T10)",
                  same and browser.execute_script(banner) == said_before, [same, browser.execute_script(banner), said_before])
            window.file.write_text(held)
            browser.execute_script("window.dispatchEvent(new Event('focus'))")
            gone = wait_for(browser, lambda b: b.execute_script(banner) is None and "kept" in b.execute_script(
                "return [...document.querySelectorAll('#groups a')].map(a => a.getAttribute('href')).join(' ')"), 5)
            check("the file fixed: the banner gone, the meeting listed", gone,
                  [browser.execute_script(banner), browser.execute_script("return document.getElementById('groups').textContent")])
            # Broken while the window is open: the banner comes into a live region already there, empty —
            # what a screen reader announces (ARIA APG, MDN « ARIA live regions »); a region filled before
            # it is shown is not. Listed again, the same banner: never put in anew, never said again.
            region = ("const l = document.getElementById('settings-banner-live');"
                      "return l && [l.getAttribute('role'), getComputedStyle(l).display !== 'none', l.childElementCount]")
            check("the file read: the banner's live region there, rendered, empty", browser.execute_script(region) == ["status", True, 0],
                  browser.execute_script(region))
            # On a meeting's page when it breaks: the banner there too.
            browser.execute_script("location.hash = '#/meeting/kept'")
            wait_for(browser, lambda b: not b.find_element(By.ID, "meeting").get_attribute("hidden"), 5)
            window.file.write_text(held + 'keep_audio = "x"\n')
            browser.execute_script("window.dispatchEvent(new Event('focus'))")
            came = wait_for(browser, lambda b: b.execute_script(banner) is not None, 5)
            inside = browser.execute_script("const b = document.getElementById('settings-banner'); window.firstBanner = b;"
                                            " return b && b.parentElement.id === 'settings-banner-live'")
            check("broken while a meeting's page is open: the banner comes, inside its live region", came and inside,
                  [browser.execute_script(banner), inside, browser.execute_script("return location.hash")])
            # Read before, the last settings read are held: the meetings stay listed, and the banner says so —
            # never « not shown » then (#770, ines).
            listed_still = browser.execute_script("return [...document.querySelectorAll('#groups a')].some(a => (a.getAttribute('href') || '').endsWith('/kept'))")
            kept_said = ("Les réglages ne peuvent pas être lus\u00a0: les derniers lus restent en usage, et aucun changement n’est enregistré"
                         " tant que le fichier n’est pas corrigé.")
            check("broken while the window is open: the meetings still listed, the banner says the last settings read stay in use",
                  listed_still and (browser.execute_script(banner) or [None])[0] == kept_said, [listed_still, browser.execute_script(banner)])
            browser.execute_script("location.hash = '#/'")
            wait_for(browser, lambda b: b.execute_script(banner) is not None, 5)
            # Under 840 px, at the list: above the list, inside the window, nothing cut (`#pane-said`'s rule).
            browser.set_window_size(420, 760)
            time.sleep(0.4)
            narrow = browser.execute_script("const b = document.getElementById('settings-banner').getBoundingClientRect();"
                                            " const l = document.getElementById('list').getBoundingClientRect();"
                                            " const k = document.getElementById('settings-banner-link').getBoundingClientRect();"
                                            " return {above: b.bottom <= l.top + 0.5, inside: b.left >= -0.5 && b.right <= innerWidth + 0.5, link: k.right <= b.right + 0.5 && k.width > 0}")
            shot_themed(browser, "settings-banner-420-light", "light")
            shot_themed(browser, "settings-banner-420-dark", "dark")
            check("under 840 px: the banner above the list, inside the window, its link whole", narrow == {"above": True, "inside": True, "link": True}, narrow)
            browser.set_window_size(1100, 800)
            time.sleep(0.4)
            browser.execute_script("window.dispatchEvent(new Event('focus'))")
            time.sleep(1)
            same = browser.execute_script("return document.getElementById('settings-banner') === window.firstBanner")
            check("listed again, still unreadable: the same banner, not put in anew", same, same)
            # A file it may not read — another path than a file that does not parse (`settings::read`).
            window.file.write_text(held)
            window.file.chmod(0)
            try:
                browser.execute_script("window.dispatchEvent(new Event('focus'))")
                check("a settings file it may not read: the same banner, still there",
                      wait_for(browser, lambda b: b.execute_script("return document.getElementById('settings-banner') === window.firstBanner"), 5))
            finally:
                window.file.chmod(0o644)
            browser.execute_script("window.dispatchEvent(new Event('focus'))")
            check("fixed again: the banner goes, its live region left empty",
                  wait_for(browser, lambda b: b.execute_script(region) == ["status", True, 0], 5), browser.execute_script(region))
            # No settings file at all — a first start —: nothing unreadable, no banner.
            window.file.unlink()
            window.__exit__()
            browser = window.__enter__()  # noqa: PLW2901 — Kitokey quit and started again: its window reopened on purpose
            first = wait_for(browser, lambda b: b.execute_script("return window.__TAURI__.core.invoke('listed').then(l => l.settings_unread)") is False, 10)
            time.sleep(0.5)
            check("no settings file, a first start: not said unreadable, no banner", first and browser.execute_script(region) == ["status", True, 0],
                  browser.execute_script(region))
        # Who writes the minutes: Kitokey's own engine here (D219), an online service, an address of the user's. A
        # key goes to the scenario's own keyring, which lives as long as the program.
        engine_data = WORK / "data-writers"
        writers = WORK / "writers"
        writers.mkdir()
        window = Window(writers, "fr_FR.UTF-8", env=own_engine(engine_data))
        with window as browser:
            browser.find_element(By.ID, "settings-link").click()
            wait_for(browser, lambda b: b.find_elements(By.ID, "minutes-here"))
            press(browser, "minutes-here")
            offered = browser.execute_script("return [!!document.getElementById('minutes'), [...document.querySelectorAll('#minutes-service option')].map(o => o.textContent)]")
            check(
                "who can write the minutes: Kitokey's own engine here, no list of another engine's models; the online services by name (D219)",
                offered == [False, ["OpenRouter", "OpenAI", "Mistral"]] and browser.find_element(By.ID, "minutes-save").is_displayed(),
                offered,
            )
            # Chosen, never saved by itself: what is chosen is saved on the word (D25).
            time.sleep(1)
            unsaid = browser.find_element(By.ID, "minutes-unsaved")
            browser.execute_script("document.getElementById('minutes-save').scrollIntoView({block: 'center'})")
            shot(browser, "8-minutes-unsaved")
            # D157, S8: reached by Tab from just under the window's edge, « Enregistrer » comes into view with its ring whole
            # (WCAG 2.4.11) — the focused control's scroll margin, not the browser's least scroll.
            # D149: the cards' « Détails » come between the way and the list, in the reading order (WCAG 2.4.3);
            # the last, the service's card's, is the stop before « Enregistrer ».
            # S8 holds for every stop: each is reached by Tab from its own stop before, put just under the window's edge.
            ring_whole = ("const e = document.activeElement, r = e.getBoundingClientRect(), s = getComputedStyle(e);"
                          " const reach = (parseFloat(s.outlineWidth) || 0) + (parseFloat(s.outlineOffset) || 0);"
                          " return [e.id, Math.round(r.top - reach), Math.round(r.bottom + reach), innerHeight]")

            def tabbed_from_under(before: str, target: str) -> list:
                browser.execute_script("const e = document.getElementById(arguments[1]); document.activeElement.blur();"
                                       " scrollBy(0, e.getBoundingClientRect().bottom - innerHeight - 6);"
                                       " document.getElementById(arguments[0]).focus({preventScroll: true})", before, target)
                browser.switch_to.active_element.send_keys(Keys.TAB)
                time.sleep(0.5)
                return browser.execute_script(ring_whole)

            got = tabbed_from_under("engine-write-2-details", "minutes-save")
            check("by Tab from under the window's edge, « Enregistrer » comes into view with its ring whole (D157, S8)",
                  got[0] == "minutes-save" and got[1] >= 0 and got[2] <= got[3], got)
            got = tabbed_from_under("minutes-here", "engine-write-1-details")
            check("by Tab from under the window's edge, the card's « Détails » comes into view with its ring whole (D157, S8; D149)",
                  got[0] == "engine-write-1-details" and got[1] >= 0 and got[2] <= got[3], got)
            check(
                "Kitokey's own engine chosen is not saved by itself; who still writes them is said",
                "minutes_" not in window.file.read_text() and unsaid.is_displayed() and unsaid.text == "Non enregistré : aucun compte rendu ne sera rédigé d’ici là.",  # U+00A0 read as a space
                (window.file.read_text(), unsaid.text),
            )
            before = browser.find_element(By.ID, "minutes-save")
            before.click()
            WebDriverWait(browser, 5).until(staleness_of(before))
            local = wait_for(browser, lambda b: LLM_MODEL in window.file.read_text(), 5)
            check(
                "Kitokey's own engine is saved on the word, by its marker, nothing left unsaid (D219)",
                local and f'minutes_provider = "{LLM_MARKER}"' in window.file.read_text() and not browser.find_element(By.ID, "minutes-unsaved").is_displayed(),
                window.file.read_text(),
            )
            # A server of the person's own on this computer: Tester asks kitokey-summary about it, no key sent.
            saved = window.file.read_text()
            window.file.write_text(saved.replace(f'minutes_provider = "{LLM_MARKER}"', 'minutes_provider = "http://127.0.0.1:9/v1"')
                                   .replace(f'minutes_model = "{LLM_MODEL}"', 'minutes_model = "mistral:7b"'))
            # The page drawn anew from the file just written: its last drawing waited out, so that the
            # old Tester, hidden, is never the one pressed (as #302 found of the agreement page).
            browser.execute_script("location.hash = '#/'")
            to_settings()
            wait_for(browser, lambda b: b.find_elements(By.ID, "minutes-test"), 5)
            press(browser, "minutes-test")
            answered = wait_for(browser, lambda b: b.find_element(By.ID, "minutes-tested").text == "Ça fonctionne : le modèle répond.", 10)  # U+00A0 read as a space
            check(
                "Tester says the model answers, asking kitokey-summary with the choice saved",
                answered
                and (WORK / "summary-args").read_text().split() == ["--test", "--provider", "http://127.0.0.1:9/v1", "--model", "mistral:7b"]
                and (WORK / "summary-key").read_text() == "none",
                browser.find_element(By.ID, "minutes-tested").text,
            )
            # OpenRouter's own address, typed under « Avancé » here: no service of the run is asked (D95) —
            # every ask of a service's models counted, none made.
            browser.execute_script("const real = window.__TAURI__.core; window.modelsAsked = 0; window.__TAURI__.core = { ...real,"
                                   " invoke: (asked, ...rest) => { if (asked === 'minutes_models') window.modelsAsked += 1; return real.invoke(asked, ...rest); } }")
            press(browser, "minutes-online")
            key = browser.find_element(By.ID, "minutes-key")
            check("a key is typed where it is not shown, and never filled in", key.get_attribute("type") == "password" and key.get_attribute("value") == "")
            # The address of the person's own saved just above opens « Avancé », its fields filled with it (D219: no
            # longer Ollama's, so no longer « on this computer »): pressed only if closed, each field typed anew.
            if browser.find_element(By.ID, "minutes-advanced").get_attribute("aria-expanded") != "true":
                press(browser, "minutes-advanced")
            for field, typed in (("minutes-address", "https://openrouter.ai/api/v1"), ("minutes-model", "anthropic/claude-sonnet")):
                browser.find_element(By.ID, field).clear()
                browser.find_element(By.ID, field).send_keys(typed)
            key.send_keys("sk-scenario")
            before = browser.find_element(By.ID, "minutes-here")
            browser.find_element(By.ID, "minutes-own-save").click()
            # Saved, the page is drawn again: what follows acts on the new one.
            WebDriverWait(browser, 5).until(staleness_of(before))
            online = wait_for(browser, lambda b: "openrouter.ai" in window.file.read_text(), 5)
            text = window.file.read_text()
            check(
                "an online service, with its address and the model named",
                online and 'minutes_provider = "https://openrouter.ai/api/v1"' in text and 'minutes_model = "anthropic/claude-sonnet"' in text,
                text,
            )
            check("saved under « Avancé »: no key test, nothing asked of openrouter.ai", browser.execute_script("return window.modelsAsked") == 0,
                  browser.execute_script("return window.modelsAsked"))
            kept = browser.find_element(By.ID, "minutes-key")
            browser.execute_script("arguments[0].scrollIntoView({block: 'center'})", kept)
            shot(browser, "4-settings-online")
            check(
                "the key is kept, said so, and never shown back nor written in the settings",
                kept.get_attribute("value") == "" and kept.get_attribute("placeholder").startswith("Clé enregistrée") and "sk-scenario" not in text,
                kept.get_attribute("placeholder"),
            )
            # Each cause its own sentence (D72).
            code = WORK / "test-code"
            try:
                for cause, sentence in TEST_CAUSES:
                    free(browser, "minutes-test", f"the minutes, {cause}")
                    code.write_text(cause)
                    tester_click(browser, "minutes-test", f"the minutes, {cause}")
                    held = wait_for(browser, lambda b: b.find_element(By.ID, "minutes-tested").get_attribute("textContent") == sentence, 10)
                    check(f"Tester of the minutes, {cause}: its own sentence, what to do, no raw text", held, browser.find_element(By.ID, "minutes-tested").get_attribute("textContent"))
                    # A second test in flight once the sentence is read: the next case waits for it (#799).
                    tester_click(browser, "minutes-test", f"the minutes, {cause} again")
                # In developer mode, the sentence and the program's last line, its name off.
                changed(lambda: advanced_unfolded(browser).click())
                free(browser, "minutes-test", "the minutes in developer mode")
                tester_click(browser, "minutes-test", "the minutes in developer mode")
                raw = wait_for(browser, lambda b: "raw words of the provider" in b.find_element(By.ID, "minutes-tested").get_attribute("textContent"), 10)
                told = browser.find_element(By.ID, "minutes-tested").get_attribute("textContent")
                check("Tester in developer mode: the cause, then the raw line alone", raw and told.startswith(TEST_CAUSES[-1][1]) and "kitokey-summary:" not in told and "earlier line" not in told, told)
                changed(lambda: advanced_unfolded(browser).click())
                text = window.file.read_text()
            finally:
                code.unlink(missing_ok=True)
            free(browser, "minutes-test", "the minutes refused")
            tester_click(browser, "minutes-test", "the minutes refused")
            refused = wait_for(browser, lambda b: b.find_element(By.ID, "minutes-tested").text.startswith("Le modèle ne répond pas"), 10)
            said = browser.find_element(By.ID, "minutes-tested").text
            check(
                "a model that does not answer is said in one sentence; the key goes by the environment, never the arguments",
                refused
                and said.endswith("vérifiez l’adresse, le nom du modèle et la clé, puis réessayez.")
                and "openrouter.ai" not in said
                and (WORK / "summary-key").read_text() == "sk-scenario"
                and "sk-scenario" not in (WORK / "summary-args").read_text(),
                said,
            )
            if browser.find_element(By.ID, "minutes-advanced").get_attribute("aria-expanded") != "true":
                press(browser, "minutes-advanced")
            browser.find_element(By.ID, "minutes-address").send_keys("not an address")
            browser.find_element(By.ID, "minutes-model").send_keys("m")
            before = browser.find_element(By.ID, "minutes-here")
            browser.find_element(By.ID, "minutes-own-save").click()
            # Refused, the page is drawn again too, the refusal said on the new one.
            WebDriverWait(browser, 5).until(staleness_of(before))
            said = wait_for(browser, lambda b: b.find_element(By.ID, "not-saved").is_displayed(), 5)
            check("an address that is none is said, and nothing changes", said and window.file.read_text() == text, browser.find_element(By.ID, "not-saved").text)
            check("to its end, no service asked its models: no request for openrouter.ai left the run", browser.execute_script("return window.modelsAsked") == 0,
                  browser.execute_script("return window.modelsAsked"))
        broken = WORK / "broken"
        broken.mkdir()
        # No window named: a file that cannot be read opens the full one, where it is said (D35).
        window = Window(broken, "fr_FR.UTF-8", "keep_audio = 0\n", small=True)
        with window as browser:
            check("a settings file that cannot be read opens the full window, not the small one", not browser.find_elements(By.ID, "small-record") and browser.find_element(By.ID, "settings-link").is_displayed())
            browser.find_element(By.ID, "settings-link").click()
            wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#settings .warn"))
            warned = browser.find_element(By.CSS_SELECTOR, "#settings .warn").text
            locked = browser.execute_script("return [...document.querySelectorAll('#settings input, #settings select')].every(e => e.disabled)")
            which = "Ligne 3 : « keep_audio » vaut « always » ou un nombre de jours, de 1 à 36\u202f500. Corrigez-le."  # U+00A0 read as a space
            check("a settings file that cannot be read is said so, which setting and what to do, and nothing can be changed", warned == f"Le fichier de réglages est illisible : Kitokey n’y touchera pas tant qu’il n’est pas corrigé. {which}" and locked, warned)
            check("it is left as it was", window.file.read_text() == f'sessions = "{broken}"\nwelcomed = true\nkeep_audio = 0\n')
            # The shell itself refuses, not only the page.
            refused = browser.execute_async_script(
                "const done = arguments[0]; window.__TAURI__.core.invoke('settings_saved', {change: {reminder: false}})"
                ".then(() => done('saved'), why => done('refused: ' + why))"
            )
            check("the shell refuses a change while the file cannot be read", refused.startswith("refused"), refused)
            # Corrected by hand, the page opens again when the window comes forward.
            window.file.write_text(f'sessions = "{broken}"\nkeep_audio = 7\n')
            browser.execute_script("window.dispatchEvent(new Event('focus'))")
            open_again = wait_for(browser, lambda b: not b.find_element(By.ID, "reminder").get_attribute("disabled"), 5)
            check("a file corrected by hand opens the page again", open_again and not browser.find_elements(By.CSS_SELECTOR, "#settings .warn:not([hidden])")[1:],
                  browser.execute_script("return [document.getElementById('reminder')?.disabled, [...document.querySelectorAll('#settings .warn:not([hidden])')].map(e => e.textContent), [...document.querySelectorAll('#settings:not([hidden]) .fields input')].filter(i => i.value !== i.defaultValue).map(i => i.id)]"))

    with section("N. before a meeting first leaves for a host: what leaves, to whom; sent only on the word"):
        agreeing = WORK / "agreeing"
        asked = agreeing / "2026-10-18_11-00"
        asked.mkdir(parents=True)
        (asked / "session.json").write_text('{"contract":"session-audio/v2","started":"2026-10-18T11:00:00+02:00","stopped":"2026-10-18T11:20:00+02:00","tracks":{}}')
        (asked / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            '{"type":"segment","speaker":"others","track":"remote","start":0.0,"end":2.0,"text":"Le budget est validé."}\n'
            '{"type":"segment","speaker":"me","track":"local","start":2.0,"end":4.0,"text":"Je préviens Alexandre."}\n'
            '{"type":"complete","duration":1200.0}\n'
        )
        (asked / "context.txt").write_text("Réunion budget, trois personnes.\n")
        # A second meeting, its minutes asked while the first one's are written (D25).
        other = agreeing / "2026-10-18_14-00"
        other.mkdir()
        for name in ("session.json", "transcript.jsonl"):
            (other / name).write_text((asked / name).read_text().replace("T11:", "T14:"))
        (WORK / "summary-args").unlink(missing_ok=True)
        online = 'minutes_provider = "https://openrouter.ai/api/v1"\nminutes_model = "a-model"\n'
        # Kitokey's own engine, its model in the run's data folder for this section alone (D219): taken away after it.
        own_model = WORK / "data" / "kitokey" / "models" / LLM_MODEL
        window = Window(agreeing, "fr_FR.UTF-8", online, env=own_engine(WORK / "data"))
        with window as browser:
            # To the agreement page: its last drawing stays in the hidden page until the new one
            # replaces it — waited for, so that nothing is clicked on the old one (as #302 found).
            def to_agree(ready):
                # Read while the page replaces it — after `#/` — the drawing cannot be held: read
                # again, as `press` does (#309).
                for _ in range(10):
                    try:
                        old = browser.find_elements(By.CSS_SELECTOR, "#agree > *")
                        break
                    except StaleElementReferenceException:
                        time.sleep(0.1)
                else:
                    old = browser.find_elements(By.CSS_SELECTOR, "#agree > *")
                browser.execute_script("location.hash = '#/agree/2026-10-18_11-00'")
                if old:
                    WebDriverWait(browser, 5).until(staleness_of(old[0]))
                wait_for(browser, lambda b: b.find_elements(By.ID, ready))

            to_agree("agree-send")
            shot(browser, "agreement")
            page = browser.find_element(By.ID, "agree").text
            check(
                "what leaves is said — the transcript, its length and words, the context —, what stays, to whom",
                "Le texte de «" in page and "» va quitter votre ordinateur" in page
                and "20 minutes, environ 7 mots" in page and "Environ 4 mots" in page
                and "Reste ici : l’audio" in page and "openrouter.ai" in page and "a-model" in page,
                page,
            )
            check("nothing has left before the word", not (WORK / "summary-args").exists())
            check("not asking again is the user's tick, unticked", not browser.find_element(By.ID, "agree-remember").is_selected())
            # The provider changed in the file while the page asks: the word was not for that one.
            window.file.write_text(window.file.read_text().replace("https://openrouter.ai/api/v1", "https://api.mistral.ai/v1"))
            press(browser, "agree-send")
            refused = wait_for(browser, lambda b: any(said.is_displayed() for said in b.find_elements(By.ID, "not-saved")), 5)
            check(
                "the word is for the host shown: chosen otherwise meanwhile, nothing is sent",
                refused and not (WORK / "summary-args").exists() and "minutes_agreed" not in window.file.read_text(),
                [said.text for said in browser.find_elements(By.ID, "not-saved")],
            )
            window.file.write_text(window.file.read_text().replace("https://api.mistral.ai/v1", "https://openrouter.ai/api/v1"))
            browser.execute_script("location.hash = '#/'")
            to_agree("agree-send")
            press(browser, "agree-send")
            sent = wait_for(browser, lambda b: (asked / "minutes.md").exists(), 10)
            check(
                "on the word, this meeting is sent — once: the host is not kept",
                sent and "minutes_agreed" not in window.file.read_text()
                and (WORK / "summary-args").read_text().split() == [str(asked), "--provider", "https://openrouter.ai/api/v1", "--model", "a-model"],
                window.file.read_text(),
            )
            check("then the meeting is shown", wait_for(browser, lambda b: b.execute_script("return location.hash") == "#/meeting/2026-10-18_11-00", 5))
            # Ticked: this meeting and the next ones go to that service without asking.
            (asked / "minutes.md").unlink()
            to_agree("agree-remember")
            press(browser, "agree-remember")
            press(browser, "agree-send")
            kept = wait_for(browser, lambda b: (asked / "minutes.md").exists(), 10)
            check("ticked, the host is kept for the next ones", kept and 'minutes_agreed = "openrouter.ai"' in window.file.read_text(), window.file.read_text())
            # On this computer instead: nothing goes to the host, nothing is agreed.
            (asked / "minutes.md").unlink()
            (WORK / "summary-args").unlink()
            window.file.write_text(window.file.read_text().replace('minutes_agreed = "openrouter.ai"\n', ""))
            to_agree("agree-local-open")
            # A ghost button is as wide as its words, never stretched by its column (#1544, the v5 audit's B2).
            ghost = browser.execute_script(
                "const b = document.getElementById('agree-local-open'); if (!b) return null; const words = document.createRange(); words.selectNodeContents(b);"
                " const s = getComputedStyle(b), edges = ['paddingLeft', 'paddingRight', 'borderLeftWidth', 'borderRightWidth'].reduce((n, k) => n + parseFloat(s[k]), 0);"
                " return {box: Math.round(b.getBoundingClientRect().width), words: Math.round(words.getBoundingClientRect().width + edges)}")
            check("the agreement's « Rédiger plutôt… » is as wide as its words, never the card's width (#1544, v5 audit B2)",
                  ghost is not None and ghost["box"] <= ghost["words"] + 1, ghost)
            size = browser.get_window_size()
            browser.set_window_size(420, 800)
            time.sleep(0.5)
            buttons_fit(browser, "#agree", "the agreement")
            browser.set_window_size(size["width"], size["height"])
            time.sleep(0.3)
            press(browser, "agree-local-open")
            here = wait_for(browser, lambda b: (asked / "minutes.md").exists(), 10)
            text = window.file.read_text()
            check(
                "or written on this computer by Kitokey's own engine, chosen for the next ones too, nothing agreed (D219)",
                here and f'minutes_provider = "{LLM_MARKER}"' in text and f'minutes_model = "{LLM_MODEL}"' in text
                and "minutes_agreed" not in text and BY_OWN_ENGINE.search((WORK / "summary-args").read_text()) is not None
                and (WORK / "summary-args").read_text().split()[-2:] == ["--model", LLM_MODEL],
                text,
            )
            # A meeting without its minutes offers them on its page, made on the word — once the ones
            # before are ended: while they are made, it is not offered.
            idle = lambda b: b.execute_async_script("window.__TAURI__.core.invoke('makings').then(m => arguments[arguments.length - 1](m.minutes === null))")
            wait_for(browser, idle, 10)
            (asked / "minutes.md").unlink()
            browser.execute_script("location.hash = '#/'")
            browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
            # Offered once what was being made for it is read as ended. Without a summary, the page opens on the transcript
            # (D121 4b): its maker read there, then the summary's tab chosen, where the offer is.
            wait_for(browser, lambda b: b.find_elements(By.ID, "make-minutes") and b.find_elements(By.CSS_SELECTOR, "#meeting .made .maker"))
            heard = lines_seen(browser, "#meeting .made .maker")[0]
            check("the meeting's page says where its transcript was made, on its card (D89)", heard.endswith("sur cet ordinateur"), heard)
            show_tab(browser, "minutes")
            wait_for(browser, lambda b: b.find_element(By.ID, "make-minutes").is_displayed(), 5)
            (WORK / "slow-minutes").touch()
            press(browser, "make-minutes")
            state = lambda b: b.find_element(By.ID, "minutes-state").text if b.find_elements(By.ID, "minutes-state") else ""
            # Being made: said by the page's one bar, the step and what makes it, its card silent (D92, #938).
            bar = ("const m = document.getElementById('making'); return m && m.getClientRects().length"
                   " ? m.querySelector('.task').textContent : ''")
            shown = wait_for(browser, lambda b: "Rédaction du compte rendu" in b.execute_script(bar), 3)
            said = browser.execute_script(bar)
            check("while they are written, the page says so, never by which model (D153, D232)",
                  shown and "qwen" not in said.lower(), said)
            # Asked meanwhile for another meeting: it waits its turn, said on its page and in the list.
            browser.execute_script("location.hash = '#/meeting/2026-10-18_14-00'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "make-minutes"))
            press(browser, "make-minutes")  # its tab chosen first: a meeting without minutes opens on its transcript (D121 4b)
            waits = wait_for(browser, lambda b: "En attente · 1 avant" in state(b), 3)
            check("one asked while another is written waits its turn, said on its page", waits, state(browser))
            browser.execute_script("location.hash = '#/'")
            wait_for(browser, lambda b: len([c for c in b.find_elements(By.CSS_SELECTOR, "#groups .chip.making") if c.is_displayed()]) == 2, 3)
            # Each row's mark by its name: the making a ring, its words its label alone (D159, amended 2026-12-08).
            rowed = sorted(c.get_attribute("aria-label") or "" for c in browser.find_elements(By.CSS_SELECTOR, "#groups .chip.making") if c.is_displayed())
            check("the list says it too, on each meeting's row", rowed == ["Compte rendu en cours", "En attente"], rowed)
            # While its minutes are written, the meeting is busy: shown, never offered to be freed.
            browser.execute_script("location.hash = '#/free'")
            held = wait_for(browser, lambda b: [r.text for r in b.find_elements(By.CSS_SELECTOR, "#free .freeable.busy")], 3)
            busy = [r.text for r in browser.find_elements(By.CSS_SELECTOR, "#free .freeable.busy")]
            check("while its minutes are written, the meeting is busy on the page that frees space", held and "en cours de traitement" in " ".join(busy), busy)
            # Elsewhere when they are written — the settings, being changed —: that page is left alone.
            browser.execute_script("location.hash = '#/settings'")
            # Waited for by script: a lookup would choose « minutes »'s tab and write its address (D123).
            wait_for(browser, lambda b: b.execute_script("return !!document.getElementById('minutes')"), 5)
            browser.execute_script("window.__kept = document.getElementById('settings').firstElementChild")
            made = wait_for(browser, lambda b: (asked / "minutes.md").exists(), 10)
            check("what a meeting lacks is offered, and made on the word", made)
            time.sleep(2)
            left = browser.execute_script("return [document.getElementById('settings').firstElementChild === window.__kept, location.hash]")
            check("written while another page is shown, that page is not drawn again under the user", left == [True, "#/settings"], left)
            # The one waiting, now being written, shown: written, its page shows them by itself.
            browser.execute_script("location.hash = '#/meeting/2026-10-18_14-00'")
            turn = wait_for(browser, lambda b: (other / "minutes.md").exists(), 10)
            (WORK / "slow-minutes").unlink()
            check("then the one waiting is made in its turn, never dropped", turn)
            show_tab(browser, "minutes")
            # Shown on the minutes' own tab: a state in a tab not chosen is hidden for nothing (D121 4b).
            drawn = wait_for(browser, lambda b: b.find_elements(By.ID, "copy-minutes") and b.execute_script(TAB_OF, "copy-minutes") is None
                             and not b.find_element(By.ID, "minutes-state").is_displayed(), 5)
            check("written, the page shows them by itself, the state gone", drawn,
                  (state(browser), bool(browser.find_elements(By.ID, "copy-minutes")), browser.execute_async_script("window.__TAURI__.core.invoke('makings').then(arguments[arguments.length - 1])")))
            # The line never waits on an agreement: set aside, said on its page, the next one made.
            invoke = lambda command, args: browser.execute_script("window.__TAURI__.core.invoke(arguments[0], arguments[1])", command, args)
            makings = lambda: browser.execute_async_script("window.__TAURI__.core.invoke('makings').then(arguments[arguments.length - 1])")
            settled = window.file.read_text()
            unchosen = "\n".join(l for l in settled.splitlines() if not l.startswith(("minutes_provider", "minutes_model", "minutes_agreed"))) + "\n"
            (WORK / "slow-minutes").touch()
            invoke("minutes_redo", {"name": "2026-10-18_11-00", "provider": None, "model": None})
            wait_for(browser, lambda b: (makings()["minutes"] or {}).get("name") == "2026-10-18_11-00", 3)
            invoke("minutes_asked", {"name": "2026-10-18_11-00"})
            time.sleep(1)
            check("asked again for the one being written, without a Refaire…: not made a second time", makings()["minutes_waiting"] == [], makings())
            window.file.write_text(unchosen + 'minutes_provider = "https://openrouter.ai/api/v1"\nminutes_model = "a-model"\n')
            invoke("minutes_redo", {"name": "2026-10-18_11-00", "provider": None, "model": None})
            line = wait_for(browser, lambda b: makings()["minutes_waiting"] == ["2026-10-18_11-00"], 3)
            check("a Refaire… with the settings' model while being written: it waits its turn, never dropped", line, makings())
            invoke("minutes_redo", {"name": "2026-10-18_14-00", "provider": LLM_MARKER, "model": LLM_MODEL})
            browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
            (WORK / "slow-minutes").unlink()
            passed = wait_for(browser, lambda b: makings()["minutes"] is None and not makings()["minutes_waiting"], 15)
            aside_ = wait_for(browser, lambda b: "En attente de votre accord pour l’envoi à openrouter.ai" in state(b) and b.find_elements(By.ID, "minutes-agree"), 5)
            check(
                "one needing the user's agreement is set aside, said on its page with the way to give it; the next one made",
                passed and aside_ and (WORK / "summary-args").read_text().split()[-1] == LLM_MODEL
                and browser.execute_script("return location.hash") == "#/meeting/2026-10-18_11-00",
                (makings(), state(browser), (WORK / "summary-args").read_text()),
            )
            browser.execute_script("location.hash = '#/'")
            chip_ = wait_for(browser, lambda b: "Accord requis" in [c.text for c in b.find_elements(By.CSS_SELECTOR, "#groups .chip.making") if c.is_displayed()], 3)
            check("the list says it, on the meeting's row", chip_)
            browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "minutes-agree"), 5)
            press(browser, "minutes-agree")
            wait_for(browser, lambda b: b.find_elements(By.ID, "agree-not"))
            press(browser, "agree-not")
            kept_ = wait_for(browser, lambda b: makings()["awaiting"] == {"2026-10-18_11-00": "openrouter.ai"}, 3)
            check("not now: still waiting for the word, nothing sent", kept_ and (WORK / "summary-args").read_text().split()[-1] == LLM_MODEL, makings())
            # The settings changed to this computer meanwhile — a server of the person's own there —: looked at again, made, no word needed.
            invoke("minutes_saved", {"provider": "http://127.0.0.1:9/v1", "model": "qwen3:14b", "key": None})
            again_ = wait_for(browser, lambda b: (WORK / "summary-args").read_text().split()[-1] == "qwen3:14b" and not makings()["awaiting"] and makings()["minutes"] is None, 10)
            check("set aside, then the settings changed: looked at again and made", again_, (makings(), (WORK / "summary-args").read_text()))
            # Taken from the line with no one chosen any more: said on its page, no window over the user.
            browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
            (WORK / "slow-minutes").touch()
            invoke("minutes_redo", {"name": "2026-10-18_14-00", "provider": LLM_MARKER, "model": LLM_MODEL})
            wait_for(browser, lambda b: makings()["minutes"] is not None, 3)
            window.file.write_text(unchosen)
            # No one chosen, and « Auto » not ready — Kitokey's own engine's model not here (D122, D219).
            own_model.unlink()
            invoke("minutes_asked", {"name": "2026-10-18_11-00"})
            wait_for(browser, lambda b: makings()["minutes_waiting"] == ["2026-10-18_11-00"], 3)
            (WORK / "slow-minutes").unlink()
            unsaid = wait_for(browser, lambda b: "2026-10-18_11-00" in makings()["failed"], 15)
            time.sleep(1)
            check("taken from the line with no one chosen: said on its page, no settings window opened over the user",
                  unsaid and browser.execute_script("return location.hash") == "#/meeting/2026-10-18_11-00", (makings(), browser.execute_script("return location.hash")))
            # No one chosen, Kitokey's own engine's model here again: « Auto » writes with it; nothing written to the
            # settings (D122, D219).
            own_model.write_bytes(b"GGUF")
            invoke("minutes_asked", {"name": "2026-10-18_11-00"})
            auto_ = wait_for(browser, lambda b: makings()["minutes"] is None and not makings()["minutes_waiting"] and (WORK / "summary-args").read_text().split()[-1] == LLM_MODEL, 15)
            check("no one chosen, Kitokey's own engine's model here: « Auto » writes with it here, Settings left as they were (D122, D219)",
                  auto_ and BY_OWN_ENGINE.search((WORK / "summary-args").read_text()) is not None and "minutes_provider" not in window.file.read_text(),
                  (makings(), (WORK / "summary-args").read_text(), window.file.read_text()))
            # Settings name a server of the person's own on this computer, so that Refaire's dialog offers two engines here.
            settled = settled.replace(f'minutes_provider = "{LLM_MARKER}"', 'minutes_provider = "http://127.0.0.1:9/v1"').replace(
                f'minutes_model = "{LLM_MODEL}"', 'minutes_model = "qwen3:14b"')
            window.file.write_text(settled)
            # The trash emptied of these, as the user would: the next check counts its own.
            for made_before in (WORK / "data" / "Trash" / "files").glob("minutes-before-*.md"):
                made_before.unlink()
                (WORK / "data" / "Trash" / "info" / f"{made_before.name}.trashinfo").unlink(missing_ok=True)
            # Refaire's dialog: another engine checked, kept for this meeting (D91, D121); the minutes there go to the trash once replaced.
            browser.execute_script("location.hash = '#/'")
            browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"))
            redo_open(browser, "minutes")
            wait_for(browser, lambda b: b.find_elements(By.ID, "redo-dialog-do"))
            browser.execute_script("document.querySelector('dialog.redo-dialog[open] fieldset')?.scrollIntoView({block: 'center'})")
            shot(browser, "6-redo")
            offered = redo_offered(browser, "minutes")
            check(
                "Refaire's dialog offers Settings' engine first, « Par défaut », then Kitokey's own engine on this computer (D121, D122, D219)",
                offered == ["Votre serveur", "Sur cet ordinateur"],
                offered,
            )
            before = (asked / "minutes.md").read_text()
            kept_before = len(kept_versions(asked, "minutes"))
            redo_pick(browser, "minutes", 1)
            browser.find_element(By.ID, "redo-dialog-do").click()
            def aside(folder):
                return sorted(folder.glob("minutes-before-*.md")) if folder.exists() else []

            # The minutes replaced kept in versions/, never in the trash (D113, D189). Waited for by their count, until
            # nothing is left set aside: the stand-in writes the same minutes each time, so an earlier kept one already
            # equals them, and the new one is moved there only once the making has ended — after « minutes_written »
            # (the attest at a6a17c4 read it in between).
            redone = wait_for(browser, lambda b: len(kept_versions(asked, "minutes")) == kept_before + 1
                              and before in kept_versions(asked, "minutes") and not aside(asked), 10)
            check(
                "made again with the model chosen, kept for this meeting, Settings unchanged; the minutes there kept in versions/ (D113, D189)",
                redone
                and json.loads((asked / "models.json").read_text()).get("minutes", {}).get("model") == LLM_MODEL
                and (WORK / "summary-args").read_text().split()[-1] == LLM_MODEL
                and 'minutes_model = "qwen3:14b"' in window.file.read_text()
                and not aside(asked),
                ((WORK / "summary-args").read_text(), len(kept_versions(asked, "minutes")), kept_before, before[:60], aside(asked)),
            )
            # Made again and failing — on this computer, then online through the agreement: the minutes
            # there stay, and the notice says a redo, not a first making.
            (WORK / "fail-minutes").touch()
            heard = WORK / "notified-redo"
            monitor = subprocess.Popen(
                ["dbus-monitor", "--session", "interface='org.freedesktop.Notifications',member='Notify'"],
                stdout=open(heard, "w"), stderr=subprocess.DEVNULL,
            )
            time.sleep(0.5)
            before = (asked / "minutes.md").read_text()
            browser.execute_script("location.hash = '#/'")
            browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"))
            redo_open(browser, "minutes")
            wait_for(browser, lambda b: b.find_elements(By.ID, "redo-dialog-do"))
            redo_pick(browser, "minutes", 1)
            browser.find_element(By.ID, "redo-dialog-do").click()
            # Made from its page, Kitokey's window in front: its end told there, never by a notification (D92).
            failed = wait_for(browser, lambda b: "Le dernier Refaire a échoué" in state(b) and b.find_elements(By.ID, "minutes-again"), 10)
            time.sleep(1)
            check("minutes made again that fail, from their page in front: the ones there stay, nothing notified (D92)",
                  failed and (asked / "minutes.md").read_text() == before and "member=Notify" not in heard.read_text(), heard.read_text()[-400:])
            # The minutes kept, the failure is the redo's (#772): never « non fait » beside them, on the page nor in the list.
            chips = [c.text for c in browser.find_elements(By.CSS_SELECTOR, ".chip.making") if c.is_displayed()]
            check("minutes kept after a redo that failed: their chip says the last redo failed, never that none were made (#772)",
                  failed and "Refaire échoué" in chips and "Échec compte rendu" not in chips and "pas pu être rédigé" not in state(browser), (chips, state(browser)))
            check("the failure said on the meeting's page too, in plain words, with a way to try again — never what the program said",
                  failed and "not minutes" not in state(browser) and "not minutes" not in heard.read_text(), (state(browser), heard.read_text()[-400:]))
            # Its cause named by the program, its gesture said, on the page and in the notice (D29).
            check("the cause the program named is said with its gesture, on the page",
                  "produit de compte rendu" in state(browser),
                  (state(browser), heard.read_text()[-400:]))
            # The developer mode shows what the program said, under the sentence; never in a notice (D29).
            to_settings()
            advanced_unfolded(browser)
            press(browser, "developer")
            wait_for(browser, lambda b: "developer = true" in window.file.read_text(), 5)
            browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
            detailed = wait_for(browser, lambda b: "the provider's answer is not minutes" in state(b) and "Le dernier Refaire a échoué" in state(b), 5)
            check("in developer mode, what the program said is under the sentence", detailed, state(browser))
            # And the meeting's diagnostic: its makings' lines, every program's — nothing of a path of the run.
            offered = wait_for(browser, lambda b: b.find_elements(By.ID, "copy-diagnostic"), 5)
            lines = browser.execute_async_script(
                "window.__TAURI__.core.invoke('diagnostic', {name: '2026-10-18_11-00'}).then(arguments[arguments.length - 1])"
            )
            check("in developer mode, the meeting offers its diagnostic: its failed minutes, no path of the run",
                  offered and '"shell.minutes_failed"' in lines and str(WORK) not in lines, lines[-600:])
            check("and each track's level, after the logs: one line a track, numbers only",
                  lines.count('"type":"levels"') == 2 and lines.rstrip().endswith("}") and '"track":"remote"' in lines.splitlines()[-1], lines[-400:])
            # Copied, the window's toast says it, nothing in place (D120, criterion 4).
            browser.execute_script("window.__diagnostic = null; Object.defineProperty(navigator, 'clipboard', {configurable: true,"
                                   " value: {writeText: async (t) => { window.__diagnostic = t; }}})")
            browser.execute_script(TOAST_WATCH)
            # In « Plus », the meeting page's menu since D121 (#1301): clicked once the menu has opened, as CY does.
            press(browser, "more-open")
            wait_for(browser, lambda b: b.find_element(By.ID, "more-menu").is_displayed(), 3)
            wait_for(browser, lambda b: b.execute_script(
                "const e = document.getElementById('copy-diagnostic'); if (!e || !e.getClientRects().length) return false;"
                " const r = e.getBoundingClientRect(); return document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2)?.closest('#copy-diagnostic') === e"), 5)
            press(browser, "copy-diagnostic")
            told = wait_for(browser, lambda b: toast_now(b) == ["status", "Diagnostic copié", True, True], 5)
            check("« Copier le diagnostic »: its lines on the clipboard, « Diagnostic copié » said by the window's toast, nothing in place (D120)",
                  told and '"shell.minutes_failed"' in (browser.execute_script("return window.__diagnostic") or "")
                  and said_in_place(browser, "Diagnostic copié") == [], (toast_now(browser), said_in_place(browser, "Diagnostic copié")))
            browser.execute_script("delete navigator.clipboard")
            to_settings()
            advanced_unfolded(browser)
            press(browser, "developer")
            wait_for(browser, lambda b: "developer = false" in window.file.read_text(), 5)
            settled = window.file.read_text()
            window.file.write_text(
                "\n".join(line for line in settled.splitlines() if not line.startswith(("minutes_provider", "minutes_model", "minutes_agreed")))
                + '\nminutes_provider = "https://openrouter.ai/api/v1"\nminutes_model = "a-model"\n'
            )
            # This time a failure no code names: the earlier cause is not said again (D29).
            (WORK / "fail-minutes").unlink()
            (WORK / "fail-plainly").touch()
            browser.execute_script("location.hash = '#/'")
            browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"))
            redo_open(browser, "minutes")
            redo_pick(browser, "minutes", 0)
            time.sleep(1)
            since = len(heard.read_text())
            browser.find_element(By.ID, "redo-dialog-do").click()
            wait_for(browser, lambda b: b.find_elements(By.ID, "agree-send"))
            press(browser, "agree-send")
            # Only what is said after this gesture: a notice may show its title more than once.
            # Its page in front: the failure said there (below), never by a notification (D92).
            ended = wait_for(browser, lambda b: "member=Notify" in heard.read_text()[since:] or b.find_elements(By.ID, "minutes-again"), 10)
            time.sleep(1)
            said = heard.read_text()[since:]
            monitor.terminate()
            (WORK / "fail-plainly").unlink()
            check("asked through the agreement, still a redo, its page in front: the ones there stay, nothing notified (D92)",
                  ended and "member=Notify" not in said and (asked / "minutes.md").read_text() == before, said[-400:])
            browser.execute_script("location.hash = '#/'")
            browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
            plain = wait_for(browser, lambda b: "Le dernier Refaire a échoué" in state(b), 5)
            check("a later failure that names no cause does not show the earlier one's",
                  plain and "produit de compte rendu" not in state(browser) and "produit de compte rendu" not in said, (state(browser), said[-300:]))
            time.sleep(3)
            left = sorted(p.name for p in asked.glob("minutes*"))
            # The versions the redos before kept stay (D113, D189); no copy of the failed one.
            check("nothing else is made after, no copy left beside", (asked / "minutes.md").read_text() == before and left == ["minutes.md"]
                  and len(kept_versions(asked, "minutes")) == kept_before + 1, (left, (asked / "minutes.md").read_text()[:80], (WORK / "summary-args").read_text()))
            window.file.write_text(settled)
            # A versions/ that refuses (D189): the minutes replaced stay beside the new ones, never deleted.
            (asked / "versions").chmod(0o500)
            before = (asked / "minutes.md").read_text()
            browser.execute_script("location.hash = '#/'")
            browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"))
            redo_open(browser, "minutes")
            wait_for(browser, lambda b: b.find_elements(By.ID, "redo-dialog-do"))
            browser.find_element(By.ID, "redo-dialog-do").click()
            # The new minutes written — they name their model —, then a moment for what follows them.
            written = wait_for(browser, lambda b: "model: qwen3:14b" in (asked / "minutes.md").read_text(), 10)
            time.sleep(2)
            kept = [path.read_text() for path in aside(asked)]
            check("a versions/ that refuses keeps the minutes replaced beside the new ones", written and kept == [before], kept)
            # Made again while versions/ still refuses: the copy kept is never written over.
            second = (asked / "minutes.md").read_text()
            browser.execute_script("location.hash = '#/'")
            browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"))
            redo_open(browser, "minutes")
            wait_for(browser, lambda b: b.find_elements(By.ID, "redo-dialog-do"))
            redo_pick(browser, "minutes", 1)
            browser.find_element(By.ID, "redo-dialog-do").click()
            written = wait_for(browser, lambda b: f"model: {LLM_MODEL}" in (asked / "minutes.md").read_text(), 10)
            time.sleep(2)
            kept = sorted(path.read_text() for path in aside(asked))
            check("made again, the copies kept are all there, none written over", written and kept == sorted([before, second]), kept)
            for path in aside(asked):
                path.unlink()
            # Minutes that cannot be set aside are not made over: nothing runs, they stay as they are.
            (asked / "minutes.md").chmod(0o000)
            (WORK / "summary-args").unlink()
            browser.execute_script("location.hash = '#/'")
            browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "copy-minutes") or b.find_elements(By.ID, "make-minutes"))
            browser.execute_script("window.__TAURI__.core.invoke('minutes_redo', {name: '2026-10-18_11-00', provider: null, model: null})")
            time.sleep(3)
            (asked / "minutes.md").chmod(0o644)
            check(
                "minutes that cannot be set aside are not made over",
                not (WORK / "summary-args").exists() and f"model: {LLM_MODEL}" in (asked / "minutes.md").read_text() and not aside(asked),
                (WORK / "summary-args").exists(),
            )
            (asked / "versions").chmod(0o700)
            # Refaire… on the transcript: another model of this computer; the transcript there kept beside (D113).
            heard = (asked / "transcript.jsonl").read_text()
            browser.execute_script("location.hash = '#/'")
            browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"))
            redo_open(browser, "transcription")
            wait_for(browser, lambda b: b.find_elements(By.ID, "redo-dialog-do"))
            offered = redo_offered(browser, "transcription")
            # Settings hear with « Auto » here: its card first, « Par défaut » (D122, as BO), then this computer's Whisper models.
            check("Refaire's dialog offers Settings' choice first, « Auto », « Par défaut », then the Whisper models of this computer (D121, D122)",
                  offered == ["Auto", "Whisper large v3 turbo", "Whisper small"], offered)
            redo_choose(browser, "Whisper small")
            browser.find_element(By.ID, "redo-dialog-do").click()
            redone = wait_for(browser, lambda b: kept_versions(asked, "transcript") == [heard], 10)
            check(
                "the transcript made again with the model picked; the one there kept in versions/ (D113, D189)",
                redone
                and "Refait avec ggml-small." in (asked / "transcript.jsonl").read_text()
                and not sorted(asked.glob("transcript-before-*")),
                (asked / "transcript.jsonl").read_text(),
            )
            # A new transcript that fails: the one there comes back, nothing left aside.
            heard = (asked / "transcript.jsonl").read_text()
            (WORK / "fail-hearing").write_text("")
            browser.execute_script("location.hash = '#/'")
            browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"))
            redo_open(browser, "transcription")
            wait_for(browser, lambda b: b.find_elements(By.ID, "redo-dialog-do"))
            browser.find_element(By.ID, "redo-dialog-do").click()
            time.sleep(3)
            (WORK / "fail-hearing").unlink()
            check(
                "a new transcript that fails gives the one there back, nothing left aside",
                (asked / "transcript.jsonl").read_text() == heard and not sorted(asked.glob("transcript-before-*")),
                (asked / "transcript.jsonl").read_text(),
            )
            # Read on the transcript's tab, chosen again if the page drew itself anew (D121 4b).
            heard_state = lambda b: (show_tab(b, "transcript"), b.find_element(By.ID, "transcript-state").text)[1] if b.find_elements(By.ID, "transcript-state") else ""
            unmade = wait_for(browser, lambda b: "La transcription n’a pas pu être faite" in heard_state(b) and b.find_elements(By.ID, "transcript-again"), 5)
            shot(browser, "9-transcript-failed")
            # Each tab's makers read with that tab shown (D121 4b): the minutes' and the transcript's.
            makers = []
            for key in ("minutes", "transcript"):
                show_tab(browser, key)
                makers.append(browser.find_element(By.ID, "meeting").text)
            check("what is not known of who wrote the minutes is left unsaid (#312)",
                  all("— · —" not in text and "via —" not in text for text in makers),
                  browser.execute_script(LINES, "#meeting .maker"))
            check("a transcript not made says so on its card in plain words, with a way to try again", unmade and "engine stopped" not in heard_state(browser), heard_state(browser))
            # Tried again as it was asked: made again with the meeting's own model, kept by the Refaire…, not resumed.
            # Made again — the one there kept in versions/ beside the earlier ones (D113, D189) —, never resumed from it.
            kept_before = len(kept_versions(asked, "transcript"))
            press(browser, "transcript-again")
            tried = wait_for(browser, lambda b: len(kept_versions(asked, "transcript")) == kept_before + 1, 10)
            check("Try again after a Refaire… makes it again with the meeting's own model it kept", tried and "Refait avec ggml-small" in (asked / "transcript.jsonl").read_text(), (asked / "transcript.jsonl").read_text() if (asked / "transcript.jsonl").exists() else "")
            back_ = wait_for(browser, lambda b: b.find_elements(By.ID, "share-open") and b.execute_script(REDO_DIALOG) is None, 5)
            check("Refaire is offered again once asked, the dialog gone", back_)
            # Being made: said on its card, by which model, for how long; a Refaire… meanwhile waits its
            # turn — the one being made too —, then is made, and the card shows it by itself.
            (WORK / "slow-hearing").touch()
            browser.execute_script("location.hash = '#/'")
            browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"))
            redo_open(browser, "transcription")
            wait_for(browser, lambda b: b.find_elements(By.ID, "redo-dialog-do"))
            paths = [browser.execute_script("return window.__TAURI__.core.invoke('settings_shown').then(s => s.model)")]
            redo_choose(browser, "Whisper small")
            browser.find_element(By.ID, "redo-dialog-do").click()
            # Being made: said by the page's one bar, the step and what makes it, its card silent (D92, #938).
            bar = ("const m = document.getElementById('making'); return m && m.getClientRects().length"
                   " ? m.querySelector('.task').textContent : ''")
            making_ = wait_for(browser, lambda b: "Transcription en cours" in b.execute_script(bar), 3)
            shot(browser, "7-transcript-making")
            check("while it is made, the page's card says so, never by which model (D92, D153, D232)",
                  making_ and "whisper" not in browser.execute_script(bar).lower()
                  and not browser.find_elements(By.ID, "transcript-again"), browser.execute_script(bar))
            browser.execute_script("window.__TAURI__.core.invoke('transcript_redo', {name: '2026-10-18_11-00', model: arguments[0]})", paths[0])
            lined = lambda b: b.execute_async_script("window.__TAURI__.core.invoke('makings').then(m => arguments[arguments.length - 1](m.transcripts_waiting))")
            queued = wait_for(browser, lambda b: lined(b) == ["2026-10-18_11-00"], 3)
            check("a Refaire… while one is made waits its turn, never refused", queued, lined(browser))
            (WORK / "slow-hearing").unlink()
            said_ = lambda: (asked / "transcript.jsonl").read_text() if (asked / "transcript.jsonl").exists() else ""
            turned = wait_for(browser, lambda b: "Refait avec ggml-large" in said_() and (show_tab(b, "transcript"), "Refait avec ggml-large" in b.find_element(By.ID, "meeting").text)[1]
                              and b.execute_script(TAB_OF, "transcript-state") is None and not b.find_element(By.ID, "transcript-state").is_displayed(), 15)
            check("then made in its turn, and the card shows it by itself", turned, (said_(), heard_state(browser)))
        own_model.unlink(missing_ok=True)

    with section("P. freeing space: the audio alone or the whole meeting, the heaviest first, to the trash"):
        roomy = WORK / "roomy"
        now = dt.datetime.now().astimezone()
        session(roomy / "light", now - dt.timedelta(days=40), 10, {"local.wav": 1_000_000, "transcript.jsonl": 100})
        session(roomy / "heavy", now - dt.timedelta(days=2), 60, {"local.wav": 5_000_000, "derived/local.wav": 1_000_000, "transcript.jsonl": 100})
        session(roomy / "old", now - dt.timedelta(days=60), 30, {"local.wav": 3_000_000, "minutes.md": 50})
        with Window(roomy, "fr_FR.UTF-8") as browser:
            offered = browser.find_element(By.ID, "free-link").get_attribute("aria-label")
            check("the weights offer to free space", offered == "Faire de la place", offered)
            browser.find_element(By.ID, "free-link").click()
            wait_for(browser, lambda b: b.find_elements(By.ID, "free-do"))
            shot(browser, "3-free")
            weighs = [w.text for w in browser.find_elements(By.CSS_SELECTOR, "#free .weighs")]
            check("the heaviest first, by their audio", weighs == ["6 Mo", "3 Mo", "1 Mo"], weighs)
            check("nothing is freed before a choice", not browser.find_element(By.ID, "free-do").is_enabled())
            browser.find_element(By.ID, "free-older").click()
            check("the page drawn again, the focus stays where the keyboard left it", browser.execute_script("return document.activeElement.id") == "free-older")
            browser.find_element(By.CSS_SELECTOR, "#free .freeable input[value=heavy]").click()
            browser.find_element(By.CSS_SELECTOR, "#free .freeable input[value=heavy]").click()
            check("on a meeting's box too", browser.execute_script("return document.activeElement.value") == "heavy", browser.execute_script("return document.activeElement.outerHTML"))
            ticked = browser.execute_script("return [...document.querySelectorAll('#free .freeable input:checked')].map(i => i.value)")
            check("those older than 30 days are ticked at once", sorted(ticked) == ["light", "old"], ticked)
            said = browser.find_element(By.CSS_SELECTOR, "#free .free-total").text
            check("what will be freed is said before anything is done", "2 réunions" in said and "corbeille" in said, said)
            browser.find_element(By.ID, "free-do").click()
            gone = wait_for(browser, lambda b: not (roomy / "old" / "local.wav").exists() and not (roomy / "light" / "local.wav").exists(), 10)
            trash = WORK / "data" / "Trash" / "files"
            check(
                "their audio alone goes to the trash; transcript and minutes stay",
                gone and (roomy / "light" / "transcript.jsonl").exists() and (roomy / "old" / "minutes.md").exists()
                and (roomy / "heavy" / "local.wav").exists() and len(list(trash.glob("local.wav*"))) >= 2,
                sorted(p.name for p in trash.glob("*")),
            )
            # The whole meeting: its folder, to the trash.
            # The page is drawn again after each gesture: each is found afresh.
            time.sleep(1)
            browser.execute_script("document.querySelector('#free input[name=free-what][value=true]').click()")
            wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#free .freeable input[value=heavy]"))
            browser.execute_script("document.querySelector('#free .freeable input[value=heavy]').click()")
            button = browser.find_element(By.ID, "free-do")
            check("the whole meeting is said as such", button.text == "Mettre les réunions à la corbeille", button.text)
            button.click()
            whole = wait_for(browser, lambda b: not (roomy / "heavy").exists(), 10)
            check("the whole meeting's folder goes to the trash", whole and (trash / "heavy").is_dir(), sorted(p.name for p in trash.glob("*")))
            browser.execute_script("location.hash = '#/'")
            listed = wait_for(browser, lambda b: len(b.find_elements(By.CSS_SELECTOR, "#groups .session")) == 2, 5)
            check("a meeting whose audio was freed is still listed; the whole one is not", listed)

    with section("Q. the recording bar (D35, D90): opened first, at rest, 440 × 48; recording in it; back to rest at the stop; one window at a time"):
        taping = WORK / "taping"
        taping.mkdir()
        with (window := Window(taping, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n', small=True)) as browser:
            small = browser.current_window_handle
            start = browser.find_element(By.ID, "small-record")
            check("opened from the menu the first time, the bar, at rest, alone", start.get_attribute("aria-label") == "Démarrer un enregistrement" and browser.window_handles == [small], (start.get_attribute("aria-label"), browser.window_handles))
            check("the recording's gesture has the focus", browser.execute_script("return document.activeElement.id") == "small-record")
            # The bar as the decider's boards draw it (D90): one row, its buttons icons alone, 32 px, each
            # named by its words — its tooltip too, the shortcut beside ● when the desktop granted one.
            row = ("const shown = (q) => [...document.querySelectorAll(q)].filter(b => b.getClientRects().length);"
                   "return {size: [" + BAR_W + ", " + BAR_H + "], row: document.querySelector('#small .bar-row').getBoundingClientRect().height,"
                   " mark: shown('#small .handle svg.mark').length, buttons: shown('#small .bar-row button').map(b => [b.id, b.getBoundingClientRect().height, b.getBoundingClientRect().width, b.textContent.trim(), b.getAttribute('aria-label'), b.title]),"
                   " gone: shown('#small .last, #small-keys, #small .none').length, scroll: [document.scrollingElement.scrollHeight, document.scrollingElement.clientHeight]}")
            rest = wait_for(browser, lambda b: b.execute_script(row)["size"] == [440, 48], 5)
            got = browser.execute_script(row)
            check("at rest the bar is 440 × 48: one row, the mark as its handle, nothing to scroll", rest and got["row"] == 48 and got["mark"] == 1 and got["scroll"][0] <= got["scroll"][1], got)
            check("●, « Plus d’options », the whole window and « Masquer la barre », each 32 px, an icon alone named by its words, its tooltip the same",
                  [b[0] for b in got["buttons"]] == ["small-record", "small-more", "small-full", "small-hide"] and all(b[1] == b[2] == 32 and b[3] == "" and b[4] and b[5].startswith(b[4]) for b in got["buttons"])
                  and got["buttons"][2][4] == "Ouvrir la fenêtre complète", got["buttons"])
            keys = browser.execute_script("return window.__TAURI__.core.invoke('header')")["shortcut"]
            check("●'s tooltip: « Démarrer un enregistrement », the shortcut beside when granted", got["buttons"][0][5] == (f"Démarrer un enregistrement ({keys})" if keys else "Démarrer un enregistrement"), [got["buttons"][0][5], keys])
            check("the last meeting and the shortcut's line are no longer in it (D90)", got["gone"] == 0, got)
            reached = []
            for _ in range(5):
                browser.switch_to.active_element.send_keys(Keys.TAB)
                reached.append(browser.execute_script("return document.activeElement.id"))
            check("Tab reaches each of its controls — the context's field too (D91) —, then comes back round",
                  reached == ["small-more", "small-full", "small-hide", "small-next-context", "small-record"], reached)
            shot(browser, "6-small-rest")
            start.click()
            wait_for(browser, lambda b: b.find_elements(By.ID, "small-stop"))
            time.sleep(1.5)
            check("Démarrer un enregistrement records in the same window", browser.window_handles == [small], browser.window_handles)
            live = (TOKEN_COLOUR + "const s = document.getElementById('small-stop'); const d = document.querySelector('#small .handle .dot'); const t = document.querySelector('#small .bar-row .time');"
                    "return {stop: [s.getBoundingClientRect().height, s.getBoundingClientRect().width, s.textContent.trim(), s.getAttribute('aria-label'), s.closest('.bar-row') !== null],"
                    " dot: [getComputedStyle(d).fill === token('--color-record'), d.getAttribute('r')], time: [t.getClientRects().length, getComputedStyle(t).fontVariantNumeric], record: document.getElementById('small-record').getClientRects().length,"
                    " scroll: [document.scrollingElement.scrollHeight, document.scrollingElement.clientHeight], width: " + BAR_W + "}")
            got = browser.execute_script(live)
            check("recording: ■ in the row, 32 px, an icon named « Arrêter l’enregistrement »; ● gone", got["stop"] == [32, 32, "", "Arrêter l’enregistrement", True] and got["record"] == 0, got)
            check("the handle's dot red — the recording's red, « Arrêter » in the accent (D230) — and larger; the time in the row, in tabular figures", got["dot"] == [True, "2.2"] and got["time"] == [1, "tabular-nums"], got)
            check("as at rest, 440 × 48: the row alone, its meters in it (D90)", wait_for(browser, lambda b: b.execute_script("return [" + BAR_W + ", " + BAR_H + "]") == [440, 48], 3), browser.execute_script("return [" + BAR_W + ", " + BAR_H + "]"))
            shot(browser, "6-small")
            fits = browser.execute_script("const e = document.scrollingElement; return [e.scrollHeight, e.clientHeight];")
            check("it holds in its window, nothing to scroll", fits[0] <= fits[1], fits)
            trace = lambda b, id: b.execute_script("return [...document.getElementById(arguments[0]).children].map((i) => parseFloat(i.style.height))", id)
            moving = {tuple(trace(browser, "level-me")) for _ in range(6) if time.sleep(0.15) is None}
            clock = browser.find_element(By.CSS_SELECTOR, "#small .time").text
            check("it shows the time recorded and the levels, moving as sound comes", clock.startswith("00:00:0") and clock != "00:00:00" and len(moving) > 1, (clock, moving))
            check("the meeting's level too", trace(browser, "level-others")[-1] == 50, trace(browser, "level-others"))
            # « B · Trace » (#1179): a bar a reading, the newest at the right, the ones before moved left — never redrawn otherwise.
            before = trace(browser, "level-me")
            wait_for(browser, lambda b: trace(b, "level-me") != before, 2)
            after = trace(browser, "level-me")
            check("the trace moves left a bar a reading, the newest at the right (#1179)",
                  len(after) == len(before) == 40 and any(after[:-k] == before[k:] for k in (1, 2, 3)), [before, after])
            # Each side's colour as board 5 draws it: here in the accent, the meeting in green.
            colours = browser.execute_script(
                TOKEN_COLOUR + "return [getComputedStyle(document.querySelector('#level-me > i')).backgroundColor === token('--accent'), getComputedStyle(document.querySelector('#level-others > i')).backgroundColor === token('--ok')]")
            check("your level in the accent, the meeting's in green (board 5)", colours == [True, True], colours)
            # What each side is recorded from, named under its level, and followed (D33).
            # Read from the page: WebKitWebDriver leaves this line out of an element's text, though drawn (shot 6-small-devices).
            named = lambda b: tuple(b.execute_script("return ['device-me', 'device-others'].map(id => document.getElementById(id).textContent)"))
            check("it names the microphone and the output recorded", named(browser) == ("Mic", "Speaker"), named(browser))
            (taping / "move").touch()
            moved = wait_for(browser, lambda b: named(b) == ("AirPods Pro", "Speaker"), 1.5)
            (taping / "lose").touch()
            lost = wait_for(browser, lambda b: named(b) == ("AirPods Pro", ""), 1.5)
            check("a device changed is named within a second; a side with none names none", moved and lost, named(browser))
            shot(browser, "6-small-devices")
            check("nothing follows the stop here: the small window does not say the transcript writes itself", not browser.find_element(By.ID, "small-note").is_displayed())
            browser.find_element(By.ID, "small-stop").click()
            rest = wait_for(browser, lambda b: b.find_elements(By.ID, "small-record") and b.find_element(By.ID, "small-record").is_displayed(), 5)
            stopped = '"stopped"' in (taping / "2026-10-18_12-00" / "session.json").read_text()
            check("■ stops the recording, and the bar comes back to rest — it does not close", rest and stopped and browser.window_handles == [small], browser.window_handles)
            back = wait_for(browser, lambda b: b.execute_script(row)["size"] == [440, 48], 5)
            check("at rest again, 440 × 48, the handle's dot back", back and browser.execute_script("return document.querySelector('#small .handle .dot').getAttribute('r')") == "1.6", browser.execute_script(row))
            shot(browser, "6-small-after")
            try:
                browser.find_element(By.ID, "small-full").click()
            except NoSuchWindowException:
                pass  # the small window goes with the click, sometimes before the driver has answered it
            full = wait_for(browser, lambda b: len(b.window_handles) == 1 and b.window_handles != [small], 5)
            check("Ouvrir la fenêtre complète replaces the small one: one window", full, browser.window_handles)
            browser.switch_to.window(browser.window_handles[0])
            wait_for(browser, lambda b: b.execute_script("return (document.getElementById('settings-link').getAttribute('aria-label') || '') !== ''"))
            check("the full window left is the one kept in the settings", 'window = "full"' in window.file.read_text(), window.file.read_text())
            back = browser.find_element(By.ID, "small-link")
            check("at rest too, the full window offers the small one", back.is_displayed() and back.get_attribute("aria-label") == "Barre d’enregistrement", back.get_attribute("aria-label"))
            main = browser.current_window_handle
            back.click()
            smaller = wait_for(browser, lambda b: len(b.window_handles) == 2, 5)
            browser.switch_to.window([h for h in browser.window_handles if h != main][0])
            shown = wait_for(browser, lambda b: b.find_elements(By.ID, "small-record"), 5)
            browser.switch_to.window(main)
            hidden = browser.execute_script("return document.visibilityState")
            check("Petite fenêtre replaces the full one, hidden behind it", smaller and shown and hidden == "hidden", (browser.window_handles, hidden))
            check("the small window left is the one kept in the settings", 'window = "small"' in window.file.read_text(), window.file.read_text())
        taping_en = WORK / "taping-en"
        taping_en.mkdir()
        with Window(taping_en, "en_GB.UTF-8", "reminder = false\n") as browser:
            main = browser.current_window_handle
            browser.find_element(By.ID, "record").click()
            wait_for(browser, lambda b: b.find_element(By.ID, "record").get_attribute("class").find("live") >= 0, 5)
            check("a recording started from the full window opens no other window", browser.window_handles == [main], browser.window_handles)
            browser.find_element(By.ID, "small-link").click()
            wait_for(browser, lambda b: len(b.window_handles) == 2, 5)
            browser.switch_to.window([h for h in browser.window_handles if h != main][0])
            wait_for(browser, lambda b: b.find_elements(By.ID, "small-stop"))
            time.sleep(1)
            fits = browser.execute_script("const e = document.scrollingElement; return [e.scrollHeight, e.clientHeight];")
            said = browser.execute_script("return document.querySelector('#small .meter .track').getAttribute('aria-label')")
            check("in English too, it holds in its window", said == "Your microphone" and fits[0] <= fits[1], (said, fits))
            starts = browser.execute_script("return [...document.querySelectorAll('#small .track')].map(t => t.getBoundingClientRect().left)")
            check("the two meters start at the same place", len(starts) == 2 and starts[0] == starts[1], starts)
            press(browser, "small-more")
            note = browser.find_element(By.ID, "small-note")
            check("the transcript follows the stop: the bar's options say so", wait_for(browser, lambda b: note.is_displayed(), 3) and "transcript" in note.text, note.text)
            browser.find_element(By.ID, "small-stop").click()
            rest = wait_for(browser, lambda b: b.find_elements(By.ID, "small-record") and b.find_element(By.ID, "small-record").is_displayed(), 5)
            check("opened from the full window during a recording, it too comes back to rest, in English", rest and browser.find_element(By.ID, "small-record").get_attribute("aria-label") == "Start recording")
            # Its transcript follows the stop: the bar at rest is its row of 48 and D92's one line alone under it, saying
            # that meeting (#939), as context_before_start reads it.
            rest_alone = ("const lines = [...document.querySelectorAll('#small .bar-lines > *')].filter(e => e.id !== 'small-last' && e.getClientRects().length);"
                          " const p = document.getElementById('small'), l = document.getElementById('small-last');"
                          " return " + BAR_W + " === 440 && lines.length === 0 && Math.round(document.querySelector('#small .bar-row').getBoundingClientRect().height) === 48"
                          " && Math.abs(" + BAR_H + " - Math.ceil(p.getBoundingClientRect().height)) <= 1 && (l.hidden || l.getBoundingClientRect().height <= 20)")
            back = wait_for(browser, lambda b: b.execute_script(rest_alone), 5)
            check("at rest, in English, 440 wide again: its row of 48, and D92's one line alone under it (#939)", back,
                  browser.execute_script("return [" + BAR_W + ", " + BAR_H + ", document.getElementById('small-last')?.textContent]"))

    with section("I. the window, in English; and a folder with no session"):
        empty = WORK / "empty"
        empty.mkdir()
        with Window(empty, "en_GB.UTF-8") as browser:
            said = [browser.find_element(By.ID, i).text for i in ("none", "empty-folder")]
            check("an empty folder is said on a line of its own, the meetings staying on this computer, no path (#775, D150)", said == ["No meeting yet.", "Your meetings stay on this computer."], said)
            # Unreadable, said in English from the home too (#1304), then read again once given back.
            empty.chmod(0)
            try:
                browser.execute_script("window.dispatchEvent(new Event('focus'))")
                none = lambda b: b.find_element(By.ID, "none").text  # noqa: E731
                unread = wait_for(browser, lambda b: none(b) == "Can’t read the meetings in Home folder / empty.", 10)
                check("an unreadable folder is said, in English, from the home (#1304)", unread, none(browser))
            finally:
                empty.chmod(0o755)
            browser.execute_script("window.dispatchEvent(new Event('focus'))")
            wait_for(browser, lambda b: b.find_element(By.ID, "none").text == "No meeting yet.", 10)
            check("the sidebar is named in English", browser.find_element(By.ID, "sidebar").get_attribute("aria-label") == "Meetings")
            lang = browser.execute_script("return document.documentElement.lang")
            check("the page says it is in English", lang == "en", lang)
            sections = browser.find_element(By.TAG_NAME, "nav").get_attribute("aria-label")
            check("its sections are named in English for a screen reader", sections == "Navigation", sections)
            check("no weight is shown for nothing", not browser.find_element(By.ID, "weight").is_displayed())
            # One meeting is one, not "1 meetings".
            session(empty / "one", now - dt.timedelta(hours=2), 10, {"local.wav": 3000})
            browser.execute_script("window.dispatchEvent(new Event('focus'))")
            wait_for(browser, lambda b: b.find_element(By.ID, "weight").is_displayed())
            one = browser.find_element(By.ID, "taken").text
            check("one meeting is said in the singular", one == "1 meeting", one)
            # A failure of the page's own, thrown and rejected: logged by the shell (declared in the
            # manifest), its kind and where — never its sentence.
            browser.execute_script(
                "class ScenarioI extends Error { name = 'ScenarioI' }"
                " setTimeout(() => { throw new ScenarioI('Réunion avec Paul-Scenario') });"
                " setTimeout(() => Promise.reject(new ScenarioI('Réunion avec Paul-Scenario')))")
            logs = WORK / "state" / "kitokey" / "logs"
            logged = lambda: "".join(p.read_text() for p in logs.glob("shell.*.jsonl")).count('"shell.page_failed"')
            wait_for(browser, lambda b: logged() >= 2, 10)
            text = "".join(p.read_text() for p in logs.glob("shell.*.jsonl"))
            check("the page's failures reach the log, never their sentence", logged() >= 2 and "Paul-Scenario" not in text)
            # What the notification plugin's own script asks at each page's start is answered: refused,
            # it failed every page, a rejection nobody catches.
            asked = browser.execute_async_script(
                "const done = arguments[arguments.length - 1];"
                " window.__TAURI_INTERNALS__.invoke('plugin:notification|is_permission_granted')"
                ".then(() => done('answered'), (why) => done('refused: ' + why))")
            check("the notification plugin's question at a page's start is answered", asked == "answered", asked)

    with section("R. a meeting listened to, its words following (D26) — played to the run's own output, nothing reaches the speakers"):
        kept = remembered()
        listening = WORK / "listening"
        played = listening / "2026-10-19_10-00"
        session(played, now - dt.timedelta(hours=1), 0.1, {})
        record = json.loads((played / "session.json").read_text())
        record["tracks"] = {"local": {"device": "Mic"}, "remote": {"device": "Speaker"}}
        (played / "session.json").write_text(json.dumps(record))
        for name, hertz in (("local", 440), ("remote", 880)):
            with wave.open(str(played / f"{name}.wav"), "wb") as made:
                made.setnchannels(2)
                made.setsampwidth(3)
                made.setframerate(48000)
                frames = bytearray()
                for n in range(48000 * 6):
                    sample = int(0.2 * 8388607 * math.sin(2 * math.pi * hertz * n / 48000))
                    frames += struct.pack("<i", sample)[:3] * 2
                made.writeframes(bytes(frames))
        # The remote track's frame 0 is a second and a half into the session: it ends after the local one.
        (played / "clock.jsonl").write_text('{"track":"local","sample":0,"at":0.0}\n{"track":"remote","sample":0,"at":1.5}\n')
        heard = [(0.4, "local", "Bonjour à tous."), (2.5, "remote", "Bonjour, je vous entends."), (4.2, "local", "Commençons.")]
        (played / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":"fr","context":null}\n'
            + "".join(json.dumps({"type": "segment", "speaker": "me" if track == "local" else "others", "track": track, "voice": None,
                                  "start": start, "end": start + 1.5, "text": text}, ensure_ascii=False) + "\n" for start, track, text in heard)
            + '{"type":"complete","duration":6.0}\n'
        )
        freed = listening / "2026-10-19_09-00"
        session(freed, now - dt.timedelta(hours=2), 0.1, {})
        shutil.copy(played / "transcript.jsonl", freed / "transcript.jsonl")
        # Audio there, and no track this version plays: not said freed.
        unplayable = listening / "2026-10-19_08-00"
        session(unplayable, now - dt.timedelta(hours=3), 0.1, {"local.wav": 4000})
        shutil.copy(played / "transcript.jsonl", unplayable / "transcript.jsonl")
        # A meeting of two minutes, one track of silence: more than a player reads ahead of itself.
        long = listening / "2026-10-19_06-00"
        session(long, now - dt.timedelta(hours=5), 2, {})
        record = json.loads((long / "session.json").read_text())
        record["tracks"] = {"local": {"device": "Mic"}}
        (long / "session.json").write_text(json.dumps(record))
        with wave.open(str(long / "local.wav"), "wb") as made:
            made.setnchannels(1)
            made.setsampwidth(2)
            made.setframerate(48000)
            made.writeframes(bytes(2 * 48000 * 120))
        (long / "clock.jsonl").write_text('{"track":"local","sample":0,"at":0.0}\n')
        shutil.copy(played / "transcript.jsonl", long / "transcript.jsonl")
        # Tracks a WAV header names, in a form no player reads: listed, and refused by the window.
        unreadable = listening / "2026-10-19_07-00"
        session(unreadable, now - dt.timedelta(hours=4), 0.1, {})
        record = json.loads((unreadable / "session.json").read_text())
        record["tracks"] = {"local": {"device": "Mic"}}
        (unreadable / "session.json").write_text(json.dumps(record))
        noise = bytes(range(256)) * 16
        fmt = struct.pack("<HHIIHH", 0x9999, 2, 48000, 48000 * 6, 6, 24)
        (unreadable / "local.wav").write_bytes(b"RIFF" + struct.pack("<I", 4 + 24 + 8 + len(noise)) + b"WAVE"
                                               + b"fmt " + struct.pack("<I", len(fmt)) + fmt + b"data" + struct.pack("<I", len(noise)) + noise)
        (unreadable / "clock.jsonl").write_text('{"track":"local","sample":0,"at":0.0}\n')
        shutil.copy(played / "transcript.jsonl", unreadable / "transcript.jsonl")
        with (window := Window(listening, "fr_FR.UTF-8")) as browser:
            browser.execute_script("location.hash = '#/meeting/2026-10-19_10-00'")
            ready = wait_for(browser, lambda b: b.find_elements(By.ID, "play") and len(b.execute_script("return document.querySelectorAll('audio.track')")) == 1, 10)
            check("a meeting with its audio has a player: its tracks as one sound (ADR-0009)", ready)
            # The session's time is the one sound's, while it plays.
            at = lambda b: b.execute_script("const a = document.querySelector('audio.track'); return a && !a.paused ? a.currentTime : 0")
            playing = lambda b: b.execute_script("const a = document.querySelector('audio.track'); return !!a && !a.paused")
            # As long as the last track ends: the remote one, 1.5 s in, for 6 s.
            lasts = wait_for(browser, lambda b: b.execute_script("return document.querySelector('audio.track')?.duration || 0") > 0, 10)
            length = browser.execute_script("return document.querySelector('audio.track').duration || 0")
            check("the sound lasts to the end of the last track", lasts and abs(length - 7.5) < 0.05, length)
            # The lines below the window's edge, the page at its top: playing moves nothing (the decider, 2026-10-24).
            browser.execute_script("document.querySelector('#meeting .columns').style.marginTop = '2000px'; window.scrollTo(0, 0)")
            press(browser, "play")
            moving = wait_for(browser, lambda b: at(b) > 1.9, 10)
            check("Écouter plays the meeting", moving and playing(browser))
            marked = wait_for(browser, lambda b: b.execute_script("return document.querySelector('.lines li.now')?.dataset.start") == "0.4", 5)
            check("the line being said is marked", marked, browser.execute_script("return document.querySelector('.lines li.now')?.textContent"))
            still = browser.execute_script("return [window.scrollY, document.querySelector('.lines li.now').getBoundingClientRect().top > window.innerHeight]")
            check("the page stays where the user left it: the line marked is not brought into view", still == [0, True], still)
            browser.execute_script("document.querySelector('#meeting .columns').style.marginTop = ''")
            shot(browser, "10-playing")
            lasting = browser.find_element(By.CSS_SELECTOR, "#meeting .length").text
            check("a meeting under a minute says its seconds (#312)", lasting == "6 s", lasting)
            browser.find_element(By.ID, "search").send_keys(" ")
            check("a space typed in a field is the field's", not browser.execute_script("return document.querySelector('audio.track').paused"))
            show_tab(browser, "transcript")
            browser.find_elements(By.CSS_SELECTOR, ".lines li")[2].click()
            jumped = wait_for(browser, lambda b: abs(at(b) - 4.2) < 0.6
                              and b.execute_script("return document.querySelector('.lines li.now')?.dataset.start") == "4.2", 5)
            check("a click on a line plays from it, and marks it", jumped, at(browser))
            # The sound's events from the seek to the pause, with their times, for the space bar's got (#716).
            browser.execute_script("const a = document.querySelector('audio.track'); const t0 = performance.now(); window.__heard = [];"
                                   "for (const e of ['seeking', 'seeked', 'waiting', 'playing', 'pause', 'ended']) a.addEventListener(e, () =>"
                                   " window.__heard.push([Math.round(performance.now() - t0), e, +a.currentTime.toFixed(2), a.readyState]))")
            width = browser.execute_script("return document.querySelector('.drawing').getBoundingClientRect().width")
            ActionChains(browser).move_to_element_with_offset(browser.find_element(By.CSS_SELECTOR, ".drawing"), int(-width / 2 + width * 0.4), 0).click().perform()
            sought = wait_for(browser, lambda b: abs(at(b) - 2.4) < 0.6, 5)
            check("a click on who spoke moves the playback there", sought, at(browser))
            # Space for a meeting playing, its seek over — not one still under way (#710's verifier):
            # its « seeked » said, the sound not seeking nor paused, then the pause it gives waited for.
            # Never readyState: WebKitGTK may leave it under 3 while it plays on (#716). Never the time
            # moving either: the run's null sink may hold it still after a seek while the sound says
            # « playing », and the space bar must pause that sound too (#1567).
            settled = wait_for(browser, lambda b: b.execute_script(
                "const a = document.querySelector('audio.track');"
                " return !a.seeking && !a.paused && window.__heard.some(([, e]) => e === 'seeked')"), 5)
            browser.execute_script("window.__paused = false; document.querySelector('audio.track')"
                                   ".addEventListener('pause', () => (window.__paused = true), {once: true})")
            browser.find_element(By.TAG_NAME, "body").send_keys(Keys.SPACE)
            # A sound that ran to its end is paused too, and says « pause »: that is no space bar (#1568's mutant passed so).
            paused = wait_for(browser, lambda b: b.execute_script(
                "return window.__paused && [...document.querySelectorAll('audio.track')].every(a => a.paused && !a.ended)"
                " && document.getElementById('play').getAttribute('aria-label') === 'Écouter'"), 5)
            got = (settled, browser.find_element(By.ID, "play").get_attribute("aria-label"), browser.execute_script("return window.__heard"))
            check("the space bar pauses", settled and paused, got)
            # Pause clicked with the mouse, held as a hand holds it: playing, the button's words are
            # read ten times a second, and a press on words written again is no click in WebKitGTK.
            browser.find_element(By.TAG_NAME, "body").send_keys(Keys.SPACE)
            wait_for(browser, playing, 5)
            ActionChains(browser).move_to_element(browser.find_element(By.ID, "play")).click_and_hold().pause(0.3).release().perform()
            paused = wait_for(browser, lambda b: not playing(b), 3)
            check("Pause clicked with the mouse, held 0.3 s, pauses", paused and browser.find_element(By.ID, "play").get_attribute("aria-label") == "Écouter",
                  browser.find_element(By.ID, "play").get_attribute("aria-label"))
            # By the keyboard alone: the drawing is a slider, a line plays from it on Enter.
            drawing = browser.find_element(By.CSS_SELECTOR, ".drawing")
            slider = lambda b: b.find_element(By.CSS_SELECTOR, ".drawing").get_attribute("aria-valuenow")
            drawing.send_keys(Keys.HOME)
            drawing.send_keys(Keys.ARROW_RIGHT)
            moved = wait_for(browser, lambda b: slider(b) == "5", 5)
            check("the arrows move the playback on the drawing, a slider", moved and drawing.get_attribute("role") == "slider"
                  and drawing.get_attribute("tabindex") == "0", slider(browser))
            drawing.send_keys(Keys.ARROW_LEFT)
            back = wait_for(browser, lambda b: slider(b) == "0", 5)
            # To the end of the sound — 7.5 s, past the session's 6 — a tenth before it.
            maximum = lambda b: float(b.find_element(By.CSS_SELECTOR, ".drawing").get_attribute("aria-valuemax"))
            drawing.send_keys(Keys.END)
            ended_at = wait_for(browser, lambda b: abs(float(slider(b)) - 7.4) < 0.05, 5)
            check("back, and to the end of the sound", back and ended_at and maximum(browser) == 7.5, (slider(browser), maximum(browser)))
            drawing.send_keys(Keys.PAGE_DOWN)
            down = wait_for(browser, lambda b: slider(b) == "0", 5)
            drawing.send_keys(Keys.ARROW_UP)
            up = wait_for(browser, lambda b: slider(b) == "5", 5)
            drawing.send_keys(Keys.ARROW_DOWN)
            check("up and down, page up and page down, as a slider's keys", down and up and wait_for(browser, lambda b: slider(b) == "0", 5), slider(browser))
            stops = lambda b: b.execute_script("return [...document.querySelectorAll('.lines li')].map(li => li.querySelector('.at')?.tabIndex)")
            # The line clicked last is the one in Tab's order.
            check("one line in the order of Tab, the one clicked last", stops(browser) == [-1, -1, 0], stops(browser))
            # Each line's time the button that plays it, the line itself none (#1409: no button around buttons).
            first = browser.find_elements(By.CSS_SELECTOR, ".lines li .at")[0]
            first.send_keys(Keys.ARROW_DOWN)
            line = browser.find_elements(By.CSS_SELECTOR, ".lines li .at")[1]
            focused = browser.execute_script("return document.activeElement === arguments[0]", line)
            check("the arrow moves the line in the order of Tab", stops(browser) == [-1, 0, -1], stops(browser))
            line.send_keys(Keys.ENTER)
            entered = wait_for(browser, lambda b: abs(at(b) - 2.5) < 0.6, 5)
            check("down to a line, Enter on its time plays from it", focused and entered and line.tag_name == "button"
                  and browser.execute_script("return document.querySelector('.lines li').getAttribute('role')") is None, at(browser))
            # A search that hides that line: the first line shown takes its place in Tab's order.
            browser.find_element(By.ID, "search").send_keys("Commençons")
            sought = wait_for(browser, lambda b: stops(b) == [-1, -1, 0], 5)
            check("a search hiding the line in Tab's order gives the first shown its place", sought, stops(browser))
            browser.find_element(By.ID, "search").send_keys(Keys.CONTROL, "a")
            browser.find_element(By.ID, "search").send_keys(Keys.DELETE)
            # Space held down: the first press alone counts.
            browser.execute_script("document.body.dispatchEvent(new KeyboardEvent('keydown', {key: ' ', repeat: true, bubbles: true}))")
            check("Space held does not toggle again", not browser.execute_script("return document.querySelector('audio.track').paused"))
            # The page drawn again while it plays: the same player goes on.
            drawn_before = browser.find_element(By.CSS_SELECTOR, ".drawing")
            browser.execute_script("window.dispatchEvent(new Event('focus'))")
            try:
                WebDriverWait(browser, 5).until(staleness_of(drawn_before))
            except TimeoutException:
                check("the page is drawn again", False)
            count = browser.execute_script("return document.querySelectorAll('audio.track').length")
            check("drawn again, it plays on", count == 1 and playing(browser) and at(browser) > 2.5, (count, at(browser)))
            # From the start, through the end of the shorter track, to the end of the last.
            press(browser, "play")
            wait_for(browser, lambda b: browser.find_element(By.ID, "play").get_attribute("aria-label") == "Écouter", 5)
            browser.find_element(By.CSS_SELECTOR, ".drawing").send_keys(Keys.HOME)
            press(browser, "play")
            past = wait_for(browser, lambda b: at(b) > 6.3, 12)
            check("from the start, past the end of the shorter track, it plays on", past and playing(browser), at(browser))
            ended = wait_for(browser, lambda b: browser.find_element(By.ID, "play").get_attribute("aria-label") == "Écouter", 5)
            check("at the end of the last, the meeting stops", ended and not playing(browser))
            press(browser, "play")
            anew = wait_for(browser, lambda b: 0 < at(b) < 1.4, 5)
            check("played again, it starts over", anew, at(browser))
            # Paused at once, the sound not yet loaded: no failure is said.
            browser.execute_script("location.hash = '#/settings'")
            wait_for(browser, lambda b: b.find_element(By.ID, "settings").is_displayed(), 10)
            browser.execute_script("location.hash = '#/meeting/2026-10-19_10-00'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "play") and b.find_element(By.ID, "meeting").is_displayed()
                     and b.execute_script("return document.getElementById('meeting').dataset.name") == "2026-10-19_10-00", 10)
            browser.execute_script("document.getElementById('play').click(); document.getElementById('play').click()")
            time.sleep(1)
            check("a play paused at once is no failure", not browser.find_element(By.ID, "not-played").text and not playing(browser))
            # Its audio freed while it plays: it stops, and says so.
            for name in ("local", "remote"):
                (played / f"{name}.wav").rename(listening / f"aside-{name}.wav")
            browser.execute_script("window.dispatchEvent(new Event('focus'))")
            freed = wait_for(browser, lambda b: not b.execute_script("return document.querySelectorAll('audio.track').length")
                             and b.find_elements(By.ID, "no-player"), 10)
            check("its audio freed while it plays, it stops", freed)
            for name in ("local", "remote"):
                (listening / f"aside-{name}.wav").rename(played / f"{name}.wav")
            browser.execute_script("location.hash = '#/'")
            wait_for(browser, lambda b: b.find_element(By.ID, "list").is_displayed(), 10)
            browser.execute_script("location.hash = '#/meeting/2026-10-19_10-00'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "play") and b.find_element(By.ID, "meeting").is_displayed()
                     and b.execute_script("return document.getElementById('meeting').dataset.name") == "2026-10-19_10-00", 10)
            press(browser, "play")
            wait_for(browser, lambda b: at(b) > 0.3, 5)
            heard = played_to(window)
            check("its sound goes to the run's own output, never the speakers", bool(QUIET) and heard == {QUIET}, heard)
            # The list beside it, the meeting still shown, plays on (D61); the list alone, under 840 px, stops it.
            browser.set_window_size(420, 400)
            wait_for(browser, lambda b: b.execute_script("return matchMedia('(max-width: 839px)').matches"), 5)
            browser.execute_script("location.hash = '#/'")
            stopped = wait_for(browser, lambda b: not b.execute_script("return document.querySelectorAll('audio.track').length"), 10)
            check("the list shown alone, nothing plays", stopped)
            browser.set_window_size(1100, 800)
            # Its sound refused by the server — its track gone since the page was drawn, then a part of
            # it asked for that the player had not read: said, never silence.
            browser.execute_script("location.hash = '#/meeting/2026-10-19_06-00'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "play") and b.execute_script("return document.querySelector('audio.track')?.duration || 0") > 0, 10)
            (long / "local.wav").rename(listening / "aside-long.wav")
            browser.find_element(By.CSS_SELECTOR, ".drawing").send_keys(Keys.END)
            press(browser, "play")
            said = wait_for(browser, lambda b: b.find_elements(By.ID, "not-played") and b.find_element(By.ID, "not-played").text, 10)
            check("a sound that cannot be played is said", said and "Lecture impossible ici" in browser.find_element(By.ID, "not-played").text)
            (listening / "aside-long.wav").rename(long / "local.wav")
            # A track in a form no player reads: no sound, and it is said not playable here.
            browser.execute_script("location.hash = '#/meeting/2026-10-19_07-00'")
            unread = wait_for(browser, lambda b: b.find_elements(By.ID, "no-player") and "ne peut pas être lu dans Kitokey" in b.find_element(By.ID, "no-player").text, 10)
            check("a track no player reads is said not playable here", unread)
            # The page before stays drawn until the next one is: its sentence is waited for, read in
            # the page at once — an element found then read may be the page before's, drawn again.
            no_player = "return document.getElementById('no-player')?.innerText || ''"
            browser.execute_script("location.hash = '#/meeting/2026-10-19_09-00'")
            none = wait_for(browser, lambda b: "supprimé pour faire de la place" in b.execute_script(no_player), 10)
            check("a meeting whose audio was freed has no player, and says why",
                  none and not browser.find_elements(By.ID, "play")
                  and not browser.execute_script("return document.querySelectorAll('audio.track').length"),
                  browser.execute_script(no_player))
            browser.execute_script("location.hash = '#/meeting/2026-10-19_08-00'")
            there = wait_for(browser, lambda b: "ne peut pas être lu dans Kitokey" in b.execute_script(no_player), 10)
            check("a meeting whose audio is there but not playable is not said freed",
                  there and "supprimé pour faire de la place" not in browser.execute_script(no_player), browser.execute_script(no_player))
        # None remembered before the run, as on a desktop where Kitokey never played: none of the user's to keep.
        check("the volume the system remembers for the user's Kitokey is left as it was", kept is None or same_volume(remembered(), kept), [remembered(), kept])
        # main()'s own scenarios, H to R, timed as one (#862).
        print(f"    (main: {time.monotonic() - began:.1f} s)")
    model_offered(now)
    models_listed(now)
    list_refreshed(now)
    speech_offered(now)
    service_named(now)
    models_guided(now)
    transcription_guided(now)
    kitokey_llm_written(now)
    engines_ran_on(now)
    kitokey_llm_fetched(now)
    first_run(now)
    first_run_ready(now)
    first_run_screens(now)
    context_written(now)
    confidential_kept(now)
    meeting_language(now)
    transcript_corrected(now)
    corrections_gated(now)
    empty_pictured(now)
    lines_play_from_their_time(now)
    agreement_kept_drawn_again(now)
    press_on_the_page_left(now)
    context_gaps(now)
    two_panes(now)
    meeting_tabs(now)
    meeting_details(now)
    player_when_it_plays(now)
    player_drawn(now)
    page_said_once(now)
    sidebar_folded(now)
    app_language(now)
    confidential_every_way(now)
    meeting_told_once(now)
    minutes_copied(now)
    toasts_said(now)
    toast_kinds(now)
    nothing_silent(now)
    gestures_answer(now)
    window_looks(now)
    pages_seen(now)
    store_shots(now)
    actions_rows(now)
    dates_mentioned(now)
    keys_taught(now)
    keys_keep_place(now)
    palette_used(now)
    words_folded(now)
    found_by_what_was_said(now)
    titled_from_highlight(now)
    confidential_locked(now)
    bar_is_a_pill(now)
    announced(now)
    heard_checked(now)
    microphone_chosen(now)
    microphone_latest_answer(now)
    microphone_rollback(now)
    redo_choice_starts_nothing(now)
    redo_offers_the_services_models(now)
    models_on_the_page(now)
    unsaved_choice_kept(now)
    key_kept_to_its_host(now)
    settings_folded(now)
    destinations_kept(now)
    summary_sent(now)
    confidential_sent(now)
    example_tried(now)
    speakers_named(now)
    speakers_by_line(now)
    voices_number_asked(now)
    voices_on_the_lines(now)
    waveform_drawn(now)
    waveform_at_first_opening(now)
    settings_version(now)
    settings_narrow_without_model(now)
    appearance_chosen(now)
    focus_kept(now)
    settings_tabbed(now)
    focus_swept_fr(now)
    focus_swept_en(now)
    meeting_actions_bar(now)
    fetch_shown_in_place(now)
    text_size_kept(now)
    menus_answer_keys(now)
    meeting_icon_tooltips(now)
    channel_added_from_page(now)
    meeting_exported(now)
    redo_from_the_bar(now)
    meeting_trashed(now)
    sound_checked(now)
    ends_on_sigterm(now)
    bar_window(now)
    bar_opened(now)
    bar_offers_no_engine_nor_language(now)
    formats_redone(now)
    formats_managed(now)
    engine_cards_drawn(now)
    settings_engine_cards(now)
    fields_ringed(now)
    disclosures_alike(now)
    bar_after_stop(now)
    summaries_to_a_folder(now)
    axe_first_surfaces(now)
    gallery_shown(now)
    keys_first_surfaces(now)
    redo_says_what_is_wrong(now)
    redo_says_what_follows(now)
    previous_summary_back(now)
    versions_kept(now)
    versions_tidied(now)
    meta_line_a_chip(now)
    marks_coloured(now)
    ring_on_row(now)
    cloud_chip_left(now)
    previous_transcript_back(now)
    page_one_bar(now)
    steps_named(now)
    page_estimate(now)
    recording_found(now)
    recording_found_not_forgotten(now)
    context_before_start(now)
    own_models(now)
    cancelled_at_once(now)
    models_advanced(now)
    meeting_named(now)
    word_after_a_gap(now)
    minutes_checked(now)
    meeting_renamed(now)
    trial_over(now)
    trial_left(now)
    zoomed_with_keys(now)
    return 1 if FAILED else 0


if __name__ == "__main__":
    # A scenario that breaks off says where, on the output the evidence keeps: its error stream
    # is not kept, and a run that failed once must say why.
    try:
        sys.exit(main())
    except Exception:
        traceback.print_exc(file=sys.stdout)
        sys.exit(1)
