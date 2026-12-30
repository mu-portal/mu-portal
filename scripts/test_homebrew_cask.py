"""Tests of homebrew_cask.py, with stand-ins for `brew`, `mu` and `codesign`.

Run: mise run test:scripts. The tap is a local repository, and git runs for real.
"""

import json
import os
import shlex
import subprocess
import sys
import tomllib
from collections.abc import Callable
from pathlib import Path

import pytest

import homebrew_cask

VERSION = "0.2.0-rc.3"

# The checksum of each archive in the release run.
SUMS = {"arm": "a" * 64, "arm64_linux": "b" * 64, "x86_64_linux": "c" * 64}
OLD_SUMS = {"arm": "1" * 64, "arm64_linux": "2" * 64, "x86_64_linux": "3" * 64}

# A stand-in for `brew`. The file brew.json gives the address and the directory of the tap, the
# prefix, the version and the checksums that an update writes, and the commands that fail. As the
# real one, it refuses an update to the version that the cask has already, a cask of a tap that
# nobody trusts, and a test version in an audit. Without HOMEBREW_NO_AUTO_UPDATE, it can take back
# an edit of the tap, so it refuses that too.
BREW = """#!{python}
import json, os, re, subprocess, sys
from pathlib import Path

here = Path({here!r})
settings = json.loads((here / "brew.json").read_text())
args = sys.argv[1:]
with open(here / "brew-calls.jsonl", "a") as file:
    file.write(json.dumps(args) + "\\n")
cask = Path(settings["tap"], "Casks/mu-portal.rb")
trusted = here / "trusted"
if args[0] in settings["fails"]:
    sys.exit(1)
elif args[0] in ["bump-cask-pr", "install"] and not trusted.exists():
    sys.exit("nobody trusts the tap")
elif args[0] in ["bump-cask-pr", "install"] and "HOMEBREW_NO_AUTO_UPDATE" not in os.environ:
    sys.exit("an update of Homebrew takes back the cask")
elif args[0] == "tap":
    if not Path(settings["tap"]).exists():
        subprocess.run(["git", "clone", "--quiet", settings["remote"], settings["tap"]], check=True)
elif args == ["trust", "mu-portal/tap"]:
    trusted.touch()
elif args[0] == "--repository":
    print(settings["tap"])
elif args[0] == "--prefix":
    print(settings["prefix"])
elif args[0] == "bump-cask-pr":
    text = cask.read_text()
    (here / "before.rb").write_text(text)
    version = args[args.index("--version") + 1]
    if f'"{{version}}"' in text:
        sys.exit("the cask has this version already")
    if "-" in version and "--no-audit" not in args:
        sys.exit("the audit refuses a test version")
    text = re.sub(r'version ".*"', f'version "{{settings["writes"] or version}}"', text)
    for name, checksum in settings["sums"].items():
        text = re.sub(rf'\\b({{name}}: +)"\\w{{{{64}}}}"', rf'\\1"{{checksum}}"', text)
    cask.write_text(text)
elif args[0] == "install":
    (here / "installed.rb").write_text(cask.read_text())
    Path(settings["prefix"], "bin/mu").symlink_to(here / "program/mu")
"""


def cask(version: str, sums: dict[str, str], more: str = "") -> str:
    return f"""cask "mu-portal" do
  arch arm: "aarch64", intel: "x86_64"

  version "{version}"
  sha256 arm:          "{sums["arm"]}",
         arm64_linux:  "{sums["arm64_linux"]}",
         x86_64_linux: "{sums["x86_64_linux"]}"
{more}
  binary "mu"
end
"""


