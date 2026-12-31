"""Tests of the files that configure CI, the hooks and the tools.

Run: mise run test:config. A test here compares two places that must agree, or finds a fault that
shows nowhere else. It starts no program.
"""

import json
import re
import tomllib
from collections.abc import Callable
from pathlib import Path
from typing import Any

import pytest
import yaml

type Workflow = dict[str, Any]

# Each crate of the ratatui repository. If one of them does not come from the fork, the build holds
# two `ratatui-core` crates whose types do not match.
RATATUI_CRATES = [
    "ratatui",
    "ratatui-core",
    "ratatui-crossterm",
    "ratatui-termina",
    "ratatui-termwiz",
    "ratatui-widgets",
]


@pytest.fixture
def ci(workflow: Callable[[str], Workflow]) -> Workflow:
    return workflow("ci.yml")


def step_using(job: Workflow, action: str) -> Workflow:
    """The one step of a job that uses `action`."""
    [step] = [step for step in job["steps"] if step.get("uses", "").startswith(f"{action}@")]
    return step


def test_hk_pins_match_mise(repo: Path, mise: dict[str, Any]) -> None:
    release = mise["tools"]["hk"]
    package = r'"package://github\.com/jdx/hk/releases/download/v([^/"]+)/hk@([^#"]+)#'
    pins = re.findall(package, (repo / "hk.pkl").read_text())
    assert pins == [(release, release)] * 2


def sets_key(value: Any, key: str) -> bool:
    """Whether a table at any depth holds `key`."""
    if isinstance(value, dict):
        return key in value or any(sets_key(inner, key) for inner in value.values())
    return isinstance(value, list) and any(sets_key(inner, key) for inner in value)


def test_mise_names_no_identity(repo: Path, mise: dict[str, Any]) -> None:
    text = (repo / "mise.toml").read_text()
    # A kind of certificate with no name after it is not a hit.
    kinds = "Developer ID Application|Apple Development"
    assert re.findall(rf"(?:{kinds}):[ \t]*[^\s\"'].*", text) == []
    # The form of the hash of a certificate.
    assert re.findall(r"(?<![0-9A-Za-z])[0-9a-fA-F]{40}(?![0-9A-Za-z])", text) == []
    # A task can read the variable, but no table and no script sets it.
    assert not sets_key(mise, "MU_SIGN_IDENTITY")
    assert re.findall(r"^.*\bMU_SIGN_IDENTITY\b[\"']?\s*=.*", text, re.MULTILINE) == []


def test_one_path_list_decides_the_skip(repo: Path, ci: Workflow) -> None:
    hooks = (repo / "hk.pkl").read_text()
    [paths] = re.findall(r"^local skippedPaths = List\(([^)]*)\)$", hooks, re.MULTILINE)
    # A list of quoted texts is JSON too. A comment or a name in the list is not.
    skipped = json.loads(f"[{paths}]")
    assert skipped
    excluded = [f"!{path}" for path in skipped]

    filters = step_using(ci["jobs"]["affected"], "dorny/paths-filter")["with"]["filters"]
    assert yaml.safe_load(filters) == {"rust": ["**", *excluded]}

    checkout = step_using(ci["jobs"]["rust"], "actions/checkout")["with"]
    assert checkout["sparse-checkout"].splitlines() == ["/*", *excluded]
    # In the other mode, git reads the patterns as directories.
    assert checkout["sparse-checkout-cone-mode"] == "false"


def test_ci_skips_rust_by_the_decision_only(ci: Workflow) -> None:
    """A missing answer is empty, so each `!=` keeps the job and macOS for it. The condition after
    `||` can only add macOS."""
    affected, rust = ci["jobs"]["affected"], ci["jobs"]["rust"]
    assert "if" not in affected
    assert affected["outputs"] == {
        "rust": "${{ steps.filter.outputs.rust != 'false' "
        "&& steps.earlier.outputs.passed != 'true' }}",
        "macos": "${{ steps.systems.outputs.macos != 'false' "
        "|| steps.earlier.outputs.passed == 'false' }}",
    }
    assert rust["needs"] == "affected"
    assert rust["if"] == "needs.affected.outputs.rust != 'false'"
    # Only an edit with the same base branch asks for the earlier result.
    [earlier] = [step for step in affected["steps"] if step.get("id") == "earlier"]
    assert earlier["if"] == "github.event.action == 'edited' && !github.event.changes.base"


