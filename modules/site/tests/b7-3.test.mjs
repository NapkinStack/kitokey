// Lot B7, PR 3 (#1362, out of cycle), the independent audit of 2026-11-29 the decider validated (kitokey-team
// site-audit/b7-2026-11-29), points 6, 7, 8 and « beyond the ten » 3, with the decider's revision of 01:30:
// (6) no « Included everywhere » band, « no subscription » on the price's line (Things 3's and Sublime Text's
// « one-time purchase »); (7) the requirements a line under the cards, folded, as Raycast, Apple and 1Password put
// « System requirements » by the buy button; (8) Fedora's note alone, in the install card's foot (GitHub's and
// Stripe's code blocks), its « Copy » an icon and a word with its two states; the phone: the price on one line, no
// sideways scroll; the Windows mark beside the price drawn whole (the decider saw a disc at 51aac9e, 1280 × 720).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium as executablePath, dist, serve, widened } from "./helpers.mjs";
import { chromium } from "playwright-core";
import { say as word } from "../src/lib/words.mjs";
import { installSource } from "../site.config.mjs";

const html = (lang) => readFile(join(dist, lang, "index.html"), "utf8");
const text = (s) => s.replace(/<[^>]+>/g, " ").replace(/\s+/g, " ").replace(/[  ]/g, " ").trim();
const section = (page, id) => {
  const at = page.search(new RegExp(`<section[^>]* id="${id}"`));
  return at < 0 ? "" : page.slice(at, page.indexOf("</section>", at));
};
const ID = { fr: { price: "prix", needs: "besoins", install: "installer", faq: "faq" }, en: { price: "price", needs: "needs", install: "install", faq: "faq" } };
const SAY = {
  fr: { once: "une fois, sans abonnement", updates: "Les mises à jour de la version 1 comprises.",
    req: "Configuration requise : un ordinateur récent avec 8 Go de mémoire.", more: "Voir le détail", ask: "Quel ordinateur faut-il ?",
    copy: "Copier", copied: "Copié", failed: "Sélectionnez et copiez", copyName: "Copier les commandes" },
  en: { once: "once, no subscription", updates: "Updates of version 1 included.",
    req: "Requirements: a recent computer with 8 GB of memory.", more: "See details", ask: "What computer do I need?",
    copy: "Copy", copied: "Copied", failed: "Select and copy", copyName: "Copy the commands" },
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
  const id = ID[lang], say = SAY[lang];

  test(`/${lang}/: no « Included everywhere » band; « ${say.once} » on the price's line, the updates under it`, async () => {
    const page = await html(lang);
    const price = section(page, id.price);
    assert.ok(price, "the price's section");
    assert.doesNotMatch(page, /class="common/);
    assert.doesNotMatch(page, /class="nosub/);
    const amount = price.match(/<div class="amount">[\s\S]*?<\/div>/)?.[0] ?? "";
    assert.ok(text(amount).includes(say.once), text(amount));
    assert.ok(text(price.match(/<p class="pnote">[\s\S]*?<\/p>/)?.[0] ?? "").endsWith(say.updates), "the main card's note, after the price's country (#2071)");
  });

  test(`/${lang}/: the requirements a folded line under the cards, #${id.needs} in the price's section, no section of their own`, async () => {
    const page = await html(lang);
    assert.doesNotMatch(page, /<section[^>]*class="[^"]*end-need/);
    const price = section(page, id.price);
    const details = price.match(new RegExp(`<details[^>]* id="${id.needs}"[\\s\\S]*?</details>`))?.[0] ?? "";
    assert.ok(details, `details#${id.needs} in #${id.price}`);
    assert.ok(price.indexOf(details) > price.indexOf('class="price'), "under the cards");
    assert.doesNotMatch(details.match(/<details[^>]*>/)[0], /\bopen\b/, "folded");
    const summary = text(details.match(/<summary[\s\S]*?<\/summary>/)?.[0] ?? "");
    assert.ok(summary.includes(say.req) && summary.includes(say.more), summary);
    assert.match(details, /<summary[\s\S]*?href="#i-chip"/, "the chip's pictogram");
    assert.equal((details.match(/<h3/g) ?? []).length, 2, "two ways, each its h3");
  });

  test(`/${lang}/: « ${say.ask} » the last question, its answer leading to #${id.needs}`, async () => {
    const faq = section(await html(lang), id.faq);
    const asked = [...faq.matchAll(/<details[\s\S]*?<\/details>/g)].map(([d]) => d);
    const last = asked.at(-1) ?? "";
    assert.equal(text(last.match(/<summary[\s\S]*?<\/summary>/)?.[0] ?? ""), say.ask);
    assert.match(last, new RegExp(`<a href="#${id.needs}"`));
  });

  test(`/${lang}/: Fedora's note in its panel's foot, Fedora® and its project's link; what Debian's commands need first above them; none for Ubuntu`, async () => {
    const page = await html(lang);
    const install = section(page, id.install);
    assert.doesNotMatch(page, /class="os-note/);
    const panel = (os) => install.match(new RegExp(`<div class="os-panel"[^>]*data-os="${os}"[\\s\\S]*?</div>`))?.[0] ?? "";
    const foot = panel("fedora").match(/<p class="os-foot"[\s\S]*?<\/p>/)?.[0] ?? "";
    assert.ok(foot.indexOf("</pre>") < 0 && panel("fedora").indexOf(foot) > panel("fedora").indexOf("</pre>"), "under the commands");
    assert.match(foot, /<a href="https:\/\/fedoraproject\.org\/">/);
    assert.ok(text(foot).includes("Fedora®"), text(foot));
    // The decider, 2026-12-28: git, uv and podman are installed first; README.md says the same.
    const first = panel("debian").match(/<p class="os-first"[\s\S]*?<\/p>/)?.[0] ?? "";
    assert.ok(first && panel("debian").indexOf(first) < panel("debian").indexOf("<pre"), "above the commands");
    assert.match(first, /<code>sudo apt install git podman<\/code>/);
    assert.match(first, /<a href="https:\/\/docs\.astral\.sh\/uv\/getting-started\/installation\/">uv/);
    const readme = await readFile(installSource, "utf8");
    for (const same of ["`sudo apt install git podman`", "(https://docs.astral.sh/uv/getting-started/installation/)"]) assert.ok(readme.includes(same), `README.md: ${same}`);
    for (const os of ["fedora", "ubuntu"]) assert.doesNotMatch(panel(os), /os-first/, os);
    for (const os of ["ubuntu", "debian"]) assert.doesNotMatch(panel(os), /os-foot/, os);
  });

  test(`/${lang}/: « ${say.copy} », a pictogram and its word, named « ${say.copyName} »`, async () => {
    const install = section(await html(lang), id.install);
    const button = install.match(/<button class="copy"[\s\S]*?<\/button>/)?.[0] ?? "";
    assert.match(button, new RegExp(`aria-label="${say.copyName}"`));
    assert.match(button, /href="#i-copy"/);
    assert.match(button, new RegExp(`<span class="copy-l">${say.copy}</span>`));
  });
}

test("the copy and alert pictograms are in the sprite", async () => {
  const { ICONS } = await import("../src/lib/icons.mjs");
  for (const name of ["copy", "alert", "check"]) assert.ok(ICONS[name], name);
});

// The browser's own checks: what a click does, and what the page looks like at a phone's and a laptop's width.
test("the requirements open at a click, two ways shown, and their line is in the screen that shows the cards' foot (1440 × 900)", async () => {
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
      await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
      const at = await page.evaluate((needs) => {
        const d = document.getElementById(needs), cards = document.querySelector(".price").getBoundingClientRect();
        // Instant: the page scrolls smoothly, and a measure taken mid-way read the line 5 000 px down (the coordinator's run at f7a6547).
        scrollTo({ top: scrollY + cards.bottom - innerHeight + 80, behavior: "instant" });
        const s = d.querySelector("summary").getBoundingClientRect(), c = document.querySelector(".price").getBoundingClientRect();
        return { cardsFoot: c.bottom, line: [s.top, s.bottom], inner: innerHeight, centre: Math.abs((s.left + s.right) / 2 - (c.left + c.right) / 2) };
      }, ID[lang].needs);
      assert.ok(at.cardsFoot <= at.inner && at.line[1] <= at.inner && at.line[0] >= 0, `/${lang}/: ${JSON.stringify(at)}`);
      assert.ok(at.centre <= 2, `/${lang}/: the line centred under the cards, ${JSON.stringify(at)}`);
      await page.click(`#${ID[lang].needs} summary`);
      const open = await page.evaluate((needs) => {
        const d = document.getElementById(needs);
        return [d.open, [...d.querySelectorAll("h3")].filter((h) => h.getClientRects().length).length];
      }, ID[lang].needs);
      assert.deepEqual(open, [true, 2], `/${lang}/`);
      await page.close();
    }
  });
});

