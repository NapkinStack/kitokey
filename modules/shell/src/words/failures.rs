//! What failed and why: refusals, causes, troubles, a model's name as the page says it.

use super::*;

/// What can stand in the shell's own way, before or beside a recording.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trouble {
    /// The program that records could not be started: what the system said of it.
    NoRecorder(String),
    /// The settings file was not read: which setting, on which line (#783).
    Settings(Refused),
    /// The desktop did not bind the global shortcut: what it said of it.
    Shortcut(String),
    /// The model a transcript is heard with is not on the machine: where it was looked for.
    NoModel(String),
    /// The program that hears could not be started: what the system said of it.
    NoTranscriber(String),
    /// The meetings' folder could not be made or written: where it is.
    NoFolder(String),
    /// A transcript was asked for, and no recording is in the folder of sessions.
    NoSession,
}

/// What the window's page shows of what a program said of a failure: it, in developer mode;
/// else nothing — the page says the failure in plain words (D29).
pub fn shown_detail(said: &str, developer: bool) -> String {
    if developer { said.to_string() } else { String::new() }
}

/// Why a command the page called failed: each is one sentence below. What no gesture of the user
/// can reach — the page refuses it first, or offers nothing else — is `Unexpected`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    Unexpected,
    NoMeeting,
    /// Said at the list, where its page was asked: nowhere to go back to.
    MeetingGone,
    Busy,
    NotComplete,
    MeetingFile,
    /// A name answered on voices told again, or named otherwise, since the page showed them (D255).
    VoicesChanged,
    Trash(Refusal),
    Confidential,
    NoneChosen,
    /// A service or a server that lists no model for the minutes: none at all, or for code alone (D224).
    NoneListed,
    NoTranscript,
    ProviderChanged,
    ModelUnnamed,
    ModelAbsent,
    BadAddress,
    /// The voices' alone: https, or this computer.
    InClear,
    /// OpenAI's address typed for the transcription, which it makes no more (#1802).
    HearingWithdrawn,
    FolderUnnamed,
    FolderNotWhole,
    FolderUnmade,
    Autostart,
    /// The settings file refused, which setting and where (#783): under the command it stopped,
    /// and, `SettingsLocked`, alone on Settings.
    SettingsUnread(Refused),
    SettingsLocked(Refused),
    SettingsUnwritten,
    FolderNotOpened,
    LinkNotOpened,
    DatesNotSaved,
    /// A meeting exported (D121): the file not written where the user chose.
    ExportNotWritten,
    /// An export, a calendar file included, whose program no longer worked and was ended (#1884).
    ExportTooLong,
    KeyboardSettings,
    Keyring,
    ProgramNotStarted,
    TestRefused,
    /// A destination (D110): no name a person reads, a name already given, or an address refused.
    DestinationUnnamed,
    DestinationNamed,
    DestinationRefused,
}

