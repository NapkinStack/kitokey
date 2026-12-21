//! The window's words for the first run's screens.

use super::*;

/// The window's words. A `{}` is where the window puts a number, a size or a month: it formats
/// those itself, in the language named by `locale`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Window {
    /// A service that hears (D43): its fields, the agreement before anything is sent to its host,
    /// the gestures, and what they say.
    pub service_option: &'static str,
    /// The first run's first screen, its title (D126, mock-up v5's screen 1). Shows: the first run,
    /// as its heading. When: Kitokey's first start. At most: about 40 characters. Placeholders: none.
    pub first_title: &'static str,
    /// Under the first run's title: what is asked, and that it is not final (D126). Shows: the first
    /// run, under its heading. When: Kitokey's first start. At most: two lines. Placeholders: none.
    pub first_lead: &'static str,
    /// Leaves the choice to « Auto » and goes on (D126). Shows: the first run, as a button. When:
    /// Kitokey's first start. At most: about 25 characters. Placeholders: none.
    pub first_later: &'static str,
    /// Goes on with the engine chosen (D126). Shows: the first run, as its primary button. When:
    /// Kitokey's first start. At most: 12 characters. Placeholders: none.
    pub first_next: &'static str,
    /// Where the user is among the first run's screens, read by a screen reader on its three marks
    /// (D126, mock-up v5). Shows: the first run, its top right, as marks. When: Kitokey's first
    /// start. At most: about 20 characters. Placeholders: {} the screen's number.
    pub first_step: &'static str,
    /// The first run's second screen, its title (D126, mock-up v5's screen 1b). Shows: the first run,
    /// as its heading. When: after the first screen. At most: about 50 characters. Placeholders: none.
    pub first_sound_title: &'static str,
    /// Under it: what to do so that the two meters move (D126). Shows: the first run, under its
    /// heading. When: after the first screen. At most: one line. Placeholders: none.
    pub first_sound_lead: &'static str,
    /// What is prepared meanwhile: the engine that hears, downloading (D126). Shows: the first run's
    /// second screen, above its progress. When: it downloads. At most: about 40 characters.
    /// Placeholders: none.
    pub first_getting: &'static str,
    /// That it comes once (D126), before `welcome_fetch_from`, which says where from and that it is checked.
    /// Shows: under the progress. When: it downloads. At most: one line. Placeholders: none.
    pub first_once: &'static str,
    /// Back to the first screen (D126). Shows: the first run's second screen, as a button. When:
    /// always there. At most: 12 characters. Placeholders: none.
    pub first_back: &'static str,
    /// The sound heard, on to the last screen (D126). Shows: the first run's second screen, as its
    /// primary button. When: always there. At most: 16 characters. Placeholders: none.
    pub first_works: &'static str,
    /// The first run's assistant (D58): its question, who writes the minutes, the setting said
    /// plainly, and its way back from Settings. Each answer is its name and its line.
    /// Shows: the first run's assistant (D58), above its question. When: always. At most: one line.
    /// Placeholders: none.
    pub welcome_title: &'static str,
    /// Shows: the first run's assistant (D58), its first question, a heading. When: its first step.
    /// At most: one line. Placeholders: none.
    pub welcome_question: &'static str,
    /// Shows: the first run's assistant (D58), under its first question. When: its first step. At
    /// most: no limit. Placeholders: none.
    pub welcome_examples: &'static str,
    /// Shows: the first run's assistant (D58), an answer to its first question: its name, then its
    /// line under it. When: its first step. At most: one line each. Placeholders: none.
    pub welcome_often: [&'static str; 2],
    /// Shows: the first run's assistant (D58), an answer to its first question: its name, then its
    /// line under it. When: its first step. At most: one line each. Placeholders: none.
    pub welcome_rarely: [&'static str; 2],
    /// Shows: the first run's assistant (D58), an answer to its first question: its name, then its
    /// line under it. When: its first step. At most: one line each. Placeholders: none.
    pub welcome_unsure: [&'static str; 2],
    /// Shows: the first run's assistant (D58), a link under its first step. When: the first run. At
    /// most: one line. Placeholders: none.
    pub welcome_skip: &'static str,
    /// Shows: the first run's assistant (D58), a link under its first step. When: opened again from
    /// Settings, « Général ». At most: one line. Placeholders: none.
    pub welcome_cancel: &'static str,
    /// Shows: the first run's assistant (D58), its button to the next step. When: its first two
    /// steps. At most: one line. Placeholders: none.
    pub welcome_next: &'static str,
    /// Shows: the first run's assistant (D58), its link to the step before. When: its second and
    /// last steps. At most: one line. Placeholders: none.
    pub welcome_back: &'static str,
    /// Shows: the first run's assistant (D58), its second question, a heading. When: its second
    /// step, after « Rarement ou jamais ». At most: one line. Placeholders: none.
    pub welcome_writer: &'static str,
    /// Shows: the first run's assistant (D58), an answer to its second question: its name, then its
    /// line under it. When: its second step. At most: one line each. Placeholders: none.
    pub welcome_here: [&'static str; 2],
    /// Shows: the first run's assistant (D58), an answer to its second question: its name, then its
    /// line under it. When: its second step. At most: one line each. Placeholders: none.
    pub welcome_service: [&'static str; 2],
    /// Shows: the first run's assistant (D58), its last step's heading: its name, then its line
    /// under it. When: everything on this computer. At most: one line each. Placeholders: none.
    pub welcome_private: [&'static str; 2],
    /// Shows: the first run's assistant (D58), its last step's heading: its name, then its line
    /// under it. When: a service writes the summary. At most: one line each. Placeholders: none.
    pub welcome_connected: [&'static str; 2],
    /// The summary's rows: who transcribes, who writes the minutes, the reminder.
    /// Shows: the first run's assistant (D58), its last step: the names of its three rows. When:
    /// its last step. At most: one line each. Placeholders: none.
    pub welcome_rows: [&'static str; 3],
    /// Online, no service chosen yet; one chosen already.
    /// Shows: the first run's assistant (D58), the summary's row. When: a service is to be chosen.
    /// At most: one line. Placeholders: none.
    pub welcome_online: &'static str,
    /// Shows: the first run's assistant (D58), the summary's row. When: a service is chosen
    /// already. At most: one line. Placeholders: none.
    pub welcome_online_chosen: &'static str,
    /// Shows: the first run's assistant (D58), the reminder's row. When: the reminder is on. At
    /// most: one line. Placeholders: none.
    pub welcome_reminder_on: &'static str,
    /// Shows: the first run's assistant (D58), the reminder's row. When: the reminder is off. At
    /// most: one line. Placeholders: none.
    pub welcome_reminder_off: &'static str,
    /// The gesture alone, as a meeting's `transcript_fetch_then` says it (D145: never « modèle »); its size
    /// is the caption beside it, `fetch_once_from`, never in the label (D174).
    /// Shows: the first run's assistant (D58), its last step's button. When: Whisper's model is not
    /// here yet. At most: one line. Placeholders: none.
    pub welcome_fetch: &'static str,
    /// Shows: the first run's assistant (D58), under that button. When: Whisper's model is not here
    /// yet. At most: no limit. Placeholders: {} the host.
    pub welcome_fetch_from: &'static str,
    /// Shows: the first run's assistant (D58), its last step's button. When: on this computer, no
    /// model left to fetch. At most: one line. Placeholders: none.
    pub welcome_done: &'static str,
    /// Shows: the first run's assistant (D58), its last step, a link. When: no model is left to
    /// fetch (`welcome_later_waits` else). At most: one line. Placeholders: none.
    pub welcome_later: &'static str,
    /// The welcome's « Later » when the transcription's model is still to be downloaded, saying what it
    /// leaves waiting (#781). Shows: the welcome's last screen, a link-styled button. When: the model is
    /// not on this computer and the welcome offers to download it. At most: about 50 characters. Placeholders: none.
    pub welcome_later_waits: &'static str,
    /// Shows: the first run's assistant (D58), its last step's button: to Settings' summary choice.
    /// When: a service writes the summary. At most: one line. Placeholders: none.
    pub welcome_choose: &'static str,
}

pub fn window(language: Language) -> Window {
    match language {
        Language::English => Window {
            service_option: "A service I name",
            first_title: "Two questions, and you’re ready.",
            first_lead: "Who writes your summaries? You can change it later, meeting by meeting.",
            first_later: "I’ll choose later",
            first_next: "Continue",
            first_step: "Step {} of 3",
            first_sound_title: "Let’s check the sound while everything gets ready.",
            first_sound_lead: "Say a few words. Both meters should move.",
            first_getting: "Downloading the listening engine",
            first_once: "Only once.",
            first_back: "Back",
            first_works: "It works",
            welcome_title: "Let’s set up Kitokey with one question.",
            welcome_question: "Do your meetings cover confidential topics?",
            welcome_examples: "Clients, HR, health, legal, unpublished figures…",
            welcome_often: ["Yes, often", "Nothing must leave this computer."],
            welcome_rarely: ["Rarely or never", "I’m fine sending a meeting’s text to a service I choose."],
            welcome_unsure: ["I’m not sure", "Kitokey will pick the most private option."],
            welcome_skip: "Skip (keep everything on this computer)",
            welcome_cancel: "Cancel",
            welcome_next: "Next",
            welcome_back: "Back",
            welcome_writer: "Who writes the summary?",
            welcome_here: ["This computer", "Nothing is sent; a bit slower."],
            welcome_service: [
                "An online service",
                "Faster and more accurate. Only the meeting’s text is sent, never the audio. You’ll pick the service in Settings, and you’ll be asked before the first send.",
            ],
            welcome_private: ["Private mode", "Your meetings never leave this computer."],
            welcome_connected: [
                "Connected mode",
                "Summaries are written by an online service; transcription stays on this computer.",
            ],
            welcome_rows: ["Transcription", "Summary", "Reminder"],
            welcome_online: "An online service (to choose)",
            welcome_online_chosen: "An online service",
            welcome_reminder_on: "Remind me to tell participants at the start",
            welcome_reminder_off: "Off (you can turn it on in Settings)",
            welcome_fetch: "Set up transcription",
            welcome_fetch_from: "From {}, verified before use.",
            welcome_done: "Finish",
            welcome_later: "Later",
            welcome_later_waits: "Later (your meetings will wait for the model)",
            welcome_choose: "Choose my service",
        },
        Language::French => Window {
            service_option: "Un service que je choisis",
            first_title: "Deux questions, et c’est prêt.",
            first_lead: "Qui écrit vos comptes rendus\u{202f}? Vous pourrez changer plus tard, réunion par réunion.",
            first_later: "Je choisirai plus tard",
            first_next: "Continuer",
            first_step: "Étape {} sur 3",
            first_sound_title: "On vérifie le son pendant que tout se prépare.",
            first_sound_lead: "Parlez un peu. Les deux jauges doivent bouger.",
            first_getting: "Téléchargement du moteur d’écoute",
            first_once: "Une seule fois.",
            first_back: "Retour",
            first_works: "Ça marche",
            welcome_title: "Configurons Kitokey en une question.",
            welcome_question: "Vos réunions abordent-elles des sujets confidentiels\u{202f}?",
            welcome_examples: "Clients, ressources humaines, santé, juridique, chiffres non publiés…",
            welcome_often: ["Oui, souvent", "Rien ne doit quitter cet ordinateur."],
            welcome_rarely: [
                "Rarement ou jamais",
                "Je peux confier le texte d’une réunion à un service de mon choix.",
            ],
            welcome_unsure: ["Je ne sais pas", "Kitokey choisira l’option la plus discrète."],
            welcome_skip: "Passer (tout sur cet ordinateur)",
            welcome_cancel: "Annuler",
            welcome_next: "Suivant",
            welcome_back: "Retour",
            welcome_writer: "Qui rédige le compte rendu\u{202f}?",
            welcome_here: ["Cet ordinateur", "Rien n’est envoyé\u{202f}; un peu plus lent."],
            welcome_service: [
                "Un service en ligne",
                "Plus rapide et plus précis. Seul le texte de la réunion est envoyé, jamais le son. Vous choisirez le service dans les Réglages\u{202f}; votre accord sera demandé avant le premier envoi.",
            ],
            welcome_private: ["Mode privé", "Vos réunions ne quittent pas cet ordinateur."],
            welcome_connected: [
                "Mode connecté",
                "Le compte rendu est rédigé par un service en ligne\u{202f}; la transcription reste sur cet ordinateur.",
            ],
            welcome_rows: ["Transcription", "Compte rendu", "Rappel"],
            welcome_online: "Un service en ligne, à choisir",
            welcome_online_chosen: "Un service en ligne",
            welcome_reminder_on: "Prévenir les participants au début de chaque réunion",
            welcome_reminder_off: "Désactivé (réactivable dans les Réglages)",
            welcome_fetch: "Préparer la transcription",
            welcome_fetch_from: "Depuis {}, vérifié avant utilisation.",
            welcome_done: "Terminer",
            welcome_later: "Plus tard",
            welcome_later_waits: "Plus tard (vos réunions attendront le modèle)",
            welcome_choose: "Choisir mon service",
        },
    }
}
