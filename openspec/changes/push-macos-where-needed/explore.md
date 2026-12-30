---
name: push-macos-where-needed
mode: short
status: adopted
recall: done
---
# Exploration

## Problem

Question: How does a push to `main` leave out the macOS check, and no release goes out without a macOS check of its code?

Why: Each push runs the Rust check on macOS, although most pushes change no file that can differ by platform. The one macOS runner does one job at a time.

If nothing is done: Each push that starts the job `rust` takes the macOS runner from other work.

- K1: Each doubt runs both systems.
- K2: No release goes out without a macOS check of its code.
- K3: The runner of the macOS job and batches of builds are not part of this work.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The path filter compares the commit before a push with the pushed commit, also for a push of several commits | The decision misses the files of an earlier commit | tested | `src/main.ts` and `src/git.ts` of dorny/paths-filter at the pinned commit: a two-dot diff from `before` | none: a fact of the pinned action |
| A2 | A release commit usually changes only skipped paths today, because `Cargo.toml` holds the next version already | The release commit would get a macOS check with no change | tested | The part "Make a final version" of the page contributing/changelog | none: the page holds it |
| A3 | `changie next auto -p dev` gives the next version with `-dev`, and it fails with no notes | The development version needs another source | tested | Changie 1.27.0 on a copy of `main`: `v0.2.0-dev`, and with no notes `no unreleased changes found for automatic bumping`. `changie next patch -p dev` gives `v0.1.1-dev` there | none: a fact of the pinned tool |
| A4 | The decision script answers macOS for a change of `Cargo.toml` or `Cargo.lock` in the root | A release commit gets no macOS check | tested | `is_build_file` in `scripts/rust_systems.py`, and a replay on the last 60 commits of `main` | none: the code holds it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | What is the base of a push | The commit that `main` had before the push | agent | no | no | yes |
| C2 | What does the gate read for a commit with no macOS job | It refuses, as today | agent | no | yes | yes |
| C3 | How does a release commit get its macOS check | It always changes `Cargo.toml`, a build file, so CI runs both systems. No manual run | operator | no | yes | yes |
| C4 | What decides the version of a release | The change notes, with `changie next auto` | operator | no | yes | yes |
| C5 | Which version does `Cargo.toml` hold between two releases | A development version, such as `0.2.0-dev` | operator | no | yes | yes |
| C6 | What makes sure that nobody forgets the development version | The task `lint:changes` refuses another version | operator | no | yes | yes |
| C7 | Does a push read the request line of its pull request | No, because the pull request ran macOS already | operator | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | The change stores no name, key or format of the program |
| adds | no | Changie and the decision script are in the repository already |
| hard | no | Each choice is a change of a workflow, a task or a version, and a later pull request can undo it |
| visible | yes | `mu version` shows `-dev`, and the notes decide the number of a release |
| breaks | yes | A push to `main` no longer always runs macOS |

## Walkthrough

- `mu version` of a build from `main` shows `mu 0.2.0-dev (<commit> <date>)`.
- The owner runs `changie batch auto`, `changie merge` and `cargo update --workspace`, and opens the pull request of the release. CI runs the job `rust` on Linux and on macOS.
- The owner merges it. CI runs both systems for the push. The owner tags that commit, and the gate finds the macOS job on it.
- A pull request sets `0.2.1-dev`.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A platform difference with no condition in the text no longer shows on `main` after its merge | accepted | It shows at the latest in the pull request of the release, before a tag exists |
| R2 | A version with no `-dev` stays in `Cargo.toml`, and the release commit is only text again | designed-out | C6, and the gate still refuses a release with no macOS check |
| R3 | The owner tags a later commit whose check ran on Linux only | accepted | The gate refuses it, as the page contributing/changelog says to tag the merge commit |

## Attack

| check | looked at | found |
|---|---|---|
| premise | C3, C5, A2, A4 | none |
| old-data | The newest version file is `v0.1.0`, and `Cargo.toml` holds `0.2.0` | none |
| evidence | A1 to A4 | none |
| cells | C1 to C7 | none |
| undecided | Walkthrough, R1 to R3 | none |
| unasked | C6: it keeps C3 true | none |
| prior-art | No row, because no trigger asks for a search | none |
| contradiction | C3 and A2 | none |

## Objections

None.

## Not yet specified

None.
