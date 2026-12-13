"""kitokey-llm on Windows (ADR-0020, D142): llama.cpp's own build of llm/PIN's tag for Vulkan, x64 — its
zip's sum checked first, nothing laid otherwise —, laid in <out> as build.py and msix.py take it: the
server as kitokey-llm.exe, the libraries it loads, and Microsoft's C++ runtime it links, laid beside it
(app-local, as Microsoft's redistribution terms allow): Kitokey's own programs link theirs statically,
and a Windows without the runtime installed would not start it. Its notices, which llm/notices.sh wrote
from the same tag's source, get OpenMP's licence and the runtime's name. Run on Windows by
scripts/release.sh.

Usage: llm.py <out> <downloads>
"""
import glob
import hashlib
import os
import re
import shutil
import subprocess
import sys
import urllib.request
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
NOTICES = "THIRD-PARTY-NOTICES-kitokey-llm.txt"
# The server, then what it loads: llama.cpp's libraries, ggml's and its backends — Vulkan, and the
# processor's for each instruction set, chosen at run time —, OpenMP's. Not ggml-rpc.dll: no server elsewhere.
SERVER = "llama-server.exe"
KEPT = re.compile(r"(llama-server-impl|llama|llama-common|mtmd|ggml|ggml-base|ggml-vulkan|ggml-cpu-[\w-]+|libomp)\.dll")
# Microsoft's C++ runtime, as every library of the zip imports it.
RUNTIME = ("msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll")


def pin():
    with open(os.path.join(HERE, "..", "llm", "PIN"), encoding="utf-8") as file:
        return dict(re.findall(r"^(\w+)=(\S+)$", file.read(), re.M))


def lay(archive, out, runtime, sha256=None):
    """The zip's server and libraries, and the runtime found in <runtime>, into <out>."""
    with open(archive, "rb") as file:
        got = hashlib.sha256(file.read()).hexdigest()
    if got != (sha256 or pin()["windows_sha256"]):
        sys.exit(f"llm: {archive} is not llama.cpp's zip llm/PIN names: its sum is {got}")
    with zipfile.ZipFile(archive) as zipped:
        for name in zipped.namelist():
            if name == SERVER or KEPT.fullmatch(name):
                with zipped.open(name) as source, open(os.path.join(out, "kitokey-llm.exe" if name == SERVER else name), "wb") as target:
                    shutil.copyfileobj(source, target)
        openmp = zipped.read("LICENSE-LLVM-OpenMP").decode("utf-8")
    for name in RUNTIME:
        shutil.copy(os.path.join(runtime, name), out)
    with open(os.path.join(out, NOTICES), "a", encoding="utf-8") as file:
        file.write(f"\n==== LICENSE-LLVM-OpenMP (libomp.dll)\n\n{openmp}\n")
        file.write(f"\n==== {', '.join(RUNTIME)}\n\nMicrosoft Visual C++ Redistributable, laid beside kitokey-llm.exe under "
                   "Microsoft's distributable code terms of Visual Studio.\n")


def laid(artefacts):
    """(the file to read, its name in the package), for each file of kitokey-llm named here — the server, the
    libraries KEPT names, the runtime —, never another file of the folder; its notices notices.py names."""
    folder = os.path.join(artefacts, "llm")
    return [(os.path.join(folder, name), name) for name in sorted(os.listdir(folder))
            if name == "kitokey-llm.exe" or KEPT.fullmatch(name) or name in RUNTIME]


def runtime():
    """The runtime's folder in the newest Visual Studio installed, as Microsoft's vswhere finds it."""
    vswhere = os.path.join(os.environ.get("ProgramFiles(x86)", r"C:\Program Files (x86)"), "Microsoft Visual Studio", "Installer", "vswhere.exe")
    studio = subprocess.run([vswhere, "-latest", "-products", "*", "-property", "installationPath"],
                            capture_output=True, text=True, check=True, timeout=60).stdout.strip()
    found = sorted(glob.glob(os.path.join(studio, "VC", "Redist", "MSVC", "*", "x64", "Microsoft.VC*.CRT")))
    if not found:
        sys.exit(f"llm: no C++ runtime under {studio}\\VC\\Redist\\MSVC")
    return found[-1]


def main(out, downloads):
    known = pin()
    os.makedirs(downloads, exist_ok=True)
    archive = os.path.join(downloads, known["windows_zip"])
    if not os.path.isfile(archive):
        url = f"https://github.com/ggml-org/llama.cpp/releases/download/{known['tag']}/{known['windows_zip']}"
        # Bounded: a stalled server fails the release, said, instead of holding it.
        with urllib.request.urlopen(url, timeout=60) as answer, open(archive + ".part", "wb") as file:
            shutil.copyfileobj(answer, file)
        os.replace(archive + ".part", archive)
    lay(archive, out, runtime())
    print(os.path.join(out, "kitokey-llm.exe"))


if __name__ == "__main__":
    main(*sys.argv[1:3])
