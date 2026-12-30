"""Tests of the shell task `release:sign`, with stand-ins for the tools of macOS that make a
signature.

Run: mise run test:scripts. No test reaches Apple, opens a keychain or signs a file.
"""

import json
import re
from collections.abc import Callable
from pathlib import Path
from subprocess import CompletedProcess
from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from conftest import StandIns

type Answer = CompletedProcess[str]
type FailsNaming = Callable[..., None]

NAME = "mu-portal-aarch64-apple-darwin"
MANIFEST = "aarch64-apple-darwin-dist-manifest.json"
TEXTS = ["CHANGELOG.md", "LICENSE", "README.md", "THIRD-PARTY-LICENSES.txt"]

# The names of the two certificates of an invented person.
APPLICATION = "Developer ID Application: Example Person (ABCDE12345)"
INSTALLER = "Developer ID Installer: Example Person (ABCDE12345)"

# The two files are `the certificates` and the start of a private key, in base64.
SECRETS = {
    "MACOS_CERTIFICATES": "dGhlIGNlcnRpZmljYXRlcw==",
    "MACOS_CERTIFICATES_PASSWORD": "the password",
    "MACOS_NOTARY_KEY": "LS0tLS1CRUdJTiBQUklWQVRFIEtFWS0tLS0tCnRoZSBrZXkK",  # gitleaks:allow
    "MACOS_NOTARY_KEY_ID": "the key id",
    "MACOS_NOTARY_ISSUER_ID": "the issuer",
}
RELEASE = SECRETS | {
    "RELEASE_TAG": "v0.2.0-rc.2",
    "RELEASE_VERSION": "v0.2.0-rc.2",
    "GITHUB_REF": "refs/tags/v0.2.0-rc.2",
}
DRY_RUN = {
    "RELEASE_TAG": "dry-run",
    "RELEASE_VERSION": "v0.2.0",
    "GITHUB_REF": "refs/heads/release-signing",
}

# `codesign` and the ticket add a word to the file, so the order of the steps shows in it.
TOOLS = {
    "sleep": "true",
    "openssl": "echo 0a1b2c",
    "security": """case "$1" in
  create-keychain) : > "$4" ;;
  delete-keychain) rm "$2" ;;
  import) cat "$2" > imported ;;
  list-keychains) [ "$#" -gt 3 ] || echo '    "/Users/example person/login.keychain-db"' ;;
  find-identity) if [ "$2" = -v ]; then cat identities; else cat refused; fi ;;
esac""",
    "codesign": """echo "a signature by $*" >&2
for file; do :; done
printf ' signed' >> "$file\"""",
    "pkgbuild": """cp -R "$2" packed
for file; do :; done
echo component > "$file\"""",
    "productbuild": """echo "a signature by $*"
for file; do :; done
printf package > "$file\"""",
    "xcrun": """case "$1 $2" in
  '--find notarytool' | '--find stapler') ;;
  'notarytool submit') cat "$3" > sent; echo '{"id":"0123","status":"Accepted"}' ;;
  'stapler staple') printf ' ticket' >> "$3" ;;
  *) exit 98 ;;
esac""",
}


