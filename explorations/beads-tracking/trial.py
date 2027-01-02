#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Build the trial database of beads from the JSONL of `to_beads.py`, and check it.

It makes a new git repository in `--dir`, starts beads there, imports the rows
and compares the export of beads with the rows, field by field. It refuses a
directory that exists, and a directory whose git repository is not its own.

Exit status: 0 each field of each row came back, 1 a field differs or a step failed.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from collections import Counter
from pathlib import Path

from to_beads import CUSTOM_STATUSES, CUSTOM_TYPES, GITHUB_PREFIX, PREFIX

PLAIN = [
    "title",
    "description",
    "status",
    "priority",
    "issue_type",
    "created_at",
    "updated_at",
    "closed_at",
    "close_reason",
    "created_by",
    "external_ref",
    "metadata",
]


def run(cwd: Path, *args: str) -> str:
    done = subprocess.run(args, cwd=cwd, capture_output=True, text=True)
    if done.returncode != 0:
        raise SystemExit(f"{' '.join(args)} failed:\n{done.stdout}{done.stderr}")
    return done.stdout


def build(directory: Path, rows_file: Path) -> None:
    directory.mkdir(parents=True)
    run(directory, "git", "init", "-q", "-b", "main", ".")
    top = run(directory, "git", "rev-parse", "--show-toplevel").strip()
    if Path(top).resolve() != directory.resolve():
        raise SystemExit(f"{directory} is inside the repository {top}")
    run(directory, "git", "commit", "-q", "--allow-empty", "-m", "start")
    run(
        directory,
        "bd",
        "init",
        "--prefix",
        PREFIX,
        "--non-interactive",
        "--no-adopt",
        "--skip-agents",
        "--skip-hooks",
        "--role",
        "maintainer",
        "--quiet",
    )
    run(directory, "bd", "config", "set", "types.custom", ",".join(CUSTOM_TYPES))
    run(directory, "bd", "config", "set", "status.custom", ",".join(CUSTOM_STATUSES))
    run(directory, "bd", "config", "set", "allowed_prefixes", GITHUB_PREFIX)
    print(run(directory, "bd", "import", str(rows_file.resolve())).strip())


def shape(row: dict) -> dict:
    """The fields of a row that the check compares, in one form for both sides."""
    out = {name: row.get(name) for name in PLAIN}
    out["description"] = out["description"] or ""
    out["labels"] = sorted(row.get("labels") or [])
    out["dependencies"] = sorted(
        (d["depends_on_id"], d["type"]) for d in row.get("dependencies") or []
    )
    out["comments"] = [
        (c["author"], c["text"], c["created_at"]) for c in row.get("comments") or []
    ]
    return out


def check(directory: Path, rows_file: Path) -> Counter:
    """The count of rows that differ, for each field."""
    want = {r["id"]: shape(r) for r in map(json.loads, rows_file.read_text().splitlines())}
    export = run(directory, "bd", "export", "--all").splitlines()
    got = {
        r["id"]: shape(r)
        for r in map(json.loads, export)
        if r.get("_type", "issue") == "issue"
    }
    differ: Counter = Counter()
    for bead, row in want.items():
        if bead not in got:
            differ["missing"] += 1
            continue
        for name, value in row.items():
            if name in ("created_at", "updated_at") and value is None:
                continue
            if got[bead][name] != value:
                differ[name] += 1
                if differ[name] <= 3:
                    print(f"  {bead} {name}: want {value!r:.120} got {got[bead][name]!r:.120}")
    differ["extra"] = len(set(got) - set(want))
    print(f"{len(want)} rows sent, {len(got)} rows in beads")
    return +differ


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("rows", type=Path)
    parser.add_argument("--dir", type=Path, required=True)
    parser.add_argument("--check-only", action="store_true")
    args = parser.parse_args()
    if not args.check_only:
        if args.dir.exists():
            raise SystemExit(f"{args.dir} exists")
        build(args.dir, args.rows)
    differ = check(args.dir, args.rows)
    for name, count in sorted(differ.items()):
        print(f"differ {name}: {count}")
    if not differ:
        print("each field of each row came back")
    return 1 if differ else 0


if __name__ == "__main__":
    sys.exit(main())
