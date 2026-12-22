//! The window's words for the meetings' list, its search, and what every screen shares: the page, cards, dialogs, toasts, keys.

use super::*;

/// The window's words. A `{}` is where the window puts a number, a size or a month: it formats
/// those itself, in the language named by `locale`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Window {
    /// What a screen reader calls the window's sections.
    /// Shows: the sidebar, as a name for a screen reader. When: screen reader: name of the
    /// sidebar's icon navigation. At most: no limit. Placeholders: none.
    pub sections: &'static str,
    /// Shows: the sidebar, as a name for a screen reader. When: screen reader: name of the sidebar.
    /// At most: no limit. Placeholders: none.
    pub meetings: &'static str,
    /// How many meetings weigh the size beside it (board 4's foot).
    /// Shows: the sidebar's foot, as a status. When: always, under the list: how many meetings
    /// weigh the size beside it; plural. At most: about 24 characters. Placeholders: {} the number
    /// of meetings.
    pub weight: &'static str,
    /// The same, for one meeting.
    /// Shows: the sidebar's foot, as a status. When: same, exactly one meeting. At most: about 24
    /// characters. Placeholders: {} the number of meetings, 1.
    pub weight_one: &'static str,
    /// Shows: the sidebar, as a heading. When: group heading in the meeting list. At most: about 24
    /// characters. Placeholders: none.
    pub this_week: &'static str,
    /// Shows: the sidebar, as a heading. When: group heading in the meeting list. At most: about 24
    /// characters. Placeholders: none.
    pub last_week: &'static str,
    /// Earlier in the current month: the month's name.
    /// Shows: the sidebar, as a heading. When: group heading: earlier this month. At most: about 24
    /// characters. Placeholders: {} month name.
    pub earlier_in: &'static str,
    /// Sessions whose start cannot be read as a day.
    /// Shows: the sidebar, as a heading. When: group heading for meetings whose date cannot be
    /// read. At most: about 24 characters. Placeholders: none.
    pub undated: &'static str,
    /// Shows: the sidebar, as a list label. When: on a meeting's row when it has minutes. At most:
    /// 18 characters. Placeholders: none.
    pub minutes: &'static str,
    /// Shows: the sidebar, as a list label. When: on a meeting's row when it has a transcript.
    /// At most: 18 characters. Placeholders: none.
    pub transcript: &'static str,
    /// Shows: the sidebar, as a list label. When: on a meeting's row: audio and its size. At most:
    /// 18 characters. Placeholders: {} the audio's size.
    pub audio: &'static str,
    /// Shows: the sidebar, as a list label. When: on a meeting's row whose audio was deleted.
    /// At most: 18 characters. Placeholders: none.
    pub audio_freed: &'static str,
    /// Shows: the sidebar, as a list label. When: on the row of a recording that ended abnormally.
    /// At most: 18 characters. Placeholders: none.
    pub interrupted: &'static str,
    /// No session in the folder (#775): said without its path; `none_folder` says, under the action, where they stay.
    /// Shows: the window with no meeting, as a heading. When: no meeting in the folder yet.
    /// At most: no limit. Placeholders: none.
    pub none: &'static str,
    /// Shows: the empty pane, a discreet line under its card (#775; D150, v5's p-empty: no path in the pane).
    /// When: no meeting in the folder. At most: one line. Placeholders: none.
    pub none_folder: &'static str,
    /// The sidebar's search (D61): what its field says, and none of the meetings holding what is typed.
    /// No meeting yet: what to do.
    /// Shows: the window with no meeting, as a help line. When: under the empty-state title: how to
    /// start. At most: no limit. Placeholders: none.
    pub none_do: &'static str,
    /// Shows: the window with no meeting, as an error. When: the meetings folder cannot be read.
    /// At most: no limit. Placeholders: {} the folder's whole path as people say it, from their home
    /// (« Dossier personnel / Kitokey ») or from the root (#1232).
    pub list_unread: &'static str,
    /// Shows: the window with no meeting, as a help line. When: under that error: what to do.
    /// At most: no limit. Placeholders: none.
    pub list_unread_do: &'static str,
    /// The settings file cannot be read: said above every page but Settings (#770) — never read since
    /// Kitokey started, then read before and its last settings held.
    /// Shows: a banner above every page but Settings. When: the settings file cannot be read and was
    /// never read since Kitokey started. At most: no limit. Placeholders: none.
    pub settings_banner: &'static str,
    /// Shows: a banner above every page but Settings. When: the settings file cannot be read, read
    /// before, its last settings held. At most: no limit. Placeholders: none.
    pub settings_banner_kept: &'static str,
    /// Shows: the sidebar, as an error. When: the folded/unfolded state could not be saved.
    /// At most: no limit. Placeholders: {} failure sentence.
    pub fold_not_kept: &'static str,
    /// Shows: the agreement before a meeting leaves, as an error. When: sending to the online
    /// service was refused. At most: no limit. Placeholders: {} failure sentence.
    pub agreement_refused: &'static str,
    /// Shows: a meeting's page, as an error. When: a meeting's page could not open. At most: no
    /// limit. Placeholders: {} failure sentence.
    pub meeting_not_opened: &'static str,
    /// Shows: the window, as an error. When: a page failed to render. At most: no limit.
    /// Placeholders: none.
    pub page_not_shown: &'static str,
    /// A recording refused, the trial over (PDR-0005, D83): why and what stays, in one sentence; the one gesture.
    /// Shows: the sidebar, as an error. When: recording refused: the trial is over. At most: no
    /// limit. Placeholders: none.
    pub trial_over: &'static str,
    /// Shows: the sidebar, as a button. When: beside trial_over. At most: about 24 characters.
    /// Placeholders: none.
    pub buy: &'static str,
    /// Shows: the sidebar, as a field's placeholder. When: search field over the meeting list.
    /// At most: about 26 characters. Placeholders: none.
    pub find_meetings: &'static str,
    /// The sidebar folded and brought back (D61): each button's name; the shortcut is added beside.
    /// Shows: the sidebar, as a name for a screen reader. When: icon button (tooltip + screen
    /// reader) that folds the sidebar; shortcut appended. At most: no limit. Placeholders: none.
    pub fold: &'static str,
    /// Shows: any page of the window, as a name for a screen reader. When: icon button (tooltip +
    /// screen reader) that brings the sidebar back. At most: no limit. Placeholders: none.
    pub unfold: &'static str,
    /// Shows: the sidebar, as a status. When: search finds no meeting. At most: no limit.
    /// Placeholders: none.
    pub none_found: &'static str,
    /// One meeting's page.
    /// Shows: any page of the window, as a link. When: back link to the meeting list. At most:
    /// about 16 characters. Placeholders: none.
    pub back: &'static str,
    /// Shows: a meeting's page, as a name for a screen reader. When: icon button (tooltip): open
    /// the meeting's folder in the file manager. At most: no limit. Placeholders: none.
    pub open_folder: &'static str,
    /// Shows: a meeting's page, beside « Ouvrir le dossier »: the icon's name, said and as its tooltip
    /// (D100). When: always. At most: one line. Placeholders: none.
    pub trash_meeting: &'static str,
    /// Shows: a meeting's page, the question in place once the trash's icon is pressed: its title (D100).
    /// When: the icon pressed. At most: one line. Placeholders: none.
    pub trash_ask: &'static str,
    /// Shows: the trash's question, under what it holds: that the system's trash gives it back (D100).
    /// When: always with the question. At most: one line. Placeholders: none.
    pub trash_restore: &'static str,
    /// Shows: the trash's question, its first button, focused first (D100). When: always with the
    /// question. At most: one line, never cut. Placeholders: none.
    pub trash_cancel: &'static str,
    /// Shows: the trash's question, its second button (D100). When: always with the question. At most:
    /// one line, never cut. Placeholders: none.
    pub trash_confirm: &'static str,
    /// Shows: the design system's gallery (D120, `#/gallery`, linked from nowhere): its title. When: the
    /// gallery shown. At most: one line. Placeholders: none.
    pub gallery_title: &'static str,
    /// Shows: the gallery's sections: its buttons, its banners, its dialogs, its engine cards, its chips, its option
    /// cards, its progress, its toasts (D120), its tabs (D123). When: the gallery shown. At most: one line each.
    /// Placeholders: none.
    pub gallery_parts: [&'static str; 9],
    /// Shows: Settings' tabs, in their order — recording, listening and writing, sharing, privacy, general (D123,
    /// ux-ia §2) —, and the gallery's tabs. When: Settings or the gallery shown. At most: about 20 characters each,
    /// the five on one row at 1100 px in French. Placeholders: none.
    pub settings_tabs: [&'static str; 5],
    /// The menu of a meeting's rarer actions (D89): renaming, the trash; « ⋯ » an icon button (D144), this its name and
    /// its tooltip. Shows: a meeting's page, the bar of actions. When: always. At most: about 20 characters, a tooltip's
    /// line. Placeholders: none.
    pub more_actions: &'static str,
    /// D121, criterion 2: « Partager » with no channel set up, and the title of the sheet that adds one, Settings' form
    /// in it. Shows: a meeting's page, « Partager »'s menu, an item; the sheet's title. When: no channel is set up.
    /// At most: about 24 characters. Placeholders: none.
    pub channel_add: &'static str,
    /// Shows: the window, as a format. When: a setting's name before its value: "{}:". At most: no
    /// limit. Placeholders: {} a setting's name.
    pub labelled: &'static str,
    /// Shows: a meeting's page, as a heading. When: heading of the minutes card. At most: about 20
    /// characters. Placeholders: none.
    pub minutes_title: &'static str,
    /// Shows: a meeting's page, as a name for a screen reader. When: name of the transcript card.
    /// At most: about 20 characters. Placeholders: none.
    pub transcript_title: &'static str,
    /// Between a day and its hour: "13 oct. à 12:21", "Oct 13 at 12:21 PM".
    /// Shows: a meeting's page, as a format. When: between a day and its hour. At most: no limit.
    /// Placeholders: none.
    pub at: &'static str,
    /// Shows: a meeting's page, as an error. When: a file of a newer/older format cannot be read.
    /// At most: no limit. Placeholders: none.
    pub unreadable: &'static str,
    /// Shows: Settings, « Modèles », the transcription's step, its label. When: always. At most:
    /// one line. Placeholders: none.
    pub transcription: &'static str,
    /// The sheet of the window's shortcuts (D128), its title. Shows: a dialog opened by « ? ». When:
    /// asked. At most: about 30 characters. Placeholders: none.
    pub keys_title: &'static str,
    /// What each shortcut does, in the sheet's order: Ctrl+R, Ctrl+F, Ctrl+, Ctrl+Maj+C, Ctrl+B, Ctrl+K,
    /// Échap, J, K, « ? » (D128). Shows: the sheet, a row each, after its keys. When: asked. At most: one
    /// line. Placeholders: none.
    pub keys_does: [&'static str; 10],
    /// The keys named in the user's language: Shift, then Escape (D128). Shows: the sheet and the
    /// tooltips, in a shortcut. When: always. At most: 6 characters. Placeholders: none.
    pub keys_named: [&'static str; 2],
    /// Closes the sheet (D128). Shows: the sheet, as its button. When: asked. At most: 12
    /// characters. Placeholders: none.
    pub keys_close: &'static str,
    /// The sheet's two column headers: the keys, then what they do (D128, WCAG 2.2 SC 1.3.1). Shows: the
    /// sheet, atop its table. When: asked. At most: about 10 characters each. Placeholders: none.
    pub keys_heads: [&'static str; 2],
    /// The command palette (D128b): its name, said by its dialog and its field; its two groups, the
    /// actions then the meetings; what is said when nothing matches. Shows: the palette, opened by
    /// Ctrl+K. When: asked. At most: about 40 characters. Placeholders: the last, {} the word typed.
    pub palette: [&'static str; 4],
    /// The sidebar's search by what was said (D127): the headings of its three groups of results, where the words
    /// typed were found — the meetings' titles, their summaries, their transcripts. Shows: the sidebar, while a word
    /// is typed in its search. When: asked. At most: about 20 characters each. Placeholders: none.
    pub found: [&'static str; 3],
    /// The search still reading (D127 c2): said while what it found so far shows, until every meeting is read.
    /// Shows: the sidebar, under the search's results. When: a search not yet complete. At most: about 20 characters.
    /// Placeholders: none.
    pub seeking: &'static str,
    /// A group of the search's results past its first 50 (D127 c2): the button that shows the others.
    /// Shows: the sidebar, at a group's end. When: a group has more than 50 results. At most: about 24 characters.
    /// Placeholders: {} how many more.
    pub found_more: &'static str,
    /// Said of a meeting's title Kitokey took from its summary, never the user's (D127): beside its date, on its page in
    /// words and in its row as the sparkles' name and tooltip. Shows: the sidebar's rows, a meeting's header. When: its
    /// title is the summary's. At most: about 30 characters. Placeholders: none.
    pub title_guessed: &'static str,
    /// Under that heading: what the card is for, and that nothing leaves without a gesture.
    /// Shows: Settings, « Après un enregistrement », « Envoi des comptes rendus », secondary text. When: always. At most: two lines.
    /// Placeholders: none.
    pub destinations_said: &'static str,
    /// The same card with no destination yet. Shows: Settings, in place of the list. When: none is
    /// set up. At most: one line. Placeholders: none.
    pub destinations_none: &'static str,
    /// Each kind of destination, as the list and the choice name it (`posting/v1`'s kinds).
    /// Shows: Settings, a list's choices and each row. When: always. At most: two words each.
    /// Placeholders: none.
    pub destination_kinds: [&'static str; 3],
    /// The three fields' labels: its kind, its name, its address. Shows: Settings, labels. When:
    /// always. At most: a few words each. Placeholders: none.
    pub destination_fields: [&'static str; 3],
    /// Under the address field: what to paste, and that it is kept in the keychain, never shown whole.
    /// Shows: Settings, secondary text. When: always. At most: two lines. Placeholders: none.
    pub destination_address_said: &'static str,
    /// The button that adds it. Shows: Settings, a button. When: always. At most: one word.
    /// Placeholders: none.
    pub destination_add: &'static str,
    /// Said once a destination is added. Shows: Settings, under the fields, as a status. When: after
    /// « Ajouter » kept it. At most: one line. Placeholders: {} the destination's name.
    pub destination_added: &'static str,
    /// The destination not added: why, the failure's sentence after it. Shows: Settings, under the
    /// fields, as a status. When: « Ajouter » refused. At most: one line and the failure's.
    /// Placeholders: {} the failure's sentence (lower-case start).
    pub destination_not_added: &'static str,
    /// Each destination's button in the send panel (PDR-0007 §2). Shows: a meeting's page, the send panel. When:
    /// the panel is open. At most: four words. Placeholders: {} the destination's name.
    pub send_to: &'static str,
    /// A confidential meeting's send asked once more, every time (D119, PDR-0007 §4 as amended on 2026-11-24).
    /// Shows: a meeting's page, the send panel, above « Envoyer » and « Annuler ». When: a destination is chosen
    /// for a confidential meeting. At most: one sentence. Placeholders: {} the destination's name.
    pub send_confidential_ask: &'static str,
    /// The button that sends after the notice. Shows: a meeting's page, the send panel. When: the notice is shown.
    /// At most: one word. Placeholders: none.
    pub send_confirm: &'static str,
    /// The button that closes the panel, nothing sent. Shows: a meeting's page, the send panel. When: the panel is
    /// open. At most: one word. Placeholders: none.
    pub send_cancel: &'static str,
    /// The recording bar, its icon in the sidebar's foot (D89), what it says (D90).
    /// Shows: the sidebar, as a name for a screen reader. When: icon button (tooltip): open the
    /// recording bar. At most: no limit. Placeholders: none.
    pub small: &'static str,
    /// The engine cards' group for writing the summary (D122), its legend. Shows: Settings, the first
    /// run and Redo…, as a group's name. When: the engines that write. At most: about 30 characters.
    /// Placeholders: none.
    pub engine_write: &'static str,
    /// What « Auto » does, on its card (D122; the coordinator, 2026-11-26: never an online fallback).
    /// Shows: an engine card, as its facts. When: « Auto » in Settings and the first run. At most:
    /// about 60 characters. Placeholders: none.
    pub engine_auto_says: &'static str,
    /// The mark on a meeting's first engine card, Settings' own (D122). Shows: an engine card in
    /// Redo…, as a mark. When: the engine Settings name. At most: 12 characters. Placeholders: none.
    pub engine_default: &'static str,
    /// What an engine on this computer is, on the first run's card (D122). Shows: an engine card, as
    /// its facts. When: the first run. At most: about 60 characters. Placeholders: none.
    pub engine_here_says: &'static str,
    /// Where an engine runs (D122). Shows: an engine card, as where it runs. When: an online
    /// service. At most: about 20 characters. Placeholders: none.
    pub engine_online: &'static str,
    /// What an online service does, on the first run's card (D122; V8: what leaves, what stays). Shows:
    /// an engine card, as its facts. When: the first run. At most: about 60 characters. Placeholders:
    /// none.
    pub engine_online_says: &'static str,
    /// An engine's state (D122). Shows: an engine card, as its state. When: usable now. At most: 12
    /// characters. Placeholders: none.
    pub engine_ready: &'static str,
    /// An engine's state (D122, D222): something to do, not a fault — never that a key is missing.
    /// Shows: an engine card, as its state, in a neutral role. When: no online service set up. At most:
    /// about 20 characters. Placeholders: none.
    pub engine_to_set_up: &'static str,
    /// Shows: a meeting's page, as an error. When: per-meeting models unreadable. At most: no
    /// limit. Placeholders: {} failure sentence.
    pub models_not_read: &'static str,
    /// A meeting's own model gone (D91): Settings' choice stands in, as Auto does for a microphone.
    /// By where the one in Settings runs (D225, #969): this computer, a service, any other server.
    /// Shows: a meeting's page and Redo…, as a status. When: per-meeting transcription model
    /// missing. At most: no limit. Placeholders: {} Settings' model; the second, {} the service's name.
    pub models_gone_transcription: [&'static str; 3],
    /// Shows: a meeting's page and Redo…, as a status. When: per-meeting minutes model's provider
    /// no longer configured. At most: no limit. Placeholders: {} Settings' model; the second, {} the service's name.
    pub models_gone_minutes: [&'static str; 3],
    /// A service the meeting chose, not used while it is said confidential (D60).
    /// Shows: the recording bar and Redo…, as a status. When: online service ignored: meeting
    /// confidential. At most: no limit. Placeholders: none.
    pub models_unused_confidential: &'static str,
    /// « Refaire ▾ » on the minutes (D11's sixth board; D121, criterion 3): the dialog's title and note.
    /// Shows: a meeting's page, its Redo dialog, as a heading. When: redo the minutes. At most: no
    /// limit. Placeholders: none.
    pub redo_title: &'static str,
    /// Shows: a meeting's page, its Redo dialog, as a help line. When: current minutes go to trash
    /// once new ones are ready. At most: no limit. Placeholders: none.
    pub redo_note: &'static str,
    /// Shows: a meeting's page, its Redo… panel, as a heading. When: redo the transcript. At most:
    /// no limit. Placeholders: none.
    pub redo_transcript_title: &'static str,
    /// Shows: a meeting's page, its Redo… panel, as a help line. When: what happens to the current
    /// transcript. At most: no limit. Placeholders: none.
    pub redo_transcript_note: &'static str,
    /// Shows: the window's toast, its icon button's name and tooltip (D161). When: a toast is said. At most: one word.
    /// Placeholders: none.
    pub toast_close: &'static str,
    /// Shows: the window's toast, its button (D161). When: a making ended for a meeting not shown: it opens its page.
    /// At most: one word. Placeholders: none.
    pub toast_open: &'static str,
    /// Shows: the window's toast (D161). When: a meeting's summary was written while the window had the focus and
    /// showed another screen. At most: one line. Placeholders: {} the meeting, as its row names it.
    pub minutes_ready_here: &'static str,
    /// Shows: the window's toast (D161). When: a meeting's transcript was made, no summary following it, while the
    /// window had the focus and showed another screen. At most: one line. Placeholders: {} the meeting, as its row names it.
    pub transcript_ready_here: &'static str,
    /// Shows: a meeting's page, its Redo… panel, as an error above its button (#771). When: the redo
    /// could not start. At most: no limit. Placeholders: {} what is wrong and what to do, as the failure
    /// says it.
    pub redo_not_done: &'static str,
    /// Shows: a meeting's page, its transcript's Redo… panel, under its note: the summary is not made
    /// again with it (the decider, 2026-11-18, D113). When: the meeting has a summary. At most: no limit.
    /// Placeholders: none.
    pub redo_keeps_minutes: &'static str,
    /// Shows: a meeting's page, under the summary's line: a language model wrote it ([Store
    /// Policies](https://learn.microsoft.com/en-us/windows/apps/publish/store-policies) 11.16, #1092).
    /// When: a summary is shown. At most: one line. Placeholders: none.
    pub minutes_ai: &'static str,
    /// Shows: a meeting's page, as a button. When: retry a failed step. At most: about 16
    /// characters. Placeholders: none.
    pub try_again: &'static str,
    /// The button that ends what is being made of a meeting, or takes it out of the line (D92).
    /// Shows: a button on a meeting's page, beside what is being made. When: its transcript or minutes
    /// are being made, or waiting in line. At most: no limit. Placeholders: none.
    pub making_cancel: &'static str,
    /// What is left of a meeting's making, in minutes, from the speeds measured here (D92, D232). Shows: in a
    /// meeting's progress card, after the step running. When: both steps' speeds are known, more than thirty
    /// seconds are left, and the step has run 10 s. At most: « about 100 min left ». Placeholders: {} the
    /// minutes, rounded.
    pub making_left: &'static str,
    /// The voices step running, said as the task of a meeting's progress card (D232, D218's screen 11). Shows:
    /// a meeting's page, the card's task line. When: the voices step runs and no other step of the card does.
    /// At most: as written. Placeholders: none.
    pub voices_making: &'static str,
    /// « Essayer sur un exemple » (D126): the example meeting, heard and written as any meeting.
    /// Shows: the empty window, as a button beside the one that records. When: no meeting yet, no
    /// recording runs. At most: about 28 characters. Placeholders: none.
    pub example_try: &'static str,
    /// The first run's third screen (D126, mock-up 1c): the empty window, once the assistant is answered.
    /// Shows: the empty window, as its title. When: a first run just ended, no meeting yet. At most: one
    /// line. Placeholders: none.
    pub ready_title: &'static str,
    /// Shows: the empty window, under `ready_title`. When: as `ready_title`. At most: two lines.
    /// Placeholders: none.
    pub ready_says: &'static str,
    /// Shows: the empty window, as its primary button, which records. When: as `ready_title`. At most:
    /// about 16 characters. Placeholders: none.
    pub ready_record: &'static str,
    /// Shows: Settings, « Modèles », the summary's step, folded « Avancé »: a field's label. When:
    /// an address of one's own. At most: one line. Placeholders: none.
    pub address: &'static str,
    /// The language a meeting is spoken in (D65).
    /// Shows: a meeting's page, as a label. When: row: spoken language. At most: about 20
    /// characters. Placeholders: none.
    pub language_label: &'static str,
    /// Shows: a meeting's page, as a choice of a list: its first, when Settings name a language —
    /// detecting it, `language_detected` says it as Settings do (#1074). When: always. At most:
    /// about 30 characters. Placeholders: {} the language Settings name.
    pub language_default: &'static str,
    /// Shows: Settings, « Modèles », the transcription's step, the language of the meetings, its
    /// first choice. When: Whisper or a service hears. At most: one line. Placeholders: none.
    pub language_detected: &'static str,
    /// Shows: a meeting's page, as an error. When: always. At most: no limit. Placeholders: {}
    /// failure sentence.
    pub language_not_saved: &'static str,
    /// A meeting's own language SpeechAnalyzer does not hear: the one it hears in, said (D65).
    /// Shows: a meeting's page, on a Mac, as a choice of a list. When: {} language — SpeechAnalyzer
    /// hears {}. At most: no limit. Placeholders: {} the language chosen, then the one heard.
    pub language_heard_as: &'static str,
    /// The minutes copied in one click, said in place (D45).
    /// Shows: a meeting's page, as a name for a screen reader. When: icon button (tooltip): copy
    /// minutes. At most: no limit. Placeholders: none.
    pub copy_minutes: &'static str,
    /// Shows: a meeting's page, its Redo… panel, as a help line. When: warning: corrections lost.
    /// At most: no limit. Placeholders: none.
    pub redo_loses_corrections: &'static str,
    /// Shows: a meeting's page and the recording bar, as a help line. When: switch line. At most:
    /// no limit. Placeholders: none.
    pub confidential_says: &'static str,
    /// Shows: the sidebar, as a list label. When: row: confidential. At most: 18 characters.
    /// Placeholders: none.
    pub confidential_chip: &'static str,
    /// Shows: a meeting's page, as a help line. When: data already sent before marking
    /// confidential. At most: no limit. Placeholders: {} list.
    pub confidential_left: &'static str,
    /// Shows: a meeting's page, as a status. When: list item. At most: no limit. Placeholders: {}
    /// host.
    pub confidential_left_sound: &'static str,
    /// Shows: a meeting's page, as a status. When: list item. At most: no limit. Placeholders: {}
    /// host.
    pub confidential_left_transcript: &'static str,
    /// Shows: a meeting's page, as a status. When: list item, its summary sent to a destination (D110,
    /// PDR-0007 §4). At most: no limit. Placeholders: {} the destination's name.
    pub confidential_left_summary: &'static str,
}

pub fn window(language: Language) -> Window {
    match language {
        Language::English => Window {
            sections: "Navigation",
            meetings: "Meetings",
            weight: "{} meetings",
            weight_one: "{} meeting",
            this_week: "This week",
            last_week: "Last week",
            earlier_in: "Earlier in {}",
            undated: "No date",
            minutes: "Summary",
            transcript: "Transcript",
            audio: "Audio · {}",
            audio_freed: "Audio deleted",
            interrupted: "Interrupted",
            none: "No meeting yet.",
            none_folder: "Your meetings stay on this computer.",
            none_do: "To begin, click Start recording, press the keyboard shortcut, or use the Kitokey icon.",
            list_unread: "Can’t read the meetings in {}.",
            list_unread_do: "Make sure the drive is connected and you have access to this folder, then try again.",
            settings_banner: "Settings cannot be read: your meetings are not shown.",
            settings_banner_kept: "Settings cannot be read: the last ones read stay in use, and no change is saved until the file is fixed.",
            fold_not_kept: "The sidebar position won’t be remembered: {}",
            agreement_refused: "Couldn’t send this meeting: {}",
            meeting_not_opened: "Couldn’t open this meeting: {}",
            page_not_shown: "Couldn’t show this page. Try again.",
            trial_over: "Your trial has ended. Your meetings stay yours: you can still read, play and export them.",
            buy: "Buy Kitokey",
            find_meetings: "Search meetings",
            fold: "Hide sidebar",
            unfold: "Show sidebar",
            none_found: "No meetings found.",
            back: "Meetings",
            open_folder: "Open folder",
            trash_meeting: "Move to trash",
            trash_ask: "Move this meeting to the trash?",
            trash_restore: "You can restore it from your system’s trash.",
            trash_cancel: "Cancel",
            trash_confirm: "Move to trash",
            gallery_title: "Components",
            gallery_parts: [
                "Buttons",
                "Banners",
                "Dialogs",
                "Engines",
                "Chips",
                "Option cards",
                "Progress",
                "Toasts",
                "Tabs",
            ],
            settings_tabs: ["Recording", "Listening and writing", "Sharing", "Privacy", "General"],
            more_actions: "More actions",
            channel_add: "Add a channel",
            labelled: "{}:",
            minutes_title: "Summary",
            transcript_title: "Transcript",
            at: "at",
            unreadable: "This version of Kitokey can’t read this file.",
            transcription: "Transcription",
            keys_title: "Keyboard shortcuts",
            keys_does: [
                "Record, or stop",
                "Search in the page",
                "Open Settings",
                "Copy the summary",
                "Fold or unfold the sidebar",
                "Search for an action or a meeting",
                "Go back",
                "Next meeting",
                "Previous meeting",
                "Show these shortcuts",
            ],
            keys_named: ["Shift", "Esc"],
            keys_close: "Close",
            keys_heads: ["Key", "Action"],
            palette: ["Search for an action or a meeting", "Actions", "Meetings", "Nothing matches “{}”"],
            found: ["Titles", "Summaries", "Transcripts"],
            seeking: "Searching…",
            found_more: "Show {} more",
            title_guessed: "Title suggested by Kitokey",
            destinations_said: "The channels you can send a summary to. Nothing is sent unless you ask. A confidential meeting asks you to confirm once more.",
            destinations_none: "No destination yet.",
            destination_kinds: ["Webhook", "Discord", "Slack"],
            destination_fields: ["Kind", "Name", "Webhook address"],
            destination_address_said: by_system!(
                "Paste the channel’s webhook address. It’s kept in Keychain and never shown in full again.",
                "Paste the channel’s webhook address. It’s kept in your keyring and never shown in full again.",
                "Paste the channel’s webhook address. It’s kept in Credential Manager and never shown in full again.",
            ),
            destination_add: "Add",
            destination_added: "Destination {} added.",
            destination_not_added: "Destination not added: {}",
            send_to: "Send to “{}”",
            send_confidential_ask: "This meeting is confidential: its summary will leave this computer for “{}”.",
            send_confirm: "Send",
            send_cancel: "Cancel",
            small: "Recording bar",
            engine_write: "Summary engine",
            engine_auto_says: "Kitokey picks the best engine on this computer. Recommended. Nothing leaves.",
            engine_default: "Default",
            engine_here_says: "Private and free. A little slower.",
            engine_online: "Online",
            engine_online_says: "Faster. Only the text leaves, never the sound.",
            engine_ready: "Ready",
            engine_to_set_up: "To set up",
            models_not_read: "Couldn’t load the models: {}",
            models_gone_transcription: [
                "The transcription engine chosen for this meeting is no longer available. {} takes its place, on this computer.",
                "The transcription engine chosen for this meeting is no longer available. {} takes its place online, through {}.",
                "The transcription engine chosen for this meeting is no longer available. {} takes its place, on the server chosen in Settings.",
            ],
            models_gone_minutes: [
                "The summary service chosen for this meeting is no longer set up. {} takes its place, on this computer.",
                "The summary service chosen for this meeting is no longer set up. {} takes its place online, through {}.",
                "The summary service chosen for this meeting is no longer set up. {} takes its place, on the server chosen in Settings.",
            ],
            models_unused_confidential: "Confidential meeting: the online service isn’t used. Everything stays on this computer.",
            redo_title: "Write the summary again",
            redo_note: "The current summary stays in place until the new one is ready, then goes to the trash.",
            redo_transcript_title: "Write the transcript again",
            redo_transcript_note: "The current transcript stays until the new one is finished, then goes to the trash. If something goes wrong, it’s kept.",
            toast_close: "Close",
            toast_open: "Open",
            minutes_ready_here: "Summary ready for {}.",
            transcript_ready_here: "Transcript ready for {}.",
            redo_not_done: "Not redone: {}",
            redo_keeps_minutes: "The current summary is kept; write it again afterwards if needed.",
            minutes_ai: "Written by AI: read it before you share it.",
            try_again: "Try again",
            making_cancel: "Cancel",
            making_left: "about {} min left",
            voices_making: "Telling the voices apart",
            example_try: "Try it on an example",
            ready_title: "Ready. Record your first call.",
            ready_says: "Kitokey listens to your microphone and the call’s sound, then writes the summary.",
            ready_record: "Record",
            address: "Address (OpenAI-compatible)",
            language_label: "Spoken language",
            language_default: "{}, from Settings",
            language_detected: "Detect automatically",
            language_not_saved: "Language not saved: {}",
            language_heard_as: "{} (SpeechAnalyzer transcribes in {})",
            copy_minutes: "Copy summary",
            redo_loses_corrections: "Your edits to this transcript will be lost.",
            confidential_says: "Nothing leaves this computer",
            confidential_chip: "Confidential",
            confidential_left: "Already sent earlier: {}.",
            confidential_left_sound: "the audio to {}",
            confidential_left_transcript: "the transcript to {}",
            confidential_left_summary: "the summary to “{}”",
        },
        Language::French => Window {
            sections: "Navigation",
            meetings: "Réunions",
            weight: "{} réunions",
            weight_one: "{} réunion",
            this_week: "Cette semaine",
            last_week: "La semaine dernière",
            earlier_in: "Plus tôt en {}",
            undated: "Sans date",
            minutes: "Compte rendu",
            transcript: "Transcription",
            audio: "Audio · {}",
            audio_freed: "Audio supprimé",
            interrupted: "Interrompu",
            none: "Aucune réunion pour l’instant.",
            none_folder: "Vos réunions restent sur cet ordinateur.",
            none_do: "Pour commencer, cliquez sur Démarrer un enregistrement, utilisez le raccourci clavier ou l’icône Kitokey.",
            list_unread: "Impossible de lire les réunions de {}.",
            list_unread_do: "Vérifiez que le disque est branché et que vous avez accès à ce dossier, puis réessayez.",
            settings_banner: "Les réglages ne peuvent pas être lus\u{a0}: vos réunions ne sont pas affichées.",
            settings_banner_kept: "Les réglages ne peuvent pas être lus\u{a0}: les derniers lus restent en usage, et aucun changement n’est enregistré tant que le fichier n’est pas corrigé.",
            fold_not_kept: "La position de la barre latérale ne sera pas mémorisée\u{a0}: {}",
            agreement_refused: "Impossible d’envoyer cette réunion\u{a0}: {}",
            meeting_not_opened: "Impossible d’ouvrir cette réunion\u{a0}: {}",
            page_not_shown: "Impossible d’afficher cette page. Réessayez.",
            trial_over: "Votre essai est terminé. Vos réunions restent à vous\u{a0}: vous pouvez toujours les lire, les écouter et les exporter.",
            buy: "Acheter Kitokey",
            find_meetings: "Rechercher",
            fold: "Masquer la barre latérale",
            unfold: "Afficher la barre latérale",
            none_found: "Aucune réunion trouvée.",
            back: "Réunions",
            open_folder: "Ouvrir le dossier",
            trash_meeting: "Mettre à la corbeille",
            trash_ask: "Mettre cette réunion à la corbeille\u{202f}?",
            trash_restore: "Vous pourrez la restaurer depuis la corbeille de votre système.",
            trash_cancel: "Annuler",
            trash_confirm: "Mettre à la corbeille",
            gallery_title: "Composants",
            gallery_parts: [
                "Boutons",
                "Bandeaux",
                "Dialogues",
                "Moteurs",
                "Pastilles",
                "Cartes d’option",
                "Progression",
                "Messages brefs",
                "Onglets",
            ],
            settings_tabs: ["Enregistrement", "Écoute et rédaction", "Partage", "Confidentialité", "Général"],
            more_actions: "Plus d’actions",
            channel_add: "Ajouter un canal",
            labelled: "{}\u{a0}:",
            minutes_title: "Compte rendu",
            transcript_title: "Transcription",
            at: "à",
            unreadable: "Cette version de Kitokey ne sait pas lire ce fichier.",
            transcription: "Transcription",
            keys_title: "Raccourcis clavier",
            keys_does: [
                "Enregistrer, ou arrêter",
                "Rechercher dans la page",
                "Ouvrir les Réglages",
                "Copier le compte rendu",
                "Replier ou déplier la barre latérale",
                "Rechercher une action ou une réunion",
                "Revenir en arrière",
                "Réunion suivante",
                "Réunion précédente",
                "Afficher ces raccourcis",
            ],
            keys_named: ["Maj", "Échap"],
            keys_close: "Fermer",
            keys_heads: ["Touche", "Action"],
            palette: [
                "Rechercher une action ou une réunion",
                "Actions",
                "Réunions",
                "Rien ne correspond à «\u{a0}{}\u{a0}»",
            ],
            found: ["Titres", "Comptes rendus", "Transcriptions"],
            seeking: "Recherche…",
            found_more: "Afficher {} de plus",
            title_guessed: "Titre proposé par Kitokey",
            destinations_said: "Les canaux où vous pourrez envoyer un compte rendu. Rien n’est envoyé sans votre demande. Une réunion confidentielle vous demande une confirmation de plus.",
            destinations_none: "Aucune destination pour l’instant.",
            destination_kinds: ["Webhook", "Discord", "Slack"],
            destination_fields: ["Type", "Nom", "Adresse du webhook"],
            destination_address_said: by_system!(
                "Collez l’adresse du webhook du canal. Elle est gardée dans le Trousseau d’accès et n’est plus jamais affichée en entier.",
                "Collez l’adresse du webhook du canal. Elle est gardée dans le trousseau de clés et n’est plus jamais affichée en entier.",
                "Collez l’adresse du webhook du canal. Elle est gardée dans le Gestionnaire d’informations d’identification et n’est plus jamais affichée en entier.",
            ),
            destination_add: "Ajouter",
            destination_added: "Destination {} ajoutée.",
            destination_not_added: "Destination non ajoutée\u{a0}: {}",
            send_to: "Envoyer à « {} »",
            send_confidential_ask: "Cette réunion est confidentielle\u{a0}: son compte rendu va quitter cet ordinateur pour «\u{a0}{}\u{a0}».",
            send_confirm: "Envoyer",
            send_cancel: "Annuler",
            small: "Barre d’enregistrement",
            engine_write: "Moteur de rédaction",
            engine_auto_says: "Kitokey choisit le meilleur moteur de cet ordinateur. Recommandé. Rien ne part.",
            engine_default: "Par défaut",
            engine_here_says: "Privé et gratuit. Un peu plus lent.",
            engine_online: "En ligne",
            engine_online_says: "Plus rapide. Seul le texte part, jamais le son.",
            engine_ready: "Prêt",
            engine_to_set_up: "À configurer",
            models_not_read: "Impossible de lire les modèles\u{a0}: {}",
            models_gone_transcription: [
                "Le moteur de transcription choisi pour cette réunion n’est plus disponible\u{a0}: {} le remplace, sur cet ordinateur.",
                "Le moteur de transcription choisi pour cette réunion n’est plus disponible\u{a0}: {} le remplace en ligne, par {}.",
                "Le moteur de transcription choisi pour cette réunion n’est plus disponible\u{a0}: {} le remplace, sur le serveur choisi dans les Réglages.",
            ],
            models_gone_minutes: [
                "Le service choisi pour le compte rendu de cette réunion n’est plus configuré\u{a0}: {} le remplace, sur cet ordinateur.",
                "Le service choisi pour le compte rendu de cette réunion n’est plus configuré\u{a0}: {} le remplace en ligne, par {}.",
                "Le service choisi pour le compte rendu de cette réunion n’est plus configuré\u{a0}: {} le remplace, sur le serveur choisi dans les Réglages.",
            ],
            models_unused_confidential: "Réunion confidentielle\u{a0}: le service en ligne choisi n’est pas utilisé, tout se fait sur cet ordinateur.",
            redo_title: "Refaire le compte rendu",
            redo_note: "Le compte rendu actuel reste en place tant que le nouveau n’est pas prêt, et se retrouve ensuite dans la corbeille.",
            redo_transcript_title: "Refaire la transcription",
            redo_transcript_note: "La transcription actuelle reste en place jusqu’à ce que la nouvelle soit terminée, puis va à la corbeille. En cas d’échec, elle est conservée.",
            toast_close: "Fermer",
            toast_open: "Ouvrir",
            minutes_ready_here: "Compte rendu prêt pour {}.",
            transcript_ready_here: "Transcription prête pour {}.",
            redo_not_done: "Pas refait\u{a0}: {}",
            redo_keeps_minutes: "Le compte rendu actuel est gardé\u{202f}; refaites-le ensuite si besoin.",
            minutes_ai: "Rédigé par une IA\u{a0}: relisez-le avant de le partager.",
            try_again: "Réessayer",
            making_cancel: "Annuler",
            making_left: "environ {}\u{a0}min restantes",
            voices_making: "Distinction des voix",
            example_try: "Essayer sur un exemple",
            ready_title: "Prêt. Enregistrez votre premier appel.",
            ready_says: "Kitokey écoute votre micro et le son de l’appel, puis écrit le compte rendu.",
            ready_record: "Enregistrer",
            address: "Adresse (compatible OpenAI)",
            language_label: "Langue parlée",
            language_default: "{}, selon les Réglages",
            language_detected: "Détection automatique",
            language_not_saved: "Langue non enregistrée\u{a0}: {}",
            language_heard_as: "{} (SpeechAnalyzer transcrit en {})",
            copy_minutes: "Copier le compte rendu",
            redo_loses_corrections: "Vos corrections de cette transcription seront perdues.",
            confidential_says: "Rien ne quitte cet ordinateur",
            confidential_chip: "Confidentielle",
            confidential_left: "Déjà envoyé auparavant\u{a0}: {}.",
            confidential_left_sound: "le son à {}",
            confidential_left_transcript: "la transcription à {}",
            confidential_left_summary: "le compte rendu à « {} »",
        },
    }
}
