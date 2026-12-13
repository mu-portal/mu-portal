---
verdict: approve-with-notes
phase: plan
reviewed_at: 2026-12-13T14:45:36+00:00
head: b4f7ac4fa3e05ef11d1ce3443ed537627b7fce77
round: 2
next_id: 23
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
| built-in world types get default line rules for pages | goal | The line rules of the built-in types; A default rule finds each page; Built-in types set only quirks and line rules |
| built-in world types get default line rules for channels | goal | The line rules of the built-in types; A default rule finds each channel line; Built-in types set only quirks and line rules |
| Each built-in type ships two line rules, `mux-page` and `mux-channel`. | what-changes | The line rules of the built-in types; Built-in types set only quirks and line rules; Rules and scripts accumulate; Disable names rules and scripts apart |
| `mux-page` gives a page line the streams `pages` and `main`. It takes a page that you receive and a page that you send, also a page with no text. | what-changes | A default rule finds each page |
| `mux-channel` gives a channel line the streams `chan-<name>` and `main`. | what-changes | A default rule finds each channel line |
| A stream name and the id of a block have at most 64 characters, in place of 32, and can hold `_`. | what-changes | A stream name is an id; Each block has a stable id |
| A space in a name that a rule captures becomes `__`, for each rule, also a rule of yours. | what-changes | A stream name comes from a template; A bad name is reported once; A capture can span several lines; A rule with stop ends the check; `mu world match` shows the streams of each line; A slow rule is off until the world connects again; A script error names its kind |
| The client gives the notice of a stream with no output only if no output shows the line. | what-changes | A stream with no output gets one notice |
| The scenarios of `line-rules` that test rules of the user turn a default off with `disable.rules`: "A rule is a match part and actions", "The fields of a rule are checked at the load", "A pattern has the full syntax of fancy-regex", "A stream name comes from a template", "A bad name is reported once", "A capture can span several lines", "Each rule that matches applies", "A rule with stop ends the check" and "A stop holds for the lines of a capture". Those scenarios change no behavior of a rule. | what-changes | A rule is a match part and actions; The fields of a rule are checked at the load; A pattern has the full syntax of fancy-regex; A stream name comes from a template; A bad name is reported once; A capture can span several lines; Each rule that matches applies; A rule with stop ends the check; A stop holds for the lines of a capture |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-10 | plan-edges | should-fix | in-change | The property test of I1 and I2 gives each type any line and asserts no error of a rule. A random line almost never has the form `[<name>] `, so I1 gets no case from it. And where a generator does reach the long-name edge, the assertion is false: the spec requires a script error for a name whose spaces push the stream past 64. | design.md > Invariants — "which gives each type any line and finds `main` in its streams and no error of a rule" | In task 1.3, build `the_built_in_rules_hold_for_any_line` from two strategies: any::<String>(), and a channel-shaped line made of `[` or `<`, then `[A-Za-z0-9_ -]{0,61}`, then `] ` or `> `, then any text. Assert that `main` is always in the streams, and that each `chan-` stream is a valid StreamName of at most 64 characters. Assert a script error of `mux-channel` exactly when the name has 59 characters or less and its length plus its spaces is more than 59, and no error otherwise. Write the same condition into I1 and I2 of design.md. | regression | severity? blocker 0.67 | false-test |
| R-17 | plan-edges | should-fix | in-change | D8 maps a space to `__` only in an expanded template, and a fixed name with a space stays a load error. No task tests the fixed side of that split. If the implementation maps spaces in `template()`, before the `$` check, `stream = "my chan"` loads as `my__chan` and every planned test still passes. | design.md > D8: A captured space becomes `__`, and `_` is an id character — "A fixed name of a rule with a space stays an error, and so does a name from a hook." | In task 1.0, add `a_fixed_stream_with_a_space` to `crates/mu-cli/tests/world_config.rs`. It gives the game `alpha` the rule `chan` with `pattern = "x"` and `stream = "my chan"`, runs `mu world list --config <dir>`, and asserts exit status 1 and a stderr that names `games/alpha.toml`, `chan` and `my chan`. Run it with `cargo nextest run -p mu-cli --test world_config --locked`. |  |  | unmet-requirement |
| R-18 | plan-edges | should-fix | in-change | The scenario "The length of an id" requires the error of an id of 65 characters to name `64`. Task 1.0 only changes the numbers of `an_id_of_33_characters`, which asserts `line 2` and the id text. The hard-coded message "at most 32 characters" then survives every planned test. | specs/client-layout/spec.md > Scenario: The length of an id — "the stderr of the second run holds one line that contains `line 3` and `64`" | In task 1.0, add `the_length_of_an_id` to `crates/mu-cli/tests/layout.rs`. It runs `mu layout show mine` on `output`, `editor below main` and `output as <id> right of main`, with an id of 64 and then of 65 letters `a`. It asserts exit 0 for the first run, and for the second a stderr line that holds `line 3` and `64`. Also assert `64` in the error of `StreamName::new` with 65 characters in `crates/mu-config/tests/stream.rs`. |  |  | unmet-requirement |
| R-19 | plan-edges | should-fix | in-change | The scenario "No rules" assumes a configuration with no rule that has an action. Its test runs on `Config::base()`, whose game extends `tinymux`, so after task 1.3 the world holds `mux-page` and `mux-channel`. The test still passes, but it now proves only that the defaults miss `hi`. Task 1.2 does not name this scenario, because its text does not change. | specs/line-rules/spec.md > Scenario: No rules — "**GIVEN** the configuration has no rule with an action" | Add `**AND** global.toml sets disable.rules = ["mux-page", "mux-channel"]` to the scenario "No rules" in the line-rules delta, as D5 does for the other scenarios. Add the scenario to the Covers line of task 1.2, and write that global.toml in `match_with_no_rules`. |  |  | false-test |
| R-20 | plan-fit | should-fix | in-change | D8 adds `_` to is_id_byte alone, but two error texts and the guide restate the id characters or bad names, and no task updates them. | tasks.md > 1. The rules of the built-in types — "take the number of its error from the constant, and let `is_id_byte` take `_`." | In task 1.0, write the id characters once beside `is_id_byte`, as `NAME_RULE` does, and build both error texts from it. In task 3.1, add `_` to the guide's name rule and replace its `chan-role play` example, which D8 makes a good name. |  |  | drift |
| R-21 | plan-fit | should-fix | in-change | D6 removes the `chan` and `page` copies of the defaults from layouts.md only; configuration.md keeps the same two rules as examples. | design.md > D6: The documentation — "Its spawn example drops its rules `chan` and `page`, which copy the defaults" | In D6 and task 3.1, change the examples `rules.chan` and `rules.page` of configuration.md to rules that no default covers, or point them to `mux-channel` and `mux-page`. |  |  | drift |
| R-22 | plan-edges | suggestion | in-change | Two round-trip properties of ids still generate the old domain, a 1 to 32 character id with no `_`: the plan line in `a_line_reads_back` and the wire codec in `the_wire_gives_the_same_streams`. The ids of 33 to 64 characters, and the ids with `_`, that D7 and D8 add never reach the layout writer, the parser or the wire codec. | crates/mu-config/tests/layout.rs:35 — ""[a-z][a-z0-9-]{0,31}"" | In task 1.0, change both generators to `[a-z][a-z0-9_-]{0,63}` with proptest. In `crates/mu-config/tests/layout.rs`, filter out a line longer than LINE_MAX (256), because three anchors of 64 characters can pass it. Run them with `cargo nextest run -p mu-config --locked`. |  |  |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 7dee363bbfd9567c55d5a72bae31ea6ae28f7c60 | e20a1db12c6c9ef250ab55bb2e69de49d7eb53d0464e9846fd8137fdc02a1283 | e099a8af9604 | approve-with-notes | 16 | 0 | 0 | 0 |  |
| 2 | plan | pass | b4f7ac4fa3e05ef11d1ce3443ed537627b7fce77 | b5dd406d0a2a21bc1a587c81c66e871daf70261ca06f3068e802ee33cceab66f | 2a4e7f320492 | approve-with-notes | 6 | 0 | 1 | 15 | the limit of 64, underscores, spaces and the Evennia page forms were added after round 1 |

