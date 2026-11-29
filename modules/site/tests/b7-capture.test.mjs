// Lot B7, PR 1b (D114), direction D of the capture block, validated by the decider on 2026-11-29 (spec-d and its
// independent audit, kitokey-team/site-proto/b7-capture/): in Privacy, the four proofs as a short list on the left (an
// icon and a title, no number), the app's page bleeding off the viewport's right edge, tilted from its left edge as
// Linear's and Raycast's product shots, faded at its bottom. From 1600 px (the decider's rule), the whole window, the
// block centred on the page; below, the bleed. On a phone (the decider's rule), the proofs 2 × 2, then the minutes'
// crop cut on the right, flat, 55svh tall at most. The picture of the site's theme, the toggle's as well as the
// system's, at the same scale in both, and never past the app's own 1:1 (2× pixels drawn at half). The frame straightens
// as it scrolls in, flat once its middle reaches the screen's; under reduced motion, it stays still (the decider,
// 2026-11-29). The hero 900 px tall at most at 1440. The checks are spec-d's 16, as the audit amended them (its fix 9),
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
  fr: ["Confidentielle en un geste", "Moteurs téléchargés une fois", "Vérifiable, code ouvert", "Zéro traceur"],
  en: ["Confidential in one click", "Engines downloaded once", "Verifiable, open source", "Zero trackers"],
};
const SIZE = { preview: [2200, 2000], minutes: [766, 910] };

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

  test(`/${lang}/: one picture per theme, the preview at 2200 × 2000, the minutes' crop at 766 × 910 on a phone, each file its declared size`, async () => {
    const shot = between(await html(lang), '<figure class="pshot-f', "</figure>");
    for (const theme of THEMES) {
      const pic = shot.match(new RegExp(`<picture class="on-${theme}">([\\s\\S]*?)</picture>`))?.[1] ?? "";
      assert.match(pic, new RegExp(`<source media="\\(max-width: 640px\\)" srcset="/img/app/meeting-${lang}-${theme}-minutes\\.webp" width="766" height="910"`), `${theme}: the phone's crop`);
      const img = pic.match(/<img [^>]*>/)?.[0] ?? "";
      assert.match(img, new RegExp(`src="/img/app/meeting-${lang}-${theme}-preview\\.webp"`), `${theme}: the preview`);
      assert.match(img, /width="2200" height="2000"/);
      assert.match(img, /loading="lazy"/);
      assert.ok(img.includes(`alt="${landing.sovereign[lang].shot.replaceAll("\"", "&quot;")}"`), `${theme}: the alt is not sv.shot`);
      assert.doesNotMatch(img, /aria-hidden/);
      for (const kind of ["preview", "minutes"]) {
        assert.deepEqual(webpSize(join(dist, `img/app/meeting-${lang}-${theme}-${kind}.webp`)), SIZE[kind], `${lang} ${theme} ${kind}`);
      }
    }
  });
}

test("middle.css: the old cards' rules gone, the features' cards and the theme switch kept, no hover; the straightening behind @supports and motion", async () => {
  const css = await readFile(join(root, "src/styles/middle.css"), "utf8");
  assert.doesNotMatch(css, /pshot \.proof|\.pf\b/, "the old proof cards' rules");
  assert.match(css, /^\.mid \.ft \{ background/m, "the features' cards lost their style");
  assert.match(css, /^\.mid \.pshot-f \.on-dark, html\[data-site="dark"\] \.mid \.pshot-f \.on-light \{ display: none; \}$/m, "the theme switch");
  assert.match(css, /^html\[data-site="dark"\] \.mid \.pshot-f \.on-dark \{ display: block; \}$/m, "the theme switch");
  assert.doesNotMatch(css, /pshot[\w-]*:hover/, "a hover on the capture: the scroll straightens it");
  assert.match(css, /@supports \(animation-timeline: view\(\)\) \{\n  @media \([^)]*\) and \(prefers-reduced-motion: no-preference\) \{\n(?:    \/\*[^*]*\*\/\n)?    \.mid \.pshot-f \{ animation-name: pshot-straighten; [^}]*animation-timeline: view\(\); animation-range: entry 0% cover 50%; \}/);
  // As built: the timeline never folded into the `animation` shorthand, which Chromium drops whole.
  const built = (await Promise.all((await readdir(join(dist, "_astro"))).filter((f) => f.endsWith(".css")).map((f) => readFile(join(dist, "_astro", f), "utf8")))).join("");
  const rule = built.match(/\.mid \.pshot-f\{[^}]*view\(\)[^}]*\}/)?.[0] ?? "";
  assert.match(rule, /animation-timeline:view\(\)/, rule);
  assert.doesNotMatch(rule, /animation:[^;}]*view\(\)/, rule);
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
    const f = document.querySelector(".pshot-f"), F = box(f), L = box(document.querySelector(".pshot .pl")), P = box(document.querySelector(".pshot"));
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
      F: { left: F.left, right: F.right, top: F.top }, L: { left: L.left, right: L.right, bottom: L.bottom, width: L.width }, shLeft: sh.left,
      centre: (P.left + P.right) / 2, height: f.offsetHeight, transform: style.transform,
      gradients: (style.maskImage || style.webkitMaskImage || "").match(/linear-gradient/g)?.length ?? 0,
      shown: shown.length, src: img?.currentSrc ?? "", alt: img?.alt ?? "", hidden: img?.hasAttribute("aria-hidden"),
      natural: img ? [img.naturalWidth, img.naturalHeight] : [],
      declared: narrow ? [+source.getAttribute("width"), +source.getAttribute("height")] : img ? [+img.getAttribute("width"), +img.getAttribute("height")] : [],
      imgWidth: img?.offsetWidth ?? 0,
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
          if (!(m.imgWidth <= m.natural[0] / 2)) fail("drawn past the app's 1:1");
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

