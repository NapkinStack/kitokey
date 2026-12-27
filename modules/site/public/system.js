// kitokey.com's offers (D292): in each group, the visitor's system's first, moved in the page itself so that the keyboard
// follows what is seen; the others stay. Loaded right after each group, not deferred: nothing moves once it is painted.
// A telephone or a tablet, which runs no Kitokey, keeps the page's order, as a page without JavaScript does.
(() => {
  "use strict";
  const said = navigator.userAgent;
  // An iPad says it is a Macintosh; no Mac has a touch screen.
  const handheld = /Android|iPhone|iPad|Mobile/.test(said) || (/Macintosh/.test(said) && navigator.maxTouchPoints > 1);
  const system = handheld ? null : /Windows NT/.test(said) ? "windows" : /Macintosh/.test(said) ? "mac" : /Linux/.test(said) ? "linux" : null;
  if (!system) return;
  for (const group of document.querySelectorAll("[data-offers]")) {
    const own = [...group.children].find((offer) => offer.dataset.os?.split(" ").includes(system));
    if (own && own !== group.children[0]) group.prepend(own);
    // The price is the paid systems': never read above « Linux, free ».
    const price = group.previousElementSibling;
    if (system === "linux" && price?.matches("[data-price]")) group.after(price);
  }
})();
