"""Tests of rust_check.py. Run: mise run test:scripts"""

import json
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
# GitHub prints each expression of the name again, with brackets around each `&&` and `||`.
SKIP = ("rust (${{ matrix.os }}${{ ((matrix.slow && ', slow-connect') || '') }})", "skipped")
SKIPPED: Checks = [DECIDED, SKIP]


def rust(macos: str | None, slow: str | None = "success") -> Checks:
    """The checks of a commit whose job `rust` passed on Linux."""
    return [
        DECIDED,
        ("rust (ubuntu-latest)", "success"),
        ("rust (macos-latest)", macos),
        ("rust (ubuntu-latest, slow-connect)", slow),
    ]


PASSED = rust("success")
GATE: Checks = [("ci-ok", "success")]
ENDED = ["completed", "completed"]

# A stand-in for the program `gh`, for one commit with one check.
GH = """#!/bin/sh
case "$2" in
  */check-runs*) echo '{"total_count": 2, "check_runs": [
    {"name": "rust (macos-latest)", "conclusion": "RESULT", "app": {"slug": "github-actions"}, "details_url": "/actions/runs/1/job/2"},
    {"name": "ci-ok", "conclusion": "success", "app": {"slug": "github-actions"}, "details_url": "/actions/runs/1/job/3"}]}' ;;
  */actions/workflows/ci.yml/runs*) echo '{"total_count": 1, "workflow_runs": [{"id": 1, "status": "completed"}]}' ;;
  *) echo '[{"sha": "c0", "parents": []}]' ;;
esac
"""


def check_runs(checks: Checks, run: int, app: str = "github-actions") -> list[dict[str, object]]:
    """The check runs of GitHub for `checks` of the run `run` of CI."""
    return [
        {
            "name": name,
            "conclusion": result,
            "status": "completed" if result else "in_progress",
            "app": {"slug": app},
            "details_url": f"https://github.com/{REPO}/actions/runs/{run}/job/1",
        }
        for name, result in checks
    ]


@pytest.fixture
def github(monkeypatch: pytest.MonkeyPatch) -> GitHub:
    """Puts a stand-in in the place of GitHub. The commit c0 has the first checks, its first
    parent c1 has the second ones, and so on. A check with no result still runs.

    These checks are of the run 1 of CI for the push to `main`, and c0 also has the checks
    `gate` there. `runs` holds the status of each such run of a commit, and the last one is the
    run 1. `pull` adds the checks of the run of a pull request whose head the commit is, and
    `other` adds checks of another app that give the address of the run 1.
    """

    def answer(
        *commits: Checks,
        gate: Checks = GATE,
        runs: list[str] = ENDED,
        pull: Checks = [],
        other: Checks = [],
    ) -> None:
        answers: dict[str, object] = {
            f"repos/{REPO}/commits?sha=c0&per_page=100": [
                {"sha": f"c{n}", "parents": [{"sha": f"c{n + 1}"}, {"sha": "side"}]}
                for n in range(len(commits))
            ]
        }
        for n, checks in enumerate(commits):
            path = f"repos/{REPO}/commits/c{n}/check-runs?filter=latest&per_page=100"
            listed = (
                check_runs(checks + (gate if n == 0 else []), 1)
                + check_runs(pull, 2)
                + check_runs(other, 1, "another-app")
            )
            answers[path] = {"total_count": len(listed), "check_runs": listed}
            path = (
                f"repos/{REPO}/actions/workflows/ci.yml/runs"
                f"?head_sha=c{n}&event=push&branch=main&per_page=100"
            )
            # Another run of CI gets an id that no check of a pull request has.
            ids = [*range(11, 10 + len(runs)), 1]
            pushed = [{"id": run, "status": status} for run, status in zip(ids, runs)]
            answers[path] = {"total_count": len(pushed), "workflow_runs": pushed}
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
        pytest.param([SKIPPED, SKIPPED, PASSED, rust("failure")], "c2", id="two skipped commits"),
    ],
)
def test_only_skipped_paths_after_a_checked_commit(
    github: GitHub, commits: list[Checks], checked: str
) -> None:
    github(*commits)
    assert checked_commit(REPO, "c0") == checked


