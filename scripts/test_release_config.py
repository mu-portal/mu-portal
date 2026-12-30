"""Tests of the workflows of a release.

Run: mise run test:config. The pattern `release*.yml` finds the workflows, so a new one cannot pass
unseen. A test here starts no program.
"""

import re
import tomllib
from collections.abc import Callable, Iterator
from pathlib import Path
from typing import Any, NamedTuple

import pytest

type Workflow = dict[str, Any]

# dist writes this workflow from dist-workspace.toml. It calls the
# others, but release-start.yml starts it.
GENERATED = "release.yml"


@pytest.fixture
def workflows(repo: Path, workflow: Callable[[str], Workflow]) -> dict[str, Workflow]:
    """Each workflow of a release by the name of its file."""
    files = sorted((repo / ".github/workflows").glob("release*.yml"))
    return {file.name: workflow(file.name) for file in files}


@pytest.fixture
def own(workflows: dict[str, Workflow]) -> dict[str, Workflow]:
    """The workflows that dist did not write. A job of dist installs no tool with mise."""
    return {name: workflow for name, workflow in workflows.items() if name != GENERATED}


@pytest.fixture
def settings(repo: Path) -> dict[str, Any]:
    """The settings of dist."""
    return tomllib.loads((repo / "dist-workspace.toml").read_text())["dist"]


def steps_using(job: Workflow, action: str) -> list[Workflow]:
    return [step for step in job["steps"] if step.get("uses", "").startswith(f"{action}@")]


def inputs(job: Workflow, action: str) -> dict[str, str]:
    """The inputs of the one step of a job that uses `action`."""
    [step] = steps_using(job, action)
    return step["with"]


def mise_inputs(job: Workflow) -> dict[str, str]:
    """The inputs of the step of mise, without the release of mise, which Renovate moves."""
    given = inputs(job, "jdx/mise-action")
    return {name: value for name, value in given.items() if name != "version"}


def env_of(job: Workflow, task: str) -> dict[str, str] | None:
    """The variables of the one step of a job that runs `task`."""
    [step] = [step for step in job["steps"] if step.get("run") == f"mise run {task}"]
    return step.get("env")


def conditions(workflow: Workflow) -> list[tuple[str, str, str]]:
    """Each `if` and each `continue-on-error`, with the action of its step or the id of its job."""
    return [
        (part.get("uses", name).split("@")[0], key, part[key])
        for name, job in workflow["jobs"].items()
        for part in [job, *job["steps"]]
        for key in ["if", "continue-on-error"]
        if key in part
    ]


def waits_for(workflows: dict[str, Workflow], job: str) -> None:
    """Asserts that the publishing comes after `job`, and that a failure of the job stops it."""
    host = workflows[GENERATED]["jobs"]["host"]
    assert job in host["needs"]
    result = f"needs.{job}.result"
    assert f"&& ({result} == 'skipped' || {result} == 'success')" in host["if"]


def texts(value: Any) -> Iterator[str]:
    """Each text in a part of a workflow."""
    match value:
        case dict():
            for part in value.values():
                yield from texts(part)
        case list():
            for part in value:
                yield from texts(part)
        case _:
            yield value


def reads_a_secret(value: Any) -> bool:
    """Whether a part of a workflow reads a secret other than the token of the run."""
    others = (text.replace("secrets.GITHUB_TOKEN", "") for text in texts(value))
    return any("secrets" in text.lower() for text in others)


class Secrets(NamedTuple):
    """Each step that names a secret, and each environment, with the workflow and the job."""

    steps: list[tuple[str, str, Workflow]]
    environments: list[tuple[str, str, dict[str, str]]]

    def of(self, wanted: Callable[[str], bool]) -> Secrets:
        """The ones of the workflows whose name is `wanted`."""
        return Secrets(
            [found for found in self.steps if wanted(found[0])],
            [found for found in self.environments if wanted(found[0])],
        )


