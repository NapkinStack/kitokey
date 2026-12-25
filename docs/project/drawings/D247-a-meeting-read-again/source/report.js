"use strict";
// D261's and D265's drawing (the error report) and D250's (a service kept for a meeting, forgotten), in the window's own elements. A board, not the product's code.
const RW = { fr: spaced({
    see: "Voir le rapport", close: "Fermer",
    offer: "Kitokey a rencontré un problème. Aidez-nous à le corriger.", offerSays: "« Envoyer les rapports » envoie ce rapport, puis les prochains automatiquement, à {}. Jamais le contenu de vos réunions.", offerMany: "« Envoyer les rapports » envoie ce rapport, ceux qui attendent, puis les prochains automatiquement, à {}. Jamais le contenu de vos réunions.",
    offerYes: "Envoyer les rapports", offerNo: "Pas cette fois", offerSee: "Voir ce qui est envoyé", offerTitle: "Ce qui est envoyé", offerAll: "Voici tout ce qui partirait vers {}. Il ne contient aucun mot, titre ou nom de vos réunions.",
    offerDone: "Merci. L’envoi automatique est activé. Pour l’arrêter : Réglages, Confidentialité.", offerOnFailed: "Votre choix n’a pas pu être enregistré, rien n’est parti. Réessayez.",
    title: "Dernier rapport", says: "C’est tout ce que Kitokey a noté. Il ne contient aucun mot, titre ou nom de vos réunions.", hint: "Kitokey n’envoie pas ce rapport. Vous pouvez le copier.",
    copy: "Copier", copied: "Rapport copié.", copyFailed: "La copie n’a pas abouti. Le texte est sélectionné : copiez-le au clavier.",
    send: "Envoyer", saysUnsent: "Voici tout ce qui partirait vers {}. Il ne contient aucun mot, titre ou nom de vos réunions.", hintUnsent: "« Envoyer » envoie ce rapport seul. L’envoi automatique reste désactivé.", sendingNow: "Envoi du rapport.", sentNow: "Rapport envoyé. Merci.", sentLater: "Le rapport partira tout seul dès que possible.",
    saysSent: "C’est tout ce que nous avons reçu. Il ne contient aucun mot, titre ou nom de vos réunions.", sentAt: "Envoyé à {}.",
    saysWaits: "C’est tout ce qui partira. Il ne contient aucun mot, titre ou nom de vos réunions.", waitsAt: "Pas encore parti : Kitokey réessaiera tout seul vers {}.",
    setTitle: "Rapports d’erreur", setName: "Envoyer les rapports automatiquement", setSays: "Quand Kitokey rencontre un problème, à {}, dès qu’il y a Internet. Désactivé, Kitokey vous demandera avant d’envoyer.",
    leaves: "Ce qui part", leavesAll: ["La version de Kitokey, le système et la mémoire de cet ordinateur", "L’heure du problème et le nombre de fois", "Le type et le code de l’erreur, le programme, sa fin et l’endroit du code", "La carte graphique et son pilote, seulement si un programme qui calcule dessus s’est arrêté", "Le modèle en cours, seulement s’il est de la liste de Kitokey"], ip: "Notre relais reçoit l’adresse IP, comme pour toute connexion. Il ne la garde pas et ne la transmet pas.",
    never: "Ce qui ne part jamais", neverAll: ["Le son, la transcription et le compte rendu de vos réunions", "Leurs titres, les prénoms et vos dossiers", "Vos services et leurs clés"],
    example: "Voir un exemple", exampleTitle: "Exemple de rapport", exampleSays: "Voici tout ce qui peut partir vers {} après un problème. Rien n’est envoyé maintenant.",
    off: "Plus aucun rapport ne partira tout seul, même celui qui attendait.", lastSent: "{}. Envoyé.", lastWaits: "{}. Pas encore parti.", lastUnsent: "{}. Non envoyé.",
    kept: "Rien n’est envoyé. Le rapport reste dans Réglages, Confidentialité.", problem: "Dernier rapport", lastKept: "{}. À copier si besoin.",
    heads: ["Cet ordinateur", "Le problème"], memory: "Mémoire : {} Go", system: "Système : {}", program: "Programme : {}", place: "Endroit du code : {}", kind: "Type : {}", kinds: { inside: "erreur interne", fault: "plantage", step: "étape non aboutie", told: "signalé par vous" }, code: "Code : {}", ended: "Fin : {}", times: "Nombre de fois : {}", card: "Carte graphique : {}", driver: "Pilote : {}", model: "Modèle en cours : {}",
    none: "Aucun problème ces 14 derniers jours.", unread: "Le journal de Kitokey n’a pas pu être lu : le dernier problème n’est pas connu.", locale: "fr-FR",
    tell: "Signaler un problème", tellSays: "Pour un résultat faux que Kitokey ne voit pas lui-même. Rien de la réunion ne part : ni son contenu, ni son titre, ni un nom.", tellAsk: "Qu’est-ce qui ne va pas ?", tellLeaves: "Tout ce qui part vers {}",
    reasons: { "told.voices_mixed": "Les voix sont confondues", "told.words_wrong": "Des mots sont mal transcrits", "told.words_missing": "La transcription est vide ou incomplète", "told.summary_wrong": "Le compte rendu contient une erreur", "told.summary_incomplete": "Le compte rendu est incomplet", "told.sound_missing": "Il manque du son", "told.screen_other": "Autre chose ne va pas à l’écran" },
    reason: "Motif : {} ({})", heard: "Modèle de la transcription : {}", told_apart: "Modèle des voix : {}", written: "Modèle du compte rendu : {}", tellNone: "Cochez au moins un motif.", tellReady: "Seul ce signalement part. L’envoi automatique ne change pas.", tellSending: "Envoi du signalement.", tellSent: "Signalement envoyé. Merci.", tellLater: "Signalement enregistré. Il partira tout seul dès qu’il y aura Internet.",
    keptFor: "Gardés pour vos réunions", forget: "Supprimer", forgetName: "Supprimer {}", forgetTitle: "Supprimer {} ?", erased: "Sa clé sera effacée de cet ordinateur, et Kitokey ne pourra pas la retrouver. Pour l’utiliser de nouveau, il faudra la saisir.",
    stays: "Il ne sera plus proposé pour cette étape. Sa clé reste, car une autre étape s’en sert.", past: "Vos réunions déjà faites ne changent pas.", forgotten: "{} supprimé, sa clé est effacée.", forgottenKept: "{} supprimé pour cette étape.",
    notForgotten: "{} n’a pas été supprimé : {}. Sa clé est toujours là.", cancel: "Annuler" }),
  en: { see: "View the report", close: "Close",
    offer: "Kitokey ran into a problem. Help us fix it.", offerSays: "“Send the reports” sends this report, then the next ones automatically, to {}. Never the content of your meetings.", offerMany: "“Send the reports” sends this report, those waiting, then the next ones automatically, to {}. Never the content of your meetings.",
    offerYes: "Send the reports", offerNo: "Not this time", offerSee: "View what is sent", offerTitle: "What is sent", offerAll: "This is all that would leave for {}. It holds no word, title or name from your meetings.",
    offerDone: "Thank you. Automatic sending is on. To stop it: Settings, Privacy.", offerOnFailed: "Your choice couldn’t be saved, nothing has left. Try again.",
    title: "Last report", says: "This is all that Kitokey noted. It holds no word, title or name from your meetings.", hint: "Kitokey doesn’t send this report. You can copy it.",
    copy: "Copy", copied: "Report copied.", copyFailed: "The copy didn’t work. The text is selected: copy it with the keyboard.",
    send: "Send", saysUnsent: "This is all that would leave for {}. It holds no word, title or name from your meetings.", hintUnsent: "“Send” sends this report alone. Automatic sending stays off.", sendingNow: "Sending the report.", sentNow: "Report sent. Thank you.", sentLater: "The report will leave by itself as soon as possible.",
    saysSent: "This is all we received. It holds no word, title or name from your meetings.", sentAt: "Sent to {}.",
    saysWaits: "This is all that will leave. It holds no word, title or name from your meetings.", waitsAt: "Not sent yet: Kitokey will try {} again by itself.",
    setTitle: "Error reports", setName: "Send reports automatically", setSays: "When Kitokey runs into a problem, to {}, as soon as there is Internet. Turned off, Kitokey will ask you before sending.",
    leaves: "What leaves", leavesAll: ["Kitokey’s version, and this computer’s system and memory", "The time of the problem and the number of times", "The error’s type and code, the program, how it ended and the place in the code", "The graphics card and its driver, only if a program that computes on it stopped", "The model in use, only if it is on Kitokey’s list"], ip: "Our relay receives the IP address, as with any connection. It doesn’t keep it or pass it on.",
    never: "What never leaves", neverAll: ["The sound, transcript and summary of your meetings", "Their titles, people’s names and your folders", "Your services and their keys"],
    example: "View an example", exampleTitle: "Example of a report", exampleSays: "This is all that can leave for {} after a problem. Nothing is sent now.",
    off: "No report will leave by itself anymore, not even the one that was waiting.", lastSent: "{}. Sent.", lastWaits: "{}. Not sent yet.", lastUnsent: "{}. Not sent.",
    kept: "Nothing is sent. The report stays in Settings, Privacy.", problem: "Last report", lastKept: "{}. To copy if needed.",
    heads: ["This computer", "The problem"], memory: "Memory: {} GB", system: "System: {}", program: "Program: {}", place: "Place in the code: {}", kind: "Type: {}", kinds: { inside: "internal error", fault: "crash", step: "step not completed", told: "reported by you" }, code: "Code: {}", ended: "Ended with: {}", times: "Number of times: {}", card: "Graphics card: {}", driver: "Driver: {}", model: "Model in use: {}",
    none: "No problem in the last 14 days.", unread: "Kitokey’s log couldn’t be read: the last problem isn’t known.", locale: "en-GB",
    tell: "Report a problem", tellSays: "For a wrong result that Kitokey can’t see by itself. Nothing of the meeting leaves: not its content, its title or a name.", tellAsk: "What is wrong?", tellLeaves: "All that leaves for {}",
    reasons: { "told.voices_mixed": "The voices are mixed up", "told.words_wrong": "Some words are transcribed wrongly", "told.words_missing": "The transcript is empty or incomplete", "told.summary_wrong": "The summary contains a mistake", "told.summary_incomplete": "The summary is incomplete", "told.sound_missing": "Some sound is missing", "told.screen_other": "Another problem on the screen" },
    reason: "Reason: {} ({})", heard: "Transcription model: {}", told_apart: "Voices model: {}", written: "Summary model: {}", tellNone: "Tick at least one reason.", tellReady: "Only this report leaves. Automatic sending doesn’t change.", tellSending: "Sending the report.", tellSent: "Report sent. Thank you.", tellLater: "Report saved. It will leave by itself once there is Internet.",
    keptFor: "Kept for your meetings", forget: "Remove", forgetName: "Remove {}", forgetTitle: "Remove {}?", erased: "Its key will be erased from this computer, and Kitokey can’t get it back. To use it again, you’ll have to enter the key.",
    stays: "It will no longer be offered for this step. Its key stays, because another step uses it.", past: "Meetings already made don’t change.", forgotten: "{} removed, its key is erased.", forgottenKept: "{} removed for this step.",
    notForgotten: "{} wasn’t removed: {}. Its key is still there.", cancel: "Cancel" } }[BOARD.lang];