/// A failure's sentence. Most follow the page's own « not saved: » and so start in lower case; those
/// the page shows alone, `NoneListed`, `FolderNotOpened`, `LinkNotOpened`, `KeyboardSettings` and `SettingsLocked`, are whole.
pub fn failure(failure: Failure, language: Language) -> String {
    use Language::*;
    match (failure, language) {
        // Shows: under a command the window refused, after « not saved: », or alone where the page
        // shows it. When: the command named by its arm fails. At most: no limit. Placeholders:
        // none.
        (Failure::Trash(refusal), _) => return audio_trashed(language, &Err(refusal)).body,
        (Failure::Unexpected, English) => "Something went wrong. Try again; if it keeps happening, restart Kitokey.",
        (Failure::Unexpected, French) => "Une erreur s’est produite. Réessayez\u{202f}; si le problème persiste, redémarrez Kitokey.",
        (Failure::MeetingGone, English) => "this meeting is no longer in the meetings folder.",
        (Failure::MeetingGone, French) => "cette réunion n’est plus dans le dossier des réunions.",
        (Failure::NoMeeting, English) => "this meeting is no longer in the meetings folder. Go back to the list.",
        (Failure::NoMeeting, French) => "cette réunion n’est plus dans le dossier des réunions. Revenez à la liste.",
        (Failure::Busy, English) => "this meeting is being processed. Try again when it’s done.",
        (Failure::Busy, French) => "cette réunion est en cours de traitement. Réessayez une fois terminé.",
        (Failure::NotComplete, English) => "its transcript is incomplete. Redo it first.",
        (Failure::NotComplete, French) => "sa transcription est incomplète. Refaites-la d’abord.",
        (Failure::MeetingFile, English) => "can’t write to its folder. Check disk space and folder permissions, then try again.",
        (Failure::MeetingFile, French) => {
            "impossible d’écrire dans son dossier. Vérifiez l’espace disque et vos droits sur ce dossier, puis réessayez."
        }
        (Failure::VoicesChanged, English) => "its voices have changed since. Check the names shown, then try again.",
        (Failure::VoicesChanged, French) => "ses voix ont changé depuis. Vérifiez les prénoms affichés, puis réessayez.",
        (Failure::Confidential, English) => "this meeting is confidential, so nothing is sent.",
        (Failure::Confidential, French) => "cette réunion est confidentielle\u{a0}: rien n’est envoyé.",
        (Failure::NoneChosen, English) => "no model chosen. Choose one in Settings, then try again.",
        (Failure::NoneChosen, French) => "aucun modèle choisi. Choisissez-en un dans les Réglages, puis réessayez.",
        (Failure::NoneListed, English) => {
            "Nothing to choose from for summaries: what’s made for code is left out. Enter a name under “Advanced”."
        }
        (Failure::NoneListed, French) => {
            "Rien à choisir pour les comptes rendus\u{a0}: ce qui est fait pour le code est écarté. Indiquez un nom dans «\u{a0}Avancé\u{a0}»."
        }
        (Failure::NoTranscript, English) => "this meeting has no transcript yet. Transcribe it first.",
        (Failure::NoTranscript, French) => "cette réunion n’a pas encore de transcription. Transcrivez-la d’abord.",
        (Failure::ProviderChanged, English) => "the summary service changed. Review this page again.",
        (Failure::ProviderChanged, French) => "le service de compte rendu a changé. Vérifiez à nouveau cette page.",
        (Failure::ModelUnnamed, English) => "enter a model name, then try again.",
        (Failure::ModelUnnamed, French) => "indiquez un modèle, puis réessayez.",
        (Failure::ModelAbsent, English) => "this model isn’t installed. Download it in Settings.",
        (Failure::ModelAbsent, French) => "ce modèle n’est pas installé. Téléchargez-le dans les Réglages.",
        (Failure::BadAddress, English) => "the address must start with https or http.",
        (Failure::BadAddress, French) => "l’adresse doit commencer par https ou http.",
        (Failure::InClear, English) => "the address must start with https, except for a server on this computer.",
        (Failure::InClear, French) => "l’adresse doit commencer par https, sauf pour un serveur sur cet ordinateur.",
        (Failure::HearingWithdrawn, English) => "OpenAI is no longer offered for transcription. Choose another service, or this computer.",
        (Failure::HearingWithdrawn, French) => {
            "OpenAI n’est plus proposé pour la transcription. Choisissez un autre service, ou cet ordinateur."
        }
        (Failure::FolderUnnamed, English) => "choose a folder, then try again.",
        (Failure::FolderUnnamed, French) => "choisissez un dossier, puis réessayez.",
        (Failure::FolderNotWhole, English) => "enter the folder’s full path (starting with / or ~).",
        (Failure::FolderNotWhole, French) => "indiquez le chemin complet du dossier (commençant par / ou ~).",
        // On the Mac, a path typed opens nothing to the sandboxed app, the system's dialog does (#1758); a folder chosen
        // there may be read-only: one sentence true of both.
        (Failure::FolderUnmade, English) => by_system!(
            "can’t write in this folder. With the button beside it, choose a folder you have permission to write to.",
            "can’t write in this folder. Check that you have permission to write there.",
            "can’t write in this folder. Check that you have permission to write there.",
        ),
        (Failure::FolderUnmade, French) => by_system!(
            "impossible d’écrire dans ce dossier. Avec le bouton à côté, choisissez un dossier où vous avez le droit d’écrire.",
            "impossible d’écrire dans ce dossier. Vérifiez que vous avez le droit d’y écrire.",
            "impossible d’écrire dans ce dossier. Vérifiez que vous avez le droit d’y écrire.",
        ),
        (Failure::Autostart, English) => by_system!(
            "can’t change the start-at-login setting. Change it in System Settings › General › Login Items & Extensions.",
            "can’t change the start-at-login setting. Check that your home folder is writable.",
            "can’t change the start-at-login setting. Change it in Settings › Apps › Startup.",
        ),
        (Failure::Autostart, French) => by_system!(
            "impossible de modifier le lancement automatique. Changez-le dans Réglages Système › Général › Ouverture et extensions.",
            "impossible de modifier le lancement automatique. Vérifiez que votre dossier personnel est accessible en écriture.",
            "impossible de modifier le lancement automatique. Changez-le dans Paramètres › Applications › Démarrage.",
        ),
        // Shows: under a command the window refused, after « not saved: », then the refusal.
        // When: the settings file cannot be read as settings. At most: no limit. Placeholders: {} the refusal.
        (Failure::SettingsUnread(why), English) => return format!("the settings file can’t be read. {}", refused(&why, language)),
        (Failure::SettingsUnread(why), French) => {
            return format!("le fichier de réglages est illisible. {}", refused(&why, language));
        }
        // Shows: alone on Settings, then the refusal. When: the settings file cannot be read.
        // At most: no limit. Placeholders: {} the refusal.
        (Failure::SettingsLocked(why), English) => {
            return format!(
                "The settings file can’t be read. Kitokey won’t change it until it’s fixed. {}",
                refused(&why, language)
            );
        }
        (Failure::SettingsLocked(why), French) => {
            return format!(
                "Le fichier de réglages est illisible\u{a0}: Kitokey n’y touchera pas tant qu’il n’est pas corrigé. {}",
                refused(&why, language)
            );
        }
        // Shows: under a command the window refused, after « not saved: », or alone where the page
        // shows it (the folder, the keyboard settings). When: the command named by its arm fails.
        // At most: no limit. Placeholders: none.
        (Failure::SettingsUnwritten, English) => "can’t save the settings file. Check disk space, then try again.",
        (Failure::SettingsUnwritten, French) => {
            "impossible d’enregistrer le fichier de réglages. Vérifiez l’espace disque, puis réessayez."
        }
        (Failure::FolderNotOpened, English) => "Couldn’t open the folder. Open it from your file manager.",
        (Failure::FolderNotOpened, French) => "Impossible d’ouvrir le dossier. Ouvrez-le depuis votre gestionnaire de fichiers.",
        (Failure::DatesNotSaved, English) => "the calendar file wasn’t written. Choose another folder, then try again.",
        (Failure::DatesNotSaved, French) => "le fichier d’agenda n’a pas pu être écrit. Choisissez un autre dossier, puis réessayez.",
        (Failure::ExportTooLong, English) => "the file took too long to write. Try again.",
        (Failure::ExportTooLong, French) => "le fichier a mis trop longtemps à s’écrire. Réessayez.",
        (Failure::ExportNotWritten, English) => "the file couldn’t be written. Choose another folder, or free some space, then try again.",
        (Failure::ExportNotWritten, French) => "le fichier n’a pas pu être écrit. Choisissez un autre dossier, ou libérez de la place, puis réessayez.",
        (Failure::LinkNotOpened, English) => "Couldn’t open your browser. Save the dates as a calendar file instead.",
        (Failure::LinkNotOpened, French) => "Impossible d’ouvrir le navigateur. Enregistrez plutôt les dates dans un fichier d’agenda.",
        (Failure::KeyboardSettings, English) => "Can’t open keyboard settings from here. Open them from your system settings.",
        (Failure::KeyboardSettings, French) => {
            "Impossible d’ouvrir les réglages du clavier d’ici. Ouvrez-les depuis les paramètres du système."
        }
        (Failure::Keyring, English) => by_system!(
            "Keychain isn’t responding. Unlock it, then try again.",
            "your keyring isn’t responding. Unlock it, then try again.",
            "Credential Manager isn’t responding. Try again in a moment.",
        ),
        (Failure::Keyring, French) => by_system!(
            "le Trousseau d’accès ne répond pas. Déverrouillez-le, puis réessayez.",
            "le trousseau de clés ne répond pas. Déverrouillez-le, puis réessayez.",
            "le Gestionnaire d’informations d’identification ne répond pas. Réessayez dans un instant.",
        ),
        (Failure::ProgramNotStarted, English) => "part of Kitokey couldn’t start. Reinstall Kitokey.",
        (Failure::ProgramNotStarted, French) => "un composant de Kitokey n’a pas pu démarrer. Réinstallez Kitokey.",
        (Failure::TestRefused, English) => "check the address, model name and key, then try again.",
        (Failure::TestRefused, French) => "vérifiez l’adresse, le nom du modèle et la clé, puis réessayez.",
        (Failure::DestinationUnnamed, English) => "give the destination a name of one line, at most 40 characters.",
        (Failure::DestinationUnnamed, French) => "donnez à la destination un nom d’une ligne, de 40 caractères au plus.",
        (Failure::DestinationNamed, English) => "a destination already has this name. Choose another.",
        (Failure::DestinationNamed, French) => "une destination porte déjà ce nom. Choisissez-en un autre.",
        (Failure::DestinationRefused, English) => {
            "this address is refused: paste the channel’s webhook address, starting with https://, not one on this computer or its network."
        }
        (Failure::DestinationRefused, French) => {
            "cette adresse est refusée\u{a0}: collez l’adresse du webhook du canal, qui commence par https://, et non une adresse de cet ordinateur ou de son réseau."
        }
    }
    .to_string()
}

