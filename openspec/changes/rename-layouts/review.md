---
verdict: approve
phase: implementation
reviewed_at: 2026-12-29T21:10:58+00:00
head: 5cb6455b78e68b7d696da7a08a161d273f094dd1
round: 2
next_id: 11
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: ok
  second-opinion: not-applicable
---
# Review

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
| 1 | plan | pass | a3f647a8ad57ec001990945417c5d5e933ec3e9f | aa7e4e1a9331607828cf1bb2d0634b3cc1feb36caa0cdbfd446b864d4c9fd070 | fa18d33e2a90 | approve-with-notes | 10 | 0 | 0 | 0 |  |
| 2 | implementation | pass | 5cb6455b78e68b7d696da7a08a161d273f094dd1 | 1b8a89da9598696b41454d333b9ecd4d78cfe72e77b0d40e68ce1332de79286f | 261e5a9691a9 | approve | 0 | 0 | 0 | 10 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A rename of a world adds a step to each layout that it changes | MET | crates/mu-server/src/store/rename.rs:234 — "store.keep_edits(&plan.clients.files);"; crates/mu-server/src/store/rename.rs:258 — "before: Some(LayoutVersion::of(edit.old.as_bytes())),"; crates/mu-server/src/store/rename.rs:224 — "return Err(stopped(&old, step, &reason, &left));"; crates/mu-cli/tests/config_store.rs:2589 — "assert_eq!(renames, [first, Vec::new(), second]);"; crates/mu-cli/tests/config_store.rs:2592 — "[&two.version_before, &three.version_before],"; crates/mu-server/tests/store.rs:2108 — "assert_eq!(config.layout_steps, []);"; crates/mu-cli/tests/config_store.rs:2620 — "(step.version.as_str(), step.renames.len())," |  | 2 |
| A rename changes the lists of worlds of the layout files | MET | crates/mu-server/src/write.rs:355 — "pub fn rename_in_worlds(text: &str, old: &str, new: &str) -> Result<Option<String>, String> {"; crates/mu-server/src/write.rs:364 — ".is_some_and(\|pattern\| pattern.as_str() == old)"; crates/mu-server/src/store/rename.rs:890 — "write::rename_in_worlds(text, old.as_str(), new.as_str())"; crates/mu-server/src/store/rename.rs:500 — "undo.push(Undo::Edit(edit.clone()));"; crates/mu-cli/tests/world_rename.rs:1383 — "text.replace("[\\"alpha/aria\\"", "[\\"gamma/gil\\"")"; crates/mu-server/tests/store.rs:2342 — "prop_assert_eq!(&renamed, &(old != new).then_some(new));"; crates/mu-server/tests/store.rs:2367 — "assert_eq!(renamed, Some(wanted));"; crates/mu-cli/tests/world_rename.rs:1400 — "assert_eq!(read(dir.path(), TWO), comms_of("[\\"alpha/bryn\\"]"));"; crates/mu-cli/tests/world_rename.rs:1410 — "assert_eq!(read(dir.path(), path), text);"; crates/mu-cli/tests/client.rs:1260 — "right.iter().any(\|row\| row.trim() == "alpha/cara: hello")"; crates/mu-cli/tests/world_rename.rs:1426 — "exits_naming(&output, 1, &[TWO]);"; crates/mu-server/tests/store.rs:2035 — "assert_eq!(tree(dir.path()), before);" |  | 2 |
| A rename refuses a layout file that does not load | MET | crates/mu-server/src/store/rename.rs:887 — ".map_err(\|bad\| WriteError::Refused(with_note(steps, snapshot, bad).text))?;"; crates/mu-server/src/store/rename.rs:895 — "&& [CLIENTS_DIR, LAYOUTS_DIR].contains(&path)"; crates/mu-server/src/store.rs:484 — "fn with_note(steps: &[Step], snapshot: &DirSnapshot, notice: Notice) -> Notice {"; crates/mu-cli/tests/world_rename.rs:1463 — "exits_naming(&output, 1, &[&["clients/layouts/old.toml"], texts].concat());"; crates/mu-cli/tests/world_rename.rs:1481 — "refused_for_a_layout(&text, &["mu migrate --apply"]).await;"; crates/mu-server/tests/store.rs:2085 — "assert!(text.starts_with("clients/layouts: "), "{text}");"; crates/mu-server/tests/store.rs:1869 — "assert_eq!(tree(dir.path()), before, "{:?}", refusal.worlds);" |  | 2 |
| A rename keeps a change that somebody makes meanwhile | MET | crates/mu-server/src/write.rs:151 — "Some(found) if found == old => write_whole(target, shown, new).map(\|()\| Replaced::Written),"; crates/mu-server/src/store/edit.rs:33 — "Replaced::Other => Err(format!("{}: the file changed during the rename", self.path)),"; crates/mu-server/src/store/rename.rs:499 — "if on_disk(Step::Clients, move \|\| planned.write(&root)).await? {"; crates/mu-server/tests/store.rs:2058 — "text.contains("clients/layouts/two.toml: the file changed during the rename"),"; crates/mu-server/tests/store.rs:2062 — "assert_eq!(read("clients/layouts/two.toml"), Some(edited));"; crates/mu-server/src/store/edit.rs:72 — "fn an_edit_of_a_changed_file_writes_nothing() {"; crates/mu-cli/tests/world_rename.rs:1454 — "assert_eq!(fs::read_link(link).unwrap(), Path::new("a.toml"));" |  | 2 |
| A rename names each output that no longer shows the world | MET | crates/mu-server/src/store/rename.rs:919 — ".filter(\|(block, _)\| layout.holds(BlockKind::Output, block));"; crates/mu-server/src/store/rename.rs:931 — "if matched.is_empty() \|\| stays {"; crates/mu-server/src/service.rs:1957 — "unmatched: done.unmatched.iter().map(notice).collect(),"; crates/mu-cli/src/world.rs:447 — "warn_notices(&reply.unmatched);"; crates/mu-cli/src/world.rs:456 — "finished(crate::print("world", &lines), &reply.failures)"; crates/mu-cli/tests/world_rename.rs:1518 — "one_line_of_comms(&output, &["\\"alpha/*\\""]);"; crates/mu-cli/tests/world_rename.rs:1519 — "assert_eq!(stdout(&output), "alpha/aria: renamed to gamma/gil\\n");"; crates/mu-cli/tests/world_rename.rs:1537 — "matches!(texts[..], [text] if text.contains(GAME) && text.contains("\\"alpha/*\\"")),"; crates/mu-cli/tests/world_rename.rs:1547 — "one_line_of_comms(&output, &["\\"alpha/*\\" and \\"*/aria\\""]);"; crates/mu-cli/tests/world_rename.rs:1566 — "&["outputs.comms.worlds", "op://MUSH/abc123/password"],"; crates/mu-cli/tests/world_rename.rs:1591 — "assert_eq!(stderr(&output), "");"; crates/mu-cli/tests/world_rename.rs:1599 — "assert_eq!(stderr(&output), "");" |  | 2 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A rename of a world between two saves | crates/mu-cli/tests/config_store.rs: a_rename_of_a_world_keeps_the_chain_of_the_steps | covered | pass | 2 |
| A rename that fails | crates/mu-server/tests/store.rs: a_failed_rename_keeps_no_step | covered | pass | 2 |
| A layout file that is a link | crates/mu-cli/tests/config_store.rs: a_linked_layout_gets_its_step | covered | pass | 2 |
| A list with the name of the world | crates/mu-cli/tests/world_rename.rs: the_lists_of_a_layout_file_get_the_new_name | covered | pass | 2 |
| Each form of a table | crates/mu-server/tests/store.rs: each_form_of_a_table_gets_the_new_name | covered | pass | 2 |
| A pattern with upper-case letters | crates/mu-cli/tests/world_rename.rs: an_upper_case_pattern_gets_the_new_name | covered | pass | 2 |
| A file that does not name the world | crates/mu-cli/tests/world_rename.rs: a_layout_file_keeps_its_name_and_its_bytes | covered | pass | 2 |
| The output shows the renamed world | crates/mu-cli/tests/client.rs: an_output_of_a_list_shows_the_renamed_world | covered | pass | 2 |
| A layout file that the server cannot write | crates/mu-cli/tests/world_rename.rs: a_failed_layout_write_undoes_the_rename | covered | pass | 2 |
| A journal that refuses the rename after the edit | crates/mu-server/tests/store.rs: a_journal_that_refuses_the_rename_undoes_the_files | covered | pass | 2 |
| A layout file with an unknown block | crates/mu-cli/tests/world_rename.rs: a_layout_file_that_does_not_load_refuses_the_rename | covered | pass | 2 |
| A layout file in an old form | crates/mu-cli/tests/world_rename.rs: a_layout_file_in_an_old_form_names_the_migration | covered | pass | 2 |
| A directory that the server cannot read | crates/mu-server/tests/store.rs: a_locked_directory_of_the_layouts_refuses_the_rename | covered | pass | 2 |
| A hand edit during the rename | crates/mu-server/tests/store.rs: a_hand_edit_during_the_rename_stays | covered | pass | 2 |
| Two names of one file | crates/mu-cli/tests/world_rename.rs: a_linked_layout_file_stays_a_link | covered | pass | 2 |
| A pattern of the old game | crates/mu-cli/tests/world_rename.rs: a_pattern_that_no_longer_matches_gives_a_line | covered | pass | 2 |
| A line and a last step that fails | crates/mu-cli/tests/world_rename.rs: a_failed_last_step_beside_the_line | covered | pass | 2 |
| Two patterns that matched | crates/mu-cli/tests/world_rename.rs: two_patterns_that_matched_give_one_line | covered | pass | 2 |
| A list that still matches | crates/mu-cli/tests/world_rename.rs: a_list_that_still_matches_gives_no_line | covered | pass | 2 |
| An output that no line places | crates/mu-cli/tests/world_rename.rs: an_output_that_no_line_places_gives_no_line | covered | pass | 2 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(/a_rename_in_a_layout_keeps|each_form_of_a_table|does_not_name_the_world/)'` (round 2)
- exit 0: `cargo nextest run -p mu-server -p mu-cli --lib --test store --test world_rename --test config_migration --test migrate --locked` (round 2)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(/a_refused_rename|a_journal_that_refuses|a_hand_edit_during|a_locked_directory/)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=an_output_of_a_list_shows_the_renamed_world)'` (round 2)
- exit 0: `mise run docs:check` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(/_line$/)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli -p mu-server --test config_store --test store --locked -E 'test(/step|rename/)'` (round 2)
- exit 0: `mise run lint:changes` (round 2)
- exit 0: `mise run check` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=an_output_of_a_list_shows_the_renamed_world)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_linked_layout_gets_its_step)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_rename_of_a_world_keeps_the_chain_of_the_steps)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_failed_last_step_beside_the_line)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_failed_layout_write_undoes_the_rename)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_layout_file_in_an_old_form_names_the_migration)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_layout_file_keeps_its_name_and_its_bytes)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_layout_file_that_does_not_load_refuses_the_rename)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_linked_layout_file_stays_a_link)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_list_that_still_matches_gives_no_line)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_pattern_that_no_longer_matches_gives_a_line)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=an_output_that_no_line_places_gives_no_line)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=an_upper_case_pattern_gets_the_new_name)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=the_lists_of_a_layout_file_get_the_new_name)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=two_patterns_that_matched_give_one_line)'` (round 2)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_failed_rename_keeps_no_step)'` (round 2)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_hand_edit_during_the_rename_stays)'` (round 2)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_journal_that_refuses_the_rename_undoes_the_files)'` (round 2)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_locked_directory_of_the_layouts_refuses_the_rename)'` (round 2)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=each_form_of_a_table_gets_the_new_name)'` (round 2)

## Dropped

None.

## Lens notes

- verify: The three read checks of tasks 1.6 and 2.2 hold: guides/configuration.md, decisions/configuration-ownership.md and guides/layouts.md make their statements.
- verify: a_failed_rename_keeps_no_step does not assert the reason of the failure. The same journal and the same names reach the step of the journal in a_journal_that_refuses_the_rename_undoes_the_files, which does assert it.
- verify: A person who writes exactly the planned new text into a file between the check and the write does not stop the rename: replace_whole gives Same and the step succeeds. The requirement sentence says SHALL fail for a change, but D2 decides this case for a second name of one file, the scenario 'Two names of one file' needs it, and the file holds what the person wrote. No grade is lowered for it.
- verify: The requirement on the changed file covers a client layer too. Its scenario uses a layout file. The unit test an_edit_of_a_changed_file_writes_nothing in crates/mu-server/src/store/edit.rs uses clients/global.toml, and both kinds of file go through FileEdit::write.
- verify: Batch 2 did not judge the read checks of tasks.md or the tests in crates/mu-cli/tests/config_store.rs, which belong to batch 1.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/world-rename/spec.md","Requirement: A rename changes the lists of worlds of the layout files"],"each list `worlds` of each layout file SHALL hold `<new>` in the place of each pattern that is `<old>`"] | resolved | resolved in round 2 from fixed 326dbcb288d820657cfc4e1b4b2e34b7e51195f7 | 1 |  |  | A directory of layout files that the server cannot list lets the rename succeed with the old name still in each list. The snapshot keeps one error entry at `clients/layouts`, and D3 looks only at paths that `layout_file` accepts, so nothing refuses it. I1 and I3 do not hold. |
| R-2 | 1 | 2 | should-fix | in-change | false-test | ["artifact",["specs/config-store/spec.md","Requirement: A rename of a world adds a step to each layout that it changes"],"IF the rename fails, THEN the server SHALL keep no such step."] | resolved | resolved in round 2 from fixed 326dbcb288d820657cfc4e1b4b2e34b7e51195f7 | 1 |  |  | The rule that a failed rename keeps no step has no scenario and no planned test. A build that calls `keep_step` right after each file write, as `save_layout` does, passes every planned test and leaves a false step after an undo. |
| R-3 | 1 | 2 | should-fix | in-change | drift | ["artifact",["design.md","D3: A layout file that does not load stops the check"],"it refuses the rename with the text of its notice, and `old_form_note` adds the step of the migration"] | resolved | resolved in round 2 from fixed 326dbcb288d820657cfc4e1b4b2e34b7e51195f7 | 1 |  | severity? suggestion 0.66 | D3 joins a bad file's notice and its old-form note itself, from old_form_note. `noted` and `ClientPart::with_old_forms` in store.rs already build that text, so this is one more copy of the join. |
| R-4 | 1 | 2 | should-fix | in-change | drift | ["artifact",["design.md","D1: The edit changes the text and not the model"],"A string that is `old` after `to_ascii_lowercase` gets the value `new`"] | resolved | resolved in round 2 from fixed 326dbcb288d820657cfc4e1b4b2e34b7e51195f7 | 1 |  |  | D1 matches a pattern with its own to_ascii_lowercase. That repeats the normalization rule of WorldPattern::new. If the rule changes, the rename misses patterns that still match the world. |
| R-5 | 1 | 2 | should-fix | in-change | drift | ["artifact",["design.md","D2: One type for an edit of a file"],"reads the file with `write::read_whole`. If it holds the old text, the function writes the new text and says that it wrote."] | resolved | resolved in round 2 from fixed 326dbcb288d820657cfc4e1b4b2e34b7e51195f7 | 1 |  |  | FileEdit::write reads, compares with the planned text and writes. migrate_file already does this before its write, and ## Reuse names only read_whole, so the guard against a concurrent edit gets a second copy. |
| R-6 | 1 | 2 | suggestion | in-change |  | ["artifact",["specs/world-rename/spec.md","Requirement: A rename changes the lists of worlds of the layout files"],"Each comment and each other line of the file SHALL stay, and the file SHALL keep its name."] | resolved | resolved in round 2 from fixed 326dbcb288d820657cfc4e1b4b2e34b7e51195f7 | 1 |  |  | The edit keeps each comment and each other line of any layout text, which is an unbounded domain. The plan tests it on fixed files only. |
| R-7 | 1 | 2 | suggestion | in-change |  | ["artifact",["specs/world-rename/spec.md","Requirement: A rename names each output that no longer shows the world"],"The lines on stdout SHALL stay the same, and the exit status SHALL be 0."] | resolved | resolved in round 2 from fixed 326dbcb288d820657cfc4e1b4b2e34b7e51195f7 | 1 |  | severity? should-fix 0.73 | A rename can print the new line and also fail in a last step, such as the delete of the old item. The delta spec then asks for the exit status 0, and the existing spec asks for 1. No scenario and no item of Not covered settles it. |
| R-8 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"After a rename that succeeded, no list `worlds` of a layout file holds the old name."] | resolved | resolved in round 2 from fixed 326dbcb288d820657cfc4e1b4b2e34b7e51195f7 | 1 |  |  | A layout file that a person adds or edits by hand to name the old world after the check, and that the plan does not hold, keeps the old name after a rename that succeeds. The check before the write covers only the files that the rename edits. |
| R-9 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","D2: One type for an edit of a file"],"If it holds the new text already, the function writes nothing and says so, and the step has no undo."] | resolved | resolved in round 2 from fixed 326dbcb288d820657cfc4e1b4b2e34b7e51195f7 | 1 |  | severity? should-fix 0.63 | With `b.toml` as a link to `a.toml`, the edit of `b` writes nothing, but the version of the layout `b` changes too. A build that keeps steps only for the edits that wrote leaves a gap in the chain of `b`, and no planned test shows it. |
| R-10 | 1 | 2 | should-fix | in-change | next-change | ["artifact",["review","intent"],"A rename of a world adds a step to each layout that it changes"] | resolved | resolved in round 2 from fixed 326dbcb288d820657cfc4e1b4b2e34b7e51195f7 | 1 |  |  | the requirement 'A rename of a world adds a step to each layout that it changes' carries no item of the proposal's What Changes and no part of the goal |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Changed-20261229-160022.753.yaml | 16ba35c03fe443746d87338997b37e49e35ee48a | sha256:fc0283c197ac7f8072269b8e6affd50f2088835a5db9f789364703ada0a3cee5 |
| crates/mu-cli/src/world.rs | 1d81c2961ed20b642fedcdfe3520c4263c9888d6 | sha256:2051fc54446856e4ccfe1acf11f380402c55e18c1227bf52dbf08f13707bbe0e |
| crates/mu-cli/src/world_import.rs | 023c3d843c43e963aeb2f8d2bf8f5a6d7ba11b35 | sha256:9d052c816a4be65d5956f549efac8386984fd598477b3f0b354f65ef80a15e9c |
| crates/mu-cli/tests/client.rs | 9f0cdf4a97163568f898a75ca81dc57c9fbecb58 | sha256:fc7daa073a5438bd8ed0c890c407e46a835a9c222ebe3ede227f303d03857a9b |
| crates/mu-cli/tests/config_store.rs | a4e3d19e98d4013099ad8bd4507f721d4dad1f38 | sha256:ec5c94f8936ac5cf7ef65dc4d074b4cfd73a3e719925b0af6d56627216749a79 |
| crates/mu-cli/tests/world_rename.rs | 95e41a5e83e29e49f8f1ee8fd856823e764baaea | sha256:3068dd43baccaf57d7afda82ec5b5a33167734eccf50198ff6792ae5cfabe7a3 |
| crates/mu-proto/proto/mu/v1/portal.proto | cfd9056a2a9a725bc0b592a336bf184802701aa7 | sha256:5e6f46c46bdfe73ff144b7b21467c9d85390312fd40d30f34a9921db854edf7c |
| crates/mu-server/src/migrate.rs | b3998d30b2fec8528cd1d817f7bbc584b553c70a | sha256:36212e48b00c7352ce8a96da6182eeb134a4c29b832a4499dfed8bb1d2ecab89 |
| crates/mu-server/src/service.rs | 3af79d9031689c41c7a5a59744151273d75ab73e | sha256:2058b8a667419b28510b9e13ccf9a2ceab78fc69d3411df4d173652f4a835d6b |
| crates/mu-server/src/store.rs | 34a5ba56bca415a3b3e07969f50f1c6393c2305c | sha256:38b231d6f30fb541376e019d4b1fb15fd7c7cbdf3389e554ea9844408683ce44 |
| crates/mu-server/src/store/edit.rs | 0364263a3bfbe2895013f0662b5a37562ec95b18 | sha256:1268f953cdb6bf6dadfeea0fc59ef50c8c4ff2b7a6590ae4fe6e854811320341 |
| crates/mu-server/src/store/rename.rs | cb143797eeee63164c66c12b1e9407099ee61343 | sha256:2cbdbee6f3cba1208e3cb4e6f4ac09fc603b6f1f9910af8ad86b441c48d20d82 |
| crates/mu-server/src/write.rs | 672046fcd64c694243752aac836a355f29ae5b37 | sha256:b8fc681ce0e02af61935e4f05db2760ea5b17cd886353cf95b1ebcd130403eaa |
| crates/mu-server/tests/store.rs | be8a02aed1895e764033e5737249b0c279796c34 | sha256:3604a8a5df101d2af2341f1b40c4524eafc001318502efd7256f3315e5315106 |
| docs/src/content/docs/decisions/configuration-ownership.md | 00a0261a61afbbc79aacb2cc9985ca156d9a2170 | sha256:7e7065b9f17156b2e3e65c148f4457e4c453ba9002b69921b18eaecbcc470bb9 |
| docs/src/content/docs/guides/configuration.md | 87f3001a4f84a1480bb43028ca105bf63a3a4c6d | sha256:ee941a16d252091a67c41313742e65c14ba41fd6c2801c72b5d261c2a849db8f |
| docs/src/content/docs/guides/layouts.md | bdb3ab48fdf596a7f5bb95e296cbba69484c21ad | sha256:f300c0178ff5a1ba776aaa4afd4af6f407555e4177fdf13311bb8ba6c4b1011e |
| openspec/changes/rename-layouts/.openspec.yaml | 9afcfde1f29fc0f872934972923ea6d963689862 |  |
| openspec/changes/rename-layouts/clarify.md | 29ca60b640d5192cb398e0405123aa7873bc1576 |  |
| openspec/changes/rename-layouts/design.md | 33fba6782214a1086b9de190f91bbee8449963e2 |  |
| openspec/changes/rename-layouts/explore.md | 48c7bba2514c605320ae8a01751a2e42749e1c7c |  |
| openspec/changes/rename-layouts/proposal.md | 0f30820393e5e5324d45f1e17f3b95e9af9979f2 |  |
| openspec/changes/rename-layouts/specs/config-store/spec.md | 1fb20d0151afbb10ef8182f45f7cadab33822274 |  |
| openspec/changes/rename-layouts/specs/world-rename/spec.md | 92f858eb5488769f9371b0b30d47b668e484edc3 |  |
| openspec/changes/rename-layouts/tasks.md | sha256:ba7d894ed0f9fc9850f88be8e965530f6886f1f0fc459a6efe948e674fc31467 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-29)

Verdict approve-with-notes at head a3f647a8ad57ec001990945417c5d5e933ec3e9f.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-10 | plan-approach | should-fix | in-change | the requirement 'A rename of a world adds a step to each layout that it changes' carries no item of the proposal's What Changes and no part of the goal | review > intent — "A rename of a world adds a step to each layout that it changes" | add the item to proposal.md, or drop the requirement |  |  | next-change |
| R-1 | plan-edges | should-fix | in-change | A directory of layout files that the server cannot list lets the rename succeed with the old name still in each list. The snapshot keeps one error entry at `clients/layouts`, and D3 looks only at paths that `layout_file` accepts, so nothing refuses it. I1 and I3 do not hold. | specs/world-rename/spec.md > Requirement: A rename changes the lists of worlds of the layout files — "each list `worlds` of each layout file SHALL hold `<new>` in the place of each pattern that is `<old>`" | Say in D3 that `client_edits` also refuses an error entry at `clients` or at `clients/layouts`: a directory with no read permission, a link loop, or a link past the limit. In task 1.3, add a test to `crates/mu-server/tests/store.rs` that locks `clients/layouts` with the helper `lock` after the open, and asserts a refusal that names the directory and a character file that did not move. |  |  | wrong-behaviour |
| R-2 | plan-edges | should-fix | in-change | The rule that a failed rename keeps no step has no scenario and no planned test. A build that calls `keep_step` right after each file write, as `save_layout` does, passes every planned test and leaves a false step after an undo. | specs/config-store/spec.md > Requirement: A rename of a world adds a step to each layout that it changes — "IF the rename fails, THEN the server SHALL keep no such step." | Add a scenario to the config-store delta for a rename that the journal refuses. In task 3.1, plan `a_failed_rename_keeps_no_step` in `crates/mu-server/tests/store.rs`: use `NoRename` and a layout that the device `laptop` shows, reload the store after the failure, and assert that `layout_steps` of the client configuration is empty. The reload is needed, because the client part copies the steps only then. Add the test to the command of the task. |  |  | false-test |
| R-3 | plan-fit | should-fix | in-change | D3 joins a bad file's notice and its old-form note itself, from old_form_note. `noted` and `ClientPart::with_old_forms` in store.rs already build that text, so this is one more copy of the join. | design.md > D3: A layout file that does not load stops the check — "it refuses the rename with the text of its notice, and `old_form_note` adds the step of the migration" | In D3 and ## Reuse, take the finished notice from the existing code: pass it through `noted(steps, snapshot, vec![notice])`, or read it from `ClientPart::new(snapshot).with_old_forms(steps)`. Do not call old_form_note and format the text again. |  | severity? suggestion 0.66 | drift |
| R-4 | plan-fit | should-fix | in-change | D1 matches a pattern with its own to_ascii_lowercase. That repeats the normalization rule of WorldPattern::new. If the rule changes, the rename misses patterns that still match the world. | design.md > D1: The edit changes the text and not the model — "A string that is `old` after `to_ascii_lowercase` gets the value `new`" | In D1, compare `WorldPattern::new(string)` and its `as_str()` with `old.as_str()`, and name WorldPattern::new in ## Reuse for this match. |  |  | drift |
| R-5 | plan-fit | should-fix | in-change | FileEdit::write reads, compares with the planned text and writes. migrate_file already does this before its write, and ## Reuse names only read_whole, so the guard against a concurrent edit gets a second copy. | design.md > D2: One type for an edit of a file — "reads the file with `write::read_whole`. If it holds the old text, the function writes the new text and says that it wro" | Put the compare-then-write in one function in write.rs that says whether the file held the old bytes, the new bytes or others. Call it from FileEdit::write and from migrate_file, and name it in D2 and ## Reuse. |  |  | drift |
| R-6 | plan-edges | suggestion | in-change | The edit keeps each comment and each other line of any layout text, which is an unbounded domain. The plan tests it on fixed files only. | specs/world-rename/spec.md > Requirement: A rename changes the lists of worlds of the layout files — "Each comment and each other line of the file SHALL stay, and the file SHALL keep its name." | Add a `proptest` for `rename_in_worlds` to `crates/mu-server/tests/store.rs`, with `a_device_write_keeps_each_other_line` as the example. Generate tables, inline tables, dotted keys and comments. Assert that each line with no old name stays, and that a second run of the edit gives none. |  |  |  |
| R-7 | plan-edges | suggestion | in-change | A rename can print the new line and also fail in a last step, such as the delete of the old item. The delta spec then asks for the exit status 0, and the existing spec asks for 1. No scenario and no item of Not covered settles it. | specs/world-rename/spec.md > Requirement: A rename names each output that no longer shows the world — "The lines on stdout SHALL stay the same, and the exit status SHALL be 0." | Write in the requirement that such a line does not change the exit status, in place of `the exit status SHALL be 0`. The scenario of a rename with no failure keeps its status 0. |  | severity? should-fix 0.73 |  |
| R-8 | plan-edges | suggestion | in-change | A layout file that a person adds or edits by hand to name the old world after the check, and that the plan does not hold, keeps the old name after a rename that succeeds. The check before the write covers only the files that the rename edits. | design.md > Invariants — "After a rename that succeeded, no list `worlds` of a layout file holds the old name." | List the case under `## Not covered` of `design.md`, and limit I1 to the layout files that the check of the rename read. |  |  |  |
| R-9 | plan-edges | suggestion | in-change | With `b.toml` as a link to `a.toml`, the edit of `b` writes nothing, but the version of the layout `b` changes too. A build that keeps steps only for the edits that wrote leaves a gap in the chain of `b`, and no planned test shows it. | design.md > D2: One type for an edit of a file — "If it holds the new text already, the function writes nothing and says so, and the step has no undo." | Say in D5 that each layout edit of the plan gets a step, also one that wrote nothing because another name of the file was written first. Assert the step of the linked layout in a test of task 3.1. |  | severity? should-fix 0.63 |  |

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
