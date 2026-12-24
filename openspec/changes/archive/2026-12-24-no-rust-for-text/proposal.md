# Proposal

## Why

A change of one Markdown file in the root compiles and tests the workspace on two systems for the pull request, and one more time after the merge. The owner sees no good reason for a Rust build of any sort for a change of text content. Half of the last 60 commits on `main` changed only such files. Issue #811 tracks the change.

## What Changes

- One list, the skipped paths, says which files cannot start a Rust build: `openspec/changes/`, `openspec/specs/`, `architecture/`, `docs/`, `.changes/` and each `*.md` file. The CI workflow, the checkout of its job `rust` and the hook before a push hold the same list. The read paths, which were exceptions for tests that read a page, go away.
- A push to `main` uses the same list. Each commit on `main` keeps its own check, and no later push cancels it.
- One TOML file holds the default keys of the client. The client reads its keymap from it.
- A Node script writes the four tables of default keys in the client guide from that file. `mise run docs:check` fails if a table is not current. The two Rust tests that compared the tables with the code go away.
- The gate of a final release goes back to the newest commit of `main` that ran the job `rust`, and refuses the release unless that commit passed. A release commit usually changes only text, so its own check says nothing about the code.
- **BREAKING** for contributors, not for a user of `mu`: some requirements and their tests go away. These are the tests of the decision pages of spikes, of a heading on the page on spikes, of the entry of the first version in `CHANGELOG.md`, and of the settings of Changie. A review covers these things.
- The test of the program that makes the pictures of the site becomes a Python test beside that program, and `mise run docs:check` runs it. pytest runs the Python tests of the project, and a new Contributing page says how to write a script and its test.
- The Contributing pages, the OpenSpec configuration and a pointer for agents say that no Rust test reads a file under a skipped path. The design holds two instructions for CodeRabbit with the same rule.

Choices that the owner notices in use:

| Choice | Value |
|---|---|
| A pull request that changes only skipped paths | No job `rust`. `ci-ok` passes when the other jobs pass |
| A merge of such a pull request | No job `rust` on `main` |
| Two code merges in a short time | Both runs go to their end, so the second one can wait for the macOS runner |
| Several pushes to one pull request | A new push cancels the older run, as now |
| A push of only skipped paths from a machine | The hook skips `mise run check`, as now for the four directories |
| A test that opens a file under a skipped path | It passes on a machine and fails in CI, because the file is not in the checkout. There is no list of exceptions |
| The default keys | No key changes. Some rows of the guide move, because they follow the order of the file |
| A new default key | One line in `crates/mu-config/src/default-keys.toml`, then `pnpm keys:build` in `docs/` |
| A guide that is not current | `docs:check` fails, names the table and gives the command. The hook before a push runs `docs:check` for a change of the keys file too |
| A final release after a red code commit | The gate refuses it, and names the commit. Correct the code, or run its check again |
| The page of a new spike | Source names the crate and the commands, and no issue and no pull request. The nine old pages stay as they are |
| The settings of Changie | Only a review checks them |
| The instructions for CodeRabbit | The owner adds them in the web editor of the settings. The YAML of the settings does not take them. Then the agent makes sure that the save changed nothing else |
| A new test of a Python script | It uses pytest, which `mise.toml` pins and `mise` installs. The tests of the project skills keep `unittest` until issue #821 |
| Text files that still run Rust | `LICENSE`, `openspec/config.yaml` and each other file outside the list |
| Untested | The new filter on a push to `main`, until the first merges after this change |

Where the change differs from the convention of the field: the usual path filter runs every check on the default branch. This project skips there too, and gives each commit its own run in exchange. A program with generated key tables usually compares them in its own build. This project compares them in the check of the documentation.

Not in the change:

- An edit of the title or the description of a pull request, which also starts the job `rust` (#812). A safe fix needs a second required check.
- A change of the rules of `main`.
- The column "Default keys" of the page on the commands. People write it, and a review checks it, as now.
- The other requirements on the content of a page. No test reads those pages.
- The workflows of the releases and of the live games. No file under the skipped paths starts them.
- An edit of the old decision pages of spikes.

The change adds, renames and removes no command and no `mu` verb, so the command reference, the glossary and the dictionary stay.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `developer-workflow`: the skipped paths have no exceptions and apply to a push to `main`, each commit on `main` keeps its check, and the hook checks the documentation for a change of the keys file. The requirements on the decision pages of spikes and on the settings of Changie go away.
- `client-config`: one file holds the default keys, and the check of the documentation compares the tables of the guide with it. The requirement on the content of the guide goes away.
- `release`: a final version also needs a passed Rust check of the newest commit that needed one.

## Impact

- CI and hooks: `.github/workflows/ci.yml`, `hk.pkl` and `mise.toml`.
- Crates: `mu-config` (the file and its reader) and `mu-tui` (the keymap). No API, no stored data and no new crate.
- Releases: a Python script in `scripts/`, the task `release:gate`, and `uv` as a tool of the project and of the two jobs that run the gate.
- Documentation site: the test of the pictures in `docs/pictures/`, a script in `docs/keys/`, and `smol-toml` as a direct development dependency. It is in the lock file already.
- Tests: `crates/mu-cli/tests/spike_records.rs` and `crates/mu-cli/tests/pictures_task.rs` go away. pytest is a new tool of the project. `repo_config.rs`, `changelog.rs`, `support/mod.rs` and `crates/mu-tui/tests/keymap.rs` get smaller.
- Rules: the pages on the build, the changelog, the spikes, the review and the scripts, `openspec/config.yaml`, `.claude/rules/crate-tests.md` and `.claude/rules/script-tests.md`.
- Order: pull request #809 edits `repo_config.rs`, `release_tasks.rs`, `support/mod.rs`, `hk.pkl`, `mise.toml`, the workflows `release-start.yml` and `release-verify.yml`, and the pages on the build and the changelog. Pull request #808 edits `support/mod.rs`, two files of `mu-config` and the client guide. So the implementation starts after both merge.
- No change note, because a user of `mu` sees no difference.
