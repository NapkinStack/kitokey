// Lot B5 (D114), the decider's reading of the landing on 2026-11-28 at dea3d0c: the price fits one screen and stays
// legible on a phone; « Reste sur votre ordinateur » keeps its lock alone; the install's systems are tabs above the
// code (as Docker's and Tailscale's docs choose a system), never inside the terminal; the app's capture is framed in
// the hero, under its title and its call to action, with its caption (Linear, Raycast, Granola).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium as executablePath, dist, serve, widened, WIDE } from "./helpers.mjs";
import { chromium } from "playwright-core";
import { channels } from "../src/lib/landing.mjs";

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

// B5, the coordinator's Chromium reading at 481851b (2026-11-28): the capture sat in the hero's left column, under
// the fold, beside the scene it repeats; it goes on a row of its own under the hero, the wrap's whole width, in a
// framed window with its caption (Linear's and Granola's heroes). The install's « Copy » on the commands' first line,
// no empty band above them (GitHub's and Stripe's docs code blocks). The decider: the arrow of « Versions kept » was
// badly drawn; its head now the arc's own direction at its end, its two strokes mirror images.
test("the history scene's arrow: a half-turn whose end runs level, its head two equal strokes mirrored about it", async () => {
  const scene = await readFile(join(dist, "..", "src", "components", "Scene.astro"), "utf8");
  const svg = between(scene, 'kind === "history"', "</svg>");
  const [, x0, y0, r, dx, dy] = svg.match(/<path class="soft" d="M([\d.]+) ([\d.]+)a([\d.]+) \3 0 0 1 ([\d.-]+) ([\d.-]+)"/).map(Number);
  assert.equal(dx, 0, "the arc's ends one above the other");
  assert.equal(Math.abs(dy), 2 * r, "a half-turn: its end runs level, back towards the summary");
  const [, ax, ay, tx, ty, bx, by] = svg.match(/<path class="soft" d="M([\d.]+) ([\d.]+)L([\d.]+) ([\d.]+)L([\d.]+) ([\d.]+)"/).map(Number);
  assert.deepEqual([tx, ty], [x0 + dx, y0 + dy], "the head's tip at the arc's end");
  assert.equal(ax, bx, "both strokes behind the tip, the same way");
  assert.ok(ax > tx, "the head points left, towards the summary");
  assert.equal(ty - ay, by - ty, "the two strokes mirrored about the level line");
  assert.equal(ax - tx, ty - ay, "at 45°");
});

test("at 1440 px, the capture is a row of its own under the hero: the wrap's whole width, framed, below the fold's two columns", async () => {
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
      await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
      const got = await page.evaluate(() => {
        const box = (e) => e.getBoundingClientRect();
        const pitch = box(document.querySelector(".hero .pitch")), scene = box(document.querySelector(".hero .scene"));
        const frame = document.querySelector(".hero .shot-f"), f = box(frame), img = box(frame.querySelector(".shot"));
        const style = getComputedStyle(frame);
        return { left: Math.round(f.left - pitch.left), right: Math.round(scene.right - f.right), under: Math.round(f.top - Math.max(pitch.bottom, scene.bottom)),
          framed: parseFloat(style.paddingTop) >= 6 && style.borderTopStyle !== "none", inside: img.left > f.left && img.right < f.right };
      });
      assert.ok(Math.abs(got.left) <= 1 && Math.abs(got.right) <= 1, `/${lang}/: from the pitch's left to the scene's right: ${JSON.stringify(got)}`);
      assert.ok(got.under >= 0, `/${lang}/: under both columns: ${JSON.stringify(got)}`);
      assert.ok(got.framed && got.inside, `/${lang}/: the image inside a frame: ${JSON.stringify(got)}`);
      await page.close();
    }
  });
});

// The independent audit at 5bab75a (2026-11-28): at 390 and 360 px « Copy » covered the first command, the pre's
// right padding met only at the end of its scroll. On a wide screen « Copy » on the first line, beside the commands;
// on a phone, on a line of its own above them (GitHub's and Stripe's docs do both). Never over a command's text.
test("the install's « Copy »: on the commands' first line on a wide screen, above them on a phone, never over their text", async () => {
  await look(async (browser, origin) => {
    for (const width of [1440, 390, 360]) {
      const page = await browser.newPage({ viewport: { width, height: 900 } });
      await page.goto(`${origin}/en/#still`, { waitUntil: "networkidle" });
      const got = await page.evaluate(() => {
        const box = (e) => e.getBoundingClientRect();
        const code = box(document.querySelector(".get .code")), copy = box(document.querySelector(".get .copy"));
        const pre = document.querySelector(".os-panel:not([hidden]) .os-code"), line = parseFloat(getComputedStyle(pre).lineHeight), p = box(pre);
        const range = document.createRange();
        range.selectNodeContents(pre.querySelector("code"));
        const over = [...range.getClientRects()].some((r) => r.width && !(r.right <= copy.left || copy.right <= r.left || r.bottom <= copy.top || copy.bottom <= r.top));
        return { gap: Math.round(p.top - code.top), pad: parseFloat(getComputedStyle(document.querySelector(".get .code")).paddingTop),
          mid: Math.round(copy.top + copy.height / 2 - (p.top + line / 2)), above: copy.bottom <= p.top + 1, over };
      });
      assert.equal(got.over, false, `${width} px: « Copy » over the commands' text: ${JSON.stringify(got)}`);
      if (width > 640) {
        assert.ok(got.gap <= got.pad + 1, `${width} px: the commands start at the block's padding: ${JSON.stringify(got)}`);
        assert.ok(Math.abs(got.mid) <= 2, `${width} px: « Copy » centred on the first line: ${JSON.stringify(got)}`);
      } else assert.ok(got.above, `${width} px: « Copy » above the commands: ${JSON.stringify(got)}`);
      await page.close();
    }
  });
});

