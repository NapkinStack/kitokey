"use strict";
// Before a meeting first leaves for a host (D11's fifth board): what leaves, what stays, to
// whom; the user's word — once, or for this service —; or the minutes written on this computer.
// Nothing here is sent before a click.
function showAgreement(name, agreement, words, session) {
  const page = document.getElementById("agree");
  const card = element("section", "card agreement");
  card.append(element("p", "eyebrow", words.agree_eyebrow), element("h1", "", fill(words.agree_title, session ? session.title ?? heading(session, words) : name)), element("p", "says", words.agree_lead));
  const goes = element("ul", "goes");
  const item = (mark, [title, says], ...values) => {
    const line = element("li", mark);
    const said = element("div", "");
    said.append(element("strong", "", title), element("span", "says", fill(says, ...values)));
    const sign = element("span", "sign");
    // What stays, Confidentielle's lock: one meaning everywhere, it stays on this computer (#1114, the decider).
    sign.append(icon(mark === "leaves" ? "arrow-right" : "lock"));
    line.append(sign, said);
    return line;
  };
  goes.append(item("leaves", words.agree_leaves, Math.max(1, Math.round(agreement.seconds / 60)), agreement.words.toLocaleString(document.documentElement.lang)));
  if (agreement.context_words !== null) goes.append(item("leaves", words.agree_context, agreement.context_words.toLocaleString(document.documentElement.lang)));
  goes.append(item("stays", words.agree_stays));
  const to = element("dl", "recipient");
  to.append(element("dt", "", words.agree_to), element("dd", "", agreement.host), element("dt", "", words.agree_model), element("dd", "", agreement.model));
  const remember = element("label", "remember");
  const tick = element("input");
  tick.type = "checkbox";
  tick.id = "agree-remember";
  remember.append(tick, element("span", "", words.agree_remember));
  const failed = element("p", "note warn");
  failed.id = "not-saved";
  failed.hidden = true;
  const act = async (command, args) => {
    try {
      await window.__TAURI__.core.invoke(command, { name, ...args });
      location.hash = `#/meeting/${encodeURIComponent(name)}`;
    } catch (why) {
      failed.textContent = fill(words.not_saved, why);
      failed.hidden = false;
    }
  };
  const choices = element("div", "choices");
  const send = element("button", "button primary", words.agree_send);
  send.type = "button";
  send.id = "agree-send";
  send.addEventListener("click", () => act("agreed", { host: agreement.host, remember: tick.checked }));
  const not = element("a", "button secondary", words.agree_not);
  not.href = "#/";
  not.id = "agree-not";
  choices.append(send, not);
  card.append(goes, to, remember, choices, failed);
  // Kitokey's own engine's model here: the minutes written on this computer instead, by it (D219).
  if (agreement.here) {
    const instead = element("button", "button ghost", words.agree_local);
    instead.type = "button";
    instead.id = "agree-local-open";
    instead.addEventListener("click", () => act("local_instead", {}));
    card.append(instead);
  }
  page.replaceChildren(card);
  send.focus();
}

