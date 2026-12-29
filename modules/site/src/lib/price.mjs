// Kitokey's price: the one place that writes it, in both languages (tests/price.test.mjs). The amounts are PDR-0009's,
// decision 3: France's and the United States'; the stores set the other countries'.
const LAUNCH = { fr: "49,99\u202f€", en: "$49.99" };
const AFTER = { fr: "69,99\u202f€", en: "$69.99" };
// The launch price's last day, YYYY-MM-DD, as both stores have it. Empty while it is not decided: the site then says
// no limited offer. Set it only once the stores hold it: a day said to buyers is kept.
const LAST_DAY = "";

// What the site says on `today`: the launch's price; with a last day, that day and the price that follows; the day
// after, that price alone. The pages are static: the site is built again that day.
export function offer(lastDay, today) {
  if (lastDay === "") return { amount: LAUNCH };
  const day = new Date(`${lastDay}T00:00:00Z`);
  if (Number.isNaN(day.getTime()) || day.toISOString().slice(0, 10) !== lastDay) throw new Error(`price: the last day is no YYYY-MM-DD date: ${lastDay}`);
  if (today > lastDay) return { amount: AFTER };
  const said = (locale) => new Intl.DateTimeFormat(locale, { dateStyle: "long", timeZone: "UTC" }).format(day);
  return { amount: LAUNCH, next: AFTER, until: { fr: said("fr").replace(/^1 /, "1er "), en: said("en-GB") } };
}

// The tests build with PRICE_END_TEST, a made-up day which Cloudflare Pages (CF_PAGES=1) refuses, as STORES_TEST.
const tried = process.env.PRICE_END_TEST ?? "";
if (tried && process.env.CF_PAGES === "1") throw new Error("price: PRICE_END_TEST is the tests' and is refused on Cloudflare Pages");
export const price = offer(tried || LAST_DAY, new Date().toISOString().slice(0, 10));
