#!/usr/bin/env python3
"""Makes the pictures of the site again. The task `docs:pictures` of `mise.toml` runs it.

For each entry of the list `RECORDINGS`, it starts the made-up game `game.py` and a
`mu server` of its own, and then VHS runs the tape of the entry from `tapes/`. It writes the
recordings and their poster pictures to `public/recordings/` of the docs directory, and the
stills to `src/assets/pictures/`.

No program of a run gets the environment of the caller. The game, the server, VHS and the
shell of the tape each get a short list of variables, with a temporary home. The shell of the
tape has no `mu` on its path. It has the function `mu` of `setup.sh`, which runs the built `mu`
with the socket of the run. So a run does not reach the server or the configuration of the
person who runs it. A tape must type `mu` as a plain command, because a child shell does not
have the function.

After a tape, it checks that the shell loaded `setup.sh`, that each game got a connection and
that no `mu` of the tape ended with an error. It copies nothing before each check passed.

It needs `vhs` and `ffmpeg` on the path.
"""

import argparse
import json
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent

# The largest size of one recording file, in bytes.
SIZE_LIMIT = 1_500_000

# Each recording: its tape, the still that is its poster picture, and the stills of the tape.
RECORDINGS = [
    {
        "tape": "stay-connected",
        "poster": "panes.png",
        "stills": ["panes.png", "quit-hint.png", "back.png", "search.png"],
    },
]

GAMES = ["harbor", "ridge"]
CHARACTERS = {"harbor": "aria", "ridge": "bryn"}

# The path and the terminal that a program of a run gets.
CLEAN_PATH = "/usr/bin:/bin"
TERM = "xterm-256color"

# The tools that a run needs on the path of the caller, each with a hint on how to get it.
TOOLS = {
    "vhs": "The task installs it. Run: mise run docs:pictures",
    "ffmpeg": "Install it, for example with: brew install ffmpeg",
}

# What the runner puts before the lines of a tape, after the outputs and before the colors.
SETTINGS = [
    "Set Shell bash",
    "Set FontSize 18",
    "Set Width 1400",
    "Set Height 760",
    "Set Padding 14",
    "Set TypingSpeed 55ms",
]

# The terminal colors of a tape, each as a token of the dark brand palette. Magenta is not
# here: it is the second color of the brand, which is no token.
THEME_TOKENS = {
    "black": "black",
    "red": "red",
    "green": "green",
    "yellow": "accent",
    "blue": "blue",
    "cyan": "blue-high",
    "white": "gray-2",
    "brightBlack": "gray-4",
    "brightRed": "red-high",
    "brightGreen": "green-high",
    "brightYellow": "accent-high",
    "brightBlue": "blue-high",
    "brightMagenta": "purple-high",
    "brightCyan": "blue-high",
    "brightWhite": "white",
    "background": "black",
    "foreground": "gray-1",
    "selection": "gray-5",
    "cursor": "accent",
}


class Failure(Exception):
    """An error that ends the run with a message."""


def brand_theme():
    """The VHS theme and the prompt color, from the dark palette of the brand."""
    with open(REPO / "docs/brand/src/palette.json", encoding="utf-8") as file:
        dark = json.load(file)["dark"]
    tokens = dark["tokens"]
    theme = {name: tokens[token] for name, token in THEME_TOKENS.items()}
    theme["name"] = "mu-portal"
    theme["magenta"] = dark["second"]
    accent = tokens["accent"].lstrip("#")
    prompt = ";".join(str(int(accent[at : at + 2], 16)) for at in (0, 2, 4))
    return theme, prompt


def mu_environment(home):
    """What each `mu` of a run gets in place of the environment of the caller."""
    return {
        "HOME": str(home),
        "PATH": CLEAN_PATH,
        "TERM": TERM,
        "COLORTERM": "truecolor",
        # The server keeps its secrets in memory, and not in the Keychain of the caller.
        "MU_KEYCHAIN": "memory",
        # No tape of the list pairs a device, so the server opens no socket to the outside.
        "MU_IROH_SOCKETS": "loopback",
        # A server stops when this program ends, also a server that a client starts.
        "MU_STOP_WITH_PID": str(os.getpid()),
    }


def tool_program(tool):
    """The program file of a tool. A shim is refused, because it needs the caller's environment."""
    found = shutil.which(tool)
    if found is None:
        raise Failure(tool + " is not on the path. " + TOOLS[tool])
    program = os.path.realpath(found)
    if os.path.basename(program) != tool:
        raise Failure(found + " is a shim, and not the program " + tool + ". " + TOOLS[tool])
    return program


def tail(log):
    """The end of a log file."""
    return Path(log).read_text(encoding="utf-8", errors="replace")[-2000:]


