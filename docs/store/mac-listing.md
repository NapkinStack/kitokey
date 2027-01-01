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

The features' four lines on dates, sends and PDF, voices and languages are the Microsoft Store's, whose
[table](listing.md#what-holds-each-promise) says what holds each. The Mac's app has the same code and programs for them, but
no run on a Mac tries a send, a PDF or a calendar file: of the four, macOS' runs try the dates' own tests and French spoken by synthetic voices.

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
is sent. A meeting you say confidential is never given to an
online service, and nothing you send from it leaves before you confirm once more.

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
- Dates said in the meeting go to your calendar: Google Calendar or a calendar file (.ics)
- Send the minutes to your team on Slack or Discord, or export them to PDF, only when you decide
- Tells the other participants' voices apart, so you know who said what
- Transcribes English, French, German, Spanish, Italian, Portuguese, Dutch and Arabic
- Listen again from any line; correct a line of the transcript
- Minutes copied in one click, to paste where you write
- A confidential meeting is transcribed and written up on this Mac alone

**Keywords.** AI meeting notes,AI note taker,transcription,meeting recorder,speech to text,offline,minutes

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
où part une réunion avant tout envoi. Une réunion dite confidentielle n'est jamais confiée
à un service en ligne, et rien de ce que vous en envoyez ne part avant une confirmation de plus.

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
- Les dates dites en réunion vont dans votre agenda : Google Agenda ou un fichier d'agenda (.ics)
- Envoyez le compte rendu à votre équipe sur Slack ou Discord, ou exportez-le en PDF, seulement quand vous le décidez
- Distingue les voix des autres participants, pour savoir qui a dit quoi
- Transcrit le français, l'anglais, l'allemand, l'espagnol, l'italien, le portugais, le néerlandais et l'arabe
- Réécoutez depuis une ligne ; corrigez une ligne de la transcription
- Compte rendu copié en un clic, à coller là où vous écrivez
- Une réunion confidentielle est transcrite et rédigée sur ce Mac seulement

**Keywords.** prise de notes IA,transcription réunion,enregistreur,compte rendu,hors ligne,notes de réunion

## App Store Connect — the submission's other fields

Typed in App Store Connect, not in the package. Apple's pages were read on 2026-12-27:
[the app](https://developer.apple.com/help/app-store-connect/reference/app-information/app-information), [the version](https://developer.apple.com/help/app-store-connect/reference/app-information/platform-version-information),
[a purchase](https://developer.apple.com/help/app-store-connect/reference/in-app-purchases-and-subscriptions/in-app-purchase-information).

| Field | Value | Why, and its source |
|---|---|---|
| State of the submission | Version 1.3.0, build 884, sent to App Review on 2026-12-29 at 07:40 with its two purchases. Refused the same day at 17:33 by an automated message, before any review: « the com.apple.security.network.server entitlement […] does not appear to have matching functionality ». The app needs it (`modules/install/mac/Kitokey.entitlements`); the reason is in the [notes for App Review](#notes-for-app-review) and was sent to Apple in a reply. The same build was submitted again on 2027-01-01 with its two purchases: « Waiting for Review ». Once accepted, it is released by hand | Read in App Store Connect, 2027-01-01 |
| Listing languages | English, French | The app's two languages |
| Category | Productivity | The app's own `LSApplicationCategoryType` (`modules/install/mac/info.py`). Typed 2026-12-29 |
| Privacy policy | <https://kitokey.com/en/privacy/> (English), <https://kitokey.com/fr/privacy/> (French) | Required for a Mac app; the site's copy of `docs/privacy.md` (D114) |
| Privacy answers | From 1.3.0, Kitokey sends a short technical report by default when something goes wrong. « Yes, we collect data from this app », then *Diagnostics*: Crash Data and Other Diagnostic Data. For both: App Functionality; Not linked to the user; Not used for tracking. Nothing else is ticked. A problem the person signals (« Report a problem ») leaves by the same way, even with the sending turned off, once they were shown what leaves: Other Diagnostic Data covers it | Published 2026-12-29. [Privacy details](https://developer.apple.com/app-store/app-privacy-details/), read 2026-12-28. Data kept after the request is « collected »; a report sent by default is not one the person « affirmatively chooses to provide […] each time », so it is declared. « Minimize app crashes » is App Functionality. Not linked: no account, no identifier of the person or the computer, no IP address kept ([PDR-0014](../pdr/0014-technical-error-reports-are-sent-by-default-until-the-person-turns-them-off.md)). A service the person chooses, with their own key, is no partner of ours: Apple's page does not name that case, this is our reading |
| Support address | <https://github.com/NapkinStack/kitokey/blob/main/docs/support.md> | Required. The page gives `support@kitokey.com` |
| Marketing address | <https://kitokey.com/en/> (English), <https://kitokey.com/fr/> (French) | Optional |
| Age rating | « No » or « None » to every question; the age worked out is 4+, 2026-12-29 | Required ([its topics](https://developer.apple.com/help/app-store-connect/reference/app-information/age-ratings-values-and-definitions)): no web browsing, nothing published to other users, no messaging between them, no advertising, no gambling, no medical advice, no violent or sexual content. Apple works out the age |
| Copyright | 2026 c12c | Required: the year and the owner; the same owner as in the [Microsoft Store](listing.md) |
| Licence terms | Apple's standard licence agreement | As the Microsoft Store's standard terms, the decider's choice there |
| Content rights | Yes, third-party content, with the rights to it | Typed 2026-12-29. [Each model and its licence](#the-models-and-their-licences) |
| Purchase: the trial | `com.napkinstack.kitokey.trial14`, non-consumable, free | [PDR-0010](../pdr/0010-on-macos-a-14-day-trial-through-the-mac-app-store.md); the identifier is the app's (`modules/shell/mac/Store.swift`) and can never be changed |
| Purchase: the unlock | `com.napkinstack.kitokey.unlock`, non-consumable, at the price below | The same. The first purchase goes in the same submission as a version ([Apple](https://developer.apple.com/help/app-store-connect/manage-submissions-to-app-review/submit-an-in-app-purchase)) |
| Purchases' review picture | [`purchase-review-en.png`](purchase-review-en.png), 1440 × 900, uploaded for each of the two in App Store Connect › In-App Purchases | One picture of the page that offers the trial and the unlock, for both: « used for review only », at any size of the app's own screenshots ([a purchase's fields](https://developer.apple.com/help/app-store-connect/reference/in-app-purchases-and-subscriptions/in-app-purchase-information), read 2026-12-28). Made on 2026-12-28 by the shell's e2e, scenario `store_sold`, its window put at this size for the run; its price is the test store's |
| Price | The app is free. The unlock, paid once: base country France at 49,99 €, the United States set to $49.99, the other countries converted by Apple. No price change is scheduled. The trial is free | [PDR-0009](../pdr/0009-kitokey-sells-to-professionals-whose-client-calls-are-confidential.md), decision 3, amended on 2026-12-29; the unlock carries it. Typed 2026-12-29. **The base country matters**: with the United States as the base at $49.99, Apple puts 59,99 € in the euro area. |
| Countries | 92, the same for the app and for both purchases; future countries: no | Typed 2026-12-29. The 96 of [Exhibit B](https://developer.apple.com/support/downloads/terms/exhibits/Exhibits-to-Schedule-2-and-3-English-UK.pdf) (18 November 2026), where Apple collects and remits the tax, less Russia, Belarus, mainland China and Uruguay |
| Release date | By hand, once approved; the day is owed by the decider, typed in App Store Connect › the version's page | Typed 2026-12-29: manual release |
| Release notes | Not asked for a first version; from the second on, the version's own, in both languages | « Required for updates, not for the first version » |
| App Review contact | Owed by the decider, typed in App Store Connect › the version's page | A name, an e-mail address and a telephone number: never written here |
| Seller details | The trader status: done, said by the decider, 2026-12-28 | The trader's address, telephone and e-mail the Digital Services Act has Apple show in the EU |
| Agreement, tax and bank | The Paid Apps Agreement: done, said by the decider, 2026-12-28. The Small Business Program: owed by the decider | Its status in App Store Connect was not read, nor the tax forms and the bank said apart. Without the Paid Apps Agreement the app can only be free, and no purchase loads, in TestFlight either |

The purchases' words (a name of 2 to 30 characters, a description of 45 at most):

| Purchase | Language | Name | Description |
|---|---|---|---|
| `com.napkinstack.kitokey.trial14` | English | 14-day Trial | Record all your meetings, free for 14 days. |
| `com.napkinstack.kitokey.trial14` | Français | Essai de 14 jours | Enregistrez tout, gratuitement, 14 jours. |
| `com.napkinstack.kitokey.unlock` | English | Kitokey, unlocked | Keep recording after the trial. Paid once. |
| `com.napkinstack.kitokey.unlock` | Français | Kitokey débloqué | Enregistrez après l'essai. Un seul achat. |

## The models and their licences

What the app downloads after its installation, from Kitokey's own storage or huggingface.co. Each licence was read on 2026-12-28 in the
repository the file comes from, but the last one's.

| Model | Publisher | Licence | Read in |
|---|---|---|---|
| Whisper large-v3-turbo, Whisper small | OpenAI, converted by whisper.cpp | MIT | [ggerganov/whisper.cpp](https://huggingface.co/ggerganov/whisper.cpp) |
| Gemma 4 12B | Google | Apache-2.0 | [its card](https://huggingface.co/google/gemma-4-12B-it-qat-q4_0-gguf) |
| Gemma 4 26B-A4B | Google | Apache-2.0 | [its card](https://huggingface.co/google/gemma-4-26B-A4B-it-qat-q4_0-gguf) |
| Qwen3 4B | Alibaba Cloud (Qwen) | Apache-2.0 | [its card](https://huggingface.co/Qwen/Qwen3-4B-GGUF) |
| Qwen3 14B | Alibaba Cloud (Qwen) | Apache-2.0 | [its card](https://huggingface.co/Qwen/Qwen3-14B-GGUF) |
| The voices: pyannote segmentation 3.0 | CNRS, converted by sherpa-onnx | MIT | [its licence file](https://huggingface.co/csukuangfj/sherpa-onnx-pyannote-segmentation-3-0/blob/main/LICENSE) |
| The voices: 3D-Speaker CAM++ | Alibaba (3D-Speaker) | Apache-2.0 | The file's repository names none: [3D-Speaker's own](https://github.com/modelscope/3D-Speaker/blob/main/LICENSE), and [ADR-0023](../adr/0023-the-voices-told-apart-behind-one-interface-beside-transcription-s.md) |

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
code: nothing downloaded adds a feature or changes the app. At first start, once
the trial's page is closed, the first setup screen says their total size and downloads them only when the user
clicks « Download ». Skipped, nothing is downloaded: each model is
then offered where it is needed, by a button with its size. They come from Kitokey's own storage, or from
huggingface.co when it does not answer, and each file is checked against its signed SHA-256 before use. The
user may instead choose an online service with their own key, and then the model it replaces — speech,
summary or voices — is not needed.

Kitokey works on its own (4.2.3 (i)): its engines are inside the app. It never needs Ollama, nor any other app.
Until a model is on the Mac, a meeting is still recorded, and the window says what waits.

The microphone and the Mac's sound are recorded only during a recording the user starts; macOS asks for both.

The network server entitlement (2.4.5 (i)), `com.apple.security.network.server`. Kitokey writes the minutes on the Mac
with a helper program inside the app, `kitokey-llm` (llama.cpp's server). The app starts it when a summary is written
on the Mac; it listens on 127.0.0.1 only, on a port macOS gives, and, apart from a plain health check, answers only
requests that carry a key drawn at each start. The app is its only client, and nothing outside the Mac can reach it.
Without this entitlement, the sandbox refuses the listening socket and no summary can be written on the Mac. To see it:
download the summary model, record a short meeting and let Kitokey write its minutes. The same entitlement serves the
player: when a meeting is opened, its sound is read from a small server inside the app, on 127.0.0.1 only, on a port
macOS gives, which serves only that meeting, at an address that holds a random token. To see it, with no model: record a
few seconds, stop, open the meeting and press Play. We measured the sandbox on macOS 15: without
com.apple.security.network.server, listening on 127.0.0.1 is refused with "Operation not permitted", even with
com.apple.security.network.client.

From 1.3.0, Kitokey sends a short technical report by default when something goes wrong: the version used, the kind of
computer and the error met, never anything of a meeting. It goes through our server to Bugsink, in Europe, which
deletes it after 60 days. It is turned off in Settings, « Privacy ».
