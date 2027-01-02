"""The mapping from a GitHub issue to a row of beads."""

import pytest

from to_beads import convert


def issue(number, *, state="OPEN", labels=(), status="Parked", priority=None, parent=None, subs=(), blocked=(), milestone=None):
    return {
        "number": number,
        "title": f"issue {number}",
        "body": "text",
        "state": state,
        "stateReason": "COMPLETED" if state == "CLOSED" else None,
        "createdAt": "2026-12-01T00:00:00Z",
        "updatedAt": "2026-12-02T00:00:00Z",
        "closedAt": "2026-12-03T00:00:00Z" if state == "CLOSED" else None,
        "url": f"https://example.invalid/issues/{number}",
        "author": {"login": "owner"},
        "labels": {"nodes": [{"name": name} for name in labels]},
        "milestone": {"number": 3, "title": milestone, "description": "Done when.", "state": "OPEN", "closedAt": None}
        if milestone
        else None,
        "parent": {"number": parent} if parent else None,
        "subIssues": {"totalCount": len(subs), "nodes": [{"number": n} for n in subs]},
        "blockedBy": {"totalCount": len(blocked), "nodes": [{"number": n} for n in blocked]},
        "closedByPullRequestsReferences": {"nodes": []},
        "comments": {"totalCount": 0, "nodes": []},
        "projectItems": {
            "nodes": [
                {
                    "status": {"name": status} if status else None,
                    "priority": {"name": priority} if priority else None,
                }
            ]
        },
    }


def rows(*issues):
    return {row["id"]: row for row in convert(list(issues))}


@pytest.mark.parametrize(
    ("status", "expected"),
    [("Parked", "deferred"), ("Next", "open"), ("In progress", "in_progress"), ("In review", "in_review")],
)
def test_the_status_of_the_project_decides_the_status_of_an_open_bead(status, expected):
    assert rows(issue(7, status=status))["gh-7"]["status"] == expected


def test_a_closed_issue_is_a_closed_bead_with_its_reason():
    row = rows(issue(7, state="CLOSED", status="Done"))["gh-7"]
    assert (row["status"], row["close_reason"], row["closed_at"]) == ("closed", "completed", "2026-12-03T00:00:00Z")


def test_a_plan_is_an_open_epic_and_its_children_keep_their_order():
    got = rows(
        issue(1, labels=["kind:plan"], subs=[30, 20], milestone="Phase 2: Beyond"),
        issue(20, labels=["kind:change"], parent=1),
        issue(30, labels=["kind:change"], parent=1, blocked=[20]),
    )
    assert (got["gh-1"]["issue_type"], got["gh-1"]["status"]) == ("epic", "open")
    assert (got["gh-30"]["metadata"]["order"], got["gh-20"]["metadata"]["order"]) == (1, 2)
    assert {(d["depends_on_id"], d["type"]) for d in got["gh-30"]["dependencies"]} == {
        ("gh-1", "parent-child"),
        ("gh-20", "blocks"),
    }


def test_an_issue_with_no_priority_takes_the_priority_of_its_parent_or_the_last_one():
    got = rows(issue(1, priority="P1", subs=[2]), issue(2, parent=1), issue(3))
    assert (got["gh-2"]["priority"], got["gh-3"]["priority"]) == (1, 4)
    assert got["gh-2"]["metadata"]["gh"]["priority"] is None


def test_the_milestone_becomes_a_label_and_one_bead_of_its_own():
    got = rows(issue(7, labels=["bug", "kind:followup"], milestone="Phase 2: Beyond"))
    assert got["gh-7"]["labels"] == ["bug", "kind:followup", "phase:2"]
    assert got["gh-7"]["issue_type"] == "bug"
    assert (got["mu-phase-2"]["issue_type"], got["mu-phase-2"]["status"]) == ("milestone", "pinned")
