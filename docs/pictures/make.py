#!/usr/bin/env python3
"""Makes the pictures of the site again. The task `docs:pictures` of `mise.toml` runs it.

For each tape of `tapes/`, it starts the made-up game `game.py` and a `mu server` of its
own, and then VHS runs the tape against `mu client`. It writes the recordings and their
poster pictures to `public/recordings/`, and the stills to `src/assets/pictures/`.

Each `mu` that it starts gets an empty environment with a temporary home, and its own socket,
configuration and journal. So a run never reaches the server or the configuration of the
person who runs it.

It needs `vhs` and `ffmpeg` on the path.
"""

import argparse
import json
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent

# The largest size of one recording file, in bytes.
SIZE_LIMIT = 1_500_000

# Each recording: its tape, the still that is its poster picture, and the stills of the site.
RECORDINGS = [
    {
        "tape": "stay-connected",
        "poster": "panes.png",
        "stills": ["panes.png", "quit-hint.png", "back.png", "search.png"],
    },
]

GAMES = ["harbor", "ridge"]
CHARACTERS = {"harbor": "aria", "ridge": "bryn"}

# What each `mu` gets in place of the environment of the caller.
CLEAN_PATH = "/usr/bin:/bin"
TERM = "xterm-256color"

SETTINGS = [
    "Set Shell bash",
    "Set FontSize 18",
    "Set Width 1400",
    "Set Height 760",
    "Set Padding 14",
    "Set TypingSpeed 55ms",
]

# The terminal colors of a tape, as tokens of the dark brand palette.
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


def wait_for(what, done, seconds, alive):
    """Waits until `done()` gives a value, and returns it."""
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        value = done()
        if value:
            return value
        if not alive():
            raise Failure(what + ": the program ended first")
        time.sleep(0.05)
    raise Failure(what + ": not ready after " + str(seconds) + " seconds")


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


def run_tape(recording, mu, work, theme, prompt):
    """Runs one tape, and returns the directory with its outputs."""
    name = recording["tape"]
    home = work / "home"
    config = home / ".config" / "mu"
    run = work / "run"
    out = work / "out"
    for directory in (config, run, out):
        directory.mkdir(parents=True)
    # The server refuses a socket directory that the group or others can reach.
    run.chmod(0o700)
    go_file = run / "go"
    socket = run / "s.sock"
    clean = {"HOME": str(home), "PATH": CLEAN_PATH, "TERM": TERM}

    game = server = None
    game_log = open(work / "game.log", "w+", encoding="utf-8")
    server_log = open(work / "server.log", "w+", encoding="utf-8")
    try:
        game = subprocess.Popen(
            [sys.executable, str(HERE / "game.py"), str(HERE / "scenes.json"), str(go_file)]
            + GAMES,
            stdin=subprocess.DEVNULL,
            stdout=game_log,
            stderr=subprocess.STDOUT,
        )

        def ready():
            text = (work / "game.log").read_text(encoding="utf-8")
            first = text.splitlines()[0] if "\n" in text else ""
            return first.split()[1:] if first.startswith("ready ") else None

        ports = wait_for("the made-up game", ready, 15, lambda: game.poll() is None)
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
            env=clean,
            cwd=str(work),
            stdin=subprocess.DEVNULL,
            stdout=server_log,
            stderr=subprocess.STDOUT,
        )
        wait_for("mu server", socket.exists, 30, lambda: server.poll() is None)

        # The tape runs `mu` through this function, so the client gets the same empty
        # environment as the server. The scene of the game starts when the go file exists.
        (out / "setup.sh").write_text(
            "mu() { env -i HOME="
            + shell_quoted(home)
            + " PATH="
            + CLEAN_PATH
            + " TERM="
            + TERM
            + " COLORTERM=truecolor "
            + shell_quoted(mu)
            + ' "$@" --server '
            + shell_quoted("unix://" + str(socket))
            + "; }\n"
            + "PS1='\\[\\e[38;2;"
            + prompt
            + "m\\]$\\[\\e[0m\\] '\n"
            + ": > "
            + shell_quoted(go_file)
            + "\nclear\n",
            encoding="utf-8",
        )
        body = (HERE / "tapes" / (name + ".tape")).read_text(encoding="utf-8")
        head = (
            ["Output " + name + ".webm", "Output " + name + ".mp4"]
            + SETTINGS
            + ["Set Theme " + json.dumps(theme)]
            + ["Hide", 'Type "source ./setup.sh" Enter', "Sleep 1500ms", "Show"]
        )
        (out / "run.tape").write_text("\n".join(head) + "\n" + body, encoding="utf-8")

        result = subprocess.run(["vhs", "run.tape"], cwd=str(out), stdin=subprocess.DEVNULL)
        if result.returncode != 0:
            raise Failure(name + ": vhs ended with status " + str(result.returncode))
        if server.poll() is not None:
            server_log.seek(0)
            raise Failure(name + ": mu server ended during the tape:\n" + server_log.read()[-2000:])
    finally:
        stop(server)
        stop(game)
        game_log.close()
        server_log.close()
    return out


