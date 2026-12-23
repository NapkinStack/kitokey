"""The recording bar as a person finds it when they press it: grown to what it shows, and drawn at that size.

Its window is resized after the page (`bar_fit`), and WebKitGTK draws the new size later still. In between, what the
driver aims at moves under its press (#1398), and a capture holds a bar cut across (#1854). Read here, once, for every
click, pointer move and capture (`Window`): a condition, never a time."""
from __future__ import annotations
import subprocess
import time
from e2e.report import check


# Null where there is no bar to see; else whether its window is as tall as what it shows — its page or the sound
# check's panel, as `bar.js` asks `bar_fit`, 720 at most (`BAR_TALLEST`) —, the same over two frames, and the box shown,
# in the picture's pixels.
READ = """
const done = arguments[0], bar = document.getElementById('small');
if (!bar || !document.body.classList.contains('small-window') || document.visibilityState === 'hidden') return done(null);
const read = () => {
  const panel = document.getElementById('check-sound'), pad = getComputedStyle(document.body), r = bar.getBoundingClientRect();
  const shown = Math.min(720, Math.ceil(Math.max(r.height, panel?.open ? panel.getBoundingClientRect().height : 0)));
  return { shown, given: innerHeight - parseFloat(pad.paddingTop) - parseFloat(pad.paddingBottom), x: r.x, y: r.y, width: r.width };
};
const a = read();
requestAnimationFrame(() => requestAnimationFrame(() => {
  const b = read(), d = devicePixelRatio;
  done({ still: a.shown === b.shown && a.given === b.given && Math.abs(b.shown - b.given) <= 1, shown: b.shown, given: b.given,
         box: [b.x, b.y, b.width, b.shown].map((n) => Math.round(n * d)) });
}));
"""


def drawn(picture: bytes, box: list[int]) -> bool:
    """Whether the picture holds the box down to its foot. What WebKitGTK has not drawn yet is pure black, as the clear
    room around the bar is; no theme's ground is. Its last rows, away from its round corners."""
    x, y, width, height = box
    said = subprocess.run(["magick", "png:-", "-crop", f"{width // 2}x3+{x + width // 4}+{y + height - 4}", "+repage",
                           "-format", "%h %[fx:maxima]", "info:"], input=picture, capture_output=True).stdout.decode().split()
    # A picture shorter than the box has no such rows: magick then answers for one pixel of its own.
    return len(said) == 2 and said[0] == "3" and float(said[1]) > 0


def wait_finished(browser, picture, seconds: float = 10) -> None:
    """Until the bar has finished growing and is drawn; at once where the window is not the bar. Never so: a FAIL."""
    until = time.monotonic() + seconds
    while True:
        read = browser.execute_async_script(READ)
        if read is None or read["still"] and drawn(picture(), read["box"]):
            return
        if time.monotonic() > until:
            check(f"the bar has finished growing, and is drawn, within {seconds:g} s (#1398, #1854)", False, read)
            return
        time.sleep(0.05)
