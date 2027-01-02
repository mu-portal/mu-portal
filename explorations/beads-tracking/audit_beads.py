#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Prototype of the tracking audit on beads. It reads, and it changes nothing.

It compares four things and prints one line for each gap:

- the beads of the database in `--dir`
- the OpenSpec change folders of the repository in `--root`
- the commits of `--commits`, a range of git such as `origin/main~30..origin/main`
- the trails of Entire, from `--trails` (a file with the output of
  `entire trail list --project gh/mu-portal --json`), or from that command

Exit status: 0 no gap, 1 a gap, 2 a program failed or gave no usable answer.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

from to_beads import GITHUB_PREFIX, PREFIX
from views import blockers, deps, load, next_change, open_phases, plan_order

WORK = {"in_progress", "in_review"}
DRAFT_FILES = {"proposal.md", ".openspec.yaml"}
BEAD = rf"(?:{PREFIX}|{GITHUB_PREFIX})-[a-z0-9]+(?:\.\d+)*"
# The first line of the intent of a trail. `#12` is the old form of `gh-12`.
INTENT = re.compile(rf"^Issue: (?:#(\d+)|({BEAD}))\s*$")
TRACKED_BY = re.compile(rf"tracked by (?:issue #(\d+)|bead ({BEAD}))", re.IGNORECASE)
TRAILER = re.compile(rf"^(Closes|Part of): (none\b.*|{BEAD})\s*$", re.IGNORECASE | re.MULTILINE)
NO_BEAD_COMMIT = re.compile(r"^(chore|fix)\((openspec|deps)\)")
# A trail in one of these phases runs no work.
ENDED = {"complete", "closed"}


def bead_of(match: re.Match) -> str:
    return f"{GITHUB_PREFIX}-{match[1]}" if match[1] else match[2]


def bead_gaps(beads: dict[str, dict]) -> list[str]:
    gaps: list[str] = []
    bodies: dict[str, list[str]] = defaultdict(list)
    for bead in beads.values():
        labels = set(bead.get("labels", []))
        live = bead["status"] != "closed"
        if not live and bead["issue_type"] == "change" and not any(lab.startswith("phase:") for lab in labels):
            gaps.append(f"change-no-phase {bead['id']} {bead['title']}")
        if live and len(bead.get("description", "")) > 40:
            bodies[bead["description"]].append(bead["id"])
        if live and bead["issue_type"] == "epic" and "kind:plan" not in labels:
            children = [b for b in beads.values() if bead["id"] in deps(b, "parent-child")]
            if children and all(b["status"] == "closed" for b in children):
                gaps.append(f"parent-all-children-closed {bead['id']} {bead['title']}")
        if bead["status"] in WORK and blockers(bead, beads):
            gaps.append(f"in-work-but-blocked {bead['id']} <- {' '.join(blockers(bead, beads))}")
        if bead["status"] in WORK and not bead.get("assignee"):
            gaps.append(f"in-work-no-holder {bead['id']} {bead['title']}")
    for ids in bodies.values():
        if len(ids) > 1:
            gaps.append("duplicate-body " + " ".join(sorted(ids)))

    for phase in open_phases(beads):
        order = plan_order(beads, phase)
        in_plan = {b["id"] for b in order}
        for bead in beads.values():
            labels = set(bead.get("labels", []))
            if bead["issue_type"] == "change" and f"phase:{phase}" in labels and order and bead["id"] not in in_plan:
                gaps.append(f"change-not-in-plan {bead['id']} is no child of a plan of phase {phase}")
        first = next_change(beads, phase)
        for bead in order:
            if bead["status"] == "open" and first and bead is not first and first["status"] == "deferred":
                gaps.append(f"next-out-of-order {bead['id']} (the first open, unblocked: {first['id']})")
    return gaps


def change_gaps(beads: dict[str, dict], root: Path) -> list[str]:
    gaps: list[str] = []
    changes = root / "openspec" / "changes"

    def named(proposal: Path) -> str | None:
        match = TRACKED_BY.search(proposal.read_text())
        return bead_of(match) if match else None

    for folder in sorted(p for p in changes.iterdir() if p.is_dir() and p.name != "archive"):
        proposal = folder / "proposal.md"
        if not proposal.is_file():
            gaps.append(f"change-without-proposal openspec/changes/{folder.name}")
            continue
        bead = named(proposal)
        status = beads.get(bead, {}).get("status") if bead else None
        if bead is None or bead not in beads:
            gaps.append(f"change-names-no-bead {folder.name}")
        elif {p.name for p in folder.iterdir()} <= DRAFT_FILES:
            if status == "closed":
                gaps.append(f"draft-change-bead-closed {folder.name} {bead}")
        elif status not in WORK:
            gaps.append(f"change-bead-status {folder.name} {bead} is {status}")
    for proposal in sorted((changes / "archive").glob("*/proposal.md")):
        bead = named(proposal)
        if bead in beads and beads[bead]["status"] != "closed":
            gaps.append(f"archived-change-bead-open {proposal.parent.name} {bead} is {beads[bead]['status']}")
    return gaps


