"""#2064: when each system's package is built, one rule for the four, read in the workflows: for an event and the files it
changes, the workflows that start, the jobs that run in them and the environments whose secrets they may read."""
import pathlib
import re
import subprocess
import sys

import yaml

FLOWS = pathlib.Path(sys.argv[1])
# The file each recipe reads the version in.
VERSION, = {file for name in ("copr.yml", "ppa.yml", "ubuntu-app.yml", "windows-app.yml")
            for file in re.findall(r"jq -r \.version (\S+\.json)", (FLOWS / name).read_text(encoding="utf-8"))}
# Each system's workflow, and the job that builds its package.
PACKAGES = {"copr.yml": "built", "macos-app.yml": "app", "ppa.yml": "built", "ubuntu-app.yml": "app", "windows-app.yml": "app"}
CALLER = "packages.yml"
failed = False


def check(what, held, got=""):
    global failed
    print(f"  {'ok  ' if held else 'FAIL'}  {what}" + ("" if held else f"\n        got: {got}"))
    failed |= not held


def flow(name):
    path = FLOWS / name
    return yaml.safe_load(path.read_text(encoding="utf-8")) if path.exists() else {True: {}, "jobs": {}}


def matches(patterns, file):
    """GitHub's `paths`: « * » stops at a slash, « ** » does not, the last pattern that matches decides, « ! » refuses."""
    held = False
    for pattern in patterns:
        shape = re.escape(pattern.lstrip("!")).replace(r"\*\*", ".*").replace(r"\*", "[^/]*")
        if re.fullmatch(shape, file):
            held = not pattern.startswith("!")
    return held


def said(expression, event):
    """What GitHub makes of a condition, for the few words these workflows use; a name the event lacks is empty."""
    expression = re.sub(r"^\$\{\{(.*)\}\}$", r"\1", " ".join(str(expression).split()))
    code = expression.replace("&&", " and ").replace("||", " or ")
    code = re.sub(r"!(?!=)", " not ", code)
    code = re.sub(r"\b(?:github|inputs|needs)(?:\.[\w*-]+)+", lambda name: repr(event.get(name[0], "")), code)
    return eval(code.strip(), {"__builtins__": {}, "contains": lambda all, one: one in all, "cancelled": lambda: False})


def starts(workflow, event, files):
    """Whether the workflow's own `on` starts it (YAML reads that key as true)."""
    on, name = workflow[True], event["github.event_name"]
    if name not in on:
        return False
    given = on[name] or {}
    if name == "push":
        tag = event["github.ref"].startswith("refs/tags/")
        if tag != ("tags" in given) or not tag and "main" not in given.get("branches", ["main"]):
            return False
        if tag:
            return True
    if name == "pull_request" and event["github.event.action"] not in given.get("types", ["opened", "synchronize", "reopened"]):
        return False
    return "paths" not in given or any(matches(given["paths"], file) for file in files)


def jobs(workflow, event):
    """The jobs that run, and the environment each has."""
    return {name: job.get("environment", "") and (said(job["environment"], event) if "${{" in job["environment"]
                                                  else job["environment"])
            for name, job in workflow["jobs"].items() if "if" not in job or said(job["if"], event)}


def ran(event, files=()):
    """Each package workflow the event runs, by its own `on` or called by packages.yml: its jobs and environments."""
    found = {name: jobs(flow(name), event) for name in PACKAGES if starts(flow(name), event, files)}
    caller = flow(CALLER)
    if starts(caller, event, files) and "asked" in jobs(caller, event):
        asked = {**event, "needs.asked.outputs.build": "true"}
        for name, job in caller["jobs"].items():
            if name in jobs(caller, asked) and pathlib.Path(job.get("uses", "")).name in PACKAGES:
                called = pathlib.Path(job["uses"]).name
                found[called] = jobs(flow(called), event)
    return found


def pull(action="synchronize", label=""):
    return {"github.event_name": "pull_request", "github.event.action": action, "github.event.label.name": label,
            "github.ref": "refs/pull/1/merge"}


MAIN = {"github.event_name": "push", "github.ref": "refs/heads/main"}
TAG = {"github.event_name": "push", "github.ref": "refs/tags/v1.3.0"}
NIGHT = {"github.event_name": "schedule", "github.ref": "refs/heads/main"}
every = set(PACKAGES)

