"""Kitokey started as its user starts it, in the e2e's container (D80): with its window, as the
applications' menu starts it, on a display of its own, driven by WebKitWebDriver as the shell's
window e2e drives it. It asks the window's own list of meetings, prints it, and quits Kitokey.

Run as the user, under a display and a session bus: `python3 start-as-user.py <driver>`. Prints
one line of JSON: the meetings' folder Kitokey reads, the meetings it lists there, those whose sound
its page played, and the bytes of models it still has to download. `started`, which starts and quits
it, is minutes-fit.py's too.
"""

import contextlib
import json
import os
import signal
import subprocess
import sys
import time
import urllib.error
import urllib.request

PORT = 4444
BASE = f"http://127.0.0.1:{PORT}"


def call(method: str, path: str, body: object | None = None, wait: float = 60) -> dict:
    data = None if body is None else json.dumps(body).encode()
    request = urllib.request.Request(BASE + path, data=data, method=method, headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(request, timeout=wait) as answer:
        return json.load(answer)


# A command of the window's, asked as its page asks it.
INVOKED = (
    "const [command, given, done] = arguments;"
    "window.__TAURI__.core.invoke(command, given)"
    ".then(answer => done({answer})).catch(error => done({error: JSON.stringify(error)}));"
)
# A sound played in the page, as its player does, but muted: heard to go on past half a second, or why not.
PLAYED = (
    "const [url, done] = arguments; const audio = new Audio(url); audio.muted = true;"
    "const end = (said) => { clearInterval(tick); clearTimeout(late); audio.pause(); done(said); };"
    "const tick = setInterval(() => { if (audio.currentTime > 0.5) end({answer: audio.duration}); }, 50);"
    "const late = setTimeout(() => end({error: `still at ${audio.currentTime} s after 20 s`}), 20000);"
    "audio.addEventListener('error', () => end({error: audio.error.message || `code ${audio.error.code}`}));"
    "audio.play().catch(error => end({error: String(error)}));"
)


@contextlib.contextmanager
def driven(driven_by: str):
    """Kitokey with its window open: gives `run`, a script of the page's and its arguments, for its answer."""
    driver = subprocess.Popen([driven_by, f"--port={PORT}"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        for _ in range(100):
            try:
                call("GET", "/status", wait=2)
                break
            except (urllib.error.URLError, ConnectionError):
                time.sleep(0.1)
        # As tauri-driver asks it of WebKitWebDriver: the program, and its arguments.
        options = {"binary": "/usr/bin/kitokey", "args": ["--window"]}
        session = call("POST", "/session", {"capabilities": {"alwaysMatch": {"webkitgtk:browserOptions": options}}}, wait=120)
        number = session["value"]["sessionId"]

        def run(script: str, *given: object) -> dict:
            try:
                said = call("POST", f"/session/{number}/execute/async", {"script": script, "args": given})["value"]
            except urllib.error.HTTPError as error:
                return {"error": f"HTTP {error.code}"}
            return said if isinstance(said, dict) else {"error": str(said)}

        yield run
    finally:
        driver.send_signal(signal.SIGTERM)
        driver.wait(timeout=30)
        # No window is no reason for Kitokey to leave: it stays in the tray until quit (D35).
        subprocess.run(["pkill", "-TERM", "-x", "kitokey"], check=False)
        for _ in range(100):
            if subprocess.run(["pgrep", "-x", "kitokey"], stdout=subprocess.DEVNULL).returncode != 0:
                break
            time.sleep(0.1)
        os.sync()


def asked(run, command: str, given: dict) -> object:
    """A command's answer; asked again for 30 s while the window is not ready, or it refuses."""
    said = None
    for _ in range(60):
        said = run(INVOKED, command, given)
        if "answer" in said:
            return said["answer"]
        time.sleep(0.5)
    raise RuntimeError(f"{command}: {said}")


@contextlib.contextmanager
def started(driven_by: str):
    """Kitokey with its window open: gives `invoke`, a command of the window's asked as its page asks it."""
    with driven(driven_by) as run:
        yield lambda command, **given: asked(run, command, given)


def seen(run) -> dict:
    """What a person finds there: their folder, their meetings, those that play, the models left to download."""
    listing = asked(run, "listed", {})
    played = []
    for session in listing["sessions"]:
        name = session["folder"].rsplit("/", 1)[-1]
        sound = asked(run, "opened", {"name": name})["listen"]
        said = run(PLAYED, sound) if sound else {}
        if "answer" in said:
            played.append(session["folder"])
        elif sound:
            print(f"{name} does not play: {said}", file=sys.stderr)
    makings = asked(run, "makings", {})
    return {
        "folder": listing["folder"],
        "meetings": [session["folder"] for session in listing["sessions"]],
        "played": played,
        "to_download": makings["first_bytes"] + makings["coming_bytes"],
    }


if __name__ == "__main__":
    with driven(sys.argv[1]) as run:
        print(json.dumps(seen(run)))
