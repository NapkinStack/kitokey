"use strict";
let words = null;
// The names the signed list gives its models, by their ids (D241): `modelSaid`'s.
let modelNames = {};

// What the last save on the settings' page could not do, for the page drawn after it.
let notSaved = null;

// The latest drawing asked for: one begun before it, its answers come later, draws nothing.
let drawing = 0;

// Settings' saves begun, and those not answered yet: Settings read while one was under way are older than it, and
// drawn they would show the choice before it — a card clicked there, already chosen, would change nothing. That
// save's own drawing follows; the older one draws nothing.
let settingsSaves = 0;
let settingsSaving = 0;
async function settingsSaved(call) {
  settingsSaves += 1;
  settingsSaving += 1;
  try {
    return await call();
  } finally {
    settingsSaving -= 1;
  }
}

// Under 840 px, one pane at a time (D61): the list's address is the list alone.
const narrow = matchMedia("(max-width: 839px)");
// Only the list's address shows another thing across the break (its pane beside it, D61): a meeting's
// page stays as it is, a panel open in it too, its choice and the focus (#777).
narrow.addEventListener("change", () => {
  if (location.hash === "" || location.hash === "#/") refresh();
});

// The address changed: what is shown acts as it stands, so it goes at once, as a page does when it
// navigates; the drawing fills it. Only a meeting's own address keeps it, reached from beside the
// list. Compared as written: an address that does not decode is another, its drawing's failure says so.
function leavePage() {
  const page = document.getElementById("meeting");
  document.getElementById("agree").replaceChildren();
  document.getElementById("free").replaceChildren();
  document.getElementById("settings").replaceChildren();
  document.getElementById("settings-link").setAttribute("aria-current", "false");
  if (location.hash === `#/meeting/${encodeURIComponent(page.dataset.name ?? "")}`) return;
  page.replaceChildren();
  if (shareSaid.get(page.dataset.name)?.read) shareSaid.delete(page.dataset.name);
  delete page.dataset.name;
  delete page.dataset.at;
  document.querySelector("#groups .session[aria-current]")?.removeAttribute("aria-current");
}
// A drawing that failed: said in the pane, at any width, with a way to try again.
let pageNotShown = false;
function notShown(said) {
  pageNotShown = said;
  document.getElementById("pane-again").hidden = !said;
}
// What the meeting's page was drawn from, to know whether it changed since.
let drawnMeeting = null;
// A page come after one left fades in once (D101's « arrives, rather than blinks »): its fade over, it has arrived,
// and a part shown again later — its banner, #page-said — appears as it is, never fading again from 0.4 (#1357).
for (const over of ["animationend", "animationcancel"])
  document.getElementById("meeting").addEventListener(over, (event) => {
    if (event.animationName === "page-arrives") event.currentTarget.classList.remove("arriving");
  });
// And the agreement's: drawn again only when that changed, never under the person choosing (#1420, D101).
let drawnAgreement = null;

// Every window's look (D98): the system's, or the one chosen whatever the system says.
function takeAppearance(appearance) {
  if (appearance === "light" || appearance === "dark") document.documentElement.dataset.theme = appearance;
  else delete document.documentElement.dataset.theme;
}

