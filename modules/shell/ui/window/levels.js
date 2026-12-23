"use strict";
// A time running, as the bar says it (D90): hours, minutes and seconds.
const elapsed = (seconds) => {
  const whole = Math.floor(seconds);
  return [Math.floor(whole / 3600), Math.floor((whole % 3600) / 60), whole % 60].map((n) => String(n).padStart(2, "0")).join(":");
};

// A level meter's drawing (#1179, the decider's « B · Trace » of 2026-11-25): the last readings, 0 to 1, as bars, the
// newest at the right, one bar a reading — read ten times a second, a bar is a tenth of a second, and the
// trace moves left a bar a reading, as Voice Memos and Otter draw a recording. Who asks for less motion is drawn a
// level held a second, in three steps — silent, heard, loud —, the same on every bar: nothing scrolls (D69). Pure:
// tests/meter.rs runs it.
function levelShown(was, reading, now, still, count) {
  const percent = Math.round(Math.min(1, Math.max(0, reading)) * 100);
  if (still) {
    if (was?.held && now - was.at < 1000) return was;
    return { bars: Array(count).fill(percent < 20 ? 0 : percent < 75 ? 50 : 90), held: true, at: now };
  }
  const before = was && !was.held ? was.bars : Array(count).fill(0);
  return { bars: [...before.slice(before.length - count + 1), percent], held: false, at: now };
}

// A meter's track, the meter a screen reader reads, from 0 to 100; its bars drawn in it (`paintLevel`): four seconds
// of them, a track showing the newest it has room for (the style's `.trace`).
const TRACE = 40;
function levelTrack(classes, label) {
  const track = element("span", `trace ${classes}`);
  track.setAttribute("role", "meter");
  track.setAttribute("aria-label", label);
  track.setAttribute("aria-valuemin", "0");
  track.setAttribute("aria-valuemax", "100");
  track.setAttribute("aria-valuenow", "0");
  track.append(...Array.from({ length: TRACE }, () => document.createElement("i")));
  return track;
}

// Draws a reading on a meter's track: its bars, and its value the reading itself.
const levelsDrawn = new WeakMap();
const lessMotion = matchMedia("(prefers-reduced-motion: reduce)");
function paintLevel(track, reading) {
  drawLevel(track, levelShown(levelsDrawn.get(track), reading, performance.now(), lessMotion.matches, track.children.length), reading);
}
function drawLevel(track, shown, reading) {
  levelsDrawn.set(track, shown);
  for (const [index, bar] of [...track.children].entries()) bar.style.height = `${shown.bars[index]}%`;
  track.setAttribute("aria-valuenow", String(Math.round(Math.min(1, Math.max(0, reading)) * 100)));
}

// The reminder where the user looks, the recording's first seconds, its announcement one click away: under the bar's row
// (D50) and on the page of the meeting being recorded (#780). `painted` with each reading of `recording_now`.
const ANNOUNCED_FOR = 15;
function announceLine(id) {
  const line = element("div", "announce");
  line.id = id;
  // Not offered before the first reading gives its sentence: a click would copy nothing.
  line.hidden = true;
  const copy = element("button", "button ghost", words.copy_announcement);
  copy.type = "button";
  copy.id = `${id}-copy`;
  const refused = element("span", "says");
  refused.id = `${id}-copied`;
  refused.setAttribute("role", "status");
  line.append(element("span", "says", words.small_announce), copy, refused);
  let announcement = null;
  copy.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(announcement);
      refused.textContent = "";
      say(words.minutes_copied);
    } catch {
      refused.textContent = words.announcement_not_copied;
      setTimeout(() => (refused.textContent = ""), 2000);
    }
  });
  line.painted = (now) => {
    announcement = now.announcement;
    line.hidden = announcement === null || !now.recording;
    // Never gone under the keyboard's focus, which would be lost (WCAG 2.4.3): looked for by the id, as a line drawn
    // again is painted while the one it replaces still has it; by `data-keys`, which a window left for another keeps.
    const held = document.documentElement.hasAttribute("data-keys") && document.activeElement?.closest(`#${id}`);
    line.classList.toggle("gone", now.seconds >= ANNOUNCED_FOR && !held);
  };
  return line;
}

