# Kitokey — support / assistance

Last changed / dernière modification: 2026-12-27. Publisher / éditeur: c12c (NapkinStack).
[English](#english) · [Français](#français)

```mermaid
flowchart LR
    Q["A question,<br/>a problem"]:::ask --> F["This page's<br/>answers"]:::here
    F -->|not answered| D["Copy a diagnostic<br/>(nothing of a meeting)"]:::here
    D --> C["Write to us"]:::out
    B["A refund"]:::ask --> M["The store you bought from,<br/>under its refund policy"]:::out
    classDef ask fill:#374151,color:#fff
    classDef here fill:#065f46,color:#fff
    classDef out fill:#1e3a8a,color:#fff
```

**Legend** — grey: what you come with · green: what you do in Kitokey · blue: whom you write to.

## English

### What writes the minutes on my computer?

Kitokey's own summary engine, shipped with Kitokey: nothing else to install. It needs a model,
downloaded on your click, and recommends one for your computer's memory:

| Your computer's memory | Recommended model | Size |
|---|---|---|
| 8 GB | Qwen3 4B | 2.5 GB |
| 12, 16 or 24 GB | Gemma 4 12B | 7.0 GB |
| 32 GB or more | Gemma 4 26B-A4B | 14.4 GB |

You may choose another in **Settings**: one of these, or Qwen3 14B (9.0 GB). With 8 GB, a long meeting's minutes are slow: close what
you do not use. Until the model is here, your meetings are still recorded and transcribed on your
computer, and their minutes wait: the window says so. You can also choose a service you trust, with
your own key, or the address of a server of your own.

### What does Kitokey download?

What you choose, on a click; the list of models alone is read again by itself, when Settings open:

| What | Size | From |
|---|---|---|
| The speech model, Whisper large v3 turbo, which transcribes on your computer | 874 MB | Kitokey's own storage or `huggingface.co`, checked against the fingerprint its authors publish |
| The summary engine's model, which writes the minutes on your computer: the one for your computer's memory, above, or the one you choose | 2.5 GB, 7.0 GB, 9.0 GB or 14.4 GB | Kitokey's own storage or `huggingface.co`, checked before use |
| The two files that tell the voices apart, on your computer | 34 MB | Kitokey's own storage or `huggingface.co`, checked before use |
| The list of models, read again | a small file | `raw.githubusercontent.com` |

The first start offers these models in one download, its total size said first; no model is
downloaded before you choose it. Everything that leaves your computer, and to which host, is in the [privacy policy](privacy.md).

### How does the free trial work?

- On Windows, Kitokey is free for 14 days and 10 meetings, whichever comes last. Once the trial is over,
  you buy Kitokey in the Microsoft Store to record new meetings.
- On a Mac, the trial is free and lasts 14 days, from the moment you click **Start the trial**. Once it is
  over, you click **Buy Kitokey** to record new meetings: one purchase, through the Mac App Store, not a
  subscription.

Settings show what is left. Every meeting you made stays yours: you can still read it, play it, correct it
and copy its minutes.

### I bought Kitokey and it still says the trial is over

- On Windows, Kitokey asks the Microsoft Store for your licence each time you start a recording. Check that
  the Store is signed in with the Microsoft account you bought Kitokey with, then start the recording again.
- On a Mac, check that the App Store is signed in with the Apple Account you bought Kitokey with, then click
  **Restore Purchases** in Kitokey, beside **Buy Kitokey**
  ([Apple's page on purchases you cannot find](https://support.apple.com/en-us/108096)).

### How do I get a refund?

The store you bought Kitokey from makes the refunds, under its own policy. We cannot refund a purchase
made there.

- Microsoft Store: ask from your Microsoft account.
- Mac App Store: sign in to [reportaproblem.apple.com](https://reportaproblem.apple.com), click **I'd like
  to**, then **Request a refund** ([Apple's steps](https://support.apple.com/en-us/118223)).

### A summary says something wrong or inappropriate

Kitokey's minutes are written by an AI language model, and it can be wrong. Correct what you need in
your copy, and tell us at [support@kitokey.com](mailto:support@kitokey.com): say which model wrote it
(the meeting's page names it) and what was wrong, without the meeting's words if they are private. We
read every report.

### How do I remove Kitokey from Windows?

1. In Windows' **Settings**, **Apps**, **Installed apps**, find Kitokey and choose **Uninstall**. If you
   used Kitokey from its zip, delete the folder you unpacked it in.
2. Your meetings stay in `Documents\Kitokey`: delete that folder if you no longer want them.
3. If you had used Kitokey from its zip, even before installing it from the Store, three folders
   stay, with your settings, the models downloaded and the logs. For each one, press **Windows + R**,
   paste its name, press **Enter**; if Windows finds it, go up one folder and delete it:
   - `%LOCALAPPDATA%\Kitokey`
   - `%APPDATA%\kitokey`
   - `%LOCALAPPDATA%\com.napkinstack.Kitokey`

### How do I remove Kitokey from a Mac?

1. Copy the meetings you want to keep: unless you chose another folder for them, they are in
   `~/Library/Containers/com.napkinstack.Kitokey/Data/Documents/Kitokey`. To open it, in the Finder choose
   **Go**, then **Go to Folder…**, and paste this name.
2. Quit Kitokey. In the Finder, open **Applications**, select Kitokey, then choose **File**, **Move to Trash**
   ([Apple's steps](https://support.apple.com/en-us/102610)).
3. Your settings, the models downloaded, the logs and the meetings of step 1 are in
   `~/Library/Containers/com.napkinstack.Kitokey`. Open `~/Library/Containers` the same way; if Kitokey's
   folder is still there, delete it.

A folder you chose for your meetings is yours: delete it if you no longer want them.

Linux, an earlier Kitokey on a Mac, and a key you gave: the [privacy policy](privacy.md#how-to-remove-it-all).

### How do I report a problem?

1. In **Settings**, under **Advanced**, turn **Developer mode** on. On the meeting's page, open
   **More actions**, then **Copy a diagnostic**. It copies the steps
   Kitokey took for that meeting — never a word of the meeting, nor a key.
2. Write to us (below), say what you did and what you saw, and paste the diagnostic.

### Contact

- By email: [support@kitokey.com](mailto:support@kitokey.com). We answer as soon as we can;
  no delay is promised.
- An issue on [our repository](https://github.com/NapkinStack/kitokey/issues), if you have a
  GitHub account.

## Français

### Qu'est-ce qui rédige le compte rendu sur mon ordinateur ?

Le moteur de rédaction de Kitokey, livré avec Kitokey : rien d'autre à installer. Il lui faut un
modèle, téléchargé sur votre clic, et il en recommande un selon la mémoire de votre ordinateur :

| Mémoire de votre ordinateur | Modèle recommandé | Taille |
|---|---|---|
| 8 Go | Qwen3 4B | 2,5 Go |
| 12, 16 ou 24 Go | Gemma 4 12B | 7,0 Go |
| 32 Go ou plus | Gemma 4 26B-A4B | 14,4 Go |

Vous pouvez en choisir un autre dans les **Réglages** : un de ceux-ci, ou Qwen3 14B (9,0 Go). Avec 8 Go, le compte rendu d'une longue réunion est
lent : fermez ce qui ne vous sert pas. Tant que le modèle n'est pas là, vos réunions sont toujours
enregistrées et transcrites sur votre ordinateur, et leur compte rendu attend : la fenêtre le dit. Vous
pouvez aussi choisir un service en qui vous avez confiance, avec votre propre clé, ou l'adresse d'un
serveur à vous.

### Que télécharge Kitokey ?

Ce que vous choisissez, sur un clic ; seule la liste des modèles est relue d'elle-même, à l'ouverture des Réglages :

| Quoi | Taille | Depuis |
|---|---|---|
| Le modèle de parole, Whisper large v3 turbo, qui transcrit sur votre ordinateur | 874 Mo | le stockage de Kitokey ou `huggingface.co`, vérifié avec l'empreinte que publient ses auteurs |
| Le modèle du moteur de rédaction, qui rédige le compte rendu sur votre ordinateur : celui de sa mémoire, ci-dessus, ou celui que vous choisissez | 2,5 Go, 7,0 Go, 9,0 Go ou 14,4 Go | le stockage de Kitokey ou `huggingface.co`, vérifié avant utilisation |
| Les deux fichiers qui distinguent les voix, sur votre ordinateur | 34 Mo | le stockage de Kitokey ou `huggingface.co`, vérifiés avant utilisation |
| La liste des modèles, relue | un petit fichier | `raw.githubusercontent.com` |

Le premier démarrage propose ces modèles en un seul téléchargement, sa taille totale dite
d'abord ; aucun modèle n'est téléchargé avant que vous le choisissiez. Tout ce qui quitte votre ordinateur, et vers quel hôte, est dans la
[politique de confidentialité](privacy.md).

### Comment marche l'essai gratuit ?

- Sous Windows, Kitokey est gratuit pendant 14 jours et 10 réunions, jusqu'à ce que les deux soient
  atteints. Une fois l'essai terminé, vous achetez Kitokey dans le Microsoft Store pour enregistrer de
  nouvelles réunions.
- Sur Mac, l'essai est gratuit et dure 14 jours, à partir du moment où vous cliquez sur **Commencer
  l'essai**. Une fois l'essai terminé, vous cliquez sur **Acheter Kitokey** pour enregistrer de nouvelles
  réunions : un seul achat, par le Mac App Store, sans abonnement.

Les Réglages indiquent ce qu'il en reste. Toutes vos réunions restent à vous : vous pouvez toujours les
lire, les écouter, les corriger et copier leur compte rendu.

### J'ai acheté Kitokey et il dit encore que l'essai est terminé

- Sous Windows, Kitokey demande votre licence au Microsoft Store à chaque enregistrement lancé. Vérifiez
  que le Store est connecté avec le compte Microsoft qui a acheté Kitokey, puis relancez l'enregistrement.
- Sur Mac, vérifiez que l'App Store est connecté avec le compte Apple qui a acheté Kitokey, puis cliquez sur
  **Restaurer les achats** dans Kitokey, à côté d'**Acheter Kitokey**
  ([la page d'Apple sur les achats introuvables](https://support.apple.com/fr-fr/108096)).

### Comment être remboursé ?

Les remboursements passent par la boutique où vous avez acheté Kitokey, selon sa propre politique. Nous ne
pouvons pas rembourser un achat qui y a été fait.

- Microsoft Store : demandez-le depuis votre compte Microsoft.
- Mac App Store : connectez-vous à [reportaproblem.apple.com](https://reportaproblem.apple.com), cliquez sur
  **J'aimerais**, puis sur **Demander un remboursement**
  ([les étapes d'Apple](https://support.apple.com/fr-fr/118223)).

### Un compte rendu dit quelque chose de faux ou d'inapproprié

Le compte rendu de Kitokey est rédigé par un modèle de langage (IA), qui peut se tromper. Corrigez ce
qu'il faut dans votre copie, et dites-le-nous à [support@kitokey.com](mailto:support@kitokey.com) :
quel modèle l'a rédigé (la page de la réunion le nomme) et ce qui n'allait pas, sans les mots de la
réunion s'ils sont privés. Nous lisons chaque signalement.

### Comment retirer Kitokey de Windows ?

1. Dans les **Paramètres** de Windows, **Applications**, **Applications installées**, trouvez Kitokey et
   choisissez **Désinstaller**. Si vous utilisiez Kitokey depuis son zip, supprimez le dossier où vous
   l'aviez décompressé.
2. Vos réunions restent dans `Documents\Kitokey` : supprimez ce dossier si vous n'en voulez plus.
3. Si vous aviez utilisé Kitokey depuis son zip, même avant de l'installer depuis le Store, trois
   dossiers restent, avec vos réglages, les modèles téléchargés et les journaux. Pour chacun, appuyez
   sur **Windows + R**, collez son nom, appuyez sur **Entrée** ; si Windows le trouve, remontez d'un
   dossier et supprimez-le :
   - `%LOCALAPPDATA%\Kitokey`
   - `%APPDATA%\kitokey`
   - `%LOCALAPPDATA%\com.napkinstack.Kitokey`

### Comment retirer Kitokey d'un Mac ?

1. Copiez les réunions que vous voulez garder : sauf si vous leur avez choisi un autre dossier, elles sont
   dans `~/Library/Containers/com.napkinstack.Kitokey/Data/Documents/Kitokey`. Pour l'ouvrir, dans le Finder,
   choisissez **Aller**, puis **Aller au dossier…**, et collez ce nom.
2. Quittez Kitokey. Dans le Finder, ouvrez **Applications**, sélectionnez Kitokey, puis choisissez
   **Fichier**, **Placer dans la corbeille** ([les étapes d'Apple](https://support.apple.com/fr-fr/102610)).
3. Vos réglages, les modèles téléchargés, les journaux et les réunions de l'étape 1 sont dans
   `~/Library/Containers/com.napkinstack.Kitokey`. Ouvrez `~/Library/Containers` de la même façon ; si le
   dossier de Kitokey y est encore, supprimez-le.

Un dossier que vous avez choisi pour vos réunions est à vous : supprimez-le si vous n'en voulez plus.

Linux, un Kitokey d'avant sur Mac, et une clé donnée : la [politique de confidentialité](privacy.md#comment-tout-supprimer).

### Comment signaler un problème ?

1. Dans les **Réglages**, sous **Avancé**, activez **Mode développeur**. Sur la page de la réunion,
   ouvrez **Plus d'actions**, puis **Copier un diagnostic**. Il copie
   les étapes de Kitokey pour cette réunion — jamais un mot de la réunion, ni une clé.
2. Écrivez-nous (ci-dessous), dites ce que vous avez fait et ce que vous avez vu, et collez le
   diagnostic.

### Contact

- Par courriel : [support@kitokey.com](mailto:support@kitokey.com). Nous répondons dès que possible ;
  aucun délai n'est promis.
- Une issue sur [notre dépôt](https://github.com/NapkinStack/kitokey/issues), si vous avez un
  compte GitHub.
