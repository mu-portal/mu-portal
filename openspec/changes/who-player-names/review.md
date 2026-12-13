---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-13T19:43:36+00:00
head: 59b33506239b4df640592b14c92a6f79508fdcd8
round: 5
next_id: 56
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
| R-16 | verify | blocker | in-change | The names.who.row case of plugin_cannot_set_the_list_of_players sets row = "x", which has no group 1. check_fields runs before the trust check, and its name_pattern check refuses "x" with an error that already names plugin colors and names.who.row. So the test still passes when names.who.row is removed from owner_field. | crates/mu-core/tests/world_config.rs:318 — "let text = \|\| Some("x".to_owned());" | Give the row case a valid pattern with a group 1, such as '^(\\S+) ', so only the trust check in owner_field can refuse it. A stronger fix also asserts the trust message in plugin_cannot_set. |  | severity? should-fix 0.77 | false-test |
| R-54 | verify | blocker | in-change | the requirement 'A script error names its kind' is PARTIAL: The code holds: a hidden list that is cut records mu.script.errors with the kind list-cut. But the scenario 'A list with no last line names its kind' has no test that fails when the kind is wrong. Its only test asserts the event text, not the metric attribute (ver-1). | review > requirement — "A script error names its kind" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-55 | verify | blocker | in-change | the requirement 'A shared plugin layer cannot set the connection' is PARTIAL: The code holds. owner_field lists all 16 fields of the SHALL sentence, and check_layer returns an error that names plugin colors and the field. But in the scenario 'A plugin sets a field of the list of players', the only test of names.who.row uses row = "x". The older group 1 check also refuses that value and gives an error with the same words, so the test does not fail when names.who.row is removed from owner_field (ver-1). | review > requirement — "A shared plugin layer cannot set the connection" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-17 | verify | should-fix | in-change | The scenario 'A list with no last line names its kind' asks for 1 in mu.script.errors with mu.script.error.kind equal to list-cut. The only test of it asserts one ScriptError event whose text contains names.who.last, and reads no metric, so a wrong kind passes. For example, ErrorKind::ListCut named "bad-name" in rules.rs keeps every test green. No test in the crates' tests directories names list-cut. | crates/mu-core/tests/player_list.rs:331 — "errors.len() == 1 && errors[0].contains("names.who.last")," | Add a test to crates/mu-cli/tests/telemetry_engine.rs like rule_error_names_its_kind. Under a Memory subscriber, start a hidden list with a first line, wait past 10 seconds, then send the next line. Assert that memory.value("mu.script.errors", [mu.world, ("mu.script.error.kind", "list-cut")]) is Some(1). |  |  | false-test |
| R-18 | verify | should-fix | in-change | owner_field now also returns the five names.who fields, but the message of the refusal was not changed. A plugin that sets names.who.auto gets an error that says it cannot set the connection, the login or the anti-idle line. That message does not describe the field it names. | crates/mu-core/src/world/check.rs:53 — ""a shared plugin cannot set the connection, the login or the anti-idle line"," | Add the list of players to the message at check.rs:53, for example 'the login, the anti-idle line or the list of players'. |  |  | wrong-behaviour |
| R-19 | verify | should-fix | in-change | covered row 'A rule names an internal stream' has no verification run | review > not-run — "A rule names an internal stream" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-20 | verify | should-fix | in-change | covered row 'A hook or a capture names an internal stream' has no verification run | review > not-run — "A hook or a capture names an internal stream" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-21 | verify | should-fix | in-change | covered row 'A hidden reply after a restart' has no verification run | review > not-run — "A hidden reply after a restart" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-22 | verify | should-fix | in-change | covered row 'A wildcard does not match' has no verification run | review > not-run — "A wildcard does not match" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-23 | verify | should-fix | in-change | covered row 'The exact name shows the stream' has no verification run | review > not-run — "The exact name shows the stream" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-24 | verify | should-fix | in-change | covered row 'A part of the table' has no verification run | review > not-run — "A part of the table" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-25 | verify | should-fix | in-change | covered row 'A row with no group' has no verification run | review > not-run — "A row with no group" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-26 | verify | should-fix | in-change | covered row 'A layer changes one field' has no verification run | review > not-run — "A layer changes one field" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-27 | verify | should-fix | in-change | covered row 'A connect with a login' has no verification run | review > not-run — "A connect with a login" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-28 | verify | should-fix | in-change | covered row 'A connect with no login' has no verification run | review > not-run — "A connect with no login" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-29 | verify | should-fix | in-change | covered row 'Turned off' has no verification run | review > not-run — "Turned off" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-30 | verify | should-fix | in-change | covered row 'A hidden reply between other lines' has no verification run | review > not-run — "A hidden reply between other lines" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-31 | verify | should-fix | in-change | covered row 'A rule that matches a row' has no verification run | review > not-run — "A rule that matches a row" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-32 | verify | should-fix | in-change | covered row 'A reply that the user typed' has no verification run | review > not-run — "A reply that the user typed" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-33 | verify | should-fix | in-change | covered row 'No last line' has no verification run | review > not-run — "No last line" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-34 | verify | should-fix | in-change | covered row 'A late reply' has no verification run | review > not-run — "A late reply" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-35 | verify | should-fix | in-change | covered row 'A drop in a reply' has no verification run | review > not-run — "A drop in a reply" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-36 | verify | should-fix | in-change | covered row 'A reply with no last line is named' has no verification run | review > not-run — "A reply with no last line is named" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-37 | verify | should-fix | in-change | covered row 'A pattern stays off' has no verification run | review > not-run — "A pattern stays off" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-38 | verify | should-fix | in-change | covered row 'A request' has no verification run | review > not-run — "A request" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-39 | verify | should-fix | in-change | covered row 'A world with no list' has no verification run | review > not-run — "A world with no list" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-40 | verify | should-fix | in-change | covered row 'A second request' has no verification run | review > not-run — "A second request" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-41 | verify | should-fix | in-change | covered row 'A request after a silent game' has no verification run | review > not-run — "A request after a silent game" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-42 | verify | should-fix | in-change | covered row 'A typed list' has no verification run | review > not-run — "A typed list" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-43 | verify | should-fix | in-change | covered row 'A row outside a list' has no verification run | review > not-run — "A row outside a list" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-44 | verify | should-fix | in-change | covered row 'The order of completion' has no verification run | review > not-run — "The order of completion" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-45 | verify | should-fix | in-change | covered row 'A person before the first page' has no verification run | review > not-run — "A person before the first page" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-46 | verify | should-fix | in-change | covered row 'The stock reply of each type' has no verification run | review > not-run — "The stock reply of each type" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-47 | verify | should-fix | in-change | covered row 'A rule error names its kind' has no verification run | review > not-run — "A rule error names its kind" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-48 | verify | should-fix | in-change | covered row 'A hook that adds a line break' has no verification run | review > not-run — "A hook that adds a line break" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-49 | verify | should-fix | in-change | covered row 'Each kind of a Lua script error' has no verification run | review > not-run — "Each kind of a Lua script error" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-50 | verify | should-fix | in-change | covered row 'A line with too many streams' has no verification run | review > not-run — "A line with too many streams" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-51 | verify | should-fix | in-change | covered row 'A plugin sets a field of the connection' has no verification run | review > not-run — "A plugin sets a field of the connection" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-52 | verify | should-fix | in-change | covered row 'A plugin sets a preference' has no verification run | review > not-run — "A plugin sets a preference" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-53 | verify | should-fix | in-change | covered row 'A plugin sets a field of the anti-idle line' has no verification run | review > not-run — "A plugin sets a field of the anti-idle line" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |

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
| 4 | implementation | retry | 72fc6f2831884da3579c53b86f2f09aebc78bdcb | 19ec3ce89c002fd604a28fc771652faebc2fcad763f6b406b28879bb8433b9ed | 09229db20692 | approve | 0 | 0 | 0 | 2 |  |
| 5 | implementation | pass | 59b33506239b4df640592b14c92a6f79508fdcd8 | 46c16cad1decb99f1f4b4839fd48e63cdbcd5855a5df2a1def86a2581c9e14fe | 0c6ac9b5cb4d | changes-requested | 40 | 0 | 0 | 0 |  |

