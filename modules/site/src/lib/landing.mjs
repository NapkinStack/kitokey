// The landing's words (D114, proposal D validated by the decider on 2026-11-25), in English and in French,
// each with what keeps its promise, as words.mjs asks. A list's entries are tuples in the order the page
// reads them. French takes its narrow no-break spaces here, once (typo below).

import { price } from "./price.mjs";

const raw = {
  title: {
    en: "Kitokey, meeting minutes written on your own computer",
    fr: "Kitokey, des comptes rendus de réunion écrits sur votre ordinateur",
    keeps: "docs/store/listing.md, its description (D103)",
  },
  description: {
    en: "Kitokey records your calls, transcribes them and writes the minutes on your computer. No bot in the meeting, no account, no cloud by default. Free on Linux.",
    fr: "Kitokey enregistre vos appels, les transcrit et en écrit le compte rendu sur votre ordinateur. Sans robot dans la réunion, sans compte, sans cloud par défaut. Gratuit sur Linux.",
    keeps: "docs/store/listing.md (D103); PDR-0001, free on Linux",
  },
  nav: {
    fr: [["fonctions", "Fonctionnalités"], ["confidentialite", "Confidentialité"], ["pour-qui", "Cas d’usage"], ["prix", "Tarifs"], ["faq", "Questions"]],
    en: [["features", "Features"], ["privacy", "Privacy"], ["who", "Use cases"], ["price", "Pricing"], ["faq", "FAQ"]],
    keeps: "the page's own sections; B7 (the audit of 2026-11-29, validated by the decider): the features in, the walkthrough out, the first section under the hero (Linear's, Raycast's and Granola's menus)",
  },
  // Site v7, the hero (validated by the decider on 2026-11-26): PDR-0009's promise, the price, the Store's
  // button, and a drawn scene of the call, the bar and the minutes. French first.
  hero: {
    fr: ["Vos rendez-vous clients ont leur compte rendu.", "Rien ne quitte votre ordinateur.", "Kitokey enregistre l’appel, le transcrit et en écrit le compte rendu, sur votre ordinateur. Il marche avec Zoom, Meet, Teams ou tout autre logiciel d’appel."],
    en: ["Every client call gets its minutes.", "Nothing leaves your computer.", "Kitokey records the call, transcribes it and writes its minutes, on your computer. It works with Zoom, Meet, Teams or any other calling app."],
    keeps: "PDR-0009, the promise; docs/store/listing.md: the minutes written on the computer, any calling app, no bot in the call (D103)",
  },
  // B7 (the audit, bonus 2): what can be checked, said in words, no third party's logo; each its source in keeps.
  proofs: {
    fr: ["Code source public (GPL v3)", "Aucun compte à créer", "8 langues transcrites", "Zoom, Meet, Teams et les autres"],
    en: ["Public source code (GPL v3)", "No account to create", "8 languages transcribed", "Zoom, Meet, Teams and the rest"],
    keeps: "LICENSE (GPL-3.0); PDR-0001 and PDR-0003, no account; the app's « Langue parlée », eight spoken languages offered for a meeting (Windows and Linux; on a Mac, SpeechAnalyzer's French and English); modules/capture, the computer's sound, any calling app (D103)",
  },
  buy: {
    fr: [`Essai gratuit, puis ${price.amount.fr} une fois.`, "Me prévenir de la sortie", "Linux, gratuit"],
    en: [`Free trial, then ${price.amount.en} once.`, "Tell me when it’s out", "Linux, free"],
    keeps: "PDR-0009, decision 3, the price once on macOS and Windows after a free trial, in dollars where it is said in English (price.mjs), « Me prévenir de la sortie » until a store sells it, leading to the release's form (ADR-0021); PDR-0001, free on Linux",
  },
  // D292: the two stores' buttons, each « soon » until its address is set (site.config.mjs, `pages`).
  stores: {
    fr: { windows: "Microsoft Store", mac: "Mac App Store", soon: "bientôt" },
    en: { windows: "Microsoft Store", mac: "Mac App Store", soon: "soon" },
    keeps: "site.config.mjs, `pages`: a store's page only once it is set, « soon » until then (tests/stores.test.mjs); no official badge, theirs for an app that is there",
  },
  assure: {
    fr: ["Sans compte.", "Sans abonnement.", "Aucun robot dans l’appel."],
    en: ["No account.", "No subscription.", "No bot in the call."],
    keeps: "PDR-0001 and PDR-0003, no account and no subscription; modules/capture records the computer's sound, no participant joins the call",
  },
  scene: {
    fr: ["Un appel vidéo en cours. Au-dessus, la barre de Kitokey enregistre depuis 31 minutes. À côté, le compte rendu fini de l’appel, avec ses points saillants et trois actions datées.",
      "Appel vidéo", "Sarah (vous)", "Mar. 17 nov., 14:00", "Confidentielle", "Atelier Lumen, cadrage du projet", "31 min · Sarah · Camille, Hugo et Léa",
      "Écrit sur cet ordinateur. Relisez avant de partager.", "Points saillants",
      "Le devis est validé à 18\u202f400\u202f€. Le lancement est fixé au lundi 7 décembre, avec un premier point d’étape à mi-parcours.", "Actions",
      [["Sarah", "Envoyer le planning", "Vendredi"], ["Camille", "Signer le bon de commande", "Lundi"], ["Hugo", "Ouvrir les accès au site", "3 déc."]]],
    en: ["A video call in progress. Above it, Kitokey’s bar has been recording for 31 minutes. Beside it, the call’s finished minutes, with their highlights and three dated actions.",
      "Video call", "Sarah (you)", "Tue 17 Nov, 2:00 pm", "Confidential", "Atelier Lumen, project kick-off", "31 min · Sarah · Camille, Hugo and Léa",
      "Written on this computer. Read it before you share it.", "Highlights",
      "The quote is approved at €18,400. The launch is set for Monday 7 December, with a first checkpoint halfway.", "Actions",
      [["Sarah", "Send the schedule", "Friday"], ["Camille", "Sign the purchase order", "Monday"], ["Hugo", "Open the site’s access", "3 Dec"]]],
    keeps: "a drawn scene, made-up names and figures: the compact bar as the app draws it (D125's mock-up, PDR-0008's two voices), the meeting page's minutes (D121); the portraits generated, of people who do not exist (2026-11-25)",
  },
  // Site v7, the walkthrough: one drawn scene in six steps, record, confidential, the two voices, the minutes, then (B3)
  // the dates to a calendar and the minutes sent; six static cards on a narrow screen and under reduced motion.
  // Made-up meeting, French first.
  walk: {
    fr: {
      kicker: "Comment ça marche", h: "Vous écoutez votre client. Kitokey prend les notes.", steps: "Les six étapes",
      tabs: [["Enregistrer", "Un clic au début de l’appel. Une petite barre reste à l’écran, rien n’apparaît chez votre client."],
        ["Confidentielle", "Un geste sur le cadenas, pendant ou après l’appel. La réunion n’est alors jamais confiée à une IA en ligne."],
        ["Les deux voix se transcrivent", "Votre micro et le son de l’appel restent séparés. Chaque réplique a son heure."],
        ["Le compte rendu s’écrit", "Quand vous arrêtez l’enregistrement, si un moteur de rédaction est prêt, sur votre ordinateur : les points saillants, les actions, qui s’en charge et pour quand."],
        ["Les dates dans votre agenda", "Les échéances dites pendant l’appel vont dans Google Agenda ou dans un fichier .ics, quand vous le choisissez."],
        ["Le compte rendu envoyé", "Vers Slack ou Discord, quand vous le décidez. Une réunion confidentielle demande votre confirmation."]],
      cards: ["Un clic au début de l’appel. Une petite barre reste à l’écran, rien n’apparaît chez votre client.",
        "Un geste, pendant ou après l’appel. La réunion n’est alors jamais confiée à une IA en ligne.",
        "Votre voix et celle de l’appel restent séparées. Chaque réplique a son heure, et vous nommez chaque côté.",
        "Il s’écrit quand vous arrêtez l’enregistrement, dès qu’un moteur de rédaction est prêt : les points saillants, les actions, qui s’en charge et pour quand.",
        "Les échéances dites pendant l’appel vont dans Google Agenda ou dans un fichier .ics, quand vous le choisissez.",
        "Vers Slack ou Discord, quand vous le décidez. Une réunion confidentielle demande votre confirmation."],
      cloud: ["IA en ligne", "Jamais pour cette réunion"],
      lanes: [["Vous", "votre micro"], ["Les autres", "le son de l’appel"]], note: "Rien à installer dans Zoom, Meet ou Teams.",
      banner: "Cette réunion est confidentielle. Aucune IA en ligne ne la lit, et le partage demande votre confirmation.",
      // Steps 5 and 6 in the app's words (modules/shell, words.rs: dates_*, send_*), a made-up destination.
      dates: { title: "Dates mentionnées", rows: [["Planning détaillé", "Ven. 20 nov."], ["Lancement", "Lun. 7 déc."]], google: "Ouvrir dans Google Agenda", ics: "Enregistrer un fichier d’agenda (.ics)", saved: "Enregistré dans Téléchargements." },
      send: { to: "Envoyer à « Projet Lumen »", via: "Slack", ask: "Cette réunion est confidentielle : son compte rendu va quitter cet ordinateur pour « Projet Lumen ».", cancel: "Annuler", confirm: "Envoyer", done: "Envoyé à « Projet Lumen » à 14:32." },
      share: "Partager", tabsPage: ["Compte rendu", "Transcription"], meta: "31 min · Sarah · Camille, Hugo et Léa · Écrit sur cet ordinateur",
      lines: [["00:03", 0, "On reprend le devis ligne par ligne."], ["00:09", 1, "La formation peut passer à deux jours."],
        ["00:16", 0, "Alors on reste à 18\u202f400\u202f€ pour l’ensemble ?"], ["00:21", 1, "D’accord, et on lance le lundi 7 décembre."]],
      writing: ["Rédaction du compte rendu", "sur cet ordinateur"],
      text: "Le devis est validé à 18\u202f400\u202f€. Le lancement est fixé au lundi 7 décembre.",
      mini: ["Devis validé. Lancement le 7 décembre.", [["Sarah", "Planning détaillé", "Vendredi"], ["Camille", "Bon de commande", "Lundi"]]],
    },
    en: {
      kicker: "How it works", h: "You listen to your client. Kitokey takes the notes.", steps: "The six steps",
      tabs: [["Record", "One click as the call starts. A small bar stays on screen, and nothing shows on your client’s side."],
        ["Confidential", "One gesture on the lock, during or after the call. The meeting is then never given to an online AI."],
        ["Both voices are transcribed", "Your microphone and the call’s sound stay apart. Each line has its time."],
        ["The minutes are written", "When you stop recording, if a writing engine is ready, on your computer: the highlights, the actions, who takes them and by when."],
        ["Dates in your calendar", "Deadlines said during the call go to Google Calendar or into an .ics file, when you choose."],
        ["The minutes sent", "To Slack or Discord, when you decide. A confidential meeting asks for your confirmation."]],
      cards: ["One click as the call starts. A small bar stays on screen, and nothing shows on your client’s side.",
        "One gesture, during or after the call. The meeting is then never given to an online AI.",
        "Your voice and the call’s stay apart. Each line has its time, and you name each side.",
        "They are written when you stop recording, as soon as a writing engine is ready: the highlights, the actions, who takes them and by when.",
        "Deadlines said during the call go to Google Calendar or into an .ics file, when you choose.",
        "To Slack or Discord, when you decide. A confidential meeting asks for your confirmation."],
      cloud: ["Online AI", "Never for this meeting"],
      lanes: [["You", "your microphone"], ["Others", "the call’s sound"]], note: "Nothing to install in Zoom, Meet or Teams.",
      banner: "This meeting is confidential. No online AI reads it, and sharing it asks for your confirmation.",
      dates: { title: "Dates mentioned", rows: [["Detailed schedule", "Fri 20 Nov"], ["Launch", "Mon 7 Dec"]], google: "Open in Google Calendar", ics: "Save as a calendar file (.ics)", saved: "Saved in Downloads." },
      send: { to: "Send to “Projet Lumen”", via: "Slack", ask: "This meeting is confidential: its summary will leave this computer for “Projet Lumen”.", cancel: "Cancel", confirm: "Send", done: "Sent to “Projet Lumen” at 14:32." },
      share: "Share", tabsPage: ["Minutes", "Transcript"], meta: "31 min · Sarah · Camille, Hugo and Léa · Written on this computer",
      lines: [["00:03", 0, "Let’s go through the quote line by line."], ["00:09", 1, "The training can go down to two days."],
        ["00:16", 0, "So we stay at €18,400 for the whole?"], ["00:21", 1, "Agreed, and we start on Monday 7 December."]],
      writing: ["Writing the minutes", "on this computer"],
      text: "The quote is approved at €18,400. The launch is set for Monday 7 December.",
      mini: ["Quote approved. Launch on 7 December.", [["Sarah", "Detailed schedule", "Friday"], ["Camille", "Purchase order", "Monday"]]],
    },
    keeps: "a drawn scene, made-up meeting: modules/capture records the microphone and the call's sound apart, no bot (D103); the bar's lock makes a meeting confidential, never given to an online AI (D110, D118), its send confirmed each time (D119); each line timed, each side named (#1205); the minutes written after the recording, on the computer (#1276), highlights and dated actions (minutes/v5); the dates mentioned to Google Calendar or an .ics file (the shell's « Dates mentionnées »); the minutes sent to Slack or Discord, a confidential meeting's asked first (D110, the shell's « Envoyer… »)",
  },
  // Site v7, what stays and what leaves, who it is for, and what is ready after the call. Each claim with what
  // holds it in « keeps »; nothing main does not hold (D291). French first.
  sovereign: {
    fr: {
      kicker: "Confidentialité", h: "Privé dès la conception.", stay: "Vous restez souverain.", lead: "Pas de compte. Ce qui reste de vos réunions sur votre ordinateur, et ce qui n’en sort que si vous le décidez. Aucune de vos réunions ne passe par nous, ce qui simplifie vos obligations RGPD.",
      here: ["Toujours sur votre ordinateur", "Dans le dossier de votre choix.", "Sur votre ordinateur"],
      stays: [["mic", "L’audio de l’appel", "Votre micro et le son de l’appel, en deux pistes."], ["file", "La transcription", "Écrite par un moteur d’écoute installé chez vous."], ["sparkles", "Le compte rendu", "Rédigé sur cet ordinateur, par défaut."]],
      leaves: ["Seulement si vous le choisissez", "Rien de ceci n’est activé au départ.", "Désactivé"],
      chosen: [["file", "Un service en ligne, si vous le choisissez", "Avec votre clé, pour aller plus vite. Il reçoit le texte pour rédiger, ou le son pour transcrire, selon ce que vous lui confiez."], ["share", "Un compte rendu que vous envoyez", "Vers Slack ou Discord, d’un geste, quand vous le décidez."]],
      proof: [["lock", "Confidentielle en un geste"], ["download", "Moteurs téléchargés une fois"], ["code", "Vérifiable, code ouvert"], ["eyeoff", "Vos réunions jamais lues par nous"]],
      shot: "La page d’une réunion dans Kitokey : « Atelier Lumen, cadrage du projet », mar. 17 nov., son compte rendu et ses actions datées.",
    },
    en: {
      kicker: "Privacy", h: "Private by design.", stay: "You stay in control.", lead: "No account. What stays on your computer from your meetings, and what leaves it only if you decide so. None of your meetings goes through us, which keeps your GDPR obligations simpler.",
      here: ["Always on your computer", "In the folder you choose.", "On your computer"],
      stays: [["mic", "The call’s audio", "Your microphone and the call’s sound, in two tracks."], ["file", "The transcript", "Written by a listening engine installed on your computer."], ["sparkles", "The minutes", "Written on this computer, by default."]],
      leaves: ["Only if you choose", "None of this is on at first.", "Off"],
      chosen: [["file", "An online service, if you choose one", "With your key, to go faster. It receives the text to write, or the sound to transcribe, as you entrust it."], ["share", "Minutes you send", "To Slack or Discord, in one gesture, when you decide."]],
      proof: [["lock", "Confidential in one click"], ["download", "Engines downloaded once"], ["code", "Verifiable, open source"], ["eyeoff", "Your meetings never read by us"]],
      shot: "A meeting’s page in Kitokey: “Atelier Lumen, project kick-off”, Tue 17 Nov, its minutes and their dated actions.",
    },
    keeps: "PDR-0001 and PDR-0003, no account, no meeting through us; session-audio, two tracks (modules/capture); the transcription engine (D40) and the summary's « Auto », on this computer by default (D122); D96 and D110, an online service only with the user's key and choice; D116, a send on a gesture; D60 and D118, a confidential meeting never online; registry/models.json, the engines downloaded once; LICENSE, GPL v3; docs/privacy.md, a meeting goes only to a service or a channel the person set up, never to us: « Vos réunions jamais lues par nous » (D290); D119, a meeting made confidential by its one switch: « en un geste ». The capture: the app's own page, shot by a run of modules/shell's end-to-end tests on the hero's made-up « Atelier Lumen », in each theme (B7.1b)",
  },
  who: {
    fr: {
      kicker: "Cas d’usage", h: "Un assistant taillé pour votre métier.",
      cases: [["client", "Conseil, avocats, experts-comptables, coachs", "Le rendez-vous client", "Vous écoutez votre client au lieu de prendre des notes. Le compte rendu est prêt à relire et à lui remettre.", ["Atelier Lumen, cadrage du projet", "Mar. 17 nov. · 31 min", true]],
        ["hire", "Ressources humaines, managers", "L’entretien de recrutement", "Vous restez attentif au candidat. Ses réponses sont notées, et vous comparez les entretiens sur pièces.", ["Entretien, cheffe de projet", "Mer. 11 nov. · 40 min", true]],
        ["inside", "Direction, finance", "La réunion interne sensible", "Budget, organisation, situation d’une personne. Les décisions et les actions sont notées sans passer par un service en ligne.", ["Comité budget, T1", "Jeu. 19 nov. · 45 min", true]]],
    },
    en: {
      kicker: "Use cases", h: "An assistant made for your line of work.",
      cases: [["client", "Consultants, lawyers, accountants, coaches", "The client meeting", "You listen to your client instead of taking notes. The minutes are ready to read over and hand over.", ["Atelier Lumen, project kick-off", "Tue 17 Nov · 31 min", true]],
        ["hire", "HR, managers", "The job interview", "You stay with the candidate. Their answers are noted, and you compare interviews on the record.", ["Interview, project manager", "Wed 11 Nov · 40 min", true]],
        ["inside", "Leadership, finance", "The sensitive internal meeting", "Budget, organisation, a person’s situation. Decisions and actions are noted without going through an online service.", ["Budget committee, Q1", "Thu 19 Nov · 45 min", true]]],
    },
    keeps: "PDR-0009, the professionals whose client calls are confidential; made-up meetings; the summary's highlights and dated actions (minutes/v5); a confidential meeting, its lock (D110)",
  },
  ready: {
    fr: {
      kicker: "Fonctionnalités", h: "Votre assistant de réunion, au quotidien.", lead: "Le compte rendu ne reste pas dans un tiroir : il part où vous travaillez.",
      feats: [["share", "Partager d’un geste", "Vers Slack, Discord ou un webhook, quand vous le décidez : un compte rendu ne part jamais tout seul."],
        ["calendar", "Les dates dans votre agenda", "Les échéances dites pendant l’appel vont dans Google Agenda ou dans un fichier .ics."],
        ["headphones", "Réécouter un passage", "Un chiffre à vérifier ? Cliquez la phrase et vous entendez ce moment précis de l’appel."],
        ["folder", "Un fichier dans votre dossier", "Un dossier choisi dans les Réglages reçoit chaque compte rendu en Markdown, sauf les confidentiels."],
        ["voices", "Qui a dit quoi", "Kitokey distingue les voix de l’appel, « Voix 1 », « Voix 2 », et vous donnez un nom à chacune."],
        ["file", "Exporter en PDF", "Un PDF accessible, prêt à joindre au dossier du client, depuis le bouton Partager."],
        ["search", "Chercher dans ce qui a été dit", "Un seul mot suffit pour retrouver la réunion et le passage où il a été prononcé."],
        ["format", "Personnaliser le format de vos comptes rendus", "Six formats prêts, ou le vôtre, rubrique par rubrique. Changez-en en refaisant le compte rendu."]],
    },
    en: {
      kicker: "Features", h: "Your everyday meeting assistant.", lead: "The minutes don’t sit in a drawer: they go where you work.",
      feats: [["share", "Share in one gesture", "To Slack, Discord or a webhook, when you decide: a summary never leaves on its own."],
        ["calendar", "Dates in your calendar", "Deadlines said during the call go to Google Calendar or into an .ics file you keep."],
        ["headphones", "Hear a passage again", "A figure to check? Click the line and you hear that very moment of the call again."],
        ["folder", "A file in your folder", "With a folder chosen in Settings, each summary is saved there in Markdown, except confidential ones."],
        ["voices", "Who said what", "Kitokey tells the call’s voices apart, “Voice 1”, “Voice 2”, and you give each one a name."],
        ["file", "Export to PDF", "An accessible PDF, ready to attach to the client’s file, right from the Share button."],
        ["search", "Search what was said", "A single word finds the meeting again, and the very passage where it was said aloud."],
        ["format", "Customize your minutes’ format", "Six formats ready, or your own, section by section. Pick another when you redo the minutes."]],
    },
    keeps: "on main: D116 the send, D113 the dates and .ics (RFC 5545), D26 a line played, D109 every summary written to a folder in Markdown, never a confidential meeting's (D60, e2e CF), D200 and D255, the voices of the call told apart and named; D121 the PDF from the window, D127 the search, D129 and D130 the formats, six given and the person's own, one to six sections: Settings' default, another when the minutes are made again (modules/shell, formats.rs, redo.js). Importing a file is not planned: not said",
  },
  price: {
    fr: {
      kicker: "Tarifs", h: "Essayez avant de payer.",
      // B7.3 (the audit, point 6): « no subscription » on the price's line, the band of what both include gone.
      main: ["Windows et macOS", price.amount.fr, "une fois, sans abonnement", "Les mises à jour de la version 1 comprises.", "L’essai gratuit", [["14 jours", "d’essai"], ["et 10 réunions", "sous Windows"], ["Sans compte", "rien à créer"]],
        "Après l’essai, vos réunions restent lisibles."],
      launch: price.next && `Ce prix vaut jusqu’au ${price.until.fr} inclus. Ensuite\u00a0:\u00a0${price.next.fr}.`,
      country: "Prix en France. Le store affiche celui de votre pays.",
      linux: ["Linux", "Gratuit", "Le même Kitokey, sans essai ni paiement.", "Les distributions", [["Fedora", "depuis un dépôt"], ["Ubuntu", "depuis un dépôt"], ["Debian", "depuis le code source"]],
        "Son code source est public, sous GPL v3.", "Installer sur Linux"],
    },
    en: {
      kicker: "Pricing", h: "Try before you pay.",
      main: ["Windows and macOS", price.amount.en, "once, no subscription", "Updates of version 1 included.", "The free trial", [["14 days", "of trial"], ["and 10 meetings", "on Windows"], ["No account", "nothing to create"]],
        "After the trial, your meetings stay readable."],
      launch: price.next && `This price applies up to and including ${price.until.en}. After that:\u00a0${price.next.en}.`,
      country: "Price in the United States. The store shows your country’s.",
      linux: ["Linux", "Free", "The same Kitokey, with no trial and no payment.", "The distributions", [["Fedora", "from a repository"], ["Ubuntu", "from a repository"], ["Debian", "from the source code"]],
        "Its source code is public, under GPL v3.", "Install on Linux"],
    },
    keeps: "PDR-0009, decision 3, the price once on Windows and macOS after a free trial, France's in euros and the United States' in dollars, each other country's in its store, the launch's last day once it is set (price.mjs); PDR-0005, the trial on Windows, 14 days and 10 meetings, whichever comes last (modules/shell, trial.rs); PDR-0010, on a Mac 14 days (licence.rs); no account, minor versions included, the meetings readable after it; PDR-0001, free on Linux; README.md, Fedora from Copr, Ubuntu 24.04 from its PPA, Debian 13 built from the source; LICENSE, GPL v3",
  },
  need: {
    fr: ["Configuration requise : un ordinateur récent avec 8 Go de mémoire.", "Voir le détail"],
    en: ["Requirements: a recent computer with 8 GB of memory.", "See details"],
    keeps: "README.md, « What a computer needs »: the least memory its table names",
  },
  faq: {
    fr: ["Questions", "Ce qu’on nous demande avant d’essayer.", [
      ["Mon client voit-il quelque chose\u202f?", ["Non. Aucun robot ne rejoint l’appel et rien ne s’affiche chez lui. Kitokey enregistre le son de votre ordinateur, votre micro d’un côté, l’appel de l’autre.", "C’est à vous d’annoncer l’enregistrement et d’obtenir son accord. Kitokey vous le rappelle à chaque début d’enregistrement, sauf si vous coupez ce rappel."]],
      ["Est-ce compatible avec mon secret professionnel\u202f?", ["Voici ce que fait Kitokey, pour que vous en jugiez. L’audio, la transcription et le compte rendu sont écrits sur votre ordinateur, dans un dossier que vous choisissez. Aucune réunion ne passe par nous, et aucun compte n’est demandé. Un moteur en ligne n’est utilisé que si vous le choisissez, et jamais pour une réunion confidentielle.", "Ce que votre profession exige, votre ordre ou votre barreau est seul à le dire. Kitokey ne remplace pas leur avis."]],
      ["Où sont mes réunions, et comment les supprimer\u202f?", ["Dans un dossier que vous choisissez, sur votre ordinateur\u00a0: l’audio, la transcription et le compte rendu de chaque réunion. Supprimer une réunion la place dans la corbeille de votre ordinateur, d’où vous pouvez la restaurer."]],
      ["Faut-il installer quelque chose dans Zoom, Meet ou Teams\u202f?", ["Non. Kitokey écoute le son de l’ordinateur, il marche donc avec tout logiciel d’appel, et avec un appel téléphonique passé depuis l’ordinateur."]],
      ["Kitokey reconnaît-il chaque participant\u202f?", ["Il sépare votre micro (Vous) du son de l’appel (Les autres). Après l’appel, il vous demande combien de personnes vous parlaient, puis distingue leurs voix\u00a0: «\u00a0Voix 1\u00a0», «\u00a0Voix 2\u00a0».", "Vous donnez un nom à chacune. Quand un nom est dit pendant l’appel, Kitokey peut vous le proposer, avec la phrase où il l’a trouvé."]],
      ["Le compte rendu peut-il se tromper\u202f?", ["Oui. Il est écrit par une IA, et Kitokey le rappelle en tête de chaque compte rendu. Relisez-le avant de le remettre. La transcription se corrige ligne par ligne, et chaque phrase se réécoute. Vous pouvez aussi refaire un compte rendu\u00a0: le précédent est gardé."]],
      ["Combien de temps faut-il pour le compte rendu\u202f?", ["Cela dépend de votre ordinateur et de la durée de l’appel, puisque le travail se fait chez vous et pas sur un serveur. Comptez quelques minutes plutôt que quelques secondes. Il démarre tout seul quand vous arrêtez l’enregistrement, dès qu’un moteur de rédaction est prêt. Si la réunion est trop longue pour la mémoire de votre ordinateur, il attend votre accord."]],
      ["Que se passe-t-il à la fin de l’essai\u202f?", ["Sous Windows, l’essai dure 14 jours et 10 réunions, au plus long des deux. Sur Mac, il dure 14 jours. Ensuite, Kitokey vous propose d’acheter avant tout nouvel enregistrement. Les réunions déjà faites restent à vous\u00a0: vous les lisez et les réécoutez, que vous achetiez ou non."]],
      ["Quelles langues sont transcrites\u202f?", ["Kitokey détecte la langue parlée, ou vous la choisissez pour une réunion parmi huit\u00a0: le français, l’anglais, l’allemand, l’espagnol, l’italien, le portugais, le néerlandais et l’arabe."]],
      ["Quel ordinateur faut-il\u202f?", ["Un ordinateur récent avec 8 Go de mémoire, ou avec moins de mémoire si vous choisissez un service en ligne : <a href=\"#besoins\">la configuration requise</a> donne le détail."]]]],
    en: ["Questions", "What people ask us before they try.", [
      ["Does my client see anything?", ["No. No bot joins the call and nothing shows on their side. Kitokey records your computer’s sound, your microphone on one side, the call on the other.", "It is up to you to tell them you are recording and to get their agreement. Kitokey reminds you each time a recording starts, unless you turn this reminder off."]],
      ["Does it fit my professional secrecy?", ["Here is what Kitokey does, so that you can judge. The audio, the transcript and the minutes are written on your computer, in a folder you choose. None of your meetings goes through us, and no account is asked for. An online engine is used only if you choose one, and never for a confidential meeting.", "What your profession requires, only your order or your bar can say. Kitokey does not replace their advice."]],
      ["Where are my meetings, and how do I delete them?", ["In a folder you choose, on your computer: the audio, the transcript and the minutes of each meeting. Deleting a meeting moves it to your computer’s trash, from where you can restore it."]],
      ["Do I need to install anything in Zoom, Meet or Teams?", ["No. Kitokey listens to the computer’s sound, so it works with any calling app, and with a phone call made from the computer."]],
      ["Does Kitokey recognise each participant?", ["It separates your microphone (You) from the call’s sound (Others). After the call, it asks how many people were talking to you, then tells their voices apart: “Voice 1”, “Voice 2”.", "You give each one a name. When a name is said during the call, Kitokey can suggest it, with the sentence it found it in."]],
      ["Can the minutes be wrong?", ["Yes. They are written by an AI, and Kitokey says so at the top of each one. Read them over before you hand them over. The transcript can be corrected line by line, and each line played again. You can also have the minutes written again: the previous ones are kept."]],
      ["How long do the minutes take?", ["It depends on your computer and the length of the call, since the work is done on your computer and not on a server. Count a few minutes rather than a few seconds. They start on their own when you stop recording, as soon as a writing engine is ready. If the meeting is too long for your computer’s memory, they wait for your go-ahead."]],
      ["What happens when the trial ends?", ["On Windows, the trial lasts 14 days and 10 meetings, whichever lasts longer. On a Mac, it lasts 14 days. Then Kitokey offers to buy before any new recording. The meetings already made stay yours: you read them and play them again, whether you buy or not."]],
      ["Which languages are transcribed?", ["Kitokey detects the language spoken, or you choose it for a meeting among eight: French, English, German, Spanish, Italian, Portuguese, Dutch and Arabic."]],
      ["What computer do I need?", ["A recent computer with 8 GB of memory, or with less memory if you choose an online service: <a href=\"#needs\">the requirements</a> give the details."]]]],
    keeps: "capture: the computer's sound, two sides, no bot (D103); the reminder, on by default, which Settings can turn off (settings.rs, reminder); PDR-0001 and PDR-0003, no account and no meeting through us; D60 and D118, a confidential meeting never online; the trash (D113); the voices told apart after the number of people is given, a name proposed with its sentence (D200, D255); minutes/v5's AI line; the previous minutes kept (D113); the transcript corrected (ADR-0014) and a line played (D26); the minutes started once the recording is stopped (#1276), held back when the meeting is too large for the memory (llm.rs, held_back); PDR-0005 and PDR-0010, each system's trial, and the meetings kept readable; spoken.rs, the eight languages offered; README.md, « What a computer needs », for the last",
  },
  final: {
    fr: ["Essayez-le sur votre prochain rendez-vous client.", `Installez-le avant l’appel, cliquez sur Enregistrer, arrêtez quand vous raccrochez : Kitokey écrit le compte rendu. Sous Windows et sur Mac : essai gratuit, puis ${price.amount.fr} une fois. Gratuit sous Linux.`],
    en: ["Try it on your next client call.", `Install it before the call, click Record, stop when you hang up: Kitokey writes the minutes. On Windows and the Mac: free trial, then ${price.amount.en} once. Free on Linux.`],
    keeps: "the app's record button; PDR-0009, the price after a free trial, said of the systems it is asked on; PDR-0001, free on Linux",
  },
  install: {
    en: ["Install", "Install Kitokey on Linux.", "Pick your distribution, open a terminal and paste the commands.", "Copy", "Distribution", "Copied", "Select and copy", "Copy the commands"],
    fr: ["Installer", "Installez Kitokey sur Linux.", "Choisissez votre distribution, ouvrez un terminal et collez les commandes.", "Copier", "Distribution", "Copié", "Sélectionnez et copiez", "Copier les commandes"],
    keeps: "README.md, « Install it », the commands below",
  },
  channelNotes: {
    en: { fedora: "Package published on Copr, the <a href=\"https://fedoraproject.org/\">Fedora® Project</a>’s build service.",
      debian: "First install git and podman with <code>sudo apt install git podman</code>, then <a href=\"https://docs.astral.sh/uv/getting-started/installation/\">uv, from its own site</a>: Debian 13 does not have it." },
    fr: { fedora: "Paquet publié sur Copr, le service de construction du <a href=\"https://fedoraproject.org/\">projet Fedora®</a>.",
      debian: "Installez d’abord git et podman avec <code>sudo apt install git podman</code>, puis <a href=\"https://docs.astral.sh/uv/getting-started/installation/\">uv, depuis son site</a> : Debian 13 ne l’a pas." },
    keeps: "README.md, Fedora from Copr; Fedora's trademark guidelines, Business websites: a prominent link to the Fedora Project's website where the logo cannot be one (in a tab), « Fedora® » at its first mention; the decider, 2026-12-28: Debian's note, what its commands need first (README.md, « On Debian 13 »; uv is in no repository of Debian 13, packages of 2026-12-28); none for Ubuntu",
  },
  // The systems Kitokey runs on, one line each, in the requirements' fold.
  systems: {
    fr: [["Windows", "Windows 10 (version 2004) ou Windows 11, processeur Intel ou AMD récent"], ["Mac", "puce Apple, macOS 14.6 ou plus récent"], ["Linux", "Fedora 43 à 45, Ubuntu 24.04 ou Debian 13, processeur Intel ou AMD récent"]],
    en: [["Windows", "Windows 10 (version 2004) or Windows 11, a recent Intel or AMD processor"], ["Mac", "Apple silicon, macOS 14.6 or later"], ["Linux", "Fedora 43 to 45, Ubuntu 24.04 or Debian 13, a recent Intel or AMD processor"]],
    keeps: "modules/install: the Windows package's least version (10.0.19041), the Mac's (14.6, Apple silicon); README.md, « Install it », the distributions; D27, the engine built for x86-64 with AVX2 on Windows and Linux",
  },
  hardware: {
    fr: [["chip", "Tout sur votre ordinateur", "Le choix par défaut.", ["Un ordinateur récent avec 8 Go de mémoire ; 12 Go ou plus si vos réunions sont longues", "Kitokey vous conseille ce qui convient à votre ordinateur", "De 4 à 16 Go de place libre, selon votre ordinateur", "Une heure d’enregistrement prend environ 2 Go, puis dix fois moins une fois l’appel terminé"]],
      ["cloud", "Avec un service en ligne", "Tout ordinateur pris en charge convient.", ["Vous choisissez le service et vous y avez un compte", "Souvent payant, facturé par ce service et pas par Kitokey", "Une heure d’enregistrement prend environ 2 Go, puis dix fois moins une fois l’appel terminé"]]],
    en: [["chip", "Everything on your computer", "The default choice.", ["A recent computer with 8 GB of memory; 12 GB or more if your meetings run long", "Kitokey suggests what suits your computer", "4 to 16 GB of free space, depending on your computer", "An hour of recording takes about 2 GB, then ten times less once the call is over"]],
      ["cloud", "With an online service", "Any supported computer will do.", ["You choose the service and have an account with it", "Often paid, billed by that service, not by Kitokey", "An hour of recording takes about 2 GB, then ten times less once the call is over"]]],
    keeps: "README.md, « What a computer needs »: its table's least memory, 8 GB, where long meetings are slow, and 12 GB from the next line; its free disk, 3.4 to 15.3 GB, rounded up; about 2 GB an hour recorded, then about 0.2 GB. The technical words stay there (the decider, 2026-12-25). ADR-0020 and ADR-0025, the minutes written by Kitokey's own engine, no Ollama to install; ADR-0013, a service the user names, its cost the user's",
  },
};