@pytest.fixture
def secrets(workflows: dict[str, Workflow]) -> Secrets:
    """The secrets of a release. No secret stands outside a step, and only a call that dist wrote
    passes secrets on, to a workflow that is here too."""
    found = Secrets([], [])
    for name, workflow in workflows.items():
        assert not reads_a_secret({**workflow, "jobs": {}}), name
        for job_id, job in workflow["jobs"].items():
            assert not reads_a_secret({**job, "steps": []}), f"{name}: {job_id}"
            if "secrets" in job:
                assert name == GENERATED, job_id
                assert job["uses"].removeprefix("$/.github/workflows/") in workflows
                assert job["secrets"] == "inherit"
            if "environment" in job:
                found.environments.append((name, job_id, job["environment"]))
            for step in job.get("steps", []):
                if reads_a_secret(step):
                    found.steps.append((name, job_id, step))
    return found


def test_each_target_has_one_run(own: dict[str, Workflow], settings: dict[str, Any]) -> None:
    runs = own["release-verify.yml"]["jobs"]["run"]["strategy"]["matrix"]["include"]
    assert sorted(run["target"] for run in runs) == sorted(settings["targets"])


def test_the_gate_runs_two_times(mise: dict[str, Any], own: dict[str, Workflow]) -> None:
    assert mise["tasks"]["release:start"]["depends"] == ["release:gate"]
    gate = own["release-verify.yml"]["jobs"]["gate"]
    # The gate lets a dry run through, so a wrong value here turns it off for the button.
    assert env_of(gate, "release:gate") == {
        "GH_TOKEN": "${{ github.token }}",
        "RELEASE_TAG": "${{ github.event.inputs.tag }}",
        "RELEASE_COMMIT": "${{ github.sha }}",
    }
    # The tag can move while the binaries run.
    assert gate["needs"] == "run"


def test_the_publishing_waits_for_the_checks(
    workflows: dict[str, Workflow], settings: dict[str, Any]
) -> None:
    """dist publishes after a failed job of the kind `plan-jobs`, and after a skipped job of each
    kind."""
    assert "plan-jobs" not in settings
    assert settings["global-artifacts-jobs"] == ["./release-verify"]
    waits_for(workflows, "custom-release-verify")
    assert conditions(workflows["release-verify.yml"]) == []


def test_the_publishing_waits_for_the_builds(
    workflows: dict[str, Workflow], settings: dict[str, Any]
) -> None:
    """The publishing counts a skipped job as a good one, and it takes the files that it finds."""
    assert settings["build-local-artifacts"] is False
    assert settings["local-artifacts-jobs"] == ["./release-build"]
    waits_for(workflows, "custom-release-build")
    verify = workflows[GENERATED]["jobs"]["custom-release-verify"]
    assert "custom-release-build" in verify["needs"]

    build = workflows["release-build.yml"]
    # Only the attestations of a dry run are left out.
    attest = ("actions/attest", "if", "github.event.inputs.tag != 'dry-run'")
    assert conditions(build) == [attest] * 3
    # Each job needs the ones before it, and each upload fails with no file.
    assert build["jobs"]["sign"]["needs"] == "build"
    assert build["jobs"]["prove"]["needs"] == ["build", "sign"]
    for job in build["jobs"].values():
        assert inputs(job, "actions/upload-artifact")["if-no-files-found"] == "error"