/// What a command that failed hands the page: a sentence of these words, and only here made — and,
/// in developer mode, the raw text on the line under it (D47).
#[derive(Debug, PartialEq, serde::Serialize)]
#[serde(transparent)]
pub struct Told(String);

/// A failure as the page is told it.
pub fn told(which: Failure, detail: &str, language: Language, developer: bool) -> Told {
    let sentence = failure(which, language);
    let shown = shown_detail(detail, developer);
    Told(if shown.is_empty() {
        sentence
    } else {
        format!("{sentence}\n{shown}")
    })
}

/// « Check and save » failed with no cause named: the sentence that says the model does not answer, whatever came.
pub fn test_refused(told: Told, language: Language) -> Told {
    Told(window(language).models.test_failed.replacen("{}", &told.0, 1))
}

/// What kept a service from being tried, said as what it is for the person: nothing was saved.
pub fn not_saved(told: Told, language: Language) -> Told {
    Told(window(language).meeting.not_saved.replacen("{}", &told.0, 1))
}

/// « Check and save » failed for a cause its program named: that sentence alone, the raw text only in developer mode.
pub fn test_caused(which: Cause, detail: &str, language: Language, developer: bool) -> Told {
    test_said(cause(which, language), detail, developer)
}

/// The same, its sentence the one of the step tested.
pub fn test_said(sentence: &str, detail: &str, developer: bool) -> Told {
    let shown = shown_detail(detail, developer);
    Told(if shown.is_empty() {
        sentence.to_string()
    } else {
        format!("{sentence}\n{shown}")
    })
}