// The report's parts, once: what is drawn is what is copied, line for line. A line with nothing to say is not there.
function reportParts(report) {
  const when = new Intl.DateTimeFormat(RW.locale, { dateStyle: "long", timeStyle: "medium" }).format(report.at);
  const line = (name) => report[name] && fill(RW[name], report[name]);
  const problem = report.unread ? [RW.unread] : !report.last ? [RW.none] : [when, fill(RW.kind, RW.kinds[report.kind]), line("code"), line("program"), line("ended"), line("place"), line("times"), line("card"), line("driver"), line("model"), ...(report.reasons ?? []).map((code) => fill(RW.reason, RW.reasons[code], code)), line("heard"), line("told_apart"), line("written")].filter(Boolean);
  const parts = [[RW.heads[0], [`Kitokey ${report.version}`, line("system"), line("memory")]], [RW.heads[1], problem]];
  // Told by the person: what they tick is what they see first.
  return report.kind === "told" ? parts.reverse() : parts;
}
const reportText = (reports) => reports.flatMap(reportParts).map(([head, lines]) => [head, ...lines].join("\n")).join("\n\n");

function drawReport(read, reports) {
  read.replaceChildren(...reports.flatMap(reportParts).flatMap(([head, lines]) => {
    const list = element("ul");
    list.setAttribute("role", "list");
    list.append(...lines.map((line) => element("li", "", line)));
    return [element("h3", "", head), list];
  }));
}

