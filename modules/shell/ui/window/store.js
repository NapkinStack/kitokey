// The Mac App Store's trial and purchase (PDR-0010, D139). Before the trial, a page alone in the window, laid out as the
// first run's: its length, what stops, the price as Apple says it, then « Start the trial », « Buy Kitokey »,
// « Restore Purchases » and « Later ». Bought or started, the shell says so and the window goes on where it was.

// Whether the store is asked now: one question at a time, whichever button asked it.
let storeAsked = false;
// Whether the page before the trial is the one drawn: the header, asked often, says when it should be.
let offerDrawn = false;

// Every button that asks the store, wherever it is drawn: held back while Apple is asked, the trial's also until its
// price is said. « Later » is never one of them: Apple's dialog has no time to end in, and the window is never locked.
function holdStore() {
  for (const one of document.querySelectorAll("#offer-start, #offer-buy, #offer-restore, #trial-buy, #trial-restore, #buy, #restore")) {
    waiting(one, storeAsked || one.dataset.unpriced === "true");
  }
}

// Asks the store (`trial`, `unlock` or `restore`); what came of it is said in `said`, nothing when the person closed
// Apple's dialog.
async function askStore(what, said) {
  if (storeAsked) return null;
  storeAsked = true;
  holdStore();
  said.hidden = true;
  said.textContent = "";
  try {
    const answer = await window.__TAURI__.core.invoke("store_asked", { what });
    const outcomes = { nothing: words.store_nothing, pending: words.store_pending, failed: words.store_failed };
    said.textContent = outcomes[answer.said] ?? "";
    said.hidden = answer.said === null;
    return answer;
  } finally {
    storeAsked = false;
    holdStore();
  }
}

// « Buy Kitokey » and « Restore Purchases » on the trial's card, in Settings: answered, the page is drawn anew.
function storeControls(card, words) {
  const does = element("div", "store-does");
  const said = element("p", "says", "");
  said.id = "trial-said";
  said.setAttribute("role", "status");
  said.hidden = true;
  const ask = async (what) => {
    const answer = await askStore(what, said);
    if (answer?.given) refresh();
  };
  const restore = firstButton("trial-restore", "button ghost", words.restore, () => ask("restore"));
  const buy = firstButton("trial-buy", "button secondary", words.buy, () => ask("unlock"));
  // Drawn while Apple is still asked from another page.
  for (const one of [restore, buy]) waiting(one, storeAsked);
  does.append(restore, buy);
  card.firstChild.append(said);
  card.append(does);
}

function showOffer(words) {
  const page = document.getElementById("welcome");
  const made = element("section", "first-run");
  made.id = "offer";
  const heading = element("h1", "", words.offer_title);
  heading.id = "offer-heading";
  heading.tabIndex = -1;
  made.setAttribute("aria-labelledby", heading.id);
  const price = element("p", "says", words.offer_price_coming);
  price.id = "offer-price";
  price.setAttribute("role", "status");
  const said = element("p", "says", "");
  said.id = "offer-said";
  said.setAttribute("role", "status");
  said.hidden = true;
  const ask = async (what) => {
    const answer = await askStore(what, said);
    if (answer?.given) {
      offerPut = false;
      refresh();
    }
  };
  const start = firstButton("offer-start", "button primary", words.offer_start, () => ask("trial"));
  const buy = firstButton("offer-buy", "button secondary", words.buy, () => ask("unlock"));
  const restore = firstButton("offer-restore", "button ghost", words.restore, () => ask("restore"));
  const later = firstButton("offer-later", "button ghost", words.offer_later, async () => {
    offerPut = true;
    await window.__TAURI__.core.invoke("offer_later");
    refresh();
  });
  // The trial never starts before the price was said (App Review Guidelines, 3.1.1).
  const again = firstButton("offer-again", "button secondary small", words.try_again, () => read());
  again.hidden = true;
  const read = async () => {
    const focused = document.activeElement === again;
    start.dataset.unpriced = "true";
    holdStore();
    again.hidden = true;
    if (focused) heading.focus();
    price.textContent = words.offer_price_coming;
    const told = await window.__TAURI__.core.invoke("store_price");
    const priced = told.price !== null;
    price.textContent = priced ? fill(words.offer_price, told.price) : words.offer_price_unread;
    again.hidden = priced;
    start.dataset.unpriced = String(!priced);
    holdStore();
  };
  const first = element("div", "welcome-actions");
  first.append(buy, start);
  const second = element("div", "welcome-actions");
  second.append(restore, later);
  made.append(emptyPicture(), heading, element("p", "says", words.offer_gives), element("p", "says", words.offer_after), price, again, said, first, second);
  page.replaceChildren(made);
  heading.focus();
  read();
}
