"""The window's e2e: window (moved from e2e_window.py, D234)."""
from __future__ import annotations
import base64
import contextlib
import datetime as dt
import json
import os
import signal
import socket
import subprocess
import time
import wave
from pathlib import Path
from selenium import webdriver
from selenium.common.exceptions import NoSuchElementException, NoSuchWindowException, StaleElementReferenceException, WebDriverException
from selenium.webdriver.common.by import By
from selenium.webdriver.common.options import ArgOptions
from selenium.webdriver.remote.client_config import ClientConfig
from selenium.webdriver.remote.command import Command
from urllib3.exceptions import HTTPError, ReadTimeoutError
from e2e import report
from e2e.bar_finished import wait_finished
from e2e.report import check
from e2e.standins import BINARY, BROWSER, EXPORTER, HEARING, MEMORY, RECORDER, SENDER, SUMMARY, WORK, list_served


# A setting's tab chosen when it is not (D123): the tab of the panel that holds the element, clicked. Asked by its
# id, or by a CSS selector (arguments[1] true): the first match, or every match (arguments[2] true) when all lie in
# one hidden panel — a list asked across tabs chooses none; Settings itself shown, never opened by a lookup. One element
# asked inside « Général »'s folded « Avancé » — where D123 moved « Refaire la configuration » —: « Avancé » unfolded
# too. That one only: the other « Avancé » (a service's address, the summary's) stay as the scenario folds them (Z, CB).
REVEAL = ("let found = [];"
          " try { found = arguments[1] ? [...document.querySelectorAll(arguments[0])] : [document.getElementById(arguments[0])]; } catch (e) {}"
          " found = found.filter(Boolean); if (!arguments[2]) found = found.slice(0, 1);"
          " const panels = new Set(found.map((e) => e.closest('#settings [role=tabpanel]')));"
          " const p = panels.size === 1 ? [...panels][0] : null;"
          " const shown = document.getElementById('settings')?.getClientRects().length;"
          " if (p && p.hidden && shown) document.getElementById(p.getAttribute('aria-labelledby'))?.click();"
          " const fold = !arguments[2] && shown && found[0]?.closest('#general-advanced-panel[hidden]');"
          " if (fold) document.getElementById('general-advanced')?.click();"
          # A job's setup, shown as a person would: its way chosen (D149), never one that saves, or « Changer de modèle » pressed
          # (D223); the meetings' language unfolded from its own disclosure.
          " const ways = {'transcription-on-computer': 'transcription-change', 'transcription-away': 'transcription-online',"
          " 'minutes-away': 'minutes-online'};"
          " for (const box of new Set(shown ? found.map((e) => e.closest(Object.keys(ways).map((id) => `#${id}[hidden]`).join(', '))).filter(Boolean) : []))"
          " document.getElementById(ways[box.id])?.click();"
          " if (shown && found.some((e) => e.closest('#meetings-language-panel[hidden]'))) document.getElementById('meetings-language-toggle')?.click();")


def stop_from_small(browser) -> None:
    """Arrêter in the small window: the window goes with the recording, sometimes before the
    driver has answered the click."""
    try:
        browser.find_element(By.ID, "small-stop").click()
    except NoSuchWindowException:
        pass


def read(browser, reads):
    """What the page says, as it is: drawn again under the driver, it is read afresh (#409)."""
    for _ in range(5):
        try:
            return reads(browser)
        except StaleElementReferenceException:
            time.sleep(0.2)
    return reads(browser)


def wait_for(browser, holds, seconds: float = 10) -> bool:
    until = time.monotonic() + seconds
    while time.monotonic() < until:
        # The page drawn again between finding an element and reading it, or not yet drawn: not yet,
        # look again — as Selenium's WebDriverWait ignores NoSuchElementException. A file Kitokey sets aside
        # between « is it there » and its reading: the same.
        try:
            if holds(browser):
                return True
        except (NoSuchElementException, StaleElementReferenceException, FileNotFoundError):
            pass
        time.sleep(0.1)
    return False


