//! The window's words for the minutes and what is being made.

use super::*;

/// The window's words. A `{}` is where the window puts a number, a size or a month: it formats
/// those itself, in the language named by `locale`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Window {
    /// Shows: a meeting's page, as an error. When: "Try again" on a failed step was refused.
    /// At most: no limit. Placeholders: {} failure sentence.
    pub again_refused: &'static str,
    /// The dates the summary's actions name, its count beside it. Shows: a meeting's page, the bar of actions, a
    /// button. When: a date is found in the summary's actions. At most: about 12 characters. Placeholders: none.
    pub meeting_dates: &'static str,
    /// The minutes' maker: the model, the provider, when.
    /// Shows: a meeting's page, as a status. When: under minutes: the model that wrote them.
    /// At most: no limit. Placeholders: {} model name.
    pub written_by: &'static str,
    /// Its provider, when known, said after the model.
    /// Shows: a meeting's page, as a status. When: appended after written_by: the provider.
    /// At most: no limit. Placeholders: {} provider.
    pub written_via: &'static str,
    /// Shows: a meeting's page, the summary's maker line: that day and hour first, their model after —
    /// "Compte rendu du 13 nov. à 09:45 · Qwen3 8B" (D93). When: the summary says when it was made.
    /// At most: one line. Placeholders: {} the day and hour, in local time, without the year.
    pub minutes_of: &'static str,
    /// The voices step (ADR-0023, D202). Shows: Settings, « Moteurs », under the models, a switch: its name, then its
    /// line under it. When: always. At most: one line for the name, the line wraps. Placeholders: none.
    pub voices_told: [&'static str; 2],
    /// Shows: a meeting's page, as a status. When: minutes card, none yet. At most: no limit.
    /// Placeholders: none.
    pub no_minutes: &'static str,
    /// Shows: a meeting's page, as a status (D150, the UX audit's m5). When: minutes card, the
    /// meeting still recording. At most: no limit. Placeholders: none.
    pub minutes_at_stop: &'static str,
    /// Shows: Settings, « Modèles », the transcription's step, that state. When: the model chosen
    /// is Kitokey's and not here yet. At most: one line. Placeholders: none.
    pub model_missing: &'static str,
    /// One the user named, not on this computer: theirs, nothing offered (D36).
    /// Shows: Settings, « Modèles », the transcription's step, that state, as an error. When: a
    /// model the user named is not on this computer (D36). At most: no limit. Placeholders: none.
    pub model_named_missing: &'static str,
    /// Shows: Settings, « Modèles », the transcription's step, that state. When: the model is being
    /// downloaded. At most: one line. Placeholders: none.
    pub model_coming: &'static str,
    /// Shows: Settings, as a button, its size beside it (D165, D222). When: download
    /// the transcription model. At most: 28 characters (D165). Placeholders: none.
    pub model_offer: &'static str,
    /// Shows: Settings, « Modèles », models to download, a model's button. When: it is not on this
    /// computer. At most: one line. Placeholders: none.
    pub offered_fetch: &'static str,
    /// Shows: a meeting's summary card and Settings' list of models to download, as a button (D143), its
    /// size in the caption under it (D165). When: `kitokey-llm`'s summary engine is not here and can be
    /// fetched. At most: 28 characters (D165). Placeholders: none.
    pub llm_offer: &'static str,
    /// Shows: the sidebar, a line with its share and « Cancel » (D222, D218's screen 9). When: a model is being
    /// downloaded. At most: 30 characters. Placeholders: none.
    pub engines_arriving: &'static str,
    /// Shows: that line's tooltip (D222). When: a model is being downloaded. At most: one line. Placeholders: none.
    pub engines_record_now: &'static str,
    /// Shows: the sidebar, the same line, with « Resume » (D222). When: a download stopped short of the default
    /// model. At most: 24 characters. Placeholders: none.
    pub engines_stopped: &'static str,
    /// Shows: the sidebar, that line's button (D222). When: a download stopped short of the default model. At most:
    /// 12 characters. Placeholders: none.
    pub engines_resume: &'static str,
    /// Shows: Settings' list of models, a chip beside a model on disk (D222). When: it is the model in use. At most:
    /// 12 characters. Placeholders: none.
    pub model_in_use: &'static str,
    /// Shows: Settings' list of models, the name of a model's delete button, for a screen reader and its tooltip
    /// (D222). When: the model is on disk. At most: one line. Placeholders: {} the model's name.
    pub model_delete_named: &'static str,
    /// Shows: the title of the dialog that asks before deleting a model (D222, PDR-0008). When: its delete button
    /// is pressed. At most: one line. Placeholders: {} the model's name.
    pub model_delete_ask: &'static str,
    /// Shows: that dialog, what it says (D222). When: its delete button is pressed. At most: two lines.
    /// Placeholders: {} its size.
    pub model_delete_frees: &'static str,
    /// Shows: that dialog, after what it says (D222). When: the model is the one in use, and not the recommended one. At most: one line.
    /// Placeholders: none.
    pub model_delete_in_use: &'static str,
    /// Shows: that dialog, after what it says (D222). When: the model is the one in use and the recommended one:
    /// nothing takes its place. At most: one line. Placeholders: none.
    pub model_delete_waits: &'static str,
    /// Shows: that dialog, after what it says (D222). When: the model is the one in use, and the recommended one is
    /// not on this computer. At most: one line. Placeholders: none.
    pub model_delete_later: &'static str,
    /// Shows: that dialog, after what it says (D222). When: the model is the one Kitokey writes summaries with.
    /// At most: one line. Placeholders: none.
    pub model_delete_writes: &'static str,
    /// Shows: that dialog, after what it says (D241). When: the model is the one that tells the voices apart. At most: one
    /// line. Placeholders: none.
    pub model_delete_tells: &'static str,
    /// Shows: that dialog, what it says (D241). When: the model left the signed list. At most: two lines.
    /// Placeholders: {} its size.
    pub model_left_frees: &'static str,
    /// Shows: Settings › Engines, under a model's name on its row (D241). When: it left the signed list and is still on
    /// this computer. At most: one line. Placeholders: none.
    pub model_left: &'static str,
    /// Shows: Settings › Engines, a step's block, beside the download of the recommended model (D241). When: the one in
    /// use left the signed list. At most: one line. Placeholders: none.
    pub model_newer: &'static str,
    /// Shows: the row of a model, in place of its size (D222). When: its deletion was refused. At most: two lines.
    /// Placeholders: {} why.
    pub model_delete_refused: &'static str,
    /// Shows: that dialog, its destructive button (D222, PDR-0008). When: its delete button is pressed. At most:
    /// 12 characters. Placeholders: none.
    pub model_delete_confirm: &'static str,
    /// Shows: in the box of a model's button pressed, become its progress (D165). When: the model is being
    /// downloaded. At most: 5 characters. Placeholders: {} how far, in percent.
    pub fetch_share: &'static str,
    /// Shows: the name of that progress, for a screen reader (D165). When: the transcription model is being
    /// downloaded. At most: one line. Placeholders: none.
    pub fetching_hearing: &'static str,
    /// Shows: the name of that progress, for a screen reader (D165). When: the summary engine is being
    /// downloaded. At most: one line. Placeholders: none.
    pub fetching_writing: &'static str,
    /// Shows: a confidential meeting's summary card, before the button that fetches the summary
    /// engine (D143). When: its model is not here, and the engine can be fetched. At most: one line.
    /// Placeholders: none.
    pub llm_needed: &'static str,
    /// When an application takes the microphone (D30): its name and line, as board 4 has them.
    /// Shows: Settings, « Général », a list: its name, then its line under it (D30). When: always.
    /// At most: one line for the name, the line wraps. Placeholders: none.
    pub offer: [&'static str; 2],
    /// Under a making not made, in developer mode: what its program said ({}).
    /// Shows: a meeting's page, as a status. When: developer mode: raw program message under a
    /// failure. At most: no limit. Placeholders: {} raw text.
    pub program_said: &'static str,
    /// Shows: a meeting's page, as a note under its summary (D109). When: a folder is chosen and the
    /// meeting is confidential, so never written there (D60). At most: one line. Placeholders: none.
    pub export_confidential: &'static str,
    /// How far they came (D227). Shows: beside `first_getting`. When: they download. At most: about 25 characters.
    /// Placeholders: {} the size come, {} the whole size.
    pub first_got: &'static str,
    /// How far a model came and how long is left (D126). Shows: under a model's progress. When: it downloads.
    /// At most: about 40 characters. Placeholders: {} the size come, {} the whole size, {} the time left.
    pub first_got_left: &'static str,
    /// Shows: « Vérifier le son », as a name for a screen reader. When: icon button (tooltip):
    /// close panel. At most: no limit. Placeholders: none.
    pub check_close: &'static str,
    /// « Dates mentionnées » (D115, D260): the dates a summary's lines name, offered to the user's calendar.
    /// Shows: a meeting's page, a button under its actions, and the panel's title. When: an action's by when,
    /// or a line of another section, names a date. At most: one line. Placeholders: none.
    pub dates_open: &'static str,
    /// Shows: « Dates mentionnées »'s name and tooltip once it shows its count (#1239), the count first — what the
    /// button shows is where its name begins (WCAG 2.5.3, axe's label-content-name-mismatch). When: one date, then
    /// several. At most: one line. Placeholders: {} the count.
    pub dates_counted: [&'static str; 2],
    /// Shows: the « Dates mentionnées » panel, under its title. When: it is open. At most: two lines.
    /// Placeholders: none.
    pub dates_says: &'static str,
    /// Shows: the « Dates mentionnées » panel, the label of the day the dates are read against. When: it is
    /// open. At most: about 20 characters. Placeholders: none.
    pub dates_day: &'static str,
    /// Shows: the « Dates mentionnées » panel, beside the meeting's day. When: dates fall after the two weeks drawn
    /// under it, one, then several (D264). At most: about 20 characters. Placeholders: {} how many.
    pub dates_later: [&'static str; 2],
    /// Shows: the « Dates mentionnées » panel, above its cards. When: two dates at least (D264). At most: about 20
    /// characters. Placeholders: {} how many.
    pub dates_count: &'static str,
    /// Shows: the « Dates mentionnées » panel, a button above its cards. When: one date at least is not chosen, then
    /// every one is (D264). At most: about 20 characters. Placeholders: none.
    pub dates_all: [&'static str; 2],
    /// Shows: the « Dates mentionnées » panel, on a date's card, what opens the passage it was said in. When: the
    /// transcript holds it (D264). At most: about 25 characters. Placeholders: none.
    pub dates_heard: &'static str,
    /// Shows: the « Dates mentionnées » panel, on a date's card, as a status. When: it was opened in Google Calendar,
    /// then saved in a file (D264). At most: one line. Placeholders: none, then {} the file's name.
    pub dates_done: [&'static str; 2],
    /// Shows: the « Dates mentionnées » panel, a button. When: always, no date chosen, then one, then several (D264); a
    /// confidential meeting's asked again first (PDR-0007 §4). At most: about 34 characters. Placeholders: {} how many.
    pub dates_google: [&'static str; 3],
    /// Shows: the « Dates mentionnées » panel, the question asked when a confidential meeting's dates are to go to
    /// Google Calendar, before « Ouvrir » or « Annuler » (PDR-0007 §4, #1319): all that leaves (each date, its
    /// passage, the person it concerns, the meeting's title), and where. When: a confidential meeting, each time.
    /// At most: about 180 characters. Placeholders: none.
    pub dates_confidential_ask: &'static str,
    /// Shows: the « Dates mentionnées » panel, a button. When: always, a confidential meeting's too. At most: about
    /// 40 characters. Placeholders: none.
    pub dates_ics: &'static str,
    /// Shows: the « Dates mentionnées » panel, as a status. When: the `.ics` is written. At most: one line.
    /// Placeholders: {} the file's name.
    pub dates_saved: &'static str,
    /// Shows: a meeting's page, the summary's line of provenance, after who wrote it. When: the
    /// minutes name their format. At most: about 30 characters. Placeholders: {} the format's name.
    pub minutes_format: &'static str,
    /// Shows: the recording bar and Redo…, as a choice of a list; a meeting's page, after the model
    /// of minutes this computer wrote (#1080). When: appended to a local model's name. At most:
    /// about 20 characters. Placeholders: none.
    pub on_computer: &'static str,
    /// Shows: a meeting's progress card, its sentence (#1070, D263). When: the summary shown was made on the
    /// other version of the transcript — gone back to without its own summary. At most: no limit.
    /// Placeholders: none.
    pub minutes_other_version: &'static str,
    /// What a meeting lacks, offered on its page; what is said once asked; where a step ran.
    /// Shows: a meeting's page, as a button. When: meeting lacks minutes. At most: about 30
    /// characters. Placeholders: none.
    pub make_minutes: &'static str,
    /// Shows: a meeting's page, the button beside the summary's list of models, its transcript whole and
    /// no summary yet (D93): « Faire le compte rendu avec Qwen3 14b ». When: a model is chosen there or
    /// named by Settings; else `make_minutes`. At most: no limit. Placeholders: {} the model, as people say it.
    pub make_minutes_with: &'static str,
    /// Shows: under a summary's section title, in the soft colour (#1234). When: the section was made with
    /// nothing in it. At most: 20 characters. Placeholders: none.
    pub section_empty: &'static str,
    /// What is made in the background, said on the pages (D25): the minutes being written (by,
    /// for how long), waiting their turn ({} before), waiting for the user's agreement to send them
    /// ({} the host) with the way to give it, not written ({} the reason); on a list's row.
    /// Shows: a meeting's page, as a status. When: minutes being written (followed by model and
    /// elapsed time). At most: no limit. Placeholders: none.
    pub minutes_making: &'static str,
    /// Shows: in its place. When: the model that writes has been loading for 10 s or more, on a slow disk. At most: one
    /// line. Placeholders: none.
    pub minutes_loading: &'static str,
    /// Shows: a meeting's page, as a status. When: queued. At most: no limit. Placeholders: {}
    /// number before it.
    pub minutes_waiting: &'static str,
    /// Shows: a meeting's page, as a status. When: waiting for consent. At most: no limit.
    /// Placeholders: {} host.
    pub minutes_awaiting: &'static str,
    /// Shows: a meeting's page, as a link. When: opens the consent page. At most: about 24
    /// characters. Placeholders: none.
    pub agree_open: &'static str,
    /// Shows: a meeting's progress card, « Try again »'s whole name, read aloud (#933, D263). When: the transcript was
    /// not made. At most: no limit. Placeholders: none.
    pub transcript_try_again: &'static str,
    /// Shows: a meeting's progress card, « Try again »'s whole name, read aloud (#933, D263). When: the summary was
    /// not made. At most: no limit. Placeholders: none.
    pub minutes_try_again: &'static str,
    /// Shows: a meeting's page, its transcript's card, as a button (#933), its size and host in the caption
    /// under it (D145, D165). When: the model is missing; once fetched, the transcript is made. At most: 28
    /// characters (D165). Placeholders: none.
    pub transcript_fetch_then: &'static str,
    /// Shows: the sidebar, as a list label. When: row: minutes being written. At most: 18
    /// characters. Placeholders: none.
    pub chip_making: &'static str,
    /// Shows: the sidebar, a row's ring, as its accessible name and tooltip (D159 3). When: row: minutes being
    /// written. At most: 24 characters. Placeholders: none.
    pub ring_making: &'static str,
    /// Shows: the sidebar, as a list label. When: row: queued. At most: 18 characters.
    /// Placeholders: none.
    pub chip_waiting: &'static str,
    /// Shows: the sidebar, as a list label. When: row: consent needed. At most: 18 characters.
    /// Placeholders: none.
    pub chip_awaiting: &'static str,
    /// Shows: the sidebar, as a list label. When: row: transcript being made. At most: 18
    /// characters. Placeholders: none.
    pub chip_transcribing: &'static str,
    /// Shows: the sidebar, as a list label. When: row: minutes failed. At most: 18 characters.
    /// Placeholders: none.
    pub chip_failed: &'static str,
    /// Shows: a meeting's chip, in the list and on its page (#772). When: its minutes are kept and the
    /// last Refaire… of them failed. At most: one line. Placeholders: none.
    pub chip_redo_failed: &'static str,
    /// Shows: a meeting's page, the minutes' state, before the cause when there is one (#772). When:
    /// its minutes are kept and the last Refaire… of them failed. At most: no limit. Placeholders: none.
    pub minutes_redo_failed: &'static str,
    /// The same for the transcript: being made (by, for how long), not made ({} the reason).
    /// Shows: a meeting's page, as a status. When: transcript being made. At most: no limit.
    /// Placeholders: none.
    pub transcript_making: &'static str,
    /// Shows: the sidebar, as a list label. When: row: transcript failed. At most: 18 characters.
    /// Placeholders: none.
    pub chip_transcript_failed: &'static str,
    /// A transcript waiting for the default Whisper model: offered in the menu, or coming.
    /// Shows: a meeting's page, the transcript's card. When: the transcript waits for Kitokey's
    /// Whisper model. At most: no limit. Placeholders: none.
    pub transcript_model_needed: &'static str,
    /// Shows: a meeting's page, the transcript's card. When: the transcript waits for Kitokey's
    /// Whisper model, being downloaded. At most: no limit. Placeholders: none.
    pub transcript_model_coming: &'static str,
    /// « Annuler » refused — its meeting gone meanwhile (D92). Shows: a meeting's page, beside the
    /// making's line, until the next gesture on it. When: the shell refused to end or take out the
    /// making. At most: no limit. Placeholders: {} why it was refused.
    pub making_cancel_failed: &'static str,
    /// The voices step's name among the card's steps (D232), beside « Transcription » and « Compte rendu ».
    /// Shows: a meeting's progress card. When: the voices step runs, or follows the transcript. At most: as
    /// written. Placeholders: none.
    pub step_voices: &'static str,
    /// A step's state once done, after its name, agreeing with it: the transcript's, the voices', the
    /// summary's (D232). Shows: a meeting's progress card, beside a check. When: that step is done while
    /// another runs. At most: as written. Placeholders: none.
    pub step_done: [&'static str; 3],
    /// A step's state while it runs, after its name (D232). Shows: a meeting's progress card. When: that
    /// step runs. At most: as written. Placeholders: none.
    pub step_running: &'static str,
    /// A step's state while it waits for the one before, after its name (D232). Shows: a meeting's progress
    /// card. When: that step is to come. At most: as written. Placeholders: none.
    pub step_next: &'static str,
    /// Said on its page once the user cancelled its transcript, or its minutes: what was there stays.
    /// Shows: a meeting's page, where its transcript is. When: the user cancelled its transcript.
    /// At most: no limit. Placeholders: none.
    pub transcript_stopped: &'static str,
    /// Shows: a meeting's page, where its minutes are. When: the user cancelled its minutes.
    /// At most: no limit. Placeholders: none.
    pub minutes_stopped: &'static str,
    /// Shows: a meeting's progress card, a step's state after its name (D263). When: that step was never made.
    /// At most: about 25 characters. Placeholders: none.
    pub step_todo: &'static str,
    /// Shows: a meeting's progress card, a step's state after its name (D263). When: it no longer matches the transcript shown.
    /// At most: about 25 characters. Placeholders: none.
    pub step_stale: &'static str,
    /// Shows: a meeting's progress card, a step's state after its name (D263). When: its last making failed.
    /// At most: about 25 characters. Placeholders: none.
    pub step_failed: &'static str,
    /// Shows: a meeting's progress card, a step's state after its name (D263). When: the voices step is off in Settings.
    /// At most: about 25 characters. Placeholders: none.
    pub step_off: &'static str,
    /// Shows: a meeting's progress card, a step's state after its name (D263). When: one person spoke on the call, or none.
    /// At most: about 25 characters. Placeholders: none.
    pub step_alone: &'static str,
    /// The steps' list, named for assistive technologies (D263). Shows: a meeting's progress card, read aloud. When: the
    /// card is there. At most: as written. Placeholders: none.
    pub steps_named: &'static str,
    /// Shows: a meeting's progress card, its sentence (D263). When: every step ended and matches, for four seconds.
    /// At most: no limit. Placeholders: none.
    pub steps_ready: &'static str,
    /// Shows: a meeting's progress card, its sentence (D62, D263). When: minutes older than transcript corrections.
    /// At most: no limit. Placeholders: none.
    pub corrected_since: &'static str,
    /// Shows: a meeting's progress card, its sentence (D263). When: the voices were told on another transcript.
    /// At most: no limit. Placeholders: none.
    pub voices_other_version: &'static str,
    /// Shows: a meeting's progress card, its sentence (D263). When: neither the voices nor the summary were made on the
    /// transcript shown. At most: no limit. Placeholders: none.
    pub both_other_version: &'static str,
    /// Shows: a meeting's progress card, its sentence (D263). When: the voices step failed. At most: no limit.
    /// Placeholders: none.
    pub voices_not_told: &'static str,
    /// Shows: a meeting's progress card, the button beside a step no longer matching (D263). When: nothing makes its
    /// transcript. At most: about 10 characters. Placeholders: none.
    pub step_again: &'static str,
    /// That button's whole name, which begins with its word (WCAG 2.2, 2.5.3): the voices', the summary's (D263).
    /// Shows: the same button, read aloud. When: the same. At most: no limit. Placeholders: none.
    pub step_again_named: [&'static str; 2],
    /// Shows: a meeting's progress card, « Try again »'s whole name, which begins with its word (D263). When: the voices
    /// step failed. At most: no limit. Placeholders: none.
    pub voices_try_again: &'static str,
    /// Shows: a meeting's page, as an error. When: copy failed. At most: no limit. Placeholders:
    /// none.
    pub minutes_not_copied: &'static str,
    /// Shows: a meeting's page, as an error. When: confidential + Kitokey's own engine's model not here, nor offered. At most: no
    /// limit. Placeholders: none.
    pub confidential_engine_missing: &'static str,
    /// Shows: a meeting's page, a link under its summary to Settings at « Après un enregistrement » (D227). When: the
    /// first summary's page alone. At most: one line. Placeholders: none.
    pub after_offer: &'static str,
}

pub fn window(language: Language) -> Window {
    match language {
        Language::English => Window {
            again_refused: "Couldn’t try again: {}",
            meeting_dates: "Calendar",
            written_by: "Written by {}",
            written_via: ", via {}",
            minutes_of: "Summary of {}",
            voices_told: [
                "Tell the others’ voices apart",
                "After the call, Kitokey asks how many people spoke, then marks each voice on the call’s lines: “Voice 1”, “Voice 2” and so on. On this computer, nothing leaves.",
            ],
            no_minutes: "No summary yet.",
            minutes_at_stop: "The summary will be written when you stop.",
            model_missing: "Not downloaded yet.",
            model_named_missing: "Not found on this computer. Put the file back or choose another model.",
            model_coming: "Downloading…",
            model_offer: "Download",
            offered_fetch: "Download",
            llm_offer: "Download the engine",
            engines_arriving: "Getting the engines ready",
            engines_record_now: "You can already record.",
            engines_stopped: "Download stopped",
            engines_resume: "Resume",
            model_in_use: "In use",
            model_delete_named: "Delete {}",
            model_delete_ask: "Delete {}?",
            model_delete_frees: "It frees {}. You can download it again later.",
            model_delete_in_use: "“Recommended” takes its place.",
            model_delete_waits: "Transcripts that use it will wait until you download it again.",
            model_delete_later: "“Recommended” takes its place once downloaded.",
            model_delete_writes: "Summaries written on this computer need it.",
            model_delete_tells: "Telling the voices apart needs it.",
            model_left_frees: "It frees {}. You won’t be able to download it again.",
            model_left: "No longer offered",
            model_newer: "A newer engine is available",
            model_delete_refused: "Couldn’t delete: {}",
            model_delete_confirm: "Delete",
            fetch_share: "{}%",
            fetching_hearing: "Setting up transcription",
            fetching_writing: "Downloading the summary engine",
            llm_needed: "This summary is written on this computer. Download its engine once.",
            offer: [
                "When an app uses the microphone",
                "Usually a call starting. Kitokey never records without you knowing.",
            ],
            program_said: "Technical details: {}",
            export_confidential: "Confidential: not exported.",
            first_got: "{} of {}",
            first_got_left: "{} of {} · about {}",
            check_close: "Close",
            dates_open: "Dates mentioned",
            dates_counted: ["{} date mentioned", "{} dates mentioned"],
            dates_says: "Tick the ones to put in your calendar. Nothing leaves this computer until you choose where.",
            dates_day: "Meeting day",
            dates_later: ["and 1 later", "and {} later"],
            dates_count: "{} dates",
            dates_all: ["Select all", "Select none"],
            dates_heard: "What was said",
            dates_done: ["Opened in Google Calendar", "Saved in {}"],
            dates_google: [
                "Open in Google Calendar",
                "Open 1 date in Google Calendar",
                "Open {} dates in Google Calendar",
            ],
            dates_confidential_ask: "This meeting is confidential: its dates, each with the words it was said in, the person it concerns and the meeting’s title, will leave this computer for Google Calendar.",
            dates_ics: "Calendar file (.ics)",
            dates_saved: "Saved in {}.",
            minutes_format: "{} format",
            on_computer: "on this computer",
            minutes_other_version: "The summary was made from another version of the transcript.",
            make_minutes: "Write summary",
            make_minutes_with: "Write summary with {}",
            section_empty: "Nothing noted",
            minutes_making: "Writing summary",
            minutes_loading: "Preparing the summary engine",
            minutes_waiting: "Queued · {} ahead",
            minutes_awaiting: "Waiting for your OK to send to {}",
            agree_open: "Review",
            transcript_try_again: "Try again: the transcript",
            minutes_try_again: "Try again: the summary",
            transcript_fetch_then: "Set up transcription",
            chip_making: "Summary…",
            ring_making: "Summary in progress",
            chip_waiting: "Waiting",
            chip_awaiting: "Needs OK",
            chip_transcribing: "Transcript…",
            chip_failed: "Summary failed",
            chip_redo_failed: "Redo failed",
            minutes_redo_failed: "The last redo failed. The summary shown is the one before it.",
            transcript_making: "Transcribing",
            chip_transcript_failed: "Transcript failed",
            transcript_model_needed: "Waiting for the transcription model.",
            transcript_model_coming: "Waiting for the transcription model (downloading).",
            making_cancel_failed: "Kitokey could not cancel: {}",
            step_voices: "Voices",
            step_done: ["done", "done", "done"],
            step_running: "in progress",
            step_next: "next",
            transcript_stopped: "Transcription stopped. You can start it again, with another model if you like.",
            minutes_stopped: "Minutes stopped. You can start them again, with another model if you like.",
            step_todo: "to do",
            step_stale: "out of date",
            step_failed: "failed",
            step_off: "off in Settings",
            step_alone: "nobody to tell apart",
            steps_named: "The meeting’s steps",
            steps_ready: "Everything is up to date.",
            corrected_since: "The transcript was edited after the summary was written.",
            voices_other_version: "The voices were told apart on another version of the transcript.",
            both_other_version: "The voices and the summary were made from another version of the transcript.",
            voices_not_told: "The voices couldn’t be told apart. The transcript is unchanged.",
            step_again: "Redo",
            step_again_named: ["Redo the voices", "Redo the summary"],
            voices_try_again: "Try again: the voices",
            minutes_not_copied: "Couldn’t copy the summary.",
            confidential_engine_missing: "The summary engine is missing, so the summary will wait.",
            after_offer: "Change what happens after a recording",
        },
        Language::French => Window {
            again_refused: "Impossible de relancer\u{a0}: {}",
            meeting_dates: "Agenda",
            written_by: "Rédigé par {}",
            written_via: ", via {}",
            minutes_of: "Compte rendu du {}",
            voices_told: [
                "Distinguer les voix des autres",
                "Après l’appel, Kitokey demande combien de personnes parlaient, puis marque chaque voix sur les lignes de l’appel\u{a0}: «\u{a0}Voix 1\u{a0}», «\u{a0}Voix 2\u{a0}» et ainsi de suite. Sur cet ordinateur, rien ne part.",
            ],
            no_minutes: "Pas encore de compte rendu.",
            minutes_at_stop: "Le compte rendu s’écrira à l’arrêt.",
            model_missing: "Pas encore téléchargé.",
            model_named_missing: "Introuvable sur cet ordinateur. Remettez le fichier à sa place ou choisissez un autre modèle.",
            model_coming: "Téléchargement en cours…",
            model_offer: "Télécharger",
            offered_fetch: "Télécharger",
            llm_offer: "Télécharger le moteur",
            engines_arriving: "Préparation des moteurs",
            engines_record_now: "Vous pouvez déjà enregistrer.",
            engines_stopped: "Téléchargement arrêté",
            engines_resume: "Reprendre",
            model_in_use: "Utilisé",
            model_delete_named: "Supprimer {}",
            model_delete_ask: "Supprimer {}\u{202f}?",
            model_delete_frees: "Cela libère {}. Vous pourrez le télécharger de nouveau plus tard.",
            model_delete_in_use: "«\u{a0}Recommandé\u{a0}» prend sa place.",
            model_delete_waits: "Les transcriptions qui l’utilisent attendront son téléchargement.",
            model_delete_later: "«\u{a0}Recommandé\u{a0}» prendra sa place une fois téléchargé.",
            model_delete_writes: "Les comptes rendus écrits sur cet ordinateur en ont besoin.",
            model_delete_tells: "Distinguer les voix en a besoin.",
            model_left_frees: "Cela libère {}. Vous ne pourrez plus le télécharger.",
            model_left: "N’est plus proposé",
            model_newer: "Un moteur plus récent est disponible",
            model_delete_refused: "Impossible de supprimer\u{a0}: {}",
            model_delete_confirm: "Supprimer",
            fetch_share: "{}\u{202f}%",
            fetching_hearing: "Préparation de la transcription",
            fetching_writing: "Téléchargement du moteur de rédaction",
            llm_needed: "Ce compte rendu s’écrit sur cet ordinateur. Téléchargez son moteur une seule fois.",
            offer: [
                "Quand une application utilise le micro",
                "Le plus souvent, un appel qui commence. Kitokey n’enregistre jamais à votre insu.",
            ],
            program_said: "Détail technique\u{a0}: {}",
            export_confidential: "Confidentielle\u{a0}: pas exportée.",
            first_got: "{} sur {}",
            first_got_left: "{} sur {} · environ {}",
            check_close: "Fermer",
            dates_open: "Dates mentionnées",
            dates_counted: ["{} date mentionnée", "{} dates mentionnées"],
            dates_says: "Cochez celles à mettre dans votre agenda. Rien ne quitte cet ordinateur avant que vous choisissiez où.",
            dates_day: "Jour de la réunion",
            dates_later: ["et 1 plus tard", "et {} plus tard"],
            dates_count: "{} dates",
            dates_all: ["Tout choisir", "Ne rien choisir"],
            dates_heard: "Ce qui a été dit",
            dates_done: ["Ouverte dans Google Agenda", "Enregistrée dans {}"],
            dates_google: [
                "Ouvrir dans Google Agenda",
                "Ouvrir 1 date dans Google Agenda",
                "Ouvrir {} dates dans Google Agenda",
            ],
            dates_confidential_ask: "Cette réunion est confidentielle\u{a0}: ses échéances, avec la phrase où chacune a été dite, la personne concernée et le titre de la réunion, vont quitter cet ordinateur pour Google Agenda.",
            dates_ics: "Fichier d’agenda (.ics)",
            dates_saved: "Enregistré dans {}.",
            minutes_format: "Format «\u{a0}{}\u{a0}»",
            on_computer: "sur cet ordinateur",
            minutes_other_version: "Le compte rendu a été fait sur une autre version de la transcription.",
            make_minutes: "Rédiger le compte rendu",
            make_minutes_with: "Rédiger le compte rendu avec {}",
            section_empty: "Rien de noté",
            minutes_making: "Rédaction du compte rendu",
            minutes_loading: "Préparation du moteur de rédaction",
            minutes_waiting: "En attente · {} avant",
            minutes_awaiting: "En attente de votre accord pour l’envoi à {}",
            agree_open: "Voir et accepter",
            transcript_try_again: "Réessayer la transcription",
            minutes_try_again: "Réessayer le compte rendu",
            transcript_fetch_then: "Préparer la transcription",
            chip_making: "Compte rendu…",
            ring_making: "Compte rendu en cours",
            chip_waiting: "En attente",
            chip_awaiting: "Accord requis",
            chip_transcribing: "Transcription…",
            chip_failed: "Échec compte rendu",
            chip_redo_failed: "Refaire échoué",
            minutes_redo_failed: "Le dernier Refaire a échoué. Le compte rendu affiché est le précédent.",
            transcript_making: "Transcription en cours",
            chip_transcript_failed: "Non transcrite",
            transcript_model_needed: "En attente du modèle de transcription.",
            transcript_model_coming: "En attente du modèle de transcription (téléchargement en cours).",
            making_cancel_failed: "Kitokey n’a pas pu annuler\u{a0}: {}",
            step_voices: "Voix",
            step_done: ["faite", "faites", "fait"],
            step_running: "en cours",
            step_next: "ensuite",
            transcript_stopped: "Transcription arrêtée. Vous pouvez la relancer, avec un autre modèle si besoin.",
            minutes_stopped: "Compte rendu arrêté. Vous pouvez le relancer, avec un autre modèle si besoin.",
            step_todo: "à faire",
            step_stale: "à refaire",
            step_failed: "échec",
            step_off: "coupées dans les Réglages",
            step_alone: "personne à distinguer",
            steps_named: "Étapes de la réunion",
            steps_ready: "Tout est à jour.",
            corrected_since: "La transcription a été corrigée après le compte rendu.",
            voices_other_version: "Les voix ont été distinguées sur une autre version de la transcription.",
            both_other_version: "Les voix et le compte rendu ont été faits sur une autre version de la transcription.",
            voices_not_told: "Les voix n’ont pas pu être distinguées. La transcription n’a pas changé.",
            step_again: "Refaire",
            step_again_named: ["Refaire les voix", "Refaire le compte rendu"],
            voices_try_again: "Réessayer les voix",
            minutes_not_copied: "Impossible de copier le compte rendu.",
            confidential_engine_missing: "Il manque le moteur de rédaction\u{a0}: le compte rendu attendra.",
            after_offer: "Modifier ce qui se passe après un enregistrement",
        },
    }
}
