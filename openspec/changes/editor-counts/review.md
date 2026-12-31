---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-31T15:16:19+00:00
head: 26ac34a408f85fa8f12ad28fcfa54e17c9da665c
round: 1
next_id: 19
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
| Each editor pane shows a small readout of its own text: the count of characters, of words and of lines | goal | An editor shows the counts of its text; Each count has one meaning |
| the part of the buffer that the text uses, against a limit of 1 MB | goal | The limit count is a percent of the draft limit; A text above the limit shows that it is not saved |
| the part that is left, against a limit of 1 MB | goal | The limit count is a percent of the draft limit |
| The readout is small. It does not take a row from the text. | goal | An editor shows the counts of its text; The readout sits on a divider line; A narrow editor shortens the readout |
| its section is separately themable/adjustable | goal | The editor counts have a style; The counts above the limit have a style; A layer sets each field of the counts |
| allow different parts of it to be enabled | goal | The field show picks the counts |
| the words shortened to letters or removed entirely | goal | The field labels sets the words of the counts |
| Each editor shows the counts of its own text on a divider line: the characters, the words, the lines, and the part of the 1 MiB draft limit that the text uses. | what-changes | An editor shows the counts of its text; The readout sits on a divider line; Each count has one meaning; The limit count is a percent of the draft limit |
| A new client table `[editor-counts]` sets which counts show, their order, and how they are labeled. | what-changes | The field show picks the counts; The field labels sets the words of the counts; A layer sets each field of the counts |
| Two new theme parts style the readout. | what-changes | The editor counts have a style; The counts above the limit have a style |
| Place: the right end of the divider line below the editor. If no line is below, the readout takes the line above. An editor with neither line shows nothing. The readout takes no row from the text. | what-changes | The readout sits on a divider line; An editor shows the counts of its text |
| When a shared line lies between two stacked editors, it belongs to the upper editor. | what-changes | A shared line belongs to the upper editor |
| The readout shows only while the editor holds text, and not in arrange mode. | what-changes | An editor shows the counts of its text; Arrange mode hides the readout |
| Characters are counted as the status line segment `typed` counts them. Words are runs of text between spaces and line breaks. Lines are the lines that the person broke, not the wrapped rows. | what-changes | Each count has one meaning |
| The percent is rounded down, and reads `<1%` below 1. | what-changes | The limit count is a percent of the draft limit |
| A count of one is singular: `1 line`. | what-changes | Each count has one meaning |
| Above 1,048,576 bytes the readout takes the warning color and reads `over 1 MiB, not saved` in place of the percent. Even with the percent turned off, it does so. The warning notice stays as it is. | what-changes | A text above the limit shows that it is not saved; The counts above the limit have a style |
| In a narrow editor the lines go first, then the words, then the percent. Above the limit the warning stays longest. If nothing fits, the line stays plain. | what-changes | A narrow editor shortens the readout |
| Defaults: `show = ["chars", "words", "lines", "limit"]` and `labels = "words"`. `show = []` turns the readout off. `labels` is `words`, `letters` or `none`, one value for all counts. | what-changes | The field show picks the counts; The field labels sets the words of the counts |
| Refusals: an unknown name, a name twice, or a value of the wrong type makes the client layer bad, as for `[statusline]`. | what-changes | A bad table of counts makes its layer bad |
| Theme parts `editor-count` and `editor-count-over`. With no theme setting they give the color of the divider line and the warning color. | what-changes | The editor counts have a style; The counts above the limit have a style |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-fit | blocker | in-change | D3 adds one more copy of the rule 'text over DRAFT_MAX bytes is not saved', which mu-model and mu-tui already write several times. | specs/editor-counts/spec.md > Requirement: A text above the limit shows that it is not saved — "IF the text of an editor has more than 1,048,576 bytes, THEN its readout SHALL show `over 1 MiB, not saved`" | Add one predicate beside DRAFT_MAX in mu-model (for example `over_draft_max(bytes)`), name it in D3 and `## Reuse`, and call it from the readout and from the existing comparisons. |  | severity? suggestion 0.73 | drift |
| R-2 | plan-edges | should-fix | in-change | The three scenarios of a bad table end in one stderr line of `mu config show`, and the only covering task proves them in the layer tests of mu-config, which run no server and no `mu`. The file name, the field path and the one line stay unproven. | specs/editor-counts/spec.md > Requirement: A bad table of counts makes its layer bad — "**THEN** stderr holds one line that contains `clients/global.toml`, `editor-counts.show` and `bytes`" | Plan in task 1.3 the tests `an_unknown_count`, `a_count_twice` and `an_unknown_label_form` in `crates/mu-cli/tests/config_store.rs`, each with `one_line_with` as `an_unknown_segment` has it, and add `A bad table of counts makes its layer bad` to its `Covers:`. |  |  | false-test |
| R-3 | plan-edges | should-fix | in-change | The scenario of a device layer ends in two stdout lines with their sources from a running server. The plan names a merge test in mu-config and one unit test in `config_verb.rs`, so no named test shows that the server puts the merged table and its sources into the reply. | specs/editor-counts/spec.md > Requirement: A layer sets each field of the counts — "**THEN** stdout holds `editor-counts.show = ["lines"]` with the source `clients/devices/laptop.toml`" | Plan in task 1.3 a test `a_device_sets_the_count_list` in `crates/mu-cli/tests/config_store.rs` that starts a server on the two layer files and asserts both stdout lines with `has_lines`, and assert the two default lines there too. |  |  | false-test |
| R-4 | plan-edges | should-fix | in-change | D2 depends on an empty `show` in the message meaning off and on an absent message meaning the defaults. No task names a test of either value on the way from the reply to the client configuration. | design.md > D2: The configuration reply gets one message — "A client that gets no message keeps its defaults, so an empty `show` in a message means "off" and never "not sent"." | Add the property to `## Invariants`. In task 1.3 name a mu-model test, shaped as `a_server_that_sends_no_settings`, for no message, a message with an empty `show`, and no message after a set one. Extend `tables_that_an_older_server_does_not_send_have_their_defaults` with the two count fields. |  |  | wrong-behaviour |
| R-5 | plan-edges | should-fix | in-change | No planned test has a readout that fits exactly. The scenarios use 40, 30, 20 and 10 columns, and `11 chars` needs 11, so a fit check that is too strict by one passes. `two_editors_side_by_side`, the test of I2, has 44 cells of readout in about 59 columns and cannot fail. Editors of 1 and 2 columns are legal and are not tested. | specs/editor-counts/spec.md > Requirement: A narrow editor shortens the readout — "IF the readout, its two blank cells and one cell of the line need more columns than the editor has, THEN the client SHAL" | Extend `a_narrow_editor_shortens_the_readout` of task 2.1 with `hello world` at 36 and 35 columns, 26 and 25, 11 and 10, and with 2 columns and 1 column, and with the warning alone at 24 and 23 columns. Name this test in I2. |  |  | false-test |
| R-6 | plan-edges | should-fix | in-change | D4 gives a shared line to the upper editor also while that editor is empty. The one scenario has text in both editors, so an implementation that lets the lower readout take the line of an empty upper editor passes `a_shared_line_is_the_upper_editors`. | design.md > D4: One draw step puts the readout on the lines — "The second condition gives a shared line to the upper editor, also while the upper editor is empty." | Add a scenario to the requirement: the upper editor is empty, the lower one holds `two three`, and row 23 holds `─` in each column. Assert it in `a_shared_line_is_the_upper_editors` of task 2.2. |  |  | false-test |
| R-7 | plan-edges | should-fix | in-change | The percent is rounded down, and no scenario has a value above 1 percent that rounding to the nearest changes. A text of 1,048,575 bytes would read `100% of 1 MiB` with the wrong rounding, and each planned scenario would still pass. | specs/editor-counts/spec.md > Requirement: The limit count is a percent of the draft limit — "The limit count SHALL show the bytes of the text as a percent of 1,048,576, rounded down, followed by ` of 1 MiB`." | Add the scenario of 1,048,575 letters `a`, which reads `99% of 1 MiB`, and assert it in `the_limit_is_a_percent_of_bytes` of task 2.1. |  |  | false-test |
| R-8 | plan-fit | should-fix | in-change | The new module writes its own characters count, while the statusline segment `typed` already has that rule and I3 requires the two to agree. | design.md > Invariants — "I3: The characters count of a text is the count of the statusline segment `typed` for that text." | Give the characters count one function in the new module and call it from the `typed` arm of statusline.rs too. Say so in D3 and `## Reuse`; the behaviour of `typed` does not change. |  |  | drift |
| R-9 | plan-fit | should-fix | deviates-design | D3 counts from the lines and adds one byte for each line break itself, a second form of the join that `EditorState::text` owns. | design.md > D3: The text of the readout is a module of its own — "The bytes include one for each line break, as the text that the client saves does."; scope basis: design.md > D3: The text of the readout is a module of its own — "It takes the lines of an editor and gives the counts" | Let the module take the `&str` of `EditorState::text()` and count code points, words, lines and bytes from it. The counts are cached until the next edit, so the join runs once for each change. |  | scope? in-change 0.90 | drift |
| R-10 | plan-fit | should-fix | in-change | The words form of the lines count (`1 line`, `N lines`) repeats the helper `line_count` of mu-model, which the design does not name. | specs/editor-counts/spec.md > Requirement: Each count has one meaning — "A count of one SHALL read `char`, `word` or `line`, and each other count `chars`, `words` or `lines`." | Export `line_count` from mu-model and use it for the lines count in the `words` form. Name it in `## Reuse`. |  | severity? suggestion 0.64 | drift |
| R-11 | plan-approach | suggestion | in-change | D3 drops the counts at each edit, but the only edit hook of the editor state, `textarea()`, also runs as a read in each draw of the editor with the input focus. A drop placed there counts the text again at each draw, which the goal of the design excludes. | design.md > D3: The text of the readout is a module of its own — "The editor state keeps the counts and drops them at each edit and at each new text." | Say in D3 that `command_text` reads the text through a shared accessor that drops no counts, so only `textarea()` for an edit and `set_text` drop them. |  | severity? should-fix 0.62 |  |
| R-12 | plan-approach,plan-fit | suggestion | in-change | pap-2: The design takes the test helpers from `time_divider.rs`, but those build a `Divider` and draw an output pane. None starts a client, types, pastes or reads the screen, which each planned test needs.; pfi-6: `## Reuse` takes test helpers from time_divider.rs, which renders one pane; drawn-screen helpers for a client are in tests/support/mod.rs. | design.md > Reuse — "with the helpers of `crates/mu-tui/tests/time_divider.rs`" | pap-2: Name `crates/mu-tui/tests/support/mod.rs` and `crates/mu-tui/tests/support/client.rs` as the source of the helpers in Reuse.; pfi-6: Name `crates/mu-tui/tests/support/mod.rs` (`type_text`, `press`, `row_of`, `layout_file`) as the test helpers in `## Reuse`. |  | severity? should-fix 0.61 |  |
| R-13 | plan-approach | suggestion | in-change | The goal asks for the part of the limit that is used and the part that is left. The readout shows only the percent used, and no artifact says that the part left is dropped or why. Choice C3 of explore.md records only the percent used. | .openspec.yaml > goal — "the part of the buffer that the text uses, and the part that is left" | Add one line to the list `Not in this change` of proposal.md: the readout shows no separate count of the part left, because the percent used of 1 MiB gives it. |  |  |  |
| R-14 | plan-edges | suggestion | in-change | The readout takes the style of the line also while the line is lit under the mouse or in a drag. D5 says so, and no scenario and no named test has a lit line. | design.md > D5: Two theme parts add to the style under them — "so with no field set the readout looks like the line, also while the line is lit under the mouse." | Add a case to `the_readout_has_the_line_style` of task 2.2: the mouse is over a movable line with a readout, and the cells of the readout have the style `rule-active`. |  | severity? should-fix 0.69 |  |
| R-15 | plan-edges | suggestion | in-change | I1 holds over each layout, size and text, and its test `default_readout` draws one layout that has a line below the editor. The solver can also put two panes together with no divider, and there a wrong row check would write on the next pane. | design.md > Invariants — "I1: The readout changes no cell of a pane, only cells of a divider line. Enforced: `crates/mu-tui/src/view.rs`. Test: `d" | Add a proptest property to `crates/mu-tui/tests/editor_counts.rs`, shaped as `a_time_divider_stays_in_its_row`: over layouts, sizes, texts and lists, the frame with the readout and the frame with `show = []` differ only in cells of `solved.dividers` inside the columns of an editor. |  |  |  |
| R-16 | plan-edges | suggestion | in-change | The client can get a reply with an unknown count, a repeated count or an unknown label form, such as from a newer server. Neither a scenario nor `Not covered` says what the client then keeps, while the statusline keeps its last value and shows a notice. | design.md > D2: The configuration reply gets one message — "`GetClientConfigResponse` gets the message `EditorCounts` with `repeated string show` and `string labels`." | State in D2 that a bad list or label form keeps the last value and gives a notice, as `segments_of` does, and name its test in task 1.3, or list the case in `## Not covered`. |  | severity? should-fix 0.62 |  |
| R-17 | plan-edges | suggestion | in-change | A paste keeps a tab, and a text can hold a no-break space or another Unicode space. No scenario counts words between them, and the spec does not say which characters are white space. | specs/editor-counts/spec.md > Requirement: Each count has one meaning — "Words SHALL be the runs of characters between white space." | Say in the requirement that white space is the Unicode white space, and assert a pasted `one`, tab, `two` as 2 words in `each_count_has_its_meaning`. |  | severity? should-fix 0.60 |  |
| R-18 | plan-fit | suggestion | in-change | `labels` is one word of a closed set; the closest pattern is the `Echo` enum (`ALL`, `name`, `named`, `TryFrom`), not the list check `Segment::check`. | design.md > D1: The table is a table of a client layer — "The names of the counts and of the label forms are checked as the segments of the statusline are" | Name `Echo` in `## Reuse` for the label forms (with `names::by_name` and `listed`), or state why the `Segment` path is needed for the field path in the notice. |  |  |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 26ac34a408f85fa8f12ad28fcfa54e17c9da665c | 86a9f5df5e78cdfc075bfcb57e021731283d839b48a8def1c2062657680f1a1f | 2f17d96fd860 | changes-requested | 18 | 0 | 0 | 0 |  |