def page_wide(browser, width: int, height: int) -> bool:
    """The window sized until its page is `width` CSS px wide: its frame takes a share of what is asked, so what is
    missing is asked for in turn. Read again after each asking: a window still at its screen's width when it is read
    (960 points at scale 2) had 1920 asked for 1440, and kept it."""
    inner = lambda b: b.execute_script("return innerWidth")
    asked = width
    for _ in range(4):
        browser.set_window_size(asked, height)
        if wait_for(browser, lambda b: inner(b) == width, 3):
            return True
        asked += width - inner(browser)
    return False


def free_port() -> int:
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


def descendants(pid: int) -> list[int]:
    """A process and every process under it, read in /proc: those still there."""
    found, ahead = [], [pid]
    while ahead:
        one = ahead.pop()
        found.append(one)
        with contextlib.suppress(OSError):
            for task in Path(f"/proc/{one}/task").iterdir():
                ahead += [int(child) for child in (task / "children").read_text().split()]
    return found


def listening(pids: list[int], port: int) -> bool:
    """Whether one of these processes is the one listening on 127.0.0.1:`port`: its socket, read in
    /proc, not whoever answers there (#943)."""
    wanted = f"0100007F:{port:04X}"
    sockets = {f"socket:[{row.split()[9]}]" for row in Path("/proc/net/tcp").read_text().splitlines()[1:]
               if row.split()[1] == wanted and row.split()[3] == "0A"}
    for pid in pids:
        # A descriptor may close while it is read (the listing's own, at least): skipped, not the process.
        with contextlib.suppress(OSError):
            for fd in Path(f"/proc/{pid}/fd").iterdir():
                with contextlib.suppress(OSError):
                    if os.readlink(fd) in sockets:
                        return True
    return False


def session(folder: Path, started: dt.datetime, minutes: float | None, files: dict[str, int], form: str = "v2") -> None:
    folder.mkdir(parents=True)
    record = {"contract": f"session-audio/{form}", "started": started.isoformat(timespec="seconds")}
    if minutes is not None:
        record["stopped"] = (started + dt.timedelta(minutes=minutes)).isoformat(timespec="seconds")
    record["sources" if form == "v1" else "tracks"] = {}
    (folder / "session.json").write_text(json.dumps(record))
    for name, size in files.items():
        (folder / name).parent.mkdir(parents=True, exist_ok=True)
        with open(folder / name, "wb") as made:
            made.truncate(size)


def playable(folder: Path, tracks: tuple[str, ...] = ("local",), frames: int = 96000) -> None:
    """A meeting's sound the window plays (D121 criterion 5: no player's card otherwise): each track a WAV as capture
    writes it, `frames` of silence (two seconds by default), its clock, named in session.json. Silence: a track's
    loudness is #1201's alone."""
    record = json.loads((folder / "session.json").read_text())
    for track in tracks:
        with wave.open(str(folder / f"{track}.wav"), "wb") as made:
            made.setnchannels(2)
            made.setsampwidth(3)
            made.setframerate(48000)
            made.writeframes(bytes(6 * frames))
        record["tracks"][track] = {"device": "Mic"}
    (folder / "clock.jsonl").write_text("".join(json.dumps({"track": track, "sample": 0, "at": 0.0}) + "\n" for track in tracks))
    (folder / "session.json").write_text(json.dumps(record))


def instances() -> list[int]:
    """The processes of the Kitokey under test, in this session alone: a run cut in shards plays the
    same binary in sessions side by side, each its own XDG_RUNTIME_DIR, and never ends another's (#862)."""
    session = f"XDG_RUNTIME_DIR={os.environ.get('XDG_RUNTIME_DIR', '')}".encode()
    found = []
    for process in Path("/proc").iterdir():
        try:
            if (process.name.isdigit() and os.readlink(process / "exe") == str(BINARY.resolve())
                    and session in (process / "environ").read_bytes().split(b"\0")):
                found.append(int(process.name))
        except OSError:
            pass
    return found


