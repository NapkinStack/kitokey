// D266 (ADR-0027, PDR-0014): technical error reports. The function at /reports, run here against two fake servers on
// this machine: it passes a report to the one its setting names, under that server's own project and key, with
// nothing but the closed list's fields; it neither keeps nor passes on who sent it; its log holds nothing of either.
import { test, before, after, beforeEach, afterEach } from "node:test";
import assert from "node:assert/strict";
import { createServer } from "node:http";
import { bundled } from "./helpers.mjs";

const MODEL = "ggml-large-v3-turbo-q8_0.bin";
const ID = "0123456789abcdef0123456789abcdef";
const PERSON = "203.0.113.77";
const MARK = "Dupont-merger-secret";

// One fake server: what it received, and how it answers.
async function fake() {
  const it = { got: [], answer: (res) => res.writeHead(200).end("{}") };
  it.server = createServer(async (req, res) => {
    let body = "";
    for await (const part of req) body += part;
    it.got.push({ method: req.method, path: req.url, headers: req.headers, raw: `${req.rawHeaders.join("\n")}\n${body}`, body });
    it.answer(res);
  });
  await new Promise((ok) => it.server.listen(0, "127.0.0.1", ok));
  it.host = `127.0.0.1:${it.server.address().port}`;
  return it;
}

// The signed list, as models-list/v1's example writes its files and its services' models.
const LIST = { version: 1, whisper: [{ address: `https://huggingface.co/ggerganov/whisper.cpp/resolve/main/${MODEL}` }],
  llm: [], voices: [], services: { OpenRouter: [{ id: "openai/gpt-6-luna" }] } };
const HOUR = 60 * 60 * 1000;
// The clock the relay reads, held where a test puts it.
const clocked = (t) => {
  const clock = { now: Date.now() };
  t.mock.method(Date, "now", () => clock.now);
  return clock;
};

let relay, one, two, logs, listed, list, realFetch, realLog, realError, onRequestPost;
before(async () => { [relay, one, two] = [await bundled("reports.js"), await fake(), await fake()]; });
after(() => { for (const { server } of [one, two]) { server.closeAllConnections(); server.close(); } });
let fresh = 0;
beforeEach(async () => {
  for (const server of [one, two]) { server.got = []; server.answer = (res) => res.writeHead(200).end("{}"); }
  [logs, listed] = [[], 0];
  list = () => Response.json(LIST);
  [realFetch, realLog, realError] = [globalThis.fetch, console.log, console.error];
  globalThis.fetch = async (url, init) => {
    if (new URL(url).hostname === "127.0.0.1") return realFetch(url, init);
    assert.match(String(url), /^https:\/\/raw\.githubusercontent\.com\/NapkinStack\/kitokey\/main\/.+\/models\.json$/);
    listed += 1;
    assert.ok(init.signal instanceof AbortSignal, "no timeout on the list");
    return list(init.signal);
  };
  console.log = console.error = (...args) => logs.push(args.join(" "));
  // A module of its own for each test: the list it holds is no other test's.
  ({ onRequestPost } = await import(`${relay}#${fresh++}`));
});
afterEach(() => { [globalThis.fetch, console.log, console.error] = [realFetch, realLog, realError]; });

// The event Kitokey sends (ADR-0027), every field there.
const event = () => ({
  contexts: { os: { name: "linux", version: "fedora 43" } },
  event_id: ID,
  exception: { values: [{ stacktrace: { frames: [{ filename: "libggml-vulkan.so+0x1a2f40" }] }, type: "fault.memory", value: "signal 11" }] },
  level: "error",
  platform: "other",
  release: "1.2.0",
  tags: { card: "AMD Radeon 890M (RADV STRIX1)", count: "3", driver: "radv", driver_version: "Mesa 25.1.4", memory_gb: "16",
    model: MODEL, program: "kitokey-transcription" },
  timestamp: "2026-12-24T09:12:41Z",
});
const envelope = (said, { head = { event_id: ID }, item = {}, more = "" } = {}) => {
  const text = JSON.stringify(said);
  return `${JSON.stringify(head)}\n${JSON.stringify({ length: Buffer.byteLength(text), type: "event", ...item })}\n${text}\n${more}`;
};
const at = (server, project = "7", key = "aaaabbbbccccdddd") => ({ REPORTS_DSN: `http://${key}@${server.host}/${project}` });
const post = (body, { env = at(one), type = "application/x-sentry-envelope", headers = {} } = {}) =>
  onRequestPost({ env, request: new Request("https://kitokey.com/reports", { method: "POST", body, duplex: "half",
    headers: { "content-type": type, "user-agent": "kitokey", "cf-connecting-ip": PERSON, ...headers } }) });
