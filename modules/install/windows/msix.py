"""Run on Windows by scripts/release.sh, and by trial.ps1 for a later version: Kitokey-<version>-x64.msix,
made with the Windows SDK's MakePri and MakeAppx from AppxManifest.xml.in, identity.json, the seven programs and
Assets/ (D54). Unsigned: the Store signs what it publishes; outside it, whoever installs it signs it.
Refused while identity.json holds a placeholder (D102): the identity is Partner Center's, or there is no package.

Usage: msix.py <artefacts> <version> <out>
"""
import glob
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from xml.etree import ElementTree

import llm
import notices as owed

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.append(os.path.join(HERE, "..", "scripts"))
import programs
PROGRAMS = ("shell/kitokey.exe", "capture/kitokey-capture.exe",
            "transcription/kitokey-transcription.exe", "transcription/kitokey-voices.exe", "summary/kitokey-summary.exe", "export/kitokey-export.exe", "send/kitokey-send.exe")


def four_parts(version):
    """A package's version: the application's three numbers, then the 0 the Store keeps for itself."""
    if not re.fullmatch(r"\d+\.\d+\.\d+", version) or any(int(part) > 65535 for part in version.split(".")):
        raise ValueError(f"not three numbers under 65536: {version}")
    return f"{version}.0"


def identity():
    with open(os.path.join(HERE, "identity.json"), encoding="utf-8") as file:
        return json.load(file)


def refusal(who):
    """Why no package is made from this identity, or None: Partner Center's three values, or nothing."""
    if who.get("placeholder", True):
        return (f"msix: identity.json holds a placeholder ({who.get('name')}): paste the three values Partner Center's "
                "Product identity shows (Package/Identity/Name, Package/Identity/Publisher, "
                "Package/Properties/PublisherDisplayName) and set placeholder to false")
    empty = [key for key in ("name", "publisher", "publisher_display_name") if not who.get(key)]
    if empty:
        return f"msix: identity.json has no {', '.join(empty)}: Partner Center's Product identity gives each"
    return None


def manifest(version, who):
    with open(os.path.join(HERE, "AppxManifest.xml.in"), encoding="utf-8") as file:
        text = file.read()
    for key, value in (("NAME", who["name"]), ("VERSION", four_parts(version)), ("PUBLISHER", who["publisher"]),
                       ("PUBLISHER_DISPLAY_NAME", who["publisher_display_name"])):
        text = text.replace(f"@{key}@", value)
    return text


def notices(version, who):
    """What this package cannot do yet, for the run to say."""
    said = []
    if version.startswith("0."):
        said.append(f"version {four_parts(version)}: the Store refuses a first part 0, "
                    "the application's version must reach 1 before a submission")
    return said


def stage(artefacts, version, folder):
    """The package's content, as MakeAppx reads it."""
    os.makedirs(folder)
    for program in PROGRAMS:
        shutil.copy(os.path.join(artefacts, program), folder)
    assets = os.path.join(folder, "Assets")
    shutil.copytree(os.path.join(HERE, "Assets"), assets)
    # Without these two, Windows draws a plate behind the icon in the taskbar and Start: the mark is a tile of its own,
    # the same on a dark taskbar and on a light one.
    for name in os.listdir(assets):
        if ".targetsize-" in name:
            for form in ("unplated", "lightunplated"):
                shutil.copy(os.path.join(assets, name), os.path.join(assets, name.replace(".png", f"_altform-{form}.png")))
    # What the programs owe the authors of what they ship, beside them (D102).
    for source, name in owed.files(artefacts):
        shutil.copy(source, os.path.join(folder, name))
    # kitokey-llm and what it loads, beside the shell, which starts it (ADR-0020).
    for source, name in llm.laid(artefacts):
        shutil.copy(source, os.path.join(folder, name))
    # No program the shell starts is missing (D245).
    programs.refuse("windows", os.path.join(folder, "kitokey.exe"), os.listdir(folder))
    with open(os.path.join(folder, "AppxManifest.xml"), "w", encoding="utf-8") as file:
        file.write(manifest(version, identity()))


def sdk(tool):
    found = sorted(glob.glob(rf"C:\Program Files (x86)\Windows Kits\10\bin\10.*\x64\{tool}.exe"))
    if not found:
        sys.exit(f"msix: no Windows SDK's {tool}.exe under Windows Kits\\10\\bin")
    return found[-1]


def unindexed(dump, images):
    """The images, by their path in the package, that MakePri's dump of resources.pri does not name."""
    named = {value.text.replace("\\", "/").lower() for value in ElementTree.fromstring(dump).iter("Value") if value.text}
    return [image for image in images if image.lower() not in named]


def index(folder):
    """resources.pri, by which Windows finds an image's scales and sizes: without it, it reads none of them."""
    with tempfile.TemporaryDirectory() as work:
        # The images alone: MakePri would index the programs too.
        shutil.copytree(os.path.join(folder, "Assets"), os.path.join(work, "root", "Assets"))
        pri, dump = os.path.join(folder, "resources.pri"), os.path.join(work, "dump.xml")
        subprocess.run([sdk("makepri"), "new", "/pr", os.path.join(work, "root"), "/cf", os.path.join(HERE, "priconfig.xml"),
                        "/mn", os.path.join(folder, "AppxManifest.xml"), "/of", pri, "/o"], check=True, timeout=120)
        subprocess.run([sdk("makepri"), "dump", "/if", pri, "/of", dump, "/o"], check=True, timeout=120)
        with open(dump, "rb") as file:
            lost = unindexed(file.read(), sorted(f"Assets/{name}" for name in os.listdir(os.path.join(folder, "Assets"))))
    if lost:
        sys.exit(f"msix: resources.pri does not name {', '.join(lost)}: Windows would not find them")


def main(artefacts, version, out):
    refused = refusal(identity())
    if refused:
        sys.exit(refused)
    folder = os.path.join(out, f"msix-{version}")
    shutil.rmtree(folder, ignore_errors=True)
    stage(artefacts, version, folder)
    index(folder)
    path = os.path.join(out, f"Kitokey-{version}-x64.msix")
    subprocess.run([sdk("makeappx"), "pack", "/o", "/h", "SHA256", "/d", folder, "/p", path], check=True, timeout=600)
    shutil.rmtree(folder)
    for line in notices(version, identity()):
        print(f"::warning title=The Windows package::{line}")
    print(path)


if __name__ == "__main__":
    main(*sys.argv[1:4])