def single_instance_held() -> bool:
    """Whether a Kitokey still holds its single-instance name on this session's bus
    (`com.napkinstack.Kitokey.SingleInstance…`, tauri-plugin-single-instance): a start made meanwhile
    hands its arguments over to it and leaves, logging « shell.started », « shell.setup » and nothing else (#853). The
    name is held to the last instant of a Kitokey that is leaving, when /proc can no longer say it is
    one; and each session has its bus, so another shard's never counts."""
    listed = subprocess.run(["busctl", "--user", "--timeout=1", "list", "--no-legend"], capture_output=True, text=True).stdout
    return any(line.split()[0].startswith("com.napkinstack.Kitokey.SingleInstance") for line in listed.splitlines() if line.strip())


def bus_order(buses: list[str]) -> list[str]:
    """Connections oldest first, by the number the bus gave each — the toolkit's, opened at start, holds
    the menu —, never `busctl list`'s order: past :1.999 it sorts as text, and put first a later
    connection of Kitokey's that answers nothing, each ask then waiting out D-Bus's 25 s (#1411)."""
    return sorted(buses, key=lambda bus: [int(part) for part in bus[1:].split(".") if part.isdigit()])


def tray_asks(item: str, buses: list[str]) -> tuple[list[str], str]:
    """The buses to ask for a tray item's menu, and its path: the watcher lists an item as `bus@path`,
    that bus alone, or since GNOME's AppIndicator 66 as its path alone, then each of Kitokey's buses,
    oldest first (tests/e2e_tray.rs)."""
    named, _, path = item.rpartition("@")
    return ([named] if named else bus_order(buses)), path


def tray_entries() -> tuple[str, str, list[tuple[int, str]]]:
    """The tray's menu of the Kitokey under test, as the desktop reads it: its bus, its path, and
    each entry's number and words (D64)."""
    watcher = ["org.kde.StatusNotifierWatcher", "/StatusNotifierWatcher", "org.kde.StatusNotifierWatcher"]
    listed = subprocess.run(["busctl", "--user", "get-property", *watcher, "RegisteredStatusNotifierItems"],
                            capture_output=True, text=True).stdout
    ours = {str(pid) for pid in instances()}
    # The program's own buses; the bus is the one of ours that answers for its menu (tray_asks).
    names = subprocess.run(["busctl", "--user", "list", "--no-legend"], capture_output=True, text=True).stdout
    buses = [words[0] for words in (line.split() for line in names.splitlines())
             if len(words) > 1 and words[0].startswith(":") and words[1] in ours]
    for item in (word.strip('"') for word in listed.split() if "kitokey" in word):
        asked, path = tray_asks(item, buses)
        for bus in asked:
            answered = subprocess.run(["busctl", "--user", "--json=short", "--timeout=5", "call", bus, f"{path}/Menu",
                                       "com.canonical.dbusmenu", "GetLayout", "iias", "0", "--", "-1", "0"], capture_output=True, text=True)
            if answered.returncode == 0:
                break
            # Asked and silent: said, the bus named, rather than a click late for no reason seen.
            if "timed out" in answered.stderr:
                print(f"  tray: {bus} of Kitokey's did not answer for {path}/Menu within 5 s", flush=True)
        else:
            continue
        layout = answered.stdout
        entries: list[tuple[int, str]] = []

        def walk(node) -> None:
            node = node["data"] if isinstance(node, dict) and "data" in node else node
            number, props, children = node
            if "label" in props:
                entries.append((number, props["label"]["data"]))
            for child in children:
                walk(child)

        walk(json.loads(layout)["data"][1])
        return bus, path, entries
    return "", "", []


def tray_labels() -> list[str]:
    """The words of the tray's menu of the Kitokey under test (D64)."""
    return [label for _, label in tray_entries()[2]]


