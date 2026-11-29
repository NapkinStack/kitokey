// Lot B7, PR 1b (D114), the decider's option 2 (relayed by the coordinator, 2026-11-29, over the audit's points 1 and 2):
// the app's capture in Privacy, where the proof cards' grid was, and no longer in Features. A vertical preview of a
// meeting's page (its header, then its minutes), about 55 % of the width on the right, rounded and lifted; the four
// proof cards stacked on its left, opaque, over its edge by about 48 px, as Linear's and Granola's feature sections set
// cards over a product shot. They rise one after the other; nothing moves under reduced motion. On a phone, the image
// then the cards, nothing over it. The capture in the site's theme, the toggle's as well as the system's. No marks.
// The hero 900 px tall at most at 1440.
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium as executablePath, dist, serve, unwrapped } from "./helpers.mjs";
import { chromium } from "playwright-core";
import { landing } from "../src/lib/landing.mjs";

const html = async (lang) => unwrapped(await readFile(join(dist, lang, "index.html"), "utf8"));
const between = (text, from, to) => text.slice(text.indexOf(from), text.indexOf(to, text.indexOf(from)));
const PRIVACY = { fr: "confidentialite", en: "privacy" };
const FEATURES = { fr: "fonctions", en: "features" };
const THEMES = ["light", "dark"];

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

for (const lang of ["fr", "en"]) {
  test(`/${lang}/: the capture in Privacy, the four proof cards after it; none in the hero or Features, no marks`, async () => {
    const page = await html(lang);
    assert.doesNotMatch(between(page, '<section class="hero"', "</section>"), /class="shot/, "a capture in the hero");
    assert.doesNotMatch(between(page, `id="${FEATURES[lang]}"`, "</section>"), /<figure|class="shot/, "a capture in Features");
    assert.doesNotMatch(page, /class="pins?"|data-pin=/, "a numbered mark");
    const privacy = between(page, `id="${PRIVACY[lang]}"`, "</section>");
    const shot = between(privacy, '<div class="pshot">', '<div class="proof rise">');
    assert.match(shot, /^<div class="pshot"><figure class="pshot-f rise">/);
    const cards = [...between(privacy, '<div class="proof rise">', "</section>").matchAll(/<article class="pf">[\s\S]*?<h3>([^<]+)<\/h3>/g)].map(([, h]) => h);
    assert.deepEqual(cards, landing.sovereign[lang].proof.map(([, title]) => title));
  });

  test(`/${lang}/: one picture per theme, the preview at 1320 × 1500, the minutes' crop on a phone, lazy, described`, async () => {
    const shot = between(await html(lang), '<figure class="pshot-f', "</figure>");
    for (const theme of THEMES) {
      const pic = shot.match(new RegExp(`<picture class="on-${theme}">([\\s\\S]*?)</picture>`))?.[1] ?? "";
      assert.match(pic, new RegExp(`<source media="\\(max-width: 640px\\)" srcset="/img/app/meeting-${lang}-${theme}-minutes\\.webp" width="838" height="910"`), `${theme}: the phone's crop`);
      const img = pic.match(/<img [^>]*>/)?.[0] ?? "";
      assert.match(img, new RegExp(`src="/img/app/meeting-${lang}-${theme}-preview\\.webp"`), `${theme}: the preview`);
      assert.match(img, /width="1320" height="1500"/);
      assert.match(img, /loading="lazy"/);
      assert.match(img, /alt="[^"]*Atelier Lumen[^"]*"/);
      for (const kind of ["preview", "minutes"]) {
        const file = `/img/app/meeting-${lang}-${theme}-${kind}.webp`;
        assert.ok(existsSync(join(dist, file)), `${file} not built`);
      }
    }
  });
}

test("at 1440 px, the hero 900 px tall at most", async () => {
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
      await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
      const hero = await page.evaluate(() => Math.round(document.querySelector(".hero").getBoundingClientRect().height));
      assert.ok(hero <= 900, `/${lang}/: the hero ${hero} px tall`);
      await page.close();
    }
  });
});

// Which picture shows, loaded, as the system's scheme says, then once the toggle has turned it.
async function shown(page) {
  await page.locator(".pshot-f").scrollIntoViewIfNeeded();
  await page.waitForFunction(() => [...document.querySelectorAll(".pshot-f img")].filter((i) => i.offsetParent).every((i) => i.complete));
  return page.evaluate(() => [...document.querySelectorAll(".pshot-f picture")].filter((p) => getComputedStyle(p).display !== "none")
    .map((p) => { const i = p.querySelector("img"); return { theme: p.className, src: i.currentSrc.split("/").pop(), natural: i.naturalWidth, width: Math.round(i.getBoundingClientRect().width) }; }));
}

