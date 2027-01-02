# Kitokey — the private audience's test, before the public release

The first submission goes to a **private audience** in the Store: the decider and the three users. The
coordinator decided on 2026-11-21 that Kitokey becomes public only once this test has passed on at least one
Windows PC (D103, [the listing](listing.md#partner-center--the-submissions-other-fields)). It holds what no
automated test holds:

- the computer's sound recorded on Windows during a real call: the listing's first promise (#482);
- the install from the real Store;
- the licence and the trial that the Store answers.

```mermaid
flowchart LR
    I["Installed<br/>from the Store"]:::step --> F["First start:<br/>speech model on a click"]:::step
    F --> C["A real call,<br/>5 min or more"]:::step --> T{"Both tracks<br/>heard?"}:::ask
    T -->|yes, on one PC at least| P["Public"]:::ok
    T -->|no| S["Stop: the listing's<br/>first promise is not held"]:::stop
    classDef step fill:#1e3a8a,color:#fff
    classDef ask fill:#374151,color:#fff
    classDef ok fill:#065f46,color:#fff
    classDef stop fill:#7c2d12,color:#fff
```

**Legend**: blue is a step of the test; grey is the question that decides; green is public visibility; red is a stop.

The steps are written in French, the testers' language. The words in « » are Kitokey's, exactly as they appear; those of
Windows are in **bold**. The answers go to [#482](https://github.com/NapkinStack/kitokey/issues/482) and nowhere else.

## From the private audience to the public

1. A **first submission**, its audience private: the named testers alone find Kitokey, by the link Partner
   Center gives for them or by a search in the Microsoft Store app; no search on the web shows it.
2. **Their call**, the test below. It decides.
3. A **second submission**, its audience public. It cannot be undone: once public, « you can't choose **Private audience** in
   a later submission » ([Microsoft's page](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/visibility-options),
   of 2026-08-28, read on 2026-12-27).

The same page says that testers « will have to pay that price » when the app is not free; it does not say whether the free
trial is theirs too. Step 1 asks them to take the trial, and to stop if the Store offers the purchase alone.

---

## Le test, pour la personne qui le fait

**Il vous faut** :
- un PC sous Windows 11 ou Windows 10 (version 2004 ou plus récente), en x64 ;
- Windows réglé sur un pays où Kitokey est proposé, la France par exemple : **Paramètres**, **Heure et langue**,
  **Langue et région**, **Pays ou région** ;
- le compte Microsoft *personnel* dont vous avez donné l'adresse : un compte professionnel ou scolaire ne peut pas
  installer Kitokey ainsi ; et un compte GitHub pour répondre ;
- un vrai appel d'au moins cinq minutes avec au moins une autre personne (Teams, Meet, Zoom…, dans son
  application ou dans un navigateur), sans rien de confidentiel.

Comptez trente minutes, plus l'appel et le téléchargement des moteurs. Pour chaque étape, notez **oui** ou **non**, et ce
qui vous a surpris.

1. **Installer depuis le Store.** Ouvrez le lien qu'on vous a envoyé, connecté avec ce compte personnel. Avec ce
   compte, une recherche dans l'application Microsoft Store trouve aussi Kitokey ; une recherche sur le web, non. Prenez
   l'essai gratuit. Si le Store ne propose que l'achat, n'achetez pas et
   écrivez-le. Si le bouton **Obtenir** est grisé, le pays réglé dans Windows n'est pas de ceux où Kitokey est proposé :
   changez-le comme dit plus haut, fermez le Store et rouvrez le lien. Attendu : aucun avertissement de Windows.
2. **Le premier démarrage.** Lancez Kitokey depuis le menu Démarrer. Attendu : « Vos réunions restent sur cet
   ordinateur. », et rien n'est téléchargé avant votre clic sur le bouton qui commence par **Télécharger** et dit une
   taille. Cliquez dessus, puis continuez.
3. **Le son.** À « Vérifions le son. », dites quelques mots, puis jouez le son de test. Attendu : « Entendu » sur les deux
   lignes. Notez si Windows vous a demandé l'accès au micro. S'il est refusé : **Paramètres**, **Confidentialité et
   sécurité**, **Microphone**, et permettez-le aux applications de bureau.
4. **Les réglages.** Ouvrez « Réglages ». Attendu : sous « Essai gratuit », il reste 14 jours et 10 réunions. Dans l'onglet
   « Général », activez « Lancer Kitokey à l'ouverture de session » ; puis ouvrez « Avancé » et activez « Mode
   développeur » : l'étape 10 en a besoin.
5. **Le vrai appel.** Prévenez les autres, puis cliquez sur « Enregistrer ». Parlez, laissez parler les autres, et cliquez
   sur « Arrêter l'enregistrement » à la fin.
6. **Les deux côtés, l'étape qui décide.** Ouvrez la réunion, onglet « Transcription ». Écoutez une ligne « Vous » au
   début, au milieu et à la fin : entendez-vous votre voix ? Faites de même avec une ligne des autres. Notez pour chacun :
   la voix, le silence, ou rien à écouter.
7. **La transcription et le compte rendu.** La page dit-elle que la transcription a été faite « sur la carte graphique » ?
   Attendu : le compte rendu s'écrit ensuite, sans rien installer d'autre. Notez les deux durées. Est-il juste ? Répondez
   sans citer la réunion.
8. **Une date dans l'agenda.** Si la réunion a dit une date : sur sa page, cliquez sur « Agenda », cochez une date, puis
   cliquez sur « Ouvrir 1 date dans Google Agenda » ou sur « Fichier d'agenda (.ics) ». Attendu : la date est au bon jour dans votre agenda.
9. **Un envoi, si vous avez un Slack ou un Discord à vous.** Dans « Réglages », onglet « Partage », cliquez sur « Ajouter une
   destination ». Choisissez le type « Slack » ou « Discord », donnez un nom, collez l'adresse du webhook d'un canal, puis
   cliquez sur « Ajouter ». Sur la page de la réunion, ouvrez « Partager » et choisissez
   l'envoi vers ce canal. Attendu : Kitokey dit ce qui part avant d'envoyer, et le compte rendu arrive dans le canal.
10. **Le diagnostic.** Sur la page de la réunion, ouvrez « Plus d'actions », puis « Copier un diagnostic ». Il ne contient
    aucun mot de la réunion.
11. **L'ouverture de session.** Fermez votre session Windows, puis rouvrez-la. Attendu : l'icône de Kitokey est près de
    l'horloge, et aucune fenêtre ne s'ouvre.

**Répondez en commentaire de [#482](https://github.com/NapkinStack/kitokey/issues/482)**, qui est public : le modèle du PC,
sa carte graphique et la version de Windows (touche Windows, tapez **winver**), la version de Kitokey, l'application de
l'appel, vos réponses étape par étape, et le diagnostic.

**Jamais** le son de la réunion, ni ses mots, ni une capture où on les lit.

---

## Reading the answers (the coordinator)

| Answer | Then |
|---|---|
| Step 6: both voices heard at the start, middle and end, on at least one PC | The listing's first promise is held on Windows. Visibility goes **public**, and « What holds each promise » cites this test, the PC and the date |
| Step 6: one track silent, or missing | **Stop**: Kitokey stays private. An issue in `capture` carries the PC, Windows' version, the call's application and the diagnostic. The listing's first line changes, or waits for the fix |
| Step 1, 3, 4 or 11 not as expected | An issue: the install (`install`) or the licence (`shell`). The public release waits for it if a buyer would hit it |
| Step 8 or 9 not as expected | An issue in `shell`. Nobody could try one of them: it stays unproven on Windows, and « What holds each promise » still says so |
| Step 7: minutes waiting for the summary engine's model | Expected if the download was skipped: the listing says the model is downloaded on a click |

Nothing a tester sends is committed to this repository; the issue is public, so neither page asks for a name, a title or a
word of the meeting.
