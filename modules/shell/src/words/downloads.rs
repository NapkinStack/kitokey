//! What arrives and what is left: downloads, freed audio, the trial, the carried-over meetings.

use super::*;

/// The menu's entry that fetches the default model: what it is, how big, and from where — the
/// user's click on it is their agreement. Its size in the language's units, as the window says it (#1480).
pub fn download(language: Language, bytes: u64, host: &str) -> String {
    // Shows: the Kitokey icon's menu, as a menu entry. When: the default model is not here.
    // At most: about 60 characters. Placeholders: {size} the model's size, {host} where it comes
    // from.
    match language {
        Language::English => format!("Download the model ({size}, {host})", size = crate::model::size(bytes)),
        Language::French => format!("Télécharger le modèle ({size}, {host})", size = taille(bytes)),
    }
}

/// The same entry while the model comes.
pub fn downloading(language: Language, percent: u64) -> String {
    // Shows: the same entry. When: the model comes. At most: about 40 characters. Placeholders:
    // {percent} the share come.
    match language {
        Language::English => format!("Downloading the model… {percent} %"),
        Language::French => format!("Téléchargement du modèle… {percent}\u{a0}%"),
    }
}

/// The entry while the model comes, from the bytes held: the share come — then, once every
/// byte is there, that its fingerprint is being checked.
pub fn fetching(language: Language, held: u64, bytes: u64) -> String {
    // Shows: the same entry. When: every byte is there and the fingerprint is checked. At most:
    // about 40 characters. Placeholders: none.
    if held >= bytes {
        return match language {
            Language::English => "Verifying the model…",
            Language::French => "Vérification du modèle…",
        }
        .to_string();
    }
    downloading(language, held * 100 / bytes.max(1))
}

/// A size in French, as the window's `size` says it with `Intl` (window.js): the window's units, the unit
/// chosen on the value as written, a decimal only under 10, digits grouped by a narrow no-break
/// space, a decimal comma — « 10 000 000 Go », « 1,2 Go » (#1478).
fn taille(bytes: u64) -> String {
    let rounded = |v: f64, unit: usize| {
        let d = if v < 10.0 && unit > 0 { 10.0 } else { 1.0 };
        (v * d).round() / d
    };
    let (mut value, mut unit) = (bytes as f64, 0);
    while rounded(value, unit) >= 1000.0 && unit < 3 {
        value /= 1000.0;
        unit += 1;
    }
    let tenths = (rounded(value, unit) * 10.0).round() as u64;
    let whole = (tenths / 10).to_string();
    let mut grouped = String::new();
    for (index, digit) in whole.chars().enumerate() {
        if index > 0 && (whole.len() - index).is_multiple_of(3) {
            grouped.push('\u{202f}');
        }
        grouped.push(digit);
    }
    if !tenths.is_multiple_of(10) {
        grouped.push_str(&format!(",{}", tenths % 10));
    }
    format!("{grouped}\u{a0}{}", window(Language::French).units[unit])
}

/// Why the system's trash did not take the audio, in the user's words rather than the system's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    NotAllowed,
    NoSpace,
    Other,
}

