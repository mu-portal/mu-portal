"""Tests of the shell tasks `release:gate` and `release:start`, with stand-ins for `git`, `gh` and
`uv`.

Run: mise run test:scripts. No test reaches GitHub.
"""

from collections.abc import Callable
from subprocess import CompletedProcess
from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from conftest import StandIns

type Outcome = tuple[StandIns, CompletedProcess[str]]
type Run = Callable[..., Outcome]
type FailsNaming = Callable[..., None]

# The commit of the release, and another one.
COMMIT = "3f9a1c2b4d5e6f708192a3b4c5d6e7f8091a2b3c"
OTHER_COMMIT = "91c0ffee5d4e3f2a1b0c9d8e7f6a5b4c3d2e1f00"

FINAL = "v0.2.0"
TEST_VERSION = "v0.2.0-rc.1"

# Answers as `gh workflow run` does, with the address of the run.
RUN_ADDRESS = "echo https://github.com/owner/name/actions/runs/4217"


@pytest.fixture
def gate(stand_ins: Callable[[], StandIns], task_script: Callable[[str], str]) -> Run:
    """Runs `release:gate`, by default for a commit of main whose checks passed and with no tag
    yet. `refs` answers for the commit of the tag, `place` for the place of the commit relative to
    main, and `rust` for the checks of the commit."""

    def run(
        tag: str, *, refs: str = "true", place: str = "echo identical", rust: str = "true"
    ) -> Outcome:
        tools = stand_ins()
        # Another question gets no answer, so a test sees a wrong one.
        question = f"ls-remote origin refs/tags/{tag} refs/tags/{tag}^{{}}"
        tools.tool("bin/git", f"[ \"$*\" = '{question}' ] || exit 98\n{refs}")
        question = f"api repos/owner/name/compare/main...{COMMIT} --jq .status"
        tools.tool("bin/gh", f"[ \"$*\" = '{question}' ] || exit 98\n{place}")
        question = "run --script scripts/rust_check.py"
        tools.tool("bin/uv", f"[ \"$*\" = '{question}' ] || exit 98\n{rust}")
        env = {"RELEASE_TAG": tag, "RELEASE_COMMIT": COMMIT, "GITHUB_REPOSITORY": "owner/name"}
        return tools, tools.run(task_script("release:gate"), env)

    return run


@pytest.mark.parametrize("place", ["identical", "behind"])
def test_a_checked_commit_of_main(gate: Run, place: str) -> None:
    _, answer = gate(FINAL, place=f"echo {place}")
    assert answer.returncode == 0, answer


@pytest.mark.parametrize("place", ["ahead", "diverged"])
def test_a_commit_outside_main(gate: Run, fails_naming: FailsNaming, place: str) -> None:
    _, answer = gate(FINAL, place=f"echo {place}")
    fails_naming(answer, "A final version comes from main")


def test_the_gate_needs_the_rust_check(gate: Run) -> None:
    tools, answer = gate(FINAL, rust="exit 1")
    assert answer.returncode == 1, answer
    assert len(tools.calls("uv")) == 1

    tools, answer = gate(TEST_VERSION, rust="exit 1")
    assert answer.returncode == 0, answer
    assert tools.calls("uv") == []


@pytest.mark.parametrize(
    ("answers", "questions"),
    [
        ({"refs": "exit 1"}, 0),
        ({"place": "echo identical; exit 1"}, 1),
        # This question passes with no answer.
        ({"place": "true"}, 1),
    ],
)
def test_gate_fails_with_no_answer(gate: Run, answers: dict[str, str], questions: int) -> None:
    """A question can fail after it gave a good answer, so the answer alone proves nothing. For
    the tag, the good answer is empty."""
    tools, answer = gate(FINAL, **answers)
    assert answer.returncode == 1, answer
    assert len(tools.calls("gh")) == questions, "no later question"


def ref(commit: str, name: str) -> str:
    """Prints a line of `git ls-remote`."""
    return f"printf '{commit}\\t{name}\\n'"


@pytest.mark.parametrize("tag", [FINAL, TEST_VERSION])
def test_a_tag_on_another_commit(gate: Run, fails_naming: FailsNaming, tag: str) -> None:
    name = f"refs/tags/{tag}"
    # A tag that is an object of its own has a second line, which names the commit.
    commit = f"{name}^{{}}"
    for refs in [
        ref(OTHER_COMMIT, name),
        f"{ref(COMMIT, name)}; {ref(OTHER_COMMIT, commit)}",
    ]:
        _, answer = gate(tag, refs=refs)
        fails_naming(answer, tag, OTHER_COMMIT)
    for refs in [
        ref(COMMIT, name),
        f"{ref(OTHER_COMMIT, name)}; {ref(COMMIT, commit)}",
        # git also answers with a longer name that ends in the same way.
        ref(OTHER_COMMIT, f"refs/tags/x/{name}"),
    ]:
        _, answer = gate(tag, refs=refs)
        assert answer.returncode == 0, answer


