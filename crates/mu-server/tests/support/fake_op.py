#!/usr/bin/env python3
"""A fake `op`, the 1Password CLI, for the tests of mu.

The tests link this file as `op` into an empty folder. It answers from `op-state.json`
in that folder and adds one JSON line for each run to `op-runs.jsonl`. Of the
environment, it reads only `OP_SERVICE_ACCOUNT_TOKEN`.

`op-state.json` holds:
- `mode`: `answer` (the default), `fail` (write `stderr` and exit 1), `echo-stdin`
  (quote the field values of the JSON on stdin in the first line of stderr, then write
  stdin, and exit 1), `fail-early` (write `stderr` and exit 1 before it reads stdin), `hang`
  (never exit) or `wait` (read the FIFO `op.go` to its end, then answer).
- `values`: the value of each reference that `op read` knows.
- `items`: each item that the fake knows, by id: from the test, or made by `op item create`.
- `next_id`: the id of the next item that `op item create` makes, instead of `item<n>`.
- `fail_commands`: each `op` command that fails in the mode `answer`, such as `item delete` or
  `read`.

The fake ends when the process that started it ends, so a test that is killed leaves no fake
behind, also in the modes `hang` and `wait`.
"""

import errno
import fcntl
import json
import os
import select
import signal
import sys
import threading
from pathlib import Path

# The folder of the link, not of this file.
HERE = Path(__file__).absolute().parent

# Python sets LC_CTYPE (PEP 538) and macOS sets __CF_USER_TEXT_ENCODING inside this process,
# so they are not part of the environment that the server gave.
ADDED_HERE = {"LC_CTYPE", "__CF_USER_TEXT_ENCODING"}
STATE = HERE / "op-state.json"
RUNS = HERE / "op-runs.jsonl"


def tty_opens():
    try:
        fd = os.open("/dev/tty", os.O_RDWR | os.O_NOCTTY)
    except OSError:
        return False
    os.close(fd)
    return True


def wait_for_end(pid):
    """Returns when the process `pid` ends, or at once if it is gone."""
    try:
        if hasattr(os, "pidfd_open"):
            fd = os.pidfd_open(pid)
            select.select([fd], [], [])
        else:
            queue = select.kqueue()
            event = select.kevent(
                pid, select.KQ_FILTER_PROC, select.KQ_EV_ADD, select.KQ_NOTE_EXIT
            )
            # kevent gives an error of the registration as an event, not as an exception.
            for got in queue.control([event], 1):
                if got.flags & select.KQ_EV_ERROR and got.data != errno.ESRCH:
                    raise OSError(got.data, os.strerror(got.data))
    except ProcessLookupError:
        pass


def end_with_parent():
    """Ends this process when its parent ends."""
    parent = os.getppid()
    # A parent that ended before this read leaves the process to init. On Linux, a subreaper
    # takes the process instead, and then the fake ends only with the subreaper.
    if parent == 1:
        os._exit(1)

    def watch():
        try:
            wait_for_end(parent)
        except Exception as error:
            sys.stderr.write(f"fake op: cannot watch the parent {parent}: {error}\n")
            sys.stderr.flush()
            os._exit(3)
        os._exit(1)

    threading.Thread(target=watch, daemon=True).start()


def hang():
    """Holds `op.lock` while it runs, says its pid through the FIFO `op.ready`, and waits."""
    lock = os.open(HERE / "op.lock", os.O_CREAT | os.O_RDWR)
    fcntl.flock(lock, fcntl.LOCK_EX)
    with open(HERE / "op.ready", "w") as ready:
        ready.write(str(os.getpid()))
    while True:
        signal.pause()


def fail(text):
    sys.stderr.write(f"[ERROR] {text}\n")
    return 1


def flag(args, name):
    if name in args:
        return args[args.index(name) + 1]
    return None


def positional(args):
    """The first argument after `--`, or else the third argument."""
    if "--" in args:
        return args[args.index("--") + 1]
    return args[2]


def field(item, section, label):
    for entry in item.get("fields", []):
        entry_section = entry.get("section", {}).get("label")
        if entry.get("label") == label and entry_section == section:
            return entry.get("value")
    return None


def read(state, reference):
    if reference in state.get("values", {}):
        return state["values"][reference]
    parts = reference.removeprefix("op://").split("/")
    item = state.get("items", {}).get(parts[1])
    if item is None or item["vault"]["name"] != parts[0]:
        return None
    section = parts[2] if len(parts) == 4 else None
    return field(item, section, parts[-1])


def answer(state, args, stdin):
    if not os.environ.get("OP_SERVICE_ACCOUNT_TOKEN"):
        return fail("no service account token")
    items = state.setdefault("items", {})
    command = args[:1] if args[:1] == ["read"] else args[:2]
    if " ".join(command) in state.get("fail_commands", []):
        return fail(f"the test fails each {' '.join(command)}")
    if command == ["read"]:
        value = read(state, args[1])
        if value is None:
            return fail(f'could not read secret "{args[1]}": item not found')
        sys.stdout.write(value + "\n")
        return 0
    if command == ["item", "create"]:
        item = json.loads(stdin)
        item["id"] = state.pop("next_id", f"item{len(items) + 1}")
        item["vault"] = {"id": "v1", "name": flag(args, "--vault")}
        items[item["id"]] = item
    elif command in (["item", "get"], ["item", "edit"], ["item", "delete"]):
        item_id = positional(args)
        item = items.get(item_id)
        if item is None or item["vault"]["name"] != flag(args, "--vault"):
            return fail(f'"{item_id}" isn\'t an item in the vault')
        if command == ["item", "edit"]:
            edited = json.loads(stdin)
            edited["id"], edited["vault"] = item["id"], item["vault"]
            item = items[item_id] = edited
        elif command == ["item", "delete"]:
            del items[item_id]
            item = None
    else:
        return fail(f"unknown command {args}")
    STATE.write_text(json.dumps(state))
    if item is not None:
        sys.stdout.write(json.dumps(item) + "\n")
    return 0


def main():
    end_with_parent()
    args = sys.argv[1:]
    state = json.loads(STATE.read_text()) if STATE.exists() else {}
    if state.get("mode") == "fail-early":
        sys.stderr.write(state.get("stderr", ""))
        return 1
    stdin = sys.stdin.read() if sys.stdin is not None else ""
    record = {
        "args": args,
        "env": {name: value for name, value in os.environ.items() if name not in ADDED_HERE},
        "stdin": stdin,
        "pid": os.getpid(),
        "session_leader": os.getsid(0) == os.getpid(),
        "tty": tty_opens(),
    }
    with RUNS.open("a") as runs:
        runs.write(json.dumps(record) + "\n")
    mode = state.get("mode", "answer")
    if mode == "hang":
        hang()
    if mode == "fail":
        sys.stderr.write(state.get("stderr", ""))
        return 1
    if mode == "wait":
        (HERE / "op.go").read_text()
    if mode == "echo-stdin":
        values = [entry.get("value") for entry in json.loads(stdin).get("fields", [])]
        sys.stderr.write(f"[ERROR] bad values {json.dumps(values)}\n{stdin}")
        return 1
    return answer(state, args, stdin)


if __name__ == "__main__":
    sys.exit(main())
