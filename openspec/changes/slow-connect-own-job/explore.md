---
name: slow-connect-own-job
mode: short
status: adopted
recall: done
---
# Exploration: slow-connect-own-job

## Problem

Question: How does CI run `mise run test:slow-connect` beside the Rust check and not after it, and still give the same proof for a pull request, for an edit of its text and for a release?

Why: The step is the last one of the Linux job `rust`. It needs no result of the steps before it, but it waits for them. In four Linux jobs of 2026-12-31, the step took 121 to 132 seconds of a job of 333 to 370 seconds. Each person who waits for the check `ci-ok` has the problem.

If nothing is done: Each run of the Rust check gives its Linux result about two minutes later than it can.

- K1: The check `ci-ok` still needs a pass of the slow-connect run for each change that runs the Rust check.
- K2: An edit of the text of a pull request skips the Rust check only after a pass of the slow-connect run, and a release still needs that pass.
- K3: The run keeps its conditions: each change that runs the Rust check, on Linux only.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | An `include` entry of a matrix that sets another value for a key of the matrix becomes a new entry. With no such key, GitHub adds its keys to the entries that exist | The slow-connect run joins the Linux entry, and that entry runs no check | tested | The page "Running variations of jobs in a workflow" of docs.github.com, read on 2026-12-31: an entry that "cannot be added to any original matrix combination without overwriting a value" is "added as an additional matrix combination" | none: a fact of GitHub Actions |
| A2 | `scripts/earlier_rust.py` and `scripts/rust_check.py` count each check whose name starts with `rust (`, and each one must pass | An edit or a release passes with a failed slow-connect run | tested | `earlier_rust.py` lines 54 and 62, and `rust_check.py` line 124 | none: the code holds it |
| A3 | A skipped job with a matrix has one check, and its name is the text of `name` with no value filled in | `earlier_rust.py` takes the skipped job for a system that did not pass | tested | The checks of the commits f2164f91, 7d7e0a43 and e210c26b of `main`: `rust (${{ matrix.os }})`, skipped | none: the checks of GitHub hold it |
| A4 | Each job on a runner of Namespace gets a copy of the cache volume of its own. Only a job of `main` writes the volume back, and the job that ends last wins | Two Linux jobs at the same time damage the volume | tested | The page "Cache Volumes" of namespace.so, and the runner profile: 100 GB, writable from `main` only | none: the profile and the page hold it |
| A5 | The key of `Swatinem/rust-cache` holds the id of the job and not the values of the matrix | The two Linux entries have a cache of GitHub each, and no setting is needed | tested | The guide "Cache key construction" of the action: `key`, then `GITHUB_JOB`, then the system and its architecture | none: a fact of the pinned action |
| A6 | The feature `slow-connect` changes no dependency, so both Linux entries build the same dependencies | The cache of the check entry misses dependencies of the slow-connect entry | tested | `crates/mu-server/Cargo.toml` line 17: `slow-connect = []` | none: the code holds it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | What form does the job of its own have | A third entry of the matrix of the job `rust`, with the check name `rust (ubuntu-latest, slow-connect)`. A job with an id of its own is not built | operator | no | yes | yes |
| C2 | Which steps does the new entry run | The setup steps and `mise run test:slow-connect`. It runs neither `mise run check` nor `mise run build`. The other entries do not run the slow-connect task | agent | no | no | no |
| C3 | What happens to the step and the task `ci:free-disk` | Both go away. Each entry has a disk of its own and makes one build | agent | no | no | no |
| C4 | Which entry saves the Rust cache of GitHub, on a runner with no cache volume | The check entry. The slow-connect entry reads it and does not save | agent | no | no | no |
| C5 | Does the slow-connect entry write the cache volume of Namespace | Yes, as each job of `main` does. The job that ends last wins | operator | no | no | yes |
| C6 | Does this change move the run to pushes of `main` only, or to a run by the clock | No. That is other work | operator | no | no | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | The change stores no name, key or format of the program |
| adds | no | The job `rust` has a matrix already, and `include` is a key of that matrix |
| hard | no | Each choice is an edit of a workflow, a task or a script, and a later pull request can undo it |
| visible | yes | A pull request shows one more check, and the Linux check ends sooner |
| breaks | yes | The Linux entry loses its last two steps, and the task `ci:free-disk` goes away |

## Walkthrough

- A person opens a pull request that changes a Rust file. The list of checks shows `rust (ubuntu-latest)` and `rust (ubuntu-latest, slow-connect)`. If the change needs macOS, it also shows `rust (macos-latest)`. The two Linux checks start at the same time.
- `rust (ubuntu-latest)` ends after `mise run build`. `ci-ok` waits for each entry.
- A test that races the server fails in `rust (ubuntu-latest, slow-connect)` only. `ci-ok` fails.
- The person edits the title while the slow-connect check is red. The job `affected` finds that check and runs the job `rust` again.
- A pull request that changes only a page shows one skipped check with the text of the name, `rust (${{ matrix.os }}${{ matrix.slow && ', slow-connect' || '' }})`.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | An edit removes the key `slow` from the matrix. GitHub then adds the `include` entry to the Linux entry, and no entry runs the check on Linux, with a green `ci-ok` | designed-out | A1. A test in `scripts/test_config.py` states the matrix, and the conditions of the three build steps |
| R2 | On a push of `main` that changes dependencies, the slow-connect job ends last. The volume then lacks the Clippy and doc output of the new dependencies, and later runs build it again until a check job ends last | accepted | The operator accepted it on 2026-12-31. The check job takes about 90 seconds longer, and the cost is time, not a wrong result |
| R3 | The volume holds two builds of `mu-server` and `mu-cli`, and it grows past its size. Namespace then starts the next job with an empty volume | accepted | The page "Cache Volumes": a volume past its size is not copied, and the job starts empty. The volume has 100 GB. The cost is one slow run. The operator accepted the shared volume with C5 |
| R4 | The name of a skipped job changes. For a commit with a skipped job of the old name, the new script finds a check that did not pass | accepted | `earlier_rust.py` then answers no, and the changed files decide. Each doubt is a no there, so the job runs one more time and no check is lost |

## Attack

| check | looked at | found |
|---|---|---|
| premise | C1 to C5, A1, A2 | none |
| old-data | R4: the checks of a commit that ran under the workflow before the change | none |
| evidence | A1 to A6, and the two answers of the operator for C1 and C5 | none |
| cells | C1 to C6 | none |
| undecided | Walkthrough, R1 to R4 | none |
| unasked | C3 and C4: both follow from C2, because one entry no longer makes two builds | none |
| prior-art | No row, because no trigger asks for a search | none |
| contradiction | K2 with C1 and A2, K3 with C6 | none |

## Objections

None.

## Not yet specified

None.