## Judge

judge: 6 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| An internal stream belongs to mu | MET | crates/mu-config/src/stream.rs:278 — "if name.is_internal() {"; crates/mu-config/src/stream.rs:72 — "if name == PLAYER_NAMES {"; crates/mu-core/src/rules.rs:689 — ".find(\|name\| name.is_internal() \|\| CLIENT_STREAMS.contains(&name.as_str()))"; crates/mu-core/src/rules.rs:133 — "StreamName::new(text)"; crates/mu-core/src/journal/file.rs:300 — ".map(StreamName::stored)"; crates/mu-tui/src/update.rs:2232 — "let unseen = model.focus != Some(index) && !is_anti_idle(event) && !internal;"; crates/mu-tui/src/update.rs:2306 — "missing.retain(\|stream\| keys.is_empty() && !stream.is_internal() && !layout.is_quiet(stream));"; crates/mu-cli/tests/world_config.rs:3443 — "fails_naming(&output, &["games/alpha.toml", "chan", "__player_names"]);"; crates/mu-core/tests/scripts.rs:693 — "refuses_the_stream_of_a_hook(&["pages", "__player_names"], "__player_names").await;"; crates/mu-core/tests/scripts.rs:711 — "(streams(&["main"]), 1)"; crates/mu-core/src/journal/file.rs:1055 — "assert_eq!(journal.read(Seq(1), 10).unwrap().events, [written]);"; crates/mu-config/tests/stream.rs:147 — "assert_eq!(matched, [false, false, false, false, true]);"; crates/mu-tui/tests/app.rs:8254 — ".any(\|row\| row.contains("Ann") \|\| row.contains("no output of the layout")),"; crates/mu-tui/tests/app.rs:8272 — "(hidden.contains("bryn*"), top(&mut app).contains("bryn*"))," |  | 5 |
| A world describes the list of its game | MET | crates/mu-core/src/world/names.rs:57 — "let command = need("names.who.command", command)?;"; crates/mu-core/src/world/names.rs:62 — "row: name_pattern("names.who.row", &need("names.who.row", row)?, true)?,"; crates/mu-core/src/world/names.rs:64 — "auto: auto.unwrap_or(true),"; crates/mu-cli/tests/world_config.rs:3455 — "fails_naming(&output, &["names.who.first"]);"; crates/mu-cli/tests/world_config.rs:3465 — "fails_naming(&output, &["names.who.row"]);"; crates/mu-cli/tests/world_config.rs:3482 — "let lines = ["who.auto = false", "who.command = \\"WHO\\""]" |  | 5 |
| mu asks for the list after a connect | MET | crates/mu-core/src/session.rs:1456 — "if auto && self.settings.login.is_some() {"; crates/mu-core/src/session.rs:1513 — ".record(EventKind::Input, Origin::System, &command, depth)"; crates/mu-core/tests/player_list.rs:102 — "assert_eq!(read(&game), LOGIN_AND_WHO);"; crates/mu-core/tests/player_list.rs:120 — "assert_eq!(sent(&portal), 0);" |  | 5 |
| The reply of a hidden command goes to an internal stream | MET | crates/mu-core/src/session.rs:1611 — "if listed {"; crates/mu-core/src/session.rs:1617 — "Streams::player_names(),"; crates/mu-core/tests/player_list.rs:128 — "streams_of(&portal, &["before", "first", "row Bob", "last", "after"]).await,"; crates/mu-core/tests/player_list.rs:151 — "assert_eq!(streams_of(&portal, &["row Bob"]).await, ["__player_names"]);"; crates/mu-core/tests/player_list.rs:166 — "assert_eq!(streams_of(&portal, &["row Cid"]).await, ["main"]);" |  | 5 |
| A reply has limits | MET | crates/mu-core/src/who.rs:141 — "let ended = last \|\| lines >= MAX_LINES;"; crates/mu-core/src/who.rs:63 — "now.since(self.reader.first_at().unwrap_or(self.sent)) > MAX_TIME"; crates/mu-core/src/session.rs:1487 — ".is_some_and(\|pending\| !pending.expired(now))"; crates/mu-core/tests/player_list.rs:183 — "streams_of(&portal, &["o499", "o500"]).await,"; crates/mu-core/tests/player_list.rs:284 — "assert_eq!((early, sent(&portal)), (vec!["main".to_owned(); 2], 2));"; crates/mu-core/src/who.rs:223 — "assert!(read(&mut reader, "row Bob", MAX_TIME).inside);" |  | 5 |
| A reply with no last line is named | MET | crates/mu-core/src/session.rs:1529 — "if std::mem::replace(&mut live.list_cut_told, true) {"; crates/mu-core/src/session.rs:1580 — "cut = expired.is_some_and(\|pending\| pending.reader.first_at().is_some());"; crates/mu-core/tests/player_list.rs:332 — "errors.len() == 1 && errors[0].contains("names.who.last"),"; crates/mu-core/tests/player_list.rs:350 — "assert_eq!(script_errors(&portal).len(), 1);" |  | 5 |
| A pattern of the list that is off stays off | MET | crates/mu-core/src/session.rs:1435 — "list_guard: MatchGuard::new("pattern"),"; crates/mu-core/src/player_names.rs:112 — "guard.turn_off(subject);"; crates/mu-core/tests/player_list.rs:380 — "assert_eq!(script_errors(&portal).len(), 1);" |  | 5 |
| The client can ask for the list again | MET | crates/mu-core/src/session.rs:1751 — "Command::RefreshPlayerNames { .. } => self.send_list(depth).await,"; crates/mu-core/src/session.rs:1474 — "return Err(PortalError::NoPlayerList(self.world().clone()));"; crates/mu-core/tests/player_list.rs:226 — "Err("alpha/aria has no list of players: set names.who for its game".to_owned()),"; crates/mu-core/tests/player_list.rs:240 — "assert_eq!(sent(&portal), 1);"; crates/mu-core/tests/player_list.rs:251 — "assert_eq!(sent(&portal), 2);"; crates/mu-tui/tests/app.rs:8236 — "support::run_command(&mut app, "/refresh-player-names beta/bryn")," |  | 5 |
| The rows of a list give names | MET | crates/mu-core/src/player_names.rs:216 — "let listed = patterns.list.as_mut().and_then(\|list\| {"; crates/mu-server/src/convert.rs:105 — "listed_names: texts(&found.listed),"; crates/mu-cli/src/world.rs:469 — ".or_else(\|\| found.listed.first())"; crates/mu-cli/tests/world_config.rs:3524 — "["", "Wizard", "Ana Maria", "A_very_long_name_here", ""]"; crates/mu-cli/tests/world_config.rs:3577 — "assert_eq!(names_of("tinymux", &lines), [""]);" |  | 5 |
| Names of a list rank after met names | MET | crates/mu-tui/src/names.rs:67 — "let first = self.0.iter().position(\|known\| !known.met);"; crates/mu-tui/src/names.rs:60 — "Some(place) if self.0[place].met => {"; crates/mu-tui/src/names.rs:229 — "assert_eq!(list(&known), ["Cid", "Bob", "Ann"]);"; crates/mu-tui/src/names.rs:261 — "(MOST_NAMES, Some("New"))"; crates/mu-tui/tests/app.rs:8298 — "screen.iter().any(\|row\| row.contains("page Bob"))," |  | 5 |
| The built-in types describe their lists | MET | crates/mu-core/src/world/types/tinymux.toml:26 — "row = '''^(\\S(?:.*?\\S)??) +(?:\\d{1,2}:\\d{2}\|\\d+d \\d{2}:\\d{2}\|\\d+d \\d{2}h\|\\d+w \\d\|\\?\\?\\?) +\\d+[smhdwMy](?:  .*)?$'''"; crates/mu-core/src/world/types/evennia.toml:21 — "first = '^Accounts:$'"; crates/mu-cli/tests/world_config.rs:3540 — "["", "Wizard", "Ana Maria", "Abcdefghijklmn", "Jo Bag", ""]"; crates/mu-cli/tests/world_config.rs:3570 — "["", "Cate", "Harvey", "Bob", ""]"; crates/mu-cli/tests/world_config.rs:3594 — "["", "", "", "", "Griatch", "Ana Maria", "", ""]" |  | 5 |
| A script error names its kind | PARTIAL | crates/mu-core/src/rules.rs:354 — "Self::ListCut => "list-cut","; crates/mu-core/src/session.rs:1534 — "kind: ErrorKind::ListCut,"; crates/mu-core/src/session.rs:1585 — "errors.extend(self.list_cut());"; crates/mu-core/tests/player_list.rs:331 — "errors.len() == 1 && errors[0].contains("names.who.last"),"; crates/mu-cli/tests/telemetry_engine.rs:596 — ""bad-name"," | The code holds: a hidden list that is cut records mu.script.errors with the kind list-cut. But the scenario 'A list with no last line names its kind' has no test that fails when the kind is wrong. Its only test asserts the event text, not the metric attribute (ver-1). | 5 |
| A shared plugin layer cannot set the connection | PARTIAL | crates/mu-core/src/world/check.rs:47 — "if layer.trust == Trust::SharedPlugin"; crates/mu-core/src/world/check.rs:86 — "("names.who.auto", who.auto.is_some()),"; crates/mu-core/tests/world_config.rs:193 — "error.contains("colors") && error.contains(field),"; crates/mu-core/tests/world_config.rs:356 — "plugin_cannot_set(field, who(fields));" | The code holds. owner_field lists all 16 fields of the SHALL sentence, and check_layer returns an error that names plugin colors and the field. But in the scenario 'A plugin sets a field of the list of players', the only test of names.who.row uses row = "x". The older group 1 check also refuses that value and gives an error with the same words, so the test does not fail when names.who.row is removed from owner_field (ver-1). | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A rule names an internal stream | crates/mu-cli/tests/world_config.rs: a_rule_cannot_name_an_internal_stream | covered | not-run | 5 |
| A hook or a capture names an internal stream | crates/mu-core/tests/scripts.rs: a_hook_cannot_name_an_internal_stream; a_capture_cannot_name_an_internal_stream | covered | not-run | 5 |
| A hidden reply after a restart | crates/mu-core/src/journal/file.rs: an_internal_stream_outlives_a_reopen; crates/mu-config/tests/stream.rs: streams_from_the_wire_with_the_internal_stream | covered | not-run | 5 |
| A wildcard does not match | crates/mu-config/tests/stream.rs: only_its_exact_name_matches_an_internal_stream; crates/mu-tui/tests/app.rs: a_hidden_line_gives_no_missing_output_notice; a_hidden_line_does_not_mark_its_world | covered | not-run | 5 |
| The exact name shows the stream | crates/mu-config/tests/stream.rs: only_its_exact_name_matches_an_internal_stream | covered | not-run | 5 |
| A part of the table | crates/mu-cli/tests/world_config.rs: a_part_of_the_list_is_refused | covered | not-run | 5 |
| A row with no group | crates/mu-cli/tests/world_config.rs: a_row_with_no_group_is_refused | covered | not-run | 5 |
| A layer changes one field | crates/mu-cli/tests/world_config.rs: a_layer_changes_one_field_of_the_list | covered | not-run | 5 |
| A connect with a login | crates/mu-core/tests/player_list.rs: a_connect_with_a_login_sends_the_command_after_it | covered | not-run | 5 |
| A connect with no login | crates/mu-core/tests/player_list.rs: a_connect_with_no_login_sends_no_command | covered | not-run | 5 |
| Turned off | crates/mu-core/tests/player_list.rs: a_list_with_auto_off_sends_no_command_on_connect | covered | not-run | 5 |
| A hidden reply between other lines | crates/mu-core/tests/player_list.rs: a_hidden_reply_goes_to_its_stream | covered | not-run | 5 |
| A rule that matches a row | crates/mu-core/tests/player_list.rs: a_rule_does_not_run_on_a_hidden_reply | covered | not-run | 5 |
| A reply that the user typed | crates/mu-core/tests/player_list.rs: a_typed_reply_after_the_hidden_one_shows | covered | not-run | 5 |
| No last line | crates/mu-core/tests/player_list.rs: a_reply_with_no_last_line_holds_500_lines | covered | not-run | 5 |
| A late reply | crates/mu-core/tests/player_list.rs: a_late_reply_shows | covered | not-run | 5 |
| A drop in a reply | crates/mu-core/tests/player_list.rs: a_drop_in_a_reply_ends_the_wait | covered | not-run | 5 |
| A reply with no last line is named | crates/mu-core/tests/player_list.rs: a_reply_that_runs_out_of_time_is_named_once | covered | not-run | 5 |
| A pattern stays off | crates/mu-core/tests/player_list.rs: a_pattern_that_is_off_stays_off_for_the_next_request | covered | not-run | 5 |
| A request | crates/mu-core/tests/player_list.rs: a_request_hides_its_reply; crates/mu-tui/tests/app.rs: refresh_player_names_asks_for_the_world_in_focus | covered | not-run | 5 |
| A world with no list | crates/mu-core/tests/player_list.rs: a_request_of_a_world_with_no_list_is_refused | covered | not-run | 5 |
| A second request | crates/mu-core/tests/player_list.rs: a_request_while_a_reply_is_pending_sends_nothing | covered | not-run | 5 |
| A request after a silent game | crates/mu-core/tests/player_list.rs: a_request_after_a_silent_game_sends_the_command_again | covered | not-run | 5 |
| A typed list | crates/mu-cli/tests/world_config.rs: the_stock_list_of_tinymux | covered | not-run | 5 |
| A row outside a list | crates/mu-cli/tests/world_config.rs: a_row_outside_a_list_gives_no_name | covered | not-run | 5 |
| The order of completion | crates/mu-tui/src/names.rs: a_met_name_ranks_before_a_later_list | covered | not-run | 5 |
| A person before the first page | crates/mu-tui/tests/app.rs: a_person_before_the_first_page | covered | not-run | 5 |
| The stock reply of each type | crates/mu-cli/tests/world_config.rs: the_stock_list_of_tinymux, the_stock_list_of_rhostmush, the_stock_list_of_pennmush, the_stock_list_of_aresmush, the_stock_list_of_evennia | covered | not-run | 5 |
| A rule error names its kind | crates/mu-cli/tests/telemetry_engine.rs: rule_error_names_its_kind | covered | not-run | 5 |
| A hook that adds a line break | crates/mu-cli/tests/telemetry_engine.rs: hook_line_break_names_its_kind | covered | not-run | 5 |
| Each kind of a Lua script error | crates/mu-cli/tests/telemetry_engine.rs: each_kind_of_a_lua_script_error | covered | not-run | 5 |
| A line with too many streams | crates/mu-cli/tests/telemetry_engine.rs: too_many_streams_names_its_kind | covered | not-run | 5 |
| A list with no last line names its kind | crates/mu-core/tests/player_list.rs: a_reply_that_runs_out_of_time_is_named_once | partial | not-run | 5 |
| A plugin sets a field of the connection | crates/mu-core/tests/world_config.rs: plugin_cannot_set_the_connection | covered | not-run | 5 |
| A plugin sets a preference | crates/mu-core/tests/world_config.rs: plugin_can_set_a_preference | covered | not-run | 5 |
| A plugin sets a field of the anti-idle line | crates/mu-core/tests/world_config.rs: plugin_cannot_set_the_anti_idle_line | covered | not-run | 5 |
| A plugin sets a field of the list of players | crates/mu-core/tests/world_config.rs: plugin_cannot_set_the_list_of_players | partial | not-run | 5 |

