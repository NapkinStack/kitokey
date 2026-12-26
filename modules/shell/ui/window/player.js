"use strict";
// The meeting being listened to (D26): kept while its page is drawn again, so that a window
// coming forward never stops what plays. Stopped when another page is shown.
let player = null;

// Plays a meeting from the loopback server: its tracks as one sound, each where the session's
// clock puts it (ADR-0009). One media element, so the page keeps no clock of its own: its time
// is the session's.
function listen(name, url) {
  if (player?.name === name) return player;
  player?.stop();
  const audio = new Audio(url);
  audio.preload = "metadata";
  audio.className = "track";
  const shown = { name, audio, listeners: new Set(), failures: new Set(), ticking: 0 };
  const tell = () => {
    for (const listener of shown.listeners) listener(audio.currentTime);
  };
  const failed = (error) => {
    // A play cut short by a pause is no failure.
    if (error?.name === "AbortError") return;
    clearInterval(shown.ticking);
    audio.pause();
    for (const failure of shown.failures) failure();
  };
  shown.time = () => audio.currentTime;
  shown.playing = () => !audio.paused;
  // After a failure, the sound is asked for again before it is played; ended, too: taken back to its start, WebKitGTK may
  // wait for good for what it had read, « playing » and its time still (e2e 52012267475; 35 in 1735, none once loaded again).
  shown.play = () => {
    if (audio.error || (audio.ended && !window.__old)) audio.load();
    return audio.play().catch(failed);
  };
  shown.pause = () => audio.pause();
  // Never at its very end, where WebKitGTK's player stops answering: a tenth of a second before.
  // A seek asked while another is still going on is kept and made once that one ends: WebKitGTK's
  // player drops it otherwise, and the slider stays where it was (#369).
  shown.wanted = null;
  shown.seek = (at) => {
    shown.wanted = Math.max(0, Math.min(at, (audio.duration || at + 1) - 0.1));
    if (!audio.seeking) audio.currentTime = shown.wanted;
    tell();
  };
  audio.addEventListener("seeked", () => {
    if (shown.wanted !== null && Math.abs(audio.currentTime - shown.wanted) > 0.05) audio.currentTime = shown.wanted;
    else shown.wanted = null;
    tell();
  });
  // The same after any other seek: said « stalled » and its time still, it is loaded again and goes on from where it was.
  audio.addEventListener("stalled", () => {
    if (window.__old) return;
    window.__again = (window.__again ?? 0) + 1;
    const at = audio.currentTime;
    setTimeout(() => {
      if (audio.paused || audio.seeking || audio.error || audio.currentTime !== at) return;
      audio.addEventListener("loadedmetadata", () => at > 0 && shown.seek(at), { once: true });
      audio.load();
      audio.play().catch(failed);
    }, 300);
  });
  shown.stop = () => {
    clearInterval(shown.ticking);
    audio.pause();
    audio.remove();
  };
  // The playhead and the line said, ten times a second while it plays; once more at each change.
  // A failure is read at each tick too: WebKitGTK sets a network error on a range refused
  // without the event, and its player waits for good.
  audio.addEventListener("play", () => {
    clearInterval(shown.ticking);
    shown.ticking = setInterval(() => (audio.error ? failed(audio.error) : tell()), 100);
    tell();
  });
  for (const changed of ["pause", "ended", "seeked", "loadedmetadata"]) {
    audio.addEventListener(changed, () => {
      if (changed !== "seeked" && changed !== "loadedmetadata") clearInterval(shown.ticking);
      tell();
    });
  }
  audio.addEventListener("error", failed);
  // Kept in the page, never shown: the browser plays an element it holds.
  document.body.append(audio);
  player = shown;
  return shown;
}

// The player of a meeting's page: Écouter / Pause, where the playback is, and the drawing of who
// spoke as its control — a click, or the arrows on it, put the playback there (D26).
// Its speeds (D257), a radio each, as a player's menu keeps one: applied at once, and kept for the next meeting.
let speedChosen = null;

