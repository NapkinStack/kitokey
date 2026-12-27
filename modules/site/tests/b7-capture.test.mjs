// Lot B7, PR 1b (D114), direction D of the capture block, validated by the decider on 2026-11-29 (spec-d and its
// independent audit, kitokey-team/site-proto/b7-capture/): in Privacy, the four proofs as a short list on the left (an
// icon and a title, no number), the app's page bleeding off the viewport's right edge, tilted from its left edge as
// Linear's and Raycast's product shots, faded at its bottom. From 1600 px (the decider's rule), the whole window, the
// block centred on the page; below, the bleed. On a phone (the decider's rule), the proofs 2 × 2, then the minutes'
// crop cut on the right, flat, 55svh tall at most. The picture of the site's theme, the toggle's as well as the
// system's, at the same scale in both. The window, 1440 × 900 shot at 2×, is drawn smaller than its own size (about
// 0.76), so the header's « Kitokey » and both audio tracks sit whole in the frame's unmasked part, and its pixels stay
// twice the drawn ones. Tilted at rest (rotateY(-12deg) rotateX(4deg) under a 1000 px perspective, the two cards
// 128 px under it from 1041 px: the decider's option A and order, 2026-11-29), straightened while the pointer is over it; under reduced motion or on a touch
// screen, the tilt stays still (the decider, 2026-11-29, on #1368: no straightening by the scroll, which Firefox
// lacks and which ends before anyone looks). The hero 900 px tall at most at 1440. The checks are spec-d's 16, as the audit amended them (its fix 9),
// plus its fixes 1, 2 and 6.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { readFile, readdir } from "node:fs/promises";
import { join } from "node:path";
import { chromium as executablePath, dist, root, serve, unwrapped } from "./helpers.mjs";
import { chromium } from "playwright-core";
import { landing } from "../src/lib/landing.mjs";

const html = async (lang) => unwrapped(await readFile(join(dist, lang, "index.html"), "utf8"));
const between = (text, from, to) => text.slice(text.indexOf(from), text.indexOf(to, text.indexOf(from)));
const PRIVACY = { fr: "confidentialite", en: "privacy" };
const FEATURES = { fr: "fonctions", en: "features" };
const THEMES = ["light", "dark"];
// The audit's fix 5: what each title can prove, in the words the decider read.
const TITLES = {
  fr: ["Confidentielle en un geste", "Moteurs téléchargés une fois", "Vérifiable, code ouvert", "Vos réunions jamais lues par nous"],
  en: ["Confidential in one click", "Engines downloaded once", "Verifiable, open source", "Your meetings never read by us"],
};
// Read from the app's DOM when each preview was shot, in the preview's own pixels (2×): its size, the header's
// « Kitokey » and the box around both audio tracks, as [x, y, width, height], by language and theme.
const BOXES = JSON.parse(readFileSync(join(root, "tests/capture-boxes.json"), "utf8"));
const SIZE = { preview: BOXES.fr.light.size, minutes: [766, 910] };

