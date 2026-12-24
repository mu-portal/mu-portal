#!/usr/bin/env python3
"""Runs a command in a terminal of its own, between the shell of a tape and the command.

A recording of two machines has two tapes, and the device needs the link that `mu pair` shows
on the host. This program carries it:

- `relay.py save <file> <command>...` also writes what the command shows to the file.
- `relay.py paste <file> <command>...` waits until the command showed something, then for a
  short time, and then until the file holds a whole link. Then it types the link and Enter
  into the command, as a person pastes it. It waits for the link as long as the command runs.

The command gets the size of the terminal of the tape, and each key of the tape. The exit
status is the status of the command, or 128 plus the number of the signal that ended it.
"""

import errno
import fcntl
import os
import pty
import re
import select
import struct
import sys
import termios
import time
import tty

# A link of `mu pair`, and the white space or the escape after it. A link that is only partly
# in the file has nothing after it, so it does not match.
LINK = re.compile(rb"(mu://pair/[^\s\x1b]+)[\s\x1b]")

# The seconds between the first text of the command and the paste, so that a viewer can read.
READ_TIME = 1.5


def size_of(descriptor):
    """The rows and columns of a terminal, or none for no terminal."""
    try:
        return fcntl.ioctl(descriptor, termios.TIOCGWINSZ, struct.pack("HHHH", 0, 0, 0, 0))
    except OSError:
        return None


def link_in(path):
    """The whole link in the file, or none."""
    try:
        with open(path, "rb") as file:
            found = LINK.search(file.read())
    except FileNotFoundError:
        return None
    return found.group(1) if found else None


def status_of(child):
    """Waits for the child, and gives its exit status, or 128 plus the number of its signal."""
    _, status = os.waitpid(child, 0)
    code = os.waitstatus_to_exitcode(status)
    return code if code >= 0 else 128 - code


def run(mode, path, command):
    record = open(path, "ab") if mode == "save" else None
    size = size_of(sys.stdout.fileno())
    child, terminal = pty.fork()
    if child == 0:
        if size is not None:
            fcntl.ioctl(sys.stdout.fileno(), termios.TIOCSWINSZ, size)
        os.execvp(command[0], command)

    keyboard = sys.stdin.fileno()
    saved = None
    watched = [terminal, keyboard]
    first_text = None
    pasted = mode != "paste"
    try:
        if os.isatty(keyboard):
            saved = termios.tcgetattr(keyboard)
            tty.setraw(keyboard)
        while True:
            ready, _, _ = select.select(watched, [], [], 0.05)
            if terminal in ready:
                try:
                    data = os.read(terminal, 65536)
                except OSError as error:
                    # Linux gives this error when the command ended.
                    if error.errno != errno.EIO:
                        raise
                    data = b""
                if not data:
                    break
                os.write(sys.stdout.fileno(), data)
                if record is not None:
                    record.write(data)
                    record.flush()
                if first_text is None:
                    first_text = time.monotonic()
            if keyboard in ready:
                keys = os.read(keyboard, 65536)
                if keys:
                    os.write(terminal, keys)
                else:
                    watched.remove(keyboard)
            if not pasted and first_text is not None:
                link = link_in(path) if time.monotonic() - first_text >= READ_TIME else None
                if link is not None:
                    os.write(terminal, link + b"\n")
                    pasted = True
    finally:
        if saved is not None:
            termios.tcsetattr(keyboard, termios.TCSADRAIN, saved)
        if record is not None:
            record.close()
    return status_of(child)


if __name__ == "__main__":
    if len(sys.argv) < 4 or sys.argv[1] not in ("save", "paste"):
        sys.exit(__doc__)
    sys.exit(run(sys.argv[1], sys.argv[2], sys.argv[3:]))
