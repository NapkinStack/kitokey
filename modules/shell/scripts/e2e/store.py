"""The window's e2e: store (moved from e2e_window.py, D234)."""
from __future__ import annotations
import array
import datetime as dt
import json
import math
import os
import re
import shutil
import struct
import subprocess
import time
import unicodedata
import wave
from pathlib import Path
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import nothing_private
from e2e.page import press
from e2e.report import check
from e2e.standins import LLM_MARKER, LLM_MODEL, WORK, own_engine
from e2e.store_days import store_days
from e2e.window import Window, page_wide, session, wait_for


# The meetings the Store's screenshots show (D103): invented for them, nothing of a real one, each a situation the
# people who buy Kitokey live between two calls — a product review, a client's quote and schedule, a project's
# kickoff, a check-in, a 1:1, a steering committee (the decider, 2026-11-21: « que ce soit réaliste et que les
# prospects puissent comprendre de manière intuitive en un coup d'œil »). Each language its own; three are kept
# whole — minutes, transcript, sound —: the review shot 1 opens, the client's call shot 2 searches for its quote,
# the kickoff shot 3 finds with that client's name. A summary cites a line as « [@n] », its n-th line, written as
# the moment it starts. Who spoke, in the review shot 1 opens, is named as its owner names it (D176): both sides in
# `speakers.json` (#1205), and each voice of the call given its lines by hand (D131) — the app tells no voice apart on
# its own (#1206), so no voice is the producer's, and the others' voices stay « 1 » and « 2 » until named.
STORE_MEETINGS = {
    "fr": {
        "titles": ["Point d’équipe hebdo", "Point individuel avec Hugo", "Atelier Lumen, cadrage du projet",
                   "Atelier Lumen, devis et planning", "Comité de pilotage T4", "Revue produit de la semaine"],
        "named": {"me": "Sarah", "others": "L’équipe produit", "voices": {"remote/#1": "Hugo", "remote/#2": "Camille"}},
        "minutes": ("## 1.\n\nLa 2.4 sort jeudi comme prévu ; l’export PDF suit la semaine d’après, le temps de couvrir deux cas. Les tickets du support baissent de 15\u00a0% ce mois-ci, la moitié encore sur la connexion SSO ; l’activation passe de 41 à 48\u00a0%.\n\n"
                    "## 2.\n\n- Prévenir le support du report de l’export — Hugo — demain [@190]\n"
                    "- Préparer les notes de version — Camille — mercredi [@192]\n"
                    "- Ouvrir une version de test à Atelier Lumen et à la mutuelle Horizon — Camille — vendredi [@9]\n\n"
                    "## 3.\n\n- Les tests de charge passent depuis la correction du cache. [@1]\n"
                    "- Deux clients attendent l’export pour leur clôture du mois. [@5]\n"),
        "said": [("me", None, "On commence par la 2.4 : Hugo, où en sont les tests ?"),
                 ("others", "1", "Tout passe depuis la correction du cache, les tests de charge aussi."),
                 ("me", None, "Bien. Et l’export PDF, on le garde dans cette version ?"),
                 ("others", "2", "Je préférerais le décaler d’une semaine, il reste deux cas à couvrir."),
                 ("others", "2", "Les tableaux sur plusieurs pages, et les logos des clients."),
                 ("others", "1", "D’accord, mais deux clients l’attendent pour leur clôture du mois."),
                 ("me", None, "Lesquels ?"),
                 ("others", "1", "Atelier Lumen et la mutuelle Horizon, ils l’ont demandé en septembre."),
                 ("me", None, "On peut leur ouvrir une version de test ?"),
                 ("others", "2", "Oui, dès vendredi, si les tableaux tiennent."),
],
        "lines": 196,
        "filler": ["Côté support, les tickets ont baissé de 15 % ce mois-ci.", "La moitié concerne encore la connexion SSO.",
                   "On a une piste, c’est le délai d’expiration du jeton.", "Tu peux regarder ça avant la 2.5 ?",
                   "Oui, je le mets en haut de la liste.", "Pour l’onboarding, les premiers retours sont bons.",
                   "Le taux d’activation passe de 41 à 48 %.", "Il faudrait le montrer au comité de pilotage.",
                   "Je prépare deux diapositives pour mardi.", "Et la refonte des notifications, elle avance ?",
                   "Les maquettes sont prêtes, on les teste lundi avec cinq clients.", "Très bien, on en reparle la semaine prochaine."],
        # Its end: who does what, and the date said again.
        "found": {190: ("me", None, "Pour l’export, Hugo prévient le support dès demain."),
                  191: ("others", "1", "Je leur écris aussi, ils préfèrent l’entendre de nous."),
                  192: ("others", "2", "Et moi, je prépare les notes de version pour mercredi."),
                  193: ("me", None, "La date de sortie ne bouge pas ?"),
                  194: ("others", "1", "Non, jeudi matin, comme prévu."),
                  195: ("me", None, "Parfait. On sort la 2.4 jeudi, l’export suit la semaine d’après.")},
        "call": {
            "minutes": ("## 1.\n\nL’Atelier Lumen valide le périmètre : la boutique en ligne avant les fêtes, le paiement en trois fois "
                        "au second lot. Le devis révisé passe à 21 400 € HT, en deux lots.\n\n"
                        "## 2.\n\n- Envoyer le devis révisé en deux lots — Vous — jeudi [@61]\n"
                        "- Préparer le fichier des 400 fiches produit — Léa — vendredi [@8]\n"
                        "- Planifier la formation de l’équipe de la boutique — Hugo — lundi [@10]\n\n"
                        "## 3.\n\n- La boutique doit être en ligne avant les fêtes. [@3]\n"
                        "- Signature avant la fin du mois si le devis tient à 21 400 €. [@118]\n"),
            "lines": 280,
            "said": [],
            "filler": ["Bonjour à tous, merci d’avoir décalé le créneau.", "On a relu le cahier des charges avec l’équipe hier.",
                       "Le catalogue en ligne reste la priorité pour vous ?", "Oui, il faut qu’il soit prêt pour les fêtes.",
                       "Le paiement en trois fois, c’est indispensable ?", "Nos clients le demandent souvent, oui.",
                       "On peut le prévoir dans le second lot.", "Et la reprise des 400 fiches produit, qui s’en charge ?",
                       "Léa peut préparer le fichier de notre côté.", "Parfait, on l’importera en une fois.",
                       "Il faudra aussi former l’équipe de la boutique.", "Une demi-journée devrait suffire."],
            "found": {9: ("others", "1", "Le devis de septembre prévoyait 18 000 €, on peut rester dans cette enveloppe ?"),
                      61: ("me", None, "Je vous envoie le devis révisé jeudi, avec la livraison en deux lots."),
                      118: ("others", "2", "Si le devis tient à 21 400 €, on signe avant la fin du mois."),
                      170: ("me", None, "Dans le devis, la formation de l’équipe est comptée à part."),
                      236: ("others", "1", "On fait valider le devis par notre associée lundi.")},
            "sought": "devis",
        },
        "kickoff": {
            "minutes": ("## 1.\n\nL’Atelier Lumen veut une boutique en ligne avant les fêtes : 400 produits, un budget autour de 20 000 €.\n\n"
                        "## 2.\n\n- Envoyer une proposition chiffrée — Vous — vendredi [@236]\n"
                        "- Chiffrer à part le paiement en plusieurs fois — Vous — vendredi [@238]\n\n"
                        "## 3.\n\n- Les fêtes font 40 % des ventes de l’année. [@3]\n"
                        "- 400 produits, avec leurs déclinaisons de couleur. [@4]\n"),
            "said": [("me", None, "Merci d’être venus. Racontez-nous ce qui vous amène."),
                     ("others", "1", "Nos ventes en ligne passent par Instagram, on veut une vraie boutique."),
                     ("me", None, "Pour quand ?"),
                     ("others", "1", "Avant les fêtes, c’est là qu’on fait 40 % de l’année."),
                     ("others", "2", "Et on a 400 produits, avec leurs déclinaisons de couleur."),
                     ("me", None, "Vous avez une enveloppe en tête ?"),
                     ("others", "1", "Autour de 20 000 €, un peu plus si ça vaut le coup."),
],
            "lines": 239,
            "filler": ["Aujourd’hui, comment vous gérez les commandes ?", "Sur un tableur, et les paiements par virement.",
                       "Et les stocks, ils sont à jour où ?", "Dans le même tableur, mis à jour le soir.",
                       "On pourra le relier à la boutique.", "Vous avez déjà des photos des produits ?",
                       "Oui, pour la plupart, sur fond blanc.", "Parfait, ça nous fera gagner du temps.",
                       "Qui validera les maquettes chez vous ?", "Moi, avec Léa pour les textes.",
                       "On vous propose un point toutes les deux semaines.", "Ça nous va très bien."],
            # Its end: what follows, and when.
            "found": {236: ("me", None, "Je vous envoie une proposition chiffrée d’ici vendredi."),
                      237: ("others", "2", "Pensez au paiement en plusieurs fois, nos clients le demandent."),
                      238: ("me", None, "C’est noté, on le chiffre à part.")},
            # Said in two meetings of the six, the kickoff and the quote call: what the list keeps, not every row (D103).
            "sought": "boutique",
        },
    },
    "en": {
        "titles": ["Weekly team check-in", "1:1 with Hugo", "Lumen Studio, project kickoff",
                   "Lumen Studio, quote call", "Steering committee Q4", "Weekly product review"],
        "named": {"me": "Sarah", "others": "Product team", "voices": {"remote/#1": "Hugo", "remote/#2": "Camille"}},
        "minutes": ("## 1.\n\n2.4 ships on Thursday as planned; the PDF export follows the week after, to cover two more cases. Support tickets are down 15% this month, half still about SSO sign-in; activation goes from 41 to 48%.\n\n"
                    "## 2.\n\n- Tell support the export is delayed — Hugo — tomorrow [@190]\n"
                    "- Write the release notes — Camille — Wednesday [@192]\n"
                    "- Give Lumen Studio and Horizon Insurance a test version — Camille — Friday [@9]\n\n"
                    "## 3.\n\n- Load tests pass since the cache fix. [@1]\n"
                    "- Two customers need the export for their month-end close. [@5]\n"),
        "said": [("me", None, "Let’s start with 2.4: Hugo, where are the tests?"),
                 ("others", "1", "Everything passes since the cache fix, load tests included."),
                 ("me", None, "Good. And the PDF export, do we keep it in this version?"),
                 ("others", "2", "I’d rather move it a week, two cases are still uncovered."),
                 ("others", "2", "Tables over several pages, and the customers’ logos."),
                 ("others", "1", "Fine, but two customers need it for their month-end close."),
                 ("me", None, "Which ones?"),
                 ("others", "1", "Lumen Studio and Horizon Insurance, they asked in September."),
                 ("me", None, "Can we give them a test version?"),
                 ("others", "2", "Yes, from Friday, if the tables hold."),
],
        "lines": 196,
        "filler": ["On support, tickets are down 15% this month.", "Half of them are still about SSO sign-in.",
                   "We have a lead, it’s the token’s expiry time.", "Can you look at it before 2.5?",
                   "Yes, I’ll put it at the top of the list.", "For onboarding, the first feedback is good.",
                   "Activation goes from 41 to 48%.", "We should show that at the steering committee.",
                   "I’ll prepare two slides for Tuesday.", "And the notifications redesign, is it moving?",
                   "The mock-ups are ready, we test them on Monday with five customers.", "Great, let’s pick it up next week."],
        # Its end: who does what, and the date said again.
        "found": {190: ("me", None, "For the export, Hugo tells support tomorrow."),
                  191: ("others", "1", "I’ll write to them too, they’d rather hear it from us."),
                  192: ("others", "2", "And I’ll write the release notes for Wednesday."),
                  193: ("me", None, "The release date doesn’t move?"),
                  194: ("others", "1", "No, Thursday morning, as planned."),
                  195: ("me", None, "Perfect. 2.4 ships on Thursday, the export the week after.")},
        "call": {
            "minutes": ("## 1.\n\nLumen Studio approves the scope: the online shop before the holidays, instalment payments in the "
                        "second phase. The revised quote comes to $21,400, in two phases.\n\n"
                        "## 2.\n\n- Send the revised quote in two phases — You — Thursday [@61]\n"
                        "- Prepare the file of 400 product pages — Léa — Friday [@8]\n"
                        "- Schedule the shop team’s training — Hugo — Monday [@10]\n\n"
                        "## 3.\n\n- The shop must be live before the holidays. [@3]\n"
                        "- They sign before the month ends if the quote holds at $21,400. [@118]\n"),
            "lines": 280,
            "said": [],
            "filler": ["Hello everyone, thanks for moving the slot.", "We went through the requirements with the team yesterday.",
                       "Is the online catalogue still your priority?", "Yes, it has to be ready for the holidays.",
                       "Are instalment payments a must?", "Our customers ask for them a lot, yes.",
                       "We can plan them for the second phase.", "And the 400 product pages, who moves them over?",
                       "Léa can prepare the file on our side.", "Great, we’ll import it in one go.",
                       "The shop team will need some training too.", "Half a day should be enough."],
            "found": {9: ("others", "1", "September’s quote said $18,000, can we stay within that budget?"),
                      61: ("me", None, "I’ll send you the revised quote on Thursday, with delivery in two phases."),
                      118: ("others", "2", "If the quote holds at $21,400, we sign before the month ends."),
                      170: ("me", None, "In the quote, the team’s training is priced separately."),
                      236: ("others", "1", "Our partner signs off the quote on Monday.")},
            "sought": "quote",
        },
        "kickoff": {
            "minutes": ("## 1.\n\nLumen Studio wants an online shop before the holidays: 400 products, a budget around $20,000.\n\n"
                        "## 2.\n\n- Send a costed proposal — You — Friday [@236]\n"
                        "- Price instalment payments separately — You — Friday [@238]\n\n"
                        "## 3.\n\n- The holidays make 40% of the year’s sales. [@3]\n"
                        "- 400 products, each in several colours. [@4]\n"),
            "said": [("me", None, "Thanks for coming in. Tell us what brings you here."),
                     ("others", "1", "We sell online through Instagram, we want a real shop."),
                     ("me", None, "By when?"),
                     ("others", "1", "Before the holidays, that’s 40% of our year."),
                     ("others", "2", "And we have 400 products, each in several colours."),
                     ("me", None, "Do you have a budget in mind?"),
                     ("others", "1", "Around $20,000, a bit more if it’s worth it."),
],
            "lines": 239,
            "filler": ["How do you handle orders today?", "In a spreadsheet, with payments by bank transfer.",
                       "And the stock, where is it kept up to date?", "In the same spreadsheet, updated every evening.",
                       "We can connect it to the shop.", "Do you already have product photos?",
                       "Yes, most of them, on a white background.", "Great, that will save us time.",
                       "Who signs off the mock-ups on your side?", "I do, with Léa for the copy.",
                       "We suggest a check-in every two weeks.", "That works for us."],
            # Its end: what follows, and when.
            "found": {236: ("me", None, "I’ll send you a costed proposal by Friday."),
                      237: ("others", "2", "Think about instalment payments, our customers ask for them."),
                      238: ("me", None, "Noted, we’ll price that separately.")},
            "sought": "shop",
        },
    },
}


