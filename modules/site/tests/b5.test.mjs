// Lot B5 (D114), the decider's reading of the landing on 2026-11-28 at dea3d0c: the price fits one screen and stays
// legible on a phone; « Reste sur votre ordinateur » keeps its lock alone; the install's systems are tabs above the
// code (as Docker's and Tailscale's docs choose a system), never inside the terminal; the app's capture is framed in
// the hero, under its title and its call to action, with its caption (Linear, Raycast, Granola).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium as executablePath, dist, serve } from "./helpers.mjs";
import { chromium } from "playwright-core";

const html = (lang) => readFile(join(dist, lang, "index.html"), "utf8");
const between = (text, from, to) => text.slice(text.indexOf(from), text.indexOf(to, text.indexOf(from)));

for (const lang of ["fr", "en"]) {
  test(`/${lang}/: « stays on your computer » keeps its lock, no computer's pictogram`, async () => {
    const box = between(await html(lang), '<div class="box here">', '<div class="box">');
    assert.ok(box.includes("#i-lock"), "the lock before its title");
    assert.ok(!box.includes("#i-laptop"), "no laptop in the box");
  });

  test(`/${lang}/: the install's systems are tabs above the code, each tied to its panel (WAI-ARIA APG tabs)`, async () => {
    const page = await html(lang);
    const get = page.slice(page.indexOf('class="wrap get"'));
    const list = get.indexOf('role="tablist"');
    assert.ok(list > 0 && list < get.indexOf('class="code"'), "the tablist before the code block, outside it");
    const tabs = [...get.matchAll(/<button type="button" class="os-tab" data-os="(\w+)" role="tab" id="os-tab-\1" aria-controls="os-panel-\1" aria-selected="(true|false)"/g)];
    assert.deepEqual(tabs.map(([, os]) => os), ["fedora", "ubuntu", "debian"]);
    assert.deepEqual(tabs.map(([, , on]) => on), ["true", "false", "false"]);
    for (const [, os] of tabs) assert.match(get, new RegExp(`id="os-panel-${os}" role="tabpanel" aria-labelledby="os-tab-${os}"`));
  });

  test(`/${lang}/: the app's capture is in the hero, under its call to action, framed and captioned`, async () => {
    const page = await html(lang);
    const hero = between(page, '<section class="hero"', "</section>");
    const shot = hero.indexOf('<figure class="shot-f');
    assert.ok(shot > hero.indexOf('class="cta"'), "after the call to action");
    assert.match(hero.slice(shot), /<img class="shot"[^>]*>[\s\S]*?<figcaption>[^<]+<\/figcaption>/);
    assert.equal((page.match(/class="shot"/g) ?? []).length, 1, "once on the page");
  });
}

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

const price = { fr: "prix", en: "price" };

test("the price section fits one screen of 1440 × 900 under the site's header, in both languages", async () => {
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
      await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
      const [tall, room] = await page.evaluate((id) => {
        const s = document.getElementById(id), w = s.querySelector(".wrap");
        return [Math.round(w.getBoundingClientRect().height), innerHeight - document.querySelector("header").getBoundingClientRect().height];
      }, price[lang]);
      assert.ok(tall <= room, `/${lang}/: ${tall} px for ${room}`);
      await page.close();
    }
  });
});

test("on a phone (390 px), the price stays legible: its text 14 px at least, nothing wider than the screen", async () => {
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      const page = await browser.newPage({ viewport: { width: 390, height: 844 } });
      await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
      const [small, wide] = await page.evaluate((id) => {
        const s = document.getElementById(id);
        const small = [...s.querySelectorAll("p, li, label, .strip span")].filter((e) => e.offsetParent && parseFloat(getComputedStyle(e).fontSize) < 14)
          .map((e) => `${e.className || e.tagName} ${getComputedStyle(e).fontSize}`);
        return [small, document.documentElement.scrollWidth > innerWidth];
      }, price[lang]);
      assert.deepEqual(small, [], `/${lang}/`);
      assert.equal(wide, false, `/${lang}/: the page scrolls sideways`);
      await page.close();
    }
  });
});

test("the install's tabs by the keyboard: an arrow moves the choice and the focus, its commands shown (WAI-ARIA APG)", async () => {
  await look(async (browser, origin) => {
    const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
    await page.goto(`${origin}/en/#still`, { waitUntil: "networkidle" });
    await page.focus("#os-tab-fedora");
    await page.keyboard.press("ArrowRight");
    const got = await page.evaluate(() => [document.activeElement.id, document.getElementById("os-tab-ubuntu").getAttribute("aria-selected"),
      document.getElementById("os-panel-ubuntu").hidden, document.getElementById("os-panel-fedora").hidden,
      [...document.querySelectorAll(".os-tab")].map((t) => t.tabIndex)]);
    assert.deepEqual(got, ["os-tab-ubuntu", "true", false, true, [-1, 0, -1]]);
    await page.close();
  });
});
