#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Test two other places for the beads data: a store that is not the git remote, and one Dolt server.

Part A pushes the database of a clone to a Dolt remote in a directory of its own,
and a second clone gets the data from there. The git remote gets no ref of beads.
Part B starts a `dolt sql-server` on a loopback port, connects two clones to its
one database, and runs the claim and write cases with no sync between the clones.
It stops the server that it started. Everything is under `--work`.

Exit status: 0 each step ended with the status that the case expects, 1 a step did not.
"""

from __future__ import annotations

import argparse
import shutil
import socket
import subprocess
import sys
import time
from collections import Counter
from pathlib import Path

from sync_test import Run, parallel

INIT = "bd init --prefix mu --non-interactive --no-adopt --skip-agents --skip-hooks --role maintainer --quiet"


def free_port() -> int:
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


def wait_for(port: int) -> None:
    for _ in range(100):
        with socket.socket() as probe:
            if probe.connect_ex(("127.0.0.1", port)) == 0:
                return
        time.sleep(0.1)
    raise SystemExit(f"no server on port {port}")


def git(where: Path, *argv: str) -> None:
    subprocess.run(["git", *argv], cwd=where, check=True)


def store(run: Run, trial: Path) -> None:
    work = run.work
    run.heading(
        "A1. The data goes to a store of its own",
        "The Dolt remote has the name `origin` and a `file://` address. A real store has an address of "
        "another git repository, of DoltHub or of a bucket. The git remote of the code is another `origin`.",
    )
    git(work, "init", "-q", "--bare", "origin.git")
    shutil.copytree(trial, work / "a1")
    git(work / "a1", "remote", "add", "origin", str(work / "origin.git"))
    (work / "beads-store").mkdir()
    run.sh("a1", "owner", f"bd dolt remote add origin file://{work}/beads-store", keep=1)
    run.sh("a1", "owner", "bd dolt push --no-adopt", keep=1)
    git(work / "a1", "push", "-q", "origin", "main")
    run.sh("a1", "owner", "git ls-remote origin")
    run.sh("a1", "owner", "git log --oneline -1")
    size = sum(f.stat().st_size for f in (work / "beads-store").rglob("*") if f.is_file())
    run.say(f"size of the store: {size / 1e6:.1f} MB")

    run.heading("A2. A second clone gets the data from the store")
    git(work, "clone", "-q", str(work / "origin.git"), "a2")
    (work / "a2" / ".beads").chmod(0o700)
    run.sh("a2", "owner", "bd bootstrap --yes", keep=1)
    run.sh("a2", "owner", "bd count --status all")
    run.sh("a2", "agent-b", "bd undefer gh-907", keep=1)
    run.sh("a2", "agent-b", "bd update gh-907 --claim", keep=1)
    run.sh("a2", "agent-b", "bd sync", keep=2)
    run.sh("a1", "owner", "bd sync", keep=2)
    run.say(run.field("a1", "gh-907", "assignee", "status"))
    run.sh("a1", "owner", "git ls-remote origin")


def server(run: Run, rows: Path) -> None:
    work = run.work
    port = free_port()
    (work / "dolt-data").mkdir()
    run.heading(
        "B1. One Dolt server holds the database",
        f"The test starts `dolt sql-server -H 127.0.0.1 -P {port}` with a data directory of its own. "
        "It has no password, because it listens only on the loopback address.",
    )
    log = (work / "server.log").open("w")
    dolt = subprocess.Popen(
        ["dolt", "sql-server", "-H", "127.0.0.1", "-P", str(port), "--data-dir", "."],
        cwd=work / "dolt-data",
        stdout=log,
        stderr=subprocess.STDOUT,
    )
    try:
        wait_for(port)
        (work / "b1").mkdir()
        git(work / "b1", "init", "-q", "-b", "main")
        git(work / "b1", "commit", "-q", "--allow-empty", "-m", "start")
        run.sh("b1", "owner", f"{INIT} --server --external --server-host 127.0.0.1 --server-port {port}", keep=2)
        run.sh("b1", "owner", 'bd config set types.custom "change,idea"', keep=1)
        run.sh("b1", "owner", 'bd config set status.custom "in_review:wip"', keep=1)
        run.sh("b1", "owner", 'bd config set allowed_prefixes "gh"', keep=1)
        start = time.monotonic()
        shutil.copy(rows, work / "rows.jsonl")
        run.sh("b1", "owner", "bd import ../rows.jsonl", keep=1)
        run.say(f"the import took {time.monotonic() - start:.1f} s")
        run.sh("b1", "owner", "git ls-files .beads")
        run.sh("b1", "owner", "bd context", keep=6)

        run.heading(
            "B2. A second clone uses the same database",
            "The file `.beads/metadata.json` is in git and names the server. So a clone needs no setup of beads.",
        )
        git(work, "clone", "-q", str(work / "b1"), "b2")
        (work / "b2" / ".beads").chmod(0o700)
        run.sh("b2", "owner", "bd count --status all", keep=1)
        run.say("A linked worktree of the first clone uses the same database.")
        git(work / "b1", "worktree", "add", "-q", str(work / "b1-wt"))
        run.sh("b1-wt", "owner", "bd count --status all", keep=1)

        run.heading("B3. Two clones claim the same item, with no sync", "The server refuses the second claim at once.")
        run.sh("b1", "owner", "bd undefer gh-907 gh-449", keep=2)
        run.sh("b1", "agent-a", "bd update gh-907 --claim", keep=1)
        run.sh("b2", "agent-b", "bd update gh-907 --claim", expected=1, keep=1)
        run.sh("b1-wt", "agent-c", "bd update gh-907 --claim", expected=1, keep=1)
        run.say(run.field("b2", "gh-907", "assignee", "status"))
        run.say("With no Dolt remote, `bd sync` stops. It offers to take the git remote of the code as the Dolt remote, which puts the data on that remote.")
        run.sh("b2", "agent-b", "bd sync", expected=1, keep=6)

        run.heading("B4. Eight agents in two clones claim one item at the same time")
        claims = parallel(run, 8, 8, ["bd", "update", "gh-449", "--claim"], ["b1", "b2"])
        run.say(f"exit codes {dict(Counter(c for c, _, _ in claims))}\n" + run.field("b1", "gh-449", "assignee", "status"))
        if Counter(c for c, _, _ in claims) != Counter({0: 1, 1: 7}):
            run.failed += 1

        run.heading("B5. Sixteen processes in two clones write at the same time")
        start = time.monotonic()
        made = parallel(run, 48, 16, ["bd", "create", "parallel writer {i}", "-p", "4", "-s", "deferred", "--silent"], ["b1", "b2"])
        times = sorted(t for _, _, t in made)
        run.say(
            f"48 creates in {time.monotonic() - start:.1f} s, exit codes {dict(Counter(c for c, _, _ in made))}, "
            f"{len({o for c, o, _ in made if c == 0})} distinct ids, median {times[24]:.1f} s, slowest {times[-1]:.1f} s"
        )
        if any(code for code, _, _ in made):
            run.failed += 1
        run.sh("b2", "owner", "bd count --status all", keep=1)

        run.heading("B6. The server pushes a copy to a store", "The copy is a backup, and a place that a job with no access to the server can read.")
        (work / "backup").mkdir()
        run.sh("b1", "owner", f"bd dolt remote add origin file://{work}/backup", keep=1)
        run.sh("b1", "owner", "bd dolt push --no-adopt", keep=1)

        run.heading(
            "B7. With a store, `bd sync` only renews the copy",
            "It pulls from the store and pushes to it. It changes nothing for the other clone, which reads the "
            "server, and it changes no file of git. A job with no access to the server reads the copy with Dolt.",
        )
        run.sh("b2", "agent-b", "bd sync", keep=8)
        run.sh("b2", "agent-b", "git status --short", keep=3)
        run.sh("b2", "ci", f"dolt clone file://{work}/backup {work}/copy", keep=1)
        run.sh("copy", "ci", "dolt sql -r csv -q \"select id, status, assignee from issues where id = 'gh-907'\"", keep=3)
    finally:
        dolt.terminate()
        dolt.wait(timeout=20)
        log.close()

    run.heading("B8. The server is down", "No command of beads works, not even a read.")
    run.sh("b2", "agent-b", "bd ready", expected=None, keep=4)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--trial", type=Path, required=True)
    parser.add_argument("--rows", type=Path, required=True, help="the JSONL that to_beads.py wrote")
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    work = args.work.resolve()
    if work.exists():
        shutil.rmtree(work)
    work.mkdir(parents=True)
    run = Run(work, "Other places for the data: a store of its own, and one Dolt server", "server_test.py")
    store(run, args.trial.resolve())
    server(run, args.rows.resolve())
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text("\n".join(run.text))
    print(f"{run.failed} steps with an unexpected status -> {args.out}")
    return 1 if run.failed else 0


if __name__ == "__main__":
    sys.exit(main())
