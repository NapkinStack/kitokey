// kitokey.com's landing (D114, site v7). Progressive only: the page is whole without this file.
// 1. The install's tabs: the selected one shows its commands. 2. The copy button. 3. Blocks rise into place as
// they enter, unless motion is reduced, or #still is in the address (a capture whose clock does not run them).
(() => {
  "use strict";
  const tabs = [...document.querySelectorAll(".os-tab")];
  const show = (tab) => {
    for (const t of tabs) {
      t.setAttribute("aria-selected", String(t === tab));
      t.tabIndex = t === tab ? 0 : -1;
    }
    // The chosen system's panel, its note in its foot (B7.3); the others hidden.
    for (const el of document.querySelectorAll(".os-panel")) el.hidden = el.dataset.os !== tab.dataset.os;
  };
  for (const tab of tabs) {
    tab.addEventListener("click", () => show(tab));
    // WAI-ARIA APG's tabs: the arrows move the choice and the focus, Home and End to the first and the last.
    tab.addEventListener("keydown", (event) => {
      const at = tabs.indexOf(tab);
      const to = { ArrowRight: at + 1, ArrowLeft: at - 1, Home: 0, End: tabs.length - 1 }[event.key];
      if (to === undefined) return;
      event.preventDefault();
      const next = tabs[(to + tabs.length) % tabs.length];
      show(next);
      next.focus();
    });
  }
  if (tabs.length) show(tabs.find((t) => t.getAttribute("aria-selected") === "true") ?? tabs[0]);

  const box = document.querySelector(".code");
  const button = box?.querySelector("button.copy");
  if (button) {
    button.hidden = false;
    // B7.3 (the audit, point 8): its word and pictogram say the state for 2 s, « Copied » or, refused, « Select and
    // copy » with the commands selected, so that Ctrl+C works at once; the status says it to a screen reader.
    const word = button.querySelector(".copy-l"), use = button.querySelector("use");
    const label = word.textContent;
    const status = document.getElementById("copy-status");
    let back;
    const said = (state, text, icon) => {
      button.dataset.state = state;
      word.textContent = text;
      use.setAttribute("href", `#i-${icon}`);
    };
    button.addEventListener("click", async () => {
      const source = box.querySelector(".os-panel:not([hidden]) .os-code code");
      if (!source) return;
      clearTimeout(back);
      try {
        await navigator.clipboard.writeText(source.textContent.replace(/^\$ /gm, "").trim());
        said("copied", box.dataset.copied, "check");
      } catch {
        said("failed", box.dataset.failed, "alert");
        const range = document.createRange();
        range.selectNodeContents(source);
        getSelection().removeAllRanges();
        getSelection().addRange(range);
      }
      if (status) status.textContent = word.textContent;
      back = setTimeout(() => { said("", label, "copy"); delete button.dataset.state; }, 2000);
    });
  }

  if (!matchMedia("(prefers-reduced-motion: reduce)").matches && location.hash !== "#still" && "IntersectionObserver" in window) {
    document.documentElement.classList.add("js-reveal");
    const io = new IntersectionObserver((entries) => {
      for (const e of entries) if (e.isIntersecting) { e.target.classList.add("in"); io.unobserve(e.target); }
    }, { rootMargin: "0px 0px -8% 0px" });
    document.querySelectorAll(".rise").forEach((el) => io.observe(el));
  }
})();
