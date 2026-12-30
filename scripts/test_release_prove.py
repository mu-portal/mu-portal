"""Tests of the shell task `release:prove`, with a stand-in for `cosign`.

Run: mise run test:scripts. No test makes a real signature.
"""

import json
from collections.abc import Callable
from itertools import batched
from subprocess import CompletedProcess
from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from conftest import StandIns

type FailsNaming = Callable[..., None]

TAG = "v0.2.0-rc.2"

# The files of a release that get a proof, in the order of their names.
PROVED = [
    "mu-portal-aarch64-apple-darwin.cdx.json",
    "mu-portal-aarch64-apple-darwin.pkg",
    "mu-portal-aarch64-apple-darwin.tar.gz",
    "mu-portal-aarch64-unknown-linux-musl.cdx.json",
    "mu-portal-aarch64-unknown-linux-musl.tar.gz",
    "mu-portal-x86_64-unknown-linux-musl.cdx.json",
    "mu-portal-x86_64-unknown-linux-musl.tar.gz",
]
# dist plans each file but the SBOMs, with its checksum.
PLANNED = [
    planned
    for file in PROVED
    if not file.endswith(".cdx.json")
    for planned in [file, f"{file}.sha256"]
]


def target_of(file: str) -> str:
    return file.removeprefix("mu-portal-").split(".")[0]


def upload_of(file: str) -> str:
    """The path of a file in the upload of its own build."""
    return f"target/uploads/artifacts-build-local-{target_of(file)}/{file}"


class Release:
    """The uploads of the plan and of three builds."""

    def __init__(self, tools: StandIns, script: str) -> None:
        self.tools = tools
        self.script = script
        for file in {*PROVED, *PLANNED}:
            tools.write(upload_of(file), file)
        for target in {target_of(file) for file in PROVED}:
            upload = f"target/uploads/artifacts-build-local-{target}"
            tools.write(f"{upload}/{target}-dist-manifest.json", "{}")
        plan = "target/uploads/artifacts-plan-dist-manifest/plan-dist-manifest.json"
        tools.write(plan, "{}")
        self.cosign("")

    def cosign(self, script: str) -> None:
        """Puts a `cosign` in place that runs `script` first."""
        self.tools.tool("bin/cosign", f'{script}\n[ "$1" != sign-blob ] || echo proof > "$4"')

    def prove(self, *more: str, **env: str) -> CompletedProcess[str]:
        """Runs the task with the files `more` in the plan too. The variables of `env` replace the
        ones of a release."""
        artifacts = ["sha256.sum", *more, *PLANNED]
        good = {
            "RELEASE_TAG": TAG,
            "RELEASE_PLAN": json.dumps(
                {"releases": [{"app_name": "mu-portal", "artifacts": artifacts}]}
            ),
            "GITHUB_REPOSITORY": "mu-portal/mu-portal",
            "GITHUB_REF": f"refs/tags/{TAG}",
        }
        return self.tools.run(self.script, good | env)

    def proves_nothing(self) -> None:
        assert self.tools.calls("cosign") == []
        assert not (self.tools.path / "target/proofs").exists()


@pytest.fixture
def release(stand_ins: Callable[[], StandIns], task_script: Callable[[str], str]) -> Release:
    return Release(stand_ins(), task_script("release:prove"))


def test_each_file_gets_a_signature(release: Release) -> None:
    answer = release.prove()
    assert answer.returncode == 0, answer
    calls = release.tools.calls("cosign")
    assert len(calls) == 2 * len(PROVED)
    workflow = "https://github.com/mu-portal/mu-portal/.github/workflows/release-build.yml"
    for (sign, verify), file in zip(batched(calls, 2, strict=True), PROVED, strict=True):
        path = f"target/distrib/{file}"
        bundle = sign[sign.index("--bundle") + 1]
        assert bundle.endswith(f"/{file}.sigstore.json")
        assert sign == ["sign-blob", "--yes", "--bundle", bundle, path]
        assert verify == [
            "verify-blob",
            "--bundle",
            bundle,
            "--certificate-identity",
            f"{workflow}@refs/tags/{TAG}",
            "--certificate-oidc-issuer",
            "https://token.actions.githubusercontent.com",
            path,
        ]
    proofs = sorted(proof.name for proof in (release.tools.path / "target/proofs").iterdir())
    assert proofs == [f"{file}.sigstore.json" for file in PROVED]


def test_no_proof_for_a_dry_run_on_a_tag(release: Release, fails_naming: FailsNaming) -> None:
    """A user trusts a signature that names a version tag."""
    fails_naming(release.prove(RELEASE_TAG="dry-run"), "dry run", f"refs/tags/{TAG}")
    release.proves_nothing()

    answer = release.prove(RELEASE_TAG="dry-run", GITHUB_REF="refs/heads/main")
    assert answer.returncode == 0, answer


@pytest.mark.parametrize("verb", ["sign-blob", "verify-blob"])
@pytest.mark.parametrize("file", [PROVED[0], PROVED[-1]])
def test_a_proof_that_fails(
    release: Release, fails_naming: FailsNaming, verb: str, file: str
) -> None:
    release.cosign(f"""case "$*" in '{verb} '*'/{file}') exit 1 ;; esac""")
    fails_naming(release.prove(), file)
    assert not (release.tools.path / "target/proofs").exists()


@pytest.mark.parametrize("file", PROVED)
def test_a_file_is_missing(release: Release, fails_naming: FailsNaming, file: str) -> None:
    (release.tools.path / upload_of(file)).unlink()
    fails_naming(release.prove(), file)
    release.proves_nothing()


def test_a_file_with_no_place(release: Release, fails_naming: FailsNaming) -> None:
    """The plan holds a file that the task cannot place in an upload."""
    fails_naming(release.prove("source.tar.gz"), "source.tar.gz")
    release.proves_nothing()


LINUX = "artifacts-build-local-x86_64-unknown-linux-musl"


@pytest.mark.parametrize(
    "file",
    [
        f"{LINUX}/other.tar.gz",
        f"{LINUX}/mu-portal-aarch64-apple-darwin.pkg",
        f"{LINUX}/mu-portal-aarch64-apple-darwin.pkg.sha256",
        f"{LINUX}/aarch64-apple-darwin-dist-manifest.json",
        "artifacts-more/mu-portal-aarch64-apple-darwin.pkg",
        "artifacts-plan-dist-manifest/sha256.sum",
    ],
)
def test_a_file_in_the_wrong_upload(
    release: Release, fails_naming: FailsNaming, file: str
) -> None:
    """The publishing merges the uploads by the names of the files."""
    release.tools.write(f"target/uploads/{file}", "")
    fails_naming(release.prove(), file)
    release.proves_nothing()
    assert not (release.tools.path / "target/distrib").exists()
