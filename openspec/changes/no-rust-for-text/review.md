---
verdict: approve
phase: plan
reviewed_at: 2026-12-24T02:11:23+00:00
head: 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4
round: 2
next_id: 13
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

- osr-plan-approach: The page contributing/review says to edit the YAML view and not the form, because a save of the form stores a value for every setting and the repository then ignores later changes of the organization. D7 sends the owner to the web editor, because the YAML takes no instructions. Does a save there also store every setting, and if so, how does the owner avoid it?

## Intent

| item | source | requirements |
|---|---|---|
| A change of only text content starts no Rust build of any sort in a pull request | goal | CI skips the Rust job for a change of only skipped paths; One list of paths decides the skip of the Rust check |
| A change of only text content starts no Rust build of any sort after a merge to main | goal | CI skips the Rust job for a change of only skipped paths; Each commit on main keeps its own check |
| A change of only text content starts no Rust build of any sort before a push | goal | The push hook skips the Rust check for a push that cannot break it; One list of paths decides the skip of the Rust check |
| One list, the skipped paths, says which files cannot start a Rust build: `openspec/changes/`, `openspec/specs/`, `architecture/`, `docs/`, `.changes/` and each `*.md` file. The CI workflow, the checkout of its job `rust` and the hook before a push hold the same list. The read paths, which were exceptions for tests that read a page, go away. | what-changes | One list of paths decides the skip of the Rust check; The Rust job has no skipped file; The push hook skips the Rust check for a push that cannot break it; CI skips the Rust job for a change of only skipped paths |
| A push to `main` uses the same list. Each commit on `main` keeps its own check, and no later push cancels it. | what-changes | Each commit on main keeps its own check; CI skips the Rust job for a change of only skipped paths |
| One TOML file holds the default keys of the client. The client reads its keymap from it. | what-changes | One file holds the default keys |
| A Node script writes the four tables of default keys in the client guide from that file. `mise run docs:check` fails if a table is not current. The two Rust tests that compared the tables with the code go away. | what-changes | The documentation check compares the tables of the default keys; A push of the default keys checks the documentation |
| **BREAKING** for contributors, not for a user of `mu`: some requirements and their tests go away. These are the tests of the decision pages of spikes, of a heading on the page on spikes, of the entry of the first version in `CHANGELOG.md`, and of the settings of Changie. A review covers these things. | what-changes | Change notes are checked |
| The Contributing pages, the OpenSpec configuration and a pointer for agents say that no Rust test reads a file under a skipped path. The design holds two instructions for CodeRabbit with the same rule. | what-changes | task 4.1; task 4.2; task 4.3 |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 2afc135d8029e10aa7f259c2d25f69565fff8fb1 | 06b0afc635fad84dd7c6c1bbd12e6339144deffdf615a4c7145759c487025339 | 4e8e7bc57b5d | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 2164f70a7b45327f960e0e7f434f6225a314e16b105bfcded04c5399aab866c8 | 7d86036f39f0 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Scenario: One group for all pushes fails"],"- **WHEN** the test of the repository configuration reads it"] | fixed | 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  |  | The new scenario on one group for all pushes states what a test reports, so only a test of the test helper can decide it. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Scenario: A docs step without the file fails"],"- **GIVEN** a `hk.pkl` whose step for `docs:check` does not hold that path"] | fixed | 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  |  | The new scenario on a docs step without the keys file states what a test reports, so only a test of hook_gaps can decide it. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Scenario: A copy with another path fails"],"- **THEN** the test reports the place that differs"] | fixed | 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  | severity? should-fix 0.60 | The scenario on a copy with another path states what a test reports, so only a test of path_list_gaps can decide it. The delta carries it over from the main spec. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Scenario: A weaker condition fails"],"- **GIVEN** a `hk.pkl` whose condition leaves out the detection of a second ref"] | fixed | 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  |  | The scenario on a weaker push condition states what a test reports, so only a test of hook_gaps can decide it. The delta edits its GIVEN step. |
| R-5 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Scenario: A file filter in place of the condition fails"],"- **GIVEN** a `hk.pkl` whose step `check` has a `glob` or an `exclude`, or has no condition"] | fixed | 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  |  | The scenario on a file filter in place of the condition states what a test reports, so only a test of hook_gaps can decide it. The delta carries it over from the main spec. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: A push to main uses the list and keeps its own run"],"That commit changes `Cargo.toml`, so its run has the job `rust`."] | fixed | 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  | severity? blocker 0.72 | A release commit normally does not change Cargo.toml, because Cargo.toml already holds the version of the next release. It then changes only CHANGELOG.md and .changes/, so its run skips the job rust and the release gate accepts a green ci-ok with no Rust check behind it, even if the last code commit is red. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D3: The default keys are a TOML file in mu-config"],"The function refuses the value `none`, a table that is no key context, and each other key at the top level."] | fixed | 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  |  | ped-6: No task names a test in which the reader of the default keys refuses `none`, an unknown table or an unknown top-level key. The one planned test reads the good file only, so it passes with each refusal broken.; pfi-1: The reader of the keys file must split [keys] into key contexts and refuse other tables, which key_tables already does. D3 and Reuse name only check_keys, and key_tables takes a sorted map that loses the file order. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I4: The client binds exactly the keys of the file, in its order. Enforced: `crates/mu-config/src/default_keys.rs`."] | fixed | 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  |  | The test of I4 takes its expected keys from the reader that it must check. mu-tui has no TOML reader, so the_default_keymaps_hold_the_keys_of_the_file still passes if default_keys.rs drops a row or changes the order. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","Post-merge"],"make sure that its run on `main` skipped the job `rust` and passed"] | fixed | 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  |  | The proof after the merge passes if the filter answers false for every push to main. It looks for one green run with a skipped job rust, does not look at the files of that commit, and no task shows that a code push runs the job. |
| R-10 | 1 | 1 | should-fix | deviates-design | drift | ["artifact",["design.md","D7: Two instructions for CodeRabbit"],"A change of only text content must start no Rust build. So no Rust test depends on a text that people write."] | fixed | 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  | scope? in-change 0.87 | The two CodeRabbit texts restate the rule that D6 gives to the build page, in settings that no check compares. CodeRabbit already reads that page as a guideline for crates/**. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Migration Plan"],"To take the change back, revert the pull request. No stored data and no setting of GitHub changes."] | fixed | 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  | severity? should-fix 0.65 | The rollback is only a revert of the pull request, but the two CodeRabbit instructions live in the web settings. After a revert they stay active and flag the restored read paths and page tests. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: A Node script writes the tables of the guide"],"The script replaces what stands between the two comments, and nothing else."] | fixed | 10428d0d16b49dee9bee5f5a5a1b8a60e37d1de4 | 1 |  |  | No scenario and no entry of Not covered says what the script does with a place whose end comment is missing. A search for the next end comment then takes in the text and the start comment of the next table. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/no-rust-for-text/.openspec.yaml | 386004272121bbd8242f671c15c71fde82bd6ac8 |  |
| openspec/changes/no-rust-for-text/clarify.md | e83d652b7e8a3b5b36cfcbed54dbcfcaa9ecf1d2 |  |
| openspec/changes/no-rust-for-text/design.md | 3ce67a8aaf3b5f11f2816e814479407dce957887 |  |
| openspec/changes/no-rust-for-text/explore.md | e8f571356821899bca0912a46158eefa5b64d6d5 |  |
| openspec/changes/no-rust-for-text/proposal.md | 3fa3d0483ed77e1a450950a460c32e555d83a541 |  |
| openspec/changes/no-rust-for-text/specs/client-config/spec.md | b095aa5385e5cf9b72a7373683b46ce454525458 |  |
| openspec/changes/no-rust-for-text/specs/developer-workflow/spec.md | 3ae09fb763a4ef749aabf08ac20611fbbf982df8 |  |
| openspec/changes/no-rust-for-text/specs/release/spec.md | f911c09fda165e151e21f1d9150c74e47dadaf5a |  |
| openspec/changes/no-rust-for-text/tasks.md | sha256:5aed989b5b8eafb83e8ac09ee7185dd528538fdec9eaa75dd82e7a2133b0f291 |  |
