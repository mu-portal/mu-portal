"""Tests of the shell task `release:tap`, with a local repository in the place of the tap.

Run: mise run test:scripts. git runs for real.
"""

import subprocess
from collections.abc import Callable
from pathlib import Path

import pytest

CASK = "Casks/mu-portal.rb"


def cask(version: str, more: str = "") -> str:
    return f'cask "mu-portal" do\n  version "{version}"\n{more}end\n'


class Tap:
    """The tap on GitHub, and a job that has its checkout."""

    def __init__(self, directory: Path, script: str) -> None:
        self.directory = directory
        self.script = script
        self.remote = directory / "tap.git"
        self.env = {
            "PATH": "/usr/bin:/bin",
            "HOME": str(directory),
            "GIT_CONFIG_NOSYSTEM": "1",
        }
        self.git("init", "--quiet", "--bare", "--initial-branch=main", str(self.remote))
        self.commit("main", "README.md", "The tap")

    def git(self, *args: str) -> str:
        command = ["git", "-c", "user.name=A Test", "-c", "user.email=test@example.invalid", *args]
        answer = subprocess.run(
            command, cwd=self.directory, env=self.env, stdout=subprocess.PIPE, text=True, check=True
        )
        return answer.stdout

    def commit(self, branch: str, file: str, text: str) -> None:
        """Commits a file to main, or replaces another branch with main and one more commit."""
        work = self.directory / "owner"
        if not work.exists():
            self.git("clone", "--quiet", str(self.remote), str(work))
        self.git("-C", str(work), "switch", "--quiet", "--force-create", branch)
        path = work / file
        path.parent.mkdir(exist_ok=True)
        path.write_text(text)
        self.git("-C", str(work), "add", "--all")
        self.git("-C", str(work), "commit", "--quiet", "--message=change")
        self.git("-C", str(work), "push", "--quiet", "--force", "origin", branch)
        self.git("-C", str(work), "switch", "--quiet", "--force-create", "main", "origin/main")

    def commits(self, branch: str) -> list[str]:
        """The titles of the commits of a branch, the newest one first."""
        log = self.git("-C", str(self.remote), "log", "--format=%s", branch)
        return log.splitlines()

    def branches(self) -> dict[str, str]:
        """The commit of each branch."""
        lines = self.git(
            "-C", str(self.remote), "for-each-ref", "--format=%(refname:short) %(objectname)"
        ).splitlines()
        return dict(line.split() for line in lines)

    def cask_of(self, branch: str) -> str:
        return self.git("-C", str(self.remote), "show", f"{branch}:{CASK}")

    def read(self) -> str:
        """What the job `cask` writes about the tap that it read."""
        refs = ["refs/heads/main", "refs/heads/test"]
        form = "--format=refs/remotes/origin/%(refname:lstrip=2) %(objectname)"
        return self.git("-C", str(self.remote), "for-each-ref", form, *refs)

    def push(
        self,
        version: str,
        text: str | None = None,
        read: str | None = None,
        meanwhile: Callable[[], None] = lambda: None,
    ) -> subprocess.CompletedProcess[str]:
        """Runs the task for a release whose job `cask` made the cask `text` from the tap `read`.

        `meanwhile` runs between the checkout of the tap and the task.
        """
        job = self.directory / "job"
        subprocess.run(["rm", "-rf", job], check=True)
        updated = job / "target/tap/mu-portal.rb"
        updated.parent.mkdir(parents=True)
        updated.write_text(text or cask(version))
        (updated.parent / "commits").write_text(read or self.read())
        self.git("clone", "--quiet", str(self.remote), str(job / "target/homebrew-tap"))
        meanwhile()
        return subprocess.run(
            ["sh", "-c", self.script],
            cwd=job,
            env=self.env | {"RELEASE_VERSION": f"v{version}", "TAP_APP_SLUG": "the-app"},
            capture_output=True,
            text=True,
        )


@pytest.fixture
def tap(tmp_path: Path, task_script: Callable[[str], str]) -> Tap:
    """A tap with a final version on main and a test version on the branch `test`."""
    tap = Tap(tmp_path, task_script("release:tap"))
    tap.commit("main", CASK, cask("0.9.0"))
    tap.commit("test", CASK, cask("0.10.0-rc.1"))
    return tap


@pytest.fixture
def new_tap(tmp_path: Path, task_script: Callable[[str], str]) -> Tap:
    """A tap with no cask and no branch `test`."""
    return Tap(tmp_path, task_script("release:tap"))


def test_a_final_version(tap: Tap) -> None:
    before = tap.branches()
    answer = tap.push("0.10.0")
    assert answer.returncode == 0, answer.stderr
    assert tap.cask_of("main") == cask("0.10.0")
    assert tap.commits("main") == ["mu-portal 0.10.0", "change", "change"]
    assert tap.branches()["test"] == before["test"]
    author = tap.git("-C", str(tap.remote), "log", "-1", "--format=%an <%ae> %cn", "main")
    assert author == "the-app[bot] <the-app[bot]@users.noreply.github.com> the-app[bot]\n"


