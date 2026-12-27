//! The window's words for the first run's screens.

use super::*;

/// The window's words. A `{}` is where the window puts a number, a size or a month: it formats
/// those itself, in the language named by `locale`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Window {
    /// The first run's first screen, its title (D227, D218's screen 5): what Kitokey promises. Shows: the first run,
    /// as its heading. When: Kitokey's first start, and Settings' « Run setup again ». At most: about 40 characters.
    /// Placeholders: none.
    pub first_title: &'static str,
    /// Under it: what Kitokey does, and where (D227). Shows: the first run's first screen, under its heading. When:
    /// with it. At most: two lines. Placeholders: none.
    pub first_lead: &'static str,
    /// Goes on to the next screen (D227). Shows: the first run, as its primary button. When: its first and second
    /// screens. At most: 12 characters. Placeholders: none.
    pub first_next: &'static str,
    /// Asks for the default models, their total size said before anything is fetched (D221, App Store Review Guidelines
    /// 4.2.3(ii)). Shows: the first run's first screen, as its primary button, before `first_next`. When: a default
    /// model is not here yet. At most: about 22 characters. Placeholders: {} the size.
    pub first_download: &'static str,
    /// Where the user is among the first run's screens, read by a screen reader on its three dots (D227). Shows: the
    /// first run, above its buttons, as dots. When: its first and second screens. At most: about 20 characters.
    /// Placeholders: {} the screen's number.
    pub first_step: &'static str,
    /// The first run's second screen, its title (D227, D218's screen 6). Shows: the first run, as its heading. When:
    /// after the first screen. At most: about 30 characters. Placeholders: none.
    pub first_sound_title: &'static str,
    /// Under it: what to do so that both lines are heard (D227). Shows: the first run, under its heading. When: after
    /// the first screen. At most: one line. Placeholders: none.
    pub first_sound_lead: &'static str,
    /// The engines coming (D227). Shows: the first run's first screen, in its progress. When: they download.
    /// At most: about 30 characters. Placeholders: none.
    pub first_getting: &'static str,
    /// Back to the first screen (D126). Shows: the first run's second screen, as a button. When: always there.
    /// At most: 12 characters. Placeholders: none.
    pub first_back: &'static str,
    /// That recording does not wait for the engines, in positive words (D227). Shows: the first run's first screen,
    /// under its progress. When: they download. At most: two lines. Placeholders: none.
    pub first_can_record: &'static str,
    /// How far the engines came, on the sound's screen (D227). Shows: the first run's second screen, above its
    /// heading, as a chip. When: they download. At most: about 16 characters. Placeholders: {} the share come, 0 to 100.
    pub first_engines: &'static str,
    /// The microphone's line: whose voice it is, as the meetings colour it (D227). Shows: the first run's second
    /// screen, under « Your microphone ». When: always. At most: about 25 characters. Placeholders: none.
    pub first_mic_who: &'static str,
    /// The call's sound, named on its line (D227). Shows: the first run's second screen, as a line's name. When:
    /// always. At most: about 20 characters. Placeholders: none.
    pub first_call: &'static str,
    /// The call's line: whose voices they are, as the meetings colour them (D227). Shows: under `first_call`. When:
    /// always. At most: about 25 characters. Placeholders: none.
    pub first_call_who: &'static str,
    /// A line whose meter moved (D227). Shows: the first run's second screen, as a chip at a line's end. When: that
    /// side heard. At most: 10 characters. Placeholders: none.
    pub first_heard: &'static str,
    /// A side still silent after a while, by name, and that the person may go on (D227). Shows: the first run's
    /// second screen, under its lines. When: one side or both unheard after 8 s. At most: two lines. Placeholders: {}
    /// the sides unheard, their names in lower case, joined by a comma.
    pub first_silent: &'static str,
    /// Goes on without what the screen offers (D227): the models not fetched, or the sound not checked. Shows: the
    /// first run's first and second screens, as a button. When: on the first, before its models are asked for (D221);
    /// on the second, always. At most: 12 characters. Placeholders: none.
    pub first_skip: &'static str,
}

pub fn window(language: Language) -> Window {
    match language {
        Language::English => Window {
            first_title: "Your meetings stay on this computer.",
            first_lead: "Kitokey listens to your calls, then writes the transcript and the summary right here. An online service is used only if you choose one.",
            first_next: "Continue",
            first_download: "Download ({})",
            first_step: "Step {} of 3",
            first_sound_title: "Let’s check the sound.",
            first_sound_lead: "Say a few words, then play the test sound.",
            first_getting: "Getting the engines ready",
            first_back: "Back",
            first_can_record: "You can already record. Transcription starts as soon as its engine is ready.",
            first_engines: "Engines · {}%",
            first_mic_who: "You, in your colour",
            first_call: "The call’s sound",
            first_call_who: "The others, in theirs",
            first_heard: "Heard",
            first_silent: "Not heard yet: {}. You can go on all the same.",
            first_skip: "Skip",
        },
        Language::French => Window {
            first_title: "Vos réunions restent sur cet ordinateur.",
            first_lead: "Kitokey écoute vos appels, puis écrit la transcription et le compte rendu ici même. Un service en ligne ne sert que si vous le choisissez.",
            first_next: "Continuer",
            first_download: "Télécharger ({})",
            first_step: "Étape {} sur 3",
            first_sound_title: "Vérifions le son.",
            first_sound_lead: "Dites quelques mots, puis jouez le son de test.",
            first_getting: "Préparation des moteurs",
            first_back: "Retour",
            first_can_record: "Vous pouvez déjà enregistrer. La transcription démarre dès que son moteur est prêt.",
            first_engines: "Moteurs · {}\u{a0}%",
            first_mic_who: "Vous, dans votre couleur",
            first_call: "Le son de l’appel",
            first_call_who: "Les autres, dans la leur",
            first_heard: "Entendu",
            first_silent: "Pas encore entendu\u{a0}: {}. Vous pouvez continuer quand même.",
            first_skip: "Passer",
        },
    }
}
