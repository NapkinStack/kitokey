"use strict";
// « Vérifier le son » (D88, board 7): a modal panel over the page that opened it. capture listens only
// while it shows: each side's device and an 8 px meter, a headset's sentence, a test sound and what was
// heard of it — never while a call holds a microphone —, and a recording started from here. Closed by ×,
// Escape or the recording, the listening ends with it, and the focus goes back to `back` — or, `back`
// hidden meanwhile, to what `lost` gives it (the bar's state's own gesture).
let checking = null;
async function checkSound(words, back, lost) {
  if (checking) return;
  const dialog = element("dialog", "check-sound");
  dialog.id = "check-sound";
  dialog.setAttribute("aria-labelledby", "check-sound-title");
  const head = element("div", "check-head");
  const title = element("h2", "", words.check_sound);
  title.id = "check-sound-title";
  const close = iconButton("x", words.check_close, "check-sound-close");
  head.append(barMark(), title, close);
  const side = (glyph, name, id, kind) => {
    const source = element("div", `check-source ${kind}`);
    const top = element("div", "check-top");
    const device = element("span", "check-device", "");
    device.id = `check-device-${id}`;
    top.append(icon(glyph), element("span", "check-name", name), device);
    const track = levelTrack("check-track", name);
    track.id = `check-level-${id}`;
    source.append(top, track);
    return [source, device, track];
  };
  const [me, meDevice, meFill] = side("mic", words.small_mic, "me", "near");
  const [others, othersDevice, othersFill] = side("volume-2", words.small_meeting, "others", "far");
  const said = (glyph, id, kind) => {
    const line = element("p", `check-said ${kind}`);
    line.id = id;
    line.hidden = true;
    line.append(icon(glyph), element("span", ""));
    return line;
  };
  const bluetooth = said("bluetooth", "check-bluetooth", "info");
  bluetooth.lastChild.textContent = words.check_bluetooth;
  const call = said("info", "check-call", "info");
  call.lastChild.textContent = words.check_call;
  const heard = said("circle-check", "check-heard", "okay");
  heard.lastChild.textContent = words.check_heard;
  const missed = said("info", "check-missed", "info");
  missed.lastChild.textContent = words.check_not_heard;
  const failed = said("info", "check-failed", "info");
  failed.lastChild.textContent = words.check_failed;
  for (const line of [heard, missed, failed]) line.setAttribute("role", "status");
  const play = element("button", "button secondary small with-icon");
  play.type = "button";
  play.id = "check-play";
  play.append(icon("volume-2"), element("span", "", words.check_play));
  const record = element("button", "button primary small with-icon");
  record.type = "button";
  record.id = "check-record";
  record.append(element("span", "dot"), element("span", "", words.check_record));
  const actions = element("div", "check-actions");
  actions.append(play, record);
  const note = element("p", "check-note", words.check_open_note);
  dialog.append(head, me, others, bluetooth, call, heard, missed, failed, actions, note);
  document.body.append(dialog);
  let testing = false;
  let poll = null;
  // This panel's own: a late answer of a panel closed before cannot close the one opened after it.
  const end = async (then) => {
    if (checking !== end) return;
    checking = null;
    clearInterval(poll);
    await window.__TAURI__.core.invoke("sound_check_close").catch(() => {});
    if (dialog.open) dialog.close();
    dialog.remove();
    if (then) await then();
    // Its button, as the page is now: drawn again meanwhile, it is found by its id.
    else (document.getElementById(back?.id) ?? back)?.focus();
    lost?.();
  };
  checking = end;
  close.addEventListener("click", () => end());
  // Escape closes the panel as a dialog does — and the listening with it.
  dialog.addEventListener("cancel", (event) => {
    event.preventDefault();
    end();
  });
  record.addEventListener("click", () => end(() => window.__TAURI__.core.invoke("record", { start: true })));
  // Its window hidden or its page left: the panel goes, and the microphone with it.
  const hidden = () => {
    if (checking !== end) return document.removeEventListener("visibilitychange", hidden);
    if (document.visibilityState === "hidden") end();
  };
  document.addEventListener("visibilitychange", hidden);
  // Not offered before the shell's first answer says no call holds a microphone (`paint`).
  play.disabled = true;
  play.addEventListener("click", async () => {
    testing = true;
    play.disabled = true;
    heard.hidden = missed.hidden = true;
    // The shell refuses it while a call holds a microphone: then nothing plays.
    const { marked } = await window.__TAURI__.core.invoke("sound_check_mark").catch(() => ({ marked: false }));
    if (!marked) {
      testing = false;
      return;
    }
    await testSound();
    // What the meeting's side heard of it, a moment after it ended: the system's latency.
    setTimeout(async () => {
      const now = await window.__TAURI__.core.invoke("sound_check_now").catch(() => null);
      testing = false;
      if (!now?.open || checking !== end) return;
      heard.hidden = now.heard.test !== true;
      missed.hidden = now.heard.test === true;
      paint(now);
    }, 600);
  });
  const paint = ({ open, heard: listened, call: held }) => {
    // Its listening ended by the shell — a recording started elsewhere, the panel given up —: it goes.
    if (!open) return end();
    for (const [index, device, fill] of [[0, meDevice, meFill], [1, othersDevice, othersFill]]) {
      device.textContent = listened.unavailable[index] ? words.check_unavailable : listened.devices[index] ?? "";
      paintLevel(fill, listened.levels[index]);
    }
    // A call holds the microphone: its sentence alone — the headset stays in its call profile after.
    bluetooth.hidden = !listened.headset || held;
    failed.hidden = !listened.ended;
    // A call holds a microphone: no sound played, it would go into the call (D88).
    call.hidden = !held;
    play.disabled = testing || held || listened.ended;
    if (held) heard.hidden = missed.hidden = true;
  };
  roundTheDialog(dialog);
  dialog.showModal();
  const { opened } = await window.__TAURI__.core.invoke("sound_check_open").catch(() => ({ opened: false }));
  // Closed while it opened — a close sent before the shell counted this opening finds nothing to
  // stop —: what opened is closed now, and nothing is asked again.
  if (checking !== end) {
    if (opened) await window.__TAURI__.core.invoke("sound_check_close").catch(() => {});
    return;
  }
  if (!opened) {
    failed.lastChild.textContent = words.check_recording;
    failed.hidden = false;
    play.disabled = record.disabled = true;
    return;
  }
  poll = setInterval(async () => {
    const now = await window.__TAURI__.core.invoke("sound_check_now").catch(() => null);
    if (now && checking === end) paint(now);
  }, 100);
}

