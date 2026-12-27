"""The window's end-to-end scenario: Kitokey started with `--window` by tauri-driver, the page
read as WebKitGTK shows it, over WebDriver. Sessions are made here; nothing is recorded.

    python3 scripts/e2e_window.py <kitokey-binary> <work-folder>

Prints one line per check, `ok` or `FAIL`, and exits 1 on any failure.
"""

from __future__ import annotations
import datetime as dt
import os
import sys
import time
import traceback
from pathlib import Path
from e2e.announcements import meeting_told_once, page_said_once, toast_kinds, toasts_said
from e2e.bar import announced, bar_after_stop, bar_is_a_pill, bar_opened, bar_window, recording_found, recording_found_not_forgotten
from e2e.bar_recording import bar_at_rest_then_recording
from e2e.calendar_details import calendar_and_details
from e2e.confidential import confidential_every_way, confidential_kept, confidential_locked, confidential_sent
from e2e.context import context_before_start, context_gaps, context_written
from e2e.downloads import cancelled_at_once, fetch_shown_in_place, models_on_the_page, own_models
from e2e.engines import engines_ran_on, kitokey_llm_fetched, kitokey_llm_written, models_advanced
from e2e.first_run import first_fetch_resumed, first_run_ready
from e2e.first_run_screens import first_run_screens
from e2e.focus import focus_kept, focus_swept_en, focus_swept_fr
from e2e.formats import formats_managed, formats_redone
from e2e.keys import gestures_answer, keys_first_surfaces, keys_keep_place, keys_taught, menus_answer_keys
from e2e.lifecycle import ends_on_sigterm
from e2e.listening import meeting_listened_to
from e2e.looks import axe_first_surfaces, empty_pictured, gallery_shown, pages_seen, window_looks
from e2e.meeting_actions import meeting_exported, meeting_named, meeting_renamed
from e2e.meeting_head import meeting_actions_bar, meeting_icon_tooltips, meta_line_a_chip
from e2e.meeting_page import channel_added_from_page, page_estimate, page_one_bar, steps_named
from e2e.meeting_panes import meeting_details, meeting_tabs, sidebar_folded, two_panes
from e2e.meeting_trashed import meeting_trashed
from e2e.meetings import left_tracks_kept, meetings_by_week, meetings_in_english, space_freed
from e2e.microphone import microphone_chosen, microphone_latest_answer, microphone_rollback
from e2e.minutes import (after_offered_under_first_summary, minutes_beside_transcript, minutes_checked, minutes_copied,
                         summaries_to_a_folder)