/// Said when the audio of meetings kept longer than the settings say went to the system's trash;
/// or, `Err`, why it could not.
pub fn audio_trashed(language: Language, outcome: &Result<(usize, u32), Refusal>) -> Notice {
    // Shows: a notification, its title then its body. When: audio kept longer than the settings say
    // went to the trash, or could not. At most: the title, 50 characters; the body, no limit.
    // Placeholders: {meetings} how many meetings, {} how long the audio is kept.
    let (title, body) = match (language, outcome) {
        (Language::English, Ok((1, days))) => (
            "Audio moved to trash".to_string(),
            format!(
                "The audio of 1 meeting older than {} is in the trash; its transcript and summary remain.",
                english_days(*days)
            ),
        ),
        (Language::English, Ok((meetings, days))) => (
            "Audio moved to trash".to_string(),
            format!(
                "The audio of {meetings} meetings older than {} is in the trash; their transcripts and summaries remain.",
                english_days(*days)
            ),
        ),
        (Language::French, Ok((1, days))) => (
            "Audio déplacé dans la corbeille".to_string(),
            format!(
                "L’audio d’une réunion de plus {} est dans la corbeille\u{202f}; sa transcription et son compte rendu restent.",
                french_days(*days)
            ),
        ),
        (Language::French, Ok((meetings, days))) => (
            "Audio déplacé dans la corbeille".to_string(),
            format!(
                "L’audio de {meetings} réunions de plus {} est dans la corbeille\u{202f}; leurs transcriptions et comptes rendus restent.",
                french_days(*days)
            ),
        ),
        // The trash may have taken some before it refused: what is said holds either way.
        (Language::English, Err(refusal)) => (
            "Some audio couldn’t be moved to the trash".to_string(),
            format!(
                "{} The rest is untouched. Nothing was deleted.",
                match refusal {
                    Refusal::NotAllowed => "The trash refused access.",
                    Refusal::NoSpace => "The trash is full.",
                    Refusal::Other => "The system trash refused these files.",
                }
            ),
        ),
        (Language::French, Err(refusal)) => (
            "Audio pas entièrement mis à la corbeille".to_string(),
            format!(
                "{} Le reste est intact\u{a0}: rien n’a été supprimé.",
                match refusal {
                    Refusal::NotAllowed => "La corbeille a refusé l’accès.",
                    Refusal::NoSpace => "La corbeille est pleine.",
                    Refusal::Other => "La corbeille du système a refusé ces fichiers.",
                }
            ),
        ),
    };
    Notice { title, body }
}

/// What is left of the trial, said in Settings (D83): its days and its meetings; the days alone once
/// the meetings are made, the meetings alone once the days have passed.
pub fn trial_left(left: Left, language: Language) -> String {
    // Shows: Settings, under the trial's name, as a status. When: a trial licence. At most: no
    // limit. Placeholders: {days} the days left, {meetings} the meetings left.
    let counted = |count: u32, one: &str, many: &str| {
        if count == 1 {
            format!("1 {one}")
        } else {
            format!("{count} {many}")
        }
    };
    let (days, meetings) = match language {
        Language::English => (counted(left.days, "day", "days"), counted(left.meetings, "meeting", "meetings")),
        Language::French => (counted(left.days, "jour", "jours"), counted(left.meetings, "réunion", "réunions")),
    };
    match (language, left.days, left.meetings) {
        (Language::English, 0, _) => format!("{meetings} left."),
        (Language::English, _, 0) => format!("{days} left."),
        (Language::English, ..) => format!("{days} and {meetings} left. The trial ends when both run out."),
        (Language::French, 0, _) => format!("Il reste {meetings}."),
        (Language::French, _, 0) => format!("Il reste {days}."),
        (Language::French, ..) => format!("Il reste {days} et {meetings}\u{202f}; l’essai se termine quand les deux sont épuisés."),
    }
}

fn english_days(days: u32) -> String {
    // Shows: inside audio_trashed's sentence. When: always. At most: about 10 characters.
    // Placeholders: {days} the days.
    if days == 1 { "1 day".to_string() } else { format!("{days} days") }
}

fn french_days(days: u32) -> String {
    // Shows: inside audio_trashed's sentence. When: always. At most: about 14 characters.
    // Placeholders: {days} the days.
    if days == 1 {
        "d’un jour".to_string()
    } else {
        format!("de {days} jours")
    }
}

