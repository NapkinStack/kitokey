"use strict";
// Freeing space (D11's third board): the audio alone or the whole meeting, the heaviest first,
// what is freed said before; everything to the system's trash, on the user's word.
function showFree(listing, busy, words) {
  const page = document.getElementById("free");
  let whole = page.dataset.whole === "true";
  const ticked = new Set(JSON.parse(page.dataset.ticked || "[]"));
  const draw = () => {
    page.dataset.whole = String(whole);
    page.dataset.ticked = JSON.stringify([...ticked]);
    const weight = (s) => (whole ? s.audio + s.text : s.audio);
    const free = listing.sessions.filter((s) => weight(s) > 0 && !busy.includes(nameOf(s)));
    const kept = listing.sessions.filter((s) => busy.includes(nameOf(s)));
    free.sort((a, b) => weight(b) - weight(a));
    for (const name of [...ticked]) if (!free.some((s) => nameOf(s) === name)) ticked.delete(name);
    // As the board heads it: the way back, and the page's name.
    const top = element("div", "page-top");
    top.append(element("h1", "", words.free));
    const parts = [top, element("p", "eyebrow", words.free_what)];
    const ways = element("div", "ways");
    ways.setAttribute("role", "radiogroup");
    for (const [value, said] of [[false, words.free_audio], [true, words.free_whole]]) {
      const one = choice("free-what", String(value), said, whole === value, false);
      one.querySelector("input").addEventListener("change", () => {
        whole = value;
        draw();
      });
      ways.append(one);
    }
    parts.push(ways);
    const head = element("div", "row");
    const older = element("button", "button secondary", words.free_older);
    older.type = "button";
    older.id = "free-older";
    older.addEventListener("click", () => {
      const month = Date.now() / 1000 - 30 * 86400;
      for (const s of free) if (s.instant !== null && s.instant < month) ticked.add(nameOf(s));
      draw();
    });
    head.append(element("p", "eyebrow", words.free_heaviest), older);
    parts.push(head);
    const list = element("ol", "free-list");
    for (const s of free) {
      const item = element("li");
      const row = element("label", "card freeable");
      const box = element("input");
      box.type = "checkbox";
      box.name = "freeable";
      box.value = nameOf(s);
      box.checked = ticked.has(nameOf(s));
      box.addEventListener("change", () => {
        if (box.checked) ticked.add(nameOf(s));
        else ticked.delete(nameOf(s));
        draw();
      });
      const said = element("span", "said");
      // Named (D70): the date stays beside the length, what tells two of one name apart.
      const lasted = s.seconds !== null ? length(s.seconds) : "";
      said.append(element("span", "name", s.title ?? heading(s, words)), element("span", "length", s.title ? `${heading(s, words)} · ${lasted}` : lasted));
      row.append(box, said, element("span", "weighs", size(weight(s), words)));
      item.append(row);
      list.append(item);
    }
    for (const s of kept) {
      const item = element("li");
      const row = element("div", "card freeable busy");
      const said = element("span", "said");
      said.append(element("span", "name", s.title ?? heading(s, words)), element("span", "length", s.title ? `${heading(s, words)} · ${words.free_busy}` : words.free_busy));
      row.append(said);
      item.append(row);
      list.append(item);
    }
    parts.push(list);
    const chosen = free.filter((s) => ticked.has(nameOf(s)));
    const freed = chosen.reduce((sum, s) => sum + weight(s), 0);
    const total = element("section", "card free-total");
    const sum = element("div", "said");
    const named = element("div", "total");
    named.append(element("strong", "", size(freed, words)), element("span", "", chosen.length === 1 ? words.free_one : fill(words.free_total, chosen.length)));
    sum.append(named, element("p", "says", words.free_note));
    if (!whole) sum.append(element("p", "says", words.free_audio_note));
    const go = element("button", "button secondary", whole ? words.free_do_whole : words.free_do_audio);
    go.type = "button";
    go.id = "free-do";
    go.disabled = chosen.length === 0;
    const said = element("p", "note");
    said.id = "free-said";
    said.setAttribute("aria-live", "polite");
    go.addEventListener("click", async () => {
      go.disabled = true;
      try {
        await window.__TAURI__.core.invoke("freed", { names: chosen.map(nameOf), whole });
        ticked.clear();
        page.dataset.ticked = "[]";
        page.dataset.said = words.free_done;
      } catch (why) {
        page.dataset.said = fill(words.not_saved, why);
      }
      await refresh();
    });
    total.append(sum, go);
    said.textContent = page.dataset.said ?? "";
    delete page.dataset.said;
    parts.push(total, said);
    // Each gesture draws the page again: the focus goes back where the keyboard left it.
    const focused = page.contains(document.activeElement) ? document.activeElement : null;
    const refocus = focused && (focused.id ? `#${CSS.escape(focused.id)}` : focused.name ? `input[name="${CSS.escape(focused.name)}"][value="${CSS.escape(focused.value)}"]` : null);
    page.replaceChildren(...parts);
    if (refocus) page.querySelector(refocus)?.focus();
  };
  draw();
}

