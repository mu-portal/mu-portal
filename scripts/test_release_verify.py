"""Tests of the shell task `release:verify`, with stand-ins for the tools of macOS, for `readelf`
and for the `mu` of the archive.

Run: mise run test:scripts. tar, shasum and cmp run for real, and no server of `mu` starts.
"""

import json
import shutil
from collections.abc import Callable
from subprocess import CompletedProcess
from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from conftest import StandIns

type Answer = CompletedProcess[str]
type FailsNaming = Callable[..., None]

COMMIT = "3f9a1c2b4d5e6f708192a3b4c5d6e7f8091a2b3c"
FINAL = "v0.2.0"
TEST_VERSION = "v0.2.0-rc.1"

# Answers each server verb as a stop that worked.
GOOD_SERVER = "echo stopped"
# The one call of `mu` before a server starts.
FACTS_CALL = [["version", "--verbose"]]

LICENSES_FILE = "THIRD-PARTY-LICENSES.txt"
TEXTS = ["CHANGELOG.md", "LICENSE", "README.md", LICENSES_FILE]

# The lines of the license texts that the task asks for.
NAMED_PARTS = """- luau0-src 0.24.1
== The license files of the crates
== The standard library of Rust
== musl
== The C++ library of LLVM
"""

# The program in the unpacked package.
PACKED_PROGRAM = "package/mu.pkg/Payload/usr/local/bin/mu"
PACKED_TEXTS = "package/mu.pkg/Payload/usr/local/share/doc/mu-portal"

# The stand-ins for the tools of macOS. Each one finds a good file.
MACOS_CHECKS = {
    "codesign": '[ "$1" != --display ] || cat signature >&2',
    "pkgutil": """case "$1" in
  --expand-full) cp -R package "$3" ;;
  *) echo "1. Developer ID Installer: Example Person (ABCDE12345)" ;;
esac""",
    "xcrun": "true",
    "spctl": "true",
}


def good_facts(target: str) -> str:
    """What `mu version --verbose` prints for a good build of the release."""
    return f"""mu 0.2.0
commit:      3f9a1c2
commit date: 2026-01-02
built:       2026-01-02T03:04:05Z
by:          ci
profile:     release
target:      {target}
rustc:       1.90.0
"""