/// A quantisation's or a precision's tag, as a model's id ends with it: q4_K_M, iq3_xs, fp16, bf16,
/// f32, int8 — what only machines read.
fn quantised(tag: &str) -> bool {
    let tag = tag.to_ascii_lowercase();
    let q = tag.strip_prefix('i').unwrap_or(&tag);
    if let Some(rest) = q.strip_prefix('q') {
        let mut chars = rest.chars();
        if chars.next().is_some_and(|c| c.is_ascii_digit()) {
            let more = chars.as_str();
            return more.is_empty()
                || more.strip_prefix('_').is_some_and(|parts| {
                    parts
                        .split('_')
                        .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric()))
                });
        }
    }
    let float = |t: &str, bits: &str| t.strip_prefix('f').is_some_and(|t| t.strip_prefix('p').unwrap_or(t) == bits);
    float(tag.strip_prefix('b').unwrap_or(&tag), "16") || float(&tag, "32") || tag == "int4" || tag == "int8"
}

/// A date of release, as a model's id ends with it: 20241022, 2024-08-06, 06-2025.
fn dated(tag: &str) -> bool {
    let digits = |t: &str, n: usize| t.len() == n && t.chars().all(|c| c.is_ascii_digit());
    let parts: Vec<&str> = tag.split('-').collect();
    match parts[..] {
        [one] => digits(one, 8),
        [year, month, day] => digits(year, 4) && digits(month, 2) && digits(day, 2),
        [month, year] => digits(month, 2) && digits(year, 4),
        _ => false,
    }
}

/// `name` without the first tail, after one of `separators`, that `tail` recognises — cut where a
/// character begins, never inside one.
fn without_tail<'a>(name: &'a str, separators: &[char], tail: impl Fn(&str) -> bool) -> &'a str {
    for (at, c) in name.char_indices() {
        let (before, from) = name.split_at(at);
        let mut rest = from.chars();
        rest.next();
        if separators.contains(&c) && tail(rest.as_str()) {
            return before;
        }
    }
    name
}

/// What JavaScript's `\s` matches: its white space and line ends — U+FEFF among them, U+0085 not.
fn js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
    )
}

/// What people say of a model: the page's `modelSaid`, character for character (`tests/model_said.rs`
/// runs both) — the name the signed list gives it (D241), else the last part of its id, without what only machines read: a file's extension, a tag
/// "latest", a date of release, a quantisation.
pub fn model_said(model: &str) -> String {
    if let Some(name) = crate::registry::list().names().remove(model) {
        return name;
    }
    let mut name = model.split('/').rfind(|part| !part.is_empty()).unwrap_or(model);
    // One extension, the last.
    if let Some((before, extension)) = name.rsplit_once('.')
        && (extension.eq_ignore_ascii_case("gguf") || extension.eq_ignore_ascii_case("bin"))
    {
        name = before;
    }
    // Its tag "latest", after a colon or a dash.
    if let Some((before, tag)) = name.rsplit_once([':', '-'])
        && tag.eq_ignore_ascii_case("latest")
    {
        name = before;
    }
    name = without_tail(name, &['-', '_', ':', '.'], quantised);
    name = without_tail(name, &['-', '_', ':'], dated);
    let machine = |word: &str| quantised(word) || ["qat", "k", "m", "s", "l"].contains(&word.to_ascii_lowercase().as_str());
    let mut words: Vec<&str> = name
        .split(|c: char| c == '-' || c == '_' || c == ':' || js_space(c))
        .filter(|w| !w.is_empty())
        .collect();
    while words.len() > 1 && words.last().is_some_and(|word| machine(word)) {
        words.pop();
    }
    if words.is_empty() || (words.len() == 1 && machine(words[0])) {
        return model.to_string();
    }
    let short = |w: &str| (1..=2).contains(&w.len()) && w.chars().all(|c| c.is_ascii_digit());
    let mut said: Vec<String> = Vec::new();
    for word in words {
        let mut chars = word.chars();
        let first = chars.next();
        // A version written with dashes — claude-sonnet-4-5 — is said with its point.
        if short(word) && said.last().is_some_and(|last| last.split('.').all(short)) {
            let last = said.last_mut().expect("checked above");
            last.push('.');
            last.push_str(word);
        } else if word.to_lowercase() == "gpt" {
            said.push("GPT".into());
        } else if let Some(first) = first.filter(char::is_ascii_lowercase) {
            said.push(format!("{}{}", first.to_ascii_uppercase(), chars.as_str()));
        } else {
            said.push(word.to_string());
        }
    }
    said.join(" ")
}

