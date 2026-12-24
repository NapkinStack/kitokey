"use strict";
// Each board's gestures, made once its page is drawn; then the page is live.
(async () => {
  const until = async (read) => { for (let i = 0; i < 100; i++) { const found = read(); if (found) return found; await later(50); } console.log("board: never came"); return null; };
  const press = async (id) => (await until(() => document.getElementById(id)))?.click();
  const tab = () => document.getElementById("meeting-tabs-tab-transcript")?.click();
  await until(() => document.querySelector(reports || forgets || sendsSet ? "#report-open" : stopped && innerWidth < 840 ? "#groups .session" : "#meeting .columns"));
  new MutationObserver(() => {
    if (!titleMoves) return;
    titleMoves = false;
    document.querySelector(".meeting-title")?.classList.add("title-arrives");
  }).observe(document.getElementById("meeting"), { childList: true });
  const state = BOARD.state;
  if (state.startsWith("redo")) { tab(); if (state !== "redo-making") await press("voices-redo"); }
  if (state === "redo-failed") await press("redo-voices-do");
  if (state === "title-proposed") { mine.title = TEXT.mine; mine.guessed = false; await refresh(); await press("title-propose"); }
  if (state === "title-none" || state === "title-unsaved") await press("title-propose");
  if (state === "names-confirmed") await press("name-is-1");
  if (state === "export" || state === "export-failed") await press("share-pdf");
  if (state === "export-failed") (await until(() => document.querySelector("#toast .button")))?.click();
  if (state.startsWith("dates") && state !== "dates-none") { await until(() => document.querySelector("#dates-open.counted")); await press("dates-open"); }
  if (state === "transcript") tab();
  if (reports && state !== "report-row") await press("report-open");
  if (is("report-copied", "report-copy-failed")) await press("report-copy");
  if (reports) document.getElementById("report-row").scrollIntoView({ block: "center" });
  if (forgets) document.querySelector(".services-kept").scrollIntoView({ block: "center" });
  if (["forget-ask", "forget-shared", "forget-done", "forget-failed"].includes(state)) await press("transcription-forget-0");
  if (state === "forget-done" || state === "forget-failed") { (await until(() => document.querySelector("dialog[open] .destructive")))?.click(); await later(400); }
  const every = (selector) => document.querySelectorAll(selector).forEach((one) => one.click());
  if (is("dates-chosen", "dates-saved", "dates-failed", "dates-confidential", "dates-opened")) { await until(() => document.querySelector("#dates-box-0")); every("#dates-box-0, #dates-box-2"); if (is("dates-chosen")) document.querySelector(".dates-heard summary").click(); }
  if (is("dates-opened", "dates-confidential")) await press("dates-google");
  if (is("dates-saved", "dates-failed")) { await press("dates-ics"); await later(400); }
  if (is("details-context")) await press("context-toggle");
  if (is("steps-done")) { await later(600); ends("minutes", "done"); await readMakings(); }
  if (is("steps-redo")) { playRedo(); if (BOARD.shot) await later(5800); }
  if (is("offer-accepted", "offer-on-failed")) await press("offer-yes");
  if (is("offer-refused")) await press("offer-no");
  if (is("offer-view", "offer-many-view")) await press("offer-see");
  // The page is drawn a second time as it opens: the menu after it.
  if (state.startsWith("tell")) for (let i = 0; i < 4 && document.getElementById("more-menu")?.hidden !== false; i++) { await press("more-open"); await later(700); }
  if (tells && state !== "tell-menu") {
    await press("problem-tell");
    if (state !== "tell") { every("#tell-reason-0, #tell-reason-4"); if (is("tell-many")) every(".tell-reasons input:not(:checked)"); }
    if (is("tell-sending", "tell-sent", "tell-offline")) { await press("tell-send"); await later(900); }
  }
  if (is("send-settings-off")) await press("report-auto-switch");
  if (is("send-example")) await press("report-example");
  if (is("send-last-sent", "send-last-waits", "send-last-unsent") || state.startsWith("send-one")) await press("report-open");
  if (state.startsWith("send-one")) { await press("report-send"); await later(900); }
  if (sendsSet) document.getElementById("report-settings").scrollIntoView({ block: "center" });
  await later(200);
  document.documentElement.dataset.ready = "true";
})();
