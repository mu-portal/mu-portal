---
verdict: approve
phase: plan
reviewed_at: 2026-12-13T18:35:08+00:00
head: 19b5ec29126ab6e8992d09696e4d6ef55f27d89d
round: 3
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
| Plan GitHub issue #460 (output tables) as an OpenSpec change, and keep the points under Decided in the issue | goal | An output shows the streams of its table; A table omits the lines of a stream; The tables of a layout are checked; A layout has a list of quiet streams; A place changes no table; A bad list of patterns is refused; The layout files; The output command changes the table of an output; The quiet command changes the quiet streams |
| Settle the Points for the design, and ask Sean where the repository does not answer | goal | The output command changes the table of an output; The quiet command changes the quiet streams; A place changes no table; A bad list of patterns is refused; A layout has a list of quiet streams |
| **BREAKING** The sentences in `place` only place blocks and give their sizes. `showing` and `of all worlds` are no forms of a sentence, and the `quiet` line is no line of a plan. | what-changes | A layout is a plan of numbered lines; A bad sentence makes its layout bad; The place command puts a block on the screen; The plan commands list and edit the lines; A change keeps the other lines of the plan; An output can show the streams of all worlds; A plan that mu writes again gives the same screen; One output is the main output; The pane commands hide and resize a block; A drag of a divider resizes two panes; A drag inside a pane still selects text; Each finished change saves the layout; A new configuration ends an edit of the layout; The name of a layout saved from a built-in layout; The active rule shows the accent; The client draws dividers and title rows; A line stays in the output where it arrived; A layout always keeps main and the notices; Keys move the focus; No line has the mark of a notice; A stream name is an id |
| A layout gets a table `[outputs.<id>]` with `show`, `omit` and `all_worlds`, and a top-level list `quiet`. | what-changes | An output shows the streams of its table; An output shows the lines of its id; A table omits the lines of a stream; An output can show the streams of all worlds; A layout has a list of quiet streams; The layout files; The tables of a layout are checked; Ids and stream names are lower case; A quiet stream gets no notice; A prompt goes to the outputs that show its streams; A line in an output of all worlds names its owner; A world sends a line by its own layout; The echo of a send is in the stream sent; The guide of the layouts describes the tables; DescribeLayout gives the panes of a layout; A line shows in each output that matches it |
| `omit` leaves out each line that is in one of its streams, also if the line is in a stream of `show`. | what-changes | A table omits the lines of a stream; A line shows in each output that matches it; A stream with no output gets one notice |
| **BREAKING** `!` is no part of a pattern. | what-changes | A bad list of patterns is refused; The client checks the layout that it gets; A quiet stream gets no notice |
| A command `/output <id>` and a verb `mu layout output` set the table of an output. A command `/quiet` and a verb `mu layout quiet` set the quiet streams. | what-changes | The output command changes the table of an output; The quiet command changes the quiet streams; EditLayout changes one line of a layout; EditLayout refuses what it cannot save |
| The API carries the lines, the tables and the quiet streams of each layout. | what-changes | The layout field names the layout in use; ListLayouts gives every layout; SaveLayout writes a layout file; EditLayout changes one line of a layout; The client checks the layout that it gets; mu layout prints layouts |
| The built-in layout `default` has four lines and `quiet = ["sent"]`. | what-changes | The built-in layouts; Each finished change saves the layout; The name of a layout saved from a built-in layout |
| A layout file with `showing`, `of all worlds` or a `quiet` line is bad. The server skips it with its notice, and you edit it by hand. mu converts nothing. | what-changes | A layout is a plan of numbered lines; An output can show the streams of all worlds; The layout files |
| `/place output as comms right of main` makes a pane for the stream `comms`. `/output comms show chan-* pages` then names its streams. | what-changes | An output shows the lines of its id; The output command changes the table of an output |
| `/output <id> show` with no pattern goes back to the default. `omit` with no pattern and `/quiet -` empty a list. | what-changes | The output command changes the table of an output; The quiet command changes the quiet streams |
| `/output` sets a table for an output on the screen, or for an id that already has a table. It refuses each other id, so a typing error makes no table. | what-changes | The output command changes the table of an output |
| A hidden pane keeps its table. | what-changes | A place changes no table |
| A table for an id that the plan places as another block, such as `editor`, makes the layout bad. | what-changes | The tables of a layout are checked |
| Limits: a list has at most 32 patterns of at most 64 characters, `show` has at least 1 pattern, and a layout has at most 32 tables. The limit of 32 lines counts the lines of `place` only. | what-changes | A bad list of patterns is refused; The tables of a layout are checked; A layout is a plan of numbered lines |
| The words `all`, `worlds` and `showing` are free, so an id or a stream can have one of these names. | what-changes | A stream name is an id; An output can show the streams of all worlds |
| `quiet` cannot exclude a stream from a wildcard. To keep one channel loud, list the quiet ones. | what-changes | A quiet stream gets no notice |
| A line that `omit` keeps out of every output gives the notice of a stream with no output, unless that stream is quiet. | what-changes | A stream with no output gets one notice; A table omits the lines of a stream |
| `/layout plan` and `mu layout show` print the numbered lines, then `quiet` and each table as a layout file writes them. A table has no line number, so `/layout edit` does not take it. | what-changes | The plan commands list and edit the lines; mu layout prints layouts |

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
| 1 | plan | pass | 970f56cdf54712de046e3a9c5170d86f85b1057f | f6895363138bc91a5b83ef70c71802914a2de2d10f7e33d5ab2978e2529e4646 | 40c6586130d8 | changes-requested | 1 | 0 | 0 | 0 |  |
| 2 | plan | pass | 5215fbe34592081f17077c00078a306876581d92 | bd70ec7409d46dda4e3762c4985b076308b283cbcaeabeff0b5e6ea47b2c9450 | 40c6586130d8 | changes-requested | 15 | 0 | 0 | 1 | the plan agents never ran: round 1 stopped at a bad path citation |
| 3 | plan | check | 19b5ec29126ab6e8992d09696e4d6ef55f27d89d | ff4c93b7c7efa268515f6993b219ed4a512cf0d0f5b1c0b39c34a5e03fab26e5 | 16f7b840afd8 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"citation design.md `crates/mu-server/src/store/write.rs` ## Reuse cites a path that does not exist; mark it (new) or (removed)"] | resolved | resolved in round 2 from fixed 270d053baf37373f0d44c708664b8717a871a641 | 1 |  |  | spec_check.py: citation design.md `crates/mu-server/src/store/write.rs` ## Reuse cites a path that does not exist; mark it (new) or (removed) |
| R-2 | 2 | 2 | blocker | in-change | wrong-behaviour | ["artifact",["specs/layout-editing/spec.md","Requirement: The output command changes the table of an output"],"an id with no output on the screen and no table, SHALL change nothing and give a warning."] | fixed | 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  | severity? should-fix 0.68 | The row of the output command names D7 alone, and D7 never says to refuse an id that has no output on the screen and no table. D1 keeps any off-screen table that differs from the default, so a change built from D1 and D7 keeps the table of a mistyped id. Nothing stops `mu layout output mine comm --show chan-*` through EditLayout either, and no CLI scenario tests that case. |
| R-3 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: The main output of all worlds"],"stderr holds one line that contains `outputs.main` and `all_worlds`"] | fixed | 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  | severity? should-fix 0.76 | The four `mu layout show` scenarios of 'An output can show the streams of all worlds' are covered only by task 3.1, whose `cargo nextest run -p mu-tui` cannot run the CLI or the table check of mu-config. |
| R-4 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: The only output of the notices omits them"],"stderr holds one line that contains `clients/layouts/mine.toml` and `notices`"] | fixed | 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  | severity? should-fix 0.84 | 'The only output of the notices omits them' is a `mu layout show` stderr scenario covered only by task 3.1 (mu-tui); the notices check lives in task 1.3, which does not cover this requirement. |
| R-5 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: A table of no line"],"**THEN** the exit status is 0, and stdout holds `[outputs.gone]`"] | fixed | 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  | severity? should-fix 0.82 | 'A table of no line' asserts stdout of `mu layout show` holds `[outputs.gone]`, but its covering task 1.3 verifies with mu-config only, and the task that prints tables (4.1) does not cover it. |
| R-6 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: A layout keeps its quiet streams"],"**THEN** stdout holds `quiet = [\\"sent\\", \\"chan-*\\"]` after the numbered lines"] | fixed | 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  | severity? should-fix 0.86 | 'A layout keeps its quiet streams' asserts the printed order of `mu layout show`, but its covering task 1.2 verifies with mu-config only; task 4.1 prints `quiet` and does not cover the requirement. |
| R-7 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: A layout that mu writes reads back to the same layout: the same tree, ids, quiet list and tables. Enforced: `crates/mu-config/src/layout/write.rs`."] | fixed | 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  |  | pap-1: I1 says a layout that mu writes reads back with the same quiet list and tables, and it names mu-config layout/write.rs as the enforcement point. That file only writes steps from a tree. Today the test parses the written lines back, and so it covers quiet. After D1 and D5, quiet and the tables are no lines: the TOML writer that Reuse puts in mu-server writes them, and the cited property test never runs that writer.; ped-6: I1 names mu-config write.rs and a mu-config property test, but quiet and tables are written to TOML by `layout_text` in mu-server, which takes only lines; the planned property test never runs the file writer, so a writer that drops `all_worlds` passes it. |
| R-8 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Requirement: A bad list of patterns is refused"],"The error SHALL name the field."] | fixed | 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  |  | Task 1.1 covers 'A bad list of patterns is refused' with tests of stream.rs alone; a `Pattern` cannot know its field, so no planned test proves that the error names `outputs.side.show`, `omit` or `quiet`. |
| R-9 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D7: The two commands and their verbs"],"An empty value does what the command with nothing does."] | fixed | 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  |  | D7 makes an empty `--show ''` reset `show` while an absent `--show` leaves it, but a proto3 `repeated` field has no presence and cannot be `optional` or sit in a oneof; D6 names no wrapper, and no task tests the empty value, so `--omit x` alone can reset `show`. |
| R-10 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-layout/spec.md","Requirement: A place changes no table"],"A table of an id that no line places SHALL have no effect."] | fixed | 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  |  | Tables now live beside the plan, so the notices check and routing can count a table of an id that no line places; no task tests that a hidden output's table with `show = ["notices"]` does not satisfy I4 or receive lines. |
| R-11 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-layout/spec.md","Scenario: A list of 33 patterns"],"**GIVEN** a layout file whose `quiet` holds 33 patterns"] | fixed | 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  |  | The new limits of 32 patterns, 64 characters and 32 tables are tested only past the limit (33, 65, 33); no task tests 32 patterns, a 64-character pattern or 32 tables as accepted, so an off-by-one passes. |
| R-12 | 2 | 2 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"The write of a layout file follows `crates/mu-server/src/store.rs` and `write::layout_text` in `crates/mu-server/src/write.rs`."] | fixed | 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  |  | The text of `quiet` and `[outputs.<id>]` is needed by the server, `mu layout show` and the client, but the design puts the writer only in mu-server, which mu-tui cannot use. |
| R-13 | 2 | 2 | should-fix | in-change | drift | ["artifact",["design.md","D1: A `Layout` is the plan, the quiet list and the tables"],"where `OutputTable` is `show: Option<Vec<Pattern>>`, `omit: Vec<Pattern>` and `all_worlds: bool`"] | fixed | 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  |  | D1 types `quiet`, `show` and `omit` as bare `Vec<Pattern>`, so the match rule and the list limits of `Patterns` must be written again for those fields. |
| R-14 | 2 | 2 | should-fix | in-change | drift | ["artifact",["design.md","D7: The two commands and their verbs"],"`/output <id> show <patterns>` and `omit <patterns>` take patterns with spaces or commas between them"] | fixed | 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  | severity? suggestion 0.64 | The client commands and the `mu layout` verbs each need to split a pattern list and to read `-` or an empty value, and the design names no shared function. |
| R-15 | 2 | 2 | suggestion | in-change |  | ["artifact",["design.md","D6: The API carries one `Plan` message"],"`NamedLayout`, `ClientConfig` (its `layout` field), `SaveLayoutRequest` and `EditLayoutResponse` carry a `Plan` in place of their lines."] | fixed | 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  |  | D6 names a message `ClientConfig` with a `layout` field. portal.proto has no such message. The field is `layout` of GetClientConfigResponse, beside `layout_name`. |
| R-16 | 2 | 2 | suggestion | in-change |  | ["artifact",["design.md","D2: An output shows a line by the line, not by the stream"],"An output shows a line if one of its streams matches `show` and none of its streams matches `omit`."] | fixed | 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  |  | D2's rule that `omit` wins over `show` holds over unbounded stream sets and tables, and only example cases are planned. |