/// The cause's sentence, said of the meeting's own model when it was its (`own`, as its id is) and the
/// gesture is another model — then « Refaire… › Avancé » —, else Settings' sentence: the one the page
/// and the notification both say (D91).
pub fn cause_said(cause: Cause, own: Option<&str>, language: Language) -> String {
    match own.zip(cause_own(cause, language)) {
        Some((model, sentence)) => sentence.replacen("{}", &model_said(model), 1),
        None => self::cause(cause, language).to_string(),
    }
}

/// Why minutes were not made by the meeting's own model, chosen in « Avancé » (D91), where the gesture
/// is another model: `{}` its name, the page's; chosen again in *Refaire…*, never in Settings. None
/// where the gesture is the provider's — a key, credit, an address —: `cause`'s sentence says it.
pub fn cause_own(cause: Cause, language: Language) -> Option<&'static str> {
    // Shows: the same, when the meeting's own model failed. When: its cause calls for another
    // model. At most: no limit. Placeholders: {} the model's name, as the page says it.
    use Language::{English, French};
    Some(match (cause, language) {
        (Cause::TooSlow, English) => {
            "{}, chosen for this meeting, took too long to respond. Try again later or choose a faster engine in Redo\u{a0}› Write the summary again."
        }
        (Cause::TooSlow, French) => {
            "{}, choisi pour cette réunion, n’a pas répondu à temps. Réessayez plus tard ou choisissez un moteur plus rapide dans Refaire\u{a0}› Refaire le compte rendu."
        }
        (Cause::UnknownModel, English) => {
            "The service doesn’t recognize {}, chosen for this meeting. Choose another in Redo\u{a0}› Write the summary again."
        }
        (Cause::UnknownModel, French) => {
            "Le service ne reconnaît pas {}, choisi pour cette réunion. Choisissez-en un autre dans Refaire\u{a0}› Refaire le compte rendu."
        }
        (Cause::Down, English) => {
            "The service is having problems. Try again later. If {} runs on this computer, it may be too large for its memory: choose a smaller one in Redo\u{a0}› Write the summary again."
        }
        (Cause::Down, French) => {
            "Le service rencontre un problème. Réessayez plus tard. Si {} tourne sur cet ordinateur, il est peut-être trop gros pour sa mémoire\u{a0}: choisissez-en un plus petit dans Refaire\u{a0}› Refaire le compte rendu."
        }
        (Cause::CutShort, English) => {
            "{}, chosen for this meeting, stopped before finishing. Choose an engine that handles longer answers in Redo\u{a0}› Write the summary again."
        }
        (Cause::CutShort, French) => {
            "{}, choisi pour cette réunion, s’est arrêté avant la fin. Choisissez un moteur capable de réponses plus longues dans Refaire\u{a0}› Refaire le compte rendu."
        }
        (Cause::NotMinutes, English) => {
            "{}, chosen for this meeting, didn’t produce a summary. Try again or choose another engine in Redo\u{a0}› Write the summary again."
        }
        (Cause::NotMinutes, French) => {
            "{}, choisi pour cette réunion, n’a pas produit de compte rendu. Réessayez ou choisissez un autre moteur dans Refaire\u{a0}› Refaire le compte rendu."
        }
        _ => return None,
    })
}

/// Why a service did not transcribe, and what to do, as kitokey-transcription coded it (transcript/v1): `cause`'s
/// sentence, but for a request refused, which the voices step says of the voices (D283).
pub fn hearing_cause(cause: Cause, language: Language) -> &'static str {
    // Shows: why a service did not transcribe, and the gesture, in Settings' test, on a meeting's page and in a
    // notification. When: the service refused the request itself. At most: no limit. Placeholders: none.
    match (cause, language) {
        (Cause::RefusedRequest, Language::English) => {
            "The service refused the request. Choose another engine in Settings or transcribe on this computer."
        }
        (Cause::RefusedRequest, Language::French) => {
            "Le service a refusé la demande. Choisissez un autre moteur dans les Réglages ou transcrivez sur cet ordinateur."
        }
        _ => self::cause(cause, language),
    }
}

