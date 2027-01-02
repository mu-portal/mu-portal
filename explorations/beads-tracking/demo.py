#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Run the daily flow on a copy of the trial database, and write what each step printed.

It copies `--trial` to `--work`, runs each step there and writes the commands with
their output to `--out` as Markdown. The trial database itself does not change.

Exit status: 0 each step ended with the status that the flow expects, 1 a step did not.
"""

from __future__ import annotations

import argparse
import os
import shlex
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
VIEWS = f"uv run --script {HERE / 'views.py'}"
READY = "bd ready --plain --exclude-type epic"

# (heading or None, actor, command, expected exit status)
STEPS: list[tuple[str | None, str, str, int]] = [
    ("1. The overview after the import", "owner", f"{VIEWS} overview", 0),
    ("2. The owner chooses the next items", "owner", "bd undefer gh-907 gh-449", 0),
    (None, "owner", "bd priority gh-907 1", 0),
    (None, "owner", READY, 0),
    ("3. An agent claims an item", "agent-a", "bd update gh-907 --claim", 0),
    ("A second agent cannot claim the same item", "agent-b", "bd update gh-907 --claim", 1),
    ("The second agent takes the next ready item in one step", "agent-b", "bd ready --claim --exclude-type epic", 0),
    (None, "owner", "bd list --status in_progress --flat", 0),
    ("4. The pull request opens", "agent-a", "bd update gh-907 --status in_review --set-metadata pr=1300", 0),
    (
        "5. A review defers a row to a follow-up",
        "agent-a",
        'bd create "The id of a block is not checked on restore" -t task -l kind:followup,phase:2 -p 4 '
        '-s deferred --deps discovered-from:gh-907 -d "A row that the review of the change deferred." --id mu-demo1',
        0,
    ),
    (None, "owner", "bd show mu-demo1", 0),
    ("6. The merge closes the item", "owner", 'bd close gh-907 --reason "merged: pull request 1300"', 0),
    (None, "owner", f"{VIEWS} next", 0),
    ("7. A blocker holds an item back", "owner", "bd undefer gh-346 gh-347", 0),
    (None, "owner", READY, 0),
    ("An agent cannot claim a blocked item", "agent-b", "bd update gh-347 --claim", 1),
    (None, "owner", 'bd close gh-346 --force --reason "merged: pull request 1301"', 0),
    (None, "owner", READY, 0),
    ("8. The history of one item", "owner", "bd history gh-907 --limit 4", 0),
    ("9. The triage view", "owner", f"{VIEWS} triage", 0),
    (None, "owner", "bd epic status --eligible-only", 0),
    (
        "10. The audit, with five made-up trails",
        "owner",
        f"uv run --script {HERE / 'audit_beads.py'} --dir . --root {HERE.parent.parent} --trails {HERE / 'fixtures' / 'trails.json'}",
        1,
    ),
]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--trial", type=Path, required=True)
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    if args.work.exists():
        shutil.rmtree(args.work)
    shutil.copytree(args.trial, args.work)

    text = ["# The daily flow in beads, on the imported data\n"]
    text.append("`demo.py` wrote this file. Each block is one command and what it printed.\n")
    failed = 0
    for heading, actor, command, expected in STEPS:
        env = {**os.environ, "BEADS_ACTOR": actor, "NO_COLOR": "1"}
        done = subprocess.run(shlex.split(command), cwd=args.work, env=env, capture_output=True, text=True)
        output = (done.stdout + done.stderr).strip().replace(str(HERE.parent.parent), "<repo>").replace("<repo>/explorations/beads-tracking", ".")
        if heading:
            text.append(f"\n## {heading}\n")
        shown = command.replace(str(HERE.parent.parent), "<repo>").replace("<repo>/explorations/beads-tracking", ".")
        text.append(f"```console\n[{actor}]$ {shown}\n{output}\n[exit {done.returncode}]\n```\n")
        if done.returncode != expected:
            failed += 1
            print(f"exit {done.returncode}, expected {expected}: {command}", file=sys.stderr)
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text("\n".join(text))
    print(f"{len(STEPS)} steps, {failed} with an unexpected status -> {args.out}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
