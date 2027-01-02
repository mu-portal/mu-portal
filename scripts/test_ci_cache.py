"""Tests of the caches of the job rust in the workflow of CI. Run: mise run test:scripts"""

import json
import os
import re
import subprocess
from collections.abc import Callable
from pathlib import Path
from typing import TYPE_CHECKING, Any

import pytest

if TYPE_CHECKING:
    from conftest import StandIns

WORKFLOW = Path(__file__).parent.parent / ".github/workflows/ci.yml"
WITH_VOLUME = "steps.cache.outputs.kind == 'namespace'"
WITHOUT_VOLUME = "steps.cache.outputs.kind != 'namespace'"
# Runs the script of a step on a machine with 3 processors, with a `core` that writes down each call,
# and prints the calls.
STAND_IN = """
require('node:os').availableParallelism = () => 3
const calls = []
const record = (name) => (...words) => calls.push([name, ...words])
const core = { info: record('info'), setOutput: record('output'), exportVariable: record('env') }
new Function('core', process.argv[1])(core)
console.log(JSON.stringify(calls.filter((call) => call[0] !== 'info')))
"""


@pytest.fixture(scope="module")
def steps() -> list[dict[str, Any]]:
    read = subprocess.run(
        ["yq", "--output-format=json", ".jobs.rust.steps", str(WORKFLOW)],
        capture_output=True,
        text=True,
        check=True,
    )
    return json.loads(read.stdout)


def place(steps: list[dict[str, Any]], action: str) -> int:
    """The place of the one step that uses the action."""
    places = [n for n, step in enumerate(steps) if step.get("uses", "").split("@")[0] == action]
    assert len(places) == 1, action
    return places[0]


@pytest.mark.parametrize(
    ("volume", "calls"),
    [
        (
            "/cache",
            [
                ["output", "kind", "namespace"],
                ["env", "CARGO_INCREMENTAL", "0"],
                ["env", "NEXTEST_TEST_THREADS", "6"],
            ],
        ),
        (None, [["output", "kind", "github"], ["env", "NEXTEST_TEST_THREADS", "6"]]),
    ],
)
def test_the_first_step_names_the_cache_kind(
    steps: list[dict[str, Any]], volume: str | None, calls: list[list[str]]
) -> None:
    assert steps[0]["id"] == "cache"
    env = {name: value for name, value in os.environ.items() if name != "NSC_CACHE_PATH"}
    if volume:
        env["NSC_CACHE_PATH"] = volume

    run = subprocess.run(
        ["node", "--eval", STAND_IN, steps[0]["with"]["script"]],
        env=env,
        capture_output=True,
        text=True,
        check=True,
    )

    assert json.loads(run.stdout) == calls


def test_a_job_with_a_volume_uses_the_volume_and_no_cache_of_github(
    steps: list[dict[str, Any]],
) -> None:
    volume = place(steps, "namespacelabs/nscloud-cache-action")
    tools = place(steps, "jdx/mise-action")
    rust = place(steps, "Swatinem/rust-cache")

    # The checkout removes `target`, and the tool install writes to the directory of mise.
    assert place(steps, "actions/checkout") < volume < tools
    assert steps[volume]["if"] == WITH_VOLUME
    assert steps[volume]["with"]["cache"].split() == ["rust", "mise"]
    assert steps[tools]["with"]["cache"] == "${{ %s }}" % WITHOUT_VOLUME
    assert steps[rust]["if"] == WITHOUT_VOLUME
    assert not [step for step in steps if step.get("uses", "").startswith("actions/cache")]


def test_the_file_times_come_from_the_volume_before_a_build(steps: list[dict[str, Any]]) -> None:
    """The times are in `target`, and the checkout sets a new time for each file."""
    commands = [step["run"] for step in steps if "run" in step]
    times = next(n for n, step in enumerate(steps) if step.get("run") == "mise run ci:file-times")

    assert steps[times]["if"] == WITH_VOLUME
    assert place(steps, "namespacelabs/nscloud-cache-action") < times
    assert commands.index("mise run ci:file-times") < commands.index("mise run check")


@pytest.fixture
def checkout(stand_ins: Callable[[], StandIns]) -> StandIns:
    """A checkout with two files. `timelord` sets the time of each file that it gets to 1, and it
    writes its list."""
    tools = stand_ins()
    tools.write("Cargo.toml", "")
    tools.write("crates/mu/lib.rs", "")
    tools.tool(
        "bin/timelord",
        """find "$3" -type f -exec env TZ=UTC0 touch -t 197001010000.01 {} +
mkdir -p "$5" && touch "$5/list" """,
    )
    return tools


def test_the_task_gives_the_files_of_the_checkout_their_times(
    checkout: StandIns, task_script: Callable[[str], str]
) -> None:
    run = checkout.run(task_script("ci:file-times"))

    assert run.returncode == 0, run
    for file in ["Cargo.toml", "crates/mu/lib.rs"]:
        assert (checkout.path / file).stat().st_mtime == 1, file
    assert not list(checkout.path.glob("file-times.*"))
    assert (checkout.path / "target/file-times/list").exists()


def test_the_rust_cache_of_github_uses_the_key_of_the_task(
    steps: list[dict[str, Any]],
) -> None:
    rust = place(steps, "Swatinem/rust-cache")
    key = steps[rust - 1]

    assert key["run"] == "mise run ci:cache-key"
    assert key["id"] == "key"
    assert key["if"] == WITHOUT_VOLUME
    assert steps[rust]["with"]["key"] == "${{ steps.key.outputs.key }}"


def test_only_an_entry_of_a_system_saves_the_rust_cache_of_github(
    steps: list[dict[str, Any]],
) -> None:
    """The key holds no value of the matrix, so both Linux entries have one key."""
    rust = steps[place(steps, "Swatinem/rust-cache")]
    assert rust["with"]["save-if"] == "${{ !matrix.slow }}"


def cache_key(tools: StandIns, task_script: Callable[[str], str], manifest: str) -> tuple[int, str]:
    """The exit code of the task with this Cargo.toml, and what it writes for the cache key."""
    tools.write("Cargo.toml", manifest)
    output = tools.write("output", "")
    run = tools.run(
        task_script("ci:cache-key"),
        {"PATH": os.environ["PATH"], "GITHUB_OUTPUT": str(output)},
    )
    return run.returncode, output.read_text(encoding="utf-8")


def test_the_cache_key_changes_with_the_build_profiles_only(
    stand_ins: Callable[[], StandIns], task_script: Callable[[str], str]
) -> None:
    tools = stand_ins()
    profile = '[profile.dev.package."*"]\nopt-level = 1\n'
    first = cache_key(tools, task_script, profile)
    release = cache_key(tools, task_script, f'[workspace.package]\nversion = "2.0.0"\n{profile}')
    other = cache_key(tools, task_script, profile.replace("1", "2"))

    assert first[0] == 0
    assert re.fullmatch(r"key=[a-z]+-[0-9.]+-[0-9a-f]{40}\n", first[1])
    assert release == first
    assert other[0] == 0
    assert other[1] != first[1]


def test_no_cache_key_comes_from_a_manifest_that_cannot_be_read(
    stand_ins: Callable[[], StandIns], task_script: Callable[[str], str]
) -> None:
    code, key = cache_key(stand_ins(), task_script, "[profile.dev")

    assert code != 0
    assert key == ""
