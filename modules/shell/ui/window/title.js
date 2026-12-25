"use strict";
// « Proposer un titre » (D256, D247's boards 7 to 9), on the date's line: the title the summary gave takes the place of the
// person's at once, no model asked. Theirs is one press away, in the toast, then on the same button for as long as they do
// not type another.

// The title just changed: drawn once with its motion.
let titleArrives = false;

async function titleChanged(session, back, words) {
  pageRefused("");
  try {
    await window.__TAURI__.core.invoke("title_suggested", { name: nameOf(session), back });
  } catch (why) {
    pageRefused(fill(words.title_unsaved, why));
    return false;
  }
  titleArrives = true;
  await refresh();
  return true;
}

// Its summary written, on the person's word: the title comes with it.
async function titleAwaited(session, words) {
  const [title, says] = words.title_none;
  if (!(await ask({ title, says, cancel: words.send_cancel, confirm: words.make_minutes }))) return;
  try {
    await window.__TAURI__.core.invoke("minutes_asked", { name: nameOf(session) });
  } catch (why) {
    return pageRefused(fill(words.not_saved, why));
  }
  await readMakings();
  refresh();
}

// Held while its summary is written, and offered again when that fails or is cancelled.
function paintTitle(button = document.querySelector("#title-propose[data-awaits]")) {
  if (!button) return;
  // A title there already awaits no summary: no meeting's name to look for.
  const { awaits } = button.dataset;
  const making = awaits !== undefined && ["making", "waiting"].includes(minutesState(awaits)?.kind);
  if (button.childNodes.length && making === button.hasAttribute("aria-disabled")) return;
  waiting(button, making);
  button.replaceChildren(making ? makingRing() : icon("sparkles"), making ? words.title_soon : words.title_propose);
}

function titleButton(session, { transcript, minutes, title_offered: offered, title_kept: mine }, words) {
  if (session.state === "recording") return null;
  const writes = minutes.state === "absent" && transcript.state === "present" && transcript.complete;
  const back = mine !== null;
  if (!back && !offered && !writes) return null;
  const button = back ? iconButton("undo-2", words.title_back, "title-propose") : element("button", "button ghost small");
  button.type = "button";
  button.id = "title-propose";
  if (back) {
    button.addEventListener("click", () => {
      toastGone();
      titleChanged(session, true, words);
    });
    return tipped(button, words.title_back);
  }
  if (!offered) button.dataset.awaits = nameOf(session);
  paintTitle(button);
  button.addEventListener("click", async () => {
    if (!offered) return titleAwaited(session, words);
    if (await titleChanged(session, false, words)) say(words.title_proposed, { label: words.undo, act: () => titleChanged(session, true, words) });
  });
  return button;
}
