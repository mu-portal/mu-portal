"""Tests of the plan checks and the draft check of audit.py. Run: python3 -m unittest discover .agents/skills/tracking-audit"""

import tempfile
import unittest
from pathlib import Path

from audit import first_issue, is_draft, plan_gaps

PHASE = {"title": "Phase 1"}


def change(n: int, milestone: dict | None = PHASE) -> dict:
    return {"number": n, "labels": [{"name": "kind:change"}], "milestone": milestone}


def plan(*subs: tuple[int, bool, bool], number: int = 61) -> dict:
    return {
        "number": number,
        "milestone": "Phase 1",
        "subs": [{"number": n, "open": o, "blocked": b} for n, o, b in subs],
    }


def change_folder(*names: str) -> Path:
    folder = Path(tempfile.mkdtemp())
    for name in names:
        path = folder / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("")
    return folder


class Draft(unittest.TestCase):
    def test_a_proposal_alone_is_a_draft(self) -> None:
        self.assertTrue(is_draft(change_folder("proposal.md", ".openspec.yaml")))

    def test_a_folder_without_a_proposal_is_no_draft(self) -> None:
        self.assertFalse(is_draft(change_folder(".openspec.yaml")))

    def test_a_change_with_tasks_is_no_draft(self) -> None:
        self.assertFalse(is_draft(change_folder("proposal.md", "tasks.md")))

    def test_a_change_with_a_spec_delta_is_no_draft(self) -> None:
        self.assertFalse(is_draft(change_folder("proposal.md", "specs/layout/spec.md")))


def proposal(text: str) -> Path:
    path = Path(tempfile.mkdtemp()) / "proposal.md"
    path.write_text(text)
    return path


class FirstIssue(unittest.TestCase):
    def test_the_tracked_by_line_wins_over_an_earlier_issue(self) -> None:
        text = "Follows #542.\n\nThe change is tracked by issue #691.\n"
        self.assertEqual(first_issue(proposal(text)), 691)

    def test_the_tracked_by_line_is_case_insensitive(self) -> None:
        text = "See #542. Tracked By Issue #691.\n"
        self.assertEqual(first_issue(proposal(text)), 691)

    def test_without_the_line_the_first_issue_counts(self) -> None:
        self.assertEqual(first_issue(proposal("Part of #7, then #8.\n")), 7)

    def test_a_proposal_without_an_issue_has_none(self) -> None:
        self.assertIsNone(first_issue(proposal("No reference.\n")))


class PlanGaps(unittest.TestCase):
    def test_a_change_in_the_plan_is_no_gap(self) -> None:
        self.assertEqual(plan_gaps([change(1)], {}, [plan((1, True, False))]), [])

    def test_a_change_outside_the_plan(self) -> None:
        self.assertEqual(
            plan_gaps([change(2)], {}, [plan((1, True, False))]),
            ["change-not-in-plan #2 is no sub-issue of #61"],
        )

    def test_a_change_of_another_milestone_is_no_gap(self) -> None:
        other = change(2, {"title": "Phase 2"})
        self.assertEqual(plan_gaps([other, change(3, None)], {}, [plan()]), [])

    def test_an_issue_that_is_no_change_is_no_gap(self) -> None:
        bug = {"number": 2, "labels": [{"name": "bug"}], "milestone": PHASE}
        self.assertEqual(plan_gaps([bug], {}, [plan()]), [])

    def test_a_plan_without_a_milestone_takes_no_change(self) -> None:
        loose = {**plan(), "milestone": None}
        self.assertEqual(plan_gaps([change(3, None)], {}, [loose]), [])

    def test_next_is_the_first_open_unblocked_sub_issue(self) -> None:
        subs = plan(
            (1, False, False), (2, True, True), (3, True, False), (4, True, False)
        )
        changes = [change(n) for n in (1, 2, 3, 4)]
        self.assertEqual(plan_gaps(changes, {3: "Next"}, [subs]), [])
        self.assertEqual(
            plan_gaps(changes, {4: "Next"}, [subs]),
            ["next-out-of-order #4 (the first open, unblocked: #3)"],
        )

    def test_a_blocked_change_is_not_next(self) -> None:
        self.assertEqual(
            plan_gaps([change(2)], {2: "Next"}, [plan((2, True, True))]),
            ["next-out-of-order #2 (the first open, unblocked: none)"],
        )


class TwoPlansOfOneMilestone(unittest.TestCase):
    def test_a_change_in_either_plan_is_no_gap(self) -> None:
        plans = [plan((1, True, False)), plan((2, True, False), number=70)]
        self.assertEqual(plan_gaps([change(1), change(2)], {}, plans), [])

    def test_a_change_outside_both_names_each_plan(self) -> None:
        plans = [plan(number=70), plan()]
        self.assertEqual(
            plan_gaps([change(3)], {}, plans),
            ["change-not-in-plan #3 is no sub-issue of #61 or #70"],
        )

    def test_the_lower_plan_number_comes_first(self) -> None:
        plans = [plan((2, True, False), number=70), plan((1, True, False))]
        self.assertEqual(plan_gaps([change(1)], {1: "Next"}, plans), [])
        self.assertEqual(
            plan_gaps([change(2)], {2: "Next"}, plans),
            ["next-out-of-order #2 (the first open, unblocked: #1)"],
        )

    def test_next_can_be_in_a_later_plan(self) -> None:
        plans = [
            plan((1, False, False), (2, True, True)),
            plan((3, True, False), number=70),
        ]
        self.assertEqual(plan_gaps([change(3)], {3: "Next"}, plans), [])


if __name__ == "__main__":
    unittest.main()