const received = (server) => {
  assert.equal(server.got.length, 1, "not received once");
  const lines = server.got[0].body.split("\n");
  assert.deepEqual([lines.length, lines[3]], [4, ""], "not an envelope of one item");
  const [head, item, { fingerprint, ...said }] = lines.slice(0, 3).map((line) => JSON.parse(line));
  // What the server groups by is the relay's own, and says nothing the report does not.
  for (const part of fingerprint) assert.ok(JSON.stringify(said).includes(JSON.stringify(part)), `${part} in the fingerprint alone`);
  assert.deepEqual(head, { event_id: said.event_id });
  assert.deepEqual(item, { type: "event", length: Buffer.byteLength(lines[2]) });
  return said;
};
const outcomes = () => logs.map((line) => {
  const { event: name, ...rest } = JSON.parse(line);
  assert.equal(name, "report");
  return rest;
});
const nothingSaid = (...marks) => {
  for (const mark of [PERSON, MARK, ID, "aaaabbbb", ...marks]) assert.ok(!logs.join("\n").includes(mark), `${mark} in the log`);
};

test("a report reaches the server the setting names, under its project and its key; the setting changed, the next reaches the other", async () => {
  const response = await post(envelope(event()));
  assert.deepEqual([response.status, await response.text()], [200, ""]);
  assert.deepEqual(received(one), event());
  assert.equal(two.got.length, 0);
  assert.equal(one.got[0].method, "POST");
  assert.equal(one.got[0].path, "/api/7/envelope/");
  assert.equal(one.got[0].headers["content-type"], "application/x-sentry-envelope");
  assert.match(one.got[0].headers["x-sentry-auth"], /^Sentry sentry_version=7, sentry_key=aaaabbbbccccdddd, /);

  assert.equal((await post(envelope(event()), { env: at(two, "under/12", "eeeeffff") })).status, 200);
  assert.deepEqual(received(two), event());
  assert.equal(one.got.length, 1);
  assert.equal(two.got[0].path, "/under/api/12/envelope/");
  assert.match(two.got[0].headers["x-sentry-auth"], /sentry_key=eeeeffff, /);
  assert.deepEqual(outcomes(), [{ outcome: "sent", status: 200 }, { outcome: "sent", status: 200 }]);
  nothingSaid();
});

test("who sent it reaches neither the server nor the log, whatever header says it", async () => {
  const saying = ["cf-connecting-ip", "cf-connecting-ipv6", "x-real-ip", "x-forwarded-for", "true-client-ip", "forwarded", "via"];
  const headers = { ...Object.fromEntries(saying.map((name) => [name, PERSON])), "cf-ipcountry": MARK, "cf-ray": MARK, cookie: MARK,
    referer: `https://${MARK}.example/`, "accept-language": MARK, "x-sentry-auth": MARK, "user-agent": MARK };
  await post(envelope({ ...event(), user: { ip_address: PERSON }, server_name: MARK }), { headers });
  const [{ raw, headers: got }] = one.got;
  assert.ok(!raw.includes(PERSON) && !raw.includes(MARK), raw);
  for (const name of [...saying, "cookie", "referer", "cf-ray", "cf-ipcountry"]) assert.equal(got[name], undefined, name);
  assert.equal(got["user-agent"], "kitokey-relay");
  nothingSaid();
});

test("a field that is not on the list is dropped, wherever it is", async () => {
  const said = event();
  Object.assign(said, { message: MARK, user: { id: MARK }, breadcrumbs: [MARK], extra: { a: MARK }, server_name: MARK, transaction: MARK,
    logentry: { formatted: MARK }, level: MARK, platform: MARK });
  Object.assign(said.contexts, { device: { name: MARK } });
  Object.assign(said.contexts.os, { build: MARK });
  Object.assign(said.exception, { also: MARK });
  Object.assign(said.exception.values[0], { module: MARK, mechanism: { type: MARK } });
  said.exception.values.push({ type: "fault.other", value: MARK });
  Object.assign(said.exception.values[0].stacktrace.frames[0], { abs_path: `/home/${MARK}`, vars: { a: MARK } });
  said.exception.values[0].stacktrace.frames.push({ filename: `${MARK}.rs:1` });
  Object.assign(said.tags, { language: MARK, folder: MARK });
  await post(envelope(said, { head: { event_id: ID, dsn: MARK, sent_at: MARK, trace: { a: MARK } }, item: { filename: MARK } }));
  assert.deepEqual(received(one), event());
  assert.ok(!one.got[0].raw.includes(MARK));
  nothingSaid();
});

