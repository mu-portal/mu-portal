#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Test how beads syncs between two clones and between the worktrees of one clone.

It builds, under `--work`, a bare git remote and two clones of the trial database,
`mac1` and `mac2`, and a linked worktree of `mac1`. Then it runs the cases and
writes the commands with their output to `--out` as Markdown. It runs no merge of
git. The trial database itself does not change.

Exit status: 0 each step ended with the status that the case expects, 1 a step did not.
"""

from __future__ import annotations

import argparse
import json
import os
import shlex
import shutil
import subprocess
import sys
import time
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path


class Run:
    def __init__(
        self, work: Path, title: str = "How beads syncs: two clones and a linked worktree", script: str = "sync_test.py"
    ) -> None:
        self.work = work
        self.text = [f"# {title}\n"]
        self.text.append(f"`{script}` wrote this file. Each block is one command and what it printed.\n")
        self.failed = 0

    def heading(self, title: str, note: str = "") -> None:
        self.text.append(f"\n## {title}\n")
        if note:
            self.text.append(note + "\n")

    def sh(self, where: str, actor: str, command: str, expected: int | None = 0, keep: int = 12) -> str:
        env = {**os.environ, "BEADS_ACTOR": actor, "NO_COLOR": "1"}
        done = subprocess.run(
            shlex.split(command), cwd=self.work / where, env=env, capture_output=True, text=True
        )
        lines = [
            line.replace(str(self.work), "<work>")
            for line in (done.stdout + done.stderr).splitlines()
            if "chunks" not in line and line.strip()
        ]
        shown = "\n".join(lines[-keep:])
        typed = command.replace(str(self.work), "<work>")
        self.text.append(f"```console\n[{where} {actor}]$ {typed}\n{shown}\n[exit {done.returncode}]\n```\n")
        if expected is not None and done.returncode != expected:
            self.failed += 1
            print(f"exit {done.returncode}, expected {expected}: [{where}] {command}", file=sys.stderr)
        return done.stdout

    def say(self, line: str) -> None:
        self.text.append(f"```text\n{line}\n```\n")

    def field(self, where: str, bead: str, *names: str) -> str:
        done = subprocess.run(
            ["bd", "show", bead, "--json"], cwd=self.work / where, capture_output=True, text=True
        )
        row = json.loads(done.stdout)[0]
        return f"{where} {bead}: " + ", ".join(f"{n}={row.get(n)!r}" for n in names)


def parallel(run: Run, count: int, workers: int, argv: list[str], places: list[str]) -> list[tuple[int, str, float]]:
    def one(i: int) -> tuple[int, str, float]:
        start = time.monotonic()
        done = subprocess.run(
            [a.replace("{i}", str(i)) for a in argv],
            cwd=run.work / places[i % len(places)],
            env={**os.environ, "BEADS_ACTOR": f"agent-{i}", "NO_COLOR": "1"},
            capture_output=True,
            text=True,
        )
        return done.returncode, (done.stdout + done.stderr).strip(), time.monotonic() - start

    with ThreadPoolExecutor(workers) as pool:
        return list(pool.map(one, range(count)))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--trial", type=Path, required=True)
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    work = args.work.resolve()
    if work.exists():
        shutil.rmtree(work)
    work.mkdir(parents=True)
    run = Run(work)

    run.heading("1. The data goes to the git remote as a ref, not as files")
    subprocess.run(["git", "init", "-q", "--bare", "origin.git"], cwd=work, check=True)
    shutil.copytree(args.trial, work / "mac1")
    subprocess.run(["git", "remote", "add", "origin", str(work / "origin.git")], cwd=work / "mac1", check=True)
    subprocess.run(["git", "push", "-q", "origin", "main"], cwd=work / "mac1", check=True)
    run.sh("mac1", "owner", "bd dolt push --yes")
    run.sh("mac1", "owner", "git ls-remote origin")
    run.sh("mac1", "owner", "git ls-tree -r --name-only HEAD .beads")
    run.sh("mac1", "owner", "git log --oneline -3")

    run.heading("2. A second machine gets the data from the remote")
    subprocess.run(["git", "clone", "-q", str(work / "origin.git"), "mac2"], cwd=work, check=True)
    (work / "mac2" / ".beads").chmod(0o700)
    run.sh("mac2", "owner", "bd bootstrap --yes", keep=3)
    run.sh("mac2", "owner", "bd count")

    run.heading("3. A linked worktree uses the database of its main checkout")
    subprocess.run(["git", "worktree", "add", "-q", str(work / "mac1-wt"), "-b", "lane-x"], cwd=work / "mac1", check=True)
    run.sh("mac1-wt", "agent-a", "bd where", keep=1)

    run.heading(
        "4. Sixteen processes write at the same time on one machine",
        "Half of them run in the linked worktree. The database is in embedded mode.",
    )
    start = time.monotonic()
    made = parallel(run, 48, 16, ["bd", "create", "parallel writer {i}", "-p", "4", "-s", "deferred", "--silent"], ["mac1", "mac1-wt"])
    times = sorted(t for _, _, t in made)
    run.say(
        f"48 creates in {time.monotonic() - start:.1f} s, exit codes {dict(Counter(c for c, _, _ in made))}, "
        f"{len({o for c, o, _ in made if c == 0})} distinct ids, median {times[24]:.1f} s, slowest {times[-1]:.1f} s"
    )
    if any(code for code, _, _ in made):
        run.failed += 1

    run.heading("5. Eight agents claim one item at the same time on one machine")
    run.sh("mac1", "owner", "bd undefer gh-645")
    claims = parallel(run, 8, 8, ["bd", "update", "gh-645", "--claim"], ["mac1", "mac1-wt"])
    run.say(f"exit codes {dict(Counter(c for c, _, _ in claims))}\n" + run.field("mac1", "gh-645", "assignee", "status"))
    if Counter(c for c, _, _ in claims) != Counter({0: 1, 1: 7}):
        run.failed += 1
    run.sh("mac1", "owner", "bd sync", keep=4)
    run.sh("mac2", "owner", "bd sync", keep=4)

    run.heading("6. Two machines change other fields of one item", "Both changes stay.")
    run.sh("mac1", "agent-a", "bd priority gh-378 0")
    run.sh("mac2", "agent-b", 'bd update gh-378 --notes "a note from mac2"')

    run.heading("7. Two machines change the same field of one item", "The later change wins. The sync prints a notice on the machine that syncs second.")
    run.sh("mac1", "agent-a", 'bd update gh-346 --title "title from mac1"')
    time.sleep(1.1)
    run.sh("mac2", "agent-b", 'bd update gh-346 --title "title from mac2"')

    run.heading("8. Two machines claim the same item before they sync")
    run.sh("mac1", "owner", "bd undefer gh-449")
    run.sh("mac2", "owner", "bd undefer gh-449")
    run.sh("mac1", "agent-a", "bd update gh-449 --claim")
    time.sleep(1.1)
    run.sh("mac2", "agent-b", "bd update gh-449 --claim")
    run.sh("mac1", "agent-a", "bd sync", keep=6)
    run.sh("mac2", "agent-b", "bd sync", keep=6)
    run.say(run.field("mac1", "gh-449", "assignee", "status") + "\n" + run.field("mac2", "gh-449", "assignee", "status"))
    run.text.append("The first machine syncs again. It gets no notice that it lost the claim.\n")
    run.sh("mac1", "agent-a", "bd sync", keep=6)
    run.say(
        "\n".join(
            [
                run.field("mac1", "gh-449", "assignee", "status"),
                run.field("mac1", "gh-378", "priority", "notes"),
                run.field("mac2", "gh-378", "priority", "notes"),
                run.field("mac1", "gh-346", "title"),
            ]
        )
    )
    run.text.append("The agent that lost the claim finds out only from a command that checks the holder.\n")
    run.sh("mac1", "agent-a", "bd heartbeat gh-449", expected=1)
    run.sh("mac1", "agent-a", "bd update gh-449 --status in_review --if-assignee agent-a", expected=13)
    run.sh("mac1", "agent-a", "bd update gh-449 --status in_review")

    run.heading(
        "9. A sync before and after the claim closes the gap",
        "The second machine syncs first, so it sees the claim and is refused.",
    )
    run.sh("mac1", "owner", "bd undefer gh-907")
    run.sh("mac1", "agent-a", "bd sync", keep=2)
    run.sh("mac1", "agent-a", "bd update gh-907 --claim")
    run.sh("mac1", "agent-a", "bd sync", keep=2)
    run.sh("mac2", "agent-b", "bd sync", keep=2)
    run.sh("mac2", "agent-b", "bd update gh-907 --claim", expected=1)

    run.heading(
        "10. What a commit message closes",
        "`bd orphans` lists a bead that a commit names and that is still open or in progress.",
    )
    (work / "mac1-wt" / "code.txt").write_text("x\n")
    subprocess.run(["git", "add", "code.txt"], cwd=work / "mac1-wt", check=True)
    subprocess.run(["git", "commit", "-q", "-m", "feat: the id of a block (gh-907)"], cwd=work / "mac1-wt", check=True)
    (work / "mac1-wt" / "code.txt").write_text("x\ny\n")
    subprocess.run(
        ["git", "commit", "-q", "-a", "-m", "fix: the world tabs", "-m", "Closes: gh-645"], cwd=work / "mac1-wt", check=True
    )
    run.sh("mac1-wt", "owner", "git log --format=%s%n%b -2")
    run.sh("mac1-wt", "owner", "bd orphans")
    run.text.append("With the custom status `in_review`, the same bead is no longer listed.\n")
    run.sh("mac1-wt", "agent-a", "bd update gh-907 --status in_review")
    run.sh("mac1-wt", "owner", "bd orphans")
    run.say(run.field("mac1", "gh-907", "status") + "  (the status did not follow the branch: each worktree and `main` see it)")

    run.heading(
        "11. The step that closes a bead after a merge",
        "`close_merged.py` reads the trailer `Closes: <bead id>` of each commit in a range.",
    )
    tool = Path(__file__).resolve().parent / "close_merged.py"
    shutil.copy(tool, work / "close_merged.py")
    run.sh("mac1-wt", "owner", "uv run --script ../close_merged.py main..lane-x")
    run.sh("mac1-wt", "owner", "uv run --script ../close_merged.py main..lane-x --apply")
    run.say(run.field("mac1", "gh-645", "status", "close_reason"))

    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text("\n".join(run.text))
    print(f"{run.failed} steps with an unexpected status -> {args.out}")
    return 1 if run.failed else 0


if __name__ == "__main__":
    sys.exit(main())
