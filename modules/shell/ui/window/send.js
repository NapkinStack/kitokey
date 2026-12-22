"use strict";
// A meeting's summary sent to a destination the user set up (D110, PDR-0007), on their gesture each time:
// « Envoyer… » among the summary's actions only when it may be — a summary, a destination, not confidential —;
// its panel, each destination by its name; before a destination's first send, what leaves and where, its
// name and never its address; the outcome said in place, with what to do; each send listed under it. A send
// that failed is said again from the record whenever the page is drawn — « perhaps arrived » most of all, read
// on coming back from the channel —, as long as that destination is not sent to again. A confidential meeting's
// send is asked once more every time, in one sentence, the focus on « Annuler » (D119, PDR-0007 §4 amended).
function sendPart(card, top, actions, session, words) {
  const name = nameOf(session);
  const said = element("p", "says send-said");
  said.id = "send-said";
  said.setAttribute("role", "status");
  const failed = element("div", "says send-last");
  failed.id = "send-last";
  const sends = element("ul", "sends");
  sends.id = "sends";
  top.after(said, failed, sends);
  const when = (at) => new Date(at).toLocaleString(document.documentElement.lang || undefined, { dateStyle: "medium", timeStyle: "short" });
  const listSends = (shown) => sends.replaceChildren(...shown.sends.map((sent) => element("li", "", fill(words.send_listed, sent.destination, when(sent.at)))));
  const outcome = (result, destination) => {
    if (result.outcome === "sent") {
      const at = new Date().toLocaleTimeString(document.documentElement.lang || undefined, { hour: "2-digit", minute: "2-digit" });
      return fill(words.send_done, destination, at);
    }
    const by = {
      "address.refused": fill(words.send_address_refused, destination),
      "meeting.unreadable": words.send_unreadable,
      "meeting.confidential": words.send_confidential,
      "meeting.no_summary": words.send_no_summary,
      "summary.too_large": fill(words.send_too_large, destination),
      "network.unreachable": words.send_offline,
      "destination.silent": fill(words.send_silent, destination),
      "destination.gone": fill(words.send_gone, destination),
      "destination.busy": result.retry_after ? fill(words.send_busy, destination, result.retry_after) : fill(words.send_busy_later, destination),
      "destination.refused": fill(words.send_refused, destination),
      "destination.failed": fill(words.send_failed, destination),
    };
    return by[result.code] ?? words.send_not_sent;
  };
  // Each destination's last send for this meeting, when it failed; the one just said in place, not twice.
  const sayFailed = (shown, but) =>
    failed.replaceChildren(
      ...shown.last.filter((sent) => sent.outcome !== "sent" && sent.destination !== but).map((sent) => element("p", "", outcome(sent, sent.destination))),
    );
  (async () => {
    const shown = await window.__TAURI__.core.invoke("sending_of", { name }).catch(() => null);
    if (!shown) return;
    listSends(shown);
    sayFailed(shown);
    // No channel set up (D121): « Partager »'s send becomes « Ajouter un canal ».
    shareAddsChannel = shown.destinations.length === 0;
    if (shareAddsChannel) {
      const item = document.getElementById("share-send");
      // Its « + » before its words, as v5 draws it (l. 728).
      if (item) item.replaceChildren(icon("plus"), element("span", "", words.channel_add));
    }
    if (!shown.offered) return;
    let offered = shown.destinations;
    let secret = shown.confidential;
    // One destination: named where « Envoyer… » is read, its tooltip and name (#1239); several, the panel names them.
    const sendName = () => (offered.length === 1 ? `${fill(words.send_to, offered[0].name)}…` : words.send_open);
    const open = iconButton("send", sendName(), "send-open");
    open.setAttribute("aria-expanded", "false");
    open.setAttribute("aria-controls", "send-panel");
    actions.prepend(tipped(open, sendName()));
    const close = () => {
      document.getElementById("send-panel")?.remove();
      open.setAttribute("aria-expanded", "false");
      open.focus();
    };
    const send = async (destination, confirmed = false) => {
      document.getElementById("send-panel")?.remove();
      open.setAttribute("aria-expanded", "false");
      open.disabled = true;
      said.classList.remove("unseen");
      said.textContent = fill(words.send_sending, destination);
      const before = sends.childElementCount;
      try {
        const result = await window.__TAURI__.core.invoke("summary_sent", { name, destination, confirmed });
        said.textContent = outcome(result, destination);
        offered = result.sending.destinations;
        open.setAttribute("aria-label", sendName());
        document.getElementById("send-open-tip").textContent = sendName();
        secret = result.sending.confidential;
        if (confidentialShown?.name === name) confidentialShown.paint(result.confidential);
        listSends(result.sending);
        // Sent and listed: its line under the summary says it, and the notice is told to a screen reader only (#1252) —
        // never the same send twice in a row. Sent but not recorded (its record unwritable): the notice stays shown.
        said.classList.toggle("unseen", result.outcome === "sent" && sends.childElementCount > before);
        sayFailed(result.sending, destination);
        if (!result.sending.offered) open.remove();
      } catch {
        said.classList.remove("unseen");
        said.textContent = words.send_not_sent;
      } finally {
        open.disabled = false;
        if (open.isConnected) open.focus();
      }
    };
    open.addEventListener("click", () => {
      if (document.getElementById("send-panel")) return close();
      const panel = element("div", "send-panel");
      panel.id = "send-panel";
      panel.setAttribute("role", "group");
      panel.setAttribute("aria-label", words.send_open);
      for (const destination of offered) {
        const to = element("button", "send-to", fill(words.send_to, destination.name));
        to.prepend(kindMark(destination.kind));
        to.type = "button";
        to.dataset.destination = destination.name;
        to.addEventListener("click", () => {
          // Said confidential since the page was drawn: its switch is the one read now.
          secret = confidentialPressed() ?? secret;
          if (!destination.first && !secret) return send(destination.name);
          const firstSaid = [];
          // A confidential meeting: asked once more, every time, never remembered (D119).
          if (secret) {
            const ask = element("p", "note send-confidential", fill(words.send_confidential_ask, destination.name));
            ask.id = "send-confidential";
            firstSaid.push(ask);
          }
          // Before its first send: what leaves, and where, by its name (PDR-0007 §3).
          if (destination.first) {
            const notice = element("p", "note send-notice", fill(words.send_notice, destination.name));
            notice.id = "send-notice";
            firstSaid.push(notice);
          }
          const confirm = element("button", "button primary", words.send_confirm);
          confirm.type = "button";
          confirm.id = "send-confirm";
          // Its name read with what is asked, what leaves, where, and that it cannot be taken back.
          confirm.setAttribute("aria-describedby", firstSaid.map((line) => line.id).join(" "));
          const confirmed = secret;
          confirm.addEventListener("click", () => send(destination.name, confirmed));
          const cancel = element("button", "", words.send_cancel);
          cancel.type = "button";
          cancel.id = "send-cancel";
          cancel.addEventListener("click", close);
          const choices = element("div", "send-choices");
          choices.append(confirm, cancel);
          panel.replaceChildren(...firstSaid, choices);
          // A confidential meeting's question: the focus on the choice that sends nothing.
          (secret ? cancel : confirm).focus();
        });
        panel.append(to);
      }
      panel.addEventListener("keydown", (event) => {
        if (event.key === "Escape") {
          event.stopPropagation();
          close();
        }
      });
      said.before(panel);
      open.setAttribute("aria-expanded", "true");
      panel.querySelector("button")?.focus();
    });
  })();
}

