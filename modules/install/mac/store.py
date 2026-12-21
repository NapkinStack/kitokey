"""Writes the Mac App Store build's entitlements to stdout: the app's, plus its application and team identifiers
as the distribution profile grants them (Apple, « Creating distribution-signed code for macOS »).

Usage: store.py <app entitlements> <profile, decoded> <bundle id>. Refuses a profile made for another app.
"""
import plistlib
import sys

app, profile, bundle = sys.argv[1:4]
held = plistlib.load(open(app, "rb"))
granted = plistlib.load(open(profile, "rb"))["Entitlements"]
team = granted["com.apple.developer.team-identifier"]
identifier = granted["com.apple.application-identifier"]
if identifier != f"{team}.{bundle}":
    sys.exit(f"store.py: the profile is for {identifier}, not {team}.{bundle}")
held["com.apple.application-identifier"] = identifier
held["com.apple.developer.team-identifier"] = team
sys.stdout.buffer.write(plistlib.dumps(held))
