// POST /reports (ADR-0027, PDR-0014): Kitokey's technical error reports, each one event of Sentry's envelope format.
// Run by Cloudflare Pages, it passes a report to the server that reads them, which one setting names: changed, the
// next report reaches another server, and no Kitokey installed knows. What leaves is written anew from the closed list
// of PDR-0014, decision 4: any other field, or a value in no form Kitokey writes, stays here. The server is asked once,
// with a timeout, never again: Kitokey keeps the report and tries later. The request's headers, which say who sent it,
// are neither passed on nor logged; the log is one JSON line, the outcome and the server's status, nothing of the report.
// Set on the Pages project by the decider: REPORTS_DSN, a secret, the address the server gives its project
// (https://<key>@<host>/<project>). Without it, nobody is called.

// Where the signed list of Kitokey's models is: the one path that leaves this module here (tests/space.test.mjs).
// With no `with { type: "json" }`: Cloudflare Pages' bundler refuses it (#2034), so Node runs this file bundled alone.
import list from "../../../contracts/models-list/v1/address.json";

// Cloudflare gives the visitor's address to a server of the same zone (CF-Connecting-IP): none there is taken.
const ZONE = "kitokey.com";
const MAX_BODY = 8192; // bytes; a whole report is under 2 KB
// Together under the 10 s Kitokey waits.
const TIMEOUT_MS = 5000;
const LIST_TIMEOUT_MS = 2000;

