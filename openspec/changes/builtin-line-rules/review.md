---
verdict: approve-with-notes
phase: plan
reviewed_at: 2026-12-13T14:05:20+00:00
head: 7dee363bbfd9567c55d5a72bae31ea6ae28f7c60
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
| built-in world types get default line rules for pages | goal | The line rules of the built-in types; A default rule finds each page; Built-in types set only quirks and line rules |
| built-in world types get default line rules for channels | goal | The line rules of the built-in types; A default rule finds each channel line; Built-in types set only quirks and line rules |
| Each built-in type ships two line rules, `mux-page` and `mux-channel`. | what-changes | The line rules of the built-in types; Built-in types set only quirks and line rules |
| `mux-page` gives a page line the streams `pages` and `main`. It takes a page that you receive and a page that you send, also a page with no text. | what-changes | A default rule finds each page |
| `mux-channel` gives a channel line the streams `chan-<name>` and `main`. | what-changes | A default rule finds each channel line |
| The client gives the notice of a stream with no output only if no output shows the line. | what-changes | A stream with no output gets one notice |
| The layout `default` shows the same lines as before, with no new notice. | what-changes | A stream with no output gets one notice; The line rules of the built-in types |
| `output as pages right of main, 30%` or an output that shows `chan-*` now gets lines with no rule of yours. | what-changes | A default rule finds each page; A default rule finds each channel line |
| `mu world show` lists the two rules with the source `built-in <type>`. | what-changes | The line rules of the built-in types |
| To turn a rule off, set `disable.rules = ["mux-page"]` or `["mux-channel"]` in any layer. In `global.toml`, it is off for each world. | what-changes | The line rules of the built-in types; Disable names rules and scripts apart |
| A rule of yours with the id `mux-page` or `mux-channel` replaces the built-in one. | what-changes | The line rules of the built-in types; Rules and scripts accumulate |
| A rule of yours that sends a channel line elsewhere no longer takes it out of `main`, because the built-in rule adds `main`. With `stop = true`, your rule ends the check and the line leaves `main`. | what-changes | The line rules of the built-in types; Each rule that matches applies; A rule with stop ends the check |
| A rule of yours with `stream = "chan-$1"` gets the same name as the built-in rule, so the line has it one time. | what-changes | Each rule that matches applies; A stream name comes from a template |
| A channel gets no `chan-` stream if its name holds another character than a letter, a digit or `-`, or has more than 27 characters. Such a line has no script error. A PennMUSH connect line that names several channels also gets none. | what-changes | A default rule finds each channel line |
| A line that only looks like a channel line, such as `[Weather] Rain`, gets a `chan-` stream. A pose such as `Bob pages: three` can get `pages`. Both still show in `main`. | what-changes | A default rule finds each channel line; A default rule finds each page; The line rules of the built-in types |
| A whisper, an idle or away message and a refused page stay in `main` only. | what-changes | A default rule finds each page |
| A game that changes its page or channel format gets no stream from these rules. | what-changes | A default rule finds each page; A default rule finds each channel line |
| A line that one output shows gives no notice, also if another of its streams has no output, for example a name that you typed wrong in a layout. | what-changes | A stream with no output gets one notice |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-11 | plan-approach | should-fix | in-change | the requirement 'A rule is a match part and actions' carries no item of the proposal's What Changes and no part of the goal | review > intent — "A rule is a match part and actions" | add the item to proposal.md, or drop the requirement |  |  | next-change |
| R-12 | plan-approach | should-fix | in-change | the requirement 'The fields of a rule are checked at the load' carries no item of the proposal's What Changes and no part of the goal | review > intent — "The fields of a rule are checked at the load" | add the item to proposal.md, or drop the requirement |  |  | next-change |
| R-13 | plan-approach | should-fix | in-change | the requirement 'A pattern has the full syntax of fancy-regex' carries no item of the proposal's What Changes and no part of the goal | review > intent — "A pattern has the full syntax of fancy-regex" | add the item to proposal.md, or drop the requirement |  |  | next-change |
| R-14 | plan-approach | should-fix | in-change | the requirement 'A capture can span several lines' carries no item of the proposal's What Changes and no part of the goal | review > intent — "A capture can span several lines" | add the item to proposal.md, or drop the requirement |  |  | next-change |
| R-15 | plan-approach | should-fix | in-change | the requirement 'A bad name is reported once' carries no item of the proposal's What Changes and no part of the goal | review > intent — "A bad name is reported once" | add the item to proposal.md, or drop the requirement |  |  | next-change |
| R-16 | plan-approach | should-fix | in-change | the requirement 'A stop holds for the lines of a capture' carries no item of the proposal's What Changes and no part of the goal | review > intent — "A stop holds for the lines of a capture" | add the item to proposal.md, or drop the requirement |  |  | next-change |
| R-1 | plan-edges | should-fix | in-change | I1 is enforced in four TOML files, but its only edge test runs on tinymux, so the 27/28 bound of the evennia, pennmush and aresmush channel patterns has no test. | design.md > Invariants — "I1: A channel line of a built-in rule gives a valid stream name or no stream." | In task 1.5, make `the_edges_of_a_channel_name` loop over tinymux and evennia with `[<name>] hi` and over pennmush and aresmush with `<<name>> hi`, asserting the same first fields and an empty stderr for each type. |  |  | unmet-requirement |
| R-2 | plan-edges | should-fix | in-change | The lower bound of the channel name is not tested: a class written `{0,27}` passes every planned edge, yet `[] hi` then gets the stream `chan-`, which is a valid id. | specs/world-config/spec.md > Requirement: A default rule finds each channel line — "`<name>` SHALL be 1 to 27 letters, digits and `-`." | Add the names empty (`[] hi`, expected `main`) and one letter (`[a] hi`, expected `chan-a,main`) to the scenario and to `the_edges_of_a_channel_name` in crates/mu-cli/tests/world_config.rs. |  |  | unmet-requirement |
| R-3 | plan-edges,plan-fit | should-fix | in-change | ped-3: No planned edge holds a non-ASCII letter: a class `[\\w-]{1,27}` passes all five planned names, yet `[Café] hi` gives `chan-café`, a bad name with a script error.; pfi-2: The channel-name rule (class and limit 27) is written in four type files (evennia a copy of tinymux, aresmush nearly of pennmush), and the edge test runs on tinymux alone. | design.md > D3: The patterns — "A channel line is `^\\[([A-Za-z0-9-]{1,27})\\] `, or with `<` and `>`." | ped-3: Add the name `Café` (expected `main` and an empty stderr) to the scenario 'The edges of a channel name' and to `the_edges_of_a_channel_name`.; pfi-2: Make the test of I1 run one table of edge names (27, 28, space, `@`) over each built-in type that owns a mux-channel: tinymux, pennmush, aresmush and evennia. |  |  | unmet-requirement |
| R-4 | plan-edges | should-fix | in-change | Only the `<PM>` side of the AresMUSH exclusion is tested; a lookahead `(?!PM)` also drops `<PMs>` or `<PM-Help>`, and every planned test still passes. | specs/world-config/spec.md > Requirement: A default rule finds each channel line — "On `aresmush`, `<PM> ` SHALL NOT be a channel." | Add the line `<PM-Help> hi` (expected `chan-pm-help,main`) to the scenario 'Channels of AresMUSH' and to `channels_of_aresmush`. |  |  | unmet-requirement |
| R-5 | plan-edges | should-fix | in-change | The negative side of mux-page is tested on tinymux and pennmush only; the own patterns of rhostmush (with its `.*?` prefix), evennia and aresmush have no whisper or idle line test. | specs/world-config/spec.md > Requirement: A default rule finds each page — "A whisper, a message about an idle or absent player and a refused page SHALL get neither from this rule." | Extend the scenario and `lines_that_are_not_pages_on_the_other_servers` to run a whisper line on rhostmush (`(To: Aria and Carol) Bob whispers "hi"`), evennia and aresmush too, each expected `main`. |  |  | unmet-requirement |
| R-6 | plan-fit | should-fix | in-change | The received-page branches of mux-page repeat the page regexes of names.patterns in the same type files, and task 1.6 corrects only the rule after a live game shows another format. | crates/mu-core/src/world/types/tinymux.toml:13 — "'''^(?:To [^:]+, )?([^,:="()\\[\\]“”]+?) pages: '''," | Keep two lists if D3 needs them, but make task 1.6 change the names.patterns entry of the same form too, and add a mu-core test that, for each built-in type, a sample that its page name pattern takes also gets `pages` from mux-page. |  |  | drift |
| R-7 | plan-fit | should-fix | in-change | The layouts.md spawn example keeps hand-written chan and page rules that copy the new built-in rules, and D6 does not remove them. | docs/src/content/docs/guides/layouts.md:177 — "pattern = '^\\[([\\w-]+)\\] '" | Say in D6 and task 3.1 that the spawn example of layouts.md drops `rules.chan` and `rules.page` and relies on mux-channel and mux-page; also correct its sentence that `chan-ooc` gives a notice, since the line now shows in `main`. |  |  | drift |
| R-8 | plan-approach | suggestion | in-change | The last risk says the live game test checks the page lines of AresMUSH, but the live AresMUSH game has no page line: its list of pages is empty and its one page to itself is refused. Task 1.6 adds no page there, so the AresMUSH check passes with no line to check. | design.md > Risks / Trade-offs — "The live game tests of TinyMUX, AresMUSH and Evennia check the page lines." | In task 1.6, name the AresMUSH page that the live test sends and that the game delivers, for example to a second character. Or list the AresMUSH page format as untested in proposal.md and in the last risk. |  | severity? should-fix 0.72 |  |
| R-9 | plan-approach,plan-fit | suggestion | in-change | pap-2: D2 gives the new field `rules` of `Quirks` the guard `deserialize_with = "table"`, and Reuse names `rules` of `LayerFile` as that guard. At head, `rules` of `LayerFile` has only `#[serde(default)]` and no `table` guard. Also, `table` returns `Option<T>`, but `rules` is a plain `toml::Table`.; pfi-4: D2 gives Quirks.rules a `table` guard, but the `rules` of LayerFile that Reuse names as the pattern has none. | design.md > D2: A built-in type sets rules — "`Quirks` gets the field `rules`, with the guard `deserialize_with = "table"` of the other tables." | pap-2: Make D2 and Reuse agree. Either `rules` of `Quirks` follows `rules` of `LayerFile` with `#[serde(default)]`, or it uses the function `table` of layer.rs, which Reuse should cite instead of `LayerFile`.; pfi-4: Declare `Quirks.rules` as LayerFile does, `#[serde(default)] rules: toml::Table`, which already refuses a value that is not a table; correct D2 to say so. |  |  |  |
| R-10 | plan-edges | suggestion | in-change | I1 and I2 hold over every line, an unbounded domain, yet each is planned with fixed examples only. | design.md > Invariants — "I2: A built-in rule never takes a line out of `main`." | Add a proptest in crates/mu-core/tests/world_config.rs, in the form of crates/mu-config/tests/filter.rs: for each built-in type and any line from `\\PC{0,64}` or `[\\[<][^\\]>]{0,40}[\\]>] .*`, `RuleState::route` gives no rule error and its streams hold `main`. Verify with `cargo nextest run -p mu-core --test world_config --locked`. |  |  |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 7dee363bbfd9567c55d5a72bae31ea6ae28f7c60 | e20a1db12c6c9ef250ab55bb2e69de49d7eb53d0464e9846fd8137fdc02a1283 | e099a8af9604 | approve-with-notes | 16 | 0 | 0 | 0 |  |

## Judge

judge: 20 questions, 0.001 USD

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

- plan-approach: Six requirements of the line-rules delta carry no part of the ask: A rule is a match part and actions; The fields of a rule are checked at the load; A pattern has the full syntax of fancy-regex; A capture can span several lines; A bad name is reported once; A stop holds for the lines of a capture. They are MODIFIED only so that their scenarios add `disable.rules` to `global.toml` (D5), and their results stay as they are. The intent map leaves them out because no item of the goal or of What Changes asks for them.
- plan-approach: I checked the D3 patterns by hand against each line of the page and channel scenarios, and the edges of a channel name against the stream-name check of crates/mu-config/src/layout/step.rs. Each THEN holds.
- plan-approach: Each scenario of the line-rules delta that would now match `mux-page` or `mux-channel` on the `tinymux` test world turns that rule off. The unchanged requirements of openspec/specs/line-rules/spec.md have no line that a default rule matches.
- plan-edges: I1: A channel line of a built-in rule gives a valid stream name or no stream \| enforced at the class `[A-Za-z0-9-]{1,27}` in tinymux.toml, evennia.toml, pennmush.toml, aresmush.toml (planned); `chan-` plus 27 is 32 = ID_MAX, starts with a letter, never a WORD, notices or sent \| boundary test the_edges_of_a_channel_name, tinymux only, upper bound only (ped-1, ped-2, ped-3)
- plan-edges: I2: A built-in rule never takes a line out of main \| enforced at the TOML files (each stream holds main, no stop) \| boundary test the_built_in_rules_keep_main (task 1.1); the 8-stream overflow is listed in Not covered
- plan-edges: I3: The client gives the notice only for a line that no pane takes \| enforced at crates/mu-tui/src/update.rs, the `missing` loop after `route` \| boundary tests: both sides, `a_line_that_one_output_shows_gives_no_notice` (keys non-empty) and the existing channel-with-no-output test (keys empty), plus `a_stream_alone_after_a_line_that_showed` for the memory of the pairs
- plan-edges: I4: Each id in disable.rules of global.toml names a rule of some built-in type \| enforced at check_global_disable in crates/mu-core/src/world/resolve.rs \| boundary test: existing; task 1.2 notes that the disables load only after 1.3
- plan-edges: I5: A built-in rule passes the load checks of a rule \| enforced at check_layer in parse_quirks, crates/mu-core/src/world/builtin.rs:79 \| boundary test: every mu-cli test that loads a world
- plan-edges: I6: The own rule of a type replaces the rule with that id of the type it extends \| enforced at accumulate_rules (check_place) in resolve.rs, unchanged \| boundary test the_rules_of_each_type, both sides (beta own, gamma inherited)
- plan-edges: Probe: the D3 patterns, run with Python re on the scenario lines and edges under probe/ of the handoff directory, match every listed page and channel line and reject every listed non-page; `[] hi`, `[Café] hi` and 28 letters give no match; `<PMs> hi` gives `PMs`. Fancy-regex was not run.
- plan-edges: Fake worlds take only the rules of global.toml, so the client-layout and command-completion scenarios with the fake world get no built-in rule.
- plan-fit: The other Reuse rows fit: route in mu-tui model.rs, resolve.rs with no change, and the pages helper of live_games.rs.
- plan-fit: crates/mu-cli/tests/world_config.rs already has the helpers matched and match_lines for the new `mu world match` scenario tests.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Invariants"],"I1: A channel line of a built-in rule gives a valid stream name or no stream."] | fixed | 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | I1 is enforced in four TOML files, but its only edge test runs on tinymux, so the 27/28 bound of the evennia, pennmush and aresmush channel patterns has no test. |
| R-2 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-config/spec.md","Requirement: A default rule finds each channel line"],"`<name>` SHALL be 1 to 27 letters, digits and `-`."] | fixed | 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | The lower bound of the channel name is not tested: a class written `{0,27}` passes every planned edge, yet `[] hi` then gets the stream `chan-`, which is a valid id. |
| R-3 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D3: The patterns"],"A channel line is `^\\\\[([A-Za-z0-9-]{1,27})\\\\] `, or with `<` and `>`."] | fixed | 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | ped-3: No planned edge holds a non-ASCII letter: a class `[\\w-]{1,27}` passes all five planned names, yet `[Café] hi` gives `chan-café`, a bad name with a script error.; pfi-2: The channel-name rule (class and limit 27) is written in four type files (evennia a copy of tinymux, aresmush nearly of pennmush), and the edge test runs on tinymux alone. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-config/spec.md","Requirement: A default rule finds each channel line"],"On `aresmush`, `<PM> ` SHALL NOT be a channel."] | fixed | 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | Only the `<PM>` side of the AresMUSH exclusion is tested; a lookahead `(?!PM)` also drops `<PMs>` or `<PM-Help>`, and every planned test still passes. |
| R-5 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-config/spec.md","Requirement: A default rule finds each page"],"A whisper, a message about an idle or absent player and a refused page SHALL get neither from this rule."] | fixed | 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | The negative side of mux-page is tested on tinymux and pennmush only; the own patterns of rhostmush (with its `.*?` prefix), evennia and aresmush have no whisper or idle line test. |
| R-6 | 1 | 1 | should-fix | in-change | drift | ["path","crates/mu-core/src/world/types/tinymux.toml",13] | fixed | 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | The received-page branches of mux-page repeat the page regexes of names.patterns in the same type files, and task 1.6 corrects only the rule after a live game shows another format. |
| R-7 | 1 | 1 | should-fix | in-change | drift | ["path","docs/src/content/docs/guides/layouts.md",177] | fixed | 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | The layouts.md spawn example keeps hand-written chan and page rules that copy the new built-in rules, and D6 does not remove them. |
| R-8 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"The live game tests of TinyMUX, AresMUSH and Evennia check the page lines."] | fixed | 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  | severity? should-fix 0.72 | The last risk says the live game test checks the page lines of AresMUSH, but the live AresMUSH game has no page line: its list of pages is empty and its one page to itself is refused. Task 1.6 adds no page there, so the AresMUSH check passes with no line to check. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: A built-in type sets rules"],"`Quirks` gets the field `rules`, with the guard `deserialize_with = \\"table\\"` of the other tables."] | fixed | 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | pap-2: D2 gives the new field `rules` of `Quirks` the guard `deserialize_with = "table"`, and Reuse names `rules` of `LayerFile` as that guard. At head, `rules` of `LayerFile` has only `#[serde(default)]` and no `table` guard. Also, `table` returns `Option<T>`, but `rules` is a plain `toml::Table`.; pfi-4: D2 gives Quirks.rules a `table` guard, but the `rules` of LayerFile that Reuse names as the pattern has none. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I2: A built-in rule never takes a line out of `main`."] | fixed | 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | I1 and I2 hold over every line, an unbounded domain, yet each is planned with fixed examples only. |
| R-11 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["review","intent"],"A rule is a match part and actions"] | fixed | 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | the requirement 'A rule is a match part and actions' carries no item of the proposal's What Changes and no part of the goal |
| R-12 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["review","intent"],"The fields of a rule are checked at the load"] | fixed | 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | the requirement 'The fields of a rule are checked at the load' carries no item of the proposal's What Changes and no part of the goal |
| R-13 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["review","intent"],"A pattern has the full syntax of fancy-regex"] | fixed | 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | the requirement 'A pattern has the full syntax of fancy-regex' carries no item of the proposal's What Changes and no part of the goal |
| R-14 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["review","intent"],"A capture can span several lines"] | fixed | 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | the requirement 'A capture can span several lines' carries no item of the proposal's What Changes and no part of the goal |
| R-15 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["review","intent"],"A bad name is reported once"] | fixed | 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | the requirement 'A bad name is reported once' carries no item of the proposal's What Changes and no part of the goal |
| R-16 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["review","intent"],"A stop holds for the lines of a capture"] | fixed | 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | the requirement 'A stop holds for the lines of a capture' carries no item of the proposal's What Changes and no part of the goal |