/// Why minutes were not made, and what to do, as kitokey-summary coded it (summarising/v1).
pub fn cause(cause: Cause, language: Language) -> &'static str {
    // Shows: why minutes were not made, and the gesture, on a meeting's page and in a notification.
    // When: kitokey-summary names its cause. At most: no limit. Placeholders: none.
    use Language::{English, French};
    match (cause, language) {
        (Cause::Unreachable, English) => {
            "Can’t reach the service. Check your connection (or that it’s running, if it’s on this computer), then try again."
        }
        (Cause::Unreachable, French) => {
            "Impossible de joindre le service. Vérifiez votre connexion, ou qu’il est bien lancé s’il tourne sur cet ordinateur, puis réessayez."
        }
        (Cause::TooSlow, English) => "The service took too long to respond. Try again later or choose a faster model in Settings.",
        (Cause::TooSlow, French) => {
            "Le service n’a pas répondu à temps. Réessayez plus tard ou choisissez un modèle plus rapide dans les Réglages."
        }
        (Cause::RefusedKey, English) => "The service rejected the API key. Enter it again in Settings.",
        (Cause::RefusedKey, French) => "Le service a refusé la clé d’API. Saisissez-la à nouveau dans les Réglages.",
        (Cause::NoCredit, English) => "Not enough credit with the service. Top up your account, then try again.",
        (Cause::NoCredit, French) => "Crédit insuffisant chez le service. Rechargez votre compte, puis réessayez.",
        (Cause::UnknownModel, English) => "The service doesn’t recognize this model or address. Check them in Settings.",
        (Cause::UnknownModel, French) => "Le service ne reconnaît pas ce modèle ou cette adresse. Vérifiez-les dans les Réglages.",
        (Cause::TooMany, English) => "The service is limiting requests, or your quota is used up. Wait, or check your plan.",
        (Cause::TooMany, French) => {
            "Le service limite le nombre de demandes, ou votre quota est atteint. Patientez, ou vérifiez votre abonnement."
        }
        (Cause::Down, English) => {
            "The service is having problems. Try again later. If the model runs on this computer, it may be too large for its memory. Choose a smaller one."
        }
        (Cause::Down, French) => {
            "Le service rencontre un problème. Réessayez plus tard. Si le modèle tourne sur cet ordinateur, il est peut-être trop gros pour sa mémoire\u{a0}: choisissez-en un plus petit."
        }
        (Cause::NoTimes, English) => "This model doesn’t provide timestamps. Choose one that does in Settings.",
        (Cause::NoTimes, French) => "Ce modèle ne fournit pas d’horodatage. Choisissez-en un qui en fournit dans les Réglages.",
        (Cause::NoVoices, English) => "This model doesn’t tell voices apart. Choose another one in Settings.",
        (Cause::NoVoices, French) => "Ce modèle ne distingue pas les voix. Choisissez-en un autre dans les Réglages.",
        (Cause::TooLong, English) => "The meeting is too long for this service. Tell its voices on this computer.",
        (Cause::TooLong, French) => "La réunion est trop longue pour ce service. Distinguez ses voix sur cet ordinateur.",
        (Cause::RefusedRequest, English) => {
            "The service refused the request. The model may not tell voices apart, or the meeting may be too long. Tell its voices on this computer or choose another model in Settings."
        }
        (Cause::RefusedRequest, French) => {
            "Le service a refusé la demande. Le modèle ne distingue peut-être pas les voix, ou la réunion est trop longue. Distinguez ses voix sur cet ordinateur ou choisissez un autre modèle dans les Réglages."
        }
        (Cause::Redirected, English) => "The service redirects to another address. Check the address in Settings.",
        (Cause::Redirected, French) => "Le service redirige vers une autre adresse. Vérifiez l’adresse dans les Réglages.",
        (Cause::ProviderFailed, English) => "The service couldn’t respond. Try again later.",
        (Cause::ProviderFailed, French) => "Le service n’a pas pu répondre. Réessayez plus tard.",
        (Cause::CutShort, English) => "The model stopped before finishing. Choose a model that handles longer answers in Settings.",
        (Cause::CutShort, French) => {
            "Le modèle s’est arrêté avant la fin. Choisissez un modèle capable de réponses plus longues dans les Réglages."
        }
        (Cause::NotMinutes, English) => "The model didn’t produce a summary. Try again or choose another model in Settings.",
        (Cause::NotMinutes, French) => {
            "Le modèle n’a pas produit de compte rendu. Réessayez ou choisissez un autre modèle dans les Réglages."
        }
        (Cause::TranscriptUnusable, English) => "The transcript can’t be read. Redo it first.",
        (Cause::TranscriptUnusable, French) => "La transcription est illisible. Refaites-la d’abord.",
        (Cause::NoSpeech, English) => "No speech in the transcript, so nothing to summarize. Check the recording.",
        (Cause::NoSpeech, French) => "Aucune parole dans la transcription\u{a0}: rien à résumer. Vérifiez l’enregistrement.",
        (Cause::Settings, English) => {
            "The service’s address, model or key isn’t valid. Fix them in Settings. A model computed online is chosen with its service’s address."
        }
        (Cause::Settings, French) => {
            "L’adresse, le modèle ou la clé du service ne sont pas valides. Corrigez-les dans les Réglages. Un modèle calculé en ligne se choisit avec l’adresse de son service."
        }
        (Cause::Unwritable, English) => "Couldn’t save the summary in the meeting’s folder. Free up space or check the folder.",
        (Cause::Unwritable, French) => {
            "Impossible d’enregistrer le compte rendu dans le dossier de la réunion. Libérez de l’espace ou vérifiez le dossier."
        }
    }
}