from e2e.models_catalogue import list_refreshed, model_offered, models_guided, models_listed, speech_offered, transcription_guided
from e2e.models_left import models_left
from e2e.palette import dates_mentioned, palette_used
from e2e.player import cloud_chip_left, player_drawn, player_when_it_plays, ring_on_row, waveform_at_first_opening, waveform_drawn
from e2e.pointer import press_on_the_page_left
from e2e.previous import previous_summary_back, previous_transcript_back, versions_kept, versions_tidied
from e2e.redo import redo_adds_a_service, redo_changes_the_model, redo_choice_starts_nothing, redo_from_the_bar, redo_offers_the_services_models, redo_says_what_follows, redo_says_what_is_wrong
from e2e.redo_fits import redo_says_what_fits
from e2e.redo_service import redo_one_meeting_online
from e2e.report import FAILED, section, timed
from e2e.reports import last_report_read, page_lost_drawn_again
from e2e.reports_sent import problem_told, reports_sent
from e2e.search import actions_rows, found_by_what_was_said, titled_from_highlight
from e2e.sending import sent_on_the_word
from e2e.service_own import model_shown_before_kept, own_server_offered, service_of_ones_own
from e2e.services import destinations_kept, example_tried, key_kept_to_its_host, service_named, summary_sent
from e2e.settings import app_language, appearance_chosen, meeting_language, settings_folded, settings_narrow_without_model, settings_tabbed, settings_version, text_size_kept, unsaved_choice_kept, zoomed_with_keys
from e2e.settings_engines import bar_offers_no_engine_nor_language, disclosures_alike, fields_ringed, settings_engine_cards
from e2e.settings_menu import settings_menu_beside
from e2e.settings_models import minutes_model_cards
from e2e.settings_saved import settings_saved_at_once
from e2e.silence import nothing_silent
from e2e.sound import heard_checked, sound_checked
from e2e.steps_row import steps_no_longer_matching
from e2e.stopped_elsewhere import stopped_elsewhere
from e2e.store import store_shots_mac, store_shots_microsoft
from e2e.transcript import agreement_kept_drawn_again, corrections_gated, lines_play_from_their_time, marks_coloured, transcript_corrected, word_after_a_gap, words_folded
from e2e.mac_store import store_sold
from e2e.trial import trial_left, trial_over
from e2e.voices import speakers_by_line, speakers_named, voices_number_asked, voices_on_the_lines
from e2e.voices_files import voices_files_asked
from e2e.voices_again import voices_told_again
from e2e.voices_names import voices_names_proposed
from e2e.title_speed import speed_chosen, title_proposed
from e2e.voices_chosen import voices_service_chosen
from e2e.voices_service import voices_by_a_service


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
        meetings_by_week(now)

    with section("J. one meeting: its minutes beside its transcript, searched"):
        minutes_beside_transcript(now)

    with section("K. the settings: each choice saved at once, the user's file kept"):
        settings_saved_at_once(now)

    with section("N. before a meeting first leaves for a host: what leaves, to whom; sent only on the word"):
        sent_on_the_word(now)

    with section("P. freeing space: the audio alone or the whole meeting, the heaviest first, to the trash"):
        space_freed(now)

    with section("Q. the recording bar (D35, D90): opened first, at rest, 440 × 48; recording in it; back to rest at the stop; one window at a time"):
        bar_at_rest_then_recording(now)

    with section("I. the window, in English; and a folder with no session"):
        meetings_in_english(now)

    with section("R. a meeting listened to, its words following (D26) — played to the run's own output, nothing reaches the speakers"):
        meeting_listened_to(now)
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
    first_run_ready(now)
    first_run_screens(now)
    first_fetch_resumed(now)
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
    store_shots_microsoft(now)
    store_shots_mac(now)
    actions_rows(now)
    dates_mentioned(now)
    calendar_and_details(now)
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
    redo_adds_a_service(now)
    redo_one_meeting_online(now)
    redo_changes_the_model(now)
    redo_says_what_fits(now)
    models_on_the_page(now)
    unsaved_choice_kept(now)
    key_kept_to_its_host(now)
    service_of_ones_own(now)
    own_server_offered(now)
    model_shown_before_kept(now)
    settings_folded(now)
    destinations_kept(now)
    summary_sent(now)
    confidential_sent(now)
    example_tried(now)
    speakers_named(now)
    speakers_by_line(now)
    voices_number_asked(now)
    voices_on_the_lines(now)
    voices_files_asked(now)
    models_left(now)
    voices_by_a_service(now)
    voices_service_chosen(now)
    voices_told_again(now)
    voices_names_proposed(now)
    title_proposed(now)
    speed_chosen(now)
    waveform_drawn(now)
    waveform_at_first_opening(now)
    settings_version(now)
    settings_narrow_without_model(now)
    appearance_chosen(now)
    focus_kept(now)
    settings_tabbed(now)
    settings_menu_beside(now)
    last_report_read(now)
    page_lost_drawn_again(now)
    reports_sent(now)
    problem_told(now)
    focus_swept_fr(now)
    focus_swept_en(now)
    meeting_actions_bar(now)
    fetch_shown_in_place(now)
    text_size_kept(now)
    menus_answer_keys(now)
    meeting_icon_tooltips(now)
    channel_added_from_page(now)
    after_offered_under_first_summary(now)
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
    settings_engine_cards(now)
    minutes_model_cards(now)
    fields_ringed(now)
    disclosures_alike(now)
    bar_after_stop(now)
    stopped_elsewhere(now)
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
    steps_no_longer_matching(now)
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
    store_sold(now)
    zoomed_with_keys(now)
    left_tracks_kept(now)
    return 1 if FAILED else 0


if __name__ == "__main__":
    # A scenario that breaks off says where, on the output the evidence keeps: its error stream
    # is not kept, and a run that failed once must say why.
    try:
        sys.exit(main())
    except Exception:
        traceback.print_exc(file=sys.stdout)
        sys.exit(1)
