# The sentences that say nothing leaves, and their new words

**Accepted** 2026-12-24 with [the boards](README.md) · read on `main` at `84bbd1c7`: the line numbers are that commit's.

The rule: a sentence speaks of the meetings, and stays true when an online service is chosen. **False**: untrue as soon as
reports are sent automatically, or untrue already. **Too wide**: true where it stands, but it promises more than it should.
The non-breaking spaces of the source are kept.

## The app (`modules/shell/src/words`)

| Place | | Today, FR / EN | New, FR | New, EN |
|---|---|---|---|---|
| `window/settings.rs:744`, `553`, `place_nothing_leaves` | False | Rien ne quitte cet ordinateur. / Nothing leaves this computer. | Rien de vos réunions ne part pour cette étape. | Nothing from your meetings leaves for this step. |
| `window/list.rs:698`, `539`, `confidential_says` | False | Rien ne quitte cet ordinateur / Nothing leaves this computer | Cette réunion reste sur cet ordinateur | This meeting stays on this computer |
| `window/settings.rs:758`, `567`, `place_confidential` | False | Réunion confidentielle : rien ne quitte cet ordinateur. / Confidential meeting: nothing leaves this computer. | Réunion confidentielle : elle reste sur cet ordinateur. | Confidential meeting: it stays on this computer. |
| `window/first_run.rs:89`, `70`, `first_title` | False | Tout reste sur cet ordinateur. / Everything stays on this computer. | Vos réunions restent sur cet ordinateur. | Your meetings stay on this computer. |
| `window/first_run.rs:90`, `71`, `first_lead`, last sentence | False | Rien n’est envoyé nulle part. / Nothing is sent anywhere. | Un service en ligne ne sert que si vous le choisissez. | An online service is used only if you choose one. |
| `window/minutes.rs:449`, `353`, `dates_says`, last sentence | False | Rien ne quitte cet ordinateur avant que vous choisissiez où. / Nothing leaves this computer until you choose where. | Aucune date ne part avant que vous choisissiez où. | No date leaves until you choose where. |
| `window/list.rs:638`, `479`, `destinations_said`, second sentence | False | Rien n’est envoyé sans votre demande. / Nothing is sent unless you ask. | Aucun compte rendu n’est envoyé sans votre demande. | No summary is sent unless you ask. |
| `window/minutes.rs:406`, `310`, the voices, last sentence | Too wide | Sur cet ordinateur, rien ne part. / On this computer, nothing leaves. | Tout se fait sur cet ordinateur. | It’s all done on this computer. |
| `window/list.rs:512`, `models_unused_confidential`, English only | Too wide | Everything stays on this computer. | (unchanged) | The meeting stays on this computer. |

Kept: `none_folder`, `share_confidential`, `failures.rs:100-101`, `minutes.rs:164` and `168`, which name the meeting or the host.

## The Mac's requests (`modules/install/mac/words.json`)

The last sentence of both, microphone and sound.

| Today, FR / EN | | New, FR | New, EN |
|---|---|---|---|
| Rien ne quitte votre Mac. / It stays on your Mac. | False, already so with a transcription service | Le son reste sur votre Mac, sauf si vous choisissez un service en ligne. | The sound stays on your Mac unless you choose an online service. |

## The site (`modules/site/src/lib/landing.mjs`)