// Each field's forms: those Kitokey writes pass, any other is dropped and the rest of the report goes on.
const error = (said) => said.exception.values[0];
// PDR-0014, decision 8: what a person may tick, in its table's order.
const REASONS = ["told.voices_mixed", "told.words_wrong", "told.words_missing", "told.summary_wrong", "told.summary_incomplete", "told.sound_missing", "told.screen_other"];
const FIELDS = {
  timestamp: [(said, value) => { said.timestamp = value; }, ["2026-12-24T09:12:41Z"], ["yesterday", "2026-12-24T09:12:41Z x", 1766567561, "2026-12-24T09:12:41+01:00"]],
  release: [(said, value) => { said.release = value; }, ["1.2.0", "10.20.30", "1.2.0-rc.1"], ["1.2", MARK, "1.2.0 x", `1.2.0-${"a".repeat(33)}`]],
  "os.name": [(said, value) => { said.contexts.os.name = value; }, ["linux", "windows", "macos"], ["Linux", MARK, "linuxx"]],
  "os.version": [(said, value) => { said.contexts.os.version = value; }, ["10.0.26100", "15.2", "arch", "opensuse-tumbleweed 20261201", "a".repeat(64)], ["a b c", "a".repeat(65), "é", ""]],
  value: [(said, value) => { error(said).value = value; },
    ["exit 101", "exit -1", "signal 11", "exception 0xc0000005", "error 28", "TypeError", "Error", "wkwebview", "webkitgtk crashed", "webview2 memory", "webview2 not started"],
    [MARK, "exit 1 x", "the file is missing", "signal", "exception 0xc00000050", "Type Error", "webkitgtk crashed there", "webview2 not here", "webview2 not started x", `${"a".repeat(60)}Error`, ""]],
  // A place dropped takes its empty stack with it.
  filename: [(said, value) => { if (value === undefined) delete error(said).stacktrace; else error(said).stacktrace.frames[0].filename = value; },
    ["src/main.rs:1", "src/app/meetings.rs:41", `src${`/${"a".repeat(64)}`.repeat(8)}.rs:123456789`, "whisper-rs-0.13.0/src/lib.rs:1", "ash-0.38.0+1.3.281/src/a-b.rs:1",
      `${"a".repeat(64)}-12345.12345.12345-${"b".repeat(32)}/src/lib.rs:1`, "library/core/src/a.rs:1", "library/alloc/src/raw_vec/mod.rs:41", "library/std/src/a/b-c.rs:123456789", "first-run.js:123456789", `${"a".repeat(64)}.js:7`,
      "kitokey.exe+0x1A", "libstdc++.so.6+0x1", `${"a".repeat(128)}+0x${"f".repeat(16)}`, "other-file+0x0"],
    [MARK, "src/a b.rs:1", "src/a.rs", "src/a.rs:1234567890", "src/a.rs:1\n2", `src/${"a".repeat(65)}.rs:1`, `src${"/a".repeat(9)}.rs:1`, "src/.rs:1", "src/a.py:1",
      `${"a".repeat(65)}-1.2.3/src/a.rs:1`, "a-123456.2.3/src/a.rs:1", "a-1.123456.3/src/a.rs:1", "a-1.2.123456/src/a.rs:1", `a-1.2.3-${"b".repeat(33)}/src/a.rs:1`,
      `${"a".repeat(65)}.js:1`, "a.js:1234567890", "a.js", "a.so+0x", `a.so+0x${"f".repeat(17)}`, `${"a".repeat(129)}+0x1`,
      // A folder of the person's disk: PDR-0014, decision 4.
      `/home/${MARK}/.cargo/whisper-rs-0.13.0/src/lib.rs:1`, `/${MARK}/whisper-rs-0.13.0/src/lib.rs:1`,
      `/home/${MARK}/fusion/a.rs:41`, `/home/${MARK}/src/a.rs:41`, `${MARK}/src/a.rs:41`, `src//home/${MARK}/a.rs:1`,
      `/home/${MARK}/library/std/src/a.rs:1`, "/library/std/src/a.rs:1", "library/other/src/a.rs:1", "library/stdarch/src/a.rs:1",
      `library/${MARK}/src/a.rs:1`, "library/src/a.rs:1", "library/std/a.rs:1", "library/std/src/a.py:1", "library/std/src/../a.rs:1", "library/std/whisper-rs-0.13.0/src/a.rs:1", "whisper-rs-0.13.0/library/std/src/a.rs:1",
      `src/../${MARK}/a.rs:1`, "C:\\a.rs:1", "C:/src/a.rs:1",
      `Users/${MARK}/a.js:3`, `/${MARK}.js:3`, `${MARK}.docx:1`, `/home/${MARK}/a.so+0x1`, `${MARK}/a.so+0x1`]],
  program: [(said, value) => { said.tags.program = value; }, ["kitokey", "kitokey-llm"], ["kitokeyx", "firefox", "kitokey-", "kitokey-a-b"]],
  count: [(said, value) => { said.tags.count = value; }, ["1", "9".repeat(20)], ["-1", "", "9".repeat(21), "1.5", 3]],
  memory_gb: [(said, value) => { said.tags.memory_gb = value; }, ["8", "99999"], ["", "100000", "16 GB", 16]],
  step: [(said, value) => { said.tags.step = value; }, ["transcript", "voices", "summary"], ["sending", "summaryx", "", MARK]],
  reasons: [(said, value) => { said.tags.reasons = value; }, [...REASONS, REASONS.join(",")],
    ["told.other", `${REASONS[0]},${MARK}`, `${REASONS[0]}, ${REASONS[1]}`, `${REASONS[0]},`, `${REASONS.join(",")},${REASONS[0]}`, ""]],
  card: [(said, value) => { said.tags.card = value; }, ["10de:2504", "Apple M4", "?", "Intel(R) Arc(TM) A770, 16+", "a".repeat(128)], ["a".repeat(129), "a\nb", "<b>", "é", ""]],
  driver: [(said, value) => { said.tags.driver = value; }, ["nvidia", "Intel open-source Mesa driver", "?"], ["a".repeat(129), "a\tb", ""]],
  driver_version: [(said, value) => { said.tags.driver_version = value; }, ["595.58", "Mesa 25.1.4", "?"], ["a".repeat(129), "\"", ""]],
};
// The card and its driver, only beside a program that computes on it and stopped (PDR-0014, decision 4).
const COMPUTES = ["kitokey-transcription", "kitokey-llm"];
const CARD = ["card", "driver", "driver_version"];
const cardless = (said) => {
  if (!COMPUTES.includes(said.tags.program) || error(said).value === undefined) for (const name of CARD) delete said.tags[name];
  return said;
};
for (const [name, [set, taken, dropped]] of Object.entries(FIELDS)) {
  test(`${name}: each form Kitokey writes passes, any other value is dropped alone`, async () => {
    for (const value of [...taken, ...dropped]) {
      one.got = [];
      const [said, expected] = [event(), event()];
      set(said, value);
      set(expected, taken.includes(value) ? value : undefined);
      assert.equal((await post(envelope(said))).status, 200, String(value));
      assert.deepEqual(received(one), JSON.parse(JSON.stringify(cardless(expected))), String(value));
    }
    nothingSaid();
  });
}