test("« Copy » copies the shown commands without « $ », says « Copied »; refused, it says « Select and copy » and selects them", async () => {
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      const context = await browser.newContext({ viewport: { width: 1440, height: 900 } });
      await context.grantPermissions(["clipboard-read", "clipboard-write"], { origin });
      const page = await context.newPage();
      // The page's clock faked and paused (#1378): its 2 s timer runs only as the test moves time, whatever the
      // machine's load. Waits are polled from here, never by the page's own timers or frames, which the clock holds.
      await page.clock.install();
      await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
      await page.clock.pauseAt(await page.evaluate(() => Date.now() + 10000));
      const until = async (holds) => {
        for (let tries = 0; tries < 100; tries++) {
          if (await page.evaluate(holds)) return;
          await new Promise((done) => setTimeout(done, 50));
        }
      };
      await page.click(".get .copy");
      await until(() => document.getElementById("copy-status").textContent !== "");
      const said = await page.evaluate(() => [document.querySelector(".get .copy .copy-l").textContent, document.getElementById("copy-status").textContent]);
      assert.deepEqual(said, [SAY[lang].copied, SAY[lang].copied], `/${lang}/`);
      const copied = await page.evaluate(() => navigator.clipboard.readText());
      const shown = await page.evaluate(() => document.querySelector(".os-panel:not([hidden]) code").textContent);
      assert.equal(copied, shown.replace(/^\$ /gm, "").trim(), `/${lang}/`);
      assert.doesNotMatch(copied, /^\$ /m);
      assert.equal(copied.split("\n").length, shown.split("\n").length, `/${lang}/: every command`);
      // After 2 s, « Copied » goes back: the word, the pictogram, and no state (nora's v10 at 43b8150).
      const back = () => {
        const b = document.querySelector(".get .copy");
        return [b.querySelector(".copy-l").textContent, b.querySelector("use").getAttribute("href"), "state" in b.dataset];
      };
      // 1.9 s after the copy, « Copied » still; at 2.1 s, back: neither sooner nor later than 2 s (marc's m1, nora's v10).
      await page.clock.runFor(1900);
      assert.deepEqual(await page.evaluate(back), [SAY[lang].copied, "#i-check", true], `/${lang}/: still « Copied » at 1.9 s`);
      await page.clock.runFor(200);
      assert.deepEqual(await page.evaluate(back), [SAY[lang].copy, "#i-copy", false], `/${lang}/: back to « Copy » after 2 s`);
      await context.close();

      const refused = await browser.newContext({ viewport: { width: 1440, height: 900 } });
      const other = await refused.newPage();
      await other.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
      await other.evaluate(() => { navigator.clipboard.writeText = () => Promise.reject(new Error("refused")); });
      await other.click(".get .copy");
      await other.waitForFunction(() => document.getElementById("copy-status").textContent !== "");
      const failed = await other.evaluate(() => [document.querySelector(".get .copy .copy-l").textContent, getSelection().toString().trim().length > 0]);
      assert.deepEqual(failed, [SAY[lang].failed, true], `/${lang}/`);
      await refused.close();
    }
  });
});