class Archive:
    """The files of a release for one target, whose `mu` prints `facts` and runs `server` for a
    server verb. A test changes them before `verify` packs them."""

    def __init__(
        self,
        tools: StandIns,
        script: str,
        target: str,
        *,
        identifier: str,
        facts: str,
        server: str,
    ) -> None:
        self.tools = tools
        self.script = script
        self.target = target
        self.name = f"mu-portal-{target}"
        self.distrib = tools.path / "target/distrib"
        self.content = self.distrib / self.name
        self.packed = False
        for file in TEXTS:
            tools.write(f"target/distrib/{self.name}/{file}", file)
        (self.content / LICENSES_FILE).write_text(NAMED_PARTS)
        # The task gives `mu` an empty environment, so the paths are in the text.
        mu = f"""#!/bin/sh
/usr/bin/jq -nc '$ARGS.positional' --args -- "$@" >> '{tools.path}/mu-calls' || exit 97
env >> '{tools.path}/mu-environment' || exit 97
if [ "$1" = version ]; then
cat <<'FACTS'
{facts}FACTS
exit 0
fi
{server}
"""
        tools.write(f"target/distrib/{self.name}/mu", mu).chmod(0o755)
        # A static program names no interpreter.
        tools.tool("bin/readelf", "echo LOAD")
        self.signature = f"""Identifier={identifier}
CodeDirectory v=20500 size=111166 flags=0x10000(runtime) hashes=3468+2 location=embedded
"""
        tools.write("signature", self.signature)
        for tool, good in MACOS_CHECKS.items():
            tools.tool(f"bin/{tool}", good)

    def pack(self) -> Archive:
        """Packs the archive and, for macOS, the package, each one with its checksum."""
        self.packed = True
        # With this variable, the tar of macOS adds no file for the attributes of a file.
        archive = f"COPYFILE_DISABLE=1 tar -czf {self.name}.tar.gz *"
        self.sum(archive, f"{self.name}.tar.gz")
        if self.target.endswith("-apple-darwin"):
            for file in ["Distribution", "mu.pkg/Bom", "mu.pkg/PackageInfo"]:
                self.tools.write(f"package/{file}", file)
            for file in ["mu", *TEXTS]:
                place = PACKED_PROGRAM if file == "mu" else f"{PACKED_TEXTS}/{file}"
                to = self.tools.path / place
                to.parent.mkdir(parents=True, exist_ok=True)
                if (self.content / file).exists():
                    shutil.copy(self.content / file, to)
            # macOS adds such a file for the attributes of another one.
            self.tools.write("package/mu.pkg/Payload/usr/local/bin/._mu", "")
            self.sum(f"echo package > {self.name}.pkg", f"{self.name}.pkg")
        return self

    def sum(self, command: str, file: str) -> None:
        """Runs the command that makes `file`, and writes the checksum of the file."""
        script = f"{command} && shasum -a 256 -b {file} > {file}.sha256"
        answer = self.tools.run(script, directory="target/distrib")
        assert answer.returncode == 0, answer

    def verify(self, **env: str) -> Answer:
        """Runs the task. The variables of `env` replace the ones of a final version."""
        if not self.packed:
            self.pack()
        good = {
            "RELEASE_TAG": FINAL,
            "RELEASE_TARGET": self.target,
            "RELEASE_COMMIT": COMMIT,
            "RELEASE_VERSION": FINAL,
        }
        return self.tools.run(self.script, good | env)

    def calls(self) -> list[list[str]]:
        """The arguments of each call of `mu`."""
        calls = self.tools.path / "mu-calls"
        lines = calls.read_text().splitlines() if calls.exists() else []
        return [json.loads(line) for line in lines]

    def server_calls(self) -> list[list[str]]:
        return [call[1:] for call in self.calls() if call[0] == "server"]


type Make = Callable[..., Archive]


@pytest.fixture
def archive(
    stand_ins: Callable[[], StandIns], task_script: Callable[[str], str], signing_identifier: str
) -> Make:
    """Makes the good files of a release for a target."""

    def make(target: str, *, facts: str = "", server: str = GOOD_SERVER) -> Archive:
        return Archive(
            stand_ins(),
            task_script("release:verify"),
            target,
            identifier=signing_identifier,
            facts=facts or good_facts(target),
            server=server,
        )

    return make


@pytest.fixture
def macos(release_targets: dict[str, str]) -> str:
    return release_targets["macos"]


@pytest.fixture
def linux(release_targets: dict[str, str]) -> str:
    return release_targets["linux"]


def names_nobody(answer: Answer) -> None:
    """Asserts that no output holds the name of a certificate. The log of a release is public."""
    for name in ["Example Person", "ABCDE12345"]:
        assert name not in answer.stdout + answer.stderr


def test_a_good_archive(archive: Make, release_targets: dict[str, str]) -> None:
    for target in release_targets.values():
        good = archive(target)
        answer = good.verify()
        assert answer.returncode == 0, answer
        assert [verb for verb, *_ in good.server_calls()] == ["start", "status", "stop"]
        names_nobody(answer)


def test_a_bad_archive(archive: Make, macos: str, fails_naming: FailsNaming) -> None:
    changed = archive(macos).pack()
    with (changed.distrib / f"{changed.name}.tar.gz").open("ab") as file:
        file.write(b"\0")
    fails_naming(changed.verify(), "checksum")

    for name in [*TEXTS, "mu"]:
        reason = f"The file {name} of the archive is missing"
        missing = archive(macos)
        (missing.content / name).unlink()
        fails_naming(missing.verify(), reason)

        empty = archive(macos)
        (empty.content / name).write_text("")
        fails_naming(empty.verify(), reason, "is empty")

    other = archive(macos).pack()
    sums = other.distrib / f"{other.name}.tar.gz.sha256"
    sums.write_text(sums.read_text().replace(other.name, "another"))
    fails_naming(other.verify(), "names another file")

    more = archive(macos)
    (more.content / "install.sh").write_text("")
    fails_naming(more.verify(), "exactly", "install.sh")

    beside = archive(macos)
    (beside.distrib / "install.sh").write_text("")
    fails_naming(beside.verify(), "exactly", "install.sh")


