"""Tests of make.py, with stand-ins for `mu`, `vhs` and `ffmpeg`.

They run the command of the task `docs:pictures`, so the runner, its made-up game and its relay
run for real. No test builds `mu` or records a picture.
"""

import json
import os
import shlex
import shutil
import subprocess
import sys
import tomllib
from dataclasses import dataclass
from pathlib import Path

import pytest

REPO = Path(__file__).resolve().parents[2]

# The link that the stand-in `mu pair` shows.
LINK = "mu://pair/1/made-up"

# The start of each stand-in. `record` adds a line to the file of the runs of its program.
HEAD = """#!{python}
import json, os, re, signal, socket, sys, tomllib
from pathlib import Path

args = sys.argv[1:]

def record(**more):
    run = {{"args": args, "env": dict(os.environ), **more}}
    with open({runs!r}, "a") as file:
        file.write(json.dumps(run) + "\\n")

"""

# As `mu server`, it reads the first line of each game of its configuration. Then it makes the
# file of its socket, and waits until the runner stops it.
MU = f"""
verb = args[0] if args else ""
if verb == "server":
    config = Path(args[args.index("--config") + 1])
    record(settings=tomllib.loads((config / "server.toml").read_text()))
    games = [tomllib.loads(game.read_text()) for game in config.glob("games/*.toml")]
    connections = [socket.create_connection((game["host"], game["port"])) for game in games]
    for connection in connections:
        connection.makefile("rb").readline()
    Path(args[args.index("--socket") + 1]).touch()
    signal.pause()
elif verb == "join":
    print("paste the link", flush=True)
    record(link=input())
else:
    record()
    if verb == "pair":
        print("{LINK}")
"""

# A `mu` whose `join` asks for the link and then ends with an error.
MU_WITH_A_FAILED_JOIN = MU.replace("record(link=input())", "sys.exit(3)")

# It writes each file that the tape names. Then a bash runs each line that the tape types to load
# a file or to start `mu`, as the shell of a tape does.
VHS = """
record()
tape = Path(args[0]).read_text()
for file in re.findall(r"^(?:Output|Screenshot) (.+)$", tape, re.M):
    Path(file).write_text("picture")
typed = re.findall(r'^Type "((?:source |mu)[^"]*)"', tape, re.M)
os.execvp("bash", ["bash", "-c", "\\n".join(typed)])
"""

FFMPEG = """
record()
Path(args[-1]).write_text("joined")
"""

# The Python of a stand-in, or the system under it, can add these variables or change them. So no
# test can tell if the runner passed one of them.
ADDED = {"LC_CTYPE", "__CF_USER_TEXT_ENCODING"}

# The seconds that the task gets. It needs a few.
LIMIT = 60


@dataclass(frozen=True)
class Run:
    """One run of a stand-in."""

    args: list[str]
    env: dict[str, str]
    # The line that a `mu join` read.
    link: str | None = None
    # The `server.toml` that a `mu server` got.
    settings: dict[str, object] | None = None

    @property
    def verb(self) -> str:
        return self.args[0] if self.args else ""

    @property
    def home(self) -> Path:
        return Path(self.env["HOME"])

    @property
    def recording(self) -> Path:
        """The directory of the recording, which holds each home directory of it."""
        return self.home.parent

    @property
    def names(self) -> set[str]:
        """The names of the variables that the run got from the runner."""
        return self.env.keys() - ADDED

    def flag(self, name: str) -> str:
        """The value after the flag `name`."""
        return self.args[self.args.index(name) + 1]


class Task:
    """The task `docs:pictures` in a directory with the stand-ins, after its end.

    The caller of the task has a home directory and variables that name places in it.
    """

    def __init__(self, directory: Path, mu: str = MU) -> None:
        self.directory = directory
        self.docs = directory / "docs"
        self.caller = directory / "caller"
        tools = directory / "bin"
        for each in (self.caller, tools):
            each.mkdir()
        # The stand-in `mu` is not on the path, as the built `mu` is not.
        for program, body in [
            (directory / "mu", mu),
            (tools / "vhs", VHS),
            (tools / "ffmpeg", FFMPEG),
        ]:
            runs = str(self.runs_file(program.name))
            program.write_text(HEAD.format(python=sys.executable, runs=runs) + body)
            program.chmod(0o755)

        mise = tomllib.loads((REPO / "mise.toml").read_text())
        command = shlex.split(mise["tasks"]["docs:pictures"]["run"])
        python = Path(sys.executable).parent
        self.result = subprocess.run(
            [*command, "--mu", directory / "mu", "--out", self.docs],
            cwd=REPO,
            env={
                "PATH": f"{tools}:{python}:/usr/bin:/bin",
                "HOME": str(self.caller),
                "MU_SOCKET": f"{self.caller}/server.sock",
                "MU_SERVER": f"unix://{self.caller}/server.sock",
                "MU_CONFIG": f"{self.caller}/config",
                "MU_JOURNAL_FILE": f"{self.caller}/journal.db",
                "XDG_CONFIG_HOME": f"{self.caller}/xdg-config",
                "XDG_DATA_HOME": f"{self.caller}/xdg-data",
                "XDG_RUNTIME_DIR": f"{self.caller}/xdg-runtime",
            },
            capture_output=True,
            text=True,
            timeout=LIMIT,
        )

    def runs_file(self, program: str) -> Path:
        return self.directory / f"{program}-runs.jsonl"

    def runs(self, program: str) -> list[Run]:
        """The runs of a stand-in. The test fails if it did not run."""
        lines = self.runs_file(program).read_text().splitlines()
        return [Run(**json.loads(line)) for line in lines]