test("at 390 × 844: no sideways scroll, the price on one line, « Copy » 40 × 40 on the tabs' line", async () => {
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      const page = await browser.newPage({ viewport: { width: 390, height: 844 } });
      await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
      const got = await page.evaluate(() => {
        const b = document.querySelector(".pcard.main .amount b"), line = parseFloat(getComputedStyle(b).lineHeight) || parseFloat(getComputedStyle(b).fontSize);
        const copy = document.querySelector(".get .copy").getBoundingClientRect(), tabs = document.querySelector(".get .os-tabs").getBoundingClientRect();
        return { scroll: document.documentElement.scrollWidth, amount: [b.getBoundingClientRect().height, line],
          copy: [Math.round(copy.width), Math.round(copy.height)], sameLine: copy.top < tabs.bottom && tabs.top < copy.bottom,
          pre: getComputedStyle(document.querySelector(".os-code")).overflowX };
      });
      assert.equal(got.scroll, 390, `/${lang}/: ${JSON.stringify(got)}`);
      assert.ok(got.amount[0] <= got.amount[1] * 1.5, `/${lang}/: the price on one line, ${JSON.stringify(got)}`);
      assert.deepEqual(got.copy, [40, 40], `/${lang}/: ${JSON.stringify(got)}`);
      assert.ok(got.sameLine, `/${lang}/: ${JSON.stringify(got)}`);
      assert.equal(got.pre, "auto", `/${lang}/`);
      await page.close();
    }
  });
});