def commit_gaps(beads: dict[str, dict], root: Path, commits: str) -> list[str]:
    done = subprocess.run(
        ["git", "log", "--format=%h%x1f%s%x1f%b%x1e", commits], cwd=root, capture_output=True, text=True
    )
    if done.returncode != 0:
        raise SystemExit(f"git log {commits} failed: {done.stderr}")
    gaps: list[str] = []
    for entry in filter(str.strip, done.stdout.split("\x1e")):
        sha, subject, body = entry.strip("\n").split("\x1f", 2)
        if NO_BEAD_COMMIT.match(subject):
            continue
        trailers = TRAILER.findall(body)
        if not trailers:
            gaps.append(f"commit-names-no-bead {sha} {subject}")
        for word, value in trailers:
            if value.lower().startswith("none"):
                continue
            if value not in beads:
                gaps.append(f"commit-names-unknown-bead {sha} {value}")
            elif word.lower() == "closes" and beads[value]["status"] != "closed":
                gaps.append(f"merged-not-closed {value} is {beads[value]['status']} ({sha} {subject})")
    return gaps


def trail_gaps(beads: dict[str, dict], trails: list[dict]) -> list[str]:
    gaps: list[str] = []
    running: dict[str, list[int]] = defaultdict(list)
    for trail in trails:
        if trail["phase"] in ENDED:
            continue
        first = (trail.get("body") or "").splitlines()[:1]
        match = INTENT.match(first[0]) if first else None
        if not first:
            if not trail["title"].startswith("chore(deps)"):
                gaps.append(f"trail-no-intent trail {trail['number']} {trail['title']}")
            continue
        if first[0].startswith("Issue: none"):
            continue
        if not match or bead_of(match) not in beads:
            gaps.append(f"trail-names-no-bead trail {trail['number']} first line {first[0]!r}")
            continue
        bead = bead_of(match)
        running[bead].append(trail["number"])
        if beads[bead]["status"] not in WORK:
            gaps.append(f"trail-bead-not-in-work trail {trail['number']} {bead} is {beads[bead]['status']}")
    for bead, numbers in running.items():
        if len(numbers) > 1:
            gaps.append(f"bead-has-two-trails {bead} trails {' '.join(map(str, sorted(numbers)))}")
    for bead in beads.values():
        if bead["status"] in WORK and bead["id"] not in running:
            holder = bead.get("assignee") or "nobody"
            gaps.append(f"work-no-trail {bead['id']} is {bead['status']}, held by {holder}, and no running trail names it")
    return gaps


def read_trails(source: Path | None) -> list[dict]:
    if source:
        return json.loads(source.read_text())["items"]
    done = subprocess.run(
        ["entire", "trail", "list", "--project", "gh/mu-portal", "--json", "--limit", "100"],
        capture_output=True,
        text=True,
    )
    if done.returncode != 0:
        raise SystemExit(f"entire trail list failed: {done.stderr}")
    data = json.loads(done.stdout)
    if data.get("nextPageToken"):
        raise SystemExit("the list of the trails has a second page, and the prototype reads one")
    return data["items"]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--dir", type=Path, required=True)
    parser.add_argument("--root", type=Path, required=True)
    parser.add_argument("--trails", type=Path)
    parser.add_argument("--commits")
    args = parser.parse_args()
    try:
        beads = load(args.dir)
        gaps = bead_gaps(beads) + change_gaps(beads, args.root)
        if args.commits:
            gaps += commit_gaps(beads, args.root, args.commits)
        gaps += trail_gaps(beads, read_trails(args.trails))
    except SystemExit as stop:
        print(stop, file=sys.stderr)
        return 2
    print("\n".join(gaps) if gaps else "no gaps")
    return 1 if gaps else 0


if __name__ == "__main__":
    sys.exit(main())