// The test sound (D88): two short notes on the system's default output, drawn here — no file, no
// library —; its context closed once played, so that no stream of Kitokey's stays open.
async function testSound() {
  const context = new AudioContext();
  const gain = context.createGain();
  gain.connect(context.destination);
  const start = context.currentTime + 0.05;
  for (const [frequency, at] of [[660, 0], [880, 0.25]]) {
    const note = context.createOscillator();
    note.frequency.value = frequency;
    note.connect(gain);
    note.start(start + at);
    note.stop(start + at + 0.22);
  }
  gain.gain.setValueAtTime(0, start);
  gain.gain.linearRampToValueAtTime(0.3, start + 0.02);
  gain.gain.setValueAtTime(0.3, start + 0.45);
  gain.gain.linearRampToValueAtTime(0, start + 0.5);
  await new Promise((done) => setTimeout(done, 650));
  await context.close();
}

// The mark, alone in the accent, the bar's handle (D90; the decider, 2026-11-08): its dot red and
// larger while recording, its stem cut further, as the tray's icon draws it.
function barMark() {
  const ns = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(ns, "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("class", "mark");
  svg.setAttribute("aria-hidden", "true");
  for (const [tag, attributes] of [
    ["path", { class: "rest", d: "M4.9 8.019A2.9 2.9 0 0 0 8.1 8.019V20A1.6 1.6 0 0 1 4.9 20Z" }],
    ["path", { class: "live", d: "M4.9 9.313A3.5 3.5 0 0 0 8.1 9.313V20A1.6 1.6 0 0 1 4.9 20Z" }],
    ["circle", { class: "dot", cx: 6.5, cy: 5.6, r: 1.6 }],
    ["path", { class: "arms", d: "M6.5 14.2 17 4M9.8 11 17.3 20" }],
  ]) {
    const shape = document.createElementNS(ns, tag);
    for (const [key, value] of Object.entries(attributes)) shape.setAttribute(key, value);
    svg.append(shape);
  }
  return svg;
}

