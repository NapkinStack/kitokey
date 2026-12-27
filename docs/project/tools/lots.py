"""The lots of a cycle (NapkinStack/kitokey#1912): the check that keeps them right, and their diagram.

A cycle's front matter holds `lots: [{id, deliverables, after}]`: the order that is planned. No person, no state
and no size is written there. The table of the lots names each one and says why it is made so.

    python docs/project/tools/lots.py              check every cycle that has lots
    python docs/project/tools/lots.py --diagram F  print the diagram of the cycle file F
    python docs/project/tools/lots.py --split P    a pull request, its description in PR_BODY, against its lot (#2002);
                                                   P holds what `nstack plan --json` said
"""

import json
import os
import re
import sys
from collections import Counter
from pathlib import Path

import yaml

FEWEST = 3  # deliverables in a lot; fewer needs its reason in the table
KEYS = {"id", "deliverables", "after"}
CARRIED = re.compile(r"^Deliverable:[ \t]*(D[1-9][0-9]*)\b", re.I | re.M)  # as pr-check reads it
REASON = re.compile(r"^Lot split:[ \t]*[^\s<]", re.I | re.M)  # a reason, not the empty line nor a « <reason> » left there


def front(text):
    found = re.match(r"---\n(.*?)\n---\n", text, re.DOTALL)
    return (yaml.safe_load(found.group(1)) or {}) if found else {}


def rows(text):
    """The table of the lots, the one with a « Why this lot » column: lot id -> (name, why)."""
    table, head = {}, None
    for line in text.splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")] if line.startswith("|") else []
        if not cells:
            head = None
        elif head is None:
            head = cells
        elif "Why this lot" in head and not set(cells[0]) <= set("-:"):
            row = dict(zip(head, cells))
            table[row["Lot"]] = (row["Name"], row["Why this lot"])
    return table


def diagram(doc, table):
    modules = {d["id"]: d.get("module") for d in doc["deliverables"]}
    before = {a for lot in doc["lots"] for a in lot["after"]}
    nodes, arrows = [], []
    for lot in doc["lots"]:
        name = table.get(str(lot["id"]), ("", ""))[0]
        if not lot["after"]:
            colour = ":::free"
        elif lot["id"] not in before:
            colour = ":::last"
        elif all(modules.get(d) == "shell" for d in lot["deliverables"]):
            colour = ":::shell"
        else:
            colour = ""
        nodes.append(f'    L{lot["id"]}["{lot["id"]} · {name}<br/>{", ".join(lot["deliverables"])}"]{colour}')
        arrows += [f"    L{a} --> L{lot['id']}" for a in lot["after"]]
    return "\n".join([
        "```mermaid",
        "flowchart LR",
        *nodes,
        *arrows,
        "    classDef free fill:#065f46,color:#fff",
        "    classDef shell fill:#1e3a8a,color:#fff",
        "    classDef last fill:#7c2d12,color:#fff",
        "```",
        "",
    ])


def looped(lots):
    """The lots that can never start: each waits, through others or not, for itself."""
    ids, done = {lot["id"] for lot in lots}, set()
    while True:
        free = {lot["id"] for lot in lots if lot["id"] not in done and all(a in done or a not in ids for a in lot["after"])}
        if not free:
            return sorted(str(i) for i in ids - done)
        done |= free


def check(text):
    """What is wrong in a cycle's lots, and what is only to be told: (errors, notes)."""
    doc = front(text)
    if "lots" not in doc:
        return [], []
    lots, table, errors, notes = doc["lots"], rows(text), [], []
    for lot in lots:
        if set(lot) != KEYS:
            errors.append(f"lot {lot.get('id')}: only id, deliverables and after, all three")
    if errors:
        return errors, notes
    known = [d["id"] for d in doc["deliverables"]]
    held = Counter(d for lot in lots for d in lot["deliverables"])
    errors += [f"{d} is in no lot" for d in known if d not in held]
    errors += [f"{d} is no deliverable of this cycle" for d in held if d not in known]
    errors += [f"{d} is in two lots" for d, times in held.items() if times > 1]
    ids = Counter(str(lot["id"]) for lot in lots)
    errors += [f"lot {i} is written twice" for i, times in ids.items() if times > 1]
    errors += [f"lot {lot['id']} comes after {a}, which is no lot" for lot in lots for a in lot["after"] if str(a) not in ids]
    if loop := looped(lots):
        errors.append(f"the order has a loop among {', '.join(loop)}")
    errors += [f"lot {i} of the table is not in the data" for i in table if i not in ids]
    for lot in lots:
        row, size = table.get(str(lot["id"])), len(lot["deliverables"])
        if row is None:
            errors.append(f"lot {lot['id']} has no row in the table of the lots")
        elif size < FEWEST and not row[1]:
            errors.append(f"lot {lot['id']} holds {size} and the table gives no reason")
        elif size < FEWEST:
            notes.append(f"lot {lot['id']} holds {size}: {row[1]}")
    if diagram(doc, table) not in text:
        errors.append("the diagram is not the one the lots draw: lots.py --diagram <cycle file> prints it")
    return errors, notes


def current(plan):
    """The accepted cycle, as `nstack plan --json` reads it."""
    return next((c for c in plan["cycles"] or [] if c["status"] == "accepted"), None)


def split(body, plan, lots):
    """What a pull request leaves behind of its lot, in the modules it changes (#2002): the refusal, or None."""
    carried, cycle = {d.upper() for d in CARRIED.findall(body)}, current(plan)
    if not (carried and cycle and lots) or REASON.search(body):
        return None
    known, left = {d["id"]: d for d in cycle["deliverables"]}, []
    for lot in lots:
        modules = {known[d]["module"] for d in carried & set(lot["deliverables"]) if d in known} - {None}
        for module in sorted(modules):
            behind = [d for d in lot["deliverables"] if d in known and d not in carried
                      and known[d]["module"] == module and known[d]["state"] in ("ready", "in-progress")]
            if behind:
                left.append(f"lot {lot['id']}, module {module}: {', '.join(behind)}")
    if not left:
        return None
    if unread := (plan["holds"] or {}).get("unread"):
        return f"what is delivered could not be read ({unread}): run this check again."
    return (f"this pull request leaves behind deliverables of its own lot — {'; '.join(left)}.\n"
            "Action: add them here, each with its `Deliverable:` line; or say why they come apart, in one line of the "
            "description: `Lot split: <reason>`.")


def main(args):
    if args[:1] == ["--split"]:
        plan = json.loads(Path(args[1]).read_text(encoding="utf-8"))
        cycle = current(plan)
        file = Path(__file__).parents[1] / "cycles" / f"{cycle['name']}.md" if cycle else None
        said = split(os.environ["PR_BODY"], plan, front(file.read_text(encoding="utf-8")).get("lots") if file else None)
        print(f"FAIL [lot] {said}" if said else "Lot: nothing left behind, or its reason given.")
        return int(bool(said))
    if args[:1] == ["--diagram"]:
        text = Path(args[1]).read_text(encoding="utf-8")
        print(diagram(front(text), rows(text)), end="")
        return 0
    failed = False
    for path in sorted(Path(__file__).parents[1].joinpath("cycles").glob("*.md")):
        errors, notes = check(path.read_text(encoding="utf-8"))
        for line in notes:
            print(f"{path.name}: {line}")
        for line in errors:
            print(f"{path.name}: {line}", file=sys.stderr)
        failed = failed or bool(errors)
    return int(failed)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