function speedPick(audio, speeds, kept, words) {
  const group = element("div", "seg speeds");
  group.setAttribute("role", "radiogroup");
  group.setAttribute("aria-label", words.speed);
  // What loads the sound again takes `playbackRate` back to the default one: both say it.
  const plays = (speed) => (audio.defaultPlaybackRate = audio.playbackRate = speed);
  const said = new Intl.NumberFormat(words.locale);
  for (const speed of speeds) {
    const label = element("label");
    const radio = element("input");
    Object.assign(radio, { type: "radio", name: "speed", value: String(speed), id: `speed-${speed * 10}`, checked: speed === (speedChosen ?? kept) });
    radio.addEventListener("change", () => {
      speedChosen = speed;
      plays(speed);
      window.__TAURI__.core.invoke("settings_saved", { change: { speed } }).catch(() => {});
    });
    label.append(radio, element("span", "", fill(words.speed_times, said.format(speed))));
    group.append(label);
  }
  plays(speedChosen ?? kept);
  return group;
}

function playerBar(session, listened, total, words, drawing, { speed, speeds }, kept = [false, false]) {
  if (!listened) {
    // Its audio freed while it played: nothing plays on.
    if (player?.name === nameOf(session)) {
      player.stop();
      player = null;
    }
    // Being recorded, no track written yet: nothing to say, and nothing deleted (#1054).
    if (session.audio === 0 && session.state === "recording") return "";
    // Freed, said so; there and not playable, said so too — never one for the other.
    // Freed, it names only what the meeting still holds — its transcript, its summary, both —, and with neither
    // promises nothing (D217, #1229).
    const [script, summary] = kept;
    const left = script && summary ? 2 : summary ? 1 : script ? 0 : -1;
    const gone = left < 0 ? words.no_player : `${words.no_player} ${words.no_player_kept[left]}`;
    const freed = element("p", "note", session.audio > 0 ? words.not_playable : gone);
    freed.id = "no-player";
    return freed;
  }
  const shown = listen(nameOf(session), listened);
  const bar = element("div", "player");
  // An icon button of the design system's (D155, the design audit's F4): its width the same playing or not, its
  // name said by aria-label and by its tooltip, as a player's play button is (Spotify, YouTube).
  const toggle = element("button", "button secondary icon", "");
  toggle.type = "button";
  toggle.id = "play";
  // Its name in the design system's tooltip, said anew as it plays or pauses (D144 3).
  const toggleHeld = tipped(toggle, words.play);
  const toggleTip = toggleHeld.querySelector(":scope > .tooltip");
  const at = element("span", "at", "");
  at.id = "played";
  // A track the window could not play, said where a screen reader hears it.
  const says = element("p", "note", "");
  says.id = "not-played";
  says.setAttribute("role", "status");
  const head = element("span", "playhead");
  drawing.append(head);
  drawing.tabIndex = 0;
  drawing.setAttribute("role", "slider");
  drawing.setAttribute("aria-label", words.playback);
  drawing.setAttribute("aria-valuemin", "0");
  // The slider runs to the sound's end, once known: it may outlast the session's recorded length.
  const span = () => Math.max(total, shown.audio.duration || 0);
  const paint = (time) => {
    // Written only when it changes: playing, this runs ten times a second, and a press on words
    // written again under the pointer is no click in WebKitGTK.
    const said = shown.playing() ? words.pause : words.play;
    if (toggle.getAttribute("aria-label") !== said) {
      toggle.setAttribute("aria-label", said);
      toggleTip.firstChild.textContent = said;
      toggle.replaceChildren(icon(shown.playing() ? "pause" : "play"));
    }
    at.textContent = `${playClock(time)} / ${playClock(span())}`;
    head.style.left = `${Math.min(100, (time / total) * 100)}%`;
    drawing.querySelector(".wave")?.played(time);
    drawing.setAttribute("aria-valuemax", String(Number(span().toFixed(1))));
    drawing.setAttribute("aria-valuenow", String(Number(time.toFixed(1))));
    drawing.setAttribute("aria-valuetext", `${clock(time)} / ${clock(span())}`);
  };
  shown.listeners.clear();
  shown.listeners.add(paint);
  shown.failures.clear();
  shown.failures.add(() => (says.textContent = words.not_played));
  toggle.addEventListener("click", () => {
    if (shown.playing()) return shown.pause();
    says.textContent = "";
    shown.play();
  });
  const pointed = (event) => {
    const box = drawing.getBoundingClientRect();
    shown.seek((Math.min(Math.max(0, event.clientX - box.left), box.width) / box.width) * total);
  };
  drawing.addEventListener("click", pointed);
  // Dragged, the playhead follows the pointer (D164), as a media player's bar: captured, so that it keeps following
  // once the pointer leaves the drawing, as a range input's thumb (ines F4, #1584).
  drawing.addEventListener("pointerdown", (event) => {
    if (event.button === 0) drawing.setPointerCapture(event.pointerId);
  });
  drawing.addEventListener("pointermove", (event) => {
    if (event.buttons & 1) pointed(event);
  });
  // A slider's keys: five seconds back or on, the start, the end.
  drawing.addEventListener("keydown", (event) => {
    // From where the last key asked, not from where the player still is.
    const at = shown.wanted ?? shown.time();
    // With Shift, 30 s, as PageUp and PageDown (D164).
    const step = event.shiftKey ? 30 : 5;
    const to = { ArrowLeft: at - step, ArrowDown: at - step, ArrowRight: at + step, ArrowUp: at + step, PageDown: at - 30, PageUp: at + 30, Home: 0, End: span() }[
      event.key
    ];
    if (to === undefined) return;
    event.preventDefault();
    shown.seek(to);
  });
  paint(shown.time());
  bar.append(toggleHeld, at, says, speedPick(shown.audio, speeds, speed, words));
  return bar;
}