/// Said when a transcript needs the default model and it is not on the machine: nothing is
/// fetched until the user chooses the menu's entry.
/// Wholeheard became Kitokey (D86), as Summit became Wholeheard (D28): said once, at the first start, when something was carried over.
pub fn carried_over(language: Language) -> Notice {
    // Shows: a notification, its title then its body. When: the first start after Wholeheard became
    // Kitokey, something carried over. At most: the title, 50 characters; the body, no limit.
    // Placeholders: none.
    let (title, body) = match language {
        Language::English => (
            "Wholeheard is now Kitokey",
            "Your settings, meetings and transcription model have been carried over. You may be asked for the keyboard shortcut once more.",
        ),
        Language::French => (
            "Wholeheard s’appelle maintenant Kitokey",
            "Vos réglages, vos réunions et le modèle de transcription ont été repris. Le raccourci clavier pourra vous être redemandé une fois.",
        ),
    };
    Notice {
        title: title.into(),
        body: body.into(),
    }
}

/// What the user held under an earlier name could not all be carried over: left where they were, tried again next start.
/// Said in plain words: the technical reason goes to what Kitokey writes for whoever debugs it.
pub fn carry_failed(language: Language) -> Notice {
    // Shows: a notification, its title then its body. When: what was held under the earlier name
    // was not all carried over. At most: the title, 50 characters; the body, no limit.
    // Placeholders: none.
    let (title, body) = match language {
        Language::English => (
            "Some Wholeheard settings weren’t carried over",
            "Nothing is lost. Kitokey will try again next time it starts.",
        ),
        Language::French => (
            "Réglages de Wholeheard en partie non repris",
            "Rien n’est perdu\u{a0}: Kitokey réessaiera au prochain démarrage.",
        ),
    };
    Notice {
        title: title.into(),
        body: body.into(),
    }
}

pub fn model_needed(language: Language, bytes: u64, host: &str) -> Notice {
    // Shows: a notification, its title then its body. When: a transcript needs the default model
    // and it is not here. At most: the title, 50 characters; the body, no limit. Placeholders:
    // {entry} the menu's entry that fetches it.
    let entry = download(language, bytes, host);
    let (title, body) = match language {
        Language::English => (
            "Transcription model needed",
            format!("It downloads once, with your OK: choose “{entry}” in the Kitokey menu. The recording is saved."),
        ),
        Language::French => (
            "Modèle de transcription requis",
            format!(
                "Il se télécharge une seule fois, avec votre accord\u{a0}: choisissez «\u{a0}{entry}\u{a0}» dans le menu de Kitokey. L’enregistrement est conservé."
            ),
        ),
    };
    notice(title, body).expect("always said")
}

/// The fetch of `kitokey-llm`'s model ended (D143): ready, or why not and what to do. Said as the
/// summary engine (V6), never as a model.
pub fn llm_fetched(outcome: &Result<(), crate::model::Failed>, language: Language) -> Notice {
    // Shows: a notification, its title then its body. When: the fetch of the summary engine ended.
    // At most: the title, 50 characters; the body, no limit. Placeholders: {needed} the space it
    // needs, {free} the space free.
    use crate::model::{Failed, size};
    use Language::{English, French};
    let (title, body) = match (outcome, language) {
        (Ok(()), English) => (
            "Summary engine ready",
            "Verified. Summaries are now written on this computer.".to_string(),
        ),
        (Ok(()), French) => (
            "Moteur de rédaction prêt",
            "Vérifié. Le compte rendu s’écrit désormais sur cet ordinateur.".to_string(),
        ),
        (Err(Failed::NoRoom { needed, free }), English) => (
            "Not enough space for the summary engine",
            format!(
                "It needs {needed} and {free} is free. Free up some space, then try again.",
                needed = size(*needed),
                free = size(*free)
            ),
        ),
        (Err(Failed::NoRoom { needed, free }), French) => (
            "Pas assez d’espace pour le moteur",
            format!(
                "Il faut {needed} et {free} sont libres. Libérez de l’espace, puis réessayez.",
                needed = taille(*needed),
                free = taille(*free)
            ),
        ),
        (Err(Failed::Cut(_)), English) => (
            "Summary engine download interrupted",
            "Try again: the download resumes where it stopped.".to_string(),
        ),
        (Err(Failed::Cut(_)), French) => (
            "Téléchargement du moteur interrompu",
            "Réessayez\u{a0}: le téléchargement reprend là où il s’est arrêté.".to_string(),
        ),
        (Err(Failed::NotPublished(_)), English) => (
            "Summary engine download failed",
            "The file received was not the one expected and was deleted. You can try again.".to_string(),
        ),
        (Err(Failed::NotPublished(_)), French) => (
            "Échec du téléchargement du moteur",
            "Le fichier reçu n’était pas celui attendu et a été supprimé. Vous pouvez réessayer.".to_string(),
        ),
        (Err(Failed::Cancelled), English) => (
            "Summary engine download cancelled",
            "You can download it again from Settings.".to_string(),
        ),
        (Err(Failed::Cancelled), French) => (
            "Téléchargement du moteur annulé",
            "Vous pouvez le télécharger à nouveau depuis les Réglages.".to_string(),
        ),
    };
    notice(title, body).expect("always said")
}