def test_one_job_names_the_secrets(secrets: Secrets, own: dict[str, Workflow]) -> None:
    """The tap has a test of its own."""
    found = secrets.of(lambda name: name != "release-tap.yml")
    [(name, job_id, step)] = found.steps
    assert (name, job_id, step["run"]) == ("release-build.yml", "sign", "mise run release:sign")
    environment = {
        "name": "${{ github.event.inputs.tag == 'dry-run' && 'dry-run' || 'release' }}",
        "deployment": "false",
    }
    assert found.environments == [("release-build.yml", "sign", environment)]
    names = [
        "MACOS_CERTIFICATES",
        "MACOS_CERTIFICATES_PASSWORD",
        "MACOS_NOTARY_KEY",
        "MACOS_NOTARY_KEY_ID",
        "MACOS_NOTARY_ISSUER_ID",
    ]
    assert step["env"] == {
        "RELEASE_TAG": "${{ github.event.inputs.tag }}",
        **{name: f"${{{{ secrets.{name} }}}}" for name in names},
    }
    version = "${{ fromJson(inputs.plan).announcement_tag }}"
    assert own["release-build.yml"]["env"]["RELEASE_VERSION"] == version


def test_no_job_of_a_release_reads_the_cache(own: dict[str, Workflow]) -> None:
    """Each job of the repository can write the cache, and mise puts its programs first on
    `PATH`."""
    for name, workflow in own.items():
        for job_id, job in workflow["jobs"].items():
            assert inputs(job, "jdx/mise-action")["cache"] == "false", f"{name}: {job_id}"
            assert not any("actions/cache" in text for text in texts(job)), f"{name}: {job_id}"


def test_each_job_of_a_release_pins_mise(own: dict[str, Workflow]) -> None:
    """With no release, each run installs the newest mise, also beside a key of a release."""
    for name, workflow in own.items():
        for job_id, job in workflow["jobs"].items():
            release = inputs(job, "jdx/mise-action").get("version", "")
            assert re.match(r"v?\d", release), f"{name}: {job_id}"


def starts_none_of(mise: dict[str, Any], task: str, programs: set[str]) -> None:
    """Asserts that a task runs alone, and that no word of its script is one of `programs`."""
    assert "depends" not in mise["tasks"][task]
    words = re.split(r'[\s();&|"]', mise["tasks"][task]["run"])
    assert not programs & set(words)


def test_the_signing_job_builds_nothing(mise: dict[str, Any], own: dict[str, Workflow]) -> None:
    job = own["release-build.yml"]["jobs"]["sign"]
    assert mise_inputs(job) == {"cache": "false", "install": "false"}
    assert [step["run"] for step in job["steps"] if "run" in step] == ["mise run release:sign"]
    starts_none_of(mise, "release:sign", {"cargo", "dist", "mise", "mu"})


def test_one_step_names_the_key_of_the_app(secrets: Secrets) -> None:
    found = secrets.of(lambda name: name == "release-tap.yml")
    [(_, job_id, step)] = found.steps
    assert job_id == "push"
    assert step["uses"].startswith("actions/create-github-app-token@")
    environment = {"name": "tap", "deployment": "false"}
    assert found.environments == [("release-tap.yml", "push", environment)]


def test_the_limits_of_the_token(own: dict[str, Workflow]) -> None:
    job = own["release-tap.yml"]["jobs"]["push"]
    assert inputs(job, "actions/create-github-app-token") == {
        "client-id": "${{ vars.TAP_APP_CLIENT_ID }}",
        "private-key": "${{ secrets.TAP_APP_PRIVATE_KEY }}",
        "repositories": "homebrew-tap",
        "permission-contents": "write",
    }


def test_the_push_job_starts_nothing_of_the_release(
    mise: dict[str, Any], own: dict[str, Workflow]
) -> None:
    job = own["release-tap.yml"]["jobs"]["push"]
    assert mise_inputs(job) == {"cache": "false", "install": "false"}
    assert [step.get("run") or step["uses"].split("@")[0] for step in job["steps"]] == [
        "actions/checkout",
        "jdx/mise-action",
        "actions/download-artifact",
        "actions/create-github-app-token",
        "actions/checkout",
        "mise run release:tap",
    ]
    starts_none_of(mise, "release:tap", {"brew", "mise", "mu", "uv"})
    # A program by its path.
    assert "bin/" not in mise["tasks"]["release:tap"]["run"]