test("the graphics card and its driver pass only beside a program that computes on it and stopped", async () => {
  for (const [program, ended, kept] of [["kitokey-transcription", "signal 11", true], ["kitokey-llm", "exit 1", true], ["kitokey-transcription", undefined, false],
    ["kitokey-transcription", MARK, false], ["kitokey-voices", "signal 11", false], ["kitokey", "signal 11", false], [undefined, "signal 11", false], [MARK, "signal 11", false]]) {
    one.got = [];
    const said = event();
    [said.tags.program, error(said).value] = [program, ended];
    await post(envelope(said));
    const { tags } = received(one);
    assert.deepEqual(CARD.map((name) => tags[name]), CARD.map((name) => (kept ? event().tags[name] : undefined)), `${program}, ${ended}`);
    assert.equal(tags.count, "3");
  }
  nothingSaid();
});

test("reports are grouped by what failed, how, in which program and where, and by nothing of whose computer it was", async () => {
  const group = async (change) => {
    one.got = [];
    const said = event();
    change(said);
    await post(envelope(said));
    return JSON.parse(one.got[0].body.split("\n")[2]).fingerprint;
  };
  const first = ["fault.memory", "signal 11", "kitokey-transcription", "libggml-vulkan.so+0x1a2f40"];
  assert.deepEqual(await group(() => {}), first);
  // Another computer, another version, another count: the same group.
  assert.deepEqual(await group((said) => {
    [said.release, said.contexts.os.name, said.tags.count, said.tags.card, said.tags.memory_gb] = ["1.3.1", "windows", "9", "?", "8"];
  }), first);
  // The server folds numbers together and ignores the program: here each is a group of its own.
  for (const change of [(said) => { error(said).type = "step.failed"; }, (said) => { error(said).value = "signal 6"; },
    (said) => { said.tags.program = "kitokey-llm"; }, (said) => { error(said).stacktrace.frames[0].filename = "src/main.rs:1"; }]) {
    assert.notDeepEqual(await group(change), first);
  }
  // What the relay drops of a report is in no group.
  assert.deepEqual(await group((said) => { [error(said).value, said.tags.program, error(said).stacktrace] = [MARK, MARK, undefined]; }), ["fault.memory"]);
});

