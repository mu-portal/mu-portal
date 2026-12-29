"""Tests of merged_base.py. Run: mise run test:scripts"""

import os
import subprocess
import sys
from pathlib import Path

import pytest

import merged_base


def git(*words: str) -> str:
    """The answer of git in the current directory."""
    answer = subprocess.run(["git", *words], capture_output=True, text=True, check=True)
    return answer.stdout.strip()


def commit(message: str) -> str:
    git("commit", "--allow-empty", "--quiet", "--message", message)
    return git("rev-parse", "HEAD")


@pytest.fixture
def merge(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> tuple[str, str]:
    """A repository at a merge of a branch into `main`, which got a commit after the branch left
    it. It gives the first and the second parent of the merge."""
    # A hook sets GIT_DIR, and then git would write to the repository of the project.
    for name in [name for name in os.environ if name.startswith("GIT_")]:
        monkeypatch.delenv(name)
    monkeypatch.setenv("GIT_CONFIG_GLOBAL", os.devnull)
    monkeypatch.setenv("GIT_CONFIG_NOSYSTEM", "1")
    for role in ("AUTHOR", "COMMITTER"):
        monkeypatch.setenv(f"GIT_{role}_NAME", "Test")
        monkeypatch.setenv(f"GIT_{role}_EMAIL", "test@example.org")
    monkeypatch.chdir(tmp_path)
    git("init", "--quiet", "--initial-branch=main")
    commit("start")
    git("switch", "--quiet", "--create", "branch")
    head = commit("work of the branch")
    git("switch", "--quiet", "main")
    base = commit("later work of main")
    git("merge", "--quiet", "--no-ff", "--message", "test merge", "branch")
    return base, head


def output_of(head: str, tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> str:
    """What the script writes to the output of its step for the head of a pull request."""
    output = tmp_path / "output"
    monkeypatch.setenv("HEAD_COMMIT", head)
    monkeypatch.setenv("GITHUB_OUTPUT", str(output))
    assert merged_base.main() == 0
    return output.read_text(encoding="utf-8")


def test_the_test_merge_names_its_first_parent(
    merge: tuple[str, str], tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    base, head = merge

    assert output_of(head, tmp_path, monkeypatch) == f"base={base}\n"


def test_the_script_runs_as_a_program(merge: tuple[str, str], tmp_path: Path) -> None:
    base, head = merge
    output = tmp_path / "output"

    script = subprocess.run(
        [sys.executable, merged_base.__file__],
        env={**os.environ, "HEAD_COMMIT": head, "GITHUB_OUTPUT": str(output)},
        capture_output=True,
        text=True,
    )

    assert script.returncode == 0, script.stderr
    assert output.read_text(encoding="utf-8") == f"base={base}\n"


def test_the_first_parent_is_no_head(
    merge: tuple[str, str], tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    base, _ = merge

    assert output_of(base, tmp_path, monkeypatch) == "base=\n"


@pytest.mark.parametrize(
    ("checked_out", "head"),
    [
        pytest.param("HEAD", "0" * 40, id="a merge of another head"),
        pytest.param("HEAD^2", "0" * 40, id="a commit with one parent"),
        pytest.param("HEAD^2", "", id="no head and no second parent"),
    ],
)
def test_another_shape_of_the_commit_names_no_base(
    merge: tuple[str, str],
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    checked_out: str,
    head: str,
) -> None:
    git("checkout", "--quiet", checked_out)

    assert output_of(head, tmp_path, monkeypatch) == "base=\n"