// `kind`: « offer », what the banner's button would send now; « example », Settings' example; « sent », « waits » and « unsent », what became of the last report; none in a Kitokey with no address.
function reportDialog(kind = null) {
  const only = kind === "offer" || kind === "example";
  const shown = kind === "example" ? [EXAMPLE] : kind === "offer" ? [REPORT, ...sending.older] : [REPORT];
  const back = document.activeElement;
  const dialog = element("dialog", "dialog report-dialog");
  const heading = element("h2", "", { example: RW.exampleTitle, offer: RW.offerTitle }[kind] ?? RW.title);
  heading.id = "report-title";
  const says = element("p", "says", fill({ example: RW.exampleSays, offer: RW.offerAll, sent: RW.saysSent, waits: RW.saysWaits, unsent: RW.saysUnsent }[kind] ?? RW.says, REPORT_HOST));
  says.id = "report-says";
  dialog.setAttribute("aria-labelledby", heading.id);
  dialog.setAttribute("aria-describedby", says.id);
  const read = element("div", "report");
  read.id = "report";
  read.tabIndex = 0;
  read.setAttribute("role", "region");
  read.setAttribute("aria-labelledby", heading.id);
  drawReport(read, shown);
  const said = element("p", "report-said", fill({ sent: RW.sentAt, waits: RW.waitsAt, unsent: RW.hintUnsent }[kind] ?? RW.hint, REPORT_HOST));
  said.id = "report-said";
  said.setAttribute("role", "status");
  const close = () => {
    dialog.close();
    dialog.remove();
    (back?.isConnected ? back : document.getElementById(back?.id) ?? document.getElementById("record"))?.focus();
  };
  const tell = (sentence, state) => {
    said.replaceChildren(...(state ? [icon({ done: "check", failed: "triangle-alert" }[state]), element("span", "", sentence)] : [sentence]));
    if (state) said.dataset.state = state;
    else delete said.dataset.state;
  };
  const button = (id, look, word, press) => { const made = Object.assign(element("button", `button ${look}`, word), { type: "button", id }); made.addEventListener("click", press); return made; };
  const shut = button("report-close", "secondary", RW.close, close);
  const copy = button("report-copy", "secondary with-icon", "", () => window.__TAURI__.core.invoke("report_copied", { text: reportText(shown) }).then(() => tell(RW.copied, "done"), () => {
    getSelection().selectAllChildren(read);
    read.focus();
    tell(RW.copyFailed, "failed");
  }));
  copy.append(icon("copy"), element("span", "", RW.copy));
  // This report alone: the switch stays as it is. Not reached: it leaves by itself later, never a failure to deal with.
  const send = button("report-send", "primary", RW.send, async () => {
    if (send.getAttribute("aria-disabled")) return;
    send.setAttribute("aria-disabled", "true");
    tell(RW.sendingNow);
    await window.__TAURI__.core.invoke("report_sent");
    // What would leave has left: the sentence follows, its height kept.
    says.style.minHeight = `${says.offsetHeight}px`;
    says.textContent = sending.last === "sent" ? RW.saysSent : RW.saysWaits;
    if (sending.last === "sent") tell(RW.sentNow, "done");
    else tell(RW.sentLater);
    if (document.activeElement === send) shut.focus();
    send.remove();
    document.getElementById("report-settings")?.replaceWith(reportsCard());
  });
  const actions = element("div", "actions");
  actions.append(shut, ...(only ? [] : [copy]), ...(kind === "unsent" ? [send] : []));
  dialog.append(heading, says, read, ...(kind ? [element("p", "says report-ip", RW.ip)] : []), ...(only ? [] : [said]), actions);
  dialog.addEventListener("cancel", (event) => { event.preventDefault(); close(); });
  document.body.append(dialog);
  roundTheDialog(dialog);
  dialog.showModal();
  shut.focus();
}

