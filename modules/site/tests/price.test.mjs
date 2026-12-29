// #2071: the price is written in one place, src/lib/price.mjs, and both languages read it. It is one price, with no end
// said and no other to come.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";
import { join, relative } from "node:path";
import { dist, pages, root, route, unwrapped } from "./helpers.mjs";

// PDR-0009, decision 3, amended on 2026-12-29; written here a second time on purpose, to hold price.mjs to it.
const PRICE = { fr: "49,99 €", en: "$49.99" };
const OFFER = /prix de lancement|offre de lancement|durée limitée|ce prix vaut|launch price|launch offer|limited time|this price applies/i;
const COUNTRY = { fr: "Prix en France. Le store affiche celui de votre pays.", en: "Price in the United States. The store shows your country’s." };

const text = (html) => unwrapped(html).replace(/<svg[\s\S]*?<\/svg>/g, "").replace(/<[^>]+>/g, " ").replace(/&#39;/g, "’").replace(/[\s\u00a0\u202f]+/g, " ");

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
  assert.ok(amounts(await readFile(join(root, "src/lib/price.mjs"), "utf8")).length >= 2, "the sweep reads price.mjs's own");
});

test("the sweep sees a price however it is written", () => {
  for (const wrong of ["69\\u202f€", "69\u00a0€", "49,99 €", "€69", "$69", "$49.99", "69.99 USD"]) assert.equal(amounts(wrong).length, 1, wrong);
  for (const right of ["${price}", "\" $1\"", "14 jours", "69 %"]) assert.deepEqual(amounts(right), [], right);
});

for (const lang of ["fr", "en"]) {
  test(`/${lang}/: the price three times, each country's own said, no other price nor a limited offer`, async () => {
    const said = text(await readFile(join(dist, lang, "index.html"), "utf8"));
    assert.equal(said.split(PRICE[lang]).length - 1, 3, "the hero, the card and the last call");
    assert.deepEqual(amounts(said).filter((a) => a !== PRICE[lang] && !OTHER.has(a)), []);
    assert.ok(said.includes(COUNTRY[lang]));
    assert.doesNotMatch(said, OFFER);
  });
}

test("no page strikes a price through", async () => {
  for (const file of await pages()) assert.doesNotMatch(await readFile(file, "utf8"), /<(?:s|del|strike)\b|line-through/, route(file));
  for (const file of (await sources()).filter((f) => f.endsWith(".css"))) assert.doesNotMatch(await readFile(file, "utf8"), /line-through/, relative(root, file));
});
