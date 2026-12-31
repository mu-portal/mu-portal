"""Tests of earlier_rust.py. Run: mise run test:scripts"""

import json
import subprocess
import sys
from collections.abc import Callable
from pathlib import Path
from typing import Any

import pytest

import earlier_rust
import rust_check
from earlier_rust import check_passed
from rust_check import Refused

REPO = "owner/name"
OWN_RUN = 9
SLOW = "rust (ubuntu-latest, slow-connect)"
# The name of the job `rust` in a run that skipped it. GitHub fills in no value of the matrix,
# and it prints each expression again, with brackets around each `&&` and `||`.
UNSTARTED = "rust (${{ matrix.os }}${{ ((matrix.slow && ', slow-connect') || '') }})"

type Check = tuple[str, str | None]
# The checks of one run of CI.
type Run = list[Check]

PASSED: Run = [
    ("affected", "success"),
    ("rust (ubuntu-latest)", "success"),
    ("rust (macos-latest)", "success"),
    (SLOW, "success"),
]
# A run that did not need macOS.
LINUX: Run = [("affected", "success"), ("rust (ubuntu-latest)", "success"), (SLOW, "success")]
# A run that skipped the job `rust`.
SKIPPED: Run = [("affected", "success"), (UNSTARTED, "skipped")]


CHECKS = f"repos/{REPO}/commits/c0/check-runs?filter=latest&per_page=100"
RUNS = f"repos/{REPO}/actions/workflows/ci.yml/runs?head_sha=c0&per_page=100"


def conclusion(run: Run) -> str | None:
    """The conclusion of a run of CI. A run with no check was cancelled while it waited."""
    results = {result for _, result in run}
    if not run or "cancelled" in results:
        return "cancelled"
    if None in results:
        return None
    return "failure" if results & {"failure", "timed_out"} else "success"


def answers(*runs: Run, app: str = "github-actions") -> dict[str, dict]:
    """The answers of GitHub for these runs, the oldest one first. GitHub lists the newest one
    first. The run that asks is the last one of the runs."""
    numbered = list(enumerate(runs, start=OWN_RUN - len(runs) + 1))
    checks = [
        {
            "id": 100 * number + place,
            "name": name,
            "conclusion": result,
            "app": {"slug": app},
            "details_url": f"https://github.com/{REPO}/actions/runs/{number}/job/{place}",
        }
        for number, run in numbered
        for place, (name, result) in enumerate(run)
    ]
    listed = [{"id": number, "conclusion": conclusion(run)} for number, run in numbered]
    return {
        CHECKS: {"total_count": len(checks), "check_runs": checks[::-1]},
        RUNS: {"total_count": len(listed), "workflow_runs": listed[::-1]},
    }


def test_the_script_knows_the_start_of_the_name_of_a_skipped_job(
    workflow: Callable[[str], dict[str, Any]],
) -> None:
    """The name of a skipped job starts as the `name` of the job in the workflow does, up to its
    first expression. The name of a job that started holds no expression."""
    assert workflow("ci.yml")["jobs"]["rust"]["name"].startswith(earlier_rust.UNSTARTED)
    assert UNSTARTED.startswith(earlier_rust.UNSTARTED)
    assert not SLOW.startswith(earlier_rust.UNSTARTED)


# The run that asks: its job `affected` still runs.
ASKING: Run = [("affected", None)]


def ask(
    monkeypatch: pytest.MonkeyPatch,
    *runs: Run,
    app: str = "github-actions",
    macos: bool = True,
) -> None:
    monkeypatch.setattr(earlier_rust, "gh", answers(*runs, ASKING, app=app).__getitem__)
    check_passed(REPO, "c0", str(OWN_RUN), macos)


@pytest.mark.parametrize(
    "runs",
    [
        pytest.param([PASSED], id="each system passed"),
        pytest.param([PASSED, SKIPPED], id="a later run skipped the job"),
        pytest.param(
            [PASSED, [("affected", "success"), ("rust (${{ matrix.os }})", "skipped")]],
            id="a later run skipped the job under its earlier name",
        ),
        pytest.param(
            [[("affected", "cancelled"), (UNSTARTED, "cancelled")], PASSED],
            id="an older run was cancelled",
        ),
        pytest.param(
            [[("rust (ubuntu-latest)", "cancelled")], PASSED], id="an older job was cancelled"
        ),
        pytest.param([[], PASSED], id="an older run was cancelled while it waited"),
        pytest.param(
            [PASSED, [*SKIPPED, ("commits", "failure")]],
            id="a later run failed another check",
        ),
    ],
)
def test_a_passed_commit(monkeypatch: pytest.MonkeyPatch, runs: list[Run]) -> None:
    ask(monkeypatch, *runs)


def test_only_linux_ran_and_macos_is_not_needed(monkeypatch: pytest.MonkeyPatch) -> None:
    ask(monkeypatch, LINUX, macos=False)


@pytest.mark.parametrize("result", ["failure", "cancelled"])
def test_a_bad_macos_job_counts_when_macos_is_not_needed(
    monkeypatch: pytest.MonkeyPatch, result: str
) -> None:
    failed = [*LINUX, ("rust (macos-latest)", result)]
    with pytest.raises(Refused, match="macos-latest"):
        ask(monkeypatch, failed, LINUX, macos=False)


