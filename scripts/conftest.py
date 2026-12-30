"""The fixtures that several tests in this directory use."""

import os
import subprocess
from collections.abc import Callable
from pathlib import Path

import pytest


@pytest.fixture
def git(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Callable[..., str]:
    """Runs git in a new repository, which is the current directory of the test. It gives the
    answer of git, and it reads no configuration of the machine."""
    # A hook sets GIT_DIR, and then git would write to the repository of the project.
    for name in [name for name in os.environ if name.startswith("GIT_")]:
        monkeypatch.delenv(name)
    monkeypatch.setenv("GIT_CONFIG_GLOBAL", os.devnull)
    monkeypatch.setenv("GIT_CONFIG_NOSYSTEM", "1")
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
