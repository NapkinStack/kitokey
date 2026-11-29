// Lot B7, PR 2 (D114), the independent audit of 2026-11-29 the decider validated (kitokey-team site-audit/b7-2026-11-29):
// privacy's two boxes under one header, two parallel titles, a check on each row that stays, as 1Password's and Apple's
// privacy pages set « on device » beside « only if you choose » (point 4); the lock kept in the left box's tile, the
// decider's B5(2) « the padlock alone », so two locks in the section, its title's and « Confidentielle en un geste »'s
// (the coordinator, 2026-11-29). The walk says « Confidentielle » once at a time: no chip under the bar, none in the
// page's header, no lock before the static card's title (point 10).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium as executablePath, dist, serve, unwrapped } from "./helpers.mjs";
import { chromium } from "playwright-core";
import { landing } from "../src/lib/landing.mjs";

const html = async (lang) => unwrapped(await readFile(join(dist, lang, "index.html"), "utf8"));
const between = (text, from, to) => text.slice(text.indexOf(from), text.indexOf(to, text.indexOf(from)));
const count = (text, re) => [...text.matchAll(re)].length;
const PRIVACY = { fr: "confidentialite", en: "privacy" };
const TITLES = {
  fr: [["Toujours sur votre ordinateur", "Dans le dossier de votre choix."], ["Seulement si vous le choisissez", "Rien de ceci n’est activé au départ."]],
  en: [["Always on your computer", "In the folder you choose."], ["Only if you choose", "None of this is on at first."]],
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

for (const lang of ["fr", "en"]) {
  const section = async () => between(await html(lang), `<section class="mid" id="${PRIVACY[lang]}"`, "</section>");

  test(`/${lang}/: privacy's two boxes open on the same header, a tile then the title and its line`, async () => {
    const s = await section();
    const heads = [...s.matchAll(/<div class="box-h"><span class="tile[^"]*"><svg[^>]*><use href="#i-(\w+)"\/><\/svg><\/span><div><h3>([^<]+)<\/h3><p>([^<]+)<\/p><\/div><\/div>/g)];
    assert.deepEqual(heads.map((m) => [m[2], m[3]]), TITLES[lang]);
    assert.deepEqual(heads.map((m) => m[1]), ["lock", "cloud"], "the lock on the left, the cloud on the right");
    assert.match(s, /<div class="box here"><div class="box-h"><span class="tile priv">/, "the left tile in the confidential tint");
  });

  test(`/${lang}/: what stays bears a check on each row, the section two locks only`, async () => {
    const s = await section();
    const here = between(s, '<div class="box here">', '<div class="box">');
    const marks = [...here.matchAll(/<span class="r here-i" role="img" aria-label="([^"]+)"><svg[^>]*><use href="#i-(\w+)"\/>/g)];
    assert.deepEqual(marks.map((m) => m[2]), ["check", "check", "check"]);
    assert.ok(marks.every((m) => m[1] === landing.sovereign[lang].here[2]), "each check named for a screen reader");
    assert.equal(count(s, /#i-lock"/g), 2, "the left tile's and « Confidentielle en un geste »'s");
  });

  test(`/${lang}/: the walk names « ${landing.scene[lang][4]} » without a chip under the bar, in the page's header or before the card's title`, async () => {
    const page = await html(lang);
    const stage = between(page, 'id="wstage"', '<div class="flow">');
    assert.doesNotMatch(stage, /w-lockchip/);
    assert.doesNotMatch(between(stage, '<div class="hdr">', "</div>"), /chip/);
    const card = between(page, '<article class="step priv">', "</article>");
    assert.doesNotMatch(card.match(/<h3>[\s\S]*?<\/h3>/)[0], /<svg/);
    assert.equal(landing.walk[lang].lockOn, undefined, "its words gone with it");
  });
}

// At 1440, the two boxes' titles on one line (±2 px), in both languages and themes.
test("privacy's two titles stand on one line, ±2 px", async () => {
  const found = [];
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      for (const colorScheme of ["light", "dark"]) {
        const page = await browser.newPage({ colorScheme, viewport: { width: 1440, height: 900 } });
        await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
        await page.evaluate(() => document.fonts.ready);
        const tops = await page.$$eval(".mid .io .box-h h3", (hs) => hs.map((h) => h.getBoundingClientRect().top));
        if (tops.length !== 2 || Math.abs(tops[0] - tops[1]) > 2) found.push([lang, colorScheme, tops]);
        await page.close();
      }
    }
  });
  assert.deepEqual(found, []);
});

// Each step held at its end (#walk-N, walk.js): « Confidentielle » visible once at most in the scene, in any case; the
// banner of step 2 shown at step 2 only (the audit, point 10c; nora's u4); at step 4, the page's switch seen.
test("the walk shows « Confidentielle » once at most at each step; the banner at step 2 only; at step 4 the switch", async () => {
  const found = [];
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      const word = landing.scene[lang][4];
      for (let step = 1; step <= 6; step++) {
        const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
        await page.goto(`${origin}/${lang}/#walk-${step}`, { waitUntil: "networkidle" });
        await page.waitForTimeout(3500);
        const seen = await page.evaluate((word) => {
          const shown = (el) => { for (let n = el; n && n.id !== "wstage"; n = n.parentElement) { const s = getComputedStyle(n); if (s.display === "none" || s.visibility === "hidden" || Number(s.opacity) < 0.05) return false; } return el.getClientRects().length > 0; };
          const nodes = [];
          const walker = document.createTreeWalker(document.getElementById("wstage"), NodeFilter.SHOW_TEXT);
          // What is seen: the panel's sentence for a screen reader (.sr-only) is not.
          for (let n = walker.nextNode(); n; n = walker.nextNode()) if (n.textContent.toLowerCase().includes(word.toLowerCase()) && shown(n.parentElement) && !n.parentElement.closest(".sr-only")) nodes.push(n.parentElement.className);
          const sw = document.querySelector("#wstage .w-page .privpill .sw"), ban = document.querySelector("#wstage .w-ban2");
          return { nodes, sw: sw && shown(sw), ban: ban && getComputedStyle(ban).opacity };
        }, word);
        if (seen.nodes.length > 1) found.push([lang, step, "twice", seen.nodes]);
        if (step === 4 && !seen.sw) found.push([lang, step, "switch", seen.sw]);
        if (step !== 2 && seen.ban !== "0") found.push([lang, step, "banner", seen.ban]);
        await page.close();
      }
    }
  });
  assert.deepEqual(found, []);
});