@pytest.mark.parametrize(
    ("runs", "reason"),
    [
        pytest.param([], "started the job rust", id="no run"),
        pytest.param([SKIPPED], "started the job rust", id="no run started the job"),
        pytest.param([LINUX], "needs macOS", id="macOS is needed and did not run"),
        pytest.param(
            [
                [
                    ("affected", "success"),
                    ("rust (ubuntu-latest)", "success"),
                    ("rust (macos-latest)", "failure"),
                ]
            ],
            "newest rust (macos-latest)",
            id="one system failed",
        ),
        pytest.param(
            [[*PASSED[:-1], (SLOW, "failure")]],
            f"newest {SLOW}",
            id="the slow connect failed",
        ),
        pytest.param(
            [PASSED, [("rust (macos-latest)", None)]], "newest rust (macos-latest)", id="still runs"
        ),
        pytest.param(
            [[("rust (ubuntu-latest)", "failure")], PASSED],
            "rust (ubuntu-latest) of the commit c0 failed",
            id="a failure in another run",
        ),
        pytest.param(
            [[("rust (ubuntu-latest)", "timed_out")], PASSED],
            "rust (ubuntu-latest) of the commit c0 failed",
            id="a timeout in another run",
        ),
        pytest.param(
            [PASSED, [("affected", "cancelled"), (UNSTARTED, "cancelled")]],
            "newer check affected",
            id="a newer run was cancelled before its decision",
        ),
        pytest.param(
            [PASSED, [("affected", "success"), (UNSTARTED, "cancelled")]],
            "newer check rust",
            id="a newer run was cancelled after its decision",
        ),
        pytest.param(
            [
                [("rust (ubuntu-latest)", "success")],
                [("affected", "cancelled")],
                [("rust (macos-latest)", "success")],
            ],
            "newer check affected",
            id="a run was cancelled between two passes",
        ),
        pytest.param(
            [PASSED, []],
            "newer run of CI",
            id="a newer run was cancelled while it waited",
        ),
    ],
)
def test_a_doubt(monkeypatch: pytest.MonkeyPatch, runs: list[Run], reason: str) -> None:
    with pytest.raises(Refused) as refused:
        ask(monkeypatch, *runs)
    assert reason in str(refused.value)


def test_a_pass_of_another_app(monkeypatch: pytest.MonkeyPatch) -> None:
    with pytest.raises(Refused, match="started the job rust"):
        ask(monkeypatch, PASSED, app="another")


@pytest.mark.parametrize("path", [CHECKS, RUNS], ids=["check runs", "runs"])
def test_an_incomplete_list(monkeypatch: pytest.MonkeyPatch, path: str) -> None:
    listed = answers(PASSED, ASKING)
    listed[path]["total_count"] += 1
    monkeypatch.setattr(earlier_rust, "gh", listed.__getitem__)
    with pytest.raises(Refused, match="did not list each item"):
        check_passed(REPO, "c0", str(OWN_RUN), True)


PASS = answers(PASSED, ASKING)
ONLY_LINUX = answers(LINUX, ASKING)
FAILURE = answers([("rust (ubuntu-latest)", "failure")], ASKING)
EMPTY = {CHECKS: {}, RUNS: {}}


@pytest.mark.parametrize(
    ("listed", "status", "attempt", "macos", "output", "message"),
    [
        pytest.param(PASS, 0, "1", "true", "passed=true", "already passed", id="a pass"),
        pytest.param(FAILURE, 0, "1", "true", "passed=false", "did not pass", id="a failure"),
        pytest.param(
            PASS, 1, "1", "true", "passed=false", "did not answer", id="GitHub does not answer"
        ),
        pytest.param(
            EMPTY, 0, "1", "true", "passed=false", "not readable", id="an answer with no field"
        ),
        pytest.param(
            PASS, 0, "2", "true", "passed=false", "runs this run again", id="a run again"
        ),
        pytest.param(
            ONLY_LINUX, 0, "1", "false", "passed=true", "already passed", id="no need of macOS"
        ),
        pytest.param(
            ONLY_LINUX, 0, "1", "", "passed=false", "needs macOS", id="an empty answer about macOS"
        ),
    ],
)
def test_the_output_of_the_script(
    tmp_path: Path,
    listed: dict[str, dict],
    status: int,
    attempt: str,
    macos: str,
    output: str,
    message: str,
) -> None:
    for name, path in (("checks", CHECKS), ("runs", RUNS)):
        (tmp_path / name).write_text(json.dumps(listed[path]))
    gh = tmp_path / "gh"
    gh.write_text(
        "#!/bin/sh\n"
        f'case "$2" in\n'
        f"'{CHECKS}') cat '{tmp_path}/checks' ;;\n"
        f"'{RUNS}') cat '{tmp_path}/runs' ;;\n"
        "esac\n"
        f"exit {status}\n"
    )
    gh.chmod(0o755)
    written = tmp_path / "output"
    script = subprocess.run(
        [sys.executable, earlier_rust.__file__],
        env={
            "PATH": f"{tmp_path}:/usr/bin:/bin",
            "PYTHONPATH": str(Path(rust_check.__file__).parent),
            "GITHUB_REPOSITORY": REPO,
            "GITHUB_RUN_ID": str(OWN_RUN),
            "GITHUB_RUN_ATTEMPT": attempt,
            "GITHUB_OUTPUT": str(written),
            "HEAD_COMMIT": "c0",
            "MACOS": macos,
        },
        capture_output=True,
        text=True,
    )
    assert script.returncode == 0, script.stderr
    assert written.read_text() == f"{output}\n"
    assert message in script.stderr