test("a result a person or Kitokey finds wrong is a warning, a failure an error", async () => {
  for (const [type, level] of [["told", "warning"], ["sound.shorter", "warning"], ["step.failed", "error"]]) {
    one.got = [];
    const said = event();
    error(said).type = type;
    await post(envelope(said));
    assert.equal(received(one).level, level, type);
  }
});

test("a report with only what must be there passes, with nothing added", async () => {
  await post(envelope({ event_id: ID, exception: { values: [{ type: "window.frozen" }] } }));
  assert.deepEqual(received(one), { event_id: ID, platform: "other", level: "error", contexts: { os: {} }, exception: { values: [{ type: "window.frozen" }] }, tags: {} });
  assert.equal(listed, 0, "the list read for a report with no model");
});

test("a model of the signed list passes, a file's or a service's; any other is dropped, and the list is read once", async () => {
  for (const [model, kept] of [[MODEL, true], ["openai/gpt-6-luna", true], [`${MARK}.gguf`, false], ["main", false], [MODEL.slice(1), false], [7, false]]) {
    one.got = [];
    const said = event();
    said.tags.model = model;
    await post(envelope(said));
    assert.equal(received(one).tags.model, kept ? model : undefined, String(model));
  }
  assert.equal(listed, 1);
  nothingSaid();
});

test("a problem the person signals passes whole: its reasons and each step's model, under the same rule", async () => {
  const told = (tags) => ({ event_id: ID, timestamp: "2026-12-24T09:12:41Z", platform: "other", level: "warning", release: "1.2.0",
    contexts: { os: { name: "macos", version: "15.2" } }, exception: { values: [{ type: "told" }] }, tags });
  const tags = { memory_gb: "16", reasons: "told.voices_mixed,told.summary_wrong", model_transcript: MODEL, model_voices: MODEL, model_summary: "openai/gpt-6-luna" };
  await post(envelope(told(tags)));
  assert.deepEqual(received(one), told(tags));
  for (const name of ["model_transcript", "model_voices", "model_summary"]) {
    one.got = [];
    await post(envelope(told({ ...tags, [name]: `${MARK}.gguf` })));
    const { [name]: _, ...others } = tags;
    assert.deepEqual(received(one), told(others), name);
  }
  assert.equal(listed, 1);
  nothingSaid();
});

test("a list that does not answer is asked once for a report, however many models it names", async () => {
  list = () => { throw new TypeError("fetch failed"); };
  const said = event();
  Object.assign(said.tags, { model_transcript: MODEL, model_voices: MODEL, model_summary: MODEL });
  assert.equal((await post(envelope(said))).status, 200);
  assert.equal(listed, 1);
});

