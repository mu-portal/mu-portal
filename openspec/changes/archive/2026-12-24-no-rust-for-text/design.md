# Design

## Context

See `proposal.md` for the reason, and `explore.md` for the choices of the owner and the facts, which this file names as F1 to F27. These facts shape the design:

- Three places hold the list of paths now, and a Rust test compares them. The list has exceptions, the read paths, for tests that read a page (F1, F10).
- All pushes to `main` share one concurrency group, so a push of text cancelled the check of a feature commit (F5).
- For a push, the filter action compares the commit before the push with the commit that is checked out (F21).
- The default keys are Rust code in `crates/mu-tui/src/keymap.rs`, and their order counts, because the client shows the first key of an entry (F14).
- The built-in types of worlds show the pattern for data in the binary: a TOML file, `include_str!` and a `LazyLock` (F25).

Pull requests #808 and #809 edit files of this change (F18, F19). The implementation starts after both merge, and it reads the merged state first.

## Goals / Non-Goals

**Goals:**

- One rule with no exceptions, which a path alone decides.
- A code commit on `main` never loses its check to a later push.
- The default keys have one source, and a check with no Rust keeps the guide equal to it.

**Non-Goals:**

- A faster Rust check for a change of code.
- A decision that reads the content of a file, for example a change of only comments in a Rust file.
- A different keymap. No default key and no order of keys changes.

## Decisions

### D1: One list, with no exceptions

`hk.pkl` holds the list as `skippedPaths`, and `readPaths` goes away:

```pkl
local skippedPaths = List("openspec/changes/**", "openspec/specs/**", "architecture/**", "docs/**", ".changes/**", "**/*.md")
```

The job `affected` holds one filter in place of `other` and `read`:

```yaml
filters: |
  rust:
    - '**'
    - '!openspec/changes/**'
    - '!openspec/specs/**'
    - '!architecture/**'
    - '!docs/**'
    - '!.changes/**'
    - '!**/*.md'
```

Its output is `${{ steps.filter.outputs.rust != 'false' }}`. The sparse checkout of the job `rust` holds `/*` and then the same six exclusions. The three pattern languages match the same files (explore.md, A2).

The condition of the step `check` in `hk.pkl` loses its last part, the comparison of the read paths. The rest of the condition stays.

The checkout enforces the rule on tests: a test that opens a skipped file fails in CI. A test that lists a directory and finds nothing can pass, so a review covers that case.

The alternative was a list of file types, such as each `*.md` and `*.mdx`. Rejected, because the four directories also hold pictures, scripts of the site and diagram files, which cannot break Rust either.

### D2: A push to main uses the list and keeps its own run

The filter step loses its `if`, so it runs for a push too. It gets no input `base` and no input `ref`. The input `base` with `github.event.before` is wrong: a pull request event has the same field with another meaning, so a code change could skip the check. A comment in the workflow says this.

If the filter fails, the job `affected` fails, and so does `ci-ok`. This stays as it is.

The concurrency group becomes:

```yaml
concurrency:
  group: ci-${{ github.event_name == 'push' && github.sha || github.ref }}
  cancel-in-progress: true
```

Each commit on `main` has a group of its own, so nothing cancels or replaces its run. A pull request keeps its group by ref, and a new commit cancels the older run.

The alternative was `cancel-in-progress: false` for `main` with one group. Rejected, because GitHub keeps only one waiting run in a group and drops the older one.

The commit of a release usually changes only `CHANGELOG.md` and `.changes/`, because `Cargo.toml` holds its version already (F28). So its run skips the job `rust`, and its green `ci-ok` says nothing about the code. D9 closes this gap.

### D3: The default keys are a TOML file in mu-config

`crates/mu-config/src/default-keys.toml` holds the table `[keys]` and the tables `[keys.modal]`, `[keys.completion]` and `[keys.arrange]`, in the form of a client layer. The rows stand in the order in which the code binds them now. The rows of the leader sequences and of the wheel come last, as in the code.

`mu-config` gets a module that reads the file one time with `include_str!` and a `LazyLock`. Its function gives the bindings of a key context as a list in the order of the file. It uses `check_keys`, so the file follows the rules of a layer. `check_keys` takes each iterator of key and entry instead of only a sorted map. The callers with a map stay as they are.

`key_tables` in `layer.rs` maps the name of a table to its key context now, and refuses each other table. It takes a sorted map, so the reader cannot call it. The mapping and its error move into a function of their own, and both `key_tables` and the reader call it.