// The audit's point 6 (the decider's revision of 01:30): « no subscription » said on the price's line, in one piece. A
// Range over its text, since the span is a flex item: one client rect per line box it takes.
test("« une fois, sans abonnement » / « once, no subscription » on one line beside the price, at 1440 × 900 and 1280 × 720, in the system's font and a wider one", async () => {
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      for (const [width, height] of [[1440, 900], [1280, 720]]) {
        for (const wide of [false, true]) {
          const page = await browser.newPage({ viewport: { width, height } });
          await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
          if (wide) await widened(page);
          const got = await page.evaluate(() => {
            const span = document.querySelector(".pcard.main .amount > span:not(.oslogos)");
            if (!span || !span.firstChild) return { text: null, lines: 0 };
            const range = document.createRange();
            range.selectNodeContents(span);
            return { text: span.textContent, lines: range.getClientRects().length };
          });
          assert.ok(/abonnement|subscription/.test(got.text ?? ""), `/${lang}/ ${width} × ${height}${wide ? " wide" : ""}: ${JSON.stringify(got)}`);
          assert.equal(got.lines, 1, `/${lang}/ ${width} × ${height}${wide ? " wide" : ""}: ${JSON.stringify(got)}`);
          await page.close();
        }
      }
    }
  });
});

// The decider at 51aac9e, 1280 × 720: the capture's window frame (`.win`, hero.css) also matched the price's Windows
// mark (`.lg.win`), and drew it as a rounded, bordered tile. The mark is its owner's file, unaltered (BRANDS.md): no
// radius, clip, border or shadow on it or on its box, at either theme.
test("the Windows mark beside the price drawn whole: no radius, clip, border or shadow on it (1280 × 720, both themes)", async () => {
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      for (const theme of ["light", "dark"]) {
        const page = await browser.newPage({ viewport: { width: 1280, height: 720 }, colorScheme: theme });
        await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
        const got = await page.evaluate(() => {
          const img = document.querySelector('.pcard.main .amount img[src*="windows-logo"]');
          const out = [];
          for (let e = img; e && !e.classList.contains("amount"); e = e.parentElement) {
            const s = getComputedStyle(e);
            out.push([e.className || e.tagName, s.borderRadius, s.overflow, s.borderTopWidth, s.boxShadow, s.clipPath]);
          }
          const r = img.getBoundingClientRect();
          return { chain: out, box: [Math.round(r.width), Math.round(r.height)] };
        });
        // An image's own overflow is « clip » by the browser's default, with no effect on it: its boxes' alone must be visible.
        for (const [who, radius, overflow, border, shadow, clip] of got.chain) {
          const want = ["0px", who === "IMG" ? overflow : "visible", "0px", "none", "none"];
          assert.deepEqual([radius, overflow, border, shadow, clip], want, `/${lang}/, ${theme}: ${who} ${JSON.stringify(got)}`);
        }
        assert.deepEqual(got.box, [30, 30], `/${lang}/, ${theme}`);
        await page.close();
      }
    }
  });
});

// « Beyond the ten », 3: no menu on a phone, but a compact « Notify me » in the sticky header once the hero's form has left
// the screen (Linear's and Raycast's phones), beside the language and the theme; a link to the price's form.
for (const lang of ["fr", "en"]) {
  const go = word("notify", lang).at(-1);
  test(`/${lang}/: the header's compact « ${go} », the hero's own words, a link to the price's form, on the landing alone`, async () => {
    const top = (await html(lang)).match(/<header class="top"[\s\S]*?<\/header>/)?.[0] ?? "";
    assert.match(top, new RegExp(`<a class="top-notify" href="#notify">${go}</a>`));
    const privacy = await readFile(join(dist, lang, "privacy", "index.html"), "utf8");
    assert.doesNotMatch(privacy, /top-notify/);
  });
}

