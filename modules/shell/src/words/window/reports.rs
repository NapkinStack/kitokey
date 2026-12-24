//! The window's words for the last error report, in Settings, « Privacy » (D261; the drawings 22 and 23 of D247).

use super::*;

/// The window's words. A `{}` is where the window puts a number, a size or a month: it formats
/// those itself, in the language named by `locale`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Window {
    /// Shows: Settings › Privacy, a card's heading. When: always. At most: a few words. Placeholders: none.
    pub report_settings: &'static str,
    /// Shows: that card's row, and the report's dialog, as its title. When: always. At most: a few words. Placeholders:
    /// none.
    pub report_title: &'static str,
    /// Shows: that row, under its name. When: an error was seen. At most: one line. Placeholders: {} its date and time.
    pub report_kept: &'static str,
    /// Shows: the same place. When: none was. At most: one line. Placeholders: none.
    pub report_none: &'static str,
    /// Shows: that row, its button, which opens the report. When: an error was seen. At most: a few words. Placeholders:
    /// none.
    pub report_see: &'static str,
    /// Shows: the report's dialog, under its title. When: always. At most: two lines. Placeholders: none.
    pub report_says: &'static str,
    /// Shows: the report's two headings: 0 this computer, 1 the problem. When: always. At most: a few words.
    /// Placeholders: none.
    pub report_heads: [&'static str; 2],
    /// Shows: the report, a line each: 0 the system, 1 the memory, 2 the type, 3 the code, 4 the program, 5 its end, 6 the
    /// place, 7 how many times, 8 the card, 9 its driver, 10 the model. When: the report holds it. At most: one line.
    /// Placeholders: {} what it holds.
    pub report_lines: [&'static str; 11],
    /// Shows: the report, its type: 0 an internal error, 1 a crash, 2 a step not completed. When: always. At most: a few
    /// words. Placeholders: none.
    pub report_kinds: [&'static str; 3],
    /// Shows: under the report. When: nothing was copied yet. At most: one line. Placeholders: none.
    pub report_hint: &'static str,
    /// Shows: the dialog's buttons. When: always. At most: one word. Placeholders: none.
    pub report_close: &'static str,
    /// Shows: the same place, beside it. When: always. At most: one word. Placeholders: none.
    pub report_copy: &'static str,
    /// Shows: under the report. When: it was copied. At most: one line. Placeholders: none.
    pub report_copied: &'static str,
    /// Shows: the same place. When: the clipboard refused it, the report's text then selected. At most: two lines.
    /// Placeholders: none.
    pub report_not_copied: &'static str,
}

pub fn window(language: Language) -> Window {
    match language {
        Language::English => Window {
            report_settings: "Error reports",
            report_title: "Last report",
            report_kept: "{}. To copy if needed.",
            report_none: "No problem in the last 14 days.",
            report_see: "View the report",
            report_says: "This is all that Kitokey noted. It holds no word, title or name from your meetings.",
            report_heads: ["This computer", "The problem"],
            report_lines: [
                "System: {}",
                "Memory: {} GB",
                "Type: {}",
                "Code: {}",
                "Program: {}",
                "Ended with: {}",
                "Place in the code: {}",
                "Number of times: {}",
                "Graphics card: {}",
                "Driver: {}",
                "Model in use: {}",
            ],
            report_kinds: ["internal error", "crash", "step not completed"],
            report_hint: "Kitokey doesn’t send this report. You can copy it.",
            report_close: "Close",
            report_copy: "Copy",
            report_copied: "Report copied.",
            report_not_copied: "The copy didn’t work. The text is selected: copy it with the keyboard.",
        },
        Language::French => Window {
            report_settings: "Rapports d’erreur",
            report_title: "Dernier rapport",
            report_kept: "{}. À copier si besoin.",
            report_none: "Aucun problème ces 14 derniers jours.",
            report_see: "Voir le rapport",
            report_says: "C’est tout ce que Kitokey a noté. Il ne contient aucun mot, titre ou nom de vos réunions.",
            report_heads: ["Cet ordinateur", "Le problème"],
            report_lines: [
                "Système\u{a0}: {}",
                "Mémoire\u{a0}: {} Go",
                "Type\u{a0}: {}",
                "Code\u{a0}: {}",
                "Programme\u{a0}: {}",
                "Fin\u{a0}: {}",
                "Endroit du code\u{a0}: {}",
                "Nombre de fois\u{a0}: {}",
                "Carte graphique\u{a0}: {}",
                "Pilote\u{a0}: {}",
                "Modèle en cours\u{a0}: {}",
            ],
            report_kinds: ["erreur interne", "plantage", "étape non aboutie"],
            report_hint: "Kitokey n’envoie pas ce rapport. Vous pouvez le copier.",
            report_close: "Fermer",
            report_copy: "Copier",
            report_copied: "Rapport copié.",
            report_not_copied: "La copie n’a pas abouti. Le texte est sélectionné\u{a0}: copiez-le au clavier.",
        },
    }
}
