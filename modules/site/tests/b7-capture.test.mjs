// Lot B7, PR 1b (D114), the audit of 2026-11-29 the decider validated, points 1 and 2: the app's capture out of the
// hero, at the head of the features, legible (1320 CSS px of the app drawn at 1100 px or more), marked 1, 2, 3 on
// the image and on its three cards (Linear's and Fathom's feature pages); the hero 900 px tall at most at 1440.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium as executablePath, dist, serve } from "./helpers.mjs";
import { chromium } from "playwright-core";

const html = (lang) => readFile(join(dist, lang, "index.html"), "utf8");
const between = (text, from, to) => text.slice(text.indexOf(from), text.indexOf(to, text.indexOf(from)));
const FEATURES = { fr: "fonctions", en: "features" };

for (const lang of ["fr", "en"]) {
  test(`/${lang}/: the capture out of the hero, at the head of the features, marked 1, 2, 3 on it and on its three cards`, async () => {
    const page = await html(lang);
    assert.doesNotMatch(between(page, '<section class="hero"', "</section>"), /class="shot-f/, "the capture still in the hero");
    const features = between(page, `id="${FEATURES[lang]}"`, "</section>");
    const figure = between(features, '<figure class="shot-f', "</figure>");
    assert.ok(figure.length > 0, "no capture in the features");
    assert.ok(features.indexOf('class="shot-f') < features.indexOf('class="ft"'), "the capture under the cards");
    assert.deepEqual([...figure.matchAll(/<span class="pin" data-pin="(\d)"/g)].map(([, n]) => n), ["1", "2", "3"]);
    assert.match(figure, /class="pins" aria-hidden="true"/);
    const cards = [...features.matchAll(/<article class="ft[^"]*"[^>]*>([\s\S]*?)<\/article>/g)].map(([, card]) => card);
    assert.deepEqual(cards.map((card) => card.match(/<span class="pin" data-pin="(\d)"/)?.[1]).filter(Boolean).sort(), ["1", "2", "3"]);
    assert.match(figure, /<figcaption>/);
  });
}

test("at 1440 px, the hero 900 px tall at most, the capture's 1320 CSS px of the app drawn at 1100 px or more", async () => {
  const { server, origin } = await serve();
  let browser;
  try {
    browser = await chromium.launch({ executablePath, args: ["--no-sandbox"] });
    for (const lang of ["fr", "en"]) {
      const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
      await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
      const hero = await page.evaluate(() => Math.round(document.querySelector(".hero").getBoundingClientRect().height));
      assert.ok(hero <= 900, `/${lang}/: the hero ${hero} px tall`);
      await page.locator(".shot-f .shot").scrollIntoViewIfNeeded();
      await page.waitForFunction(() => document.querySelector(".shot-f .shot").complete);
      const shot = await page.evaluate(() => { const img = document.querySelector(".shot-f .shot"); return { shown: Math.round(img.getBoundingClientRect().width), natural: img.naturalWidth }; });
      assert.ok(shot.natural >= 1320 && shot.shown >= 1100, `/${lang}/: ${JSON.stringify(shot)}`);
      await page.close();
    }
  } finally {
    await browser?.close();
    server.close();
  }
});