def test_the_slow_connect_run_is_a_job_of_its_own(repo: Path) -> None:
    """The entry of `include` sets another value for `slow`, so GitHub makes a job of it. With no
    key `slow` in the matrix, GitHub adds the entry to the Linux job, and no job runs the check.
    The fixture `ci` reads each value as a text, and GitHub takes the text `false` for true."""
    rust = yaml.safe_load((repo / ".github/workflows/ci.yml").read_text())["jobs"]["rust"]
    matrix = rust["strategy"]["matrix"]
    [slow] = matrix["slow"]
    assert slow is False
    [entry] = matrix["include"]
    assert entry == {"os": "ubuntu-latest", "slow": True}
    assert entry["slow"] is True

    commands = [step for step in rust["steps"] if "run" in step]
    system, connect = ["mise run check", "mise run build"], "mise run test:slow-connect"
    # No step removes the build output, because no entry makes two builds. A second step with the
    # same command would run with a condition of its own.
    assert [step["run"] for step in commands] == ["mise run ci:system-version", *system, connect]
    runs = {step["run"]: step for step in commands}
    assert [runs[run]["if"] for run in system] == ["${{ !matrix.slow }}"] * 2
    assert runs[connect]["if"] == "matrix.slow"
    setup = [step for step in rust["steps"] if step.get("run") not in [*system, connect]]
    assert [step for step in setup if "matrix.slow" in str(step.get("if", ""))] == []
    assert "continue-on-error" not in rust
    assert [run for run in [*system, connect] if "continue-on-error" in runs[run]] == []


def test_a_push_gets_the_decision_of_a_pull_request(ci: Workflow) -> None:
    """In a pull request, `github.event.before` is the previous head of the branch. As a base, it
    hides each earlier change, so only a push can use it."""
    affected, rust = ci["jobs"]["affected"], ci["jobs"]["rust"]
    steps = {step["id"]: step for step in affected["steps"] if "id" in step}

    assert "if" not in step_using(affected, "jdx/mise-action")
    systems = steps["systems"]
    assert systems["run"] == "mise run ci:rust-systems"
    assert "if" not in systems
    assert systems["env"].items() >= {
        "BASE_COMMIT": "${{ github.event_name == 'push' && github.event.before "
        "|| steps.merge.outputs.base }}",
        "CHANGED_FILES": "${{ steps.filter.outputs.rust_files }}",
        "PR_BODY": "${{ github.event.pull_request.body }}",
    }.items()

    # With an empty base, the filter compares the commit before a push with the pushed one.
    assert steps["merge"]["if"].startswith("github.event_name == 'pull_request' && ")
    assert steps["filter"]["with"]["base"] == "${{ steps.merge.outputs.base }}"
    assert "ref" not in steps["filter"]["with"]

    assert rust["strategy"]["matrix"]["os"] == (
        "${{ fromJSON(needs.affected.outputs.macos == 'false' "
        """&& '["ubuntu-latest"]' || '["ubuntu-latest", "macos-latest"]') }}"""
    )


def test_ci_ok_covers_every_job(ci: Workflow) -> None:
    jobs = ci["jobs"]
    aggregate = jobs["ci-ok"]
    assert set(aggregate["needs"]) == set(jobs) - {"ci-ok"}
    # Without `always()`, a failed job skips this one, and a skipped check counts as a pass.
    assert aggregate["if"] == "always()"
    assert "continue-on-error" not in aggregate
    step = step_using(aggregate, "re-actors/alls-green")
    assert not {"if", "continue-on-error"} & set(step)
    assert step["with"] == {
        "jobs": "${{ toJSON(needs) }}",
        "allowed-skips": "commits${{ needs.affected.outputs.rust == 'false' && ', rust' || '' }}",
    }


@pytest.mark.parametrize("name", RATATUI_CRATES)
def test_ratatui_crates_come_from_the_fork(repo: Path, name: str) -> None:
    """If the version of a patch does not fit, Cargo only warns and takes the crate of crates.io."""
    lock = tomllib.loads((repo / "Cargo.lock").read_text())
    sources = [package.get("source", "") for package in lock["package"] if package["name"] == name]
    assert sources
    for source in sources:
        assert source.startswith("git+https://github.com/seanb4t/ratatui?")


def test_games_workflow_triggers(repo: Path, workflow: Callable[[str], Workflow]) -> None:
    paths = workflow("games.yml")["on"]["pull_request"]["paths"]
    assert paths
    assert [path for path in paths if not any(repo.glob(path))] == []


def test_games_report_follows_the_games_workflow(workflow: Callable[[str], Workflow]) -> None:
    """GitHub finds the followed workflow by its name, and a wrong name gives no error."""
    followed = workflow("games-report.yml")["on"]["workflow_run"]["workflows"]
    assert followed == [workflow("games.yml")["name"]]