test("at 390 and 360 px, the install's three systems' tabs stand on one line, in the system's font and in a wider one", async () => {
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) for (const width of [390, 360]) for (const wide of [false, true]) {
      const page = await browser.newPage({ viewport: { width, height: 900 } });
      await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
      if (wide) await widened(page);
      const tops = await page.evaluate(() => [...document.querySelectorAll(".os-tab")].map((t) => Math.round(t.getBoundingClientRect().top)));
      assert.equal(new Set(tops).size, 1, `/${lang}/ at ${width} px${wide ? `, in ${WIDE}` : ""}: ${tops}`);
      await page.close();
    }
  });
});

// The audit at 5bab75a: step 6's dialog closes as the toast says it sent, as the app's does.
test("step 6: the send dialog closed once the toast says it sent", async () => {
  await look(async (browser, origin) => {
    const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
    await page.goto(`${origin}/fr/#walk-6`, { waitUntil: "networkidle" });
    const got = await page.evaluate(() => [".w-send", ".w-toast"].map((q) => getComputedStyle(document.querySelector(q)).opacity));
    assert.deepEqual(got, ["0", "1"]);
    await page.close();
  });
});

// B3 at b3c22ac, the coordinator's captures: six tabs 537 px tall beside a 480 px scene; steps 5 and 6 left the scene's
// left column empty, and step 6's toast cut a line of the minutes. The tabs within the scene; the panels and the toast
// in the left column, beside the page and clear of it.
test("at 1440 px, steps 5 and 6: the six tabs within the scene, the panel and the toast in its left column, clear of the page", async () => {
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      for (const n of [5, 6]) {
        const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
        await page.goto(`${origin}/${lang}/#walk-${n}`, { waitUntil: "networkidle" });
        const got = await page.evaluate((n) => {
          const box = (q) => { const r = document.querySelector(q).getBoundingClientRect(); return { l: r.left, r: r.right, t: r.top, b: r.bottom }; };
          const stage = box("#wstage"), tabs = box(".wsteps"), sheet = box(".w-page");
          const layers = (n === 5 ? [".w-dates"] : [".w-send", ".w-toast"]).map(box);
          const apart = (a, b) => a.r <= b.l || b.r <= a.l || a.b <= b.t || b.b <= a.t;
          return { tabs: Math.round(tabs.b - stage.b), clear: layers.every((a) => apart(a, sheet)), inside: layers.every((a) => a.l >= stage.l && a.b <= stage.b) };
        }, n);
        assert.ok(got.tabs <= 0, `/${lang}/#walk-${n}: the tabs end ${got.tabs} px below the scene`);
        assert.ok(got.clear && got.inside, `/${lang}/#walk-${n}: ${JSON.stringify(got)}`);
        await page.close();
      }
    }
  });
});

// nora's mutants at d1484ad, run by the coordinator in Chromium: m2 (End not to the last tab) and m5 (« Copy » not from
// the panel shown) survived. Home and End to the first and the last tab, from any one, selection and focus; « Copy »
// copies the commands of the system chosen, never another's.
test("the install's tabs: End selects and focuses the last system, Home the first, from any tab (WAI-ARIA APG)", async () => {
  await look(async (browser, origin) => {
    const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
    await page.goto(`${origin}/en/#still`, { waitUntil: "networkidle" });
    const state = () => page.evaluate(() => [document.activeElement.id, [...document.querySelectorAll(".os-tab")].map((t) => t.getAttribute("aria-selected")),
      [...document.querySelectorAll(".os-panel")].map((p) => p.hidden)]);
    const last = ["os-tab-debian", ["false", "false", "true"], [true, true, false]];
    const first = ["os-tab-fedora", ["true", "false", "false"], [false, true, true]];
    for (const from of ["#os-tab-fedora", "#os-tab-ubuntu"]) {
      await page.click(from);
      await page.keyboard.press("End");
      assert.deepEqual(await state(), last, `End from ${from}`);
    }
    await page.click("#os-tab-ubuntu");
    await page.keyboard.press("Home");
    assert.deepEqual(await state(), first, "Home from Ubuntu");
    await page.close();
  });
});

test("« Copy » copies the chosen system's commands: Ubuntu's apt lines, not Fedora's dnf ones", async () => {
  await look(async (browser, origin) => {
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 } });
    await context.grantPermissions(["clipboard-read", "clipboard-write"], { origin });
    const page = await context.newPage();
    await page.goto(`${origin}/en/#still`, { waitUntil: "networkidle" });
    const want = Object.fromEntries(channels.map(([os, , commands]) => [os, commands]));
    for (const os of ["ubuntu", "fedora"]) {
      await page.click(`#os-tab-${os}`);
      await page.click(".get .copy");
      await page.waitForFunction(() => document.getElementById("copy-status").textContent !== "");
      assert.equal(await page.evaluate(() => navigator.clipboard.readText()), want[os], os);
      await page.evaluate(() => { document.getElementById("copy-status").textContent = ""; });
    }
    await context.close();
  });
});
