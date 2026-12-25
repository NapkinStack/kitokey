"use strict";
// The services set up for one meeting alone (D250), under a step's cards in Settings: one line each, « Supprimer » asked
// first, its key not coming back. Nothing while none is kept that the step does not use already.

// Why one was not forgotten, by step: said still while Settings are drawn again, until the next press.
const keptWrong = {};

// `step`'s list, as nodes to add to its block. `named`: the services offered by name, any other said by its host.
function servicesKept(step, shown, named, words, locked) {
  const kept = shown.services_kept.filter((one) => one.step === step);
  if (!kept.length) return [];
  const box = element("div", "services-kept");
  const title = element("h3", "", words.kept_title);
  title.id = `${step}-kept-title`;
  const list = element("ul", "lines");
  list.setAttribute("aria-labelledby", title.id);
  const wrong = element("p", "note warn", keptWrong[step] ?? "");
  wrong.id = `${step}-kept-said`;
  wrong.setAttribute("role", "alert");
  const wrongSaid = (text) => {
    keptWrong[step] = text;
    const said = document.getElementById(wrong.id);
    if (said) said.textContent = text;
  };
  kept.forEach(({ address, model, key_stays }, index) => {
    const name = named.find((one) => one.address === address)?.name ?? keyHost(address);
    const row = element("li", "row");
    const said = element("span", "said");
    said.append(element("span", "name", name), element("span", "says", modelSaid(model)));
    const forget = guidedButton(`${step}-kept-forget-${index}`, words.kept_forget, locked);
    forget.setAttribute("aria-label", fill(words.kept_forget_name, name));
    forget.addEventListener("click", async () => {
      wrongSaid("");
      const says = [words.kept_forget_key[Number(key_stays)], words.kept_forget_past];
      if (!(await ask({ title: fill(words.kept_forget_title, name), says, cancel: words.trash_cancel, confirm: words.kept_forget, destructive: true }))) return;
      try {
        await settingsSaved(() => window.__TAURI__.core.invoke("meeting_service_forgotten", { step, address }));
      } catch (why) {
        return wrongSaid(fill(words.kept_not_forgotten, name, why));
      }
      await refresh();
      // The next line's « Supprimer », else the last one's, else the step's card in use (WCAG 2.4.3).
      const left = document.querySelectorAll(`[id^="${step}-kept-forget-"]`);
      (left[Math.min(index, left.length - 1)] ?? document.querySelector(`section:has(> #${step}-title) input[type=radio]:checked`))?.focus();
      say(fill(words.kept_forgotten[Number(key_stays)], name));
    });
    row.append(brandMark(name.toLowerCase(), "globe"), said, forget);
    list.append(row);
  });
  box.append(title, list, wrong);
  return [box];
}
