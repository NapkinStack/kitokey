//! The window's words for the models, the engines, the services and the formats.

use super::*;

/// The window's words. A `{}` is where the window puts a number, a size or a month: it formats
/// those itself, in the language named by `locale`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Window {
    /// Shows: a meeting's page, the line of its transcript and of its minutes, last — "sur la carte graphique"
    /// (D186). When: the engine on this computer said it ran on a graphics device. At most: one line.
    /// Placeholders: none.
    pub on_graphics_card: &'static str,
    /// Shows: a meeting's page, the line of its transcript and of its minutes, last — "sur le processeur"
    /// (D186). When: the engine on this computer said it ran on no graphics device. At most: one line.
    /// Placeholders: none.
    pub on_processor: &'static str,
    /// Shows: Settings, « Après un enregistrement », the folder's path, in place of the user's
    /// home. When: the folder is in it. At most: one line. Placeholders: none.
    pub home: &'static str,
    /// Shows: the recording bar and Redo…, as a label. When: per-meeting transcription model.
    /// At most: about 30 characters. Placeholders: none.
    pub models_transcription: &'static str,
    /// Shows: the recording bar and Redo…, as a label. When: per-meeting minutes model. At most:
    /// about 30 characters. Placeholders: none.
    pub models_minutes: &'static str,
    /// Shows: the recording bar and Redo…, as a choice of a list. When: no model chosen in
    /// Settings. At most: about 30 characters. Placeholders: none.
    pub models_none: &'static str,
    /// The engine cards' group for transcribing (D122), its legend. Shows: Settings, the first run and
    /// Redo…, as a group's name. When: the engines that transcribe. At most: about 30 characters.
    /// Placeholders: none.
    pub engine_transcribe: &'static str,
    /// The system's own transcription, by its role (D145). Shows: an engine card, as its name.
    /// When: macOS's SpeechAnalyzer. At most: about 30 characters. Placeholders: none.
    pub engine_apple: &'static str,
    /// The minutes' models (D224). Shows: the « Change model » dialog, as its title. When: always. At most: about 30
    /// characters. Placeholders: none.
    pub model_choice_title: &'static str,
    /// The two steps of the choice (D224). Shows: the « Change model » dialog, under its title. When: the models have
    /// both. At most: about 20 characters each. Placeholders: none.
    pub model_choice_steps: [&'static str; 2],
    /// Opens the models that are not on a card (D224). Shows: the « Change model » dialog, as a button. When: there
    /// are some. At most: about 25 characters. Placeholders: {} how many.
    pub model_choice_others: &'static str,
    /// Keeps the model chosen (D224). Shows: the « Change model » dialog, as its button. When: always. At most: about
    /// 25 characters. Placeholders: none.
    pub model_choice_use: &'static str,
    /// The one Kitokey advises (D224). Shows: a model's card, beside its name. When: on one card of each place.
    /// At most: about 15 characters. Placeholders: none.
    pub model_recommended: &'static str,
    /// A model already fetched (D224). Shows: a model's card, as its state. When: its file is on this computer.
    /// At most: about 20 characters. Placeholders: none.
    pub model_on_disk: &'static str,
    /// How large a service's model is, small to large (D224). Shows: a model's card. When: the model is a service's.
    /// At most: about 20 characters each. Placeholders: none.
    pub model_sizes: [&'static str; 3],
    /// How fast it writes, fast to slow (D224). Shows: a model's card. When: always. At most: about 20 characters
    /// each. Placeholders: none.
    pub model_speeds: [&'static str; 3],
    /// How good its summaries are, good to best (D224). Shows: a model's card. When: always. At most: about 25
    /// characters each. Placeholders: none.
    pub model_qualities: [&'static str; 3],
    /// The graphics card a large model is made for (D226). Shows: a model's card, after its quality. When: the signed
    /// list says one. At most: about 40 characters. Placeholders: {} the card's memory, in GB.
    pub model_graphics: &'static str,
    /// A meeting larger than this computer's memory (D279). Shows: a meeting's page and its Redo dialog, before the
    /// summary is written. When: the engine chosen on this computer needs more memory than it has. At most: two
    /// lines. Placeholders: {} the engine.
    pub fit_too_large: &'static str,
    /// What fits in its place (D279). Shows: after `fit_too_large`, as a button. When: that engine is on this
    /// computer. At most: about 30 characters. Placeholders: {} the engine.
    pub fit_use: &'static str,
    /// The same, not on this computer yet (D279). Shows: after `fit_too_large`. When: it is to download first, a
    /// button to Settings beside it. At most: one line. Placeholders: {} the engine.
    pub fit_to_download: &'static str,
    /// Nothing fits here (D279). Shows: after `fit_too_large`. When: no engine offered on this computer holds the
    /// meeting, which is not confidential. At most: two lines. Placeholders: none.
    pub fit_none: &'static str,
    /// A summary the processor will write (D279). Shows: a meeting's page and its Redo dialog, before the summary is
    /// written. When: this computer wrote its last one on its processor. At most: one line. Placeholders: none.
    pub fit_processor: &'static str,
    /// How long, after `fit_processor` (D279). Shows: with it. When: this computer has measured it. At most: one
    /// line. Placeholders: {} the minutes.
    pub fit_processor_time: &'static str,
    /// An engine's state (D122). Shows: an engine card, as its state. When: its model to download
    /// first. At most: about 25 characters. Placeholders: {} its size.
    pub engine_download: &'static str,
    /// An engine's state when its size is not known (D122). Shows: an engine card, as its state.
    /// When: its model to download first, its size not known. At most: about 20 characters. Placeholders: none.
    pub engine_download_unsized: &'static str,
    /// Shows: the recording bar and Redo…, as an error. When: choice not saved. At most: no limit.
    /// Placeholders: {} failure sentence.
    pub models_not_kept: &'static str,
    /// The formats a summary is written in (D130): the six built in, in `formats::BUILT_IN`'s order.
    /// Shows: Redo…'s list of formats, and the summary's line naming its format. When: a built-in
    /// format is offered or named. At most: about 20 characters. Placeholders: none.
    pub format_names: [&'static str; 6],
    /// What goes in each section of the six built-in formats, as a person's copy of one starts with
    /// it (D130): in `formats::BUILT_IN`'s order, each its sections in `minutes/v5`'s order.
    /// Shows: Settings, « Formats », the editor of a built-in format duplicated, in a section's
    /// field « what it holds ». When: a built-in format is duplicated. At most: 200 characters, one
    /// line. Placeholders: none.
    pub format_abouts: [&'static [&'static str]; 6],
    /// Shows: Settings, « Après un enregistrement », the title of the formats' section (D130, D246).
    /// When: always. At most: about 20 characters. Placeholders: none.
    pub formats_title: &'static str,
    /// Shows: Settings, under « Formats », what a format is. When: always. At most: about 140
    /// characters. Placeholders: none.
    pub formats_intro: &'static str,
    /// Shows: Settings, « Formats », the names of its two groups: the person's own, then the built-in
    /// ones. When: always. At most: about 20 characters each. Placeholders: none.
    pub formats_groups: [&'static str; 2],
    /// Shows: Settings, « Formats », the tile that makes a format, and the editor's title for it.
    /// When: always. At most: about 20 characters. Placeholders: none.
    pub format_new: &'static str,
    /// Shows: Settings, « Formats », under « New format ». When: the person has no format of their
    /// own. At most: about 70 characters. Placeholders: none.
    pub format_new_says: &'static str,
    /// Shows: Settings, « Formats », the name of a card's ⋯ button, read by a screen reader and in
    /// its tooltip. When: always. At most: about 50 characters. Placeholders: {} the format's name.
    pub format_more: &'static str,
    /// Shows: a format's ⋯ menu, its actions: edit (the person's own), use by default, duplicate,
    /// delete (the person's own, asked first), hide (a built-in one). When: the menu is open.
    /// At most: about 20 characters each. Placeholders: none.
    pub format_actions: [&'static str; 5],
    /// Shows: Settings, « Formats », before the built-in formats hidden. When: one is hidden.
    /// At most: about 40 characters. Placeholders: none.
    pub formats_hidden: &'static str,
    /// Shows: Settings, « Formats », the button that shows a hidden format again. When: one is
    /// hidden. At most: about 30 characters. Placeholders: {} the format's name.
    pub format_show: &'static str,
    /// Shows: Settings, « Formats », the name of a format's copy. When: a format is duplicated.
    /// At most: 40 characters, the name cut to fit. Placeholders: {} the format's name.
    pub format_copy: &'static str,
    /// Shows: the format editor's title, for one of the person's own. When: « Edit ». At most: about
    /// 30 characters. Placeholders: none.
    pub format_edit_title: &'static str,
    /// Shows: the format editor, the labels of its name and of its list of sections. When: the
    /// editor is open. At most: about 30 characters each. Placeholders: none.
    pub format_fields: [&'static str; 2],
    /// Shows: the format editor, a section's two fields: its title, and what goes in it. When: the
    /// editor is open. At most: about 40 characters each. Placeholders: {} the section's place.
    pub format_section_fields: [&'static str; 2],
    /// Shows: the format editor, beside each section, the choice of the one holding the actions.
    /// When: the editor is open. At most: about 40 characters. Placeholders: none.
    pub format_holds_actions: &'static str,
    /// Shows: the format editor, a section's buttons, read by a screen reader and in their tooltips:
    /// up, down, removed. When: the editor is open. At most: about 40 characters each.
    /// Placeholders: {} the section's place.
    pub format_section_moves: [&'static str; 3],
    /// Shows: the format editor, the button that adds a section. When: fewer than six sections.
    /// At most: about 40 characters. Placeholders: {} the sections there are, then {} the most.
    pub format_add: &'static str,
    /// Shows: the format editor, an information banner: a summary does not judge a person (#1309's
    /// follow-up; the AI Act, Annex III 4). When: always. At most: about 200 characters.
    /// Placeholders: none.
    pub format_judging: &'static str,
    /// Shows: the format editor's button that saves it. When: always. At most: about 25 characters.
    /// Placeholders: none.
    pub format_save: &'static str,
    /// Shows: the format editor, under the name. When: the name is refused, empty or too long.
    /// At most: about 60 characters. Placeholders: none.
    pub format_refused_name: &'static str,
    /// Shows: the format editor, under the name. When: another of the person's formats has it.
    /// At most: about 100 characters. Placeholders: {} the name typed.
    pub format_refused_taken: &'static str,
    /// Shows: the format editor, under a section. When: its title or what it holds is refused.
    /// At most: about 140 characters. Placeholders: {} the section's place.
    pub format_refused_section: &'static str,
    /// Shows: Settings, « Formats », or the editor. When: a change is refused for a reason no field
    /// names: the formats changed meanwhile. At most: about 110 characters. Placeholders: none.
    pub format_refused_other: &'static str,
    /// Shows: Settings, « Formats », under the list. When: the formats could not be read. At most:
    /// no limit. Placeholders: {} failure sentence.
    pub formats_not_read: &'static str,
    /// Shows: the question asked before a format is deleted (PDR-0008): its title, what it says, and
    /// its button that deletes. When: « Delete… ». At most: about 60, 80 and 15 characters.
    /// Placeholders: {} the format's name, in the title.
    pub format_delete: [&'static str; 3],
    /// Shows: the question asked before a format is deleted, after what it says. When: the format is
    /// the default. At most: about 50 characters. Placeholders: {} the format that becomes it.
    pub format_delete_default: &'static str,
    /// Shows: a meeting's page, its Redo… panel, as the label of the list of formats. When: redo the
    /// minutes. At most: about 12 characters. Placeholders: none.
    pub redo_format: &'static str,
    /// Shows: Redo…'s list of formats, as a choice. When: the format Settings name the default.
    /// At most: about 30 characters. Placeholders: {} the format's name.
    pub format_default: &'static str,
    /// Shows: a meeting's page, under « Revenir à la version précédente », as an error (D113). When: the
    /// two versions could not swap. At most: no limit. Placeholders: {} what is wrong, as the failure says it.
    pub previous_failed: &'static str,
    /// Shows: « Versions »'s dialog, as the title of the version shown (D121 4a). When: always. At most: one word.
    /// Placeholders: none.
    pub version_current: &'static str,
    /// Shows: « Versions »'s dialog, as the title of the version kept (D121 4a). When: one is kept. At most: one
    /// word. Placeholders: none.
    pub version_previous: &'static str,
    /// Shows: « Versions »'s dialog, the kept version's button (D121 4a). When: one is kept. At most: three words.
    /// Placeholders: none.
    pub version_made_current: &'static str,
    /// Shows: « Versions »'s dialog, the kept version's button, then asked (D121 4a). When: one is kept. At most:
    /// two words. Placeholders: none.
    pub version_forget: &'static str,
    /// Shows: the dialog asking before a kept version goes, its title (D121 4a, PDR-0008). When: « Supprimer… »
    /// pressed. At most: one line. Placeholders: none.
    pub version_forget_title: &'static str,
    /// Shows: the dialog asking before a kept version goes, what it does (D121 4a). When: « Supprimer… » pressed.
    /// At most: two lines. Placeholders: none.
    pub version_forget_says: &'static str,
    /// Shows: the dialog asking before a kept version goes, its destructive button (D121 4a). When: « Supprimer… »
    /// pressed. At most: one word. Placeholders: none.
    pub version_forget_confirm: &'static str,
    /// Shows: the window's toast (D121 4a). When: the kept version was made current. At most: one line.
    /// Placeholders: none.
    pub version_back_said: &'static str,
    /// Shows: the window's toast, its button (D121 4a). When: a version was made current: it swaps them back.
    /// At most: one word. Placeholders: none.
    pub undo: &'static str,
    /// Shows: « Versions »'s dialog, as an error (D121 4a). When: the kept version could not go to the trash.
    /// At most: no limit. Placeholders: {} what is wrong, as the failure says it.
    pub version_forget_failed: &'static str,
    /// Shows: « Versions »'s dialog, its status line, announced (D194). When: a kept version went to the trash, the
    /// dialog staying open for the next. At most: one line. Placeholders: {} the deleted version's line, as its row said it.
    pub version_forgotten_said: &'static str,
    /// Shows: « Versions »'s dialog, its last button (D121 4a). When: always. At most: one word. Placeholders: none.
    pub versions_close: &'static str,
    /// Shows: « Versions »'s dialog, the kept version's first button, a disclosure (D121 4b-2c). When: one is kept.
    /// At most: one word. Placeholders: none.
    pub version_see: &'static str,
    /// Shows: « Versions »'s dialog, the heading of the kept version unfolded by « Voir » (D121 4b-2c). When: it is
    /// unfolded. At most: one line. Placeholders: none.
    pub version_seen: &'static str,
    /// Shows: « Versions »'s dialog, the button at the foot of the kept version unfolded by « Voir », making it current
    /// (D121 4b-2c, as Google Docs' « Restaurer cette version »). When: it is unfolded. At most: four words. Placeholders: none.
    pub version_seen_made_current: &'static str,
    /// Shows: Settings, « Modèles », the summary's step, beside « Tester », said by the shell.
    /// When: the model did not answer. At most: no limit. Placeholders: {} the failure's sentence.
    pub test_failed: &'static str,
    /// Shows: the clipboard, each line of a transcript copied (D109). When: the transcript's copy
    /// button is pressed. At most: no limit. Placeholders: `{}` the time it was said at, `{}` who said
    /// it, as the page names them, `{}` what was said.
    pub transcript_copied_line: &'static str,
}

pub fn window(language: Language) -> Window {
    match language {
        Language::English => Window {
            on_graphics_card: "on the graphics card",
            on_processor: "on the processor",
            home: "Home folder",
            models_transcription: "Transcription model",
            models_minutes: "Summary model",
            models_none: "no model chosen",
            engine_transcribe: "Transcription engine",
            engine_apple: "Apple’s transcription",
            model_choice_title: "Summary model",
            model_choice_steps: ["Suggested", "Other models"],
            model_choice_others: "Other models ({})",
            model_choice_use: "Use this model",
            model_recommended: "Recommended",
            model_on_disk: "On this computer",
            model_sizes: ["Size: small", "Size: medium", "Size: large"],
            model_speeds: ["Speed: fast", "Speed: medium", "Speed: slow"],
            model_qualities: ["Quality: good", "Quality: very good", "Quality: the best"],
            model_graphics: "For a {} GB graphics card",
            fit_too_large: "{} needs more memory than this computer has for this meeting. It may take very long.",
            fit_use: "Use {}",
            fit_to_download: "{} fits. Download it in Settings.",
            fit_none: "No engine on this computer fits. An online service can write this summary.",
            fit_processor: "This computer writes with its processor, which takes longer.",
            fit_processor_time: "Allow about {} min.",
            engine_download: "To download · {}",
            engine_download_unsized: "To download",
            models_not_kept: "Choice not saved: {}",
            format_names: ["Standard", "One-to-one", "Stand-up", "Client call", "Interview", "Project review"],
            format_abouts: [
                &[
                    "What the meeting was for and what came out of it.",
                    "Every task agreed on or asked for: what, who and by when.",
                    "What was decided, the figures, the dates, what stays open.",
                ],
                &[
                    "What each person said of their work since last time.",
                    "Feedback given or asked for, either way.",
                    "Every task agreed on or asked for: what, who and by when.",
                ],
                &[
                    "What each person did and will do next.",
                    "What stops someone, and who can help.",
                    "Every task agreed on or asked for: what, who and by when.",
                ],
                &[
                    "The client’s situation and what they need.",
                    "The client’s questions and objections, and the answers given.",
                    "Every task agreed on or asked for: what, who and by when.",
                ],
                &[
                    "The candidate’s background, as said in the meeting.",
                    "What the candidate answered, question by question.",
                    "What the candidate asked, and the answers given.",
                    "Every task agreed on or asked for: what, who and by when.",
                ],
                &[
                    "Where the project stands against its plan.",
                    "Each risk or issue raised.",
                    "What was decided.",
                    "Every task agreed on or asked for: what, who and by when.",
                ],
            ],
            formats_title: "Formats",
            formats_intro: "The shape a summary is written in: its sections, in their order. One is the default; each meeting can use another.",
            formats_groups: ["Yours", "Built in"],
            format_new: "New format",
            format_new_says: "Starts from Standard. Or duplicate a built-in one below.",
            format_more: "More actions for {}",
            format_actions: ["Edit", "Use by default", "Duplicate", "Delete", "Hide"],
            formats_hidden: "Hidden, not offered on meetings:",
            format_show: "Show {}",
            format_copy: "{} copy",
            format_edit_title: "Edit the format",
            format_fields: ["Name", "Sections, in their order"],
            format_section_fields: ["Title of section {}", "What section {} holds"],
            format_holds_actions: "This section holds the actions",
            format_section_moves: ["Move section {} up", "Move section {} down", "Remove section {}"],
            format_add: "Add a section ({} of {})",
            format_judging: "A summary says what was said, not what a person is worth. A section that judges someone (“Candidate’s assessment”) will be written, but reread it before sharing it.",
            format_save: "Save the format",
            format_refused_name: "Give the format a name, of 40 characters at most.",
            format_refused_taken: "Another of your formats is already called “{}”. Choose another name.",
            format_refused_section: "Section {}: give it a title of 40 characters at most, and say what it holds in one line of 200 characters at most.",
            format_refused_other: "This change was not made: the formats changed meanwhile, and are shown as they stand.",
            formats_not_read: "Couldn’t load the formats: {}",
            format_delete: [
                "Delete the format “{}”?",
                "The summaries already written in this format stay as they are.",
                "Delete",
            ],
            format_delete_default: "“{}” becomes the default.",
            redo_format: "Format",
            format_default: "{} (default)",
            previous_failed: "Couldn’t go back to the previous version: {}",
            version_current: "Current",
            version_previous: "Previous",
            version_made_current: "Make current",
            version_forget: "Delete…",
            version_forget_title: "Delete the previous version?",
            version_forget_says: "It goes to the trash, where you can restore it. The current version stays.",
            version_forget_confirm: "Delete",
            version_back_said: "Previous version restored.",
            undo: "Undo",
            version_forget_failed: "Couldn’t delete the previous version: {}",
            version_forgotten_said: "Previous version deleted ({}).",
            versions_close: "Close",
            version_see: "See",
            version_seen: "Previous version, read-only",
            version_seen_made_current: "Restore this version",
            test_failed: "The model isn’t responding: {}",
            transcript_copied_line: "[{}] {}: {}",
        },
        Language::French => Window {
            on_graphics_card: "sur la carte graphique",
            on_processor: "sur le processeur",
            home: "Dossier personnel",
            models_transcription: "Modèle de transcription",
            models_minutes: "Modèle du compte rendu",
            models_none: "aucun modèle choisi",
            engine_transcribe: "Moteur de transcription",
            engine_apple: "Transcription d’Apple",
            model_choice_title: "Modèle du compte rendu",
            model_choice_steps: ["Suggérés", "Autres modèles"],
            model_choice_others: "Autres modèles ({})",
            model_choice_use: "Utiliser ce modèle",
            model_recommended: "Recommandé",
            model_on_disk: "Sur le disque",
            model_sizes: ["Taille : petite", "Taille : moyenne", "Taille : grande"],
            model_speeds: ["Vitesse : rapide", "Vitesse : moyenne", "Vitesse : lente"],
            model_qualities: ["Qualité : bonne", "Qualité : très bonne", "Qualité : la meilleure"],
            model_graphics: "Pour une carte graphique de {}\u{a0}Go",
            fit_too_large: "{} demande plus de mémoire que cet ordinateur n’en a pour cette réunion. Ce peut être très long.",
            fit_use: "Utiliser {}",
            fit_to_download: "{} convient. Téléchargez-le dans les Réglages.",
            fit_none: "Aucun moteur de cet ordinateur ne convient. Un service en ligne peut rédiger ce compte rendu.",
            fit_processor: "Cet ordinateur rédige avec son processeur, c’est plus long.",
            fit_processor_time: "Comptez environ {}\u{a0}min.",
            engine_download: "À télécharger · {}",
            engine_download_unsized: "À télécharger",
            models_not_kept: "Choix non enregistré\u{a0}: {}",
            format_names: [
                "Standard",
                "Point individuel",
                "Point d’équipe",
                "Appel client",
                "Entretien",
                "Revue de projet",
            ],
            format_abouts: [
                &[
                    "À quoi servait la réunion, et ce qui en est sorti.",
                    "Chaque tâche convenue ou demandée\u{a0}: quoi, qui et pour quand.",
                    "Ce qui a été décidé, les chiffres, les dates, ce qui reste ouvert.",
                ],
                &[
                    "Ce que chacun a dit de son travail depuis la dernière fois.",
                    "Les retours donnés ou demandés, dans un sens comme dans l’autre.",
                    "Chaque tâche convenue ou demandée\u{a0}: quoi, qui et pour quand.",
                ],
                &[
                    "Ce que chacun a fait, et ce qu’il fera ensuite.",
                    "Ce qui bloque quelqu’un, et qui peut l’aider.",
                    "Chaque tâche convenue ou demandée\u{a0}: quoi, qui et pour quand.",
                ],
                &[
                    "La situation du client et ce dont il a besoin.",
                    "Les questions et les objections du client, et les réponses données.",
                    "Chaque tâche convenue ou demandée\u{a0}: quoi, qui et pour quand.",
                ],
                &[
                    "Le parcours de la personne candidate, tel qu’il a été dit.",
                    "Ce que la personne candidate a répondu, question par question.",
                    "Ce que la personne candidate a demandé, et les réponses données.",
                    "Chaque tâche convenue ou demandée\u{a0}: quoi, qui et pour quand.",
                ],
                &[
                    "Où en est le projet par rapport à son plan.",
                    "Chaque risque ou problème soulevé.",
                    "Ce qui a été décidé.",
                    "Chaque tâche convenue ou demandée\u{a0}: quoi, qui et pour quand.",
                ],
            ],
            formats_title: "Formats",
            formats_intro: "La forme dans laquelle un compte rendu est rédigé\u{a0}: ses sections, dans leur ordre. L’un sert par défaut\u{202f}; chaque réunion peut en prendre un autre.",
            formats_groups: ["Les vôtres", "Intégrés"],
            format_new: "Nouveau format",
            format_new_says: "Part du format Standard. Ou dupliquez un format intégré ci-dessous.",
            format_more: "Plus d’actions pour {}",
            format_actions: ["Modifier", "Utiliser par défaut", "Dupliquer", "Supprimer", "Masquer"],
            formats_hidden: "Masqués, non proposés sur les réunions\u{a0}:",
            format_show: "Afficher {}",
            format_copy: "{} (copie)",
            format_edit_title: "Modifier le format",
            format_fields: ["Nom", "Sections, dans leur ordre"],
            format_section_fields: ["Titre de la section {}", "Ce que contient la section {}"],
            format_holds_actions: "Cette section porte les actions",
            format_section_moves: ["Monter la section {}", "Descendre la section {}", "Retirer la section {}"],
            format_add: "Ajouter une section ({} sur {})",
            format_judging: "Un compte rendu dit ce qui a été dit, pas ce que vaut une personne. Une section qui juge quelqu’un («\u{a0}Évaluation du candidat\u{a0}») sera rédigée, mais relisez-la avant de la partager.",
            format_save: "Enregistrer le format",
            format_refused_name: "Donnez un nom au format, en 40 caractères au plus.",
            format_refused_taken: "Un autre de vos formats s’appelle déjà «\u{a0}{}\u{a0}». Choisissez un autre nom.",
            format_refused_section: "Section {}\u{a0}: donnez-lui un titre de 40 caractères au plus, et dites ce qu’elle contient en une ligne de 200 caractères au plus.",
            format_refused_other: "Ce changement n’a pas été fait\u{a0}: les formats ont changé entre-temps, ils sont affichés tels qu’ils sont.",
            formats_not_read: "Impossible de lire les formats\u{a0}: {}",
            format_delete: [
                "Supprimer le format «\u{a0}{}\u{a0}»\u{202f}?",
                "Les comptes rendus déjà rédigés dans ce format restent tels quels.",
                "Supprimer",
            ],
            format_delete_default: "«\u{a0}{}\u{a0}» devient le format par défaut.",
            redo_format: "Format",
            format_default: "{} (par défaut)",
            previous_failed: "Impossible de revenir à la version précédente\u{a0}: {}",
            version_current: "Actuelle",
            version_previous: "Précédente",
            version_made_current: "Rendre actuelle",
            version_forget: "Supprimer…",
            version_forget_title: "Supprimer la version précédente\u{202f}?",
            version_forget_says: "Elle va à la corbeille, d’où vous pouvez la restaurer. La version actuelle reste.",
            version_forget_confirm: "Supprimer",
            version_back_said: "Version précédente rétablie.",
            undo: "Annuler",
            version_forget_failed: "Impossible de supprimer la version précédente\u{a0}: {}",
            version_forgotten_said: "Version précédente supprimée ({}).",
            versions_close: "Fermer",
            version_see: "Voir",
            version_seen: "Version précédente, en lecture seule",
            version_seen_made_current: "Revenir à cette version",
            test_failed: "Le modèle ne répond pas\u{a0}: {}",
            transcript_copied_line: "[{}] {}\u{a0}: {}",
        },
    }
}