@pytest.mark.parametrize(
    ("good", "wrong", "field"),
    [
        ("mu 0.2.0", "mu 0.1.0", "version"),
        ("3f9a1c2\n", "91c0ffe\n", "commit"),
        ("3f9a1c2\n", "3f9a1c2 (dirty)\n", "commit"),
        ("3f9a1c2\n", "3f9\n", "commit"),
        ("commit:      3f9a1c2\n", "", "commit"),
        ("aarch64-apple-darwin", "x86_64-unknown-linux-musl", "target"),
        ("release\n", "debug\n", "profile"),
        ("ci\n", "local\n", "builder"),
    ],
)
def test_a_wrong_build(
    archive: Make, macos: str, fails_naming: FailsNaming, good: str, wrong: str, field: str
) -> None:
    text = good_facts(macos)
    assert good in text
    build = archive(macos, facts=text.replace(good, wrong, 1))
    fails_naming(build.verify(), f"The {field} of mu")
    assert build.calls() == FACTS_CALL, "no server"


def test_a_linux_binary_that_is_not_static(
    archive: Make, macos: str, linux: str, fails_naming: FailsNaming
) -> None:
    dynamic = archive(linux)
    dynamic.tools.tool("bin/readelf", "echo INTERP")
    fails_naming(dynamic.verify(), "not static")
    dynamic = archive(macos)
    dynamic.tools.tool("bin/readelf", "echo INTERP")
    answer = dynamic.verify()
    assert answer.returncode == 0, answer

    # The first script fails after a good answer, and the second one passes with no answer.
    for script in ["echo LOAD; exit 1", "true"]:
        unread = archive(linux)
        unread.tools.tool("bin/readelf", script)
        answer = unread.verify()
        assert answer.returncode == 1, answer
        assert unread.calls() == FACTS_CALL, "no server"


@pytest.mark.parametrize("verb", ["start", "status", "stop"])
def test_a_server_that_does_not_work(
    archive: Make, macos: str, fails_naming: FailsNaming, verb: str
) -> None:
    # A server writes its log beside its socket.
    server = f"""if [ "$2" = start ]; then
  socket="$4"
  echo 'the reason' > "$(dirname "/${{socket#unix:///}}")/server.log"
fi
[ "$2" != {verb} ] && {GOOD_SERVER}"""
    broken = archive(macos, server=server)
    # The directory goes away, so the output has the log.
    fails_naming(broken.verify(), "the reason")
    # A server that started does not stay behind.
    assert broken.server_calls()[-1][0] == "stop"


def test_a_server_that_died(archive: Make, macos: str, fails_naming: FailsNaming) -> None:
    gone = archive(macos, server="echo no server runs")
    fails_naming(gone.verify(), "did not run until its stop")


def test_verify_names_its_own_server(archive: Make, macos: str) -> None:
    good = archive(macos)
    answer = good.verify(
        HOME="/outside/home",
        MU_SOCKET="/outside/socket",
        MU_SERVER="unix:///outside/server",
        MU_CONFIG="/outside/config",
        MU_JOURNAL_FILE="/outside/journal",
        XDG_DATA_HOME="/outside/data",
        XDG_CACHE_HOME="/outside/cache",
        XDG_CONFIG_HOME="/outside/settings",
    )
    assert answer.returncode == 0, answer

    start, status, stop = good.server_calls()
    socket = start[2]
    work = socket.removeprefix("unix://").removesuffix("/s.sock")
    assert work.startswith("/tmp/mu.")
    assert socket == f"unix://{work}/s.sock"
    assert start == ["start", "--server", socket, "--config", f"{work}/config"]
    assert status == ["status", "--server", socket]
    assert stop == ["stop", "--server", socket]

    environment = (good.tools.path / "mu-environment").read_text()
    assert "/outside" not in environment
    homes = [line for line in environment.splitlines() if line.startswith("HOME=")]
    assert homes == [f"HOME={work}/home"] * len(good.calls())


