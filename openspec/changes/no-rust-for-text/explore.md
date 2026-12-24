---
name: no-rust-for-text
mode: full
status: adopted
recall: done
---
# Exploration: no-rust-for-text

## Problem

Question: Which rule, lists and tests make sure that a change of only text content starts no Rust build, in a pull request, in a push to `main` and in the hook before a push?

Why: The owner merged a change of one Markdown file in the root, and CI compiled and tested on two systems for the pull request and one more time for the push. The owner says that no text content change has a good reason to do a Rust build of any sort.

If nothing is done: Each text change outside the four skipped directories, and each merge of any text change, costs a Rust build. New tests that read pages add more read paths, because the page on the build teaches it.

- K1: The owner decided the four tests that read a page: the tables of the default keys are generated from the keymap, and the tests of the spike records, of the spikes page and of the first version in the changelog go away.
- K2: No Rust test compares a written table with the code, also not to prove that a generated table is current.
- K3: `ci-ok` stays the one required check, and it accepts a skip of `rust` only if the job `affected` decided it.
- K4: A page under `docs/` names no issue, pull request, project or commit.
- K5: Two changes in progress do not edit the same files.
- K6: The rule speaks of one list of paths, the skipped paths, and not of documents.

## Parts

- The list of the skipped paths and the three places that hold it
- The push to `main` and the cancellation of runs
- The tests that read a file under a skipped path
- The source of the default keys and the generator of the tables
- The specs that hold requirements about pages
- The places that state the rule: the build page, the OpenSpec configuration, CodeRabbit and a pointer file

## Facts