@pytest.mark.parametrize(
    "tag", ["v2", "0.2.0", "v0.2.0-", "v0.2.0+1", "", "v0.2.0\nv0.2.0", "main"]
)
def test_a_tag_that_is_no_version(gate: Run, fails_naming: FailsNaming, tag: str) -> None:
    _, answer = gate(tag)
    fails_naming(answer, "v<version>")


@pytest.fixture
def start(stand_ins: Callable[[], StandIns], task_script: Callable[[str], str]) -> Run:
    """Runs `release:start` for a test version. `begin` answers `gh workflow run`, `watch` answers
    `gh run watch`, `result` gives the result of the run, and `commit` gives its commit."""

    def run(
        *,
        begin: str = RUN_ADDRESS,
        watch: str = "true",
        result: str = "exit 98",
        commit: str = f"echo {COMMIT}",
    ) -> Outcome:
        tools = stand_ins()
        tools.tool("bin/sleep", "true")
        tools.tool(
            "bin/gh",
            f"""case "$1 $2 $5" in
  'workflow run '*) {begin} ;;
  'run watch '*) {watch} ;;
  'run view conclusion') {result} ;;
  'run view headSha') {commit} ;;
  *) exit 98 ;;
esac""",
        )
        env = {
            "RELEASE_TAG": TEST_VERSION,
            "RELEASE_REF": TEST_VERSION,
            "RELEASE_COMMIT": COMMIT,
        }
        return tools, tools.run(task_script("release:start"), env)

    return run


def test_a_tag_starts_the_workflow(start: Run) -> None:
    tools, answer = start()
    assert answer.returncode == 0, answer
    begin, wait, question = tools.calls("gh")
    options = [f"--ref={TEST_VERSION}", "-f", f"tag={TEST_VERSION}"]
    assert begin == ["workflow", "run", "release.yml", *options]
    assert wait[:4] == ["run", "watch", "4217", "--exit-status"]
    assert question == ["run", "view", "4217", "--json", "headSha", "--jq", ".headSha"]


def test_a_run_of_another_commit(start: Run, fails_naming: FailsNaming) -> None:
    _, answer = start(commit=f"echo {OTHER_COMMIT}")
    fails_naming(answer, OTHER_COMMIT, COMMIT)
    for commit in ["true", "exit 1", f"echo {COMMIT}; exit 1"]:
        _, answer = start(commit=commit)
        assert answer.returncode != 0, commit


@pytest.mark.parametrize("result", ["failure", "cancelled"])
def test_the_release_workflow_fails(start: Run, fails_naming: FailsNaming, result: str) -> None:
    tools, answer = start(watch="exit 1", result=f"echo {result}")
    fails_naming(answer, "can still go out")
    assert len(tools.calls("gh")) == 3, "a start, a wait and a question"


FIRST_FAILS = "[ -e waited ] || { touch waited; exit 1; }"


@pytest.mark.parametrize(
    ("watch", "result", "waits"),
    [(FIRST_FAILS, "echo", 2), (FIRST_FAILS, "exit 1", 2), ("exit 1", "echo success", 1)],
)
def test_a_wait_that_breaks_off(start: Run, watch: str, result: str, waits: int) -> None:
    """`gh run watch` stops at the first request that fails."""
    tools, answer = start(watch=watch, result=result)
    assert answer.returncode == 0, answer
    verbs = [call[:2] for call in tools.calls("gh")]
    assert verbs[0] == ["workflow", "run"]
    assert verbs.count(["workflow", "run"]) == 1, "one start"
    assert verbs.count(["run", "watch"]) == waits


@pytest.mark.parametrize("result", ["echo", "exit 1"])
def test_github_does_not_answer(start: Run, fails_naming: FailsNaming, result: str) -> None:
    _, answer = start(watch="exit 1", result=result)
    fails_naming(answer, "can still go out")


@pytest.mark.parametrize("begin", ["exit 1", "true", "echo started", f"{RUN_ADDRESS}; exit 1"])
def test_no_run_to_wait_for(start: Run, fails_naming: FailsNaming, begin: str) -> None:
    tools, answer = start(begin=begin)
    fails_naming(answer, "can still go out")
    assert len(tools.calls("gh")) == 1, "no wait"