// « Signaler un problème », in the meeting's « ··· » menu: a result that is wrong and that Kitokey cannot see. Reasons from a closed list, what leaves drawn as they are ticked; the switch is neither read nor changed.
function tellDialog() {
  const back = document.activeElement;
  const dialog = element("dialog", "dialog report-dialog tell-dialog");
  const heading = element("h2", "", RW.tell);
  heading.id = "tell-title";
  const says = element("p", "says", RW.tellSays);
  says.id = "tell-says";
  dialog.setAttribute("aria-labelledby", heading.id);
  dialog.setAttribute("aria-describedby", says.id);
  const reasons = element("fieldset", "tell-reasons");
  reasons.append(element("legend", "", RW.tellAsk));
  const boxes = Object.entries(RW.reasons).map(([code, words], at) => {
    const label = element("label");
    const box = Object.assign(element("input"), { type: "checkbox", id: `tell-reason-${at}`, value: code });
    label.append(box, element("span", "", words));
    reasons.append(label);
    return box;
  });
  const head = element("p", "tell-leaves", fill(RW.tellLeaves, REPORT_HOST));
  head.id = "tell-leaves";
  const read = element("div", "report");
  read.id = "report";
  read.tabIndex = 0;
  read.setAttribute("role", "region");
  read.setAttribute("aria-labelledby", head.id);
  const said = element("p", "report-said");
  said.id = "tell-said";
  said.setAttribute("role", "status");
  const report = { ...TOLD, reasons: [] };
  const drawn = () => {
    report.reasons = boxes.filter((box) => box.checked).map((box) => box.value);
    drawReport(read, [report]);
    send.disabled = !report.reasons.length;
    said.textContent = report.reasons.length ? RW.tellReady : RW.tellNone;
  };
  const close = () => {
    dialog.close();
    dialog.remove();
    (back?.isConnected ? back : document.getElementById("more-open"))?.focus();
  };
  const button = (id, look, word, press) => { const made = Object.assign(element("button", `button ${look}`, word), { type: "button", id }); made.addEventListener("click", press); return made; };
  const send = button("tell-send", "primary", RW.send, async () => {
    if (send.getAttribute("aria-disabled")) return;
    send.setAttribute("aria-disabled", "true");
    for (const box of boxes) box.disabled = true;
    said.textContent = RW.tellSending;
    await window.__TAURI__.core.invoke("report_sent");
    close();
    say(sending.last === "sent" ? RW.tellSent : RW.tellLater);
  });
  send.setAttribute("aria-describedby", said.id);
  const actions = element("div", "actions");
  actions.append(button("tell-cancel", "secondary", RW.cancel, close), send);
  dialog.append(heading, says, reasons, head, read, element("p", "says report-ip", RW.ip), said, actions);
  dialog.addEventListener("change", drawn);
  dialog.addEventListener("cancel", (event) => { event.preventDefault(); close(); });
  drawn();
  document.body.append(dialog);
  roundTheDialog(dialog);
  dialog.showModal();
  boxes[0].focus();
}
// The meeting's rarer actions, one more before the deletion; none with no address.
const moreActionsAsTheyAre = moreActions;
moreActions = (items, words, given) => {
  if (given || !REPORT_HOST) return moreActionsAsTheyAre(items, words, given);
  const last = items.findIndex((item) => item[3]);
  return moreActionsAsTheyAre(items.toSpliced(last < 0 ? items.length : last, 0, ["problem-tell", RW.tell, tellDialog]), words, given);
};

