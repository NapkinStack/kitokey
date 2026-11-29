// Lot B6 (D114), the decider's reading of #1356 on 2026-11-28, through the coordinator: (1) the price in one screen,
// header included, at 1440 × 800 and 1280 × 720, one list of what is included under both cards, the Linux card without
// its empty band; (2) the install as a card of the site, light, the content's whole width, its tabs and « Copy » in its
// header, the commands in monospace on a tinted ground, Fedora's note under the card (Docker's and Stripe's docs);
// (3) the app's capture of the hero's own meeting, « Atelier Lumen », in a window with its title bar, and a crop of its
// minutes legible on a phone (Linear's and Granola's heroes).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium as executablePath, dist, serve, widened, WIDE } from "./helpers.mjs";
import { chromium } from "playwright-core";
import { landing } from "../src/lib/landing.mjs";

const html = (lang) => readFile(join(dist, lang, "index.html"), "utf8");
const between = (text, from, to) => text.slice(text.indexOf(from), text.indexOf(to, text.indexOf(from)));
const price = { fr: "prix", en: "price" };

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
  test(`/${lang}/: one list of what is included, under both cards; each card its price, its three facts, the Windows one the form`, async () => {
    const section = between(await html(lang), `id="${price[lang]}"`, "</section>");
    assert.doesNotMatch(section, /class="incl/, "a list inside a card");
    const cards = [...section.matchAll(/<article class="pcard[^"]*">([\s\S]*?)<\/article>/g)].map(([, card]) => card);
    assert.equal(cards.length, 2);
    for (const card of cards) assert.match(card, /class="amount"[\s\S]*class="strip"/);
    assert.match(cards[0], /<form class="notify" id="notify"/);
    const after = section.slice(section.lastIndexOf("</article>"));
    const items = [...after.matchAll(/<li>[\s\S]*?<\/li>/g)];
    assert.ok(after.includes('class="common"') && items.length >= 3, "the common list after the cards");
    for (const item of landing.price[lang].common[1]) assert.ok(after.includes(item), item);
  });

  test(`/${lang}/: the install's tabs and « Copy » in the card's header, Fedora's note under the card`, async () => {
    const get = between(await html(lang), 'class="wrap get"', "</section>");
    const head = between(get, 'class="code-h"', 'class="os-panel"');
    assert.match(head, /role="tablist"/);
    assert.match(head, /<button class="copy"/);
    const card = get.slice(get.indexOf('<div class="code"'), get.indexOf('<p class="os-note"'));
    assert.ok(get.indexOf('<p class="os-note"') > 0 && !card.includes("os-note"), "Fedora's note inside the card");
  });

  test(`/${lang}/: the hero's capture is its own meeting, in a window with its title bar, a crop of the minutes for a phone`, async () => {
    const hero = between(await html(lang), '<section class="hero"', "</section>");
    const shot = hero.slice(hero.indexOf('<figure class="shot-f'));
    assert.match(shot, /<div class="win-bar" aria-hidden="true">/);
    assert.match(shot, new RegExp(`<source media="\\(max-width: 640px\\)" srcset="/img/app/meeting-${lang}-minutes\\.webp"`));
    assert.match(shot, /<img class="shot"[^>]*alt="[^"]*Atelier Lumen/);
  });
}

test("the price fits one screen under the header, its title not under it, at 1440 × 800 and 1280 × 720, in both languages, in the system's font and a wider one", async () => {
  await look(async (browser, origin) => {
    for (const [width, height] of [[1440, 800], [1280, 720]]) {
      for (const lang of ["fr", "en"]) for (const wide of [false, true]) {
        const page = await browser.newPage({ viewport: { width, height } });
        await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
        if (wide) await widened(page);
        const got = await page.evaluate((id) => {
          const s = document.getElementById(id);
          s.scrollIntoView({ behavior: "instant" }); // html scrolls smoothly: measured at once, it would be mid-way (9c, 7344266)
          const head = document.querySelector("header").getBoundingClientRect().bottom;
          const last = [...s.querySelector(".wrap").children].at(-1).getBoundingClientRect();
          // Each block's height, so that a failure says where the room went (the cards' own blocks, then the section's).
          const tall = (e) => Math.round(e.getBoundingClientRect().height);
          const blocks = { section: [...s.querySelector(".wrap").children].map(tall), main: [...s.querySelectorAll(".pcard.main > *")].filter((e) => e.offsetParent).map((e) => `${e.className || e.tagName}:${tall(e)}`) };
          return { title: Math.round(s.querySelector("h2").getBoundingClientRect().top - head), end: Math.round(innerHeight - last.bottom), blocks };
        }, price[lang]);
        assert.ok(got.title >= 0 && got.end >= 0, `/${lang}/ at ${width} × ${height}${wide ? `, in ${WIDE}` : ""}: ${JSON.stringify(got)}`);
        await page.close();
      }
    }
  });
});