// The models a report may name: the signed list's, where every Kitokey reads it. Its signature is not checked here:
// the list only lets a name through.
const LIST_KEPT_MS = 60 * 60 * 1000;
let models = { names: new Set(), until: 0 };
// A model's address and its id, as models-list/v1 takes them.
const ADDRESS = /^https:\/\/[^/?#\n\r]+\/([^?#\n\r]*\/)?[^/?#\n\r]+$/;
const MODEL_ID = /^[^\n\r]+$/;

const ID = /^[0-9a-f]{32}$/;
const CODE = /^[a-z_]{1,32}(\.[a-z_]{1,32})?$/;
const TIME = /^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$/;
const VERSION = /^\d{1,5}\.\d{1,5}\.\d{1,5}(-[\w.]{1,32})?$/;
const SYSTEM = /^(linux|windows|macos)$/;
const SYSTEM_VERSION = /^[\w.-]{1,64}( [\w.-]{1,64})?$/;
// How a program ended, or what a page's error is: what the system said, never a sentence.
const ENDED = /^((exit|error) -?\d{1,10}|signal \d{1,3}|exception 0x[0-9a-f]{1,8}|[A-Za-z]{0,59}Error|(webkitgtk|webview2|wkwebview)( [a-z]{1,32}| not started)?)$/;
// A result that is wrong, with no failure: told by a person, or a transcript made from less sound than was recorded.
const WRONG = ["told", "sound.shorter"];
// A file of the code and its line: Kitokey's, a crate's or Rust's own library's from its `src`, or the page's script by its name
// alone. Or a module, by its name alone, and its offset. No other folder passes: it would be one of the person's disk.
const CRATE = "[\\w-]{1,64}-\\d{1,5}\\.\\d{1,5}\\.\\d{1,5}([+-][\\w.+-]{1,32})?/";
const RUST = "library/(core|alloc|std)/";
const PLACE = new RegExp(`^(((${CRATE}|${RUST})?src(/[\\w-]{1,64}){1,8}\\.rs|[\\w-]{1,64}\\.js):\\d{1,9}|[\\w.+-]{1,128}\\+0x[0-9a-fA-F]{1,16})$`);
// As a graphics driver names its card and itself.
const NAMED = /^[\w .,:()/+?@-]{1,128}$/;
// What a person ticks of a result that is wrong (PDR-0014, decision 8): seven codes, one or several.
const REASON = "told\\.(voices_mixed|words_wrong|words_missing|summary_wrong|summary_incomplete|sound_missing|screen_other)";
const TAGS = {
  program: /^kitokey(-[a-z]{1,32})?$/,
  count: /^\d{1,20}$/,
  memory_gb: /^\d{1,5}$/,
  card: NAMED,
  driver: NAMED,
  driver_version: NAMED,
  step: /^(transcript|voices|summary)$/,
  reasons: new RegExp(`^${REASON}(,${REASON}){0,6}$`),
};
// The programs that compute on the graphics card: beside one that stopped, and no other, the card and its driver pass.
const COMPUTES = ["kitokey-transcription", "kitokey-llm"];
const CARD = ["card", "driver", "driver_version"];
// The model that ran, or, of a meeting a person signals, each step's.
const MODELS = ["model", "model_transcript", "model_voices", "model_summary"];

const log = (outcome, extra = {}) => console.log(JSON.stringify({ event: "report", outcome, ...extra }));
const answer = (status) => new Response(null, { status, headers: { "cache-control": "no-store" } });
const refused = (status, why) => {
  log("refused", { why });
  return answer(status);
};

// `value` when it is in `form`; else nothing, which JSON leaves out.
const kept = (value, form) => (typeof value === "string" && form.test(value) ? value : undefined);

// Where the setting's server takes an envelope, and under which key.
function destination(dsn) {
  try {
    const { protocol, hostname, host, username, pathname } = new URL(dsn);
    const [, under, project] = pathname.match(/^(.*)\/([^/]+)$/);
    // Over TLS, or a server on this computer, to try it: as Kitokey takes its own address.
    const safe = protocol === "https:" || (protocol === "http:" && hostname === "127.0.0.1");
    if (!safe || !username || `.${hostname}`.endsWith(`.${ZONE}`)) return null;
    return { url: `${protocol}//${host}${under}/api/${project}/envelope/`, key: username };
  } catch {
    return null;
  }
}

// The body, read no further than it may be long.
async function read(request) {
  const text = new TextDecoder();
  let [said, bytes] = ["", 0];
  for await (const part of request.body ?? []) {
    bytes += part.byteLength;
    if (bytes > MAX_BODY) return null;
    said += text.decode(part, { stream: true });
  }
  return said + text.decode();
}

// The one event an envelope holds; none in any other.
function opened(envelope) {
  const [, item, event, ...more] = envelope.split("\n");
  try {
    return JSON.parse(item).type === "event" && more.join("") === "" ? JSON.parse(event) : null;
  } catch {
    return null;
  }
}

// The names a list gives; one that models-list/v1 says to refuse is an error.
function named(text) {
  const names = new Set();
  const said = JSON.parse(text, (field, value) => {
    if ((field === "address" && !ADDRESS.test(value)) || (field === "id" && !MODEL_ID.test(value))) throw new Error();
    if (field === "address") names.add(value.split("/").pop());
    if (field === "id") names.add(value);
    return value;
  });
  if (said.version !== 1 || ["whisper", "llm", "voices", "services"].some((field) => typeof said[field] !== "object")) throw new Error();
  return names;
}

// The names the signed list gives, read again when an hour old; those held, when it does not answer or is refused.
async function listed() {
  if (Date.now() > models.until) {
    try {
      const answered = await fetch(list.address, { signal: AbortSignal.timeout(LIST_TIMEOUT_MS) });
      if (!answered.ok) throw new Error();
      models = { names: named(await answered.text()), until: Date.now() + LIST_KEPT_MS };
    } catch {
      log("list_unread");
    }
  }
  return models.names;
}

// The report anew: the closed list's fields where Sentry's format has them, and no other. None without an id and a code.
async function report(event) {
  const error = event?.exception?.values?.[0];
  const [event_id, type] = [kept(event?.event_id, ID), kept(error?.type, CODE)];
  if (!event_id || !type) return null;
  const value = kept(error.value, ENDED);
  const filename = kept(error.stacktrace?.frames?.[0]?.filename, PLACE);
  const tags = Object.fromEntries(Object.entries(TAGS).map(([name, form]) => [name, kept(event.tags?.[name], form)]));
  if (!COMPUTES.includes(tags.program) || !value) for (const name of CARD) delete tags[name];
  const asked = MODELS.filter((name) => event.tags?.[name] !== undefined);
  // Read once for a report, and only for one that names a model.
  const names = asked.length > 0 ? await listed() : null;
  for (const name of asked) if (names.has(event.tags[name])) tags[name] = event.tags[name];
  return {
    event_id,
    timestamp: kept(event.timestamp, TIME),
    platform: "other",
    level: WRONG.includes(type) ? "warning" : "error",
    // What the server groups by. Its own way folds « exit 1 » and « exit 3 » together, and every program.
    fingerprint: [type, value, tags.program, filename].filter(Boolean),
    release: kept(event.release, VERSION),
    contexts: { os: { name: kept(event.contexts?.os?.name, SYSTEM), version: kept(event.contexts?.os?.version, SYSTEM_VERSION) } },
    exception: { values: [{ type, value, stacktrace: filename && { frames: [{ filename }] } }] },
    tags,
  };
}

export async function onRequestPost({ request, env }) {
  const server = destination(env.REPORTS_DSN);
  if (!server) {
    log("unconfigured");
    return answer(503);
  }
  if (request.headers.get("content-type") !== "application/x-sentry-envelope") return refused(415, "type");
  const envelope = await read(request);
  if (envelope === null) return refused(413, "size");
  const said = await report(opened(envelope));
  if (!said) return refused(400, "format");

  const event = JSON.stringify(said);
  const item = { type: "event", length: new TextEncoder().encode(event).length };
  let status;
  try {
    ({ status } = await fetch(server.url, {
      method: "POST",
      headers: {
        "content-type": "application/x-sentry-envelope",
        "user-agent": "kitokey-relay",
        "x-sentry-auth": `Sentry sentry_version=7, sentry_key=${server.key}, sentry_client=kitokey-relay/1`,
      },
      body: `${JSON.stringify({ event_id: said.event_id })}\n${JSON.stringify(item)}\n${event}\n`,
      redirect: "manual",
      signal: AbortSignal.timeout(TIMEOUT_MS),
    }));
  } catch (error) {
    log("unreached", { error: error?.name ?? "error" });
    return answer(502);
  }
  const taken = status >= 200 && status <= 299;
  log(taken ? "sent" : "failed", { status });
  return answer(taken ? 200 : 502);
}
