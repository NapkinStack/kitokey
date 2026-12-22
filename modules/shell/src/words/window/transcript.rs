//! The window's words for the transcript and its player.

use super::*;

/// The window's words. A `{}` is where the window puts a number, a size or a month: it formats
/// those itself, in the language named by `locale`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Window {
    /// Shows: a meeting's page, as a field's placeholder. When: search field over the transcript.
    /// At most: about 30 characters. Placeholders: none.
    pub search: &'static str,
    /// The transcript's maker: the model, on this computer.
    /// Shows: a meeting's page, as a status. When: under the transcript: the model that made it.
    /// At most: no limit. Placeholders: {} model.
    pub heard_by: &'static str,
    /// Shows: a meeting's page, the transcript's maker line: that day and hour first, its model after —
    /// "Transcrit le 13 nov. à 09:42 · Whisper small" (D93). When: the transcript says when it was made
    /// whole. At most: one line. Placeholders: {} the day and hour, in local time, without the year.
    pub transcribed_on: &'static str,
    /// Shows: a meeting's page, the line of its transcript and of its minutes, after the model — "en 3 s",
    /// "in 31 min 52 s" (D97). When: the version says how long its making took. At most: one line.
    /// Placeholders: `{}`, the time taken, its units the window's.
    pub made_in: &'static str,
    /// A voice told within a track: its label.
    /// Shows: a meeting's page, as a label. When: a voice told apart within a side. At most: about
    /// 12 characters. Placeholders: {} number.
    pub voice: &'static str,
    /// A voice the voices step told on the call's track (D202).
    /// Shows: a meeting's page, as a label. When: a line of the call whose voice the voices step told. At most: about
    /// 12 characters. Placeholders: {} number.
    pub voice_told: &'static str,
    /// The transcript's speakers named by the user (#1205): the button that opens the two fields.
    /// Shows: a meeting's page, as a button's tooltip and name. When: transcript card, a v3 meeting with its
    /// transcript. At most: about 30 characters. Placeholders: none.
    pub speakers_open: &'static str,
    /// Shows: a meeting's page, as a button. When: the speakers' names being typed. At most: one or two words.
    /// Placeholders: none.
    pub speakers_save: &'static str,
    /// Shows: a meeting's page, as a button. When: the speakers' names being typed. At most: one or two words.
    /// Placeholders: none.
    pub speakers_cancel: &'static str,
    /// Shows: a meeting's page, as a hint under the fields. When: the speakers' names being typed. At most: one
    /// line. Placeholders: none.
    pub speakers_hint: &'static str,
    /// Shows: a meeting's page, as an error under the fields, what was typed kept. When: the names could not be
    /// kept in the meeting's folder. At most: one line. Placeholders: none.
    pub speakers_not_saved: &'static str,
    /// Who spoke on one line, named by the user (D131): the speaker's button on each line, its name and tooltip.
    /// Shows: a meeting's page, as a button's name. When: a complete transcript of a v3 meeting. At most: one line.
    /// Placeholders: {} who speaks there now, {} the line's time.
    pub who_change: &'static str,
    /// Shows: a meeting's page, as a field's label. When: a line's speaker being named. At most: about 30
    /// characters. Placeholders: none.
    pub who_field: &'static str,
    /// Shows: a meeting's page, as a choice. When: a line's speaker being named, the name for that line alone.
    /// At most: about 25 characters. Placeholders: none.
    pub who_line_only: &'static str,
    /// Shows: a meeting's page, as a choice. When: a line's speaker being named, the name for every line of its
    /// voice, with how many lines it holds when the voices step told it. At most: about 40 characters. Placeholders: {}
    /// number of lines.
    pub who_everywhere: &'static str,
    /// Shows: a meeting's page, as an error under the field, what was typed kept. When: a line's speaker named with
    /// nothing but spaces. At most: one line. Placeholders: none.
    pub who_empty: &'static str,
    /// Shows: a meeting's page, as an error under the field, what was typed kept. When: the name could not be kept.
    /// At most: one line. Placeholders: {} why, as the shell says it.
    pub who_failed: &'static str,
    /// Shows: a meeting's page, as a status on the transcript. When: a redo left one line a person named without
    /// a line in the new transcript. At most: two lines. Placeholders: none.
    pub voices_lost_one: &'static str,
    /// Shows: a meeting's page, as a status on the transcript. When: a redo left several lines a person named
    /// without a line in the new transcript; plural. At most: two lines. Placeholders: {} how many.
    pub voices_lost: &'static str,
    /// Shows: a meeting's page, as a status. When: transcript card, none yet. At most: no limit.
    /// Placeholders: none.
    pub no_transcript: &'static str,
    /// Shows: a meeting's page, as a status (D150, the UX audit's m5). When: transcript card, the
    /// meeting still recording. At most: no limit. Placeholders: none.
    pub transcript_at_stop: &'static str,
    /// Shows: a meeting's page, as a help line. When: transcript still being written: what is shown
    /// is partial. At most: no limit. Placeholders: none.
    pub being_made: &'static str,
    /// Shows: a meeting's page, as a status. When: search in the transcript finds nothing. At most:
    /// no limit. Placeholders: none.
    pub no_match: &'static str,
    /// The actions' three cells, named for assistive technology alone (D46), and what a meeting
    /// left unsettled, as the summary writes it.
    /// Shows: a meeting's page, as a name for a screen reader. When: screen reader: column names of
    /// the actions table. At most: about 12 characters. Placeholders: none.
    pub actions_cells: [&'static str; 3],
    /// Shows: a meeting's page, as a status. When: written by the summary model when an action has
    /// no owner/date; MATCHED by code. At most: no limit. Placeholders: none.
    pub unsettled: &'static str,
    /// A meeting's player (D26): its button, both ways, and why a meeting has none.
    /// Shows: a meeting's page, as a button. When: player button at rest. At most: about 12
    /// characters. Placeholders: none.
    pub play: &'static str,
    /// Shows: a meeting's page, as a button. When: player button while playing. At most: about 12
    /// characters. Placeholders: none.
    pub pause: &'static str,
    /// Shows: a meeting's page, as a help line. When: audio deleted: no player. At most: no limit.
    /// Placeholders: none.
    pub no_player: &'static str,
    /// What a meeting whose audio was deleted still holds, said after `no_player`: its transcript, its summary, both;
    /// with neither, nothing is said (D217, #1229).
    /// Shows: a meeting's page, as a help line. When: audio deleted, a transcript or a summary kept. At most: no limit.
    /// Placeholders: none.
    pub no_player_kept: [&'static str; 3],
    /// Its audio is there, and no track of it is one this version plays.
    /// Shows: a meeting's page, as a help line. When: audio present but no playable track. At most:
    /// no limit. Placeholders: none.
    pub not_playable: &'static str,
    /// A line of the minutes' time, as a screen reader says it (D75): what a click on it does.
    /// Shows: a meeting's page, as a name for a screen reader. When: screen reader: a time in the
    /// minutes, click plays from there. At most: no limit. Placeholders: {} time.
    pub time_listen: &'static str,
    /// Shows: a meeting's page, as a name for a screen reader. When: screen reader: a time in the
    /// minutes, click shows the transcript passage. At most: no limit. Placeholders: {} time.
    pub time_passage: &'static str,
    /// A track the window could not play; and the drawing as the playback's slider, named.
    /// Shows: a meeting's page, as an error. When: playback failed. At most: no limit.
    /// Placeholders: none.
    pub not_played: &'static str,
    /// Shows: a meeting's page, as a name for a screen reader. When: screen reader: the playback
    /// slider. At most: no limit. Placeholders: none.
    pub playback: &'static str,
    /// Shows: a meeting's page, as a button. When: meeting lacks a transcript. At most: about 30
    /// characters. Placeholders: none.
    pub make_transcript: &'static str,
    /// A transcript's line corrected by whoever listens (D62).
    /// Shows: a meeting's page, as a name for a screen reader. When: pencil on a transcript line.
    /// At most: no limit. Placeholders: {} time.
    pub correct_line: &'static str,
    /// Shows: a meeting's page, as a list label. When: line edited by the user. At most: 18
    /// characters. Placeholders: none.
    pub corrected: &'static str,
    /// Shows: a meeting's page, as an error. When: empty correction. At most: no limit.
    /// Placeholders: none.
    pub correction_empty: &'static str,
    /// Shows: a meeting's page, as an error. When: always. At most: no limit. Placeholders: {}
    /// failure sentence.
    pub correction_failed: &'static str,
    /// Shows: a meeting's page, the transcript's copy button, as its name for a screen reader and its
    /// tooltip (D109). When: a transcript is there. At most: 24 characters. Placeholders: none.
    pub copy_transcript: &'static str,
    /// Shows: a meeting's page, beside the transcript's copy button, in its live region (D109). When:
    /// the clipboard refused the copy. At most: one line. Placeholders: none.
    pub transcript_not_copied: &'static str,
}

pub fn window(language: Language) -> Window {
    match language {
        Language::English => Window {
            search: "Search the transcript",
            heard_by: "Transcribed by {}, on this computer",
            transcribed_on: "Transcribed on {}",
            made_in: "in {}",
            voice: "voice {}",
            voice_told: "Voice {}",
            speakers_open: "Name the speakers…",
            speakers_save: "Save",
            speakers_cancel: "Cancel",
            speakers_hint: "Kept with this meeting. Leave a field empty to keep “You” or “Others”.",
            speakers_not_saved: "Kitokey could not save these names. Try again.",
            who_change: "{}: change who speaks at {}",
            who_field: "Who speaks on this line?",
            who_line_only: "This line only",
            who_everywhere: "Every line of this voice ({})",
            who_empty: "Type a name, or press Escape to cancel.",
            who_failed: "Name not saved: {}",
            voices_lost_one: "1 named line was not found in this version. The previous version keeps it.",
            voices_lost: "{} named lines were not found in this version. The previous version keeps them.",
            no_transcript: "No transcript yet.",
            transcript_at_stop: "The transcript will be written when you stop.",
            being_made: "Still transcribing. More is on its way.",
            no_match: "No results.",
            actions_cells: ["Who", "What", "When"],
            unsettled: "not specified",
            play: "Play",
            pause: "Pause",
            time_listen: "Play from {}",
            time_passage: "Go to {} in the transcript",
            not_playable: "This audio can’t be played in Kitokey.",
            not_played: "Can’t play this meeting here. Open the folder to listen in another player.",
            playback: "Playback position",
            no_player: "The audio was deleted to free up space.",
            no_player_kept: [
                "The transcript remains.",
                "The summary remains.",
                "The transcript and summary remain.",
            ],
            make_transcript: "Transcribe",
            correct_line: "Edit the line at {}",
            corrected: "edited",
            correction_empty: "A line can’t be empty. Press Escape to cancel.",
            correction_failed: "Edit not saved: {}",
            copy_transcript: "Copy transcript",
            transcript_not_copied: "Couldn’t copy the transcript.",
        },
        Language::French => Window {
            search: "Rechercher dans le texte",
            heard_by: "Transcrit par {}, sur cet ordinateur",
            transcribed_on: "Transcrit le {}",
            made_in: "en {}",
            voice: "voix {}",
            voice_told: "Voix {}",
            speakers_open: "Nommer les intervenants…",
            speakers_save: "Enregistrer",
            speakers_cancel: "Annuler",
            speakers_hint: "Gardés avec cette réunion. Laissez un champ vide pour garder «\u{a0}Vous\u{a0}» ou «\u{a0}Les autres\u{a0}».",
            speakers_not_saved: "Kitokey n’a pas pu enregistrer ces noms. Réessayez.",
            who_change: "{}\u{a0}: changer qui parle à {}",
            who_field: "Qui parle sur cette ligne\u{202f}?",
            who_line_only: "Cette ligne seulement",
            who_everywhere: "Toutes les lignes de cette voix ({})",
            who_empty: "Saisissez un nom, ou appuyez sur Échap pour annuler.",
            who_failed: "Nom non enregistré\u{a0}: {}",
            voices_lost_one: "1 ligne nommée n’a pas été retrouvée dans cette version. La version précédente la garde.",
            voices_lost: "{} lignes nommées n’ont pas été retrouvées dans cette version. La version précédente les garde.",
            no_transcript: "Pas encore de transcription.",
            transcript_at_stop: "La transcription s’écrira à l’arrêt.",
            being_made: "Transcription en cours\u{a0}: la suite arrive.",
            no_match: "Aucun résultat.",
            actions_cells: ["Qui", "Quoi", "Pour quand"],
            unsettled: "non précisé",
            play: "Écouter",
            pause: "Pause",
            time_listen: "Écouter à partir de {}",
            time_passage: "Voir le passage à {}",
            not_playable: "Cet audio ne peut pas être lu dans Kitokey.",
            not_played: "Lecture impossible ici. Ouvrez le dossier pour l’écouter avec un autre lecteur.",
            playback: "Position de lecture",
            no_player: "L’audio a été supprimé pour faire de la place.",
            no_player_kept: [
                "La transcription reste.",
                "Le compte rendu reste.",
                "La transcription et le compte rendu restent.",
            ],
            make_transcript: "Transcrire",
            correct_line: "Corriger la ligne à {}",
            corrected: "corrigé",
            correction_empty: "Une ligne ne peut pas être vide. Appuyez sur Échap pour annuler.",
            correction_failed: "Correction non enregistrée\u{a0}: {}",
            copy_transcript: "Copier la transcription",
            transcript_not_copied: "Impossible de copier la transcription.",
        },
    }
}
