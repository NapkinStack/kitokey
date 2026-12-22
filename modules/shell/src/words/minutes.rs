//! The minutes and the transcript: made, kept, sent, or what stopped them.

use super::*;

/// What becomes of the minutes asked for, or chained after a transcript.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Minutes {
    Ready,
    /// Ready, and the minutes they replace could not join `versions/` (D189): kept beside them, by this name.
    ReadyKeptBeside(String),
    /// Not made, and why when kitokey-summary named a cause this version knows.
    Failed(Option<Cause>),
    /// Made again (*Refaire…*) and not made: the ones there stayed; and why, as above.
    RedoFailed(Option<Cause>),
    /// Not made by the meeting's own model (its id), for a cause whose gesture is another model: said
    /// as the page says it (D91); `again` as for `RedoFailed`.
    FailedOwn {
        cause: Cause,
        model: String,
        again: bool,
    },
    /// Online, and the user has not agreed to send this meeting to this host yet.
    Waiting(String),
    /// No one is chosen to write them.
    Unchosen,
    /// Who writes them, in the settings, is no provider's address: the address as written.
    NoProvider(String),
    /// The last recording has no whole transcript.
    NoTranscript,
    /// Kitokey's own engine is to write them — the meeting is `confidential` (D60, D219), or it was named (#1824) —
    /// and its model is not here yet.
    EngineWaits {
        confidential: bool,
    },
}

impl Minutes {
    /// Not made: as a first making, or as minutes made again (*Refaire…*) — the ones there stayed.
    /// The same, by the meeting's own model when it was its (`own`): named where its gesture is another
    /// model, else as `failed` says it.
    pub fn failed_by(cause: Option<Cause>, again: bool, own: Option<&str>, language: Language) -> Self {
        match (cause, own) {
            (Some(cause), Some(model)) if cause_own(cause, language).is_some() => Minutes::FailedOwn {
                cause,
                model: model.to_string(),
                again,
            },
            _ => Self::failed(cause, again),
        }
    }

    pub fn failed(cause: Option<Cause>, again: bool) -> Self {
        if again {
            Minutes::RedoFailed(cause)
        } else {
            Minutes::Failed(cause)
        }
    }
}

