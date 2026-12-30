#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Name the commit of the base branch that the test merge of a pull request holds.

CI checks out the test merge of the head of a pull request into its base branch. The first parent of
that commit is the commit of the base branch that GitHub merged. The base that the event of the pull
request records can be older. A comparison with it also lists the files of each later commit of the
base branch, so a change of only skipped paths can then start the job `rust`.

The task `ci:merged-base` runs it, with the head of the pull request in HEAD_COMMIT. If the second
parent of the checked-out commit is that head, it writes `base=<first parent>` to the file in
GITHUB_OUTPUT. Otherwise it writes `base=`, and the filter of the job `affected` compares with the
recorded base, which can list more files. It ends with the status 0 for both.

The workflow does not run it for a change of the base branch. The head stays the same then, so a test
merge into the old base branch would pass the check of the second parent.
"""

import os
import subprocess
import sys
from pathlib import Path


def parent(number: int) -> str:
    """The parent of the checked-out commit with this number, or nothing if git names none."""
    answer = subprocess.run(
        ["git", "rev-parse", "--verify", "--quiet", f"HEAD^{number}"],
        capture_output=True,
        text=True,
    )
    return answer.stdout.strip() if answer.returncode == 0 else ""


def main() -> int:
    head, output = os.environ["HEAD_COMMIT"], Path(os.environ["GITHUB_OUTPUT"])
    base = parent(1) if head and parent(2) == head else ""
    if not base:
        print(
            "The checked-out commit is no test merge of the head, so the recorded base counts",
            file=sys.stderr,
        )
    with output.open("a", encoding="utf-8") as file:
        file.write(f"base={base}\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
