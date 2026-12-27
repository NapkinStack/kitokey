// D292: one setting for each store (site.config.mjs, `stores`): empty, the page offers to be told; filled, the store's
// button takes that place for that system, the other system's unchanged. The first button is the visitor's system's
// (public/system.js), the others still there and in the tab order; without JavaScript, every system is offered.
import { after, before, test } from "node:test";
import assert from "node:assert/strict";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import vm from "node:vm";
import { chromium as executablePath, dist, root, serve } from "./helpers.mjs";
import { chromium } from "playwright-core";

const EXAMPLE = { windows: "https://apps.microsoft.com/detail/EXAMPLE", mac: "https://apps.apple.com/app/id0000000000" };
const SAID = {
  fr: { windows: "Télécharger dans le Microsoft Store", mac: "Télécharger dans le Mac App Store", tell: "Me prévenir de la sortie", linux: "Linux, gratuit", soon: { windows: "Bientôt sous Windows, au même prix.", mac: "Bientôt sur Mac, au même prix.", both: "Bientôt sous Windows et sur Mac, au même prix." } },
  en: { windows: "Download from the Microsoft Store", mac: "Download on the Mac App Store", tell: "Tell me when it’s out", linux: "Linux, free", soon: { windows: "Coming to Windows, at the same price.", mac: "Coming to the Mac, at the same price.", both: "Coming to Windows and the Mac, at the same price." } },
};
// The site built with each set of stores: none (dist/, the suite's own build), then each alone, then both.
const built = { none: dist };
let folder;
const env = (more) => ({ PATH: process.env.PATH, HOME: process.env.HOME, ASTRO_TELEMETRY_DISABLED: "1", PRIVACY_SOURCE: process.env.PRIVACY_SOURCE ?? "", LEGAL_TEST: "1", ...more });
const clean = (e) => Object.fromEntries(Object.entries(e).filter(([, v]) => v));
before(async () => {
  // Inside the module, in Astro's ignored folder: its build renames files, which another disk refuses.
  folder = await mkdtemp(join(root, ".astro", "stores-"));
  for (const [name, stores] of [["windows", "windows"], ["mac", "mac"], ["both", "windows,mac"]]) {
    built[name] = join(folder, name);
    const run = spawnSync(process.execPath, ["node_modules/astro/bin/astro.mjs", "build", "--outDir", built[name]], { cwd: root, env: clean(env({ STORES_TEST: stores })), encoding: "utf8" });
    assert.equal(run.status, 0, `${name}: ${run.stderr}${run.stdout}`.slice(-2000));
  }
});
after(() => rm(folder, { recursive: true, force: true }));