/// What the user is told of a settings file refused (#783): which setting, on which line, and the
/// gesture — never `settings.rs`'s own sentence, which stays for the log and developer mode.
pub fn refused(refused: &Refused, language: Language) -> String {
    use Language::{English, French};
    // Shows: after the sentence of a notification or a page that says the file was not read.
    // When: `settings::read` refuses the file. At most: no limit. Placeholders: {line} the line,
    // {key} the setting's name as the file writes it — one of Kitokey's own, never what the user typed.
    match (*refused, language) {
        (Refused::Unopened, English) => "Kitokey cannot open its settings file: check that you may read it.".into(),
        (Refused::Unopened, French) => "Kitokey ne peut pas ouvrir son fichier de réglages\u{a0}: vérifiez que vous pouvez le lire.".into(),
        (Refused::Unparsed { line, key: Some(key) }, English) => {
            format!("Line {line}: Kitokey does not understand the value of “{key}”. Correct it, or remove the line.")
        }
        (Refused::Unparsed { line, key: Some(key) }, French) => {
            format!("Ligne {line}\u{a0}: Kitokey ne comprend pas la valeur de «\u{a0}{key}\u{a0}». Corrigez-la, ou supprimez la ligne.")
        }
        (Refused::Unparsed { line, key: None }, English) => {
            format!("Line {line} is not written as a setting. Correct it, or remove it.")
        }
        (Refused::Unparsed { line, key: None }, French) => {
            format!("La ligne {line} n’est pas écrite comme un réglage. Corrigez-la, ou supprimez-la.")
        }
        (Refused::SessionsNotWhole { line }, English) => {
            format!("Line {line}: “sessions” gives a folder’s whole path, from / or from ~. Correct it.")
        }
        (Refused::SessionsNotWhole { line }, French) => {
            format!("Ligne {line}\u{a0}: «\u{a0}sessions\u{a0}» donne le chemin entier d’un dossier, depuis / ou depuis ~. Corrigez-le.")
        }
        (Refused::ModelNotWhole { line }, English) => {
            format!("Line {line}: “model” gives a file’s whole path, from / or from ~. Correct it.")
        }
        (Refused::ModelNotWhole { line }, French) => {
            format!("Ligne {line}\u{a0}: «\u{a0}model\u{a0}» donne le chemin entier d’un fichier, depuis / ou depuis ~. Corrigez-le.")
        }
        (Refused::KeepAudio { line }, English) => {
            format!("Line {line}: “keep_audio” is “always” or a number of days, from 1 to 36,500. Correct it.")
        }
        (Refused::KeepAudio { line }, French) => format!(
            "Ligne {line}\u{a0}: «\u{a0}keep_audio\u{a0}» vaut «\u{a0}always\u{a0}» ou un nombre de jours, de 1 à 36\u{202f}500. Corrigez-le."
        ),
    }
}