| Lines FR, EN | | Today, FR / EN | New, FR | New, EN |
|---|---|---|---|---|
| 24, 25 | False | Rien ne quitte votre ordinateur. / Nothing leaves your computer. | Vos réunions restent sur votre ordinateur, sauf si vous en décidez autrement. | Your meetings stay on your computer unless you decide otherwise. |
| 30, 31 | False: the relay is ours | Aucun serveur Kitokey / No Kitokey server | Aucun compte à créer | No account to create |
| 120, 129, `lead`, its start | False | Pas de serveur Kitokey, pas de compte. Ce qui reste sur votre ordinateur, et ce qui n’en sort que si vous le décidez. / No Kitokey server, no account. What stays on your computer, and what leaves it only if you decide so. | Pas de compte. Ce qui reste de vos réunions sur votre ordinateur, et ce qui n’en sort que si vous le décidez. | No account. What stays on your computer from your meetings, and what leaves it only if you decide so. |
| 123, 132, `leaves` | Too wide | Rien de ceci n’est activé au départ. / None of this is on at first. | (unchanged, true of its list; say beside it that the error reports are on at first) | (the same) |
| 125, 134, `proof` | Open: to settle with the privacy policy | Zéro traceur / Zero trackers | Vos réunions jamais lues par nous | Your meetings never read by us |
| 157, 168 | False | rien ne part jamais tout seul / nothing ever leaves on its own | un compte rendu ne part jamais tout seul | a summary never leaves on its own |
| 205, 216 | False: the relay is ours | Kitokey n’a pas de serveur et ne demande pas de compte. / Kitokey has no server and asks for no account. | Aucune réunion ne passe par nous, et aucun compte n’est demandé. | None of your meetings goes through us, and no account is asked for. |

`words.mjs:11-12` is kept. The `keeps` lines (137, 225) cite « no server, no telemetry »: to bring in line with the written decision.

## The README and the stores

| Place | | Today | New, FR | New, EN |
|---|---|---|---|---|
| `README.md:3` | Too wide: false with a service | and never leave your machine | (English only) | and stay on your machine, unless you decide otherwise |
| `docs/store/listing.md:45`, caption 4 | False | rien n'est envoyé / nothing is sent | le son de vos réunions n'est pas envoyé | the sound of your meetings isn't sent |
| `docs/store/listing.md:183`, the proof | False: the relay is ours | it has no account or server | | it has no account, and no meeting goes through us |
| `docs/store/shots`, texts and images | To make again | they show the app's sentences | | |

Kept, since they speak of the meetings: `listing.md:58-60` and `97-100`, `mac-listing.md:45-47` and `80-83`.

## The privacy policy (`docs/privacy.md`)

| Lines EN, FR | | Today | New, FR | New, EN |
|---|---|---|---|---|
| 21-22, 127-128 | False | it has no account and no server of ours, and it sends nothing anywhere unless you chose to / il n'a ni compte ni serveur à nous, et il n'envoie rien nulle part sauf si vous l'avez choisi | il n'a pas de compte, et rien d'une réunion ne part sauf si vous l'avez choisi. Quand il rencontre un problème, il envoie un rapport technique, que vous pouvez désactiver. | it has no account, and nothing of a meeting leaves unless you chose to. When it runs into a problem it sends a technical report, which you can turn off. |
| 45-46, 151-152 | False | Something leaves only when you do one of these / Quelque chose ne part que si vous faites l'un de ces choix | Quelque chose d'une réunion ne part que si vous faites l'un de ces choix | Something of a meeting leaves only when you do one of these |
| the table and the diagram | To add | | Une ligne : rapport d’erreur, la liste fermée de PDR-0014, son hôte, sa durée de conservation. À part : notre relais reçoit l'adresse IP, comme pour toute connexion ; il ne la garde pas et ne la transmet pas. | One row: the error report, PDR-0014's closed list, its host, how long it is kept. Apart: our relay receives the IP address, as with any connection; it doesn't keep it or pass it on. |
| 82-83, 190-192 | Contradicted | we receive no data about you. Should telemetry ever exist, it will be off until you turn it on / nous ne recevons aucune donnée sur vous. Si une télémétrie existait un jour, elle resterait coupée tant que vous ne l'activez pas | to write again after PDR-0014 | the same |

## Written decisions this contradicts

To amend before the sending is built: PDR-0003, decision 1 (« possible, never on by default ») and decision 3, with rule 1 of
`docs/project/rules/security.md`; PDR-0001, ADR-0017 and ADR-0022 (« no server of ours »); and `docs/privacy.md:82-83`, a promise
already published in both languages.

*Not read*: what the CNIL and the ePrivacy directive require, and what the stores' privacy forms ask for such a report.