@pytest.mark.parametrize(
    ("tool", "call", "name"),
    [
        ("codesign", "*'certificate leaf['*", "mu has no signature"),
        ("codesign", "*'=notarized'*", "no ticket for mu"),
        ("pkgutil", "--check-signature*", "apple-darwin.pkg"),
        ("xcrun", "'stapler validate '*", "apple-darwin.pkg"),
        ("spctl", "'--assess --type install '*", "apple-darwin.pkg"),
    ],
)
def test_the_check_refuses_a_wrong_signature(
    archive: Make, macos: str, fails_naming: FailsNaming, tool: str, call: str, name: str
) -> None:
    """The call of a tool that fails, and the file in the message."""
    unsigned = archive(macos)
    script = f'case "$*" in {call}) exit 3 ;; esac\n{MACOS_CHECKS[tool]}'
    unsigned.tools.tool(f"bin/{tool}", script)
    fails_naming(unsigned.verify(), name)
    assert unsigned.calls() == [], "mu does not start"

    # A dry run has no certificate, so it asks for none of these.
    answer = unsigned.verify(RELEASE_TAG="dry-run")
    assert answer.returncode == 0, answer


@pytest.mark.parametrize("tag", [FINAL, "dry-run"])
def test_the_check_refuses_a_broken_signature(
    archive: Make, macos: str, signing_identifier: str, fails_naming: FailsNaming, tag: str
) -> None:
    for call, reason in [
        ("'--verify --strict /'*", "The signature of mu is wrong"),
        ("'--display '*", "The signature of mu cannot be read"),
    ]:
        broken = archive(macos)
        script = f'case "$*" in {call}) exit 1 ;; esac\n{MACOS_CHECKS["codesign"]}'
        broken.tools.tool("bin/codesign", script)
        fails_naming(broken.verify(RELEASE_TAG=tag), reason)
        assert broken.calls() == [], "mu does not start"
    for good, wrong, reason in [
        (signing_identifier, "mu-1234", "The identifier of mu"),
        ("(runtime)", "(adhoc)", "hardened runtime"),
        ("(runtime)", "(adhoc,no-runtime)", "hardened runtime"),
        ("CodeDirectory", "Other", "hardened runtime"),
    ]:
        broken = archive(macos)
        broken.tools.write("signature", broken.signature.replace(good, wrong, 1))
        fails_naming(broken.verify(RELEASE_TAG=tag), reason)
        assert broken.calls() == [], "mu does not start"


def test_verify_refuses_an_unsigned_release(
    archive: Make, macos: str, signing_identifier: str, fails_naming: FailsNaming
) -> None:
    """Without the requirement, `codesign` accepts a signature that has no certificate."""
    good = archive(macos)
    assert good.verify().returncode == 0
    asked = [call[:-1] for call in good.tools.calls("codesign") if "--test-requirement" in call]
    requirement = (
        f'=identifier "{signing_identifier}" and anchor apple generic'
        " and certificate 1[field.1.2.840.113635.100.6.2.6] exists"
        " and certificate leaf[field.1.2.840.113635.100.6.1.13] exists"
    )
    assert asked == [
        ["--verify", "--strict", "--test-requirement", requirement],
        ["--verify", "--check-notarization", "--test-requirement", "=notarized"],
    ]

    # The answers of macOS for a program with a signature that has no certificate.
    unsigned = archive(macos)
    unsigned.tools.write("signature", unsigned.signature.replace("(runtime)", "(adhoc,runtime)"))
    unsigned.tools.tool(
        "bin/codesign",
        'case "$*" in *--test-requirement*) exit 3 ;; --display*) cat signature >&2 ;; esac',
    )
    answer = unsigned.verify(RELEASE_TAG="dry-run")
    assert answer.returncode == 0, answer
    for tag in [FINAL, TEST_VERSION]:
        fails_naming(unsigned.verify(RELEASE_TAG=tag), "Developer ID Application")


