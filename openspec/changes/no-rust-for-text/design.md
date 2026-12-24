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

The gate of a release asks for `ci-ok` of the release commit. That commit changes `Cargo.toml`, so its run has the job `rust`. The page on releases says to tag this commit and no later one.

### D3: The default keys are a TOML file in mu-config

`crates/mu-config/src/default-keys.toml` holds the table `[keys]` and the tables `[keys.modal]`, `[keys.completion]` and `[keys.arrange]`, in the form of a client layer. The rows stand in the order in which the code binds them now. The rows of the leader sequences and of the wheel come last, as in the code.

`mu-config` gets a module that reads the file one time with `include_str!` and a `LazyLock`. Its function gives the bindings of a key context as a list in the order of the file. It uses `check_keys`, so the file follows the rules of a layer. `check_keys` takes each iterator of key and entry instead of only a sorted map. The callers with a map stay as they are.

The function refuses the value `none`, a table that is no key context, and each other key at the top level. The file is a part of the binary, so a bad file is a mistake of a contributor and not of a user. The reader panics with the reason, and the tests of `mu-config` read the whole file, so such a build does not pass the check.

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

The script replaces what stands between the two comments, and nothing else. The name in the comment is the path of the table in the TOML file. People still write the sentences around the tables.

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

The boundary test of the spikes stays, because it reads code and manifests.

The other requirements on the content of a page stay in the specs, and review alone covers them, as now: "The documentation covers the signed build", "The documentation states the rules of the notes", "The OpenSpec rules point to the pages that own them" (its scenario on the pages) and "The pages state the agreed rules" in `developer-workflow`, "The guide of the client names the stream of the echo" in `client-config`, "The guide of the layouts describes the tables" in `client-layout`, the guide scenario in `mux-commands`, the page scenario in `live-games`, and the page requirements of `brand`, whose checks are Node and Python.

### D6: The pages state the rule one time

`docs/src/content/docs/contributing/build.md` owns the rule:

- "What the tests cover" gets the rule: a Rust test opens no file under a skipped path, no test proves that a document holds some text, and no Rust test compares a text with the code. If a text must follow the code, a script generates it, and `docs:check` compares it. A review covers the rest.
- "Changes that skip the Rust check" lists the skipped paths, and says that a push to `main` uses the list and keeps its run. The read paths go away.
- "A test that reads a new file" goes away. One sentence says why a test that opens a skipped file fails in CI, and that the answer is to remove the test.
- The table of the hooks and "Check the documentation site" name the keys file and the tables.

The other places point to it or change with it:

- `contributing/changelog.md`: tag the merge commit of the release and no later one. The sentence about a merge that cancelled the check goes away. A review checks the settings of Changie.
- `contributing/spikes.md`: a review checks the decision page. Source holds the crate and the commands. The names of the removed tests go away.
- `contributing/review.md`: the table of the settings gets a row for the instructions, and a part that says what the two texts are for.
- `openspec/config.yaml`: the paragraph "Tests" of the context says that no Rust test reads a file under a skipped path, and names the part of the page. The rule for specs says that a requirement on the content of a document is not written. The rule for tasks names the skipped paths.
- `.claude/rules/crate-tests.md`: a pointer for `crates/*/tests/**`, with no copy of the rule: "Before you add or change a test that opens a file of the repository, read the part "What the tests cover" of `docs/src/content/docs/contributing/build.md`."

The pages name no issue, no pull request and no version of a tool.

### D7: Two instructions for CodeRabbit

The settings of the repository have version 3, whose YAML takes no path instructions. The owner adds the two texts in the web editor of the repository settings. The agent changes no setting. It reads the effective settings after that, and compares them with these texts.

First instruction. Id: `no-test-of-text`. Name: `No Rust test of a text`. Paths: `crates/**/*.rs`.

```text
A change of only text content must start no Rust build. So no Rust test depends on a text that people write.

Flag a test, a test helper or an include that does one of these things:

- It opens or lists a file under a skipped path. The skipped paths are the list `skippedPaths` in `hk.pkl`. They hold the documentation, the architecture model, the OpenSpec changes and specs, the change notes and each Markdown file.
- It checks that a page, a Markdown file, a change note or a spec holds some text, a heading, a link or a table.
- It compares a text that people write with the code, for example a table of a guide with a list in Rust.
- It runs a tool that the project does not own, to prove a setting or the behavior of that tool.

Say which file the test reads. Propose to remove the test, because a review covers the text. If the text must follow the code, propose to generate it and to compare it in `mise run docs:check`, which needs no Rust.

Do not flag a test that reads a configuration file outside the skipped paths, such as `mise.toml` or a workflow. Do not flag a test that writes its own made-up Markdown file into a temporary directory. Do not ask for a new test of a document.

The rule is in the part "What the tests cover" of `docs/src/content/docs/contributing/build.md`.
```

Second instruction. Id: `no-rust-for-text`. Name: `No Rust build for a change of text`. Paths: `.github/workflows/**` and `hk.pkl`.