## Judge

judge: 14 questions, 0.001 USD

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

- plan-approach: Each requirement map row was read against its decisions, and the decisions produce the rows. D2: Quirks gets rules, parse_quirks runs check_layer and so check_rules, and accumulate_rules orders built-in layers last, with the nearer type replacing a rule by id (types_of, chain). D3: every page and channel line of the scenarios was traced through the D3 patterns and gives the stated streams, including the edges of a channel name and the 30-letter name with spaces. D4: route in model.rs returns the panes and the missing streams, and the notice loop of update.rs is the place to gate. D7/D8: ID_MAX, is_id_byte (shared by BlockId, StreamName and the showing pattern) and the template expansion in rules.rs are where the design says.
- plan-approach: Cited facts checked at head: Quirks has no rules; LayerFile.rules is #[serde(default)] toml::Table; configuration.md line 190 says a built-in type sets only quirks; layouts.md lines 176-199 hold the spawn rules chan and page and the chan-ooc notice sentence; the tests named in tasks (built_in_types_hold_only_quirks_and_scripts, a_line_in_two_streams_gives_a_notice_for_the_stream_with_no_output, the 32/33 tests of stream.rs and layout.rs) exist.
- plan-approach: Outside the classes of this lens, for the controller: I2 says the_built_in_rules_hold_for_any_line finds no error of a rule for any line, but D8 states that a channel name of up to 59 characters with spaces can pass the pattern and fail the 64 limit with a script error (for example 57 letters, a space and a letter gives a stream of 65 characters). The property as written is false on lines the pattern admits.
- plan-approach: Outside the classes of this lens: the error texts in crates/mu-config/src/layout/step.rs (an id holds only a to z, 0 to 9 and -) and crates/mu-config/src/stream.rs (a pattern holds only a to z, 0 to 9, -, * and ?) list no underscore, and no task names them.
- plan-approach: Outside the classes of this lens: the journal reads stream names with StreamName::new (crates/mu-core/src/journal/file.rs line 300), so a journal written after this change, with names that hold an underscore or more than 32 characters, fails to load in an older binary. The proposal says the journal does not change, and the design has no migration plan.
- plan-edges: I1: A channel line of a built-in rule gives a valid stream name or no stream \| enforced at the mux-channel patterns of tinymux.toml, evennia.toml, pennmush.toml and aresmush.toml (rhostmush inherits) \| boundary test the_edges_of_a_channel_name (empty, 1, 59, 60, leading and trailing space, Ch@t, Café) and a_name_that_spaces_make_too_long
- plan-edges: I2: A built-in rule never takes a line out of main \| enforced at the stream lists of the type files, no stop \| boundary test the_built_in_rules_keep_main; the 8-stream limit case is listed in Not covered
- plan-edges: I3: The client gives the notice of a stream only for a line that no pane takes \| enforced at crates/mu-tui/src/update.rs (route keys empty) \| boundary test a_line_that_one_output_shows_gives_no_notice and a_stream_alone_after_a_line_that_showed, both sides
- plan-edges: I4: A stream name and a block id have 1 to 64 characters \| enforced at ID_MAX in crates/mu-config/src/layout/step.rs \| boundary test 64/65 in stream.rs, layout.rs and the_length_of_a_name; the error text is not asserted (ped-3)
- plan-edges: I5: A stream name holds no space, since a captured space becomes __ before the check \| enforced at the expansion in crates/mu-core/src/rules.rs, then StreamName::new \| boundary test a_space_and_an_underscore_in_a_captured_name; the fixed-name side has none (ped-2). The journal relies on this: crates/mu-core/src/journal/file.rs joins the names with a space
- plan-edges: I6: `_` is an id byte, and an id still starts with a letter \| enforced at is_id_byte and the first-byte check of BlockId::new \| boundary test RP_request and a_space_and_an_underscore_in_a_captured_name; the first-byte check is unchanged
- plan-edges: I7: Each id of disable.rules in global.toml names a rule of some built-in type \| enforced at check_global_disable in crates/mu-core/src/world/resolve.rs \| covered by the scenarios of task 1.2, which must share a commit with 1.3, as the task says
- plan-edges: Probe: the D3 channel class `^\\[([A-Za-z0-9_-](?:[A-Za-z0-9_ -]{0,57}[A-Za-z0-9_-])?)\\] ` and its `^<(?!PM>)` form were run with Python re on 21 edge names, in probe/probe.py under the handoff directory. Each match gave a valid stream of at most 64 characters, except 30 letters with spaces, which gave 93 characters, as the spec expects. 60 letters, an empty name, a leading or trailing space, Ch@t, Café and <PM> gave no match. <PM-Help> and <PMs> matched. No enforcement script exists yet: the patterns arrive with task 1.3.
- plan-edges: The error texts at crates/mu-config/src/layout/step.rs:40 and crates/mu-config/src/stream.rs:203 list the id characters without `_`. Task 1.0 changes only the number of the limit.
- plan-fit: The Reuse row for the property test names crates/mu-config/tests/filter.rs. A closer pattern for a property test of rules over lines is `each_line_holds_the_model` in crates/mu-core/src/rules.rs. No finding.
- plan-fit: The repeated `{0,57}` channel class in four type files was raised as R-3; the edge test now runs on the four types, so it is not raised again.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Invariants"],"I1: A channel line of a built-in rule gives a valid stream name or no stream."] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | I1 is enforced in four TOML files, but its only edge test runs on tinymux, so the 27/28 bound of the evennia, pennmush and aresmush channel patterns has no test. |
| R-2 | 1 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-config/spec.md","Requirement: A default rule finds each channel line"],"`<name>` SHALL be 1 to 27 letters, digits and `-`."] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | The lower bound of the channel name is not tested: a class written `{0,27}` passes every planned edge, yet `[] hi` then gets the stream `chan-`, which is a valid id. |
| R-3 | 1 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D3: The patterns"],"A channel line is `^\\\\[([A-Za-z0-9-]{1,27})\\\\] `, or with `<` and `>`."] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | ped-3: No planned edge holds a non-ASCII letter: a class `[\\w-]{1,27}` passes all five planned names, yet `[Café] hi` gives `chan-café`, a bad name with a script error.; pfi-2: The channel-name rule (class and limit 27) is written in four type files (evennia a copy of tinymux, aresmush nearly of pennmush), and the edge test runs on tinymux alone. |
| R-4 | 1 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-config/spec.md","Requirement: A default rule finds each channel line"],"On `aresmush`, `<PM> ` SHALL NOT be a channel."] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | Only the `<PM>` side of the AresMUSH exclusion is tested; a lookahead `(?!PM)` also drops `<PMs>` or `<PM-Help>`, and every planned test still passes. |
| R-5 | 1 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-config/spec.md","Requirement: A default rule finds each page"],"A whisper, a message about an idle or absent player and a refused page SHALL get neither from this rule."] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | The negative side of mux-page is tested on tinymux and pennmush only; the own patterns of rhostmush (with its `.*?` prefix), evennia and aresmush have no whisper or idle line test. |
| R-6 | 1 | 2 | should-fix | in-change | drift | ["path","crates/mu-core/src/world/types/tinymux.toml",13] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | The received-page branches of mux-page repeat the page regexes of names.patterns in the same type files, and task 1.6 corrects only the rule after a live game shows another format. |
| R-7 | 1 | 2 | should-fix | in-change | drift | ["path","docs/src/content/docs/guides/layouts.md",177] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | The layouts.md spawn example keeps hand-written chan and page rules that copy the new built-in rules, and D6 does not remove them. |
| R-8 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"The live game tests of TinyMUX, AresMUSH and Evennia check the page lines."] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  | severity? should-fix 0.72 | The last risk says the live game test checks the page lines of AresMUSH, but the live AresMUSH game has no page line: its list of pages is empty and its one page to itself is refused. Task 1.6 adds no page there, so the AresMUSH check passes with no line to check. |
| R-9 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","D2: A built-in type sets rules"],"`Quirks` gets the field `rules`, with the guard `deserialize_with = \\"table\\"` of the other tables."] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | pap-2: D2 gives the new field `rules` of `Quirks` the guard `deserialize_with = "table"`, and Reuse names `rules` of `LayerFile` as that guard. At head, `rules` of `LayerFile` has only `#[serde(default)]` and no `table` guard. Also, `table` returns `Option<T>`, but `rules` is a plain `toml::Table`.; pfi-4: D2 gives Quirks.rules a `table` guard, but the `rules` of LayerFile that Reuse names as the pattern has none. |
| R-10 | 1 | 2 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I2: A built-in rule never takes a line out of `main`."] | fixed | 274b06167c2a26b55e212345d71ac398dcbc9e49 | 2 |  | severity? blocker 0.67 | I1 and I2 hold over every line, an unbounded domain, yet each is planned with fixed examples only. |
| R-11 | 1 | 2 | should-fix | in-change | next-change | ["artifact",["review","intent"],"A rule is a match part and actions"] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | the requirement 'A rule is a match part and actions' carries no item of the proposal's What Changes and no part of the goal |
| R-12 | 1 | 2 | should-fix | in-change | next-change | ["artifact",["review","intent"],"The fields of a rule are checked at the load"] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | the requirement 'The fields of a rule are checked at the load' carries no item of the proposal's What Changes and no part of the goal |
| R-13 | 1 | 2 | should-fix | in-change | next-change | ["artifact",["review","intent"],"A pattern has the full syntax of fancy-regex"] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | the requirement 'A pattern has the full syntax of fancy-regex' carries no item of the proposal's What Changes and no part of the goal |
| R-14 | 1 | 2 | should-fix | in-change | next-change | ["artifact",["review","intent"],"A capture can span several lines"] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | the requirement 'A capture can span several lines' carries no item of the proposal's What Changes and no part of the goal |
| R-15 | 1 | 2 | should-fix | in-change | next-change | ["artifact",["review","intent"],"A bad name is reported once"] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | the requirement 'A bad name is reported once' carries no item of the proposal's What Changes and no part of the goal |
| R-16 | 1 | 2 | should-fix | in-change | next-change | ["artifact",["review","intent"],"A stop holds for the lines of a capture"] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | the requirement 'A stop holds for the lines of a capture' carries no item of the proposal's What Changes and no part of the goal |
| R-17 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D8: A captured space becomes `__`, and `_` is an id character"],"A fixed name of a rule with a space stays an error, and so does a name from a hook."] | fixed | 274b06167c2a26b55e212345d71ac398dcbc9e49 | 2 |  |  | D8 maps a space to `__` only in an expanded template, and a fixed name with a space stays a load error. No task tests the fixed side of that split. If the implementation maps spaces in `template()`, before the `$` check, `stream = "my chan"` loads as `my__chan` and every planned test still passes. |
| R-18 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: The length of an id"],"the stderr of the second run holds one line that contains `line 3` and `64`"] | fixed | 274b06167c2a26b55e212345d71ac398dcbc9e49 | 2 |  |  | The scenario "The length of an id" requires the error of an id of 65 characters to name `64`. Task 1.0 only changes the numbers of `an_id_of_33_characters`, which asserts `line 2` and the id text. The hard-coded message "at most 32 characters" then survives every planned test. |
| R-19 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["specs/line-rules/spec.md","Scenario: No rules"],"**GIVEN** the configuration has no rule with an action"] | fixed | 274b06167c2a26b55e212345d71ac398dcbc9e49 | 2 |  |  | The scenario "No rules" assumes a configuration with no rule that has an action. Its test runs on `Config::base()`, whose game extends `tinymux`, so after task 1.3 the world holds `mux-page` and `mux-channel`. The test still passes, but it now proves only that the defaults miss `hi`. Task 1.2 does not name this scenario, because its text does not change. |
| R-20 | 2 | 2 | should-fix | in-change | drift | ["artifact",["tasks.md","1. The rules of the built-in types"],"take the number of its error from the constant, and let `is_id_byte` take `_`."] | fixed | 274b06167c2a26b55e212345d71ac398dcbc9e49 | 2 |  |  | D8 adds `_` to is_id_byte alone, but two error texts and the guide restate the id characters or bad names, and no task updates them. |
| R-21 | 2 | 2 | should-fix | in-change | drift | ["artifact",["design.md","D6: The documentation"],"Its spawn example drops its rules `chan` and `page`, which copy the defaults"] | fixed | 274b06167c2a26b55e212345d71ac398dcbc9e49 | 2 |  |  | D6 removes the `chan` and `page` copies of the defaults from layouts.md only; configuration.md keeps the same two rules as examples. |
| R-22 | 2 | 2 | suggestion | in-change |  | ["path","crates/mu-config/tests/layout.rs",35] | fixed | 274b06167c2a26b55e212345d71ac398dcbc9e49 | 2 |  |  | Two round-trip properties of ids still generate the old domain, a 1 to 32 character id with no `_`: the plan line in `a_line_reads_back` and the wire codec in `the_wire_gives_the_same_streams`. The ids of 33 to 64 characters, and the ids with `_`, that D7 and D8 add never reach the layout writer, the parser or the wire codec. |
