"""The lots of a cycle (NapkinStack/kitokey#1912): what lots.py refuses, reports and draws."""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import lots

TABLE = """## Lots

| Lot | Name | Module | Pull requests | Why this lot | Main risk |
|---|---|---|---|---|---|
| A | First | shell | 1 | | none |
| B | Second | shell | 1 | Small, and last | none |
"""


def cycle(data="[{id: A, deliverables: [D1, D2, D3], after: []}, {id: B, deliverables: [D4], after: [A]}]",
          table=TABLE, diagram=None):
    text = ("---\n"
            f"lots: {data}\n"
            "deliverables:\n"
            + "".join(f"  - {{id: D{n}, module: shell}}\n" for n in range(1, 5))
            + "---\n\n# Cycle\n\n")
    if diagram is None:
        diagram = lots.diagram(lots.front(text), lots.rows(table)) if "lots:" in text else ""
    return text + diagram + "\n" + table


class Check(unittest.TestCase):
    def refused(self, needle, **change):
        errors, _ = lots.check(cycle(**change))
        self.assertTrue(any(needle in e for e in errors), f"{needle!r} not in {errors}")

    def test_a_good_cycle_passes_and_says_why_a_lot_is_small(self):
        errors, notes = lots.check(cycle())
        self.assertEqual(errors, [])
        self.assertEqual(notes, ["lot B holds 1: Small, and last"])

    def test_a_cycle_without_lots_is_left_alone(self):
        self.assertEqual(lots.check("---\ndeliverables: []\n---\n"), ([], []))

    def test_a_deliverable_in_no_lot(self):
        self.refused("D3 is in no lot", data="[{id: A, deliverables: [D1, D2], after: []}, {id: B, deliverables: [D4], after: [A]}]")

    def test_a_deliverable_in_two_lots(self):
        self.refused("D1 is in two lots", data="[{id: A, deliverables: [D1, D2, D3], after: []}, {id: B, deliverables: [D4, D1], after: [A]}]")

    def test_an_unknown_deliverable(self):
        self.refused("D9 is no deliverable", data="[{id: A, deliverables: [D1, D2, D3, D9], after: []}, {id: B, deliverables: [D4], after: [A]}]")

    def test_an_unknown_lot_in_after(self):
        self.refused("B comes after Z", data="[{id: A, deliverables: [D1, D2, D3], after: []}, {id: B, deliverables: [D4], after: [Z]}]")

    def test_a_loop_in_the_order(self):
        self.refused("loop among A, B", data="[{id: A, deliverables: [D1, D2, D3], after: [B]}, {id: B, deliverables: [D4], after: [A]}]")

    def test_a_lot_id_used_twice(self):
        self.refused("lot A is written twice", data="[{id: A, deliverables: [D1, D2, D3], after: []}, {id: A, deliverables: [D4], after: []}]")

    def test_a_lot_holds_no_person_state_or_size(self):
        self.refused("lot B: only id, deliverables and after", data="[{id: A, deliverables: [D1, D2, D3], after: []}, {id: B, deliverables: [D4], after: [A], state: done}]")

    def test_a_small_lot_with_no_reason(self):
        self.refused("lot B holds 1 and the table gives no reason", table=TABLE.replace("Small, and last", ""))

    def test_a_lot_the_table_does_not_name(self):
        self.refused("lot B has no row", table=TABLE.replace("| B |", "| C |"), diagram="")

    def test_a_diagram_edited_by_hand(self):
        self.refused("the diagram is not the one", diagram="```mermaid\nflowchart LR\n```\n")

    def test_the_diagram_is_drawn_from_the_data(self):
        drawn = lots.diagram(lots.front(cycle()), lots.rows(TABLE))
        self.assertIn('LA["A · First<br/>D1, D2, D3"]:::free', drawn)
        self.assertIn('LB["B · Second<br/>D4"]:::last', drawn)
        self.assertIn("LA --> LB", drawn)


