# Kitokey: privacy policy / politique de confidentialité

Last changed / dernière modification: 2026-12-28. Publisher / éditeur: c12c (NapkinStack).
[English](#english) · [Français](#français)

```mermaid
flowchart LR
    M["Your microphone,<br/>your computer's sound"]:::here --> W["Kitokey,<br/>on your computer"]:::here --> F["Your meetings folder"]:::here
    W -. "only for the service you chose" .-> S["A service you named"]:::out
    W -. "only when you click" .-> D["Kitokey's store on Cloudflare,<br/>huggingface.co"]:::out
    W -. "when Settings open: the list of models" .-> L["raw.githubusercontent.com"]:::out
    W -. "after a problem, unless you turned it off" .-> B["Error reports:<br/>kitokey.com, then Bugsink"]:::out
    W -. "only when you send it" .-> C["A channel you set up:<br/>Slack, Discord, a webhook"]:::out
    classDef here fill:#065f46,color:#fff
    classDef out fill:#7c2d12,color:#fff
```

**Legend.** Green: your computer · red: outside it, reached only on your choice, but for the lists of models, read when Settings open, and the error reports: neither carries anything of a meeting.

## English

**In one sentence.** Kitokey keeps your meetings on your computer; it has no account, and
nothing of a meeting leaves unless you chose to.

### What it records and where it keeps it

| What | Where |
|---|---|
| The sound of a meeting: your microphone and what your computer plays, as two tracks | Your meetings folder: `Documents/Kitokey` unless you choose another (on a Mac, inside Kitokey's own folder, named below); if you used Kitokey under its earlier name, Wholeheard, they stay in `Documents/Wholeheard` |
| Its transcript, its minutes, the context you wrote for it, its language, your corrections, the names you gave its speakers | The same folder, beside the sound |
| Your settings | Your user's configuration folder |
| The key of a service, if you gave one | Your system's keyring, under `com.napkinstack.Kitokey`: never in a file |
| The webhook address of a channel you set up to send summaries to | The same keyring, under the same name: never in a file, never shown again in full |
| Which summary you sent, to which channel's name, and when, never its address | `sends.json`, beside your settings |
| Each new summary, if you turned on « Export every summary », never a confidential meeting's | The folder you chose: if a service syncs or shares it, it goes where that folder goes |
| Downloaded speech models, and the summary engine's model | Your user's data folder |
| Logs: steps, durations, hosts, models and failures, never a word of a meeting nor a key | Your user's state folder (on Windows, the application's data) |
| What the window's web engine keeps for itself: its cache and its own storage, with no meeting and no setting | On Linux, `~/.local/share/com.napkinstack.Kitokey` |

On a Mac, macOS gives Kitokey a folder of its own, `~/Library/Containers/com.napkinstack.Kitokey`. Your
settings, the models and the logs are in it. So are your meetings, unless you chose another folder for them:
they are not in the `Documents` folder you see in the Finder.

Nothing is recorded until you start a recording. Telling the other participants that you are
recording is yours to do: Kitokey shows them nothing. It reminds you, and you may turn the
reminder off.

### What leaves your computer, and to which host

By default, nothing of a meeting. Kitokey hears and writes on your computer. Beside the
[error reports](#error-reports), something leaves only when you do one of these:

| Your choice | What is sent | To |
|---|---|---|
| A service to transcribe | The meeting's sound, and its context and language | The service you chose: `openrouter.ai`, `api.mistral.ai`, or the address you typed |
| A service to write the minutes | The transcript, the names you gave its speakers and the context | The service you chose: `openrouter.ai`, `api.openai.com`, `api.mistral.ai`, or the address you typed |
| A service to tell the voices apart | The call's sound, never your microphone's, once you said how many people were talking to you; that number too, when the service takes it (Together's address) | The service you chose: `openrouter.ai`, which passes it on to the company that runs the model, `api.mistral.ai`, or the address you typed |
| Open that service's form in Settings, OpenRouter chosen | A request for its list of models, without your key | `openrouter.ai` |
| OpenRouter chosen to transcribe: Settings opened, or a transcript made again with it checked (whether the model you chose is still offered, with no click) | A request for its list of transcription models, without your key, nothing from your meetings | `openrouter.ai` |
| Check the service chosen to transcribe (« Check and save », a click) | Your key, if you gave one, with a request for its list of models (not at an address you typed), then with one second of a made-up sound; nothing from your meetings | That service |
| Check the service chosen for the voices (« Check and save », a click) | Your key, if you gave one, with a few seconds of made-up speech; nothing from your meetings | That service |
| Check the service chosen for the minutes (« Check and save », a click) | Your key, if you gave one, with a request for its list of models (not at an address you typed), then with a short sample; nothing from your meetings | That service |
| At the first start, « Download (x GB) » on the first screen, its total size said first (a click) | A request for each default model's file: the transcription's, the summary engine's and the voices' two files; one that was cut (Kitokey quit, the network lost, an error from the server or the disk) is resumed at the next start, one you cancelled is not | The same hosts as a speech model's, below, in the same order |
| Download a speech model (a click) | A request for that file; one that was cut (Kitokey quit, the network lost, an error from the server or the disk) is resumed at the next start | Kitokey's signing service on Cloudflare Workers (the host the button names), then Kitokey's store, `*.r2.cloudflarestorage.com` (Cloudflare R2); when they refuse, `huggingface.co`, then its file host after the redirect, `*.hf.co` |
| Download the summary engine's model (a click) | A request for that file, resumed the same way | The same hosts, in the same order |
| Download the voices' two files (34 MB), offered in Settings › Engines, and on a meeting's page once you said how many people were talking to you, their size said first (a click) | A request for each of these files, never the number nor anything of the meeting, resumed the same way | The same hosts, in the same order |
| Open Settings (the list of models read again, with no click) | A request for that file and its signature | `raw.githubusercontent.com` |
| Send a summary to a channel (« Send… » on a meeting's page, then its name; before a first send to it, and every time for a confidential meeting, « Send » once more) | The meeting's title, its summary and its actions, never the sound, never the transcript | The webhook address you pasted for that channel in Settings: Slack, Discord, or another webhook |
| Add a date to Google Calendar (« Dates mentioned », a date ticked, then « Open in Google Calendar ») | The action's words and who, its date, the passage and the meeting's name, in the link | `calendar.google.com`, in your browser, under Google's own policy; a confidential meeting's only after you confirm once more, every time |

Each of these requests carries your computer's IP address, as any request on the Internet does:
the hosts it reaches receive it, under their own policy (Cloudflare's, Hugging Face's, GitHub's for
`raw.githubusercontent.com`). Nothing of a meeting goes with a download: only the name of the file.

On Windows, Kitokey asks the Microsoft Store whether you bought it, each time you start a
recording: the Store answers, under Microsoft's own policy; nothing of a meeting goes with it.

On a Mac, Kitokey asks the Mac App Store whether you started its trial or bought it, and its price: the
App Store answers, under Apple's own policy; nothing of a meeting goes with it.

The host is shown to you and agreed by you before a first sending. What a service does with what
it receives is under its own policy — how long it keeps it, in which country, whether it trains its
models on it: read it before you choose it.

A meeting you say **confidential** is made on this computer alone, even when a service is chosen.

A summary goes to a channel only when you send it, once for each gesture. A confidential meeting's
goes only after you confirm it once more, every time: Kitokey asks before each of its sends, and
never remembers your answer. Kitokey sends no mail. Copying its minutes or its transcript puts them on your clipboard,
and they go where you paste them.

There is no analytics and no advertising.

### Error reports

When something goes wrong, Kitokey sends a short technical report to help us correct it: the version used, the kind of computer and the error met. It never holds anything of your meetings.

The reports are handled by Bugsink, in Europe, and deleted after 60 days. They go through our server, at kitokey.com, which neither keeps nor passes on your IP address. After that we keep only technical statistics. You can turn the sending off in Settings, « Privacy ».

### How to remove it all

- A meeting, or its sound alone: from its page, to your system's trash. You can have the sound
  go to the trash by itself after a number of days, in Settings.
- Everything: uninstall Kitokey, then delete your meetings folder and Kitokey's folders:
  - Linux: `~/.config/kitokey`, `~/.local/share/kitokey`, `~/.local/state/kitokey`,
    the window's web cache `~/.local/share/com.napkinstack.Kitokey`,
    and the start-at-login entry `~/.config/autostart/com.napkinstack.Kitokey.desktop`;
  - Windows, from the Store's package: removing it removes settings, models and logs; your
    meetings stay in `Documents\Kitokey` until you delete them. If you had used Kitokey from its zip
    before, these folders stay too, with your settings, models and logs; delete them:
    `%LOCALAPPDATA%\Kitokey`, `%APPDATA%\kitokey` and `%LOCALAPPDATA%\com.napkinstack.Kitokey`
    ([how](support.md#how-do-i-remove-kitokey-from-windows));
  - macOS: `~/Library/Containers/com.napkinstack.Kitokey`. Deleting it deletes the meetings kept in it too:
    first copy those you want to keep, from `~/Library/Containers/com.napkinstack.Kitokey/Data/Documents`.
    To open a folder named here, in the Finder choose **Go**, then **Go to Folder…**, and paste its name.
    If you had used a Kitokey that did not come from the Mac App Store, its folders stay too; delete them:
    `~/Library/Application Support/kitokey`, `~/Library/Logs/Kitokey`, and, once you no longer want
    its meetings, `Documents/Kitokey` in your own folder ([how](support.md#how-do-i-remove-kitokey-from-a-mac)).
- A key you gave stays in your system's keyring until you delete it there (under
  `com.napkinstack.Kitokey`); for a service set up for one meeting, « Remove » in Settings erases it too,
  unless another service you use shares it. Revoke it also at the service that issued it.
- A channel's webhook address leaves the keyring when you remove that channel in Settings; delete the
  webhook also in the channel, so that no one holding its address can post there. A summary already
  sent stays in the channel: remove it there.

### This website

kitokey.com is served by Cloudflare Pages. To send you a page, Cloudflare receives your IP address and the page
you ask for, as any web host does ([Cloudflare's privacy policy](https://www.cloudflare.com/privacypolicy/)). The
site sets no cookie, runs no tracker and no analytics, and loads nothing from another domain.

If you ask to be told when Kitokey is out, we keep your e-mail address for that alone: one message at the release,
and the whole list is deleted right after it. You confirm it first, by a link we send you; until then it joins no
list, and an address not confirmed is deleted at the latest 4 months after the request. If Kitokey is not out, your
address is deleted at the latest 12 months after you signed up. The site passes it to Brevo (Brevo SAS, France), which keeps it in the European Union and sends these
two messages on our behalf, under its data processing agreement (appendix 3 of its terms of service, version of 1 October 2025). The basis is your consent (GDPR art. 6(1)(a)): you may
withdraw it at any time, by the link in each message or by writing to support@kitokey.com; if you use the link,
Brevo keeps your address only on its list of addresses not to write to, so as to never write to it again. You may also ask to access
your address, to have it rectified or erased, to restrict or object to its use, and to receive it in a portable form.
If you think we do not respect these rights, you may lodge a complaint with the CNIL, France's data protection
authority ([its complaint page](https://www.cnil.fr/fr/adresser-une-plainte), in French).

### Contact

Questions, or a request about your data: [support@kitokey.com](mailto:support@kitokey.com), or
[Kitokey's support page](support.md).
Changes to this policy are in this file's history.

## Français

**En une phrase.** Kitokey garde vos réunions sur votre ordinateur ; il n'a pas de compte, et
rien d'une réunion ne part sauf si vous l'avez choisi.

### Ce qu'il enregistre et où il le garde

| Quoi | Où |
|---|---|
| Le son d'une réunion : votre micro et ce que votre ordinateur joue, en deux pistes | Votre dossier de réunions : `Documents/Kitokey`, sauf si vous en choisissez un autre (sur Mac, dans le dossier propre à Kitokey, nommé plus bas) ; si vous utilisiez Kitokey sous son ancien nom, Wholeheard, elles restent dans `Documents/Wholeheard` |
| Sa transcription, son compte rendu, le contexte que vous avez écrit, sa langue, vos corrections, les noms que vous avez donnés aux intervenants | Le même dossier, à côté du son |
| Vos réglages | Le dossier de configuration de votre utilisateur |
| La clé d'un service, si vous en avez donné une | Le trousseau de votre système, sous `com.napkinstack.Kitokey` : jamais dans un fichier |
| L'adresse de webhook d'un canal où vous envoyez des comptes rendus | Le même trousseau, sous le même nom : jamais dans un fichier, jamais réaffichée en entier |
| Quel compte rendu vous avez envoyé, vers quel nom de canal, et quand, jamais son adresse | `sends.json`, à côté de vos réglages |
| Chaque nouveau compte rendu, si vous avez activé « Exporter chaque compte rendu », jamais celui d'une réunion confidentielle | Le dossier que vous avez choisi : si un service le synchronise ou le partage, il va là où va ce dossier |
| Les modèles de parole téléchargés, et le modèle du moteur de rédaction | Le dossier de données de votre utilisateur |
| Les journaux : étapes, durées, hôtes, modèles et échecs, jamais un mot d'une réunion ni une clé | Le dossier d'état de votre utilisateur (sous Windows, les données de l'application) |
| Ce que le moteur web de la fenêtre garde pour lui : son cache et son propre stockage, sans réunion ni réglage | Sous Linux, `~/.local/share/com.napkinstack.Kitokey` |

Sur Mac, macOS donne à Kitokey un dossier à lui, `~/Library/Containers/com.napkinstack.Kitokey`. Vos
réglages, les modèles et les journaux y sont. Vos réunions aussi, sauf si vous leur avez choisi un autre
dossier : elles ne sont pas dans le dossier `Documents` que vous voyez dans le Finder.

Rien n'est enregistré tant que vous ne lancez pas un enregistrement. Prévenir les autres
participants que vous enregistrez vous revient : Kitokey ne leur montre rien. Il vous le
rappelle, et vous pouvez couper ce rappel.

### Ce qui quitte votre ordinateur, et vers quel hôte

Par défaut, rien d'une réunion. Kitokey écoute et écrit sur votre ordinateur. En dehors des
[rapports d'erreur](#rapports-derreur), quelque chose ne part que si vous faites l'un de ces choix :

| Votre choix | Ce qui est envoyé | Vers |
|---|---|---|
| Un service pour transcrire | Le son de la réunion, son contexte et sa langue | Le service choisi : `openrouter.ai`, `api.mistral.ai`, ou l'adresse saisie |
| Un service pour écrire le compte rendu | La transcription, les noms que vous avez donnés aux intervenants et le contexte | Le service choisi : `openrouter.ai`, `api.openai.com`, `api.mistral.ai`, ou l'adresse saisie |
| Un service pour distinguer les voix | Le son de l'appel, jamais celui de votre micro, une fois dit combien de personnes vous parlaient ; ce nombre aussi, quand le service le prend (l'adresse de Together) | Le service choisi : `openrouter.ai`, qui le transmet à l'entreprise qui fait fonctionner le modèle, `api.mistral.ai`, ou l'adresse saisie |
| Ouvrir le formulaire de ce service dans les Réglages, OpenRouter choisi | La demande de sa liste de modèles, sans votre clé | `openrouter.ai` |
| OpenRouter choisi pour transcrire : les Réglages ouverts, ou « Refaire la transcription », ce service coché (savoir si le modèle choisi est toujours proposé, sans clic) | La demande de sa liste de modèles de transcription, sans votre clé, rien de vos réunions | `openrouter.ai` |
| Vérifier le service choisi pour transcrire (« Vérifier et enregistrer », un clic) | Votre clé, si vous en avez donné une, avec la demande de sa liste de modèles (pas à une adresse saisie), puis avec une seconde de son fabriqué ; rien de vos réunions | Ce service |
| Vérifier le service choisi pour les voix (« Vérifier et enregistrer », un clic) | Votre clé, si vous en avez donné une, avec quelques secondes de parole fabriquée ; rien de vos réunions | Ce service |
| Vérifier le service choisi pour le compte rendu (« Vérifier et enregistrer », un clic) | Votre clé, si vous en avez donné une, avec la demande de sa liste de modèles (pas à une adresse saisie), puis avec un court exemple ; rien de vos réunions | Ce service |
| Au premier démarrage, « Télécharger (x Go) » sur le premier écran, sa taille totale dite d'abord (un clic) | La demande du fichier de chaque modèle par défaut : celui de la transcription, celui du moteur de rédaction et les deux fichiers des voix ; un téléchargement interrompu (Kitokey quitté, réseau perdu, erreur du serveur ou du disque) reprend au démarrage suivant, un téléchargement annulé, non | Les mêmes hôtes que pour un modèle de parole, ci-dessous, dans le même ordre |
| Télécharger un modèle de parole (un clic) | La demande de ce fichier ; un téléchargement interrompu (Kitokey quitté, réseau perdu, erreur du serveur ou du disque) reprend au démarrage suivant | Le service de signature de Kitokey sur Cloudflare Workers (l'hôte que nomme le bouton), puis le stockage de Kitokey, `*.r2.cloudflarestorage.com` (Cloudflare R2) ; s'ils refusent, `huggingface.co`, puis son hôte de fichiers après la redirection, `*.hf.co` |
| Télécharger le modèle du moteur de rédaction (un clic) | La demande de ce fichier, reprise de la même façon | Les mêmes hôtes, dans le même ordre |
| Télécharger les deux fichiers des voix (34 Mo), proposés dans Réglages › Moteurs, et sur la page d'une réunion une fois dit combien de personnes vous parlaient, leur taille dite d'abord (un clic) | La demande de chacun de ces fichiers, jamais le nombre ni rien de la réunion ; reprise de la même façon | Les mêmes hôtes, dans le même ordre |
| Ouvrir les Réglages (la liste des modèles relue, sans clic) | La demande de ce fichier et de sa signature | `raw.githubusercontent.com` |
| Envoyer un compte rendu vers un canal (« Envoyer… » sur la page d'une réunion, puis son nom ; avant un premier envoi vers lui, et à chaque fois pour une réunion confidentielle, « Envoyer » une fois de plus) | Le titre de la réunion, son compte rendu et ses actions, jamais le son, jamais la transcription | L'adresse de webhook collée pour ce canal dans les Réglages : Slack, Discord ou un autre webhook |
| Ajouter une date à Google Agenda (« Dates mentionnées », une date cochée, puis « Ouvrir dans Google Agenda ») | Les mots de l'action et le « qui », sa date, le passage et le nom de la réunion, dans le lien | `calendar.google.com`, dans votre navigateur, sous la politique de Google ; pour une réunion confidentielle, seulement après une confirmation de plus, à chaque fois |

Chacune de ces demandes porte l'adresse IP de votre ordinateur, comme toute demande sur Internet :
les hôtes qu'elle atteint la reçoivent, selon leur propre politique (celle de Cloudflare, de Hugging
Face, de GitHub pour `raw.githubusercontent.com`). Rien d'une réunion ne part avec un téléchargement :
seulement le nom du fichier.

Sous Windows, Kitokey demande au Microsoft Store si vous l'avez acheté, à chaque enregistrement
lancé : le Store répond, selon la politique de Microsoft ; rien d'une réunion ne part avec.

Sur Mac, Kitokey demande au Mac App Store si vous avez commencé son essai ou si vous l'avez acheté, et son
prix : l'App Store répond, selon la politique d'Apple ; rien d'une réunion ne part avec.

L'hôte vous est montré et vous l'acceptez avant un premier envoi. Ce qu'un service fait de ce qu'il
reçoit relève de sa propre politique — combien de temps il le garde, dans quel pays, s'il entraîne
ses modèles avec : lisez-la avant de le choisir.

Une réunion dite **confidentielle** est traitée sur cet ordinateur seulement, même si un service est
choisi.

Un compte rendu ne part vers un canal que lorsque vous l'envoyez, une fois par geste. Celui d'une
réunion confidentielle ne part qu'après une confirmation de plus, à chaque fois : Kitokey la demande
avant chacun de ses envois, et ne retient jamais votre réponse. Kitokey n'envoie aucun courriel. Copier son compte rendu ou sa
transcription les met dans votre presse-papiers, et ils vont là où vous les collez.

Il n'y a ni mesure d'audience, ni publicité.

### Rapports d'erreur

En cas de problème, Kitokey envoie un court rapport technique pour nous aider à le corriger : la version utilisée, le type d'ordinateur et l'erreur rencontrée. Il ne contient jamais rien de vos réunions.

Les rapports sont traités par Bugsink, en Europe, et supprimés après 60 jours. Ils passent par notre serveur, sur kitokey.com, qui ne garde ni ne transmet votre adresse IP. Nous ne gardons ensuite que des statistiques techniques. Vous pouvez désactiver l'envoi dans les Réglages, « Confidentialité ».

### Comment tout supprimer

- Une réunion, ou son son seul : depuis sa page, vers la corbeille de votre système. Dans les
  Réglages, le son peut partir à la corbeille de lui-même après un nombre de jours.
- Tout : désinstallez Kitokey, puis supprimez votre dossier de réunions et les dossiers de
  Kitokey :
  - Linux : `~/.config/kitokey`, `~/.local/share/kitokey`, `~/.local/state/kitokey`,
    le cache web de la fenêtre `~/.local/share/com.napkinstack.Kitokey`,
    et l'entrée de démarrage à l'ouverture de session `~/.config/autostart/com.napkinstack.Kitokey.desktop` ;
  - Windows, depuis le paquet du Store : le retirer retire réglages, modèles et journaux ; vos
    réunions restent dans `Documents\Kitokey` jusqu'à ce que vous les supprimiez. Si vous aviez utilisé
    Kitokey depuis son zip auparavant, ces dossiers restent aussi, avec vos réglages, modèles et
    journaux ; supprimez-les : `%LOCALAPPDATA%\Kitokey`, `%APPDATA%\kitokey` et
    `%LOCALAPPDATA%\com.napkinstack.Kitokey`
    ([comment](support.md#comment-retirer-kitokey-de-windows-)) ;
  - macOS : `~/Library/Containers/com.napkinstack.Kitokey`. Le supprimer supprime aussi les réunions qui y
    sont : copiez d'abord celles que vous voulez garder, depuis
    `~/Library/Containers/com.napkinstack.Kitokey/Data/Documents`. Pour ouvrir un dossier nommé ici, dans le
    Finder, choisissez **Aller**, puis **Aller au dossier…**, et collez son nom. Si vous aviez utilisé un
    Kitokey qui ne venait pas du Mac App Store, ses dossiers restent aussi ; supprimez-les :
    `~/Library/Application Support/kitokey`, `~/Library/Logs/Kitokey` et, quand vous ne voulez plus de
    ses réunions, `Documents/Kitokey` dans votre propre dossier
    ([comment](support.md#comment-retirer-kitokey-dun-mac-)).
- Une clé donnée reste dans le trousseau de votre système jusqu'à ce que vous l'y supprimiez
  (sous `com.napkinstack.Kitokey`) ; pour un service configuré pour une seule réunion, « Supprimer » dans
  les Réglages l'efface aussi, sauf si un autre service que vous utilisez la partage. Révoquez-la aussi auprès du service qui l'a émise.
- L'adresse de webhook d'un canal quitte le trousseau quand vous retirez ce canal dans les Réglages ;
  supprimez aussi le webhook dans le canal, pour que personne ne puisse y poster avec son adresse. Un
  compte rendu déjà envoyé reste dans le canal : retirez-le là.

### Ce site

kitokey.com est servi par Cloudflare Pages. Pour vous envoyer une page, Cloudflare reçoit votre adresse IP et la
page demandée, comme tout hébergeur web ([politique de confidentialité de Cloudflare](https://www.cloudflare.com/privacypolicy/)).
Le site ne dépose aucun cookie, n'utilise aucun traceur ni outil de mesure d'audience, et ne charge rien depuis un
autre domaine.

Si vous demandez à être prévenu de la sortie de Kitokey, nous gardons votre adresse e-mail pour cela seul : un
message à la sortie, et toute la liste est effacée aussitôt après ; nous l'effaçons donc avec elle. Vous la confirmez
d'abord, par un lien que nous vous envoyons ; jusque-là, elle n'entre dans aucune liste, et une adresse non confirmée
est effacée au plus tard 4 mois après la demande. Si Kitokey ne sort pas, votre adresse est effacée
au plus tard 12 mois après votre inscription. Le site la transmet à Brevo (Brevo SAS, France),
qui la conserve dans l'Union européenne et envoie ces deux messages pour nous, sous son contrat de sous-traitance (annexe 3 de ses conditions d'utilisation, version du 1er octobre 2025). La
base en est votre consentement (RGPD art. 6.1.a) : vous pouvez le retirer à tout moment, par le lien de chaque message
ou en écrivant à support@kitokey.com ; si vous utilisez le lien, Brevo garde votre adresse sur sa seule liste des
adresses auxquelles ne pas écrire, pour ne plus jamais lui écrire. Vous pouvez aussi demander à accéder à votre adresse, à la faire rectifier ou
effacer, à limiter son usage ou à vous y opposer, et à la recevoir dans un format portable. Si vous estimez que nous ne
respectons pas ces droits, vous pouvez adresser une plainte à la CNIL
([sa page de plainte](https://www.cnil.fr/fr/adresser-une-plainte)).

### Contact

Questions, ou une demande sur vos données : [support@kitokey.com](mailto:support@kitokey.com), ou
[la page d'assistance de Kitokey](support.md#français). Les
changements de cette politique sont dans l'historique de ce fichier.