test("at 390 × 844 the header's « Tell me » shows once the hero's form has left the screen, the page still 390 wide", async () => {
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      const page = await browser.newPage({ viewport: { width: 390, height: 844 } });
      await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
      const seen = () => page.evaluate(() => {
        const a = document.querySelector(".top .top-notify"), r = a.getBoundingClientRect(), h = document.querySelector(".top").getBoundingClientRect();
        return { shown: a.getClientRects().length > 0, inHeader: r.top >= h.top && r.bottom <= h.bottom && r.right <= innerWidth, scroll: document.documentElement.scrollWidth };
      });
      assert.equal((await seen()).shown, false, `/${lang}/: shown over the hero's form`);
      await page.evaluate(() => scrollTo(0, document.querySelector(".hero-notify").getBoundingClientRect().bottom + scrollY + 200));
      await page.waitForFunction(() => document.querySelector(".top .top-notify").getClientRects().length > 0, null, { timeout: 3000 }).catch(() => {});
      assert.deepEqual(await seen(), { shown: true, inHeader: true, scroll: 390 }, `/${lang}/`);
      await page.close();

      const wide = await browser.newPage({ viewport: { width: 1440, height: 900 } });
      await wide.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
      await wide.evaluate(() => scrollTo(0, 3000));
      assert.equal(await wide.evaluate(() => document.querySelector(".top .top-notify").getClientRects().length), 0, `/${lang}/: shown at 1440`);
      await wide.close();
    }
  });
});

// The final audit of B7 (kitokey-team site-audit/b7-final-2026-11-29), its three blocking points and n1, through the
// coordinator on 2026-11-29.
test("B1: the price's heading stands 48 px above its cards, 32 px on a phone or a screen under 760 px tall (its one screen, B6)", async () => {
  await look(async (browser, origin) => {
    for (const [width, height, gap] of [[1440, 900, 48], [1440, 800, 48], [1280, 720, 32], [390, 844, 32]]) {
      for (const lang of ["fr", "en"]) {
        const page = await browser.newPage({ viewport: { width, height } });
        await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
        const got = await page.evaluate((id) => {
          const s = document.getElementById(id);
          return Math.round(s.querySelector(".price").getBoundingClientRect().top - s.querySelector(".sh").getBoundingClientRect().bottom);
        }, ID[lang].price);
        assert.equal(got, gap, `/${lang}/ at ${width} px`);
        await page.close();
      }
    }
  });
});

test("B2: at 390 and 360 px, no line of the hero's proofs starts with « · »: no separator drawn on a phone", async () => {
  await look(async (browser, origin) => {
    for (const width of [390, 360]) {
      for (const lang of ["fr", "en"]) {
        const page = await browser.newPage({ viewport: { width, height: 844 } });
        await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
        const got = await page.evaluate(() => [...document.querySelectorAll(".proofs span")].map((s) => {
          const before = getComputedStyle(s, "::before");
          return [s.textContent, before.content !== "none" && before.display !== "none" ? before.content : null];
        }));
        assert.ok(got.length >= 3 && got.every(([, sep]) => sep === null), `/${lang}/ at ${width} px: ${JSON.stringify(got)}`);
        await page.close();
      }
    }
  });
});

test("B3: at 390 px, the systems' marks head the paid card, above its price, at the card's inner left edge", async () => {
  await look(async (browser, origin) => {
    for (const lang of ["fr", "en"]) {
      const page = await browser.newPage({ viewport: { width: 390, height: 844 } });
      await page.goto(`${origin}/${lang}/#still`, { waitUntil: "networkidle" });
      const got = await page.evaluate(() => {
        const card = document.querySelector(".pcard.main"), style = getComputedStyle(card);
        const logos = card.querySelector(".oslogos").getBoundingClientRect(), amount = card.querySelector(".amount b").getBoundingClientRect();
        const inner = card.getBoundingClientRect().left + card.clientLeft + parseFloat(style.paddingLeft);
        return { above: logos.bottom <= amount.top, left: Math.round(logos.left - inner) };
      });
      assert.ok(got.above && Math.abs(got.left) <= 2, `/${lang}/: ${JSON.stringify(got)}`);
      await page.close();
    }
  });
});

for (const [lang, name] of [["fr", "Tarifs"], ["en", "Pricing"]]) {
  test(`/${lang}/: n1, the price's kicker says its menu entry, « ${name} »`, async () => {
    assert.match(section(await html(lang), ID[lang].price), new RegExp(`<p class="kicker">${name}</p>`));
  });
}
