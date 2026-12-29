// #2071: the price is written in one place, src/lib/price.mjs, and both languages read it. The launch's end date is
// not decided: without one, no page says the offer ends; with one, the card says the day and the price that follows.
import { after, before, test } from "node:test";
import assert from "node:assert/strict";
import { mkdtemp, readFile, readdir, rm } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { join, relative } from "node:path";
import { chromium as executablePath, dist, pages, root, route, serve, unwrapped, widened } from "./helpers.mjs";
import { chromium } from "playwright-core";
import { offer } from "../src/lib/price.mjs";

// PDR-0009, decision 3, amended on 2026-12-29; written here a second time on purpose, to hold price.mjs to it.
const NOW = { fr: "49,99 €", en: "$49.99" };
const NEXT = { fr: "69,99 €", en: "$69.99" };
// A long date on purpose: in French it takes the card's line to two in a wide font (the one-screen test below).
const DAY = "2099-09-30";
const SAID = { fr: "Ce prix vaut jusqu’au 30 septembre 2099 inclus. Ensuite : 69,99 €.", en: "This price applies up to and including 30 September 2099. After that: $69.99." };
// A « launch price » beside a higher one to come can be read as a price cut: no page says it, with a last day or without.
const OFFER = /prix de lancement|offre de lancement|durée limitée|launch price|launch offer|limited time/i;
const COUNTRY = { fr: "Prix en France. Le store affiche celui de votre pays.", en: "Price in the United States. The store shows your country’s." };

let folder, dated;
const build = (more) => spawnSync(process.execPath, ["node_modules/astro/bin/astro.mjs", "build", "--outDir", dated], { cwd: root, encoding: "utf8",
  env: { PATH: process.env.PATH, HOME: process.env.HOME, ASTRO_TELEMETRY_DISABLED: "1", ...(process.env.PRIVACY_SOURCE && { PRIVACY_SOURCE: process.env.PRIVACY_SOURCE }), LEGAL_TEST: "1", ...more } });
before(async () => {
  folder = await mkdtemp(join(root, ".astro", "price-"));
  dated = join(folder, "dated");
  const run = build({ PRICE_END_TEST: DAY });
  assert.equal(run.status, 0, `${run.stderr}${run.stdout}`.slice(-2000));
});
after(() => rm(folder, { recursive: true, force: true }));

