"""The lots of a cycle (NapkinStack/kitokey#1912): what lots.py refuses, reports and draws."""

import unittest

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


if __name__ == "__main__":
    unittest.main()
