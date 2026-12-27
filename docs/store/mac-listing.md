# Kitokey — the Mac App Store's listing

The words App Store Connect is given for macOS, kept here (D140, [ADR-0022](../adr/0022-macos-sold-through-the-mac-app-store.md)).
They reuse the Microsoft Store's [listing](listing.md) where the product is the same, and claim only what the
product does on macOS today. Limits, as App Store Connect counts them: name and subtitle 30 characters, promotional
text 170, description 4000, keywords 100, notes for App Review 4000; `modules/install/scripts/test.sh` checks each,
in bytes, which is stricter for the French accents.

The trial and the purchase are [PDR-0010](../pdr/0010-on-macos-a-14-day-trial-through-the-mac-app-store.md)'s (D139): two
non-consumable in-app purchases, sent to App Review with the first version that sells them. The price is Apple's to
show, in each country's currency: no text here says it.

Not submitted before D221 is merged: the notes below describe its first start, amended by the decider on
2026-12-19 for App Review 4.2.3 (ii) — the first screen says the total size, and nothing is downloaded before its
« Download » button.

Export compliance: `ITSAppUsesNonExemptEncryption` is `false` in the Info.plist (decided 2026-12-19 by the decider, through
the coordinator). On macOS every HTTPS connection goes through the system's TLS (Security.framework): Kitokey links
no TLS library of its own there. Its other uses of cryptography are authentication and integrity only: HMAC, SHA-2,
and minisign's signature on the list of models it offers. Under the EAR these are decontrolled (Category 5, Part 2). So the answer
stays « no » for every build, and App Store Connect asks no question at upload.

## Screenshots