// Point 3: « Pour qui » as the client scene draws it, people, an arrow, the case's document with its lock. The
// interview: the candidate facing you, a CV on the table between you, the rated grid (three rows, 2/3, 3/3, 1/3);
// the client's briefcase beside them (the coordinator, 2026-11-29); the internal meeting: a closed table seen from
// above, five seats, its minutes, no crossed-out cloud. The three meetings bear the lock the text promises.
for (const lang of ["fr", "en"]) {
  test(`/${lang}/: the three cases are people, an arrow and a locked document, each line with its lock`, async () => {
    const page = await html(lang);
    const svg = (kind) => page.match(new RegExp(`<svg class="v v-${kind}"[\\s\\S]*?</svg>`))?.[0] ?? "";
    assert.equal(count(svg("hire"), /<circle class="ring"/g), 3, "the grid's empty marks: 2/3, 3/3, 1/3");
    assert.equal(count(svg("hire"), /<circle class="accf"/g), 6, "the grid's full marks");
    assert.match(svg("hire"), /class="doc cv"/, "a CV on the table");
    assert.match(svg("client"), /class="soft bag"/, "the client's briefcase");
    assert.doesNotMatch(svg("inside"), /dash/, "no crossed-out cloud");
    assert.equal(count(svg("inside"), /<circle class="(?:acc|soft)" cx="\d+" cy="\d+" r="7"/g), 5, "five seats");
    for (const kind of ["client", "hire", "inside"]) assert.match(svg(kind), /<circle class="ok"[^>]*r="11"/, `${kind}: the lock's badge`);
    const cases = between(page, '<div class="cases', "</section>");
    assert.equal(count(cases, /<span class="sig"><svg class="ico lock"/g), 3, "each meeting's line locked");
  });
}