class Signing:
    """The files of the macOS build, with the stand-ins for the tools of the signature."""

    def __init__(self, tools: StandIns, script: str, layout: str) -> None:
        self.tools = tools
        self.script = script
        for file in [*TEXTS, "mu"]:
            tools.write(f"target/unsigned/{NAME}/{file}", file)
        self.in_build(f"tar -czf {NAME}.tar.gz {NAME} && rm -r {NAME}")
        tools.write(f"target/unsigned/{NAME}.pkg", "the package of dist")
        tools.write(f"target/unsigned/{NAME}.cdx.json", "the SBOM")
        self.manifest(f"{NAME}.tar.gz", f"{NAME}.pkg")
        tools.write("packaging/macos/distribution.xml", layout)
        self.temporary = tools.path / "tmp"
        self.temporary.mkdir()
        self.identities(APPLICATION, INSTALLER)
        tools.write("refused", "")
        for tool, good in TOOLS.items():
            tools.tool(f"bin/{tool}", good)

    def in_build(self, script: str) -> None:
        """Runs a script in the directory of the build."""
        # With this variable, the tar of macOS adds no file for the attributes of a file.
        answer = self.tools.run(script, {"COPYFILE_DISABLE": "1"}, "target/unsigned")
        assert answer.returncode == 0, answer

    def manifest(self, *files: str) -> None:
        """Writes the manifest of the build, with a checksum for each of `files`."""
        sums = {file: {"name": file, "checksums": {"sha256": "old"}} for file in files}
        manifest = {"dist_version": "1", "artifacts": {"other": {"name": "other"}, **sums}}
        self.tools.write(f"target/unsigned/{MANIFEST}", json.dumps(manifest))

    def identities(self, *names: str) -> None:
        """Writes what `security find-identity` prints for the certificates `names`."""
        lines = [f'  {n}) 0123456789ABCDEF "{name}"' for n, name in enumerate(names, 1)]
        lines.append(f"     {len(names)} valid identities found\n")
        self.tools.write("identities", "\n".join(lines))

    def fail(self, tool: str, call: str) -> None:
        """Lets the call of `tool` fail whose arguments fit the shell pattern `call`."""
        script = f'case "$*" in {call}) exit 1 ;; esac\n{TOOLS[tool]}'
        self.tools.tool(f"bin/{tool}", script)

    def answers(self, submit: str) -> None:
        """Lets the request to Apple run `submit`."""
        script = f"""case "$1 $2" in
  'notarytool submit') {submit} ;;
  'notarytool log') echo "the log of $3" ;;
esac"""
        self.tools.tool("bin/xcrun", script)

    def sign(self, env: dict[str, str]) -> Answer:
        return self.tools.run(self.script, {"TMPDIR": str(self.temporary), **env})

    def calls(self, tool: str) -> list[list[str]]:
        """The calls of `tool`, with the working directory of the script as `WORK`. Its name
        differs in each run."""
        work = re.compile(rf"^{re.escape(str(self.temporary))}/[^/]+")
        return [[work.sub("WORK", word) for word in call] for call in self.tools.calls(tool)]

    def uploaded(self, file: str) -> str:
        return (self.tools.path / "target/upload" / file).read_text()

    def uploads_nothing(self) -> None:
        assert not (self.tools.path / "target/upload").exists()

    def left_nothing(self) -> None:
        """Asserts that the working directory is gone, and that the script asked macOS to delete
        each keychain that it made."""
        assert list(self.temporary.iterdir()) == []
        made, deleted = (
            [call[-1] for call in self.tools.calls("security") if call[0] == verb]
            for verb in ["create-keychain", "delete-keychain"]
        )
        assert made == deleted


type Make = Callable[[], Signing]


@pytest.fixture
def signing(
    stand_ins: Callable[[], StandIns], task_script: Callable[[str], str], repo: Path
) -> Make:
    """Makes the files of a good build, whose signature works."""
    layout = (repo / "packaging/macos/distribution.xml").read_text()
    return lambda: Signing(stand_ins(), task_script("release:sign"), layout)


def test_a_release_signs_the_program(signing: Make, signing_identifier: str) -> None:
    good = signing()
    answer = good.sign(RELEASE)
    assert answer.returncode == 0, answer
    keychain = "WORK/release.keychain-db"
    assert good.calls("codesign") == [
        [
            "--force",
            "--identifier",
            signing_identifier,
            "--options",
            "runtime",
            "--sign",
            APPLICATION,
            "--keychain",
            keychain,
            "--timestamp",
            f"WORK/archive/{NAME}/mu",
        ]
    ]
    assert (good.tools.path / "imported").read_text() == "the certificates"
    # codesign finds the chain of a certificate only through this list.
    login = "/Users/example person/login.keychain-db"
    chain = ["list-keychains", "-d", "user", "-s", keychain, login]
    assert chain in good.calls("security")

    # The other words of the tools stay in the log.
    for kind in ["Application", "Installer"]:
        lines = answer.stderr.splitlines()
        assert any(line.endswith(f"Developer ID {kind}") for line in lines), answer.stderr
    for name in ["Example Person", "ABCDE12345"]:
        assert name not in answer.stdout + answer.stderr


