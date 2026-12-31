---
verdict: approve
phase: plan
reviewed_at: 2026-12-31T15:18:40+00:00
head: 3bd09bd045e6e438c7ed43d6d07ad27ded77e003
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 26ac34a408f85fa8f12ad28fcfa54e17c9da665c | 86a9f5df5e78cdfc075bfcb57e021731283d839b48a8def1c2062657680f1a1f | 2f17d96fd860 | changes-requested | 18 | 0 | 0 | 0 |  |
| 2 | plan | check | 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | fec40d396b386eea4dad8643be64ab1e0520b2706aa17ef9cca312b8e47dd279 | 3b17f87abe7b | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | drift | ["artifact",["specs/editor-counts/spec.md","Requirement: A text above the limit shows that it is not saved"],"IF the text of an editor has more than 1,048,576 bytes, THEN its readout SHALL show `over 1 MiB, not saved`"] | fixed | 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  | severity? suggestion 0.73 | D3 adds one more copy of the rule 'text over DRAFT_MAX bytes is not saved', which mu-model and mu-tui already write several times. |
| R-2 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/editor-counts/spec.md","Requirement: A bad table of counts makes its layer bad"],"**THEN** stderr holds one line that contains `clients/global.toml`, `editor-counts.show` and `bytes`"] | fixed | 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  |  | The three scenarios of a bad table end in one stderr line of `mu config show`, and the only covering task proves them in the layer tests of mu-config, which run no server and no `mu`. The file name, the field path and the one line stay unproven. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/editor-counts/spec.md","Requirement: A layer sets each field of the counts"],"**THEN** stdout holds `editor-counts.show = [\\"lines\\"]` with the source `clients/devices/laptop.toml`"] | fixed | 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  |  | The scenario of a device layer ends in two stdout lines with their sources from a running server. The plan names a merge test in mu-config and one unit test in `config_verb.rs`, so no named test shows that the server puts the merged table and its sources into the reply. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The configuration reply gets one message"],"A client that gets no message keeps its defaults, so an empty `show` in a message means \\"off\\" and never \\"not sent\\"."] | fixed | 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  |  | D2 depends on an empty `show` in the message meaning off and on an absent message meaning the defaults. No task names a test of either value on the way from the reply to the client configuration. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/editor-counts/spec.md","Requirement: A narrow editor shortens the readout"],"IF the readout, its two blank cells and one cell of the line need more columns than the editor has, THEN the client SHALL leave out the lines count"] | fixed | 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  |  | No planned test has a readout that fits exactly. The scenarios use 40, 30, 20 and 10 columns, and `11 chars` needs 11, so a fit check that is too strict by one passes. `two_editors_side_by_side`, the test of I2, has 44 cells of readout in about 59 columns and cannot fail. Editors of 1 and 2 columns are legal and are not tested. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D4: One draw step puts the readout on the lines"],"The second condition gives a shared line to the upper editor, also while the upper editor is empty."] | fixed | 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  |  | D4 gives a shared line to the upper editor also while that editor is empty. The one scenario has text in both editors, so an implementation that lets the lower readout take the line of an empty upper editor passes `a_shared_line_is_the_upper_editors`. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/editor-counts/spec.md","Requirement: The limit count is a percent of the draft limit"],"The limit count SHALL show the bytes of the text as a percent of 1,048,576, rounded down, followed by ` of 1 MiB`."] | fixed | 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  |  | The percent is rounded down, and no scenario has a value above 1 percent that rounding to the nearest changes. A text of 1,048,575 bytes would read `100% of 1 MiB` with the wrong rounding, and each planned scenario would still pass. |
| R-8 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","Invariants"],"I3: The characters count of a text is the count of the statusline segment `typed` for that text."] | fixed | 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  |  | The new module writes its own characters count, while the statusline segment `typed` already has that rule and I3 requires the two to agree. |
| R-9 | 1 | 1 | should-fix | deviates-design | drift | ["artifact",["design.md","D3: The text of the readout is a module of its own"],"The bytes include one for each line break, as the text that the client saves does."] | fixed | 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  | scope? in-change 0.90 | D3 counts from the lines and adds one byte for each line break itself, a second form of the join that `EditorState::text` owns. |
| R-10 | 1 | 1 | should-fix | in-change | drift | ["artifact",["specs/editor-counts/spec.md","Requirement: Each count has one meaning"],"A count of one SHALL read `char`, `word` or `line`, and each other count `chars`, `words` or `lines`."] | fixed | 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  | severity? suggestion 0.64 | The words form of the lines count (`1 line`, `N lines`) repeats the helper `line_count` of mu-model, which the design does not name. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D3: The text of the readout is a module of its own"],"The editor state keeps the counts and drops them at each edit and at each new text."] | fixed | 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  | severity? should-fix 0.62 | D3 drops the counts at each edit, but the only edit hook of the editor state, `textarea()`, also runs as a read in each draw of the editor with the input focus. A drop placed there counts the text again at each draw, which the goal of the design excludes. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"with the helpers of `crates/mu-tui/tests/time_divider.rs`"] | fixed | 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  | severity? should-fix 0.61 | pap-2: The design takes the test helpers from `time_divider.rs`, but those build a `Divider` and draw an output pane. None starts a client, types, pastes or reads the screen, which each planned test needs.; pfi-6: `## Reuse` takes test helpers from time_divider.rs, which renders one pane; drawn-screen helpers for a client are in tests/support/mod.rs. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",[".openspec.yaml","goal"],"the part of the buffer that the text uses, and the part that is left"] | fixed | 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  |  | The goal asks for the part of the limit that is used and the part that is left. The readout shows only the percent used, and no artifact says that the part left is dropped or why. Choice C3 of explore.md records only the percent used. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D5: Two theme parts add to the style under them"],"so with no field set the readout looks like the line, also while the line is lit under the mouse."] | fixed | 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  | severity? should-fix 0.69 | The readout takes the style of the line also while the line is lit under the mouse or in a drag. D5 says so, and no scenario and no named test has a lit line. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I1: The readout changes no cell of a pane, only cells of a divider line. Enforced: `crates/mu-tui/src/view.rs`. Test: `default_readout`."] | fixed | 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  |  | I1 holds over each layout, size and text, and its test `default_readout` draws one layout that has a line below the editor. The solver can also put two panes together with no divider, and there a wrong row check would write on the next pane. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: The configuration reply gets one message"],"`GetClientConfigResponse` gets the message `EditorCounts` with `repeated string show` and `string labels`."] | fixed | 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  | severity? should-fix 0.62 | The client can get a reply with an unknown count, a repeated count or an unknown label form, such as from a newer server. Neither a scenario nor `Not covered` says what the client then keeps, while the statusline keeps its last value and shows a notice. |
| R-17 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/editor-counts/spec.md","Requirement: Each count has one meaning"],"Words SHALL be the runs of characters between white space."] | fixed | 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  | severity? should-fix 0.60 | A paste keeps a tab, and a text can hold a no-break space or another Unicode space. No scenario counts words between them, and the spec does not say which characters are white space. |
| R-18 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D1: The table is a table of a client layer"],"The names of the counts and of the label forms are checked as the segments of the statusline are"] | fixed | 3bd09bd045e6e438c7ed43d6d07ad27ded77e003 | 1 |  |  | `labels` is one word of a closed set; the closest pattern is the `Echo` enum (`ALL`, `name`, `named`, `TryFrom`), not the list check `Segment::check`. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/editor-counts/.openspec.yaml | ba3096cab7527fe39a9450d3c26c97bb20dd03d7 |  |
| openspec/changes/editor-counts/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/editor-counts/design.md | 125c8b422d2e817d384d1eb044f9b4a88391f633 |  |
| openspec/changes/editor-counts/explore.md | 61835381b249d48029276563709bc8c2ac68ac82 |  |
| openspec/changes/editor-counts/proposal.md | 71923c30ccce436571248780f7da51fedba41dc2 |  |
| openspec/changes/editor-counts/specs/client-config/spec.md | 4259dcc8c225608cdca8c50230c8b8993ded9689 |  |
| openspec/changes/editor-counts/specs/client-theme/spec.md | 1a1e2aabcb66b0048076c118dbd06f1bf2c8f6b5 |  |
| openspec/changes/editor-counts/specs/editor-counts/spec.md | 1d77d4ed02d6fab041b085f200f766ed7ac6d01f |  |
| openspec/changes/editor-counts/tasks.md | sha256:41e04b0ff317d2fcbe2b83dfb60bbca466fd4b76330a71814b3387289d567033 |  |
