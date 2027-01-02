#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Close each bead that a merged commit names with the trailer `Closes: <bead id>`,
such as `Closes: gh-907` or `Closes: mu-kcj`.

It reads the commits of a range of git in the current directory, such as
`ORIG_HEAD..origin/main`. Without `--apply` it only prints what it would close.
With `--apply` it runs `bd close` for each bead that is not closed yet, and the
reason names the commit. This step takes the place of the close that GitHub does
for `Closes #<number>`.

Exit status: 0 done, 1 a commit names a bead that the database does not have, 2 a
program failed.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys

CLOSES = re.compile(r"^Closes: ((?:mu|gh)-[a-z0-9]+(?:\.\d+)*)\s*$", re.IGNORECASE | re.MULTILINE)


def run(*args: str) -> str:
    done = subprocess.run(args, capture_output=True, text=True)
    if done.returncode != 0:
        print(f"{' '.join(args)} failed: {done.stderr.strip()}", file=sys.stderr)
        raise SystemExit(2)
    return done.stdout


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("commits")
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()

    missing = 0
    log = run("git", "log", "--reverse", "--format=%h%x1f%s%x1f%b%x1e", args.commits)
    for entry in filter(str.strip, log.split("\x1e")):
        sha, subject, body = entry.strip("\n").split("\x1f", 2)
        for bead in CLOSES.findall(body):
            shown = subprocess.run(["bd", "show", bead, "--json"], capture_output=True, text=True)
            if shown.returncode != 0:
                print(f"unknown {bead} ({sha} {subject})")
                missing += 1
                continue
            status = json.loads(shown.stdout)[0]["status"]
            if status == "closed":
                print(f"already closed {bead}")
            elif args.apply:
                run("bd", "close", bead, "--force", "--reason", f"merged: {sha} {subject}")
                print(f"closed {bead} (was {status}) for {sha} {subject}")
            else:
                print(f"would close {bead} (is {status}) for {sha} {subject}")
    return 1 if missing else 0


if __name__ == "__main__":
    sys.exit(main())