def test_the_script_names_no_certificate(repo: Path, task_script: Callable[[str], str]) -> None:
    kinds = r"Developer ID (?:Application|Installer): \w.*"
    assert re.findall(kinds, (repo / "mise.toml").read_text()) == []
    # The forms of the number of a team and of the hash of a certificate.
    words = re.findall(r"[0-9A-Za-z]+", task_script("release:sign"))
    assert [word for word in words if re.fullmatch(r"(?=.*\d)\w{10}|[0-9a-fA-F]{40}", word)] == []


@pytest.mark.parametrize("env", [DRY_RUN, RELEASE | DRY_RUN], ids=["no secrets", "secrets"])
def test_a_dry_run_signs_with_no_certificate(
    signing: Make, signing_identifier: str, env: dict[str, str]
) -> None:
    dry = signing()
    answer = dry.sign(env)
    assert answer.returncode == 0, answer
    assert dry.calls("codesign") == [
        [
            "--force",
            "--identifier",
            signing_identifier,
            "--options",
            "runtime",
            "--sign",
            "-",
            f"WORK/archive/{NAME}/mu",
        ]
    ]
    assert dry.calls("security") == [], "no keychain"
    finds = [["--find", "notarytool"], ["--find", "stapler"]]
    assert dry.calls("xcrun") == finds, "nothing for Apple"
    [package] = dry.calls("productbuild")
    assert "--sign" not in package
    dry.left_nothing()


def in_archive(link: str) -> str:
    """Packs the archive again after the command `link`."""
    pack = f"tar -czf {NAME}.tar.gz {NAME} && rm -r {NAME}"
    return f"tar -xzf {NAME}.tar.gz && {link} && {pack}"


@pytest.mark.parametrize("env", [RELEASE, DRY_RUN], ids=["release", "dry run"])
@pytest.mark.parametrize(
    "script",
    [
        in_archive(f"ln -sf ../../certificates.p12 {NAME}/README.md"),
        in_archive(f"ln -s ../../notary.p8 {NAME}/more"),
        in_archive(f"mv {NAME} real && ln -s real {NAME}"),
        f"ln -sf /etc/hosts {NAME}.cdx.json",
    ],
    ids=["a text", "one more file", "the directory", "the SBOM"],
)
def test_a_link_in_the_files_of_the_build(
    signing: Make, script: str, env: dict[str, str]
) -> None:
    """The build runs code of the dependencies, and the package is public."""
    linked = signing()
    linked.in_build(script)
    answer = linked.sign(env)
    assert answer.returncode != 0
    assert "hold a link" in answer.stderr
    assert linked.calls("security") == []
    assert linked.calls("codesign") == []
    linked.uploads_nothing()
    linked.left_nothing()


@pytest.mark.parametrize("name", SECRETS)
def test_a_secret_is_missing(signing: Make, name: str) -> None:
    unset = {other: value for other, value in RELEASE.items() if other != name}
    for env in [unset, RELEASE | {name: ""}]:
        short = signing()
        answer = short.sign(env)
        assert answer.returncode != 0
        assert f"{name}:" in answer.stderr
        assert short.calls("codesign") == []
        short.uploads_nothing()


@pytest.mark.parametrize(
    "ref", ["refs/heads/main", "refs/heads/v0.2.0-rc.2", "refs/tags/v0.2.0", ""]
)
def test_a_release_from_a_branch(signing: Make, fails_naming: FailsNaming, ref: str) -> None:
    branch = signing()
    fails_naming(branch.sign(RELEASE | {"GITHUB_REF": ref}), "needs its tag", f"'{ref}'")
    assert branch.calls("codesign") == []
    branch.uploads_nothing()


