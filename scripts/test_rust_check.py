"""Tests of rust_check.py. Run: mise run test:scripts"""

import subprocess
import sys
from collections.abc import Callable
from pathlib import Path

import pytest

import rust_check
from rust_check import checked_commit

type Checks = list[tuple[str, str | None]]
type GitHub = Callable[..., None]
type Refuses = Callable[[str], None]

REPO = "owner/name"
DECIDED = ("affected", "success")
SKIP = ("rust (${{ matrix.os }})", "skipped")
SKIPPED: Checks = [DECIDED, SKIP]


def rust(macos: str | None) -> Checks:
    """The checks of a commit whose job `rust` passed on Linux."""
    return [DECIDED, ("rust (linux)", "success"), ("rust (macos)", macos)]


PASSED = rust("success")

# A stand-in for the program `gh`, for one commit with one check.
GH = """#!/bin/sh
case "$2" in
  */check-runs*) echo '{"total_count": 1, "check_runs": [{"name": "rust (linux)", "conclusion": "RESULT", "details_url": "/actions/runs/1/job/2"}]}' ;;
  */actions/runs*) echo '{"total_count": 1, "workflow_runs": [{"id": 1}]}' ;;
  *) echo '[{"sha": "c0", "parents": []}]' ;;
esac
"""


def check_runs(checks: Checks, run: int) -> list[dict[str, str | None]]:
    """The check runs of GitHub for `checks` of the run `run` of CI."""
    return [
        {
            "name": name,
            "conclusion": result,
            "status": "completed" if result else "in_progress",
            "details_url": f"https://github.com/{REPO}/actions/runs/{run}/job/1",
        }
        for name, result in checks
    ]


@pytest.fixture
def github(monkeypatch: pytest.MonkeyPatch) -> GitHub:
    """Puts a stand-in in the place of GitHub. The commit c0 has the first checks, its first
    parent c1 has the second ones, and so on. A check with no result still runs.

    These checks are of the run of the push to `main`. `pull` adds to each commit the checks of
    the run of a pull request whose head it is.
    """

    def answer(*commits: Checks, pull: Checks = []) -> None:
        answers: dict[str, object] = {
            f"repos/{REPO}/commits?sha=c0&per_page=100": [
                {"sha": f"c{n}", "parents": [{"sha": f"c{n + 1}"}, {"sha": "side"}]}
                for n in range(len(commits))
            ]
        }
        for n, checks in enumerate(commits):
            path = f"repos/{REPO}/commits/c{n}/check-runs?filter=latest&per_page=100"
            listed = check_runs(checks, 1) + check_runs(pull, 2)
            answers[path] = {"total_count": len(listed), "check_runs": listed}
            path = (
                f"repos/{REPO}/actions/runs?head_sha=c{n}&event=push&branch=main&per_page=100"
            )
            answers[path] = {"total_count": 1, "workflow_runs": [{"id": 1}]}
        monkeypatch.setattr(rust_check, "gh", answers.__getitem__)

    return answer


@pytest.fixture
def refuses(monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]) -> Refuses:
    """Makes sure that the script refuses a release of c0, and that it prints the reason."""
    monkeypatch.setenv("GITHUB_REPOSITORY", REPO)
    monkeypatch.setenv("RELEASE_COMMIT", "c0")

    def check(reason: str) -> None:
        assert rust_check.main() == 1
        assert reason in capsys.readouterr().err

    return check


@pytest.mark.parametrize(
    ("commits", "checked"),
    [
        pytest.param([PASSED], "c0", id="the commit itself"),
        pytest.param([SKIPPED, SKIPPED, PASSED, rust("failure")], "c2", id="two text commits"),
    ],
)
def test_only_text_after_a_checked_commit(
    github: GitHub, commits: list[Checks], checked: str
) -> None:
    github(*commits)
    assert checked_commit(REPO, "c0") == checked


@pytest.mark.parametrize("result", ["failure", "cancelled", "skipped", None])
def test_the_last_rust_check_did_not_pass(
    github: GitHub, refuses: Refuses, result: str | None
) -> None:
    github(SKIPPED, rust(result), PASSED)
    refuses("commit c1 did not pass")


