"""The gaps that the audit prototype finds in the beads, the trails and the commits."""

from audit_beads import TRAILER, bead_gaps, trail_gaps
from views import next_change


def bead(bead_id, *, status="deferred", kind="change", labels=(), parent=None, blocked=(), order=None, assignee=None):
    deps = [{"depends_on_id": parent, "type": "parent-child"}] if parent else []
    deps += [{"depends_on_id": b, "type": "blocks"} for b in blocked]
    row = {"id": bead_id, "title": bead_id, "status": status, "issue_type": kind, "priority": 2,
           "labels": list(labels), "dependencies": deps, "metadata": {"order": order} if order else {}}
    if assignee:
        row["assignee"] = assignee
    return row


def beads(*rows):
    return {row["id"]: row for row in rows}


PHASE = [
    bead("mu-phase-2", status="pinned", kind="milestone", labels=["phase:2"]),
    bead("mu-1", status="open", kind="epic", labels=["kind:plan", "phase:2"]),
]


def trail(number, body, phase="building", title="feat: work"):
    return {"number": number, "phase": phase, "title": title, "body": body}


def test_the_next_change_is_the_first_in_the_plan_that_is_open_and_not_blocked():
    state = beads(
        *PHASE,
        bead("mu-10", status="closed", parent="mu-1", order=1, labels=["phase:2"]),
        bead("mu-20", parent="mu-1", order=2, blocked=["mu-30"], labels=["phase:2"]),
        bead("mu-30", parent="mu-1", order=3, labels=["phase:2"]),
    )
    assert next_change(state, "2")["id"] == "mu-30"


def test_a_chosen_change_that_is_not_the_next_one_is_a_gap():
    state = beads(
        *PHASE,
        bead("mu-20", parent="mu-1", order=1, labels=["phase:2"]),
        bead("mu-30", status="open", parent="mu-1", order=2, labels=["phase:2"]),
    )
    assert bead_gaps(state) == ["next-out-of-order mu-30 (the first open, unblocked: mu-20)"]


def test_a_bead_in_work_needs_one_running_trail_that_names_it():
    state = beads(bead("mu-20", status="in_progress", assignee="a"), bead("mu-30", status="in_review", assignee="b"))
    trails = [trail(1, "Issue: mu-20\nWhy."), trail(2, "Issue: #30", phase="complete")]
    assert trail_gaps(state, trails) == [
        "work-no-trail mu-30 is in_review, held by b, and no running trail names it"
    ]


def test_the_old_form_of_the_first_line_names_the_bead_with_the_same_number():
    state = beads(bead("mu-30", status="in_progress", assignee="b"))
    assert trail_gaps(state, [trail(2, "Issue: #30\nWhy.")]) == []


def test_a_running_trail_must_name_a_bead_that_is_in_work():
    state = beads(bead("mu-20"))
    trails = [trail(1, "Issue: mu-20"), trail(2, "Tidy."), trail(3, "", title="chore(deps): update a tool")]
    assert trail_gaps(state, trails) == [
        "trail-bead-not-in-work trail 1 mu-20 is deferred",
        "trail-names-no-bead trail 2 first line 'Tidy.'",
    ]


def test_the_trailer_of_a_commit_names_a_bead_or_none():
    body = "Text.\n\nCloses: mu-20\nPart of: mu-a3f8.1\nCloses: none, a typo\nCloses #12\n"
    assert [value for _, value in TRAILER.findall(body)] == ["mu-20", "mu-a3f8.1", "none, a typo"]
