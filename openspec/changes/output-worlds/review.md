---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-20T17:54:17+00:00
head: 8298ab116ec945f90678e643cc62737312b4adac
round: 1
next_id: 17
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
| The change gives the table of an output a list `worlds` of patterns of world ids | goal | An output can show the streams of a set of worlds; The tables of a layout are checked; A bad list of worlds is refused; The output-set command changes the table of an output; The flag worlds of mu layout output-set takes the value of the command |
| and removes `all_worlds` | goal | The tables of a layout are checked; The table of an output in the API carries its worlds; The step output-worlds moves all_worlds to worlds |
| The table of an output can set `worlds`, a list of patterns of world ids. | what-changes | An output can show the streams of a set of worlds; The tables of a layout are checked; A bad list of worlds is refused |
| An output with `worlds` shows its streams for each world that matches a pattern, in one pane. If the current world changes, it keeps its lines. | what-changes | An output can show the streams of a set of worlds; A world sends a line by its own layout; A line shows in each output that matches it; The pane of a world |
| **BREAKING**: the field `all_worlds` goes away, with no alias and no warning period. `worlds = ["*"]` says the same thing. | what-changes | The tables of a layout are checked |
| **BREAKING**: in the API, `OutputTable.worlds` and `OutputChange.worlds` replace `all_worlds`, with no alias. The old field numbers and the old name are reserved. | what-changes | The table of an output in the API carries its worlds; EditLayout changes one line of a layout |
| A migration step `output-worlds` writes `worlds = ["*"]` in place of `all_worlds = true` in a layout file, and drops `all_worlds = false`. `mu migrate --apply` and `mu doctor --fix` run it. | what-changes | The step output-worlds moves all_worlds to worlds; The built binary migrates an old layout file |
| An output with no `worlds` follows the current world, as it does today. | what-changes | A world sends a line by its own layout; The output-set command changes the table of an output |
| Each line of an output with `worlds` names its owner, as a line of an output of all worlds does today. | what-changes | A line in an output of a set of worlds names its owner; A line has a kind and no part of the theme; No line has the mark of a notice; Keys change the current world; The echo of a send is in the stream sent |
| The table of `main` cannot set `worlds`. | what-changes | An output can show the streams of a set of worlds; At most one output is the main output |
| `/output-set <id> worlds <patterns>` and `mu layout output-set --worlds <patterns>` set the list. `worlds all` sets `["*"]`, and `worlds current` removes the field. | what-changes | The output-set command changes the table of an output; The flag worlds of mu layout output-set takes the value of the command; EditLayout changes one line of a layout |
| `[outputs.comms]` with `show = ["chan-*", "pages"]` and `worlds = ["alpha/*", "beta/bryn"]` shows those streams for the worlds of `alpha` and for `beta/bryn`. | what-changes | An output can show the streams of a set of worlds |
| A pattern is a glob with `*` and `?`, as in `show`. It matches the full id of a world, such as `alpha/aria`, and `*` also matches the `/`. | what-changes | An output can show the streams of a set of worlds |
| A pattern with no `*` and no `?` must be a world id. So `worlds = ["alpha"]` makes its layout bad, and the error names the field and the pattern. | what-changes | A bad list of worlds is refused |
| Without `worlds` in its table, no pane shows more than one world. No default and no built-in layout sets it. | what-changes | A world sends a line by its own layout; At most one output is the main output |
| After an update, a layout file with `all_worlds` is bad, and the client skips it, as it skips any bad layout file. The notice of the server names the file, the step `output-worlds` and `mu migrate --apply`, and so do `mu layout list` and `mu doctor`. | what-changes | The tables of a layout are checked; The built binary migrates an old layout file |
| `mu migrate --apply` changes the file and leaves `<file>.before-output-worlds` beside it. You do not edit the file by hand. | what-changes | The built binary migrates an old layout file; The step output-worlds moves all_worlds to worlds |
| An empty `worlds` list makes its layout bad, and so does a list of more than 32 patterns or a pattern of more than 129 characters. | what-changes | A bad list of worlds is refused |
| A pattern that matches no world of the server is no error. A world that comes later can match it. | what-changes | An output can show the streams of a set of worlds |
| The current world gets no special place. An output with `worlds` that leaves it out shows none of its lines. | what-changes | An output can show the streams of a set of worlds |
| If no output shows a stream for a world, that stream counts as not shown for that world. So the notice of a stream with no output still tells the truth. | what-changes | A line shows in each output that matches it |
| A layout must keep an output of the notices. If an output with `worlds` is that output, its list must hold `*`. | what-changes | An output of a set of worlds keeps the notices only with the pattern of every world |
| A client of one build on a server of another build does not see the field of the other build. `mu doctor` reports a server of another build. | what-changes | The table of an output in the API carries its worlds |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | D6 draws the owner prefix only for a line that has an owner, but the core gives a line of no world no owner, so the `client: ` prefix of a notice of no world in a pane with `worlds` is lost. | specs/client-layout/spec.md > Scenario: A notice of no world in a list of one game — "**THEN** the pane of `notices` shows a line that starts with `client: 🔶 `" | State in D5 that a pane whose owner is `Worlds` gives a line of the owner `Client` the owner `client` (so `Line.owner` is set for every line of a shared pane), or keep in D6 a pane-level test of `Owner::Worlds` that draws `client` for a line with no owner. |  | severity? should-fix 0.76 | unmet-requirement |
| R-2 | plan-approach | blocker | in-change | D8 makes `--worlds` a text flag, so `--worlds focus` is a bad pattern with status 1, while the command-names scenario that task 3.2 says still passes requires status 2. No delta of this change modifies that scenario. | specs/config-store/spec.md > Requirement: The flag worlds of mu layout output-set takes the value of the command — "IF a pattern is bad, THEN the verb SHALL exit with status 1, name the pattern and write nothing." | Add to the config-store delta a MODIFIED copy of `The verbs of mu layout and mu world take the names of the client commands` whose scenario expects status 1 and `focus` in stderr for `--worlds focus`, map it to D8, and make task 3.2 change that test, not keep it. |  |  | unmet-requirement |
| R-3 | plan-approach | should-fix | in-change | Task 7.2 checks the forms of `worlds` against the argument description in `crates/mu-tui/src/registry.rs`, but that file only looks the entry up; the description text is in `SHARED_ENTRIES` of `crates/mu-model/src/commands.rs`. | tasks.md > 7. Docs and the change note — "the forms of `worlds` match the description of the argument in `crates/mu-tui/src/registry.rs`" | Name `crates/mu-model/src/commands.rs` (the shared entry `output-set`) in the read check of task 7.2, and as the place of the description in D8 and task 4.3. |  |  | false-test |
| R-16 | plan-approach | should-fix | in-change | the requirement 'A place changes no table' carries no item of the proposal's What Changes and no part of the goal | review > intent — "A place changes no table" | add the item to proposal.md, or drop the requirement |  |  | next-change |
| R-4 | plan-edges | should-fix | in-change | The verify filter of task 2.2 does not select a_pattern_that_matches_no_world, so the named verification passes without running the test of its scenario. | tasks.md > 2. The field worlds in mu-config — "Add the tests `a_pattern_that_matches_no_world`, `the_old_field_all_worlds`, `an_empty_list_of_worlds`" | Add test(matches_no_world) to the filter of task 2.2 (the name holds no worlds, world_id, wildcard, upper_case or notices_output), or rename the test so the filter selects it. |  |  | false-test |
| R-5 | plan-edges | should-fix | in-change | The verify filter of task 4.2 does not select a_list_that_leaves_out_the_current_world, so the task's verification never runs the proof of its scenario. | tasks.md > 4. The client core — "Add the tests `two_worlds_of_three`, `a_list_that_leaves_out_the_current_world`, `one_world_in_the_list`" | Add test(leaves_out_the_current_world) to the filter of task 4.2. |  |  | false-test |
| R-6 | plan-edges | should-fix | in-change | The verify filter of task 6.2 does not select mu_doctor_before_and_after_the_step, whose name holds after_the_step and not of_the_step. | tasks.md > 6. The migration step — "and `mu_doctor_before_and_after_the_step` to `crates/mu-cli/tests/doctor.rs`" | Change the filter of task 6.2 to test(_the_step) or add test(mu_doctor_before_and_after_the_step). |  |  | false-test |
| R-7 | plan-edges | should-fix | in-change | the_table_main and the sample give main only all_worlds = false, which the generic false rule already drops, so the main branch of apply (drop whatever value) is never tested with true. | specs/data-migration/spec.md > Requirement: The step output-worlds moves all_worlds to worlds — "It SHALL drop `all_worlds` from the table `main`, and keep a `worlds` that a table already has." | Give [outputs.main] all_worlds = true in the scenario The table main and in the test the_table_main of crates/mu-server/tests/config_migration.rs, and assert main holds neither all_worlds nor worlds; or add the true case beside the false case. |  |  | false-test |
| R-8 | plan-edges | should-fix | in-change | D9 makes find and apply handle an output table written as an inline table, and no test or sample of task 6.1 holds an inline table. | design.md > D9: The step output-worlds — "`apply` visits each table of `outputs`, as a table or an inline table." | Add an_inline_table_of_outputs to crates/mu-server/tests/config_migration.rs in task 6.1: [outputs] with chat = { show = ["chat"], all_worlds = true }, assert worlds = ["*"] in the inline table and that the layout loads; put one inline table into the sample so the_steps_give_the_same_text_twice covers it. |  |  | wrong-behaviour |
| R-9 | plan-edges | should-fix | in-change | The absent case of the three-state worlds change (keep the field) has no test: every planned test sets or removes worlds, and the field-stays test has no worlds. | specs/config-store/spec.md > Requirement: The table of an output in the API carries its worlds — "an absent list SHALL keep the field, an empty list SHALL remove it, and any other list SHALL replace it." | Add an_absent_list_keeps_the_worlds to crates/mu-cli/tests/client_library.rs in task 3.1: EditLayout with a change of show only on comms with worlds = ["*"], then assert the file still holds worlds = ["*"]. |  |  | wrong-behaviour |
| R-10 | plan-edges | should-fix | in-change | The requirement refuses an empty pattern, and no planned test passes worlds = [""]; only the empty list is tested. | specs/client-layout/spec.md > Requirement: A bad list of worlds is refused — "holds a pattern that is empty, longer than 129 characters, or has a character other than" | Add an_empty_pattern to crates/mu-config/tests/layout.rs in task 2.1: worlds = [""] gives an error that names outputs.side.worlds. |  |  | unmet-requirement |
| R-11 | plan-edges | should-fix | in-change | two_worlds_of_three asserts the absence of [Public] three with no sync point for that line, so the test passes when the line simply has not arrived yet. | specs/client-layout/spec.md > Scenario: Two worlds of three — "**AND** no pane of `chat` shows `[Public] three`" | In two_worlds_of_three of crates/mu-cli/tests/client.rs, wait for the warning line of gamma/gil that names chat (the stream no output shows for that world) before the assertion that no chat pane holds [Public] three. |  |  | false-test |
| R-12 | plan-fit | should-fix | in-change | D2 restates the 129-character limit as 2 * PART_MAX + 1 and a second PATTERNS_MAX of 32, though WORLD_KEY_MAX and stream::PATTERNS_MAX exist. | design.md > D2: A list of world patterns in mu-config — "at most `PATTERNS_MAX` (32) patterns" | Use WORLD_KEY_MAX for the pattern length and the existing PATTERNS_MAX from stream.rs for the list length, and say so in D2 and Reuse. |  |  | drift |
| R-13 | plan-edges | suggestion | in-change | mu layout output-set --worlds '' is an error by D2, while --show '' resets its field; no scenario or test covers the empty flag and Not covered does not list it. | design.md > D2: A list of world patterns in mu-config — "`current` removes the field, an empty text is an error, and any other text is a list." | Add an_empty_worlds_flag to crates/mu-cli/tests/layout.rs in task 3.2: --worlds '' exits with status 1, names --worlds, and leaves the file bytes as they were. |  | severity? should-fix 0.66 |  |
| R-14 | plan-edges | suggestion | in-change | WorldPatterns has an unbounded domain with a round trip (read, lower case, text of the table, TableFile, API message and back) that a few example tests do not pin. | design.md > D2: A list of world patterns in mu-config — "Each `WorldPattern` keeps its text in lower case and a `wildmatch::WildMatch`" | Add a proptest in crates/mu-config/src/world_id.rs, after world_id_round_trip: for 1 to 32 patterns of the allowed characters, WorldPatterns::new of to_texts gives the same list, and a pattern with no wildcard that WorldId parses matches that id. |  |  |  |
| R-15 | plan-fit | suggestion | in-change | WorldPatterns repeats the list code of Patterns (new with a count limit, read split on spaces and commas, to_texts, matches, Display) and varies only the per-pattern check. | design.md > D2: A list of world patterns in mu-config — "splits a typed value on spaces and commas, as `Patterns::read` does" | Share the split and the list wrapper, with the per-pattern validation as the parameter, or at least share the split helper. |  |  |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 8298ab116ec945f90678e643cc62737312b4adac | c01ef56ff1b7e4626570a36d22327758fb040dd3dc23794d02cf08e251ca01c7 | e335d551c284 | changes-requested | 16 | 0 | 0 | 0 |  |

