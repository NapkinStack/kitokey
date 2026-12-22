"""The window's e2e: report (moved from e2e_window.py, D234)."""
from __future__ import annotations
import contextlib
import time
import traceback


FAILED = []


# The scenario being played, named by `timed`: what a window that leaves its Kitokey running says it of (#960).
PLAYING = None


# The lines saying who made a version, as they read (D93): a model a list in its line is said by the
# option chosen — an element's text would hold every option of the list.
# A line as it is heard (D160): a list by the option it shows, a chip drawn as an image by its name — the whole sentence —,
# what is hidden from a screen reader not at all.
LINES = ("return [...document.querySelectorAll(arguments[0])].map((m) => [...m.childNodes]"
         ".map((n) => n.nodeType !== 1 ? n.textContent : n.getAttribute('aria-hidden') === 'true' ? ''"
         " : n.getAttribute('role') === 'img' ? n.getAttribute('aria-label') ?? ''"
         " : n.tagName === 'SELECT' ? n.options[n.selectedIndex]?.textContent ?? '' : n.textContent).join(''))")


# The page's one banner of refusals (D121 4b-2b): what it says, whether it is shown, its role, the design system's warning
# banner, above the tabs and beside them, never in the meeting's header.
PAGE_SAID = ("const s = document.getElementById('page-said'), c = document.querySelector('#meeting .columns');"
             " return s ? {text: s.innerText.trim(), shown: !s.hidden && s.getClientRects().length > 0, role: s.getAttribute('role'),"
             " banner: s.matches('.banner.warning'), head: !!s.closest('.meeting-head'),"
             " above: !!c && s.parentElement === c.parentElement && !!(s.compareDocumentPosition(c) & Node.DOCUMENT_POSITION_FOLLOWING)} : {}")


def page_said(browser) -> dict:
    return browser.execute_script(PAGE_SAID) or {}


def lines_seen(browser, selector: str) -> list[str]:
    """LINES as an element's text reads them on screen, as Selenium's `.text` did before a list sat in
    them: a no-break space a space, white space collapsed."""
    return [" ".join(line.replace("\xa0", " ").split()) for line in browser.execute_script(LINES, selector)]


def check(what: str, held: bool, got: object = "") -> None:
    print(f"  {'ok  ' if held else 'FAIL'}  {what}" + ("" if held else f"\n        got: {got}"))
    if not held:
        FAILED.append(what)


def timed(scenario):
    """A scenario, its time said after it, done or failed: where a run's minutes go (#862). One that
    raises is a FAIL named by it and by what it raised, its traceback under it, and the run goes on
    to the next: never a shard cut short, the checks after it hidden as « NOT RUN » (#949)."""
    def played(*args, **kwargs):
        global PLAYING
        began = time.monotonic()
        PLAYING = scenario.__name__
        try:
            return scenario(*args, **kwargs)
        except Exception as why:
            what = f"{scenario.__name__} raised {type(why).__name__}: {why}"
            print(f"  FAIL  {what}")
            print("".join(f"        {line}\n" for line in traceback.format_exc().splitlines()), end="")
            FAILED.append(what)
            return None
        finally:
            PLAYING = None
            print(f"    ({scenario.__name__}: {time.monotonic() - began:.1f} s)")
    return played


@contextlib.contextmanager
def section(title: str):
    """One of main()'s own sections, its title said (#957): one that raises is a FAIL named by its title and by
    what it raised, its traceback under it, and main() goes on to the next section — as `timed` does for a
    scenario (#949). Its time said after it, as a scenario's (#862)."""
    print(title)
    began = time.monotonic()
    try:
        yield
    except Exception as why:
        what = f"{title} raised {type(why).__name__}: {why}"
        print(f"  FAIL  {what}")
        print("".join(f"        {line}\n" for line in traceback.format_exc().splitlines()), end="")
        FAILED.append(what)
    finally:
        print(f"    ({title.split('.')[0]}: {time.monotonic() - began:.1f} s)")
