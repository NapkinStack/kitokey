"""The lots of a cycle (NapkinStack/kitokey#1912): what lots.py refuses, reports and draws."""

import json
import os
import re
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
        diagram = lots.diagram(lots.front(text), lots.rows(table), 22) if "lots:" in text else ""
    return text + diagram + "\n" + table


class Check(unittest.TestCase):
    """A cycle accepted before nstack judged the lots."""

    def refused(self, needle, **change):
        errors, _ = lots.check(cycle(**change), 21)
        self.assertTrue(any(needle in e for e in errors), f"{needle!r} not in {errors}")

    def test_a_good_cycle_passes_and_says_why_a_lot_is_small(self):
        errors, notes = lots.check(cycle(), 21)
        self.assertEqual(errors, [])
        self.assertEqual(notes, ["lot B holds 1: Small, and last"])

    def test_a_cycle_without_lots_is_left_alone(self):
        self.assertEqual(lots.check("---\ndeliverables: []\n---\n", 21), ([], []))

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
        drawn = lots.diagram(lots.front(cycle()), lots.rows(TABLE), 22)
        self.assertIn('LA["A · First<br/>D1, D2, D3"]:::free', drawn)
        self.assertIn('LB["B · Second<br/>D4"]:::last', drawn)
        self.assertIn("LA --> LB", drawn)


class Cycle21(unittest.TestCase):
    """The real file, judged as it was when the decider accepted it."""

    def setUp(self):
        self.text = next(Path(lots.__file__).parents[1].joinpath("cycles").glob("21-*.md")).read_text(encoding="utf-8")

    def test_it_passes_and_its_lot_of_one_needs_no_alone(self):
        errors, notes = lots.check(self.text, 21)
        self.assertEqual(errors, [])
        self.assertTrue(any(note.startswith("lot E holds 1: ") for note in notes), notes)

    def test_what_it_was_refused_for_it_still_is(self):
        for old, new, needle in (
            (r"\[D285, D286, D249, ", "[D285, D286, ", "D249 is in no lot"),
            (r"(\{id: E, .*), after: \[C, D\]\}", r"\1}", "lot E: only id, deliverables and after, all three"),
            (r"(\{id: E, .*)\}", r'\1, alone: "Last"}', "lot E: only id, deliverables and after, all three"),
        ):
            text, times = re.subn(old, new, self.text, count=1)
            self.assertEqual(times, 1, old)
            errors, _ = lots.check(text, 21)
            self.assertIn(needle, errors)
            if "only id" in needle:
                self.assertEqual(len(errors), 1, "nothing else is judged of lots of another form")