## Judge

judge: 30 questions, 0.002 USD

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

- plan-approach: The requirement map gives `Keys change the current world` and `The echo of a send is in the stream sent` only D5, but their changed scenarios assert the owner prefix (`beta/bryn: > @@`, `alpha/aria: > one`) that D6 draws. Adding D6 to those rows would make the map match the THEN steps.
- plan-approach: Task 8.1 fails on any `all_worlds` under `docs`, but task 7.1 asks the layouts guide to explain how to move a layout file of an older build, which will probably name the old field. Either the guide avoids the name or 8.1 excludes `docs/src/content/docs/guides/layouts.md` and `guides/doctor.md`.
- plan-approach: Task 2.1 says to add `the_main_output_of_all_worlds` to `crates/mu-config/tests/layout.rs`, but that test already exists there (line 1937), so the task changes it rather than adding it.
- plan-approach: Checked against head: `all_worlds` in `OutputTable`, `TableFile` (deny_unknown_fields) and `TableChange`; the main check at table.rs:199; `Owner::All` and `of_output`; `route` and `unshown`; the warning of a stream with no output, which names the world; proto fields 3 and 4, `PatternList`, `reserved 4` in `NewLogin`; three mappings in service.rs; `STEPS` is empty, with `old_forms` feeding the store and doctor notices; command-names' step has kind `ClientLayer`, so it does not chain with this Layout step.
- plan-edges: I1: A pane of a list holds the list of its table; a pane of one world never gets a line of another \| enforced at crates/mu-model/src/key.rs and state/lines.rs \| boundary test two_lists_for_one_id, a_world_with_another_layout (crates/mu-cli/tests/client.rs)
- plan-edges: I2: A pattern with no wildcard is a world id, and holds at most 129 characters \| enforced at crates/mu-config/src/world_id.rs (planned) \| boundary test a_game_name_with_no_wildcard, a_list_of_worlds_at_both_limits (129), a_pattern_of_130_characters (130)
- plan-edges: I3: output-worlds follows command-names in STEPS and gives the same text twice \| enforced at crates/mu-server/src/migrate.rs \| boundary test output_worlds_follows_command_names, the_steps_give_the_same_text_twice (determinism on the sample, not idempotency on its output; find is false after apply, so a second run is a no-op)
- plan-edges: I4: /output-set and mu layout output-set read worlds through worlds_value \| enforced at crates/mu-config/src/world_id.rs (planned) \| boundary test a_list_of_worlds, every_world_by_a_word, back_to_the_current_world, worlds_with_no_value; CLI empty flag none (ped-10)
- plan-edges: I5: The API holds no all_worlds and reserves field 3 / 4 and the name \| enforced at portal.proto \| boundary test none (review only, as design states)
- plan-edges: I6: A worlds list holds 1 to 32 patterns \| enforced at WorldPatterns (planned) \| boundary test an_empty_list_of_worlds (0), a_list_of_worlds_at_both_limits (32), a_list_of_33_worlds (33)
- plan-edges: I7: A pattern holds only a-z, 0-9, -, /, *, ? after lower case, and is not empty \| enforced at WorldPattern (planned) \| boundary test a_character_that_no_world_id_holds, a_pattern_in_upper_case; empty pattern none (ped-7)
- plan-edges: I8: The table of main never sets worlds \| enforced at check in crates/mu-config/src/layout/table.rs \| boundary test the_main_output_of_all_worlds, the_table_of_main_with_all_worlds_in_a_layout_with_no_main, a_list_of_worlds_for_main
- plan-edges: I9: An output with worlds counts as the notices output only with the pattern * \| enforced at check in table.rs \| boundary test the_only_notices_output_of_one_game (refused) and _of_every_world (taken), a_command_that_narrows_the_only_notices_output
- plan-edges: I10: A change of a table keeps an absent worlds, removes on empty, replaces on a list \| enforced at TableChange and the EditLayout mapping in crates/mu-server/src/service.rs \| boundary test an_empty_list_in_a_change; absent none (ped-6)
- plan-edges: I11: find is true only for a boolean all_worlds in a table of outputs of a layout file \| enforced at the step (planned) \| boundary test a_value_that_is_no_boolean, a_client_layer_with_the_key; inline table none (ped-5)
- plan-edges: I12: apply drops all_worlds from main whatever its value, keeps an existing worlds \| enforced at the step (planned) \| boundary test the_table_main with false only (ped-4), a_table_with_both_keys
- plan-edges: I13: * matches / in a world id \| enforced at wildmatch 2.7.0 (no path semantics in src/lib.rs) \| boundary test a_page_from_another_world with worlds = ["*"]
- plan-edges: No enforcement script exists for these invariants (all are Rust code still to write), so no probe ran.
- plan-edges: The server-side refusal of a bad pattern in an EditLayout change from a raw API caller has no planned test; the CLI refuses before the call. Not raised as an eleventh finding.
- plan-edges: Task 4.1 names the client-model test only as the test of the scenario A pane of all worlds; it is a_line_names_its_owner in crates/mu-model/tests/lines.rs, which the crate-wide verify runs.
- plan-fit: The other Reuse rows were read at the design text only, not against every file.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: A notice of no world in a list of one game"],"**THEN** the pane of `notices` shows a line that starts with `client: \\ud83d\\udd36 `"] | fixed | d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  | severity? should-fix 0.76 | D6 draws the owner prefix only for a line that has an owner, but the core gives a line of no world no owner, so the `client: ` prefix of a notice of no world in a pane with `worlds` is lost. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Requirement: The flag worlds of mu layout output-set takes the value of the command"],"IF a pattern is bad, THEN the verb SHALL exit with status 1, name the pattern and write nothing."] | fixed | d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | D8 makes `--worlds` a text flag, so `--worlds focus` is a bad pattern with status 1, while the command-names scenario that task 3.2 says still passes requires status 2. No delta of this change modifies that scenario. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","7. Docs and the change note"],"the forms of `worlds` match the description of the argument in `crates/mu-tui/src/registry.rs`"] | fixed | d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | Task 7.2 checks the forms of `worlds` against the argument description in `crates/mu-tui/src/registry.rs`, but that file only looks the entry up; the description text is in `SHARED_ENTRIES` of `crates/mu-model/src/commands.rs`. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The field worlds in mu-config"],"Add the tests `a_pattern_that_matches_no_world`, `the_old_field_all_worlds`, `an_empty_list_of_worlds`"] | fixed | d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | The verify filter of task 2.2 does not select a_pattern_that_matches_no_world, so the named verification passes without running the test of its scenario. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","4. The client core"],"Add the tests `two_worlds_of_three`, `a_list_that_leaves_out_the_current_world`, `one_world_in_the_list`"] | fixed | d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | The verify filter of task 4.2 does not select a_list_that_leaves_out_the_current_world, so the task's verification never runs the proof of its scenario. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","6. The migration step"],"and `mu_doctor_before_and_after_the_step` to `crates/mu-cli/tests/doctor.rs`"] | fixed | d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | The verify filter of task 6.2 does not select mu_doctor_before_and_after_the_step, whose name holds after_the_step and not of_the_step. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/data-migration/spec.md","Requirement: The step output-worlds moves all_worlds to worlds"],"It SHALL drop `all_worlds` from the table `main`, and keep a `worlds` that a table already has."] | fixed | d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | the_table_main and the sample give main only all_worlds = false, which the generic false rule already drops, so the main branch of apply (drop whatever value) is never tested with true. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D9: The step output-worlds"],"`apply` visits each table of `outputs`, as a table or an inline table."] | fixed | d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | D9 makes find and apply handle an output table written as an inline table, and no test or sample of task 6.1 holds an inline table. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/config-store/spec.md","Requirement: The table of an output in the API carries its worlds"],"an absent list SHALL keep the field, an empty list SHALL remove it, and any other list SHALL replace it."] | fixed | d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | The absent case of the three-state worlds change (keep the field) has no test: every planned test sets or removes worlds, and the field-stays test has no worlds. |
| R-10 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Requirement: A bad list of worlds is refused"],"holds a pattern that is empty, longer than 129 characters, or has a character other than"] | fixed | d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | The requirement refuses an empty pattern, and no planned test passes worlds = [""]; only the empty list is tested. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-layout/spec.md","Scenario: Two worlds of three"],"**AND** no pane of `chat` shows `[Public] three`"] | fixed | d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | two_worlds_of_three asserts the absence of [Public] three with no sync point for that line, so the test passes when the line simply has not arrived yet. |
| R-12 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D2: A list of world patterns in mu-config"],"at most `PATTERNS_MAX` (32) patterns"] | fixed | d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | D2 restates the 129-character limit as 2 * PART_MAX + 1 and a second PATTERNS_MAX of 32, though WORLD_KEY_MAX and stream::PATTERNS_MAX exist. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: A list of world patterns in mu-config"],"`current` removes the field, an empty text is an error, and any other text is a list."] | fixed | d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  | severity? should-fix 0.66 | mu layout output-set --worlds '' is an error by D2, while --show '' resets its field; no scenario or test covers the empty flag and Not covered does not list it. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: A list of world patterns in mu-config"],"Each `WorldPattern` keeps its text in lower case and a `wildmatch::WildMatch`"] | fixed | d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | WorldPatterns has an unbounded domain with a round trip (read, lower case, text of the table, TableFile, API message and back) that a few example tests do not pin. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: A list of world patterns in mu-config"],"splits a typed value on spaces and commas, as `Patterns::read` does"] | fixed | d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | WorldPatterns repeats the list code of Patterns (new with a count limit, read split on spaces and commas, to_texts, matches, Display) and varies only the per-pattern check. |
| R-16 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["review","intent"],"A place changes no table"] | fixed | d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | the requirement 'A place changes no table' carries no item of the proposal's What Changes and no part of the goal |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/output-worlds/.openspec.yaml | a23d9514b74146c8b251768157dc193b5239edaf |  |
| openspec/changes/output-worlds/clarify.md | c2e64f5190eb475edd2cf721dd5df33b237b8cee |  |
| openspec/changes/output-worlds/design.md | b67dec7298a4ce880d0f7082d231f47f399ebb44 |  |
| openspec/changes/output-worlds/explore.md | f1e3942da1eba4035f8276bb95cfdf899d501273 |  |
| openspec/changes/output-worlds/proposal.md | d5c9d8a1caa4ec7c9835c2aa50d1213ed880549b |  |
| openspec/changes/output-worlds/specs/client-layout/spec.md | f46f761d20e10022a93d918f7c3715f1ddbb5ff9 |  |
| openspec/changes/output-worlds/specs/client-model/spec.md | 21aec53de8c0f631fdc9549cc38b783e84cd5120 |  |
| openspec/changes/output-worlds/specs/client-notices/spec.md | 3b523fc54e574d4135745ee329230462105cdd73 |  |
| openspec/changes/output-worlds/specs/config-store/spec.md | 34621bcddb6c9d8924762f9bd44fd6266c8526da |  |
| openspec/changes/output-worlds/specs/data-migration/spec.md | f017384de847391949d5da72df7699c5e3fe0338 |  |
| openspec/changes/output-worlds/specs/layout-editing/spec.md | d3eb00c8d21e58b6cec53712fa1e7cd0b01c793a |  |
| openspec/changes/output-worlds/specs/terminal-client/spec.md | d136cb2129c6383e1bf14ba12d0a684d1abfc49a |  |
| openspec/changes/output-worlds/tasks.md | sha256:571be055af6735964392c271705722cfb25d5c365d16c2088f2e4d505fc8b5a8 |  |
