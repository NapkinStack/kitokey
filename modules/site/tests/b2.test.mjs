// Lot B2 (D114), the decider's choice on 2026-11-28 from the board of three titles and three scenes: « Pour qui »
// titled by the line of work, as Granola's and Fireflies' pages title theirs by role; each case drawn by its scene,
// in planche v4's line like the « Fonctions » cards (Scene.astro), in place of its pictogram.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { dist } from "./helpers.mjs";

const title = { fr: "Un assistant taillé pour votre métier.", en: "An assistant made for your line of work." };
const between = (text, from, to) => text.slice(text.indexOf(from), text.indexOf(to, text.indexOf(from)));

for (const lang of ["fr", "en"]) {
  test(`/${lang}/: « ${lang === "fr" ? "Pour qui" : "Who it’s for"} » titled by the line of work, each case drawn by its scene`, async () => {
    const page = (await readFile(join(dist, lang, "index.html"), "utf8")).replace(/<span class="nb">([^<]*)<\/span>/g, "$1");
    const who = between(page, `id="${lang === "fr" ? "pour-qui" : "who"}"`, "</section>");
    assert.match(who, new RegExp(`<h2 id="[^"]+">${title[lang]}</h2>`));
    const cases = [...who.matchAll(/<article class="case">([\s\S]*?)<\/article>/g)].map(([, card]) => card);
    assert.deepEqual(cases.map((card) => card.match(/^\s*<svg class="v v-(\w+)" viewBox="0 0 240 112" aria-hidden="true" focusable="false">/)?.[1]),
      ["client", "hire", "inside"], "a scene first in each card, hidden from a screen reader");
    for (const card of cases) assert.doesNotMatch(card, /class="tile"/, "no pictogram beside its scene");
  });
}