check("« * » stops at a slash, « ** » does not, « ! » refuses", [
    matches(["a/*"], "a/b/c"), matches(["a/**"], "a/b/c"), matches(["a/**", "!a/b/**"], "a/b/c")] == [False, True, False])
# All the repository holds but install, the package workflows and the version: whatever an ordinary change touches.
ORDINARY = [file for file in subprocess.run(["git", "ls-files"], cwd=FLOWS.resolve().parent.parent, capture_output=True,
                                            text=True, check=True).stdout.splitlines()
            if not file.startswith("modules/install/") and file != VERSION
            and file not in [f".github/workflows/{name}" for name in PACKAGES]]
check("the repository's files are read", len(ORDINARY) > 100, len(ORDINARY))
got = ran(pull(), ORDINARY)
check("an ordinary pull request builds no package", not got, got)
for file in (VERSION, "modules/install/kitokey.spec", "modules/install/ppa/debian/rules"):
    got = ran(pull(), ORDINARY + [file])
    check(f"a pull request changing {file} builds each system's",
          {name for name in got if PACKAGES[name] in got[name]} == every, got)
for name in PACKAGES:
    got = ran(pull(), [f".github/workflows/{name}"])
    check(f"one changing {name} builds its own", set(got) == {name} and PACKAGES[name] in got[name], got)
for event, what in ((pull("labeled", "packages"), "the label « packages »"), (NIGHT, "the night")):
    got = ran(event)
    check(f"{what} builds each system's", {name for name in got if PACKAGES[name] in got[name]} == every, got)
got = ran(pull("labeled", "e2e-github"), [VERSION, "modules/install/kitokey.spec"])
check("another label builds none", not got, got)
caller = flow(CALLER)
group = str(caller.get("concurrency", {}).get("group"))
check("nor does it cancel what « packages » started", "github.event.label.name" in group, group)
for name in PACKAGES:
    group = flow(name).get("concurrency", {})
    check(f"{name}: a build asked by the label, or the night's, and one started by a change do not cancel each other",
          "github.workflow" in str(group.get("group")) and "github.ref" in str(group.get("group"))
          and group.get("cancel-in-progress") == "${{ github.event_name == 'pull_request' }}", group)
    check(f"{name}: started by hand too", "workflow_dispatch" in flow(name)[True], list(flow(name)[True]))
got = ran(MAIN, ORDINARY + ["modules/install/kitokey.spec"])
check("a push to main builds none", not got, got)
got = ran(MAIN, [VERSION])
check("but the version's, the Mac's app, which TestFlight and the release's symbols take",
      set(got) == {"macos-app.yml"} and got["macos-app.yml"].get("app") == "app-store", got)
got = ran(TAG)
check("a tag publishes from Copr and the PPA, with their secrets",
      {name: jobs_run.get({"copr.yml": "copr", "ppa.yml": "release"}.get(name)) for name, jobs_run in got.items()}
      == {"copr.yml": "linux-packages", "ppa.yml": "linux-packages"}
      and not any("built" in jobs_run for jobs_run in got.values()), got)
for event, what in ((pull(), "a pull request"), (pull("labeled", "packages"), "the label"), (NIGHT, "the night")):
    got = {f"{name}: {job}": given for name, jobs_run in ran(event, [VERSION]).items() for job, given in jobs_run.items() if given}
    check(f"{what} reads no environment's secret", not got, got)
told = caller["jobs"].get("tell", {})
check("the night's red is read in every other job", set(told.get("needs", [])) == set(caller["jobs"]) - {"tell"}, told)
for event, results, wanted in ((NIGHT, ["success", "failure"], True), (NIGHT, ["success", "cancelled"], True),
                               (NIGHT, ["success", "skipped"], False), (pull("labeled", "packages"), ["failure"], False)):
    got = "tell" in jobs(caller, {**event, "needs.*.result": results})
    check(f"{event['github.event_name']}, {' and '.join(results)}: {'an issue says it' if wanted else 'no issue'}", got == wanted, got)
check("ten jobs at once at most", len(caller["jobs"]) <= 10, len(caller["jobs"]))
sys.exit(failed)
