"""D259: a secret that signs, uploads or publishes is a GitHub environment's, limited to `main` and to `v*` tags: each
job that reads one names its environment, or names it for the very runs that read it, and nothing else reads one."""
import pathlib
import re
import sys

import yaml

# Each made by the decider with its limit (AGENTS.md): GitHub makes one it does not know at its first run, unlimited.
ENVIRONMENTS = {"app-store", "linux-packages", "signing-worker"}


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
    return [one for one in said if re.search(r"\bsecrets\b", re.sub(r"\bsecrets\.GITHUB_TOKEN\b", "", one))]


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
    ("one read under an environment nobody limited", {"environment": "new", "env": {"K": KEY}}, False),
    ("one read in more runs than its environment's", {"environment": ON_MAIN, "env": {"K": KEY}}, False),
    ("every secret at once", {"env": {"K": "${{ toJSON(secrets) }}"}}, False),
    ("every secret handed to another workflow", {"environment": "app-store", "secrets": "inherit"}, False),
):
    got = ungiven({"jobs": {"job": job}})
    check(f"{what}: {'held' if held else 'refused'} (D259)", (not got) == held, got)
got = ungiven({"env": {"K": KEY}, "jobs": {}})
check("one given to a whole workflow: refused (D259)", got, got)

workflows = sorted(pathlib.Path(sys.argv[1]).glob("*.y*ml"))
check("the workflows are there to read", workflows, sys.argv[1])
for path in workflows:
    got = ungiven(yaml.safe_load(path.read_text(encoding="utf-8")))
    check(f"{path.name}: its secrets are an environment's (D259)", not got, got)
sys.exit(failed)