@pytest.mark.parametrize(
    ("tool", "call"), [("security", "import*"), ("codesign", "*"), ("productbuild", "*")]
)
def test_a_signature_that_fails(signing: Make, tool: str, call: str) -> None:
    broken = signing()
    broken.fail(tool, call)
    assert broken.sign(RELEASE).returncode != 0
    broken.uploads_nothing()


@pytest.mark.parametrize(
    ("names", "kind"),
    [
        ([INSTALLER], "Developer ID Application"),
        ([APPLICATION], "Developer ID Installer"),
        (
            [APPLICATION, INSTALLER, "Developer ID Installer: Another Person (FGHIJ67890)"],
            "Developer ID Installer",
        ),
        ([], "Developer ID Application"),
    ],
    ids=["no application", "no installer", "two installers", "none"],
)
def test_one_certificate_of_each_kind(
    signing: Make, fails_naming: FailsNaming, names: list[str], kind: str
) -> None:
    wrong = signing()
    wrong.identities(*names)
    answer = wrong.sign(RELEASE)
    fails_naming(answer, kind, "MACOS_CERTIFICATES")
    assert "Person" not in answer.stderr
    assert wrong.calls("codesign") == []


@pytest.mark.parametrize(
    ("env", "version"), [(RELEASE, "0.2.0-rc.2"), (DRY_RUN, "0.2.0")], ids=["release", "dry run"]
)
def test_the_content_of_the_package(
    signing: Make, signing_identifier: str, env: dict[str, str], version: str
) -> None:
    good = signing()
    answer = good.sign(env)
    assert answer.returncode == 0, answer
    assert good.calls("pkgbuild") == [
        [
            "--root",
            "WORK/root",
            "--install-location",
            "/",
            "--identifier",
            f"{signing_identifier}.pkg",
            "--version",
            version,
            "WORK/packages/mu.pkg",
        ]
    ]
    packed = good.tools.path / "packed"
    files = {
        str(file.relative_to(packed)): file.read_text()
        for file in packed.rglob("*")
        if file.is_symlink() or not file.is_dir()
    }
    texts = {f"usr/local/share/doc/mu-portal/{file}": file for file in TEXTS}
    assert files == {"usr/local/bin/mu": "mu signed", **texts}


def test_apple_accepts(signing: Make) -> None:
    good = signing()
    answer = good.sign(RELEASE)
    assert answer.returncode == 0, answer
    package = f"WORK/finished/{NAME}.pkg"
    assert good.calls("productbuild") == [
        [
            "--distribution",
            "packaging/macos/distribution.xml",
            "--package-path",
            "WORK/packages",
            "--sign",
            INSTALLER,
            "--keychain",
            "WORK/release.keychain-db",
            "--timestamp",
            package,
        ]
    ]
    submit = [
        "notarytool",
        "submit",
        package,
        "--wait",
        "--timeout",
        "30m",
        "--output-format",
        "json",
        "--key",
        "WORK/notary.p8",
        "--key-id",
        "the key id",
        "--issuer",
        "the issuer",
    ]
    requests = [call for call in good.calls("xcrun") if call[0] != "--find"]
    assert requests == [submit, ["stapler", "staple", package]]
    assert (good.tools.path / "sent").read_text() == "package"
    # The checksum of `test_new_checksums` belongs to this file, with its ticket.
    assert good.uploaded(f"{NAME}.pkg") == "package ticket"


@pytest.mark.parametrize("end", ["", "; exit 1"], ids=["status 0", "status 1"])
@pytest.mark.parametrize("status", ["Invalid", "Rejected"])
def test_apple_refuses(
    signing: Make, fails_naming: FailsNaming, status: str, end: str
) -> None:
    refused = signing()
    refused.answers(f"""echo '{{"id":"0123","status":"{status}"}}'{end}""")
    fails_naming(refused.sign(RELEASE), "the log of 0123", status)
    refused.uploads_nothing()