def wait_for(what, done, seconds, process, log):
    """Waits until `done()` gives a value, and returns it."""
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        value = done()
        if value:
            return value
        if process.poll() is not None:
            raise Failure(what + " ended before it was ready:\n" + tail(log))
        time.sleep(0.05)
    raise Failure(what + " was not ready after " + str(seconds) + " seconds:\n" + tail(log))


def stop(process):
    """Ends a program that this run started."""
    if process is None or process.poll() is not None:
        return
    process.terminate()
    try:
        process.wait(timeout=5)
    except subprocess.TimeoutExpired:
        process.kill()
        process.wait()


def shell_quoted(word):
    return "'" + str(word).replace("'", "'\\''") + "'"


def write_configuration(config, ports):
    """The configuration of the server: two games, one character in each, and the layout."""
    for game, port in zip(GAMES, ports):
        (config / "games").mkdir(parents=True, exist_ok=True)
        (config / "games" / (game + ".toml")).write_text(
            'extends = "tinymux"\nhost = "127.0.0.1"\nport = ' + port + "\nautoconnect = true\n",
            encoding="utf-8",
        )
        character = config / "characters" / game / (CHARACTERS[game] + ".toml")
        character.parent.mkdir(parents=True, exist_ok=True)
        character.write_text("", encoding="utf-8")
    layouts = config / "clients" / "layouts"
    layouts.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(HERE / "layout.toml", layouts / "evening.toml")
    (config / "clients" / "global.toml").write_text('layout = "evening"\n', encoding="utf-8")


def setup_script(mu, environment, socket, runs_file, go_file, prompt):
    """The file that the shell of a tape loads before the first line of the tape.

    It defines `mu`, which runs the built `mu` with the environment of the run and the socket
    of the run, and writes the start and the exit status of each run to `runs_file`. The
    function puts `--server` after the arguments, so a tape can run only a command of `mu`
    that takes `--server`. The last line of the file starts the scene of the game.
    """
    variables = " ".join(name + "=" + shell_quoted(value) for name, value in environment.items())
    runs = shell_quoted(runs_file)
    return (
        "mu() {\n"
        + "  echo start >> "
        + runs
        + "\n  env -i "
        + variables
        + " "
        + shell_quoted(mu)
        + ' "$@" --server '
        + shell_quoted("unix://" + str(socket))
        + '\n  echo "$?" >> '
        + runs
        + "\n}\n"
        + "PS1='\\[\\e[38;2;"
        + prompt
        + "m\\]$\\[\\e[0m\\] '\n"
        + "clear\n"
        + ": > "
        + shell_quoted(go_file)
        + "\n"
    )


def check_tape(name, go_file, runs_file, game_log):
    """Fails if the tape did not run the `mu` of the run against a connected game."""
    if not go_file.exists():
        raise Failure(name + ": the shell of the tape did not load setup.sh")
    runs = runs_file.read_text(encoding="utf-8").split() if runs_file.exists() else []
    if "start" not in runs:
        raise Failure(name + ": the tape ran no mu")
    failed = [status for status in runs if status not in ("start", "0")]
    if failed:
        raise Failure(name + ": a mu of the tape ended with the status " + failed[0])
    connected = Path(game_log).read_text(encoding="utf-8", errors="replace").splitlines()
    for game in GAMES:
        if "connected " + game not in connected:
            raise Failure(name + ": the server did not connect to the game " + game)


