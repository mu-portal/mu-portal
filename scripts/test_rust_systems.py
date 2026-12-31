"""Tests of rust_systems.py. Run: mise run test:scripts"""

import json
import os
import subprocess
import sys
from collections.abc import Callable
from pathlib import Path

import pytest

import rust_systems

type Git = Callable[..., str]
type Files = dict[str, str | None]

PLAIN = "fn main() {}\n"
CONDITION = '#[cfg(target_os = "macos")]\nfn main() {}\n'
RUST = "crates/a/src/lib.rs"


@pytest.fixture
def ask(
    git: Git,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> Callable[..., tuple[str, str]]:
    """Commits the files `before` and then the files `after`, and asks for the systems of the
    second commit. A file with no text is deleted. It gives the output and the printed reason."""

    def commit(files: Files) -> str:
        for name, text in files.items():
            path = Path(name)
            if text is None:
                path.unlink()
            else:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")
        git("add", "--all")
        git("commit", "--allow-empty", "--quiet", "--message", "work")
        return git("rev-parse", "HEAD")

    def run(
        after: Files,
        before: Files | None = None,
        body: str = "",
        base: str | None = None,
        changed: str | None = None,
    ) -> tuple[str, str]:
        first = commit(before or {})
        commit(after)
        output = tmp_path / "output"
        monkeypatch.setenv("BASE_COMMIT", first if base is None else base)
        monkeypatch.setenv("CHANGED_FILES", json.dumps(list(after)) if changed is None else changed)
        monkeypatch.setenv("PR_BODY", body)
        monkeypatch.setenv("GITHUB_OUTPUT", str(output))
        assert rust_systems.main() == 0
        return output.read_text(encoding="utf-8"), capsys.readouterr().err

    return run


@pytest.mark.parametrize(
    "path",
    [
        RUST,
        "crates/mu-proto/proto/mu/v1/portal.proto",
        "crates/a/src/build/lib.rs",
        "spikes/Cargo.toml",
        "spikes/a/src/main.rs",
        ".agents/skills/a.py",
    ],
)
def test_a_file_that_cannot_differ_needs_no_macos(ask: Callable, path: str) -> None:
    # A condition counts only in a Rust file under `crates/`.
    text = PLAIN if path.startswith("crates/") and path.endswith(".rs") else CONDITION

    assert ask({path: text})[0] == "macos=false\n"


@pytest.mark.parametrize(
    "text",
    [
        '#[cfg(target_os = "macos")]',
        'cfg!(target_vendor = "apple")',
        '#[cfg(target_family = "wasm")]',
        '#[cfg(target_env = "gnu")]',
        '#[cfg_attr(target_arch = "aarch64", ignore)]',
        '#[cfg(target_feature = "neon")]',
        '#[cfg(target_has_atomic = "128")]',
        "#[cfg(unix)]",
        "#[cfg(not(windows))]",
        "#[cfg(all(not(test), unix))]",
        "cfg!(unix)",
        "cfg![unix]",
        "cfg!{unix}",
        "cfg! { not(windows) }",
        "consts::OS",
        "consts::FAMILY",
        "consts::ARCH",
        "use std::env::consts::{ARCH, OS};",
        "use std::env::{self, consts::{ARCH, OS}};",
        "use std::env::{consts, var};",
    ],
)
def test_a_platform_condition_needs_macos(ask: Callable, text: str) -> None:
    output, reason = ask({RUST: f"{PLAIN}{text}\n"})

    assert output == "macos=true\n"
    assert RUST in reason


@pytest.mark.parametrize(
    "text",
    [
        "use std::os::unix::fs::PermissionsExt as _;",
        "#[cfg(test)]",
        '#[cfg(feature = "unix_socket_name")]',
        "signal_hook::consts::SIGTERM",
        "use std::env::{self, var}; // consts",
    ],
)
def test_a_near_miss_needs_no_macos(ask: Callable, text: str) -> None:
    assert ask({RUST: f"{PLAIN}{text}\n"})[0] == "macos=false\n"


@pytest.mark.parametrize("after", [PLAIN, None], ids=["the condition", "the file"])
def test_a_removed_condition_needs_macos(ask: Callable, after: str | None) -> None:
    assert ask({RUST: after}, before={RUST: CONDITION})[0] == "macos=true\n"


def test_a_condition_in_a_file_that_did_not_change_needs_no_macos(ask: Callable) -> None:
    before = {"crates/a/src/other.rs": CONDITION}

    assert ask({RUST: PLAIN}, before=before)[0] == "macos=false\n"


def test_a_name_outside_ascii_is_found(ask: Callable) -> None:
    assert ask({"crates/a/src/é.rs": CONDITION})[0] == "macos=true\n"


@pytest.mark.parametrize(
    "path",
    [
        "crates/a/Cargo.toml",
        "crates/a/build.rs",
        "crates/a/build/inputs.rs",
        # The two files of a release commit that are outside the skipped paths.
        "Cargo.toml",
        "Cargo.lock",
        "mise.toml",
        "rust-toolchain.toml",
        ".github/workflows/ci.yml",
        ".config/nextest.toml",
        "crates-new/a.txt",
        "new-file",
        "deny.toml",
    ],
)
def test_a_build_file_needs_macos(ask: Callable, path: str) -> None:
    output, reason = ask({RUST: PLAIN, path: PLAIN})

    assert output == "macos=true\n"
    assert path in reason


@pytest.mark.parametrize(
    "body",
    [
        "Check on macOS: yes",
        "Text\r\nCheck on macOS: yes\r\nMore",
        "- Check on macOS: yes",
        "* Check on macOS: yes",
        "+ Check on macOS: yes",
        "> Check on macOS: yes",
        "   check on MACOS:   YES  ",
        "Check on macOS: yes, the change touches the pseudo-terminal.",
    ],
)
def test_the_line_asks_for_macos(ask: Callable, body: str) -> None:
    output, reason = ask({RUST: PLAIN}, body=body)

    assert output == "macos=true\n"
    assert "description" in reason


@pytest.mark.parametrize(
    "body",
    [
        "",
        "Write Check on macOS: yes to ask for it.",
        "<!-- Check on macOS: yes -->",
        "Check on macOS: no",
        "Check on macOS: yesterday",
    ],
)
def test_another_description_asks_for_nothing(ask: Callable, body: str) -> None:
    assert ask({RUST: PLAIN}, body=body)[0] == "macos=false\n"


@pytest.mark.parametrize(
    ("doubt", "reason"),
    [
        pytest.param({"base": ""}, "no base commit", id="no base commit"),
        pytest.param({"base": "0" * 40}, "git did not search", id="git fails"),
        pytest.param({"changed": ""}, "not readable", id="no list"),
        pytest.param({"changed": "crates/a.rs"}, "not readable", id="no JSON"),
        pytest.param({"changed": '{"a": 1}'}, "not readable", id="another JSON"),
        pytest.param({"changed": "[1]"}, "not readable", id="no names"),
        pytest.param({"changed": "[]"}, "not readable", id="an empty list"),
    ],
)
def test_a_doubt_needs_macos(ask: Callable, doubt: dict[str, str], reason: str) -> None:
    output, printed = ask({RUST: PLAIN}, **doubt)

    assert output == "macos=true\n"
    assert reason in printed


def test_a_file_that_git_cannot_read_is_a_doubt(ask: Callable, git: Git) -> None:
    ask({RUST: CONDITION})
    blob = git("rev-parse", f"HEAD:{RUST}")
    Path(".git/objects", blob[:2], blob[2:]).unlink()

    with pytest.raises(rust_systems.Doubt, match="git did not search"):
        rust_systems.files_with_condition("HEAD")


def test_a_name_starts_no_line_in_the_log(ask: Callable) -> None:
    reason = ask({"a\n::stop-commands::b": PLAIN})[1]

    assert len(reason.splitlines()) == 1


def test_the_script_runs_as_a_program(git: Git, tmp_path: Path) -> None:
    git("commit", "--allow-empty", "--quiet", "--message", "start")
    output = tmp_path / "output"

    script = subprocess.run(
        [sys.executable, rust_systems.__file__],
        env={
            **os.environ,
            "BASE_COMMIT": git("rev-parse", "HEAD"),
            "CHANGED_FILES": json.dumps([RUST]),
            "PR_BODY": "",
            "GITHUB_OUTPUT": str(output),
        },
        capture_output=True,
        text=True,
    )

    assert script.returncode == 0, script.stderr
    assert output.read_text(encoding="utf-8") == "macos=false\n"
