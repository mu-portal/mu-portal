#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Say if the Rust check of a commit already passed, so that an edit does not run it again.

An edit of the title or the description of a pull request changes no file, but CI runs again. The
job `affected` asks this script, and a yes skips the job `rust`. The check `ci-ok` of that run is
then green, so a yes needs proof: the newest result of each system passed, no check of the commit
failed, and no newer run stopped before its end. Each doubt is a no.

The task `ci:earlier-rust` runs it, with the commit in HEAD_COMMIT. It writes `passed=true` or
`passed=false` to the file in GITHUB_OUTPUT, and it ends with the status 0 for both.
"""

import os
import sys
from pathlib import Path

from rust_check import LIMIT, Refused, gh

# The name of the job `rust` in a run that did not start it for each system.
UNSTARTED = "rust (${{ matrix.os }})"
FAILED = {"failure", "timed_out"}


def check_passed(repo: str, commit: str, own_run: str) -> None:
    """Raises Refused unless the checks of `commit` prove that the job `rust` passed.

    The checks of the run `own_run`, which asks, do not count.
    """
    answer = gh(f"repos/{repo}/commits/{commit}/check-runs?filter=latest&per_page={LIMIT}")
    runs = answer["check_runs"]
    if len(runs) != answer["total_count"]:
        raise Refused(f"GitHub did not list each check of the commit {commit}")
    # The id of a check run grows with time. `latest` keeps one attempt of each run of CI.
    checks = sorted(
        (
            run
            for run in runs
            if (run["name"] == "affected" or run["name"].startswith("rust ("))
            and f"/actions/runs/{own_run}/" not in run["details_url"]
        ),
        key=lambda run: run["id"],
    )
    systems = {
        run["name"]: run
        for run in checks
        if run["name"].startswith("rust (") and run["name"] != UNSTARTED
    }
    if not systems:
        raise Refused(f"No run of the commit {commit} started the job rust")
    for name, run in systems.items():
        if run["conclusion"] != "success":
            raise Refused(f"The newest {name} of the commit {commit} did not pass")
    oldest_pass = min(run["id"] for run in systems.values())
    for run in checks:
        if run["conclusion"] in FAILED:
            raise Refused(f"A check {run['name']} of the commit {commit} failed")
        if run["id"] > oldest_pass and run["conclusion"] not in {"success", "skipped"}:
            raise Refused(f"A newer check {run['name']} of the commit {commit} did not end well")


def main() -> int:
    repo, commit = os.environ["GITHUB_REPOSITORY"], os.environ["HEAD_COMMIT"]
    own_run, output = os.environ["GITHUB_RUN_ID"], Path(os.environ["GITHUB_OUTPUT"])
    passed = "false"
    try:
        check_passed(repo, commit, own_run)
    except Refused as reason:
        print(f"{reason}, so the changed files decide", file=sys.stderr)
    else:
        passed = "true"
        print(f"The job rust already passed for the commit {commit}", file=sys.stderr)
    with output.open("a") as file:
        file.write(f"passed={passed}\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
