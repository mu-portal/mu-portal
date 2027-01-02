#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Test the epics, formulas, molecules, custom types and custom fields of beads on the trial data.

It copies `--trial` to `--work`, adds the formula of this folder and a schema for
three metadata fields, runs the cases and writes the commands with their output to
`--out` as Markdown. The gate case reads one merged pull request of `--repo` with
`gh pr view`. It writes nothing to GitHub. The trial database itself does not change.

Exit status: 0 each step ended with the status that the case expects, 1 a step did not.
"""

from __future__ import annotations

import argparse
import shutil
import subprocess
import sys
from pathlib import Path

from sync_test import Run

HERE = Path(__file__).resolve().parent
SCHEMA = """
validation:
  metadata:
    mode: error
    fields:
      order:
        type: int
        min: 1
      pr:
        type: int
        min: 1
      surface:
        type: enum
        values: [server, tui, web, docs]
"""


def count(where: Path, *argv: str) -> int:
    done = subprocess.run(["bd", *argv, "--json"], cwd=where, capture_output=True, text=True)
    return done.stdout.count('"id":')


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--trial", type=Path, required=True)
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--repo", default="mu-portal/mu-portal")
    parser.add_argument("--pr", default="1290", help="a merged pull request of --repo")
    args = parser.parse_args()
    work = args.work.resolve()
    if work.exists():
        shutil.rmtree(work)
    work.mkdir(parents=True)
    shutil.copytree(args.trial, work / "repo")
    repo = work / "repo"
    (repo / ".beads" / "formulas").mkdir()
    shutil.copy(HERE / "formulas" / "mu-change.formula.toml", repo / ".beads" / "formulas")
    run = Run(work, "Epics, formulas, molecules, custom types and custom fields", "features_test.py")

    run.heading("1. An imported plan is an epic, and beads reads an epic with children as a molecule")
    run.sh("repo", "owner", "bd mol progress mu-549")
    run.sh("repo", "owner", "bd epic status --eligible-only")
    run.sh("repo", "owner", "bd mol stale")
    run.heading(
        "2. The waves of a plan",
        "The analysis reads only the blockers. It does not read the status, so it also lists a deferred item.",
    )
    run.sh("repo", "owner", "bd swarm validate mu-549", keep=40)
    run.heading("3. Ready work of one plan")
    run.sh("repo", "owner", "bd undefer mu-907 mu-449 mu-645")
    run.sh("repo", "owner", "bd ready --parent mu-549 --plain")

    run.heading(
        "4. The epic views read only the type epic",
        "A parent of the custom type `change` with one closed child is not in the list. The same parent as an epic is.",
    )
    run.sh("repo", "owner", 'bd create "A parent of the type change" -t change --id mu-t1 -p 3 --silent')
    run.sh("repo", "owner", 'bd create "Its one child" -t task --parent mu-t1 -p 3 --silent')
    run.sh("repo", "owner", "bd close mu-t1.1 --reason done", keep=1)
    before = run.sh("repo", "owner", "bd mol stale", keep=3)
    run.sh("repo", "owner", "bd update mu-t1 --type epic", keep=1)
    after = run.sh("repo", "owner", "bd mol stale", keep=8)
    if "mu-t1" in before or "mu-t1" not in after:
        run.failed += 1
        print("the stale view did not behave as the case expects", file=sys.stderr)

    run.heading(
        "5. A formula for the life of one change",
        "The file is `formulas/mu-change.formula.toml`. A formula is a file in the tree of git, so a pull request reviews it.",
    )
    run.sh("repo", "owner", "bd formula show mu-change", keep=16)
    run.sh("repo", "owner", "bd mol pour mu-change --var change=Block_ID --dry-run", expected=1)
    run.heading("6. The formula becomes steps under the imported change", "The steps get ids that a person can read.")
    run.sh("repo", "owner", "bd mol bond mu-change mu-907 --ref life --type parallel --var change=block-id")
    run.sh("repo", "owner", "bd children mu-907", keep=14)
    run.sh("repo", "owner", "bd ready --plain --exclude-type epic")
    run.heading("7. An agent works through the steps", "A step with an open gate cannot be claimed.")
    run.sh("repo", "agent-a", "bd update mu-907.life.propose --claim", keep=1)
    run.sh("repo", "agent-a", 'bd close mu-907.life.propose --reason "the proposal is written"', keep=1)
    run.sh("repo", "agent-a", 'bd close mu-907.life.plan-review --reason "the plan review passed"', keep=1)
    run.sh("repo", "agent-a", f'bd close mu-907.life.apply --reason "pull request {args.pr} is open"', keep=1)
    run.sh("repo", "agent-a", "bd update mu-907.life.merge --claim", expected=1)
    run.heading(
        "8. The gate reads the pull request",
        "`bd gate check` runs `gh pr view` one time for each open gate of this type. It closes the gate after the merge.",
    )
    run.sh("repo", "agent-a", f"bd update mu-907.life.gate-merge --await-id {args.pr} --set-metadata repo={args.repo}", keep=1)
    run.sh("repo", "owner", "bd gate check --type gh:pr")
    run.sh("repo", "owner", "bd mol ready --gated", keep=8)
    run.sh("repo", "owner", "bd mol current mu-907", keep=16)
    run.heading("9. The change cannot close while a step is open")
    run.sh("repo", "owner", "bd close mu-907 --reason early", expected=1)
    run.sh("repo", "agent-a", "bd close mu-907.life.merge mu-907.life.archive --reason done", keep=2)
    run.sh("repo", "agent-a", 'bd close mu-907.life.audit --reason "no gaps"', keep=1)
    run.sh("repo", "agent-a", 'bd close mu-907.life --reason "each step is done"', keep=1)
    run.sh("repo", "owner", f'bd close mu-907 --reason "merged: pull request {args.pr}"', keep=1)

    run.heading("10. A wisp is a molecule that does not sync", "The export for the views does not hold it.")
    run.sh("repo", "owner", "bd mol wisp mu-change --var change=audit-round", keep=6)
    export = subprocess.run(["bd", "export"], cwd=repo, capture_output=True, text=True).stdout
    run.say(f"lines of `bd export` that name audit-round: {export.count('audit-round')}")
    if "audit-round" in export:
        run.failed += 1

    run.heading("11. A formula from a plan that exists")
    run.sh("repo", "owner", "bd mol distill mu-1210 phase-plan --dry-run")

    run.heading(
        "12. A schema for the custom fields",
        "The fields are keys of the metadata. This text is added to `.beads/config.yaml`:\n\n```yaml" + SCHEMA + "```",
    )
    with (repo / ".beads" / "config.yaml").open("a") as config:
        config.write(SCHEMA)
    run.sh("repo", "owner", "bd update mu-449 --set-metadata order=abc", expected=1)
    run.sh("repo", "owner", "bd update mu-449 --set-metadata surface=phone", expected=1)
    run.sh("repo", "owner", "bd update mu-449 --set-metadata surface=tui --set-metadata pr=1300", keep=1)
    run.sh("repo", "owner", "bd list --metadata-field surface=tui --flat")
    run.say(
        "A filter reads only a key of the top level.\n"
        f"items with the key gh: {count(repo, 'list', '--has-metadata-key', 'gh', '--status', 'all', '--limit', '0')}\n"
        f"items with gh.status=Parked: {count(repo, 'list', '--metadata-field', 'gh.status=Parked', '--status', 'all', '--limit', '0')}\n"
        f"items with order=1: {count(repo, 'list', '--metadata-field', 'order=1', '--status', 'all', '--limit', '0')}"
    )
    run.heading("13. The link of an item to its OpenSpec change")
    run.sh("repo", "owner", "bd update mu-449 --spec-id openspec/changes/world-tabs", keep=1)
    run.sh("repo", "owner", "bd list --spec openspec/changes/ --flat")
    run.heading("14. Required sections for a custom type")
    run.sh("repo", "owner", 'bd config set lint.sections.change "Why, What Changes"', keep=1)
    run.sh("repo", "owner", "bd lint mu-449 mu-645", expected=None, keep=9)

    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text("\n".join(run.text))
    print(f"{run.failed} steps with an unexpected status -> {args.out}")
    return 1 if run.failed else 0


if __name__ == "__main__":
    sys.exit(main())