def publish(recording, out, docs):
    """Checks the outputs of one tape and copies them into the documentation."""
    name = recording["tape"]
    recordings = docs / "public" / "recordings"
    stills = docs / "src" / "assets" / "pictures"
    recordings.mkdir(parents=True, exist_ok=True)
    stills.mkdir(parents=True, exist_ok=True)
    needed = [name + ".webm", name + ".mp4"] + recording["stills"]
    for file in needed:
        if not (out / file).is_file():
            raise Failure(name + ": the tape did not write " + file)
    for file in (name + ".webm", name + ".mp4"):
        size = (out / file).stat().st_size
        if size > SIZE_LIMIT:
            raise Failure(
                file + " has " + str(size) + " bytes, and the limit is " + str(SIZE_LIMIT)
            )
        shutil.copyfile(out / file, recordings / file)
    shutil.copyfile(out / recording["poster"], recordings / (name + ".png"))
    for file in recording["stills"]:
        shutil.copyfile(out / file, stills / file)


def main():
    parser = argparse.ArgumentParser(description="Make the pictures of the site again.")
    parser.add_argument("--mu", type=Path, default=REPO / "target/local/mu", help="the mu to show")
    parser.add_argument("--out", type=Path, default=REPO / "docs", help="the docs directory")
    parser.add_argument("--only", action="append", help="the name of one tape; can repeat")
    parser.add_argument("--keep", action="store_true", help="keep the temporary directory")
    args = parser.parse_args()

    chosen = [r for r in RECORDINGS if not args.only or r["tape"] in args.only]
    work_root = None
    try:
        unknown = set(args.only or []) - {r["tape"] for r in RECORDINGS}
        if unknown:
            raise Failure("no tape has this name: " + ", ".join(sorted(unknown)))
        mu = args.mu.resolve()
        if not mu.is_file():
            raise Failure(str(mu) + " does not exist. Run: mise run build")
        for tool, install in (("vhs", "mise run docs:pictures"), ("ffmpeg", "brew install ffmpeg")):
            if shutil.which(tool) is None:
                raise Failure(tool + " is not on the path. To get it, run: " + install)
        theme, prompt = brand_theme()
        # A short path, because the path of a Unix socket has a small limit.
        work_root = Path(tempfile.mkdtemp(prefix="mu-pictures-", dir="/tmp"))
        for recording in chosen:
            out = run_tape(recording, mu, work_root / recording["tape"], theme, prompt)
            publish(recording, out, args.out.resolve())
            print("made " + recording["tape"], flush=True)
    except Failure as failure:
        print("docs:pictures: " + str(failure), file=sys.stderr)
        if work_root is not None:
            print("docs:pictures: the logs are in " + str(work_root), file=sys.stderr)
        return 1
    if args.keep:
        print("kept " + str(work_root), flush=True)
    else:
        shutil.rmtree(work_root, ignore_errors=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
