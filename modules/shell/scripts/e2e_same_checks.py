"""Whether two whole runs of the shell's e2e made the same checks, wherever each was played.

    e2e_same_checks.py <a run's e2e.txt> <another's>

Their names, each as many times as it was said, whatever its result: a check one run made and the
other did not is named, and fails. What a run writes of itself in a name is no part of it: its own
folder, a program's number, a port, a time measured. A run whose shard stopped early lacks what came
after: compare two runs that ended.
"""

from __future__ import annotations

import re
import sys
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import flake_rate  # noqa: E402

OWN = (
    (re.compile(r"/\S*?/(?=run-\*/tmp/)"), ""),
    (re.compile(r"\b(kill -0|test -n|test -z|ps -p) +\d+"), r"\1 <pid>"),
    (re.compile(r"^test \d+ -(ge|gt|le|lt) "), r"test <measured> -\1 "),
    (re.compile(r"127\.0\.0\.1:\d+"), "127.0.0.1:<port>"),
    (re.compile(r"\((\d+\.\d+) s\)"), "(<time>)"),
)


def names(file: Path) -> Counter[str]:
    """A run's checks by name, how many times each was made; the shards' own verdicts aside."""
    made: Counter[str] = Counter()
    for _, said in flake_rate.checks(file):
        if said.startswith("shard "):
            continue
        name = said
        for own, instead in OWN:
            name = own.sub(instead, name)
        made[name] += 1
    return made


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2
    first, second = (Path(arg) for arg in sys.argv[1:])
    one, other = names(first), names(second)
    if not one or not other:
        print("no check read in one of them")
        return 1
    for file, only in ((first, one - other), (second, other - one)):
        for name, times in sorted(only.items()):
            print(f"only in {file}: {name}" + (f" (× {times})" if times > 1 else ""))
    print(f"{one.total()} checks in {first}, {other.total()} in {second}, {(one & other).total()} in both")
    return 0 if one == other else 1


if __name__ == "__main__":
    sys.exit(main())