const page = (name, lang) => readFile(join(built[name], lang, "index.html"), "utf8");
const plain = (html) => html.replace(/<svg[\s\S]*?<\/svg>/g, "").replace(/<[^>]+>/g, " ").replace(/&#39;/g, "'").replace(/[\s\u00a0\u202f]+/g, " ").trim();
// The offers of one group of buttons, in the page's order: the systems each is for, where it leads, what it says.
const offers = (html, group) => [...html.match(new RegExp(`<div class="cta" data-offers="${group}">([\\s\\S]*?)</div><!--offers-->`))[1]
  .matchAll(/<(a|form)\b([^>]*\bdata-os="([a-z ]+)"[^>]*)>([\s\S]*?)<\/\1>/g)]
  .map(([, tag, attributes, os, inner]) => ({ tag, os, to: attributes.match(/(?:href|action)="([^"]*)"/)[1], said: plain(inner) }));

for (const lang of ["fr", "en"]) {
  const s = SAID[lang];
  test(`/${lang}/: no store's address, the page offers to be told, and Linux; no store's button`, async () => {
    const html = await page("none", lang);
    const hero = offers(html, "hero");
    assert.deepEqual(hero.map((o) => [o.os, o.to.replace(/^#.*/, "#")]), [["windows mac", "/notify"], ["linux", "#"]]);
    assert.ok(hero[0].said.includes(s.tell));
    assert.ok(plain(html).includes(s.soon.both));
    assert.doesNotMatch(html, /apps\.microsoft\.com|apps\.apple\.com/);
  });

  for (const [open, waits] of [["windows", "mac"], ["mac", "windows"]]) {
    test(`/${lang}/: ${open}'s address alone, its store's button takes its place; ${waits} still offers to be told`, async () => {
      const html = await page(open, lang);
      for (const group of ["hero", "final"]) {
        const [store, told, linux] = offers(html, group);
        assert.deepEqual(store, { tag: "a", os: open, to: EXAMPLE[open], said: s[open] }, group);
        assert.equal(told.os, waits);
        assert.ok(told.said.includes(s.tell), told.said);
        assert.equal(told.to, group === "hero" ? "/notify" : "#notify");
        assert.equal(linux.os, "linux");
      }
      const price = html.match(/<article class="pcard main">[\s\S]*?<\/article>/)[0];
      assert.ok(price.includes(`href="${EXAMPLE[open]}"`), "the price's card leads to the store too");
      assert.match(price, /<form class="notify" id="notify"/);
      assert.ok(plain(html).includes(s.soon[waits]));
      assert.ok(!plain(html).includes(s.soon[open]) && !plain(html).includes(s.soon.both), `${open} still said to come`);
      assert.ok(!html.includes(EXAMPLE[waits]), `${waits}'s store shown without its address`);
    });
  }

  test(`/${lang}/: both addresses, two stores' buttons, nothing left to be told of, no link to a form that is gone`, async () => {
    const html = await page("both", lang);
    for (const group of ["hero", "final"]) assert.deepEqual(offers(html, group).map((o) => o.os), ["windows", "mac", "linux"], group);
    assert.doesNotMatch(html, /action="\/notify"|href="#notify"/);
    for (const soon of Object.values(s.soon)) assert.ok(!plain(html).includes(soon), soon);
  });
}

const loads = (more) => spawnSync(process.execPath, ["--input-type=module", "-e", "await import('./site.config.mjs')"], { cwd: root, env: { PATH: process.env.PATH, ...more }, encoding: "utf8" });
test("the tests' stores are refused on Cloudflare Pages, and an address that is not a store's page is refused", async () => {
  const slipped = loads({ STORES_TEST: "windows", CF_PAGES: "1" });
  assert.notEqual(slipped.status, 0);
  assert.match(slipped.stderr, /STORES_TEST/);
  assert.equal(loads({ CF_PAGES: "1" }).status, 0);
  const { storePage } = await import("../site.config.mjs");
  assert.equal(storePage("windows", ""), "");
  for (const [os, to] of Object.entries(EXAMPLE)) assert.equal(storePage(os, to), to);
  for (const [os, to] of [["windows", EXAMPLE.mac], ["mac", EXAMPLE.windows], ["mac", "http://apps.apple.com/app/id1"], ["windows", "https://apps.microsoft.com.example.org/detail/X"]]) {
    assert.throws(() => storePage(os, to), new RegExp(os), `${os}: ${to}`);
  }
});

// The visitor's systems, as browsers say them. A telephone runs no Kitokey: the page keeps its own order there.
const VISITORS = {
  windows: ["Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/143.0.0.0 Safari/537.36 Edg/143.0.0.0", 0],
  mac: ["Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.1 Safari/605.1.15", 0],
  linux: ["Mozilla/5.0 (X11; Linux x86_64; rv:146.0) Gecko/20100101 Firefox/146.0", 0],
  android: ["Mozilla/5.0 (Linux; Android 16; Pixel 10) AppleWebKit/537.36 Chrome/143.0.0.0 Mobile Safari/537.36", 5],
  iphone: ["Mozilla/5.0 (iPhone; CPU iPhone OS 26_1 like Mac OS X) AppleWebKit/605.1.15 Version/26.1 Mobile/15E148 Safari/604.1", 5],
  ipad: ["Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.1 Safari/605.1.15", 5],
};
const FIRST = {
  none: { windows: "windows mac", mac: "windows mac", linux: "linux", android: "windows mac", iphone: "windows mac", ipad: "windows mac" },
  windows: { windows: "windows", mac: "mac", linux: "linux", android: "windows", iphone: "windows", ipad: "windows" },
  mac: { windows: "windows", mac: "mac", linux: "linux", android: "mac", iphone: "mac", ipad: "mac" },
  both: { windows: "windows", mac: "mac", linux: "linux", android: "windows", iphone: "windows", ipad: "windows" },
};
test("the script puts the visitor's system first in each group, and takes none of the others away", async () => {
  const script = await readFile(join(dist, "system.js"), "utf8");
  for (const [name, visitors] of Object.entries(FIRST)) {
    const order = offers(await page(name, "fr"), "hero").map((o) => o.os);
    for (const [who, first] of Object.entries(visitors)) {
      const children = order.map((os) => ({ dataset: { os } }));
      const group = { get children() { return children; }, prepend(el) { children.splice(children.indexOf(el), 1); children.unshift(el); } };
      const [userAgent, maxTouchPoints] = VISITORS[who];
      vm.runInNewContext(script, { navigator: { userAgent, maxTouchPoints }, document: { querySelectorAll: () => [group] } });
      const got = children.map((el) => el.dataset.os);
      assert.equal(got[0], first, `${name}, ${who}`);
      assert.deepEqual([...got].sort(), [...order].sort(), `${name}, ${who}: an offer lost`);
    }
  }
});

// The price is the paid systems': read above their offer, never above Linux's, « Linux, free » first or not.
test("the hero's price stands by the offers it is the price of: above them, and under the group once Linux comes first", async () => {
  const script = await readFile(join(dist, "system.js"), "utf8");
  for (const name of Object.keys(FIRST)) for (const lang of ["fr", "en"]) {
    const html = await page(name, lang);
    // Without JavaScript: the price, then at once the group, whose first offer is a paid system's.
    assert.match(html, /<p class="buy-line" data-price>[^<]*<\/p>\s*(?:<!--[\s\S]*?-->\s*)?<div class="cta" data-offers="hero">/, `${name}, ${lang}`);
    const order = offers(html, "hero").map((o) => o.os);
    assert.notEqual(order[0], "linux", `${name}, ${lang}`);
    // The last call says for whom the price is: its sentence stands above every offer, whichever is first.
    assert.match(plain(html), lang === "fr" ? /Sous Windows et sur Mac : essai gratuit, puis 69 € une fois\. Gratuit sous Linux\./ : /On Windows and the Mac: free trial, then \$69 once\. Free on Linux\./);
    for (const [who, [userAgent, maxTouchPoints]] of Object.entries(VISITORS)) {
      const around = ["price", "group"];
      const children = order.map((os) => ({ dataset: { os } }));
      const price = { matches: (selector) => selector === "[data-price]" };
      const group = { previousElementSibling: price, get children() { return children; }, prepend(el) { children.splice(children.indexOf(el), 1); children.unshift(el); },
        after(el) { assert.equal(el, price); around.reverse(); } };
      vm.runInNewContext(script, { navigator: { userAgent, maxTouchPoints }, document: { querySelectorAll: () => [group] } });
      assert.deepEqual(around, who === "linux" ? ["group", "price"] : ["price", "group"], `${name}, ${who}`);
    }
  }
});

// Today's page, with no store, then both stores; a telephone as Chromium stands for one, narrow and touched.
test("in a browser: each group's first offer is the visitor's system's, the others reached by Tab; without JavaScript all are shown", async () => {
  let browser;
  const servers = [];
  try {
    browser = await chromium.launch({ executablePath, args: ["--no-sandbox"] });
    for (const name of ["none", "both"]) {
      const { server, origin } = await serve(built[name]);
      servers.push(server);
      for (const lang of ["fr", "en"]) for (const [who, javaScriptEnabled] of [["windows", true], ["mac", true], ["linux", true], ["android", true], ["mac", false]]) {
        const phone = who === "android";
        const context = await browser.newContext({ userAgent: VISITORS[who][0], javaScriptEnabled, isMobile: phone, hasTouch: phone, viewport: phone ? { width: 390, height: 844 } : { width: 1440, height: 900 } });
        const tab = await context.newPage();
        await tab.goto(`${origin}/${lang}/`, { waitUntil: "load" });
        const at = `${name}, ${lang}, ${who}`;
        for (const group of ["hero", "final"]) {
          const links = tab.locator(`[data-offers="${group}"] > [data-os]`);
          const order = [];
          for (let i = 0; i < await links.count(); i += 1) {
            assert.ok(await links.nth(i).isVisible(), `${at}, ${group}: offer ${i} not shown`);
            order.push(await links.nth(i).getAttribute("data-os"));
          }
          assert.deepEqual([...order].sort(), name === "both" ? ["linux", "mac", "windows"] : ["linux", "windows mac"], `${at}, ${group}`);
          assert.equal(order[0], javaScriptEnabled ? FIRST[name][who] : FIRST[name].android, `${at}, ${group}`);
          if (!javaScriptEnabled) continue;
          // An offer may hold several stops, the form its field, its button and its link: each offer in turn, none skipped.
          const inside = () => tab.evaluate((g) => document.activeElement.closest(`[data-offers="${g}"] > [data-os]`)?.dataset.os, group);
          await links.first().evaluate((el) => (el.matches("a") ? el : el.querySelector("input:not([type=hidden]), button")).focus());
          const reached = [await inside()];
          for (let i = 0; i < 8 && reached.length < order.length; i += 1) {
            await tab.keyboard.press("Tab");
            const os = await inside();
            if (os !== reached.at(-1)) reached.push(os);
          }
          assert.deepEqual(reached, order, `${at}, ${group}: Tab`);
        }
        const [price, linux] = await Promise.all([".hero .buy-line", '.hero [data-os="linux"]'].map((s) => tab.locator(s).boundingBox()));
        const first = tab.locator('[data-offers="hero"] > [data-os]').first();
        if (await first.getAttribute("data-os") === "linux") assert.ok(price.y >= linux.y + linux.height, `${at}: the price read above « Linux »`);
        else assert.ok(price.y + price.height <= (await first.boundingBox()).y, `${at}: the price not above its offer`);
        await context.close();
      }
    }
  } finally {
    await browser?.close();
    for (const server of servers) server.close();
  }
});