def test_the_push_waits_for_the_install(own: dict[str, Workflow]) -> None:
    tap = own["release-tap.yml"]
    cask, install, push = (tap["jobs"][job_id] for job_id in ["cask", "install", "push"])
    assert install["needs"] == "cask"
    assert push["needs"] == "install"
    assert conditions(tap) == []
    installed = [entry["target"] for entry in install["strategy"]["matrix"]["include"]]
    assert installed == ["aarch64-apple-darwin", "x86_64-unknown-linux-musl"]

    # The script reads the checksum files at these places.
    assert inputs(cask, "actions/download-artifact") == {
        "pattern": "artifacts-build-local-*",
        "path": "target/uploads",
    }
    # The three jobs pass one cask on.
    upload = inputs(cask, "actions/upload-artifact")
    assert upload["if-no-files-found"] == "error"
    assert upload["overwrite"] == "true"
    for job in [install, push]:
        download = inputs(job, "actions/download-artifact")
        assert download == {"name": upload["name"], "path": upload["path"]}
    for job, task in [(cask, "release:cask"), (install, "release:cask-install")]:
        assert env_of(job, task) is None
        assert mise_inputs(job) == {"cache": "false", "install_args": "uv"}
        assert inputs(job, "actions/checkout") == {"persist-credentials": "false"}
    assert tap["env"]["RELEASE_VERSION"] == "${{ fromJson(inputs.plan).announcement_tag }}"


def test_the_unsigned_files_are_not_published(workflows: dict[str, Workflow]) -> None:
    jobs = workflows["release-build.yml"]["jobs"]
    for entry in jobs["build"]["strategy"]["matrix"]["include"]:
        macos = entry["target"] == "aarch64-apple-darwin"
        start = "unsigned-" if macos else "artifacts-build-local-"
        assert entry["upload"] == start + entry["target"]
    names = {job_id: inputs(job, "actions/upload-artifact")["name"] for job_id, job in jobs.items()}
    assert names == {
        "build": "${{ matrix.upload }}",
        "sign": "artifacts-build-local-aarch64-apple-darwin",
        "prove": "artifacts-proofs",
    }
    unsigned = inputs(jobs["sign"], "actions/download-artifact")
    assert unsigned["name"] == "unsigned-aarch64-apple-darwin"
    # The task checks each upload that the publishing reads, and needs to see which one holds a
    # file.
    assert inputs(jobs["prove"], "actions/download-artifact") == {
        "pattern": "artifacts-*",
        "path": "target/uploads",
    }

    # The name `unsigned-*` helps only while each reader asks for this pattern.
    readers = [
        step["with"]
        for job in workflows[GENERATED]["jobs"].values()
        if "steps" in job
        for step in steps_using(job, "actions/download-artifact")
    ]
    assert readers
    for reader in readers:
        assert "name" in reader or reader["pattern"] == "artifacts-*"


def test_a_release_file_starts_a_dry_run(repo: Path, own: dict[str, Workflow]) -> None:
    paths = own["release-start.yml"]["on"]["pull_request"]["paths"]
    assert paths
    assert [path for path in paths if not any(repo.glob(path))] == []


def test_a_pull_request_is_a_dry_run(own: dict[str, Workflow]) -> None:
    start = own["release-start.yml"]["jobs"]["start"]
    push = "github.event_name == 'push'"
    head = "github.event.pull_request.head"
    assert env_of(start, "release:start") == {
        "GH_TOKEN": "${{ github.token }}",
        "RELEASE_TAG": f"${{{{ {push} && github.ref_name || 'dry-run' }}}}",
        "RELEASE_REF": f"${{{{ {push} && github.ref_name || github.head_ref }}}}",
        "RELEASE_COMMIT": f"${{{{ {push} && github.sha || {head}.sha }}}}",
    }
    # The token of a pull request from a fork cannot start a workflow.
    assert start["if"] == f"{push} || {head}.repo.full_name == github.repository"