// After a problem, the sending turned off by the person: one line above the page, nothing blocked, the focus untouched. One press sends this report and those waiting, and turns the sending back on: said before it (D265).
function offerBanner() {
  const banner = element("div", "banner info");
  banner.id = "offer-banner";
  const settle = (sentence) => {
    document.getElementById("stopped-live").replaceChildren();
    document.getElementById("record")?.focus();
    say(sentence);
  };
  const said = element("div", "offer-said");
  const says = element("p", "", fill(sending.older.length ? RW.offerMany : RW.offerSays, REPORT_HOST));
  says.id = "offer-says";
  says.setAttribute("role", "status");
  said.append(element("p", "offer-title", RW.offer), says);
  const button = (id, look, word, press) => { const made = Object.assign(element("button", `button ${look} small`, word), { type: "button", id }); made.addEventListener("click", press); return made; };
  const see = button("offer-see", "link", RW.offerSee, () => reportDialog("offer"));
  const no = button("offer-no", "secondary", RW.offerNo, () => { window.__TAURI__.core.invoke("report_set_aside"); settle(RW.kept); });
  const yes = button("offer-yes", "primary", RW.offerYes, async () => {
    try { await window.__TAURI__.core.invoke("report_auto", { on: true, waiting: true }); } catch {
      // Said in the sentence's place, its height kept: nothing under the banner moves.
      says.style.minHeight = `${says.offsetHeight}px`;
      says.textContent = RW.offerOnFailed;
      says.classList.add("offer-wrong");
      return;
    }
    settle(RW.offerDone);
  });
  for (const one of [no, yes]) one.setAttribute("aria-describedby", says.id);
  const does = element("div", "offer-does");
  does.append(see, no, yes);
  banner.append(icon("info"), said, does);
  document.getElementById("stopped-live").replaceChildren(banner);
}

