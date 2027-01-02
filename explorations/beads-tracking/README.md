# Exploration: beads as the tracking tool

This folder holds the prototype of the exploration of issue #1253. It is evidence for a decision, and it is not the migration. No script here writes to GitHub.

`REPORT.md` holds the result, and `phase-0-brief.md` holds what the first phase of the plan needs from a Dolt server. The folder `evidence/` holds four recorded runs, and `formulas/` holds the formula of the feature test.

## The scripts

Each script is Python with inline metadata, and `uv run --script <file> --help` prints what it does. They need `bd` and `dolt`, and the first one needs a `gh` login.

| Script | What it does |
|---|---|
| `capture.py` | Reads each issue from GitHub into `.data/issues.json`, one call at a time. It stops before the reserve of the rate limit |
| `to_beads.py` | Turns that file into the JSONL that `bd import` reads. It holds the mapping |
| `trial.py` | Makes a git repository of its own with a beads database, imports the rows and compares the export with them |
| `views.py` | The views that beads has no command for: `next`, `overview` and `triage` |
| `demo.py` | Runs the daily flow on a copy of the trial database and writes `evidence/daily-flow.md` |
| `sync_test.py` | Builds a bare remote, two clones and a linked worktree, runs the sync cases and writes `evidence/sync.md` |
| `features_test.py` | Tests the epics, a formula, molecules, a gate, custom types and custom fields, and writes `evidence/features.md`. It reads one pull request with `gh pr view` |
| `server_test.py` | Tests a store that is not the git remote, and one Dolt server for two clones, and writes `evidence/server.md`. It starts and stops a `dolt sql-server` on a loopback port. `evidence/server-dolt-2.9.1.md` holds the same run with Dolt 2.9.1 on the `PATH` |
| `close_merged.py` | Closes each bead that a commit names with the trailer `Closes: <bead id>` |
| `audit_beads.py` | The prototype of the tracking audit on beads, with the OpenSpec folders, the commits and the trails of Entire |

## Run it again

Run these commands in this folder. The folder `.data/` is not in git.

```bash
uv run --script capture.py --out .data/issues.json
uv run --script to_beads.py .data/issues.json --out .data/beads.jsonl
uv run --script trial.py .data/beads.jsonl --dir .data/trial
uv run --script demo.py --trial .data/trial --work .data/play --out evidence/daily-flow.md
uv run --script sync_test.py --trial .data/trial --work .data/sync --out evidence/sync.md
uv run --script features_test.py --trial .data/trial --work .data/feat --out evidence/features.md
uv run --script server_test.py --trial .data/trial --rows .data/beads.jsonl --work .data/server --out evidence/server.md
uv run --script audit_beads.py --dir .data/trial --root ../..
```

The tests run with `mise exec -- pytest explorations/beads-tracking` from the root of the repository. The file `pytest.toml` does not list this folder, so CI does not run them.

## Limits

- `trial.py` refuses a directory that is inside another git repository. A linked worktree of this repository uses the beads database of the primary checkout, so a `bd init` in a worktree is not safe.
- `sync_test.py` runs no merge of git. A guard on the machine of the test refuses `git merge --squash` for an agent.