As in `builtin.rs`, one function takes the text and returns a `Result`, and the `LazyLock` calls it with the file. The function refuses the value `none`, a table that is no key context, each other key at the top level, and a text with no `[keys]`. The file is a part of the binary, so a bad file is a mistake of a contributor and not of a user. The `LazyLock` panics with the reason, and the tests of `mu-config` read the whole file, so such a build does not pass the check.

In `mu-tui`, `Keymap::default_of` builds each keymap from this list. `Keymap::default`, `modal`, `completion` and `arrange` stay as names for it, because the tests and the model use them. The code that binds each key, `DEFAULT_SEQUENCES` and the helpers that only this code uses go away. `mu-tui` gets no new dependency.

To prove that no key changes, the builder prints the chords, the wheel steps and the sequences of the four keymaps in order, before and after the move, and compares the two outputs. The print is not committed. The existing tests on default keys stay, except the two that read the guide and the one that compares the sequences with `DEFAULT_SEQUENCES`.

The alternative was a Rust program that writes a second committed file, which the Rust job then compares. Rejected by the owner. It keeps two forms of the keys in the repository.

### D4: A Node script writes the tables of the guide

`docs/keys/tables.mjs` reads the TOML file with `smol-toml` and the guide `docs/src/content/docs/guides/client.md`. The guide has one place for each key context, in the part "Default keys":

```md
<!-- default keys: keys.modal -->

| Key | Entry |
|---|---|
| `esc` | `modal-close` |

<!-- end of default keys -->
```

The script replaces what stands between the two comments, and nothing else. A place that does not end before the next one starts is an error, so the script never takes in the text between two tables. The name in the comment is the path of the table in the TOML file. People still write the sentences around the tables.

- `pnpm keys:build` writes the guide.
- `pnpm keys:check` compares the guide with a fresh build, and ends with an error such as `guides/client.md: the table of keys.modal is not current, run pnpm keys:build`.
- `pnpm keys:test` runs the tests of the script on made-up texts.

The task `docs:check` runs `keys:check` and `keys:test` beside the checks of the brand, which have the same form. `smol-toml` becomes a development dependency of the site. The builder reads its current documentation first.

The step `docs` of the hook before a push gets the path of the TOML file in its glob. In CI the job `docs` runs for each change, so it needs no edit.

The alternative was a component that reads the TOML file while the site builds, so that no table is in the repository. Rejected, because a reader on GitHub would see no table, and the owner chose tables that a check compares.

### D5: The tests that read a page or prove a tool go away

| Test | What happens |
|---|---|
| `crates/mu-cli/tests/spike_records.rs` | The file goes away. The helpers `h2_sections` and `h2_headings` go with it |
| `design_rules_cover_spikes` | The part that reads the page on spikes goes away. The part that reads `openspec/config.yaml` stays |
| `the_changelog_holds_the_first_version`, `a_test_version_is_a_version_of_the_changelog` | Go away |
| `a_merge_writes_the_workspace_version`, `no_kind_raises_the_major_number` | Go away. They run Changie to prove a setting |
| `the_notes_check_takes_a_good_tree`, `the_notes_check_refuses_a_bad_tree` | Stay, because `lint:changes` is a script of the project. Their tree has the real `.changie.yaml` and a made-up header, version file and changelog |
| `a_change_that_a_user_sees_needs_a_note` | Stays, without the row that reads the pull request template. Another row covers its text |
| `the_guide_lists_every_default_key`, `a_chord_names_each_key_of_the_guide` | Go away. The second one becomes a test over the keys of the default keymaps |
| `crates/mu-cli/tests/pictures_task.rs` | Becomes `docs/pictures/test_make.py` by D10. It tests a Python program under `docs/`, so its Rust form needs an exception to the list |

The boundary test of the spikes stays, because it reads code and manifests.

The other requirements on the content of a page stay in the specs, and review alone covers them, as now: "The documentation covers the signed build", "The documentation states the rules of the notes", "The OpenSpec rules point to the pages that own them" (its scenario on the pages) and "The pages state the agreed rules" in `developer-workflow`, "The guide of the client names the stream of the echo" in `client-config`, "The guide of the layouts describes the tables" in `client-layout`, the guide scenario in `mux-commands`, the page scenario in `live-games`, and the page requirements of `brand`, whose checks are Node and Python.

### D6: The pages state the rule one time

`docs/src/content/docs/contributing/build.md` owns the rule:

- "What the tests cover" gets the rule: a Rust test opens no file under a skipped path, no test proves that a document holds some text, and no Rust test compares a text with the code. If a text must follow the code, a script generates it, and `docs:check` compares it. A review covers the rest.
- "Changes that skip the Rust check" lists the skipped paths, and says that a push to `main` uses the list and keeps its run. The read paths go away.
- "A test that reads a new file" goes away. One sentence says why a test that opens a skipped file fails in CI, and that the answer is to remove the test.
- The table of the hooks and "Check the documentation site" name the keys file and the tables. The hook table also gets the task `test:scripts`.

The other places point to it or change with it:

- `contributing/changelog.md`: "What stops a release" gets the new refusal of D9 and what to do about it. The sentence about a merge that cancelled the check goes away. A review checks the settings of Changie.
- `contributing/spikes.md`: a review checks the decision page. Source holds the crate and the commands. The names of the removed tests go away.
- `contributing/review.md`: the table of the settings gets a row for the instructions, and a part that says what the two texts are for.
- `openspec/config.yaml`: the paragraph "Tests" of the context says that no Rust test reads a file under a skipped path, and names the part of the page. The rule for specs says that a requirement on the content of a document is not written. The rule for tasks names the skipped paths.
- `.claude/rules/crate-tests.md`: a pointer for `crates/*/tests/**`, with no copy of the rule: "Before you add or change a test that opens a file of the repository, read the part "What the tests cover" of `docs/src/content/docs/contributing/build.md`."

The pages name no issue, no pull request and no version of a tool.

### D7: Two instructions for CodeRabbit

The settings of the repository have version 3, whose YAML takes no path instructions. The owner adds the two texts in the web editor of the repository settings, under "Path instructions". The build page is already a guideline for `crates/**`, so the texts do not repeat its rule. They say what to flag and what not to flag.

A save of the settings form stores a value for every setting in version 2, and the documentation does not say what the editor of version 3 does (F30). So the agent reads the stored settings of the repository before and after the save, through the CodeRabbit MCP server, which only reads here. If the save changed more than the two instructions, the owner takes the save back, and the texts go into `.coderabbit/instructions/` in place of the web editor. A file there changes no setting.

First instruction. Id: `no-test-of-text`. Name: `No Rust test of a text`. Paths: `crates/**/*.rs`.

```text
Apply the part "What the tests cover" of `docs/src/content/docs/contributing/build.md`. Flag a test, a test helper or an include that does one of these things:

- It opens or lists a file under one of the `skippedPaths` of `hk.pkl`.
- It checks that a page, a note or a spec holds some text, a heading, a link or a table.
- It compares a text that people write with the code.
- It runs a tool that the project does not own, to prove a setting or the behavior of that tool.

Name the file that the test reads. Propose to remove the test, because a review covers the text. If the text must follow the code, propose to generate it and to compare it in `mise run docs:check`.

Do not flag a test that reads a configuration file outside `skippedPaths`, such as `mise.toml` or a workflow. Do not flag a test that writes its own made-up file into a temporary directory. Do not ask for a new test of a document.
```

Second instruction. Id: `no-rust-for-text`. Name: `No Rust build for a change of text`. Paths: `.github/workflows/**` and `hk.pkl`.

```text
Apply the part "Changes that skip the Rust check" of `docs/src/content/docs/contributing/build.md`. Flag a change that does one of these things:

- It adds an exception to `skippedPaths`, or changes one of the three copies of the list and not the others.
- It adds a job, a step or a workflow that compiles Rust for a change of only `skippedPaths`.
- It lets the job `affected` skip the job `rust` for an answer that is missing or uncertain.
- It gives the filter step an input `base` or `ref`, or a condition that leaves out a push to `main`.
- It lets a later push to `main` cancel or replace the run of an earlier commit.

Do not ask to run the Rust check for a change of text to be safe. Do not flag the workflows of a release, which build for a tag or for a change of the release files.
```

The alternative was a Markdown file for each text in `.coderabbit/instructions/`. It works with version 3 too. Rejected, because the settings of the project are in the web interface, and an earlier change decided against files there.

### D8: What enforces each rule

