//! The window's words for the small window, the bar, and its levels.

use super::*;

/// The window's words. A `{}` is where the window puts a number, a size or a month: it formats
/// those itself, in the language named by `locale`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Window {
    /// Shows: the sidebar, as a list label. When: on the row of the meeting being recorded.
    /// At most: 18 characters. Placeholders: none.
    pub recording: &'static str,
    /// Shows: a meeting's page, as an error. When: the meeting context could not be re-read.
    /// At most: no limit. Placeholders: {} failure sentence.
    pub context_not_read: &'static str,
    /// Shows: the sidebar and the recording bar, as a button. When: record button label while the
    /// recording starts. At most: about 24 characters. Placeholders: none.
    pub record_starting: &'static str,
    /// Shows: the sidebar and the recording bar, as a button. When: record button label while the
    /// recording stops. At most: about 24 characters. Placeholders: none.
    pub record_stopping: &'static str,
    /// Shows: the recording bar, as a help line. When: the user wanted the meeting confidential
    /// from the bar, but it is not. At most: no limit. Placeholders: none.
    pub small_not_confidential: &'static str,
    /// Shows: a meeting's page, as a label. When: speaker side in the transcript: the other
    /// participants. At most: about 12 characters. Placeholders: none.
    pub remote: &'static str,
    /// Shows: a meeting's page, as a label. When: legend of the speaking-time drawing. At most: no
    /// limit. Placeholders: none.
    pub here_described: &'static str,
    /// Shows: a meeting's page, as a label. When: legend of the speaking-time drawing. At most: no
    /// limit. Placeholders: none.
    pub remote_described: &'static str,
    /// Who spoke over the meeting, for whoever does not see the drawing.
    /// Shows: a meeting's page, as a name for a screen reader. When: screen reader: the
    /// speaking-time drawing. At most: no limit. Placeholders: none.
    pub who_spoke: &'static str,
    /// Lines of a transcript that are not the contract's, left out: how many.
    /// Shows: a meeting's page, as a help line. When: some lines of the transcript file are
    /// skipped; plural. At most: no limit. Placeholders: {} count.
    pub unread: &'static str,
    /// Shows: a meeting's page, as an error under its summary (D109). When: its summary could not be
    /// written to the export folder. At most: two lines. Placeholders: none.
    pub export_failed: &'static str,
    /// The same, its writing given up (#1884): another folder would change nothing. Shows and at most: as `export_failed`.
    /// When: the program that writes it no longer worked. Placeholders: none.
    pub export_too_long: &'static str,
    /// Shows: the recording bar and « Vérifier le son », as a label. When: meter name: the user's
    /// mic. At most: about 20 characters. Placeholders: none.
    pub small_mic: &'static str,
    /// Shows: the recording bar and « Vérifier le son », as a label. When: meter name: the
    /// meeting's sound. At most: about 20 characters. Placeholders: none.
    pub small_meeting: &'static str,
    /// Shows: the recording bar, as a help line. When: during recording: what happens at stop.
    /// At most: no limit. Placeholders: none.
    pub small_note: &'static str,
    /// What the bar says of each side (D49, D90): silent two minutes, never as an error; a
    /// microphone that sends nothing, as the notifications say it; a side with no device.
    /// Shows: the recording bar, as a status. When: mic silent for 2 min (not an error). At most:
    /// about 60 characters. Placeholders: none.
    pub bar_silent_me: &'static str,
    /// Shows: the recording bar, as a status. When: meeting sound silent for 2 min. At most: about
    /// 60 characters. Placeholders: none.
    pub bar_silent_others: &'static str,
    /// Shows: the recording bar, as an error. When: mic sends pure zeros. At most: no limit.
    /// Placeholders: none.
    pub small_nothing: &'static str,
    /// Shows: the recording bar, as a status. When: no mic device for now. At most: no limit.
    /// Placeholders: none.
    pub small_waiting_me: &'static str,
    /// Shows: the recording bar, as a status. When: no output device for now. At most: no limit.
    /// Placeholders: none.
    pub small_waiting_others: &'static str,
    /// The reminder said where the user looks, the first seconds of a recording (D50, #780).
    /// Shows: the recording bar and the recorded meeting's page, as a help line. When: first seconds of recording: tell
    /// participants. At most: no limit. Placeholders: none.
    pub small_announce: &'static str,
    /// Shows: the recording bar and the recorded meeting's page, as a button. When: copies a ready sentence for the
    /// call's chat.
    /// At most: about 24 characters. Placeholders: none.
    pub copy_announcement: &'static str,
    /// Shows: the recording bar and the recorded meeting's page, as an error. When: copy failed. At most: about 16
    /// characters.
    /// Placeholders: none.
    pub announcement_not_copied: &'static str,
    /// Shows: the recording bar, as a name for a screen reader. When: icon button (tooltip): open
    /// the full window. At most: no limit. Placeholders: none.
    pub small_full: &'static str,
    /// The bar's options (D90): opened under its row, closed again.
    /// Shows: the recording bar, as a name for a screen reader. When: icon button (tooltip): unfold
    /// options. At most: no limit. Placeholders: none.
    pub bar_more: &'static str,
    /// Shows: the recording bar, as a name for a screen reader. When: icon button (tooltip): fold
    /// options. At most: no limit. Placeholders: none.
    pub bar_less: &'static str,
    /// Shows: the recording bar, as a name for a screen reader. When: icon button (tooltip): hide
    /// the bar. At most: no limit. Placeholders: none.
    pub bar_hide: &'static str,
    /// Shows: the recording bar, as a label. When: microphone picker. At most: no limit.
    /// Placeholders: {} mic name.
    pub small_microphone: &'static str,
    /// Shows: the recording bar, as a name for a screen reader. When: screen reader: the mic
    /// picker. At most: no limit. Placeholders: none.
    pub small_microphones: &'static str,
    /// Shows: the recording bar, as a choice of a list. When: mic choice: automatic. At most: about
    /// 8 characters. Placeholders: none.
    pub microphone_auto: &'static str,
    /// Shows: the recording bar's help line, in `bar_microphone_recorded` (D151, the UX audit's m3). When: the
    /// microphone recorded is none chosen, or one whose name the list does not say. At most: about 25
    /// characters. Placeholders: none.
    pub microphone_default: &'static str,
    /// Shows: the recording bar, as a help line. When: under "Auto". At most: no limit.
    /// Placeholders: none.
    pub microphone_auto_says: &'static str,
    /// Shows: the recording bar, as a help line. When: under the chosen mic, unplugged. At most: no
    /// limit. Placeholders: none.
    pub microphone_absent: &'static str,
    /// Shows: the recording bar, as an error. When: mic list unavailable. At most: no limit.
    /// Placeholders: none.
    pub microphones_unread: &'static str,
    /// Shows: the recording bar, as an error. When: mic choice not saved. At most: no limit.
    /// Placeholders: none.
    pub microphone_not_kept: &'static str,
    /// Shows: the recording bar, as a status. When: during recording: chosen mic gone. At most: no
    /// limit. Placeholders: none.
    pub small_microphone_gone: &'static str,
    /// Recording, under the microphone (D90, board 6): the one recorded, a change for the next.
    /// Shows: the recording bar, as a help line. When: during recording: mic in use. At most: no
    /// limit. Placeholders: {} mic name.
    pub bar_microphone_recorded: &'static str,
    /// Shows: the recording bar, as a help line. When: during recording: a change is for next time.
    /// At most: no limit. Placeholders: none.
    pub bar_microphone_next: &'static str,
    /// The context typed before the start, in the row at rest (D91, board 5): its placeholder, its ✕,
    /// and under the row while one is kept, that it waits for the next recording.
    /// Shows: the recording bar, as a field's placeholder. When: context field before a recording.
    /// At most: what the field holds at the bar's 440 px, which BB measures (D125). Placeholders: none.
    pub bar_context: &'static str,
    /// Shows: the recording bar, as a name for a screen reader. When: icon button (tooltip): clear
    /// context. At most: no limit. Placeholders: none.
    pub bar_context_clear: &'static str,
    /// Shows: the recording bar, as a help line. When: context kept for next recording. At most: no
    /// limit. Placeholders: none.
    pub bar_context_kept: &'static str,
    /// The meeting last stopped and its transcript under way (D92). Shows: the bar at rest, under its
    /// row, in a polite live region. When: after a stop, until the transcript ends. At most: about 60
    /// characters. Placeholders: {} the meeting, as a sentence opens on it: « La réunion de 17:31 ».
    pub bar_last_hearing: &'static str,
    /// The same, its summary under way (D92). Shows: the bar at rest, under its row. When: the
    /// transcript ended, the summary being written. At most: about 60 characters. Placeholders: {} the meeting.
    pub bar_last_summary: &'static str,
    /// The same, made (D92). Shows: the bar at rest, under its row, `bar_last_open` beside it. When: its
    /// last step written. At most: about 60 characters. Placeholders: {} the meeting.
    pub bar_last_ready: &'static str,
    /// The same, cancelled from its page (D92). Shows: the bar at rest, `bar_last_open` beside it. When:
    /// a step stopped by « Annuler ». At most: about 60 characters. Placeholders: {} the meeting.
    pub bar_last_stopped: &'static str,
    /// The same, a step failed (D92). Shows: the bar at rest, `bar_last_open` beside it. When: its last
    /// step failed. At most: no limit. Placeholders: {} the meeting, then {} the cause as its page says it.
    pub bar_last_failed: &'static str,
    /// The button beside the meeting last stopped (D92). Shows: the bar at rest. When: the meeting
    /// ready, stopped or failed; a press opens its page. At most: 12 characters. Placeholders: none.
    pub bar_last_open: &'static str,
    /// « Vérifier le son » (D88, board 7): its title, and its row in Settings.
    /// Shows: « Vérifier le son » (D88), its title, opened from Settings, « Général » or the bar;
    /// and its row there. When: always. At most: one line. Placeholders: none.
    pub check_sound: &'static str,
    /// Shows: Settings, « Général », the line under « Vérifier le son », and the bar's. When:
    /// always. At most: no limit. Placeholders: none.
    pub check_sound_says: &'static str,
    /// Shows: a meeting's page, as an error. When: minutes failed (cause follows). At most: no
    /// limit. Placeholders: none.
    pub minutes_not_made: &'static str,
    /// Shows: a meeting's page, as an error. When: transcript failed. At most: no limit.
    /// Placeholders: none.
    pub transcript_not_made: &'static str,
    /// The header's button, at rest and while a recording runs.
    /// Shows: the button that records: in the window's header, its tooltip too; in the empty
    /// window; and the recording bar's, as its name for a screen reader.
    /// When: no recording runs. At most: one line. Placeholders: none.
    pub record_start: &'static str,
    /// Shows: the sidebar, as a button. When: stop recording. At most: about 24 characters.
    /// Placeholders: none.
    pub record_stop: &'static str,
    /// The global shortcut: its keys as granted, none granted, where it changes, the button there.
    /// Shows: Settings, « Général », a row: its name, then its line under it. When: always. At
    /// most: one line for the name, the line wraps. Placeholders: none.
    pub shortcut: [&'static str; 2],
    /// *Tester*: the button, what it sends and to whom, and what it found.
    /// Shows: Settings, « Modèles », the summary's step, a button: the model asked one sentence.
    /// When: a model is saved. At most: one line. Placeholders: none.
    pub test: &'static str,
    /// Shows: Settings, « Modèles », the summary's step, a field's label. When: a service writes
    /// it. At most: one line. Placeholders: none.
    pub key: &'static str,
    /// Shows: a meeting's page, as a label. When: context field label. At most: no limit.
    /// Placeholders: none.
    pub context_label: &'static str,
    /// Shows: Settings, « Général », the appearance's row (D98): its name, then what it changes. When:
    /// always. At most: one line each. Placeholders: none.
    pub appearance: [&'static str; 2],
    /// Shows: a meeting's page, as a status. When: after copy. At most: about 12 characters.
    /// Placeholders: none.
    pub minutes_copied: &'static str,
    /// Shows: a meeting's page, as an error. When: context not saved. At most: no limit.
    /// Placeholders: none.
    pub context_not_saved: &'static str,
    /// A meeting said confidential (D60): the switch's name and its words; the list's word beside
    /// the lock; what had left before ({} what, then each: the sound, the transcript, {} a host);
    /// the switch not saved; the minutes waiting for Kitokey's own engine's model.
    /// Shows: a meeting's page and the recording bar, as a label. When: switch name. At most: about
    /// 24 characters. Placeholders: none.
    pub confidential_name: &'static str,
    /// Shows: a meeting's page, as an error. When: switch not saved. At most: no limit.
    /// Placeholders: none.
    pub confidential_not_saved: &'static str,
}

pub fn window(language: Language) -> Window {
    match language {
        Language::English => Window {
            recording: "Recording",
            context_not_read: "Couldn’t reload the context: {}",
            record_starting: "Starting…",
            record_stopping: "Stopping…",
            small_not_confidential: "This meeting isn’t confidential. Open it to mark it as confidential.",
            remote: "Others",
            here_described: "You (your microphone)",
            remote_described: "Others (the call’s audio)",
            who_spoke: "Who spoke when: you on top, others below",
            unread: "{} unreadable line(s) skipped.",
            export_too_long: "The summary took too long to write to the export folder. Export it from “Share”.",
            export_failed: "Kitokey could not write the summary to the export folder. Choose another folder in Settings.",
            small_mic: "Your microphone",
            small_meeting: "Meeting audio",
            small_note: "When you stop, transcription starts on its own. You’ll get a notification.",
            bar_silent_me: "Your microphone: silent for 2 min. Still recording.",
            bar_silent_others: "Meeting: silent for 2 min. Still recording.",
            small_nothing: "No signal: check the microphone isn’t muted on the device and that it’s switched on.",
            small_waiting_me: "Your microphone isn’t being recorded right now.",
            small_waiting_others: "Meeting audio isn’t being recorded right now.",
            small_announce: "Let participants know this meeting is being recorded.",
            copy_announcement: "Copy an announcement",
            announcement_not_copied: "Couldn’t copy.",
            small_full: "Open full window",
            bar_more: "More options",
            bar_less: "Fewer options",
            bar_hide: "Hide bar",
            small_microphone: "Microphone: {}",
            small_microphones: "Microphone for the next recording",
            microphone_auto: "Auto",
            microphone_default: "the default microphone",
            microphone_auto_says: "The one your call uses, otherwise your computer’s.",
            microphone_absent: "Unplugged for now. Auto takes over.",
            microphones_unread: "Can’t list microphones right now. Auto still works. Try again in a moment.",
            microphone_not_kept: "Your microphone choice wasn’t saved. Choose it again.",
            small_microphone_gone: "The microphone you chose is unplugged. Auto takes over.",
            bar_microphone_recorded: "Recording from {}. Changes apply to the next recording.",
            bar_microphone_next: "Changes apply to the next recording.",
            bar_context: "Call topic, attendees",
            bar_context_clear: "Clear context",
            bar_context_kept: "Kept for the next recording.",
            bar_last_hearing: "{}: transcribing",
            bar_last_summary: "{}: summary being written",
            bar_last_ready: "{}: ready",
            bar_last_stopped: "{}: stopped",
            bar_last_failed: "{}: {}",
            bar_last_open: "Open",
            check_sound: "Check the sound",
            check_sound_says: "Test your microphone and meeting audio before recording.",
            minutes_not_made: "The summary couldn’t be written. The transcript is unchanged.",
            transcript_not_made: "The transcript couldn’t be made. The audio is safe.",
            record_start: "Record",
            record_stop: "Stop recording",
            shortcut: ["Keyboard shortcut", "Starts or stops a recording from anywhere."],
            test: "Test",
            key: "API key",
            context_label: "What’s the meeting about? Who’s attending?",
            appearance: [
                "Appearance",
                "Every window of Kitokey, the bar too; System follows the system’s light or dark.",
            ],
            minutes_copied: "Copied",
            context_not_saved: "Couldn’t save the context.",
            confidential_name: "Confidential meeting",
            confidential_not_saved: "Couldn’t mark the meeting as confidential. Try again.",
        },
        Language::French => Window {
            recording: "Enregistrement",
            context_not_read: "Impossible de relire le contexte\u{a0}: {}",
            record_starting: "Démarrage…",
            record_stopping: "Arrêt…",
            small_not_confidential: "Cette réunion n’est pas confidentielle. Ouvrez-la pour la marquer comme telle.",
            remote: "Les autres",
            here_described: "Vous (votre micro)",
            remote_described: "Les autres (le son de l’appel)",
            who_spoke: "Temps de parole au fil de la réunion\u{a0}: vous en haut, les autres en bas",
            unread: "{} ligne(s) illisible(s) ignorée(s).",
            export_too_long: "Le compte rendu a mis trop longtemps à s’écrire dans le dossier d’export. Exportez-le depuis «\u{a0}Partager\u{a0}».",
            export_failed: "Impossible d’écrire le compte rendu dans le dossier d’export. Choisissez un autre dossier dans les Réglages.",
            small_mic: "Votre micro",
            small_meeting: "Le son de la réunion",
            bar_silent_me: "Votre micro\u{a0}: rien depuis 2\u{a0}min. Enregistrement en cours.",
            bar_silent_others: "La réunion\u{a0}: rien depuis 2\u{a0}min. Enregistrement en cours.",
            small_nothing: "Aucun signal\u{a0}: vérifiez que le micro n’est pas coupé sur l’appareil et qu’il est allumé.",
            small_waiting_me: "Votre micro n’est pas enregistré pour l’instant.",
            small_waiting_others: "Le son de la réunion n’est pas enregistré pour l’instant.",
            small_note: "À l’arrêt, la transcription démarre toute seule. Une notification vous préviendra.",
            small_announce: "Prévenez les participants que cette réunion est enregistrée.",
            copy_announcement: "Copier l’annonce",
            announcement_not_copied: "Non copiée.",
            small_full: "Ouvrir la fenêtre complète",
            bar_more: "Plus d’options",
            bar_less: "Moins d’options",
            bar_hide: "Masquer la barre",
            small_microphone: "Micro\u{a0}: {}",
            small_microphones: "Micro du prochain enregistrement",
            microphone_auto: "Auto",
            microphone_default: "Micro par défaut",
            microphone_auto_says: "Celui de votre appel, sinon celui de l’ordinateur.",
            microphone_absent: "Débranché pour l’instant\u{a0}: Auto prend le relais.",
            microphones_unread: "Liste des micros indisponible pour l’instant. Auto fonctionne\u{202f}; réessayez dans un instant.",
            microphone_not_kept: "Votre choix de micro n’a pas été enregistré. Choisissez-le à nouveau.",
            small_microphone_gone: "Le micro choisi est débranché\u{a0}: Auto prend le relais.",
            bar_microphone_recorded: "Micro utilisé\u{a0}: {}. Un changement s’appliquera au prochain enregistrement.",
            bar_microphone_next: "Un changement s’appliquera au prochain enregistrement.",
            bar_context: "Sujet de l’appel, participants",
            bar_context_clear: "Effacer le contexte",
            bar_context_kept: "Conservé pour le prochain enregistrement.",
            bar_last_hearing: "{}\u{a0}: transcription en cours",
            bar_last_summary: "{}\u{a0}: compte rendu en cours",
            bar_last_ready: "{}\u{a0}: prête",
            bar_last_stopped: "{}\u{a0}: arrêtée",
            bar_last_failed: "{}\u{a0}: {}",
            bar_last_open: "Ouvrir",
            check_sound: "Vérifier le son",
            check_sound_says: "Testez votre micro et le son de la réunion avant d’enregistrer.",
            minutes_not_made: "Le compte rendu n’a pas pu être rédigé. La transcription n’a pas changé.",
            transcript_not_made: "La transcription n’a pas pu être faite. L’audio est intact.",
            record_start: "Enregistrer",
            record_stop: "Arrêter l’enregistrement",
            shortcut: ["Raccourci clavier", "Démarre ou arrête un enregistrement, où que vous soyez."],
            test: "Tester",
            key: "Clé d’API",
            context_label: "De quoi parle la réunion\u{202f}? Qui y participe\u{202f}?",
            appearance: [
                "Apparence",
                "Toutes les fenêtres de Kitokey, la barre aussi\u{202f}; Système suit le clair ou le sombre du système.",
            ],
            minutes_copied: "Copié",
            context_not_saved: "Impossible d’enregistrer le contexte.",
            confidential_name: "Réunion confidentielle",
            confidential_not_saved: "Impossible de marquer la réunion comme confidentielle. Réessayez.",
        },
    }
}