test("the capture follows the site's theme, the system's and the toggle's", async () => {
  const found = [];
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      for (const scheme of THEMES) {
        const page = await browser.newPage({ colorScheme: scheme, viewport: { width: 1440, height: 900 } });
        await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
        const before = await shown(page);
        await page.locator(".theme-toggle").click();
        const after = await shown(page);
        const other = scheme === "light" ? "dark" : "light";
        if (before.length !== 1 || before[0].theme !== `on-${scheme}` || !(before[0].natural >= 1320)) found.push([lang, scheme, "system", before]);
        if (after.length !== 1 || after[0].theme !== `on-${other}` || !(after[0].natural >= 1320)) found.push([lang, scheme, "toggle", after]);
        await page.close();
      }
    }
  });
  assert.deepEqual(found, []);
});

test("at 1440 px, the preview about 55 % on the right, the four cards opaque on its left, over its edge by about 48 px", async () => {
  const found = [];
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      for (const scheme of THEMES) {
        const page = await browser.newPage({ colorScheme: scheme, viewport: { width: 1440, height: 900 } });
        await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
        await shown(page);
        const got = await page.evaluate(() => {
          const box = (e) => e.getBoundingClientRect();
          const wrap = document.querySelector(".pshot"), w = box(wrap);
          const pic = [...document.querySelectorAll(".pshot-f picture")].find((p) => getComputedStyle(p).display !== "none");
          const img = box(pic.querySelector("img"));
          const cards = [...document.querySelectorAll(".pshot .pf")];
          const over = Math.round(Math.max(...cards.map((c) => box(c).right)) - img.left);
          const opaque = cards.every((c) => /^rgb\(/.test(getComputedStyle(c).backgroundColor));
          // On top: the point in the overlap of each card is the card's.
          const above = cards.every((c) => { const b = box(c); return c.contains(document.elementFromPoint(b.right - 8, b.top + b.height / 2)); });
          const style = getComputedStyle(pic.querySelector("img"));
          return { share: Math.round(img.width / w.width * 100), right: Math.round(w.right - img.right), over, opaque, above,
            rounded: parseFloat(style.borderTopLeftRadius) >= 8, lifted: style.boxShadow !== "none", left: cards.every((c) => box(c).left < img.left) };
        });
        const ok = got.share >= 50 && got.share <= 60 && Math.abs(got.right) <= 1 && got.over >= 40 && got.over <= 56 && got.opaque && got.above && got.rounded && got.lifted && got.left;
        if (!ok) found.push([lang, scheme, got]);
        await page.close();
      }
    }
  });
  assert.deepEqual(found, []);
});

test("at 390 px, the minutes' crop then the four cards, nothing over it, its text legible", async () => {
  const found = [];
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      const page = await browser.newPage({ viewport: { width: 390, height: 844 } });
      await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
      const [pic] = await shown(page);
      const got = await page.evaluate(() => {
        const box = (e) => e.getBoundingClientRect();
        const img = box([...document.querySelectorAll(".pshot-f img")].find((i) => i.offsetParent));
        const cards = [...document.querySelectorAll(".pshot .pf")].map(box);
        return { under: cards.every((c) => c.top >= img.bottom), inside: cards.every((c) => c.left >= 0 && c.right <= 390), width: document.documentElement.scrollWidth };
      });
      // The crop is the app's narrow page (419 CSS px) at 2×: drawn at 0.8 of it or more, its 15 px text stays at 12.
      const ok = /-minutes\.webp$/.test(pic?.src ?? "") && pic.natural > 0 && pic.width * 2.5 >= pic.natural && got.under && got.inside && got.width === 390;
      if (!ok) found.push([lang, pic, got]);
      await page.close();
    }
  });
  assert.deepEqual(found, []);
});

test("the capture and its cards rise one after the other; under reduced motion, all is there at once", async () => {
  const found = [];
  await look(async (browser, origin) => {
    for (const reducedMotion of ["no-preference", "reduce"]) {
      const page = await browser.newPage({ reducedMotion, viewport: { width: 1440, height: 900 } });
      await page.goto(`${origin}/fr/`, { waitUntil: "networkidle" });
      const got = await page.evaluate(() => ({
        reveal: document.documentElement.classList.contains("js-reveal"),
        delays: [...document.querySelectorAll(".pshot .proof > .pf")].map((c) => parseFloat(getComputedStyle(c).transitionDelay) || 0),
        hidden: [...document.querySelectorAll(".pshot-f > *, .pshot .pf")].filter((e) => getComputedStyle(e).opacity !== "1").length,
      }));
      if (reducedMotion === "reduce" && (got.reveal || got.hidden)) found.push([reducedMotion, got]);
      if (reducedMotion === "no-preference" && !(got.reveal && got.delays.every((d, i) => i === 0 || d > got.delays[i - 1]))) found.push([reducedMotion, got]);
      await page.close();
    }
  });
  assert.deepEqual(found, []);
});