# Cycle 21's lots C, D and part of A and B, as `nstack plan --json` and its file say them.
LOTS_21 = [
    {"id": "A", "deliverables": ["D139", "D279", "D281"], "after": []},
    {"id": "B", "deliverables": ["D275", "D273", "D274"], "after": []},
    {"id": "C", "deliverables": ["D270", "D272", "D278", "D280", "D283"], "after": ["A", "B"]},
    {"id": "D", "deliverables": ["D285", "D286", "D249", "D287"], "after": []},
]
MODULES_21 = {
    "shell": ["D139", "D279", "D281", "D278", "D280", "D283"], "send": ["D275"], "transcription": ["D273", "D274"],
    "contracts": ["D270"], "capture": ["D272"], "install": ["D285", "D286"], None: ["D249", "D287"],
}


def plan(delivered=(), started=(), unread=None):
    found = [{"id": d, "module": m, "state": "delivered" if d in delivered else "in-progress" if d in started else "ready"}
             for m, ids in MODULES_21.items() for d in ids]
    return {"cycles": [{"name": "20", "status": "closed", "deliverables": [{"id": "D9", "module": "shell", "state": "ready"}]},
                       {"name": "21", "status": "accepted", "deliverables": found}], "holds": {"unread": unread}}


class Split(unittest.TestCase):
    def said(self, *ids, reason=None, lots_=LOTS_21, **state):
        body = "\n".join(["## Deliverable", "", *(f"Deliverable: {d}" for d in ids), *([reason] if reason is not None else [])])
        return lots.split(body, plan(**state), lots_)

    def test_a_deliverable_alone_names_those_it_leaves_and_what_to_do(self):
        said = self.said("D283")
        for word in ("D278, D280", "lot C", "shell", "Lot split:"):
            self.assertIn(word, said)
        self.assertNotIn("D272", said)
        self.assertIn("D286", self.said("D285"))

    def test_every_deliverable_of_the_module_in_its_lot_is_enough(self):
        self.assertIsNone(self.said("D273", "D274"))
        self.assertIsNone(self.said("D272"))

    def test_what_is_delivered_is_not_left_behind(self):
        self.assertIsNotNone(self.said("D278", "D280"))
        self.assertIsNone(self.said("D278", "D280", delivered=["D283"]))

    def test_what_is_in_progress_is_left_behind_too(self):
        self.assertIn("D286", self.said("D285", started=["D286"]))

    def test_the_command_fails_on_a_refusal_and_on_nothing_else(self):
        with tempfile.TemporaryDirectory() as folder:
            tools, cycles = Path(folder, "tools"), Path(folder, "cycles")
            tools.mkdir()
            cycles.mkdir()
            shutil.copy(lots.__file__, tools)
            Path(cycles, "21.md").write_text(f"---\nlots: {json.dumps(LOTS_21)}\n---\n", encoding="utf-8")
            Path(folder, "plan.json").write_text(json.dumps(plan()), encoding="utf-8")
            for body, code, word in (("Deliverable: D285", 1, "D286"), ("Deliverable: D272", 0, "Lot:")):
                ran = subprocess.run([sys.executable, "-B", Path(tools, "lots.py"), "--split", Path(folder, "plan.json")],
                                     env={**os.environ, "PR_BODY": body, "PYTHONIOENCODING": "utf-8"},
                                     capture_output=True, encoding="utf-8", timeout=60)
                self.assertEqual(ran.returncode, code, ran.stderr)
                self.assertIn(word, ran.stdout)

    def test_a_split_is_accepted_with_its_reason_and_only_with_one(self):
        self.assertIsNotNone(self.said("D139", "D279"))
        self.assertIsNone(self.said("D139", "D279", reason="Lot split: the store first, as the cycle plans it"))
        self.assertIsNone(self.said("D139", "D279", reason="Lot split: the store first\r"))
        for empty in ("Lot split:", "Lot split:  \r", "Lot split: <reason>", "Lot split:\n\nAnother paragraph"):
            self.assertIsNotNone(self.said("D139", "D279", reason=empty), empty)

    def test_nothing_is_said_where_no_lot_is_concerned(self):
        self.assertIsNone(self.said())
        self.assertIsNone(self.said("D249"))
        self.assertIsNone(self.said("D9"))
        self.assertIsNone(self.said("D283", lots_=None))

    def test_deliveries_that_could_not_be_read_are_said_as_such(self):
        self.assertIn("no network", self.said("D278", "D280", unread="no network"))



if __name__ == "__main__":
    unittest.main()