```text
A change of only files under the skipped paths must start no Rust build, in a pull request, after a merge to `main` or in the hook before a push. The skipped paths are the list `skippedPaths` in `hk.pkl`.

Flag a change that does one of these things:

- It adds an exception to the skipped paths, for example a file under `docs/` that starts the job `rust` again.
- It changes the list in one of its three places and not in the others: the filter of the job `affected` and the sparse checkout of the job `rust` in `.github/workflows/ci.yml`, and `skippedPaths` in `hk.pkl`.
- It adds a job or a step that compiles or tests Rust and does not follow the output of the job `affected`, or a workflow that compiles Rust and starts for a file under the skipped paths.
- It lets the job `affected` skip the job `rust` for an answer that is missing or uncertain, or for a file outside the skipped paths.
- It gives the filter step an input `base` or `ref`, or a condition that leaves out a push to `main`.
- It lets a later push to `main` cancel or replace the run of an earlier commit.

Do not ask to run the Rust check for a change of text to be safe. Do not flag the workflows of a release, which build for a tag or for a change of the release files.

The rule is in the part "Changes that skip the Rust check" of `docs/src/content/docs/contributing/build.md`.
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
| The pages and the OpenSpec rules state the rule | Review |
| The settings of Changie and the texts in CodeRabbit | Review |

The change adds no entry point, no exit point and no seam, so it needs no spans and no metrics.

## Risks / Trade-offs

- [A text commit on `main` has a green `ci-ok`, although an older code commit failed] → The red result stays on the code commit, and nothing cancels it. The gate of a release reads the release commit, whose run has the job `rust`.
- [Two quick code merges wait for the one macOS runner] → Accepted by the owner. Text merges no longer use the runner.
- [A mistake in the move of more than 100 default keys] → The comparison of the keymaps before and after, and the tests on default keys that stay.
- [A wrong setting of Changie shows only at a release] → Accepted by the owner. `dist` refuses a tag that differs from the version in `Cargo.toml`, before anything goes out.
- [Someone edits a table by hand] → `docs:check` fails, and names the command.

## Migration Plan

One pull request holds the change. The tests of the pages go away in the same pull request as the read paths, because the checkout of the job `rust` no longer has those files. To take the change back, revert the pull request. No stored data and no setting of GitHub changes.

## Requirement map

| Requirement | Decision |
|---|---|
| Each commit on main keeps its own check | D2 |
| A push of the default keys checks the documentation | D4 |
| Change notes are checked | D5 |
| One list of paths decides the skip of the Rust check | D1 |
| CI skips the Rust job for a change of only skipped paths | D1, D2 |
| The Rust job has no skipped file | D1 |
| The push hook skips the Rust check for a push that cannot break it | D1 |
| One file holds the default keys | D3 |
| The documentation check compares the tables of the default keys | D4 |

## Reuse

- The keys file and its reader `crates/mu-config/src/default_keys.rs` (new) follow `crates/mu-core/src/world/builtin.rs`: TOML in the crate, `include_str!` and a `LazyLock`. The data is `crates/mu-config/src/default-keys.toml` (new).
- The check of the keys file is `check_keys` in `crates/mu-config/src/layer.rs`.
- The keymaps stay in `crates/mu-tui/src/keymap.rs`.
- The script `docs/keys/tables.mjs` (new) follows `docs/brand/build.mjs` and `docs/brand/check.mjs`: a build, a comparison with the committed file, and an error that names the command.
- Its tests `docs/keys/test/tables.test.mjs` (new) follow `docs/diagrams/test/pairs.test.mjs`.
- The tests of the lists, the decision and the hook stay in `crates/mu-cli/tests/repo_config.rs`.
- The pointer `.claude/rules/crate-tests.md` (new) stands beside the rules file that pull request #808 adds.
- The file `crates/mu-cli/tests/spike_records.rs` (removed) has no successor.

## Invariants

- I1: A file outside the skipped paths starts the job `rust`, in a pull request and on `main`. Enforced: `.github/workflows/ci.yml`. Test: `one_path_list_decides_the_skip` and `ci_skips_rust_by_the_decision_only`.
- I2: A missing or failed decision never gives a green `ci-ok` with a skipped job `rust`. Enforced: `.github/workflows/ci.yml`. Test: `ci_skips_rust_by_the_decision_only`.
- I3: No two commits on `main` share a concurrency group. Enforced: `.github/workflows/ci.yml`. Test: `each_commit_on_main_keeps_its_run`.
- I4: The client binds exactly the keys of the file, in its order. Enforced: `crates/mu-config/src/default_keys.rs`. Test: `the_default_keymaps_hold_the_keys_of_the_file`.
- I5: The script changes no line of the guide outside its places. Enforced: `docs/keys/tables.mjs`. Test: `the text around a table stays`.

## Not covered

- A change of only the title or the description of a pull request still starts the job `rust` (#812).
- A text file outside the list, such as `LICENSE` or `openspec/config.yaml`, starts the job `rust`. A Rust test reads `openspec/config.yaml`, and `LICENSE` changes almost never.
- A change of only comments in a Rust file starts the job `rust`, because the documentation build and the format check read comments.
- A test that lists a skipped directory and accepts an empty list passes in CI. A review covers it.
- A default key whose name is only a digit stands at the start of its table in the guide, because JavaScript sorts such keys first. No default key has such a name now, and the check still compares the same order.
- A default key with a backtick. No default key has one, and the script refuses it with an error.