// The page of the meeting being recorded (#1076): both sides' levels as the bar's meters, and its time,
// read from what the bar reads ten times a second (`recording_now`). Neither is a live region — a screen
// reader would say them ten times a second —, a meter's value is read when it is reached, as the bar's.
// The poll ends when the page leaves, and when the recording ends: the page is then drawn again, its range back.
let pageLive = null;
// The last reading of the meeting being recorded (#1133): a new drawing of its page starts from it, never from
// « 00:00:00 » and empty meters until the next reading.
let pageLast = null;
// Its meters' tracks, whose traces a new drawing goes on from (#1179).
let pageTracks = [];
function pageLevels(name, time, words) {
  const row = element("div", "page-levels");
  const tracks = [words.small_mic, words.small_meeting].map((label, index) => {
    // Each side's label right under its own meter (#1112): a label sits with what it names.
    const column = element("div", "page-meter");
    const track = levelTrack(index === 0 ? "track page-level" : "track page-level others", label);
    column.append(track, element("span", index === 0 ? "here" : "remote", index === 0 ? words.here_described : words.remote_described));
    row.append(column);
    return track;
  });
  const announce = announceLine("page-announce");
  const paint = (now) => {
    time.textContent = elapsed(now.seconds);
    announce.painted(now);
    for (const [index, track] of tracks.entries()) paintLevel(track, now.levels[index]);
    // Said confidential or no longer, by the page's switch or the bar's (#1204): its header's lock as the folder says.
    const holds = row.closest("#meeting")?.querySelector(".meeting-title .holds");
    const locked = holds?.querySelector(".chip.locked");
    if (now.confidential && holds && !locked) holds.prepend(lockedChip(words));
    if (!now.confidential) locked?.remove();
  };
  // Drawn again, its traces go on from the ones it replaces, never from empty (#1133).
  if (pageLast?.meeting === name) {
    time.textContent = elapsed(pageLast.seconds);
    announce.painted(pageLast);
    for (const [index, track] of tracks.entries()) {
      const was = pageTracks[index] && levelsDrawn.get(pageTracks[index]);
      if (was) drawLevel(track, was, pageLast.levels[index]);
      else paintLevel(track, pageLast.levels[index]);
    }
  }
  pageTracks = tracks;
  // The poll ends with the page or the recording, and its reading with it: a meeting deleted frees its name within
  // the minute (capture's `new_folder`), and a recording under that name must not start from this one's.
  const end = () => {
    clearInterval(pageLive);
    pageLast = null;
    pageTracks = [];
  };
  clearInterval(pageLive);
  pageLive = setInterval(async () => {
    if (!document.contains(time)) return end();
    const now = await window.__TAURI__.core.invoke("recording_now").catch(() => null);
    if (now === null || !document.contains(time)) return;
    if (!now.recording || now.meeting !== name) {
      end();
      return refresh();
    }
    pageLast = now;
    paint(now);
  }, 100);
  return [row, announce];
}

const clock = (seconds) => {
  const whole = Math.floor(seconds);
  const parts = [Math.floor(whole / 3600), Math.floor((whole % 3600) / 60), whole % 60];
  const shown = parts[0] > 0 ? parts : parts.slice(1);
  return shown.map((part) => String(part).padStart(2, "0")).join(":");
};

// Where a player is, as a player says it (D155, the design audit's F4): « m:ss », the hours first past one, « h:mm:ss ».
const playClock = (seconds) => {
  const whole = Math.floor(seconds);
  const [hours, rest] = [Math.floor(whole / 3600), whole % 3600];
  const [m, ss] = [Math.floor(rest / 60), String(rest % 60).padStart(2, "0")];
  return hours > 0 ? `${hours}:${String(m).padStart(2, "0")}:${ss}` : `${m}:${ss}`;
};
// Each meeting's peaks once read, by its name and its audio's size (D158): `null` when no track reads.
const peaksRead = new Map();
// The formats offered, read with the meeting shown (D158): its minutes name theirs as they are drawn.
let formatsRead = null;

