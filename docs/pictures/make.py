#!/usr/bin/env python3
"""Makes the pictures of the site again. The task `docs:pictures` of `mise.toml` runs it.

For each entry of the list `RECORDINGS`, it starts the made-up game `game.py` and a
`mu server` of its own, and then VHS runs the tape of the entry from `tapes/`. It writes the
recordings and their poster pictures to `public/recordings/` of the docs directory, and the
stills to `src/assets/pictures/`.

A recording of two machines has two tapes, `<name>-host.tape` and `<name>-device.tape`, and
two home directories. The two tapes run at the same time. ffmpeg then joins the two videos,
and each pair of stills, side by side. Both machines are this machine. The server of a run
uses no relay, and the device reaches it through a socket of 127.0.0.1.

No program of a run gets the environment of the caller. The game, the server, VHS, ffmpeg and
the shell of a tape each get a short list of variables, and each of them but the game gets a
temporary home. The shell of a tape has no `mu` on its path. It has the function `mu` of
`setup.sh`, which runs the built `mu` with the environment of its machine, and on the host
with the socket of the run. So a run does not reach the server or the configuration of the
person who runs it. A tape must type `mu` as a plain command, because a child shell does not
have the function.

After the tapes of a recording, it checks that each shell loaded `setup.sh`, that each game
got a connection and that no `mu` of a tape ended with an error. It copies no file before
each recording passed each check.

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
# With `machines`, the recording has one tape for each machine. With `paired`, the device is
# paired with the server before the tapes start, so `paired` needs `machines`.
RECORDINGS = [
    {
        "tape": "stay-connected",
        "poster": "panes.png",
        "stills": ["panes.png", "quit-hint.png", "back.png", "search.png"],
    },
    {
        "tape": "panes",
        "poster": "arrange.png",
        "stills": ["arrange.png", "arranged.png"],
    },
    {
        "tape": "pairing",
        "machines": True,
        "poster": "pairing-code.png",
        "stills": ["pairing-code.png", "paired.png"],
    },
    {
        "tape": "devices",
        "machines": True,
        "paired": True,
        "poster": "devices.png",
        "stills": ["devices.png"],
    },
]

# The two machines of a recording, from left to right, each with its name. The name is the
# device name of the machine, and the prompt of its tape shows it. `mu pair` and `mu join` get it
# with `--device`, so that no picture shows the host name of the caller.
MACHINES = {"host": "desk", "device": "laptop"}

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

# The same for one machine of two. The joined recording is two times as wide.
MACHINE_SETTINGS = [
    "Set Shell bash",
    "Set FontSize 15",
    "Set Width 960",
    "Set Height 840",
    "Set Padding 14",
    "Set TypingSpeed 55ms",
]

# The seconds that the tapes of a recording get to end, and that one join by ffmpeg gets.
TAPE_WAIT = 300

# The verb of each machine that runs through `relay.py`, and the mode of the relay.
RELAYED = {"host": ("pair", "save"), "device": ("join", "paste")}

# The ffmpeg options for each file of a joined recording.
VIDEO_CODECS = {
    ".mp4": ["-c:v", "libx264", "-pix_fmt", "yuv420p", "-crf", "22", "-movflags", "+faststart"],
    ".webm": ["-c:v", "libvpx-vp9", "-pix_fmt", "yuv420p", "-crf", "32", "-b:v", "0"],
}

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
        # The socket of iroh is at 127.0.0.1 only, so no firewall asks about the built `mu`.
        "MU_IROH_SOCKETS": "loopback",
        # A `mu` that names no server and joined none looks for its socket here, and not in a
        # directory of the caller.
        "XDG_RUNTIME_DIR": str(home / "runtime"),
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
        # A program can do its work and end between two looks, so the look at the program
        # comes first.
        ended = process.poll() is not None
        value = done()
        if value:
            return value
        if ended:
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


def write_configuration(config, ports, panes):
    """The configuration of the server: no relay, two games and one character in each. With
    `panes`, it also holds the layout with a pane for the channels and a pane for the pages."""
    for game, port in zip(GAMES, ports):
        (config / "games").mkdir(parents=True, exist_ok=True)
        (config / "games" / (game + ".toml")).write_text(
            'extends = "tinymux"\nhost = "127.0.0.1"\nport = ' + port + "\nautoconnect = true\n",
            encoding="utf-8",
        )
        character = config / "characters" / game / (CHARACTERS[game] + ".toml")
        character.parent.mkdir(parents=True, exist_ok=True)
        character.write_text("", encoding="utf-8")
    # With no relay, the server contacts no machine outside, and a link of `mu pair` holds an
    # address of this machine.
    (config / "server.toml").write_text("[iroh]\nrelays = []\n", encoding="utf-8")
    if not panes:
        return
    layouts = config / "clients" / "layouts"
    layouts.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(HERE / "layout.toml", layouts / "evening.toml")
    (config / "clients" / "global.toml").write_text('layout = "evening"\n', encoding="utf-8")


def setup_script(machine, machines, mu, environment, socket, run, prompt):
    """The file that the shell of a tape loads before the first line of the tape.

    It defines `mu`, which runs the built `mu` with the environment of the machine, and writes
    the start and the exit status of each run to a file of `run`. On the host, the function
    puts `--server` with the socket of the run after the arguments, so a tape of the host can
    run only a command of `mu` that takes `--server`. With two machines, `mu pair` of the host
    and `mu join` of the device run through `relay.py`, which carries the link, and each gets
    the name of its machine. The prompt names the machine too. The relay runs only if the verb is the first word after `mu`.
    With two machines, the file also waits until the shell of the other machine defined its
    `mu`. Its last line starts the scene of the game.
    """
    variables = " ".join(name + "=" + shell_quoted(value) for name, value in environment.items())
    program = "env -i " + variables + " "
    call = shell_quoted(mu) + ' "$@"'
    if machine == "host":
        call += " --server " + shell_quoted("unix://" + str(socket))
    runs = shell_quoted(run / ("mu-runs-" + machine))
    lines = ["mu() {", "  echo start >> " + runs]
    if len(machines) > 1:
        verb, mode = RELAYED[machine]
        named = " --device " + shell_quoted(MACHINES[machine])
        relay = " ".join(
            shell_quoted(word) for word in (sys.executable, HERE / "relay.py", mode, run / "link")
        )
        lines += [
            '  case "$1" in',
            # The Python of the relay adds variables of its own, so `env -i` comes after it.
            "    " + verb + ") " + relay + " " + program + call + named + " ;;",
            "    *) " + program + call + " ;;",
            "  esac",
        ]
    else:
        lines += ["  " + program + call]
    lines += ['  echo "$?" >> ' + runs, "}"]
    label = MACHINES[machine] + " " if len(machines) > 1 else ""
    lines += ["PS1='\\[\\e[38;2;" + prompt + "m\\]" + label + "$\\[\\e[0m\\] '"]
    lines += [": > " + shell_quoted(run / ("ready-" + machine))]
    for other in machines:
        if other != machine:
            ready = shell_quoted(run / ("ready-" + other))
            lines += ["until [ -e " + ready + " ]; do sleep 0.05; done"]
    lines += ["clear", ": > " + shell_quoted(run / "go")]
    return "\n".join(lines) + "\n"


def tape_head(name, machine, machines, theme):
    """The lines that the runner puts before the lines of a tape."""
    if len(machines) > 1:
        # The recording of a machine starts when its prompt shows. `setup.sh` holds the
        # prompt back until the shell of the other machine loaded its file.
        prompt = "/" + MACHINES[machine] + " \\$/"
        outputs = ["Output tape.mp4"]
        settings = MACHINE_SETTINGS
        loaded = ["Wait+Screen@60s " + prompt]
    else:
        outputs = ["Output " + name + ".webm", "Output " + name + ".mp4"]
        settings = SETTINGS
        loaded = ["Sleep 1500ms"]
    head = outputs + settings + ["Set Theme " + json.dumps(theme)]
    head += ["Hide", 'Type "source ./setup.sh" Enter'] + loaded + ["Show"]
    return "\n".join(head) + "\n"


def pair(name, mu, environments, socket, work):
    """Pairs the device with the server before the tapes, with `mu pair` and `mu join`."""
    shown = work / "pair.out"
    host = None
    with open(work / "pair.log", "w", encoding="utf-8") as log, open(shown, "wb") as link_out:
        try:
            host = subprocess.Popen(
                [str(mu), "pair", "--server", "unix://" + str(socket)]
                + ["--device", MACHINES["host"]],
                env=environments["host"],
                stdin=subprocess.PIPE,
                stdout=link_out,
                stderr=log,
            )
            # The yes to the question about the code. Both sides are this run.
            try:
                host.stdin.write(b"y\n")
                host.stdin.flush()
            except BrokenPipeError:
                # `mu pair` ended. The wait for the link says so, with the log.
                pass

            def link():
                lines = shown.read_text(encoding="utf-8").splitlines(keepends=True)
                found = [line for line in lines if line.startswith("mu://") and line.endswith("\n")]
                return found[0] if found else None

            found = wait_for("mu pair", link, 60, host, log.name)
            joined = subprocess.run(
                [str(mu), "join", "--device", MACHINES["device"]],
                env=environments["device"],
                input=found.encode(),
                stdout=log,
                stderr=subprocess.STDOUT,
                timeout=60,
            )
            if joined.returncode != 0 or host.wait(timeout=60) != 0:
                raise Failure(name + ": the device did not pair:\n" + tail(log.name))
        except subprocess.TimeoutExpired as late:
            what = "mu " + late.cmd[1]
            raise Failure(name + ": " + what + " did not end:\n" + tail(log.name)) from None
        finally:
            stop(host)


def check_tape(name, machines, run, game_log):
    """Fails if a shell did not load `setup.sh`, if a tape ran no `mu` of the run, if a `mu`
    ended with an error, or if a game got no connection."""
    if not (run / "go").exists():
        raise Failure(name + ": the shell of the tape did not load setup.sh")
    for machine in machines:
        runs_file = run / ("mu-runs-" + machine)
        runs = runs_file.read_text(encoding="utf-8").split() if runs_file.exists() else []
        if "start" not in runs:
            raise Failure(name + ": the tape of the " + machine + " ran no mu")
        failed = [status for status in runs if status not in ("start", "0")]
        if failed:
            raise Failure(
                name + ": a mu of the " + machine + " ended with the status " + failed[0]
            )
    connected = Path(game_log).read_text(encoding="utf-8", errors="replace").splitlines()
    for game in GAMES:
        if "connected " + game not in connected:
            raise Failure(name + ": the server did not connect to the game " + game)


def side_by_side(name, files, target, codec, ffmpeg, environment):
    """Joins two videos or two pictures into one, the first on the left."""
    inputs = []
    for file in files:
        if not file.is_file() or file.stat().st_size == 0:
            machine = file.parent.name
            raise Failure(name + ": the tape of the " + machine + " did not write " + file.name)
        inputs += ["-i", str(file)]
    try:
        result = subprocess.run(
            [str(ffmpeg), "-y", "-loglevel", "error"]
            + inputs
            + ["-filter_complex", "hstack=inputs=" + str(len(files))]
            + codec
            + [str(target)],
            env=environment,
            stdin=subprocess.DEVNULL,
            timeout=TAPE_WAIT,
        )
    except subprocess.TimeoutExpired:
        raise Failure(name + ": ffmpeg did not end the join of " + target.name) from None
    if result.returncode != 0:
        raise Failure(name + ": ffmpeg did not join " + target.name)


def join_machines(recording, folders, out, ffmpeg, environment):
    """Makes the recording and the stills of two machines from the outputs of their tapes."""
    name = recording["tape"]
    videos = [folder / "tape.mp4" for folder in folders.values()]
    for suffix, codec in VIDEO_CODECS.items():
        side_by_side(name, videos, out / (name + suffix), codec, ffmpeg, environment)
    for still in sorted(set(recording["stills"] + [recording["poster"]])):
        files = [folder / still for folder in folders.values()]
        side_by_side(name, files, out / still, [], ffmpeg, environment)


def run_tape(recording, mu, programs, work, theme, prompt):
    """Runs the tape of one recording, or its two tapes, and returns the folder of the outputs."""
    name = recording["tape"]
    machines = list(MACHINES) if recording.get("machines") else ["host"]
    homes = {machine: work / machine for machine in machines}
    config = homes["host"] / ".config" / "mu"
    run = work / "run"
    out = work / "out"
    tools = work / "bin"
    for directory in (config, run, out, tools, *homes.values()):
        directory.mkdir(parents=True, exist_ok=True)
    # The server refuses a socket directory that the group or others can reach.
    run.chmod(0o700)
    socket = run / "s.sock"
    environments = {machine: mu_environment(homes[machine]) for machine in machines}
    # VHS and the shell of a tape find these tools and the system programs, and no `mu`.
    for tool, program in programs.items():
        (tools / tool).symlink_to(program)
    tape_environments = {
        machine: {"HOME": str(homes[machine]), "PATH": str(tools) + ":" + CLEAN_PATH, "TERM": TERM}
        for machine in machines
    }

    game = server = None
    tapes = {}
    game_log = open(work / "game.log", "w", encoding="utf-8")
    server_log = open(work / "server.log", "w", encoding="utf-8")
    try:
        game = subprocess.Popen(
            [sys.executable, str(HERE / "game.py"), str(HERE / "scenes.json"), str(run / "go")]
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
        # The terminal of one machine of two is too narrow for three panes.
        write_configuration(config, ports, panes=len(machines) == 1)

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
            env=environments["host"],
            cwd=str(work),
            stdin=subprocess.DEVNULL,
            stdout=server_log,
            stderr=subprocess.STDOUT,
        )
        wait_for("mu server", socket.exists, 30, server, server_log.name)
        if recording.get("paired"):
            pair(name, mu, environments, socket, work)

        folders = {}
        for machine in machines:
            folder = out / machine if len(machines) > 1 else out
            folder.mkdir(exist_ok=True)
            folders[machine] = folder
            (folder / "setup.sh").write_text(
                setup_script(machine, machines, mu, environments[machine], socket, run, prompt),
                encoding="utf-8",
            )
            tape = name + "-" + machine if len(machines) > 1 else name
            body = (HERE / "tapes" / (tape + ".tape")).read_text(encoding="utf-8")
            (folder / "run.tape").write_text(
                tape_head(name, machine, machines, theme) + body, encoding="utf-8"
            )
        for machine in machines:
            tapes[machine] = subprocess.Popen(
                [str(tools / "vhs"), "run.tape"],
                cwd=str(folders[machine]),
                env=tape_environments[machine],
                stdin=subprocess.DEVNULL,
            )
        # The tape that fails first gets the message, because the other tape then waits for
        # a text that does not come.
        deadline = time.monotonic() + TAPE_WAIT
        running = dict(tapes)
        while running:
            for machine, tape in list(running.items()):
                status = tape.poll()
                if status is None:
                    continue
                if status != 0:
                    raise Failure(
                        name + ": vhs of the " + machine + " ended with the status " + str(status)
                    )
                del running[machine]
            if running and time.monotonic() > deadline:
                late = " and of the ".join(running)
                raise Failure(name + ": vhs of the " + late + " did not end")
            time.sleep(0.05)
        for process, what, log in (
            (server, "mu server", server_log.name),
            (game, "the made-up game", game_log.name),
        ):
            if process.poll() is not None:
                raise Failure(name + ": " + what + " ended during the tape:\n" + tail(log))
        check_tape(name, machines, run, game_log.name)
        if len(machines) > 1:
            join_machines(recording, folders, out, tools / "ffmpeg", tape_environments["host"])
    finally:
        for tape in tapes.values():
            stop(tape)
        stop(server)
        stop(game)
        game_log.close()
        server_log.close()
    return out


def check_outputs(recording, out):
    """Fails if a file of one recording is missing or empty, or if a video is too large."""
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


def publish(recording, out, docs):
    """Copies the files of one recording into the documentation."""
    name = recording["tape"]
    videos = [name + ".webm", name + ".mp4"]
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
    """Ends the run as an error does, so that it stops the programs that it started. A later
    signal does not end that work."""
    signal.signal(signal.SIGTERM, signal.SIG_IGN)
    signal.signal(signal.SIGHUP, signal.SIG_IGN)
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
        made = []
        for recording in RECORDINGS:
            work = work_root / recording["tape"]
            out = run_tape(recording, mu, programs, work, theme, prompt)
            check_outputs(recording, out)
            made.append((recording, out))
            print("made " + recording["tape"], flush=True)
        # The documentation gets the files of each recording, or of none.
        for recording, out in made:
            publish(recording, out, args.out.resolve())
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
