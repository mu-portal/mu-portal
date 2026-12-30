"""Tests of the shell tasks `release:crates`, `release:licenses` and `release:sbom`, with stand-ins
for `cargo`, `rustc`, `zig` and `cargo-cyclonedx`.

Run: mise run test:scripts. jq, awk and find run for real.
"""

import json
from collections.abc import Callable
from pathlib import Path
from subprocess import CompletedProcess
from typing import TYPE_CHECKING, Any

import pytest

if TYPE_CHECKING:
    from conftest import StandIns

type Answer = CompletedProcess[str]
type FailsNaming = Callable[..., None]
type Task = Callable[..., tuple[Answer, str | None]]

# The crates of the program, as `release:crates` lists them.
CRATES = "luau0-src 0.24.1+luau748\nmu-cli 0.2.0\nserde 1.0.2\n"

# What the tool for the license texts writes for these crates.
LICENSE_TEXTS = """== MIT License (MIT)

- luau0-src 0.24.1+luau748
- mu-cli 0.2.0
- serde 1.0.2

Permission
"""

# The parts of the program that are no crate, with the place of each text.
PARTS = {
    "The standard library of Rust": "rust/share/doc/rust/COPYRIGHT-library.html",
    "musl": "zig/lib/libc/musl/COPYRIGHT",
    "The C++ library of LLVM": "zig/lib/libcxx/LICENSE.TXT",
    "The C++ runtime of LLVM": "zig/lib/libcxxabi/LICENSE.TXT",
    "The unwinder of LLVM": "zig/lib/libunwind/LICENSE.TXT",
    "The runtime of zig": "zig/LICENSE",
}

# The files that the crates bring. The task takes the first five. The others are code, a readme, a
# hidden file and a file of a build tool.
CRATE_FILES = {
    "luau0-src/LICENSE": "Copyright of luau",
    "luau0-src/luau/lua_LICENSE.txt": "Copyright of Lua",
    "serde/LICENSE-MIT": "Copyright of luau",
    "serde/NOTICE": "A notice of serde",
    "serde/src/THIRD_PARTY": "Other code in serde",
    "serde/src/license.rs": "code",
    "serde/README.md": "a readme",
    "serde/.github/LICENSE": "a hidden file",
    "cc/LICENSE": "a tool of the build",
}


@pytest.fixture
def macos(release_targets: dict[str, str]) -> str:
    return release_targets["macos"]


@pytest.fixture
def linux(release_targets: dict[str, str]) -> str:
    return release_targets["linux"]


@pytest.fixture
def packaging(stand_ins: Callable[[], StandIns], repo: Path) -> Callable[[], StandIns]:
    """Makes a directory with the settings of the license texts and of the SBOM."""

    def make() -> StandIns:
        tools = stand_ins()
        for file in ["licenses/about.toml", "licenses/about.hbs", "sbom/filter.jq"]:
            tools.write(f"packaging/{file}", (repo / "packaging" / file).read_text())
        return tools

    return make


def test_the_crates_of_the_program(
    stand_ins: Callable[[], StandIns], task_script: Callable[[str], str], linux: str
) -> None:
    """The lists of `cargo tree` hold a tool of the build, a repeated crate and an empty line."""
    tools = stand_ins()
    tools.tool(
        "bin/cargo",
        r"""case "$*" in
  *normal,build,no-proc-macro)
    printf 'mu-cli v0.2.0 (/work/mu)\ncc v1.2.0\nluau0-src v0.24.1+luau748\n' ;;
  *normal,no-proc-macro)
    printf 'mu-cli v0.2.0 (/work/mu)\nserde v1.0.2\n\nserde v1.0.2 (*)\n' ;;
  *) exit 98 ;;
esac""",
    )
    env = {"RELEASE_TARGET": linux}
    answer = tools.run(task_script("release:crates"), env)
    assert answer.returncode == 0, answer
    assert (tools.path / f"target/crates/{linux}.txt").read_text() == CRATES
    for call in tools.calls("cargo"):
        assert call[call.index("--target") + 1] == linux

    # The first list can come out whole before the command fails.
    tools.tool("bin/cargo", "echo 'mu-cli v0.2.0'; exit 1")
    assert tools.run(task_script("release:crates"), env).returncode != 0


