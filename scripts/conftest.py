"""The fixtures that several tests in this directory use."""

import json
import os
import subprocess
import tomllib
from collections.abc import Callable
from pathlib import Path
from typing import Any

import pytest
import yaml


@pytest.fixture(scope="session")
def repo() -> Path:
    """The root of the repository."""
    return Path(__file__).resolve().parents[1]


@pytest.fixture(scope="session")
def mise(repo: Path) -> dict[str, Any]:
    """The settings of mise.toml."""
    return tomllib.loads((repo / "mise.toml").read_text())


@pytest.fixture(scope="session")
def task_script(mise: dict[str, Any]) -> Callable[[str], str]:
    """Gives the script of a task of mise.toml whose `run` is one text."""
    return lambda task: mise["tasks"][task]["run"]


@pytest.fixture(scope="session")
def workflow(repo: Path) -> Callable[[str], dict[str, Any]]:
    """Reads a workflow by the name of its file. Each value is a text, also `false` and a number.
    So the key `on` stays a text, which other loaders of YAML read as true."""

    def read(name: str) -> dict[str, Any]:
        return yaml.load((repo / ".github/workflows" / name).read_text(), yaml.BaseLoader)

    return read


@pytest.fixture(scope="session")
def signing_identifier() -> str:
    """The code identity of a signed `mu` in a release. Another value takes the access from each
    Keychain item that a signed build made. The Rust tests of the task `build` hold it too."""
    return "io.github.mu-portal.mu-portal"


@pytest.fixture(scope="session")
def release_targets() -> dict[str, str]:
    """A target of a release for each system."""
    return {"macos": "aarch64-apple-darwin", "linux": "x86_64-unknown-linux-musl"}


class StandIns:
    """A directory with stand-ins for tools. Each one writes its base name and its arguments as one
    line of JSON to the file `calls`. So two stand-ins have two base names."""

    # A stand-in that cannot write its call fails, so no call goes unseen.
    LOG = (
        """/usr/bin/jq -nc '$ARGS.positional' --args -- "${0##*/}" "$@" >> "$CALLS" || exit 97"""
    )

    def __init__(self, path: Path) -> None:
        self.path = path
        self.names: set[str] = set()
        (path / "bin").mkdir()

    def write(self, file: str, text: str) -> Path:
        path = self.path / file
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
        return path

    def tool(self, file: str, script: str) -> None:
        """Puts a stand-in at `file`, such as `bin/cargo`, that runs `script` after its log."""
        self.names.add(Path(file).name)
        self.write(file, f"#!/bin/sh\n{self.LOG}\n{script}\n").chmod(0o755)

    def run(
        self, script: str, env: dict[str, str] | None = None, directory: str = "."
    ) -> subprocess.CompletedProcess[str]:
        """Runs a script with the stand-ins first on `PATH`, and with no other variable than
        `env`. A `PATH` in `env` replaces this one, and then the script finds no stand-in. The
        shell gets no `errexit`, because the settings of a user can take it away. A script that
        hangs fails the test after a minute."""
        path = {"PATH": f"{self.path}/bin:/usr/bin:/bin", "CALLS": f"{self.path}/calls"}
        return subprocess.run(
            ["/bin/sh", "-c", script],
            cwd=self.path / directory,
            env=path | (env or {}),
            capture_output=True,
            text=True,
            timeout=60,
        )

    def calls(self, name: str) -> list[list[str]]:
        """The arguments of each call of the stand-in `name`."""
        assert name in self.names, f"no stand-in has the name {name}"
        calls = self.path / "calls"
        lines = calls.read_text().splitlines() if calls.exists() else []
        return [args for tool, *args in map(json.loads, lines) if tool == name]


@pytest.fixture
def stand_ins(tmp_path_factory: pytest.TempPathFactory) -> Callable[[], StandIns]:
    """Makes a new directory for stand-ins."""
    return lambda: StandIns(tmp_path_factory.mktemp("stand-ins"))


@pytest.fixture(scope="session")
def fails_naming() -> Callable[..., None]:
    """Asserts that a script failed with status 1, and that its errors hold each of `words`."""

    def check(answer: subprocess.CompletedProcess[str], *words: str) -> None:
        assert answer.returncode == 1, answer
        for word in words:
            assert word in answer.stderr

    return check


@pytest.fixture
def git(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Callable[..., str]:
    """Runs git in a new repository, which is the current directory of the test. It gives the
    answer of git, and it reads no configuration of the machine."""
    # A hook sets GIT_DIR, and then git would write to the repository of the project.
    for name in [name for name in os.environ if name.startswith("GIT_")]:
        monkeypatch.delenv(name)
    monkeypatch.setenv("GIT_CONFIG_GLOBAL", os.devnull)
    monkeypatch.setenv("GIT_CONFIG_NOSYSTEM", "1")
    # Git reads the file `git/ignore` there, whatever the other two say.
    monkeypatch.setenv("XDG_CONFIG_HOME", str(tmp_path))
    for role in ("AUTHOR", "COMMITTER"):
        monkeypatch.setenv(f"GIT_{role}_NAME", "Test")
        monkeypatch.setenv(f"GIT_{role}_EMAIL", "test@example.org")
    repository = tmp_path / "repository"
    repository.mkdir()
    monkeypatch.chdir(repository)

    def run(*words: str) -> str:
        answer = subprocess.run(["git", *words], capture_output=True, text=True, check=True)
        return answer.stdout.strip()

    run("init", "--quiet", "--initial-branch=main")
    return run
