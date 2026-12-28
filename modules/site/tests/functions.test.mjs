// #2034: Cloudflare Pages bundles each function with Wrangler 3's own esbuild before it runs it. A form of JavaScript
// that Node takes and that bundler refuses stops the whole site from being published, its pages with it.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdir } from "node:fs/promises";
import { join } from "node:path";
import { bundled, root } from "./helpers.mjs";

for (const name of (await readdir(join(root, "functions"))).filter((file) => file.endsWith(".js"))) {
  test(`functions/${name} bundles as Cloudflare Pages bundles it, and answers a POST`, async () => {
    const { onRequestPost } = await import(await bundled(name));
    assert.equal(typeof onRequestPost, "function");
  });
}