@pytest.fixture
def licenses(packaging: Callable[[], StandIns], task_script: Callable[[str], str]) -> Task:
    """Runs `release:licenses` with `script` after the tool wrote `texts`, and with nothing of the
    part or the crate `without`. Gives the answer and the file."""

    def run(
        target: str, *, texts: str = LICENSE_TEXTS, script: str = "true", without: str = ""
    ) -> tuple[Answer, str | None]:
        tools = packaging()
        root = tools.path
        tools.write(f"target/crates/{target}.txt", CRATES)
        tools.write("texts", texts)
        file = tools.write("target/licenses/THIRD-PARTY-LICENSES.txt", "old")
        for name, place in PARTS.items():
            if name != without:
                tools.write(place, f"<p>The text of {name} &#38; more</p>\n")
        for name, text in CRATE_FILES.items():
            tools.write(f"crates/{name}", f"{text}\n")
        (root / "crates/mu-cli").mkdir()
        releases = {
            "luau0-src": "0.24.1+luau748",
            "mu-cli": "0.2.0",
            "serde": "1.0.2",
            "cc": "1.2.0",
        }
        packages = [
            {"name": name, "version": version, "manifest_path": f"{root}/crates/{name}/Cargo.toml"}
            for name, version in releases.items()
            if name != without
        ]
        tools.write("metadata", json.dumps({"packages": packages}))
        tools.tool(
            "bin/cargo",
            f"""case "$1" in
  fetch) exit 0 ;;
  metadata) cat metadata; exit 0 ;;
esac
while [ "$1" != --output-file ]; do shift; done
cp '{root}/texts' "$2"
{script}""",
        )
        tools.tool("bin/rustc", f"echo '{root}/rust'")
        tools.tool("bin/zig", f"""echo '    .lib_dir = "{root}/zig/lib",'""")
        answer = tools.run(task_script("release:licenses"), {"RELEASE_TARGET": target})
        [about] = [call for call in tools.calls("cargo") if call[0] == "about"]
        # Without `--offline`, a service gives some of the texts.
        assert {"--offline", "--fail"} <= set(about)
        assert about[about.index("--target") + 1] == target
        return answer, file.read_text() if file.exists() else None

    return run


def test_the_license_texts_hold_the_files_of_the_crates(
    licenses: Task, macos: str, fails_naming: FailsNaming
) -> None:
    """The tool for the texts knows no notice, and it replaces a file that it does not know."""
    answer, file = licenses(macos)
    assert answer.returncode == 0, answer
    assert file
    _, part = file.split("== The license files of the crates\n\n")
    part, *_ = part.split("== ")
    assert (
        part
        == """- luau0-src 0.24.1+luau748: LICENSE
- serde 1.0.2: LICENSE-MIT

Copyright of luau


- luau0-src 0.24.1+luau748: luau/lua_LICENSE.txt

Copyright of Lua


- serde 1.0.2: NOTICE

A notice of serde


- serde 1.0.2: src/THIRD_PARTY

Other code in serde


"""
    )

    answer, file = licenses(macos, without="serde")
    fails_naming(answer, "no directory of serde 1.0.2")
    assert file is None


def test_a_crate_with_no_license_text(
    licenses: Task, repo: Path, macos: str, fails_naming: FailsNaming
) -> None:
    answer, file = licenses(macos, script="exit 1")
    assert answer.returncode != 0
    assert file is None

    luau = "luau0-src 0.24.1+luau748"
    for texts, name in [
        (LICENSE_TEXTS.replace(f"- {luau}\n", ""), luau),
        (LICENSE_TEXTS.replace("serde 1.0.2", "serde 1.0.3"), "serde 1.0.2"),
    ]:
        answer, file = licenses(macos, texts=texts)
        fails_naming(answer, name)
        assert file is None

    no_text = "This license has no text."
    assert no_text in (repo / "packaging/licenses/about.hbs").read_text()
    answer, _ = licenses(macos, texts=LICENSE_TEXTS.replace("Permission", no_text))
    fails_naming(answer, "has no text")


@pytest.mark.parametrize("name", PARTS)
def test_a_part_with_no_license_text(
    licenses: Task, linux: str, fails_naming: FailsNaming, name: str
) -> None:
    answer, file = licenses(linux, without=name)
    fails_naming(answer, name)
    assert file is None


def component(name: str, version: str) -> dict[str, Any]:
    """An entry of the SBOM tool for a crate from the registry."""
    return {
        "bom-ref": f"registry+https://example.com#{name}@{version}",
        "name": name,
        "version": version,
        "purl": f"pkg:cargo/{name}@{version}",
        "licenses": [{"expression": "MIT"}],
    }