@pytest.fixture(scope="module")
def task(tmp_path_factory: pytest.TempPathFactory) -> Task:
    """One good run of the task, for each test that only reads what it did."""
    task = Task(tmp_path_factory.mktemp("task"))
    assert task.result.returncode == 0, task.result.stderr
    return task


@pytest.fixture(scope="module")
def servers(task: Task) -> dict[Path, Run]:
    """The one `mu server` of each recording."""
    runs = [run for run in task.runs("mu") if run.verb == "server"]
    servers = {run.recording: run for run in runs}
    assert len(servers) == len(runs)
    return servers


def test_each_mu_gets_only_the_variables_of_the_runner(task: Task) -> None:
    for run in task.runs("mu"):
        assert run.names == {
            "COLORTERM",
            "HOME",
            "MU_IROH_SOCKETS",
            "MU_KEYCHAIN",
            "MU_STOP_WITH_PID",
            "PATH",
            "TERM",
            "XDG_RUNTIME_DIR",
        }
        assert not run.home.is_relative_to(task.directory)
        assert run.env["PATH"] == "/usr/bin:/bin"
        assert run.env["MU_KEYCHAIN"] == "memory"
        assert run.env["MU_IROH_SOCKETS"] == "loopback"
        assert Path(run.env["XDG_RUNTIME_DIR"]).is_relative_to(run.home)


def test_each_server_has_its_own_files_and_no_relay(servers: dict[Path, Run]) -> None:
    assert servers
    for recording, server in servers.items():
        assert Path(server.flag("--config")).is_relative_to(server.home)
        assert Path(server.flag("--socket")).is_relative_to(recording)
        assert Path(server.flag("--journal-file")).is_relative_to(recording)
        assert server.settings == {"iroh": {"relays": []}}


def test_each_mu_uses_the_files_of_its_own_machine(task: Task, servers: dict[Path, Run]) -> None:
    verbs = set()
    for run in task.runs("mu"):
        if run.verb == "server":
            continue
        server = servers[run.recording]
        if "--server" in run.args:
            assert run.flag("--server") == f"unix://{server.flag('--socket')}"
            assert run.home == server.home
            verbs.add(("host", run.verb))
        else:
            assert run.home != server.home
            verbs.add(("device", run.verb))
    assert verbs >= {("host", "client"), ("host", "pair"), ("device", "join"), ("device", "")}


def test_each_pairing_names_its_machine(task: Task) -> None:
    names = {"pair": "desk", "join": "laptop"}
    runs = [run for run in task.runs("mu") if run.verb in names]
    assert {run.verb for run in runs} == set(names)
    for run in runs:
        assert "--device" in run.args, run.args
        assert run.flag("--device") == names[run.verb]


def test_each_join_gets_the_link_of_the_host(task: Task) -> None:
    links = [run.link for run in task.runs("mu") if run.verb == "join"]
    assert links
    assert set(links) == {LINK}


@pytest.mark.parametrize("tool", ["vhs", "ffmpeg"])
def test_each_tool_gets_only_the_variables_of_the_runner(task: Task, tool: str) -> None:
    for run in task.runs(tool):
        assert run.names == {"HOME", "PATH", "TERM"}
        assert not run.home.is_relative_to(task.directory)
        assert run.env["PATH"] == f"{run.recording}/bin:/usr/bin:/bin"


def test_each_join_of_two_files_has_the_host_on_the_left(task: Task) -> None:
    for run in task.runs("ffmpeg"):
        inputs = [Path(file) for flag, file in zip(run.args, run.args[1:]) if flag == "-i"]
        assert [file.parent.name for file in inputs] == ["host", "device"]


def test_no_program_writes_to_a_place_of_the_caller(task: Task) -> None:
    assert os.listdir(task.caller) == []


@pytest.mark.parametrize(
    "file",
    [
        "public/recordings/stay-connected.webm",
        "public/recordings/pairing.mp4",
        "src/assets/pictures/panes.png",
        "src/assets/pictures/devices.png",
    ],
)
def test_the_docs_get_the_files(task: Task, file: str) -> None:
    assert (task.docs / file).is_file()


def test_no_file_is_copied_after_a_mu_of_the_device_failed(tmp_path: Path) -> None:
    assert MU_WITH_A_FAILED_JOIN != MU
    task = Task(tmp_path, mu=MU_WITH_A_FAILED_JOIN)
    errors = task.result.stderr
    assert task.result.returncode == 1, errors
    assert "pairing: a mu of the device ended with the status 3" in errors
    # The two recordings before this one passed their checks, and the task copied none of them.
    assert not task.docs.exists()
    # After an error, the task keeps the files of the run and names their directory.
    said = "docs:pictures: the files of the run are in "
    [kept] = [Path(line.removeprefix(said)) for line in errors.splitlines() if line.startswith(said)]
    assert (kept / "pairing/run/mu-runs-device").is_file()
    shutil.rmtree(kept)