D137's four views, the same scenes and captions as the Microsoft Store's ([listing.md](listing.md#screenshots)),
made by the shell's window e2e at 2880 × 1800, one of the four 16:10 sizes App Store Connect takes for the Mac
(1280 × 800, 1440 × 900, 2560 × 1600, 2880 × 1800). Uploaded in this order:

- English: `shots/mac/en/1-meeting.png`, `shots/mac/en/2-recording.png`, `shots/mac/en/3-list.png`, `shots/mac/en/4-settings.png`
- Français : `shots/mac/fr/1-meeting.png`, `shots/mac/fr/2-recording.png`, `shots/mac/fr/3-list.png`, `shots/mac/fr/4-settings.png`

## English

**Name.** Kitokey

**Subtitle.** Meeting minutes, on your Mac

**Promotional text.** Be in the meeting. Kitokey records your call, transcribes it and writes its minutes on your Mac. No bot joins the call, no account is asked for.

**Description.**
Stay in the conversation: Kitokey records your call, transcribes it and writes its minutes, with
highlights, actions and key points. The minutes are written by an AI language model, on your Mac by
default. No bot joins your meeting, and no account is asked for.

Your meetings stay on your Mac. Transcript and minutes are made there by default. If you prefer a
service you trust, you choose it, with your own key, and you see where a meeting goes before anything
is sent. A meeting you say confidential never leaves.

You tell the other participants that you are recording: Kitokey shows them nothing, and reminds you to.

What it downloads: at first start, Kitokey says the size of its models — the speech model (874 MB), the
summary model (2.5, 7.0 or 14.4 GB, the one for your Mac's memory) and the voices' model (34 MB) — and downloads them when you click « Download ».
Choose a service instead, and neither the speech nor the summary model is needed.

Try Kitokey free for 14 days: record all your meetings, with nothing left out. After that, one purchase keeps
you recording, and it is not a subscription. If you don't buy, new recordings stop, and your meetings stay
yours to read, play and export.

Features:
- Records your microphone and your Mac's sound, in any call application
- No bot in the call, no account
- Transcript and minutes on your Mac by default
- Actions listed by who, what and by when
- Listen again from any line; correct a line of the transcript
- Minutes copied in one click, to paste where you write
- A confidential meeting stays on this Mac

**Keywords.** meeting minutes,meeting notes,transcription,call recorder,offline,summary,action items

## Français

**Name.** Kitokey

**Subtitle.** Le compte rendu, sur votre Mac

**Promotional text.** Soyez dans la réunion. Kitokey enregistre votre appel, le transcrit et en écrit le compte rendu sur votre Mac. Aucun robot dans l'appel, aucun compte.

**Description.**
Restez dans la conversation : Kitokey enregistre votre appel, le transcrit et en écrit le compte
rendu, avec les points saillants, les actions et les points clés. Le compte rendu est rédigé par un
modèle de langage (IA), sur votre Mac par défaut. Aucun robot ne rejoint votre réunion, et aucun compte
n'est demandé.

Vos réunions restent sur votre Mac. La transcription et le compte rendu s'y font par défaut. Si vous
préférez un service en qui vous avez confiance, vous le choisissez, avec votre propre clé, et vous voyez
où part une réunion avant tout envoi. Une réunion dite confidentielle ne part jamais.

C'est à vous de prévenir les autres participants que vous enregistrez : Kitokey ne leur montre rien, et
vous le rappelle.

Ce qu'il télécharge : au premier démarrage, Kitokey dit la taille de ses modèles — le modèle de parole
(874 Mo), le modèle de rédaction (2,5 Go, 7,0 Go ou 14,4 Go, celui de la mémoire de votre Mac) et celui des voix (34 Mo) — et les télécharge quand vous
cliquez sur « Télécharger ». Choisissez plutôt un service, et ni le modèle de parole ni celui de rédaction
n'est nécessaire.

Essayez Kitokey gratuitement pendant 14 jours : enregistrez toutes vos réunions, sans rien en moins.
Ensuite, un seul achat, sans abonnement, pour continuer à enregistrer. Sans achat, les nouveaux
enregistrements s'arrêtent, et vos réunions restent à vous : vous pouvez toujours les lire, les écouter et
les exporter.

Fonctionnalités :
- Enregistre votre micro et le son de votre Mac, dans toute application d'appel
- Pas de robot dans l'appel, pas de compte
- Transcription et compte rendu sur votre Mac par défaut
- Actions rangées par qui, quoi et pour quand
- Réécoutez depuis une ligne ; corrigez une ligne de la transcription
- Compte rendu copié en un clic, à coller là où vous écrivez
- Une réunion confidentielle reste sur ce Mac

**Keywords.** compte rendu,notes de réunion,transcription,enregistreur,hors ligne,résumé,actions

## Notes for App Review

Kitokey records a meeting from its window (« Record ») or its menu bar item (« Start recording »), then « Stop
recording ». No account and no sign-in: there is no demo account to give.

In-app purchases (2.1 (b), 3.1.1). Two non-consumables: « 14-day Trial », free, and the full unlock. The app opens on a
page that says the trial's length, what stops when it ends and the unlock's price, before the trial can start, with
« Start the trial », « Buy Kitokey » and « Restore Purchases ». « Later » closes it; clicking « Record » brings it
back. During the trial, both « Buy Kitokey » and « Restore Purchases » are at the top of Settings. 14 days after the trial
was started, no new recording starts and both are shown in the window; every meeting still opens, plays and exports.

Models downloaded after installation (2.4.5 (iv), 4.2.3 (ii)). Kitokey transcribes and writes minutes with
machine-learning models run on the Mac. They are data files read by the code you review — the speech model
(Whisper large-v3-turbo, 874 MB), the summary model (by the Mac's memory: Qwen3 4B, 2.5 GB; Gemma 4 12B, 7.0 GB; Gemma 4 26B-A4B, 14.4 GB; or, chosen by the user, Qwen3 14B, 9.0 GB) and the voices' model (34 MB) —, never
code: nothing downloaded adds a feature or changes the app. At first start, the first screen says their total
size and downloads them only when the user clicks « Download ». Skipped, nothing is downloaded: each model is
then offered where it is needed, by a button with its size. They come from Kitokey's own storage, or from
huggingface.co when it does not answer, and each file is checked against its signed SHA-256 before use. The
user may instead choose an online service with their own key, and then the model it replaces — speech,
summary or voices — is not needed.

Kitokey works on its own (4.2.3 (i)): its engines are inside the app. It never needs Ollama, nor any other app.
Until a model is on the Mac, a meeting is still recorded, and the window says what waits.

The microphone and the Mac's sound are recorded only during a recording the user starts; macOS asks for both.