def tray_click(words: str) -> bool:
    """Clicks the tray's entry whose words begin so, as the desktop does (D60)."""
    bus, path, entries = tray_entries()
    number = next((n for n, label in entries if label.startswith(words)), None)
    if number is None:
        return False
    return subprocess.run(["busctl", "--user", "call", bus, f"{path}/Menu", "com.canonical.dbusmenu", "Event", "isvu",
                           str(number), "clicked", "s", "", "0"], capture_output=True).returncode == 0


RECORD_PRESSED = [0.0]


def record_pressed(act) -> object:
    """`act` presses « Démarrer » or « Arrêter », from the window or from the tray, once 0.6 s have passed since the last such
    press: within 500 ms Kitokey takes it for that one's double click and drops it (D68, `ask_recording`)."""
    time.sleep(max(0, RECORD_PRESSED[0] + 0.6 - time.monotonic()))
    try:
        return act()
    finally:
        RECORD_PRESSED[0] = time.monotonic()


def at_rest(browser) -> bool:
    """The recording ended and its button to press again. Pressed, the button leaves « Arrêter » at once, then waits, disabled,
    « Arrêt… », until the header is read anew, up to 1.2 s later: a click meanwhile does nothing, and the driver says nothing."""
    button = browser.find_element(By.ID, "record")
    return "live" not in button.get_attribute("class") and button.is_enabled()