// Where the user is on a page (D101), as WAI-ARIA's practices keep it across a change: the control
// focused — or the one just changed, a click in WebKit focusing none —, the boxes holding it, how far
// the page is scrolled. The address it was read at: given back once that page is drawn again there,
// never on another page.
let drawnAddress = null;
let changedLast = null;
for (const type of ["change", "input"]) {
  document.addEventListener(type, (event) => {
    const changed = event.target;
    if (!(changed instanceof Element) || !changed.id || !changed.closest("#meeting, #settings")) return;
    changedLast = { id: changed.id, at: Date.now() };
    // Changed by a click WebKit gave no focus to — a box, a radio, a list —: the control acted on has it,
    // as a key would have given it, wherever the focus was — on nothing, or left on another control, which
    // a drawing would then give it back to (#944: the decider's #autostart). Never a field of text: its
    // change comes as it is left, the focus passing by the page on its way elsewhere (meeting_renamed,
    // « leaving the field keeps it »).
    const clicked = changed.matches("input[type=checkbox], input[type=radio], select");
    if (clicked && document.activeElement !== changed) changed.focus({ preventScroll: true });
  }, true);
}
// The places of the drawings under way: the user moving the focus meanwhile moves where each one gives it
// back (#906) — read when the drawing began, a place the user has since left is no place to return to.
const placesPending = new Set();
document.addEventListener("focusin", (event) => {
  if (placesPending.size === 0 || !(event.target instanceof Element) || !event.target.closest("#meeting, #settings")) return;
  for (const place of placesPending) Object.assign(place, placeOf());
}, true);
// A list's menu is a window of its own (GTK): opening it takes the window's focus away, closing it gives
// it back — no coming back to the window, nothing to draw anew. Drawn then, the list is replaced under the
// choice being made, before its change: the choice not yet saved lost, the focus with it (#944). The menu
// opening: the window's focus going while a list has the page's, or a moment after a list left it for nowhere.
let listLeft = 0;
let inMenu = false;
document.addEventListener("focusout", (event) => {
  if (event.relatedTarget === null && event.target instanceof HTMLSelectElement) listLeft = Date.now();
}, true);
window.addEventListener("blur", () => {
  inMenu = document.activeElement instanceof HTMLSelectElement || Date.now() - listLeft < 1000;
});
// WebKitGTK matches no `:focus-visible` on a radio reached by an arrow (#1313): the document is marked while its
// last input is a key, so that components.css rings a card whose radio has the focus; a pointer clears the mark.
addEventListener("keydown", () => document.documentElement.setAttribute("data-keys", ""), true);
addEventListener("pointerdown", () => document.documentElement.removeAttribute("data-keys"), true);
const FOCUSABLE = "button:not([disabled]), select:not([disabled]), input:not([disabled]), textarea:not([disabled]), a[href], summary, [tabindex]:not([tabindex='-1'])";
// Whether a control can take the focus: WebKitGTK gives one in a folded <details> a client rect, and its focus() does
// nothing; nor does that of one hidden with its room kept (`.announce.gone`).
const isShown = (one) => one?.checkVisibility({ visibilityProperty: true }) ?? false;
function placeOf() {
  const place = { address: drawnAddress === location.hash ? location.hash : null, y: scrollY, id: null, near: [], before: [] };
  const at = document.activeElement;
  const focused = at && at !== document.body && at.id && at.closest("#meeting, #settings") ? at : null;
  const changed = changedLast && Date.now() - changedLast.at < 5000 ? document.getElementById(changedLast.id) : null;
  const control = focused ?? changed;
  if (!control) return place;
  place.id = control.id;
  // Its boxes with an id, nearest first: where a control the change removed was. A tab's panel is a page of its own
  // (D123): its first control is no neighbour, the control before it is (« Garder … jours » gone, its list).
  for (let up = control.parentElement; up && up.id !== "meeting" && up.id !== "settings" && up.getAttribute("role") !== "tabpanel"; up = up.parentElement) {
    if (up.id) place.near.push(up.id);
  }
  // The controls with an id before it in the page, nearest first: where the focus goes when it is gone and no
  // box of its own is found (WAI-ARIA APG: content removed, the focus to its logical predecessor; #944).
  const page = control.closest("#meeting, #settings");
  const controls = page ? [...page.querySelectorAll(FOCUSABLE)].filter((one) => one.id && isShown(one)) : [];
  // By the page's order, not the list's: a control focusable by script alone — a fetch's progress (D165) — is in no list.
  place.before = controls.filter((one) => one !== control && one.compareDocumentPosition(control) & Node.DOCUMENT_POSITION_FOLLOWING)
    .slice(-3).reverse().map((one) => one.id);
  return place;
}
// Drawn again at the same address: the focus back on the same control — or, removed, on the first one
// in the nearest box left that holds one, else on the control before it —, the page where it was. A focus
// the user moved meanwhile stays.
function placeBack(place) {
  if (place.address === null || place.address !== location.hash) return;
  if (place.id !== null && (document.activeElement === null || document.activeElement === document.body)) {
    const same = document.getElementById(place.id);
    // Disabled, a control takes no focus: as good as gone.
    let target = isShown(same) && !same.disabled ? same : null;
    // The voices told again have no « Annuler »: the row that says them running, never another step's gesture (D263).
    if (!target && place.id === "step-again-voices") target = [document.getElementById("making")].find(isShown) ?? null;
    for (const id of place.near) {
      if (target) break;
      target = [...(document.getElementById(id)?.querySelectorAll(FOCUSABLE) ?? [])].find((control) => isShown(control)) ?? null;
    }
    // No box of its own holds one: the control before it in the page (« Garder … jours » gone, its list).
    target ??= place.before.map((id) => document.getElementById(id)).find((one) => isShown(one) && !one.disabled) ?? null;
    // None left to take it: the nearest box still there, focused itself — never the page's start.
    target ??= place.near.map((id) => document.getElementById(id)).find((box) => isShown(box)) ?? null;
    // A box — the one focused before, drawn anew, too — takes the focus by script alone.
    if (target && !target.matches(FOCUSABLE) && !target.hasAttribute("tabindex")) target.tabIndex = -1;
    target?.focus({ preventScroll: true });
  }
  if (Math.round(scrollY) !== Math.round(place.y)) window.scrollTo(0, place.y);
}