class Machine:
    """A machine for one job: Homebrew, the tap on GitHub and the uploads of the release run."""

    def __init__(self, directory: Path) -> None:
        self.directory = directory
        self.remote = directory / "remote"
        self.prefix = directory / "prefix"
        self.updated = directory / "target/tap/mu-portal.rb"
        (self.prefix / "bin").mkdir(parents=True)
        (directory / "bin").mkdir()
        (directory / "program").mkdir()
        self.settings: dict[str, object] = {
            "remote": str(self.remote),
            "tap": str(directory / "tap"),
            "prefix": str(self.prefix),
            "sums": SUMS,
            "writes": None,
            "fails": [],
        }
        self.brew()
        self.program(
            directory / "bin/brew", BREW.format(python=sys.executable, here=str(directory))
        )
        self.git("init", "--quiet", "--initial-branch=main", str(self.remote))
        self.commit("README.md", "The tap")
        for name, target in homebrew_cask.TARGETS.items():
            self.checksum_file(target).parent.mkdir(parents=True)
            self.checksum_file(target).write_text(f"{SUMS[name]} *mu-portal-{target}.tar.gz\n")

    def brew(self, **settings: object) -> None:
        self.settings |= settings
        (self.directory / "brew.json").write_text(json.dumps(self.settings))

    def program(self, path: Path, text: str) -> None:
        path.write_text(text)
        path.chmod(0o755)

    def mu(self, version: str, status: int = 0) -> None:
        """Puts the program into the archive. Homebrew links it."""
        self.program(
            self.directory / "program/mu",
            f'#!/bin/sh\n[ "$*" = version ] && echo "mu {version} (0c0ffee 2026-01-02)"\nexit {status}\n',
        )

    def git(self, *args: str) -> None:
        subprocess.run(["git", *args], check=True)

    def commit(self, file: str, text: str) -> None:
        path = self.remote / file
        path.parent.mkdir(exist_ok=True)
        path.write_text(text)
        self.git("-C", str(self.remote), "add", "--all")
        self.git("-C", str(self.remote), "commit", "--quiet", "--message=change")

    def cask_on(self, branch: str, text: str) -> None:
        self.git("-C", str(self.remote), "switch", "--quiet", "--force-create", branch)
        self.commit("Casks/mu-portal.rb", text)
        self.git("-C", str(self.remote), "switch", "--quiet", "main")

    def checksum_file(self, target: str) -> Path:
        uploads = self.directory / "target/uploads"
        return uploads / f"artifacts-build-local-{target}/mu-portal-{target}.tar.gz.sha256"

    def calls(self, command: str) -> list[list[str]]:
        """The arguments of each call of `brew <command>`."""
        lines = (self.directory / "brew-calls.jsonl").read_text().splitlines()
        return [call for call in map(json.loads, lines) if call[0] == command]