class Window:
    """Kitokey with its window, for as long as the `with` lasts."""

    def __init__(self, sessions: Path, language: str, more: str = "", small: bool = False,
                 welcomed: bool = True, args: tuple[str, ...] = ("--window",), env: dict[str, str] | None = None,
                 scrollbars: bool = False) -> None:
        config = WORK / f"config-{language}-{sessions.name}"
        (config / "kitokey").mkdir(parents=True, exist_ok=True)
        self.file = config / "kitokey" / "settings.toml"
        # The full window, as the scenarios before D35 knew it; the small one, opened first, where asked.
        self.small = small
        opened = "" if small else 'window = "full"\n'
        # Set up already (D58): a scenario with no meeting yet is not met by the first run's assistant.
        greeted = "welcomed = true\n" if welcomed else ""
        self.args = list(args)
        self.scrollbars = scrollbars
        self.file.write_text(f'sessions = "{sessions}"\n{opened}{greeted}{more}')
        # Its home this run's folder: every folder of the scenarios is said from it (« Dossier personnel / … »), never
        # from the machine's root (#1297).
        self.env = dict(os.environ, HOME=str(WORK), XDG_CONFIG_HOME=str(config), XDG_DATA_HOME=str(WORK / "data"), XDG_STATE_HOME=str(WORK / "state"), LANGUAGE="")
        # A keyring of the scenario's, never the user's own.
        self.env.update(LANG=language, LC_ALL=language, KITOKEY_KEYRING="memory", KITOKEY_SUMMARY=str(SUMMARY), KITOKEY_EXPORT=str(EXPORTER), KITOKEY_TRANSCRIPTION=str(HEARING), KITOKEY_CAPTURE=str(RECORDER), KITOKEY_SEND=str(SENDER), KITOKEY_BROWSER=str(BROWSER))
        # As much memory wherever it is played: it decides which model is recommended (D226).
        self.env.update(KITOKEY_MEMORY=str(MEMORY))
        # The list of models Settings read again as they open: served here, never the published one (#1816).
        self.env.update(KITOKEY_REGISTRY=list_served().address)
        # The scenario's own, last: Kitokey's own engine stood in (`own_engine`), a stand-in's address.
        self.env.update(env or {})

    def __enter__(self) -> webdriver.Remote:
        # One Kitokey per session: one still leaving takes this start's arguments and this one
        # leaves, its session never opened (#510). Waited for.
        until = time.monotonic() + 20
        while (instances() or single_instance_held()) and time.monotonic() < until:
            time.sleep(0.1)
        port = self.start_driver()
        options = ArgOptions()
        options.set_capability("browserName", "wry")
        if self.scrollbars:
            # Scrollbars that take a place, as a desktop that always shows them has: WebKitWebDriver lays them over the page
            # whatever GNOME's setting, unless asked by its own option, which tauri-driver passes on as it is.
            options.set_capability("webkitgtk:browserOptions", {"binary": str(BINARY), "args": self.args, "useOverlayScrollbars": False})
        else:
            options.set_capability("tauri:options", {"application": str(BINARY), "args": self.args})
        # The driver answers once it is up: until then, connections are refused or cut.
        # A command the driver never answers breaks off after a minute, on the line that sent it —
        # four minutes for a GET or a DELETE, which urllib3 tries again three times —, never the
        # run's twenty minutes, silent (#510).
        address = f"http://127.0.0.1:{port}"
        for _ in range(50):
            try:
                self.browser = webdriver.Remote(address, options=options, client_config=ClientConfig(address, timeout=60))
                break
            except ReadTimeoutError:
                self.driver_process.terminate()
                self.driver_process.wait(timeout=10)
                failed = (f"tauri-driver opened no session in a minute; Kitokey's processes: {instances()},"
                          f" its single-instance name held: {single_instance_held()}")
                # The Kitokey this start launched ended with it: never left to hold the next start (#991).
                self.end_kitokey()
                raise RuntimeError(failed) from None
            except (WebDriverException, HTTPError):
                time.sleep(0.2)
        else:
            self.driver_process.terminate()
            self.driver_process.wait(timeout=10)
            self.end_kitokey()
            raise SystemExit("tauri-driver did not answer")
        # Settings in tabs (D123): a setting asked by its id is found in its tab, chosen first, as a person would.
        finding = getattr(self.browser, "find_element", None)
        findings = getattr(self.browser, "find_elements", None)

        def reveal(by, value, every):
            if by in (By.ID, By.CSS_SELECTOR) and value:
                self.browser.execute_script(REVEAL, value, by == By.CSS_SELECTOR, every)

        def find_in_its_tab(by=By.ID, value=None):
            reveal(by, value, False)
            return finding(by, value)

        def find_all_in_their_tab(by=By.ID, value=None):
            reveal(by, value, True)
            return findings(by, value)

        # A stand-in browser (tests/e2e_ports.rs) has no finding of its own: left as it is.
        if finding is not None:
            self.browser.find_element = find_in_its_tab
        if findings is not None:
            self.browser.find_elements = find_all_in_their_tab
        # Every click, pointer move and capture waits here for the recording bar to have finished growing (#1398, #1854).
        asked = getattr(self.browser, "execute", None)

        def execute(command, params=None):
            pointed = command == Command.W3C_ACTIONS and "pointerMove" in str(params)
            if pointed or command in (Command.CLICK_ELEMENT, Command.SCREENSHOT):
                wait_finished(self.browser, lambda: base64.b64decode(asked(Command.SCREENSHOT)["value"]))
            return asked(command, params)

        if asked is not None:
            self.browser.execute = execute
        # Whichever window opened: the small one at rest, or the full one's sections named.
        wait_for(self.browser, lambda b: b.find_elements(By.ID, "small-record") or b.execute_script("return document.getElementById('settings-link').textContent !== ''"))
        return self.browser

    def start_driver(self) -> int:
        """tauri-driver on two ports picked free, then released before it binds them, as Selenium picks
        them: another run on the machine may take one in between (#943). The driver says so, never by
        its code: its port taken, it ends, code 0, « can not listen to address »; its native port taken,
        it stays while its WebKitWebDriver ends, « FATAL: Unable to listen », the port answered by
        whoever holds it. So its output is kept, and the session asked only once its own processes
        listen on both ports; else it is started again on fresh ones, said with what it said — a
        collision the e2e's count sees —, and still taken the third time, the start fails naming it."""
        taken = []
        for _ in range(3):
            port, native = free_port(), free_port()
            said = WORK / f"tauri-driver-{port}.txt"
            with said.open("wb") as out:
                self.driver_process = subprocess.Popen(
                    ["tauri-driver", "--port", str(port), "--native-port", str(native)],
                    env=self.env,
                    stdout=out,
                    stderr=subprocess.STDOUT,
                    # Its own group: its WebKitWebDriver, even outliving it, ended with it on a start again.
                    start_new_session=True,
                )
            mine = [self.driver_process.pid]
            refused = lambda: [line for line in said.read_text(errors="replace").splitlines() if "listen" in line]
            until = time.monotonic() + 10
            while time.monotonic() < until and not refused():
                mine = sorted(set(mine) | set(descendants(self.driver_process.pid)))
                if self.driver_process.poll() is None and listening(mine, port) and listening(mine, native):
                    return port
                time.sleep(0.01)
            if not refused():
                # Neither taken nor up in ten seconds: said, then the session's own bounds say what it was (#510).
                print("    (tauri-driver neither refused nor listening in 10 s: the session asked as before — #943)")
                return port
            taken.append(refused()[0])
            print(f"    (tauri-driver's ports taken, started again on fresh ones: {taken[-1]} — #943)")
            # Its WebKitWebDriver outlives a driver whose own port was taken: both ended, by their group.
            with contextlib.suppress(ProcessLookupError):
                os.killpg(self.driver_process.pid, signal.SIGTERM)
            self.driver_process.wait(timeout=10)
        raise RuntimeError(f"tauri-driver's ports taken three times, each on fresh ones (#943): {taken}")

    def __exit__(self, *_) -> None:
        # Told to leave first: the driver's own quit stops it with no word, an error at its next start (D261).
        try:
            self.end_kitokey()
            with contextlib.suppress(WebDriverException, HTTPError):
                self.browser.quit()
        finally:
            self.driver_process.terminate()
            self.driver_process.wait(timeout=10)

    def end_kitokey(self) -> None:
        """A session that never answered leaves the Kitokey under test behind: ended, or it takes the next
        start's arguments and the next session never opens (#510). Only this binary's. On leaving a
        window, and on a start whose session never opened, which never reaches `__exit__` (#991)."""
        for pid in instances():
            try:
                os.kill(pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
        # Gone within a bound, its single-instance name released (#960): a Kitokey that does not end
        # on SIGTERM holds that name, and every later start of the shard hands over to it and raises
        # « no session in a minute ». Still there: said, by the scenario that left it, then killed.
        asked = time.monotonic()
        until = asked + 10
        while (instances() or single_instance_held()) and time.monotonic() < until:
            time.sleep(0.2)
        left = instances()
        # A slow end said, ended or not: what #961 and the stability measure read.
        if time.monotonic() - asked > 1:
            print(f"    (Kitokey's end after SIGTERM: {time.monotonic() - asked:.1f} s)")
        if left or single_instance_held():
            check(f"{report.PLAYING or 'a window outside a scenario'} left Kitokey {left} running 10 s after SIGTERM:"
                  " ended by SIGKILL (#960)", False, {"processes": left, "single-instance name held": single_instance_held()})
            for pid in left:
                try:
                    os.kill(pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
            # Gone before the next start: a process killed holds its name until it has ended.
            until = time.monotonic() + 5
            while (instances() or single_instance_held()) and time.monotonic() < until:
                time.sleep(0.1)


def asking_less_motion(window: Window) -> Window:
    """A window whose desktop asks for less motion, in the scenario's own settings, never the user's:
    WebKitGTK reads `org.gnome.desktop.interface enable-animations`, from a key file with this backend
    (`gtk-3.0/settings.ini` alone is not enough: the query stays false under Wayland)."""
    settings = Path(window.env["XDG_CONFIG_HOME"]) / "glib-2.0" / "settings"
    settings.mkdir(parents=True, exist_ok=True)
    (settings / "keyfile").write_text("[org/gnome/desktop/interface]\nenable-animations=false\n")
    window.env.update(GSETTINGS_BACKEND="keyfile")
    return window
