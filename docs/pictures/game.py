#!/usr/bin/env python3
"""A made-up game for the pictures of the site.

It serves each game of `scenes.json` on a free port of 127.0.0.1. On each connection, it
sends the banner. When the go file exists, it sends the room and then the timed lines.
It answers a typed pose, a say, a page and `look`, so that a tape can type as a player does.

In a line of `scenes.json`, `<1;36>` starts the terminal colors 1 and 36, and `</>` ends them.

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
            text = data.decode("utf-8", "replace").strip()
            # A line that starts with the byte 255 is a telnet command, and the game has no answer.
            if not text or text.startswith("\xff"):
                continue
            for line in answer(scene, player, text):
                await out(line)
    except ConnectionError:
        pass
    finally:
        scene_task.cancel()
        writer.close()


async def main(scenes_file, go_file, names):
    with open(scenes_file, encoding="utf-8") as file:
        scenes = json.load(file)
    servers = []
    for name in names:
        scene = scenes["games"][name]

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