@pytest.fixture
def machine(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Machine:
    # Nothing of the person who runs the test reaches git or the script.
    for name in list(os.environ):
        monkeypatch.delenv(name)
    for name, value in {
        "PATH": f"{tmp_path}/bin:/usr/bin:/bin",
        "HOME": str(tmp_path),
        "GIT_CONFIG_NOSYSTEM": "1",
        "GIT_AUTHOR_NAME": "A Test",
        "GIT_AUTHOR_EMAIL": "test@example.invalid",
        "GIT_COMMITTER_NAME": "A Test",
        "GIT_COMMITTER_EMAIL": "test@example.invalid",
        "RELEASE_VERSION": f"v{VERSION}",
    }.items():
        monkeypatch.setenv(name, value)
    monkeypatch.chdir(tmp_path)
    # The signature has a test of its own.
    monkeypatch.setattr(sys, "platform", "linux")
    return Machine(tmp_path)


def run(monkeypatch: pytest.MonkeyPatch, command: str) -> int:
    monkeypatch.setattr(sys, "argv", ["homebrew_cask.py", command])
    return homebrew_cask.main()


@pytest.fixture
def updates(machine: Machine, monkeypatch: pytest.MonkeyPatch) -> Machine:
    """A machine whose tap has the cask of an older version on main."""
    machine.cask_on("main", cask("0.1.0", OLD_SUMS, more="  # A line of the owner"))
    return machine


def test_a_new_version(updates: Machine, monkeypatch: pytest.MonkeyPatch) -> None:
    assert run(monkeypatch, "update") == 0
    before = (updates.directory / "before.rb").read_text()
    assert before == cask("0.0.0", OLD_SUMS, more="  # A line of the owner")
    [call] = updates.calls("bump-cask-pr")
    options = ["--write-only", "--no-audit", "--no-style", "--version", VERSION]
    assert call == ["bump-cask-pr", *options, "mu-portal/tap/mu-portal"]
    assert updates.updated.read_text() == cask(VERSION, SUMS, more="  # A line of the owner")


def test_the_commits_of_the_tap(updates: Machine, monkeypatch: pytest.MonkeyPatch) -> None:
    updates.cask_on("test", cask("0.2.0-rc.2", OLD_SUMS))
    updates.cask_on("another", cask("0.2.0-rc.2", OLD_SUMS))
    assert run(monkeypatch, "update") == 0
    expected = ""
    for branch in ["main", "test"]:
        command = ["git", "-C", str(updates.remote), "rev-parse", branch]
        commit = subprocess.run(command, check=True, capture_output=True, text=True).stdout
        expected += f"refs/remotes/origin/{branch} {commit}"
    assert (updates.directory / "target/tap/commits").read_text() == expected


def test_the_machine_has_an_older_copy_of_the_tap(
    machine: Machine, monkeypatch: pytest.MonkeyPatch
) -> None:
    machine.git("clone", "--quiet", str(machine.remote), str(machine.directory / "tap"))
    machine.cask_on("main", cask("0.1.0", OLD_SUMS))
    assert run(monkeypatch, "update") == 0
    assert machine.updated.read_text() == cask(VERSION, SUMS)


def test_homebrew_is_not_on_the_path(updates: Machine, monkeypatch: pytest.MonkeyPatch) -> None:
    brew = updates.directory / "linux-brew"
    (updates.directory / "bin/brew").rename(brew)
    monkeypatch.setattr(homebrew_cask, "LINUX_BREW", str(brew))
    assert run(monkeypatch, "update") == 0


def test_a_machine_with_no_homebrew(
    updates: Machine, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    (updates.directory / "bin/brew").unlink()
    monkeypatch.setattr(homebrew_cask, "LINUX_BREW", str(updates.directory / "linux-brew"))
    assert run(monkeypatch, "update") == 1
    assert "This machine has no Homebrew" in capsys.readouterr().err


def test_the_cask_of_main_comes_first(updates: Machine, monkeypatch: pytest.MonkeyPatch) -> None:
    updates.cask_on("test", cask("0.2.0-rc.2", OLD_SUMS, more="  # A line of the branch test"))
    assert run(monkeypatch, "update") == 0
    assert "A line of the owner" in updates.updated.read_text()


def test_the_first_cask(machine: Machine, monkeypatch: pytest.MonkeyPatch) -> None:
    machine.cask_on("test", cask("0.0.0", OLD_SUMS))
    assert run(monkeypatch, "update") == 0
    assert machine.updated.read_text() == cask(VERSION, SUMS)


def test_no_cask_on_both_branches(
    machine: Machine, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    assert run(monkeypatch, "update") == 1
    assert "The tap mu-portal/tap has no Casks/mu-portal.rb" in capsys.readouterr().err


@pytest.mark.parametrize(("name", "target"), homebrew_cask.TARGETS.items())
def test_another_checksum_in_the_cask(
    updates: Machine,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    name: str,
    target: str,
) -> None:
    updates.brew(sums=SUMS | {name: "d" * 64})
    assert run(monkeypatch, "update") == 1
    assert f"The checksum of mu-portal-{target}.tar.gz is" in capsys.readouterr().err
    assert not updates.updated.exists()


def test_a_checksum_for_another_system(
    updates: Machine, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    updates.cask_on("main", cask("0.1.0", OLD_SUMS, more=f'  sha256 x86_64: "{"4" * 64}"'))
    assert run(monkeypatch, "update") == 1
    assert "The cask has 4 checksums for 3 archives" in capsys.readouterr().err


def test_the_targets_are_the_ones_of_a_release(repo: Path) -> None:
    settings = tomllib.loads((repo / "dist-workspace.toml").read_text())
    assert set(homebrew_cask.TARGETS.values()) == set(settings["dist"]["targets"])


@pytest.mark.parametrize("target", homebrew_cask.TARGETS.values())
def test_no_checksum_file(
    updates: Machine,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    target: str,
) -> None:
    updates.checksum_file(target).unlink()
    assert run(monkeypatch, "update") == 1
    assert f"mu-portal-{target}.tar.gz.sha256" in capsys.readouterr().err
    assert not updates.updated.exists()


def test_the_checksum_of_another_file(
    updates: Machine, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    updates.checksum_file("aarch64-apple-darwin").write_text(f"{SUMS['arm']} *mu.pkg\n")
    assert run(monkeypatch, "update") == 1
    assert "is not the checksum of mu-portal-aarch64-apple-darwin" in capsys.readouterr().err


@pytest.mark.parametrize("sums", [SUMS, OLD_SUMS], ids=["the same checksums", "other checksums"])
def test_the_same_version_again(
    machine: Machine, monkeypatch: pytest.MonkeyPatch, sums: dict[str, str]
) -> None:
    machine.cask_on("test", cask(VERSION, sums))
    assert run(monkeypatch, "update") == 0
    assert machine.updated.read_text() == cask(VERSION, SUMS)


def test_the_update_fails(
    updates: Machine, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    updates.brew(fails=["bump-cask-pr"])
    assert run(monkeypatch, "update") == 1
    assert "mu-portal/tap/mu-portal ended with the status 1" in capsys.readouterr().err
    assert not updates.updated.exists()


@pytest.mark.parametrize("command", ["tap", "trust"])
def test_homebrew_does_not_take_the_tap(
    updates: Machine,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    command: str,
) -> None:
    updates.brew(fails=[command])
    assert run(monkeypatch, "update") == 1
    assert f"{command} mu-portal/tap ended with the status 1" in capsys.readouterr().err


def test_github_does_not_give_the_tap(
    updates: Machine, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    updates.git("clone", "--quiet", str(updates.remote), str(updates.directory / "tap"))
    updates.remote.rename(updates.directory / "gone")
    assert run(monkeypatch, "update") == 1
    assert "+refs/heads/*:refs/remotes/origin/* ended with the status" in capsys.readouterr().err


def test_the_update_writes_another_version(
    updates: Machine, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    updates.brew(writes="0.2.0")
    assert run(monkeypatch, "update") == 1
    assert f"The cask has the version 0.2.0, not {VERSION}" in capsys.readouterr().err
    assert not updates.updated.exists()


@pytest.mark.parametrize("lines", [0, 2])
def test_a_cask_with_no_clear_version(
    machine: Machine,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    lines: int,
) -> None:
    line = '  version "0.1.0"\n'
    machine.cask_on("main", cask("0.1.0", OLD_SUMS).replace(line, line * lines))
    assert run(monkeypatch, "update") == 1
    assert f"The cask has {lines} lines with a version" in capsys.readouterr().err


@pytest.fixture
def installs(machine: Machine) -> Machine:
    """A machine with the updated cask, whose install gives the program of the release."""
    machine.updated.parent.mkdir(parents=True)
    machine.updated.write_text(cask(VERSION, SUMS))
    machine.mu(VERSION)
    return machine


def test_the_installed_program_is_the_one_of_the_release(
    installs: Machine, monkeypatch: pytest.MonkeyPatch
) -> None:
    assert run(monkeypatch, "install") == 0
    assert installs.calls("install") == [["install", "--cask", "mu-portal/tap/mu-portal"]]
    assert (installs.directory / "installed.rb").read_text() == cask(VERSION, SUMS)


# The second one starts with the version of the release.
@pytest.mark.parametrize("other", ["0.2.0-rc.2", f"{VERSION}0"])
def test_the_installed_program_has_another_version(
    installs: Machine,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    other: str,
) -> None:
    installs.mu(other)
    assert run(monkeypatch, "install") == 1
    assert f"says 'mu {other} (" in capsys.readouterr().err


def test_the_installed_program_fails(installs: Machine, monkeypatch: pytest.MonkeyPatch) -> None:
    installs.mu(VERSION, status=1)
    assert run(monkeypatch, "install") == 1


def test_a_failed_install(
    installs: Machine, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    # The right program is there, so only the status of Homebrew tells the failure.
    (installs.prefix / "bin/mu").symlink_to(installs.directory / "program/mu")
    installs.brew(fails=["install"])
    assert run(monkeypatch, "install") == 1
    assert "mu-portal/tap/mu-portal ended with the status 1" in capsys.readouterr().err


@pytest.mark.parametrize("status", [0, 1])
def test_the_signature_after_the_install(
    installs: Machine, monkeypatch: pytest.MonkeyPatch, signing_identifier: str, status: int
) -> None:
    calls = installs.directory / "codesign-calls"
    installs.program(
        installs.directory / "bin/codesign",
        f"#!/bin/sh\nprintf '%s\\n' \"$@\" >> '{calls}'\nexit {status}\n",
    )
    monkeypatch.setattr(sys, "platform", "darwin")
    assert run(monkeypatch, "install") == status
    # Apple's mark is not in an ad-hoc signature.
    requirement = f'=identifier "{signing_identifier}" and anchor apple generic'
    program = (installs.directory / "program/mu").resolve()
    options = ["--verify", "--strict", "--test-requirement", requirement]
    assert calls.read_text().splitlines() == [*options, str(program)]


@pytest.mark.parametrize(
    ("task", "status"), [("release:cask", 0), ("release:cask-install", 1)]
)
def test_the_tasks_run_the_script(
    updates: Machine, repo: Path, task_script: Callable[[str], str], task: str, status: int
) -> None:
    *start, script, command = shlex.split(task_script(task))
    assert start == ["uv", "run", "--script"]
    answer = subprocess.run([sys.executable, repo / script, command], capture_output=True, text=True)
    assert answer.returncode == status, answer.stderr
    # The install fails, because no update came before it.
    assert updates.updated.exists() == (status == 0)
    assert ("target/tap/mu-portal.rb" in answer.stderr) == (status == 1)