### Not run

- A rule names an internal stream: no verification run names this row
- A hook or a capture names an internal stream: no verification run names a_hook_cannot_name_an_internal_stream
- A hidden reply after a restart: no verification run names an_internal_stream_outlives_a_reopen
- A wildcard does not match: The glob part is a unit test of Pattern::matches, which Layout::showing calls through Selection::shows; the notice and the mark are client tests with the default layout, the mark test with a control line of main.
- The exact name shows the stream: The test parses __player_names with Pattern::new, which the layout parser calls, and asserts that Pattern::matches is true on the internal stream; Model::route reaches it through Layout::showing.
- A part of the table: no verification run names this row
- A row with no group: no verification run names this row
- A layer changes one field: no verification run names this row
- A connect with a login: no verification run names this row
- A connect with no login: no verification run names this row
- Turned off: no verification run names this row
- A hidden reply between other lines: no verification run names this row
- A rule that matches a row: no verification run names this row
- A reply that the user typed: no verification run names this row
- No last line: no verification run names this row
- A late reply: no verification run names this row
- A drop in a reply: no verification run names this row
- A reply with no last line is named: no verification run names this row
- A pattern stays off: no verification run names this row
- A request: no verification run names a_request_hides_its_reply
- A world with no list: The test asserts the full error text with the world alpha/aria and an empty game read; the client shows that text through the existing control-error path of run.rs.
- A second request: no verification run names this row
- A request after a silent game: no verification run names this row
- A typed list: no verification run names this row
- A row outside a list: no verification run names this row
- The order of completion: The unit test asserts the order of KnownNames::starting_with, which completion.rs reads in order to build the rows.
- A person before the first page: no verification run names this row
- The stock reply of each type: no verification run names the_stock_list_of_tinymux
- A rule error names its kind: no verification run names this row
- A hook that adds a line break: no verification run names this row
- Each kind of a Lua script error: no verification run names this row
- A line with too many streams: no verification run names this row
- A list with no last line names its kind: The test runs the WHEN step and asserts one ScriptError event naming names.who.last. It does not assert mu.script.errors with the kind list-cut (ver-1).
- A plugin sets a field of the connection: no verification run names this row
- A plugin sets a preference: no verification run names this row
- A plugin sets a field of the anti-idle line: no verification run names this row
- A plugin sets a field of the list of players: The command, first, last and auto cases fail without their owner_field entries, because tinymux sets a full names.who and the merge would succeed. The row case is masked by the group 1 check (ver-1).

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test world_config --locked`
- exit 0: `cargo nextest run -p mu-config -p mu-core -p mu-cli --locked`
- exit 0: `cargo nextest run -p mu-core --lib --locked`
- exit 0: `cargo nextest run -p mu-core --test player_list --locked`
- exit 0: `cargo nextest run -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked`
- exit 0: `mise run check`

## Dropped

None.

## Lens notes

- verify: No client test runs a layout with `showing *` or `showing __player_names` end to end; the glob behaviour is pinned by the unit test of Pattern::matches, which is the one function that Layout::showing and Layout::is_quiet call, so the grade stays MET.
- verify: The notice test of a_hidden_line_gives_no_missing_output_notice has no positive control in app.rs that the missing-output warning renders with the text `no output of the layout`; the warning goes to the main pane of the world in focus, so removing the is_internal drop at update.rs:2306 would show it, and no finding is raised.
- verify: Waits: scripts.rs tests wait with game_line for the line event and then count ScriptError events; Session::on_bytes records each route error before it records the line (session.rs:1635-1646), so the error is in the journal when the line is seen.
- verify: The SHALL sentence of 'The reply of a hidden command goes to an internal stream' says no line hook runs on a hidden reply; session.rs 1611-1620 skips run_game_hooks with a continue, but no test runs a game hook on a hidden reply. No scenario names hooks, so the grade stays MET.
- verify: The stock-reply fixtures of the five types were not checked against the WHO format strings of each server source; D7 says they come from those strings, and this review had no access to the server sources.
- verify: Waits in player_list.rs: each refresh is awaited through the session queue, and send_list sets the pending reader before the session reads more bytes on the same task, so no test races the session. a_drop_in_a_reply_ends_the_wait has no login, so the second connection is Live before its first byte.
- verify: The code meets every part of the SHALL sentence. A cut list (session.rs list_line and send_list) builds RuleError with ErrorKind::ListCut. script_error then records monotonic_counter.mu.script.errors with mu.script.error.kind = ErrorKind::ListCut.name(), which is list-cut.
- verify: The four older kinds of rule, line-break and Lua errors are unchanged by the diff. Tests in crates/mu-cli/tests/telemetry_engine.rs still assert them through the metric. The run of -p mu-config -p mu-core -p mu-cli passed with exit code 0.
- verify: The error is recorded once per connection (list_cut_told). The requirement 'A reply with no last line is named' of player-names asks for that, and it does not conflict with this requirement.
- verify: The scenario 'A plugin sets a field of the list of players' says the server resolves the worlds. The test calls mu_core::world::resolve directly, which runs check_layer on every layer before the merge. I did not trace the server's own load path to resolve.
- verify: Scenarios 1 to 3 of this MODIFIED requirement are unchanged, and their tests are not in the diff. I read their cases (world_config.rs:198-306): each value passes check_fields, so only owner_field refuses it.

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
| R-14 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-core/tests/player_list.rs",224] | resolved | resolved in round 4 from fixed f4eb3ab7f0b8b5b43f3752957e0f31b58fd413b5 | 3 |  |  | The scenario 'A world with no list' asks for an error that names the world. The only test matches the variant NoPlayerList(_) and never reads the world or the text of the error, so an error text that drops the world passes. |
| R-15 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The client can ask for the list again"] | resolved | resolved in round 4 from fixed f4eb3ab7f0b8b5b43f3752957e0f31b58fd413b5 | 3 |  |  | the requirement 'The client can ask for the list again' is PARTIAL: The code holds: send_list refuses a world with no names.who with NoPlayerList, whose text names the world, and the client shows the error of the call. But the only test of the scenario 'A world with no list' asserts the variant NoPlayerList(_), not that the error names the world, so it passes with an error text that leaves the world out (ver-1). |
| R-16 | 5 | 5 | blocker | in-change | false-test | ["path","crates/mu-core/tests/world_config.rs",318] | fixed | 80965d0d9a54f829243af34fbcc0ff96ea52ecfa | 5 |  | severity? should-fix 0.77 | The names.who.row case of plugin_cannot_set_the_list_of_players sets row = "x", which has no group 1. check_fields runs before the trust check, and its name_pattern check refuses "x" with an error that already names plugin colors and names.who.row. So the test still passes when names.who.row is removed from owner_field. |
| R-17 | 5 | 5 | should-fix | in-change | false-test | ["path","crates/mu-core/tests/player_list.rs",331] | fixed | 80965d0d9a54f829243af34fbcc0ff96ea52ecfa | 5 |  |  | The scenario 'A list with no last line names its kind' asks for 1 in mu.script.errors with mu.script.error.kind equal to list-cut. The only test of it asserts one ScriptError event whose text contains names.who.last, and reads no metric, so a wrong kind passes. For example, ErrorKind::ListCut named "bad-name" in rules.rs keeps every test green. No test in the crates' tests directories names list-cut. |
| R-18 | 5 | 5 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-core/src/world/check.rs",53] | fixed | 80965d0d9a54f829243af34fbcc0ff96ea52ecfa | 5 |  |  | owner_field now also returns the five names.who fields, but the message of the refusal was not changed. A plugin that sets names.who.auto gets an error that says it cannot set the connection, the login or the anti-idle line. That message does not describe the field it names. |
| R-19 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A rule names an internal stream"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A rule names an internal stream' has no verification run |
| R-20 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A hook or a capture names an internal stream"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A hook or a capture names an internal stream' has no verification run |
| R-21 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A hidden reply after a restart"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A hidden reply after a restart' has no verification run |
| R-22 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A wildcard does not match"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A wildcard does not match' has no verification run |
| R-23 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The exact name shows the stream"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'The exact name shows the stream' has no verification run |
| R-24 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A part of the table"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A part of the table' has no verification run |
| R-25 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A row with no group"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A row with no group' has no verification run |
| R-26 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A layer changes one field"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A layer changes one field' has no verification run |
| R-27 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A connect with a login"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A connect with a login' has no verification run |
| R-28 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A connect with no login"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A connect with no login' has no verification run |
| R-29 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Turned off"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'Turned off' has no verification run |
| R-30 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A hidden reply between other lines"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A hidden reply between other lines' has no verification run |
| R-31 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A rule that matches a row"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A rule that matches a row' has no verification run |
| R-32 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A reply that the user typed"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A reply that the user typed' has no verification run |
| R-33 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"No last line"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'No last line' has no verification run |
| R-34 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A late reply"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A late reply' has no verification run |
| R-35 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A drop in a reply"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A drop in a reply' has no verification run |
| R-36 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A reply with no last line is named"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A reply with no last line is named' has no verification run |
| R-37 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A pattern stays off"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A pattern stays off' has no verification run |
| R-38 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A request"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A request' has no verification run |
| R-39 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A world with no list"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A world with no list' has no verification run |
| R-40 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A second request"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A second request' has no verification run |
| R-41 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A request after a silent game"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A request after a silent game' has no verification run |
| R-42 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A typed list"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A typed list' has no verification run |
| R-43 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A row outside a list"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A row outside a list' has no verification run |
| R-44 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The order of completion"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'The order of completion' has no verification run |
| R-45 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A person before the first page"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A person before the first page' has no verification run |
| R-46 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The stock reply of each type"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'The stock reply of each type' has no verification run |
| R-47 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A rule error names its kind"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A rule error names its kind' has no verification run |
| R-48 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A hook that adds a line break"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A hook that adds a line break' has no verification run |
| R-49 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Each kind of a Lua script error"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'Each kind of a Lua script error' has no verification run |
| R-50 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A line with too many streams"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A line with too many streams' has no verification run |
| R-51 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A plugin sets a field of the connection"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A plugin sets a field of the connection' has no verification run |
| R-52 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A plugin sets a preference"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A plugin sets a preference' has no verification run |
| R-53 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A plugin sets a field of the anti-idle line"] | refuted | Each covering test exists and now has a passing run in the round 6 verification runs. Round 5 recorded no run for it because the controller's run script crashed. |  |  |  | covered row 'A plugin sets a field of the anti-idle line' has no verification run |
| R-54 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A script error names its kind"] | fixed | 80965d0d9a54f829243af34fbcc0ff96ea52ecfa | 5 |  |  | the requirement 'A script error names its kind' is PARTIAL: The code holds: a hidden list that is cut records mu.script.errors with the kind list-cut. But the scenario 'A list with no last line names its kind' has no test that fails when the kind is wrong. Its only test asserts the event text, not the metric attribute (ver-1). |
| R-55 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A shared plugin layer cannot set the connection"] | fixed | 80965d0d9a54f829243af34fbcc0ff96ea52ecfa | 5 |  |  | the requirement 'A shared plugin layer cannot set the connection' is PARTIAL: The code holds. owner_field lists all 16 fields of the SHALL sentence, and check_layer returns an error that names plugin colors and the field. But in the scenario 'A plugin sets a field of the list of players', the only test of names.who.row uses row = "x". The older group 1 check also refuses that value and gives an error with the same words, so the test does not fail when names.who.row is removed from owner_field (ver-1). |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/src/server.rs | e60aa61231c8627eaa7a4dd3e46742ac0566d42a |
| crates/mu-cli/src/world.rs | f415024572077664aba4788b23b7b882cf10c72e |
| crates/mu-cli/tests/support/mod.rs | 6c81fad9b1c93b0ad2e1fd0fefcc7212d7aec68a |
| crates/mu-cli/tests/world_config.rs | d4afdc99991dd2770be2cc3c67d10ce8b5521fe4 |
| crates/mu-client/src/lib.rs | e79591a4aa9bb8bfcd6f47d529da2a6ce3a0c6a0 |
| crates/mu-config/src/entries.rs | c91eb0d8f86c4320e5251df88d6692912d2b6004 |
| crates/mu-config/src/layout/step.rs | 5497b9d2fa8427eeaf85d570c256e2a71ee9567e |
| crates/mu-config/src/stream.rs | 247792072ce5d4d09481a880332b0a0be2a5ccee |
| crates/mu-config/tests/stream.rs | 90143cbf87302d01b62e480356b86785c7eebaa3 |
| crates/mu-core/src/command.rs | 6eff9b55488eaf185e2874f15f0f11da2925cd07 |
| crates/mu-core/src/error.rs | 85ae1d2d05ebdbd25430fd8702ee16acdca4393d |
| crates/mu-core/src/journal/file.rs | 27f8eb153af42a1837f1e402d08e87f1cdbc1a26 |
| crates/mu-core/src/lib.rs | 543162a166cf6fc6a5633236acdd0e82aa5de4ce |
| crates/mu-core/src/player_names.rs | aeb59e350d584e8244077d6f982a1beb0093cdcb |
| crates/mu-core/src/portal.rs | 52b20089599a33657fb026cfbc4108e450ef170b |
| crates/mu-core/src/rules.rs | 0a73a57aee70863ffd06f6520955c475909cd87d |
| crates/mu-core/src/session.rs | 74fddc5200cd36bfcdf23a45d89429d7faf678a9 |
| crates/mu-core/src/who.rs | 024035aaf7d75a188c9a90457b4f38cc37ef4dd9 |
| crates/mu-core/src/world/builtin.rs | 88894b478fc3ec6190cc3c6ded08c70781a9e408 |
| crates/mu-core/src/world/check.rs | 8cfb662c30e3dbe18964c179a60a5a1ec8c084bb |
| crates/mu-core/src/world/layer.rs | db7e6927d47bfa3231573448004730619480363d |
| crates/mu-core/src/world/mod.rs | 1ee0f8e35ed5e2da801eaada7f19d22d69923f5f |
| crates/mu-core/src/world/names.rs | cd2b10514e407bffc95e779c2f62e7ed0c434f83 |
| crates/mu-core/src/world/resolve.rs | 2e439c1be02b90be8e3c7a279910abedbc875779 |
| crates/mu-core/src/world/types/aresmush.toml | 3fccf3d861d5402251f775bc41bf68e6d85b8573 |
| crates/mu-core/src/world/types/evennia.toml | 0418f94518052a27b57eee65af5c518531050e4b |
| crates/mu-core/src/world/types/pennmush.toml | d17ff114ac3740fa9852d60a8d2ef1efbb4a3f0f |
| crates/mu-core/src/world/types/rhostmush.toml | c0f11a3213c8f5f5b8bd63c783b6d434d3ecc843 |
| crates/mu-core/src/world/types/tinymux.toml | def6534d8b14ccdfc03a39eff8399c4bf1778cd6 |
| crates/mu-core/tests/player_list.rs | 13e5ffacd6d37e7661e66e019006496450c97067 |
| crates/mu-core/tests/scripts.rs | 0618f93c46c3d7da9b35b1fdb1769bf1070f3cde |
| crates/mu-core/tests/world_config.rs | 2fed9d05b5d3df156b543de5b5565353e9b1d4ae |
| crates/mu-proto/proto/mu/v1/portal.proto | 3dc29615efc83fb89f786a78ad4a0ca30c188ca6 |
| crates/mu-server/src/convert.rs | 27a3021e6bf5b09abe5c40db107cb5300b347ea2 |
| crates/mu-server/src/service.rs | 84479dcb41c12367bbb4176f1a2c095a7148575e |
| crates/mu-tui/src/names.rs | 87920632726e3bc74312eef2f6da1ee140cace6d |
| crates/mu-tui/src/registry.rs | 04589d6840bb3bcb9850d24c81758dd144640588 |
| crates/mu-tui/src/run.rs | fe10415899ee70769477129edacc52267df71086 |
| crates/mu-tui/src/update.rs | 323d177847e75792d33f93615ded53c1d3f51d05 |
| crates/mu-tui/tests/app.rs | 84eb79db5c7030ba2cf796d0748c2deeac0f3d53 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | dcd749fd4191589909740ae2319e7d1f830df2f7 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | b6f8e81781e738b5903756e3898f47f89b3a54d6 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_palette.snap | 41e136acb6a808b8517db2a1dc857a645ed2c413 |
| docs/src/content/docs/decisions/telemetry.md | ee6a8ebe9c5761797590dbbfa2158415c7167c4b |
| docs/src/content/docs/guides/client.md | 12539994bcbe56ce268b8f75dd163b5fc30c96ac |
| docs/src/content/docs/guides/configuration.md | 98084861b670f9e58db929e48bdf638789016a34 |
| openspec/changes/who-player-names/.openspec.yaml | 38b5d3363e10c61ef6c27e5b1ce6eb1b2edfc6af |
| openspec/changes/who-player-names/clarify.md | 3c5999e20a2b2a6601e76f7995ffaf5e3604915c |
| openspec/changes/who-player-names/design.md | 94deacda9cf4667f3a9c2211b80ac62ae975771c |
| openspec/changes/who-player-names/proposal.md | 69ab58cc607174ff260ddb9e10381a5188f66016 |
| openspec/changes/who-player-names/specs/line-rules/spec.md | d476275f89bdfd9a46c8bb87803a42af8edbd900 |
| openspec/changes/who-player-names/specs/player-names/spec.md | 860e9117fdf58ebf7317a57df190b8e261a087d7 |
| openspec/changes/who-player-names/specs/telemetry/spec.md | 23db668241b73a7d659c2645321e0a5d31231b93 |
| openspec/changes/who-player-names/specs/world-config/spec.md | 9b78e9a9e32d602367b76267583a59a86c1456df |
| openspec/changes/who-player-names/tasks.md | sha256:838198ab6f54eba33a1ad958aa6dcb5d231290fd75277410c9211e1264470215 |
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