// A WebP's own width and height, read from its header (lossy VP8, lossless VP8L or extended VP8X).
function webpSize(file) {
  const b = readFileSync(file);
  assert.equal(b.toString("ascii", 0, 4) + b.toString("ascii", 8, 12), "RIFFWEBP", `${file}: not a WebP`);
  const chunk = b.toString("ascii", 12, 16);
  if (chunk === "VP8 ") return [b.readUInt16LE(26) & 0x3fff, b.readUInt16LE(28) & 0x3fff];
  if (chunk === "VP8L") { const v = b.readUInt32LE(21); return [(v & 0x3fff) + 1, ((v >> 14) & 0x3fff) + 1]; }
  if (chunk === "VP8X") return [b.readUIntLE(24, 3) + 1, b.readUIntLE(27, 3) + 1];
  throw new Error(`${file}: unknown WebP chunk ${chunk}`);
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

for (const lang of ["fr", "en"]) {
  test(`/${lang}/: in Privacy, a list of four proofs, an icon and a title each, no number; no capture in the hero or Features`, async () => {
    const page = await html(lang);
    assert.doesNotMatch(between(page, '<section class="hero"', "</section>"), /class="shot/, "a capture in the hero");
    assert.doesNotMatch(between(page, `id="${FEATURES[lang]}"`, "</section>"), /<figure|class="shot/, "a capture in Features");
    assert.doesNotMatch(page, /class="pins?"|data-pin=/, "a numbered mark");
    const block = between(between(page, `id="${PRIVACY[lang]}"`, "</section>"), '<div class="pshot', "</figure>");
    assert.match(block, /^<div class="pshot rise"><ul class="pl">/);
    // The decider (2026-11-29, on #1382's preview) and the coordinator's copy: the kicker, the screens' own title, the
    // screens, then « Vous restez souverain. » with its lead right above the two cards, in the source as on the screen.
    const privacy = between(page, `id="${PRIVACY[lang]}"`, "</section>");
    const sv = landing.sovereign[lang];
    const at = (mark) => privacy.indexOf(mark);
    const marks = [`<h2 id="${PRIVACY[lang]}-h">${sv.h}</h2>`, '<div class="pshot', `<h3>${sv.stay}</h3>`, `<p>${sv.lead}</p>`, '<div class="io '];
    assert.equal(sv.h, { fr: "Privé dès la conception.", en: "Private by design." }[lang]);
    assert.equal(sv.stay, { fr: "Vous restez souverain.", en: "You stay in control." }[lang]);
    assert.ok(marks.every((m) => at(m) > 0), `missing: ${marks.filter((m) => at(m) <= 0)}`);
    assert.deepEqual(marks.map(at), marks.map(at).toSorted((a, b) => a - b), "not the title, the screens, « " + sv.stay + " », its lead, then the cards");
    assert.equal(privacy.split(sv.lead.slice(0, 20)).length, 2, "the lead not said once");
    assert.equal(privacy.split(sv.stay).length, 2, "« " + sv.stay + " » not said once");
    assert.equal(privacy.match(/class="kicker"/g)?.length, 1, "the kicker not once, on top");
    assert.doesNotMatch(block, /<ol|<p[ >]/, "a numbered list or a description");
    const list = between(block, '<ul class="pl">', "</ul>");
    const items = [...list.matchAll(/<li>([\s\S]*?)<\/li>/g)].map(([, li]) => li);
    assert.equal(items.length, 4);
    for (const li of items) assert.equal(li.match(/<h3>/g)?.length, 1, li);
    assert.ok(items[0].includes('class="pl-i priv"'), "the first proof's icon not in the private colour");
    const titles = items.map((li) => li.match(/<h3>([^<]+)<\/h3>/)[1]);
    assert.deepEqual(titles, TITLES[lang]);
    assert.deepEqual(landing.sovereign[lang].proof.map(([, title]) => title), TITLES[lang]);
    assert.ok(titles.every((t) => !t.includes("100")), "« 100 % »");
    assert.doesNotMatch(block.replace(/<[^>]+>/g, "\n"), /^\s*\d+\s*$/m, "a number alone");
  });

  test(`/${lang}/: one picture per theme, the preview at ${SIZE.preview.join(" × ")}, the minutes' crop at 766 × 910 on a phone, each file its declared size`, async () => {
    const shot = between(await html(lang), '<figure class="pshot-f', "</figure>");
    for (const theme of THEMES) {
      const pic = shot.match(new RegExp(`<picture class="on-${theme}">([\\s\\S]*?)</picture>`))?.[1] ?? "";
      assert.match(pic, new RegExp(`<source media="\\(max-width: 640px\\)" srcset="/img/app/meeting-${lang}-${theme}-minutes\\.webp" width="766" height="910"`), `${theme}: the phone's crop`);
      const img = pic.match(/<img [^>]*>/)?.[0] ?? "";
      assert.match(img, new RegExp(`src="/img/app/meeting-${lang}-${theme}-preview\\.webp"`), `${theme}: the preview`);
      assert.match(img, new RegExp(`width="${SIZE.preview[0]}" height="${SIZE.preview[1]}"`));
      assert.match(img, /loading="lazy"/);
      assert.ok(img.includes(`alt="${landing.sovereign[lang].shot.replaceAll("\"", "&quot;")}"`), `${theme}: the alt is not sv.shot`);
      assert.doesNotMatch(img, /aria-hidden/);
      for (const kind of ["preview", "minutes"]) {
        assert.deepEqual(webpSize(join(dist, `img/app/meeting-${lang}-${theme}-${kind}.webp`)), SIZE[kind], `${lang} ${theme} ${kind}`);
      }
    }
  });
}

test("middle.css: the old cards' rules gone, the features' cards and the theme switch kept; the straightening by hover alone, no scroll timeline", async () => {
  const css = await readFile(join(root, "src/styles/middle.css"), "utf8");
  assert.doesNotMatch(css, /pshot \.proof|\.pf\b/, "the old proof cards' rules");
  assert.match(css, /^\.mid \.ft \{ background/m, "the features' cards lost their style");
  assert.match(css, /^\.mid \.pshot-f \.on-dark, html\[data-site="dark"\] \.mid \.pshot-f \.on-light \{ display: none; \}$/m, "the theme switch");
  assert.match(css, /^html\[data-site="dark"\] \.mid \.pshot-f \.on-dark \{ display: block; \}$/m, "the theme switch");
  assert.doesNotMatch(css, /animation-timeline|view\(\)|pshot-straighten/, "the scroll's straightening is back");
  // Option A (the decider, 2026-11-29): a stronger tilt under a closer perspective.
  assert.match(css, /^\.mid \.pshot-s \{[^}]*perspective: 1000px;/m, "the container's perspective");
  assert.match(css, /^\.mid \.pshot-f \{[^}]*transform: rotateY\(-12deg\) rotateX\(4deg\);/m, "the tilt at rest");
  // Only a mouse that can hover, only with motion allowed: a touch screen and reduced motion keep the tilt still.
  assert.match(css, /@media \(min-width: 1041px\) and \(hover: hover\) and \(prefers-reduced-motion: no-preference\) \{\n(?:  \/\*[^*]*\*\/\n)?  \.mid \.pshot-f \{ transition: transform 400ms ease-out; \}\n  \.mid \.pshot-s:hover \.pshot-f \{ transform: none; \}\n\}/);
  assert.equal(css.match(/pshot[\w-]*:hover/g)?.length, 1, "a hover outside that one rule");
});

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

// The block's geometry, its one visible picture loaded first (a size read on an image not loaded is 0).
async function measure(page) {
  await page.locator(".pshot-f").scrollIntoViewIfNeeded();
  await page.waitForFunction(() => [...document.querySelectorAll(".pshot-f img")].filter((i) => i.offsetParent).every((i) => i.complete && i.naturalWidth > 0));
  return page.evaluate(() => {
    const box = (e) => e.getBoundingClientRect();
    const f = document.querySelector(".pshot-f"), F = box(f), io = box(document.querySelector(".pshot").closest("section").querySelector(".io")), L = box(document.querySelector(".pshot .pl")), P = box(document.querySelector(".pshot")), LD = box(document.querySelector(".pshot ~ .sh"));
    const sh = box(document.querySelector(".pshot").closest("section").querySelector(".sh"));
    const style = getComputedStyle(f);
    const shown = [...f.querySelectorAll("img")].filter((i) => i.offsetParent !== null);
    const img = shown[0];
    const source = img?.closest("picture").querySelector("source");
    const narrow = matchMedia("(max-width: 640px)").matches;
    const lis = [...document.querySelectorAll(".pshot .pl li")].map(box);
    const firstTitle = box(document.querySelector(".pshot .pl h3"));
    return {
      iw: innerWidth, ih: innerHeight, scroll: document.scrollingElement.scrollWidth, site: document.documentElement.dataset.site,
      F: { left: F.left, right: F.right, top: F.top, height: F.height }, L: { left: L.left, right: L.right, bottom: L.bottom, width: L.width }, shLeft: sh.left,
      gap: Math.round(LD.top - P.bottom), above: Math.round(io.top - LD.bottom), first: P.top < LD.top && LD.top < io.top, centre: (P.left + P.right) / 2, height: f.offsetHeight, transform: style.transform,
      gradients: (style.maskImage || style.webkitMaskImage || "").match(/linear-gradient/g)?.length ?? 0,
      shown: shown.length, src: img?.currentSrc ?? "", alt: img?.alt ?? "", hidden: img?.hasAttribute("aria-hidden"),
      natural: img ? [img.naturalWidth, img.naturalHeight] : [],
      declared: narrow ? [+source.getAttribute("width"), +source.getAttribute("height")] : img ? [+img.getAttribute("width"), +img.getAttribute("height")] : [],
      imgWidth: img?.offsetWidth ?? 0,
      // The picture as drawn, tilt included, and the frame's part above its fade's start (its mask opaque to 62 %).
      I: img ? (({ left, top, width, height }) => ({ left, top, width, height }))(box(img)) : null,
      seen: { left: Math.max(F.left, 0), top: F.top, right: Math.min(F.right, innerWidth), bottom: F.top + 0.62 * F.height },
      rows: new Set(lis.map((b) => Math.round(b.top))).size, cols: new Set(lis.map((b) => Math.round(b.left))).size,
      liRight: Math.max(...lis.map((b) => b.right)), titleHeight: firstTitle.height,
    };
  });
}

const VIEWPORTS = [[1280, 800], [1440, 900], [1599, 900], [1600, 900], [1920, 1080], [1040, 900], [390, 844]];

test("the block's geometry at each width, in both languages and themes (spec-d checks 3 to 11, the audit's fixes 1, 2, 3, 4, 6)", async () => {
  const found = [];
  const scale = {};
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      for (const scheme of THEMES) {
        for (const [width, height] of VIEWPORTS) {
          const page = await browser.newPage({ colorScheme: scheme, reducedMotion: "reduce", viewport: { width, height } });
          await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
          const m = await measure(page);
          const at = `/${lang}/ ${scheme} ${width}`;
          const fail = (why) => found.push([at, why, m]);
          if (m.scroll !== width) fail("a horizontal scroll");
          if (m.gradients < 1) fail("no bottom fade");
          // One picture shown, the site's theme, loaded at its declared size; the phone's crop at 640 px and under.
          if (m.shown !== 1) fail(`${m.shown} pictures shown`);
          if (m.site !== scheme || !m.src.includes(`meeting-${lang}-${scheme}-`)) fail("not the site's theme");
          if (!m.src.includes(width <= 640 ? "-minutes." : "-preview.")) fail("the wrong crop");
          if (m.natural.join("×") !== m.declared.join("×")) fail("intrinsic size differs from the declared one");
          if (!m.alt || m.hidden) fail("the picture not described");
          // Smaller than the app's own size, and sharp: its pixels at least twice the drawn ones.
          if (!(m.imgWidth > 0 && m.natural[0] >= 2 * m.imgWidth)) fail("drawn past the app's own size, or blurred");
          // The decider's cap (#1368, 2026-11-29): the window drawn 1100 px wide at 1440, never wider at any width.
          if (m.imgWidth > 1100) fail(`drawn ${m.imgWidth} px wide, over 1100`);
          if (width === 1440 && Math.abs(m.imgWidth - 1100) > 2) fail(`drawn ${m.imgWidth} px wide at 1440, not 1100`);
          if (width > 640) {
            // « Kitokey » and both tracks whole above the fade, within the screen: only the right may be cut.
            const { brand, tracks } = BOXES[lang][scheme];
            const k = m.I.width / m.natural[0];
            for (const [name, [x, y, w, h]] of [["« Kitokey »", brand], ["the audio tracks", tracks]]) {
              const r = { left: m.I.left + x * k, top: m.I.top + y * k, bottom: m.I.top + (y + h) * k, right: m.I.left + (x + (name === "« Kitokey »" ? w : 0)) * k };
              if (!(w > 0 && h > 0)) fail(`${name}: no box`);
              if (!(r.left >= m.seen.left && r.top >= m.seen.top && r.bottom <= m.seen.bottom && r.right <= m.seen.right)) fail(`${name} not in the frame's unmasked part`);
            }
          }
          if (width >= 1280) {
            if (!m.transform.startsWith("matrix3d")) fail("not tilted");
            if (m.height !== 580) fail("frame height");
          }
          if (width < 1600 && width >= 1280 && !(m.F.right > width)) fail("no bleed under 1600");
          if (width >= 1600) {
            if (!(m.F.right < width)) fail("the window cut at 1600 and over");
            if (Math.abs(m.centre - width / 2) > 2) fail("the block not centred");
            if (m.gradients !== 1) fail("a right dissolve");
          }
          // The screens, « Vous restez souverain. » and its lead, then privacy's two cards (the decider, 2026-11-29), at every
          // width: that title 128 px under the screens from 1041 px (option A's space), 64 px below, 40 px on a phone; the cards
          // under its lead as under any title.
          if (!m.first) fail("not the screens, the title and lead, then the cards");
          const gap = width > 1040 ? 128 : width > 640 ? 64 : 40;
          if (Math.abs(m.gap - gap) > 1) fail(`the title ${m.gap} px under the screens, not ${gap}`);
          const above = width > 640 ? 48 : 32;
          if (Math.abs(m.above - above) > 1) fail(`the cards ${m.above} px under the lead, not ${above}`);
          if (width === 1440) {
            const row = width - m.L.left;
            if (!(m.L.width <= 0.3 * row && width - m.F.left >= 0.65 * row)) fail("shares of the row");
            if (Math.abs(m.L.left - m.shLeft) > 1) fail("the list not under the heading");
            if (!(m.L.right + 40 <= m.F.left)) fail("the list too close to the frame");
            if (m.titleHeight > 30) fail("the first title on two lines");
            (scale[lang] ??= {})[scheme] = m.imgWidth;
          }
          if (width === 1040) {
            if (m.transform !== "none") fail("tilted at 1040");
            if (m.height !== 460) fail("frame height");
          }
          if (width === 390) {
            if (m.transform !== "none") fail("tilted on a phone");
            if (!(m.height <= 0.55 * height && m.height === 360)) fail("frame height");
            if (!(m.L.bottom <= m.F.top)) fail("the proofs not first");
            if (m.rows !== 2 || m.cols !== 2) fail("the proofs not 2 × 2");
            if (!(m.liRight <= width - 16)) fail("a proof past the margin");
            if (Math.round(m.F.left) !== 16 || !(m.F.right >= width)) fail("the crop not bleeding right");
          }
          await page.close();
        }
      }
    }
  });
  // The audit's fix 2: the same scale in both themes.
  for (const lang of ["fr", "en"]) {
    if (Math.abs(scale[lang].light - scale[lang].dark) > 1) found.push([`/${lang}/ 1440`, "light and dark at different scales", scale[lang]]);
  }
  assert.deepEqual(found, []);
});

test("the picture is one image to a screen reader, named by sv.shot, in both themes and languages", async () => {
  const found = [];
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      for (const scheme of THEMES) {
        for (const width of [1440, 390]) {
          const page = await browser.newPage({ colorScheme: scheme, viewport: { width, height: 900 } });
          await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
          const count = await page.locator(".pshot").getByRole("img", { name: landing.sovereign[lang].shot, exact: true }).count();
          if (count !== 1) found.push([lang, scheme, width, count]);
          await page.close();
        }
      }
    }
  });
  assert.deepEqual(found, []);
});

