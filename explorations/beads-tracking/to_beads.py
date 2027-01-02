#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Turn the captured GitHub issues into the JSONL that `bd import` reads.

It reads the file of `capture.py` and writes one row for each issue and one row
for each milestone. The row of issue 12 gets the id `gh-12`. A bead that starts in
beads gets an id under the prefix `mu`. It starts no program and changes nothing outside `--out`.

Exit status: 0 the file is written, 1 an issue has a value that the mapping does
not know.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

PREFIX = "mu"
# The prefix of a bead that comes from a GitHub issue. Its id holds the number of the issue.
GITHUB_PREFIX = "gh"

# The status of the Project for an open issue, and the status of beads.
STATUS = {
    "Parked": "deferred",
    "Next": "open",
    "In progress": "in_progress",
    "In review": "in_review",
    "Done": "open",  # an open issue at Done is a gap of the audit, so it stays visible
    None: "deferred",
}
PRIORITY = {"P0": 0, "P1": 1, "P2": 2}
NO_PRIORITY = 4

# The first label of this list that an issue has decides its type.
TYPE_ORDER = [
    ("kind:plan", "epic"),
    ("kind:change", "change"),
    ("kind:spike", "spike"),
    ("kind:decision", "decision"),
    ("bug", "bug"),
    ("kind:idea", "idea"),
    ("kind:chore", "chore"),
    ("enhancement", "feature"),
]
CUSTOM_TYPES = ["change", "idea"]
CUSTOM_STATUSES = ["in_review:wip"]
CLOSE_REASON = {"COMPLETED": "completed", "NOT_PLANNED": "not planned", "DUPLICATE": "duplicate"}
PHASE = re.compile(r"^Phase (\d+)")


def bead_id(number: int) -> str:
    return f"{GITHUB_PREFIX}-{number}"


def phase_of(milestone: dict | None) -> str | None:
    """`2` for the milestone `Phase 2: Beyond TinyFugue`."""
    if not milestone:
        return None
    match = PHASE.match(milestone["title"])
    if not match:
        raise ValueError(f"the milestone {milestone['title']!r} names no phase")
    return match[1]


def issue_type(labels: list[str], has_children: bool) -> str:
    for label, kind in TYPE_ORDER:
        if label in labels:
            return kind
    return "epic" if has_children else "task"


def board(issue: dict) -> tuple[str | None, str | None]:
    """The Status and the Priority of the issue in the Project."""
    items = issue["projectItems"]["nodes"]
    if not items:
        return None, None
    item = items[0]
    return (item["status"] or {}).get("name"), (item["priority"] or {}).get("name")


def convert(issues: list[dict]) -> list[dict]:
    by_number = {issue["number"]: issue for issue in issues}
    order = {
        sub["number"]: place
        for issue in issues
        for place, sub in enumerate(issue["subIssues"]["nodes"], start=1)
    }
    rows: list[dict] = []
    milestones: dict[str, dict] = {}

    for issue in issues:
        n = issue["number"]
        labels = [label["name"] for label in issue["labels"]["nodes"]]
        status, priority = board(issue)
        phase = phase_of(issue["milestone"])
        if phase:
            labels.append(f"phase:{phase}")
            milestones[phase] = issue["milestone"]
        parent = (issue["parent"] or {}).get("number")

        if priority is not None:
            bead_priority = PRIORITY[priority]
        else:
            inherited = board(by_number[parent])[1] if parent in by_number else None
            bead_priority = PRIORITY[inherited] if inherited else NO_PRIORITY

        gh = {
            "number": n,
            "url": issue["url"],
            "status": status,
            "priority": priority,
            "milestone": (issue["milestone"] or {}).get("title"),
            "closed_by": [
                pr["number"] for pr in issue["closedByPullRequestsReferences"]["nodes"]
            ],
        }
        metadata: dict = {"gh": gh}
        if n in order:
            metadata["order"] = order[n]

        deps = []
        if parent:
            deps.append({"issue_id": bead_id(n), "depends_on_id": bead_id(parent), "type": "parent-child"})
        deps += [
            {"issue_id": bead_id(n), "depends_on_id": bead_id(b["number"]), "type": "blocks"}
            for b in issue["blockedBy"]["nodes"]
        ]

        row = {
            "id": bead_id(n),
            "title": issue["title"],
            "description": issue["body"] or "",
            "issue_type": issue_type(labels, bool(issue["subIssues"]["totalCount"])),
            "priority": bead_priority,
            "labels": labels,
            "created_at": issue["createdAt"],
            "updated_at": issue["updatedAt"],
            "created_by": (issue["author"] or {}).get("login", "ghost"),
            "external_ref": f"gh-{n}",
            "metadata": metadata,
            "dependencies": deps,
            "comments": [
                {
                    "author": (c["author"] or {}).get("login", "ghost"),
                    "text": c["body"],
                    "created_at": c["createdAt"],
                }
                for c in issue["comments"]["nodes"]
            ],
        }
        if issue["state"] == "CLOSED":
            row["status"] = "closed"
            row["closed_at"] = issue["closedAt"]
            row["close_reason"] = CLOSE_REASON[issue["stateReason"]]
        elif row["issue_type"] == "epic":
            # A plan or a themed parent holds no status. A child of a deferred parent is never ready.
            row["status"] = "open"
        else:
            row["status"] = STATUS[status]
        rows.append(row)

    for phase, milestone in sorted(milestones.items()):
        row = {
            "id": f"{PREFIX}-phase-{phase}",
            "title": milestone["title"],
            "description": milestone["description"] or "",
            "issue_type": "milestone",
            "priority": 1,
            "labels": [f"phase:{phase}"],
            "status": "closed" if milestone["state"] == "CLOSED" else "pinned",
            "metadata": {"gh": {"milestone": milestone["number"]}},
        }
        if milestone["state"] == "CLOSED":
            row["closed_at"] = milestone["closedAt"]
            row["close_reason"] = "completed"
        rows.append(row)
    return rows


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("capture", type=Path)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    try:
        rows = convert(json.loads(args.capture.read_text())["issues"])
    except (KeyError, ValueError) as error:
        print(f"the mapping does not know a value: {error!r}", file=sys.stderr)
        return 1
    args.out.write_text("".join(json.dumps(row) + "\n" for row in rows))
    print(f"{len(rows)} rows -> {args.out}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
