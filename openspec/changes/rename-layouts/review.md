---
verdict: approve
phase: implementation
reviewed_at: 2026-12-29T22:12:23+00:00
head: 91156d714fdb914886ae0f7fb8a0ae81710b2dd6
round: 4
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
| 3 | implementation | pass | 65b432d3d047728a0d899dc294068a673a61bb26 | 9e5314eb2aba41158f4a8bc60ef4400c6d1122d7bfb2b327296367ca83e14819 | c6662e0ef3f0 | approve | 0 | 0 | 0 | 0 |  |
| 4 | implementation | pass | 91156d714fdb914886ae0f7fb8a0ae81710b2dd6 | 809493e61b508e595d169853d14a8e90705797b884f1e7531acc1695f8746b4c | af1e75795711 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A rename of a world adds a step to each layout that it changes | MET | crates/mu-server/src/store/rename.rs:235 — "store.keep_edits(&plan.clients.files);"; crates/mu-server/src/store/rename.rs:261 — "before: Some(LayoutVersion::of(edit.old.as_bytes())),"; crates/mu-server/src/store/rename.rs:225 — "return Err(stopped(&old, step, &reason, &left));"; crates/mu-cli/tests/config_store.rs:2589 — "assert_eq!(renames, [first, Vec::new(), second]);"; crates/mu-cli/tests/config_store.rs:2620 — "(step.version.as_str(), step.renames.len()),"; crates/mu-server/tests/store.rs:2152 — "assert_eq!(config.layout_steps, []);" |  | 4 |
| The server passes the renames of a save | MET | crates/mu-server/src/store.rs:137 — "if kept.len() > STEPS_MAX {"; crates/mu-server/src/store.rs:2139 — "if from.renames.len() > RENAMES_MAX {"; crates/mu-server/src/store.rs:882 — "layout_steps: self.steps_of(&chosen.name),"; crates/mu-server/src/service.rs:451 — "Ok((block_name(&rename.from)?, block_name(&rename.to)?))"; crates/mu-server/src/store/rename.rs:265 — "keep_step(&self.layout_steps, name, step);"; crates/mu-cli/tests/config_store.rs:2511 — "assert_eq!(step.renames, vec![rename("main-2", "channels")]);"; crates/mu-cli/tests/config_store.rs:2647 — "assert_eq!(after, before);"; crates/mu-cli/tests/config_store.rs:2676 — "assert_eq!(steps_of_mine(&server).await, Vec::new());"; crates/mu-cli/tests/config_store.rs:2715 — "assert_eq!(after, before);"; crates/mu-cli/tests/config_store.rs:2743 — "assert_eq!(steps.len(), 32);"; crates/mu-cli/tests/config_store.rs:2589 — "assert_eq!(renames, [first, Vec::new(), second]);" |  | 4 |
| A rename changes the lists of worlds of the layout files | MET | crates/mu-server/src/write.rs:374 — "if is_old(pattern) {"; crates/mu-server/src/store/rename.rs:894 — "write::rename_in_worlds(text, old.as_str(), new.as_str())"; crates/mu-server/src/store/rename.rs:503 — "undo.push(Undo::Edit(edit.clone()));"; crates/mu-cli/tests/world_rename.rs:1383 — "text.replace("[\\"alpha/aria\\"", "[\\"gamma/gil\\"")"; crates/mu-server/tests/store.rs:2386 — "prop_assert_eq!(&renamed, &(old != new).then_some(new));"; crates/mu-server/tests/store.rs:2411 — "assert_eq!(renamed, Some(wanted));"; crates/mu-server/tests/store.rs:2043 — "assert_eq!(tree(dir.path()), before);"; crates/mu-cli/tests/client.rs:1260 — "right.iter().any(\|row\| row.trim() == "alpha/cara: hello")" |  | 4 |
| A rename refuses a layout file that does not load | MET | crates/mu-server/src/store/rename.rs:891 — ".map_err(\|bad\| WriteError::Refused(with_note(steps, snapshot, bad).text))?;"; crates/mu-server/src/store/rename.rs:899 — "&& layer_dirs().chain([LAYOUTS_DIR]).any(\|dir\| dir == path)"; crates/mu-cli/tests/world_rename.rs:1463 — "exits_naming(&output, 1, &[&["clients/layouts/old.toml"], texts].concat());"; crates/mu-cli/tests/world_rename.rs:1481 — "refused_for_a_layout(&text, &["mu migrate --apply"]).await;"; crates/mu-server/tests/store.rs:2128 — "assert!(text.starts_with(&format!("{locked}: ")), "{text}");"; crates/mu-server/tests/store.rs:1869 — "assert_eq!(tree(dir.path()), before, "{:?}", refusal.worlds);" |  | 4 |
| A rename keeps a change that somebody makes meanwhile | MET | crates/mu-server/src/write.rs:152 — "Some(found) if found == old => write_whole(target, shown, new).map(\|()\| Replaced::Written),"; crates/mu-server/src/store/edit.rs:35 — "Replaced::Other => Err(format!("{}: the file changed during the rename", self.path)),"; crates/mu-server/src/store/edit.rs:48 — "match write::replace_whole(&target, &self.path, self.new.as_bytes(), &self.old)? {"; crates/mu-server/tests/store.rs:2070 — "assert_eq!(read("clients/layouts/two.toml"), Some(edited));"; crates/mu-server/tests/store.rs:2105 — "(Some(edited), Some(""), None)"; crates/mu-cli/tests/world_rename.rs:1454 — "assert_eq!(fs::read_link(link).unwrap(), Path::new("a.toml"));" |  | 4 |
| A rename names each output that no longer shows the world | MET | crates/mu-server/src/store/rename.rs:935 — "if matched.is_empty() \|\| stays {"; crates/mu-server/src/service.rs:1957 — "unmatched: done.unmatched.iter().map(notice).collect(),"; crates/mu-cli/src/world.rs:448 — "warn_notices(&reply.unmatched);"; crates/mu-cli/tests/world_rename.rs:1508 — "error.lines().count() == 1 && names.iter().chain(texts).all(\|text\| error.contains(text)),"; crates/mu-cli/tests/world_rename.rs:1519 — "assert_eq!(stdout(&output), "alpha/aria: renamed to gamma/gil\\n");"; crates/mu-cli/tests/world_rename.rs:1537 — "matches!(texts[..], [text] if text.contains(GAME) && text.contains("\\"alpha/*\\"")),"; crates/mu-cli/tests/world_rename.rs:1566 — "&["outputs.comms.worlds", "op://MUSH/abc123/password"]," |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A rename of a world between two saves | crates/mu-cli/tests/config_store.rs: a_rename_of_a_world_keeps_the_chain_of_the_steps | covered | pass | 4 |
| A rename that fails | crates/mu-server/tests/store.rs: a_failed_rename_keeps_no_step | covered | pass | 4 |
| A layout file that is a link | crates/mu-cli/tests/config_store.rs: a_linked_layout_gets_its_step | covered | pass | 4 |
| The renames come back | crates/mu-cli/tests/config_store.rs: the_renames_come_back | covered | pass | 4 |
| A bad id | crates/mu-cli/tests/config_store.rs: a_bad_id | covered | pass | 4 |
| A server restart | crates/mu-cli/tests/config_store.rs: a_server_restart | covered | pass | 4 |
| The limit of one save | crates/mu-cli/tests/config_store.rs: the_limit_of_one_save | covered | pass | 4 |
| The oldest step goes | crates/mu-cli/tests/config_store.rs: the_oldest_step_goes | covered | pass | 4 |
| A list with the name of the world | crates/mu-cli/tests/world_rename.rs: the_lists_of_a_layout_file_get_the_new_name | covered | pass | 4 |
| Each form of a table | crates/mu-server/tests/store.rs: each_form_of_a_table_gets_the_new_name | covered | pass | 4 |
| A pattern with upper-case letters | crates/mu-cli/tests/world_rename.rs: an_upper_case_pattern_gets_the_new_name | covered | pass | 4 |
| A file that does not name the world | crates/mu-cli/tests/world_rename.rs: a_layout_file_keeps_its_name_and_its_bytes | covered | pass | 4 |
| The output shows the renamed world | crates/mu-cli/tests/client.rs: an_output_of_a_list_shows_the_renamed_world | covered | pass | 4 |
| A layout file that the server cannot write | crates/mu-cli/tests/world_rename.rs: a_failed_layout_write_undoes_the_rename | covered | pass | 4 |
| A journal that refuses the rename after the edit | crates/mu-server/tests/store.rs: a_journal_that_refuses_the_rename_undoes_the_files | covered | pass | 4 |
| A layout file with an unknown block | crates/mu-cli/tests/world_rename.rs: a_layout_file_that_does_not_load_refuses_the_rename | covered | pass | 4 |
| A layout file in an old form | crates/mu-cli/tests/world_rename.rs: a_layout_file_in_an_old_form_names_the_migration | covered | pass | 4 |
| A directory that the server cannot read | crates/mu-server/tests/store.rs: a_locked_client_directory_refuses_the_rename | covered | pass | 4 |
| A hand edit during the rename | crates/mu-server/tests/store.rs: a_hand_edit_during_the_rename_stays | covered | pass | 4 |
| A hand edit before the undo | crates/mu-server/tests/store.rs: a_hand_edit_before_the_undo_stays | covered | pass | 4 |
| Two names of one file | crates/mu-cli/tests/world_rename.rs: a_linked_layout_file_stays_a_link | covered | pass | 4 |
| A pattern of the old game | crates/mu-cli/tests/world_rename.rs: a_pattern_that_no_longer_matches_gives_a_line | covered | pass | 4 |
| A line and a last step that fails | crates/mu-cli/tests/world_rename.rs: a_failed_last_step_beside_the_line | covered | pass | 4 |
| Two patterns that matched | crates/mu-cli/tests/world_rename.rs: two_patterns_that_matched_give_one_line | covered | pass | 4 |
| A list that still matches | crates/mu-cli/tests/world_rename.rs: a_list_that_still_matches_gives_no_line | covered | pass | 4 |
| An output that no line places | crates/mu-cli/tests/world_rename.rs: an_output_that_no_line_places_gives_no_line | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(/a_rename_in_a_layout_keeps|each_form_of_a_table|does_not_name_the_world/)'` (round 4)
- exit 0: `cargo nextest run -p mu-server -p mu-cli --lib --test store --test world_rename --test config_migration --test migrate --locked` (round 4)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(/a_refused_rename|a_journal_that_refuses|a_hand_edit_|a_locked_client/)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=an_output_of_a_list_shows_the_renamed_world)'` (round 4)
- exit 0: `mise run docs:check` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(/_line$/)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli -p mu-server --test config_store --test store --locked -E 'test(/step|rename/)'` (round 4)
- exit 0: `mise run lint:changes` (round 4)
- exit 0: `mise run check` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=an_output_of_a_list_shows_the_renamed_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_bad_id)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_linked_layout_gets_its_step)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_rename_of_a_world_keeps_the_chain_of_the_steps)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_server_restart)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_limit_of_one_save)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_oldest_step_goes)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_renames_come_back)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_failed_last_step_beside_the_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_failed_layout_write_undoes_the_rename)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_layout_file_in_an_old_form_names_the_migration)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_layout_file_keeps_its_name_and_its_bytes)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_layout_file_that_does_not_load_refuses_the_rename)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_linked_layout_file_stays_a_link)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_list_that_still_matches_gives_no_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_pattern_that_no_longer_matches_gives_a_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=an_output_that_no_line_places_gives_no_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=an_upper_case_pattern_gets_the_new_name)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=the_lists_of_a_layout_file_get_the_new_name)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=two_patterns_that_matched_give_one_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_failed_rename_keeps_no_step)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_hand_edit_before_the_undo_stays)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_hand_edit_during_the_rename_stays)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_journal_that_refuses_the_rename_undoes_the_files)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_locked_client_directory_refuses_the_rename)'` (round 4)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=each_form_of_a_table_gets_the_new_name)'` (round 4)