// The pointer over the block: the frame flat once its transition ends; away, tilted again. Read after the 400 ms.
async function hovered(page) {
  await page.locator(".pshot-f").scrollIntoViewIfNeeded();
  const read = () => page.evaluate(() => { const f = document.querySelector(".pshot-f"), o = getComputedStyle(f); return { transform: o.transform, duration: o.transitionDuration, easing: o.transitionTimingFunction, animations: f.getAnimations().filter((a) => !(a instanceof CSSTransition)).length }; });
  const rest = await read();
  await page.locator(".pshot-f").hover();
  await page.waitForTimeout(600);
  const over = await read();
  await page.mouse.move(2, 2);
  await page.waitForTimeout(600);
  return { rest, over, away: await read() };
}

// The identity may come as « none », matrix() or matrix3d(); its first coefficient is cos of the tilt.
const flat = (t) => t === "none" || Number(t.match(/^matrix(?:3d)?\(([^,]+)/)?.[1]) > 0.99996;

test("at 1440 px, the frame tilted at rest, flat under the pointer within 400 ms, tilted again once it leaves; never under reduced motion nor on a touch screen", async () => {
  const found = [];
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      for (const [how, options] of [["a mouse", {}], ["reduced motion", { reducedMotion: "reduce" }], ["a touch screen", { hasTouch: true, isMobile: true }]]) {
        const page = await browser.newPage({ ...options, viewport: { width: 1440, height: 900 } });
        await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
        const m = await hovered(page);
        const moves = how === "a mouse";
        const ok = m.rest.transform.startsWith("matrix3d") && m.away.transform.startsWith("matrix3d") && m.rest.animations === 0
          && (moves ? flat(m.over.transform) && m.rest.duration === "0.4s" && m.rest.easing === "ease-out"
                    : m.over.transform === m.rest.transform && m.rest.duration === "0s");
        if (!ok) found.push([lang, how, m]);
        await page.close();
      }
    }
  });
  assert.deepEqual(found, []);
});