# The meeting each shot opens, by its index among the titles: 1 the weekly review, 3 the client's kickoff, found with
# its call by the client's name. 2 is a meeting recorded as the run takes it (#1126).
STORE_OPENED = {"1-meeting": 5, "3-list": 2}


STORE_RATE = 8000


# The hour each meeting started, oldest first: a working day's, whenever the e2e runs.
STORE_HOURS = [(9, 30), (14, 0), (10, 15), (16, 30), (11, 0), (14, 30)]


def store_said(meeting: dict) -> list:
    """A kept meeting's lines, as long as such a meeting lasts: what it says first, then its filler in turn, its found
    lines where they fall; one side holds the floor a few lines, then the other, the same every run."""
    said, random = list(meeting["said"]), __import__("random").Random(meeting["lines"])
    side, left = "me", 0
    for index in range(len(said), meeting["lines"]):
        if not left:
            side, left = ("others" if side == "me" else "me"), random.randint(6, 18)
        left -= 1
        said.append(meeting["found"].get(index) or (side, None if side == "me" else random.choice("12"),
                                                    meeting["filler"][index % len(meeting["filler"])]))
    return said


def store_segments(said: list, seed: int) -> list[tuple]:
    """Each line's speaker, voice, text, start and end, as people talk: as long as its words take, a breath to a few
    seconds between two, now and then the next speaker in before the end — the same every run (`seed`)."""
    random = __import__("random").Random(seed)
    segments, at = [], 3.0
    for who, voice, text in said:
        if segments and segments[-1][0] != who and random.random() < 0.2:
            at -= random.uniform(0.3, 1.0)
        lasts = len(text) / 15 + random.uniform(0.8, 3.0)
        segments.append((who, voice, text, round(at, 1), round(at + lasts, 1)))
        at += lasts + random.uniform(0.4, 3.0)
    return segments