/// What the user is told of a trouble: what it is, and what still works. Where the user has
/// something to put right — the settings file's line, the place the model goes —, it says where;
/// never what a program or the system said (D29).
pub fn trouble(trouble: &Trouble, language: Language) -> Notice {
    use Language::{English, French};
    let said = |title: &str, body: String| notice(title, body).expect("a trouble is always said");
    let (title, body) = match (trouble, language) {
        // Shows: a notification, its title then its body. When: the program that records cannot be
        // started. At most: the title, 50 characters; the body, no limit. Placeholders: none.
        (Trouble::NoRecorder(_), English) => (
            "Kitokey can’t record",
            "A recording component is missing or damaged. Reinstall Kitokey to fix it.",
        ),
        (Trouble::NoRecorder(_), French) => (
            "Kitokey ne peut pas enregistrer",
            "Un composant d’enregistrement est manquant ou endommagé. Réinstallez Kitokey pour le réparer.",
        ),
        // Shows: a notification at a start, its body then the refusal. When: the settings file cannot
        // be read. At most: no limit. Placeholders: {} the refusal.
        (Trouble::Settings(why), English) => {
            return said(
                "Couldn’t read your settings",
                format!(
                    "Kitokey is using default settings until the file is fixed. {}",
                    refused(why, language)
                ),
            );
        }
        (Trouble::Settings(why), French) => {
            return said(
                "Vos réglages n’ont pas pu être lus",
                format!(
                    "Kitokey utilise les réglages par défaut jusqu’à ce que le fichier soit corrigé. {}",
                    refused(why, language)
                ),
            );
        }
        // Shows: a notification, its title then its body. When: the shortcut is not bound, the model or
        // the program that hears is missing, the meetings' folder cannot be written, or no recording is
        // there to transcribe. At most: the title, 50 characters; the body, no limit. Placeholders:
        // {at} where the model is looked for, or the folder.
        (Trouble::Shortcut(_), English) => (
            "Keyboard shortcut unavailable",
            "You can still start and stop recordings from the Kitokey icon.",
        ),
        (Trouble::Shortcut(_), French) => (
            "Raccourci clavier indisponible",
            "Vous pouvez toujours démarrer et arrêter un enregistrement depuis l’icône Kitokey.",
        ),
        (Trouble::NoModel(at), English) => {
            return said(
                "Can’t transcribe: model missing",
                format!("The recording is saved. Put the transcription engine at {at}, then choose “Transcribe last recording”."),
            );
        }
        (Trouble::NoModel(at), French) => {
            return said(
                "Transcription impossible\u{a0}: modèle manquant",
                format!(
                    "L’enregistrement est conservé. Placez le moteur de transcription ici\u{a0}: {at}, puis choisissez «\u{a0}Transcrire le dernier enregistrement\u{a0}»."
                ),
            );
        }
        (Trouble::NoTranscriber(_), English) => (
            "Kitokey can’t transcribe",
            "A transcription component is missing or damaged. The recording is saved; reinstall Kitokey to fix it.",
        ),
        (Trouble::NoFolder(at), English) => {
            return said(
                "Kitokey can’t record",
                format!("Can’t write to the meetings folder: {at}. Choose another one in Settings."),
            );
        }
        (Trouble::NoFolder(at), French) => {
            return said(
                "Kitokey ne peut pas enregistrer",
                format!("Impossible d’écrire dans le dossier des réunions\u{a0}: {at}. Choisissez-en un autre dans les Réglages."),
            );
        }
        (Trouble::NoSession, English) => (
            "No recording to transcribe",
            "Record a meeting first. It’s transcribed when you stop.",
        ),
        (Trouble::NoSession, French) => (
            "Aucun enregistrement à transcrire",
            "Enregistrez d’abord une réunion\u{a0}: elle sera transcrite à l’arrêt.",
        ),
        (Trouble::NoTranscriber(_), French) => (
            "Kitokey ne peut pas transcrire",
            "Un composant de transcription est manquant ou endommagé. L’enregistrement est conservé\u{202f}; réinstallez Kitokey pour le réparer.",
        ),
    };
    said(title, body.to_string())
}

/// What the user is told of a transcript's end: there, with where it is — or not, with why,
/// and how to have it made again.
pub fn made(made: &Made, language: Language) -> Notice {
    // Shows: a notification, its title then its body. When: a transcript is made, or was not.
    // At most: the title, 50 characters; the body, no limit. Placeholders: none.
    use Language::{English, French};
    let (title, body) = match (made, language) {
        // A click opens the meeting in Kitokey where the desktop says it was clicked (D44).
        (Made::Written(_), English) => (
            "Transcript ready",
            if CLICKED {
                "Click to open it."
            } else {
                "Find it in the Kitokey window."
            }
            .to_string(),
        ),
        (Made::Written(_), French) => (
            "Transcription prête",
            if CLICKED {
                "Cliquez pour l’ouvrir."
            } else {
                "Retrouvez-la dans la fenêtre de Kitokey."
            }
            .to_string(),
        ),
        // Shows: a notification, its title then its body. When: a service did not transcribe, its cause named.
        // At most: the title, 50 characters; the body, no limit. Placeholders: {} the cause's sentence.
        (Made::Failed(_, Some(cause)), English) => (
            "Transcription failed",
            format!("The recording is safe. {}", hearing_cause(*cause, language)),
        ),
        (Made::Failed(_, Some(cause)), French) => (
            "La transcription a échoué",
            format!("L’enregistrement est intact. {}", hearing_cause(*cause, language)),
        ),
        // Shows: a notification, its title then its body. When: a transcript was not made, no cause named.
        // At most: the title, 50 characters; the body, no limit. Placeholders: none.
        (Made::Failed(_, None), English) => (
            "Transcription failed",
            "The recording is safe. Choose “Transcribe last recording” in the Kitokey menu to resume where it stopped.".to_string(),
        ),
        (Made::Failed(_, None), French) => (
            "La transcription a échoué",
            "L’enregistrement est intact. Choisissez «\u{a0}Transcrire le dernier enregistrement\u{a0}» dans le menu de Kitokey pour reprendre là où elle s’est arrêtée.".to_string(),
        ),
    };
    notice(title, body).expect("a transcript's end is always said")
}
