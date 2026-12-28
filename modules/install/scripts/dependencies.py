#!/usr/bin/env python3
"""The Rust dependencies of every program, held to dependencies/deny.toml by cargo-deny (D285).

  dependencies.py audit   every Cargo.lock under modules/: a known vulnerability, a version withdrawn, a licence
                          not accepted or a crate Kitokey left is refused
  dependencies.py test    the check itself: a case of each kind is refused, and for its own reason

CARGO_DENY names a cargo-deny already there; else the pinned one is fetched, its sum checked. `--offline` reads the
advisories and the crates already fetched.
"""
import concurrent.futures, datetime, hashlib, io, json, os, pathlib, re, subprocess, sys, tarfile, tempfile, tomllib, urllib.request

HERE = pathlib.Path(__file__).resolve().parent.parent
MODULES = HERE.parent
CONFIG = HERE / "dependencies" / "deny.toml"
VERSION = "0.22.3"
SUM = "f035cdae94653ba549241b4ef9e442b35649e9f7f5c1ee462381571763a9ff8c"
AGAIN = re.compile(r"read again on (\d{4}-\d{2}-\d{2})$")
LOCAL = """version = 4

[[package]]
name = "case"
version = "0.1.0"
dependencies = ["{name}"]

[[package]]
name = "{name}"
version = "{version}"
"""


def cargo_deny(folder):
    """The pinned program, or the one CARGO_DENY names."""
    if given := os.environ.get("CARGO_DENY"):
        return given
    name = f"cargo-deny-{VERSION}-x86_64-unknown-linux-musl"
    url = f"https://github.com/EmbarkStudios/cargo-deny/releases/download/{VERSION}/{name}.tar.gz"
    with urllib.request.urlopen(url, timeout=60) as answer:
        held = answer.read()
    if hashlib.sha256(held).hexdigest() != SUM:
        sys.exit(f"cargo-deny {VERSION}: its sum is not the one pinned")
    with tarfile.open(fileobj=io.BytesIO(held)) as archive:
        archive.extract(f"{name}/cargo-deny", folder, filter="data")
    return f"{folder}/{name}/cargo-deny"


def refused(program, manifest, offline, config=CONFIG):
    """What cargo-deny refuses in the lock file beside this manifest: (kind, crate, version, what it says)."""
    ran = subprocess.run(
        [program, "--format", "json", "--manifest-path", str(manifest), "--locked", *(["--offline"] if offline else []),
         "--config", str(config), "check", "advisories", "bans", "licenses"], capture_output=True, text=True, timeout=600)
    found, ended = set(), False
    for line in ran.stderr.splitlines():
        try:
            said = json.loads(line)
        except ValueError:
            continue
        fields = said.get("fields", {})
        ended |= said.get("type") == "summary"
        if fields.get("severity") == "error":
            crate = (fields.get("graphs") or [{}])[0].get("Krate", {})
            advisory = fields.get("advisory") or {}
            found.add((fields.get("code") or "error", crate.get("name", "?"), crate.get("version", "?"),
                       " ".join(filter(None, (advisory.get("id"), advisory.get("title") or fields.get("message"))))))
    # Neither a verdict nor a finding is no pass: cargo-deny did not read the lock file.
    if not ended or (ran.returncode != 0 and not found):
        sys.exit(f"{manifest}: cargo-deny did not end its reading\n{ran.stderr[-2000:]}")
    return sorted(found)


def exceptions(config, today):
    """The exceptions without a reason and its date, or whose date is past."""
    wrong = []
    for one in config["advisories"].get("ignore", []):
        name = (one.get("id") or one.get("crate")) if isinstance(one, dict) else one
        dated = AGAIN.search(one.get("reason", "")) if isinstance(one, dict) else None
        if not dated:
            wrong.append(f"{name}: an exception says why, and ends with « read again on YYYY-MM-DD »")
        elif datetime.date.fromisoformat(dated[1]) < today:
            wrong.append(f"{name}: this exception was to be read again on {dated[1]}")
    return wrong


def licences(config, notices):
    """The accepted licences are one list: what the notices accept, together, is what the check accepts."""
    held, asked = set(config["licenses"]["allow"]), set().union(*notices.values())
    return [f"{licence}: accepted by {', '.join(sorted(n for n, l in notices.items() if licence in l))}, not by deny.toml"
            for licence in sorted(asked - held)] + [f"{licence}: accepted by deny.toml, by no about.toml" for licence in sorted(held - asked)]


