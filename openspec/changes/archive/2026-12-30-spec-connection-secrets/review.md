---
verdict: approve
phase: implementation
reviewed_at: 2026-12-30T14:35:11+00:00
head: 1a6ae479ec073163d010db61ab5b902bc45ecba2
round: 5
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | e1ecc6b4a8a39ea75e99242cc2febaa581b7b7fa | 1198dfa5ac41829966ef6fd5d467e701dd0736608170901ee2238f637bbcf8cf | deea8c8115f8 | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 516fad0e888f2444866951569da0adb2fd8cc05adb716c1ccf7dc353b5408f7b | 3f3c4129dd33 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | f3d0460c50fcebb3a0771baa3675bf35f6105c2c | 18ad06718b7966e2fb5957a9b15047a5e87c2bd44c6affc6b02285249d8f8ce7 | 3f3c4129dd33 | approve | 0 | 0 | 0 | 12 |  |
| 4 | implementation | pass | d3d07e4f3a5aa339eb55cdf00d2efaeef06f9f13 | 18ad06718b7966e2fb5957a9b15047a5e87c2bd44c6affc6b02285249d8f8ce7 | 3f3c4129dd33 | changes-requested | 2 | 0 | 0 | 0 |  |
| 5 | implementation | pass | 1a6ae479ec073163d010db61ab5b902bc45ecba2 | 2d7c046ff29fb0b4097c909d46ac2b100aafb3f096a821ec8afcaae6670dab68 | 9a61149f8f5a | approve | 0 | 0 | 0 | 2 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A bad name is reported once | MET | crates/mu-core/src/rules.rs:125 — "if CLIENT_STREAMS"; crates/mu-core/src/rules.rs:503 — "let shown = pattern::cut(&name, NAME_MAX);"; crates/mu-core/src/rules.rs:510 — ".report(errors, &rule.name, ErrorKind::BadName, text);"; crates/mu-config/src/pattern.rs:321 — "if self.reported.insert((subject.to_owned(), kind)) {"; crates/mu-core/src/session.rs:1146 — "if !self.settings.rules.same_tables(&new.rules) {"; crates/mu-core/src/session.rs:1687 — "self.route.reset();"; crates/mu-cli/tests/journal.rs:415 — "assert_eq!(errors.len(), 1, "{errors:?}");"; crates/mu-cli/tests/world_config.rs:3211 — "("main\\t[notices] hi\\n".to_owned(), true),"; crates/mu-cli/tests/world_config.rs:3234 — "("main\\t[sent] hi\\nmain\\t[Sent] yo\\n".to_owned(), 1),"; crates/mu-core/src/rules.rs:964 — "let shown = format!("chan-{}…", "é".repeat(29));"; crates/mu-core/src/rules.rs:987 — "assert_eq!((shown(58), shown(59)), (whole.clone(), format!("{whole}…")));"; crates/mu-cli/tests/live_settings.rs:254 — "(bad_names(&session), game.connects())," |  | 5 |
| A pattern of the list that is off stays off | MET | crates/mu-core/src/player_names.rs:170 — "if guard.is_off(subject) {"; crates/mu-core/src/session.rs:2087 — "&mut live.list_guard,"; crates/mu-core/src/session.rs:1154 — "let new_list = self.settings.names.names.who() != list;"; crates/mu-core/src/session.rs:1171 — "live.list_guard = pattern_guard();"; crates/mu-core/src/session.rs:1953 — "list_guard: pattern_guard(),"; crates/mu-core/tests/player_list.rs:386 — "assert_eq!(script_errors(&portal).len(), 1);"; crates/mu-core/tests/player_list.rs:435 — "streams_of(&portal, &["before", "first", "row Bob", "last", "after"]).await," |  | 5 |
| An error of a secret names the reference | MET | crates/mu-server/src/secrets/onepassword.rs:238 — "let line = first_line(&output.stderr, secrets).replace(&reference.to_string(), "…");"; crates/mu-core/src/secret.rs:166 — "#[error("{reference}: {cause}")]"; crates/mu-server/src/secrets.rs:281 — "KeychainError::Missing => SecretError::Missing(reference.clone()),"; crates/mu-server/src/service.rs:2070 — ".map_err(\|error\| ConnectError::failed_precondition(error.to_string()))?;"; crates/mu-cli/tests/secret_verb.rs:298 — "&["could not read secret '…': network is unreachable"],"; crates/mu-cli/tests/secret_verb.rs:302 — "error.matches("op://MUSH/aria/password").count(),"; crates/mu-cli/tests/server.rs:382 — "assert_eq!(error.code_name(), "failed_precondition");"; crates/mu-cli/tests/server.rs:384 — "error.message().contains("keychain:mu/alpha/aria"),"; crates/mu-server/src/secrets/onepassword.rs:387 — "assert_eq!(error.matches(text).count(), 1, "{error}");" |  | 5 |
| The telnet framer asks the game for a new character set | MET | crates/mu-core/src/framer.rs:414 — "if self.asked.is_some() \|\| !self.parser.is_enabled(Side::Local, opt::CHARSET) {"; crates/mu-core/src/framer.rs:398 — "&& let Some(asked) = self.asked.take()"; crates/mu-core/src/framer.rs:434 — "self.crossed.pop_front();"; crates/mu-core/src/framer.rs:444 — "let kept = if asked == self.settings.tune.charset {"; crates/mu-core/src/framer.rs:458 — "if asked != self.settings.tune.charset {"; crates/mu-core/tests/telnet_framer.rs:699 — "request("ISO-8859-1")"; crates/mu-core/tests/telnet_framer.rs:707 — "assert_eq!(framer.retune(tune(Charset::Latin1)), Vec::<u8>::new());"; crates/mu-core/tests/telnet_framer.rs:716 — "assert_eq!(messages(&out), [refused_and_kept("ISO-8859-1")]);"; crates/mu-core/tests/telnet_framer.rs:726 — "assert_eq!(replies(out), request("UTF-8"));"; crates/mu-core/tests/telnet_framer.rs:735 — "assert_eq!(messages(&out), [REFUSED]);"; crates/mu-core/tests/telnet_framer.rs:746 — "assert_eq!(out, []);"; crates/mu-core/tests/telnet_framer.rs:776 — "assert_eq!(framer.feed(&accepted("ISO-8859-1")), []);"; crates/mu-core/tests/telnet_framer.rs:778 — "assert_eq!(messages(&out), [refused_and_kept("UTF-8")]);" |  | 5 |
| The waits after a failed read of the secret | MET | crates/mu-core/src/world/mod.rs:589 — "pub fn secret_wait(&self, reads: u32, draw: u32) -> Duration {"; crates/mu-core/src/session.rs:1434 — "Some((last, count)) if last == kind => count.saturating_add(1),"; crates/mu-core/src/session.rs:1633 — "self.in_row = None;"; crates/mu-core/tests/connection.rs:1363 — "for (read, base) in (2..).zip([1, 4, 16, 64, 256, 600, 600]) {"; crates/mu-core/tests/connection.rs:1143 — "assert!(is_first(wait), "{wait:?}");"; crates/mu-core/tests/connection.rs:1145 — "assert!(texts[7].contains("3 attempts"), "{texts:?}");"; crates/mu-core/tests/connection.rs:1380 — "assert!(is_first(wait), "{wait:?}");"; crates/mu-core/tests/connection.rs:1393 — "assert!(is_first(wait), "{wait:?}");"; crates/mu-core/tests/connection.rs:1409 — "assert!(is_first(wait), "{wait:?}");"; crates/mu-core/src/world/mod.rs:1150 — "[600, 630]"; crates/mu-core/src/world/mod.rs:1161 — "assert!(wait <= 86_400.0 * 1.2 + 1e-6, "{reads}: {wait}");"; crates/mu-core/tests/world_config.rs:400 — "assert_eq!(waits, [1, 3, 9, 27, 50]);" |  | 5 |
| A quit pattern that fails counts as no match | MET | crates/mu-core/src/session.rs:1168 — "live.quit_guard = pattern_guard();"; crates/mu-core/src/session.rs:1578 — "let written = self.write_line(line, depth).await;"; crates/mu-core/src/session.rs:1956 — "quit_guard: pattern_guard(),"; crates/mu-config/src/pattern.rs:297 — "self.turn_off(subject);"; crates/mu-core/tests/connection.rs:1790 — "assert_eq!(errors.len(), 1, "{errors:#?}");"; crates/mu-core/tests/connection.rs:1796 — "assert!(!errors[0].text.contains(LONG_LINE), "{}", errors[0].text);"; crates/mu-core/tests/connection.rs:1863 — "EventKind::ScriptError"; crates/mu-core/tests/connection.rs:1816 — "assert_eq!(state_after_drop(&portal, 1).await, WorldState::Disconnected);" |  | 5 |
| A connect by the server gets attempts after a failed read | MET | crates/mu-core/src/session.rs:1631 — "if origin == Origin::System && !failure.needs_person && self.backoff().is_some() {"; crates/mu-core/src/portal.rs:367 — "self.connect_as_server(&world).await?;"; crates/mu-core/src/portal.rs:827 — ".map(\|world\| self.connect_as_server(world)),"; crates/mu-server/src/store.rs:1270 — "portal.connect_as_server(&name).await"; crates/mu-server/src/store/rename.rs:687 — ".apply_added(applied, self.portal, self.recipe, new, kept)"; crates/mu-core/tests/connection.rs:1113 — "assert!(texts[0].contains("the next attempt is in"), "{texts:?}");"; crates/mu-core/tests/connection.rs:1116 — "assert!(is_first(first), "{first:?}");"; crates/mu-core/tests/connection.rs:1126 — "assert!(texts[3].contains("3 attempts"), "{texts:?}");"; crates/mu-core/tests/connection.rs:1155 — "assert!(events(&portal).is_empty(), "{:#?}", events(&portal));" |  | 5 |
| A server whose watcher cannot start runs on | MET | crates/mu-server/src/watch.rs:77 — "only_owner_writes(&root)?;"; crates/mu-server/src/watch.rs:79 — "match only_owner_writes(&root.join(SCRIPTS)) {"; crates/mu-server/src/watch.rs:135 — "if owner != own && owner != 0 {"; crates/mu-server/src/watch.rs:40 — ""{}: the watcher of the scripts cannot start: {error}","; crates/mu-cli/tests/script_watch.rs:483 — "assert_eq!(warnings.len(), 1, "{stderr:?}");"; crates/mu-cli/tests/script_watch.rs:502 — "assert!(warnings[0].contains("0777"), "{warnings:?}");"; crates/mu-cli/tests/script_watch.rs:510 — "warnings[0].contains("scripts has the mode 0775"),"; crates/mu-cli/tests/script_watch.rs:517 — "assert_eq!(warnings_with_mode("scripts", 0o755).await, [""; 0]);"; crates/mu-cli/tests/script_watch.rs:530 — "assert_eq!(lines, [applied_line(ARIA)]);"; crates/mu-server/src/watch.rs:181 — "[false, false, false, true, true, true, true]" |  | 5 |
| A reload reports a world whose secret it cannot read | MET | crates/mu-core/src/session.rs:1636 — "reason.push_str(", and the server tries again");"; crates/mu-server/src/store.rs:1259 — "(Some(WorldChange::Added), connected.err())"; crates/mu-server/src/store.rs:1270 — "portal.connect_as_server(&name).await"; crates/mu-cli/src/config_verb.rs:90 — "for notice in reply.notices.iter().chain(&reply.failures) {"; crates/mu-cli/src/config_verb.rs:96 — "if reply.notices.is_empty() {"; crates/mu-cli/tests/world_reload.rs:102 — ".any(\|line\| line.contains("beta/bryn") && line.contains("env:BRYN_PW"))"; crates/mu-cli/tests/world_reload.rs:133 — "&& line.ends_with(", and the server tries again")),"; crates/mu-cli/tests/world_reload.rs:158 — "WorldState::WORLD_STATE_RECONNECTING"; crates/mu-cli/tests/world_reload.rs:179 — "promises_attempts(&output, "alpha/aria");" |  | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Two bad names | crates/mu-cli/tests/journal.rs: two_bad_names | covered | pass | 5 |
| A capture names the notices | crates/mu-cli/tests/world_config.rs: a_capture_names_the_notices | covered | pass | 5 |
| A capture names sent | crates/mu-cli/tests/world_config.rs: a_capture_names_sent | covered | pass | 5 |
| A long bad name | crates/mu-core/src/rules.rs: the_error_of_a_long_bad_name_holds_its_start | covered | pass | 5 |
| A reload of the rules | crates/mu-cli/tests/live_settings.rs: a_rule_change_reports_a_bad_name_again | covered | pass | 5 |
| A pattern stays off | crates/mu-core/tests/player_list.rs: a_pattern_that_is_off_stays_off_for_the_next_request | covered | pass | 5 |
| A reload turns a corrected pattern on | crates/mu-core/tests/player_list.rs: a_reload_of_a_pattern_that_is_off_turns_it_on | covered | pass | 5 |
| A missing Keychain item | crates/mu-cli/tests/server.rs: a_missing_keychain_item | covered | pass | 5 |
| The text of op repeats the reference | crates/mu-cli/tests/secret_verb.rs: an_error_of_op_that_repeats_the_reference | covered | pass | 5 |
| The request | crates/mu-core/tests/telnet_framer.rs: a_new_character_set_asks_the_game | covered | pass | 5 |
| CHARSET is off on the client side | crates/mu-core/tests/telnet_framer.rs: no_request_with_charset_off_on_the_client_side | covered | pass | 5 |
| The game rejects | crates/mu-core/tests/telnet_framer.rs: a_rejection_keeps_the_set_and_gives_a_message | covered | pass | 5 |
| A change while a request is open | crates/mu-core/tests/telnet_framer.rs: a_change_while_a_request_is_open | covered | pass | 5 |
| Both sides ask | crates/mu-core/tests/telnet_framer.rs: both_sides_ask | covered | pass | 5 |
| A rejection while a newer set waits | crates/mu-core/tests/telnet_framer.rs: a_rejection_while_a_newer_set_waits | covered | pass | 5 |
| A late answer to a closed request, and then a rejection | crates/mu-core/tests/telnet_framer.rs: a_game_that_accepts_a_crossed_request_can_still_refuse_the_next_one | covered | pass | 5 |
| The waits with the defaults | crates/mu-core/tests/connection.rs: the_secret_waits_with_the_defaults | covered | pass | 5 |
| A first wait over the cap of a failed read | crates/mu-core/src/world/mod.rs: the_first_secret_wait_over_the_cap | covered | pass | 5 |
| The largest values | crates/mu-core/src/world/mod.rs: the_largest_secret_waits | covered | pass | 5 |
| A failed connect after failed reads | crates/mu-core/tests/connection.rs: a_failed_connect_after_failed_reads | covered | pass | 5 |
| A failed read after failed connects | crates/mu-core/tests/connection.rs: a_failed_read_after_failed_connects | covered | pass | 5 |
| A failed read after a Connect call | crates/mu-core/tests/connection.rs: a_failed_read_after_a_connect_call | covered | pass | 5 |
| The values of a layer | crates/mu-core/tests/world_config.rs: the_secret_waits_of_a_layer | covered | pass | 5 |
| A failed read of a connect by the server | crates/mu-core/tests/connection.rs: a_connect_by_the_server_starts_the_counts_again | covered | pass | 5 |
| A pattern over the limit of steps | crates/mu-core/tests/connection.rs: a_quit_pattern_over_the_limit, the_error_of_a_quit_pattern_follows_the_write | covered | pass | 5 |
| A reload turns a corrected quit pattern on | crates/mu-core/tests/connection.rs: a_new_quit_pattern_after_one_that_failed | covered | pass | 5 |
| A store that cannot be reached at the start | crates/mu-core/tests/connection.rs: a_failed_read_at_the_start_gets_more_attempts | covered | pass | 5 |
| The first read is no attempt | crates/mu-core/tests/connection.rs: the_first_read_of_the_start_is_no_attempt | covered | pass | 5 |
| A missing secret at the start | crates/mu-core/tests/connection.rs: a_missing_secret_at_the_start_needs_a_person | covered | pass | 5 |
| A failed read at the start with reconnect off | crates/mu-core/tests/connection.rs: a_failed_read_at_the_start_with_no_reconnect | covered | pass | 5 |
| A configuration directory that does not exist | crates/mu-cli/tests/script_watch.rs: a_configuration_directory_that_does_not_exist | covered | pass | 5 |
| A reload still applies a script with no watcher | crates/mu-cli/tests/script_watch.rs: a_reload_still_applies_a_script_with_no_watcher | covered | pass | 5 |
| A scripts directory that the group can write | crates/mu-cli/tests/script_watch.rs: a_scripts_directory_that_the_group_can_write | covered | pass | 5 |
| A configuration directory that others can write | crates/mu-cli/tests/script_watch.rs: a_configuration_directory_that_others_can_write | covered | pass | 5 |
| A scripts directory that others can only read | crates/mu-cli/tests/script_watch.rs: a_scripts_directory_that_others_can_only_read | covered | pass | 5 |
| The owner of a directory | crates/mu-server/src/watch.rs: the_directories_that_the_watcher_refuses | covered | pass | 5 |
| A new world whose variable is not set | crates/mu-cli/tests/world_reload.rs: a_new_world_that_cannot_connect_is_told | covered | pass | 5 |
| A new world whose store cannot be reached | crates/mu-cli/tests/world_reload.rs: a_new_world_whose_store_fails_is_told | covered | pass | 5 |
| Autoconnect turns on while the store cannot be reached | crates/mu-cli/tests/world_reload.rs: autoconnect_turned_on_with_a_store_that_fails | covered | pass | 5 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-core --test player_list --locked -E 'test(/a_pattern_that_is_off_stays_off_for_the_next_request|a_reload_of_a_pattern_that_is_off_turns_it_on/)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --lib --test connection --test world_config --locked -E 'test(/secret_wait|a_failed_connect_after_failed_reads|a_failed_read_after|a_connect_by_the_server_starts|a_quit_pattern_over_the_limit|the_error_of_a_quit_pattern|a_new_quit_pattern_after/)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(/at_the_start|of_the_start/)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test telnet_framer --locked -E 'test(/a_new_character_set_asks|no_request_with_charset_off|a_rejection_|a_change_while|both_sides_ask|crossed_request/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli -p mu-server --lib --test script_watch --locked -E 'test(/a_configuration_directory_that|a_reload_still_applies|a_scripts_directory_that|the_directories_that_the_watcher_refuses/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli -p mu-core --lib --test journal --test world_config --locked -E 'test(/two_bad_names|a_capture_names_|the_error_of_a_long_bad_name/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --test connection --test world_rename --test world_edit --locked` (round 5)
- exit 0: `cargo nextest run -p mu-cli -p mu-server --lib --test secret_verb --test server --locked -E 'test(/an_error_of_op_that_repeats_the_reference|a_missing_keychain_item|a_failure_that_repeats_the_reference/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(/a_new_world_that_cannot_connect_is_told|a_new_world_whose_store_fails_is_told|autoconnect_turned_on_with_a_store_that_fails/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli -p mu-core --lib --test live_settings --locked -E 'test(/a_rule_change_reports_a_bad_name_again|a_bad_name_at_the_limit/)'` (round 5)
- exit 0: `openspec validate spec-connection-secrets --strict` (round 5)
- exit 0: `mise run check` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=two_bad_names)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=a_rule_change_reports_a_bad_name_again)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_configuration_directory_that_does_not_exist)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_configuration_directory_that_others_can_write)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_reload_still_applies_a_script_with_no_watcher)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_scripts_directory_that_others_can_only_read)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_scripts_directory_that_the_group_can_write)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --locked -E 'test(=an_error_of_op_that_repeats_the_reference)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test server --locked -E 'test(=a_missing_keychain_item)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_capture_names_sent)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_capture_names_the_notices)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_new_world_that_cannot_connect_is_told)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_new_world_whose_store_fails_is_told)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=autoconnect_turned_on_with_a_store_that_fails)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)the_error_of_a_long_bad_name_holds_its_start$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)the_first_secret_wait_over_the_cap$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)the_largest_secret_waits$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_connect_by_the_server_starts_the_counts_again)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_failed_connect_after_failed_reads)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_failed_read_after_a_connect_call)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_failed_read_after_failed_connects)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_failed_read_at_the_start_gets_more_attempts)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_failed_read_at_the_start_with_no_reconnect)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_missing_secret_at_the_start_needs_a_person)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_new_quit_pattern_after_one_that_failed)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_quit_pattern_over_the_limit)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=the_first_read_of_the_start_is_no_attempt)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=the_secret_waits_with_the_defaults)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test player_list --locked -E 'test(=a_pattern_that_is_off_stays_off_for_the_next_request)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test player_list --locked -E 'test(=a_reload_of_a_pattern_that_is_off_turns_it_on)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test telnet_framer --locked -E 'test(=a_change_while_a_request_is_open)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test telnet_framer --locked -E 'test(=a_game_that_accepts_a_crossed_request_can_still_refuse_the_next_one)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test telnet_framer --locked -E 'test(=a_new_character_set_asks_the_game)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test telnet_framer --locked -E 'test(=a_rejection_keeps_the_set_and_gives_a_message)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test telnet_framer --locked -E 'test(=a_rejection_while_a_newer_set_waits)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test telnet_framer --locked -E 'test(=both_sides_ask)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test telnet_framer --locked -E 'test(=no_request_with_charset_off_on_the_client_side)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=the_secret_waits_of_a_layer)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)the_directories_that_the_watcher_refuses$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=the_error_of_a_quit_pattern_follows_the_write)'` (round 5)

## Dropped

None.

## Lens notes

- verify: tasks.md holds no read check and no post-merge task, and apply.json lists each task as done.
- verify: The reload test has no race: the replace of the settings and the later send go through the one request queue of the session, so the session takes the new rules before it sends `more`.
- verify: The rows R-13 and R-14 of prior.json belong to the requirement of batch 2, so this batch did not judge them.
- verify: R-13 and R-14: the new text limits the rule to a pattern that went off while the server read a reply to `command`, and to `these replies`. The session is the reader that waits for that reply, and it follows the text. NameFinder in crates/mu-core/src/player_names.rs still replaces its guard when only `names.patterns` or `names.pages` changes, and each new client stream or search starts with a new guard. This grade reads the text as not covering NameFinder, because it finds names in the events of a stream and does not wait for a reply. The text does not name that second reader, so a strict reader can still take the sentence to cover it. A sentence such as `This rule does not cover the names that the server finds for a client stream` removes the doubt.
- verify: The two tests call the portal function that `/players-refresh` reaches through the service, and not the client command itself. The decision about the patterns is in the session, which the tests run.
- verify: The tests that the diff changes belong to requirements of other batches. A read of the new tests in world_reload.rs, live_settings.rs, secret_verb.rs, rules.rs and onepassword.rs gave no finding here. The waits of those tests are left to the batches that grade them.
- verify: I1 holds: failure() in crates/mu-server/src/secrets/onepassword.rs replaces every match of the reference, and a_failure_that_repeats_the_reference_two_times fails if only the first match is replaced.
- verify: D3 holds for the tests of this batch: fake_op and op_table exist only in crates/mu-cli/tests/support/mod.rs, and secret_verb.rs, connection.rs, world_rename.rs and world_edit.rs call them.
- verify: This batch did not read the tests of the other batches in world_reload.rs, live_settings.rs and rules.rs.
- verify: unlisted-edge: two requests of the framer in a row are closed by accepted game requests, the game answers neither, and it then accepts the third one, whose set equals the set of the first. The framer takes that answer for the late answer to the first request, so the third request stays open and a later set is not sent. The bytes are the same as those of a true late answer, so no stated text gives a wrong result. Not covered lists only the game that then rejects.
- verify: unlisted-edge: the game turns CHARSET off and on again while a request is open, and the set changes before the rejection of the first request arrives. The framer forgets the first request, so the message names the newer set.
- verify: I2 holds: request_charset returns while a request is open, and the property test at_most_one_request_is_open checks it.
- verify: The tests that the diff adds or changes were read for false tests and unproven waits, and none was found. The script error of a bad name is recorded before its line, and a replace and a command use one queue of the world.
- verify: The script error of a quit pattern that is off says `until the world connects again`, and does not name the reload. The requirement does not state this text, and the change keeps the behavior of mu as it is.
- verify: The tests of this batch are not in the diff. They exist in the repository from before this change, and the verification runs passed them.
- verify: The binary tests of the modes of the watcher use a configuration directory with the mode 0700, not 0755 as two scenarios state. The unit test the_directories_that_the_watcher_refuses decides that the mode 0755 passes for the same check, so the grade does not change.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | false-test | ["artifact",["design.md","D3: The new tests run the built binary with the fake `op`"],"A test that expects the state `reconnecting` sets `reconnect.initial = 3600`."] | resolved | resolved in round 3 from fixed d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  |  | D3 sets reconnect.initial = 3600 and no reconnect.max. The default max is 60, and the configuration check refuses an initial that is greater than max. The reload then refuses the world, so no planned test reaches `added`, exit status 0 or `reconnecting`. The reason in D3 is also wrong: secret_max defaults to 600, so the wait is 10 minutes and not an hour. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/line-rules/spec.md","Requirement: A bad name is reported once"],"It SHALL record no other bad-name event for that rule until the world connects again."] | resolved | resolved in round 3 from fixed d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  | scope? beyond-scope 0.67; severity? should-fix 0.61 | The changed requirement says that a rule gives no second bad-name event until the world connects again. A reload that changes the line rules also clears the reported errors, so the next bad name gives a second event on the same connection. No scenario holds this input, and Not covered does not list it. |
| R-3 | 1 | 3 | blocker | in-change | drift | ["artifact",["specs/world-sessions/spec.md","Scenario: A new world whose store cannot be reached"],"**GIVEN** a running server with a service account of 1Password, and a fake `op`"] | resolved | resolved in round 3 from fixed d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  | severity? suggestion 0.63 | The new reload tests need a `server.toml` with a 1Password service account. The design shares only `fake_op`, so `world_reload.rs` gets another copy of the `[secrets.onepassword]` block that several test files already write. |
| R-4 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D3: The new tests run the built binary with the fake `op`"],"The next attempt then starts an hour later, so it cannot change the state before the test reads it."] | resolved | resolved in round 3 from fixed d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  |  | D3 sets only `reconnect.initial = 3600`. The default `reconnect.max` is 60, and the configuration refuses a world whose `initial` is greater than `max`, so the two new reload tests fail with the behavior intact. With a higher `max`, the wait is still not an hour, because the default `secret_max` caps it at 600 seconds. |
| R-5 | 1 | 3 | should-fix | in-change | next-change | ["artifact",["specs/world-connection/spec.md","Requirement: A connect by the server gets attempts after a failed read"],"The server connects a world by itself at its start, after a restore, and at a reload that adds it or turns `autoconnect` on."] | resolved | resolved in round 3 from fixed d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  |  | pap-2: The new requirement lists the connects that the server makes by itself as the start, a restore and a reload. In the code, an add and a rename of a world with `autoconnect` also connect it as the server and get the same attempts, so the list does not match what `mu` does.; ped-6: The new requirement names a connect after a restore, but each scenario starts a server. The existing release tests cover a connect that works and a read that hangs, and none covers a failed read of the secret after a restore. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/world-connection/spec.md","Scenario: A pattern over the limit of steps"],"**THEN** the game gets both lines, the first one before the journal gets the script error"] | resolved | resolved in round 3 from fixed d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  |  | Task 1.2 proves `A pattern over the limit of steps` with a_quit_pattern_over_the_limit alone. That test counts the script errors and does not check that the game gets the first line before the journal gets the error. The test that decides the order exists, but the task does not name it and its filter does not run it. |
| R-7 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/line-rules/spec.md","Requirement: A bad name is reported once"],"The event SHALL hold at most the first 64 bytes of the name, and `\\u2026` in place of the rest."] | resolved | resolved in round 3 from fixed d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  |  | The limit of 64 bytes has no test at 64 or 65 bytes. The one named test cuts at 63 bytes, because a letter of 2 bytes crosses the limit. It passes with a limit of 63 too. No test shows that a bad name of exactly 64 bytes stays whole with no `…`. |
| R-8 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D3: The new tests run the built binary with the fake `op`"],"Three test files hold the same function `fake_op`, which links the fake into a folder."] | resolved | resolved in round 3 from fixed d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  |  | D3 and task 2.1 collapse three `fake_op` functions, but `world_edit.rs` holds two more inline copies of the same body (symlink of `fake_op.py`, then write `op-state.json`). They stay beside the new shared helper. |
| R-9 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"a merge of the newest `main` shows the conflict"] | resolved | resolved in round 3 from fixed d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  |  | The mitigation of the only risk relies on a comparison with the main spec and a merge of the newest `main`, and no task does either. |
| R-10 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"The error of a failed read of `op` holds the reference one time, whatever the text of `op` repeats."] | resolved | resolved in round 3 from fixed d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  |  | I1 holds `whatever the text of op repeats`, but its unit test and the planned binary test each repeat the reference one time. A replacement of only the first match passes both. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/world-sessions/spec.md","Requirement: A reload reports a world whose secret it cannot read"],"IF the world gets more attempts, THEN the line SHALL end with `, and the server tries again`."] | resolved | resolved in round 3 from fixed d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  |  | No scenario reloads a world with `reconnect.mode = "off"` whose store cannot be reached. The line must then not promise another try. Only the missing variable tests a line with no promise, and that is the other cause. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/telnet-protocol/spec.md","Requirement: The telnet framer asks the game for a new character set"],"A rejection SHALL keep the set and give one `telnet` message, which says that mu still uses the set unless a newer set waits."] | resolved | resolved in round 3 from fixed d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  | severity? should-fix 0.60 | A game can leave a closed request with no answer and then reject the next one. The framer takes that `REJECTED` as the late answer, gives no message and keeps the next request open, so later sets are not sent. Not covered names only a request that the game never answers, and not this lost rejection of an answered one. |
| R-13 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["specs/player-names/spec.md","Requirement: A pattern of the list that is off stays off"],"SHALL stay off until the world connects again or a reload changes the table `names.who` of the world"] | resolved | resolved in round 5 from fixed 792fae35eaa32bee1d29d51895fa83609ef73f71 | 4 |  | severity? should-fix 0.67 | The requirement says that only a new connect or a reload that changes `names.who` turns a list pattern on. The reader that finds the names for a client stream also turns it on at a reload that changes only `names.patterns` or `names.pages`. `NameFinder` holds one guard for all patterns of the world, and it replaces that guard when any of the three differs. So `names.who.first`, off after a line at the backtrack limit, runs again after such a reload: it can write a second warning, and rows give names again. The session itself follows the requirement. |
| R-14 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A pattern of the list that is off stays off"] | resolved | resolved in round 5 from fixed 792fae35eaa32bee1d29d51895fa83609ef73f71 | 4 |  |  | the requirement 'A pattern of the list that is off stays off' is PARTIAL: Both scenarios hold and have a test that fails without the behavior. The sentence is too wide: "A pattern of the list that is off SHALL stay off until the world connects again or a reload changes the table `names.who` of the world". Input: `names.who.first` is off in an open client stream, and a reload changes only `names.patterns`. Result: `NameFinder` makes a new guard for all patterns, so `names.who.first` is on again for the names of that stream. See ver-1. |

## Reviewed files

| path | content | patch |
|---|---|---|
| crates/mu-cli/tests/connection.rs | 1b00e13714fc0929de7054a74f3fd09d63aa63f9 | sha256:13ea78f347d0a09fee5dbad2bbdfa1e527039e6b48b56a8ca04c81badf46e0ae |
| crates/mu-cli/tests/live_settings.rs | 8b0e82d759c5bf700dc487fd9341f80d175ccc0f | sha256:a6ad1981d30a21cdcbab65659d7e3d0fbfbbbde2c4b5dced195644e7a4ee1d87 |
| crates/mu-cli/tests/secret_verb.rs | 93b35e481d86f9fa3c7ffeda837ff96646f80e30 | sha256:76a8e58fc2cd03a709e6957045570ce9091002d65d54b7befab272d7c6d5ff33 |
| crates/mu-cli/tests/support/mod.rs | ddd215dd15323e22d6a2cbcd00d592cb9cb00817 | sha256:e1cfb2d4eb6e8afe2c957ef29d0e94a1b06775a0e310641eb422019eeb500494 |
| crates/mu-cli/tests/world_edit.rs | 60af835213bf546044b75604cbb61e618a4021bd | sha256:fc36881d7a996ab16e16dbc87f53236307fe951a040cd63540b0f782c6429871 |
| crates/mu-cli/tests/world_reload.rs | cfbcacb402cee85b70c660f853db01a2cadfaead | sha256:f1732069a1afcc7aff56ab97e7eb1888d9b52fa398c0ee8f9b4c4b5fe1c43567 |
| crates/mu-cli/tests/world_rename.rs | 049101b51cfd2e32933162171a35a003e08118e2 | sha256:bb2f9aac07621df93133cd68ee4da7928076d710f544511936c3afa75e9fabc6 |
| crates/mu-core/src/rules.rs | 5a6cd51c18b6fe48d6250f9f1a3a6b5df51b9664 | sha256:af881e0b39d6b05a46a008745d5388c1a6d5d2055e682dca545b3578b70f54d4 |
| crates/mu-server/src/secrets/onepassword.rs | 8482c81b3cfa251d0582f3e69266ed63030d7765 | sha256:a30f7c1e068cfaeecba0ab6243cf735457ac224cb551e4ecbc8979ee8625a3f0 |
| docs/src/content/docs/guides/configuration.md | 9b54e09bae0ab1f15a90443b23fb0f75d7d7f635 | sha256:62b74535e31df64b098ebcd3a3a506b26d8791ea4d4de1dce7f6773d80c6b771 |
| openspec/changes/spec-connection-secrets/.openspec.yaml | 542f01cdf1e7341eff6edc539d096840afb64e1b |  |
| openspec/changes/spec-connection-secrets/clarify.md | 14d6bd0443d0ea2fc8c09021c689e9f1544990da |  |
| openspec/changes/spec-connection-secrets/design.md | 67012e4d9e4a8ae11c62e0597df4e94de0e36d14 |  |
| openspec/changes/spec-connection-secrets/explore.md | 52392191836d585be34660a3a3a9de6221ef2ced |  |
| openspec/changes/spec-connection-secrets/proposal.md | d7fe3ce98cc339ff0e58290e480339de92021993 |  |
| openspec/changes/spec-connection-secrets/specs/line-rules/spec.md | bdc6f4c278781013c989506078b98385ee980b2f |  |
| openspec/changes/spec-connection-secrets/specs/player-names/spec.md | 7e697e6ba97f33225c53d2ff99c6af651be0c4c8 |  |
| openspec/changes/spec-connection-secrets/specs/secret-stores/spec.md | 03a511210003d61745842285e5209a9c46d3f2ef |  |
| openspec/changes/spec-connection-secrets/specs/telnet-protocol/spec.md | 2e116c9f175b4b91ac3fcb34c42944e2e10059e6 |  |
| openspec/changes/spec-connection-secrets/specs/world-connection/spec.md | fa2516539a590e2c3245d16a29f95aa96e536555 |  |
| openspec/changes/spec-connection-secrets/specs/world-sessions/spec.md | 84f15df1d8aa9c9d7d572341f0f9c7d68fb031b2 |  |
| openspec/changes/spec-connection-secrets/tasks.md | sha256:daac34258dc75103110f6681a27f3d1c74c339a3771a2dcca4f32d0e991b7fee |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-30)

Verdict approve at head d510bff9d52ad1b4ef526a2a85a0ce430ee167d8.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
