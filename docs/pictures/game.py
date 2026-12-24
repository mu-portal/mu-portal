#!/usr/bin/env python3
"""A made-up game for the pictures of the site.

It serves each game that the arguments name, each on a free port of 127.0.0.1. The scenes
come from `scenes.json`. On each connection, it sends the banner. When the go file exists, it
sends the room and then the timed lines. It answers a typed pose, a say, a page and `look`, so
that a tape can type as a player does. It removes each telnet command from the input.

In `scenes.json`, a timed line is a pair: the seconds to wait after the line before it, and
the text. In a text, `<1;36>` starts the terminal styles 1 and 36, and `</>` ends them.

Usage: game.py <scenes.json> <go file> <game>...

The first line on stdout is `ready` and one port for each game, in the order of the
arguments. After that, each connection writes one line: `connected <game>`.
"""

import asyncio
import json
import os
import re
import sys

ESCAPE = "\x1b["

# A telnet command: a subnegotiation, an option with its code, or one command byte.
TELNET = re.compile(rb"\xff\xfa.*?\xff\xf0|\xff[\xfb-\xfe].|\xff[\xf0-\xf9]", re.S)


def colored(line):
    """The line with its color marks as terminal escape codes."""
    line = re.sub(r"<([0-9;]+)>", lambda mark: ESCAPE + mark.group(1) + "m", line)
    return line.replace("</>", ESCAPE + "0m")


async def play(scene, go_file, out):
    """Sends the room and the timed lines, after the go file exists."""
    while not os.path.exists(go_file):
        await asyncio.sleep(0.05)
    for line in scene["room"]:
        await out(line)
    for delay, line in scene["timed"]:
        await asyncio.sleep(delay)
        await out(line)


def answer(scene, player, text):
    """The lines that the game sends for one typed line."""
    lower = text.lower()
    if lower.startswith("connect "):
        return []
    if text.startswith(":"):
        return [player + " " + text[1:].strip()]
    if text.startswith('"'):
        return ['You say, "' + text[1:] + '"']
    if lower.startswith("page "):
        who, _, message = text[5:].partition("=")
        return ["<35>You paged " + who.strip().title() + " with</> '" + message.strip() + "'"]
    if lower == "look":
        return scene["room"]
    return ['Huh?  (Type "help" for help.)']


async def serve(name, scene, player, go_file, reader, writer):
    async def out(line):
        writer.write((colored(line) + "\r\n").encode())
        await writer.drain()

    print("connected " + name, flush=True)
    for line in scene["banner"]:
        await out(line)
    scene_task = asyncio.ensure_future(play(scene, go_file, out))
    try:
        while True:
            data = await reader.readline()
            if not data:
                break
            text = TELNET.sub(b"", data).decode("utf-8", "replace").strip()
            if not text:
                continue
            for line in answer(scene, player, text):
                await out(line)
    except ConnectionError:
        pass
    finally:
        scene_task.cancel()
        writer.close()


def check(name, scene):
    """Ends the program if a part of the scene has a wrong type."""
    texts = scene["banner"] + scene["room"] + [text for _, text in scene["timed"]]
    delays = [delay for delay, _ in scene["timed"]]
    if not all(isinstance(text, str) for text in texts) or not all(
        isinstance(delay, (int, float)) for delay in delays
    ):
        needed = " needs a text for each line and a number for each wait"
        sys.exit("game.py: the scene of " + name + needed)


async def main(scenes_file, go_file, names):
    with open(scenes_file, encoding="utf-8") as file:
        scenes = json.load(file)
    servers = []
    for name in names:
        scene = scenes["games"][name]
        check(name, scene)

        def handler(reader, writer, name=name, scene=scene):
            return serve(name, scene, scenes["player"], go_file, reader, writer)

        servers.append(await asyncio.start_server(handler, "127.0.0.1", 0))
    ports = [str(server.sockets[0].getsockname()[1]) for server in servers]
    print("ready " + " ".join(ports), flush=True)
    await asyncio.gather(*(server.serve_forever() for server in servers))


if __name__ == "__main__":
    if len(sys.argv) < 4:
        sys.exit(__doc__)
    try:
        asyncio.run(main(sys.argv[1], sys.argv[2], sys.argv[3:]))
    except KeyboardInterrupt:
        pass
