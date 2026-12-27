//! The sentences `words.rs` keeps against a rule of D124.

/// The sentences right to keep against a rule of D124, each by its key, with its reason: an action
/// in progress or an entry that opens a dialog keeps its « … » (V3, GNOME HIG and Apple HIG); a raw
/// value shown under « Avancé », « Détails » or the developer mode keeps it (V1). Never a pattern.
pub const KEPT: [(&str, &str, &str); 62] = [
    (
        "model",
        r#"cause "This model doesn’t tell voices apart. Choose another one in Settings.""#,
        "D239's criteria",
    ),
    (
        "model",
        r#"cause "Ce modèle ne distingue pas les voix. Choisissez-en un autre dans les Réglages.""#,
        "D239's criteria",
    ),
    (
        "model",
        r#"cause "The service refused the request. The model may not tell voices apart, or the meeting may be too long. Tell its voices on this computer or choose another model in Settings.""#,
        "D239's criteria",
    ),
    (
        "model",
        r#"cause "Le service a refusé la demande. Le modèle ne distingue peut-être pas les voix, ou la réunion est trop longue. Distinguez ses voix sur cet ordinateur ou choisissez un autre modèle dans les Réglages.""#,
        "D239's criteria",
    ),
    ("model", r#"window.report_lines[10] "Model in use: {}""#, "D247 (D261)"),
    ("model", r#"window.report_lines[10] "Modèle en cours\u{a0}: {}""#, "D247 (D261)"),
    (
        "model",
        r#"window.report_lines[12] "Modèle de la transcription\u{a0}: {}""#,
        "D247 (D269)",
    ),
    ("model", r#"window.report_lines[12] "Transcription model: {}""#, "D247 (D269)"),
    ("model", r#"window.report_lines[13] "Modèle des voix\u{a0}: {}""#, "D247 (D269)"),
    ("model", r#"window.report_lines[13] "Voices model: {}""#, "D247 (D269)"),
    (
        "model",
        r#"window.report_lines[14] "Modèle du compte rendu\u{a0}: {}""#,
        "D247 (D269)",
    ),
    ("model", r#"window.report_lines[14] "Summary model: {}""#, "D247 (D269)"),
    (
        "model",
        r#"window.report_leaves_all[4] "The model in use, only if it is on Kitokey’s list""#,
        "D247 (D265)",
    ),
    (
        "model",
        r#"window.report_leaves_all[4] "Le modèle en cours, seulement s’il est de la liste de Kitokey""#,
        "D247 (D265)",
    ),
    ("model", r#"window.place_change[0] "Change model""#, "D218's words (D223)"),
    ("model", r#"window.place_change[0] "Changer de modèle""#, "D218's words (D223)"),
    ("model", r#"window.model_choice_others[0] "Other models ({})""#, "D218 (D224)"),
    ("model", r#"window.model_choice_others[0] "Autres modèles ({})""#, "D218 (D224)"),
    ("model", r#"window.model_choice_steps[1] "Other models""#, "D218 (D224)"),
    ("model", r#"window.model_choice_steps[1] "Autres modèles""#, "D218 (D224)"),
    ("model", r#"window.model_choice_title[0] "Summary model""#, "D218 (D224)"),
    ("model", r#"window.model_choice_title[0] "Modèle du compte rendu""#, "D218 (D224)"),
    ("model", r#"window.model_choice_use[0] "Use this model""#, "D218 (D224)"),
    ("model", r#"window.model_choice_use[0] "Utiliser ce modèle""#, "D218 (D224)"),
    ("ellipsis", r#"window.place_add_service[0] "Add a service…""#, "D225"),
    ("ellipsis", r#"window.place_add_service[0] "Ajouter un service…""#, "D225"),
    ("ellipsis", r#"window.place_set_up[0] "Set up…""#, "opens a form (D223)"),
    ("ellipsis", r#"window.place_set_up[0] "Configurer…""#, "opens a form (D223)"),
    ("ellipsis", r#"window.seeking[0] "Searching…""#, "a search still reading (D127 c2)"),
    ("ellipsis", r#"window.seeking[0] "Recherche…""#, "a search still reading (D127 c2)"),
    (
        "ellipsis",
        r#"window.version_forget[0] "Delete…""#,
        "an entry that opens a dialog, « Versions »' delete asked first (D121 4a)",
    ),
    (
        "ellipsis",
        r#"window.version_forget[0] "Supprimer…""#,
        "an entry that opens a dialog, « Versions »' delete asked first (D121 4a)",
    ),
    (
        "ellipsis",
        r#"window.meeting_redo[0] "Redo…""#,
        "a button that opens a dialog, a card's redo set to its step (D160)",
    ),
    (
        "ellipsis",
        r#"window.meeting_redo[0] "Refaire…""#,
        "a button that opens a dialog, a card's redo set to its step (D160)",
    ),
    (
        "ellipsis",
        r#"menu.minuting[0] "Rédaction du compte rendu…""#,
        "an action in progress, in the tray's menu",
    ),
    (
        "ellipsis",
        r#"menu.minuting[0] "Writing summary…""#,
        "an action in progress, in the tray's menu",
    ),
    (
        "ellipsis",
        r#"menu.stopping[0] "Arrêt en cours…""#,
        "an action in progress, in the tray's menu",
    ),
    ("ellipsis", r#"menu.stopping[0] "Stopping…""#, "in progress, in the tray's menu"),
    (
        "ellipsis",
        r#"menu.transcribing[0] "Transcribing…""#,
        "an action in progress, in the tray's menu",
    ),
    (
        "ellipsis",
        r#"menu.transcribing[0] "Transcription en cours…""#,
        "an action in progress, in the tray's menu",
    ),
    (
        "ellipsis",
        r#"window.chip_making[0] "Compte rendu…""#,
        "a meeting's label while its summary is written",
    ),
    (
        "ellipsis",
        r#"window.chip_making[0] "Summary…""#,
        "a meeting's label while its summary is written",
    ),
    (
        "ellipsis",
        r#"window.chip_transcribing[0] "Transcript…""#,
        "a meeting's label while it is transcribed",
    ),
    (
        "ellipsis",
        r#"window.chip_transcribing[0] "Transcription…""#,
        "a meeting's label while it is transcribed",
    ),
    (
        "ellipsis",
        r#"window.export_making[0] "Export en cours…""#,
        "said while a file is written",
    ),
    (
        "ellipsis",
        r#"window.export_making[0] "Exporting…""#,
        "said while a file is written",
    ),
    ("ellipsis", r#"window.choose[0] "Choisir…""#, "opens the system's folder chooser"),
    ("ellipsis", r#"window.choose[0] "Choose…""#, "opens the system's folder chooser"),
    (
        "ellipsis",
        r#"window.keep_other[0] "Autre durée…""#,
        "an entry that opens the field of a duration",
    ),
    (
        "ellipsis",
        r#"window.keep_other[0] "Other duration…""#,
        "an entry that opens the field of a duration",
    ),
    (
        "ellipsis",
        r#"window.record_starting[0] "Démarrage…""#,
        "the record button while the recording starts",
    ),
    (
        "ellipsis",
        r#"window.record_starting[0] "Starting…""#,
        "the record button while the recording starts",
    ),
    (
        "ellipsis",
        r#"window.record_stopping[0] "Arrêt…""#,
        "the record button while the recording stops",
    ),
    (
        "ellipsis",
        r#"window.record_stopping[0] "Stopping…""#,
        "the record button while the recording stops",
    ),
    ("ellipsis", r#"window.send_open[0] "Envoyer…""#, "opens the choice of a channel"),
    ("ellipsis", r#"window.send_open[0] "Send…""#, "opens the choice of a channel"),
    (
        "ellipsis",
        r#"window.send_sending[0] "Envoi vers «\u{a0}{}\u{a0}»…""#,
        "a sending in progress",
    ),
    ("ellipsis", r#"window.send_sending[0] "Sending to “{}”…""#, "a sending in progress"),
    (
        "ellipsis",
        r#"window.speakers_open[0] "Name the speakers…""#,
        "opens the naming of the speakers",
    ),
    (
        "ellipsis",
        r#"window.speakers_open[0] "Nommer les intervenants…""#,
        "opens the naming of the speakers",
    ),
    ("ellipsis", r#"window.testing[0] "Test en cours…""#, "a test in progress"),
    ("ellipsis", r#"window.testing[0] "Testing…""#, "a test in progress"),
];
