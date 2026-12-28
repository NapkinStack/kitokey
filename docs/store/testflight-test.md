# Kitokey — TestFlight's test, before the Mac App Store

What only a person on a Mac can say: the install from TestFlight, what macOS asks, and a real call with both sides
heard. Its answers go to [#426](https://github.com/NapkinStack/kitokey/issues/426) and nowhere else.

```mermaid
flowchart LR
    I["Installed<br/>from TestFlight"]:::step --> F["First opening:<br/>trial, engines, sound"]:::step
    F --> C["A real call,<br/>5 min or more"]:::step --> T{"Both sides<br/>heard?"}:::ask
    T -->|yes| N["Transcript, minutes,<br/>online services"]:::step --> R["Answer in #426"]:::ok
    T -->|no| S["Stop, and say it<br/>in #426"]:::stop
    classDef step fill:#1e3a8a,color:#fff
    classDef ask fill:#374151,color:#fff
    classDef ok fill:#065f46,color:#fff
    classDef stop fill:#7c2d12,color:#fff
```

**Legend**: blue is a step; grey is the question that decides; green is the answer; red is a stop.

The steps are in French, the tester's language. The words in « » are Kitokey's, exactly as they appear; those of macOS
and TestFlight are in **bold**.

## Le test, pour la personne qui le fait

**Il vous faut** :
- un Mac à puce Apple, sous macOS 14.6 ou plus récent (macOS 26 pour l'étape 9) ;
- le compte Apple dont l'adresse a été invitée, et un compte GitHub pour répondre ;
- un vrai appel d'au moins cinq minutes avec au moins une autre personne, sans rien de confidentiel.

Comptez trente minutes, plus l'appel et le téléchargement des moteurs. Pour chaque étape, notez **oui** ou **non**, et
ce qui vous a surpris.

1. **Installer.** Installez l'app **TestFlight** depuis le Mac App Store, connectez-vous avec le compte invité, acceptez
   l'invitation, puis installez Kitokey. Attendu : macOS l'ouvre sans avertissement.
2. **L'essai.** Kitokey s'ouvre sur « Essayez Kitokey gratuitement pendant 14 jours. ». Notez le prix affiché, puis cliquez
   sur « Commencer l'essai ». Un achat fait dans TestFlight n'est pas débité. Attendu : l'écran suivant s'affiche.
3. **Le premier démarrage.** Attendu : « Vos réunions restent sur cet ordinateur. », et rien n'est téléchargé avant votre
   clic sur le bouton qui commence par **Télécharger** et dit une taille. Cliquez dessus, puis continuez.
4. **Le son.** À « Vérifions le son. », dites quelques mots, puis jouez le son de test. Notez le texte de chaque
   autorisation que macOS demande. Attendu : « Entendu » sur les deux lignes.
5. **Les réglages.** Ouvrez « Réglages ». Attendu : « Essai gratuit » dit ce qu'il reste. Puis, dans l'onglet
   « Général », ouvrez « Avancé » et activez « Mode développeur » : l'étape 11 en a besoin.
6. **Le vrai appel.** Prévenez les autres, puis cliquez sur « Enregistrer ». Parlez, laissez parler les autres, et cliquez
   sur « Arrêter l'enregistrement » à la fin.
7. **Les deux côtés, l'étape qui décide.** Ouvrez la réunion, onglet « Transcription ». Écoutez une ligne « Vous » au
   début, au milieu et à la fin : entendez-vous votre voix ? Faites de même avec une ligne des autres. Si l'un des deux
   côtés est muet, passez à l'étape 11, puis répondez.
8. **La transcription et le compte rendu.** Attendu : la page dit que la transcription a été faite « sur la carte
   graphique », puis le compte rendu s'écrit sans rien installer d'autre. Notez les deux durées. Le compte rendu est-il
   juste ? Répondez sans citer la réunion.
9. **Le moteur d'Apple**, sous macOS 26. Dans « Réglages », onglet « Moteurs », choisissez « SpeechAnalyzer d'Apple, sur ce
   Mac » pour la transcription, puis refaites celle de la réunion. Est-elle meilleure ou moins bonne ?
10. **Un service en ligne**, sur une courte réunion d'essai, jamais une vraie, et seulement si vous en avez un. Un canal
    de « Envoi des comptes rendus », onglet « Partage » ; ou une clé d'API dans « Moteurs », puis « Vérifier et enregistrer ».
    Recopiez mot pour mot toute phrase d'erreur.
11. **Le diagnostic.** Sur la page de la réunion de l'étape 6, ouvrez « Plus d'actions », puis « Copier un diagnostic ».
    Il ne contient aucun mot de la réunion.

**Répondez en commentaire de [#426](https://github.com/NapkinStack/kitokey/issues/426)**, qui est public : le modèle du
Mac, la version de macOS, l'application de l'appel, le numéro de build que dit TestFlight, vos réponses étape par étape,
et le diagnostic.

**Jamais** le son de la réunion, ni ses mots, ni une capture où on les lit.

## Before the tester starts (the coordinator)

- An internal tester must first be a user of App Store Connect, with a role; anyone else is an external tester, whose
  first build Apple reviews ([testers](https://developer.apple.com/help/app-store-connect/test-a-beta-version/add-internal-testers)).
- Step 2 shows a price only once the Paid Apps Agreement is active and the two purchases exist
  ([mac-listing.md](mac-listing.md#app-store-connect--the-submissions-other-fields)). Until then, the page says that the
  App Store did not give the price: tell the tester to click « Plus tard ».
- One silent side in step 7 stops the Mac's submission: an issue in `capture`, with the Mac, its system and the diagnostic.