| Rule | Enforced by |
|---|---|
| The three lists are equal | The test `one_path_list_decides_the_skip` |
| The skip follows the decision, also for a push | The test `ci_skips_rust_by_the_decision_only` |
| Each commit on `main` keeps its run | A test in `repo_config.rs` that reads the concurrency group |
| No test opens a skipped file | The checkout of the job `rust` |
| No test proves the text of a document or the behavior of a tool | Review, with the instruction of D7 |
| The tables of the guide are current | `keys:check` in `docs:check`, in CI and before a push |
| The keys file follows the rules of a layer | A test in `mu-config` |
| A final release has a passed Rust check | The task `release:gate`, two times for each release |
| The runner of the pictures keeps its programs away from the caller | `docs/pictures/test_make.py` in `docs:check` |
| The pages and the OpenSpec rules state the rule | Review |
| The settings of Changie and the texts in CodeRabbit | Review |

The change adds no entry point, no exit point and no seam, so it needs no spans and no metrics.

### D9: The gate of a release looks for the Rust check

The task `release:gate` keeps its questions. For a final version it then runs `uv run --script scripts/rust_check.py`, with the commit and the repository in the same variables as now. The script asks GitHub for the commits of `main` up to the release commit, and follows the first parent of each one. For each commit it reads the check runs:

| The check runs of the commit | What the script does |
|---|---|
| Each run of `rust` passed | It ends, and the release goes on |
| `rust` is skipped, and `affected` passed | It goes to the parent |
| Anything else: a run of `rust` that failed, was cancelled or still runs, no check runs, or an `affected` that did not pass | It fails and names the commit |

So a mistake or a missing answer always stops the release. The script reads up to 100 commits, and fails if none of them ran the job. It knows the jobs by the names `affected` and `rust`, because a skipped matrix job has one check run with the name `rust (${{ matrix.os }})` (F29). If somebody renames a job, the script finds no run and fails.

The script is Python with inline metadata and no dependencies, as `audit.py` of the skill `tracking-audit` is. It calls `gh`. Its tests replace the function that calls `gh`, and need no network. They use pytest, by D10. A task `test:scripts` runs them, and a step of `hk.pkl` calls the task for `scripts/**`, as for the audit skill. So CI runs them in the job `hooks`.

`mise.toml` pins `uv`, where Renovate sees it. The two jobs that run the gate install no tool now. They get `install_args: uv` in place of `install: false`, and `cache: false`, so that a job of a release reads no cache. The Python of the runner is new enough for the script.

The rest of the gate stays in the shell task, because this change needs only the new question. The alternatives were a step on the page, which nothing enforces, and a run of the job `rust` for a change of `CHANGELOG.md`, which would be an exception to the skipped paths.

### D10: pytest runs the tests of the Python scripts

The program that makes the pictures of the site came to `main` while this change was in work, with a Rust test that opens files under `docs/`. The owner chose to write that test in Python beside the program, and asked for a page that says how to write such a test.

- `docs/pictures/test_make.py` covers what the Rust test covers: no program of a run gets a variable or a file of the caller, each `mu` uses the files of its own machine, and no file is copied after a `mu` failed. It runs the command of the task `docs:pictures` with stand-ins for `mu`, `vhs` and `ffmpeg`.
- `docs:check` runs it, so the job `docs` and the hook before a push do too.
- `scripts/test_rust_check.py` has the same form, so the project has one form for new Python tests.
- `mise.toml` pins pytest as `pypi:pytest`. mise installs it with `uv` and the pinned Python, and Renovate reads the pin. `pytest.toml` holds the settings.
- The page `contributing/scripts.md` says how to write a script and its test. `.claude/rules/script-tests.md`, the context in `openspec/config.yaml` and the page on the build point to it.

The tests of the project skills `tracking-audit` and `brand-compliance` keep `unittest` in this change. A requirement of this repository names the command for the first one. Issue #821 moves both to pytest.

The alternatives were an exception to the list, which the requirement "One list of paths has no exceptions" forbids, and `unittest`, which has no fixtures and no parameters for a test.

## Risks / Trade-offs

- [A text commit on `main` has a green `ci-ok`, although an older code commit failed] → The red result stays on the code commit, and nothing cancels it. The gate of a release goes back to that commit (D9).
- [Two quick code merges wait for the one macOS runner] → Accepted by the owner. Text merges no longer use the runner.
- [A mistake in the move of more than 100 default keys] → The comparison of the keymaps before and after, and the tests on default keys that stay.
- [A wrong setting of Changie shows only at a release] → Accepted by the owner. `dist` refuses a tag that differs from the version in `Cargo.toml`, before anything goes out.
- [GitHub does not answer the script] → The gate fails, and the owner starts the failed job again.
- [Someone edits a table by hand] → `docs:check` fails, and names the command.

