// D114, criterion 1: everything lives in this module — so that `git subtree split --prefix=modules/site` builds
// alone. Two files leave it: site.config.mjs, for the policy's path, and the relay of the reports, for the address
// a contract holds (ADR-0027).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile, readdir, stat } from "node:fs/promises";
import { join, relative } from "node:path";
import { root } from "./helpers.mjs";

const skip = new Set(["node_modules", "dist", ".astro", ".lighthouseci", "site.config.mjs", "package-lock.json"]);

async function files(dir) {
  const out = [];
  for (const name of await readdir(dir)) {
    if (skip.has(name)) continue;
    const path = join(dir, name);
    if ((await stat(path)).isDirectory()) out.push(...(await files(path)));
    else if (/\.(astro|mjs|js|ts|json|css)$/.test(name)) out.push(path);
  }
  return out;
}

// The one path another file may take out, by that file alone.
const taken = ["functions/reports.js: ../../../contracts/models-list/v1/address.json"];

test("no file but site.config.mjs and the relay, for its contract's address, reaches out of the module", async () => {
  const out = [];
  for (const file of await files(root)) {
    for (const [, path] of (await readFile(file, "utf8")).matchAll(/["'`]((?:\.\.\/)+[^"'`]*)["'`]/g)) {
      const depth = relative(root, join(file, "..", path));
      if (depth.startsWith("..")) out.push(`${relative(root, file)}: ${path}`);
    }
  }
  assert.deepEqual(out, taken);
});
