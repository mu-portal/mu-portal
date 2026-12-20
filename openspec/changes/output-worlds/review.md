---
verdict: approve
phase: plan
reviewed_at: 2026-12-20T17:57:35+00:00
head: 11e39531105e133798c8c914f73739024d870516
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 8298ab116ec945f90678e643cc62737312b4adac | c01ef56ff1b7e4626570a36d22327758fb040dd3dc23794d02cf08e251ca01c7 | e335d551c284 | changes-requested | 16 | 0 | 0 | 0 |  |
| 2 | plan | check | 11e39531105e133798c8c914f73739024d870516 | 0ebcdc1cc36bef313f1434ca44da654ea4bf8b82af81e11de320ac2f3b655a02 | 804a5df96c81 | approve | 0 | 0 | 0 | 0 |  |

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
| openspec/changes/output-worlds/design.md | 0cab25c1eb5847e3433f38beb2066fcf4070f84e |  |
| openspec/changes/output-worlds/explore.md | f1e3942da1eba4035f8276bb95cfdf899d501273 |  |
| openspec/changes/output-worlds/proposal.md | 1caa4b4149720666b942f8118f88bb869139b2b4 |  |
| openspec/changes/output-worlds/specs/client-layout/spec.md | b69c4bd85f9657cc59ad91e9d8172381738ffd18 |  |
| openspec/changes/output-worlds/specs/client-model/spec.md | 21aec53de8c0f631fdc9549cc38b783e84cd5120 |  |
| openspec/changes/output-worlds/specs/client-notices/spec.md | 3b523fc54e574d4135745ee329230462105cdd73 |  |
| openspec/changes/output-worlds/specs/config-store/spec.md | 941f26ee743b0ff392e3fd32a6a9c2da46b0dd0b |  |
| openspec/changes/output-worlds/specs/data-migration/spec.md | 7adf3b3986b02df430cf1a3c029592187b982dfe |  |
| openspec/changes/output-worlds/specs/layout-editing/spec.md | d3eb00c8d21e58b6cec53712fa1e7cd0b01c793a |  |
| openspec/changes/output-worlds/specs/terminal-client/spec.md | d136cb2129c6383e1bf14ba12d0a684d1abfc49a |  |
| openspec/changes/output-worlds/tasks.md | sha256:571ec4f8764d0aabc65343191ff8ec7d46279bf6cfac57a88ca45c9f78ecf21a |  |
