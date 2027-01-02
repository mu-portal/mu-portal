---
name: computed-dev-version
mode: short
status: adopted
recall: done
---
# Exploration: computed-dev-version

## Problem

Question: How does a build of `mu` show the right development version when `Cargo.toml` holds the last released version?

Why: A person sets the development version by hand after each release, and the number is a guess that a later note can make wrong (issue 1265).

If nothing is done: A build of `main` shows `0.2.1-dev` after a note that makes the next release `0.3.0`.

- K1: The number comes from `changie next` through the environment of mise. No build script copies the rule of Changie.
- K2: A release build shows its plain version.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | Cargo builds the crate again when a variable that `option_env!` reads changes | A build keeps an old version | tested | A probe crate printed `a`, then `b`, then `None` with three values of `MU_VERSION` | none: a fact of the pinned tool |
| A2 | mise evaluates the `env` of a task only when that task runs | A Changie failure stops other commands, and CI jobs need Changie | tested | mise 2026.12.23: with a bad note, `mise run other` and `mise exec` passed, and only the task with the entry failed | none: a fact of the pinned tool |
| A3 | A release commit still changes a build file, so CI runs macOS | A release goes out with no macOS check | tested | `scripts/rust_systems.py` counts `Cargo.toml`, and `.changie.yaml` writes the new version into it | none: the code holds it |
| A4 | `dist` refuses a tag that differs from the version in `Cargo.toml` | A hand-edited version reaches a release | accepted | The page `contributing/changelog.md` states it. A release was not made to test it | none: the page holds it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | What does a build other than `mise run build` show | The version of `Cargo.toml`, with no `-dev` mark. The build page states it | operator | no | yes | yes |
| C2 | What does a local `mise run build` of a release commit show | The next patch version with `-dev`, because no note is left | operator | no | yes | yes |
| C3 | Does `lint:changes` still check the version in `Cargo.toml` | No. The check and its test go away | operator | no | yes | yes |
| C4 | Where is the entry | In the `env` of the task `build`, not in `[env]` | operator | no | yes | yes |
| C5 | What happens if Changie fails | The task `build` fails with the message of Changie | operator | no | yes | yes |
| C6 | Does a shell get the value, for example through direnv | No | operator | no | yes | yes |
| C7 | What is the name of the variable | `MU_VERSION` | agent | no | no | yes |
| C8 | Does this change build the release script of issue 1159 | No. Its task `release:next` has no work after this change | operator | no | no | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | The change stores no name, key or format. The version text is a value that each build makes new |
| adds | yes | No task of `mise.toml` computes a value with `exec` today |
| hard | no | A revert of one pull request gives the old behavior, and no stored data changes |
| visible | yes | `mu version` shows another text for a build of `main` |
| breaks | yes | `lint:changes` stops checking the version in `Cargo.toml` |

## Prior art

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | Compute a value for one build from the repository | adopt | mise env exec template; mise task env | https://mise.jdx.dev/hooks.html | mise is the tool manager of the project already, and A2 tests the task `env` |

## Walkthrough

1. A developer on `main` after the release 0.2.0, with no note, runs `mise run build` and `target/local/mu version`. It shows `mu 0.2.1-dev (<commit> <date>)`.
2. The developer runs `changie new` with the kind `Added`, then the same two commands. It shows `0.3.0-dev`.
3. `cargo build -p mu-cli` typed by hand shows `mu 0.2.0 (<commit> <date>)`.
4. The owner makes the release 0.3.0. The binary of the release shows `mu 0.3.0 (<commit> <date>)`.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A release binary shows a `-dev` version | designed-out | Only the task `build` sets the variable. The task `release:verify` also compares `mu version --verbose` with the tag and stops the release |
| R2 | A test of the version line fails if the variable is set | designed-out | The test takes the expected version from the same function as `mu` |
| R3 | A hand edit of the version in `Cargo.toml` passes a pull request | accepted | The owner removed the check. `dist` refuses the tag, as A4 says |

## Attack

| check | looked at | found |
|---|---|---|
| premise | C1-C7, A1-A4, `crates/mu-cli/src/build_info.rs` | none |
| old-data | `crates/mu-cli/src/backup_format.rs`, the journal backup fixture | none |
| evidence | A1-A4, the commands that ran, and the answers of the operator in this session | none |
| cells | C1-C8 | none |
| undecided | Walkthrough steps 1-4, R1-R3 | none |
| unasked | C3 and C4 against the Change list of issue 1265 | none |
| prior-art | P1 and its page | none |
| contradiction | C1 against C2, and both against K2 | none |

## Objections

None.

## Not yet specified

None.
