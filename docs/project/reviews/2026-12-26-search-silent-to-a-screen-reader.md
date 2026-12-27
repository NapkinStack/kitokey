# Why a screen reader on Linux says nothing of the search's results (D288, 2026-12-26)

```mermaid
flowchart LR
    P["Kitokey's page<br/>shows « Recherche… »,<br/>« Aucune réunion trouvée. »"]:::ok --> C["WebKit's core<br/>notes the change"]:::ok
    F["Results are found:<br/>the page writes no sentence"]:::lost
    C --> A["WebKitGTK's AT-SPI code<br/>has no case for a live region"]:::lost
    A -. nothing sent .-> O["Orca waits for<br/>text-changed:insert"]:::ok
    S["Kitokey's GTK window<br/>ATK signal « notification »"]:::way -. not tried in Kitokey .-> O
```

**Legend** — green: does its part · red: where the announcement is lost, once in the page, once in WebKitGTK · blue: a way
around, heard from a GTK 3 window of the probe, not from Kitokey · dotted: what does not arrive, or is not built.

## Conclusion

Two defects, apart from one another (#1454):

1. **« Recherche… » and « Aucune réunion trouvée. » are lost in WebKitGTK.** The page shows them in a status; WebKitGTK exposes
   it with the attributes Orca asks for, and sends no event Orca waits for. No correction of the page alone was found: every
   usual way to write a live region was tried, and none sends that event.
2. **That results are found is lost in our page, on every system.** When a search finds, `found()` (`ui/window/search.js`) hides
   « Recherche… » and leaves « Aucune réunion trouvée. » hidden: no status says that there are results, nor how many, and
   Kitokey has no such sentence. No correction of WebKitGTK would make it heard.

Every other `role="status"` and `aria-live` of Kitokey on Linux rests on the same code: the toasts, the settings' refusals, a
download's progress. They were not measured one by one; expect them silent too.

## Decision (2026-12-26)

The defect is to be reported to WebKit, where it is (the text below is ready, not sent), and Kitokey builds no way around it of its own: no ATK signal from its window.
Until a corrected WebKitGTK reaches the distributions, the page's status sentences stay silent to Orca on Linux: WCAG 2.2's
4.1.3 (AA) is not met there, a known limit. The page's own defect, the results found never said, is corrected in the page
(#1946). The recommendation of a shell deliverable, below, is not followed.

## What was measured

Kitokey at 358f86aa, its real window in the e2e's own GNOME session, nobody in it: WebKitGTK 2.54.5, Orca 51.2, at-spi2-core
2.62.2, Fedora 45. A listener wrote every AT-SPI event; Orca ran beside it, its speech server made unreachable, and its log
says what it would have spoken.

| What changes | Event sent | Orca |
|---|---|---|
| **As shipped**: `#seeking`, then `#none-found`, hidden then shown, their text already in them | `children-changed:add` alone | silent |
| Hidden, text set, then shown at once | `children-changed:add` alone | silent |
| Shown first, its text set 100 ms later | `children-changed:add` for the showing, nothing for the text | silent |
| Always there and empty, its text set; then replaced; then emptied and set 100 ms later | **none** | silent |
| The same, visually hidden (`.unseen`), as #1422 tried | **none** | silent |
| Its text node's data changed; a `span` appended | **none** | silent |
| `aria-live="polite"` without a role; `role="alert"` | **none** | silent |
| `document.ariaNotify` | not in this engine | — |
| Control: a letter typed in the search field | `text-changed:insert` | — |
| Control: an **editable** status, its text inserted as an edit | `text-changed:insert`, `container-live: polite` | **« V11 dit »** |
| Control: a GTK 3 window, ATK's `notification` signal | `object:announcement` | **the sentence** |

The attributes read on the shipped `#none-found`: `live: polite`, `container-live: polite`, `container-atomic: true`,
`container-relevant: additions text`, `xml-roles: status`, and its text « Aucune réunion trouvée. ».

The controls settle two doubts: the listener hears the event when it exists, and Orca speaks it when it comes. An editable
status is a control, not a correction: it takes the focus from the field and offers the person a text to edit.

This refutes the workaround #1454 proposed: emptying the text, then setting it after a tick, sends nothing.

## Where it is lost, in the source

- WebKit's core, `AXObjectCache.cpp` (2.54): `handleTextChanged` queues the live region, and its timer posts
  `AXNotification::LiveRegionChanged` on every platform but Apple's, which has its own manager [1].
- WebKitGTK, `atspi/AXObjectCacheAtspi.cpp`: the switch that turns notifications into AT-SPI events has no case for
  `LiveRegionChanged` nor for `TextChanged`; both end in `default: break;`. `text-changed:insert` comes only from the hooks of an
  **edit**. The same on `main`, read on 2026-12-26 [2].
- **Not shown: that this case, once added, would be enough for the page as it is.** `handleTextChanged` is for a text that
  changes; the page shows a hidden status whose text is already in it. For a region that appears, `handleLiveRegionCreated`
  posts its notification on Apple's systems alone [1]; whether another path (`handleChildrenChanged`) queues it was not settled.
  The page may also need a status always there, whose text changes.
- Orca 51.2, `live_region_presenter.py`: only `object:text-changed:insert` from a source whose `container-live` is `polite` or
  `assertive` is presented; `children-changed` is ignored on purpose, to avoid saying a message twice.

Another project reports the same silence on WebKitGTK 2.54.1, nine variants, where Chromium's are announced [3]. No WebKit bug
for it was found: Bugzilla was searched again on 2026-12-26, by the titles and the comments (live region, announce, ATSPI,
Orca, GTK). WebKit's own expectations for its GLib ports skip a test because « AXObjectCache::announce not implemented » [4].

## The defect, ready to be reported

Ready, not sent: it takes an account on <https://bugs.webkit.org>, which the decider has to open. Product WebKit, component
Accessibility; the page of step 2 goes with it as an attachment. Steps 3 to 5 were played on that very page, alone in a bare
WebKitGTK window, on 2026-12-26.

```text
Title: [GTK][ATSPI] No event is emitted when an ARIA live region changes, so Orca never announces it

OVERVIEW

On WebKitGTK, changing the text of an ARIA live region from script emits no AT-SPI event. Orca presents a live region only on object:text-changed:insert, so status messages (WCAG 2.2, 4.1.3) are never announced. The live region's attributes are exposed correctly; only the event is missing.

ENVIRONMENT

WebKitGTK 2.54.5 (webkit2gtk-4.1, GTK 3), Orca 51.2, at-spi2-core 2.62.2, Fedora 45, a headless GNOME Shell session on Wayland. Not tried on WPE, which shares the file named below.

STEPS TO REPRODUCE

1. Start Orca and an AT-SPI event listener.
2. Open the attached page in a WebKitGTK window:

    <!DOCTYPE html>
    <html lang="en">
    <meta charset="utf-8">
    <title>Live region test</title>
    <button id="save" onclick="document.getElementById('status').textContent = 'Saved ' + ++count">Save</button>
    <p id="status" role="status"></p>
    <button id="search" onclick="document.getElementById('none').hidden = false">Search</button>
    <p id="none" role="status" hidden>Nothing found</p>
    <p>Control, a live region a person edits: <span id="edit" role="status" contenteditable="true"></span></p>
    <script>var count = 0;</script>
    </html>

3. Activate "Save", twice.
4. Activate "Search".
5. As a control, insert text in the editable region as an edit (I used document.execCommand('insertText'), with the region focused).

In my run the buttons were activated through their AT-SPI action, and what Orca says was read in its debug log.

EXPECTED

Steps 3 and 4: an object:text-changed:insert event from an object whose container-live attribute is "polite". Orca says "Saved 1", "Saved 2", "Nothing found".

ACTUAL

Step 3: no AT-SPI event at all. Orca is silent.
Step 4: only object:children-changed events from the document (one remove, two add; the last add carries the status, already with its text "Nothing found"). No object:text-changed:insert. Orca is silent.
Step 5: object:text-changed:insert is emitted, with container-live "polite", and Orca presents the text. The listener and Orca therefore both work.

The attributes read on a status are right: live and container-live "polite", container-atomic "true", container-relevant "additions text", xml-roles "status".

Also silent, measured the same day in an application's page and not in the attached one: aria-live="polite" without a role, role="alert", an appended child element, a change of the text node's data, and text emptied then set again 100 ms later.

WHERE IT SEEMS TO BE LOST

Read on main and on webkitglib/2.54, 2026-12-26; not confirmed with a patched build.

- AXObjectCache.cpp queues the live region and posts AXNotification::LiveRegionChanged on the platforms that do not use AXLiveRegionManager.
- In atspi/AXObjectCacheAtspi.cpp, the switch of AXObjectCache::postPlatformNotification() has no case for LiveRegionChanged, nor for TextChanged: both reach "default: break;".
- The text-changed signals come from postTextStateChangePlatformNotification() and its siblings, which follow edits, not script changes.
- LayoutTests/platform/glib/TestExpectations skips accessibility/announcement-notification.html with the comment "AXObjectCache::announce not implemented."

A case for LiveRegionChanged may not be enough for step 4, where the region's text was there before it was shown.

RELATED

Bug 234637 exposed the live region attributes with ATSPI (fixed); it did not cover events. Bug 334498 is about the text content of block elements, not about live regions. I found no existing report of this one.
```

## What Kitokey can do without waiting

**The page's own defect is corrected in the page**: a sentence to create, that says how many meetings are found, written in a
status. It is heard at once where live regions work.

**For Linux, recommended by the study, not followed (see *Decision*): a deliverable of the shell** that says the page's status sentences through ATK's `notification` signal
on its GTK 3 window, once per sentence. The probe's window was heard by Orca this way, and another project reached the same
proposal [3]. To hold in its criteria: Orca's log says « Recherche… », « Aucune réunion trouvée. » and the new sentence; nothing
is said twice the day WebKitGTK is corrected. To read before it: the signal dates from ATK 2.50, and the ATK and Orca of Ubuntu
24.04 and Debian 13, which Kitokey supports, were not read.

Set aside: an editable status (above), and waiting for WebKitGTK alone, which leaves WCAG 2.2's 4.1.3 (AA) unmet on Linux until
a version not yet written reaches the distributions.

## What was not verified

- A person hearing it: no sound was made. What Orca would say is read in its log.
- Other versions of WebKitGTK, Orca or distributions, Ubuntu 24.04 and Debian 13 among them; the pages other than the search.
- The ATK signal sent from Kitokey's own window.

## Sources

Read on 2026-12-26. Orca was read as installed (51.2-1.fc45).

1. <https://github.com/WebKit/WebKit/blob/webkitglib/2.54/Source/WebCore/accessibility/AXObjectCache.cpp>
2. <https://github.com/WebKit/WebKit/blob/main/Source/WebCore/accessibility/atspi/AXObjectCacheAtspi.cpp>
3. <https://github.com/Runic-Artifex/runic-sdk/issues/318>
4. <https://github.com/WebKit/WebKit/blob/main/LayoutTests/platform/glib/TestExpectations>