// The frame's middle brought to the screen's: flat there; before it scrolls in, tilted; under reduced motion, no
// animation at all and the tilt kept still.
async function straightened(page) {
  const before = await page.evaluate(() => getComputedStyle(document.querySelector(".pshot-f")).transform);
  for (let i = 0; i < 3; i++) {
    // Instant: the page scrolls smoothly (site.css, scroll-behavior), and a read during that glide finds the frame still below.
    await page.evaluate(() => { const r = document.querySelector(".pshot-f").getBoundingClientRect(); scrollBy({ top: (r.top + r.bottom) / 2 - innerHeight / 2, behavior: "instant" }); });
    await page.evaluate(() => new Promise((ok) => requestAnimationFrame(() => requestAnimationFrame(ok))));
  }
  return page.evaluate((before) => {
    const f = document.querySelector(".pshot-f"), r = f.getBoundingClientRect();
    // view() follows the nearest ancestor that scrolls: none may, but the page (overflow: clip rather than hidden).
    const scrollers = []; for (let n = f.parentElement; n && n !== document.documentElement; n = n.parentElement) { const o = getComputedStyle(n); if (/hidden|auto|scroll/.test(o.overflowX + o.overflowY)) scrollers.push(n.className || n.tagName); }
    return { before, scrollers, at: getComputedStyle(f).transform, off: Math.round((r.top + r.bottom) / 2 - innerHeight / 2), animations: f.getAnimations().length,
      duration: getComputedStyle(f).transitionDuration, hidden: [...document.querySelectorAll(".pshot.rise > *")].filter((e) => getComputedStyle(e).opacity !== "1").length };
  }, before);
}

test("at 1440 px, the frame tilted before it scrolls in, flat once its middle is the screen's; under reduced motion, still tilted, no animation", async () => {
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
      await page.goto(`${origin}/${lang}/`, { waitUntil: "networkidle" });
      const moving = await straightened(page);
      assert.ok(moving.before.startsWith("matrix3d"), `/${lang}/: not tilted before: ${JSON.stringify(moving)}`);
      assert.deepEqual(moving.scrollers, [], "an ancestor that scrolls holds the frame's view timeline");
      // Within a few pixels of the middle the progress is a hair under its end: flat is « none », or a matrix whose
      // tilt is under half a degree (cos 0.5° = 0.99996).
      // The first coefficient is cos of the tilt, for matrix() as for matrix3d(); the identity may come as either.
      const flat = moving.at === "none" || Number(moving.at.match(/^matrix(?:3d)?\(([^,]+)/)?.[1]) > 0.99996;
      assert.ok(Math.abs(moving.off) <= 4 && flat, `/${lang}/: not flat at the middle: ${JSON.stringify(moving)}`);
      assert.equal(moving.animations, 1);
      await page.close();
      const still = await browser.newPage({ reducedMotion: "reduce", viewport: { width: 1440, height: 900 } });
      await still.goto(`${origin}/${lang}/`, { waitUntil: "networkidle" });
      const kept = await straightened(still);
      assert.ok(kept.at.startsWith("matrix3d") && kept.animations === 0, `/${lang}/ reduced: ${JSON.stringify(kept)}`);
      assert.equal(kept.duration, "0s");
      assert.equal(kept.hidden, 0);
      await still.close();
    }
  });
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