pub fn minutes(said: &Minutes, language: Language) -> Notice {
    use Language::{English, French};
    let entry = menu(language).minutes;
    let (title, body) = match (said, language) {
        // Shows: a notification, its title then its body. When: the minutes are written. At most:
        // the title, 50 characters; the body, no limit. Placeholders: {name} the name the ones
        // replaced are kept under.
        (Minutes::Ready, English) => (
            "Summary ready",
            if CLICKED {
                "Click to open it."
            } else {
                "Find it in the Kitokey window, next to the transcript."
            }
            .to_string(),
        ),
        (Minutes::ReadyKeptBeside(name), English) => (
            "Summary ready",
            format!("The previous summary couldn’t join the other versions. It’s kept alongside as {name}."),
        ),
        (Minutes::ReadyKeptBeside(name), French) => (
            "Compte rendu prêt",
            format!("L’ancien compte rendu n’a pas pu rejoindre les autres versions\u{a0}: il est conservé à côté, sous le nom {name}."),
        ),
        (Minutes::Ready, French) => (
            "Compte rendu prêt",
            if CLICKED {
                "Cliquez pour l’ouvrir."
            } else {
                "Retrouvez-le dans la fenêtre de Kitokey, à côté de la transcription."
            }
            .to_string(),
        ),
        // Its cause named, the cause's gesture; else the menu's entry, which tries again.
        // Shows: a notification, its title then its body. When: the minutes, or their redo, were
        // not written. At most: the title, 50 characters; the body, no limit. Placeholders: {} the
        // cause's sentence, {entry} the menu's entry that makes them again.
        (Minutes::Failed(Some(cause)), English) => (
            "Couldn’t write the summary",
            format!("The transcript is unchanged. {}", self::cause(*cause, language)),
        ),
        (Minutes::Failed(Some(cause)), French) => (
            "Le compte rendu n’a pas pu être rédigé",
            format!("La transcription n’a pas changé. {}", self::cause(*cause, language)),
        ),
        (Minutes::Failed(None), English) => (
            "Couldn’t write the summary",
            format!("The transcript is unchanged. Choose “{entry}” in the Kitokey menu to try again."),
        ),
        (Minutes::Failed(None), French) => (
            "Le compte rendu n’a pas pu être rédigé",
            format!("La transcription n’a pas changé. Choisissez «\u{a0}{entry}\u{a0}» dans le menu de Kitokey pour réessayer."),
        ),
        (Minutes::RedoFailed(cause), English) => (
            "Couldn’t redo the summary",
            match cause {
                Some(cause) => format!("The previous one is kept. {}", self::cause(*cause, language)),
                None => "The previous ones stayed in place.".to_string(),
            },
        ),
        (Minutes::RedoFailed(cause), French) => (
            "Le compte rendu n’a pas pu être refait",
            match cause {
                Some(cause) => format!("L’ancien est conservé. {}", self::cause(*cause, language)),
                None => "Celui d’avant est resté en place.".to_string(),
            },
        ),
        // By the meeting's own model: named, and chosen again in « Avancé », as its page says it (D91).
        (
            Minutes::FailedOwn {
                cause,
                model,
                again: false,
            },
            English,
        ) => (
            "Couldn’t write the summary",
            format!("The transcript is unchanged. {}", cause_said(*cause, Some(model), language)),
        ),
        (
            Minutes::FailedOwn {
                cause,
                model,
                again: false,
            },
            French,
        ) => (
            "Le compte rendu n’a pas pu être rédigé",
            format!("La transcription n’a pas changé. {}", cause_said(*cause, Some(model), language)),
        ),
        (Minutes::FailedOwn { cause, model, again: true }, English) => (
            "Couldn’t redo the summary",
            format!("The previous one is kept. {}", cause_said(*cause, Some(model), language)),
        ),
        (Minutes::FailedOwn { cause, model, again: true }, French) => (
            "Le compte rendu n’a pas pu être refait",
            format!("L’ancien est conservé. {}", cause_said(*cause, Some(model), language)),
        ),
        // Shows: a notification, its title then its body. When: the minutes wait for the user's
        // agreement to send. At most: the title, 50 characters; the body, no limit. Placeholders:
        // {host} where they would go.
        (Minutes::Waiting(host), English) => (
            "The summary needs your OK",
            format!("Nothing is sent to {host} without your OK. Give it in the Kitokey window."),
        ),
        (Minutes::Waiting(host), French) => (
            "Le compte rendu attend votre accord",
            format!("Rien n’est envoyé à {host} sans votre accord. Donnez-le dans la fenêtre de Kitokey."),
        ),
        // Shows: a notification, its title then its body. When: no one is chosen to write the
        // minutes, or the address chosen is none. At most: the title, 50 characters; the body, no
        // limit. Placeholders: {address} what the settings name.
        (Minutes::Unchosen, English) => ("No model chosen for summaries", "Choose one in Kitokey Settings.".to_string()),
        (Minutes::Unchosen, French) => (
            "Aucun modèle choisi pour les comptes rendus",
            "Choisissez-en un dans les Réglages de Kitokey.".to_string(),
        ),
        (Minutes::NoProvider(address), English) => (
            "Couldn’t write the summary",
            format!("“{address}” isn’t a valid service address. Choose the summary service in Settings."),
        ),
        (Minutes::NoProvider(address), French) => (
            "Le compte rendu n’a pas pu être rédigé",
            format!(
                "«\u{a0}{address}\u{a0}» n’est pas l’adresse d’un service valide. Choisissez le service de compte rendu dans les Réglages."
            ),
        ),
        // Shows: a notification, its title then its body. When: the minutes are asked for with no
        // whole transcript. At most: the title, 50 characters; the body, no limit. Placeholders: {}
        // the menu's entry that transcribes.
        (Minutes::NoTranscript, English) => (
            "No summary without a transcript",
            format!("The last recording has no complete transcript. Choose “{}” first.", menu(language).transcribe),
        ),
        (Minutes::NoTranscript, French) => (
            "Pas de compte rendu sans transcription",
            format!(
                "Le dernier enregistrement n’a pas de transcription complète. Choisissez d’abord «\u{a0}{}\u{a0}».",
                menu(language).transcribe
            ),
        ),
        // Shows: a notification, its title then its body. When: a confidential meeting's minutes
        // wait for the engine on this computer. At most: the title, 50 characters; the body, no
        // limit. Placeholders: none.
        (Minutes::EngineWaits { confidential: true }, English) => (
            "The summary is waiting for its engine",
            "Confidential meeting: the summary must be written on this computer, but its engine isn’t downloaded yet. Download it in one click in the Kitokey window.".to_string(),
        ),
        (Minutes::EngineWaits { confidential: true }, French) => (
            "Le compte rendu attend son moteur",
            "Réunion confidentielle\u{a0}: le compte rendu doit être rédigé sur cet ordinateur, mais son moteur n’est pas encore téléchargé. Téléchargez-le en un clic dans la fenêtre de Kitokey.".to_string(),
        ),
        (Minutes::EngineWaits { confidential: false }, English) => (
            "The summary is waiting for its engine",
            "The summary engine isn’t downloaded yet. Download it in one click in the Kitokey window.".to_string(),
        ),
        (Minutes::EngineWaits { confidential: false }, French) => (
            "Le compte rendu attend son moteur",
            "Le moteur de rédaction n’est pas encore téléchargé. Téléchargez-le en un clic dans la fenêtre de Kitokey.".to_string(),
        ),
    };
    notice(title, body).expect("the minutes' end is always said")
}