// Who spoke, over the meeting: each track's segments, where they fall in it.
function relief(segments, total, words) {
  // Each segment a bar on its side's lane, yours above, the others' below (#1077): a turn is a bar on one
  // lane and a gap on the other, as a call's player draws who speaks when (Gong). Shares in bins drew two
  // parallel lines on a long meeting, someone always speaking.
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("viewBox", "0 0 1100 88");
  svg.setAttribute("preserveAspectRatio", "none");
  svg.setAttribute("role", "img");
  svg.setAttribute("aria-label", words.who_spoke);
  svg.classList.add("relief");
  const lanes = { local: 14, remote: 50 };
  for (const segment of segments) {
    if (!(segment.track in lanes) || !(total > 0)) continue;
    const x = (Math.max(0, segment.start) / total) * 1100;
    const bar = document.createElementNS("http://www.w3.org/2000/svg", "rect");
    bar.setAttribute("x", x.toFixed(1));
    bar.setAttribute("width", Math.max(1, (Math.min(total, segment.end) / total) * 1100 - x).toFixed(1));
    bar.setAttribute("y", lanes[segment.track]);
    bar.setAttribute("height", 24);
    bar.setAttribute("class", segment.track);
    svg.append(bar);
  }
  return svg;
}

// A meeting's waveform per voice (#1201, #1179 B), as Descript, Riverside and Voice Memos draw a recording: each
// voice's loudness (each stretch's RMS, `peaks`), yours above the line and the meeting's below, its bars grouped to the drawing's width and
// laid over the meeting's `total` as the playhead and a click are; each voice scaled to its own loudest, so that a
// quiet microphone still shows when it speaks. From the peaks the shell keeps (`peaks_of`); none, who spoke stays
// drawn from the transcript (`relief`).
function waveform(peaks, total) {
  const wave = element("div", "wave");
  const bins = (peaks.local ?? peaks.remote).length;
  const most = (values) => (values ? Math.max(1, ...values) : 1);
  const [here, remote] = [most(peaks.local), most(peaks.remote)];
  const tip = element("span", "tip");
  tip.hidden = true;
  // Where the pointer would seek, a ghost of the playhead (D164), its time in the tip.
  const ghost = element("span", "ghost");
  ghost.hidden = true;
  const draw = () => {
    const width = wave.getBoundingClientRect().width;
    // Columns of 3 px and gaps of 2 px, as v5's `wave()` (D164); never more than the bins read.
    const count = Math.max(1, Math.min(bins, Math.floor((width + 2) / 5)));
    if (!width || wave.querySelectorAll(".col").length === count) return;
    const columns = [];
    for (let index = 0; index < count; index++) {
      const [from, to] = [index, index + 1].map((edge) => ((edge / count) * total * bins) / peaks.seconds);
      const loud = (values, top) => {
        if (!values) return 0;
        const part = values.slice(Math.floor(from), Math.max(Math.floor(from) + 1, Math.ceil(to)));
        return part.length ? Math.max(...part) / top : 0;
      };
      const column = element("span", "col");
      column.dataset.at = String((index / count) * total);
      const [up, down] = [element("i", "up"), element("i", "down")];
      up.style.height = `${Math.max(2, Math.round(loud(peaks.local, here) * 34))}px`;
      down.style.height = `${Math.max(2, Math.round(loud(peaks.remote, remote) * 34))}px`;
      column.append(up, down);
      columns.push(column);
    }
    wave.replaceChildren(...columns, ghost, tip);
    wave.played(wave.at ?? 0);
  };
  // What was played, whole: called as the playhead moves.
  wave.played = (time) => {
    wave.at = time;
    for (const column of wave.querySelectorAll(".col")) column.classList.toggle("played", Number(column.dataset.at) < time);
  };
  wave.addEventListener("pointermove", (event) => {
    const box = wave.getBoundingClientRect();
    const x = Math.min(Math.max(0, event.clientX - box.left), box.width);
    tip.style.left = `${x}px`;
    ghost.style.left = `${x}px`;
    tip.textContent = clock((x / box.width) * total);
    tip.hidden = false;
    ghost.hidden = false;
  });
  wave.addEventListener("pointerleave", () => (tip.hidden = ghost.hidden = true));
  new ResizeObserver(() => requestAnimationFrame(draw)).observe(wave);
  return wave;
}

