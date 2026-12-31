#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Say if the Rust check of a commit already passed, so that an edit does not run it again.

An edit of the title or the description of a pull request changes no file, but CI runs again. The
job `affected` asks this script, and a yes skips the job `rust`. The check `ci-ok` of that run is
then green, so a yes needs proof: the newest result of each entry of the job passed, the newest
attempt of no run failed the Rust check, and no newer run stopped before its end. If the pull
request needs macOS, one of the systems is macOS. A run that a person runs again gets a no. Each
doubt is a no.

The task `ci:earlier-rust` runs it, with the commit in HEAD_COMMIT and the need for macOS in
MACOS. Only `false` there means that Linux is enough. It writes `passed=true` or `passed=false` to
the file in GITHUB_OUTPUT, and it ends with the status 0 for both.
"""

import os
import re
import sys
from pathlib import Path

from rust_check import LIMIT, MACOS_JOB, Refused, gh

# The start of the name of the job `rust` in a run that skipped it. GitHub then fills in no value
# of the matrix, and it prints the expressions of the name in a form of its own.
UNSTARTED = "rust (${{"
FAILED = {"failure", "timed_out"}


def listed(path: str, key: str) -> list:
    """The items of a list of GitHub. Raises Refused if the page does not hold each one."""
    answer = gh(f"{path}&per_page={LIMIT}")
    items = answer[key]
    if len(items) != answer["total_count"]:
        raise Refused(f"GitHub did not list each item of {path}")
    return items


def check_passed(repo: str, commit: str, own_run: str, needs_macos: bool) -> None:
    """Raises Refused unless the runs of `commit` prove that the job `rust` passed in each
    entry that ran, and that macOS is one of them if `needs_macos`.

    The run `own_run`, which asks, does not count.
    """
    # The id of a check run grows with time. `latest` keeps one attempt of each run of CI.
    checks = sorted(
        (
            run
            for run in listed(
                f"repos/{repo}/commits/{commit}/check-runs?filter=latest", "check_runs"
            )
            if run["app"]["slug"] == "github-actions"
            and (run["name"] == "affected" or run["name"].startswith("rust ("))
            and f"/actions/runs/{own_run}/" not in run["details_url"]
        ),
        key=lambda run: run["id"],
    )
    systems = {
        run["name"]: run
        for run in checks
        if run["name"].startswith("rust (") and not run["name"].startswith(UNSTARTED)
    }
    if not systems:
        raise Refused(f"No run of the commit {commit} started the job rust")
    for name, run in systems.items():
        if run["conclusion"] != "success":
            raise Refused(f"The newest {name} of the commit {commit} did not pass")
    if needs_macos and MACOS_JOB not in systems:
        raise Refused(f"The pull request needs macOS, and the commit {commit} did not run there")
    oldest_pass = min(run["id"] for run in systems.values())
    for run in checks:
        if run["conclusion"] in FAILED:
            raise Refused(f"A check {run['name']} of the commit {commit} failed")
        if run["id"] > oldest_pass and run["conclusion"] not in {"success", "skipped"}:
            raise Refused(
                f"A newer check {run['name']} of the commit {commit} did not end well"
            )
    # A run that was cancelled while it waited has no check run, and it can be the run for a new
    # base. A run that waits now judges itself later.
    passed_in = min(
        int(re.search(r"/actions/runs/(\d+)/", run["details_url"])[1])
        for run in systems.values()
    )
    for run in listed(
        f"repos/{repo}/actions/workflows/ci.yml/runs?head_sha={commit}", "workflow_runs"
    ):
        if (
            run["id"] > passed_in
            and run["id"] != int(own_run)
            and run["conclusion"] not in {None, "success", "failure"}
        ):
            raise Refused(
                f"A newer run of CI for the commit {commit} did not run to its end"
            )


def main() -> int:
    repo, commit = os.environ["GITHUB_REPOSITORY"], os.environ["HEAD_COMMIT"]
    own_run, output = os.environ["GITHUB_RUN_ID"], Path(os.environ["GITHUB_OUTPUT"])
    attempt = os.environ["GITHUB_RUN_ATTEMPT"]
    needs_macos = os.environ["MACOS"] != "false"
    passed = "false"
    try:
        if attempt != "1":
            raise Refused("A person runs this run again")
        check_passed(repo, commit, own_run, needs_macos)
    except Refused as reason:
        print(f"{reason}, so the changed files decide", file=sys.stderr)
    except (AttributeError, KeyError, TypeError, ValueError) as error:
        print(
            f"GitHub gave an answer that is not readable ({error!r}), so the changed files decide",
            file=sys.stderr,
        )
    else:
        passed = "true"
        print(f"The job rust already passed for the commit {commit}", file=sys.stderr)
    with output.open("a") as file:
        file.write(f"passed={passed}\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
