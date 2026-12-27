// D291: what the site says of each system is what Kitokey does there today: its trial, what is ready, how it is installed.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { dist, unwrapped } from "./helpers.mjs";
import { installSource } from "../site.config.mjs";
import { channels, landing } from "../src/lib/landing.mjs";

const text = (html) => unwrapped(html).replace(/<[^>]+>/g, " ").replace(/[\s\u00a0\u202f]+/g, " ");
const page = (lang) => readFile(join(dist, lang, "index.html"), "utf8");

const TRIAL = {
  fr: { card: /14 jours et 10 réunions sous Windows, au plus long des deux 14 jours sur Mac/, answer: [/Sous Windows, l’essai dure 14 jours et 10 réunions, au plus long des deux/, /Sur Mac, il dure 14 jours/], old: /au moins 14 jours|14 jours d’essai au moins|10 réunions au moins/ },
  en: { card: /14 days and 10 meetings on Windows, whichever lasts longer 14 days on a Mac/, answer: [/On Windows, the trial lasts 14 days and 10 meetings, whichever lasts longer/, /On a Mac, it lasts 14 days/], old: /at least 14 days|14 days of trial at least|10 meetings at least/ },
};
for (const lang of ["fr", "en"]) {
  test(`/${lang}/: the trial is Windows' 14 days and 10 meetings, whichever comes last, and the Mac's 14 days (PDR-0005, PDR-0010)`, async () => {
    const said = text(await page(lang));
    assert.match(said, TRIAL[lang].card);
    for (const words of TRIAL[lang].answer) assert.match(said, words);
    assert.doesNotMatch(said, TRIAL[lang].old, "one trial said for both systems");
  });

  test(`/${lang}/: no feature is « ${lang === "fr" ? "Bientôt" : "Soon"} »: the PDF, the search and the formats are done, and so are the voices`, async () => {
    const feats = (await page(lang)).match(/<div class="feats[\s\S]*?<\/section>/)[0];
    assert.doesNotMatch(feats, /class="chip"/);
    const kinds = landing.ready[lang].feats.map(([kind]) => kind);
    for (const kind of ["file", "search", "format", "voices"]) assert.ok(kinds.includes(kind), kind);
    assert.doesNotMatch(text(await page(lang)), lang === "fr" ? /ne distingue pas encore/ : /does not yet tell/);
  });
}

test("Ubuntu is installed from its PPA, with the system's updates, in both languages", () => {
  const [, , commands] = channels.find(([os]) => os === "ubuntu");
  assert.equal(commands, "sudo add-apt-repository ppa:napkinstack/kitokey\nsudo apt install kitokey");
  assert.equal(landing.price.fr.linux[4][1][1], "depuis un dépôt");
  assert.equal(landing.price.en.linux[4][1][1], "from a repository");
});

for (const lang of ["fr", "en"]) {
  test(`/${lang}/: the requirements name each system Kitokey runs on, the distributions README.md installs it on`, async () => {
    const said = text((await page(lang)).match(/<ul class="need-os">[\s\S]*?<\/ul>/)?.[0] ?? "");
    for (const words of [/Windows 10 \(version 2004\)/, /Windows 11/, /macOS 14\.6/, /Ubuntu 24\.04/, /Debian 13/, lang === "fr" ? /Fedora 43 à 45/ : /Fedora 43 to 45/]) assert.match(said, words);
    const readme = await readFile(installSource, "utf8");
    for (const words of ["On Fedora 43, 44 and 45", "On Ubuntu 24.04", "On Debian 13"]) assert.ok(readme.includes(words), words);
  });
}

// Read against the app on 2026-12-27: each said more than Kitokey does. The page's words, then what replaces them.
const WIDE = {
  fr: { refused: [/choisissez à chaque fois/, /confiée à un service en ligne/, /Dès la fin de l’appel, si/, /tout seul à la fin de l’appel/, /compte rendu quand vous raccrochez/, /N’importe quel ordinateur|ou n’importe lequel/, /\b8 langues(?! transcrites)/],
    said: [/en refaisant le compte rendu/, /confiée à une IA en ligne/, /Quand vous arrêtez l’enregistrement, si un moteur/, /tout seul quand vous arrêtez l’enregistrement/, /trop longue pour la mémoire de votre ordinateur, il attend votre accord/, /pris en charge convient/, /8 langues transcrites/, /sauf si vous coupez ce rappel/],
    processor: /processeur Intel ou AMD récent/g },
  en: { refused: [/choose each time/, /given to an online service/, /As soon as the call ends, if/, /on their own when the call ends/, /read the minutes when you hang up/, /Any computer will do|or any computer/, /\b8 languages(?! transcribed)/],
    said: [/when you redo the minutes/, /given to an online AI/, /When you stop recording, if a writing engine/, /on their own when you stop recording/, /too long for your computer’s memory, they wait for your go-ahead/, /Any supported computer will do/, /8 languages transcribed/, /unless you turn this reminder off/],
    processor: /a recent Intel or AMD processor/g },
};
for (const lang of ["fr", "en"]) {
  test(`/${lang}/: a format, a confidential meeting, the minutes' start, the computer, the languages and the reminder are said as the app does them`, async () => {
    const said = text(await page(lang));
    assert.deepEqual(WIDE[lang].refused.map((r) => said.match(r)?.[0]).filter(Boolean), []);
    for (const words of WIDE[lang].said) assert.match(said, words);
    // x86-64 with AVX2 alone on Windows and Linux (D27): said for both, in plain words.
    assert.equal((said.match(WIDE[lang].processor) ?? []).length, 2);
  });
}