@pytest.mark.parametrize(
    "submit",
    [
        "exit 1",
        "true",
        "echo no JSON",
        """echo '{"id":"0123"}'""",
        """echo '{"id":"0123","status":"In Progress"}'; exit 1""",
        """echo '{"id":"0123","status":"Accepted"}'; exit 1""",
    ],
)
def test_no_answer_from_apple(signing: Make, fails_naming: FailsNaming, submit: str) -> None:
    silent = signing()
    silent.answers(submit)
    answer = silent.sign(RELEASE)
    fails_naming(answer, "Apple did not accept")
    # The owner can ask Apple for a request later with its number.
    assert ('{"id":"0123"' in answer.stderr) == ("0123" in submit)
    silent.uploads_nothing()


def test_the_signing_leaves_nothing_behind(signing: Make) -> None:
    good = signing()
    answer = good.sign(RELEASE)
    assert answer.returncode == 0, answer
    assert good.calls("security")[0][0] == "create-keychain"
    good.left_nothing()

    # The files go away, even if macOS does not delete the keychain.
    stuck = signing()
    stuck.fail("security", "delete-keychain*")
    answer = stuck.sign(RELEASE)
    assert answer.returncode == 0, answer
    stuck.left_nothing()


@pytest.mark.parametrize(
    ("tool", "call"),
    [
        ("openssl", "*"),
        ("security", "create-keychain*"),
        ("security", "set-keychain-settings*"),
        ("security", "unlock-keychain*"),
        ("security", "import*"),
        ("security", "set-key-partition-list*"),
        ("security", "'list-keychains -d user'"),
        ("security", "'list-keychains -d user -s '*"),
        ("security", "find-identity*"),
        ("codesign", "*"),
        ("pkgbuild", "*"),
        ("productbuild", "*"),
        ("xcrun", "'notarytool submit '*"),
        ("xcrun", "'stapler staple '*"),
    ],
)
def test_a_failure_leaves_nothing_behind(signing: Make, tool: str, call: str) -> None:
    broken = signing()
    broken.fail(tool, call)
    assert broken.sign(RELEASE).returncode != 0
    broken.left_nothing()
    broken.uploads_nothing()


def test_a_cancelled_run_leaves_nothing_behind(signing: Make) -> None:
    """GitHub stops the script while it waits for Apple. The request ends only by a signal."""
    cancelled = signing()
    cancelled.answers("mkfifo no-end; kill -TERM $PPID; exec cat no-end")
    assert cancelled.sign(RELEASE).returncode != 0
    cancelled.left_nothing()
    cancelled.uploads_nothing()


@pytest.mark.parametrize("env", [RELEASE, DRY_RUN], ids=["release", "dry run"])
def test_new_checksums(signing: Make, env: dict[str, str]) -> None:
    good = signing()
    answer = good.sign(env)
    assert answer.returncode == 0, answer
    files = [f"{NAME}.tar.gz", f"{NAME}.pkg"]
    script = f"shasum -a 256 -c {files[0]}.sha256 {files[1]}.sha256 && tar -xzf {files[0]}"
    check = good.tools.run(script, directory="target/upload")
    assert check.stdout.splitlines() == [f"{file}: OK" for file in files]
    content = good.tools.path / "target/upload" / NAME
    assert {file.name: file.read_text() for file in content.iterdir()} == {
        **{file: file for file in TEXTS},
        "mu": "mu signed",
    }

    artifacts = json.loads(good.uploaded(MANIFEST))["artifacts"]
    for file in files:
        checksum = artifacts[file]["checksums"]["sha256"]
        assert good.uploaded(f"{file}.sha256") == f"{checksum} *{file}\n"
    assert artifacts["other"] == {"name": "other"}
    assert good.uploaded(f"{NAME}.cdx.json") == "the SBOM"


@pytest.mark.parametrize(
    ("held", "missing"), [(".tar.gz", ".pkg"), (".pkg", ".tar.gz")]
)
def test_a_manifest_with_no_checksum(
    signing: Make, fails_naming: FailsNaming, held: str, missing: str
) -> None:
    short = signing()
    short.manifest(f"{NAME}{held}")
    fails_naming(short.sign(DRY_RUN), "no checksum", f"{NAME}{missing}")
    short.uploads_nothing()
