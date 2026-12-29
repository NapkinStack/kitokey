# Kitokey — the Microsoft Store's listing

The words Partner Center is given, kept here (D57, [PDR-0004](../pdr/0004-windows-through-the-microsoft-store.md)).
They say [PDR-0001](../pdr/0001-wholeheard-open-on-linux-paid-on-macos-and-windows.md)'s promise,
and claim only what the product does today. The trial's terms are
[PDR-0005](../pdr/0005-on-windows-the-trial-ends-without-locking-the-meetings.md)'s, said as
[Store Policies](https://learn.microsoft.com/en-us/windows/apps/publish/store-policies) §10.8.4
asks. Privacy policy's URL, each listing its language's: <https://kitokey.com/en/privacy/> and
<https://kitokey.com/fr/privacy/>, the site's own copy of docs/privacy.md (D114, open since 2026-11-28). Support page's URL:
<https://github.com/NapkinStack/kitokey/blob/main/docs/support.md>.

## Screenshots

Made by the window's e2e, scenario CH `store_shots_microsoft` (D103), from meetings invented for it — nothing of a real
one —, in French then in English, light, at 1920 × 1080: Microsoft's page asks « 1366 x 768 pixels or larger »,
a `.png` of at most 50 MB, shown « in order », each with a caption of at most 200 characters
([*App screenshots, images, and trailers for MSIX app*](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/screenshots-and-images),
read on 2026-11-20, D103's section of [cycle 11](../project/cycles/11-kitokey-on-sale-and-out-of-the-app.md#d103)).
The run writes them to `store/<en|fr>/<n>-<what>.png` in its screenshots' folder, and checks their count, order and
size; they are uploaded for each language in this order. The order puts the benefit first — Microsoft's first
image « especially representative and appealing » —, and each caption says what the buyer gets, not the
screen's name (the coordinator's ruling, 2026-11-20). Nothing is added to the images: no logo, no text. What
matters stays in their top two-thirds, the bottom third being where the Store may lay its own text.

The four shots of D103's criterion 1, as the decider amended it (2026-11-21 ~03:00): meetings a prospect who
runs back-to-back calls recognises at a glance. Their captions, the decider's « ok, on valide comme tu proposes »
(2026-11-21 ~03:30), [#1073](https://github.com/NapkinStack/kitokey/pull/1073). Shot 2 is a meeting while it
records, its time large and both sides' levels (#1076, #1112, #1126); its caption, the coordinator's acceptance
(2026-11-22), for the decider.

The shots to upload are those of 2026-12-28, in [`shots/en/`](shots/en/) and [`shots/fr/`](shots/fr/), made once on
the finished screens, on `f6de23a1` of [#2030](https://github.com/NapkinStack/kitokey/pull/2030) (D258). Shot 1's
transcript names who spoke, as its owner named them (#1205, D131); shots 1 and 3 draw the meeting's waveform. Shot 2
is a minute into its recording, both meters drawn from a seed the run reports (`STORE_SEEDS`); shot 3 shows the
search's results under their group headings (D127a); shot 4 shows what stays on the transcription's card whole (D176).
Each shot's words, as its page drew them, sit beside it as `<n>-<what>.txt`: `tests/words.rs` reads them (D145, D152,
D160, D137).

| # | File | Caption (English) | Légende (français) |
|---|---|---|---|
| 1 | `1-meeting.png` | No bot joins your calls: Kitokey records on your computer, then writes the minutes with decisions, actions and who does what. | Aucun robot ne rejoint vos appels : Kitokey enregistre sur votre ordinateur, puis rédige le compte rendu avec les décisions, les actions et qui fait quoi. |
| 2 | `2-recording.png` | Records any call, in any app: your voice and the others', each heard on its own. You see it recording, with the time and both levels. | Enregistre n'importe quel appel, dans n'importe quelle application : votre voix et celle des autres, chacune à part. Vous le voyez enregistrer, avec le temps et les deux niveaux. |
| 3 | `3-list.png` | Every meeting with a client, in one search. | Toutes vos réunions avec un client, en une recherche. |
| 4 | `4-settings.png` | By default, transcription runs on your computer: the sound of your meetings isn't sent. An online service stays your choice. | Par défaut, la transcription se fait sur votre ordinateur : le son de vos réunions n'est pas envoyé. Un service en ligne reste votre choix. |

## English

**Name.** Kitokey

**Short description.** Be in the meeting. The minutes write themselves, on your computer.

**Description.**
Stay in the conversation: Kitokey records your call, transcribes it and writes its minutes, with
highlights, actions and key points. The minutes are written by an AI language model, on your computer by
default. No bot joins your meeting, and no account is asked for.

Your meetings stay on your computer. Transcript and minutes are made there by default. If you
prefer a service you trust, you choose it, with your own key, and you see where a meeting goes
before anything is sent. A meeting you say confidential is never given to an
online service, and nothing you send from it leaves before you confirm once more.

You tell the other participants that you are recording: Kitokey shows them nothing, and reminds
you to.

**Free trial.** Try Kitokey for free, for 14 days and 10 meetings, whichever comes last. Settings
show what is left. Once the trial is over, you buy Kitokey to record new meetings. Every meeting
you made stays yours: you can still read it, play it, correct it and copy its minutes.

**What it downloads, before you buy.** To transcribe on your computer, Kitokey downloads its speech model,
Whisper large-v3-turbo (874 MB), from Kitokey's own storage or Hugging Face, when you click to get it. To write minutes on your
computer, it downloads its summary engine's model on your click too, and checks it before use. Kitokey
recommends a summary model for your computer's memory: Qwen3 4B (2.5 GB) with 8 GB, Gemma 4 12B (7.0 GB) with 12, 16 or 24 GB,
Gemma 4 26B-A4B (14.4 GB) with 32 GB or more. You may choose another, Qwen3 14B (9.0 GB) too.
To tell the voices apart, it downloads two small files (34 MB).
Choose a service instead, and neither the speech nor the summary model is needed.

**Features.**
- Records your microphone and your computer's sound, in any call application
- No bot in the call, no account
- Transcript and minutes on your computer by default
- Actions listed by who, what and by when
- Dates said in the meeting go to your calendar: Google Calendar or a calendar file (.ics)
- Send the minutes to your team on Slack or Discord, or export them to PDF, only when you decide
- Tells the other participants' voices apart, so you know who said what
- Transcribes English, French, German, Spanish, Italian, Portuguese, Dutch and Arabic
- Listen again from any line; correct a line of the transcript
- Minutes copied in one click, to paste where you write
- A confidential meeting is transcribed and written up on this computer alone

## Français

**Nom.** Kitokey

**Description courte.** Soyez dans la réunion. Le compte rendu s'écrit tout seul, sur votre
ordinateur.

**Description.**
Restez dans la conversation : Kitokey enregistre votre appel, le transcrit et en écrit le compte
rendu, avec les points saillants, les actions et les points clés. Le compte rendu est rédigé par un modèle de langage
(IA), sur votre ordinateur par défaut. Aucun robot ne rejoint votre réunion, et aucun compte n'est
demandé.

Vos réunions restent sur votre ordinateur. La transcription et le compte rendu s'y font par défaut.
Si vous préférez un service en qui vous avez confiance, vous le choisissez, avec votre propre clé,
et vous voyez où part une réunion avant tout envoi. Une réunion dite confidentielle n'est jamais confiée
à un service en ligne, et rien de ce que vous en envoyez ne part avant une confirmation de plus.

C'est à vous de prévenir les autres participants que vous enregistrez : Kitokey ne leur montre
rien, et vous le rappelle.

**Essai gratuit.** Essayez Kitokey gratuitement pendant 14 jours et 10 réunions, jusqu'à ce que les
deux soient atteints. Les Réglages indiquent ce qu'il en reste. Une fois l'essai terminé, vous
achetez Kitokey pour enregistrer de nouvelles réunions. Toutes vos réunions restent à vous : vous
pouvez toujours les lire, les écouter, les corriger et copier leur compte rendu.

**Ce qu'il télécharge, avant l'achat.** Pour transcrire sur votre ordinateur, Kitokey télécharge son modèle de
parole, Whisper large-v3-turbo (874 Mo), depuis le stockage de Kitokey ou Hugging Face, quand vous cliquez pour l'obtenir. Pour écrire le
compte rendu sur votre ordinateur, il télécharge le modèle de son moteur de rédaction, sur votre clic aussi, et le
vérifie avant utilisation. Kitokey recommande un modèle de rédaction selon la mémoire de votre ordinateur : Qwen3 4B (2,5 Go) avec
8 Go, Gemma 4 12B (7,0 Go) avec 12, 16 ou 24 Go, Gemma 4 26B-A4B (14,4 Go) avec 32 Go ou plus. Vous pouvez en choisir un autre, Qwen3 14B (9,0 Go) aussi.
Pour distinguer les voix, il télécharge deux petits fichiers (34 Mo). Choisissez plutôt un service, et ni le modèle
de parole ni celui de rédaction n'est nécessaire.

**Fonctionnalités.**
- Enregistre votre micro et le son de votre ordinateur, dans toute application d'appel
- Pas de robot dans l'appel, pas de compte
- Transcription et compte rendu sur votre ordinateur par défaut
- Actions rangées par qui, quoi et pour quand
- Les dates dites en réunion vont dans votre agenda : Google Agenda ou un fichier d'agenda (.ics)
- Envoyez le compte rendu à votre équipe sur Slack ou Discord, ou exportez-le en PDF, seulement quand vous le décidez
- Distingue les voix des autres participants, pour savoir qui a dit quoi
- Transcrit le français, l'anglais, l'allemand, l'espagnol, l'italien, le portugais, le néerlandais et l'arabe
- Réécoutez depuis une ligne ; corrigez une ligne de la transcription
- Compte rendu copié en un clic, à coller là où vous écrivez
- Une réunion confidentielle est transcrite et rédigée sur cet ordinateur seulement

## Partner Center — the submission's other fields

Decided on 2026-11-21 by the coordinator as store-listing lead, or by the decider where it says so; Microsoft's
pages read the same day (ines, D103). Each field is entered in Partner Center, not in the package.

| Field | Value | Why, and its source |
|---|---|---|
| State of the submission | Sent to certification on 2026-12-29, for the private audience, to be published by hand; nothing is published | Sent by the coordinator with the decider's agreement, 2026-12-29 |
| Listing languages | English (`en-us`), French (`fr-fr`) | The package's languages (`modules/install/windows/AppxManifest.xml.in`): one listing each |
| Store icon | [`store-icon-300.png`](store-icon-300.png), 300 × 300, uploaded in both languages at the next submission: the one sent on 2026-12-29 has none, and is not cancelled for it | « We strongly recommend that you provide this image »; without it « the Store will use the image from your app package », 150 px at most here ([logos](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/screenshots-and-images), page of 2026-08-24, read 2026-12-29). Drawn from `modules/shell/icons/kitokey.svg` with the command of `modules/shell/scripts/icons.sh`, at 300 px |
| Category | Productivity, no subcategory | [Categories](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/categories-and-subcategories): Productivity has none; « Specifying a category is required » |
| Privacy policy | <https://kitokey.com/en/privacy/> (English), <https://kitokey.com/fr/privacy/> (French): the site's copy of docs/privacy.md (D114). To the question on personal information, the answer is **Yes** | Required: a desktop app « inherently ha[s] access to Personal Information », and Kitokey records the microphone ([Store Policies](https://learn.microsoft.com/en-us/windows/apps/publish/store-policies) 10.5.1). « If you answer **Yes**, a privacy policy is required » ([support info](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/support-info), read 2026-12-28) |
| Technical error reports | From 1.3.0, Kitokey sends a short technical report by default when something goes wrong. Said in the privacy policy and in the notes for certification below: Partner Center has no field for it | No diagnostics form in [support info](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/support-info) nor in the [product declarations](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/product-declarations), read 2026-12-28. What the report holds: [PDR-0014](../pdr/0014-technical-error-reports-are-sent-by-default-until-the-person-turns-them-off.md) |
| Website | <https://kitokey.com/en/> (English), <https://kitokey.com/fr/> (French) | Optional; « a page on your own website, not your app's web listing in the Store » ([support info](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/support-info)) |
| Support contact | <https://github.com/NapkinStack/kitokey/blob/main/docs/support.md>, which gives `support@kitokey.com` | The decider: « Une page de support »; the address, « Ok on valide support@kitokey.com » (2026-11-21 ~12:05), the same for support and for data requests (`privacy.md`); the mailbox's reception confirmed before submission |
| System requirements | Left empty: the package alone asks Windows 10, version 2004, or later | Optional ([system requirements](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/system-requirements)). Memory and disk come from D105's measure of the release build, once run; the package already asks Windows 10, version 2004 (10.0.19041) or later |
| « This product has been tested to meet accessibility guidelines » | Not checked | D106 is a first pass by the keyboard, not an audit; checked when a sheet holds it |
| « This product incorporates generative AI features » | Checked | The coordinator, 2026-11-21: an LLM writes the minutes. [Store Policies](https://learn.microsoft.com/en-us/windows/apps/publish/store-policies) 11.16, *Live Generative AI Content*: the use is disclosed in the description (above), and users can report a minutes' content to `support@kitokey.com` ([support](../support.md)) ([product declarations](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/product-declarations)) |
| « … make purchases, but does not use the Microsoft Store commerce system » | Not checked | The Store sells the licence (`licence.rs`, `StoreContext`) |
| Alternate drives; OneDrive backups | Left as Partner Center checks them | Nothing in the product depends on either |
| Age rating (IARC) | The questionnaire's version 10.4, category « All other app types ». Ratings-relevant content in the package: no. Users interact or exchange content: no. Online content: **yes**, the minutes an AI writes; its violence, sexuality, language, controlled substances: no. Age-restricted products: no. Location shared: no. Digital goods: **yes**, the licence bought from within Kitokey; random items: no. Cash rewards: no. Web browser or search engine: no. News or educational: no. Rating board or physical media: no. Result: PEGI 3+, ESRB Everyone, USK 0, Brazil 14 | Honesty first (the coordinator). As entered and saved in Partner Center by the coordinator, 2026-12-29. « Online content » is yes because its question names AI-generated content; « digital goods », because its help box names an app that adds features when upgraded to a premium edition. The public page lists none of these questions ([age ratings](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/age-ratings), page of 2026-08-23, read 2026-12-29); Microsoft shares « your publisher display name and email address with IARC » |
| Copyright | © 2026 c12c | The decider (company c12c, trade name NapkinStack); 200 characters at most |
| Licence terms | Microsoft's standard application licence terms | The decider. The Store's binary is distributed by its copyright holder under them while the source stays GPL with a CLA ([PDR-0001](../pdr/0001-wholeheard-open-on-linux-paid-on-macos-and-windows.md)); marc checks no third-party dependency forbids it |
| Version | 1.3.0 | The version that goes to both stores; 1.2.0 goes to neither (the decider, 2026-12-28) |
| Free trial | Unlimited, in the Store | Kitokey's own trial counts days and meetings, which the Store's cannot (the decider, 2026-11-20, cycle 11). Saved in the submission's draft, 2026-12-29 |
| Price | Paid once, in two groups of markets. « Default », 45 markets: base 49.99 USD. « Euro », 22 markets, base 49,99 EUR, France's: Austria, Belgium, Bulgaria, Croatia, Cyprus, Estonia, Finland, France, Germany, Greece, Ireland, Italy, Latvia, Lithuania, Luxembourg, Malta, Monaco, Netherlands, Portugal, Slovakia, Slovenia, Spain. For the four months of the launch; then 69.99 USD and 69,99 EUR. Each base price is the launch price, with a scheduled price change to the second one; never a sale. The end date is not decided: it follows the first day of sale | [PDR-0009](../pdr/0009-kitokey-sells-to-professionals-whose-client-calls-are-confidential.md), decision 3, amended on 2026-12-29. A scheduled change raises the price « without displaying it as a change in the Store », while a sale shows « strikethrough pricing » ([sales](https://learn.microsoft.com/en-us/windows/apps/publish/put-apps-and-add-ons-on-sale), page of 2025-08-21, read 2026-12-29). The base price is chosen among price tiers; a free amount is for a single market's own price ([scheduled changes](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/schedule-pricing-changes), page of 2026-08-17, read 2026-12-29). Seen in Partner Center by the coordinator, 2026-12-29: 49.99 and 69.99 are dollar tiers; for France the tiers are 49,49 and 49,99, then 69,49 and 69,99. One dollar base for every market would have given 52,99 € in France, hence two groups. From the base, Microsoft sets each market's price: in the euro group it goes from 41,99 € (Monaco) to 51,99 €, 49,49 € in Germany, 51,49 € in Ireland, and is 49,99 € in France, Austria, Estonia and Slovakia alone. So no text says « 49,99 € » for the whole euro area. « You are required to select a base price for your app »; a market's own price replaces it there ([price and availability](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/price-and-availability), page of 2026-12-16, read 2026-12-27). Saved in the submission's draft with no sale, 2026-12-29 |
| Countries | 67 markets, decided by the decider on 2026-12-29: the 68 of Microsoft's « Microsoft-managed countries and regions », less Russia and Belarus, plus India. Future markets: no | Where Microsoft collects and remits the tax; elsewhere it is the developer's « sole responsibility » ([tax details](https://learn.microsoft.com/en-us/partner-center/tax-details-marketplace), page of 2026-11-03, read 2026-12-29). Russia and Belarus: left out by caution, for the sanctions. India: « Microsoft-Managed » for consumer sales. Assumption: that page speaks of the Marketplace and does not name the Microsoft Store; we take its list as the Store's |
| Release date | By hand, once the certification has passed; the day is owed by the decider, typed in Partner Center | The submission sent on 2026-12-29 is published by hand. The same page: as soon as the certification passes by default |
| Release notes | Left blank on the first submission; from the second on, the version's own, in both languages, 1500 characters at most | « leave this field blank » ([listing's fields](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/add-and-edit-store-listing-info), page of 2026-12-18, read 2026-12-27) |
| Visibility | First a **private audience**: the decider and the three users; public only once [its test](private-audience-test.md) has heard both tracks of a real call on Windows (the coordinator, 2026-11-21). *Discoverability* stays at its default, « Make this product available and discoverable in the Store » | A smoke test of install, licence and trial from the real Store. Each person given by the email of a *personal* Microsoft account ([visibility](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/visibility-options)) — entered in Partner Center, never here. With a private audience, *Discoverability* « only appl[ies] to people in your private audience »: they alone find Kitokey in the Store's search. The submission sent on 2026-12-29 has the private audience |
| Seller details | The company's verification: done, said by the decider, 2026-12-28 | A trader under the Digital Services Act verifies the company (a DUNS number or a business document) and gives customer contact details ([company verification](https://learn.microsoft.com/en-us/windows/apps/publish/store-business-verification-reqs)) |
| Payout and tax profiles | Seen in Partner Center by the coordinator, 2026-12-29: tax profile « Complete » (treaty: « True »), bank profile « Complete », their assignment sent; « Verification status » still « Not started ». The rate withheld on royalties is shown nowhere | The submission was sent on 2026-12-29, the verification « Not started » that day. Owed: the verification's end, read again there before the first sale |

**Search terms** — no pricing term (Store Policies 10.1.3); at most seven, of 40 characters each, 21 words in all
(read on Partner Center's page by the coordinator, 2026-12-29):

| English | Français |
|---|---|
| AI meeting notes · AI note taker · meeting transcription · meeting recorder · meeting minutes · speech to text · offline transcription | compte rendu de réunion · prise de notes IA · transcription réunion · enregistreur de réunion · transcription audio · transcription hors ligne · notes de réunion |

**Restricted capability** — Partner Center asks how each one is used ([capability
declarations](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/app-capability-declarations)):

> `runFullTrust`: Kitokey is a desktop application (Tauri, Win32). It records the microphone and the computer's
> own sound during a call the user starts, transcribes it with a local speech model, and keeps
> each meeting as files in the user's Documents folder. These need a full-trust process.

**Notes for certification**:

> Kitokey records a meeting from its window or its bar: « Record », then « Stop recording ». No account is needed.
> The transcript needs a speech model, offered at first start and downloaded only on a click (874 MB,
> Kitokey's own storage or Hugging Face). The minutes need a summary model, downloaded only on a click too (2.5 GB, 7.0 GB or
> 14.4 GB, the one recommended for the computer's memory; 9.0 GB for one more the user may choose) and run on the computer by Kitokey's own engine. Telling the voices apart needs two
> small files (34 MB), downloaded the same way. Until a summary model is here, the transcript is made and the window says the
> minutes wait. The trial is Kitokey's own — 14 days and 10
> meetings, whichever comes last —, shown in Settings; the Store's trial is set to « Unlimited » and the Store
> sells the licence. Kitokey starts with Windows only when the user turns it on in Settings.
> From 1.3.0, Kitokey sends a short technical report by default when something goes wrong: the version used, the kind of
> computer and the error met, never anything of a meeting. It goes through our server to Bugsink, in Europe, which
> deletes it after 60 days. It is turned off in Settings, « Privacy ».

## What holds each promise

Not for Partner Center: for whoever reads this listing before it is submitted (D103). Each promise of the text
above points to what holds it in the product — a scenario of the shell's window e2e (`scripts/e2e_window.py`,
by its letter and function), a module's tests, or a decision. A promise nothing holds is no promise to make.

| Promise | Held by |
|---|---|
| Records your microphone and your computer's sound, in any call application | `capture`: `tests/session_audio_v2.rs`, `tests/call.rs` (Linux's graph); contract `session-audio`. **On Windows**: the default input and the default output's sound through cpal, with no automated test — held by the [private audience's test](private-audience-test.md), step 6, a real call recorded from the Store's install, both tracks heard (#482), before Kitokey goes public (the coordinator, 2026-11-21) |
| No bot in the call, no account | Kitokey records the computer's own sound and joins nothing; it has no account, and no meeting goes through us ([PDR-0001](../pdr/0001-wholeheard-open-on-linux-paid-on-macos-and-windows.md), [privacy policy](../privacy.md)) |
| Transcript and minutes on your computer by default | AH `context_gaps` (« in private mode the context goes to Whisper and Kitokey's own engine on this computer alone »); Y `first_run` (D58) |
| A service only if you choose it, with your own key; where a meeting goes seen before it is sent | Z `service_named` (its host agreed to first); CB `key_kept_to_its_host` (#964); AG `corrections_gated` |
| A confidential meeting never given to an online service; what is sent from it confirmed once more | AA `confidential_kept`, AI `confidential_every_way` (D60), `confidential_sent` (PDR-0007, amended) |
| Kitokey reminds you to tell the others you record | AM `announced` (D50, D90) |
| Actions listed by who, what and by when | AK `actions_rows` (D46) |
| Dates said in the meeting go to your calendar: Google Calendar or a calendar file (.ics) | EQ `calendar_and_details` (D264): the dates ticked, then the browser or the file asked for; both are stand-ins there. The file itself: `export`'s `tests/ics.rs`, read back by a parser. Google's link: `shell`'s `tests/dates.rs`, its address alone. **Not automated**: Google's page taking the link — the [private audience's test](private-audience-test.md), step 8 |
| Send the minutes to your team on Slack or Discord, or export them to PDF, only when you decide | CL `summary_sent` (D110: on the user's gesture, what leaves said before a first send), its sender played; `send`'s `tests/bodies.rs`, what each service is given. ME `meeting_exported` (D121), its file played; `export`'s `tests/pdf.rs`, the real PDF. « Exporter chaque compte rendu » is off until a folder is chosen, writes Markdown on this computer and sends nothing (CF `summaries_to_a_folder`). **Not automated**: a message received by Slack or Discord — the same test, step 9 |
| Tells the other participants' voices apart, so you know who said what | DX `voices_on_the_lines` (D202: each line its voice, a name given once), its voices written by the test. The engine: `voices-bench.yml`, on a call of synthetic voices, on Linux, run when the step changes. **Not automated**: real voices of a real call |
| Transcribes English, French, German, Spanish, Italian, Portuguese, Dutch and Arabic | `spoken::OFFERED`, the eight languages Settings offer; AC `meeting_language` (D65: the language chosen is told to the engine, English and German tried, the engine played). A run transcribes French alone, spoken by synthetic voices (`macos-app.yml`). **Not automated**: a real person's speech, in any of the eight, and the seven others at all; they rest on Whisper's own list of languages |
| Listen again from any line; correct a line of the transcript | R, in `main()`'s sections (D26); AB `transcript_corrected` (D62) |
| Minutes copied in one click, to paste where you write | AJ `minutes_copied` (D45, D109) |
| A free trial of 14 days and 10 meetings, what is left shown in Settings | AW `trial_left` (D83, [PDR-0005](../pdr/0005-on-windows-the-trial-ends-without-locking-the-meetings.md)); `tests/trial.rs`; the real Store's licence by `modules/install/windows/trial.ps1` alone, on a person's Windows, and the private audience's first install |
| After the trial, every meeting still read, played, corrected and copied | AV `trial_over` (D83) |
| The minutes written on the computer by Kitokey's own engine alone; the speech model and the summary engine's model downloaded on a click | DQ `kitokey_llm_written` (D219: another local engine answering is asked nothing); DR `kitokey_llm_fetched` (D143: offered with its size and host, fetched on a click, its sum checked); `model::DEFAULT` (874 MB, `huggingface.co`); `registry/models.json`'s `llm` (2,497,280,256, 6,975,879,296, 14,439,363,584 and 9,001,752,960 bytes, `huggingface.co`) |
| The screenshots: four a language, at Microsoft's size | CH `store_shots_microsoft` (D103) |

