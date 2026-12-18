"""D134's second criterion, on CI's runner: the programs named, each seen running inside the sandbox.

    python3 sandboxed.py <seconds> <program>...

Watches the Mac's processes for at most <seconds>, and says of each program named, the first time it runs,
whether macOS sandboxes it, as `launchctl procinfo` says it (« sandboxed = » other than « no », and the
container it runs in; run with sudo, as CI's runner allows). A helper the shell starts may live a fraction of a second (kitokey-speech answers
and ends): the processes are read every 5 ms. Exits 0 once every program named was seen sandboxed.
"""

import ctypes
import subprocess
import sys
import time

system = ctypes.CDLL("/usr/lib/libSystem.B.dylib")
system.proc_listallpids.argtypes = [ctypes.c_void_p, ctypes.c_int]
system.proc_listallpids.restype = ctypes.c_int
system.proc_name.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_uint32]
system.proc_name.restype = ctypes.c_int


def running():
    """Each process of the Mac: its pid and its name."""
    pids = (ctypes.c_int * 16384)()
    count = system.proc_listallpids(pids, ctypes.sizeof(pids))
    name = ctypes.create_string_buffer(64)
    for pid in pids[: max(count, 0)]:
        if pid > 0 and system.proc_name(pid, name, ctypes.sizeof(name)) > 0:
            yield pid, name.value.decode(errors="replace")


def sandboxed(pid):
    """What launchctl says of the process: its sandbox and its container — none once it ended."""
    said = subprocess.run(["sudo", "-n", "launchctl", "procinfo", str(pid)], capture_output=True, text=True).stdout
    keys = ("sandboxed =", "container =")
    kept = dict(line.strip().split(" = ", 1) for line in said.splitlines() if line.strip().startswith(keys))
    return kept or None


def main():
    within, wanted = float(sys.argv[1]), set(sys.argv[2:])
    seen = {}
    end = time.monotonic() + within
    while time.monotonic() < end and not wanted <= seen.keys():
        for pid, name in running():
            if name not in wanted or name in seen:
                continue
            said = sandboxed(pid)
            # None: the process ended between the two reads; its next run is read instead.
            if not said:
                continue
            seen[name] = said.get("sandboxed", "no") != "no" and "container" in said
            print(f"{name} (pid {pid}): {said}", flush=True)
        time.sleep(0.005)
    for name in sorted(wanted - seen.keys()):
        print(f"{name}: never seen running within {within:g} s")
    sys.exit(0 if wanted <= seen.keys() and all(seen.values()) else 1)


if __name__ == "__main__":
    main()
