---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-13T19:11:36+00:00
head: 9694a8e46e3e830cb0892be421ec72722ce36f70
round: 3
next_id: 16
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
| R-15 | verify | blocker | in-change | the requirement 'The client can ask for the list again' is PARTIAL: The code holds: send_list refuses a world with no names.who with NoPlayerList, whose text names the world, and the client shows the error of the call. But the only test of the scenario 'A world with no list' asserts the variant NoPlayerList(_), not that the error names the world, so it passes with an error text that leaves the world out (ver-1). | review > requirement — "The client can ask for the list again" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-14 | verify | should-fix | in-change | The scenario 'A world with no list' asks for an error that names the world. The only test matches the variant NoPlayerList(_) and never reads the world or the text of the error, so an error text that drops the world passes. | crates/mu-core/tests/player_list.rs:224 — "matches!(refused, Err(PortalError::NoPlayerList(_))) && read(&game).is_empty()," | Assert that the text of the error holds the world, for example that refused.unwrap_err().to_string() contains "alpha/aria", next to the check that the game read nothing. |  |  | false-test |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | f9d46f60498cf10ad85f99e511cc53b4ff4ad38b | 9583c2eeeb4768ecb42c9d2c6c4e9b467e3754aacddd8ac4c3e7fbc38c36d45a | e1f93312635b | changes-requested | 13 | 0 | 0 | 0 |  |
| 2 | plan | check | 9eae94a059107ac08f3baf7ac7ecc3fad35c04e0 | d81e92f349878d482ea879bcf1cf5b60c248bac91aa89b1400a0a330554e909b | 6ac078055bda | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 9694a8e46e3e830cb0892be421ec72722ce36f70 | 19ec3ce89c002fd604a28fc771652faebc2fcad763f6b406b28879bb8433b9ed | 09229db20692 | changes-requested | 2 | 0 | 0 | 12 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| An internal stream belongs to mu | MET | crates/mu-config/src/stream.rs:70 — "pub fn stored(name: &str) -> Result<Self, &'static str> {"; crates/mu-config/src/stream.rs:277 — "if name.is_internal() {"; crates/mu-core/src/rules.rs:686 — ".find(\|name\| name.is_internal() \|\| CLIENT_STREAMS.contains(&name.as_str()))"; crates/mu-core/src/rules.rs:133 — "StreamName::new(text)"; crates/mu-core/src/journal/file.rs:300 — ".map(StreamName::stored)"; crates/mu-tui/src/update.rs:2232 — "let unseen = model.focus != Some(index) && !is_anti_idle(event) && !internal;"; crates/mu-tui/src/update.rs:2306 — "missing.retain(\|stream\| keys.is_empty() && !stream.is_internal() && !layout.is_quiet(stream));"; crates/mu-cli/tests/world_config.rs:3443 — "fails_naming(&output, &["games/alpha.toml", "chan", "__player_names"]);"; crates/mu-core/tests/scripts.rs:693 — "refuses_the_stream_of_a_hook(&["pages", "__player_names"], "__player_names").await;"; crates/mu-core/tests/scripts.rs:711 — "(streams(&["main"]), 1)"; crates/mu-core/src/journal/file.rs:1055 — "assert_eq!(journal.read(Seq(1), 10).unwrap().events, [written]);"; crates/mu-config/tests/stream.rs:147 — "assert_eq!(matched, [false, false, false, false, true]);"; crates/mu-tui/tests/app.rs:8272 — "(hidden.contains("bryn*"), top(&mut app).contains("bryn*"))," |  | 3 |
| A world describes the list of its game | MET | crates/mu-core/src/world/names.rs:57 — "let command = need("names.who.command", command)?;"; crates/mu-core/src/world/names.rs:64 — "auto: auto.unwrap_or(true),"; crates/mu-core/src/world/check.rs:205 — "if named && regex.captures_len() < 2 {"; crates/mu-cli/tests/world_config.rs:3455 — "fails_naming(&output, &["names.who.first"]);"; crates/mu-cli/tests/world_config.rs:3465 — "fails_naming(&output, &["names.who.row"]);"; crates/mu-cli/tests/world_config.rs:3482 — "let lines = ["who.auto = false", "who.command = \\"WHO\\""]" |  | 3 |
| mu asks for the list after a connect | MET | crates/mu-core/src/session.rs:1447 — "if auto && self.settings.login.is_some() {"; crates/mu-core/src/session.rs:1490 — ".record(EventKind::Input, Origin::System, &command, depth)"; crates/mu-core/tests/player_list.rs:102 — "assert_eq!(read(&game), LOGIN_AND_WHO);"; crates/mu-core/tests/player_list.rs:120 — "assert_eq!(sent(&portal), 0);" |  | 3 |
| The reply of a hidden command goes to an internal stream | MET | crates/mu-core/src/session.rs:1543 — "// A line of a hidden reply runs no hook and no rule."; crates/mu-core/src/session.rs:1550 — "Streams::player_names(),"; crates/mu-core/src/session.rs:1517 — "if read.ended {"; crates/mu-core/tests/player_list.rs:128 — "streams_of(&portal, &["before", "first", "row Bob", "last", "after"]).await,"; crates/mu-core/tests/player_list.rs:151 — "assert_eq!(streams_of(&portal, &["row Bob"]).await, ["__player_names"]);"; crates/mu-core/tests/player_list.rs:166 — "assert_eq!(streams_of(&portal, &["row Cid"]).await, ["main"]);" |  | 3 |
| A reply has limits | MET | crates/mu-core/src/who.rs:141 — "let ended = last \|\| lines >= MAX_LINES;"; crates/mu-core/src/who.rs:60 — "now.since(self.reader.first_at().unwrap_or(self.sent)) > MAX_TIME"; crates/mu-core/src/session.rs:396 — "list: Option<Box<PendingList>>,"; crates/mu-core/tests/player_list.rs:184 — "["__player_names", "main"]"; crates/mu-core/tests/player_list.rs:203 — "["main", "main"]"; crates/mu-core/tests/player_list.rs:281 — "assert_eq!((early, sent(&portal)), (vec!["main".to_owned(); 2], 2));"; crates/mu-core/src/who.rs:221 — "assert!(read(&mut reader, "row Bob", MAX_TIME).inside);" |  | 3 |
| The client can ask for the list again | PARTIAL | crates/mu-core/src/session.rs:1460 — "return Err(PortalError::NoPlayerList(self.world().clone()));"; crates/mu-core/src/session.rs:1473 — ".is_some_and(\|pending\| !pending.expired(now))"; crates/mu-tui/src/update.rs:1884 — "Action::RefreshPlayerNames(world) => ("refresh-player-names", world, \|world\| {"; crates/mu-core/tests/player_list.rs:215 — "assert_eq!(streams_of(&portal, &["row Bob"]).await, ["__player_names"]);"; crates/mu-core/tests/player_list.rs:237 — "assert_eq!(sent(&portal), 1);"; crates/mu-core/tests/player_list.rs:248 — "assert_eq!(sent(&portal), 2);"; crates/mu-core/tests/player_list.rs:224 — "matches!(refused, Err(PortalError::NoPlayerList(_))) && read(&game).is_empty()," | The code holds: send_list refuses a world with no names.who with NoPlayerList, whose text names the world, and the client shows the error of the call. But the only test of the scenario 'A world with no list' asserts the variant NoPlayerList(_), not that the error names the world, so it passes with an error text that leaves the world out (ver-1). | 3 |
| The rows of a list give names | MET | crates/mu-core/src/player_names.rs:215 — ".and_then(\|list\| list.read(matches, &mut errors, text, at).name);"; crates/mu-core/src/player_names.rs:163 — "found.listed.retain(other);"; crates/mu-cli/src/world.rs:468 — ".or_else(\|\| found.listed.first())"; crates/mu-cli/tests/world_config.rs:3524 — "["", "Wizard", "Ana Maria", "A_very_long_name_here", ""]"; crates/mu-cli/tests/world_config.rs:3576 — "assert_eq!(names_of("tinymux", &lines), [""]);" |  | 3 |
| Names of a list rank after met names | MET | crates/mu-tui/src/names.rs:67 — "let first = self.0.iter().position(\|known\| !known.met);"; crates/mu-tui/src/names.rs:60 — "Some(place) if self.0[place].met => {"; crates/mu-tui/src/update.rs:2212 — "world.names.take_listed(&event.listed_names);"; crates/mu-tui/src/names.rs:229 — "assert_eq!(list(&known), ["Cid", "Bob", "Ann"]);"; crates/mu-tui/src/names.rs:261 — "(MOST_NAMES, Some("New"))"; crates/mu-tui/tests/app.rs:8298 — "screen.iter().any(\|row\| row.contains("page Bob"))," |  | 3 |
| The built-in types describe their lists | MET | crates/mu-core/src/world/types/tinymux.toml:26 — "row = '''^(\\S(?:.*?\\S)??) +(?:\\d{1,2}:\\d{2}\|\\d+d \\d{2}:\\d{2}\|\\d+d \\d{2}h\|\\d+w \\d\|\\?\\?\\?) +\\d+[smhdwMy](?:  .*)?$'''"; crates/mu-core/src/world/types/evennia.toml:21 — "first = '^Accounts:$'"; crates/mu-cli/tests/world_config.rs:3539 — "["", "Wizard", "Ana Maria", "Abcdefghijklmn", ""]"; crates/mu-cli/tests/world_config.rs:3569 — "["", "Cate", "Harvey", "Bob", ""]"; crates/mu-cli/tests/world_config.rs:3593 — "["", "", "", "", "Griatch", "Ana Maria", "", ""]" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A rule names an internal stream | crates/mu-cli/tests/world_config.rs: a_rule_cannot_name_an_internal_stream | covered | pass | 3 |
| A hook or a capture names an internal stream | crates/mu-core/tests/scripts.rs: a_hook_cannot_name_an_internal_stream; crates/mu-core/tests/scripts.rs: a_capture_cannot_name_an_internal_stream | covered | pass | 3 |
| A hidden reply after a restart | crates/mu-core/src/journal/file.rs: an_internal_stream_outlives_a_reopen; crates/mu-config/tests/stream.rs: streams_from_the_wire_with_the_internal_stream | covered | pass | 3 |
| A wildcard does not match | crates/mu-config/tests/stream.rs: only_its_exact_name_matches_an_internal_stream; crates/mu-tui/tests/app.rs: a_hidden_line_gives_no_missing_output_notice; crates/mu-tui/tests/app.rs: a_hidden_line_does_not_mark_its_world | covered | pass | 3 |
| The exact name shows the stream | crates/mu-config/tests/stream.rs: only_its_exact_name_matches_an_internal_stream | covered | pass | 3 |
| A part of the table | crates/mu-cli/tests/world_config.rs: a_part_of_the_list_is_refused | covered | pass | 3 |
| A row with no group | crates/mu-cli/tests/world_config.rs: a_row_with_no_group_is_refused | covered | pass | 3 |
| A layer changes one field | crates/mu-cli/tests/world_config.rs: a_layer_changes_one_field_of_the_list | covered | pass | 3 |
| A connect with a login | crates/mu-core/tests/player_list.rs: a_connect_with_a_login_sends_the_command_after_it | covered | pass | 3 |
| A connect with no login | crates/mu-core/tests/player_list.rs: a_connect_with_no_login_sends_no_command | covered | pass | 3 |
| Turned off | crates/mu-core/tests/player_list.rs: a_list_with_auto_off_sends_no_command_on_connect | covered | pass | 3 |
| A hidden reply between other lines | crates/mu-core/tests/player_list.rs: a_hidden_reply_goes_to_its_stream | covered | pass | 3 |
| A rule that matches a row | crates/mu-core/tests/player_list.rs: a_rule_does_not_run_on_a_hidden_reply | covered | pass | 3 |
| A reply that the user typed | crates/mu-core/tests/player_list.rs: a_typed_reply_after_the_hidden_one_shows | covered | pass | 3 |
| No last line | crates/mu-core/tests/player_list.rs: a_reply_with_no_last_line_holds_500_lines | covered | pass | 3 |
| A late reply | crates/mu-core/tests/player_list.rs: a_late_reply_shows | covered | pass | 3 |
| A drop in a reply | crates/mu-core/tests/player_list.rs: a_drop_in_a_reply_ends_the_wait | covered | pass | 3 |
| A request | crates/mu-core/tests/player_list.rs: a_request_hides_its_reply | covered | pass | 3 |
| A world with no list | crates/mu-core/tests/player_list.rs: a_request_of_a_world_with_no_list_is_refused | partial | pass | 3 |
| A second request | crates/mu-core/tests/player_list.rs: a_request_while_a_reply_is_pending_sends_nothing | covered | pass | 3 |
| A request after a silent game | crates/mu-core/tests/player_list.rs: a_request_after_a_silent_game_sends_the_command_again | covered | pass | 3 |
| A typed list | crates/mu-cli/tests/world_config.rs: the_stock_list_of_tinymux | covered | pass | 3 |
| A row outside a list | crates/mu-cli/tests/world_config.rs: a_row_outside_a_list_gives_no_name | covered | pass | 3 |
| The order of completion | crates/mu-tui/src/names.rs: a_met_name_ranks_before_a_later_list | covered | pass | 3 |
| A person before the first page | crates/mu-tui/tests/app.rs: a_person_before_the_first_page | covered | pass | 3 |
| The stock reply of each type | crates/mu-cli/tests/world_config.rs: the_stock_list_of_tinymux, the_stock_list_of_rhostmush, the_stock_list_of_pennmush, the_stock_list_of_aresmush, the_stock_list_of_evennia | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test world_config --locked`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked`
- exit 0: `cargo nextest run -p mu-config -p mu-core -p mu-cli --locked`
- exit 0: `cargo nextest run -p mu-core --lib --locked`
- exit 0: `cargo nextest run -p mu-core --test player_list --locked`
- exit 0: `cargo nextest run -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_cannot_name_an_internal_stream)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_hook_cannot_name_an_internal_stream)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_capture_cannot_name_an_internal_stream)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::file::tests::an_internal_stream_outlives_a_reopen)'`
- exit 0: `cargo nextest run -p mu-config --test stream --locked -E 'test(=streams_from_the_wire_with_the_internal_stream)'`
- exit 0: `cargo nextest run -p mu-config --test stream --locked -E 'test(=only_its_exact_name_matches_an_internal_stream)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hidden_line_gives_no_missing_output_notice)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hidden_line_does_not_mark_its_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_part_of_the_list_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_row_with_no_group_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_layer_changes_one_field_of_the_list)'`
- exit 0: `cargo nextest run -p mu-core --test player_list --locked -E 'test(=a_connect_with_a_login_sends_the_command_after_it)'`
- exit 0: `cargo nextest run -p mu-core --test player_list --locked -E 'test(=a_connect_with_no_login_sends_no_command)'`
- exit 0: `cargo nextest run -p mu-core --test player_list --locked -E 'test(=a_list_with_auto_off_sends_no_command_on_connect)'`
- exit 0: `cargo nextest run -p mu-core --test player_list --locked -E 'test(=a_hidden_reply_goes_to_its_stream)'`
- exit 0: `cargo nextest run -p mu-core --test player_list --locked -E 'test(=a_rule_does_not_run_on_a_hidden_reply)'`
- exit 0: `cargo nextest run -p mu-core --test player_list --locked -E 'test(=a_typed_reply_after_the_hidden_one_shows)'`
- exit 0: `cargo nextest run -p mu-core --test player_list --locked -E 'test(=a_reply_with_no_last_line_holds_500_lines)'`
- exit 0: `cargo nextest run -p mu-core --test player_list --locked -E 'test(=a_late_reply_shows)'`
- exit 0: `cargo nextest run -p mu-core --test player_list --locked -E 'test(=a_drop_in_a_reply_ends_the_wait)'`
- exit 0: `cargo nextest run -p mu-core --test player_list --locked -E 'test(=a_request_hides_its_reply)'`
- exit 0: `cargo nextest run -p mu-core --test player_list --locked -E 'test(=a_request_of_a_world_with_no_list_is_refused)'`
- exit 0: `cargo nextest run -p mu-core --test player_list --locked -E 'test(=a_request_while_a_reply_is_pending_sends_nothing)'`
- exit 0: `cargo nextest run -p mu-core --test player_list --locked -E 'test(=a_request_after_a_silent_game_sends_the_command_again)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_stock_list_of_tinymux)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_row_outside_a_list_gives_no_name)'`
- exit 0: `cargo nextest run -p mu-tui --lib --locked -E 'test(=names::tests::a_met_name_ranks_before_a_later_list)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_person_before_the_first_page)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_stock_list_of_rhostmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_stock_list_of_pennmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_stock_list_of_aresmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_stock_list_of_evennia)'`