// The caret and the selection of the field typed in, one of `fields`, read just before the page is replaced: what gives
// them to the same field drawn again, its text put back with it (#1842, #1843).
function caretKept(fields) {
  const at = document.activeElement;
  if (!at?.matches(fields) || at.selectionStart === null) return () => {};
  const { id, selectionStart, selectionEnd } = at;
  return () => document.getElementById(id)?.setSelectionRange(selectionStart, selectionEnd);
}

// What is being chosen or typed on the page and not saved yet, which nothing drawn anew by itself may take away.
function choosing() {
  // The assistant: its answers are not drawn over.
  return !document.getElementById("welcome").hidden
    || [...document.querySelectorAll("#settings:not([hidden]) .fields input")].some((input) => input.value !== input.defaultValue)
    // The speakers being named (#1205).
    || document.getElementById("speakers-panel")
    // Or one line's speaker (D131).
    || document.getElementById("voice-panel");
}

// The signed list read again, with no gesture, as Settings open (D221): a newer one taken, Settings are
// drawn again with it; refused, it is said once — the shell answers `false` to a refusal already said
// (#826). Its answer late, once Settings are left, draws nothing; nor under a key or an address being typed:
// the newer list then shows at the next drawing.
async function listReadAgain() {
  listRefused = false;
  const taken = await window.__TAURI__.core.invoke("registry_refresh").catch(() => null);
  if (!location.hash.startsWith("#/settings")) return;
  if (taken === null) {
    listRefused = true;
    const said = document.getElementById("offered-refreshed");
    if (said) said.textContent = words.offered_refresh_failed;
  }
  else if (taken && !choosing()) refresh();
}

// `again`: the list's address drawn once more after a page gone — never more than once.
// Whoever asked: a drawing still the current one that fails says so; one superseded answers for
// nothing. The failure goes on to `page_failed`, with its stack.
async function refresh(again = false) {
  const mine = ++drawing;
  const place = placeOf();
  placesPending.add(place);
  try {
    const drawn = await draw(mine, again);
    // Followed no more: the focus `placeBack` gives is its own, never a move of the user's.
    placesPending.delete(place);
    if (mine === drawing) {
      placeBack(place);
      drawnAddress = location.hash;
      trashedFocused();
      cancelledFocused();
      backFocused();
      afterFocused();
      redoArrived();
    }
    return drawn;
  } catch (why) {
    if (mine === drawing) {
      // Nothing left to stop it with.
      if (document.getElementById("meeting").childElementCount === 0) {
        player?.stop();
        player = null;
      }
      if (words) {
        paneSays(words.page_not_shown);
        document.getElementById("pane-again").textContent = words.try_again;
        notShown(true);
      }
    }
    throw why;
  } finally {
    placesPending.delete(place);
  }
}

// The press under way, over once its click is given: what is under it is never replaced meanwhile, or WebKitGTK gives no
// click. Over too when the window is left: a list's menu keeps the release to itself.
let pressing = null;
addEventListener("pointerdown", (event) => {
  if (event.button !== 0 || pressing) return;
  const over = new AbortController();
  pressing = new Promise((done) => {
    // The click comes after the release, in the same task: judged in the next one.
    const ended = (event) => {
      // `blur` on its way to a field is that field's: the press itself takes its focus away.
      if (event.type === "blur" && event.target !== window) return;
      over.abort();
      setTimeout(() => (pressing = null, done()));
    };
    for (const type of ["pointerup", "pointercancel", "blur"]) addEventListener(type, ended, { capture: true, signal: over.signal });
  });
}, true);
// What a drawing waits for: the press under way, then a menu of the page left open, whenever it was — drawn anew, the
// page would close it —, then the press that closed it.
async function pressed() {
  while (true) {
    if (pressing) await pressing;
    const menu = document.querySelector("#meeting .menu:not([hidden])");
    if (!menu) return;
    await new Promise((done) => {
      const watch = new MutationObserver(() => {
        if (menu.isConnected && !menu.hidden) return;
        watch.disconnect();
        done();
      });
      watch.observe(document.getElementById("meeting"), { subtree: true, childList: true, attributes: true, attributeFilter: ["hidden"] });
    });
  }
}

