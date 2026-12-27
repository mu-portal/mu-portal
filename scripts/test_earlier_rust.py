"""Tests of earlier_rust.py. Run: mise run test:scripts"""

import subprocess
import sys
from pathlib import Path

import pytest

import earlier_rust
import rust_check
from earlier_rust import check_passed
from rust_check import Refused

REPO = "owner/name"
OWN_RUN = 9
UNSTARTED = "rust (${{ matrix.os }})"

type Check = tuple[str, str | None]
# The checks of one run of CI.
type Run = list[Check]

PASSED: Run = [("affected", "success"), ("rust (linux)", "success"), ("rust (macos)", "success")]
# A run that skipped the job `rust`.
SKIPPED: Run = [("affected", "success"), (UNSTARTED, "skipped")]


def answer(*runs: Run) -> dict[str, object]:
    """The answer of GitHub for the checks of these runs, the oldest one first. The last check
    run of the answer is the newest one. The run that asks is the last one of the runs."""
    checks = [
        {
            "id": 100 * number + place,
            "name": name,
            "conclusion": result,
            "details_url": f"https://github.com/{REPO}/actions/runs/{number}/job/{place}",
        }
        for number, run in enumerate(runs, start=OWN_RUN - len(runs) + 1)
        for place, (name, result) in enumerate(run)
    ]
    return {"total_count": len(checks), "check_runs": checks}


# The run that asks: its job `affected` still runs.
ASKING: Run = [("affected", None)]


def ask(monkeypatch: pytest.MonkeyPatch, *runs: Run) -> None:
    monkeypatch.setattr(earlier_rust, "gh", lambda path: answer(*runs, ASKING))
    check_passed(REPO, "c0", str(OWN_RUN))


@pytest.mark.parametrize(
    "runs",
    [
        pytest.param([PASSED], id="each system passed"),
        pytest.param([PASSED, SKIPPED], id="a later run skipped the job"),
        pytest.param(
            [[("affected", "cancelled"), (UNSTARTED, "cancelled")], PASSED],
            id="an older run was cancelled",
        ),
    ],
)
def test_a_passed_commit(monkeypatch: pytest.MonkeyPatch, runs: list[Run]) -> None:
    ask(monkeypatch, *runs)


@pytest.mark.parametrize(
    ("runs", "reason"),
    [
        pytest.param([], "started the job rust", id="no run"),
        pytest.param([SKIPPED], "started the job rust", id="no run started the job"),
        pytest.param(
            [[("affected", "success"), ("rust (linux)", "success"), ("rust (macos)", "failure")]],
            "newest rust (macos)",
            id="one system failed",
        ),
        pytest.param([PASSED, [("rust (macos)", None)]], "newest rust (macos)", id="still runs"),
        pytest.param(
            [[("rust (linux)", "failure")], PASSED],
            "rust (linux) of the commit c0 failed",
            id="a failure in another run",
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
    ],
)
def test_a_doubt(monkeypatch: pytest.MonkeyPatch, runs: list[Run], reason: str) -> None:
    with pytest.raises(Refused) as refused:
        ask(monkeypatch, *runs)
    assert reason in str(refused.value)


def test_an_incomplete_list_of_checks(monkeypatch: pytest.MonkeyPatch) -> None:
    listed = answer(PASSED) | {"total_count": 4}
    monkeypatch.setattr(earlier_rust, "gh", lambda path: listed)
    with pytest.raises(Refused, match="did not list each check"):
        check_passed(REPO, "c0", str(OWN_RUN))


@pytest.mark.parametrize(
    ("result", "status", "output"),
    [
        pytest.param("success", 0, "passed=true", id="a pass"),
        pytest.param("failure", 0, "passed=false", id="a failure"),
        pytest.param("success", 1, "passed=false", id="GitHub does not answer"),
    ],
)
def test_the_output_of_the_script(tmp_path: Path, result: str, status: int, output: str) -> None:
    gh = tmp_path / "gh"
    check = (
        '{"id": 1, "name": "rust (linux)", "conclusion": "' + result + '",'
        ' "details_url": "https://github.com/owner/name/actions/runs/1/job/1"}'
    )
    listed = '{"total_count": 1, "check_runs": [' + check + "]}"
    gh.write_text(f"#!/bin/sh\necho '{listed}'\nexit {status}\n")
    gh.chmod(0o755)
    written = tmp_path / "output"
    script = subprocess.run(
        [sys.executable, earlier_rust.__file__],
        env={
            "PATH": f"{tmp_path}:/usr/bin:/bin",
            "PYTHONPATH": str(Path(rust_check.__file__).parent),
            "GITHUB_REPOSITORY": REPO,
            "GITHUB_RUN_ID": str(OWN_RUN),
            "GITHUB_OUTPUT": str(written),
            "HEAD_COMMIT": "c0",
        },
        capture_output=True,
        text=True,
    )
    assert script.returncode == 0, script.stderr
    assert written.read_text() == f"{output}\n"