const text = (html) => unwrapped(html).replace(/<svg[\s\S]*?<\/svg>/g, "").replace(/<[^>]+>/g, " ").replace(/&#39;/g, "’").replace(/[\s\u00a0\u202f]+/g, " ");
const page = async (from, lang) => text(await readFile(join(from, lang, "index.html"), "utf8"));
const count = (said, words) => said.split(words).length - 1;

// An amount of money, its spaces and escapes folded: « 69 € », « €69 », « $69 »; and a price's cents alone.
const MONEY = /\d[\d.,]*(?: \d{3})* ?€|€ ?\d[\d.,]*|\$ ?\d{2}[\d.,]*|\b[46]9[.,]99\b/g;
const amounts = (source) => (source.replace(/\\u202f|\\u00a0|&nbsp;|[\u00a0\u202f]/g, " ").match(MONEY) ?? []).map((m) => m.replace(/[.,]$/, ""));
// The made-up client's quote, and typography.test.mjs's own samples: no price of Kitokey's.
const OTHER = new Set(["18 400 €", "€18,400", "25 €", "$25"]);

async function sources(dir = root) {
  const out = [];
  for (const entry of await readdir(dir, { withFileTypes: true })) {
    if (["node_modules", "dist", ".astro", "package-lock.json"].includes(entry.name)) continue;
    const path = join(dir, entry.name);
    if (entry.isDirectory()) out.push(...(await sources(path)));
    else if (/\.(astro|mjs|js|css|py|md|json|yaml|svg|txt)$/.test(entry.name)) out.push(path);
  }
  return out;
}

test("a price is written in src/lib/price.mjs alone", async () => {
  const found = [];
  for (const file of await sources()) {
    const at = relative(root, file);
    if (["src/lib/price.mjs", "tests/price.test.mjs"].includes(at)) continue;
    for (const amount of amounts(await readFile(file, "utf8"))) if (!OTHER.has(amount)) found.push(`${at}: ${amount}`);
  }
  assert.deepEqual(found, []);
  assert.ok(amounts(await readFile(join(root, "src/lib/price.mjs"), "utf8")).length >= 4, "the sweep reads price.mjs's own");
});

test("the sweep sees a price however it is written", () => {
  for (const wrong of ["69\\u202f€", "69\u00a0€", "49,99 €", "€69", "$69", "$49.99", "69.99 USD"]) assert.equal(amounts(wrong).length, 1, wrong);
  for (const right of ["${price}", "\" $1\"", "14 jours", "69 %"]) assert.deepEqual(amounts(right), [], right);
});

for (const lang of ["fr", "en"]) {
  test(`/${lang}/, no end date: today's price three times, each country's own said, nothing of a limited offer`, async () => {
    const said = await page(dist, lang);
    assert.equal(count(said, NOW[lang]), 3, "the hero, the card and the last call");
    assert.ok(said.includes(COUNTRY[lang]));
    assert.ok(!said.includes(NEXT[lang]), "the next price, with no day");
    assert.doesNotMatch(said, OFFER);
    assert.doesNotMatch(said, /ce prix vaut|this price applies/i);
  });

  test(`/${lang}/, an end date: the same price, the launch's last day and the price that follows, once, in the card`, async () => {
    const said = await page(dated, lang);
    assert.equal(count(said, NOW[lang]), 3);
    assert.equal(count(said, SAID[lang]), 1);
    assert.equal(count(said, NEXT[lang]), 1);
    assert.doesNotMatch(said, OFFER);
    assert.ok(said.includes(COUNTRY[lang]));
  });
}

test("no page strikes a price through, with an end date or without", async () => {
  for (const from of [dist, dated]) for (const file of await pages(from)) {
    assert.doesNotMatch(await readFile(file, "utf8"), /<(?:s|del|strike)\b|line-through/, from === dist ? route(file) : relative(from, file));
  }
  for (const file of (await sources()).filter((f) => f.endsWith(".css"))) assert.doesNotMatch(await readFile(file, "utf8"), /line-through/, relative(root, file));
});

test("the offer by its last day: the launch's price until then, that day included, the next one after; a wrong day refused", () => {
  const plain = (words) => words && Object.fromEntries(Object.entries(words).map(([k, v]) => [k, v.replace(/\u202f/g, " ")]));
  const at = (end, today) => { const { amount, next, until } = offer(end, today); return [plain(amount), plain(next), until]; };
  assert.deepEqual(at("", "2027-01-15"), [NOW, undefined, undefined]);
  assert.deepEqual(at("2027-05-31", "2027-05-31"), [NOW, NEXT, { fr: "31 mai 2027", en: "31 May 2027" }]);
  assert.deepEqual(at("2027-05-31", "2027-06-01"), [NEXT, undefined, undefined]);
  assert.equal(at("2027-04-01", "2027-01-15")[2].fr, "1er avril 2027");
  for (const wrong of ["31/05/2027", "2027-02-30", "2027-5-1", "soon"]) assert.throws(() => offer(wrong, "2027-01-15"), /price/, wrong);
});

// B6's one screen, with the launch's line more; the site's own build is read by tests/b6.test.mjs.
test("with an end date, the price still fits one screen of 1280 × 720 under the header, in the system's font and a wider one, and a phone's width", async () => {
  const { server, origin } = await serve(dated);
  let browser;
  try {
    browser = await chromium.launch({ executablePath, args: ["--no-sandbox"] });
    for (const [lang, id] of [["fr", "prix"], ["en", "price"]]) for (const wide of [false, true]) {
      const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
      await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
      if (wide) await widened(page);
      const left = await page.evaluate((at) => {
        const s = document.getElementById(at);
        s.scrollIntoView({ behavior: "instant" });
        return Math.round(innerHeight - [...s.querySelector(".wrap").children].at(-1).getBoundingClientRect().bottom);
      }, id);
      assert.ok(left >= 0, `/${lang}/${wide ? ", the wider font" : ""}: ${left} px`);
      await page.setViewportSize({ width: 390, height: 844 });
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390, `/${lang}/`);
      await page.close();
    }
  } finally {
    await browser?.close();
    server.close();
  }
});

test("the tests' end date is refused on Cloudflare Pages", () => {
  const loads = (more) => spawnSync(process.execPath, ["--input-type=module", "-e", "await import('./src/lib/price.mjs')"], { cwd: root, env: { PATH: process.env.PATH, ...more }, encoding: "utf8" });
  const slipped = loads({ PRICE_END_TEST: DAY, CF_PAGES: "1" });
  assert.notEqual(slipped.status, 0);
  assert.match(slipped.stderr, /PRICE_END_TEST/);
  assert.equal(loads({ CF_PAGES: "1" }).status, 0);
});
