//! The window's words for a meeting's page: its head, context, sending and the agreement asked before.

use super::*;

/// The window's words. A `{}` is where the window puts a number, a size or a month: it formats
/// those itself, in the language named by `locale`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Window {
    /// Shows: the trash's question, under its title: what the meeting holds (D100). When: it holds an
    /// audio, a transcript or a summary. At most: one line. Placeholders: {} the parts it holds, listed
    /// in the window's language from `trash_parts`.
    pub trash_holds: &'static str,
    /// Shows: inside `trash_holds`, its audio, its transcript, its summary (D100). When: the meeting
    /// holds it. At most: one line each. Placeholders: none.
    pub trash_parts: [&'static str; 3],
    /// Shows: the trash's question, under its buttons, said to assistive technology too (D100). When: the
    /// meeting is being recorded or made, or the system's trash refused it. At most: no limit.
    /// Placeholders: {} the reason.
    pub trash_refused: &'static str,
    /// D121, a meeting's bar of actions: each its words beside its icon. « Partager »: the summary's sends, its copy
    /// and its files. Shows: a meeting's page, the bar of actions, a button. When: always. At most: about 12
    /// characters. Placeholders: none.
    pub meeting_share: &'static str,
    /// D121, « Partager »'s export of the summary alone as a PDF, written where the user chooses in the system's
    /// dialog. Shows: a meeting's page, « Partager »'s menu, an item. When: always. At most: about 24 characters.
    /// Placeholders: none.
    pub export_pdf: &'static str,
    /// D121, the same export as Markdown. Shows: a meeting's page, « Partager »'s menu, an item. When: always. At most:
    /// about 24 characters. Placeholders: none.
    pub export_md: &'static str,
    /// D121, an export written, said once under the bar. Shows: a meeting's page, under its bar of actions. When: the
    /// file is written. At most: one line. Placeholders: {} the file's name, never its folder.
    pub export_done: &'static str,
    /// D282, the exported file's folder opened in the system's file manager. Shows: a meeting's page, beside
    /// `export_done`, as a button. When: that sentence is said. At most: about 12 characters. Placeholders: none.
    pub export_show: &'static str,
    /// An export being written (#1884), a calendar file included. Shows: a meeting's page, under its bar of actions, and
    /// « Agenda »'s panel. When: until the file is written or refused. At most: about 24 characters. Placeholders: none.
    pub export_making: &'static str,
    /// PDR-0007, amended 2026-11-24: how a confidential meeting is shared, a send asked again, an export kept here.
    /// Shows: a meeting's page, atop « Partager »'s menu, and its description for a screen reader. When: the meeting
    /// is confidential. At most: two short lines. Placeholders: none.
    pub share_confidential: &'static str,
    /// Makes a card's summary or transcript again, in a dialog (D160): the name and tooltip of an icon button.
    /// Shows: a meeting's page, each card's header. When: the card holds its summary or transcript. At most: about
    /// 12 characters, its ellipsis saying a dialog follows. Placeholders: none.
    pub meeting_redo: &'static str,
    /// Shows: a meeting's page, as a name for a screen reader. When: name of the two tabs, the summary
    /// and the transcript, under 1400 px (D121). At most: about 30 characters. Placeholders: none.
    pub meeting_tabs: &'static str,
    /// Shows: a meeting's page, as a name for a screen reader. When: always, the card that holds its day, who spoke, the
    /// context, the spoken language and the folder (D121, D264). At most: about 30 characters. Placeholders: none.
    pub meeting_details: &'static str,
    /// Shows: a meeting's page, its details, under its day. When: it has an end (D264). At most: about 25 characters.
    /// Placeholders: {} when it began, {} when it ended.
    pub details_from: &'static str,
    /// Shows: a meeting's page, its details, under its day. When: it is being recorded (D264). At most: about 45
    /// characters. Placeholders: {} when it began.
    pub details_live: &'static str,
    /// Shows: a meeting's page, its details, above who spoke. When: the voices of the call were all told apart, one
    /// person, then several (D264). At most: about 30 characters. Placeholders: {} how many.
    pub details_spoke: [&'static str; 2],
    /// Shows: a meeting's page, its details, after the first of who spoke. When: more than six people, one left, then
    /// several (D264). At most: about 15 characters. Placeholders: {} how many.
    pub details_more: [&'static str; 2],
    /// Shows: a meeting's page, its details, in place of who spoke. When: no transcript yet (D264). At most: two lines.
    /// Placeholders: none.
    pub details_unheard: &'static str,
    /// Shows: a meeting's page, as a label. When: speaker side in the transcript: the user's
    /// microphone. At most: about 12 characters. Placeholders: none.
    pub here: &'static str,
    /// The question after a call (PDR-0011 4, D202), its legend. Shows: a meeting's page, under its progress. When:
    /// the voices step on, a dated transcript with a line of the call. At most: one line. Placeholders: none.
    pub voices_asked: &'static str,
    /// Shows: under the question's legend. When: with it. At most: one line. Placeholders: none.
    pub voices_asked_hint: &'static str,
    /// The last answer, the exact number asked next. Shows: an answer of the question. When: with it. At most: 3
    /// characters. Placeholders: none.
    pub voices_more: &'static str,
    /// Shows: the exact number's field, its label. When: « 5+ » chosen. At most: 25 characters. Placeholders: none.
    pub voices_exact: &'static str,
    /// Shows: under the exact number's field. When: with it. At most: one line. Placeholders: none.
    pub voices_exact_hint: &'static str,
    /// Shows: the exact number's field, its buttons: keep it, then back to the answers. When: with it. At most: 12
    /// characters each. Placeholders: none.
    pub voices_exact_do: [&'static str; 2],
    /// Shows: under the exact number's field, as an error. When: a number outside 5 to 20, or none. At most: one
    /// line. Placeholders: none.
    pub voices_exact_refused: &'static str,
    /// Shows: the question answered « 1 ». When: kept. At most: one line. Placeholders: none.
    pub voices_given_one: &'static str,
    /// Shows: the question answered, 2 or more. When: kept. At most: one line. Placeholders: {} the number.
    pub voices_given: &'static str,
    /// Shows: after the answer, 2 or more, in its line; the button that downloads them, its size in it, under it (#1795).
    /// When: the voices engine is not on this computer. At most: two lines. Placeholders: none.
    pub voices_needed: &'static str,
    /// Shows: in the place of `voices_needed`, before why and what to do. When: that download failed. At most: one line.
    /// Placeholders: none.
    pub voices_not_fetched: &'static str,
    /// Shows: in the place of that download's button. When: it is asked for and another model comes first. At most: one
    /// line. Placeholders: none.
    pub voices_fetch_waiting: &'static str,
    /// Shows: after the answer, 2 or more, in its line, before why and what to do (D239). When: the service that tells the
    /// voices failed. At most: one line. Placeholders: {} the service's host.
    pub voices_service_failed: &'static str,
    /// Shows: in the same place, its two buttons under it. When: a service is chosen and nothing was asked of it for this
    /// meeting since. At most: two lines. Placeholders: {} the service's host.
    pub voices_service_offer: &'static str,
    /// Shows: the first of those buttons. When: with that offer. At most: 24 characters. Placeholders: none.
    pub voices_service_do: &'static str,
    /// Shows: after the question's hint. When: a service tells the voices. At most: one line. Placeholders: {} its host.
    pub voices_service_number: &'static str,
    /// Shows: in the place of `voices_given`. When: the lines hold another number of voices, whoever told
    /// them. At most: two lines. Placeholders: {} the number given, {} the number found.
    pub voices_told_other: &'static str,
    /// Shows: the name of that download's progress, for a screen reader. When: it is on its way. At most: one line.
    /// Placeholders: none.
    pub fetching_voices: &'static str,
    /// Shows: the button beside the answer, to give another. When: answered. At most: 12 characters.
    /// Placeholders: none.
    pub voices_change: &'static str,
    /// D254, « Refaire les voix ». Shows: a transcript's card, its button's name, then the dialog's heading and the button
    /// that starts it. When: a transcript is complete. At most: 30 characters. Placeholders: none.
    pub voices_redo: &'static str,
    /// Shows: that dialog, under the answers of `voices_asked`. When: with them. At most: one line. Placeholders: none.
    pub voices_redo_hint: &'static str,
    /// Shows: that dialog, over the two engine cards. When: with them. At most: 25 characters. Placeholders: none.
    pub voices_redo_engine: &'static str,
    /// Shows: that dialog, under the cards. When: 2 people or more, or none chosen yet. At most: two lines.
    /// Placeholders: none.
    pub voices_redo_note: &'static str,
    /// Shows: in the place of `voices_redo_note`. When: 1 is chosen. At most: two lines. Placeholders: none.
    pub voices_redo_one: &'static str,
    /// Shows: that dialog, alone, why it cannot be done. When: the voices are off in Settings. At most: two lines.
    /// Placeholders: none.
    pub voices_off: &'static str,
    /// Shows: the button under `voices_off`. When: with it. At most: 24 characters. Placeholders: none.
    pub voices_off_do: &'static str,
    /// Shows: in the place of `voices_off`, over the button « Refaire la transcription ». When: the transcript was made by
    /// a version before the voices. At most: three lines. Placeholders: none.
    pub voices_old: &'static str,
    /// Shows: in the place of `voices_off`, « Fermer » alone under it. When: only the user speaks. At most: two lines.
    /// Placeholders: none.
    pub voices_alone: &'static str,
    /// D256. Shows: a meeting's page, the button on its date's line. When: the person named it, or nothing does, and a summary
    /// is there or can be written. At most: 24 characters. Placeholders: none.
    pub title_propose: &'static str,
    /// Shows: in its place, an icon's name. When: the summary's title took the person's place. At most: 30 characters.
    /// Placeholders: none.
    pub title_back: &'static str,
    /// Shows: the toast, `undo` beside it. When: `title_propose` was pressed. At most: one line. Placeholders: none.
    pub title_proposed: &'static str,
    /// Shows: in the place of `title_propose`, held. When: the summary is being written. At most: 40 characters.
    /// Placeholders: none.
    pub title_soon: &'static str,
    /// Shows: a question, its heading then what it says; its answers `send_cancel` and `make_minutes`. When:
    /// `title_propose` is pressed and there is no summary. At most: one line, then two. Placeholders: none.
    pub title_none: [&'static str; 2],
    /// Shows: the page's banner. When: the title could not be changed. At most: no limit. Placeholders: {} why.
    pub title_unsaved: &'static str,
    /// D257. Shows: nowhere; the name of the player's three speeds, for a screen reader. When: a meeting plays. At most: no
    /// limit. Placeholders: none.
    pub speed: &'static str,
    /// Shows: one of them. When: with them. At most: 5 characters. Placeholders: {} how many times as fast.
    pub speed_times: &'static str,
    /// D255, the names proposed for the voices of the call. Shows: a meeting's page, in the place of `voices_asked`, over a row a
    /// voice. When: a name was read. At most: one line. Placeholders: none.
    pub names_title: &'static str,
    /// Shows: under `names_title`. When: with it. At most: two lines. Placeholders: none.
    pub names_hint: &'static str,
    /// Shows: in the place of `names_title`, alone. When: the voices are told and their names looked for. At most: two
    /// lines. Placeholders: none.
    pub names_searching: &'static str,
    /// Shows: the same. When: the transcript names nobody. At most: three lines. Placeholders: none.
    pub names_nobody: &'static str,
    /// Shows: the same, beside `try_again`. When: the search failed. At most: two lines. Placeholders: none.
    pub names_failed: &'static str,
    /// Shows: the same, beside `names_see`. When: names were found while the page said they were looked for; one, then
    /// several. At most: two lines. Placeholders: {} in the second, their number.
    pub names_heard: [&'static str; 2],
    /// Shows: the button beside `names_heard`. When: with it. At most: 12 characters. Placeholders: none.
    pub names_see: &'static str,
    /// Shows: a voice's row, under its name. When: always; one line, then several. At most: 18 characters.
    /// Placeholders: {} how many lines it says.
    pub names_lines: [&'static str; 2],
    /// Shows: a voice's row, the button that gives it the name. When: a name is in its field. At most: 40 characters.
    /// Placeholders: {} the name.
    pub names_is: &'static str,
    /// Shows: the same, held. When: its field is empty. At most: 12 characters. Placeholders: none.
    pub names_is_none: &'static str,
    /// Shows: the name of the button that sets it aside. When: with `names_is`. At most: 30 characters. Placeholders: none.
    pub names_drop: &'static str,
    /// Shows: in the place of the field and its buttons, beside `undo`. When: it was set aside. At most: 24 characters.
    /// Placeholders: none.
    pub names_dropped: &'static str,
    /// Shows: nowhere; the field's name, for a screen reader. When: always. At most: no limit. Placeholders: {} the voice.
    pub names_field: &'static str,
    /// Shows: nowhere; the name of `undo` in a row, for a screen reader. When: it was answered. At most: no limit.
    /// Placeholders: {} the voice.
    pub names_undo_for: &'static str,
    /// Shows: a voice's row, in the place of its line. When: no name was read for it. At most: two lines.
    /// Placeholders: none.
    pub names_unheard: &'static str,
    /// Shows: a meeting's page, in its who-spoke area (#1116). When: the meeting has no transcript yet. At most:
    /// one line. Placeholders: none.
    pub who_spoke_later: &'static str,
    /// The settings' page.
    /// Shows: the sidebar, as a name for a screen reader. When: icon link to Settings (tooltip) and
    /// Settings page title. At most: no limit. Placeholders: none.
    pub settings: &'static str,
    /// The button that opens the send panel (D110). Shows: a meeting's page, the summary's actions. When: a
    /// summary, a destination set up, the meeting not confidential. At most: one word. Placeholders: none.
    pub send_open: &'static str,
    /// Said beside « Partager » when its « Envoyer… » has nothing to send (D67, #1333). Shows: a meeting's page, under
    /// the bar. When: a channel set up, no summary yet. At most: one sentence. Placeholders: none.
    pub send_nothing: &'static str,
    /// Said beside « Partager » when its « Envoyer… » is pressed before the channels are read, or when they could not be
    /// (D67, #1333). Shows: a meeting's page, under the bar. When: `sending_of` not answered. At most: one sentence.
    /// Placeholders: none.
    pub send_unread: &'static str,
    /// Before a destination's first send, what leaves and where, by its name, and that it cannot be taken back
    /// (PDR-0007 §3). Shows: a meeting's page, the send panel. When: the destination was never sent to. At most:
    /// three lines. Placeholders: {} the destination's name.
    pub send_notice: &'static str,
    /// While kitokey-send runs. Shows: a meeting's page, as a status. When: a send was asked. At most: one line.
    /// Placeholders: {} the destination's name.
    pub send_sending: &'static str,
    /// A send that arrived. Shows: a meeting's page, as a status. When: kitokey-send said sent. At most: one line.
    /// Placeholders: {} the destination's name, {} the time.
    pub send_done: &'static str,
    /// Each send recorded, listed under the summary (PDR-0007 §5). Shows: a meeting's page, a list item. When: the
    /// meeting was sent. At most: one line. Placeholders: {} the destination's name, {} the day and time.
    pub send_listed: &'static str,
    /// posting/v1's address.refused: what to do. Shows: a meeting's page, as a status. When: a send refused before
    /// it left. At most: two lines. Placeholders: {} the destination's name.
    pub send_address_refused: &'static str,
    /// posting/v1's meeting.unreadable. Shows: a meeting's page, as a status. When: a send failed. At most: one
    /// line. Placeholders: none.
    pub send_unreadable: &'static str,
    /// posting/v1's meeting.confidential. Shows: a meeting's page, as a status. When: a confidential meeting's
    /// send not confirmed (D119). At most: one line. Placeholders: none.
    pub send_confidential: &'static str,
    /// posting/v1's meeting.no_summary. Shows: a meeting's page, as a status. When: a send failed. At most: one
    /// line. Placeholders: none.
    pub send_no_summary: &'static str,
    /// posting/v1's summary.too_large: send it as a file instead. Shows: a meeting's page, as a status. When: a
    /// send failed. At most: one line. Placeholders: {} the destination's name.
    pub send_too_large: &'static str,
    /// posting/v1's network.unreachable: nothing left. Shows: a meeting's page, as a status. When: a send failed.
    /// At most: one line. Placeholders: none.
    pub send_offline: &'static str,
    /// posting/v1's destination.silent: it may have arrived, look before sending again. Shows: a meeting's page, as
    /// a status. When: no answer in time. At most: two lines. Placeholders: {} the destination's name.
    pub send_silent: &'static str,
    /// posting/v1's destination.gone: set it up again. Shows: a meeting's page, as a status. When: the webhook is
    /// deleted or revoked. At most: two lines. Placeholders: {} the destination's name.
    pub send_gone: &'static str,
    /// posting/v1's destination.busy: wait, then send again. Shows: a meeting's page, as a status. When: the
    /// destination said 429. At most: one line. Placeholders: {} the destination's name, {} seconds.
    pub send_busy: &'static str,
    /// posting/v1's destination.busy when the destination said no delay: wait, then send again. Shows: a meeting's
    /// page, as a status. When: the destination said 429 without Retry-After. At most: one line. Placeholders: {}
    /// the destination's name.
    pub send_busy_later: &'static str,
    /// posting/v1's destination.refused: the kind may not match. Shows: a meeting's page, as a status. When:
    /// another 3xx or 4xx. At most: two lines. Placeholders: {} the destination's name.
    pub send_refused: &'static str,
    /// posting/v1's destination.failed: try later. Shows: a meeting's page, as a status. When: a 5xx. At most: one
    /// line. Placeholders: {} the destination's name.
    pub send_failed: &'static str,
    /// A send that failed without a code a person acts on. Shows: a meeting's page, as a status. When: kitokey-send
    /// failed otherwise. At most: one line. Placeholders: none.
    pub send_not_sent: &'static str,
    /// A meeting's minutes, their three sections as the page names them (D11's second board),
    /// whatever titles the model wrote: `minutes/v1` holds them in this order.
    /// Shows: a meeting's page, as a heading. When: the three section titles of minutes. At most:
    /// about 20 characters. Placeholders: none.
    pub minutes_sections: [&'static str; 3],
    /// A meeting's minutes in a structure (`minutes/v5`, D111): the sections of the five
    /// structures beyond `general`, as the page names them, whatever titles the model wrote, in the
    /// order of `minutes::SECTION_IDS` after its first three — updates, feedback, progress, blockers,
    /// needs, questions, next steps, background, answers, status, risks, decisions.
    /// Shows: a meeting's page, as a heading. When: the section titles of minutes made in a
    /// structure. At most: about 20 characters. Placeholders: none.
    pub structure_sections: [&'static str; 12],
    /// Shows: a meeting's page, as a menu entry. When: developer: menu item copies a diagnostic.
    /// At most: about 30 characters. Placeholders: none.
    pub copy_diagnostic: &'static str,
    /// Shows: a meeting's page, as a status. When: after copying. At most: about 24 characters.
    /// Placeholders: none.
    pub diagnostic_copied: &'static str,
    /// Shows: a meeting's page, as a status. When: nothing to copy. At most: no limit.
    /// Placeholders: none.
    pub diagnostic_empty: &'static str,
    /// Shows: a meeting's page, as an error. When: copy failed. At most: about 24 characters.
    /// Placeholders: none.
    pub diagnostic_not_copied: &'static str,
    /// Shows: a meeting's page, « Refaire ▾ », as a menu item, and its dialog's title (D121 4a). When: a version
    /// of the summary or the transcript is kept (D113). At most: one word. Placeholders: none.
    pub versions: &'static str,
    /// The agreement before a meeting first leaves for a host (D11's fifth board): what leaves,
    /// what stays, to whom; the user's word, once or for this service; on this computer instead.
    /// Shows: the agreement before a meeting leaves, as a label. When: small heading above the
    /// title. At most: no limit. Placeholders: none.
    pub agree_eyebrow: &'static str,
    /// Shows: the agreement before a meeting leaves, as a heading. When: always. At most: no limit.
    /// Placeholders: {} meeting name.
    pub agree_title: &'static str,
    /// Shows: the agreement before a meeting leaves, as a help line. When: under the title.
    /// At most: no limit. Placeholders: none.
    pub agree_lead: &'static str,
    /// Shows: the agreement before a meeting leaves, as a name, then its line. When: what leaves:
    /// the transcript. At most: no limit. Placeholders: in the line, {} the minutes, then {} the
    /// words.
    pub agree_leaves: [&'static str; 2],
    /// Shows: the agreement before a meeting leaves, as a name, then its line. When: what leaves:
    /// the context; {} words. At most: no limit. Placeholders: {} the context's number of words.
    pub agree_context: [&'static str; 2],
    /// Shows: the agreement before a meeting leaves, as a name, then its line. When: what stays:
    /// the audio. At most: no limit. Placeholders: none.
    pub agree_stays: [&'static str; 2],
    /// Shows: the agreement before a meeting leaves, as a label. When: recipient row. At most:
    /// about 16 characters. Placeholders: none.
    pub agree_to: &'static str,
    /// Shows: the agreement before a meeting leaves, as a label. When: model row. At most: about 16
    /// characters. Placeholders: none.
    pub agree_model: &'static str,
    /// Shows: the agreement before a meeting leaves, as a label. When: checkbox: don't ask again
    /// for this service. At most: no limit. Placeholders: none.
    pub agree_remember: &'static str,
    /// Shows: the agreement before a meeting leaves, as a button. When: primary: send. At most:
    /// about 30 characters. Placeholders: none.
    pub agree_send: &'static str,
    /// Shows: the agreement before a meeting leaves, as a button. When: refuse. At most: about 20
    /// characters. Placeholders: none.
    pub agree_not: &'static str,
    /// Shows: the agreement before a meeting leaves, as a link. When: alternative: write locally.
    /// At most: no limit. Placeholders: none.
    pub agree_local: &'static str,
    /// The settings file could not be read: why.
    /// A change could not be saved: why.
    /// Shows: the window, as an error. When: a setting/change not saved. At most: no limit.
    /// Placeholders: {} failure sentence (lower-case start).
    pub not_saved: &'static str,
    /// A meeting's context (D59): its button's value while none is written; the field's
    /// label, its example and why it helps; its count ({} the most, {} what is left — one, then
    /// more); another script than Latin or Cyrillic; why it is closed; what changed, the
    /// transcript alone or with the minutes, and the gesture that makes them again.
    /// Shows: a meeting's page, as a button. When: context empty: add one. At most: about 24
    /// characters. Placeholders: none.
    pub context_add: &'static str,
    /// Shows: a meeting's page, as a label. When: context row name, followed by ':'. At most: about
    /// 16 characters. Placeholders: none.
    pub context_title: &'static str,
    /// Shows: a meeting's page, as a field's placeholder. When: context field example. At most: no
    /// limit. Placeholders: none.
    pub context_example: &'static str,
    /// Shows: a meeting's page, as a help line. When: why context helps. At most: no limit.
    /// Placeholders: none.
    pub context_why: &'static str,
    /// Shows: a meeting's page, as a status. When: count. At most: no limit. Placeholders: {} max
    /// characters.
    pub context_most: &'static str,
    /// Shows: a meeting's page, as a status. When: count left; [one, many]. At most: no limit.
    /// Placeholders: {} number.
    pub context_left: [&'static str; 2],
    /// Shows: a meeting's page, as a help line. When: non-Latin script warning. At most: no limit.
    /// Placeholders: none.
    pub context_script: &'static str,
    /// Shows: a meeting's page, as a status. When: context locked during processing. At most: no
    /// limit. Placeholders: none.
    pub context_making: &'static str,
    /// Shows: a meeting's page, as a status. When: context locked: transcript unfinished. At most:
    /// no limit. Placeholders: none.
    pub context_unfinished: &'static str,
    /// Shows: a meeting's page, as a help line. When: transcript (or + minutes) made with another
    /// context; [transcript only, both]. At most: no limit. Placeholders: none.
    pub context_changed: [&'static str; 2],
    /// Shows: a meeting's context card, the button under `context_changed`, naming what it starts (D113):
    /// the transcript, then the summary when one follows it. When: the context changed after they were
    /// made; the second where the meeting has a summary or Settings make one after a transcript, else the
    /// first. At most: about 45 characters. Placeholders: none.
    pub context_redo: [&'static str; 2],
}

pub fn window(language: Language) -> Window {
    match language {
        Language::English => Window {
            trash_holds: "It holds {}.",
            trash_parts: ["its audio", "its transcript", "its summary"],
            trash_refused: "Not moved to the trash: {}",
            meeting_share: "Share",
            export_pdf: "Export to PDF",
            export_md: "Export to Markdown",
            export_done: "Exported: “{}”.",
            export_show: "Show",
            export_making: "Exporting…",
            share_confidential: "Confidential: a send asks you first, an export stays on this computer.",
            meeting_redo: "Redo…",
            meeting_tabs: "The meeting’s summary and transcript",
            meeting_details: "Meeting details",
            details_from: "{} to {}",
            details_live: "Since {}, recording now",
            details_spoke: ["1 person spoke", "{} people spoke"],
            details_more: ["and 1 other", "and {} others"],
            details_unheard: "The people who spoke will show here after the transcript.",
            here: "You",
            voices_asked: "How many people were talking to you?",
            voices_asked_hint: "not counting you · to tell their voices apart on the call’s lines",
            voices_more: "5+",
            voices_exact: "Number of people",
            voices_exact_hint: "5 to 20, not counting you",
            voices_exact_do: ["OK", "Back"],
            voices_exact_refused: "Enter a number from 5 to 20.",
            voices_given_one: "1 person was talking to you.",
            voices_given: "{} people were talking to you.",
            voices_needed: "Their voices are told apart on this computer. Download the voices engine once.",
            voices_not_fetched: "The voices engine was not downloaded.",
            voices_fetch_waiting: "Waiting for another download.",
            voices_service_failed: "{} did not tell their voices apart.",
            voices_service_offer: "Their voices are not told apart yet. The call’s sound will be sent to {}.",
            voices_service_do: "Tell the voices apart",
            voices_service_number: "{} may find another number of voices.",
            voices_told_other: "You said {} people were talking to you, and the number of voices found is {}.",
            fetching_voices: "Downloading the voices engine",
            voices_change: "Change",
            voices_redo: "Tell the voices apart again",
            voices_redo_hint: "Not counting you",
            voices_redo_engine: "Voices engine",
            voices_redo_note: "The transcript doesn’t change. Lines you named keep their name.",
            voices_redo_one: "With one person, there are no voices to tell apart.",
            voices_off: "Kitokey isn’t telling voices apart: this is off in Settings.",
            voices_off_do: "Open Settings",
            voices_old: "This transcript comes from an older version of Kitokey. Write it again first, the voices will follow.",
            voices_alone: "Nobody but you speaks in this meeting.",
            title_propose: "Suggest a title",
            title_back: "Bring your title back",
            title_proposed: "Title suggested by Kitokey.",
            title_soon: "A title comes with the summary",
            title_none: [
                "No title to suggest yet",
                "Kitokey takes the title from the summary, and this meeting has none yet.",
            ],
            title_unsaved: "Title not saved, yours is kept: {}",
            speed: "Playback speed",
            speed_times: "{}×",
            names_title: "Who was talking to you?",
            names_hint: "First names heard in the meeting. Nothing is written until you agree.",
            names_searching: "Kitokey is looking for their names in the transcript.",
            names_nobody: "No name is said clearly. Name a voice from one of its lines, in the transcript.",
            names_failed: "The search for names didn’t finish.",
            names_heard: ["1 name heard in the meeting.", "{} names heard in the meeting."],
            names_see: "Review",
            names_lines: ["{} line", "{} lines"],
            names_is: "It’s {}",
            names_is_none: "It’s",
            names_drop: "Dismiss this name",
            names_dropped: "Name dismissed",
            names_field: "Name of voice {}",
            names_undo_for: "Undo for voice {}",
            names_unheard: "No name said clearly. Name it from one of its lines.",
            who_spoke_later: "Who spoke when appears once it is transcribed.",
            settings: "Settings",
            send_open: "Send…",
            send_nothing: "Nothing to send: the summary is not written yet.",
            send_unread: "The channels to send to are not read yet.",
            send_notice: "The title, the summary and its actions go to “{}”. Never the audio, never the transcript. A summary sent cannot be taken back.",
            send_sending: "Sending to “{}”…",
            send_done: "Sent to “{}” at {}.",
            send_listed: "Sent to “{}” on {}",
            send_address_refused: "The address of “{}” is refused. Remove it, then add the channel’s https webhook address in Settings.",
            send_unreadable: "Kitokey couldn’t read this meeting. Check its folder, then try again.",
            send_confidential: "This meeting is confidential: it’s sent only once you confirm.",
            send_no_summary: "There’s no summary to send yet.",
            send_too_large: "This summary is too long for “{}”. Copy it to share it another way.",
            send_offline: "No connection: nothing was sent. Check your connection, then try again.",
            send_silent: "“{}” didn’t answer: the summary may have arrived; look in the channel before sending again.",
            send_gone: "“{}” no longer exists or was revoked. Set the destination up again, with a new address.",
            send_busy: "“{}” is receiving too many sends. Try again in {} s.",
            send_busy_later: "“{}” is receiving too many sends. Try again later.",
            send_refused: "“{}” refused it. Check that the destination’s kind matches its address.",
            send_failed: "“{}” has a problem. Try again later.",
            send_not_sent: "The summary couldn’t be sent. Try again.",
            minutes_sections: ["Highlights", "Actions", "Key points"],
            structure_sections: [
                "Updates",
                "Feedback",
                "Progress",
                "Blockers",
                "Needs",
                "Questions",
                "Next steps",
                "Background",
                "Answers",
                "Status",
                "Risks",
                "Decisions",
            ],
            copy_diagnostic: "Copy a diagnostic",
            diagnostic_copied: "Diagnostic copied",
            diagnostic_empty: "No logs for this meeting",
            diagnostic_not_copied: "Couldn’t copy",
            versions: "Versions",
            agree_eyebrow: "First online summary",
            agree_title: "The text of “{}” is about to leave your computer",
            agree_lead: "To write the summary, Kitokey sends the transcript to the service you chose. Here’s exactly what’s sent.",
            agree_leaves: ["Sent: the transcript", "What everyone said ({} minutes, about {} words)."],
            agree_context: ["Sent: the context you added", "About {} words."],
            agree_stays: ["Stays here: the audio", "No audio is ever sent."],
            agree_to: "Recipient",
            agree_model: "Model",
            agree_remember: "Don’t ask again for this service",
            agree_send: "Send and write",
            agree_not: "Don’t send",
            agree_local: "Write the summary on this computer instead",
            not_saved: "Not saved: {}",
            context_add: "Add context",
            context_title: "Context",
            context_example: "E.g. Q4 budget with Inès Durand and the purchasing team",
            context_why: "Helps the transcript spell names and terms correctly, and the summary assign each action to the right person.",
            context_most: "{} characters max",
            context_left: ["{} left", "{} left"],
            context_script: "In this script, the context may be cut short or refused by some services.",
            context_making: "You can’t edit the context while the transcript or summary is being made.",
            context_unfinished: "The transcript isn’t finished. Click Try again to finish it before editing the context.",
            context_changed: [
                "The transcript was made with a different context.",
                "The transcript and summary were made with a different context.",
            ],
            context_redo: ["Write the transcript again", "Write the transcript and the summary again"],
        },
        Language::French => Window {
            trash_holds: "Elle contient {}.",
            trash_parts: ["son audio", "sa transcription", "son compte rendu"],
            trash_refused: "Pas mise à la corbeille\u{a0}: {}",
            meeting_share: "Partager",
            export_pdf: "Exporter en PDF",
            export_md: "Exporter en Markdown",
            export_done: "Exporté\u{a0}: «\u{a0}{}\u{a0}».",
            export_show: "Afficher",
            export_making: "Export en cours…",
            share_confidential: "Confidentielle\u{a0}: un envoi vous est redemandé, un export reste sur cet ordinateur.",
            meeting_redo: "Refaire…",
            meeting_tabs: "Compte rendu et transcription de la réunion",
            meeting_details: "Détails de la réunion",
            details_from: "De {} à {}",
            details_live: "Depuis {}, enregistrement en cours",
            details_spoke: ["1 personne a parlé", "{} personnes ont parlé"],
            details_more: ["et 1 autre", "et {} autres"],
            details_unheard: "Les personnes qui ont parlé s’afficheront ici après la transcription.",
            here: "Vous",
            voices_asked: "Combien de personnes vous parlaient\u{202f}?",
            voices_asked_hint: "sans vous compter · pour distinguer leurs voix sur les lignes de l’appel",
            voices_more: "5+",
            voices_exact: "Nombre de personnes",
            voices_exact_hint: "De 5 à 20, sans vous compter",
            voices_exact_do: ["Valider", "Retour"],
            voices_exact_refused: "Saisissez un nombre de 5 à 20.",
            voices_given_one: "1 personne vous parlait.",
            voices_given: "{} personnes vous parlaient.",
            voices_needed: "Leurs voix se distinguent sur cet ordinateur. Téléchargez le moteur des voix une seule fois.",
            voices_not_fetched: "Le moteur des voix n’a pas été téléchargé.",
            voices_fetch_waiting: "En attente d’un autre téléchargement.",
            voices_service_failed: "{} n’a pas distingué leurs voix.",
            voices_service_offer: "Leurs voix ne sont pas encore distinguées. Le son de l’appel sera envoyé à {}.",
            voices_service_do: "Distinguer les voix",
            voices_service_number: "{} peut trouver un autre nombre de voix.",
            voices_told_other: "Vous avez indiqué {} personnes, et le nombre de voix trouvées est {}.",
            fetching_voices: "Téléchargement du moteur des voix",
            voices_change: "Modifier",
            voices_redo: "Refaire les voix",
            voices_redo_hint: "Sans vous compter",
            voices_redo_engine: "Moteur des voix",
            voices_redo_note: "La transcription ne change pas. Les lignes que vous avez nommées gardent leur nom.",
            voices_redo_one: "Avec une seule personne, il n’y a pas de voix à distinguer.",
            voices_off: "Kitokey ne distingue pas les voix\u{a0}: ce choix est coupé dans les Réglages.",
            voices_off_do: "Ouvrir les Réglages",
            voices_old: "Cette transcription vient d’une ancienne version de Kitokey. Refaites-la d’abord, les voix suivront.",
            voices_alone: "Personne d’autre que vous ne parle dans cette réunion.",
            title_propose: "Proposer un titre",
            title_back: "Reprendre votre titre",
            title_proposed: "Titre proposé par Kitokey.",
            title_soon: "Titre à venir avec le compte rendu",
            title_none: [
                "Pas encore de titre à proposer",
                "Kitokey tire le titre du compte rendu, et cette réunion n’en a pas encore.",
            ],
            title_unsaved: "Titre non enregistré, le vôtre est gardé\u{a0}: {}",
            speed: "Vitesse de lecture",
            speed_times: "{}×",
            names_title: "Qui vous parlait\u{202f}?",
            names_hint: "Des prénoms entendus dans la réunion. Rien n’est écrit sans votre accord.",
            names_searching: "Kitokey cherche leurs prénoms dans la transcription.",
            names_nobody: "Aucun prénom n’est dit clairement. Nommez une voix depuis l’une de ses lignes, dans la transcription.",
            names_failed: "La recherche des prénoms n’a pas abouti.",
            names_heard: ["1 prénom entendu dans la réunion.", "{} prénoms entendus dans la réunion."],
            names_see: "Voir",
            names_lines: ["{} ligne", "{} lignes"],
            names_is: "C’est {}",
            names_is_none: "C’est",
            names_drop: "Écarter ce prénom",
            names_dropped: "Prénom écarté",
            names_field: "Prénom de la voix {}",
            names_undo_for: "Annuler pour la voix {}",
            names_unheard: "Pas de prénom dit clairement. Nommez-la depuis l’une de ses lignes.",
            who_spoke_later: "Le temps de parole s’affichera après la transcription.",
            settings: "Réglages",
            send_open: "Envoyer…",
            send_nothing: "Rien à envoyer\u{a0}: le compte rendu n’est pas encore rédigé.",
            send_unread: "Les canaux d’envoi ne sont pas encore lus.",
            send_notice: "Le titre, le compte rendu et ses actions partent vers « {} ». Jamais le son, jamais la transcription. Un compte rendu envoyé ne peut pas être repris.",
            send_sending: "Envoi vers « {} »…",
            send_done: "Envoyé à « {} » à {}.",
            send_listed: "Envoyé à « {} » le {}",
            send_address_refused: "L’adresse de « {} » est refusée. Retirez-la, puis ajoutez l’adresse https du webhook du canal dans les Réglages.",
            send_unreadable: "Kitokey n’a pas pu lire cette réunion. Vérifiez son dossier, puis réessayez.",
            send_confidential: "Réunion confidentielle\u{a0}: elle n’est envoyée qu’après votre confirmation.",
            send_no_summary: "Pas encore de compte rendu à envoyer.",
            send_too_large: "Ce compte rendu est trop long pour « {} ». Copiez-le pour le partager autrement.",
            send_offline: "Pas de connexion : rien n’est parti. Vérifiez la connexion, puis réessayez.",
            send_silent: "« {} » n’a pas répondu : le compte rendu est peut-être arrivé ; regardez dans le canal avant de renvoyer.",
            send_gone: "« {} » n’existe plus ou a été révoqué. Reconfigurez la destination avec une nouvelle adresse.",
            send_busy: "« {} » reçoit trop d’envois. Réessayez dans {} s.",
            send_busy_later: "« {} » reçoit trop d’envois. Réessayez plus tard.",
            send_refused: "« {} » a refusé l’envoi. Vérifiez que le type de la destination correspond à son adresse.",
            send_failed: "« {} » a un problème. Réessayez plus tard.",
            send_not_sent: "Le compte rendu n’a pas pu partir. Réessayez.",
            minutes_sections: ["Points saillants", "Actions", "Points clés"],
            structure_sections: [
                "Avancement",
                "Retours",
                "Avancées",
                "Blocages",
                "Besoins",
                "Questions",
                "Prochaines étapes",
                "Parcours",
                "Réponses",
                "État",
                "Risques",
                "Décisions",
            ],
            copy_diagnostic: "Copier un diagnostic",
            diagnostic_copied: "Diagnostic copié",
            diagnostic_empty: "Aucun journal pour cette réunion",
            diagnostic_not_copied: "Copie impossible",
            versions: "Versions",
            agree_eyebrow: "Premier compte rendu en ligne",
            agree_title: "Le texte de «\u{a0}{}\u{a0}» va quitter votre ordinateur",
            agree_lead: "Pour rédiger le compte rendu, Kitokey envoie la transcription au service que vous avez choisi. Voici exactement ce qui est envoyé.",
            agree_leaves: [
                "Envoyé\u{a0}: la transcription",
                "Les paroles de tous les participants ({} minutes, environ {} mots).",
            ],
            agree_context: ["Envoyé\u{a0}: le contexte que vous avez ajouté", "Environ {} mots."],
            agree_stays: ["Reste ici\u{a0}: l’audio", "Aucun son n’est jamais envoyé."],
            agree_to: "Destinataire",
            agree_model: "Modèle",
            agree_remember: "Ne plus demander pour ce service",
            agree_send: "Envoyer et rédiger",
            agree_not: "Ne pas envoyer",
            agree_local: "Rédiger plutôt le compte rendu sur cet ordinateur",
            not_saved: "Non enregistré\u{a0}: {}",
            context_add: "Ajouter un contexte",
            context_title: "Contexte",
            context_example: "Ex.\u{a0}: budget du T4 avec Inès Durand et l’équipe achats",
            context_why: "Aide la transcription à bien écrire les noms et les termes du métier, et le compte rendu à attribuer chaque action à la bonne personne.",
            context_most: "{} caractères maximum",
            context_left: ["{} restant", "{} restants"],
            context_script: "Dans cet alphabet, le contexte peut être tronqué ou refusé par certains services.",
            context_making: "Le contexte ne peut pas être modifié pendant la transcription ou la rédaction du compte rendu.",
            context_unfinished: "La transcription n’est pas terminée. Cliquez sur Réessayer pour la finir avant de modifier le contexte.",
            context_changed: [
                "La transcription a été faite avec un autre contexte.",
                "La transcription et le compte rendu ont été faits avec un autre contexte.",
            ],
            context_redo: ["Refaire la transcription", "Refaire la transcription et le compte rendu"],
        },
    }
}
