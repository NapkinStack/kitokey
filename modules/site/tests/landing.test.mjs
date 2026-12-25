// D114, the landing (site v7, validated by the decider on 2026-11-26): /en/ and /fr/ hold every section their nav
// names, nothing left to measure, the install's commands as README.md gives them; the root to French.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { dist } from "./helpers.mjs";
import { installSource } from "../site.config.mjs";
import { channels, landing } from "../src/lib/landing.mjs";


// README.md's bash blocks, cut in paragraphs at blank lines, each with the system it is for: the one its
// comments name, else those the prose just before the block names (« On Fedora 43, 44 and 45 », « On Ubuntu
// 24.04 … »), else every system.
const SYSTEMS = ["fedora", "ubuntu"];
const named = (text) => SYSTEMS.filter((s) => text.toLowerCase().includes(s));
const blocks = [];
for (const [, before, block] of (await readFile(installSource, "utf8")).matchAll(/([^\n]+(?:\n[^\n]+)*)\n+```bash\n([\s\S]*?)```/g)) {
  blocks.push(block.split(/\n\s*\n/).map((paragraph) => {
    const lines = paragraph.split("\n").filter((l) => l.trim());
    const own = named(lines.map((l) => l.match(/#(.*)$/)?.[1] ?? "").join(" "));
    return { systems: own.length ? own : named(before), lines: lines.map((l) => l.replace(/\s+#.*$/, "").trim()) };
  }));
}
// A tab's commands are, line for line, one block's lines meant for its system or for every system. Debian 13
// takes Ubuntu's package (README.md, « Install it »).
const BUILT_AS = { debian: "ubuntu" };
const given = (os, commands) => blocks.some((block) => {
  const lines = block.filter((p) => !p.systems.length || p.systems.includes(BUILT_AS[os] ?? os)).flatMap((p) => p.lines);
  return lines.join("\n") === commands.join("\n");
});

const page = (lang) => readFile(join(dist, lang, "index.html"), "utf8");
const text = (html) => html.replace(/<[^>]+>/g, "").replace(/&amp;/g, "&").replace(/&gt;/g, ">").replace(/&lt;/g, "<");

for (const lang of ["en", "fr"]) {
  test(`/${lang}/: each link of its nav leads to a section of the page`, async () => {
    const html = await page(lang);
    const nav = html.match(/<nav class="nav"[^>]*>([\s\S]*?)<\/nav>/)?.[1];
    assert.ok(nav, "no nav links");
    const targets = [...nav.matchAll(/href="#([^"]+)"/g)].map((m) => m[1]);
    assert.deepEqual(targets, landing.nav[lang].map(([id]) => id));
    for (const id of targets) assert.match(html, new RegExp(`<section[^>]* id="${id}"`), `no section #${id}`);
  });

  test(`/${lang}/: nothing left to measure or to do`, async () => {
    assert.doesNotMatch(await page(lang), /\[(À MESURER|TO MEASURE)\]|class="todo"|TODO|XXX/);
  });

  test(`/${lang}/: the install's commands, line for line, as a block of README.md gives them for that system`, async () => {
    const html = await page(lang);
    for (const [os, , commands] of channels) {
      const shown = html.match(new RegExp(`<pre class="os-code" data-os="${os}"[^>]*>([\\s\\S]*?)</pre>`))?.[1];
      assert.ok(shown, `no commands for ${os}`);
      assert.equal(text(shown).replace(/^\$ /gm, ""), commands);
      assert.ok(given(os, commands.split("\n")), `${os}: its commands are not a README.md block's lines for ${os}`);
    }
  });

}

// The root: a 301 to /en/, no page (the decider, 2026-11-28), held by tests/b1.test.mjs.

// What a computer needs, for anyone (the decider, 2026-12-25): README.md keeps the figures and the technical words;
// the page says its least memory, and room on the disk that covers its table's, in whole gigabytes.
const needs = async () => {
  const readme = await readFile(installSource, "utf8");
  const section = readme.slice(readme.indexOf("**What a computer needs**"));
  const rows = [...section.matchAll(/^ *\| (\d+)[^|]*\|[^|]*\| ([\d.]+) GB \|$/gm)].map((m) => [Number(m[1]), Number(m[2])]);
  assert.ok(rows.length >= 2, "README.md's table of memory and free disk");
  const hour = Number(section.match(/About (\d+) GB free for each hour that records/)?.[1]);
  assert.ok(hour, "README.md's room for an hour");
  return { memory: rows.map(([m]) => m), disk: rows.map(([, d]) => d), hour };
};
const SAID = {
  fr: { memory: /avec (\d+) Go de mémoire/, more: /(\d+) Go ou plus si vos réunions sont longues/, disk: /De (\d+) à (\d+) Go de place libre/, hour: /Une heure d’enregistrement prend environ (\d+) Go/ },
  en: { memory: /with (\d+) GB of memory/, more: /(\d+) GB or more if your meetings run long/, disk: /(\d+) to (\d+) GB of free space/, hour: /An hour of recording takes about (\d+) GB/ },
};

for (const lang of ["en", "fr"]) {
  const [own, online] = landing.hardware[lang].map(([, , sub, lines]) => [sub, ...lines].join("\n"));
  const line = landing.need[lang][0], answer = landing.faq[lang][2].at(-1)[1].join("\n");

  test(`${lang}: the least memory said is README.md's table's, on the line, the card and the question; for long meetings, its next line's`, async () => {
    const { memory: [least, next] } = await needs();
    for (const said of [line, own, answer]) assert.equal(Number(said.match(SAID[lang].memory)?.[1]), least, said);
    assert.equal(Number(own.match(SAID[lang].more)?.[1]), next, own);
  });

  test(`${lang}: the free space said covers README.md's table, rounded up, and an hour recorded`, async () => {
    const { disk, hour } = await needs();
    assert.deepEqual(own.match(SAID[lang].disk)?.slice(1).map(Number), [Math.ceil(Math.min(...disk)), Math.ceil(Math.max(...disk))]);
    for (const said of [own, online]) assert.equal(Number(said.match(SAID[lang].hour)?.[1]), hour, said);
  });

  test(`${lang}: what a computer needs is said without a technical word or a decimal`, () => {
    for (const said of [line, own, online, answer]) assert.doesNotMatch(said, /vulkan|ollama|moteur|engine|\d[.,]\d/i);
  });
}