/// Said when a transcript made again replaced one `versions/` refused (D189): kept beside it; or, the
/// new one failed (`not_put_back`), when the one there could not be put back: where it is.
pub fn transcript_kept_beside(language: Language, name: &str, not_put_back: bool) -> Notice {
    // Shows: a notification, its title then its body. When: a transcript made again could not keep
    // the old one in `versions/` (D189), or put it back. At most: the title, 50 characters; the body, no
    // limit. Placeholders: {name} the name it is kept under.
    let (title, body) = match (language, not_put_back) {
        (Language::English, false) => (
            "Previous transcript kept",
            format!("It couldn’t join the other versions. It’s next to the new one, as {name}."),
        ),
        (Language::French, false) => (
            "Ancienne transcription conservée",
            format!("Elle n’a pas pu rejoindre les autres versions\u{a0}: elle est à côté de la nouvelle, sous le nom {name}."),
        ),
        (Language::English, true) => (
            "Couldn’t restore the transcript",
            format!("It’s in the meeting’s folder, as {name}."),
        ),
        (Language::French, true) => (
            "La transcription n’a pas pu être restaurée",
            format!("Elle se trouve dans le dossier de la réunion, sous le nom {name}."),
        ),
    };
    Notice { title: title.into(), body }
}

/// What a recording's devices are, as its notices need them: each side with no device — not
/// opened at the start, or none left since (D31).
#[derive(Debug, Default)]
pub struct Sides {
    gone: [bool; 2],
    /// What each side is recorded from, to name a microphone that sends nothing.
    devices: crate::recording::Devices,
    /// The microphone's going was said: once a recording, a call taking and leaving it being no
    /// news each time. Its return is never said: the small window and the page show it (D66).
    me_out_said: bool,
    /// The microphone waits for its first device: taking it is no change.
    me_waited: bool,
    /// The microphone last named, by the start or by a notice.
    me_last: Option<String>,
}

impl Sides {
    /// The notice of what a recording said, as [`of`] says it, knowing the sides: a side gone
    /// says the other is still recorded only when it is; the meeting's sound back after none is
    /// recorded again.
    pub fn told(&mut self, said: &Said, reminder: bool, language: Language) -> Option<Notice> {
        self.devices.heard(said);
        match said {
            // None left, it was said: the zeros the recording keeps in its place are no news.
            Said::Nothing if self.gone[0] => return None,
            Said::Nothing => return sends_nothing(self.devices.names()[0].as_deref(), language),
            Said::Started(_, me, _) => self.me_last = me.clone(),
            // What stands in comes next: the notice says it already. Before the start, `Started` names it.
            Said::MicrophoneGone => self.me_waited = self.me_last.is_some(),
            Said::Unavailable(Source::Me, _) | Said::Lost(Source::Me) => {
                self.gone[0] = true;
                self.me_waited |= matches!(said, Said::Unavailable(..));
                if std::mem::replace(&mut self.me_out_said, true) {
                    return None;
                }
                return if self.gone[1] {
                    of(&Said::Lost(Source::Me), reminder, language)
                } else {
                    Some(lost_beside(Source::Me, language))
                };
            }
            Said::Moved(Source::Me, name) => {
                self.gone[0] = false;
                let first = std::mem::take(&mut self.me_waited);
                let same = *name == std::mem::replace(&mut self.me_last, name.clone());
                if first || same {
                    return None;
                }
            }
            Said::Unavailable(Source::Others, _) => self.gone[1] = true,
            Said::Lost(Source::Others) => {
                self.gone[1] = true;
                if !self.gone[0] {
                    return Some(lost_beside(Source::Others, language));
                }
            }
            Said::Moved(Source::Others, name) if self.gone[1] => {
                self.gone[1] = false;
                return Some(back(name.as_deref(), language));
            }
            _ => {}
        }
        of(said, reminder, language)
    }
}

