// The one path out of this module: the privacy policy's source, docs/privacy.md of the repository
// (D114, criterion 1). Split out of the repository by `git subtree split`, the build takes it from
// PRIVACY_SOURCE instead.
import { resolve } from "node:path";

export const privacySource =
  resolve(process.env.PRIVACY_SOURCE ?? "../../docs/privacy.md");
// Relative to the module's folder, where npm runs every script.

// Open (D114, criterion 6; the decider's word relayed by the coordinator, 2026-11-28): robots.txt lets every robot in
// and names the sitemap, no page but the 404 asks not to be indexed. Opened here, in the repository, never by a build's
// variable.
export const open = true;

export const languages = ["en", "fr"];

// Where the policy's relative links (support.md, …) point once on the site: the source's folder on GitHub.
export const privacyLinks = process.env.PRIVACY_LINKS ?? "https://github.com/NapkinStack/kitokey/blob/main/docs/";
export const privacyHistory = process.env.PRIVACY_HISTORY ?? "https://github.com/NapkinStack/kitokey/commits/main/docs/privacy.md";

// Where the landing's install commands come from, read by its test alone (D114): the repository's README.md, which
// no module owns. Split out of the repository, INSTALL_SOURCE names it.
export const installSource = resolve(process.env.INSTALL_SOURCE ?? "../../README.md");

// Each store's page for Kitokey (D292), set the day a store sells it: empty, the site offers to be told of the release;
// set, the store's button takes that place for that system alone. The tests build other sets, STORES_TEST=windows (that
// store alone, at a made-up address) or none, which Cloudflare Pages (CF_PAGES=1) refuses, as LEGAL_TEST (src/lib/legal.mjs).
const pages = { windows: "https://apps.microsoft.com/detail/9NBCJ8LPFZK8", mac: "https://apps.apple.com/app/id6848149285" };

const hosts = { windows: "apps.microsoft.com", mac: "apps.apple.com" };
const examples = { windows: "https://apps.microsoft.com/detail/EXAMPLE", mac: "https://apps.apple.com/app/id0000000000" };
export function storePage(os, address) {
  if (address === "" || address.startsWith(`https://${hosts[os]}/`)) return address;
  throw new Error(`stores: ${os}'s address is not a page of https://${hosts[os]}/: ${address}`);
}
const tried = (process.env.STORES_TEST ?? "").split(",").filter(Boolean);
if (tried.length && process.env.CF_PAGES === "1") throw new Error("stores: STORES_TEST is the tests' and is refused on Cloudflare Pages");
export const stores = Object.fromEntries(Object.entries(pages).map(([os, address]) => [os, storePage(os, tried.length ? (tried.includes(os) ? examples[os] : "") : address)]));