@pytest.mark.parametrize(
    "checks",
    [
        pytest.param([], id="no checks"),
        pytest.param([SKIP], id="no job affected"),
        pytest.param([("affected", "failure"), SKIP], id="affected failed"),
        pytest.param([DECIDED], id="no job rust"),
    ],
)
def test_a_commit_with_no_decision(github: GitHub, refuses: Refuses, checks: Checks) -> None:
    github(SKIPPED, checks, PASSED)
    refuses("commit c1 did not pass")


@pytest.mark.parametrize(
    ("push", "pull", "checked"),
    [
        pytest.param(PASSED, SKIPPED, "c0", id="a pull request skipped the job"),
        pytest.param(PASSED, rust("failure"), "c0", id="a pull request failed the job"),
        pytest.param(SKIPPED, PASSED, "c1", id="a pull request passed, the push skipped"),
    ],
)
def test_only_the_run_of_the_push_to_main_counts(
    github: GitHub, push: Checks, pull: Checks, checked: str
) -> None:
    github(push, PASSED, pull=pull)
    assert checked_commit(REPO, "c0") == checked


@pytest.mark.parametrize("result", ["failure", "cancelled", None])
def test_a_pull_request_does_not_cover_for_the_push(
    github: GitHub, refuses: Refuses, result: str | None
) -> None:
    github(rust(result), PASSED, pull=PASSED)
    refuses("commit c0 did not pass")


def test_an_incomplete_list_of_runs(monkeypatch: pytest.MonkeyPatch, refuses: Refuses) -> None:
    check = {"name": "rust (linux)", "conclusion": "success", "details_url": ""}
    answers = iter(
        [
            [{"sha": "c0", "parents": []}],
            {"total_count": 1, "check_runs": [check]},
            {"total_count": 2, "workflow_runs": [{"id": 1}]},
        ]
    )
    monkeypatch.setattr(rust_check, "gh", lambda path: next(answers))
    refuses("did not list each run of the commit c0")


def test_an_incomplete_list_of_checks(monkeypatch: pytest.MonkeyPatch, refuses: Refuses) -> None:
    check = {"name": "rust (linux)", "conclusion": "success"}
    answers = iter([[{"sha": "c0", "parents": []}], {"total_count": 2, "check_runs": [check]}])
    monkeypatch.setattr(rust_check, "gh", lambda path: next(answers))
    refuses("did not list each check of the commit c0")


@pytest.mark.parametrize(
    ("result", "status", "message"),
    [("success", 0, "passed for the commit c0"), ("failure", 1, "commit c0 did not pass")],
)
def test_the_exit_status_of_the_script(
    tmp_path: Path, result: str, status: int, message: str
) -> None:
    gh = tmp_path / "gh"
    gh.write_text(GH.replace("RESULT", result))
    gh.chmod(0o755)
    script = subprocess.run(
        [sys.executable, rust_check.__file__],
        env={
            "PATH": f"{tmp_path}:/usr/bin:/bin",
            "GITHUB_REPOSITORY": REPO,
            "RELEASE_COMMIT": "c0",
        },
        capture_output=True,
        text=True,
    )
    assert script.returncode == status, script.stderr
    assert message in script.stderr


def test_no_checked_commit(github: GitHub, refuses: Refuses) -> None:
    github(SKIPPED, SKIPPED)
    refuses("None of the last")


@pytest.mark.parametrize(
    ("status", "text", "reason"),
    [
        pytest.param(1, "[]", "GitHub did not answer", id="a failure"),
        pytest.param(0, "", "GitHub gave no JSON", id="no text"),
        pytest.param(0, "[]", "None of the last", id="no commits"),
    ],
)
def test_no_answer(
    monkeypatch: pytest.MonkeyPatch, refuses: Refuses, status: int, text: str, reason: str
) -> None:
    answer = subprocess.CompletedProcess([], status, text, "no route")
    monkeypatch.setattr(subprocess, "run", lambda *args, **kwargs: answer)
    refuses(reason)
