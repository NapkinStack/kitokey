//! The window's words for Settings: its fields, the sound check, the space freed.

use super::*;

/// The window's words. A `{}` is where the window puts a number, a size or a month: it formats
/// those itself, in the language named by `locale`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Window {
    /// Settings on a trial licence (D83): the name of what they say is left of it (`trial_left`).
    /// Shows: Settings, its first card, its label, beside what is left (`trial_left`). When: on a
    /// trial licence (D83). At most: one line. Placeholders: none.
    pub trial: &'static str,
    /// Shows: the heading of the privacy tab's section, its full name (D123). When: Settings' privacy tab shown.
    /// At most: about 30 characters. Placeholders: none.
    pub storage_title: &'static str,
    /// Shows: « Général »'s last part, its heading (D123). When: Settings' « Général » shown. At most: one word.
    /// Placeholders: none.
    pub about_title: &'static str,
    /// Shows: the licence, under « À propos » (D123, PDR-0001). When: Settings' « Général » shown. At most: one
    /// line. Placeholders: none.
    pub about_licence: &'static str,
    /// Shows: « À propos »'s three links, as buttons — the source code, the components' licences, the privacy
    /// policy (D123). When: Settings' « Général » shown. At most: about 30 characters each. Placeholders: none.
    pub about_links: [&'static str; 3],
    /// Shows: how the updates come, under « À propos »: through the Microsoft Store (Windows), through the
    /// system's package manager (Linux) (D123, PDR-0001, PDR-0004). When: Settings' « Général » shown, on that
    /// system; none on macOS. At most: one line each. Placeholders: none.
    pub about_updates: [&'static str; 2],
    /// Shows: Settings, « Après un enregistrement », its heading. When: always. At most: one line.
    /// Placeholders: none.
    pub after_title: &'static str,
    /// Each choice of what follows a recording: its name, then what it does.
    /// Shows: Settings, « Après un enregistrement », a choice: its name, then its line under it.
    /// When: always. At most: one line each. Placeholders: none.
    pub after_nothing: [&'static str; 2],
    /// Shows: Settings, « Après un enregistrement », a choice: its name, then its line under it.
    /// When: always. At most: one line each. Placeholders: none.
    pub after_transcript: [&'static str; 2],
    /// Shows: Settings, « Après un enregistrement », a choice: its name, then its line under it.
    /// When: always. At most: one line each. Placeholders: none.
    pub after_minutes: [&'static str; 2],
    /// Shows: Settings, « Moteurs » (D149), its heading. When: always. At most: one line. Placeholders:
    /// none.
    pub models_title: &'static str,
    /// What the models' card says under its title, and under its steps.
    /// Shows: Settings, « Modèles », under its heading. When: always. At most: no limit.
    /// Placeholders: none.
    pub models_intro: &'static str,
    /// Shows: Settings, « Modèles », its last line: where a key is kept, what leaves the computer.
    /// When: always. At most: no limit. Placeholders: none.
    pub models_note: &'static str,
    /// The transcription model's state, at the page's end.
    /// Shows: Settings, « Modèles », the transcription's step, the label of the transcription
    /// model's state, under its choice. When: Whisper hears. At most: one line. Placeholders: none.
    pub model_state: &'static str,
    /// The short list of models to download (D37): its heading, the gesture, how far, and the
    /// model chosen that is not here yet, in the choice.
    /// Shows: Settings, « Modèles », the heading of the folded list of models to download (D37),
    /// and its name for a screen reader. When: always. At most: one line. Placeholders: none.
    pub offered_title: &'static str,
    /// Shows: Settings, « Modèles », the transcription's step, the Whisper model chosen, in the
    /// list. When: it is not on this computer yet (D37). At most: one line. Placeholders: {} the
    /// model, as people say it.
    pub model_chosen_missing: &'static str,
    /// The minutes' model of the list, Kitokey's own engine's (D143, D219): its size, what it is good for.
    /// Shows: Settings, « Modèles », models to download, the summary's model's size. When: always.
    /// At most: one line. Placeholders: none.
    pub offered_llm_size: &'static str,
    /// Shows: Settings, « Modèles », models to download, what the summary's model is good for. When:
    /// always; also Settings' summary step, « On this computer » (D219). At most: one line. Placeholders: none.
    pub offered_llm_good: &'static str,
    /// The list read again as Settings open (D221), when it could not be.
    /// Shows: Settings, « Modèles », under models to download. When: the list could not be read
    /// again, was not signed, or was older than the one held; the first time only. At most:
    /// no limit. Placeholders: none.
    pub offered_refresh_failed: &'static str,
    /// Apple's SpeechAnalyzer among who hears, on a Mac with macOS 26 (D42): its name in the
    /// choice; its model not on the Mac yet; the gesture that has macOS fetch it, and from whom;
    /// while it comes; when it did not.
    /// Shows: Settings, « Modèles », the transcription's step, and the first run's assistant (D58),
    /// a choice of who hears. When: on a Mac with macOS 26 (D42). At most: one line. Placeholders:
    /// none.
    pub speech_option: &'static str,
    /// Shows: Settings, « Modèles », the transcription's step, appended to Apple's SpeechAnalyzer
    /// in the list. When: its model is not on the Mac yet. At most: one line. Placeholders: none.
    pub speech_missing: &'static str,
    /// Shows: Settings, « Modèles », the transcription's step, and the first run's assistant (D58),
    /// a button. When: Apple's SpeechAnalyzer chosen, its model not on the Mac yet. At most: one
    /// line. Placeholders: none.
    pub speech_fetch: &'static str,
    /// Shows: Settings, « Modèles », the transcription's step, a status in place of that button.
    /// When: macOS downloads Apple's model. At most: one line. Placeholders: none.
    pub speech_fetching: &'static str,
    /// Shows: Settings, « Modèles », the transcription's step, an error under the choice. When:
    /// macOS did not download Apple's model. At most: no limit. Placeholders: none.
    pub speech_failed: &'static str,
    /// Shows: Settings, « Modèles », the transcription's step, folded « Avancé »: a field's label,
    /// an address of one's own. When: a service hears. At most: one line. Placeholders: none.
    pub service_address: &'static str,
    /// Shows: Settings, « Modèles », the transcription's step, a field's label, its list or «
    /// Avancé »'s. When: a service hears. At most: one line. Placeholders: none.
    pub service_model: &'static str,
    /// Shows: Settings, « Modèles », the transcription's step, a field's label. When: a service
    /// hears. At most: one line. Placeholders: none.
    pub service_key: &'static str,
    /// Shows: Settings, « Modèles », the transcription's step, a checkbox before anything is sent
    /// (D43). When: a service hears whose host is not this computer. At most: no limit.
    /// Placeholders: {} the host.
    pub service_agree: &'static str,
    /// Shows: Settings, « Modèles », the transcription's step, the button that saves the service.
    /// When: a service hears. At most: one line. Placeholders: none.
    pub service_save: &'static str,
    /// Shows: Settings, « Modèles », the transcription's step, a button. When: a service is saved.
    /// At most: one line. Placeholders: none.
    pub service_test: &'static str,
    /// Shows: Settings, « Modèles », the transcription's step, under « Tester ». When: the service
    /// transcribed Kitokey's own sound. At most: no limit. Placeholders: none.
    pub service_tested: &'static str,
    /// Shows: Settings, « Modèles », the transcription's step, under « Enregistrer ». When: the
    /// agreement is not ticked. At most: no limit. Placeholders: {} the host.
    pub service_agree_first: &'static str,
    /// Shows: Settings, « Modèles », the transcription's step, under « Enregistrer ». When: the
    /// address typed is not an http(s) address. At most: no limit. Placeholders: none.
    pub service_address_bad: &'static str,
    /// Shows: Settings, « Modèles », the transcription's step, under « Enregistrer ». When: no
    /// model is named. At most: no limit. Placeholders: none.
    pub service_model_named: &'static str,
    /// The model's name as people say it, and its size once installed.
    /// Shows: Settings, « Modèles », the transcription's step, a Whisper model of the list, after
    /// its name. When: the model is on this computer. At most: one line. Placeholders: {} its size.
    pub installed: &'static str,
    /// Another number of days, typed; and what is said of one that is none.
    /// Shows: Settings, « Après un enregistrement », that list's last choice, then the field it
    /// opens. When: always. At most: one line. Placeholders: none.
    pub keep_other: &'static str,
    /// Shows: Settings, « Après un enregistrement », under that field. When: what is typed is no
    /// number of days the file allows. At most: no limit. Placeholders: {} what was typed.
    pub keep_not_days: &'static str,
    /// Shows: Settings, « Modèles », the line under a step's choice, and models to download. When:
    /// a model of this computer is chosen. At most: one line. Placeholders: none.
    pub on_this_computer: &'static str,
    /// Shows: Settings, « Général », a switch: its name, then its line under it. When: always. At
    /// most: one line for the name, the line wraps. Placeholders: none.
    pub reminder: [&'static str; 2],
    /// J, K and « ? » as shortcuts, a single key each (D128, WCAG 2.2 SC 2.1.4). Shows: Settings,
    /// « Général », a switch: its name, then its line under it. When: always. At most: one line for
    /// the name, the line wraps. Placeholders: none.
    pub single_keys: [&'static str; 2],
    /// Its two choices: offer to record, do nothing.
    /// Shows: Settings, « Général », that list's two choices. When: always. At most: one line each.
    /// Placeholders: none.
    pub offer_choices: [&'static str; 2],
    /// Started with the user's session (D32): its name and line.
    /// Shows: Settings, « Général », a switch: its name, then its line under it (D32). When: the
    /// system offers it. At most: one line for the name, the line wraps. Placeholders: none.
    pub autostart: [&'static str; 2],
    /// On Windows, the switch held (D84): by the user in Windows' Startup settings, where it is
    /// turned back on; by a policy.
    /// Shows: Settings, « Général », that switch's line in place of its own: held by the user in
    /// Windows' settings, or by a policy (D84). When: on Windows, the switch held. At most: no
    /// limit. Placeholders: none.
    pub autostart_held: [&'static str; 2],
    /// Shows: Settings, « Après un enregistrement », a list: its name, then its line under it.
    /// When: always. At most: one line for the name, the line wraps. Placeholders: none.
    pub keep_audio: [&'static str; 2],
    /// The settings' last group: Kitokey itself, as GNOME's preferences name it (D95).
    /// Shows: Settings, as a heading. When: always. At most: no limit. Placeholders: none.
    pub general_title: &'static str,
    /// Folded at the bottom of « Général », and its one switch: what a program said of a failure,
    /// shown on the page under the sentence (D29).
    /// Shows: Settings, « Général », folded « Avancé » at its bottom, its heading; and a step's «
    /// Avancé » in Settings, « Modèles ». When: always. At most: one line. Placeholders: none.
    pub advanced_title: &'static str,
    /// The part of « Après un enregistrement » holding the destinations a summary can be sent to
    /// (D110, PDR-0007), its heading. Shows: Settings, a sub-heading. When: always. At most: a few words. Placeholders: none.
    pub destinations_title: &'static str,
    /// The disclosure that unfolds the form adding a destination, folded at first (E5: no address
    /// asked in the common case). Shows: Settings, « Envoi des comptes rendus », a button. When:
    /// always. At most: three words. Placeholders: none.
    pub destination_open: &'static str,
    /// Each destination's button that forgets it, its address out of the keychain. Shows: Settings,
    /// a button on each row. When: a destination is set up. At most: one word. Placeholders: none.
    pub destination_forget: &'static str,
    /// Before Kitokey's version, at the foot of « Général », as GNOME's « About » and Windows' Settings
    /// say it (#1089); the number follows, as `--version` gives it. Shows: Settings, « Général », its
    /// last line, in secondary text the user can select to copy. When: always. At most: one word.
    /// Placeholders: none.
    pub version_said: &'static str,
    /// Shows: Settings, « Général », folded « Avancé » at its bottom, a switch: its name, then its
    /// line under it (D29). When: always. At most: one line for the name, the line wraps.
    /// Placeholders: none.
    pub developer: [&'static str; 2],
    /// In developer mode: the logs' level, the logs' folder, a meeting's diagnostic copied.
    /// Shows: Settings, « Général », folded « Avancé » at its bottom, a list: its name, then its
    /// line under it. When: the developer mode is on. At most: one line for the name, the line
    /// wraps. Placeholders: none.
    pub log_level: [&'static str; 2],
    /// Shows: Settings, « Général », folded « Avancé » at its bottom, the logs' level, a choice.
    /// When: the developer mode is on. At most: one line. Placeholders: none.
    pub log_info: &'static str,
    /// Shows: Settings, « Général », folded « Avancé » at its bottom, the logs' level, a choice.
    /// When: the developer mode is on. At most: one line. Placeholders: none.
    pub log_debug: &'static str,
    /// Shows: Settings, « Général », folded « Avancé » at its bottom, a row: its name, then its
    /// line under it. When: the developer mode is on. At most: one line for the name, the line
    /// wraps. Placeholders: none.
    pub logs: [&'static str; 2],
    /// Shows: Settings, « Général », folded « Avancé » at its bottom, the logs' row, a button.
    /// When: the developer mode is on. At most: one line. Placeholders: none.
    pub open_logs: &'static str,
    /// Shows: Settings, « Général », folded « Avancé » at its bottom, under that button. When: the
    /// logs' folder could not be opened. At most: no limit. Placeholders: none.
    pub logs_not_opened: &'static str,
    /// The folder the sessions go to, and the button that opens the system's dialog for it.
    /// Shows: Settings, « Après un enregistrement », a row: its name, then its line under it. When:
    /// always. At most: one line for the name, the line wraps. Placeholders: none.
    pub sessions_folder: [&'static str; 2],
    /// Shows: Settings, « Après un enregistrement », the folder's button: the system's dialog.
    /// When: always. At most: one line. Placeholders: none.
    pub choose: &'static str,
    /// « Exporter chaque compte rendu » (D109): the folder every new summary is written to too.
    /// Shows: Settings, « Après un enregistrement », a row: its name, then its line under it. When:
    /// always. At most: one line for the name, the line wraps. Placeholders: none.
    pub export_folder: [&'static str; 2],
    /// Shows: Settings, « Après un enregistrement », the export row's folder, as its value. When: no
    /// folder chosen. At most: about 20 characters. Placeholders: none.
    pub export_none: &'static str,
    /// Shows: Settings, « Après un enregistrement », the export row, as a button. When: a folder is
    /// chosen. At most: about 20 characters. Placeholders: none.
    pub export_stop: &'static str,
    /// The first engine card in Settings and the first run (D122): Kitokey chooses. Shows: an engine
    /// card, as its name. When: no engine chosen. At most: 12 characters. Placeholders: none.
    pub engine_auto: &'static str,
    /// What « Auto » uses today, by where it runs, never by its model (D149; D145: an id behind « Détails »).
    /// Shows: Settings › « Écoute et rédaction », under each job's choice. When: Auto chosen. At most: one
    /// line. Placeholders: none.
    pub engine_auto_today: &'static str,
    /// Where an engine runs (D122). Shows: an engine card, as where it runs; the first run's second
    /// card, as its name. When: this computer. At most: about 20 characters. Placeholders: none.
    pub engine_here: &'static str,
    /// An engine card's name (D223, PDR-0012). Shows: an engine card, as its name. When: always. At most: about 35
    /// characters. Placeholders: none.
    pub place_online: &'static str,
    /// What leaves with an engine on this computer (D223). Shows: an engine card, under its name. When: always.
    /// At most: about 40 characters. Placeholders: none.
    pub place_nothing_leaves: &'static str,
    /// What leaves with a service that transcribes (D223). Shows: an engine card, under its name. When: always.
    /// At most: about 40 characters. Placeholders: none.
    pub place_sound_leaves: &'static str,
    /// A service not set up yet, on its card (D223). Shows: an engine card, its button. When: a service or the person's own
    /// server not chosen. At most: about 20 characters. Placeholders: none.
    pub place_set_up: &'static str,
    /// Another model on this computer (D223). Shows: this computer's engine card, its button, folding the models under it.
    /// When: this computer chosen. At most: about 25 characters. Placeholders: none.
    pub place_change: &'static str,
    /// The recommended model among this computer's (D223). Shows: Settings › Engines, the list of models. When: that
    /// model is here. At most: one line. Placeholders: {} the model and its size.
    pub place_recommended: &'static str,
    /// The voices' block (D223). Shows: Settings › Engines, a block's title. When: always. At most: about 20
    /// characters. Placeholders: none.
    pub voices_step: &'static str,
    /// The first run's third card (D122). Shows: an engine card, as its name. When: the first run.
    /// At most: about 20 characters. Placeholders: none.
    pub engine_online_kind: &'static str,
    /// A source capture could not open; none named yet.
    /// Shows: « Vérifier le son », as a status. When: a source cannot be opened. At most: about 16
    /// characters. Placeholders: none.
    pub check_unavailable: &'static str,
    /// The microphone listened to is a Bluetooth headset's: its call profile while the panel shows.
    /// Shows: « Vérifier le son », as a help line. When: Bluetooth headset switches to call
    /// profile. At most: no limit. Placeholders: none.
    pub check_bluetooth: &'static str,
    /// The test sound, and what was heard of it: on the meeting's side, or not, and what to do.
    /// Shows: « Vérifier le son », as a button. When: plays a test sound. At most: about 24
    /// characters. Placeholders: none.
    pub check_play: &'static str,
    /// « Vérifier le son »'s button that records (D168): a short verb, so that both its buttons hold one line at
    /// 420 px. Shows: « Vérifier le son », as its primary button. When: no recording runs. At most: about 16
    /// characters; in French the empty window's `ready_record`. Placeholders: none.
    pub check_record: &'static str,
    /// Shows: « Vérifier le son », as a status. When: test sound heard. At most: no limit.
    /// Placeholders: none.
    pub check_heard: &'static str,
    /// Shows: « Vérifier le son », as an error. When: test sound not heard. At most: no limit.
    /// Placeholders: none.
    pub check_not_heard: &'static str,
    /// A call holds a microphone: no test sound, it would reach the call.
    /// Shows: « Vérifier le son », as a help line. When: a call holds the mic: no test sound.
    /// At most: no limit. Placeholders: none.
    pub check_call: &'static str,
    /// Shows: « Vérifier le son », as a help line. When: mic stays open while panel shows. At most:
    /// no limit. Placeholders: none.
    pub check_open_note: &'static str,
    /// It could not listen; or a recording runs.
    /// Shows: « Vérifier le son », as an error. When: cannot listen. At most: no limit.
    /// Placeholders: none.
    pub check_failed: &'static str,
    /// Shows: « Vérifier le son », as a status. When: a recording runs. At most: no limit.
    /// Placeholders: none.
    pub check_recording: &'static str,
    /// Freeing space (D11's third board).
    /// Shows: the sidebar and « Faire de la place », as a name for a screen reader. When: icon link
    /// (tooltip) and page title. At most: about 24 characters. Placeholders: none.
    pub free: &'static str,
    /// Shows: « Faire de la place », the sidebar's foot, as a heading. When: question. At most: no
    /// limit. Placeholders: none.
    pub free_what: &'static str,
    /// Shows: « Faire de la place », the sidebar's foot, as a name, then its line. When: radio:
    /// remove audio only. At most: no limit. Placeholders: none.
    pub free_audio: [&'static str; 2],
    /// Shows: « Faire de la place », the sidebar's foot, as a name, then its line. When: radio:
    /// remove whole meeting. At most: no limit. Placeholders: none.
    pub free_whole: [&'static str; 2],
    /// Shows: « Faire de la place », the sidebar's foot, as a heading. When: list ordering label.
    /// At most: about 30 characters. Placeholders: none.
    pub free_heaviest: &'static str,
    /// Shows: « Faire de la place », the sidebar's foot, as a button. When: tick meetings older
    /// than 30 days. At most: about 36 characters. Placeholders: none.
    pub free_older: &'static str,
    /// Shows: « Faire de la place », the sidebar's foot, as a status. When: after a size; plural.
    /// At most: no limit. Placeholders: {} count meetings.
    pub free_total: &'static str,
    /// Shows: « Faire de la place », the sidebar's foot, as a status. When: same, one meeting.
    /// At most: no limit. Placeholders: none.
    pub free_one: &'static str,
    /// Shows: « Faire de la place », the sidebar's foot, as a help line. When: goes to trash,
    /// restorable. At most: no limit. Placeholders: none.
    pub free_note: &'static str,
    /// Shows: « Faire de la place », the sidebar's foot, as a help line. When: consequence of
    /// removing audio. At most: no limit. Placeholders: none.
    pub free_audio_note: &'static str,
    /// Shows: « Faire de la place », the sidebar's foot, as a button. When: confirm: audio to
    /// trash. At most: about 36 characters. Placeholders: none.
    pub free_do_audio: &'static str,
    /// Shows: « Faire de la place », the sidebar's foot, as a button. When: confirm: meetings to
    /// trash. At most: about 36 characters. Placeholders: none.
    pub free_do_whole: &'static str,
    /// Shows: « Faire de la place », the sidebar's foot, as a status. When: a meeting cannot be
    /// freed now. At most: no limit. Placeholders: none.
    pub free_busy: &'static str,
    /// Shows: « Faire de la place », the sidebar's foot, as a status. When: after freeing. At most:
    /// no limit. Placeholders: none.
    pub free_done: &'static str,
    /// Who writes the minutes chosen on the settings' page, not yet saved: who still does ({}).
    /// Shows: Settings, « Modèles », the summary's step, under « Enregistrer ». When: another
    /// choice is made, not saved yet. At most: no limit. Placeholders: {} who writes it today.
    pub minutes_unsaved: &'static str,
    /// Shows: Settings, « Modèles », the summary's step, under « Enregistrer ». When: a choice is
    /// made, none saved yet. At most: no limit. Placeholders: none.
    pub minutes_unsaved_none: &'static str,
    /// Shows: Settings, « Général », the shortcut's keys, in their place. When: the desktop granted
    /// none. At most: one line. Placeholders: none.
    pub shortcut_none: &'static str,
    /// Shows: Settings, « Général », under the shortcut's keys. When: always. At most: no limit.
    /// Placeholders: none.
    pub shortcut_where: &'static str,
    /// Shows: Settings, « Général », a button: the desktop's keyboard settings. When: the desktop
    /// has them. At most: one line. Placeholders: none.
    pub shortcut_open: &'static str,
    /// Shows: Settings, « Modèles », the summary's step, beside « Tester » while it asks. When: the
    /// model is a service's. At most: no limit. Placeholders: {} the host.
    pub test_sends: &'static str,
    /// Shows: Settings, « Modèles », the summary's step, beside « Tester » while it asks. When: the
    /// model is a server of this computer's (#1080): no address said. At most: no limit. Placeholders: none.
    pub test_sends_here: &'static str,
    /// Shows: Settings, « Modèles », beside « Tester » or a key's test. When: while it asks. At
    /// most: one line. Placeholders: none.
    pub testing: &'static str,
    /// Shows: Settings, « Modèles », the summary's step, beside « Tester ». When: the model
    /// answered. At most: one line. Placeholders: none.
    pub test_answered: &'static str,
    /// Shows: Settings, « Après un enregistrement », that list's first choice. When: always. At
    /// most: one line. Placeholders: none.
    pub keep_always: &'static str,
    /// A number of days the audio is kept.
    /// Shows: Settings, « Après un enregistrement », that list's choices. When: always. At most:
    /// one line. Placeholders: {} a number of days.
    pub keep_days: &'static str,
    /// Who writes the minutes was saved, but the keyring did not keep the key: why.
    /// Shows: Settings, « Modèles », under « Enregistrer ». When: the choice was saved, the keyring
    /// did not keep the key. At most: no limit. Placeholders: {} why.
    pub key_not_kept: &'static str,
    /// Shows: Settings, « Modèles », the summary's step, its label. When: always. At most: one
    /// line. Placeholders: none.
    pub minutes_step: &'static str,
    /// Shows: Settings, « Modèles », a model's list or field, its label. When: a step's model is
    /// chosen. At most: one line. Placeholders: none.
    pub model_name: &'static str,
    /// Shows: Settings, « Modèles », the summary's step, the key field's placeholder. When: a key
    /// is kept in the keyring. At most: one line. Placeholders: none.
    pub key_kept: &'static str,
    /// Settings, « Modèles », the summary's first step (D95): the choice beside « Sur cet ordinateur ».
    /// Shows: Settings, « Modèles », the summary's step, its first choice, beside « Sur cet
    /// ordinateur » (D95). When: always. At most: one line. Placeholders: none.
    pub where_service: &'static str,
    /// The label of the list of the services offered by name (D95).
    /// Shows: Settings, « Modèles », the label of the list of services named, in the
    /// transcription's and the summary's steps (D95). When: a service is chosen. At most: one line.
    /// Placeholders: none.
    pub service_name: &'static str,
    /// The button that asks the service its models with the key typed: the key tested at once (D95).
    /// Shows: Settings, « Modèles », the button beside a service's key: it asks the service its
    /// models with that key (D95). When: a service is chosen. At most: one line. Placeholders:
    /// none.
    pub key_test: &'static str,
    /// Shows: Settings, « Modèles », the button that saves a step's choice. When: always. At most:
    /// one line. Placeholders: none.
    pub save: &'static str,
    /// Shows: Settings, « Modèles », the summary's step, the line under its choice. When: a service
    /// writes the summary. At most: one line. Placeholders: none.
    pub where_online: &'static str,
    /// Shows: the first run's assistant (D58), a row's value; and Settings, « Modèles », the
    /// summary's step, its first choice. When: a step is on this computer. At most: one line.
    /// Placeholders: none.
    pub welcome_on_this_computer: &'static str,
    /// Kitokey's own engine's model not here yet, said as the summary's engine (D145, D219).
    /// Shows: the first run's assistant (D58), its last step, under its rows; Settings' summary step,
    /// « On this computer ». When: the summary is written here and the engine's model is not here. At most: no limit. Placeholders: none.
    pub engine_not_here: &'static str,
    /// Shows: Settings, « Général », the row that opens the first run's assistant (D58) again: its
    /// name, then its line under it. When: always. At most: one line for the name, the line wraps.
    /// Placeholders: none.
    pub welcome_again: [&'static str; 2],
    /// Shows: Settings, « Modèles », the transcription's step, a list's label. When: always. At
    /// most: one line. Placeholders: none.
    pub meetings_language: &'static str,
    /// Shows: a meeting's page, as a menu entry. When: rarer actions: rename. At most: about 30
    /// characters. Placeholders: none.
    pub rename_meeting: &'static str,
    /// Shows: a meeting's page, as a field's placeholder. When: name field. At most: about 30
    /// characters. Placeholders: none.
    pub name_meeting: &'static str,
    /// Shows: a meeting's page, as an error. When: always. At most: no limit. Placeholders: {}
    /// failure sentence.
    pub name_not_saved: &'static str,
    /// SpeechAnalyzer's language when the settings name none: the system's, never the app's (D64).
    /// Shows: Settings, « Modèles », the transcription's step, the language of the meetings, its
    /// first choice. When: Apple's SpeechAnalyzer hears (D64). At most: one line. Placeholders:
    /// none.
    pub language_as_system: &'static str,
    /// The language Kitokey speaks (D64): its row in Settings, and the system's, its default.
    /// Shows: Settings, « Général », a list: its name, then its line under it (D64). When: always.
    /// At most: one line for the name, the line wraps. Placeholders: none.
    pub app_language: [&'static str; 2],
    /// Shows: Settings, « Général », that list's first choice. When: always. At most: one line.
    /// Placeholders: none.
    pub app_language_system: &'static str,
    /// Shows: Settings, « Général », the appearance's list, in that order (D98). When: always. At most:
    /// 18 characters each. Placeholders: none.
    pub appearance_choices: [&'static str; 3],
}

pub fn window(language: Language) -> Window {
    match language {
        Language::English => Window {
            trial: "Free trial",
            storage_title: "Storage and privacy",
            about_title: "About",
            about_licence: "Free software under GPL v3",
            about_links: ["Source code", "Components’ licences", "Privacy policy"],
            about_updates: [
                "Updates through the Microsoft Store.",
                "Updates through your system’s package manager (Copr, PPA).",
            ],
            after_title: "After a recording",
            after_nothing: ["Do nothing", "The audio is kept. Transcribe it whenever you like."],
            after_transcript: ["Transcribe", "On this computer, offline."],
            after_minutes: [
                "Transcribe, then summarize",
                "One after the other. You’ll get a notification when the summary is ready.",
            ],
            models_title: "Engines",
            models_intro: "For each step, choose what does the work: an engine on this computer, an online service, or your own server.",
            models_note: by_system!(
                "“On this computer” lists the models installed. API keys are stored in Keychain, never in a file. Nothing leaves this computer without your consent: a transcription service receives your meetings’ audio and context; a summary service only their text and context.",
                "“On this computer” lists the models installed. API keys are stored in your keyring, never in a file. Nothing leaves this computer without your consent: a transcription service receives your meetings’ audio and context; a summary service only their text and context.",
                "“On this computer” lists the models installed. API keys are stored in Credential Manager, never in a file. Nothing leaves this computer without your consent: a transcription service receives your meetings’ audio and context; a summary service only their text and context.",
            ),
            model_state: "Transcription model",
            offered_title: "Models to download",
            model_chosen_missing: "{} (not downloaded yet)",
            offered_llm_size: "about 5 GB",
            offered_llm_good: "For summaries, on this computer",
            offered_refresh_failed: "Couldn’t refresh the list. The models above are still available.",
            speech_option: "Apple SpeechAnalyzer, on this Mac",
            speech_missing: "Apple’s model not downloaded yet",
            speech_fetch: "Set up transcription (macOS downloads it from Apple)",
            speech_fetching: "macOS is downloading Apple’s model…",
            speech_failed: "Couldn’t download Apple’s transcription. Try again later; Kitokey’s own is still available.",
            service_address: "Service address",
            service_model: "Model",
            service_key: "API key (if required)",
            service_agree: "I agree to send my meetings’ audio to {}",
            service_save: "Save",
            service_test: "Test",
            service_tested: "It works: a test clip was transcribed with timestamps.",
            service_agree_first: "Not saved: first agree to send the audio to {}.",
            service_address_bad: "Not saved: the address must start with https or http.",
            service_model_named: "Not saved: enter the name the service gives its engine.",
            installed: "installed, {}",
            keep_other: "Other duration…",
            keep_not_days: "“{}” isn’t a valid number of days (1 to 36,500)",
            on_this_computer: "On this computer, nothing is sent",
            reminder: [
                "Remind me to tell participants",
                "When a recording starts, a reminder prompts you to announce it.",
            ],
            single_keys: [
                "Single-key shortcuts",
                "One key to move between meetings (J, K) or to see the shortcuts. Turn them off if voice control sets them off.",
            ],
            offer_choices: ["Offer to record", "Do nothing"],
            autostart: [
                "Open Kitokey at login",
                "Quietly, with no window, so Kitokey still offers to record your calls after a restart.",
            ],
            autostart_held: [
                "Turned off in Windows: turn it back on in Settings › Apps › Startup.",
                "Set by your organisation: it cannot be changed here.",
            ],
            general_title: "General",
            advanced_title: "Advanced",
            destinations_title: "Sending summaries",
            destination_open: "Add a destination",
            destination_forget: "Remove",
            version_said: "Version",
            developer: ["Developer mode", "Shows technical details under each error, to help troubleshoot."],
            log_level: ["Log level", "Applies the next time Kitokey starts."],
            log_info: "Normal",
            log_debug: "Detailed",
            logs: ["Logs", "One file per day, kept 14 days. No meeting content."],
            open_logs: "Open logs",
            logs_not_opened: "Couldn’t open the logs folder.",
            sessions_folder: [
                "Meetings folder",
                "New meetings are saved here. Existing ones stay in the old folder: Kitokey only shows and cleans up this one.",
            ],
            choose: "Choose…",
            export_folder: [
                "Export every summary",
                "Each new summary is also written to this folder, in Markdown, named by the meeting’s date and time. Redoing a summary replaces its file in the folder.",
            ],
            export_none: "No folder",
            export_stop: "Stop exporting",
            engine_auto: "Auto",
            engine_auto_today: "Today, Auto uses an engine on this computer.",
            engine_here: "On this computer",
            place_online: "Online service or your server",
            place_nothing_leaves: "Nothing leaves this computer.",
            place_sound_leaves: "Only the sound leaves.",
            place_set_up: "Set up…",
            place_change: "Change model",
            place_recommended: "Recommended · {}",
            voices_step: "Voices",
            engine_online_kind: "Online service",
            check_unavailable: "Unavailable",
            check_bluetooth: "While this panel is open, your Bluetooth headset switches to call mode (lower sound quality). It goes back to normal when you close it.",
            check_play: "Play a test sound",
            check_record: "Start recording",
            check_heard: "Kitokey can hear this computer’s sound.",
            check_not_heard: "Kitokey didn’t hear the test sound. Make sure sound is playing from this computer, not another device, then try again.",
            check_call: "A call is using the microphone, so no test sound (the call would hear it). Have someone speak in the call and watch the meter.",
            check_open_note: "The microphone stays on while this panel is open.",
            check_failed: "Kitokey can’t listen to your microphone or the meeting audio right now. Close this panel and open it again.",
            check_recording: "A recording is in progress. Its meters are in the recording bar.",
            free: "Free up space",
            free_what: "What do you want to remove?",
            free_audio: [
                "Audio only",
                "Summaries and transcripts stay readable. Audio takes up almost all the space.",
            ],
            free_whole: ["Whole meeting", "The audio, the transcript and the summary go to the trash."],
            free_heaviest: "Largest first",
            free_older: "Select those older than 30 days",
            free_total: "freed · {} meetings",
            free_one: "freed · 1 meeting",
            free_note: "Nothing is deleted permanently: everything goes to the trash, where you can restore it.",
            free_audio_note: "Without the audio, the meeting can’t be transcribed again, even with a better model.",
            free_do_audio: "Move audio to trash",
            free_do_whole: "Move meetings to trash",
            free_busy: "in progress",
            free_done: "Done. Moved to the trash.",
            minutes_unsaved: "Not saved. {} is still used.",
            minutes_unsaved_none: "Not saved. No summaries will be written until you save.",
            shortcut_none: "No shortcut set",
            shortcut_where: "You can change it in your system’s keyboard settings.",
            shortcut_open: "Keyboard settings",
            test_sends: "The test sends a short sentence to {}, nothing from your meetings.",
            test_sends_here: "The test sends a short sentence to the engine on this computer, nothing from your meetings.",
            testing: "Testing…",
            test_answered: "It works: the model responds.",
            keep_audio: [
                "Keep audio",
                "After this, the audio goes to the trash; the transcript and summary stay.",
            ],
            keep_always: "Always",
            keep_days: "{} days",
            key_not_kept: by_system!(
                "Choice saved, but the key couldn’t be stored in Keychain: {}",
                "Choice saved, but the key couldn’t be stored in your keyring: {}",
                "Choice saved, but the key couldn’t be stored in Credential Manager: {}",
            ),
            minutes_step: "Summary",
            model_name: "Model",
            key_kept: "Key saved. Enter a new one to replace it",
            where_service: "A service",
            service_name: "Service",
            key_test: "Check the key",
            save: "Save",
            where_online: "Online (the transcript text is sent)",
            welcome_on_this_computer: "On this computer",
            engine_not_here: "The summary will wait: its engine isn’t downloaded yet. Download it in one click in Settings.",
            welcome_again: [
                "Run setup again",
                "Goes back through the first-launch questions with your current choices. Nothing changes until the last step.",
            ],
            meetings_language: "Meeting language",
            rename_meeting: "Rename this meeting",
            name_meeting: "Name this meeting",
            name_not_saved: "Name not saved: {}",
            language_as_system: "System language",
            app_language: [
                "Kitokey language",
                "Window, menu and notifications. System dialogs keep the system language.",
            ],
            app_language_system: "System language",
            appearance_choices: ["System", "Light", "Dark"],
        },
        Language::French => Window {
            trial: "Essai gratuit",
            storage_title: "Stockage et confidentialité",
            about_title: "À propos",
            about_licence: "Logiciel libre sous GPL v3",
            about_links: ["Code source", "Licences des composants", "Politique de confidentialité"],
            about_updates: [
                "Mises à jour par le Microsoft Store.",
                "Mises à jour par le gestionnaire de paquets de votre système (Copr, PPA).",
            ],
            after_title: "Après un enregistrement",
            after_nothing: [
                "Ne rien faire",
                "L’audio est conservé. Vous lancez la transcription quand vous voulez.",
            ],
            after_transcript: ["Transcrire", "Sur cet ordinateur, sans connexion."],
            after_minutes: [
                "Transcrire, puis rédiger le compte rendu",
                "Tout s’enchaîne. Une notification vous prévient quand le compte rendu est prêt.",
            ],
            models_title: "Moteurs",
            models_intro: "Pour chaque étape, choisissez qui fait le travail\u{a0}: un moteur sur cet ordinateur, un service en ligne ou votre propre serveur.",
            models_note: by_system!(
                "«\u{a0}Sur cet ordinateur\u{a0}» liste les modèles installés. Les clés d’API sont rangées dans le Trousseau d’accès, jamais dans un fichier. Rien ne quitte cet ordinateur sans votre accord\u{a0}: un service de transcription reçoit le son et le contexte de vos réunions\u{202f}; un service de compte rendu, seulement leur texte et leur contexte.",
                "«\u{a0}Sur cet ordinateur\u{a0}» liste les modèles installés. Les clés d’API sont rangées dans le trousseau de clés, jamais dans un fichier. Rien ne quitte cet ordinateur sans votre accord\u{a0}: un service de transcription reçoit le son et le contexte de vos réunions\u{202f}; un service de compte rendu, seulement leur texte et leur contexte.",
                "«\u{a0}Sur cet ordinateur\u{a0}» liste les modèles installés. Les clés d’API sont rangées dans le Gestionnaire d’informations d’identification, jamais dans un fichier. Rien ne quitte cet ordinateur sans votre accord\u{a0}: un service de transcription reçoit le son et le contexte de vos réunions\u{202f}; un service de compte rendu, seulement leur texte et leur contexte.",
            ),
            model_state: "Modèle de transcription",
            offered_title: "Modèles à télécharger",
            model_chosen_missing: "{} (pas encore téléchargé)",
            offered_llm_size: "environ 5 Go",
            offered_llm_good: "Pour le compte rendu, sur cet ordinateur",
            offered_refresh_failed: "Impossible d’actualiser la liste. Les modèles ci-dessus restent disponibles.",
            speech_option: "SpeechAnalyzer d’Apple, sur ce Mac",
            speech_missing: "modèle d’Apple pas encore téléchargé",
            speech_fetch: "Préparer la transcription (macOS la télécharge depuis Apple)",
            speech_fetching: "macOS télécharge le modèle d’Apple…",
            speech_failed: "Impossible de télécharger la transcription d’Apple. Réessayez plus tard\u{202f}; celle de Kitokey reste disponible.",
            service_address: "Adresse du service",
            service_model: "Modèle",
            service_key: "Clé d’API (si demandée)",
            service_agree: "J’accepte que le son de mes réunions soit envoyé à {}",
            service_save: "Enregistrer",
            service_test: "Tester",
            service_tested: "Ça fonctionne\u{a0}: un extrait audio de test a été transcrit avec ses horodatages.",
            service_agree_first: "Non enregistré\u{a0}: cochez d’abord l’accord d’envoi du son à {}.",
            service_address_bad: "Non enregistré\u{a0}: l’adresse doit commencer par https ou http.",
            service_model_named: "Non enregistré\u{a0}: indiquez le nom que le service donne à son moteur.",
            installed: "installé, {}",
            keep_other: "Autre durée…",
            keep_not_days: "«\u{a0}{}\u{a0}» n’est pas un nombre de jours valide (de 1 à 36 500)",
            on_this_computer: "Sur cet ordinateur, rien n’est envoyé",
            reminder: [
                "Me rappeler de prévenir les participants",
                "Au début de chaque enregistrement, un rappel vous invite à annoncer que la réunion est enregistrée.",
            ],
            single_keys: [
                "Raccourcis à une touche",
                "Une seule touche pour passer d’une réunion à l’autre (J, K) ou voir les raccourcis. Coupez-les si la commande vocale les déclenche.",
            ],
            offer_choices: ["Proposer d’enregistrer", "Ne rien faire"],
            autostart: [
                "Lancer Kitokey à l’ouverture de session",
                "Discrètement, sans fenêtre\u{a0}: Kitokey vous propose d’enregistrer vos appels même après un redémarrage.",
            ],
            autostart_held: [
                "Désactivé dans Windows\u{a0}: réactivez-le dans Paramètres › Applications › Démarrage.",
                "Défini par votre organisation\u{a0}: il ne peut pas être changé ici.",
            ],
            general_title: "Général",
            advanced_title: "Avancé",
            destinations_title: "Envoi des comptes rendus",
            destination_open: "Ajouter une destination",
            destination_forget: "Supprimer",
            version_said: "Version",
            developer: [
                "Mode développeur",
                "Affiche le détail technique sous chaque erreur, pour aider au diagnostic.",
            ],
            log_level: ["Niveau des journaux", "S’applique au prochain lancement de Kitokey."],
            log_info: "Normal",
            log_debug: "Détaillé",
            logs: ["Journaux", "Un fichier par jour, conservé 14 jours. Aucun contenu de réunion."],
            open_logs: "Ouvrir les journaux",
            logs_not_opened: "Impossible d’ouvrir le dossier des journaux.",
            sessions_folder: [
                "Dossier des réunions",
                "Les nouvelles réunions sont enregistrées ici. Les réunions existantes restent dans l’ancien dossier\u{a0}: Kitokey n’affiche et ne nettoie que celui-ci.",
            ],
            choose: "Choisir…",
            export_folder: [
                "Exporter chaque compte rendu",
                "Chaque nouveau compte rendu est aussi écrit dans ce dossier, en Markdown, nommé par la date et l’heure de la réunion. Refaire un compte rendu remplace son fichier dans le dossier.",
            ],
            export_none: "Aucun dossier",
            export_stop: "Ne plus exporter",
            engine_auto: "Auto",
            engine_auto_today: "Aujourd’hui, Auto utilise un moteur sur cet ordinateur.",
            engine_here: "Sur cet ordinateur",
            place_online: "Service en ligne ou votre serveur",
            place_nothing_leaves: "Rien ne quitte cet ordinateur.",
            place_sound_leaves: "Seul le son part.",
            place_set_up: "Configurer…",
            place_change: "Changer de modèle",
            place_recommended: "Recommandé · {}",
            voices_step: "Voix",
            engine_online_kind: "Service en ligne",
            check_unavailable: "Indisponible",
            check_bluetooth: "Tant que ce panneau est ouvert, votre casque Bluetooth passe en mode appel (son de moindre qualité). Il revient à la normale à la fermeture.",
            check_play: "Jouer un son de test",
            check_record: "Enregistrer",
            check_heard: "Kitokey entend bien le son de cet ordinateur.",
            check_not_heard: "Kitokey n’a pas entendu le son de test. Vérifiez que le son sort bien de cet ordinateur (et pas d’un autre appareil), puis réessayez.",
            check_call: "Un appel utilise le micro\u{a0}: pas de son de test, il serait entendu dans l’appel. Faites parler quelqu’un dans l’appel et regardez la jauge.",
            check_open_note: "Le micro reste actif tant que ce panneau est ouvert.",
            check_failed: "Kitokey ne parvient pas à écouter votre micro ni le son de la réunion. Fermez ce panneau et rouvrez-le.",
            check_recording: "Un enregistrement est en cours\u{a0}: ses jauges sont dans la barre d’enregistrement.",
            free: "Faire de la place",
            free_what: "Que voulez-vous supprimer\u{202f}?",
            free_audio: [
                "L’audio seulement",
                "Le compte rendu et la transcription restent lisibles. L’audio représente presque tout l’espace.",
            ],
            free_whole: [
                "La réunion entière",
                "L’audio, la transcription et le compte rendu vont à la corbeille.",
            ],
            free_heaviest: "Les plus volumineuses d’abord",
            free_older: "Cocher celles de plus de 30 jours",
            free_total: "libérés · {} réunions",
            free_one: "libérés · 1 réunion",
            free_note: "Rien n’est supprimé définitivement\u{a0}: tout va dans la corbeille, d’où vous pouvez le restaurer.",
            free_audio_note: "Sans l’audio, la réunion ne pourra plus être retranscrite, même avec un meilleur modèle.",
            free_do_audio: "Mettre l’audio à la corbeille",
            free_do_whole: "Mettre les réunions à la corbeille",
            free_busy: "en cours de traitement",
            free_done: "C’est fait\u{a0}: tout est dans la corbeille.",
            minutes_unsaved: "Non enregistré\u{a0}: {} reste utilisé.",
            minutes_unsaved_none: "Non enregistré\u{a0}: aucun compte rendu ne sera rédigé d’ici là.",
            shortcut_none: "Aucun raccourci défini",
            shortcut_where: "Vous pouvez le modifier dans les réglages clavier du système.",
            shortcut_open: "Réglages du clavier",
            test_sends: "Le test envoie une courte phrase à {}, rien de vos réunions.",
            test_sends_here: "Le test envoie une courte phrase au moteur de cet ordinateur, rien de vos réunions.",
            testing: "Test en cours…",
            test_answered: "Ça fonctionne\u{a0}: le modèle répond.",
            keep_audio: [
                "Conserver l’audio",
                "Passé ce délai, l’audio va à la corbeille\u{202f}; la transcription et le compte rendu restent.",
            ],
            keep_always: "Toujours",
            keep_days: "{} jours",
            key_not_kept: by_system!(
                "Choix enregistré, mais la clé n’a pas pu être rangée dans le Trousseau d’accès\u{a0}: {}",
                "Choix enregistré, mais la clé n’a pas pu être rangée dans le trousseau de clés\u{a0}: {}",
                "Choix enregistré, mais la clé n’a pas pu être rangée dans le Gestionnaire d’informations d’identification\u{a0}: {}",
            ),
            minutes_step: "Compte rendu",
            model_name: "Modèle",
            key_kept: "Clé enregistrée. Saisissez-en une nouvelle pour la remplacer",
            where_service: "Un service",
            service_name: "Service",
            key_test: "Vérifier la clé",
            save: "Enregistrer",
            where_online: "En ligne (le texte de la transcription est envoyé)",
            welcome_on_this_computer: "Sur cet ordinateur",
            engine_not_here: "Le moteur de rédaction n’est pas encore téléchargé\u{a0}: le compte rendu attendra. Téléchargez-le en un clic dans les Réglages.",
            welcome_again: [
                "Refaire la configuration",
                "Reprend les questions du premier lancement, avec vos choix actuels. Rien ne change avant la dernière étape.",
            ],
            meetings_language: "Langue des réunions",
            rename_meeting: "Renommer cette réunion",
            name_meeting: "Nommer cette réunion",
            name_not_saved: "Nom non enregistré\u{a0}: {}",
            language_as_system: "Celle du système",
            app_language: [
                "Langue de Kitokey",
                "Fenêtre, menu et notifications. Les boîtes de dialogue du système gardent la langue du système.",
            ],
            app_language_system: "Langue du système",
            appearance_choices: ["Système", "Clair", "Sombre"],
        },
    }
}
