#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Views of a beads database that beads has no command for.

  next      the next change of each open phase, in the order of its plans
  overview  the counts and the items in work, as a controller reads them
  triage    the open items that a triage at the end of a phase must read

Each view reads the database one time with `bd export`, in the directory `--dir`.
It changes nothing.

Exit status: 0 the view is printed, 1 `bd` failed.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from collections import Counter
from pathlib import Path

WORK = ("in_progress", "in_review")


def load(directory: Path) -> dict[str, dict]:
    """Each bead of the database by its id."""
    done = subprocess.run(
        ["bd", "export"], cwd=directory, capture_output=True, text=True
    )
    if done.returncode != 0:
        print(done.stderr, file=sys.stderr)
        raise SystemExit(1)
    rows = (json.loads(line) for line in done.stdout.splitlines())
    return {row["id"]: row for row in rows if row.get("_type", "issue") == "issue"}


def deps(bead: dict, kind: str) -> list[str]:
    return [d["depends_on_id"] for d in bead.get("dependencies", []) if d["type"] == kind]


def blockers(bead: dict, beads: dict[str, dict]) -> list[str]:
    """The open beads that block this one."""
    return [b for b in deps(bead, "blocks") if beads[b]["status"] != "closed"]


def number(bead: dict) -> int:
    """The place of a bead among the plans: its old number, or a large one."""
    return bead.get("metadata", {}).get("gh", {}).get("number", 10**9)


def plan_order(beads: dict[str, dict], phase: str) -> list[dict]:
    """The changes of a phase in the order of its plans, the older plan first."""
    plans = sorted(
        (
            b
            for b in beads.values()
            if {"kind:plan", f"phase:{phase}"} <= set(b.get("labels", []))
        ),
        key=number,
    )
    ordered: list[dict] = []
    for plan in plans:
        children = [b for b in beads.values() if plan["id"] in deps(b, "parent-child")]
        ordered += sorted(children, key=lambda b: b.get("metadata", {}).get("order", 10**9))
    return ordered


def next_change(beads: dict[str, dict], phase: str) -> dict | None:
    """The first change of the phase that is not closed and that no open bead blocks."""
    for bead in plan_order(beads, phase):
        if bead["status"] != "closed" and not blockers(bead, beads):
            return bead
    return None


def open_phases(beads: dict[str, dict]) -> list[str]:
    return sorted(
        label.removeprefix("phase:")
        for b in beads.values()
        if b["issue_type"] == "milestone" and b["status"] != "closed"
        for label in b.get("labels", [])
        if label.startswith("phase:")
    )


def line(bead: dict) -> str:
    who = f" @{bead['assignee']}" if bead.get("assignee") else ""
    return f"{bead['id']:<9} P{bead['priority']} {bead['status']:<11} {bead['title'][:70]}{who}"


def view_next(beads: dict[str, dict]) -> None:
    for phase in open_phases(beads):
        order = plan_order(beads, phase)
        left = [b for b in order if b["status"] != "closed"]
        first = next_change(beads, phase)
        print(f"Phase {phase}: {len(left)} of {len(order)} changes left in its plans")
        print(f"  next: {line(first) if first else 'none'}")
        for bead in left[:5]:
            if bead is not first:
                held = blockers(bead, beads)
                why = f" (blocked by {' '.join(held)})" if held else ""
                print(f"  then: {line(bead)}{why}")


def view_overview(beads: dict[str, dict]) -> None:
    live = [b for b in beads.values() if b["status"] != "closed" and b["issue_type"] != "milestone"]
    print(f"{len(beads)} beads, {len(live)} not closed")
    print("by status: " + ", ".join(f"{k} {v}" for k, v in Counter(b["status"] for b in live).most_common()))
    print("by type:   " + ", ".join(f"{k} {v}" for k, v in Counter(b["issue_type"] for b in live).most_common()))
    phases = Counter(
        next((lab for lab in b.get("labels", []) if lab.startswith("phase:")), "no phase")
        for b in live
    )
    print("by phase:  " + ", ".join(f"{k} {v}" for k, v in sorted(phases.items())))
    print("\nIn work:")
    for bead in sorted((b for b in live if b["status"] in WORK), key=lambda b: b["id"]):
        print("  " + line(bead))
    ready = [b for b in live if b["status"] == "open" and b["issue_type"] != "epic" and not blockers(b, beads)]
    print("\nReady (chosen, not started, no open blocker):")
    for bead in sorted(ready, key=lambda b: (b["priority"], number(b))):
        print("  " + line(bead))
    held = [b for b in live if b["status"] in ("open", *WORK) and blockers(b, beads)]
    print("\nChosen or in work, and blocked:")
    for bead in held:
        print(f"  {line(bead)} <- {' '.join(blockers(bead, beads))}")
    print()
    view_next(beads)


def view_triage(beads: dict[str, dict]) -> None:
    live = [b for b in beads.values() if b["status"] not in ("closed", "pinned")]
    no_phase = [b for b in live if not any(lab.startswith("phase:") for lab in b.get("labels", []))]
    print(f"Not closed, no phase: {len(no_phase)}")
    print("  " + ", ".join(f"{k} {v}" for k, v in Counter(b["issue_type"] for b in no_phase).most_common()))
    loose = [
        b
        for b in live
        if "kind:followup" in b.get("labels", []) and not deps(b, "parent-child") and b["status"] == "deferred"
    ]
    print(f"Follow-ups with no parent, all deferred: {len(loose)}")
    chosen = [b for b in live if b["status"] == "open" and b["priority"] == 4 and b["issue_type"] != "epic"]
    print(f"Chosen with no priority: {len(chosen)}")
    for bead in chosen:
        print("  " + line(bead))
    kids = [
        b
        for b in live
        for parent in deps(b, "parent-child")
        if {lab for lab in b.get("labels", []) if lab.startswith("phase:")}
        != {lab for lab in beads[parent].get("labels", []) if lab.startswith("phase:")}
    ]
    print(f"Children whose phase is not the phase of the parent: {len(kids)}")
    for bead in kids[:10]:
        print("  " + line(bead))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("view", choices=["next", "overview", "triage"])
    parser.add_argument("--dir", type=Path, default=Path.cwd())
    args = parser.parse_args()
    beads = load(args.dir)
    {"next": view_next, "overview": view_overview, "triage": view_triage}[args.view](beads)
    return 0


if __name__ == "__main__":
    sys.exit(main())
