# Rules of this project — coordination

> Read with the coordination playbook. These rules add to what every project shares, or tighten it; they never repeat it.

| # | Rule | Why | Checked by |
|---|---|---|---|
| 1 | The coordinator opens a session of a verifier, `ines` or `lina`, only with `docs/project/tools/open-verifier.sh <name>`, run as `main` holds it; its header gives the command. The verifier finds its work in its own note and in the pull requests that name its account. | The playbook asks for one fixed command (NapkinStack 0.50.0, D404): what is said to a verifier as it starts, the author and the decider do not see. | The script refuses any other name and any second argument. Nothing sees a session opened another way. |
| 2 | A pull request takes its lot whole: with the deliverable it carries, those of the same lot and the same module not delivered yet. When they must come apart, its description says why in one line, `Lot split: <reason>`. | A lot is one proof for several deliverables; in cycle 21, D283 and D285 left theirs behind and nobody was told (#2002). Decided by the decider, 2026-12-27. | `docs/project/tools/lots.py --split`, in the check `Test sheet and cycle`, on every pull request. |