| id | fact | source |
|---|---|---|
| F1 | The job `affected` skips `rust` for changes under four directories only, and three read paths under `docs/` run it again | `.github/workflows/ci.yml`, `hk.pkl` |
| F2 | The filter step runs only for a pull request, so a push to `main` always runs `rust` | `.github/workflows/ci.yml`, step `filter` |
| F3 | 30 of the last 60 commits on `main` change only files under the new list | `git log -60 origin/main` with `git diff --name-only` for each commit, 2026-12-23 |
| F4 | A run of the job `rust` on `main` took 10 to 22 minutes on Linux and 3 to 5 minutes on macOS | `gh api repos/mu-portal/mu-portal/actions/runs/<id>/jobs`, three runs of 2026-12-23 |
| F5 | A text push cancelled the check of the feature commit `f61b0bb8`, because all pushes to `main` share one concurrency group with `cancel-in-progress` | `gh run list --workflow ci.yml --branch main` |
| F6 | For a push to the default branch, the filter action compares the new commit with the `before` commit of the push. It needs no other input | https://github.com/dorny/paths-filter/blob/ceb8a2b8f2d89434be7ff52d3de7ec3738c5cc9d/src/main.ts |
| F7 | The key of the Rust cache of `main` did not change over text pushes, so such a push saves no new cache | `gh api repos/mu-portal/mu-portal/actions/caches`: the Darwin cache of `main` is of 19:18 UTC and was read at 01:23 UTC |
| F8 | No crate holds a Markdown file. `spikes/README.md` is the only one outside the docs, the root, `.github/`, `.agents/` and `.changes/` | `git ls-files` |
| F9 | No code or test under `crates/` includes a Markdown file with an include macro | `rg` for `include_str!`, `include_bytes!` and `include!` in `crates/` |
| F10 | The tests that open a file under the new list are `keymap.rs`, `spike_records.rs`, `design_rules_cover_spikes`, and in `changelog.rs` each test that uses `notes_tree()`, the test of the first version and one row that reads the pull request template | `rg` for `repo_file`, `repo_root` and `files_under` in `crates/` |
| F11 | The job `hooks` runs `lint:changes` on the real change notes and the real `CHANGELOG.md`, with no Rust | `hk.pkl`, step `changes`; `mise.toml`, task `hooks:check` |
| F12 | The job `docs` runs `docs:check` for each pull request and each push, with no Rust | `.github/workflows/ci.yml`, job `docs` |
| F13 | The check `brand:check` in `docs:check` compares committed exports with a fresh build and names the command to run | `docs/brand/check.mjs` |
| F14 | The order of the default keys matters: `keys_of` gives `enter` before `ctrl+m`, and arrange mode shows the letters before the arrow keys | `crates/mu-tui/src/keymap.rs`, `crates/mu-tui/tests/keymap.rs` |
| F15 | The workspace uses `toml` with `preserve_order`, and `mu-config` depends on it. The type of a client layer holds its keys in a sorted map | `Cargo.toml`, `crates/mu-config/src/layer.rs` |
| F16 | The repository has no Rust generator for documentation | `rg` for xtask, docgen, clap-markdown in the manifests and `mise.toml` |
| F17 | Nine decision pages name an issue and a pull request in Source, because the requirement asks for it | the Source sections of the nine pages in `docs/src/content/docs/decisions/` that name a spike crate |
| F18 | Pull request 809 edits `hk.pkl`, `mise.toml`, `repo_config.rs`, `contributing/build.md` and `contributing/changelog.md`. It does not edit `ci.yml` | `gh api repos/mu-portal/mu-portal/pulls/809/files` |
| F19 | Pull request 808 edits `guides/client.md`, but not the part on the default keys, and no keymap file. It also edits `crates/mu-config/src/layer.rs` and `crates/mu-config/src/lib.rs`, and it adds the first file under `.claude/rules/` | `gh pr diff 808` |
| F20 | The repository has no path instructions in CodeRabbit now, and `contributing/build.md` is already a guideline for `crates/**` | CodeRabbit MCP server, effective configuration, 2026-12-23 |
| F21 | For a push, the filter action takes the commit before from the event and the branch that is checked out as the head. The checkout of a push run puts the commit of the run on that branch. An input `base` with `github.event.before` is wrong, because a pull request event also has that field, with another meaning | https://github.com/dorny/paths-filter/blob/ceb8a2b8f2d89434be7ff52d3de7ec3738c5cc9d/src/main.ts, functions `getChangedFiles` and `getChangedFilesFromGit` |
| F22 | The settings of CodeRabbit for this repository have version 3. The YAML of version 3 takes no path instructions, and a file that sets them fails. The web editor of version 3 and Markdown files in `.coderabbit/instructions/` take them | https://docs.coderabbit.ai/configuration/documents and the effective configuration of the repository |
| F23 | An event `edited` of a pull request starts the whole workflow, also the job `rust`. 25 of the last 150 runs for pull requests repeated a commit | `.github/workflows/ci.yml`; `gh run list --workflow ci.yml --event pull_request --limit 150` |
| F24 | `dist` refuses a release whose tag differs from the version in `Cargo.toml` | `docs/src/content/docs/contributing/changelog.md`, part "What stops a release" |
| F25 | The built-in types of worlds are TOML files in the crate, which `include_str!` puts into the binary and a `LazyLock` reads one time | `crates/mu-core/src/world/builtin.rs` |
| F26 | `check_keys` gives the bindings in the order in which it gets the keys, and its argument is a sorted map now | `crates/mu-config/src/layer.rs` |
| F27 | `smol-toml` is already in the lock file of the docs, because the site framework uses it | `docs/pnpm-lock.yaml` |
| F28 | `Cargo.toml` holds the version of the next release, so the commit of a release changes only `CHANGELOG.md` and `.changes/` | `docs/src/content/docs/contributing/changelog.md`, `Cargo.toml` and `CHANGELOG.md` |
| F29 | GitHub gives a skipped matrix job one check run, with the name `rust (${{ matrix.os }})` and the conclusion `skipped`. A job that ran has one check run for each system | The check runs of merged pull requests, 2026-12-23 |
| F30 | A save of the settings form of CodeRabbit stores a value for every setting. The documentation does not say if a save in the editor of version 3 does the same | https://docs.coderabbit.ai/configuration/web-app |

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The filter gives the files of the pushed commits for a push to `main` | The job `rust` runs too often, or a code push skips it | tested | F6 and the source of the action at the pinned commit. The first text push and the first code push after the merge show it on GitHub | none: the design holds it |
| A2 | The list of paths means the same files for the filter, for the sparse checkout and for git | A change skips Rust although the job would read its file, or the hook and CI decide differently | tested | A test with sample files in the scratchpad: the pattern library of the filter, a sparse checkout with no cone mode and git path specs gave the same files | none: the design holds it |
| A3 | A concurrency group with the commit in its name lets no later push cancel the run of an earlier commit | A code commit on `main` can stay without a check | tested | The GitHub documentation on concurrency: only runs of the same group cancel or replace each other | none: the design holds it |
| A4 | Both TOML readers give the keys in the order of the file | The order of the keys on the screen changes, or the rows of the guide move | tested | The feature `preserve_order` of the crate `toml`, which the workspace turns on. A run of `smol-toml` in the scratchpad: it keeps the order, but a key name that is only a digit comes first | none: the design holds it |
| A5 | No test or build step of the job `rust` needs a Markdown file or a change note after this change | The job `rust` fails in CI for each code change | tested | F8, F9 and F10. The job itself shows it in the pull request, because its checkout has none of these files | none: the design holds it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Which paths are the skipped paths? | `openspec/changes/**`, `openspec/specs/**`, `architecture/**`, `docs/**`, `.changes/**` and `**/*.md`, with the same text in the three places. So no crate holds a Markdown file that a test or the code reads | operator | no | yes | yes |
| C2 | Does a push to `main` use the filter? | Yes. Each commit on `main` gets its own run, and no later push cancels it. A pull request still cancels its older runs | operator | no | yes | yes |
| C3 | What happens to the requirement on the decision page of a spike? | It leaves the spec. The page on spikes keeps the rule for a review, and Source names the crate and the commands, but no issue and no pull request. The nine old pages stay as they are | operator | no | yes | yes |
| C4 | What is the source of the tables of the default keys? | One TOML file in a crate. The client builds its keymap from it, and a Node script writes the tables of the guide from it. `docs:check` fails if the guide is not current | operator | no | yes | yes |
| C5 | What happens to the tests that run Changie on our settings? | They go away, also the one on a test version. A review checks `.changie.yaml`. The operator asked why the project tests Changie at all | operator | no | no | yes |
| C6 | What happens to the tests of our own script `lint:changes`? | They stay, and run on a made-up header, version file and changelog with the real `.changie.yaml`. The row that reads the pull request template goes away | agent | no | no | yes |
| C7 | Does an agent that edits a test get a pointer? | Yes, one short file in `.claude/rules/` for the tests of the crates. It names the part of the build page and holds no copy of the rule | operator | no | yes | yes |
| C8 | Which phase does the change serve? | Phase 2, under its plan issue | operator | no | yes | yes |
| C9 | Does the change cover an edit of the title or the description of a pull request? | No. Issue 812 holds it, because a safe fix needs a second required check | operator | no | yes | yes |
| C10 | Which crate holds the file of the default keys? | `mu-config`, beside the names of the entries and the check of a key table. The file has the form of the table `[keys]` of a client layer | agent | no | no | yes |
| C11 | In which order does the guide show the keys? | In the order of the file, which is the order in which the client binds them now. So some rows of the guide move, and no key changes | agent | no | yes | yes |
| C12 | How does a contributor update the guide? | `pnpm keys:build` in `docs/`. `docs:check` names this command if a table is not current, and the hook before a push runs `docs:check` for a change of the file of the keys | agent | no | yes | yes |
| C13 | Where do the two instructions for CodeRabbit go? | In the web editor of the settings, by the operator. The YAML of version 3 does not take them, and the settings of the project are in the web interface | agent | no | yes | yes |
| C14 | When does the implementation start? | After the merges of pull requests 808 and 809, because each of them edits files of this change | agent | no | yes | yes |
| C15 | What happens to the other requirements on the content of a page? | They stay, and review alone covers them, as now. No test reads those pages | agent | no | no | yes |
| C16 | Does the script also write the key column of the page on the commands? | No. A review covers it, as now | agent | no | yes | yes |
| C17 | How does a final release make sure that the Rust check passed? | The gate goes back from the release commit to the newest commit of `main` that ran the job `rust`, and refuses the release unless it passed. A Python script under `uv` does it. The plan review found the gap | operator | no | yes | yes |

