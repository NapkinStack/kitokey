// Lot B7, PR 1a (D114), the independent audit of 2026-11-29 the decider validated (kitokey-team site-audit/b7-2026-11-29):
// the menu's five entries, Features first (points 5 and 9); a line of checkable proof under it (bonus 2); the hero's dots kept out of its text (bonus 5); one
// date for the demo meeting, Tuesday 17 November, 14:00 (bonus 4).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium as executablePath, dist, serve } from "./helpers.mjs";
import { chromium } from "playwright-core";

const html = (lang) => readFile(join(dist, lang, "index.html"), "utf8");
const between = (text, from, to) => text.slice(text.indexOf(from), text.indexOf(to, text.indexOf(from)));
const text = (s) => s.replace(/<[^>]+>/g, " ").replace(/\s+/g, " ").trim();
const NAV = {
  fr: [["fonctions", "Fonctionnalités"], ["confidentialite", "Confidentialité"], ["pour-qui", "Cas d’usage"], ["prix", "Tarifs"], ["faq", "Questions"]],
  en: [["features", "Features"], ["privacy", "Privacy"], ["who", "Use cases"], ["price", "Pricing"], ["faq", "FAQ"]],
};
const ORDER = {
  // B7.3 (#1362): the needs a line in the price's section, no section of their own.
  fr: ["parcours", "fonctions", "confidentialite", "pour-qui", "prix", "installer", "faq"],
  en: ["how", "features", "privacy", "who", "price", "install", "faq"],
};

async function look(fn) {
  const { server, origin } = await serve();
  let browser;
  try {
    browser = await chromium.launch({ executablePath, args: ["--no-sandbox"] });
    return await fn(browser, origin);
  } finally {
    await browser?.close();
    server.close();
  }
}

// The decider, 2026-11-29 (relayed by the coordinator): « Fonctionnalités » and « Cas d’usage » / « Use cases », the words
// SaaS sites use; the three scenes are situations, not people. The menu and each section's kicker say the same; the
// anchors stay.
for (const lang of ["fr", "en"]) {
  const other = lang === "fr" ? "en" : "fr";

  test(`/${lang}/: the features' and the use cases' kickers say their menu entries`, async () => {
    const page = await html(lang);
    for (const [id, name] of NAV[lang].filter(([id]) => ["fonctions", "features", "pour-qui", "who"].includes(id))) {
      const section = between(page, `id="${id}"`, "</section>");
      assert.match(section, new RegExp(`<p class="kicker">${name}</p>`), `#${id}`);
    }
  });

  test(`/${lang}/: the menu's five entries, Features first, each to a section of the page`, async () => {
    const page = await html(lang);
    const nav = between(page, "<nav", "</nav>");
    const links = [...nav.matchAll(/<a href="#([^"]+)"[^>]*>([\s\S]*?)<\/a>/g)].map(([, id, said]) => [id, text(said)]);
    assert.deepEqual(links, NAV[lang]);
    for (const [id] of links) assert.match(page, new RegExp(`<section[^>]* id="${id}"`), id);
  });

  test(`/${lang}/: the sections in the audit's order, the walkthrough first, the features after it`, async () => {
    const page = await html(lang);
    const main = page.slice(page.indexOf("<main"));
    const ids = [...main.matchAll(/<section[^>]* id="([^"]+)"/g)].map(([, id]) => id);
    assert.deepEqual(ids, ORDER[lang]);
  });

  test(`/${lang}/: the other language's link says where it leads, in that language`, async () => {
    const link = (await html(lang)).match(/<a class="lang"[^>]*>/)?.[0] ?? "";
    assert.match(link, new RegExp(`hreflang="${other}"`));
    assert.match(link, lang === "fr" ? /title="Read this page in English"/ : /title="Lire cette page en français"/);
  });

  test(`/${lang}/: no id is written twice`, async () => {
    const ids = [...(await html(lang)).matchAll(/ id="([^"]+)"/g)].map(([, id]) => id);
    assert.equal(new Set(ids).size, ids.length, `ids twice: ${ids.filter((id, i) => ids.indexOf(id) !== i)}`);
  });

  test(`/${lang}/: a line of checkable proof under the hero, words only`, async () => {
    const page = await html(lang);
    const proof = between(page, '<p class="proofs"', "</p>");
    assert.ok(proof, "no proof line");
    assert.doesNotMatch(proof, /<img/);
    for (const said of lang === "fr" ? ["Code source public (GPL v3)", "Aucun compte à créer", "8 langues transcrites", "Zoom, Meet, Teams"] : ["Public source code (GPL v3)", "No account to create", "8 languages transcribed", "Zoom, Meet, Teams"]) {
      assert.ok(text(proof).includes(said), said);
    }
  });

  test(`/${lang}/: one date for the demo meeting, Tuesday 17 November at 14:00, its planning due that Friday`, async () => {
    const page = text(await html(lang));
    assert.ok(page.includes(lang === "fr" ? "Mar. 17 nov., 14:00" : "Tue 17 Nov, 2:00 pm"), "the hero's card");
    assert.doesNotMatch(page, lang === "fr" ? /Aujourd’hui, 14:00|Ven\. 4 déc\./ : /Today, 2:00 pm|Fri 4 Dec/);
    assert.ok(page.includes(lang === "fr" ? "Ven. 20 nov." : "Fri 20 Nov"), "step 5's planning, the Friday after");
  });
}

test("the hero's dots stay out of its text, the stores in the first screen", async () => {
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      for (const [width, height] of [[1440, 900], [390, 844]]) {
        const page = await browser.newPage({ viewport: { width, height } });
        await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
        const got = await page.evaluate(() => {
          const stores = document.querySelector(".hero .stores").getBoundingClientRect();
          const hero = document.querySelector(".hero").getBoundingClientRect();
          const under = document.querySelector(".proofs").getBoundingClientRect().top - document.querySelector(".scene .mcard").getBoundingClientRect().bottom;
          return { storesBottom: Math.round(stores.bottom), height: Math.round(hero.height), under: Math.round(under), mask: getComputedStyle(document.querySelector(".hero .voices")).maskImage, opacity: Number(getComputedStyle(document.querySelector(".hero .voices")).opacity) };
        });
        assert.ok(got.storesBottom <= height, `/${lang}/ at ${width}: the stores end at ${got.storesBottom}`);
        assert.ok(got.under >= 8, `/${lang}/ at ${width}: the proofs ${got.under} px under the scene's card`);
        if (width === 1440) assert.match(got.mask, /linear-gradient/, `/${lang}/: the dots unmasked`);
        // nora's c3 on #1360: on a phone the dots half as strong, the PR's promise.
        if (width === 390) assert.ok(got.opacity <= 0.5, `/${lang}/ at 390: the dots' opacity ${got.opacity}`);
        await page.close();
      }
    }
  });
});