@pytest.mark.parametrize(
    "checks",
    [
        pytest.param(rust("failure"), id="macOS failed"),
        pytest.param(rust("cancelled"), id="macOS was cancelled"),
        pytest.param(rust("skipped"), id="macOS was skipped"),
        pytest.param(rust(None), id="macOS still runs"),
        pytest.param(rust("success", slow="failure"), id="the slow connect failed"),
    ],
)
def test_the_last_rust_check_did_not_pass(
    github: GitHub, refuses: Refuses, checks: Checks
) -> None:
    github(SKIPPED, checks, PASSED)
    refuses("commit c1 did not pass")


def test_a_check_with_no_macos_job(github: GitHub, refuses: Refuses) -> None:
    github(SKIPPED, [DECIDED, ("rust (ubuntu-latest)", "success")], PASSED)
    refuses("Rust check of the commit c1 did not run on macOS")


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
        pytest.param(PASSED, [("ci-ok", "failure")], "c0", id="a pull request failed ci-ok"),
        pytest.param(SKIPPED, PASSED, "c1", id="a pull request passed, the push skipped"),
    ],
)
def test_only_the_run_of_the_push_to_main_counts(
    github: GitHub, monkeypatch: pytest.MonkeyPatch, push: Checks, pull: Checks, checked: str
) -> None:
    github(push, PASSED, pull=pull)
    monkeypatch.setenv("GITHUB_REPOSITORY", REPO)
    monkeypatch.setenv("RELEASE_COMMIT", "c0")
    assert rust_check.main() == 0
    assert checked_commit(REPO, "c0") == checked


@pytest.mark.parametrize("stand_in", ["pull", "other"])
@pytest.mark.parametrize("push", [[], [DECIDED]], ids=["no checks", "no job rust"])
def test_no_other_check_stands_in_for_the_push(
    github: GitHub, refuses: Refuses, push: Checks, stand_in: str
) -> None:
    github(push, PASSED, **{stand_in: PASSED})
    refuses("Rust check of the commit c0 did not pass")


@pytest.mark.parametrize(
    "gate",
    [
        pytest.param([("ci-ok", "failure")], id="failed"),
        pytest.param([("ci-ok", "cancelled")], id="cancelled"),
        pytest.param([("ci-ok", None)], id="still runs"),
        pytest.param([("ci-ok", "success"), ("ci-ok", "failure")], id="one of two failed"),
        pytest.param([], id="no run"),
    ],
)
def test_the_release_commit_needs_ci_ok(github: GitHub, refuses: Refuses, gate: Checks) -> None:
    github(PASSED, gate=gate, pull=GATE)
    refuses("check ci-ok of the commit c0 did not pass")


@pytest.mark.parametrize(
    ("runs", "reason"),
    [
        pytest.param([], "lists no run of CI", id="no run"),
        pytest.param(["completed", "in_progress"], "has not ended", id="a run that goes on"),
    ],
)
def test_the_run_of_the_push_has_ended(
    github: GitHub, refuses: Refuses, runs: list[str], reason: str
) -> None:
    github(PASSED, runs=runs, pull=PASSED)
    refuses(reason)


def test_an_incomplete_list_of_runs(monkeypatch: pytest.MonkeyPatch, refuses: Refuses) -> None:
    check = {"name": "rust (ubuntu-latest)", "conclusion": "success"}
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
    check = {"name": "rust (ubuntu-latest)", "conclusion": "success"}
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


def test_the_script_asks_for_the_required_check(repo: Path) -> None:
    ruleset = json.loads((repo / ".github/rulesets/main.json").read_text())
    contexts = [
        check["context"]
        for rule in ruleset["rules"]
        if rule["type"] == "required_status_checks"
        for check in rule["parameters"]["required_status_checks"]
    ]
    assert contexts == [rust_check.REQUIRED_CHECK]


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