// The decider on the walk (2026-11-29, relayed by the coordinator): step 6's text went by too fast to be read. Each
// step lasts at least 2 s plus the time to read its visible text at 4 words a second (240 a minute, reading on a screen;
// 3 made an 83 s loop, the coordinator): the selected tab's title and
// sentence, and the scene's messages that step shows (its note, banner, cloud, dates, the send dialog and its toast);
// the minutes' page is a picture of the result, not a text to read. In step 6, the dialog closes only once its text is
// read, and the toast stays until its own is.
const MESSAGES = { 1: [".w-note"], 2: [".w-ban2"], 3: [], 4: [".w-cloud"], 5: [".w-dates"], 6: [".w-send", ".w-toast"] };
test("each step of the walk lasts 2 s plus its text read at 4 words a second; step 6's dialog and toast wait for their reading", async () => {
  const found = [];
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      for (let step = 1; step <= 6; step++) {
        const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
        await page.goto(`${origin}/${lang}/#walk-${step}`, { waitUntil: "networkidle" });
        const got = await page.evaluate(([step, messages]) => {
          const words = (el) => (el.textContent.match(/[\p{L}\p{N}][\p{L}\p{N}’'.-]*/gu) ?? []).length;
          const tab = document.querySelector(".wtab[aria-selected='true']");
          const stage = document.getElementById("wstage");
          const said = words(tab.querySelector("b")) + words(tab.querySelector(".d")) + messages.reduce((n, q) => n + words(stage.querySelector(q)), 0);
          const ms = (v) => (v.endsWith("ms") ? parseFloat(v) : parseFloat(v) * 1000);
          const duration = ms(getComputedStyle(document.getElementById("walk")).getPropertyValue("--step-ms").trim());
          const send = stage.querySelector(".w-send"), toast = stage.querySelector(".w-toast");
          return { said, duration, send: words(send), toast: words(toast), close: ms(getComputedStyle(send).getPropertyValue("--send-ms").trim() || "0ms"),
            // #walk-N freezes every animation at its end (-60s, walk.css): the delay is read with the walk unfrozen.
            press: (() => { const walk = document.getElementById("walk"); walk.classList.remove("frozen"); const d = ms(getComputedStyle(stage.querySelector(".wbtn.go")).animationDelay); walk.classList.add("frozen"); return d; })() };
        }, [step, MESSAGES[step]]);
        const bound = 2000 + got.said * 1000 / 4;
        if (!(got.duration >= bound)) found.push([lang, step, "duration", got.duration, "<", Math.ceil(bound)]);
        if (step === 6) {
          // The dialog shows at 0.5 s, its « Envoyer » pressed once its text is read, the toast 0.6 s later, then read.
          if (!(got.close >= 500 + got.send * 1000 / 4)) found.push([lang, step, "dialog", got.close, got.send]);
          // « Envoyer » pressed at --send-ms, not at a fixed time (nora's u3).
          if (got.press !== got.close) found.push([lang, step, "press", got.press, got.close]);
          if (!(got.duration >= got.close + 600 + got.toast * 1000 / 4)) found.push([lang, step, "toast", got]);
        }
        await page.close();
      }
    }
  });
  assert.deepEqual(found, []);
});

// The check on each row that stays is named (role="img"): a graphic that carries meaning, so 3:1 at least against the
// ground it stands on (WCAG 2.2, 1.4.11), which axe does not measure on an SVG's stroke (nora's u12).
test("each check of what stays stands at 3:1 at least against its row, in both themes and languages", async () => {
  const found = [];
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      for (const colorScheme of ["light", "dark"]) {
        const page = await browser.newPage({ colorScheme, viewport: { width: 1440, height: 900 } });
        await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
        const ratios = await page.$$eval(".mid .box.here .here-i", (marks) => {
          const rgb = (c) => { const x = document.createElement("canvas").getContext("2d"); x.fillStyle = c; x.fillRect(0, 0, 1, 1); return [...x.getImageData(0, 0, 1, 1).data.slice(0, 3)]; };
          const lum = (c) => { const [r, g, b] = rgb(c).map((v) => { v /= 255; return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
          const ground = (el) => { for (let n = el; n; n = n.parentElement) { const bg = getComputedStyle(n).backgroundColor; if (bg && !/rgba\(.*, 0\)$|transparent/.test(bg)) return bg; } return "rgb(255, 255, 255)"; };
          return marks.map((m) => { const a = lum(getComputedStyle(m.querySelector("svg")).stroke === "none" ? getComputedStyle(m).color : getComputedStyle(m.querySelector("svg")).stroke), b = lum(ground(m)); return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05); });
        });
        if (ratios.length !== 3 || ratios.some((r) => r < 3)) found.push([lang, colorScheme, ratios.map((r) => r.toFixed(2))]);
        await page.close();
      }
    }
  });
  assert.deepEqual(found, []);
});