// A step's services kept for a meeting: Settings' list lines (the channels'), nothing when there is none.
const keptWrong = {};
function keptList(step) {
  const kept = keptServices[step];
  if (!kept.length) return null;
  const box = element("div", "services-kept");
  const title = element("h3", "", RW.keptFor);
  title.id = `${step}-kept-title`;
  const list = element("ul", "lines");
  list.setAttribute("aria-labelledby", title.id);
  const wrong = element("p", "note warn");
  wrong.id = `${step}-kept-said`;
  wrong.setAttribute("role", "alert");
  // Kept while Settings are drawn again: a failure stays said until the next press.
  wrong.textContent = keptWrong[step] ?? "";
  kept.forEach(({ name, model, shared }, index) => {
    const row = element("li", "row");
    const said = element("span", "said");
    said.append(element("span", "name", name), element("span", "says", model));
    const forget = element("button", "button secondary", RW.forget);
    forget.type = "button";
    forget.id = `${step}-forget-${index}`;
    forget.setAttribute("aria-label", fill(RW.forgetName, name));
    forget.addEventListener("click", async () => {
      wrong.textContent = keptWrong[step] = "";
      if (!(await ask({ title: fill(RW.forgetTitle, name), says: [shared ? RW.stays : RW.erased, RW.past], cancel: RW.cancel, confirm: RW.forget, destructive: true }))) return;
      try {
        await window.__TAURI__.core.invoke("service_forgotten", { step, name });
      } catch (why) {
        keptWrong[step] = fill(RW.notForgotten, name, why);
        document.getElementById(`${step}-kept-said`).textContent = keptWrong[step];
        return;
      }
      await refresh();
      // The next line's « Supprimer », else the last one's, else the step's chosen card (WCAG 2.4.3).
      const left = document.querySelectorAll(`[id^="${step}-forget-"]`);
      (left[Math.min(index, left.length - 1)] ?? document.querySelector(`section:has(> #${step}-title) input[type=radio]:checked`))?.focus();
      say(fill(shared ? RW.forgottenKept : RW.forgotten, name));
    });
    row.append(brandMark(name.toLowerCase(), "globe"), said, forget);
    list.append(row);
  });
  box.append(title, list, wrong);
  return box;
}