for (const [why, answer] of [
  ["does not answer", () => { throw new TypeError("fetch failed"); }],
  ["answers an error", () => Response.json(LIST, { status: 500 })],
  ["is not JSON", () => new Response("<html>")],
  // What models-list/v1 says to refuse.
  ["is no object", () => Response.json([])],
  ["is null", () => Response.json(null)],
  ["is of another version", () => Response.json({ ...LIST, version: 2 })],
  ...["version", "whisper", "llm", "voices", "services"].map((name) => [`has no ${name}`, () => Response.json({ ...LIST, [name]: undefined })]),
  ["has an address that is not https", () => Response.json({ ...LIST, llm: [{ address: "http://a.example/b.gguf" }] })],
  ["has an address that names no file", () => Response.json({ ...LIST, llm: [{ address: "https://a.example/b/" }] })],
  ["has an id that is empty", () => Response.json({ ...LIST, services: { Mistral: [{ id: "" }] } })],
  ["has an id of two lines", () => Response.json({ ...LIST, services: { Mistral: [{ id: "a\nb" }] } })],
]) {
  test(`the list ${why}: the report goes on without its model, the log says it, and the list is asked again by the next`, async () => {
    const good = list;
    list = answer;
    assert.equal((await post(envelope(event()))).status, 200);
    assert.equal(received(one).tags.model, undefined);
    assert.deepEqual(outcomes(), [{ outcome: "list_unread" }, { outcome: "sent", status: 200 }]);
    [list, one.got] = [good, []];
    await post(envelope(event()));
    assert.equal(received(one).tags.model, MODEL);
  });

  test(`the list held is an hour old and the new one ${why}: the names held stay, and it is asked again by the next`, async (t) => {
    const clock = clocked(t);
    await post(envelope(event()));
    [list, clock.now] = [answer, clock.now + HOUR + 1];
    for (const asked of [2, 3]) {
      one.got = [];
      await post(envelope(event()));
      assert.deepEqual([received(one).tags.model, listed], [MODEL, asked]);
    }
  });
}

test("the list is read again once an hour old, not before; a model that left it is no longer named, one that entered it is", async (t) => {
  const clock = clocked(t), begun = clock.now;
  await post(envelope(event()));
  list = () => Response.json({ ...LIST, whisper: [], llm: [{ address: "https://a.example/new.gguf" }] });
  for (const [now, model, kept, asked] of [[begun + HOUR, MODEL, true, 1], [begun + HOUR + 1, MODEL, false, 2], [begun + HOUR + 1, "new.gguf", true, 2]]) {
    [clock.now, one.got] = [now, []];
    const said = event();
    said.tags.model = model;
    await post(envelope(said));
    assert.deepEqual([received(one).tags.model, listed], [kept ? model : undefined, asked]);
  }
});

test("a list that never answers is given up after 2 seconds, and the report goes on", async () => {
  list = (signal) => new Promise((_, no) => { signal.addEventListener("abort", () => no(signal.reason)); });
  const begun = performance.now();
  assert.equal((await post(envelope(event()))).status, 200);
  const lasted = performance.now() - begun;
  assert.ok(lasted > 1900 && lasted < 3500, `${lasted} ms`);
  assert.deepEqual(outcomes(), [{ outcome: "list_unread" }, { outcome: "sent", status: 200 }]);
});

const without = (change) => { const said = event(); change(said); return envelope(said); };
const padded = (bytes) => { const said = event(); said.pad = ""; said.pad = "x".repeat(bytes - Buffer.byteLength(envelope(said)) - 1); return envelope(said); };
for (const [why, status, body, options] of [
  ["another type", 415, () => envelope(event()), { type: "application/json" }],
  ["no body", 400, () => ""],
  ["not an envelope", 400, () => MARK],
  ["an event that is not JSON", 400, () => `{}\n{"type":"event"}\n${MARK}\n`],
  ["an event that is null", 400, () => envelope(null)],
  ["an item header that is null", 400, () => `{}\nnull\n${JSON.stringify(event())}\n`],
  ["another kind of item", 400, () => envelope(event(), { item: { type: "attachment" } })],
  ["a session", 400, () => envelope(event(), { item: { type: "session" } })],
  ["a second item", 400, () => envelope(event(), { more: `{"type":"attachment"}\n${MARK}\n` })],
  ["no event_id", 400, () => without((said) => { delete said.event_id; })],
  ["an event_id one letter short", 400, () => without((said) => { said.event_id = ID.slice(1); })],
  ["an event_id one letter long", 400, () => without((said) => { said.event_id = `${ID}0`; })],
  ["an event_id that is no number", 400, () => without((said) => { said.event_id = "g".repeat(32); })],
  ["no exception", 400, () => without((said) => { delete said.exception; })],
  ["a code that is a sentence", 400, () => without((said) => { error(said).type = `The ${MARK} file`; })],
  ["a code of three parts", 400, () => without((said) => { error(said).type = "a.b.c"; })],
  ["a code's part one letter too long", 400, () => without((said) => { error(said).type = "a".repeat(33); })],
]) {
  test(`refused whole, nobody called: ${why}`, async () => {
    const response = await post(body(), options);
    assert.deepEqual([response.status, await response.text()], [status, ""]);
    assert.deepEqual([one.got.length, listed], [0, 0]);
    assert.deepEqual(outcomes().map(({ outcome }) => outcome), ["refused"]);
    nothingSaid();
  });
}