/// What a model of Settings' list is good for, as the list says it (D37, D40).
pub fn offered_good(language: Language, good: Good) -> &'static str {
    // Shows: Settings' list of models to download, beside a model. When: always. At most: about 30
    // characters. Placeholders: none.
    match (language, good) {
        (Language::English, Good::Recommended) => "Recommended: most accurate, fast on a recent computer",
        (Language::French, Good::Recommended) => "Recommandé\u{a0}: le plus précis, rapide sur un ordinateur récent",
        (Language::English, Good::Faster) => "Faster, less accurate: for older computers",
        (Language::French, Good::Faster) => "Plus rapide, moins précis\u{a0}: pour un ordinateur plus ancien",
    }
}

/// Said when the model's fetch ended: ready, and the transcript begun — or not, with why, and
/// that nothing of it was used.
pub fn fetched(outcome: &Result<(), String>, chosen: bool, language: Language) -> Notice {
    // Shows: a notification, its title then its body. When: the model's fetch ended. At most: the
    // title, 50 characters; the body, no limit. Placeholders: none.
    use Language::{English, French};
    let (title, body) = match (outcome, chosen, language) {
        (Ok(()), true, English) => ("Model ready", "Model verified. Transcription is starting."),
        (Ok(()), true, French) => ("Modèle prêt", "Modèle vérifié. La transcription démarre."),
        // Another than the one chosen: the choice stays the user's (D37).
        (Ok(()), false, English) => ("Model ready", "Model verified. Choose it in Settings for your next transcripts."),
        (Ok(()), false, French) => (
            "Modèle prêt",
            "Modèle vérifié. Choisissez-le dans les Réglages pour vos prochaines transcriptions.",
        ),
        (Err(_), _, English) => ("Model download failed", "Nothing was changed. You can try again."),
        (Err(_), _, French) => ("Échec du téléchargement du modèle", "Rien n’a été modifié. Vous pouvez réessayer."),
    };
    notice(title, body.to_string()).expect("always said")
}

/// The sentence « Copier l'annonce » puts on the clipboard, for the call's chat (D50): in the
/// meeting's language when it says French or English, else in the window's.
pub fn announcement(meeting: Option<&str>, window: Language) -> &'static str {
    // Shows: the clipboard, for the call's chat. When: « Copier l’annonce » is pressed. At most: no
    // limit. Placeholders: none.
    let language = match meeting {
        Some("fr") => Language::French,
        Some("en") => Language::English,
        _ => window,
    };
    match language {
        Language::French => {
            "J’enregistre cette réunion pour en faire le compte rendu. Dites-le-moi si vous préférez que je ne le fasse pas."
        }
        Language::English => "I’m recording this meeting to write a summary. Let me know if you’d rather I didn’t.",
    }
}