class SinceC13(unittest.TestCase):
    """From cycle 22 on, nstack's C13 judges the lots' form; here, what it does not."""

    GOOD = '[{id: A, deliverables: [D1, D2, D3]}, {id: B, deliverables: [D4], after: [A], alone: "Small, and last"}]'
    BARE = TABLE.replace("Small, and last", "")

    def check(self, data=GOOD, **change):
        return lots.check(cycle(data=data, **change), 22)

    def test_a_lot_of_one_says_why_in_alone(self):
        self.assertEqual(self.check(table=self.BARE), ([], ["lot B holds 1: Small, and last"]))

    def test_a_lot_of_one_with_no_alone_is_refused_whatever_the_table_says(self):
        for alone in ("", ", alone: ", ', alone: " "'):
            errors, _ = self.check(data="[{id: A, deliverables: [D1, D2, D3]}, {id: B, deliverables: [D4]%s}]" % alone)
            self.assertEqual(len(errors), 1, errors)
            for word in ("lot B holds 1", "`alone`", "review budget", ".nstack/handbook/05-workflow.md §4"):
                self.assertIn(word, errors[0])
            self.assertNotRegex(errors[0], r"\d{3}")

    def test_a_lot_of_two_says_why_in_the_table_as_c13_refuses_alone_there(self):
        two = "[{id: A, deliverables: [D1, D2]}, {id: B, deliverables: [D3, D4], after: [A]}]"
        errors, _ = self.check(data=two)
        self.assertEqual(len(errors), 1, errors)
        for word in ("lot A holds 2", "« Why this lot »", "review budget"):
            self.assertIn(word, errors[0])
        table = TABLE.replace("| 1 | | none", "| 1 | The only two that share a run | none")
        self.assertEqual(self.check(data=two, table=table),
                         ([], ["lot A holds 2: The only two that share a run", "lot B holds 2: Small, and last"]))

    def test_after_is_optional_and_its_absence_is_drawn_as_waiting_for_nothing(self):
        self.assertIn(":::free", lots.diagram(lots.front(cycle(data=self.GOOD)), lots.rows(TABLE), 22))
        self.assertEqual(self.check()[0], [])

    def test_a_wait_only_the_deliverables_write_is_drawn_as_nstack_plan_says_it(self):
        lot_b = '[{id: A, deliverables: [D1, D2, D3]}, {id: B, deliverables: [D4], alone: "Small, and last"}]'
        written = cycle(data=lot_b)
        for name, items in (("directly", "after: [D1]}"), ("through one in no lot", "after: [D5]}\n  - {id: D5, module: null, after: [D1]}")):
            text = written.replace("{id: D4, module: shell}", "{id: D4, module: shell, " + items)
            drawn = lots.diagram(lots.front(text), lots.rows(TABLE), 22)
            self.assertEqual(drawn.count("LA --> LB"), 1, name)
            self.assertIn('D4"]:::last', drawn, name)
            self.assertTrue(any("the diagram is not" in e for e in lots.check(text, 22)[0]), name)
        # A lot that another waits for is not the last, even where only a deliverable says so.
        chain = cycle(data="[{id: A, deliverables: [D1]}, {id: B, deliverables: [D2, D3], after: [A]}, {id: C, deliverables: [D4]}]")
        chain = chain.replace("{id: D4, module: shell}", "{id: D4, module: shell, after: [D3]}")
        drawn = lots.diagram(lots.front(chain), lots.rows(TABLE), 22)
        self.assertEqual(re.findall(r'L(\w)\[.*:::last', drawn), ["C"])
        # Written twice, drawn once; a wait inside the lot is none.
        text = cycle(data=self.GOOD).replace("{id: D4, module: shell}", "{id: D4, module: shell, after: [D1, D2]}")
        text = text.replace("{id: D2, module: shell}", "{id: D2, module: shell, after: [D1]}")
        self.assertEqual(lots.check(text, 22)[0], [])

    def test_empty_lots_are_told_what_to_do_as_c13_says_nothing_of_them(self):
        for data in ("", "[]"):
            errors, _ = self.check(data=data, diagram="")
            self.assertEqual(len(errors), 1, errors)
            self.assertIn("remove the line", errors[0])

    def test_the_command_judges_a_file_by_the_number_in_its_name(self):
        for name, code, word in (("22-next.md", 0, "lot B holds 1"), ("21-last.md", 1, "only id, deliverables and after")):
            with tempfile.TemporaryDirectory() as folder:
                tools, cycles = Path(folder, "tools"), Path(folder, "cycles")
                tools.mkdir()
                cycles.mkdir()
                shutil.copy(lots.__file__, tools)
                Path(cycles, name).write_text(cycle(data=self.GOOD), encoding="utf-8")
                ran = subprocess.run([sys.executable, "-B", Path(tools, "lots.py")], env={**os.environ, "PYTHONIOENCODING": "utf-8"},
                                     capture_output=True, encoding="utf-8", timeout=60)
                self.assertEqual(ran.returncode, code, ran.stderr)
                self.assertIn(word, ran.stdout + ran.stderr)

    def test_a_cycle_accepted_before_c13_keeps_the_diagram_of_its_lots_own_after(self):
        path = next(Path(lots.__file__).parents[1].joinpath("cycles").glob("21-*.md"))
        ran = subprocess.run([sys.executable, "-B", lots.__file__, "--diagram", path], env={**os.environ, "PYTHONIOENCODING": "utf-8"},
                             capture_output=True, encoding="utf-8", timeout=60)
        text = path.read_text(encoding="utf-8")
        self.assertIn(ran.stdout, text)
        self.assertNotEqual(ran.stdout, lots.diagram(lots.front(text), lots.rows(text), 22))

    def test_a_deliverable_of_no_module_stays_out(self):
        text = cycle(data=self.GOOD).replace("  - {id: D4, ", "  - {id: D5, module: null}\n  - {id: D4, ")
        self.assertEqual(lots.check(text, 22)[0], [])

    def test_the_table_and_the_diagram_are_still_held(self):
        self.assertTrue(any("lot B has no row" in e for e in self.check(table=TABLE.replace("| B |", "| C |"), diagram="")[0]))
        self.assertTrue(any("the diagram is not" in e for e in self.check(diagram="```mermaid\n```\n")[0]))

    def test_lots_that_cannot_be_read_are_left_to_c13_and_never_a_crash(self):
        for data in ("some", "[A]", "[{id: A}]", "[{id: A, deliverables: D1}]", "[{id: A, deliverables: [[D1]]}]",
                     "[{id: A, deliverables: [D1], after: B}]", "[{deliverables: [D1]}]"):
            errors, _ = self.check(data=data, diagram="")
            self.assertEqual(len(errors), 1, (data, errors))
            self.assertIn("C13", errors[0])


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
        for word in ("D278, D280", "lot C", "shell", "Lot split:", lots.BUDGET):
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
