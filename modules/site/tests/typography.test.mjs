// Site v7 (the decider, 2026-11-26): no em dash, no ellipsis and no arrow in what a reader reads, in French or
// in English: each page's text and the words it gives a screen reader (alt, aria-label, title). The policy's
// own text is docs/privacy.md's, the one source (D114), outside this module: its article is left to that file.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { pages, route } from "./helpers.mjs";

const AI = /[—…←-⇿⟰-⟿⤀-⥿]|->|=>|\.\.\./;

export const read = (html) => {
  const body = html.replace(/<article class="policy">[\s\S]*?<\/article>/g, "").replace(/<script[\s\S]*?<\/script>/g, "").replace(/<style[\s\S]*?<\/style>/g, "").replace(/<svg[\s\S]*?<\/svg>/g, "");
  const said = [...body.matchAll(/\s(?:alt|aria-label|title|content)="([^"]*)"/g)].map(([, v]) => v);
  const text = body.replace(/<[^>]+>/g, " ").replace(/&amp;/g, "&").replace(/&#39;/g, "’").replace(/&quot;/g, '"');
  return [text, ...said].map((s) => s.replace(/\s+/g, " "));
};

test("no page says an em dash, an ellipsis or an arrow, in its text or to a screen reader", async () => {
  for (const file of await pages()) {
    for (const said of read(await readFile(file, "utf8"))) {
      const at = said.search(AI);
      assert.equal(at, -1, `${route(file)}: « ${said.slice(Math.max(0, at - 40), at + 40)} »`);
    }
  }
});

test("the sweep tells each mark from what it must leave alone", () => {
  for (const wrong of ["Un appel — puis", "Clients…", "Réglages → Avancé", "a -> b", "x => y", "trois...", "<p>a — b</p>"]) {
    assert.ok(read(`<p>${wrong}</p>`).some((s) => AI.test(s)), wrong);
  }
  for (const right of ["10–12 h", "Refaire › Avancé", "<script>a => b</script>", "<svg><path d=\"M1 2\"/></svg>"]) {
    assert.ok(read(right).every((s) => !AI.test(s)), right);
  }
});

// An amount and its euro sign never part at a line's end (#1376): French typography, as the site's U+202F before « ? »,
// puts a no-break space between the number and « € » and between its groups of three digits. Read from each page's raw
// text, never through `read`, whose space folding would turn a no-break space into an ordinary one.
const EURO = /\d[\d\s]*\s€/gu;
export const breakable = (html) => {
  const text = html.replace(/<script[\s\S]*?<\/script>/g, "").replace(/<style[\s\S]*?<\/style>/g, "").replace(/<[^>]+>/g, "");
  return [...text.matchAll(EURO)].map(([amount]) => amount).filter((amount) => /[^\S  ]/u.test(amount));
};

test("no euro amount can break before its sign or inside its number: a no-break space there, on every page", async () => {
  let seen = 0;
  for (const file of await pages()) {
    const html = await readFile(file, "utf8");
    seen += [...html.replace(/<[^>]+>/g, "").matchAll(EURO)].length;
    assert.deepEqual(breakable(html), [], route(file));
  }
  assert.ok(seen >= 4, `the landings' amounts were read: ${seen}`);
});

test("the amounts' sweep tells a breakable space from a no-break one", () => {
  for (const wrong of ["69 €", "18 400 €", "18 400 €", "18 400 €"]) assert.equal(breakable(`<p>${wrong}</p>`).length, 1, wrong);
  for (const right of ["69 €", "18 400 €", "69 €", "$69", "le 7 décembre"]) assert.deepEqual(breakable(`<p>${right}</p>`), [], right);
});