## Migration Plan

One pull request holds the change. The tests of the pages go away in the same pull request as the read paths, because the checkout of the job `rust` no longer has those files. To take the change back, revert the pull request. Then the owner removes the two instructions from the settings of CodeRabbit, because they would flag the tests that come back. No stored data and no setting of GitHub changes.

## Requirement map

| Requirement | Decision |
|---|---|
| Each commit on main keeps its own check | D2 |
| A push of the default keys checks the documentation | D4 |
| Change notes are checked | D5 |
| One list of paths has no exceptions | D1 |
| CI skips the Rust job for a change of only skipped paths | D1, D2 |
| The Rust job has no skipped file | D1 |
| The push hook skips the Rust check for a push of only skipped paths | D1 |
| One file holds the default keys | D3 |
| The documentation check compares the tables of the default keys | D4 |
| A final version needs a passed Rust check | D9 |

## Reuse

- The keys file and its reader `crates/mu-config/src/default_keys.rs` (new) follow `crates/mu-core/src/world/builtin.rs`: TOML in the crate, `include_str!` and a `LazyLock`. The data is `crates/mu-config/src/default-keys.toml` (new).
- The check of the keys file is `check_keys` in `crates/mu-config/src/layer.rs`. The mapping of a table to its key context comes out of `key_tables` in the same file, and both callers use it.
- The script `scripts/rust_check.py` (new) and its tests `scripts/test_rust_check.py` (new) follow `.agents/skills/tracking-audit/audit.py`. The tests use pytest, by D10.
- The test `docs/pictures/test_make.py` (new) takes the cases and the stand-ins of `crates/mu-cli/tests/pictures_task.rs` (removed).
- The keymaps stay in `crates/mu-tui/src/keymap.rs`. They bind each key with its method `bind_sequence`, which takes chords, wheel steps and sequences already.
- The script `docs/keys/tables.mjs` (new) follows `docs/brand/build.mjs` and `docs/brand/check.mjs`: a build, a comparison with the committed file, and an error that names the command.
- Its tests `docs/keys/test/tables.test.mjs` (new) follow `docs/diagrams/test/pairs.test.mjs`.
- The tests of the lists, the decision and the hook stay in `crates/mu-cli/tests/repo_config.rs`.
- The pointer `.claude/rules/crate-tests.md` (new) stands beside the rules file that pull request #808 adds. So does `.claude/rules/script-tests.md` (new).
- The file `crates/mu-cli/tests/spike_records.rs` (removed) has no successor.

## Invariants

- I1: A file outside the skipped paths starts the job `rust`, in a pull request and on `main`. Enforced: `.github/workflows/ci.yml`. Test: `one_path_list_decides_the_skip` and `ci_skips_rust_by_the_decision_only`.
- I2: A missing or failed decision never gives a green `ci-ok` with a skipped job `rust`. Enforced: `.github/workflows/ci.yml`. Test: `ci_skips_rust_by_the_decision_only` and `ci_ok_covers_every_job`.
- I3: No two commits on `main` share a concurrency group. Enforced: `.github/workflows/ci.yml`. Test: `each_commit_on_main_keeps_its_run`.
- I4: The client binds exactly the keys of the file, in its order. Enforced: `crates/mu-config/src/default_keys.rs`. Test: `the_reader_keeps_each_row_of_the_file`, which parses the file a second time with the crate `toml`, and `the_default_keymaps_hold_the_keys_of_the_file`.
- I5: The script changes no line of the guide outside its places. Enforced: `docs/keys/tables.mjs`. Test: `the text around a table stays`.
- I6: A final release never goes out while the newest commit that needed the Rust check has not passed it. Enforced: `scripts/rust_check.py`. Test: `test_the_last_rust_check_did_not_pass` and `test_a_commit_with_no_decision`.

## Not covered

- A change of only the title or the description of a pull request still starts the job `rust` (#812).
- A text file outside the list, such as `LICENSE` or `openspec/config.yaml`, starts the job `rust`. A Rust test reads `openspec/config.yaml`, and `LICENSE` changes almost never.
- A change of only comments in a Rust file starts the job `rust`, because the documentation build and the format check read comments.
- A test that lists a skipped directory and accepts an empty list passes in CI. A review covers it.
- A default key whose name is only a digit stands at the start of its table in the guide, because JavaScript sorts such keys first. No default key has such a name now, and the check still compares the same order.
- A default key with a backtick. No default key has one, and the script refuses it with an error.