## Options

| choice | option | depends on | source |
|---|---|---|---|
| C4 | One data file that the client and a Node script read | A4 | F15, F25, F27 |
| C4 | The keys stay in Rust code. A Rust program writes a second committed file, and the Rust job compares it | none | the generator `xtask docgen` of the Helix editor |
| C2 | A push to `main` uses the filter, and each commit has its own run | A1, A3 | F5, F6 |
| C2 | A push to `main` always runs Rust | none | the state before the change |
| C13 | Markdown files in `.coderabbit/instructions/` of the repository | none | F22 |
| C13 | The web editor of the settings | none | F22 |

## Stored names

None.

## Prior art

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | Skip a job by the changed files, with one required check that accepts the skip | adopt | paths filter on a push to the default branch | https://github.com/dorny/paths-filter/blob/ceb8a2b8f2d89434be7ff52d3de7ec3738c5cc9d/src/main.ts | The project uses the action already. It compares the commits of a push with no more input |
| P2 | Keep the tables of default keys in the documentation in step with a terminal program | borrow | Rust terminal application generate default keybindings documentation table from code, committed file checked in CI | https://github.com/helix-editor/helix/blob/master/xtask/src/docgen.rs, https://github.com/helix-editor/helix/blob/master/.github/workflows/build.yml, https://github.com/zed-industries/zed/tree/main/assets/keymaps | Helix generates committed tables and compares them in CI, but in a Rust job. Zed keeps its default keys in data files. The change takes the committed tables of the first and the data file of the second, so that the comparison needs no Rust |
| P3 | Read TOML in a Node script | adopt | none needed: it is in the lock file | https://github.com/squirrelchat/smol-toml | License BSD-3-Clause, last release in October 2026, and the site framework uses the same release |