test("the theme toggle swaps the picture within 2 s", async () => {
  const found = [];
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      for (const scheme of THEMES) {
        const page = await browser.newPage({ colorScheme: scheme, viewport: { width: 1440, height: 900 } });
        await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
        await measure(page);
        await page.locator(".theme-toggle").click();
        const other = scheme === "light" ? "dark" : "light";
        const ok = await page.waitForFunction((want) => {
          const shown = [...document.querySelectorAll(".pshot-f img")].filter((i) => i.offsetParent !== null);
          return shown.length === 1 && shown[0].currentSrc.includes(`-${want}-`) && shown[0].complete && shown[0].naturalWidth > 0;
        }, other, { timeout: 2000 }).then(() => true, () => false);
        if (!ok) found.push([lang, scheme]);
        await page.close();
      }
    }
  });
  assert.deepEqual(found, []);
});

test("axe-core finds no WCAG 2.2 A or AA violation in Privacy, at 1440 and 390, light and dark, fr and en", async () => {
  const source = await readFile(new URL(import.meta.resolve("axe-core/axe.min.js")), "utf8");
  const found = [];
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      for (const colorScheme of THEMES) {
        for (const width of [1440, 390]) {
          const page = await browser.newPage({ colorScheme, viewport: { width, height: 900 } });
          await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
          await measure(page);
          await page.addScriptTag({ content: source });
          const v = await page.evaluate((id) => axe.run(document.getElementById(id), { runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21aa", "wcag22aa"] }, resultTypes: ["violations"] })
            .then((r) => r.violations.map((x) => [x.id, x.nodes.slice(0, 3).map((n) => n.target.join(" "))])), PRIVACY[lang]);
          for (const x of v) found.push([lang, colorScheme, width, ...x]);
          await page.close();
        }
      }
    }
  });
  assert.deepEqual(found, []);
});