## Judge

judge: 36 questions, 0.002 USD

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

- plan-approach: The part of the goal that is left of the limit maps to the limit requirement, because the operator chose the percent used of 1 MiB in C3 of explore.md and saw it. The finding pap-3 asks only for the record.
- plan-approach: The bullet `Untested: the time that the counting takes on a large text` of What Changes discloses a limit and asks for no behaviour, so it has no intent entry. The section Not covered of design.md lists it.
- plan-approach: The bullets under `Not in this change` are exclusions, so they have no intent entry.
- plan-approach: The widths of the scenarios with 80, 40, 30, 20 and 10 columns, the percents at 10,485 and 10,486 bytes, and the colors of the built-in theme were computed again and agree with the plan.
- plan-edges: I1: The readout changes only cells of a divider line \| enforced at the draw step of view.rs (planned) \| boundary test: only the happy path default_readout, see ped-7
- plan-edges: I2: The readout stays inside the columns of its editor \| enforced at editor_counts.rs (planned) \| boundary test none at the exact fit, see ped-4
- plan-edges: I3: The characters count equals the segment typed \| enforced at editor_counts.rs (planned) \| boundary test chars_match_the_typed_segment. It needs a text of two lines with a character of two bytes
- plan-edges: I4: The counts are of the text that the editor holds now \| enforced at editor.rs: EditorState::textarea and set_text are the only two ways to a new text \| boundary test counts_follow_a_new_text
- plan-edges: I5: A shared line shows only the upper editor \| enforced at D4 \| boundary test none for an empty upper editor, see ped-5
- plan-edges: I6: The percent is rounded down \| enforced at editor_counts.rs (planned) \| boundary test only at 10,485, 10,486 and 1,048,576 bytes, see ped-6
- plan-edges: I7: Above 1,048,576 bytes the readout always warns, but not with an empty show \| enforced at editor_counts.rs (planned) \| boundary test at 1,048,576 and 1,048,577 bytes, both sides
- plan-edges: I8: A bad table makes its layer bad \| enforced at check_fields of mu-config (planned) \| boundary test in mu-config only, see ped-1
- plan-edges: I9: An empty show in the reply is off and an absent message is the default \| enforced at configure.rs and config_verb.rs (planned) \| boundary test none, see ped-3
- plan-edges: I10: Arrange mode shows no readout \| enforced at the draw step (planned) \| boundary test arrange_mode_hides_the_readout
- plan-edges: I11: The counts of a text are made once for each change, a goal of design.md \| enforced at the editor state (planned in task 2.1) \| boundary test none, and the time is listed in Not covered
- plan-edges: The requirement The fields of a client layer of openspec/specs/client-config/spec.md, line 72, lists the only tables of a client layer, and the delta specs do not add [editor-counts] to it. No category of this lens takes it, so it is here for the controller.
- plan-edges: The enforcement points are not built yet, so no script was run on edge inputs.
- plan-fit: The other rows of `## Reuse` fit: the table and merge, the theme parts, the reply message, the module shape of time_divider.rs and the draw step.
- plan-fit: No library row of the OpenSpec context applies to a component of this change: it adds no crate, task or command.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | drift | ["artifact",["specs/editor-counts/spec.md","Requirement: A text above the limit shows that it is not saved"],"IF the text of an editor has more than 1,048,576 bytes, THEN its readout SHALL show `over 1 MiB, not saved`"] |  |  |  |  | severity? suggestion 0.73 | D3 adds one more copy of the rule 'text over DRAFT_MAX bytes is not saved', which mu-model and mu-tui already write several times. |
| R-2 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/editor-counts/spec.md","Requirement: A bad table of counts makes its layer bad"],"**THEN** stderr holds one line that contains `clients/global.toml`, `editor-counts.show` and `bytes`"] |  |  |  |  |  | The three scenarios of a bad table end in one stderr line of `mu config show`, and the only covering task proves them in the layer tests of mu-config, which run no server and no `mu`. The file name, the field path and the one line stay unproven. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/editor-counts/spec.md","Requirement: A layer sets each field of the counts"],"**THEN** stdout holds `editor-counts.show = [\\"lines\\"]` with the source `clients/devices/laptop.toml`"] |  |  |  |  |  | The scenario of a device layer ends in two stdout lines with their sources from a running server. The plan names a merge test in mu-config and one unit test in `config_verb.rs`, so no named test shows that the server puts the merged table and its sources into the reply. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The configuration reply gets one message"],"A client that gets no message keeps its defaults, so an empty `show` in a message means \\"off\\" and never \\"not sent\\"."] |  |  |  |  |  | D2 depends on an empty `show` in the message meaning off and on an absent message meaning the defaults. No task names a test of either value on the way from the reply to the client configuration. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/editor-counts/spec.md","Requirement: A narrow editor shortens the readout"],"IF the readout, its two blank cells and one cell of the line need more columns than the editor has, THEN the client SHALL leave out the lines count"] |  |  |  |  |  | No planned test has a readout that fits exactly. The scenarios use 40, 30, 20 and 10 columns, and `11 chars` needs 11, so a fit check that is too strict by one passes. `two_editors_side_by_side`, the test of I2, has 44 cells of readout in about 59 columns and cannot fail. Editors of 1 and 2 columns are legal and are not tested. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D4: One draw step puts the readout on the lines"],"The second condition gives a shared line to the upper editor, also while the upper editor is empty."] |  |  |  |  |  | D4 gives a shared line to the upper editor also while that editor is empty. The one scenario has text in both editors, so an implementation that lets the lower readout take the line of an empty upper editor passes `a_shared_line_is_the_upper_editors`. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/editor-counts/spec.md","Requirement: The limit count is a percent of the draft limit"],"The limit count SHALL show the bytes of the text as a percent of 1,048,576, rounded down, followed by ` of 1 MiB`."] |  |  |  |  |  | The percent is rounded down, and no scenario has a value above 1 percent that rounding to the nearest changes. A text of 1,048,575 bytes would read `100% of 1 MiB` with the wrong rounding, and each planned scenario would still pass. |
| R-8 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","Invariants"],"I3: The characters count of a text is the count of the statusline segment `typed` for that text."] |  |  |  |  |  | The new module writes its own characters count, while the statusline segment `typed` already has that rule and I3 requires the two to agree. |
| R-9 | 1 | 1 | should-fix | deviates-design | drift | ["artifact",["design.md","D3: The text of the readout is a module of its own"],"The bytes include one for each line break, as the text that the client saves does."] |  |  |  |  | scope? in-change 0.90 | D3 counts from the lines and adds one byte for each line break itself, a second form of the join that `EditorState::text` owns. |
| R-10 | 1 | 1 | should-fix | in-change | drift | ["artifact",["specs/editor-counts/spec.md","Requirement: Each count has one meaning"],"A count of one SHALL read `char`, `word` or `line`, and each other count `chars`, `words` or `lines`."] |  |  |  |  | severity? suggestion 0.64 | The words form of the lines count (`1 line`, `N lines`) repeats the helper `line_count` of mu-model, which the design does not name. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D3: The text of the readout is a module of its own"],"The editor state keeps the counts and drops them at each edit and at each new text."] |  |  |  |  | severity? should-fix 0.62 | D3 drops the counts at each edit, but the only edit hook of the editor state, `textarea()`, also runs as a read in each draw of the editor with the input focus. A drop placed there counts the text again at each draw, which the goal of the design excludes. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"with the helpers of `crates/mu-tui/tests/time_divider.rs`"] |  |  |  |  | severity? should-fix 0.61 | pap-2: The design takes the test helpers from `time_divider.rs`, but those build a `Divider` and draw an output pane. None starts a client, types, pastes or reads the screen, which each planned test needs.; pfi-6: `## Reuse` takes test helpers from time_divider.rs, which renders one pane; drawn-screen helpers for a client are in tests/support/mod.rs. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",[".openspec.yaml","goal"],"the part of the buffer that the text uses, and the part that is left"] |  |  |  |  |  | The goal asks for the part of the limit that is used and the part that is left. The readout shows only the percent used, and no artifact says that the part left is dropped or why. Choice C3 of explore.md records only the percent used. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D5: Two theme parts add to the style under them"],"so with no field set the readout looks like the line, also while the line is lit under the mouse."] |  |  |  |  | severity? should-fix 0.69 | The readout takes the style of the line also while the line is lit under the mouse or in a drag. D5 says so, and no scenario and no named test has a lit line. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I1: The readout changes no cell of a pane, only cells of a divider line. Enforced: `crates/mu-tui/src/view.rs`. Test: `default_readout`."] |  |  |  |  |  | I1 holds over each layout, size and text, and its test `default_readout` draws one layout that has a line below the editor. The solver can also put two panes together with no divider, and there a wrong row check would write on the next pane. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: The configuration reply gets one message"],"`GetClientConfigResponse` gets the message `EditorCounts` with `repeated string show` and `string labels`."] |  |  |  |  | severity? should-fix 0.62 | The client can get a reply with an unknown count, a repeated count or an unknown label form, such as from a newer server. Neither a scenario nor `Not covered` says what the client then keeps, while the statusline keeps its last value and shows a notice. |
| R-17 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/editor-counts/spec.md","Requirement: Each count has one meaning"],"Words SHALL be the runs of characters between white space."] |  |  |  |  | severity? should-fix 0.60 | A paste keeps a tab, and a text can hold a no-break space or another Unicode space. No scenario counts words between them, and the spec does not say which characters are white space. |
| R-18 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D1: The table is a table of a client layer"],"The names of the counts and of the label forms are checked as the segments of the statusline are"] |  |  |  |  |  | `labels` is one word of a closed set; the closest pattern is the `Echo` enum (`ALL`, `name`, `named`, `TryFrom`), not the list check `Segment::check`. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/editor-counts/.openspec.yaml | ba3096cab7527fe39a9450d3c26c97bb20dd03d7 |  |
| openspec/changes/editor-counts/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/editor-counts/design.md | 2c129ffcf6e90038919dc756e41d06c5ad29693a |  |
| openspec/changes/editor-counts/explore.md | 61835381b249d48029276563709bc8c2ac68ac82 |  |
| openspec/changes/editor-counts/proposal.md | 3c22795289f418acdacda95baab58001133e5f41 |  |
| openspec/changes/editor-counts/specs/client-theme/spec.md | 1a1e2aabcb66b0048076c118dbd06f1bf2c8f6b5 |  |
| openspec/changes/editor-counts/specs/editor-counts/spec.md | 5cf03cea7be6aa7e5f0c9d6b15fd28de804447eb |  |
| openspec/changes/editor-counts/tasks.md | sha256:0189c21be97ff532f0f8c5204bd3f156e11425f663b73203eb61108ce44ca807 |  |
