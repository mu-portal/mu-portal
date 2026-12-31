"""Tests of the shell tasks `lint:changes` and `lint:change-note`.

Run: mise run test:scripts. changie, yq and git run for real, and they come from `PATH`.
"""

import os
import subprocess
from collections.abc import Callable
from pathlib import Path
from subprocess import CompletedProcess
from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from conftest import StandIns

type Answer = CompletedProcess[str]
type Git = Callable[..., str]
type TaskScript = Callable[[str], str]

UNRELEASED = ".changes/unreleased"
NOTE = "kind: Added\nbody: A change.\n"

# The header and the one version file of a made-up project. The changelog is exactly what
# `changie merge` writes from them, with each blank line.
HEADER = "# Changelog\n"
VERSION = "## v0.1.0 - 2026-01-02\n### Added\n* The first version.\n"
CHANGELOG = f"{HEADER}\n\n{VERSION}"


def cargo(version: str) -> str:
    """The `Cargo.toml` of a workspace with this version."""
    return f'[workspace.package]\nversion = "{version}"\n'


@pytest.fixture
def lint_changes(
    stand_ins: Callable[[], StandIns], task_script: TaskScript, repo: Path
) -> Callable[[dict[str, str]], Answer]:
    """Runs `lint:changes` in a good tree with `files` written over it."""

    def run(files: dict[str, str]) -> Answer:
        tree = stand_ins()
        good = {
            ".changie.yaml": (repo / ".changie.yaml").read_text(),
            f"{UNRELEASED}/.gitkeep": "",
            ".changes/header.tpl.md": HEADER,
            ".changes/v0.1.0.md": VERSION,
            "CHANGELOG.md": CHANGELOG,
            "Cargo.toml": cargo("0.2.0-dev"),
        }
        for file, text in (good | files).items():
            tree.write(file, text)
        env = {"PATH": os.environ["PATH"], "HOME": str(tree.path)}
        return tree.run(task_script("lint:changes"), env)

    return run


@pytest.mark.parametrize("files", [{}, {f"{UNRELEASED}/a.yaml": NOTE}], ids=["no note", "a note"])
def test_the_notes_check_takes_a_good_tree(
    lint_changes: Callable[[dict[str, str]], Answer], files: dict[str, str]
) -> None:
    answer = lint_changes(files)
    assert answer.returncode == 0, answer


NO_BODY = "cannot be read or has no body"
TWO_NOTES = "a file holds one change note"
WRONG_NAME = "the name of a change note ends in .yaml"


@pytest.mark.parametrize(
    ("file", "text", "reason"),
    [
        (f"{UNRELEASED}/a.yaml", "kind: Added\n", NO_BODY),
        (f"{UNRELEASED}/a.yaml", 'kind: Added\nbody: ""\n', NO_BODY),
        (f"{UNRELEASED}/a.yaml", "kind: Added\nbody: null\n", NO_BODY),
        (f"{UNRELEASED}/a.yaml", 'kind: Added\nbody: "   "\n', NO_BODY),
        (f"{UNRELEASED}/a.yaml", "kind: Added\nbody: |\n", NO_BODY),
        (f"{UNRELEASED}/.a.yaml", "kind: Added\n", NO_BODY),
        (f"{UNRELEASED}/a.yaml", f"{NOTE}---\n{NOTE}", TWO_NOTES),
        (f"{UNRELEASED}/note.yml", NOTE, f"/note.yml: {WRONG_NAME}"),
        (f"{UNRELEASED}/.note.yml", NOTE, f"/.note.yml: {WRONG_NAME}"),
        (f"{UNRELEASED}/..note.yml", NOTE, f"/..note.yml: {WRONG_NAME}"),
        # The output shows the line that no version file holds.
        ("CHANGELOG.md", f"{CHANGELOG}* An edit by hand.\n", "> * An edit by hand."),
    ],
)
def test_the_notes_check_refuses_a_bad_tree(
    lint_changes: Callable[[dict[str, str]], Answer], file: str, text: str, reason: str
) -> None:
    answer = lint_changes({file: text})
    assert answer.returncode == 1, answer
    assert reason in answer.stdout + answer.stderr


NEXT = VERSION.replace("0.1.0", "0.2.0")
RELEASED = {".changes/v0.2.0.md": NEXT, "CHANGELOG.md": f"{HEADER}\n\n{NEXT}\n{VERSION}"}


@pytest.mark.parametrize(
    ("released", "version", "good"),
    [
        ({}, "0.1.0", True),
        ({}, "0.1.1-dev", True),
        ({}, "0.2.0-dev", True),
        ({}, "1.0.0-dev", True),
        ({}, "0.2.0", False),
        ({}, "0.1.0-dev", False),
        ({}, "0.1.2-dev", False),
        ({}, "0.3.0-dev", False),
        ({}, "2.0.0-dev", False),
        (RELEASED, "0.2.0", True),
        (RELEASED, "0.2.0-dev", False),
    ],
)
def test_the_version_is_a_release_or_a_development_version(
    lint_changes: Callable[[dict[str, str]], Answer],
    released: dict[str, str],
    version: str,
    good: bool,
) -> None:
    answer = lint_changes(released | {"Cargo.toml": cargo(version)})
    if good:
        assert answer.returncode == 0, answer
    else:
        assert answer.returncode == 1, answer
        assert f"Cargo.toml: the version {version} is" in answer.stderr


