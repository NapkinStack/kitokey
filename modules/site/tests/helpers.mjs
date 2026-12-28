import { createServer } from "node:http";
import { existsSync } from "node:fs";
import { readFile, readdir, stat } from "node:fs/promises";
import { join, extname } from "node:path";
import { fileURLToPath } from "node:url";
import { build } from "esbuild-wrangler-3";

export const root = fileURLToPath(new URL("..", import.meta.url));
export const dist = join(root, "dist");

export async function pages(dir = dist) {
  const out = [];
  for (const name of await readdir(dir)) {
    const path = join(dir, name);
    if ((await stat(path)).isDirectory()) out.push(...(await pages(path)));
    else if (name.endsWith(".html")) out.push(path);
  }
  return out;
}

// A page's HTML as its words were written: the build wraps each compound word in <span class="nb"> to keep it
// whole (src/lib/nb.mjs, its own tests in v7-content and look-v7); a test of the words reads them unwrapped.
export const unwrapped = (html) => html.replace(/<span class="nb">([^<]*)<\/span>/g, "$1");

// The pages kept out of the index: the 404, and the three /notify answers with (ADR-0021).
export const unindexed = (at) => at === "/404.html" || /^\/(en|fr)\/notify\/(sent|failed|confirmed)\/$/.test(at);

export function route(file) {
  return file.slice(dist.length).replace(/index\.html$/, "");
}

const types = { ".html": "text/html", ".css": "text/css", ".js": "text/javascript", ".xml": "application/xml",
  ".txt": "text/plain", ".png": "image/png", ".webp": "image/webp", ".avif": "image/avif", ".svg": "image/svg+xml",
  ".jpg": "image/jpeg", ".ico": "image/x-icon", ".json": "application/json" };

// Serves dist/, or another build of the site, on 127.0.0.1, as Pages would: a folder answers with its index.html.
export async function serve(from = dist) {
  const server = createServer(async (req, res) => {
    let path = join(from, decodeURIComponent(new URL(req.url, "http://x").pathname));
    try {
      if ((await stat(path)).isDirectory()) path = join(path, "index.html");
      res.writeHead(200, { "content-type": types[extname(path)] ?? "application/octet-stream" });
      res.end(await readFile(path));
    } catch {
      res.writeHead(404).end();
    }
  });
  await new Promise((ok) => server.listen(0, "127.0.0.1", ok));
  return { server, origin: `http://127.0.0.1:${server.address().port}` };
}

// A function of the site as Cloudflare Pages runs it, by the address to import: in one file, made by the esbuild that
// Wrangler 3 pins (3.114.17: esbuild 0.17.19), which reads less of JavaScript than Node or Wrangler 4 do (#2034).
export async function bundled(name) {
  const { outputFiles } = await build({ entryPoints: [join(root, "functions", name)], bundle: true, format: "esm",
    target: "es2022", write: false, logLevel: "silent" });
  return `data:text/javascript;base64,${Buffer.from(outputFiles[0].contents).toString("base64")}`;
}

// The machine's own Chromium or Chrome: playwright-core downloads no browser.
export const chromium = process.env.CHROME_PATH
  ?? ["/usr/bin/chromium-browser", "/usr/bin/chromium", "/usr/bin/google-chrome", "/usr/bin/google-chrome-stable"].find(existsSync);

// The text's font as a wider one sets it: `system-ui` is Noto Sans on the decider's machine, a DejaVu-like font on
// GitHub's Ubuntu runner and on many visitors' screens (the coordinator, 2026-11-29: CI run 46250475858). A layout check
// runs in both; this one fails when the machine lacks the font, rather than passing on a fallback.
export const WIDE = "DejaVu Sans";
export async function widened(page) {
  await page.addStyleTag({ content: `body { font-family: "${WIDE}", monospace !important; }` });
  const there = await page.evaluate((font) => {
    const c = document.createElement("canvas").getContext("2d"), text = "Ubuntu 24.04 mmmiii";
    c.font = `16px monospace`; const fallback = c.measureText(text).width;
    c.font = `16px "${font}", monospace`; return c.measureText(text).width !== fallback;
  }, WIDE);
  if (!there) throw new Error(`${WIDE} is not installed: the wide font's checks cannot run`);
}