test("the Linux card has no empty band: its last block within 32 px of the one before, the two cards one height, in the system's font and a wider one", async () => {
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) for (const wide of [false, true]) {
      const page = await browser.newPage({ viewport: { width: 1440, height: 800 } });
      await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
      if (wide) await widened(page);
      const got = await page.evaluate(() => {
        const kids = [...document.querySelector(".pcard.linux").children].filter((e) => e.offsetParent);
        const gap = kids.slice(1).map((e, i) => e.getBoundingClientRect().top - kids[i].getBoundingClientRect().bottom);
        const [a, b] = [".pcard.main", ".pcard.linux"].map((c) => document.querySelector(c).getBoundingClientRect().height);
        return { gap: Math.round(Math.max(...gap)), heights: Math.round(Math.abs(a - b)), blocks: kids.map((e) => `${e.className || e.tagName}:${Math.round(e.getBoundingClientRect().height)}`) };
      });
      assert.ok(got.gap <= 32 && got.heights <= 1, `/${lang}/${wide ? ` in ${WIDE}` : ""}: ${JSON.stringify(got)}`);
      await page.close();
    }
  });
});

test("the install is a light card of the content's width, edged, its commands on a tinted ground; at 3:1 in the dark", async () => {
  await look(async (browser, origin) => {
    for (const scheme of ["light", "dark"]) {
      const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, colorScheme: scheme });
      const page = await context.newPage();
      await page.goto(`${origin}/fr/#still`, { waitUntil: "networkidle" });
      const got = await page.evaluate(() => {
        const lum = (c) => {
          const [r, g, b] = c.match(/\d+(\.\d+)?/g).slice(0, 3).map(Number).map((v) => v / 255).map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
          return 0.2126 * r + 0.7152 * g + 0.0722 * b;
        };
        const card = document.querySelector(".get .code"), pre = document.querySelector(".os-panel:not([hidden]) .os-code");
        const wrap = document.querySelector(".wrap.get"), w = getComputedStyle(wrap);
        const inner = wrap.getBoundingClientRect().width - parseFloat(w.paddingLeft) - parseFloat(w.paddingRight);
        const cs = getComputedStyle(card);
        return { width: Math.round(inner - card.getBoundingClientRect().width), ground: lum(cs.backgroundColor), page: lum(getComputedStyle(document.body).backgroundColor),
          edge: parseFloat(cs.borderTopWidth), tinted: getComputedStyle(pre).backgroundColor !== cs.backgroundColor && getComputedStyle(pre).backgroundColor !== "rgba(0, 0, 0, 0)",
          mono: /mono/i.test(getComputedStyle(pre).fontFamily), dark: document.documentElement.dataset.site === "dark",
          contrast: (() => { const [a, b] = [lum(cs.borderTopColor), lum(getComputedStyle(document.body).backgroundColor)].sort((x, y) => y - x); return (a + 0.05) / (b + 0.05); })() };
      });
      assert.ok(Math.abs(got.width) <= 1, `${scheme}: the card ${got.width} px short of the content's width`);
      assert.ok(got.edge >= 1 && got.tinted && got.mono, `${scheme}: ${JSON.stringify(got)}`);
      if (got.dark) assert.ok(got.contrast >= 3, `dark: its edge at ${got.contrast.toFixed(2)}:1`);
      else assert.ok(got.ground > 0.8, `light: the card's ground is not light: ${got.ground.toFixed(2)}`);
      await context.close();
    }
  });
});

