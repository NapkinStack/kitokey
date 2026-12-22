"""Writes Kitokey.app's Info.plist and its French strings into <app>/Contents, for <version>.

What macOS shows when it asks for the microphone and for the sound the Mac plays is the
product's words (rule 1): English in the Info.plist, French in fr.lproj, both from words.json.
"""
import json
import os
import plistlib
import sys

app, version = sys.argv[1], sys.argv[2]
words = json.load(open(os.path.join(os.path.dirname(__file__), "words.json"), encoding="utf-8"))
contents = os.path.join(app, "Contents")
os.makedirs(os.path.join(contents, "Resources", "fr.lproj"), exist_ok=True)
info = {
    "CFBundleName": "Kitokey",
    "CFBundleInfoDictionaryVersion": "6.0",
    "CFBundleDisplayName": "Kitokey",
    "CFBundleIdentifier": "com.napkinstack.Kitokey",
    "CFBundleExecutable": "kitokey",
    "CFBundlePackageType": "APPL",
    "CFBundleShortVersionString": version,
    "CFBundleVersion": version,
    "CFBundleIconFile": "Kitokey",
    "CFBundleDevelopmentRegion": "en",
    "CFBundleLocalizations": sorted(words),
    "NSHighResolutionCapable": True,
    # What the App Store asks (D140): the least macOS, which each program is compiled for too, and the category.
    "LSMinimumSystemVersion": open(os.path.join(os.path.dirname(__file__), "minimum"), encoding="utf-8").read().strip(),
    "LSApplicationCategoryType": "public.app-category.productivity",
    # Export compliance (D140): HTTPS goes through macOS's own TLS, and the rest is authentication and integrity
    # (HMAC, SHA-2, minisign's signatures): exempt, so App Store Connect asks nothing at each build.
    "ITSAppUsesNonExemptEncryption": False,
    **words["en"],
}
with open(os.path.join(contents, "Info.plist"), "wb") as out:
    plistlib.dump(info, out)


def quoted(text):
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'


with open(os.path.join(contents, "Resources", "fr.lproj", "InfoPlist.strings"), "w", encoding="utf-8") as out:
    for key, text in words["fr"].items():
        out.write(f"{key} = {quoted(text)};\n")
