#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Refuse a release whose commit has no passed `ci-ok`, or whose code has no passed Rust check.

CI skips the job `rust` for a commit that changes only skipped paths, such as a page or a script. So
the check `ci-ok` of such a commit says nothing about the code. This script starts at the commit of
the release and follows the first parent of each commit of `main` to the newest one that ran the job.
It changes nothing.
The run of a pull request can leave macOS out, so the run for the push to `main` can be the first one
that shows a difference there. A passed job counts only if it also ran on macOS.
It reads only the run of CI for the push to `main`. The same commit can be the head of a pull
request, and the run of that one says nothing about `main`.
CI compares a push with the commit that `main` had before it. That commit is the first parent only
while the rules of `main` allow no forced push.

The task `release:gate` runs it, with the commit in RELEASE_COMMIT and the repository in
GITHUB_REPOSITORY. Exit status 1 means that the release must not go out.
"""

import json
import os
import subprocess
import sys
from collections.abc import Iterator

# The check that the rules of `main` require.
REQUIRED_CHECK = "ci-ok"
# The name of the job `rust` on macOS. It holds the label of the matrix, also on another runner.
MACOS_JOB = "rust (macos-latest)"
# The most items that one page of GitHub holds.
LIMIT = 100


class Refused(Exception):
    """The reason why the checks of GitHub give no proof."""


def gh(path: str) -> object:
    """The answer of the GitHub API to a read of `path`."""
    answer = subprocess.run(["gh", "api", path], capture_output=True, text=True)
    if answer.returncode != 0:
        raise Refused(f"GitHub did not answer {path}: {answer.stderr.strip()}")
    try:
        return json.loads(answer.stdout)
    except json.JSONDecodeError as error:
        raise Refused(f"GitHub gave no JSON for {path}: {error}") from error


def first_parents(repo: str, commit: str) -> Iterator[str]:
    """`commit`, its first parent, the first parent of that one, and so on.

    It ends after the one page of LIMIT commits that it reads.
    """
    page = gh(f"repos/{repo}/commits?sha={commit}&per_page={LIMIT}")
    parents = {each["sha"]: [one["sha"] for one in each["parents"]] for each in page}
    while commit in parents:
        yield commit
        if not parents[commit]:
            return
        commit = parents[commit][0]


def push_runs(repo: str, commit: str) -> list[str]:
    """For each run of CI for the push of `commit` to `main`, the part of an address that names it.

    A run that has not ended raises Refused, because a second attempt of a run keeps the checks
    of the first one until its own jobs start.
    """
    answer = gh(
        f"repos/{repo}/actions/workflows/ci.yml/runs"
        f"?head_sha={commit}&event=push&branch=main&per_page={LIMIT}"
    )
    runs = answer["workflow_runs"]
    if len(runs) != answer["total_count"]:
        raise Refused(f"GitHub did not list each run of the commit {commit}")
    if not runs:
        raise Refused(f"GitHub lists no run of CI for a push of the commit {commit} to main")
    if any(run["status"] != "completed" for run in runs):
        raise Refused(f"A run of CI for the push of the commit {commit} to main has not ended")
    return [f"/actions/runs/{run['id']}/" for run in runs]


def push_checks(repo: str, commit: str) -> list[tuple[str, str]]:
    """The name and the result of each check of the run of CI for the push of `commit`."""
    answer = gh(
        f"repos/{repo}/commits/{commit}/check-runs?filter=latest&per_page={LIMIT}"
    )
    runs = answer["check_runs"]
    if len(runs) != answer["total_count"]:
        raise Refused(f"GitHub did not list each check of the commit {commit}")
    pushed = push_runs(repo, commit)
    # A check that still runs has no conclusion, so its status stands in. Another app can give
    # its check any address, so only a check of GitHub Actions counts.
    return [
        (run["name"], run["conclusion"] or run["status"])
        for run in runs
        if run["app"]["slug"] == "github-actions"
        and any(part in run["details_url"] for part in pushed)
    ]


def passed_ci(repo: str, commit: str) -> None:
    """Raises Refused unless the required check passed for the push of `commit`."""
    checks = push_checks(repo, commit)
    results = {result for name, result in checks if name == REQUIRED_CHECK}
    if results != {"success"}:
        raise Refused(
            f"The check {REQUIRED_CHECK} of the commit {commit} did not pass: "
            f"{', '.join(sorted(results)) or 'no run'}"
        )


def ran_rust(repo: str, commit: str) -> bool:
    """True if each job `rust` of `commit` passed and one of them ran on macOS, and False if CI
    decided to skip the job.

    Any other result raises Refused, so the search never goes past a commit whose check failed.
    """
    # A skipped job has one run, whose name holds the text of the matrix.
    results = push_checks(repo, commit)
    rust = {result for name, result in results if name.startswith("rust (")}
    affected = {result for name, result in results if name == "affected"}
    if rust == {"success"}:
        if not any(name == MACOS_JOB for name, _ in results):
            raise Refused(f"The Rust check of the commit {commit} did not run on macOS")
        return True
    if rust == {"skipped"} and affected == {"success"}:
        return False
    raise Refused(
        f"The Rust check of the commit {commit} did not pass. "
        f"The job rust: {', '.join(sorted(rust)) or 'no run'}. "
        f"The job affected: {', '.join(sorted(affected)) or 'no run'}"
    )


def checked_commit(repo: str, commit: str) -> str:
    """The newest commit up to `commit` that ran the job `rust`, which passed."""
    for each in first_parents(repo, commit):
        if ran_rust(repo, each):
            return each
    raise Refused(
        f"None of the last {LIMIT} commits up to {commit} ran the Rust check"
    )


def main() -> int:
    repo, commit = os.environ["GITHUB_REPOSITORY"], os.environ["RELEASE_COMMIT"]
    try:
        checked = checked_commit(repo, commit)
        passed_ci(repo, commit)
    except Refused as reason:
        print(reason, file=sys.stderr)
        return 1
    print(f"The Rust check passed for the commit {checked}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