def test_the_first_final_version(new_tap: Tap) -> None:
    answer = new_tap.push("0.2.0")
    assert answer.returncode == 0, answer.stderr
    assert new_tap.cask_of("main") == cask("0.2.0")
    assert new_tap.commits("main") == ["mu-portal 0.2.0", "change"]
    assert list(new_tap.branches()) == ["main"]


def test_a_test_version_goes_to_the_test_branch(tap: Tap) -> None:
    before = tap.branches()
    answer = tap.push("0.10.0-rc.2")
    assert answer.returncode == 0, answer.stderr
    assert tap.cask_of("test") == cask("0.10.0-rc.2")
    # The branch is main with one more commit, so the cask of the last test version is gone.
    assert tap.commits("test") == ["mu-portal 0.10.0-rc.2", *tap.commits("main")]
    assert tap.branches()["main"] == before["main"]


def test_a_test_version_makes_the_test_branch(new_tap: Tap) -> None:
    before = new_tap.branches()
    answer = new_tap.push("0.2.0-rc.3")
    assert answer.returncode == 0, answer.stderr
    assert new_tap.cask_of("test") == cask("0.2.0-rc.3")
    assert new_tap.branches()["main"] == before["main"]


def test_an_older_version_is_refused(tap: Tap) -> None:
    # A comparison of the texts would put 0.9.0 after 0.10.0.
    tap.commit("main", CASK, cask("0.10.0"))
    before = tap.branches()
    answer = tap.push("0.9.0")
    assert answer.returncode == 1
    assert "0.9.0" in answer.stderr and "0.10.0" in answer.stderr
    assert tap.branches() == before


def test_the_version_on_main_cannot_be_read(tap: Tap) -> None:
    tap.commit("main", CASK, "a cask with no version")
    before = tap.branches()
    answer = tap.push("0.10.0")
    assert answer.returncode == 1
    assert "no version" in answer.stderr
    assert tap.branches() == before


@pytest.mark.parametrize("version", ["0.9.0", "0.10.0-rc.1"])
def test_nothing_to_push(tap: Tap, version: str) -> None:
    before = tap.branches()
    answer = tap.push(version)
    assert answer.returncode == 0, answer.stderr
    assert tap.branches() == before


def test_the_same_version_with_another_cask(tap: Tap) -> None:
    changed = cask("0.9.0", more="  # A new checksum\n")
    answer = tap.push("0.9.0", changed)
    assert answer.returncode == 0, answer.stderr
    assert tap.cask_of("main") == changed


def test_the_cask_of_another_version(tap: Tap) -> None:
    before = tap.branches()
    answer = tap.push("0.10.0", cask("0.10.0-rc.1"))
    assert answer.returncode == 1
    assert "The updated cask has the version '0.10.0-rc.1', not '0.10.0'" in answer.stderr
    assert tap.branches() == before


@pytest.mark.parametrize("version", ["0.10.0", "0.10.0-rc.2"])
@pytest.mark.parametrize("branch", ["main", "test"])
def test_the_tap_changed_after_the_update(tap: Tap, version: str, branch: str) -> None:
    read = tap.read()
    tap.commit(branch, CASK, cask("0.9.0", more="  # A change of the owner\n"))
    before = tap.branches()
    answer = tap.push(version, read=read)
    assert answer.returncode == 1
    assert "Start the job cask again" in answer.stderr
    assert tap.branches() == before


def test_a_second_run_after_the_push(tap: Tap) -> None:
    read = tap.read()
    assert tap.push("0.10.0", read=read).returncode == 0
    before = tap.branches()
    answer = tap.push("0.10.0", read=read)
    assert answer.returncode == 0, answer.stderr
    assert tap.branches() == before


@pytest.mark.parametrize(
    ("branch", "version"), [("main", "0.10.0"), ("test", "0.10.0-rc.2")], ids=["main", "test"]
)
def test_the_branch_changes_during_the_push(tap: Tap, branch: str, version: str) -> None:
    changed = cask("0.11.0")
    answer = tap.push(version, meanwhile=lambda: tap.commit(branch, CASK, changed))
    assert answer.returncode != 0
    assert "[rejected]" in answer.stderr
    assert tap.cask_of(branch) == changed


def test_the_test_branch_appears_during_the_push(new_tap: Tap) -> None:
    changed = cask("0.11.0-rc.1")
    answer = new_tap.push("0.10.0-rc.2", meanwhile=lambda: new_tap.commit("test", CASK, changed))
    assert answer.returncode != 0
    assert "[rejected]" in answer.stderr
    assert new_tap.cask_of("test") == changed


@pytest.mark.parametrize("version", ["0.10.0", "0.10.0-rc.2"])
def test_a_push_that_fails(tap: Tap, version: str) -> None:
    hook = tap.remote / "hooks/pre-receive"
    hook.write_text("#!/bin/sh\nexit 1\n")
    hook.chmod(0o755)
    answer = tap.push(version)
    assert answer.returncode != 0
    assert "pre-receive hook declined" in answer.stderr
