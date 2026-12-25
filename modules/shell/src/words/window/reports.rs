//! The window's words for the error reports: the last one, in Settings, « Privacy » (D261), their sending and the banner
//! once it is turned off (D265); the drawings 17 to 23 of D247.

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
    /// place, 7 how many times, 8 the card, 9 its driver, 10 the model, 11 the step,
    /// 12 to 14 the models that made a meeting: its transcript, its voices, its summary. When: the report holds it. At most: one line.
    /// Placeholders: {} what it holds.
    pub report_lines: [&'static str; 15],
    /// Shows: the report, its type: 0 an internal error, 1 a crash, 2 a step not completed, 3 a
    /// result that is not whole. When: always. At most: a few
    /// words. Placeholders: none.
    pub report_kinds: [&'static str; 5],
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
    /// Shows: that card's row of the last report, under its name: 0 sent, 1 not yet, 2 not sent. When: an error was
    /// seen, in a Kitokey with an address. At most: one line. Placeholders: {} its date and time.
    pub report_left: [&'static str; 3],
    /// Shows: Settings › Privacy, the switch's row: 0 its name, 1 what it does. When: Kitokey has an address. At most:
    /// one line, then two. Placeholders: 1, {} the host.
    pub report_auto: [&'static str; 2],
    /// Shows: a status. When: the switch was turned off while a report waited. At most: one line. Placeholders: none.
    pub report_auto_off: &'static str,
    /// Shows: under the switch, the first list's heading. When: Kitokey has an address. At most: a few words.
    /// Placeholders: none.
    pub report_leaves: &'static str,
    /// Shows: that list, a line each. When: Kitokey has an address. At most: two lines. Placeholders: none.
    pub report_leaves_all: [&'static str; 5],
    /// Shows: beside it, the second list's heading. When: Kitokey has an address. At most: a few words. Placeholders:
    /// none.
    pub report_never: &'static str,
    /// Shows: that list, a line each. When: Kitokey has an address. At most: one line. Placeholders: none.
    pub report_never_all: [&'static str; 3],
    /// Shows: under both lists, and under a report. When: Kitokey has an address. At most: two lines. Placeholders:
    /// none.
    pub report_ip: &'static str,
    /// Shows: that card, the button that opens an example. When: Kitokey has an address. At most: a few words.
    /// Placeholders: none.
    pub report_example: &'static str,
    /// Shows: the example's dialog, its title. When: Kitokey has an address. At most: a few words. Placeholders: none.
    pub report_example_title: &'static str,
    /// Shows: the same dialog, under its title. When: Kitokey has an address. At most: two lines. Placeholders: {} the
    /// host.
    pub report_example_says: &'static str,
    /// Shows: the last report's dialog, under its title: 0 sent, 1 not yet, 2 not sent. When: Kitokey has an address.
    /// At most: two lines. Placeholders: 2, {} the host.
    pub report_left_says: [&'static str; 3],
    /// Shows: under that report: 0 sent, 1 not yet, 2 not sent. When: Kitokey has an address. At most: two lines.
    /// Placeholders: 0 and 1, {} the host.
    pub report_left_hint: [&'static str; 3],
    /// Shows: that dialog's main button. When: the report was not sent. At most: one word. Placeholders: none.
    pub report_send: &'static str,
    /// Shows: under the report: 0 on its way, 1 received, 2 to leave later, 3 refused for good. When: « Send » was
    /// pressed. At most: one line. Placeholders: none.
    pub report_send_said: [&'static str; 4],
    /// Shows: the banner above the page: 0 its title, 1 what a press sends, 2 the same when other reports wait. When:
    /// an error was seen, the sending turned off. At most: one line, then three. Placeholders: 1 and 2, {} the host.
    pub report_offer: [&'static str; 3],
    /// Shows: the banner's buttons: 0 what would leave, 1 the refusal, 2 the sending. When: the banner is there. At
    /// most: a few words. Placeholders: none.
    pub report_offer_does: [&'static str; 3],
    /// Shows: 0 and 1 a status, 2 the banner in place of its sentence: 0 turned on, 1 refused, 2 the choice not saved.
    /// When: a button of the banner was pressed. At most: two lines. Placeholders: none.
    pub report_offer_said: [&'static str; 3],
    /// Shows: the dialog of what would leave, its title. When: « View what is sent » was pressed. At most: a few words.
    /// Placeholders: none.
    pub report_offer_title: &'static str,
    /// Shows: a meeting's « ··· » menu, before its deletion, and the title of the dialog it opens. When: Kitokey has an
    /// address. At most: a few words. Placeholders: none.
    pub problem_tell: &'static str,
    /// Shows: that dialog, under its title. When: always. At most: two lines. Placeholders: none.
    pub problem_says: &'static str,
    /// Shows: above the reasons. When: always. At most: a few words. Placeholders: none.
    pub problem_ask: &'static str,
    /// Shows: the reasons, a box each, in the order of `told::REASONS`, and a line of the report. When: always. At most:
    /// one line. Placeholders: none.
    pub problem_reasons: [&'static str; 7],
    /// Shows: the report, a line for each reason ticked. When: one is. At most: two lines. Placeholders: {} its words,
    /// then {} its code.
    pub problem_reason: &'static str,
    /// Shows: above the report. When: always. At most: one line. Placeholders: {} the host.
    pub problem_leaves: &'static str,
    /// Shows: under the report: 0 no reason yet, 1 ready, 2 on its way, 5 refused for good; a status: 3 received, 4 kept
    /// to leave later. When: always, then once it was sent. At most: two lines. Placeholders: none.
    pub problem_said: [&'static str; 6],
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
                "Step: {}",
                "Transcription model: {}",
                "Voices model: {}",
                "Summary model: {}",
            ],
            report_kinds: ["internal error", "crash", "step not completed", "incomplete result", "told by you"],
            report_hint: "Kitokey doesn’t send this report. You can copy it.",
            report_close: "Close",
            report_copy: "Copy",
            report_copied: "Report copied.",
            report_not_copied: "The copy didn’t work. The text is selected: copy it with the keyboard.",
            report_left: ["{}. Sent.", "{}. Not sent yet.", "{}. Not sent."],
            report_auto: [
                "Send reports automatically",
                "When Kitokey runs into a problem, to {}, as soon as there is Internet. Turned off, Kitokey will ask you before sending.",
            ],
            report_auto_off: "No report will leave by itself anymore, not even the one that was waiting.",
            report_leaves: "What leaves",
            report_leaves_all: [
                "Kitokey’s version, and this computer’s system and memory",
                "The time of the problem and the number of times",
                "The error’s type and code, the program, how it ended and the place in the code",
                "The graphics card and its driver, only if a program that computes on it stopped",
                "The model in use, only if it is on Kitokey’s list",
            ],
            report_never: "What never leaves",
            report_never_all: [
                "The sound, transcript and summary of your meetings",
                "Their titles, people’s names and your folders",
                "Your services and their keys",
            ],
            report_ip: "Our relay receives the IP address, as with any connection. It doesn’t keep it or pass it on.",
            report_example: "View an example",
            report_example_title: "Example of a report",
            report_example_says: "This is all that can leave for {} after a problem. Nothing is sent now.",
            report_left_says: [
                "This is all we received. It holds no word, title or name from your meetings.",
                "This is all that will leave. It holds no word, title or name from your meetings.",
                "This is all that would leave for {}. It holds no word, title or name from your meetings.",
            ],
            report_left_hint: [
                "Sent to {}.",
                "Not sent yet: Kitokey will try {} again by itself.",
                "“Send” sends this report alone. Automatic sending doesn’t change.",
            ],
            report_send: "Send",
            report_send_said: [
                "Sending the report.",
                "Report sent. Thank you.",
                "The report will leave by itself as soon as possible.",
                "Our relay refused this report. You can copy it.",
            ],
            report_offer: [
                "Kitokey ran into a problem. Help us fix it.",
                "“Send the reports” sends this report, then the next ones automatically, to {}. Never the content of your meetings.",
                "“Send the reports” sends this report, those waiting, then the next ones automatically, to {}. Never the content of your meetings.",
            ],
            report_offer_does: ["View what is sent", "Not this time", "Send the reports"],
            report_offer_said: [
                "Thank you. Automatic sending is on. To stop it: Settings, Privacy.",
                "Nothing is sent. The report stays in Settings, Privacy.",
                "Your choice couldn’t be saved, nothing has left. Try again.",
            ],
            report_offer_title: "What is sent",
            problem_tell: "Report a problem",
            problem_says: "For a wrong result that Kitokey can’t see by itself. Nothing of the meeting leaves: not its content, its title or a name.",
            problem_ask: "What is wrong?",
            problem_reasons: [
                "The voices are mixed up",
                "Some words are transcribed wrongly",
                "The transcript is empty or incomplete",
                "The summary contains a mistake",
                "The summary is incomplete",
                "Some sound is missing",
                "Another problem on the screen",
            ],
            problem_reason: "Reason: {} ({})",
            problem_leaves: "All that leaves for {}",
            problem_said: [
                "Tick at least one reason.",
                "Only this report leaves. Automatic sending doesn’t change.",
                "Sending the report.",
                "Report sent. Thank you.",
                "Report saved. It will leave by itself once there is Internet.",
                "Our relay refused this report. It stays in Settings, Privacy.",
            ],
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
                "Étape\u{a0}: {}",
                "Modèle de la transcription\u{a0}: {}",
                "Modèle des voix\u{a0}: {}",
                "Modèle du compte rendu\u{a0}: {}",
            ],
            report_kinds: [
                "erreur interne",
                "plantage",
                "étape non aboutie",
                "résultat incomplet",
                "signalé par vous",
            ],
            report_hint: "Kitokey n’envoie pas ce rapport. Vous pouvez le copier.",
            report_close: "Fermer",
            report_copy: "Copier",
            report_copied: "Rapport copié.",
            report_not_copied: "La copie n’a pas abouti. Le texte est sélectionné\u{a0}: copiez-le au clavier.",
            report_left: ["{}. Envoyé.", "{}. Pas encore parti.", "{}. Non envoyé."],
            report_auto: [
                "Envoyer les rapports automatiquement",
                "Quand Kitokey rencontre un problème, à {}, dès qu’il y a Internet. Désactivé, Kitokey vous demandera avant d’envoyer.",
            ],
            report_auto_off: "Plus aucun rapport ne partira tout seul, même celui qui attendait.",
            report_leaves: "Ce qui part",
            report_leaves_all: [
                "La version de Kitokey, le système et la mémoire de cet ordinateur",
                "L’heure du problème et le nombre de fois",
                "Le type et le code de l’erreur, le programme, sa fin et l’endroit du code",
                "La carte graphique et son pilote, seulement si un programme qui calcule dessus s’est arrêté",
                "Le modèle en cours, seulement s’il est de la liste de Kitokey",
            ],
            report_never: "Ce qui ne part jamais",
            report_never_all: [
                "Le son, la transcription et le compte rendu de vos réunions",
                "Leurs titres, les prénoms et vos dossiers",
                "Vos services et leurs clés",
            ],
            report_ip: "Notre relais reçoit l’adresse IP, comme pour toute connexion. Il ne la garde pas et ne la transmet pas.",
            report_example: "Voir un exemple",
            report_example_title: "Exemple de rapport",
            report_example_says: "Voici tout ce qui peut partir vers {} après un problème. Rien n’est envoyé maintenant.",
            report_left_says: [
                "C’est tout ce que nous avons reçu. Il ne contient aucun mot, titre ou nom de vos réunions.",
                "C’est tout ce qui partira. Il ne contient aucun mot, titre ou nom de vos réunions.",
                "Voici tout ce qui partirait vers {}. Il ne contient aucun mot, titre ou nom de vos réunions.",
            ],
            report_left_hint: [
                "Envoyé à {}.",
                "Pas encore parti\u{a0}: Kitokey réessaiera tout seul vers {}.",
                "«\u{a0}Envoyer\u{a0}» envoie ce rapport seul. L’envoi automatique ne change pas.",
            ],
            report_send: "Envoyer",
            report_send_said: [
                "Envoi du rapport.",
                "Rapport envoyé. Merci.",
                "Le rapport partira tout seul dès que possible.",
                "Notre relais a refusé ce rapport. Vous pouvez le copier.",
            ],
            report_offer: [
                "Kitokey a rencontré un problème. Aidez-nous à le corriger.",
                "«\u{a0}Envoyer les rapports\u{a0}» envoie ce rapport, puis les prochains automatiquement, à {}. Jamais le contenu de vos réunions.",
                "«\u{a0}Envoyer les rapports\u{a0}» envoie ce rapport, ceux qui attendent, puis les prochains automatiquement, à {}. Jamais le contenu de vos réunions.",
            ],
            report_offer_does: ["Voir ce qui est envoyé", "Pas cette fois", "Envoyer les rapports"],
            report_offer_said: [
                "Merci. L’envoi automatique est activé. Pour l’arrêter\u{a0}: Réglages, Confidentialité.",
                "Rien n’est envoyé. Le rapport reste dans Réglages, Confidentialité.",
                "Votre choix n’a pas pu être enregistré, rien n’est parti. Réessayez.",
            ],
            report_offer_title: "Ce qui est envoyé",
            problem_tell: "Signaler un problème",
            problem_says: "Pour un résultat faux que Kitokey ne voit pas lui-même. Rien de la réunion ne part\u{a0}: ni son contenu, ni son titre, ni un nom.",
            problem_ask: "Qu’est-ce qui ne va pas\u{202f}?",
            problem_reasons: [
                "Les voix sont confondues",
                "Des mots sont mal transcrits",
                "La transcription est vide ou incomplète",
                "Le compte rendu contient une erreur",
                "Le compte rendu est incomplet",
                "Il manque du son",
                "Autre chose ne va pas à l’écran",
            ],
            problem_reason: "Motif\u{a0}: {} ({})",
            problem_leaves: "Tout ce qui part vers {}",
            problem_said: [
                "Cochez au moins un motif.",
                "Seul ce signalement part. L’envoi automatique ne change pas.",
                "Envoi du signalement.",
                "Signalement envoyé. Merci.",
                "Signalement enregistré. Il partira tout seul dès qu’il y aura Internet.",
                "Notre relais a refusé ce signalement. Il reste dans Réglages, Confidentialité.",
            ],
        },
    }
}