def raw_sbom() -> dict[str, Any]:
    """The SBOM of the tool, with a tool of the build, another release of a crate, and the path of
    the checkout, `@ROOT@`, at each place where the tool writes it."""
    root = "path+file://@ROOT@/crates/mu-cli#0.2.0"
    own = component("mu-core", "0.2.0") | {
        "bom-ref": "path+file://@ROOT@/crates/mu-core#0.2.0",
        "purl": "pkg:cargo/mu-core@0.2.0?download_url=file://../mu-core",
    }
    serde, old = component("serde", "1.0.2"), component("serde", "0.9.0")
    luau, cc = component("luau0-src", "0.24.1+luau748"), component("cc", "1.2.0")
    return {
        "metadata": {"component": {"bom-ref": root, "name": "mu", "version": "0.2.0"}},
        "dependencies": [
            {"ref": root, "dependsOn": [own["bom-ref"], serde["bom-ref"], old["bom-ref"]]},
            {"ref": own["bom-ref"], "dependsOn": [luau["bom-ref"], cc["bom-ref"]]},
            {"ref": cc["bom-ref"]},
            {"ref": serde["bom-ref"]},
        ],
        "components": [own, serde, old, luau, cc],
    }


def entry(sbom: dict[str, Any], name: str) -> dict[str, Any]:
    """The first entry of a crate."""
    return next(entry for entry in sbom["components"] if entry["name"] == name)


@pytest.fixture
def sbom(packaging: Callable[[], StandIns], task_script: Callable[[str], str], macos: str) -> Task:
    """Runs `release:sbom` with `raw` as the answer of the tool. Gives the answer and the SBOM."""

    def run(raw: dict[str, Any]) -> tuple[Answer, str | None]:
        tools = packaging()
        crates = CRATES.replace("serde", "mu-core 0.2.0\nserde")
        tools.write(f"target/crates/{macos}.txt", crates)
        # The shell gives the path with each link followed, as `$PWD` has it in a checkout.
        root = str(tools.path.resolve())
        tools.write("raw", json.dumps(raw).replace("@ROOT@", root))
        (tools.path / "crates/mu-cli").mkdir(parents=True)
        left = tools.path / "crates/mu-cli/mu_bin.cdx.json"
        tools.tool("bin/cargo-cyclonedx", "cp raw crates/mu-cli/mu_bin.cdx.json")
        answer = tools.run(task_script("release:sbom"), {"RELEASE_TARGET": macos})
        assert not left.exists(), "no file stays in the tree"
        file = tools.path / f"target/distrib/mu-portal-{macos}.cdx.json"
        return answer, file.read_text() if file.exists() else None

    return run


def test_only_the_crates_of_the_binary(sbom: Task) -> None:
    answer, file = sbom(raw_sbom())
    assert answer.returncode == 0, answer
    assert file
    made = json.loads(file)
    assert [f"{entry['name']} {entry['version']}" for entry in made["components"]] == [
        "mu-core 0.2.0",
        "serde 1.0.2",
        "luau0-src 0.24.1+luau748",
    ]
    dependencies = json.dumps(made["dependencies"])
    assert "#cc@" not in dependencies
    assert "serde@0.9.0" not in dependencies
    assert len(made["dependencies"]) == 3


def test_a_crate_is_missing_from_the_sbom(sbom: Task, fails_naming: FailsNaming) -> None:
    short = raw_sbom()
    short["components"].remove(entry(short, "luau0-src"))
    answer, file = sbom(short)
    fails_naming(answer, "luau0-src 0.24.1+luau748")
    assert file is None

    for licenses in [[], None]:
        bare = raw_sbom()
        entry(bare, "serde")["licenses"] = licenses
        answer, file = sbom(bare)
        fails_naming(answer, "no license", "serde 1.0.2")
        assert file is None


def test_no_path_of_the_machine(sbom: Task, fails_naming: FailsNaming) -> None:
    answer, file = sbom(raw_sbom())
    assert answer.returncode == 0, answer
    assert file
    assert "file://" not in file
    # The references still fit each other.
    made = json.loads(file)
    own = entry(made, "mu-core")
    assert own["purl"] == "pkg:cargo/mu-core@0.2.0"
    root = "path+crates/mu-cli#0.2.0"
    assert made["metadata"]["component"]["bom-ref"] == root
    needs = {node["ref"]: node.get("dependsOn", []) for node in made["dependencies"]}
    assert own["bom-ref"] in needs[root]
    assert own["bom-ref"] in needs

    other = raw_sbom()
    entry(other, "serde")["description"] = "built in @ROOT@"
    answer, file = sbom(other)
    fails_naming(answer, "a path of this machine")
    assert file is None