def commit(git: Git, file: str, text: str) -> None:
    path = Path(file)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)
    git("add", "--all")
    git("commit", "--quiet", "--message=change")


@pytest.fixture
def work(git: Git) -> Git:
    """A repository whose `main` holds one note, `old.yaml`, with the branch `work` checked out."""
    commit(git, f"{UNRELEASED}/old.yaml", NOTE)
    git("switch", "--quiet", "--create", "work")
    commit(git, "code", "work")
    return git


@pytest.fixture
def lint_change_note(work: Git, task_script: TaskScript) -> Callable[..., Answer]:
    """Runs `lint:change-note` on the branch `work`, with the settings of the fixture `git`."""
    env = {name: value for name, value in os.environ.items() if name.startswith("GIT_")}
    env |= {name: os.environ[name] for name in ["PATH", "XDG_CONFIG_HOME"]}

    def run(title: str, body: str = "") -> Answer:
        return subprocess.run(
            ["/bin/sh", "-c", task_script("lint:change-note")],
            env=env | {"PR_TITLE": title, "PR_BODY": body, "CHANGE_NOTE_BASE": "main"},
            capture_output=True,
            text=True,
        )

    return run


def needs_a_note(answer: Answer) -> bool:
    """Whether the task asks for a note. Any other failure is an error of the test."""
    if answer.returncode == 0:
        return False
    assert "the branch adds no change note" in answer.stderr, answer
    return True


@pytest.mark.parametrize(
    ("title", "needed"),
    [
        ("feat(tui): x", True),
        ("fix: x", True),
        ("perf(core): x", True),
        ("Feat: x", True),
        ("refactor!: x", True),
        ("chore(server)!: x", True),
        ("feat(tui)!!: x", True),
        ("chore: x", False),
        ("chore(openspec): archive a change", False),
        ("chore(deps): update a crate", False),
        ("fix(deps): update a crate", False),
        ("fix(deps)!: update a crate", False),
        ("feat(ci)!: x", False),
        ("feat(docs): x", False),
        ("fix(openspec): x", False),
        ("fix(skills): x", False),
        ("feat(spikes): x", False),
        ("fix(test): x", False),
        ("fix(tests): x", False),
        ("docs: warn louder!", False),
        ("refactor(server): x", False),
        ("fixture: x", False),
    ],
)
def test_a_change_that_a_user_sees_needs_a_note(
    lint_change_note: Callable[..., Answer], title: str, needed: bool
) -> None:
    assert needs_a_note(lint_change_note(title)) == needed


@pytest.mark.parametrize(
    ("body", "needed"),
    [
        ("Changelog: none, a typo", False),
        ("- Changelog: none - a typo", False),
        ("Changelog: none (a typo)", False),
        ("Changelog: none: a typo", False),
        ("Changelog: none, `mise.toml` only", False),
        ('Changelog: none, "ci" only', False),
        ("Changelog: none — a typo", False),
        # The line ends of a web form.
        ("text\r\nchangelog: None. A typo.\r\n", False),
        ("Changelog: none, `<reason>`", True),
        ("Changelog: none, <reason>", True),
        ("Changelog: none yet, the note comes later", True),
        ("Changelog: none", True),
        ("Changelog: none\r\nmore text", True),
        ("Changelog: none, ", True),
        ("Changelog: nonetheless", True),
        ("Add the line Changelog: none, a typo", True),
    ],
)
def test_the_body_gives_the_reason_for_no_note(
    lint_change_note: Callable[..., Answer], body: str, needed: bool
) -> None:
    assert needs_a_note(lint_change_note("feat: x", body)) == needed


def adds(git: Git) -> None:
    commit(git, f"{UNRELEASED}/new.yaml", NOTE)


def edits(git: Git) -> None:
    commit(git, f"{UNRELEASED}/old.yaml", f"{NOTE}time: 2026-01-02\n")


def deletes(git: Git) -> None:
    git("rm", "--quiet", f"{UNRELEASED}/old.yaml")
    git("commit", "--quiet", "--message=delete")


def main_edits(git: Git) -> None:
    git("switch", "--quiet", "main")
    edits(git)
    git("switch", "--quiet", "work")


@pytest.mark.parametrize(
    ("history", "needed"), [(adds, False), (edits, False), (deletes, True), (main_edits, True)]
)
def test_the_note_is_of_the_branch(
    work: Git,
    lint_change_note: Callable[..., Answer],
    history: Callable[[Git], None],
    needed: bool,
) -> None:
    history(work)
    assert needs_a_note(lint_change_note("feat: x")) == needed