## Walkthrough

1. A contributor corrects a sentence in `README.md`, commits and pushes. The hook before the push says that the step `check` is skipped, because its condition is false. No Rust build runs.
2. The pull request runs `affected`, `docs`, `hooks` and `commits`. The job `rust` shows as skipped, and `ci-ok` passes.
3. The owner merges. The run on `main` compares the commits of the push and skips `rust` too. The run of the code merge from two minutes before goes on to its end.
4. Another contributor gives `editor-redo` a second default key. They add one line to the file of the default keys and push. The hook runs `mise run check`, because the file is in a crate, and `mise run docs:check`. The second one fails: `guides/client.md: the table of [keys] is not current, run pnpm keys:build`.
5. They run the command in `docs/`. One row appears in the guide. They commit it, and both checks pass.
6. An agent opens a file under `crates/mu-cli/tests/`. The pointer tells it to read the part "What the tests cover". So it writes no test that reads a page.
7. An agent writes such a test all the same. It passes on the machine. In CI the file is missing, so the job `rust` fails. The page on the build says that the test goes away. CodeRabbit flags it in its review.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A text push to `main` hides a code commit whose check did not end | designed-out | C2: each commit has its own run, so the result stays on the code commit |
| R2 | A release commit changes only the changelog and the notes, so its `ci-ok` is green with no Rust check, although the last code commit failed | designed-out | C17: the gate of a release goes back to the newest commit that ran the job `rust` |
| R3 | The move of the default keys changes a key or the order of the keys that the client shows | designed-out | The builder prints each keymap before and after the move and compares the two. The tests on default keys that exist stay |
| R4 | Two quick code merges wait for the one macOS runner of the project | accepted | The operator chose C2 with this effect. Before, the second merge cancelled the first |
| R5 | Nothing finds a wrong setting of Changie before a release | accepted | C5. `dist` refuses a tag that differs from the version in `Cargo.toml`, F24 |
| R6 | A later change adds a crate README that the code includes, and it builds on each machine but not in CI | designed-out | The checkout of the job `rust` has no Markdown file, so the first pull request with it fails |

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A5, C1 to C16. No stored data has a name here. The file of the default keys is source code, and the client layers of a user keep their form | none |
| old-data | The nine decision pages of spikes keep their numbers by C3. The caches of `main` stay, F7 | none |
| evidence | Each operator row against the answers in the conversation. C5 came as a question of the operator, and the row says so. A1 against the source of the action | O1 |
| cells | C1 to C16: each one is a file of the repository or a web setting, so a commit or an edit takes it back | none |
| undecided | Walkthrough steps 1 to 7, the parts and R1 to R6 | O2 |
| unasked | C4 and C7 are in the issue. C9 took the edit of a title out | none |
| prior-art | P1 to P3 and their sources | none |
| contradiction | C2 and the sentence of the build page that a push to `main` always runs Rust because of the caches; C1 and R5; K2 and C12 | O3 |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | A1 | A builder who sets the input `base` to `github.event.before` gets a wrong answer for each new push to a pull request, because that event has the same field. Then a code change can skip Rust | fixed | F21 states it, and the design forbids the inputs `base` and `ref` | no |
| O2 | C12 | The hook before a push runs `docs:check` only for files under `docs/` and `architecture/`, so a change of the keys file alone reaches CI with an old guide | fixed | C12 adds the file to the glob of the hook | no |
| O3 | C2 | If main skips Rust, the caches for pull requests could go stale | refuted | F7: a text push has the same cache key, so it saves no new cache. The next code push builds an evicted cache again | no |

## Not yet specified

None.