test("a body of 8192 bytes is taken, one more is refused, whether or not its length is said", async () => {
  assert.equal(Buffer.byteLength(padded(8192)), 8192);
  assert.equal((await post(padded(8192))).status, 200);
  assert.equal((await post(padded(8193), { headers: { "content-length": "8193" } })).status, 413);
  // In parts, with no length said: given up as soon as it is too much, its end never waited for.
  let given = 0;
  const endless = new ReadableStream({ pull(to) { given += 1; to.enqueue(new Uint8Array(4096)); } });
  assert.equal((await post(endless)).status, 413);
  assert.ok(given <= 5, `${given} parts read`);
  assert.equal(one.got.length, 1);
  assert.deepEqual(outcomes().slice(1), [{ outcome: "refused", why: "size" }, { outcome: "refused", why: "size" }]);
});

for (const [why, dsn] of [
  ["no setting", undefined],
  ["an empty one", ""],
  ["one that is no address", "glitchtip"],
  ["no key", "https://reports.example/7"],
  ["no project", "https://key@reports.example/"],
  ["not over TLS", "http://key@reports.example/7"],
  // Cloudflare gives the visitor's address to a server of the same zone.
  ["a server under kitokey.com", "https://key@errors.kitokey.com/7"],
  ["kitokey.com itself", "https://key@kitokey.com/7"],
]) {
  test(`refused, nobody called: ${why}`, async () => {
    const called = [];
    globalThis.fetch = async (url) => { called.push(url); return new Response(); };
    const response = await post(envelope(event()), { env: { REPORTS_DSN: dsn } });
    assert.deepEqual([response.status, called], [503, []]);
    assert.deepEqual(outcomes(), [{ outcome: "unconfigured" }]);
    nothingSaid("reports.example");
  });
}

test("a server whose name only ends like kitokey.com is another's", async () => {
  const called = [];
  globalThis.fetch = async (url) => { called.push(String(url)); return new Response(); };
  await post(envelope({ ...event(), tags: {} }), { env: { REPORTS_DSN: "https://key@notkitokey.com/7" } });
  assert.deepEqual(called, ["https://notkitokey.com/api/7/envelope/"]);
});

for (const [why, answer] of [
  ["refuses it", (res) => res.writeHead(403).end(MARK)],
  ["has too many", (res) => res.writeHead(429, { "retry-after": "1" }).end()],
  ["fails", (res) => res.writeHead(500).end(MARK)],
  ["sends it elsewhere", (res) => res.writeHead(307, { location: `http://${two.host}/` }).end()],
]) {
  test(`a server that ${why}: asked once, and the sender told it did not leave`, async () => {
    one.answer = answer;
    const response = await post(envelope(event()));
    assert.deepEqual([response.status, await response.text()], [502, ""]);
    assert.deepEqual([one.got.length, two.got.length], [1, 0]);
    assert.equal(outcomes()[0].outcome, "failed");
    assert.ok(outcomes()[0].status >= 300);
    nothingSaid();
  });
}

test("a server that does not answer is given up after 5 seconds, and not asked twice", async () => {
  one.answer = () => {};
  const begun = performance.now();
  const response = await post(envelope(event()));
  const lasted = performance.now() - begun;
  assert.equal(response.status, 502);
  assert.ok(lasted > 4900 && lasted < 7000, `${lasted} ms`);
  assert.equal(one.got.length, 1);
  assert.deepEqual(outcomes(), [{ outcome: "unreached", error: "TimeoutError" }]);
  nothingSaid();
});

test("a server that is not there: said, without its name", async () => {
  // A port that was open and is closed: port 1 is refused by fetch itself, before any connection.
  const gone = await fake();
  await new Promise((ok) => gone.server.close(ok));
  const response = await post(envelope(event()), { env: { REPORTS_DSN: `http://key@${gone.host}/7` } });
  assert.equal(response.status, 502);
  assert.deepEqual(outcomes(), [{ outcome: "unreached", error: "TypeError" }]);
  nothingSaid("127.0.0.1");
});