## Dropped

None.

## Lens notes

- verify: Prior rows R-2, R-4, R-5, R-8 and R-9, which touch this requirement, are fixed at head: RuleState::hooked refuses internal names, the file journal reads names with StreamName::stored, the mark test uses a world out of focus with a main line as the control, the rule scenario is in crates/mu-cli/tests/world_config.rs, and a capture test feeds __player_names.
- verify: Task 1.1 places the rule scenario in mu-cli/tests/worlds.rs; the test is in crates/mu-cli/tests/world_config.rs, which the verification runs cover. No finding.
- verify: The scenarios of a wildcard and of the exact name are covered by a unit test of Pattern, which the layout parser calls through Pattern::new and Selection::shows, together with client tests of the notice and the mark under the default layout; no test parses the sentence `output as names showing __player_names` end to end.
- verify: The waits in scripts.rs hold: session.rs records each script error of a line before the line itself, so the wait for the game line proves the error is recorded.
- verify: All tasks of apply.json are done; no open-task finding.
- verify: Invariants I2 and I3 hold at their Enforced paths (who.rs PendingList::expired and ListReader::read; session.rs on_bytes), with the named tests present. I1 belongs to the requirement of batch 1.
- verify: Decisions D1, D2, D3, D5, D6 and D7 match the code; no decision drift found.
- verify: The scenario 'The order of completion' is covered at the level of KnownNames, not by an app test that presses Ctrl+Space; completion.rs keeps the order of starting_with, so the unit assertion checks the THEN.
- verify: The paused-clock tests a_request_while_a_reply_is_pending_sends_nothing and a_request_after_a_silent_game_sends_the_command_again assume no auto-advance of the clock between the two requests; no order in which they fail with correct code was found, so no unproven-wait finding.
- verify: The configuration guide says a world uses the list only when its layers set all four fields; the code refuses a part of the table as a configuration error. The guide is not wrong but leaves the error out.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["specs/player-names/spec.md","Requirement: A reply has limits"],"A command whose first line does not come in 10 seconds SHALL wait no more."] | resolved | resolved in round 3 from fixed 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | pap-1: D2 and I2 end a pending command only when a line arrives after its deadline. A refresh more than 10 seconds after a command that got no reply from a quiet game still finds it pending and sends nothing, with no error. The requirement says the command waits no more after 10 seconds.; ped-5: D2 checks the deadline only when a line comes, so a game that never answers and stays quiet leaves the command pending, and each /refresh-player-names after 10 s still sends nothing. |
| R-2 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/line-rules/spec.md","Requirement: An internal stream belongs to mu"],"A rule that names one SHALL be refused as a bad stream name, and a hook that names one SHALL get an error."] | resolved | resolved in round 3 from fixed 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | A hook hands over built Streams, and RuleState::hooked refuses only notices and sent, so once the constant exists a hook that names __player_names gets no error. |
| R-3 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/player-names/spec.md","Requirement: A reply has limits"],"A disconnect SHALL end the wait."] | resolved | resolved in round 3 from fixed 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | The spec ends the wait on a disconnect, but task 3.1 names no test of a drop in the middle of a reply, so a pending reader that survives a reconnect would go unseen. |
| R-4 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-core/src/journal/file.rs",300] | resolved | resolved in round 3 from fixed 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | The file journal builds each stored stream with StreamName::new, which refuses __player_names; task 1.1 verifies only mu-config and the session tests use MemoryJournal, so no test reads a hidden reply back from disk. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/src/update.rs",2162] | resolved | resolved in round 3 from fixed 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | The client sets the `*` mark only for a world out of focus, so the scenario's world in focus is never marked and its test passes without the planned drop of internal streams. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/player-names/spec.md","Scenario: The order of completion"],"a world whose `WHO` list holds `Ann` and `Bob`, after which `Cid` paged the player"] | resolved | resolved in round 3 from fixed 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | In the order scenario Cid comes last, and KnownNames already lists the newest name first, so the test passes with D6's two ranks missing. |
| R-7 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/player-names/spec.md","Requirement: A reply has limits"],"A reply SHALL end at its last line, after 500 lines from its first line, or 10 seconds after its first line."] | resolved | resolved in round 3 from fixed 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | No task names both sides of the 500-line or the 10-second limit, and neither the spec nor I2 says whether the first line counts as line 1 of the 500. |
| R-8 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["tasks.md","1. Streams and configuration"],"Make sure that the unit tests of the stream names and the scenario tests of a rule, a wildcard and the exact name pass."] | resolved | resolved in round 3 from fixed 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | Task 1.1 claims the rule scenario, which runs `mu world list`, but its Verify runs only mu-config, which holds neither the rule parser nor the CLI; no other task places that scenario in a test. |
| R-9 | 1 | 3 | should-fix | in-change | false-test | ["path","crates/mu-core/src/rules.rs",126] | resolved | resolved in round 3 from fixed 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | A rule with stream = "$1" takes its stream from game text through game_stream, and no planned test feeds it __player_names, so relaxing StreamName::new for the wire reader would let a game line into the internal stream with every test green. |
| R-10 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/player-names/spec.md","Requirement: Names of a list rank after met names"],"The two kinds together SHALL hold at most 1000 names."] | resolved | resolved in round 3 from fixed 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | KnownNames drops the oldest name at 1000 whatever its kind, so a long list of the game can push out met names, and no task tests the bound with two kinds. |
| R-11 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D2: One block reader for the session and the finder"],"A small state machine takes a plain line and a time and says: first line, row with or without a name, last line, or outside."] | resolved | resolved in round 3 from fixed 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | The new block reader is a second mechanism for a first-line, last-line, line-limit block. The rule capture in rules.rs already does this, and the design does not name it or say why it cannot serve. |
| R-12 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"The block reader `crates/mu-core/src/who.rs` (new) follows the guard of matches in `crates/mu-core/src/player_names.rs`."] | resolved | resolved in round 3 from fixed 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | Reuse has who.rs follow the match guard code of player_names.rs, which copies its per-pattern policy (panic text, pattern off on a slow or failed match) instead of calling it. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["tasks.md","5. Built-in types and documentation"],"After the Evennia page forms change merges, rebase, set `names.who` in `evennia.toml`"] | refuted | The task waits for the Evennia page forms change of issue #492 on fix/evennia-page-forms, not for evennia-page-names, which is a different archived change. |  |  | severity? should-fix 0.62 | Task 5.2 waits for the Evennia page forms change to merge and then rebases. That change is already merged and archived at head as evennia-page-names, so the wait and the rebase are stale. |
| R-14 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-core/tests/player_list.rs",224] | fixed | f4eb3ab7f0b8b5b43f3752957e0f31b58fd413b5 | 3 |  |  | The scenario 'A world with no list' asks for an error that names the world. The only test matches the variant NoPlayerList(_) and never reads the world or the text of the error, so an error text that drops the world passes. |
| R-15 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The client can ask for the list again"] | fixed | f4eb3ab7f0b8b5b43f3752957e0f31b58fd413b5 | 3 |  |  | the requirement 'The client can ask for the list again' is PARTIAL: The code holds: send_list refuses a world with no names.who with NoPlayerList, whose text names the world, and the client shows the error of the call. But the only test of the scenario 'A world with no list' asserts the variant NoPlayerList(_), not that the error names the world, so it passes with an error text that leaves the world out (ver-1). |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/src/server.rs | e60aa61231c8627eaa7a4dd3e46742ac0566d42a |
| crates/mu-cli/src/world.rs | 09c95dcac52436c7712268936e6ff489d6589401 |
| crates/mu-cli/tests/support/mod.rs | 6c81fad9b1c93b0ad2e1fd0fefcc7212d7aec68a |
| crates/mu-cli/tests/world_config.rs | 86af434f35e2e59f0fceeb07414b943586c5e9f6 |
| crates/mu-client/src/lib.rs | e79591a4aa9bb8bfcd6f47d529da2a6ce3a0c6a0 |
| crates/mu-config/src/entries.rs | c91eb0d8f86c4320e5251df88d6692912d2b6004 |
| crates/mu-config/src/layout/step.rs | c4cfc735f1cc161433ab21c0c3fd350d1183ec87 |
| crates/mu-config/src/stream.rs | 6826f82636db9cf89625939061bdda688bbccbc1 |
| crates/mu-config/tests/stream.rs | 90143cbf87302d01b62e480356b86785c7eebaa3 |
| crates/mu-core/src/command.rs | 6eff9b55488eaf185e2874f15f0f11da2925cd07 |
| crates/mu-core/src/error.rs | 8c1ff533d213f86df95eba06e06699e5bdcaaa2a |
| crates/mu-core/src/journal/file.rs | 27f8eb153af42a1837f1e402d08e87f1cdbc1a26 |
| crates/mu-core/src/lib.rs | 543162a166cf6fc6a5633236acdd0e82aa5de4ce |
| crates/mu-core/src/player_names.rs | caf267220e0cf9172313503b3d230f5100f2f265 |
| crates/mu-core/src/portal.rs | 05bad107e3078ca127358ab8ab1c96eb99eb9a11 |
| crates/mu-core/src/rules.rs | 8ea3658e14f5642dfb9f3a69c206d7e2e1f16cb6 |
| crates/mu-core/src/session.rs | ded3c88180f0ca62cdb3fe5e935efa3e03315ec8 |
| crates/mu-core/src/who.rs | ff8da66c3f76476e4cbf8d04a184a6d67b42820a |
| crates/mu-core/src/world/builtin.rs | 88894b478fc3ec6190cc3c6ded08c70781a9e408 |
| crates/mu-core/src/world/check.rs | 4b3e7f9ef298309e9c7b5cd73cf225e6bb4714ad |
| crates/mu-core/src/world/layer.rs | c7eccee084e4cb79574c825c313172838e24d990 |
| crates/mu-core/src/world/mod.rs | 1ee0f8e35ed5e2da801eaada7f19d22d69923f5f |
| crates/mu-core/src/world/names.rs | 00a4e9bd99ff8d1df8264243dda96e6af411b3cf |
| crates/mu-core/src/world/resolve.rs | 2e439c1be02b90be8e3c7a279910abedbc875779 |
| crates/mu-core/src/world/types/aresmush.toml | 3fccf3d861d5402251f775bc41bf68e6d85b8573 |
| crates/mu-core/src/world/types/evennia.toml | 0418f94518052a27b57eee65af5c518531050e4b |
| crates/mu-core/src/world/types/pennmush.toml | d17ff114ac3740fa9852d60a8d2ef1efbb4a3f0f |
| crates/mu-core/src/world/types/rhostmush.toml | 56179f25e25cdb0c92c537325839421ee24fa4d8 |
| crates/mu-core/src/world/types/tinymux.toml | def6534d8b14ccdfc03a39eff8399c4bf1778cd6 |
| crates/mu-core/tests/player_list.rs | f091c1579886d4e8699e78c06069342980db0134 |
| crates/mu-core/tests/scripts.rs | 0618f93c46c3d7da9b35b1fdb1769bf1070f3cde |
| crates/mu-proto/proto/mu/v1/portal.proto | 3dc29615efc83fb89f786a78ad4a0ca30c188ca6 |
| crates/mu-server/src/convert.rs | 0b460737946ec59f464a01611fb0edfb45941679 |
| crates/mu-server/src/service.rs | 84479dcb41c12367bbb4176f1a2c095a7148575e |
| crates/mu-tui/src/names.rs | 87920632726e3bc74312eef2f6da1ee140cace6d |
| crates/mu-tui/src/registry.rs | 04589d6840bb3bcb9850d24c81758dd144640588 |
| crates/mu-tui/src/run.rs | fe10415899ee70769477129edacc52267df71086 |
| crates/mu-tui/src/update.rs | 8b3462dd524e36e411e6110c637b9fdf3fd35ea0 |
| crates/mu-tui/tests/app.rs | 84eb79db5c7030ba2cf796d0748c2deeac0f3d53 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | dcd749fd4191589909740ae2319e7d1f830df2f7 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | b6f8e81781e738b5903756e3898f47f89b3a54d6 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_palette.snap | 41e136acb6a808b8517db2a1dc857a645ed2c413 |
| docs/src/content/docs/guides/configuration.md | 1f3f4527845c4cf73c422c3f097b4307f3d28c47 |
| openspec/changes/who-player-names/.openspec.yaml | 38b5d3363e10c61ef6c27e5b1ce6eb1b2edfc6af |
| openspec/changes/who-player-names/clarify.md | 3c5999e20a2b2a6601e76f7995ffaf5e3604915c |
| openspec/changes/who-player-names/design.md | 647c916edc1d75e4349f53fbe8d809e8a595b696 |
| openspec/changes/who-player-names/proposal.md | 69ab58cc607174ff260ddb9e10381a5188f66016 |
| openspec/changes/who-player-names/specs/line-rules/spec.md | d476275f89bdfd9a46c8bb87803a42af8edbd900 |
| openspec/changes/who-player-names/specs/player-names/spec.md | 70e67af95cb27ac80d5d0e8c2306877576115a4c |
| openspec/changes/who-player-names/tasks.md | sha256:2942b28c9d5569300a1215dbdc9d63a12fbf6ffd0217d06c3d6c73d7a29a5f9f |
| openspec/review.json | absent |

## Plan review (2026-12-13)

Verdict approve at head 9eae94a059107ac08f3baf7ac7ecc3fad35c04e0.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