## Dropped

None.

## Lens notes

- verify: The three read checks of tasks 1.6 and 2.2 hold: configuration.md lines 870, 894 and 895, configuration-ownership.md line 47, and layouts.md lines 246 and 248 make the statements.
- verify: The test the_oldest_step_goes is older than this change. Its 33 saves pass no rename in the request, and the scenario says that each has one. The THEN step does not depend on this, so the row stays covered.
- verify: unlisted-edge: a layout file whose table [outputs] mixes the dotted keys of two outputs, such as a.worlds, b.show, a.group. toml_edit 0.25.22 writes the dotted keys of one table together, so each line stays but its order can change. This comes from a read of the library source, not from a run.
- verify: The gap between the check of a file and its write is stated in the requirement, in Not covered of design.md (#1032), in the guide and in the comment of replace_whole, so it lowers no grade.
- verify: The wait of an_output_of_a_list_shows_the_renamed_world holds: the client chooses the layout by the name of the current world, so [alpha/cara] with [comms] shows only after the client applied the new configuration.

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
| crates/mu-cli/src/world.rs | 0c9a6c5eb28642ca569745898a89d2e3e71f2823 | sha256:b31e4ce9b564fa2d6d4d23401661835d7dd302fe7a280161150103f6c0cbc8cb |
| crates/mu-cli/src/world_import.rs | 023c3d843c43e963aeb2f8d2bf8f5a6d7ba11b35 | sha256:9d052c816a4be65d5956f549efac8386984fd598477b3f0b354f65ef80a15e9c |
| crates/mu-cli/tests/client.rs | 9f0cdf4a97163568f898a75ca81dc57c9fbecb58 | sha256:fc7daa073a5438bd8ed0c890c407e46a835a9c222ebe3ede227f303d03857a9b |
| crates/mu-cli/tests/config_store.rs | a4e3d19e98d4013099ad8bd4507f721d4dad1f38 | sha256:ec5c94f8936ac5cf7ef65dc4d074b4cfd73a3e719925b0af6d56627216749a79 |
| crates/mu-cli/tests/world_rename.rs | 95e41a5e83e29e49f8f1ee8fd856823e764baaea | sha256:3068dd43baccaf57d7afda82ec5b5a33167734eccf50198ff6792ae5cfabe7a3 |
| crates/mu-proto/proto/mu/v1/portal.proto | 13937364dc1173d632d0ff0ceb961fb27de57d46 | sha256:a34959eb84b846abef4af5d05a3b787914f88189af73bd9ef650726b82e763ba |
| crates/mu-server/src/migrate.rs | b3998d30b2fec8528cd1d817f7bbc584b553c70a | sha256:36212e48b00c7352ce8a96da6182eeb134a4c29b832a4499dfed8bb1d2ecab89 |
| crates/mu-server/src/service.rs | 3af79d9031689c41c7a5a59744151273d75ab73e | sha256:2058b8a667419b28510b9e13ccf9a2ceab78fc69d3411df4d173652f4a835d6b |
| crates/mu-server/src/store.rs | 958c75672be5f9bc2916adbed30644dcfa729812 | sha256:d4a50655cdd7873434ce0c16d1169eaec4f82fb869c368f2f67cf9487b69de04 |
| crates/mu-server/src/store/edit.rs | 5b19a95a1442e0a869b86747db0b24234a2d65ac | sha256:56f7ff1feb48dbc94d5c8a94bd30fcfbf990d9bad7a2d1a1d3379830fbc7c7f9 |
| crates/mu-server/src/store/rename.rs | 49abd710e238e86880f17563051b551ed2187937 | sha256:8018df367a241d33af7ffeadede31080e80742e5972bd44ec7d233da59512442 |
| crates/mu-server/src/write.rs | 728a11a9f0601207344bfc8b2df455d8d51cccd8 | sha256:c6a8c7ff3fef3f54c2051d306a4049112efeb1015193d85cae33e71c4761b642 |
| crates/mu-server/tests/store.rs | 7aeeac29f724ff416096d09cb693a5c66f3178dc | sha256:d3f55abf84ec73ddcd086e48a58f02a9b05ddabcdbecf7a80c1693a456d892f5 |
| docs/src/content/docs/decisions/configuration-ownership.md | 00a0261a61afbbc79aacb2cc9985ca156d9a2170 | sha256:7e7065b9f17156b2e3e65c148f4457e4c453ba9002b69921b18eaecbcc470bb9 |
| docs/src/content/docs/guides/configuration.md | d8959209b04dc89724f4a3d0b245ab9f6f667346 | sha256:6d93456736e1a8818c445f6d6cd10ece11bb16e63175816963c2faa20f93e10c |
| docs/src/content/docs/guides/layouts.md | bdb3ab48fdf596a7f5bb95e296cbba69484c21ad | sha256:f300c0178ff5a1ba776aaa4afd4af6f407555e4177fdf13311bb8ba6c4b1011e |
| openspec/changes/rename-layouts/.openspec.yaml | 9afcfde1f29fc0f872934972923ea6d963689862 |  |
| openspec/changes/rename-layouts/clarify.md | 29ca60b640d5192cb398e0405123aa7873bc1576 |  |
| openspec/changes/rename-layouts/design.md | f6aa4dc4bee60c2d1d9866b5cb476cab069f41ab |  |
| openspec/changes/rename-layouts/explore.md | 48c7bba2514c605320ae8a01751a2e42749e1c7c |  |
| openspec/changes/rename-layouts/proposal.md | 239c7c4b252f056d18fbb740e7e522456ecec40b |  |
| openspec/changes/rename-layouts/specs/config-store/spec.md | d8d8c7ac7cd588728aaa9f1189dec1f7724c3460 |  |
| openspec/changes/rename-layouts/specs/world-rename/spec.md | 0d3e880bd7e52e6a4b27dbda299dc706a561be23 |  |
| openspec/changes/rename-layouts/tasks.md | sha256:da0f66400d075783db50d5ce67a4f92b6dbebb8de8360a57b1c43c49bbe37bb5 |  |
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