/// The microphone sends nothing at all (#361): named when the recording said which one it is.
pub(super) fn sends_nothing(name: Option<&str>, language: Language) -> Option<Notice> {
    // Shows: a notification, its title then its body. When: the microphone sends nothing at all.
    // At most: the title, 50 characters; the body, no limit. Placeholders: {name} the microphone.
    let body = match (name, language) {
        (Some(name), Language::English) => format!(
            "No signal from {name} for 10 seconds, not even background noise. Check it isn’t muted on the device and that it’s switched on. Recording continues."
        ),
        (None, Language::English) => "No signal from your microphone for 10 seconds, not even background noise. Check it isn’t muted on the device and that it’s switched on. Recording continues.".to_string(),
        (Some(name), Language::French) => format!(
            "Aucun signal du micro {name} depuis 10 secondes, pas même un bruit de fond. Vérifiez qu’il n’est pas coupé sur l’appareil et qu’il est allumé. L’enregistrement continue."
        ),
        (None, Language::French) => "Aucun signal de votre micro depuis 10 secondes, pas même un bruit de fond. Vérifiez qu’il n’est pas coupé sur l’appareil et qu’il est allumé. L’enregistrement continue.".to_string(),
    };
    let title = match language {
        Language::English => "Your microphone isn’t sending any signal",
        Language::French => "Votre micro ne transmet aucun signal",
    };
    notice(title, body)
}

/// A side with no device left while the other is still recorded.
fn lost_beside(source: Source, language: Language) -> Notice {
    // Shows: a notification, its title then its body. When: a side has no device left while the
    // other is still recorded. At most: the title, 50 characters; the body, no limit. Placeholders:
    // none.
    let (title, body) = match (source, language) {
        (Source::Me, Language::English) => ("Your microphone isn’t being recorded", "The meeting audio is still being recorded."),
        (Source::Me, Language::French) => (
            "Votre micro n’est pas enregistré",
            "Le son de la réunion, lui, est bien enregistré.",
        ),
        (Source::Others, Language::English) => (
            "Meeting audio is no longer being recorded",
            "Your computer has no audio output. Your microphone is still recorded; plug in an output to resume.",
        ),
        (Source::Others, Language::French) => (
            "Le son de la réunion n’est plus enregistré",
            "Votre ordinateur n’a plus de sortie audio. Votre micro reste enregistré\u{202f}; branchez une sortie pour reprendre.",
        ),
    };
    Notice {
        title: title.into(),
        body: body.into(),
    }
}

/// Said when the meeting's sound, with no device left, is recorded again, from this one (D31).
pub fn back(name: Option<&str>, language: Language) -> Notice {
    // Shows: a notification, its title then its body. When: the meeting's sound is recorded again.
    // At most: the title, 50 characters; the body, no limit. Placeholders: {name} the output now
    // recorded.
    let (title, body) = match language {
        Language::English => (
            "Meeting audio is being recorded again",
            name.map_or("From the current audio output.".into(), |name| format!("From {name}.")),
        ),
        Language::French => (
            "Le son de la réunion est de nouveau enregistré",
            name.map_or("Depuis la sortie audio actuelle.".into(), |name| format!("Depuis {name}.")),
        ),
    };
    Notice { title: title.into(), body }
}

/// The offer to record a call another application started (D30): the notice, naming the
/// application, and its three gestures — record, not this time, never offer.
pub fn offer(application: &str, language: Language) -> (Notice, [&'static str; 3]) {
    // Shows: a notification, its title then its body, then its three buttons. When: another
    // application takes a microphone. At most: the title, 50 characters; the body, no limit.
    // Placeholders: {application} that application.
    match language {
        Language::English => (
            Notice {
                title: format!("{application} is using your microphone"),
                body: "Record this call with Kitokey?".into(),
            },
            ["Record", "Not this time", "Don’t ask again"],
        ),
        Language::French => (
            Notice {
                title: format!("{application} utilise votre micro"),
                body: "Enregistrer cet appel avec Kitokey\u{202f}?".into(),
            },
            ["Enregistrer", "Pas cette fois", "Ne plus proposer"],
        ),
    }
}

/// Said after a recording's stop when its transcript is made next, without another gesture.
pub fn follows(language: Language) -> &'static str {
    // Shows: a notification's body, after a stop. When: the transcript follows without another
    // gesture. At most: no limit. Placeholders: none.
    match language {
        Language::English => "Transcribing now.",
        Language::French => "Transcription en cours.",
    }
}
