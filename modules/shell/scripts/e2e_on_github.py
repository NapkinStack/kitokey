"""The manifest's `e2e` (ADR-0028): GitHub's run of the shell's whole e2e, judged for this commit.

    nstack e2e shell                      GitHub's run of HEAD, started by the label « e2e-github »
    KITOKEY_E2E=local nstack e2e shell    the same scenarios played on this computer (scripts/headless.sh)

Refused: no run, one of another repository, commit or workflow, not finished, not successful, or whose
text and logs cannot be had; and GitHub away. It never plays here by itself: the refusal gives the command.
The run's address, commit and attempt are printed; what it left goes where nstack reads it
($NSTACK_EVIDENCE), as if it had been played here. The run played last counts, whenever it was
made; a red one before it, or a red attempt of its own, is said. A partial run (KITOKEY_E2E_ONLY) is always played here, and so is what GitHub's own
« Module checks » asks, on a runner with no GNOME, where headless.sh says it is not run.
"""

from __future__ import annotations

import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

REPOSITORY = "NapkinStack/kitokey"  # never the clone's remote nor GH_REPO: a fork holds the same commits
WORKFLOW = ".github/workflows/e2e.yml"
ARTEFACT = "e2e-1"  # what the workflow's `verdict` job leaves


class Refused(Exception):
    pass


def said(*command: str, seconds: int = 60) -> bytes:
    try:
        done = subprocess.run(command, capture_output=True, timeout=seconds)
    except (OSError, subprocess.TimeoutExpired) as error:
        raise Refused(f"`{command[0]}` did not answer: {error}") from error
    if done.returncode:
        # An address's query left out: the one an artefact is fetched from is signed.
        why = re.sub(r"\?\S+", "?…", done.stderr.decode(errors="replace").strip())
        raise Refused(f"`{' '.join(command[:2])}` failed: {why or done.returncode}")
    return done.stdout


def github(path: str) -> dict:
    answer = said("gh", "api", "--hostname", "github.com", f"repos/{REPOSITORY}/actions/{path}")
    try:
        return json.loads(answer)
    except ValueError as error:
        raise Refused(f"GitHub's answer cannot be read: {error}") from error


def run_of(commit: str) -> dict:
    """GitHub's run of this commit played last, finished and successful."""
    runs = [
        run
        for run in github(f"workflows/{Path(WORKFLOW).name}/runs?head_sha={commit}&per_page=100")["workflow_runs"]
        # Skipped: started by another label, it played nothing.
        if (run["repository"]["full_name"], run["head_sha"], run["path"]) == (REPOSITORY, commit, WORKFLOW)
        and run["conclusion"] != "skipped"
    ]
    if not runs:
        raise Refused(f"commit {commit}: GitHub has no run of it by {WORKFLOW} in {REPOSITORY}")
    # By when it was played: a run played again keeps the date it was made.
    last, *before = sorted(runs, key=lambda run: (run["run_started_at"], run["id"]), reverse=True)
    print(f"e2e: judged on GitHub, not played here: {last['html_url']}, attempt {last['run_attempt']}, commit {commit}")
    before += [github(f"runs/{last['id']}/attempts/{number}") for number in range(1, last["run_attempt"])]
    for run in before:
        if run["conclusion"] != "success":
            print(f"    {run['conclusion'] or run['status']} before it: {run['html_url']}, attempt {run['run_attempt']}")
    if last["status"] != "completed":
        raise Refused(f"the run is not finished: {last['status']}")
    if last["conclusion"] != "success":
        raise Refused(f"the run is not successful: {last['conclusion']}")
    return last


def fetched(run: dict, out: Path, evidence: Path) -> None:
    """What the run's last attempt left, put where a run played here leaves it."""
    left = [
        artefact
        for artefact in github(f"runs/{run['id']}/artifacts?name={ARTEFACT}")["artifacts"]
        if artefact["name"] == ARTEFACT and not artefact["expired"] and artefact["created_at"] >= run["run_started_at"]
    ]
    if not left:
        raise Refused(f"its last attempt left no « {ARTEFACT} », or GitHub no longer keeps it")
    path = f"repos/{REPOSITORY}/actions/artifacts/{max(left, key=lambda one: one['created_at'])['id']}/zip"
    with tempfile.TemporaryDirectory() as folder:
        archive, kept = Path(folder) / "left.zip", Path(folder) / "left"
        archive.write_bytes(said("gh", "api", "--hostname", "github.com", path, seconds=600))
        try:
            zipfile.ZipFile(archive).extractall(kept)
        except zipfile.BadZipFile as error:
            raise Refused(f"what the run left cannot be read: {error}") from error
        text = kept / "e2e.txt"
        lines = text.read_text(errors="replace").splitlines() if text.is_file() else []
        passed = sum(line.startswith("  ok ") for line in lines)
        if not lines or lines[-1] != "e2e: passed":
            raise Refused("its text does not end by « e2e: passed »")
        if not passed or any(line.startswith("  FAIL ") for line in lines):
            raise Refused("its text says a failure, or no check at all")
        if not any(kept.glob("e2e/logs/*.jsonl")):
            raise Refused("no log in what the run left: nothing for nstack to read")
        shutil.copytree(kept / "e2e", evidence, dirs_exist_ok=True)
        shutil.copytree(kept, out, dirs_exist_ok=True, ignore=lambda at, _: ["e2e"] if at == str(kept) else [])
    print(f"    {passed} checks ok; its text is in {out}, its logs in {evidence}")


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
        run = run_of(said("git", "rev-parse", "HEAD").decode().strip())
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
