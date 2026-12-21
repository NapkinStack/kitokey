"""Offers a build uploaded to App Store Connect to the internal testers on TestFlight (D140, criterion 1).

Usage: testflight.py <app's Apple ID> <build number>. The App Store Connect API key from the environment:
ASC_ISSUER, ASC_KEY_ID, ASC_KEY (the .p8's text). Waits for the build's processing (ASC_WAIT seconds, every
ASC_EVERY), then adds it to each internal group that does not already take every build. Prints, last, « offered
to: <groups> » or « not offered: <why> »; fails on a build Apple refused, or one never processed.
Apple's « Generating tokens for API requests », « List builds », « Add builds to a beta group ».
"""
import base64
import json
import os
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.parse
import urllib.request

API = os.environ.get("ASC_API", "https://api.appstoreconnect.apple.com")
WAIT, EVERY = int(os.environ.get("ASC_WAIT", "2400")), int(os.environ.get("ASC_EVERY", "30"))
BACKOFF = float(os.environ.get("ASC_BACKOFF", "2"))


def encoded(data):
    return base64.urlsafe_b64encode(data).rstrip(b"=").decode()


def token():
    """An ES256 token of 20 minutes, signed by openssl; its DER signature made the raw r ‖ s a JWT carries."""
    now = int(time.time())
    head = encoded(json.dumps({"alg": "ES256", "kid": os.environ["ASC_KEY_ID"], "typ": "JWT"}).encode())
    claims = encoded(json.dumps({"iss": os.environ["ASC_ISSUER"], "iat": now, "exp": now + 1200,
                                 "aud": "appstoreconnect-v1"}).encode())
    with tempfile.NamedTemporaryFile("w", suffix=".p8") as key:
        key.write(os.environ["ASC_KEY"])
        key.flush()
        der = subprocess.run(["openssl", "dgst", "-sha256", "-sign", key.name], input=f"{head}.{claims}".encode(),
                             capture_output=True, check=True).stdout
    # SEQUENCE { INTEGER r, INTEGER s }, each at most 33 bytes: back to 32 each.
    r_length = der[3]
    r = der[4:4 + r_length]
    s = der[6 + r_length:6 + r_length + der[5 + r_length]]
    return f"{head}.{claims}.{encoded(r.rjust(33, b'\0')[-32:] + s.rjust(33, b'\0')[-32:])}"


def asked(method, path, body=None):
    """One call, asked again on a 429 (after its Retry-After) or a 5xx, three times at most; any other error fails."""
    for attempt in range(3):
        request = urllib.request.Request(API + path, method=method, data=json.dumps(body).encode() if body else None,
                                         headers={"Authorization": f"Bearer {token()}", "Content-Type": "application/json"})
        try:
            with urllib.request.urlopen(request, timeout=60) as answer:
                said = answer.read()
            return json.loads(said) if said else None
        except urllib.error.HTTPError as error:
            if attempt == 2 or not (error.code == 429 or error.code >= 500):
                raise
            later = error.headers.get("Retry-After", "") if error.code == 429 else ""
            wait = int(later) if later.isdigit() else BACKOFF * 2 ** attempt
            print(f"{method} {path}: {error.code}, asked again in {wait} s", flush=True)
            time.sleep(wait)


apple_id, build = sys.argv[1], sys.argv[2]
query = urllib.parse.urlencode({"filter[app]": apple_id, "filter[version]": build,
                                "filter[preReleaseVersion.platform]": "MAC_OS"})
given = time.monotonic()
while True:
    found = asked("GET", f"/v1/builds?{query}")["data"]
    state = found[0]["attributes"]["processingState"] if found else "not yet listed"
    print(f"build {build}: {state}", flush=True)
    if state == "VALID":
        break
    if state in ("FAILED", "INVALID"):
        sys.exit(f"testflight.py: App Store Connect says build {build} is {state}")
    if time.monotonic() - given > WAIT:
        sys.exit(f"testflight.py: build {build} still {state} after {WAIT} s")
    time.sleep(EVERY)
if found[0]["attributes"].get("usesNonExemptEncryption") is None:
    print("not offered: export compliance not answered")
    sys.exit(0)
groups = [group for group in asked("GET", f"/v1/apps/{apple_id}/betaGroups?limit=200")["data"]
          if group["attributes"]["isInternalGroup"]]
if not groups:
    print("not offered: no internal group in App Store Connect")
    sys.exit(0)
for group in groups:
    if not group["attributes"]["hasAccessToAllBuilds"]:
        asked("POST", f"/v1/betaGroups/{group['id']}/relationships/builds",
              {"data": [{"type": "builds", "id": found[0]["id"]}]})
print("offered to: " + ", ".join(group["attributes"]["name"] for group in groups))
