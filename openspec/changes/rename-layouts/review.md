---
verdict: approve-with-notes
phase: plan
reviewed_at: 2026-12-29T20:45:44+00:00
head: a3f647a8ad57ec001990945417c5d5e933ec3e9f
round: 1
next_id: 11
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

None.

## Intent

| item | source | requirements |
|---|---|---|
| A rename rewrites each pattern of a list `worlds` that is exactly the old name, in each layout file. | goal | A rename changes the lists of worlds of the layout files |
| A pattern with `*` or `?` stays as it is. | goal | A rename changes the lists of worlds of the layout files |
| The step has an undo, as each other step of a rename has. | goal | A rename changes the lists of worlds of the layout files; A rename keeps a change that somebody makes meanwhile |
| A layout file that does not load refuses the rename before the first write. | goal | A rename refuses a layout file that does not load |
| A layout file keeps its name, because the name of a layout belongs to the person (issue 923). | goal | A rename changes the lists of worlds of the layout files |
| Do not drop a comment of a layout file. | goal | A rename changes the lists of worlds of the layout files |
| The rename prints one line on stderr for each output that stops showing the world, with the exit status 0 | goal | A rename names each output that no longer shows the world |
| A rename of a world writes the new name into each list `worlds` that holds exactly the old name, in each layout file. A pattern with `*` or `?` stays. | what-changes | A rename changes the lists of worlds of the layout files |
| The edit changes only the pattern. Each comment and each other line of the file stays, and the file keeps its name. | what-changes | A rename changes the lists of worlds of the layout files |
| The step has an undo, as each other step of a rename has. | what-changes | A rename changes the lists of worlds of the layout files; A rename keeps a change that somebody makes meanwhile |
| A layout file that does not load refuses the rename before the first write. | what-changes | A rename refuses a layout file that does not load |
| The rename prints one line on stderr for each output that no longer shows the world. | what-changes | A rename names each output that no longer shows the world |
| The rename does not write over a client layer or a layout file that somebody changed after the check of the rename. | what-changes | A rename keeps a change that somebody makes meanwhile |

## Findings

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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | a3f647a8ad57ec001990945417c5d5e933ec3e9f | aa7e4e1a9331607828cf1bb2d0634b3cc1feb36caa0cdbfd446b864d4c9fd070 | fa18d33e2a90 | approve-with-notes | 10 | 0 | 0 | 0 |  |

## Judge

