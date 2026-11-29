// Site v7, the walkthrough (validated by the decider on 2026-11-26): record, confidential, the two voices, the minutes,
// then (B3, 2026-11-28) the dates to a calendar and the minutes sent, as WAI-ARIA's tabs over one drawn scene; six
// static cards on a narrow screen and under reduced motion; the loop 3, 3.5, 5, 6, 5 then 5.5 s, only while visible;
// no replay button and no record button in the scene.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import vm from "node:vm";
import { dist } from "./helpers.mjs";
import { landing } from "../src/lib/landing.mjs";

const section = async (lang) => {
  const html = await readFile(join(dist, lang, "index.html"), "utf8");
  return html.match(/<section class="walk-band"[\s\S]*?<\/section>/)?.[0] ?? "";
};

for (const lang of ["fr", "en"]) {
  test(`/${lang}/: six tabs in their order, the first selected, the panel labelled by its tab`, async () => {
    const html = await section(lang);
    const tabs = [...html.matchAll(/<button type="button" class="wtab[^"]*" role="tab" id="wtab-(\d)" aria-selected="(true|false)" aria-controls="wstage" tabindex="(-?\d)"><span class="wn">\d<\/span><b>([^<]+)<\/b>/g)];
    assert.deepEqual(tabs.map((m) => m[4]), landing.walk[lang].tabs.map(([title]) => title));
    assert.deepEqual(tabs.map((m) => [m[2], m[3]]), [["true", "0"], ...Array(5).fill(["false", "-1"])]);
    assert.match(html, /<div class="wstage" id="wstage" role="tabpanel" data-step="1" aria-labelledby="wtab-1">/);
    assert.match(html, new RegExp(`role="tablist" aria-label="${landing.walk[lang].steps}"`));
  });

  test(`/${lang}/: the scene's layers are hidden from a screen reader, the six static cards say the same steps`, async () => {
    const html = await section(lang);
    const stage = html.slice(html.indexOf('id="wstage"'), html.indexOf('<div class="flow">'));
    for (const layer of ["w-bar", "w-cloud", "w-lane me", "w-lane ot", "w-flow", "w-note", "w-ban2", "w-call", "w-page", "w-dates", "w-send"]) {
      assert.match(stage, new RegExp(`class="${layer}[^"]*"(?: data-read="\\d")? aria-hidden="true"`), layer);
    }
    const cards = [...html.matchAll(/<article class="step[^"]*">[\s\S]*?<h3>(?:<svg[\s\S]*?<\/svg>)?([^<]+)<\/h3>\s*<p>([^<]+)<\/p>/g)];
    assert.deepEqual(cards.map((m) => m[1]), landing.walk[lang].tabs.map(([title]) => title));
    assert.deepEqual(cards.map((m) => m[2]), landing.walk[lang].cards);
  });

  test(`/${lang}/: no replay button, no record button, no inline style (the CSP refuses it)`, async () => {
    const html = await section(lang);
    assert.equal([...html.matchAll(/<button\b/g)].length, 6, "a button other than the six tabs");
    assert.doesNotMatch(html, /btn-primary|Revoir|Replay|class="btn\b/);
    assert.doesNotMatch(html, /\sstyle="/);
  });
}

test("the scene gives way to the six cards on a narrow screen and under reduced motion", async () => {
  const css = await readFile(new URL("../src/styles/walk.css", import.meta.url), "utf8");
  assert.match(css, /@media \(max-width: 900px\), \(prefers-reduced-motion: reduce\) \{\s*\.walk \{ display: none; \}\s*\.flow \{ display: grid; \}/);
});

// walk.js run against a stand-in page and a stand-in clock: the steps follow at 3, 3.5, 5, 6, 5 and 5.5 s once the
// scene is visible; nothing runs before, nor under reduced motion, nor with the tab hidden.
function element(props = {}) {
  const el = { children: [], dataset: {}, attrs: {}, classes: new Set(), style: { setProperty() {} }, listeners: {}, textContent: "", offsetWidth: 1, ...props };
  el.append = (...kids) => el.children.push(...kids);
  el.setAttribute = (k, v) => { el.attrs[k] = v; };
  el.removeAttribute = (k) => { delete el.attrs[k]; };
  el.addEventListener = (type, fn) => { el.listeners[type] = fn; };
  el.classList = { add: (c) => el.classes.add(c), remove: (c) => el.classes.delete(c), toggle: (c, on) => (on ?? !el.classes.has(c)) ? el.classes.add(c) : el.classes.delete(c) };
  el.matches = () => false;
  el.contains = () => false;
  el.focus = () => {};
  return el;
}

async function page({ reduced = false, hash = "" } = {}) {
  const source = await readFile(join(dist, "walk.js"), "utf8");
  const tabs = [1, 2, 3, 4, 5, 6].map((n) => element({ id: `wtab-${n}`, querySelector: (q) => ({ textContent: q === ".d" ? `step ${n} said` : `t${n}` }) }));
  for (const tab of tabs) tab.click = () => tab.listeners.click();
  const pageEl = element();
  const said = element();
  const stage = element({ querySelectorAll: () => [], querySelector: (q) => (q === ".w-said" ? said : pageEl) });
  stage.dataset.step = "1";
  const walk = element({ querySelectorAll: () => tabs });
  let now = 0, observer = null, timer = null;
  const world = {
    document: { hidden: false, getElementById: (id) => ({ walk, wstage: stage, wtime: element() })[id], querySelectorAll: () => [], createElement: () => element(), addEventListener() {}, activeElement: null },
    matchMedia: () => ({ matches: reduced, addEventListener() {} }),
    IntersectionObserver: class { constructor(fn) { observer = fn; } observe() {} },
    setInterval: (fn) => { timer = fn; return 1; }, clearInterval: () => { timer = null; },
    Date: { now: () => now },
    location: { hash },
  };
  vm.runInNewContext(source, world);
  const at = (ms) => { while (now < ms) { now += 125; timer?.(); } };
  return { stage, walk, tabs, said, page: pageEl, world, at, show: () => observer?.([{ isIntersecting: true }]), running: () => timer !== null };
}

// B7.2: a step lasts its animations' time (3, 3.5, 5, 6, 5, 5.5 s) or 2 s plus its text read at 3 words a second, the
// longer; here each tab says « tN » and « step N said », 4 words: 3.33 s, longer than step 1's 3 s alone.
test("the loop waits until the scene is visible, then steps at 3.33, 3.5, 5, 6, 5 and 5.5 s and starts again", async () => {
  const p = await page();
  assert.equal(p.running(), false, "it runs before the scene is seen");
  p.show();
  assert.equal(p.running(), true);
  const seen = [];
  let last = p.stage.dataset.step;
  for (let t = 0; t <= 29000; t += 125) {
    p.at(t);
    if (p.stage.dataset.step !== last) { last = p.stage.dataset.step; seen.push([t, last]); }
  }
  // The clock is the test's, ticking every 125 ms, so each change falls on a known tick: step 1 ends at the first tick
  // past 3334 ms plus the first tick's lag (3500), then 3.5, 5, 6, 5 and 5.5 s more. With 3 s alone it fell at 3125.
  assert.deepEqual(seen, [[3500, "2"], [7000, "3"], [12000, "4"], [18000, "5"], [23000, "6"], [28500, "1"]]);
});

test("under reduced motion, or with the tab hidden, the loop does not run", async () => {
  const still = await page({ reduced: true });
  still.show();
  assert.equal(still.running(), false, "it runs under reduced motion");
  const hidden = await page();
  hidden.world.document.hidden = true;
  hidden.show();
  assert.equal(hidden.running(), false, "it runs with the tab hidden");
});

// As for the hero (#1290): the walkthrough shares no class with the old page's rules but these, each set again under
// .walk-band in walk.css.
const SHARED = { wrap: "the page's container", ico: "a pictogram's box", kicker: "the line over the title", "sr-only": "the panel's text, read and not seen" };

test("the walkthrough takes no style of the old page by a class they share, but the ones named", async () => {
  const source = await readFile(new URL("../src/components/Landing.astro", import.meta.url), "utf8");
  const start = source.indexOf('<section class="walk-band"');
  const part = source.slice(start, source.indexOf("</section>", start));
  const classes = new Set([...part.matchAll(/class=\{?["`]([^"`]+)["`]/g)].flatMap((m) => m[1].replace(/\$\{[^}]*\}/g, "").split(/\s+/)).filter(Boolean));
  classes.add("ico");
  const css = (await readFile(new URL("../src/styles/site.css", import.meta.url), "utf8")).replace(/\/\*[\s\S]*?\*\//g, "");
  const styled = new Set([...css.matchAll(/([^{}]+)\{/g)].flatMap((m) => [...m[1].matchAll(/\.([a-zA-Z][\w-]*)/g)].map((c) => c[1])));
  const shared = [...classes].filter((c) => styled.has(c));
  assert.deepEqual(shared.filter((c) => !(c in SHARED)), [], "the walkthrough takes the old page's style by these classes");
  const own = await readFile(new URL("../src/styles/walk.css", import.meta.url), "utf8");
  for (const c of shared.filter((c) => c !== "wrap" && c !== "sr-only")) assert.match(own, new RegExp(`\\.walk-band \\.${c}\\b`), `.${c}: ${SHARED[c]}, not set again under .walk-band`);
});

test("#walk-N shows step N at its end and holds it, for a capture", async () => {
  for (const n of [1, 2, 3, 4, 5, 6]) {
    const p = await page({ hash: `#walk-${n}` });
    p.show();
    assert.equal(p.stage.dataset.step, String(n));
    assert.ok(p.walk.classes.has("frozen") && !p.walk.classes.has("auto"), "not held");
    assert.equal(p.running(), false, "it moves while held");
    assert.equal(p.page.classes.has("on"), n >= 2, "the page's lock");
  }
  const css = await readFile(new URL("../src/styles/walk.css", import.meta.url), "utf8");
  assert.match(css, /\.walk\.frozen \*[^{]*\{ animation-delay: -60s !important;[^}]*transition-duration: 0s !important; \}/);
});

test("the scene's bar is the small one, ending before the right column; a tab's sentence has room for its four lines", async () => {
  for (const lang of ["fr", "en"]) assert.match(await section(lang), /<div class="w-bar cbar sm" aria-hidden="true">/);
  const css = await readFile(new URL("../src/styles/walk.css", import.meta.url), "utf8");
  assert.match(css, /\.cbar\.sm \.mtr \.tr \{ width: 26px;/);
  assert.match(css, /\.wtab\[aria-selected="true"\] span\.d \{ max-height: 9em;/);
});

test("the panel says the selected step's sentence to a screen reader, its layers hidden", async () => {
  for (const lang of ["fr", "en"]) {
    assert.ok((await section(lang)).includes(`aria-labelledby="wtab-1"><p class="sr-only w-said">${landing.walk[lang].tabs[0][1]}</p>`), lang);
  }
  const p = await page();
  p.show();
  assert.equal(p.said.textContent, "step 1 said");
  p.at(3500); // B7.2: step 1 lasts 3.33 s here, its four words read
  assert.equal(p.said.textContent, "step 2 said");
});

test("the keyboard: End selects the last tab, the arrows wrap, each moving the roving tabindex", async () => {
  const p = await page();
  p.show();
  const key = (i, k) => p.tabs[i].listeners.keydown({ key: k, preventDefault() {} });
  const tabindex = () => p.tabs.map((t) => t.tabIndex);
  key(0, "End");
  assert.equal(p.stage.dataset.step, "6");
  assert.deepEqual(tabindex(), [-1, -1, -1, -1, -1, 0]);
  key(5, "ArrowRight");
  assert.equal(p.stage.dataset.step, "1");
  assert.deepEqual(tabindex(), [0, -1, -1, -1, -1, -1]);
  key(0, "ArrowLeft");
  assert.equal(p.stage.dataset.step, "6");
  key(5, "Home");
  assert.equal(p.stage.dataset.step, "1");
  assert.equal(p.tabs[0].attrs["aria-selected"], "true");
});

test("hovered or focused, the step holds; it goes on once the pointer and the focus have left", async () => {
  const p = await page();
  p.show();
  p.walk.listeners.mouseenter();
  p.at(8000);
  assert.equal(p.stage.dataset.step, "1", "it moved while hovered");
  p.walk.listeners.mouseleave();
  p.at(8000 + 3500); // B7.2: step 1 lasts 3.33 s here
  assert.equal(p.stage.dataset.step, "2", "it did not go on after the pointer left");
  p.walk.listeners.focusin();
  p.at(20000);
  assert.equal(p.stage.dataset.step, "2", "it moved while focused");
  p.walk.listeners.focusout({ relatedTarget: null });
  p.at(20000 + 3625);
  assert.equal(p.stage.dataset.step, "3", "it did not go on after the focus left");
});

// B3 (the decider's lot, the coordinator's word of 2026-11-28): step 5, the dates to a calendar, Google's or an .ics
// file; step 6, the minutes sent to Slack or Discord, a confidential meeting's asked first. Kitokey's own panels, in
// the app's words (modules/shell's « Dates mentionnées » and « Envoyer… »); the services named in words, no mark.
for (const lang of ["fr", "en"]) {
  test(`/${lang}/: steps 5 and 6 draw Kitokey's own panels, the services named in words and drawn by no mark`, async () => {
    const html = await section(lang);
    const w = landing.walk[lang];
    const tabs = w.tabs.slice(4).map(([title, said]) => title + " " + said).join(" ");
    for (const name of ["Google", ".ics", "Slack", "Discord"]) assert.ok(tabs.includes(name), name);
    const stage = html.slice(html.indexOf('id="wstage"'), html.indexOf('<div class="flow">'));
    const dates = stage.slice(stage.indexOf('class="w-dates"'), stage.indexOf('class="w-send"'));
    for (const said of [w.dates.title, w.dates.google, w.dates.ics, w.dates.saved]) assert.ok(dates.includes(said), said);
    const send = stage.slice(stage.indexOf('class="w-send"'));
    for (const said of [w.send.to, w.send.ask, w.send.cancel, w.send.confirm, w.send.done]) assert.ok(send.includes(said), said);
    assert.doesNotMatch(dates + send, /<img|class="mark/, "a brand's mark");
    // Written here, not read from landing.mjs, so that the word is held (nora, at d1484ad); not read from modules/shell's
    // words.rs either: another module's inside, not a contract (the kernel's boundary).
    assert.match(html, new RegExp(`<span class="share">${{ fr: "Partager", en: "Share" }[lang]}</span>`), "the page's button, the app's « Partager » (meeting_share), whose menu holds « Envoyer… »");
  });
}

test("steps 5 and 6 have their layers shown in the CSS, the panels over the page, the minutes' tab kept", async () => {
  const css = await readFile(new URL("../src/styles/walk.css", import.meta.url), "utf8");
  assert.match(css, /\[data-step="5"\] \.w-dates/);
  assert.match(css, /\[data-step="6"\] \.w-send/);
  assert.match(css, /\[data-step="5"\] \.w-page, \[data-step="6"\] \.w-page/);
  assert.match(css, /\.flow \{ display: none; grid-template-columns: repeat\(3, minmax\(0, 1fr\)\);/);
  // The audit at 5bab75a: the send dialog closes as the toast says it sent; B7.2: once its text is read (--send-ms).
  assert.match(css, /\[data-step="6"\] \.w-send \{ animation: walk-close [\d.]+s ease-in-out calc\(var\(--send-ms, 2000ms\) \+ 400ms\) forwards; \}/);
  assert.match(css, /\[data-step="6"\] \.w-toast \{ transition-delay: calc\(var\(--send-ms, 2000ms\) \+ 600ms\); \}/);
});

// The coordinator's Chromium run at b3c22ac: walk.css's own « rise » took the place of the hero's (one @keyframes name
// for the whole page, the last one wins), and the hero's card faded in under axe. No stylesheet names a keyframes
// another one names.
test("no two stylesheets name the same @keyframes: the last one would replace the other's on every page", async () => {
  const dir = new URL("../src/styles/", import.meta.url);
  const { readdir } = await import("node:fs/promises");
  const seen = {};
  for (const file of await readdir(dir)) {
    if (!file.endsWith(".css")) continue;
    for (const [, name] of (await readFile(new URL(file, dir), "utf8")).matchAll(/@keyframes ([\w-]+)/g)) (seen[name] ??= new Set()).add(file);
  }
  assert.deepEqual(Object.entries(seen).filter(([, files]) => files.size > 1).map(([name, files]) => `${name}: ${[...files].join(", ")}`), []);
});