def audit(program, offline):
    config = tomllib.loads(CONFIG.read_text(encoding="utf-8"))
    notices = {str(path.parent.relative_to(MODULES)): set(tomllib.loads(path.read_text(encoding="utf-8"))["accepted"])
               for path in MODULES.glob("*/about.toml")}
    wrong = exceptions(config, datetime.date.today()) + licences(config, notices)
    locks = subprocess.run(["git", "-C", str(MODULES), "ls-files", "*Cargo.lock"], capture_output=True, text=True, check=True).stdout.split()
    if not locks:
        sys.exit("no lock file found")
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        read = pool.map(lambda lock: refused(program, (MODULES / lock).with_name("Cargo.toml"), offline), locks)
        for lock, found in zip(locks, read):
            print(f"{'FAIL' if found else 'ok  '}  {lock}")
            wrong += [f"{lock}: {kind}: {crate} {version}: {said}" for kind, crate, version, said in found]
    for line in wrong:
        print(f"  {line}")
    return 1 if wrong else 0


def case(folder, name, version, licence=None):
    """A program that needs one crate: the registry's, at this version, or one of its own under this licence."""
    root = pathlib.Path(folder, name)
    (root / "src").mkdir(parents=True)
    (root / "src" / "lib.rs").write_text("")
    needs = f'{{ path = "{name}" }}' if licence else f'"={version}"'
    (root / "Cargo.toml").write_text(
        f'[package]\nname = "case"\nversion = "0.1.0"\nedition = "2021"\npublish = false\n[dependencies]\n{name} = {needs}\n')
    if licence:
        (root / name / "src").mkdir(parents=True)
        (root / name / "src" / "lib.rs").write_text("")
        (root / name / "Cargo.toml").write_text(
            f'[package]\nname = "{name}"\nversion = "{version}"\nedition = "2021"\nlicense = "{licence}"\n')
        (root / "Cargo.lock").write_text(LOCAL.format(name=name, version=version))
    else:
        (root / "Cargo.lock").write_bytes((HERE / "dependencies" / "cases" / f"{name}.lock").read_bytes())
    return root / "Cargo.toml"


def test(program, offline):
    failed = 0

    def check(what, held, got):
        nonlocal failed
        print(f"  {'ok  ' if held else 'FAIL'}  {what}" + ("" if held else f"\n        got: {got}"))
        failed |= not held

    with tempfile.TemporaryDirectory() as folder:
        # Judged without the exceptions: one of them would let its case pass.
        bare = pathlib.Path(folder, "deny.toml")
        bare.write_text(re.sub(r"^ignore = \[.*?^\]", "ignore = []", CONFIG.read_text(encoding="utf-8"), flags=re.M | re.S), encoding="utf-8")
        check("the cases are judged without the exceptions", tomllib.loads(bare.read_text(encoding="utf-8"))["advisories"]["ignore"] == [], "some left")

        def kinds(*crate):
            got = refused(program, case(folder, *crate), offline, bare)
            return {(kind, name) for kind, name, _, _ in got}
        got = kinds("held", "1.0.0", "MIT")
        check("a crate under an accepted licence, with nothing against it, passes", got == set(), got)
        got = kinds("quick-xml", "0.38.4")
        check("a crate with a known vulnerability is refused", got == {("vulnerability", "quick-xml")}, got)
        got = kinds("pin-project-lite", "0.2.17")
        check("a version withdrawn is refused", got == {("yanked", "pin-project-lite")}, got)
        got = kinds("copyleft", "1.0.0", "GPL-3.0-only")
        check("a crate under a licence not accepted is refused", got == {("rejected", "copyleft")}, got)
        got = kinds("trash", "5.4.2", "MIT")
        check("a crate Kitokey left, its author having closed it, is refused", got == {("banned", "trash")}, got)
        unread = case(folder, "unread", "1.0.0", "MIT")
        unread.with_name("Cargo.lock").write_text("not a lock file")
        try:
            got = refused(program, unread, offline, bare)
        except SystemExit as said:
            got = str(said)
        check("a lock file cargo-deny cannot read is no pass", "did not end its reading" in got, got)
    day = datetime.date(2027, 1, 1)
    given = lambda *ignored: exceptions({"advisories": {"ignore": list(ignored)}}, day)
    check("an exception with its reason, read again later, is held", given({"id": "A", "reason": "why — read again on 2027-01-01"}) == [], "refused")
    check("an exception whose date is past is refused", len(given({"id": "A", "reason": "why — read again on 2026-12-31"})) == 1, "held")
    check("an exception without its date is refused", len(given({"id": "A", "reason": "why"}, "B")) == 2, "held")
    one = {"licenses": {"allow": ["MIT", "ISC"]}}
    check("one list of licences: the same in the check and the notices", licences(one, {"a": {"MIT"}, "b": {"ISC"}}) == [], "refused")
    check("a licence only one of them accepts is refused", len(licences(one, {"a": {"MIT", "GPL-3.0"}})) == 2, "held")
    return failed


if __name__ == "__main__":
    verbs = {"audit": audit, "test": test}
    if len(sys.argv) < 2 or sys.argv[1] not in verbs:
        sys.exit(__doc__)
    with tempfile.TemporaryDirectory() as tools:
        sys.exit(verbs[sys.argv[1]](cargo_deny(tools), "--offline" in sys.argv[2:]))