def run_tape(recording, mu, programs, work, theme, prompt):
    """Runs one tape, and returns the directory with its outputs."""
    name = recording["tape"]
    home = work / "home"
    config = home / ".config" / "mu"
    run = work / "run"
    out = work / "out"
    tools = work / "bin"
    for directory in (config, run, out, tools):
        directory.mkdir(parents=True)
    # The server refuses a socket directory that the group or others can reach.
    run.chmod(0o700)
    go_file = run / "go"
    runs_file = run / "mu-runs"
    socket = run / "s.sock"
    environment = mu_environment(home)
    # VHS and the shell of the tape find these tools and the system programs, and no `mu`.
    for tool, program in programs.items():
        (tools / tool).symlink_to(program)
    tape_environment = {"HOME": str(home), "PATH": str(tools) + ":" + CLEAN_PATH, "TERM": TERM}

    game = server = None
    game_log = open(work / "game.log", "w", encoding="utf-8")
    server_log = open(work / "server.log", "w", encoding="utf-8")
    try:
        game = subprocess.Popen(
            [sys.executable, str(HERE / "game.py"), str(HERE / "scenes.json"), str(go_file)]
            + GAMES,
            env={"PATH": CLEAN_PATH},
            stdin=subprocess.DEVNULL,
            stdout=game_log,
            stderr=subprocess.STDOUT,
        )

        def ready():
            lines = Path(game_log.name).read_text(encoding="utf-8").splitlines(keepends=True)
            found = [line for line in lines if line.startswith("ready ") and line.endswith("\n")]
            return found[0].split()[1:] if found else None

        ports = wait_for("the made-up game", ready, 15, game, game_log.name)
        write_configuration(config, ports)

        server = subprocess.Popen(
            [
                str(mu),
                "server",
                "--socket",
                str(socket),
                "--config",
                str(config),
                "--journal-file",
                str(run / "journal.db"),
            ],
            env=environment,
            cwd=str(work),
            stdin=subprocess.DEVNULL,
            stdout=server_log,
            stderr=subprocess.STDOUT,
        )
        wait_for("mu server", socket.exists, 30, server, server_log.name)

        (out / "setup.sh").write_text(
            setup_script(mu, environment, socket, runs_file, go_file, prompt), encoding="utf-8"
        )
        body = (HERE / "tapes" / (name + ".tape")).read_text(encoding="utf-8")
        head = (
            ["Output " + name + ".webm", "Output " + name + ".mp4"]
            + SETTINGS
            + ["Set Theme " + json.dumps(theme)]
            + ["Hide", 'Type "source ./setup.sh" Enter', "Sleep 1500ms", "Show"]
        )
        (out / "run.tape").write_text("\n".join(head) + "\n" + body, encoding="utf-8")

        result = subprocess.run(
            [str(tools / "vhs"), "run.tape"],
            cwd=str(out),
            env=tape_environment,
            stdin=subprocess.DEVNULL,
        )
        if result.returncode != 0:
            raise Failure(name + ": vhs ended with the status " + str(result.returncode))
        for process, what, log in (
            (server, "mu server", server_log.name),
            (game, "the made-up game", game_log.name),
        ):
            if process.poll() is not None:
                raise Failure(name + ": " + what + " ended during the tape:\n" + tail(log))
        check_tape(name, go_file, runs_file, game_log.name)
    finally:
        stop(server)
        stop(game)
        game_log.close()
        server_log.close()
    return out


def publish(recording, out, docs):
    """Checks the outputs of one tape, and then copies them into the documentation."""
    name = recording["tape"]
    videos = [name + ".webm", name + ".mp4"]
    for file in videos + [recording["poster"]] + recording["stills"]:
        if not (out / file).is_file() or (out / file).stat().st_size == 0:
            raise Failure(name + ": the tape did not write " + file)
    for file in videos:
        size = (out / file).stat().st_size
        if size > SIZE_LIMIT:
            raise Failure(
                file + " has " + str(size) + " bytes, and the limit is " + str(SIZE_LIMIT)
            )
    recordings = docs / "public" / "recordings"
    stills = docs / "src" / "assets" / "pictures"
    recordings.mkdir(parents=True, exist_ok=True)
    stills.mkdir(parents=True, exist_ok=True)
    for file in videos:
        shutil.copyfile(out / file, recordings / file)
    shutil.copyfile(out / recording["poster"], recordings / (name + ".png"))
    for file in recording["stills"]:
        shutil.copyfile(out / file, stills / file)


def ended_by_signal(number, _frame):
    """Ends the run as an error does, so that it stops the programs that it started."""
    sys.exit(128 + number)


def main():
    parser = argparse.ArgumentParser(description="Make the pictures of the site again.")
    parser.add_argument("--mu", type=Path, default=REPO / "target/local/mu", help="the mu to show")
    parser.add_argument("--out", type=Path, default=REPO / "docs", help="the docs directory")
    parser.add_argument("--keep", action="store_true", help="keep the files of the run")
    args = parser.parse_args()
    signal.signal(signal.SIGTERM, ended_by_signal)
    signal.signal(signal.SIGHUP, ended_by_signal)

    work_root = None
    done = False
    try:
        mu = args.mu.resolve()
        if not mu.is_file():
            raise Failure(str(mu) + " does not exist. Run: mise run build")
        programs = {tool: tool_program(tool) for tool in TOOLS}
        theme, prompt = brand_theme()
        # A short path, because the path of a Unix socket has a small limit.
        work_root = Path(tempfile.mkdtemp(prefix="mu-pictures-", dir="/tmp"))
        for recording in RECORDINGS:
            work = work_root / recording["tape"]
            out = run_tape(recording, mu, programs, work, theme, prompt)
            publish(recording, out, args.out.resolve())
            print("made " + recording["tape"], flush=True)
        done = True
    except Failure as failure:
        print("docs:pictures: " + str(failure), file=sys.stderr)
        return 1
    finally:
        if work_root is not None:
            if done and not args.keep:
                shutil.rmtree(work_root)
            else:
                print("docs:pictures: the files of the run are in " + str(work_root), file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