@pytest.mark.parametrize("system", ["macos", "linux"])
def test_the_check_gets_no_tag(
    archive: Make, release_targets: dict[str, str], system: str
) -> None:
    target = release_targets[system]
    for tag in ["", "Dry-Run", "dry-run ", "main"]:
        untagged = archive(target)
        answer = untagged.verify(RELEASE_TAG=tag)
        assert answer.returncode != 0, tag
        assert untagged.calls() == [], "mu does not start"

    untagged = archive(target).pack()
    env = {"RELEASE_TARGET": target, "RELEASE_COMMIT": COMMIT, "RELEASE_VERSION": FINAL}
    answer = untagged.tools.run(untagged.script, env)
    assert answer.returncode != 0
    assert "RELEASE_TAG" in answer.stderr


def other_program(tools: StandIns) -> None:
    (tools.path / PACKED_PROGRAM).write_text("another")


def no_mode_to_start(tools: StandIns) -> None:
    (tools.path / PACKED_PROGRAM).chmod(0o644)


def one_more_script(tools: StandIns) -> None:
    tools.write("package/mu.pkg/Scripts/postinstall", "")


def one_text_less(tools: StandIns) -> None:
    (tools.path / PACKED_TEXTS / LICENSES_FILE).unlink()


def no_package(tools: StandIns) -> None:
    tools.tool("bin/pkgutil", "exit 1")


@pytest.mark.parametrize(
    ("change", "reason"),
    [
        (other_program, "is not the one"),
        (no_mode_to_start, "cannot be started"),
        (one_more_script, "exactly its files"),
        (one_text_less, "exactly its files"),
        (no_package, "cannot be unpacked"),
    ],
)
def test_the_package_holds_another_program(
    archive: Make,
    macos: str,
    fails_naming: FailsNaming,
    change: Callable[[StandIns], None],
    reason: str,
) -> None:
    wrong = archive(macos).pack()
    change(wrong.tools)
    for tag in [FINAL, "dry-run"]:
        fails_naming(wrong.verify(RELEASE_TAG=tag), f"{wrong.name}.pkg", reason)
    assert wrong.calls() == [], "mu does not start"


def test_the_checksum_of_the_package_is_wrong(
    archive: Make, macos: str, fails_naming: FailsNaming
) -> None:
    package = f"mu-portal-{macos}.pkg"
    differs, other, missing = (archive(macos).pack() for _ in range(3))
    (differs.distrib / package).write_text("changed")
    (other.distrib / f"{package}.sha256").write_text("0123 *another.pkg\n")
    (missing.distrib / f"{package}.sha256").unlink()
    for wrong in [differs, other, missing]:
        fails_naming(wrong.verify(), "checksum", package)


@pytest.mark.parametrize(
    ("system", "line", "name"),
    [
        ("macos", "- luau0-src 0.24.1", "luau0-src"),
        ("linux", "- luau0-src 0.24.1", "luau0-src"),
        ("macos", "== The standard library of Rust", "The standard library of Rust"),
        ("macos", "== The license files of the crates", "The license files of the crates"),
        ("linux", "== musl", "musl"),
        ("linux", "== The C++ library of LLVM", "The C++ library of LLVM"),
    ],
)
def test_the_texts_name_the_bundled_code(
    archive: Make,
    release_targets: dict[str, str],
    fails_naming: FailsNaming,
    system: str,
    line: str,
    name: str,
) -> None:
    short = archive(release_targets[system])
    (short.content / LICENSES_FILE).write_text(NAMED_PARTS.replace(f"{line}\n", ""))
    fails_naming(short.verify(), "leave out", name)


def test_the_program_for_macos_holds_no_musl(archive: Make, macos: str) -> None:
    """It holds neither musl nor the C++ library of LLVM."""
    good = archive(macos)
    texts, _ = NAMED_PARTS.split("== musl")
    (good.content / LICENSES_FILE).write_text(texts)
    answer = good.verify()
    assert answer.returncode == 0, answer
