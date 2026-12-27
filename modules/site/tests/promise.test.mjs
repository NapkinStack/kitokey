// D290: what the site and the README promise is said of the meetings. The sentences the decider struck on 2026-12-24
// (docs/project/drawings/D247-a-meeting-read-again/sentences.md) are refused on every built page, the policy's included,
// and in README.md: that nothing leaves the computer, that nothing ever leaves by itself, that Kitokey has no server.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { pages, route, unwrapped } from "./helpers.mjs";
import { installSource } from "../site.config.mjs";

// Each refused as any page may write it: « your », « this » or « the » computer, Mac or machine.
const REFUSED = [
  /(?:nothing|never)(?: ever)? leaves? (?:your|this|the) (?:computer|machine|mac)\b/i,
  /nothing(?: ever)? leaves on its own|sends? nothing anywhere|nothing is sent(?: anywhere| unless)?/i,
  /\b(?:no|has no|without a) (?:kitokey )?server\b|no account (?:and|or|nor) (?:no )?server/i,
  /everything stays on (?:your|this) computer|zero trackers/i,
  /rien ne (?:quitte|sort de) (?:votre|cet|l’|l') ?(?:ordinateur|machine|mac)/i,
  /rien ne part jamais tout seul|n['’]envoie rien nulle part|rien n['’]est envoyé/i,
  /(?:aucun|pas de|sans) serveur|ni compte ni serveur/i,
  /tout reste sur (?:votre|cet) ordinateur|zéro traceur/i,
];
// A page as it is read: its attributes that are read out or shown too.
const said = (html) => {
  const attributes = [...html.matchAll(/ (?:content|alt|title|aria-label)="([^"]*)"/g)].map((m) => m[1]);
  return [unwrapped(html).replace(/<(script|style)[\s\S]*?<\/\1>/g, " ").replace(/<[^>]+>/g, " "), ...attributes]
    .join("\n").replace(/&#39;|&#x27;/g, "'").replace(/[\s\u00a0\u202f]+/g, " ");
};
const struck = (text) => REFUSED.map((r) => text.match(r)?.[0]).filter(Boolean);

test("no page of the site says that nothing leaves the computer, nor that Kitokey has no server", async () => {
  const files = await pages();
  assert.ok(files.length >= 10, "the built pages");
  const found = [];
  for (const file of files) for (const words of struck(said(await readFile(file, "utf8")))) found.push(`${route(file)}: « ${words} »`);
  assert.deepEqual(found, []);
});

test("README.md promises it of the meetings, « unless you decide otherwise »", async () => {
  const readme = (await readFile(installSource, "utf8")).replace(/\s+/g, " ");
  assert.deepEqual(struck(readme), []);
  assert.match(readme, /stay on your machine, unless you decide otherwise/);
});

test("the check refuses each struck sentence, and lets those said of a meeting pass", () => {
  for (const old of ["Rien ne quitte votre ordinateur.", "Nothing leaves your computer.", "never leave your machine", "Aucun serveur Kitokey",
    "No Kitokey server", "rien ne part jamais tout seul", "nothing ever leaves on its own", "Kitokey n’a pas de serveur", "Kitokey has no server",
    "Zéro traceur", "Zero trackers", "it has no account and no server of ours, and it sends nothing anywhere", "il n'a ni compte ni serveur à nous",
    "il n'envoie rien nulle part"]) assert.notDeepEqual(struck(old), [], old);
  for (const kept of ["Vos réunions restent sur votre ordinateur, sauf si vous en décidez autrement.", "a meeting you say confidential never leaves.",
    "un compte rendu ne part jamais tout seul", "puisque le travail se fait chez vous et pas sur un serveur"]) assert.deepEqual(struck(kept), [], kept);
});
