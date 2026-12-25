"""The manifest's `e2e` (ADR-0028): GitHub's run of the shell's whole e2e, judged for this commit.

    nstack e2e shell                      GitHub's run of HEAD, started by the label « e2e-github »
    KITOKEY_E2E=local nstack e2e shell    the same scenarios played on this computer (scripts/headless.sh)

Refused: no run, one of another commit or workflow, not finished, not successful, or whose text and
logs cannot be had; and GitHub away. It never plays here by itself: the refusal gives the command.
The run's address, commit and attempt are printed; what it left goes where nstack reads it
($NSTACK_EVIDENCE), as if it had been played here. The last run of the commit counts; a red one
before it is said. A partial run (KITOKEY_E2E_ONLY) is always played here, and so is what GitHub's own
« Module checks » asks, on a runner with no GNOME, where headless.sh says it is not run.
"""

from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

WORKFLOW = ".github/workflows/e2e.yml"
ARTEFACT = "e2e-1"  # what the workflow's `verdict` job leaves


class Refused(Exception):
    pass


def said(*command: str, seconds: int = 60) -> str:
    try:
        done = subprocess.run(command, capture_output=True, text=True, timeout=seconds)
    except (OSError, subprocess.TimeoutExpired) as error:
        raise Refused(f"`{command[0]}` did not answer: {error}") from error
    if done.returncode:
        raise Refused(f"`{' '.join(command[:3])}` failed: {done.stderr.strip() or done.returncode}")
    return done.stdout


def run_of(commit: str) -> dict:
    """GitHub's last run of this commit, finished and successful."""
    asked = f"repos/{{owner}}/{{repo}}/actions/workflows/{Path(WORKFLOW).name}/runs?head_sha={commit}&per_page=100"
    runs = [
        run
        for run in json.loads(said("gh", "api", asked))["workflow_runs"]
        # Skipped: started by another label, it played nothing.
        if run["head_sha"] == commit and run["path"] == WORKFLOW and run["conclusion"] != "skipped"
    ]
    if not runs:
        raise Refused(f"commit {commit}: GitHub has no run of it by {WORKFLOW}")
    last, *before = sorted(runs, key=lambda run: (run["created_at"], run["id"]), reverse=True)
    print(f"e2e: judged on GitHub, not played here: {last['html_url']}, attempt {last['run_attempt']}, commit {commit}")
    for run in before:
        if run["conclusion"] != "success":
            print(f"    {run['conclusion'] or run['status']} before it: {run['html_url']}")
    if last["status"] != "completed":
        raise Refused(f"the run is not finished: {last['status']}")
    if last["conclusion"] != "success":
        raise Refused(f"the run is not successful: {last['conclusion']}")
    return last


def fetched(run: dict, out: Path, evidence: Path) -> None:
    """What the run left, put where a run played here leaves it."""
    with tempfile.TemporaryDirectory() as folder:
        said("gh", "run", "download", str(run["id"]), "-n", ARTEFACT, "-D", folder, seconds=600)
        left = Path(folder)
        text = left / "e2e.txt"
        lines = text.read_text(errors="replace").splitlines() if text.is_file() else []
        if not lines or lines[-1] != "e2e: passed":
            raise Refused("its text does not end by « e2e: passed »")
        if not any(left.glob("e2e/logs/*.jsonl")):
            raise Refused("no log in what the run left: nothing for nstack to read")
        shutil.copytree(left / "e2e", evidence, dirs_exist_ok=True)
        shutil.copytree(left, out, dirs_exist_ok=True, ignore=lambda at, _: ["e2e"] if at == folder else [])
    print(f"    {sum(line.startswith('  ok ') for line in lines)} checks ok; its text and logs are in {out}")


def main() -> int:
    module = Path(__file__).resolve().parent.parent
    os.chdir(module)
    where = os.environ.get("KITOKEY_E2E", "").strip()
    partial = os.environ.get("KITOKEY_E2E_ONLY", "").strip()
    if where == "local" or partial or os.environ.get("GITHUB_ACTIONS") == "true":
        os.execvp("bash", ["bash", "scripts/headless.sh"])
    try:
        if where:
            raise Refused(f"KITOKEY_E2E is « {where} »: only « local » is known")
        if said("git", "status", "--porcelain", "--untracked-files=no").strip():
            raise Refused("changes are not committed: GitHub never played them")
        run = run_of(said("git", "rev-parse", "HEAD").strip())
        fetched(run, module / ".evidence", Path(os.environ.get("NSTACK_EVIDENCE") or module / ".evidence/e2e"))
    except Refused as why:
        print(f"e2e: FAILED — {why}")
        print("      Action: push the commit, put the label « e2e-github » on its pull request (off, then on, to play")
        print("      it again) and wait for the run's end; or play it on this computer, the same variable before")
        print("      `nstack attest`: KITOKEY_E2E=local nstack e2e shell")
        return 1
    print("e2e: passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
