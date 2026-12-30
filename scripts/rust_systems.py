#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Say if the job `rust` of a pull request or of a push to `main` needs macOS.

Most changes have the same result on Linux and on macOS, and the macOS runner does one job at a
time. So a change needs macOS only for a Rust file with a platform condition, for a build file, for
a request in the description of the pull request, and for each doubt. A file that this script does
not know counts as a build file. A release commit changes the version in `Cargo.toml`, which is one.

The task `ci:rust-systems` runs it. CHANGED_FILES holds the changed files outside the skipped paths
as a JSON list, BASE_COMMIT the commit to compare with, and PR_BODY the description, which is empty
for a push. It writes `macos=true` or `macos=false` to the file in GITHUB_OUTPUT, and it ends with
the status 0 for both. The workflow decides alone if the job runs at all.
"""

import json
import os
import re
import subprocess
import sys
from pathlib import Path, PurePosixPath

# The line that asks for macOS, after spaces, a bullet or a quote mark.
REQUEST = re.compile(r"^[ \t>*+-]*check on macos:[ \t]*yes\b", re.IGNORECASE | re.MULTILINE)
# The files outside these places are build files.
KNOWN_FOLDERS = ("crates/", "spikes/", ".agents/")
# A Rust text that can differ by platform. Do not use `\b` here: with it, the git of a Mac finds
# less and gives no error.
CONDITION = "|".join(
    [
        "target_(os|vendor|family|env|arch|feature|has_atomic)",
        r"cfg[a-z_]*!? *[({[](.*[^a-z_])?(unix|windows)([^a-z_]|$)",
        "env::consts",
        r"env::\{([^;]*[^a-z_])?consts([^a-z_]|$)",
        "consts::(OS|FAMILY|ARCH)",
    ]
)


class Doubt(Exception):
    """The reason why the changed files give no sure answer."""


def changed_files(text: str) -> list[str]:
    """The names in a JSON list. An empty list is a doubt too. It is normal only if the job `rust`
    does not run, and then the answer has no effect."""
    try:
        files = json.loads(text)
    except json.JSONDecodeError as error:
        raise Doubt(f"The list of the changed files is not readable: {error}") from error
    if not isinstance(files, list) or not files or not all(isinstance(each, str) for each in files):
        raise Doubt("The list of the changed files is empty or not readable")
    return files


def is_build_file(name: str) -> bool:
    """True for a file that shapes the build, and for each file in an unknown place."""
    if not name.startswith(KNOWN_FOLDERS):
        return True
    path = PurePosixPath(name)
    # The folder `build/` of a crate holds the modules of its build script.
    return path.parts[0] == "crates" and (
        path.name in {"Cargo.toml", "build.rs"} or path.parts[2:3] == ("build",)
    )


def files_with_condition(commit: str) -> set[str]:
    """The Rust files of the crates that hold a platform condition in `commit`."""
    # With `-z`, git gives a name outside ASCII as it is.
    answer = subprocess.run(
        ["git", "grep", "-z", "-l", "-E", "-e", CONDITION, commit, "--", "crates/*.rs"],
        capture_output=True,
        encoding="utf-8",
        errors="replace",
    )
    # The status 1 means that no file matches. For a file that git cannot read, only the error text
    # shows the fault.
    if answer.returncode not in {0, 1} or answer.stderr:
        raise Doubt(f"git did not search the commit {commit}: {answer.stderr.strip()}")
    return {each.removeprefix(f"{commit}:") for each in answer.stdout.split("\0") if each}


def reason_for_macos(files_text: str, base: str, body: str) -> str | None:
    """Why the pull request needs macOS, or None if it does not. Raises Doubt with no sure answer."""
    if REQUEST.search(body):
        return "The description asks for macOS"
    files = changed_files(files_text)
    for name in files:
        if is_build_file(name):
            return f"{name!r} can change the build"
    if not base:
        raise Doubt("There is no base commit")
    # The base shows a condition that the pull request removes.
    conditions = files_with_condition("HEAD") | files_with_condition(base)
    for name in files:
        if name in conditions:
            return f"{name!r} holds a platform condition, or did before"
    return None


def main() -> int:
    output = Path(os.environ["GITHUB_OUTPUT"])
    try:
        reason = reason_for_macos(
            os.environ["CHANGED_FILES"], os.environ["BASE_COMMIT"], os.environ["PR_BODY"]
        )
    except Doubt as doubt:
        reason = str(doubt)
    if reason:
        print(f"{reason}, so the job rust needs macOS", file=sys.stderr)
    else:
        print("No changed file can differ by platform, so Linux is enough", file=sys.stderr)
    with output.open("a", encoding="utf-8") as file:
        file.write(f"macos={'true' if reason else 'false'}\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