test("at 390 px, the hero shows the crop of the minutes, legible: its image at least as wide as the screen's content", async () => {
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      const page = await browser.newPage({ viewport: { width: 390, height: 844 } });
      await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
      const got = await page.evaluate(() => {
        const img = document.querySelector(".hero .shot");
        return { src: img.currentSrc, natural: img.naturalWidth, shown: Math.round(img.getBoundingClientRect().width) };
      });
      assert.match(got.src, /-minutes\.webp$/, `/${lang}/: ${got.src}`);
      // Legible: the crop is the app's narrow page (419 CSS px) shot at 2×; drawn at 0.8 of its CSS width or more, its 15 px
      // text stays at 12 CSS px or more (a crop of the 1920 px shot would draw it at ~7). Loaded: a missing file has
      // naturalWidth 0, and passed the old check for nothing (b15e325, 228/228 with no crop yet).
      assert.ok(got.natural > 0 && got.shown * 2.5 >= got.natural, `/${lang}/: ${JSON.stringify(got)}`);
      await page.close();
    }
  });
});

// 9c's reading of 443a83c (2026-11-28): Fedora's note 8 to 12 px under the card (`.end p` took its margin), the install
// as far from the questions as « What a computer needs » is from the install (no 104 + 104 px), Debian's plate round.
test("Fedora's note 8 to 12 px under the install's card; the install as far from the questions as the needs from the install", async () => {
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
      await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
      const got = await page.evaluate(() => {
        const box = (e) => e.getBoundingClientRect();
        const card = box(document.querySelector(".get .code"));
        const note = [...document.querySelectorAll(".get .os-note")].find((e) => e.offsetParent);
        const gap = (a, b) => Math.round(box(b.querySelector(".sh")).top - box([...a.querySelector(".wrap").children].filter((e) => e.offsetParent).at(-1)).bottom);
        const get = document.querySelector(".wrap.get").closest("section");
        return { note: Math.round(box(note).top - card.bottom), needs: gap(get.previousElementSibling, get), faq: gap(get, get.nextElementSibling) };
      });
      assert.ok(got.note >= 8 && got.note <= 12, `/${lang}/: ${JSON.stringify(got)}`);
      assert.ok(Math.abs(got.faq - got.needs) <= 8, `/${lang}/: ${JSON.stringify(got)}`);
      await page.close();
    }
  });
});

test("Debian's mark on a round plate, in the install's tabs and in the price's strip", async () => {
  const css = await readFile(new URL("../src/styles/site.css", import.meta.url), "utf8") + await readFile(new URL("../src/styles/end.css", import.meta.url), "utf8");
  const rules = [...css.matchAll(/([^{}]*\.mark-debian)\s*\{([^}]*)\}/g)].filter(([, , body]) => /background/.test(body));
  assert.ok(rules.length >= 2, `${rules.length} plate rules`);
  for (const [, sel, body] of rules) assert.match(body, /border-radius: 50%/, sel.trim());
});

// nora's mutant n2 at acd6796 survived: Fedora's note left shown under another system's tab, and no check went red.
// The note belongs to its system's tab (site.js): shown with Fedora's, hidden and out of sight under Ubuntu's and Debian's.
test("the install's note follows its system's tab: Fedora's shown with Fedora, hidden under Ubuntu and Debian", async () => {
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
      await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
      const notes = () => page.evaluate(() => [...document.querySelectorAll(".get .os-note")].map((e) => [e.dataset.os, e.hidden, e.getClientRects().length > 0]));
      const chosen = (os) => notes().then((all) => all.map(([note, hidden, seen]) => [note, note === os ? [false, true] : [true, false], [hidden, seen]]));
      assert.ok((await notes()).some(([os]) => os === "fedora"), `/${lang}/: no Fedora note`);
      for (const os of ["fedora", "ubuntu", "debian", "fedora"]) {
        await page.click(`#os-tab-${os}`);
        for (const [note, want, got] of await chosen(os)) assert.deepEqual(got, want, `/${lang}/, ${os}'s tab: ${note}'s note [hidden, seen]`);
      }
      await page.close();
    }
  });
});
