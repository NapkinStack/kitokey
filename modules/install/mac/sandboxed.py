"""D134's second criterion, on CI's runner: the programs named, each seen running inside the sandbox.

    python3 sandboxed.py <seconds> <program>...

Watches the Mac's processes for at most <seconds>, and says of each program named, the first time it runs,
whether macOS sandboxes it — `sandbox_check`, libsystem_sandbox's, asked with no operation: 1 when the
process runs in a sandbox. A helper the shell starts may live a fraction of a second (kitokey-speech answers
and ends): the processes are read every 5 ms. Exits 0 once every program named was seen sandboxed.
"""

import ctypes
import sys
import time

system = ctypes.CDLL("/usr/lib/libSystem.B.dylib")
system.sandbox_check.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_int]
system.sandbox_check.restype = ctypes.c_int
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


def main():
    within, wanted = float(sys.argv[1]), set(sys.argv[2:])
    seen = {}
    end = time.monotonic() + within
    while time.monotonic() < end and not wanted <= seen.keys():
        for pid, name in running():
            if name not in wanted or name in seen:
                continue
            answer = system.sandbox_check(pid, None, 0)
            # Below 0: the process ended between the two reads; its next run is read instead.
            if answer < 0:
                continue
            seen[name] = answer > 0
            print(f"{name} (pid {pid}): {'sandboxed' if seen[name] else 'NOT sandboxed'}", flush=True)
        time.sleep(0.005)
    for name in sorted(wanted - seen.keys()):
        print(f"{name}: never seen running within {within:g} s")
    sys.exit(0 if wanted <= seen.keys() and all(seen.values()) else 1)


if __name__ == "__main__":
    main()