// The space bar plays and pauses the meeting shown, wherever the focus is but in a field or on
// a control of its own; held down, it does not toggle again and again.
document.addEventListener("keydown", (event) => {
  if (event.key !== " " || !player || document.getElementById("meeting")?.hidden) return;
  if (event.target.closest("input, textarea, select, button, a, [role=button]")) return;
  event.preventDefault();
  if (event.repeat) return;
  player.playing() ? player.pause() : player.play();
});

// Ctrl + and Ctrl − zoom the full window by 20 %, Ctrl 0 brings it back (D146, WCAG 2.2
// SC 1.4.4), ⌘ on macOS: what browsers do, whatever the keyboard. Tauri's own script asks for the key « 0 », which a
// French AZERTY keyboard's 0 key never says unshifted (« à »): the 0 key is taken by its place, Digit0, as browsers
// do; « + », « = » and « − » by the character, which sits elsewhere on AZERTY (« − » is its 6 key). Never with Alt:
// Windows says AltGr as Ctrl and Alt, and AltGr with the 0 key types « @ » on AZERTY. On the window, before any
// field's own keys, as a browser's zoom is. The bar never zooms.
// D175: the zoom left is kept, and opened again over GNOME's text scale, which Ctrl 0 comes back to — as Firefox
// and GNOME Web keep a site's zoom over the system's text size. Not kept: the zoom still holds until the next start.
let zoomKept = 1;
let textScale = 1;
let zoomTaken = false;
const zoomApply = () => window.__TAURI__.webview.getCurrentWebview().setZoom(Math.round(textScale * zoomKept * 100) / 100);
const zoomBy = (event, change) => {
  event.preventDefault();
  zoomKept = change === 0 ? 1 : Math.min(10, Math.max(0.2, Math.round((zoomKept + change) * 10) / 10));
  zoomApply();
  window.__TAURI__.core.invoke("settings_saved", { change: { zoom: zoomKept } }).catch(() => {});
};
const zoomed = () => window.__TAURI__.webview.getCurrentWebview().label === "main";
window.addEventListener("keydown", (event) => {
  if (!(/Mac/.test(navigator.platform) ? event.metaKey : event.ctrlKey) || event.altKey || !zoomed()) return;
  if (event.key === "0" || event.code === "Digit0" || event.code === "Numpad0") zoomBy(event, 0);
  else if (event.key === "+" || event.key === "=" || event.code === "NumpadAdd") zoomBy(event, 0.2);
  else if (event.key === "-" || event.code === "NumpadSubtract") zoomBy(event, -0.2);
}, true);