// When the reading of the meeting to draw was asked: what is typed later is newer than what it says (#1842).
let meetingRead = 0;
async function draw(mine, again) {
  // The small window is its own: it draws its view once, and asks for nothing else.
  if (location.hash === "#/small") {
    if (!document.body.classList.contains("small-window")) {
      const listing = await window.__TAURI__.core.invoke("listed");
      words = listing.words;
      takeAppearance(listing.appearance);
      document.documentElement.lang = words.locale;
      document.getElementById("small").hidden = false;
      document.getElementById("frame").hidden = true;
      showSmall(words);
    }
    return;
  }
  // What the last save could not do is said until the next save, or until Settings is left (#655):
  // dropped as soon as another page is asked, before anything is awaited — a drawing the next one
  // overtakes stops at its first answer, and would leave it to be said again.
  if (!/^#\/settings(\/[a-z]+)?$/.test(location.hash)) notSaved = null;
  // The agreement left, by the same rule: come back to, it is a new arrival, drawn anew (#1420).
  if (!/^#\/agree\//.test(location.hash)) drawnAgreement = null;
  // A refused language is said until its meeting's own page is left (#841): dropped by the same rule, before anything
  // is awaited, or a drawing overtaken there would leave it said on the page come back to (#1306).
  const pageAsked = location.hash.match(/^#\/meeting\/(.+)$/);
  if (languageRefused && !(pageAsked && decodeURIComponent(pageAsked[1]) === languageRefused.name)) languageRefused = null;
  const listing = await window.__TAURI__.core.invoke("listed");
  await pressed();
  if (mine !== drawing) return;
  words = listing.words;
  modelNames = listing.model_names;
  takeAppearance(listing.appearance);
  show(listing);
  const wanted = location.hash.match(/^#\/meeting\/(.+)$/);
  // The list's address: the pane shows the last meeting beside it (D61); under 840 px, the list alone.
  const listed = location.hash === "" || location.hash === "#/";
  document.body.dataset.at = listed ? "list" : "page";
  const beside = listed && !narrow.matches && listing.sessions.length > 0;
  const name = wanted ? decodeURIComponent(wanted[1]) : beside ? nameOf(listing.sessions[0]) : null;
  // Its page opened: the bar no longer says the meeting last stopped (D92).
  if (wanted && !document.hidden) window.__TAURI__.core.invoke("meeting_seen", { name }).catch(() => {});
  // Another meeting shown, or none: its models are read again when it is (D93).
  if (pageOffered && pageOffered.name !== name) pageOffered = null;
  // Another page, or another meeting: what was played stops — and the list alone under 840 px.
  if (player && player.name !== name) {
    player.stop();
    player = null;
  }
  const settings = /^#\/settings(\/[a-z]+)?$/.test(location.hash);
  // The first run's assistant, alone in the window: no header, no other page (D58).
  // Before it, once, what the Mac's trial is and what Kitokey costs (D139): whatever the address, which it leaves as it is.
  const offering = listing.offered;
  const welcoming = offering || /^#\/welcome(\/again)?$/.test(location.hash);
  const gallery = document.getElementById("gallery");
  gallery.hidden = location.hash !== "#/gallery";
  if (!gallery.hidden) {
    document.getElementById("frame").hidden = true;
    document.getElementById("welcome").hidden = true;
    if (gallery.dataset.shown !== words.gallery_title) showGallery(words);
    gallery.dataset.shown = words.gallery_title;
    return;
  }
  gallery.replaceChildren();
  delete gallery.dataset.shown;
  document.getElementById("frame").hidden = welcoming;
  const welcome = document.getElementById("welcome");
  welcome.hidden = !welcoming;
  if (welcoming) {
    for (const other of ["meeting", "settings", "agree", "free"]) document.getElementById(other).hidden = true;
    // Drawn once while it is shown: the page read again meanwhile — a model come, a fetch ended —
    // never takes the answers from under the user.
    const shown = offering ? "offer" : location.hash;
    if (welcome.dataset.shown === shown) return;
    welcome.dataset.shown = shown;
    offerDrawn = offering;
    if (offering) return showOffer(words);
    // The first start's screens, and Settings' « Run setup again » (D227, ui/first-run.js).
    return showFirstRun(words);
  }
  welcome.replaceChildren();
  delete welcome.dataset.shown;
  offerDrawn = false;
  const freeing = location.hash === "#/free";
  document.getElementById("free").hidden = !freeing;
  if (freeing) {
    const busy = await window.__TAURI__.core.invoke("busy_meetings");
    if (mine !== drawing) return;
    showFree(listing, busy, words);
  }
  else document.getElementById("free").replaceChildren();
  const agreeing = location.hash.match(/^#\/agree\/(.+)$/);
  let agreement = null;
  if (agreeing) {
    try {
      agreement = await window.__TAURI__.core.invoke("agreement_shown", { name: decodeURIComponent(agreeing[1]) });
    } catch (why) {
      // Said in the pane: the list drawn again keeps it, until the next address.
      const said = document.getElementById("pane-said");
      said.textContent = fill(words.agreement_refused, why);
      said.hidden = false;
      // No hashchange follows a replaced address: the list's address is drawn here (D61).
      history.replaceState(null, "", "#/");
      if (!again) return refresh(true);
    }
  }
  let opened = null;
  let seen = makings;
  // Numbered as readMakings' readings are: the snapshot is kept only if no later reading answered
  // meanwhile — never the making drawn back over the stop that followed it (D92).
  let asked = makingsAsked;
  // Settings too: their models' states are drawn with the page, not at the next reading (D37).
  if (name || settings) {
    // What is being made, read before the meeting: the counts its page keeps are never ahead of
    // what it shows, never behind what was made before it was read — drawn again only for what
    // was made since.
    asked = ++makingsAsked;
    seen = await window.__TAURI__.core.invoke("makings").catch(() => makings);
  }
  if (name) {
    // The formats its minutes may name, read beside it (D158): their line drawn with the page.
    const formats = window.__TAURI__.core.invoke("formats_offered").catch(() => null);
    // A meeting no longer there, or a name that is none, goes back to the list.
    try {
      meetingRead = performance.now();
      opened = await window.__TAURI__.core.invoke("opened", { name });
      formatsRead = await formats;
    } catch (why) {
      // A reading since then answers for its own address.
      if (mine !== drawing) return;
      // Gone while it played: it stops with its page.
      player?.stop();
      player = null;
      history.replaceState(null, "", "#/");
      // No hashchange follows a replaced address: said now, a name refused on that page first.
      paneSays(nameRefused ?? fill(words.meeting_not_opened, why));
      nameRefused = null;
      if (!again) return refresh(true);
    }
  }
  await pressed();
  if (mine !== drawing) return;
  if (pageNotShown) document.getElementById("pane-said").hidden = true;
  notShown(false);
  // The settings unreadable, the folder listed is not the user's: said, never « no meeting » (#770).
  document.getElementById("empty").hidden = !listed || listing.sessions.length > 0 || listing.settings_unread;
  paintLead();
  // Put in its live region when it comes, taken out when it goes — never drawn again meanwhile, which
  // a screen reader would say again at each listing.
  // Its sentence what is true: the defaults listed, or the last settings read held (#770).
  const live = document.getElementById("settings-banner-live");
  // Hidden on Réglages, never emptied: a live region says a change of its words, not of its
  // visibility (WAI-ARIA) — back on the list, the same banner, not said again.
  live.hidden = settings;
  const sentence = !listing.settings_unread ? null : listing.settings_kept ? words.settings_banner_kept : words.settings_banner;
  if (sentence !== (document.getElementById("settings-banner-said")?.textContent ?? null)) {
    const banner = element("div", "banner");
    banner.id = "settings-banner";
    const said = element("p", "", sentence);
    said.id = "settings-banner-said";
    const link = element("a", "button ghost", words.settings);
    link.id = "settings-banner-link";
    link.href = "#/settings";
    banner.append(said, link);
    live.replaceChildren(...(sentence ? [banner] : []));
  }
  // No meeting yet: under 840 px, the sidebar and what to do, one under the other.
  document.body.classList.toggle("no-meeting", listing.sessions.length === 0);
  document.getElementById("agree").hidden = agreement === null;
  // Shown or emptied: never a question left hidden under another page.
  if (agreement) {
    const asked = decodeURIComponent(agreeing[1]);
    const session = listing.sessions.find((session) => nameOf(session) === asked);
    // The same question read again, unchanged: the page left as the person has it — its local choice opened, the
    // model picked, « remember » ticked, the focus where it is —, never drawn anew with the focus on « Envoyer ».
    const fresh = JSON.stringify([asked, agreement, session?.title ?? null, document.documentElement.lang]);
    if (fresh !== drawnAgreement || document.getElementById("agree").childElementCount === 0) {
      showAgreement(asked, agreement, words, session);
      drawnAgreement = fresh;
    }
  }
  else {
    document.getElementById("agree").replaceChildren();
    drawnAgreement = null;
  }
  document.getElementById("meeting").hidden = opened === null;
  // Not shown, not kept: a page hidden under another is never found in its place.
  if (opened === null) {
    document.getElementById("meeting").replaceChildren();
    delete document.getElementById("meeting").dataset.name;
  }
  document.getElementById("settings").hidden = !settings;
  document.getElementById("settings-link").setAttribute("aria-current", settings ? "page" : "false");
  // The meeting shown, marked in the list.
  const shownAt = opened ? `#/meeting/${encodeURIComponent(name)}` : null;
  for (const link of document.querySelectorAll("#groups .session")) {
    if (link.getAttribute("href") === shownAt) link.setAttribute("aria-current", "page");
    else link.removeAttribute("aria-current");
  }
  rowStop();
  // Drawn with what was read before it, never with a newer reading taken meanwhile.
  // The meeting shown beside the list, then reached at its own address — its row clicked, or
  // the small window's *Lire* —, read again and unchanged: the same page, not drawn again under
  // the user (D61). Anything changed meanwhile, or any other reading, draws it anew.
  const page = document.getElementById("meeting");
  const address = listed ? "#/" : location.hash;
  const fresh = opened ? JSON.stringify(opened) : null;
  const kept = opened && page.dataset.name === name && page.dataset.at === "#/" && address !== "#/" && fresh === drawnMeeting;
  if (opened && !kept) {
    page.classList.toggle("arriving", page.childElementCount === 0);
    if (asked === makingsAsked) makings = seen;
    showMeeting(opened, words);
    drawnMeeting = fresh;
  }
  // Kept as it was drawn, a result's cue is still owed: its focus, its tab, its line (#1400). Its row was not left (D263).
  else if (kept) {
    rowLeft = false;
    cued(page, name);
  }
  if (opened) page.dataset.at = address;
  else delete page.dataset.at;
  paintMakings();
  if (settings) {
    // The engines Settings offer (D122), as Refaire's dialog reads them; not read, no cards, the setup unfolded.
    const saves = settingsSaves;
    const saving = settingsSaving;
    const [shown, minutes, offered] = await Promise.all([
      window.__TAURI__.core.invoke("settings_shown"),
      window.__TAURI__.core.invoke("minutes_shown"),
      window.__TAURI__.core.invoke("models_offered", { name: null }).catch(() => null),
    ]);
    await pressed();
    if (mine !== drawing) return;
    if (asked === makingsAsked) makings = seen;
    // Read while a save was under way, or before one began: that save's own drawing shows what it saved.
    if (saving > 0 || settingsSaving > 0 || saves !== settingsSaves) return;
    showSettings(shown, minutes, words, offered);
  }
}

document.getElementById("small-link").addEventListener("click", () => window.__TAURI__.core.invoke("small_window"));
document.getElementById("find").addEventListener("input", sought);
// The meetings' texts read and kept before a word is typed (D127 b): the first word finds them read. Nothing waits on it.
const warmSearch = () => window.__TAURI__.core.invoke("search_warmed").catch(() => {});
document.getElementById("find").addEventListener("focus", warmSearch);
// The sidebar folded, or brought back (D61): kept in the settings; the focus follows a button gone.
async function fold(folded) {
  document.body.classList.toggle("folded", folded);
  const gone = document.getElementById(folded ? "sidebar" : "unfold");
  if (gone.contains(document.activeElement)) document.getElementById(folded ? "unfold" : "fold").focus();
  // Not kept: said; the sidebar stays as asked until the next start.
  const said = document.getElementById("pane-said");
  try {
    await window.__TAURI__.core.invoke("settings_saved", { change: { folded } });
    said.hidden = true;
  } catch (why) {
    said.textContent = fill(words.fold_not_kept, why);
    said.hidden = false;
  }
}
document.getElementById("fold").addEventListener("click", () => fold(true));
document.getElementById("unfold").addEventListener("click", () => fold(false));
