"""D259: a secret that signs, uploads or publishes is a GitHub environment's, limited to `main` and to `v*` tags: each
job that reads one names its environment, or names it for the very runs that read it, and nothing else reads one."""
import pathlib
import re
import subprocess
import sys

import yaml

# Each made by the decider with its limit (AGENTS.md): GitHub makes one it does not know at its first run, unlimited.
ENVIRONMENTS = {"app-store", "linux-packages", "signing-worker"}
SIGNER = ("KITOKEY_SIGNER_URL", "KITOKEY_SIGNER_SECRET")


def texts(node):
    """Every text under a node of the workflow, on one line each."""
    if isinstance(node, dict):
        node = list(node.values())
    if isinstance(node, list):
        return [text for one in node for text in texts(one)]
    return [" ".join(str(node).split())]


def readings(node):
    """The expressions that read a secret; the run's own token, limited by `permissions`, aside."""
    said = [one.strip() for text in texts(node) for one in re.findall(r"\$\{\{(.*?)\}\}", text)]
    return [one for one in said if re.search(r"(?i)\bsecrets\b", re.sub(r"(?i)\bsecrets\.GITHUB_TOKEN\b", "", one))]


def ungiven(workflow):
    """What reads a secret outside a known environment, and why."""
    wrong = ["the workflow, outside its jobs"] if readings({k: v for k, v in workflow.items() if k != "jobs"}) else []
    for name, job in workflow["jobs"].items():
        read = readings(job)
        if not read and "secrets" not in job:
            continue
        environment = job.get("environment", "")
        environment = " ".join(str(environment["name"] if isinstance(environment, dict) else environment).split())
        some = re.fullmatch(r"\$\{\{ (.+) && '([\w-]+)' \|\| '' \}\}", environment)
        if "secrets" in job:
            wrong.append(f"{name}: hands its secrets to another workflow")
        elif (some.group(2) if some else environment) not in ENVIRONMENTS:
            wrong.append(f"{name}: reads a secret, and its environment is « {environment} »")
        elif some:
            wrong += [f"{name}: reads « {one} » in other runs than its environment's" for one in read
                      if not re.fullmatch(re.escape(some.group(1)) + r" && secrets\.\w+ \|\| ''", one)]
    return wrong


def unstopped(workflow):
    """Each job that builds with the signing worker's secret, unless an earlier step stops the runs that lack it."""
    wrong = []
    for name, job in workflow["jobs"].items():
        steps = job.get("steps", [])
        builds = [n for n, step in enumerate(steps)
                  if "nstack release" in step.get("run", "") and set(SIGNER) <= set(step.get("env", {}))]
        if not builds:
            continue
        # The runs its environment is named for, and a release's package started by hand, which no other step refuses.
        # Under an environment that every run has, the step has no condition.
        some = re.search(r"\{\{ \(?(.+?)\)? && '", " ".join(job["environment"].split()))
        # YAML reads the key `on` as true.
        by_tag = "tag" in ((workflow[True].get("workflow_dispatch") or {}).get("inputs") or {})
        runs = some and some.group(1) + (" || inputs.tag != ''" if by_tag else "")
        if not any(step.get("if") == runs and step.get("env") == steps[builds[0]]["env"] and stops(step["run"])
                   for step in steps[:builds[0]]):
            wrong.append(name)
    return wrong


def stops(script):
    """Whether a step's script fails when either of the two is empty, and passes when both are given."""
    def ran(*given):
        done = subprocess.run(["bash", "-e", "-c", script], env=dict(zip(SIGNER, given)), capture_output=True)
        return done.returncode
    return ran("given", "given") == 0 and all(ran(*given) for given in (("", "given"), ("given", ""), ("", "")))


failed = False


def check(what, held, got=""):
    global failed
    print(f"  {'ok  ' if held else 'FAIL'}  {what}" + ("" if held else f"\n        got: {got}"))
    failed |= not held


MAIN = "github.ref == 'refs/heads/main'"
ON_MAIN = f"${{{{ {MAIN} && 'app-store' || '' }}}}"
KEY = "${{ secrets.KEY }}"
for what, job, held in (
    ("a job that reads no secret but the run's token", {"env": {"T": "${{ secrets.GITHUB_TOKEN }}"}}, True),
    ("a secret read under an environment", {"environment": "app-store", "env": {"K": KEY}}, True),
    ("one read in the runs of its environment",
     {"environment": ON_MAIN, "env": {"K": f"${{{{ {MAIN} && secrets.KEY || '' }}}}"}}, True),
    ("one read under no environment", {"steps": [{"env": {"K": KEY}}]}, False),
    ("one read under no environment, in capitals", {"env": {"K": "${{ SECRETS.KEY }}"}}, False),
    ("one read under an environment nobody limited", {"environment": "new", "env": {"K": KEY}}, False),
    ("one read in more runs than its environment's", {"environment": ON_MAIN, "env": {"K": KEY}}, False),
    ("every secret at once", {"env": {"K": "${{ toJSON(secrets) }}"}}, False),
    ("every secret handed to another workflow", {"environment": "app-store", "secrets": "inherit"}, False),
):
    got = ungiven({"jobs": {"job": job}})
    check(f"{what}: {'held' if held else 'refused'} (D259)", (not got) == held, got)
GIVEN = {name: f"${{{{ {MAIN} && secrets.{name} || '' }}}}" for name in SIGNER}
BUILD = {"run": "nstack release", "env": GIVEN}
URL, SECRET = (f': "${{{name}:?}}"\n' for name in SIGNER)
STOP = {"if": MAIN, "env": GIVEN, "run": URL + SECRET}
for what, environment, steps, held in (
    ("a build after its stop", ON_MAIN, [STOP, BUILD], True),
    ("one whose environment every run has", "app-store", [{"env": GIVEN, "run": URL + SECRET}, BUILD], True),
    ("one with no stop", ON_MAIN, [BUILD], False),
    ("one before its stop", ON_MAIN, [BUILD, STOP], False),
    ("a stop blind to the worker's address", ON_MAIN, [{**STOP, "run": SECRET}, BUILD], False),
    ("a stop blind to its secret", ON_MAIN, [{**STOP, "run": URL}, BUILD], False),
    ("a stop that stops every build", ON_MAIN, [{**STOP, "run": "false"}, BUILD], False),
    ("a stop skipped in some of the runs", ON_MAIN, [{**STOP, "if": "false"}, BUILD], False),
):
    got = unstopped({True: {}, "jobs": {"job": {"environment": environment, "steps": steps}}})
    check(f"{what}: {'held' if held else 'refused'} (D259)", (not got) == held, got)
got = ungiven({"env": {"K": KEY}, "jobs": {}})
check("one given to a whole workflow: refused (D259)", got, got)

workflows = sorted(pathlib.Path(sys.argv[1]).glob("*.y*ml"))
check("the workflows are there to read", workflows, sys.argv[1])
built = []
for path in workflows:
    workflow = yaml.safe_load(path.read_text(encoding="utf-8"))
    got = ungiven(workflow)
    check(f"{path.name}: its secrets are an environment's (D259)", not got, got)
    if any(name in path.read_text(encoding="utf-8") for name in SIGNER):
        built.append(path.name)
        # Which runs must be given the secret is read in the environment: judged once each job names its own.
        got = got or unstopped(workflow)
        check(f"{path.name}: a build that must ask the signing worker and lacks its secret stops (D259)", not got, got)
check("the Mac's, Ubuntu's and Windows' builds ask the signing worker",
      built == ["macos-app.yml", "ubuntu-app.yml", "windows-app.yml"], built)
sys.exit(failed)
