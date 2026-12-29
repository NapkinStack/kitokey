// D292: the two stores' buttons, always there (src/components/Stores.astro). One setting for each (site.config.mjs, `pages`):
// empty, its button says « soon » and leads to the release's form, the focus in its field; set, it leads to the store.
import { after, before, test } from "node:test";
import assert from "node:assert/strict";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { chromium as executablePath, dist, root, serve } from "./helpers.mjs";
import { stores as shipped } from "../site.config.mjs";
import { chromium } from "playwright-core";

const EXAMPLE = { windows: "https://apps.microsoft.com/detail/EXAMPLE", mac: "https://apps.apple.com/app/id0000000000" };
const NAME = { windows: "Microsoft Store", mac: "Mac App Store" };
const SOON = { fr: "bientôt", en: "soon" };
const OPEN = { none: [], windows: ["windows"], mac: ["mac"], both: ["windows", "mac"] };
// The site built with each set of stores; dist/, the suite's own build, is the site as it ships.
const built = {};
let folder;
const env = (more) => ({ PATH: process.env.PATH, HOME: process.env.HOME, ASTRO_TELEMETRY_DISABLED: "1", PRIVACY_SOURCE: process.env.PRIVACY_SOURCE ?? "", LEGAL_TEST: "1", ...more });
const clean = (e) => Object.fromEntries(Object.entries(e).filter(([, v]) => v));
before(async () => {
  // Inside the module, in Astro's ignored folder: its build renames files, which another disk refuses.
  folder = await mkdtemp(join(root, ".astro", "stores-"));
  for (const [name, stores] of [["none", "none"], ["windows", "windows"], ["mac", "mac"], ["both", "windows,mac"]]) {
    built[name] = join(folder, name);
    const run = spawnSync(process.execPath, ["node_modules/astro/bin/astro.mjs", "build", "--outDir", built[name]], { cwd: root, env: clean(env({ STORES_TEST: stores })), encoding: "utf8" });
    assert.equal(run.status, 0, `${name}: ${run.stderr}${run.stdout}`.slice(-2000));
  }
});
after(() => rm(folder, { recursive: true, force: true }));

const page = (name, lang) => readFile(join(built[name], lang, "index.html"), "utf8");
const plain = (html) => html.replace(/<svg[\s\S]*?<\/svg>/g, "").replace(/<[^>]+>/g, " ").replace(/&#39;/g, "'").replace(/[\s\u00a0\u202f]+/g, " ").trim();
// The stores' buttons of one part of the page: where each leads, what it says.
const buttons = (part) => [...part.matchAll(/<a class="store" href="([^"]*)"[^>]*>([\s\S]*?)<\/a>/g)].map(([, to, inner]) => [to, plain(inner)]);
const part = (html, from, to) => { const at = html.indexOf(from); assert.ok(at >= 0, from); return html.slice(at, html.indexOf(to, at)); };

for (const lang of ["fr", "en"]) for (const [name, open] of Object.entries(OPEN)) {
  test(`/${lang}/, ${name === "none" ? "no store's address" : `the address of ${open.join(" and ")}`}: each store's button leads there, or says « ${SOON[lang]} » and leads to the form`, async () => {
    const html = await page(name, lang);
    const said = (field) => Object.keys(NAME).map((os) => (open.includes(os) ? [EXAMPLE[os], NAME[os]] : [`#${field}`, `${NAME[os]} ${SOON[lang]}`]));
    assert.deepEqual(buttons(part(html, '<section class="hero"', "</section>")), said("hero-email"), "the hero");
    assert.deepEqual(buttons(part(html, '<article class="pcard main">', "</article>")), said("notify-email"), "the price's card");
    // The last call: the release's form until a store opens, then the stores.
    const last = part(html, 'aria-labelledby="final-h"', "</section>");
    assert.deepEqual(buttons(last), open.length ? said("notify-email") : []);
    assert.equal(last.includes('href="#notify"'), !open.length);
    // The forms stay as long as a store waits, and no link leads to nothing.
    assert.equal(html.match(/action="\/notify"/g)?.length ?? 0, open.length === 2 ? 0 : 2);
    for (const [, id] of html.matchAll(/href="#([^"]+)"/g)) assert.ok(html.includes(`id="${id}"`), `#${id} leads to nothing`);
  });
}

test("the site as it ships: both stores' own pages, everywhere, and nothing that says Kitokey is still to come", async () => {
  assert.deepEqual(shipped, { windows: "https://apps.microsoft.com/detail/9NBCJ8LPFZK8", mac: "https://apps.apple.com/app/id6848149285" });
  for (const lang of ["fr", "en"]) {
    const html = await readFile(join(dist, lang, "index.html"), "utf8");
    assert.deepEqual(buttons(html), Array(3).fill(Object.keys(NAME).map((os) => [shipped[os], NAME[os]])).flat());
    assert.doesNotMatch(html, /\/notify|#notify|notify-|store-soon/);
    assert.doesNotMatch(plain(html), /bientôt|me prévenir|à la sortie|\bsoon\b(?! as)|tell me|when it’s out|when Kitokey is out/i);
  }
});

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

test("in a browser: a store to come takes the focus to the form's field, by the mouse and by the keyboard, without JavaScript too", async () => {
  const { server, origin } = await serve(built.none);
  let browser;
  try {
    browser = await chromium.launch({ executablePath, args: ["--no-sandbox"] });
    for (const lang of ["fr", "en"]) for (const javaScriptEnabled of [true, false]) {
      const context = await browser.newContext({ javaScriptEnabled, viewport: { width: 1280, height: 720 } });
      for (const [where, field] of [[".hero", "hero-email"], [".pcard.main", "notify-email"]]) for (const nth of [0, 1]) for (const by of ["mouse", "keyboard"]) {
        const tab = await context.newPage();
        await tab.goto(`${origin}/${lang}/`, { waitUntil: "load" });
        const button = tab.locator(`${where} .store`).nth(nth);
        if (by === "mouse") await button.click(); else { await button.focus(); await tab.keyboard.press("Enter"); }
        await tab.locator(`#${field}:focus`).waitFor({ timeout: 5000 });
        await tab.close();
      }
      await context.close();
    }
  } finally {
    await browser?.close();
    server.close();
  }
});