// French spacing: U+202F before ; ! ? and inside « », U+00A0 before a colon (never in a link or markup).
function typo(v) {
  if (typeof v === "string") {
    const t = v.replace(/ ([;!?])/g, " $1").replace(/« /g, "« ").replace(/ »/g, " »");
    return /<|:\/\//.test(t) ? t : t.replace(/ :/g, " :");
  }
  if (Array.isArray(v)) return v.map(typo);
  if (v && typeof v === "object") return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, typo(x)]));
  return v;
}

export const landing = Object.fromEntries(Object.entries(raw).map(([k, w]) => [k, { ...w, fr: typo(w.fr) }]));
// The install's commands, as README.md gives them: Fedora from Copr (D78, published 2026-11-18); Ubuntu from its PPA;
// Debian 13 takes Ubuntu's package, built from the source (README.md, « Install it »).
export const channels = [
  ["fedora", "Fedora", "sudo dnf copr enable @napkinstack/kitokey\nsudo dnf install kitokey"],
  ["ubuntu", "Ubuntu 24.04", "sudo add-apt-repository ppa:napkinstack/kitokey\nsudo apt install kitokey"],
  ["debian", "Debian 13", "git clone https://github.com/NapkinStack/kitokey && cd kitokey\nbash .nstack/install-engine.sh\nKITOKEY_TARGET=ubuntu-24.04 nstack release\nsudo apt install ./dist/install/kitokey_*_amd64.deb"],
];