judge: 18 questions, 0.001 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: Invariant I2 of design.md says that a failed rename leaves the bytes of another writer, and the first item of Not covered states an exception: an undo writes over a hand edit made after the write of the file. The exception is listed, so it is no finding. I2 reads wider than what D2 gives.
- plan-approach: The requirement of config-store about the step of a layout has no part in the goal or in What Changes. The proposal names it only under Modified Capabilities, and explore.md C8 records it as a choice of the agent. The intent map therefore names it in no entry.
- plan-edges: I1: After a successful rename, no list `worlds` of a layout file holds the old name \| enforced at rename_in_worlds in crates/mu-server/src/write.rs and client_edits in rename.rs (planned), with a gap for a directory that cannot be listed (ped-1) \| boundary test each_form_of_a_table_gets_the_new_name, an_upper_case_pattern_gets_the_new_name, the_lists_of_a_layout_file_get_the_new_name
- plan-edges: I2: A failed rename leaves each client file with its old bytes or the bytes of another writer \| enforced at FileEdit in crates/mu-server/src/store/edit.rs (planned) \| boundary test a_journal_that_refuses_the_rename_undoes_the_files, a_hand_edit_during_the_rename_stays, an_edit_of_a_missing_file_makes_no_file
- plan-edges: I3: A layout file that does not load stops the rename before the first write \| enforced at client_edits in crates/mu-server/src/store/rename.rs (planned) \| boundary test a_refused_rename_changes_nothing, a_layout_file_that_does_not_load_refuses_the_rename, a_layout_file_in_an_old_form_names_the_migration
- plan-edges: I4: The steps of a layout have no gap at a rename of a world \| enforced at rename.rs (planned) \| boundary test a_rename_of_a_world_keeps_the_chain_of_the_steps, and none for a linked layout (ped-6)
- plan-edges: I5: A failed rename keeps no step \| enforced by the order in D5, after the journal \| boundary test none (ped-2)
- plan-edges: I6: Each comment and each other line of an edited file stays \| enforced at rename_in_worlds, which edits the text with toml_edit (planned) \| boundary test on fixed files only (ped-3)
- plan-edges: I7: A pattern with * or ? never changes, and a file with no exact pattern keeps its bytes \| enforced at rename_in_worlds, which gives none (planned) \| boundary test a_text_that_does_not_name_the_world_is_not_changed, a_layout_file_keeps_its_name_and_its_bytes
- plan-edges: I8: An output gets a line only if a line places it, its list matched the old name and no pattern matches the new name \| enforced at client_edits (planned) \| boundary test the four tests of task 2.1, which hold both sides of each condition
- plan-edges: I9: A layout keeps at most 32 steps \| enforced at keep_step in crates/mu-server/src/store.rs (exists) \| boundary test exists for the scenario The oldest step goes of the config-store spec
- plan-edges: The edit cannot make a list too long or a pattern too long: the count of the patterns stays, and a world name has at most 129 characters, which is the limit of a pattern.
- plan-edges: The test a_hand_edit_during_the_rename_stays can be built: the Keychain fake AsksIds in crates/mu-server/tests/store.rs already runs code of the test between the check and the writes.
- plan-edges: No enforcement script exists for these invariants, so no probe ran. The findings come from reading.
- plan-fit: D1's walk through the tables of `outputs` follows the loops of migrate/output_worlds.rs (has_all_worlds, move_all_worlds). It is a few lines of toml_edit iteration inside a frozen migration step, so it gets no finding.
- plan-fit: pfi-1: the join already stands at two places (store.rs:490 and store.rs:620). It is graded change-vs-repo and should-fix because no requirement fails from the copy.
- plan-fit: The other rows of ## Reuse hold the closest existing pattern: LayerEdit, layout_state, WorldPatterns, Layout::holds, listed, keep_step, warn_failures and NoRename.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/world-rename/spec.md","Requirement: A rename changes the lists of worlds of the layout files"],"each list `worlds` of each layout file SHALL hold `<new>` in the place of each pattern that is `<old>`"] | fixed | 326dbcb288d820657cfc4e1b4b2e34b7e51195f7 | 1 |  |  | A directory of layout files that the server cannot list lets the rename succeed with the old name still in each list. The snapshot keeps one error entry at `clients/layouts`, and D3 looks only at paths that `layout_file` accepts, so nothing refuses it. I1 and I3 do not hold. |
| R-2 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/config-store/spec.md","Requirement: A rename of a world adds a step to each layout that it changes"],"IF the rename fails, THEN the server SHALL keep no such step."] | fixed | 326dbcb288d820657cfc4e1b4b2e34b7e51195f7 | 1 |  |  | The rule that a failed rename keeps no step has no scenario and no planned test. A build that calls `keep_step` right after each file write, as `save_layout` does, passes every planned test and leaves a false step after an undo. |
| R-3 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D3: A layout file that does not load stops the check"],"it refuses the rename with the text of its notice, and `old_form_note` adds the step of the migration"] | fixed | 326dbcb288d820657cfc4e1b4b2e34b7e51195f7 | 1 |  | severity? suggestion 0.66 | D3 joins a bad file's notice and its old-form note itself, from old_form_note. `noted` and `ClientPart::with_old_forms` in store.rs already build that text, so this is one more copy of the join. |
| R-4 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D1: The edit changes the text and not the model"],"A string that is `old` after `to_ascii_lowercase` gets the value `new`"] | fixed | 326dbcb288d820657cfc4e1b4b2e34b7e51195f7 | 1 |  |  | D1 matches a pattern with its own to_ascii_lowercase. That repeats the normalization rule of WorldPattern::new. If the rule changes, the rename misses patterns that still match the world. |
| R-5 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D2: One type for an edit of a file"],"reads the file with `write::read_whole`. If it holds the old text, the function writes the new text and says that it wrote."] | fixed | 326dbcb288d820657cfc4e1b4b2e34b7e51195f7 | 1 |  |  | FileEdit::write reads, compares with the planned text and writes. migrate_file already does this before its write, and ## Reuse names only read_whole, so the guard against a concurrent edit gets a second copy. |
| R-6 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/world-rename/spec.md","Requirement: A rename changes the lists of worlds of the layout files"],"Each comment and each other line of the file SHALL stay, and the file SHALL keep its name."] | fixed | 326dbcb288d820657cfc4e1b4b2e34b7e51195f7 | 1 |  |  | The edit keeps each comment and each other line of any layout text, which is an unbounded domain. The plan tests it on fixed files only. |
| R-7 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/world-rename/spec.md","Requirement: A rename names each output that no longer shows the world"],"The lines on stdout SHALL stay the same, and the exit status SHALL be 0."] | fixed | 326dbcb288d820657cfc4e1b4b2e34b7e51195f7 | 1 |  | severity? should-fix 0.73 | A rename can print the new line and also fail in a last step, such as the delete of the old item. The delta spec then asks for the exit status 0, and the existing spec asks for 1. No scenario and no item of Not covered settles it. |
| R-8 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"After a rename that succeeded, no list `worlds` of a layout file holds the old name."] | fixed | 326dbcb288d820657cfc4e1b4b2e34b7e51195f7 | 1 |  |  | A layout file that a person adds or edits by hand to name the old world after the check, and that the plan does not hold, keeps the old name after a rename that succeeds. The check before the write covers only the files that the rename edits. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: One type for an edit of a file"],"If it holds the new text already, the function writes nothing and says so, and the step has no undo."] | fixed | 326dbcb288d820657cfc4e1b4b2e34b7e51195f7 | 1 |  | severity? should-fix 0.63 | With `b.toml` as a link to `a.toml`, the edit of `b` writes nothing, but the version of the layout `b` changes too. A build that keeps steps only for the edits that wrote leaves a gap in the chain of `b`, and no planned test shows it. |
| R-10 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["review","intent"],"A rename of a world adds a step to each layout that it changes"] | fixed | 326dbcb288d820657cfc4e1b4b2e34b7e51195f7 | 1 |  |  | the requirement 'A rename of a world adds a step to each layout that it changes' carries no item of the proposal's What Changes and no part of the goal |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/rename-layouts/.openspec.yaml | 9afcfde1f29fc0f872934972923ea6d963689862 |  |
| openspec/changes/rename-layouts/clarify.md | 29ca60b640d5192cb398e0405123aa7873bc1576 |  |
| openspec/changes/rename-layouts/design.md | 98ffc93a427351ea78d9204786e2394f0978c26f |  |
| openspec/changes/rename-layouts/explore.md | 48c7bba2514c605320ae8a01751a2e42749e1c7c |  |
| openspec/changes/rename-layouts/proposal.md | 0e80eb4507848ed6bd9f249fe2ff83d634cfaff9 |  |
| openspec/changes/rename-layouts/specs/config-store/spec.md | 145fd928ad2c7aab4543cad32a463f8724618949 |  |
| openspec/changes/rename-layouts/specs/world-rename/spec.md | 3477565bbeb2e4c3de08dccf1ab51850de7bd8a3 |  |
| openspec/changes/rename-layouts/tasks.md | sha256:6f60c4ede0a120483cff5352b8f4f115a230f2a79655bd3a4ddd40eafc22f7c2 |  |