// Confidentialité: the switch, on until the person turns it off, what leaves and what never does, the host and an example — none of it with no address —, then the last report, always there.
function reportsCard() {
  const card = element("section", "card group");
  card.id = "report-settings";
  card.append(element("h2", "", RW.setTitle));
  if (REPORT_HOST) {
    const row = element("div", "row");
    const said = element("label", "said");
    said.htmlFor = "report-auto-switch";
    said.append(element("span", "name", RW.setName), element("span", "says", fill(RW.setSays, REPORT_HOST)));
    const box = element("input");
    Object.assign(box, { type: "checkbox", id: "report-auto-switch", checked: sending.auto });
    box.setAttribute("role", "switch");
    row.append(said, box);
    box.addEventListener("change", async () => {
      const waited = sending.last === "waits";
      await window.__TAURI__.core.invoke("report_auto", { on: box.checked });
      card.replaceWith(reportsCard());
      document.getElementById(box.id).focus();
      if (!sending.auto && waited) say(RW.off);
    });
    const example = element("button", "button secondary", RW.example);
    Object.assign(example, { type: "button", id: "report-example" });
    example.addEventListener("click", () => reportDialog("example"));
    const line = element("div", "report-line");
    line.append(example);
    const both = element("div", "report-both");
    for (const [head, lines, glyph] of [[RW.leaves, RW.leavesAll, "check"], [RW.never, RW.neverAll, "lock"]]) {
      const part = element("div");
      const list = element("ul");
      list.setAttribute("role", "list");
      for (const one of lines) { const item = element("li"); item.append(icon(glyph), element("span", "", one)); list.append(item); }
      part.append(element("h3", "", head), list);
      both.append(part);
    }
    card.append(row, both, element("p", "says report-ip", RW.ip), line);
  }
  const row = element("div", "row");
  row.id = "report-row";
  const said = element("span", "said");
  const when = new Intl.DateTimeFormat(RW.locale, { dateStyle: "long", timeStyle: "short" }).format(REPORT.at);
  said.append(element("span", "name", RW.problem), element("span", "says", REPORT.unread ? RW.unread : REPORT.last ? fill(REPORT_HOST ? { sent: RW.lastSent, waits: RW.lastWaits, unsent: RW.lastUnsent }[sending.last] : RW.lastKept, when) : RW.none));
  const see = element("button", "button secondary", RW.see);
  Object.assign(see, { type: "button", id: "report-open" });
  see.addEventListener("click", () => reportDialog(REPORT_HOST && REPORT.last ? sending.last : null));
  row.append(said, see);
  card.append(row);
  return card;
}
const showSettingsAsItIs = showSettings;
showSettings = (...given) => {
  showSettingsAsItIs(...given);
  for (const step of ["transcription", "minutes"]) {
    const kept = keptList(step);
    if (kept) document.getElementById(`${step}-title`).parentElement.append(kept);
  }
  document.getElementById("settings-panel-storage").append(reportsCard());
};
// No address in this Kitokey, or the switch on, as at first: nothing at all.
if (stopped && REPORT_HOST && !sending.auto) offerBanner();