def store_clock(seconds: float) -> str:
    """A moment as a summary's file cites it (`minutes/v3`): « 02:05 », « 1:02:05 » past an hour."""
    whole = int(seconds)
    return ":".join(f"{part:02d}" for part in ([whole // 3600] if whole >= 3600 else []) + [whole % 3600 // 60, whole % 60])


def store_minutes(meeting: dict, segments: list) -> str:
    """A kept meeting's minutes, each « [@n] » written as the moment its n-th line starts."""
    return re.sub(r"\[@(\d+)\]", lambda cited: f"[{store_clock(segments[int(cited[1])][3])}]", meeting["minutes"])


def store_audio(folder: Path, segments: list) -> None:
    """A kept meeting's two tracks, made here and never kept in the repository: speech-like bursts where its
    transcript says each side spoke, silence elsewhere — the same every run, so two runs draw the same."""
    random = __import__("random").Random(103)
    length = int(STORE_RATE * (segments[-1][4] + 3))
    # Syllables at about 4 a second with a breath between them, and a breath every couple of seconds, one take as long
    # as the longest line; each line its start, said louder or softer as people do (#1201: a waveform of a voice
    # rises and falls — every line as loud would draw a comb).
    take = bytearray(2 * int(STORE_RATE * max(end - start for *_, start, end in segments)))
    for n in range(len(take) // 2):
        t = n / STORE_RATE
        level = max(0.0, math.sin(2 * math.pi * 4.1 * t)) * (0.35 + 0.65 * abs(math.sin(2 * math.pi * 0.23 * t)))
        struct.pack_into("<h", take, 2 * n, int(9000 * level * random.uniform(-1, 1)))
    for track, who in (("local", "me"), ("remote", "others")):
        samples = array.array("h", bytes(2 * length))
        for speaker, _, _, start, end in segments:
            if speaker != who:
                continue
            at, many = int(STORE_RATE * start), int(STORE_RATE * (end - start))
            gain = random.uniform(0.4, 1.0)
            said = array.array("h", take[:2 * many])
            samples[at:at + many] = array.array("h", (int(v * gain) for v in said))
        with wave.open(str(folder / f"{track}.wav"), "wb") as made:
            made.setnchannels(1)
            made.setsampwidth(2)
            made.setframerate(STORE_RATE)
            made.writeframes(samples.tobytes())
    record = json.loads((folder / "session.json").read_text())
    record["tracks"] = {"local": {"device": "Mic"}, "remote": {"device": "Speaker"}}
    (folder / "session.json").write_text(json.dumps(record))
    (folder / "clock.jsonl").write_text('{"track":"local","sample":0,"at":0.0}\n{"track":"remote","sample":0,"at":0.0}\n')


# Microsoft's least for a desktop screenshot: « 1366 x 768 pixels or larger », a .png of at most 50 MB (D103).
STORE_LEAST, STORE_MOST = (1366, 768), 50 * 1024 * 1024


# The seeds of the recording shot's levels, a language each (D176): the shots made again show the same meters.
STORE_SEEDS = {"fr": 1126, "en": 1076}


# Settings' boxes, in the viewport (D137): each shown control and leaf, and each line of text — a text beside other
# elements, as in an engine card's hint, has no leaf of its own: its lines are read from its text node.
STORE_BOXES = ("const boxes = [...document.querySelectorAll('#settings *')].filter(e => e.offsetParent && (!e.children.length || e.matches('select')))"
               "  .map(e => { const r = e.getBoundingClientRect(); return {top: r.top, bottom: r.bottom, what: e.textContent.trim() || e.tagName, tab: !!e.closest('[role=tablist]')}; });"
               "for (const walk = document.createTreeWalker(document.getElementById('settings') ?? document.createElement('i'), NodeFilter.SHOW_TEXT); walk.nextNode();) {"
               "  const n = walk.currentNode; if (!n.textContent.trim() || !n.parentElement.offsetParent) continue;"
               "  const range = document.createRange(); range.selectNodeContents(n);"
               "  for (const r of range.getClientRects()) boxes.push({top: r.top, bottom: r.bottom, what: n.textContent.trim(), tab: !!n.parentElement.closest('[role=tablist]')}); }"
               # An icon has no `offsetParent`: shown when it has a box.
               "for (const e of document.querySelectorAll('#settings svg')) if (e.getClientRects().length) {"
               "  const r = e.getBoundingClientRect(); boxes.push({top: r.top, bottom: r.bottom, what: 'icon', tab: !!e.closest('[role=tablist]')}); }"
               # A control drawn as a card — an engine's option (D219) — is one box whole: an edge through its padding cuts it.
               "for (const e of document.querySelectorAll('#settings .engine-card, #settings button, #settings label')) if (e.offsetParent) {"
               "  const r = e.getBoundingClientRect(); boxes.push({top: r.top, bottom: r.bottom, what: e.className || e.tagName, tab: !!e.closest('[role=tablist]'), card: e.matches('.engine-card')}); }")


def png_size(file: Path) -> tuple[int, int]:
    """A PNG's width and height, read from its header; (0, 0) when it is no PNG."""
    head = file.read_bytes()[:24]
    return struct.unpack(">II", head[16:24]) if head[:8] == b"\x89PNG\r\n\x1a\n" else (0, 0)


def store_hours(text: str) -> list[int]:
    """The hours a page dates a meeting or a summary at — « · 14:30 », « à 14:30 », « · 2:30 PM », « at 2:30 PM » —,
    on 24 hours; never a moment of a recording (« 0:45 »), which has neither."""
    return [int(hour) % 12 + (12 if half == "PM" else 0) if half else int(hour)
            for hour, half in re.findall(r"(?:· |\bà |\bat )(\d{1,2}):\d\d(?:\s*([AP]M))?", text)]


def store_lasted(row: str) -> int:
    """A list row's length, in minutes, as it says it: « 25 min », « 1 h 05 »."""
    hours, minutes = re.search(r"(\d+)\s*h\b", row), re.search(r"(\d+)\s*min\b", row)
    return 60 * int(hours[1] if hours else 0) + int(minutes[1] if minutes else 0)


def store_shots_microsoft(now: dt.datetime) -> None:
    """CH, the Microsoft Store's screenshots (D103): a scenario of its own, so the shards place it apart from the Mac
    App Store's (#1791)."""
    print("CH. the Store's screenshots: four a language, French and English, 1920 × 1080, from meetings invented for them (D103)")
    store_pass(now, "store", (1920, 1080), "")


def store_shots_mac(now: dt.datetime) -> None:
    """CH, the Mac App Store's screenshots (D140): the Microsoft Store's scenes at 2880 × 1800, one of the four 16:10
    sizes App Store Connect takes for the Mac, drawn as a Retina Mac draws them: a window of 1440 × 900 points on a
    screen of scale 2, its pixels twice as many each way, never a page zoomed (the coordinator, 2026-12-19). The
    session's screen is set to scale 2 through Mutter's own settings for this scenario alone, and set back after it;
    a scenario of its own, so the shards place it apart from the Microsoft Store's (#1791)."""
    print("CH. the Mac App Store's screenshots: the same four a language at 2880 × 1800, a 1440 × 900 window on a screen of scale 2 (D140)")
    monitor_scale(2.0)
    try:
        store_pass(now, "store/mac", (1440, 900), "Mac: ")
    finally:
        monitor_scale(1.0)
    shots = Path(os.environ.get("KITOKEY_SCREENSHOTS") or WORK / "shots") / "store" / "mac"
    sizes = {f"{file.parent.name}/{file.name}": png_size(file) for file in sorted(shots.glob("*/*.png"))}
    check("Mac: each of the eight screenshots 2880 × 1800 pixels, a 1440 × 900 window drawn at scale 2 (D140)",
          len(sizes) == 8 and all(size == (2880, 1800) for size in sizes.values()), sizes)


def monitor_scale(scale: float) -> None:
    """The session's one screen set to `scale` through Mutter's DisplayConfig, until the session ends or it is set again
    (« temporary », Mutter's method 1): the windows opened after it draw their pixels at that scale. The system's
    Python, where PyGObject is, as headless.sh's keyboard."""
    script = (
        "import sys\n"
        "from gi.repository import Gio, GLib\n"
        "bus = Gio.bus_get_sync(Gio.BusType.SESSION)\n"
        "call = lambda m, a=None: bus.call_sync('org.gnome.Mutter.DisplayConfig', '/org/gnome/Mutter/DisplayConfig',"
        " 'org.gnome.Mutter.DisplayConfig', m, a, None, Gio.DBusCallFlags.NONE, -1, None)\n"
        "serial, monitors, _, _ = call('GetCurrentState').unpack()\n"
        "(connector, *_), modes, _ = monitors[0]\n"
        "mode = next(m for m in modes if m[6].get('is-current'))\n"
        "assert float(sys.argv[1]) in mode[5], ('scale not offered', mode[5])\n"
        "call('ApplyMonitorsConfig', GLib.Variant('(uua(iiduba(ssa{sv}))a{sv})',"
        " (serial, 1, [(0, 0, float(sys.argv[1]), 0, True, [(connector, mode[0], {})])], {})))\n")
    done = subprocess.run(["/usr/bin/python3", "-c", script, str(scale)], capture_output=True, text=True, timeout=30)
    if done.returncode:
        raise RuntimeError(f"the screen's scale not set to {scale}: {done.stderr.strip()}")
    time.sleep(1)


def store_pass(now: dt.datetime, shots_in: str, size: tuple[int, int], label: str) -> None:
    """D103: the Microsoft Store's screenshots, made here from meetings invented for them, in French then
    in English, light, in the Store's order — « displayed in your listing in order », Microsoft's page says —, the
    benefit first (the coordinator, 2026-11-20 and 2026-11-21): a meeting's page with its minutes and transcript, a meeting
    while it records, its time large and both meters (#1076, #1112, #1126), a word sought in the list, Settings with its
    model on this computer. Each 1920 × 1080 — Microsoft's « 1366 x 768 pixels or larger »,
    its MSIX page read on 2026-11-20 (D103's section) —, written to `store/<fr|en>/` in KITOKEY_SCREENSHOTS'
    folder, or the run's own; then counted: four PNGs a language, each at least 1366 × 768, at most 50 MB. Made again
    for the Mac (D140) at `size` in `shots_in`, each check said with `label`."""
    width, height = size

    # The module's check, each name said with the pass's label: named here, `check` is this function's own throughout.
    module_check = globals()["check"]

    def check(what: str, held: bool, got: object = "") -> None:
        module_check(label + what, held, got)

    store = Path(os.environ.get("KITOKEY_SCREENSHOTS") or WORK / "shots") / shots_in
    shutil.rmtree(store, ignore_errors=True)
    # What each shot's page says, read as it is taken: a Store shot says no audio lost, no run's folder, no night hour.
    shown: dict[str, dict] = {}
    # The recording's shot as read just before it is taken (#1126): its time and both meters, and the list's first
    # row, the recording itself when it is dated the run's hour. Never read after: the page drawn again just after the
    # shot shows « 00:00:00 » and empty meters until its next reading, a tenth of a second later (s1126r3time).
    taken: dict[str, dict] = {}
    seen = lambda browser, shot: shown.update({shot: browser.execute_script(
        "const shown = s => [...document.querySelectorAll(s)].filter(e => e.offsetParent);"
        "return {freed: shown('.chip.gone, #no-player').length,"
        " folder: document.getElementById('sessions-shown-path')?.textContent ?? null, text: document.body.innerText,"
        " lanes: [...document.querySelectorAll('#meeting svg.relief rect')].map(r => [r.getAttribute('class'), +r.getAttribute('x'), +r.getAttribute('width'), +r.getAttribute('y')]),"
        " wave: [...document.querySelectorAll('#meeting .drawing .wave .col')].map(c => [...c.querySelectorAll('i')].map(i => { const r = i.getBoundingClientRect(); return [r.height, r.top, r.bottom]; })),"
        " sought: [document.getElementById('search')?.value ?? '', document.getElementById('find')?.value ?? ''],"
        " marked: [shown('#meeting .transcript .lines li').map(l => [...l.querySelectorAll('mark')].map(m => m.textContent)),"
        " shown('#found a.found').map(l => [...l.querySelectorAll('mark')].map(m => m.textContent))],"
        " writers: shown('#meeting .maker .model-chip').map(c => c.getAttribute('aria-label') ?? ''),"
        " lines: [shown('#meeting .transcript .lines li').length, document.querySelectorAll('#meeting .transcript .lines li').length],"
        " rows: [new Set(shown('#found a.found').map(a => a.getAttribute('href'))).size, document.querySelectorAll('#groups li').length],"
        " fetch: shown('#model-fetch').length, said: shown('#groups li').map(e => e.innerText),"
        " groups: shown('#found .found-group > h2.found-head').map(h => h.textContent),"
        " hint: shown('#engine-cards-transcribe [data-where=here] .where').map(f => { const r = [...f.getClientRects()], b = r.at(-1);"
        " return {text: f.textContent, top: Math.round(r[0].top), bottom: b ? Math.round(b.bottom * 10) / 10 : null, gap: b ? Math.round((innerHeight - b.bottom) * 10) / 10 : null}; }),"
        " framed: (() => { const top = e => e ? Math.round(e.getBoundingClientRect().top) : null, h = shown('#settings h2');"
        " return {tabs: shown('#settings [role=tab]').map(t => [top(t), Math.round(t.getBoundingClientRect().bottom)]),"
        " models: top(h.find(e => ['Transcription'].includes(e.textContent)))}; })(),"
        " cut: [...document.querySelectorAll('#groups li *')].filter(e => e.offsetParent && e.scrollWidth > e.clientWidth + 1).map(e => e.textContent),"
        " here: document.getElementById('minutes-here')?.checked ?? null,"
        " confidential: ((b) => b ? b.getAttribute('aria-pressed') === 'true' : null)(document.getElementById('confidential-switch')),"
        " crossing: (() => { " + STORE_BOXES + " return boxes.filter(r => (r.top < innerHeight && r.bottom > innerHeight" + (" && !r.card" if label == "Mac: " else "") + ") || (r.top < 0 && r.bottom > 0))"
        ".map(r => `${r.top < 0 ? 'top' : 'bottom'}: ${r.what}`); })(),"
        " above: {cards: shown('#settings section.card').filter(s => s.getBoundingClientRect().top < 0 && s.getBoundingClientRect().bottom > 0"
        " && ![...s.querySelectorAll('h2')].some(h => ['Transcription'].includes(h.textContent))).map(s => s.querySelector('h2')?.textContent ?? 'SECTION'),"
        " leaves: [...document.querySelectorAll('#settings *')].filter(e => e.offsetParent && (!e.children.length || e.matches('select'))"
        " && e.getBoundingClientRect().top < 0 && e.getBoundingClientRect().bottom > 0).map(e => e.textContent.trim() || e.tagName)},"
        " fit: window.storeFit ?? null,"
        " live: (() => { const t = document.getElementById('page-time'), h = document.querySelector('#meeting h1'),"
        " m = [...document.querySelectorAll('#meeting .page-level')]; return t && t.getClientRects().length && h ? {time: t.textContent,"
        " large: parseFloat(getComputedStyle(t).fontSize) >= parseFloat(getComputedStyle(h).fontSize), title: h.textContent,"
        " meters: m.map(e => Number(e.getAttribute('aria-valuenow')))} : null; })(),"
        " zero: (document.getElementById('settings')?.innerText.match(/\\b0\\s(?:o|B)\\b/g) ?? []).length}")})
    # 2 is recorded as the run takes it, at the run's own hour: the window and every meeting are put in a zone where
    # that hour is 14 h, so the recording dates itself in the working day as the meetings do, whenever the run is
    # (`Etc/GMT-5` is 5 h east of UTC: tzdata's names count the other way).
    east = (14 - now.astimezone(dt.timezone.utc).hour) % 24
    east -= 24 if east > 14 else 0
    now = now.astimezone(dt.timezone(dt.timedelta(hours=east)))
    for language, short in (("fr_FR.UTF-8", "fr"), ("en_US.UTF-8", "en")):
        said = STORE_MEETINGS[short]
        # The meetings' folder is the user's own, in a home of its own: Settings says « Dossier personnel / Kitokey »,
        # never the run's path. Its data too: the model there is CH's alone, never the other scenarios'.
        home = WORK / f"{shots_in.replace('/', '-')}-{short}"
        meetings = home / "Kitokey"
        model = home / "share" / "kitokey" / "models" / "ggml-large-v3-turbo-q8_0.bin"
        model.parent.mkdir(parents=True, exist_ok=True)
        # The model on this computer, as Settings reads it — a file of its name, its published size, sparse —: the
        # transcription's privacy shown, its size as it is.
        with open(model, "wb") as made:
            made.truncate(874_188_075)
        # The voices' two files too: « Prêt » on their card, as on the two others.
        for file in ("model.onnx", "3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx"):
            (model.parent / file).write_bytes(b"\0" * 16)
        starts = [dt.datetime.combine(day, dt.time(hour, minute), now.tzinfo)
                  for day, (hour, minute) in zip(store_days(now.date(), len(STORE_HOURS)), STORE_HOURS)]
        names = [start.strftime("%Y-%m-%d_%H-%M") for start in starts]
        kept = {5: said, 3: said["call"], 2: said["kickoff"]}
        for index, (name, title) in enumerate(zip(names, said["titles"])):
            folder, meeting = meetings / name, kept.get(index)
            segments = store_segments(store_said(meeting), 103 + index) if meeting else None
            minutes = (segments[-1][4] + 3) / 60 if segments else 25 + 5 * index
            # The meeting its owner named holds its names as session-audio/v3 keeps them (#1205): one of its own form.
            named = meeting.get("named") if meeting else None
            session(folder, starts[index], minutes, {} if segments else {"local.wav": 1000}, form="v3" if named else "v2")
            if named:
                (folder / "speakers.json").write_text(json.dumps(named, ensure_ascii=False), encoding="utf-8")
            # A client's meetings said confidential, as their owner would (the decider, 2026-11-21 ~12:50): heard and
            # written here alone, the lock shown on where it matters; the team's own product review left as it is.
            if index in (2, 3):
                (folder / "confidential").write_bytes(b"")
            made = starts[index] + dt.timedelta(minutes=minutes + 4)
            (folder / "minutes.md").write_text(
                f"---\ncontract: minutes/v3\nmade: {made.isoformat(timespec='seconds')}\nprovider: local\nmodel: {LLM_MODEL}\ncontext: null\n"
                f"title: {json.dumps(title, ensure_ascii=False)}\n---\n\n" + (store_minutes(meeting, segments) if segments else
                                                                                re.sub(r" \[@\d+\]", "", said["minutes"])))
            if not segments:
                continue
            lines = [{"type": "header", "contract": "transcript/v1", "engine": "whisper.cpp", "model": "ggml-large-v3-turbo-q8_0",
                      "language": short, "context": None},
                     # No voice told (#1206): the app tells no voice apart on its own — transcription writes « voice »:
                     # null —. In a meeting its owner named (D176), each voice of the call is the person's, given its
                     # lines once the transcript was complete (#1244: a label of its own, « #1 », with when), its name in
                     # `speakers.json` with both sides' (#1205); the one who records, named by its side.
                     *({"type": "segment", "speaker": who, "track": "local" if who == "me" else "remote",
                        **({"voice": f"#{voice}", "given": made.isoformat(timespec="seconds")}
                           if meeting.get("named") and who == "others" else {"voice": None}),
                        "start": start, "end": end, "text": text} for who, voice, text, start, end in segments),
                     {"type": "complete", "duration": segments[-1][4] + 3}]
            (folder / "transcript.jsonl").write_text("".join(json.dumps(line, ensure_ascii=False) + "\n" for line in lines))
            store_audio(folder, segments)
        # After a recording, the transcript then the minutes: what Kitokey does on its own, chosen as a buyer would.
        # Kitokey's own engine writes them, on this computer, as the meetings were (D219); its model in the home's data.
        window = Window(meetings, language, f'reminder = false\nafter = "minutes"\nminutes_provider = "{LLM_MARKER}"\nminutes_model = "{LLM_MODEL}"\n',
                        env=own_engine(home / "share"))
        window.env.update(GTK_THEME="Adwaita", HOME=str(home), XDG_DATA_HOME=str(home / "share"), TZ=f"Etc/GMT{-east:+d}")
        # The stand-in for capture dates its meeting as the scenarios' fixed one unless told: told the run's hour.
        window.env.update(KITOKEY_E2E_RECORDED_AT=now.isoformat(timespec="seconds"),
                          KITOKEY_E2E_RECORDED_UNTIL=(now + dt.timedelta(seconds=5)).isoformat(timespec="seconds"),
                          KITOKEY_E2E_RECORDED=now.strftime("%Y-%m-%d_%H-%M"))
        # The recording's levels from a seed of the language's own (D176): its meters move as a call's, the same at each run.
        seed = STORE_SEEDS[short]
        (meetings / "store-levels").write_text(str(seed))
        with window as browser:
            page_wide(browser, width, height)
            (store / short).mkdir(parents=True, exist_ok=True)
            for shot_name, index in STORE_OPENED.items():
                browser.execute_script("location.hash = arguments[0]", f"#/meeting/{names[index]}")
                wait_for(browser, lambda b: b.execute_script(
                    "const p = document.getElementById('meeting'); return !!p && p.dataset.name === arguments[0]"
                    " && p.querySelectorAll('.transcript .lines li').length > 0", names[index]), 10)
                # 3: a word sought in the list, only its meetings left (« retrouver n'importe quelle réunion »).
                if shot_name == "3-list":
                    browser.find_element(By.ID, "find").send_keys(kept[index]["sought"])
                    # Its meetings as the search shows them (D127a): found by the shell, drawn before the shot.
                    wait_for(browser, lambda b: b.execute_script("return document.querySelectorAll('#found a.found').length") >= 2, 10)
                # Its tracks read by the shell, its waveform drawn before the shot (#1201), on each meeting's page shot:
                # never who spoke from the turns, which holds the place until they are read (D158, D176).
                wait_for(browser, lambda b: b.execute_script("return document.querySelectorAll('#meeting .drawing .wave .col').length") > 0, 60)
                if shot_name == "1-meeting":
                    # D152 (the UX audit's M2): a summary's timecode a link that cues the player, never « [mm:ss] » written out.
                    cited = browser.execute_script(
                        "const m = document.querySelector('#meeting .minutes .body'); if (!m) return null;"
                        " return {bracketed: m.textContent.match(/\\[\\d{1,2}:\\d{2}(:\\d{2})?\\]/g) ?? [], links: m.querySelectorAll('button.line-time').length}")
                    check(f"{short}: the summary's timecodes are links, none written between « [ ] » (D152, the UX audit's M2)",
                          cited is not None and cited["bracketed"] == [] and cited["links"] == len(re.findall(r"\[@\d+\]", kept[index]["minutes"])), cited)
                browser.execute_script("document.activeElement.blur(); scrollTo(0, 0); document.documentElement.style.overflow = 'hidden'")
                time.sleep(0.6)
                nothing_private(browser, f"{short}/{shot_name}")
                browser.save_screenshot(str(store / short / f"{shot_name}.png"))
                browser.execute_script("document.documentElement.style.overflow = ''")
                seen(browser, f"{short}/{shot_name}.png")
                if shot_name == "3-list":
                    browser.execute_script("const f = document.getElementById('find'); f.value = ''; f.dispatchEvent(new Event('input'))")
            # Settings' shot at « Moteurs », the tab that holds the models (D123).
            browser.execute_script("location.hash = '#/settings/listening'")
            # Its tabs drawn: Settings show empty first, and an empty `main` has its padding, so it is displayed already.
            wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#settings [role=tablist]"), 10)
            states = "return ['transcribe', 'voices', 'write'].map((job) => document.querySelector(`#engine-cards-${job} [data-where=here]`)?.dataset.state ?? null)"
            ready = wait_for(browser, lambda b: b.execute_script(states) == ["ready"] * 3, 10)
            check(f"{short}: Settings' shot, the three steps ready on this computer, nothing « To download »", ready, browser.execute_script(states))
            # From its top (D123, the coordinator, 2026-11-28): the tabs, then the models —
            # on this computer, nothing sent —; the card under them going on past the image's edge between two rows;
            # the page's scrollbar, an artefact of the shot's height, hidden for it alone.
            # The scroll is chosen from the page as drawn, never tuned: the least from 0 to the tabs' top — the tabs whole
            # — where neither edge crosses a control or a line of text. None: `storeFit` names the band, for the edge check.
            browser.execute_script(
                STORE_BOXES +
                # A line of text or a control 8 px clear of the bottom edge (D176), a card's own edge 4.
                "const crosses = (y, clear = 0, ground = false) => boxes.some(r => !(ground && r.card) && r.top + scrollY < y && r.bottom + scrollY > y - (r.card ? clear / 2 : clear));"
                "const tabs = document.querySelector('#settings [role=tablist]');"
                # In a column the tabs stay in sight whatever the scroll (D246), and no edge meets them: the transcription's cards bound it, whole.
                "const stays = getComputedStyle(tabs).position === 'sticky'; if (stays) boxes.splice(0, boxes.length, ...boxes.filter(b => !b.tab));"
                "const to = Math.min(Math.floor((stays ? document.querySelector('#settings .engine-card') : tabs).getBoundingClientRect().top + scrollY), document.documentElement.scrollHeight - innerHeight);"
                "const clear = y => !crosses(y) && !crosses(y + innerHeight, 8);"
                "let fits = [...Array(Math.max(0, to + 1)).keys()].find(clear);"
                # None with the tabs whole — the Mac's 900 points (D140, the coordinator, 2026-12-21) —: the tabs wholly out
                # of the image, at the first scroll past them where both edges fall between two rows. Never a tab cut.
                "const past = Math.ceil(tabs.getBoundingClientRect().bottom + scrollY), last = document.documentElement.scrollHeight - innerHeight;"
                "if (fits === undefined && !stays) fits = [...Array(Math.max(0, last - past + 1)).keys()].map(y => y + past).find(clear);"
                # Still none on the Mac, the voices « Ready » (the coordinator, 2026-12-27): the bottom edge may go through a
                # card's ground or border there, as on any page that scrolls; never through a text, an icon or a control.
                + ("if (fits === undefined) fits = [...Array(Math.max(0, to + 1)).keys()].find(y => !crosses(y) && !crosses(y + innerHeight, 8, true));" if label == "Mac: " else "") +
                "window.storeFit = fits === undefined ? `no scroll fits: the top in 0..${to} or ${past}..${last} (page px), an edge across a control or a line of text` : null;"
                "scrollTo(0, fits ?? 0); document.documentElement.style.overflow = 'hidden'")
            time.sleep(0.4)
            nothing_private(browser, f"{short}/4-settings")
            browser.save_screenshot(str(store / short / "4-settings.png"))
            seen(browser, f"{short}/4-settings.png")
            browser.execute_script("document.documentElement.style.overflow = ''")
            # 2: a meeting while it records, from the window's button, named as the team's own meeting: its time large in
            # the who-spoke area, both meters (#1076, #1112). Taken last, so that no other shot shows it.
            live = lambda b: "live" in (b.find_element(By.ID, "record").get_attribute("class") or "")
            press(browser, "record")
            wait_for(browser, lambda b: live(b) and any(f.is_dir() and f.name not in names and (f / "session.json").exists() for f in meetings.iterdir()), 10)
            recording = next(f for f in meetings.iterdir() if f.is_dir() and f.name not in names)
            browser.execute_script("location.hash = arguments[0]", f"#/meeting/{recording.name}")
            wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting')?.dataset.name") == recording.name
                     and b.find_elements(By.ID, "rename"), 10)
            press(browser, "rename")
            # Its field opens holding what the heading said: selected, so that the name typed replaces it.
            wait_for(browser, lambda b: b.execute_script("const f = document.getElementById('naming');"
                                                         " if (f && document.activeElement === f) { f.select(); return true; } return false"), 5)
            ActionChains(browser).send_keys(said["titles"][0] + Keys.ENTER).perform()
            wait_for(browser, lambda b: b.execute_script("return document.querySelector('#meeting h1')?.textContent") == said["titles"][0], 5)
            # Both sides heard a moment, so that each meter shows a level.
            wait_for(browser, lambda b: b.execute_script("const m = [...document.querySelectorAll('#meeting .page-level')];"
                                                         " return m.length === 2 && m.every(e => Number(e.getAttribute('aria-valuenow')) > 0)"), 10)
            # A minute in at least, as a meeting under way is (D176): its time read from the shell's clock, so waited for.
            wait_for(browser, lambda b: (lambda t: bool(re.fullmatch(r"\d+:\d\d:\d\d", t)) and not re.match(r"0*:00:", t))(
                b.execute_script("return document.getElementById('page-time')?.textContent || ''")), 90)
            browser.execute_script("document.activeElement.blur(); scrollTo(0, 0); document.documentElement.style.overflow = 'hidden'")
            time.sleep(0.6)
            taken[f"{short}/2-recording.png"] = browser.execute_script(
                "return {time: document.getElementById('page-time')?.textContent ?? null,"
                " meters: [...document.querySelectorAll('#meeting .page-level')].map(e => Number(e.getAttribute('aria-valuenow'))),"
                " bars: [...document.querySelectorAll('#meeting .page-level')].map(e => [...e.children].map(i => i.style.height)),"
                " first: document.querySelector('#groups .session')?.getAttribute('href') ?? null, name: arguments[0]}",
                f"#/meeting/{recording.name}") | {"seed": seed}
            nothing_private(browser, f"{short}/2-recording")
            browser.save_screenshot(str(store / short / "2-recording.png"))
            seen(browser, f"{short}/2-recording.png")
            browser.execute_script("document.documentElement.style.overflow = ''")
            press(browser, "record")
            wait_for(browser, lambda b: "stopped" in (recording / "session.json").read_text() and not live(b), 10)
    # Each shot's words as its page drew them, beside it (D176): committed with the shots, `tests/words.rs` reads them.
    for shot, page in shown.items():
        (store / shot).with_suffix(".txt").write_text(page["text"].rstrip("\n") + "\n", encoding="utf-8")
    made = sorted(store.glob("*/*.png"))
    sizes = {f"{file.parent.name}/{file.name}": (png_size(file), file.stat().st_size) for file in made}
    check("the Store's screenshots: four a language, French and English, in the Store's order (D103)",
          [name for name in sizes] == [f"{short}/{n}" for short in ("en", "fr")
                                       for n in ("1-meeting.png", "2-recording.png", "3-list.png", "4-settings.png")], sorted(sizes))
    # Uploaded with their captions, in the listing's order: a caption holds no « — » either (D137, D124).
    listing = (Path(__file__).resolve().parents[4] / "docs" / "store" / "listing.md").read_text(encoding="utf-8")
    captions = re.findall(r"^\| (\d) \| `([^`]+)` \|(.*)\|$", listing, re.M)
    check("the listing names the four shots in their order, its captions without « — » (D137)",
          [name for _, name, _ in captions] == ["1-meeting.png", "2-recording.png", "3-list.png", "4-settings.png"]
          and not any("—" in said for *_, said in captions), captions)
    # What buyers read, in each language: plain sentences, no « — » either (D124).
    seen = listing.split("\n## English\n", 1)[-1].split("\n## Partner Center", 1)[0]
    check("the listing's English and French text, as the Store shows it, without « — » (D124)",
          "## Français" in seen and "—" not in seen, [line for line in seen.splitlines() if "—" in line])
    check("each at least 1366 × 768 and at most 50 MB, as Microsoft's page asks (D103)",
          bool(sizes) and all(w >= STORE_LEAST[0] and h >= STORE_LEAST[1] and 0 < size <= STORE_MOST for (w, h), size in sizes.values()),
          sizes)
    check("no screenshot says an audio deleted or one Kitokey cannot play (D103)",
          len(shown) == 8 and not any(page["freed"] for page in shown.values()), {shot: page["freed"] for shot, page in shown.items()})
    settings = {shot: page["folder"] for shot, page in shown.items() if shot.endswith("4-settings.png")}
    check("Settings' screenshot says the meetings' folder in the user's home, never the run's own path (D103)",
          len(settings) == 2 and all(folder and not folder.startswith("/") for folder in settings.values()), settings)
    hours = {shot: store_hours(page["text"]) for shot, page in shown.items()}
    told = {shot: re.findall(r"·\s*(?:voix|voice)\s*\d", page["text"]) for shot, page in shown.items()}
    check("no screenshot tells a voice apart on its own — a side or a name the person gave, never « voix 1 » (#1206)",
          len(told) == 8 and not any(told.values()), {shot: said for shot, said in told.items() if said})
    # D176: the review's shot says who spoke by name on its transcript's lines — the one who records, and each voice of
    # the call the person named —, each a line of its own in the shot's words, as the page draws a line's speaker.
    named = {shot: [name for name in [STORE_MEETINGS[shot[:2]]["named"]["me"], *STORE_MEETINGS[shot[:2]]["named"]["voices"].values()]
                    if name not in page["text"].splitlines()] for shot, page in shown.items() if shot.endswith("1-meeting.png")}
    check("D176: the meeting's shot names who spoke on its transcript's lines, the one who records and each voice named (#1205, D131)",
          len(named) == 2 and not any(named.values()), named)
    # D176: every shot of a meeting's page drawn from its tracks (#1201), never who spoke from the turns that holds the
    # place until they are read (D158): two shots of one listing, one drawing. The recording's shot shows its time and
    # meters instead (#1112): it has no tracks to read yet.
    drawn = {shot: {"columns": len(page["wave"]), "turns": len(page["lanes"])} for shot, page in shown.items()
             if shot.endswith(("1-meeting.png", "3-list.png"))}
    check("D176: each shot of a meeting's page draws its sound's waveform, never the turns drawn while it is read (#1201, D158)",
          len(drawn) == 4 and all(on["columns"] > 0 and on["turns"] == 0 for on in drawn.values()), drawn)
    check("every screenshot dates its meetings (D103)", len(hours) == 8 and all(hours.values()),
          [shot for shot, said in hours.items() if not said])
    check("every meeting and summary the screenshots date is of the working day, 8 h to 19 h (D103)",
          all(8 <= hour < 19 for said in hours.values() for hour in said),
          {shot: [hour for hour in said if not 8 <= hour < 19] for shot, said in hours.items() if any(not 8 <= hour < 19 for hour in said)})
    # Each cited « [@n] » names a line the meeting has.
    cited = {f"{short}/{kind}": [int(n) for n in re.findall(r"\[@(\d+)\]", meeting["minutes"]) if int(n) >= len(store_said(meeting))]
             for short, said in STORE_MEETINGS.items() for kind, meeting in (("opened", said), ("call", said["call"]), ("kickoff", said["kickoff"]))}
    check("every moment a summary cites is one its transcript starts a line at (D103)", not any(cited.values()), cited)
    # Who spoke, as the meeting's shot draws it from its tracks (#1201, in place of #1077's turns): each voice heard in at
    # least 4 stretches of its own — a run of bars taller than the 2 px of a silence —, both at once over a tenth at most.
    # A column holds some seconds of the meeting: where a turn passes from one voice to the other inside it, both are heard
    # there, as they were. « At once » counts the columns both are heard in with their neighbours too: two voices drawn
    # alike all along, what #1077 guards against, not the column a turn changes in (0.108 and 0.112 so, at 76d43f6).
    def heard(columns: list, side: int) -> tuple[int, list[bool]]:
        loud = [column[side][0] > 4 for column in columns]
        return sum(1 for i, on in enumerate(loud) if on and (i == 0 or not loud[i - 1])), loud
    waves = {}
    for shot, page in shown.items():
        if shot.endswith("1-meeting.png"):
            (here, mine), (others, theirs) = heard(page["wave"], 0), heard(page["wave"], 1)
            both = [a and b for a, b in zip(mine, theirs)]
            held = [on and (i == 0 or both[i - 1]) and (i == len(both) - 1 or both[i + 1]) for i, on in enumerate(both)]
            waves[shot] = (here, others, round(sum(held) / max(1, sum(a or b for a, b in zip(mine, theirs))), 3))
    check("who spoke, drawn on the meeting's shot as its waveform: each voice heard in at least 4 stretches, both at once over a tenth at most (#1201, #1077)",
          len(waves) == 2 and all(here >= 4 and others >= 4 and both <= 0.1 for here, others, both in waves.values()), waves)
    # « Vous » above the line, « Les autres » below, as the transcript's sides read top to bottom (lina, #1093).
    tops = {shot: (max((up[2] for up, _ in page["wave"]), default=None), min((down[1] for _, down in page["wave"]), default=None))
            for shot, page in shown.items() if shot.endswith("1-meeting.png")}
    check("who spoke: « Vous » above the line, every bar of it above every bar of « Les autres » (#1201, #1077)",
          len(tops) == 2 and all(here is not None and others is not None and here <= others for here, others in tops.values()), tops)
    lasted = {shot: [store_lasted(row) for row in page["said"]] for shot, page in shown.items() if shot.endswith("1-meeting.png")}
    check("every meeting the list shows lasts as such a meeting does, at least 15 min (D103)",
          len(lasted) == 2 and all(len(rows) == 6 and min(rows) >= 15 for rows in lasted.values()), lasted)
    # 2: a meeting while it records (#1126): its name, the time running large in the who-spoke area (#1112), both sides'
    # meters moving (#1076); its hour the working day's, as every shot's (the dates check above).
    live = {shot: page["live"] for shot, page in shown.items() if shot.endswith("2-recording.png")}
    check("the recording shot: a meeting named as the team's own, its time running large (#1126)",
          len(live) == 2 and all(on and re.fullmatch(r"\d+:\d\d:\d\d", on["time"]) and on["large"]
                                 and on["title"] == STORE_MEETINGS[shot[:2]]["titles"][0] for shot, on in live.items()), live)
    # What the image shows, read just before it was taken: a time already past 00:00:00, both meters moving, and the
    # recording dated as the run takes it — the newest meeting, the list's first row —, whatever the run's hour (#1126).
    check("the recording shot, as taken: its time past 00:00:00, both meters moving, the recording the list's first row (#1126)",
          len(taken) == 2 and all(on["time"] and re.fullmatch(r"\d+:\d\d:\d\d", on["time"]) and re.search(r"[1-9]", on["time"])
                                  and len(on["meters"]) == 2 and all(level > 0 for level in on["meters"])
                                  and on["first"] == on["name"] for on in taken.values()), taken)
    # D176: a recording a minute in, both meters moving — each side's trace of bars at several heights, its levels drawn
    # from the seed the shot reports, so that a shot made again shows the same —, as a buyer's call would.
    def seconds(said: str | None) -> int:
        return sum(int(part) * 60 ** at for at, part in enumerate(reversed(said.split(":")))) if said and re.fullmatch(r"\d+:\d\d:\d\d", said) else -1
    minute = {shot: {"time": on["time"], "heights": [len(set(bars)) for bars in on.get("bars", [])], "seed": on.get("seed")} for shot, on in taken.items()}
    check("D176: the recording shot, a minute in at least, both meters moving at several heights, from the seed it reports",
          len(minute) == 2 and all(seconds(on["time"]) >= 60 and len(on["heights"]) == 2 and min(on["heights"]) >= 3
                                   and isinstance(on["seed"], int) for on in minute.values()), minute)
    # D176: the list's search shows its results grouped, as D127a draws them (titles, minutes, transcripts): two groups at least.
    grouped = {shot: page["groups"] for shot, page in shown.items() if shot.endswith("3-list.png")}
    check("D176: the list shot shows the search's results grouped, two groups at least, each under its heading (D127a)",
          len(grouped) == 2 and all(len(heads) >= 2 for heads in grouped.values()), grouped)
    # D176, D223: « Rien de vos réunions ne part pour cette étape. » on the transcription's card whole, its last line 8 px at least above the frame's bottom edge (the backlog: 3 px).
    hinted = {shot: page["hint"] for shot, page in shown.items() if shot.endswith("4-settings.png")}
    # On the Mac (D140, the coordinator, 2026-12-19): 900 points high at a whole scale keep D123's tabs whole and leave the
    # hint under the frame; it may lie wholly below the bottom edge there, never across it. 1.5 would make 3840 × 2400 under
    # GTK 3, whose scale is whole.
    below = label == "Mac: "
    check("D176, D223: Settings' shot shows the transcription's « Rien de vos réunions ne part pour cette étape. » whole, its last line at least 8 px above the frame's bottom edge"
          + ("; or wholly below that edge, never cut by it" if below else ""),
          len(hinted) == 2 and all(said and all((h["top"] >= 0 and h["gap"] is not None and h["gap"] >= 8) or (below and h["top"] >= height)
                                                for h in said) for said in hinted.values()),
          hinted)
    # What D176's criterion is held by, said green too: each recording shot's time, trace heights and seed, each hint's gap.
    print(f"        D176 measured: {minute} {({shot: [h['gap'] for h in said] for shot, said in hinted.items()})}")
    # The word sought marked where it is found, in each line or row kept (#1078): accents and case aside, as the search.
    fold = lambda text: "".join(c for c in unicodedata.normalize("NFD", text) if not unicodedata.combining(c)).lower()
    marks = {shot: page["marked"][1] for shot, page in shown.items() if shot.endswith("3-list.png")}
    unmarked = {shot: lines for shot, lines in marks.items()
                if not lines or any(not marked or any(fold(m) != fold(shown[shot]["sought"][1]) for m in marked) for marked in lines)}
    check("a search marks the word it found in each row it keeps (#1078)", len(marks) == 2 and not unmarked, unmarked)
    listed = {shot: page["rows"] for shot, page in shown.items() if shot.endswith("3-list.png")}
    # The meetings its results are in, each once (D127a shows one result per meeting and group): some, not all.
    check("the list shot: a word typed in the list's search, only its meetings shown, at least two (D103)",
          len(listed) == 2 and all(2 <= seen_ < total for seen_, total in listed.values()), listed)
    fetched = {shot: page["fetch"] for shot, page in shown.items() if shot.endswith("4-settings.png")}
    check("Settings' shot shows the transcription's model on this computer, none to download (D103)",
          len(fetched) == 2 and not any(fetched.values()), fetched)
    cut = {shot: page["cut"] for shot, page in shown.items() if page["cut"]}
    check("no screenshot cuts a meeting's title or line in the list (D103)", len(shown) == 8 and not cut, cut)
    # The site shows these shots, and it holds no « — » (the decider, 2026-11-29): a meeting's title says it otherwise.
    dashed = {shot: rows for shot, page in shown.items() if (rows := [row for row in page["said"] if "—" in row])}
    check("no meeting the list shows holds « — » in its row (#1374)", len(shown) == 8 and not dashed, dashed)
    # Nor anything else a shot shows (D137): the page's words as drawn, its minutes' actions in their table included.
    dashed = {shot: [line for line in page["text"].splitlines() if "—" in line] for shot, page in shown.items() if "—" in page["text"]}
    check("no screenshot shows « — » anywhere on its page (D137)", len(shown) == 8 and not dashed, dashed)
    here = {shot: page["here"] for shot, page in shown.items() if shot.endswith("4-settings.png")}
    check("Settings' shot says the minutes written on this computer, as every meeting's are (D103)", len(here) == 2 and all(here.values()), here)
    above = {shot: page["above"] for shot, page in shown.items() if shot.endswith("4-settings.png")}
    # Its top may cut the Models card's own padding — a page scrolled —, never the card above nor a line or a control
    # (the coordinator, 2026-11-21, after #1081's longer Tester line left no offset with the card's top whole).
    # On the Mac (D140, the coordinator, 2026-12-21): Apple's 16:10 leaves no scroll with the tabs whole and both edges between
    # two rows; the card above the models may begin past the top edge there, between two of its rows, never through one.
    check("Settings' shot cuts no text or control at its top, nor the card above its models (D103)"
          + ("; on the Mac that card may begin above the edge, between two of its rows" if below else ""),
          len(above) == 2 and not any(a["leaves"] or (a["cards"] and not below) for a in above.values()), above)
    crossing = {shot: page["crossing"] for shot, page in shown.items() if shot.endswith("4-settings.png")}
    check("Settings' shot: neither of its edges goes through a control, an icon, a tab or a line of text; the card under its models goes on past"
          " the bottom edge between two rows" + (", or that edge through an engine card's own ground, holding none of them" if below else "") + " (D103, D140)",
          len(crossing) == 2 and not any(crossing.values()),
          {shot: {"crossing": crossing[shot], "fit": shown[shot]["fit"]} for shot in crossing})
    # What only a run has — a loopback address, its stand-ins' ports — never on a buyer's screen.
    run = {shot: sorted(set(re.findall(r"127\.0\.0\.1(?::\d+)?|localhost:\d+", page["text"]))) for shot, page in shown.items()}
    check("no screenshot shows an address or a port only the run has (D103)", len(run) == 8 and not any(run.values()),
          {shot: said for shot, said in run.items() if said})
    # Each step's line says where it ran (#1090): its chip's sentence, the model then « sur cet ordinateur » (D160).
    writers = {shot: page["writers"] for shot, page in shown.items() if shot.endswith("1-meeting.png")}
    check("a meeting's step says where it ran in its chip's sentence: « Qwen3 8b, sur cet ordinateur » (#1090, D160)",
          len(writers) == 2 and all(said and all(("sur cet ordinateur" if shot.startswith("fr") else "on this computer") in one for one in said)
                                    for shot, said in writers.items()), writers)
    # The minutes say a language model wrote them (Store Policies 11.16, #1092).
    ai = {shot: ("Rédigé par une IA\u00a0: relisez-le avant de le partager." if shot.startswith("fr") else "Written by AI: read it before you share it.") in page["text"]
          for shot, page in shown.items() if shot.endswith("1-meeting.png")}
    check("a meeting's minutes say an AI wrote them (#1092)", len(ai) == 2 and all(ai.values()), ai)
    # A time as each language writes it (#1075): US English no zero before the hour, French two digits. A time of
    # day, after its « · » or its « à » (`store_hours`), never a moment of the sound, « 0:45 » in both languages (#1578).
    clocks = {shot: re.findall(r"\b0\d:\d\d\s?[AP]M" if shot.startswith("en") else r"(?:· |\bà )\d:\d\d\b", page["text"])
              for shot, page in shown.items()}
    check("times written as each language does: « 2:30 PM », « 09:30 » (#1075)", len(clocks) == 8 and not any(clocks.values()),
          {shot: found for shot, found in clocks.items() if found})
    zero = {shot: page["zero"] for shot, page in shown.items() if shot.endswith("4-settings.png")}
    check("Settings' shot says the model's size as it is, never « 0 o » (D103)", len(zero) == 2 and not any(zero.values()), zero)
    # « Moteurs » from its top (D123, the coordinator, 2026-11-28): the tabs in their column (D246), the
    # models beside them, their heading in Microsoft's « top two-thirds » for what matters. D103's
    # « models at the top » was a scroll of one long page; the tab is that page now.
    framed = {shot: page["framed"] for shot, page in shown.items() if shot.endswith("4-settings.png")}
    # On the Mac (D140, the coordinator, 2026-12-21): when no scroll keeps them whole, the six tabs wholly out of the image.
    check("Settings' shot from its tab's top: the six tabs whole in the image"
          + ("; or wholly above it" if below else "") + ", the models beside them,"
          " their heading in the image's top two-thirds (D123, D103, D246)",
          len(framed) == 2 and all(len(f["tabs"]) == 6 and (all(0 <= t < b <= height for t, b in f["tabs"])
                                                            or (below and all(b <= 0 for _, b in f["tabs"])))
                                   and f["models"] is not None and f["models"] < height * 2 / 3 for f in framed.values()), framed)
