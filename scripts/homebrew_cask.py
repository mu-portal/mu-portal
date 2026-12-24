#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Update the cask of Homebrew for a release, and try it.

The command `update` takes the cask of the tap, lets Homebrew write the version of the release and
the checksums into it, and compares them with the files of the release run. It writes the result
to target/tap/mu-portal.rb, and the commits of the tap that it read to target/tap/commits. The task
`release:tap` compares them before it pushes. The command `install` installs that cask with
Homebrew and runs the program. Neither command changes the tap on GitHub.

The tasks `release:cask` and `release:cask-install` run it, with the tag of the release in
RELEASE_VERSION. Run them on a machine for one job only, because they change the Homebrew there.
Exit status 1 means that the cask must not reach the tap.
"""

import argparse
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

TAP = "mu-portal/tap"
CASK = f"{TAP}/mu-portal"
CASK_FILE = "Casks/mu-portal.rb"
# The branches of the tap. The second one has the first cask until a final version is out.
BRANCHES = ("main", "test")

# GitHub puts Homebrew here on Linux, and leaves it out of PATH.
LINUX_BREW = "/home/linuxbrew/.linuxbrew/bin/brew"

# An update of Homebrew takes back the edit of the cask in the tap.
BREW_ENV = {"HOMEBREW_NO_AUTO_UPDATE": "1", "HOMEBREW_NO_ENV_HINTS": "1"}

UPLOADS = Path("target/uploads")
UPDATED = Path("target/tap/mu-portal.rb")
COMMITS = Path("target/tap/commits")

# The name of each checksum in the cask, with the target of its archive.
TARGETS = {
    "arm": "aarch64-apple-darwin",
    "arm64_linux": "aarch64-unknown-linux-musl",
    "x86_64_linux": "x86_64-unknown-linux-musl",
}

# An ad-hoc signature does not have it. The task `release:verify` looks at the whole signature.
SIGNED = '=identifier "io.github.mu-portal.mu-portal" and anchor apple generic'

VERSION_LINE = re.compile(r'^  version "([^"]*)"$', re.MULTILINE)


class Refused(Exception):
    """The reason why the cask must not reach the tap."""


def run(*command: str | Path) -> None:
    """Runs `command`, whose output goes to the log."""
    status = subprocess.run(command, env=os.environ | BREW_ENV).returncode
    if status != 0:
        raise Refused(f"{describe(command)} ended with the status {status}")


def output_of(*command: str | Path) -> str:
    answer = subprocess.run(
        command, env=os.environ | BREW_ENV, stdout=subprocess.PIPE, text=True
    )
    if answer.returncode != 0:
        raise Refused(f"{describe(command)} ended with the status {answer.returncode}")
    return answer.stdout


def describe(command: tuple[str | Path, ...]) -> str:
    return " ".join(str(word) for word in command)


def tapped() -> tuple[str, Path]:
    """The program `brew`, and the directory of the tap, which Homebrew then knows and trusts."""
    brew = shutil.which("brew") or LINUX_BREW
    if not Path(brew).exists():
        raise Refused("This machine has no Homebrew")
    run(brew, "tap", TAP)
    run(brew, "trust", TAP)
    return brew, Path(output_of(brew, "--repository", TAP).strip())


def cask_of_the_tap(tap: Path) -> tuple[str, str]:
    """The cask of the first branch that has one, and one line for each branch with its commit."""
    run("git", "-C", tap, "fetch", "--quiet", "origin", "+refs/heads/*:refs/remotes/origin/*")
    refs = [f"refs/remotes/origin/{branch}" for branch in BRANCHES]
    form = "--format=%(refname) %(objectname)"
    commits = output_of("git", "-C", tap, "for-each-ref", form, *refs)
    for line in commits.splitlines():
        ref, commit = line.split()
        if output_of("git", "-C", tap, "ls-tree", "--name-only", commit, CASK_FILE):
            print(f"The cask comes from {ref}, commit {commit}", flush=True)
            return output_of("git", "-C", tap, "show", f"{commit}:{CASK_FILE}"), commits
    raise Refused(f"The tap {TAP} has no {CASK_FILE} on the branches {' and '.join(BRANCHES)}")


def version_of(cask: str) -> str:
    versions = VERSION_LINE.findall(cask)
    if len(versions) != 1:
        raise Refused(f"The cask has {len(versions)} lines with a version, not one")
    return versions[0]


def compare_checksums(cask: str) -> None:
    """Refuses a checksum of the cask that differs from the one of the release run."""
    for name, target in TARGETS.items():
        archive = f"mu-portal-{target}.tar.gz"
        file = UPLOADS / f"artifacts-build-local-{target}" / f"{archive}.sha256"
        if not file.is_file():
            raise Refused(f"There is no checksum file {file}")
        checksum, _, names = file.read_text().strip().partition(" ")
        if names.lstrip(" *") != archive:
            raise Refused(f"{file} is not the checksum of {archive}")
        found = re.findall(rf'\b{name}: +"([0-9a-f]{{64}})"', cask)
        if found != [checksum]:
            raise Refused(
                f"The checksum of {archive} is {checksum} in the release run, "
                f"and {' '.join(found) or 'missing'} in the cask"
            )
    # Nothing compares a checksum for another system.
    count = len(re.findall(r'"[0-9a-f]{64}"', cask))
    if count != len(TARGETS):
        raise Refused(f"The cask has {count} checksums for {len(TARGETS)} archives")


def update(version: str) -> None:
    brew, tap = tapped()
    cask, commits = cask_of_the_tap(tap)
    version_of(cask)
    file = tap / CASK_FILE
    file.parent.mkdir(exist_ok=True)
    # Homebrew refuses a cask that has the version already. No release has this one.
    file.write_text(VERSION_LINE.sub('  version "0.0.0"', cask))
    # Its audit refuses each test version.
    run(brew, "bump-cask-pr", "--write-only", "--no-audit", "--no-style", "--version", version, CASK)
    updated = file.read_text()
    if version_of(updated) != version:
        raise Refused(f"The cask has the version {version_of(updated)}, not {version}")
    compare_checksums(updated)
    UPDATED.parent.mkdir(parents=True, exist_ok=True)
    UPDATED.write_text(updated)
    COMMITS.write_text(commits)


def install(version: str) -> None:
    brew, tap = tapped()
    file = tap / CASK_FILE
    file.parent.mkdir(exist_ok=True)
    file.write_text(UPDATED.read_text())
    run(brew, "install", "--cask", CASK)
    # The link that Homebrew made, and not another `mu` on PATH.
    program = Path(output_of(brew, "--prefix").strip()) / "bin/mu"
    if sys.platform == "darwin":
        run("codesign", "--verify", "--strict", "--test-requirement", SIGNED, program.resolve())
    answer = output_of(program, "version").strip()
    # The commit of the build stands after the version.
    if not answer.startswith(f"mu {version} "):
        raise Refused(f"The installed program says '{answer}', not 'mu {version}'")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("command", choices=["update", "install"])
    command = {"update": update, "install": install}[parser.parse_args().command]
    try:
        command(os.environ["RELEASE_VERSION"].removeprefix("v"))
    except (Refused, OSError) as reason:
        print(reason, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
