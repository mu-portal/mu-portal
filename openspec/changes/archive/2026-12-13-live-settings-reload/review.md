---
verdict: approve-with-notes
phase: implementation
reviewed_at: 2026-12-13T20:20:47+00:00
head: e8dba29e731d0b3ffa79b59cb210916a93603afc
round: 5
next_id: 25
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
| R-24 | verify | should-fix | in-change | D6 keeps same_values as the test of the id and of no change, but head has no same_values: the no-change test is written inline as changes != Changes::default() in two places, and design.md records no deviation. | design.md > D6: One comparison says what applied and what waits — "`same_values` becomes the test of the id and of no change." | Either give Changes one method for no change (or keep same_values) and call it at both places, or record in D6 that same_values was removed and the callers compare with Changes::default(). |  |  | drift |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | f9d46f60498cf10ad85f99e511cc53b4ff4ad38b | ed6e258eea5660f7601266e85224c771ee07e0c9c902812837410928c5a1e579 | 7c41ff10a392 | changes-requested | 18 | 0 | 0 | 0 |  |
| 2 | plan | check | 089d6c01d201bffc7b789f80964ea5025a2892c6 | 07d62c6bbad35d77fa5b34d860f0ac7b2b03c91b5f781e565827092ac8a10f5f | a41bb3cdea5f | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | fd74c1f97e985c5c12dd8971e878560871fa8eaa | 69b8b46cb88fb197602e0a96613905caffb2bb320716a8663fddcf88b1cae82d | a41bb3cdea5f | changes-requested | 5 | 0 | 1 | 17 |  |
| 4 | implementation | retry | 764a26d1ad9c5a6540b22448835632a9f175a164 | 69b8b46cb88fb197602e0a96613905caffb2bb320716a8663fddcf88b1cae82d | a41bb3cdea5f | approve | 0 | 0 | 0 | 6 |  |
| 5 | implementation | pass | e8dba29e731d0b3ffa79b59cb210916a93603afc | f0b6ab473ae9b719a38e3b981aa270db241d728b1d353fbcac3a03d418854e8d | 54196db3b66b | approve-with-notes | 1 | 0 | 0 | 0 | The fixes of the suite review changed code and two delta specs after the approval, and the change is now merged as e8dba29e. |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A reload prints each change of a world | MET | crates/mu-core/src/world/mod.rs:651 — "pub fn changes_from(&self, old: &Self) -> Changes {"; crates/mu-server/src/store.rs:816 — "WorldState::Disconnected \| WorldState::Reconnecting"; crates/mu-server/src/service.rs:339 — "applied: changes.live,"; crates/mu-cli/src/config_verb.rs:142 — "format!("changed, {applied}{fields} {verb} at the next connect")"; crates/mu-cli/tests/world_reload.rs:260 — ""alpha/aria: changed, applied".to_owned(),"; crates/mu-cli/tests/world_reload.rs:324 — "["alpha/aria: changed, applied, port applies at the next connect"]"; crates/mu-cli/tests/world_reload.rs:342 — ""alpha/aria: changed, host, port, tls and login apply at the next connect""; crates/mu-cli/tests/world_reload.rs:358 — "assert_eq!(lines, ["alpha/aria: changed, applied"]);"; crates/mu-cli/tests/world_reload.rs:372 — "["alpha/aria: changed, port applies at the next connect"]"; crates/mu-cli/tests/world_reload.rs:410 — "assert_eq!(reload_lines(server.socket()).await, Vec::<String>::new());"; crates/mu-cli/tests/world_reload.rs:756 — "[SCRIPTS_APPLIED, changed]" |  | 5 |
| A change of the rules ends each capture | MET | crates/mu-core/src/session.rs:981 — "if !self.settings.rules.same_tables(&new.rules) {"; crates/mu-core/src/rules.rs:728 — "pub fn reset(&mut self) {"; crates/mu-core/src/session.rs:1001 — "self.settings.apply_live(&new);"; crates/mu-cli/tests/live_settings.rs:210 — "assert_eq!(captured_line_after(&changed).await, ["main"]);"; crates/mu-cli/tests/live_settings.rs:216 — "assert_eq!(captured_line_after(&changed).await, ["who"]);" |  | 5 |
| The telnet framer takes new settings on an open connection | MET | crates/mu-core/src/framer.rs:531 — "let old = std::mem::replace(&mut self.settings.tune, tune);"; crates/mu-core/src/framer.rs:532 — "if (old.columns, old.rows) != (tune.columns, tune.rows)"; crates/mu-core/src/framer.rs:365 — "out.push(Inbound::Line(self.settings.tune.charset.decode(&line)));"; crates/mu-core/tests/telnet_framer.rs:576 — "assert_eq!(framer.feed(b"\\xe9\\n"), [line("café")]);"; crates/mu-core/tests/telnet_framer.rs:593 — "assert_eq!(framer.retune(Tune::default()), Vec::<u8>::new());"; crates/mu-core/tests/telnet_framer.rs:602 — "assert!(reply.ends_with(&size), "{reply:?}");" |  | 5 |
| The telnet framer asks the game for a new character set | MET | crates/mu-core/src/framer.rs:409 — "if self.asked.is_some() \|\| !self.parser.is_enabled(Side::Local, opt::CHARSET) {"; crates/mu-core/src/framer.rs:394 — "if answer.first() == Some(&charset::ACCEPTED) && self.asked.take().is_some() {"; crates/mu-core/src/framer.rs:437 — "if asked != self.settings.tune.charset {"; crates/mu-core/tests/telnet_framer.rs:637 — "assert_eq!(replies(out), request("UTF-8"));"; crates/mu-core/tests/telnet_framer.rs:666 — "assert_eq!(framer.retune(tune(Charset::Utf8)), request("UTF-8"));"; crates/mu-core/tests/telnet_framer.rs:626 — "assert_eq!(messages(&out), [REFUSED]);" |  | 5 |
| An add or a remove of a world that the engine still has | MET | crates/mu-server/src/store/worlds.rs:418 — "let changes = old"; crates/mu-server/src/store/worlds.rs:427 — "if connected && differs {"; crates/mu-server/src/store.rs:1307 — "if let (Some(WorldChange::RemovedAfterDisconnect), Some(world)) ="; crates/mu-server/src/store/worlds.rs:295 — "leaving.insert(id.clone(), world);"; crates/mu-cli/src/config_verb.rs:134 — "return "changed, applied".to_owned();"; crates/mu-server/src/service.rs:929 — ".map(\|change\| world_change(&world, change.into()))"; crates/mu-cli/tests/world_edit.rs:836 — ""characters/alpha/aria.toml\\nalpha/aria: changed, applied\\n""; crates/mu-cli/tests/world_edit.rs:913 — ""characters/alpha/aria.toml\\nalpha/aria: changed, applied\\n""; crates/mu-cli/tests/world_edit.rs:1006 — ""characters/alpha/aria.toml\\nalpha/aria: added\\n""; crates/mu-cli/tests/world_edit.rs:876 — "("alpha/aria: removed\\n".to_owned(), Vec::<String>::new())" |  | 5 |
| A reload applies the settings of a changed world | MET | crates/mu-core/src/session.rs:958 — "if matches!(self.conn, Conn::Connecting { .. } \| Conn::Up { .. }) {"; crates/mu-core/src/session.rs:325 — "// The open connection is still logged in with its old login, so keep that login name."; crates/mu-core/src/session.rs:1003 — "self.pending = Some(new);"; crates/mu-core/src/session.rs:739 — "self.parts.router.changed();"; crates/mu-cli/tests/live_settings.rs:128 — "assert_eq!((open.as_str(), game_b.connects(), lines), ("one", 0, 0));"; crates/mu-cli/tests/live_settings.rs:171 — "assert_eq!((line.as_str(), listed.as_deref()), ("a%nb", Some("%n")));"; crates/mu-cli/tests/live_settings.rs:261 — "assert_eq!((lines, list_changes(&session.server).await), (0, start));"; crates/mu-core/tests/portal.rs:632 — "(Some(format!("connect aria {PW}")), false)"; crates/mu-cli/tests/world_reload.rs:979 — "assert_eq!(name_commands(&server).await, ["tell"]);" |  | 5 |
| A pass changes only the scripts | MET | crates/mu-server/src/store.rs:1187 — ".and_then(\|old\| old.swap(world, portal, retry))"; crates/mu-server/src/store.rs:1006 — "let _ = portal.add(store.setup_served(recipe, world)).await;"; crates/mu-cli/tests/script_watch.rs:351 — "assert_eq!(lines, ["alpha/aria: changed, applied"]);"; crates/mu-cli/tests/script_watch.rs:364 — "assert_eq!(ids, [ARIA]);"; crates/mu-cli/tests/script_watch.rs:382 — "assert_eq!(game_gets(&session.client, &game, ARIA, "hi").await, "hi?");" |  | 5 |
| A changed idle timer counts from the reload | MET | crates/mu-core/src/session.rs:985 — "let keepalive = self.settings.keepalive != new.keepalive;"; crates/mu-core/src/session.rs:994 — "live.last_keepalive = Some(now);"; crates/mu-core/src/session.rs:997 — "live.last_anti_idle = Some(now);"; crates/mu-core/tests/connection.rs:881 — "assert_eq!(wait_for(&game, start, &NOP_BYTES, 1).await, seconds(&[50]));"; crates/mu-core/tests/connection.rs:890 — "assert_eq!(wait_for(&game, start, ANTI_IDLE, 1).await, seconds(&[50]));"; crates/mu-core/tests/connection.rs:900 — "assert_eq!(wait_for(&game, start, &NOP_BYTES, 1).await, seconds(&[60]));" |  | 5 |
| A reload that turns reconnect off ends the wait | MET | crates/mu-core/src/session.rs:964 — "if waiting && matches!(self.settings.reconnect, Reconnect::Off) {"; crates/mu-core/src/session.rs:1153 — "let Reconnect::Backoff(backoff) = self.settings.reconnect else {"; crates/mu-cli/tests/live_settings.rs:294 — "let slow = "autoconnect = true\\n[reconnect]\\ninitial = 600\\nmax = 600\\n";"; crates/mu-cli/tests/live_settings.rs:315 — "wait_until(BOUND, "the end of the wait", down).await;" |  | 5 |
| A reload records the applied settings | MET | crates/mu-core/src/session.rs:957 — "let applied = settings.world.changes_from(&self.settings.world).live;"; crates/mu-core/src/world/mod.rs:674 — "let live = *charset != old.charset"; crates/mu-core/src/session.rs:973 — ".record(EventKind::Echo, Origin::System, SETTINGS_APPLIED, 0)"; crates/mu-cli/tests/live_settings.rs:184 — "(vec!["who".to_owned()], 1)"; crates/mu-cli/tests/live_settings.rs:284 — "assert_eq!(lines.count(), 1);" |  | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Each kind of change | crates/mu-cli/tests/world_reload.rs: each_kind_of_change_prints_once | covered | pass | 5 |
| A change is listed once | crates/mu-cli/tests/world_reload.rs: each_kind_of_change_prints_once | covered | pass | 5 |
| A comment is no change | crates/mu-cli/tests/world_reload.rs: a_comment_is_no_change | covered | pass | 5 |
| A changed script | crates/mu-cli/tests/world_reload.rs: a_changed_script | covered | pass | 5 |
| A script and a field | crates/mu-cli/tests/world_reload.rs: a_script_and_a_field | covered | pass | 5 |
| A connected world with a new host and port | crates/mu-cli/tests/world_reload.rs: a_connected_world_with_a_new_host_and_port | covered | pass | 5 |
| A connected world with a new port and a new line break | crates/mu-cli/tests/world_reload.rs: a_connected_world_with_a_new_port_and_a_new_line_break | covered | pass | 5 |
| A disconnected world with a new port | crates/mu-cli/tests/world_reload.rs: a_disconnected_world_with_a_new_port | covered | pass | 5 |
| Every field that can wait | crates/mu-cli/tests/world_reload.rs: each_field_that_can_wait | covered | pass | 5 |
| A world that waits to reconnect | crates/mu-cli/tests/world_reload.rs: a_world_that_waits_to_reconnect_with_a_new_port | covered | pass | 5 |
| A world that is connecting | crates/mu-cli/tests/world_reload.rs: a_connecting_world_with_a_new_port | covered | pass | 5 |
| A rule change during a capture | crates/mu-cli/tests/live_settings.rs: a_rule_change_during_a_capture | covered | pass | 5 |
| Another setting during a capture | crates/mu-cli/tests/live_settings.rs: another_setting_during_a_capture | covered | pass | 5 |
| A new character set | crates/mu-core/tests/telnet_framer.rs: a_new_character_set_keeps_the_unfinished_line | covered | pass | 5 |
| A new window size | crates/mu-core/tests/telnet_framer.rs: a_new_window_size | covered | pass | 5 |
| The same values | crates/mu-core/tests/telnet_framer.rs: the_same_tune_sends_nothing | covered | pass | 5 |
| NAWS is off | crates/mu-core/tests/telnet_framer.rs: a_new_window_size_with_naws_off | covered | pass | 5 |
| The request | crates/mu-core/tests/telnet_framer.rs: a_new_character_set_asks_the_game | covered | pass | 5 |
| CHARSET is off on the client side | crates/mu-core/tests/telnet_framer.rs: no_request_with_charset_off_on_the_client_side | covered | pass | 5 |
| The game rejects | crates/mu-core/tests/telnet_framer.rs: a_rejection_keeps_the_set_and_gives_a_message | covered | pass | 5 |
| A change while a request is open | crates/mu-core/tests/telnet_framer.rs: a_change_while_a_request_is_open | covered | pass | 5 |
| Both sides ask | crates/mu-core/tests/telnet_framer.rs: both_sides_ask | covered | pass | 5 |
| A rejection while a newer set waits | crates/mu-core/tests/telnet_framer.rs: a_rejection_while_a_newer_set_waits | covered | pass | 5 |
| An add after a hand delete | crates/mu-cli/tests/world_edit.rs: an_add_after_a_hand_delete | covered | pass | 5 |
| An add over a connected world after a hand delete | crates/mu-cli/tests/world_edit.rs: an_add_over_a_connected_world_after_a_hand_delete | covered | pass | 5 |
| A remove after a hand delete | crates/mu-cli/tests/world_edit.rs: remove_a_world_after_a_hand_delete | covered | pass | 5 |
| An add after a remove of a connected world | crates/mu-cli/tests/world_edit.rs: an_add_after_a_remove_of_a_connected_world | covered | pass | 5 |
| An add with the same values after a remove of a connected world | crates/mu-cli/tests/world_edit.rs: an_add_with_the_same_values_after_a_remove_of_a_connected_world | covered | pass | 5 |
| An add with the same values after a reload of a connected world | crates/mu-cli/tests/world_edit.rs: an_add_with_the_same_values_after_a_reload_of_a_connected_world | covered | pass | 5 |
| A connected world with a new port | crates/mu-cli/tests/live_settings.rs: a_connected_world_with_a_new_port | covered | pass | 5 |
| An automatic reconnect takes the new port | crates/mu-cli/tests/live_settings.rs: an_automatic_reconnect_takes_the_new_port | covered | pass | 5 |
| The line break of an open session | crates/mu-cli/tests/live_settings.rs: the_line_break_of_an_open_session | covered | pass | 5 |
| A new port beside a changed script | crates/mu-cli/tests/world_reload.rs: a_new_port_beside_a_changed_script | covered | pass | 5 |
| The name commands of an open session | crates/mu-cli/tests/world_reload.rs: the_name_commands_of_an_open_session | covered | pass | 5 |
| A new line rule | crates/mu-cli/tests/live_settings.rs: a_new_line_rule | covered | pass | 5 |
| A new keepalive | crates/mu-cli/tests/live_settings.rs: a_new_keepalive | covered | pass | 5 |
| A new character set | crates/mu-cli/tests/live_settings.rs: a_new_character_set | covered | pass | 5 |
| A new login waits | crates/mu-core/tests/portal.rs: a_new_login_waits_for_the_next_connect; crates/mu-cli/tests/live_settings.rs: a_new_login_records_no_line | covered | pass | 5 |
| A change of the list for an open session | crates/mu-cli/tests/live_settings.rs: the_line_break_of_an_open_session | covered | pass | 5 |
| A changed field waits for the reload | crates/mu-cli/tests/script_watch.rs: a_changed_field_waits_for_the_reload | covered | pass | 5 |
| A new world waits for the reload | crates/mu-cli/tests/script_watch.rs: a_new_world_waits_for_the_reload | covered | pass | 5 |
| A disable of the TOML file applies with the saved script | crates/mu-cli/tests/script_watch.rs: a_disable_of_the_toml_file_applies_with_the_saved_script | covered | pass | 5 |
| A keepalive that a long idle time would pass | crates/mu-core/tests/connection.rs: a_shorter_keepalive_counts_from_the_reload | covered | pass | 5 |
| An anti-idle line that a long idle time would pass | crates/mu-core/tests/connection.rs: a_shorter_anti_idle_counts_from_the_reload | covered | pass | 5 |
| A keepalive with no change | crates/mu-core/tests/connection.rs: a_keepalive_with_no_change_keeps_its_time | covered | pass | 5 |
| A waiting world | crates/mu-cli/tests/live_settings.rs: a_waiting_world_with_reconnect_turned_off | covered | pass | 5 |
| A changed rule | crates/mu-cli/tests/live_settings.rs: a_new_line_rule | covered | pass | 5 |
| Only a new port | crates/mu-cli/tests/live_settings.rs: a_connected_world_with_a_new_port | covered | pass | 5 |
| A disconnected world | crates/mu-cli/tests/live_settings.rs: a_changed_setting_of_a_disconnected_world | covered | pass | 5 |
| Only a new login of a disconnected world | crates/mu-cli/tests/live_settings.rs: a_changed_setting_of_a_disconnected_world | covered | pass | 5 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-core --test telnet_framer --locked`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --test script_watch --locked`
- exit 0: `cargo nextest run -p mu-core --locked`
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked && cargo nextest run -p mu-core --locked`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --test world_edit --test script_watch --locked`
- exit 0: `mise run docs:check`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=each_kind_of_change_prints_once)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_comment_is_no_change)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_changed_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_script_and_a_field)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_connected_world_with_a_new_host_and_port)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_connected_world_with_a_new_port_and_a_new_line_break)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_disconnected_world_with_a_new_port)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=each_field_that_can_wait)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_world_that_waits_to_reconnect_with_a_new_port)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_connecting_world_with_a_new_port)'`
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=a_rule_change_during_a_capture)'`
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=another_setting_during_a_capture)'`
- exit 0: `cargo nextest run -p mu-core --test telnet_framer --locked -E 'test(=a_new_character_set_keeps_the_unfinished_line)'`
- exit 0: `cargo nextest run -p mu-core --test telnet_framer --locked -E 'test(=a_new_window_size)'`
- exit 0: `cargo nextest run -p mu-core --test telnet_framer --locked -E 'test(=the_same_tune_sends_nothing)'`
- exit 0: `cargo nextest run -p mu-core --test telnet_framer --locked -E 'test(=a_new_window_size_with_naws_off)'`
- exit 0: `cargo nextest run -p mu-core --test telnet_framer --locked -E 'test(=a_new_character_set_asks_the_game)'`
- exit 0: `cargo nextest run -p mu-core --test telnet_framer --locked -E 'test(=no_request_with_charset_off_on_the_client_side)'`
- exit 0: `cargo nextest run -p mu-core --test telnet_framer --locked -E 'test(=a_rejection_keeps_the_set_and_gives_a_message)'`
- exit 0: `cargo nextest run -p mu-core --test telnet_framer --locked -E 'test(=a_change_while_a_request_is_open)'`
- exit 0: `cargo nextest run -p mu-core --test telnet_framer --locked -E 'test(=both_sides_ask)'`
- exit 0: `cargo nextest run -p mu-core --test telnet_framer --locked -E 'test(=a_rejection_while_a_newer_set_waits)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=an_add_after_a_hand_delete)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=an_add_over_a_connected_world_after_a_hand_delete)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=remove_a_world_after_a_hand_delete)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=an_add_after_a_remove_of_a_connected_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=an_add_with_the_same_values_after_a_remove_of_a_connected_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=an_add_with_the_same_values_after_a_reload_of_a_connected_world)'`
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=a_connected_world_with_a_new_port)'`
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=an_automatic_reconnect_takes_the_new_port)'`
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=the_line_break_of_an_open_session)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_new_port_beside_a_changed_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=the_name_commands_of_an_open_session)'`
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=a_new_line_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=a_new_keepalive)'`
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=a_new_character_set)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_new_login_waits_for_the_next_connect)'`
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=a_new_login_records_no_line)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_changed_field_waits_for_the_reload)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_new_world_waits_for_the_reload)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_disable_of_the_toml_file_applies_with_the_saved_script)'`
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_shorter_keepalive_counts_from_the_reload)'`
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_shorter_anti_idle_counts_from_the_reload)'`
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_keepalive_with_no_change_keeps_its_time)'`
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=a_waiting_world_with_reconnect_turned_off)'`
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=a_changed_setting_of_a_disconnected_world)'`

## Dropped

None.

## Lens notes

- verify: The no-line clause for a script that the watcher already applied is checked by crates/mu-cli/tests/script_watch.rs a_changed_field_waits_for_the_reload (line 351), which asserts only the changed line after the watcher applied the script.
- verify: a_connecting_world_with_a_new_port relies on the TLS handshake staying open; the session ends a connect after CONNECT_TIMEOUT (10 s, crates/mu-core/src/session.rs:384). The wait reads the state of the portal, the same state that waiting() reads, so only a reload that takes longer than the rest of those 10 s gives the wrong line. No finding.
- verify: Tests run with MU_SCRIPT_WATCH=off (crates/mu-cli/tests/support/mod.rs:44), which gives the --script-watch off of the two script scenarios.
- verify: The wait of captured_line_after holds: Portal::add sends Request::Replace on the requests channel of the session before the reload answers (portal.rs:275, store.rs:1006), and the later send of 'more' is a Request::Command on the same channel, so the session takes the new rules before the game sends 'Alice'.
- verify: another_setting_during_a_capture also proves that the capture opens on its own input: with no capture, 'Alice' would go to main, so the 'main' of a_rule_change_during_a_capture comes from the reset at session.rs:981 and not from a rule that never captured.
- verify: The part of the sentence that turns on again a rule that a slow match turned off has no scenario; RuleState::reset clears the MatchGuard (rules.rs:731, 555), so the code holds it.
- verify: R-19 and R-21 (prior, resolved): the REQUEST arm now takes `asked` when it accepts, so an accepted game request closes the request of the client (framer.rs:394). The test an_accepted_game_request_closes_the_request_of_the_client (telnet_framer.rs:662) fails without it. No row raised again.
- verify: unlisted-edge: after a crossed request (accepted game request while the client asked), the framer expects the game to answer the crossed request with REJECTED (framer.rs:421). If the game answers it with ACCEPTED, that answer closes the newer request of the client. If the game never answers it, the next REJECTED, which answers the newer request, gives no telnet message and leaves `asked` open. No scenario covers either answer, and Not covered of design.md lists neither.
- verify: I3 is enforced in framer.rs (retune changes only the tune and leaves the LineBuffer) and tested by the property test a_retune_keeps_the_unfinished_line for both framers. I4 is enforced by request_charset (framer.rs:409) and tested by the property test at_most_one_request_is_open, which fails if the open-request check is removed.
- verify: Parser::send_subnegotiation does not check whether an option is on, so the NAWS-off test checks the is_enabled guard of retune (framer.rs:533) and is not masked.
- verify: Session::apply_open calls framer.retune with the tune of the new world and writes the bytes (session.rs:987-1007). The grades of the session requirements belong to other batches.
- verify: All seven tasks are done in apply.json, and the verification runs report 0 failures.
- verify: An add over a world in the state reconnecting with new values prints the change line, not `added` (store/worlds.rs:394 counts any state but disconnected as connected), and world_edit.rs an_add_over_a_waiting_world_with_a_new_port pins it. The add part of the sentence says 'a connected world' with no backticks, and the proposal counts a world that attempts a connection, so this batch reads it as intended and raises no finding.
- verify: The fallback `unknown` in apply_added (store/worlds.rs:413) names all four waiting fields when neither the applied set nor `leaving` holds the old world. No scenario reaches it, because a remove and a reload of a connected world both record the world in `leaving` (store/worlds.rs:295, store.rs:1307).
- verify: Each scenario test asserts the exact stdout. The 'changed, applied' tests fail if the world is reported as added, or if the compare falls back to `unknown`. The 'added' tests of scenarios 5 and 6 fail if `leaving` is not consulted, because `unknown` then gives a change line.
- verify: R-20 and R-23 stay fixed: a_waiting_world_with_reconnect_turned_off now waits 600 s (initial = 600, max = 600, Exponential::wait only adds to the base), so only the end of the wait in on_replace can give disconnected inside BOUND.
- verify: R-22 stays fixed: a_new_login_records_no_line compares the count of the list changes, which only Session::publish bumps for a replace (Portal::add of a listed world calls entry.take and no router.changed), and Published compares NameSettings with its login.
- verify: The THEN of 'A new login waits' (the login line with Aria) is asserted by crates/mu-core/tests/portal.rs a_new_login_waits_for_the_next_connect, which sends Command::Login after the replace and expects connect aria; the binary test checks the journal and the list.
- verify: a_connected_world_with_a_new_port and a_changed_setting_of_a_disconnected_world do not assert the exit status of each reload; a failed reload would make the later assertions fail, so no false pass follows.
- verify: Waits read: applied_before sends a barrier line after the reload on the same session queue, so the Replace is taken before the barrier event; the core timer tests use portal.connect as the barrier after replace on the same queue. No unproven wait found.
- verify: Decisions D1, D4 and D5 match the code: apply_live copies the named live fields and skips login, secret, transport and login moment; changed timers are set to now; the Waiting state ends through down when reconnect is Off; the line is recorded in each state.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | drift | ["artifact",["design.md","Reuse"],"The binary tests: the fake games and the server process of `crates/mu-cli/tests/world_reload.rs`"] | resolved | resolved in round 3 from fixed 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | live_settings.rs cannot import the private fake-game helpers of world_reload.rs, so it makes a third copy of helpers that script_watch.rs already repeats. |
| R-2 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D1: The session copies the live fields and keeps the rest pending"],"framer factory, window and character set, keepalive, anti-idle, line break"] | resolved | resolved in round 3 from fixed 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  | severity? blocker 0.79 | D1 copies a window and a character set of the session settings, but Settings at head has no such field: the set and the window live only inside the framer factory closure. The retune of D2 cannot read the new values, and the compare of D5 can only compare closures, which differ on every replace. |
| R-3 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-sessions/spec.md","Requirement: A changed idle timer counts from the reload"],"A timer with no change SHALL keep its time."] | resolved | resolved in round 3 from fixed 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | The requirement says an unchanged timer keeps its time, and no task tests a reload that leaves the keepalive unchanged; a D4 that resets both timers passes every planned test. |
| R-4 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-sessions/spec.md","Requirement: A changed idle timer counts from the reload"],"WHEN a reload changes `keepalive` or `anti_idle` of a connected world, the server SHALL count the next time of that timer from the reload."] | resolved | resolved in round 3 from fixed 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | The anti_idle branch of the timer requirement has no scenario and no planned test; only the keepalive case is tested, so a D4 without the last_anti_idle reset passes. |
| R-5 | 1 | 4 | should-fix | in-change | false-test | ["path","crates/mu-core/src/player_names.rs",22] | resolved | resolved in round 4 from fixed 4bf14050103a2e8e2fce62a1fc2c29bcde286b94 | 3 |  |  | A login-only reload on an open connection gives new NameSettings whose login differs, so a D5 compare before the D1 patch records a false journal line and publishes Ann; no test checks this. |
| R-6 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The change of a world carries what applied and what waits"],"The server clears the waiting fields when the world is `disconnected` or `reconnecting`, and then says that the change applied."] | resolved | resolved in round 3 from fixed 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | D6 clears the waiting fields for the state reconnecting, and no scenario or task tests that state or its neighbour connecting; only disconnected and connected are tested. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/world-sessions/spec.md","Requirement: A reload applies the settings of a changed world"],"and a change of them SHALL count as a change of the list of the worlds"] | resolved | resolved in round 3 from fixed 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | A line break or names change of an open session must count as a change of the list, and no planned test checks the watch for an open session; the existing test changes a disconnected world. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/telnet-protocol/spec.md","Requirement: The telnet framer takes new settings on an open connection"],"WHEN it gets a new window size and NAWS is on, it SHALL send the new size."] | resolved | resolved in round 3 from fixed 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | Retune with NAWS off is the null case of the window requirement, and no scenario or task tests that it sends nothing and that a later DO NAWS sends the new size. |
| R-9 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D5: The session records `settings changed, applied`"],"It records it in each state, as that line does."] | resolved | resolved in round 3 from fixed 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | D5 records the journal line in each state, and both journal scenarios use a connected world; no task tests a disconnected world, where D1 takes everything at once. |
| R-10 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D3: The session ends the captures when the rules differ"],"`Rules` compares the tables of its entries, the same test as `ResolvedWorld::same_values`."] | resolved | resolved in round 3 from fixed 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | D3 gives Rules the table comparison that is nested inside same_values, and does not say that same_values then calls it. Rules also has a PartialEq that tests something else. |
| R-11 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"`ResolvedWorld::changes_from`: the field-by-field destructure of `same_values` in `crates/mu-core/src/world/mod.rs`."] | resolved | resolved in round 3 from fixed 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | changes_from is planned as a second field-by-field comparison of ResolvedWorld beside same_values, so a field can be compared in one and missed or differ in the other. |
| R-12 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D5: The session records `settings changed, applied`"],"The session compares the live fields that it has with the new ones."] | resolved | resolved in round 3 from fixed 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | D5 (session, over Settings) and D6 (server, over ResolvedWorld) each define which fields are live. They already differ on autoconnect: D6 counts it as applied, the journal requirement does not. |
| R-13 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D2: A framer takes new settings through `Framer::retune`"],"`retune` takes a `Tune` (character set, columns, rows) and gives the bytes to write."] | resolved | resolved in round 3 from fixed 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | The new Tune struct repeats the charset, columns and rows fields of TelnetSettings, so a setting of the framer must be added to both to apply on a reload. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D5: The session records `settings changed, applied`"],"The session compares the live fields that it has with the new ones. If one differs, it records one echo event of the system"] | resolved | resolved in round 3 from fixed 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  | severity? should-fix 0.72 | With no connection the session takes every field, and its name settings carry the login name, so the compare of D5 sees a change of only `login.name` and records `settings changed, applied`, a line the requirement keeps for fields other than login. No scenario and no Not covered item names it. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"[The branch below edits the same files] \\u2192 Rebase on each push of that branch."] | resolved | resolved in round 3 from fixed 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  | severity? should-fix 0.80 | The mitigation of the risk of the branch below names a rebase on each push, and no task holds that step. |
| R-16 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/config-store/spec.md","Requirement: A reload prints each change of a world"],"A change line SHALL name each of `host`, `port`, `tls` and `login` that waits for the next connect."] | resolved | resolved in round 3 from fixed 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | The change line names each waiting field, and no scenario fixes the text for three or four fields (the maximum); Not covered does not list it. |
| R-17 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I4: At most one CHARSET request of the framer is open. Enforced: `crates/mu-core/src/framer.rs`. Test: the scenario \\"A change while a request is open\\"."] | resolved | resolved in round 3 from fixed 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | I4 holds over any sequence of retunes and game answers, an unbounded domain, and its only planned test is one fixed sequence. |
| R-18 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/telnet-protocol/spec.md","Requirement: The telnet framer asks the game for a new character set"],"It SHALL keep at most one request open, and SHALL send the latest set after the answer."] | resolved | resolved in round 3 from fixed 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  | severity? should-fix 0.74 | No scenario covers a rejection while a newer set waits, and Not covered does not list it; the requirement says the latest set goes out after any answer. |
| R-19 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/telnet-protocol/spec.md","Requirement: The telnet framer asks the game for a new character set"],"A game request that the framer accepts SHALL close its own request."] | resolved | resolved in round 4 from fixed 4bf14050103a2e8e2fce62a1fc2c29bcde286b94 | 3 |  |  | A game request that the framer accepts does not close the framer's own CHARSET request. The REQUEST arm only marks it superseded, and `asked` stays Some until the game answers. Example: a request for ISO-8859-1 is open, the game requests `;ISO-8859-1` and the framer accepts, then a retune to UTF-8 gives no byte, because request_charset still sees an open request. The requirement says the accept closes the request, so the UTF-8 request should go out. If the game never answers the crossed request, no later change of the set on that connection sends a request. The I4 property test models the same reading: a GameRequest step leaves `open` set, so it pins the behaviour the requirement rules out. |
| R-20 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/live_settings.rs",285] | resolved | resolved in round 4 from fixed 4bf14050103a2e8e2fce62a1fc2c29bcde286b94 | 3 |  |  | The only test of the scenario 'A waiting world' passes with the new end of the wait in on_replace removed. The world waits with the default backoff (first wait 1 s) on a closed port, so the next attempt fails, down() calls after_drop, which reads the reconnect Off that the session already took, and the world goes to disconnected well inside BOUND (20 s). The older drop path gives the same result as the new check. |
| R-21 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The telnet framer asks the game for a new character set"] | resolved | resolved in round 4 from fixed 4bf14050103a2e8e2fce62a1fc2c29bcde286b94 | 3 |  |  | the requirement 'The telnet framer asks the game for a new character set' is PARTIAL: The sentence says "A game request that the framer accepts SHALL close its own request." With a request for ISO-8859-1 open, an accepted game request for ;ISO-8859-1 and then a retune to UTF-8 gives no byte, because `asked` is still Some (framer.rs:401, 415). The six scenarios hold and their tests fail when the behaviour is removed. See ver-1. |
| R-22 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A reload applies the settings of a changed world"] | resolved | resolved in round 4 from fixed 4bf14050103a2e8e2fce62a1fc2c29bcde286b94 | 3 |  |  | the requirement 'A reload applies the settings of a changed world' is PARTIAL: The code holds for each part of the sentence. The scenario 'A new login waits' says the list of the worlds did not change, and its only check of that is the content of ListWorlds, which cannot show the login: a session that published the new login would bump the count of the list and pass (ver-2). |
| R-23 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A reload that turns reconnect off ends the wait"] | resolved | resolved in round 4 from fixed 4bf14050103a2e8e2fce62a1fc2c29bcde286b94 | 3 |  |  | the requirement 'A reload that turns reconnect off ends the wait' is PARTIAL: The code stops the wait at the reload, but the only test of 'A waiting world' also passes without it: the next attempt to the closed port fails within the 1 s default backoff and the drop path with reconnect Off gives disconnected inside the 20 s bound (ver-1). |
| R-24 | 5 | 5 | should-fix | in-change | drift | ["artifact",["design.md","D6: One comparison says what applied and what waits"],"`same_values` becomes the test of the id and of no change."] | fixed | 018412e166d934add3243244c60d5238de6310d7 | 5 |  |  | D6 keeps same_values as the test of the id and of no change, but head has no same_values: the no-change test is written inline as changes != Changes::default() in two places, and design.md records no deviation. |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/src/config_verb.rs | 7245232d8b5c8b9c99eb6119c4d084d9778f6cdf |
| crates/mu-cli/tests/live_settings.rs | cada59e94139ccc077f4af5a8371e1117170c3c5 |
| crates/mu-cli/tests/script_watch.rs | 39bf022098d18bf84b862d01143f9b2ef3343956 |
| crates/mu-cli/tests/support/mod.rs | 4c7655952342fc91baeb20ddc85e0986c9a2f24f |
| crates/mu-cli/tests/world_edit.rs | a4175881fe27c2918cfa59de7e7a6b31110fd570 |
| crates/mu-cli/tests/world_reload.rs | 59522027de0b5625a6eabfcb36c2baf2cf04b02c |
| crates/mu-core/src/framer.rs | d058c0879a296105695768db1154d9079fb581c1 |
| crates/mu-core/src/lib.rs | aaf3ed414941ab6fa538aa39acdaf6afe61e31a0 |
| crates/mu-core/src/portal.rs | 2ff528581b563f836df8173d26bd8361f57f8999 |
| crates/mu-core/src/registry.rs | 231e9a51fea1dfc0ede17a5c93c3af7a4e4f10b2 |
| crates/mu-core/src/rules.rs | 7b48dd59973f446059a93310666adc569615876e |
| crates/mu-core/src/session.rs | 0196e17d9698198ade8cf59392b8d69b4bdbd52e |
| crates/mu-core/src/world/mod.rs | cd46bac857a922d518fae6a5dc1a4f66076c5eb1 |
| crates/mu-core/tests/connection.rs | 7b95374d7cdfa0b491fe952648bcc0c8aeceb8a8 |
| crates/mu-core/tests/portal.rs | 77285b9851b9127f60908dc0e1314f24ba9270f2 |
| crates/mu-core/tests/telnet_framer.rs | 250b8ea99534b21f352d9b52b0ead88221026bd8 |
| crates/mu-proto/proto/mu/v1/portal.proto | 9b685ad6698ee816eaa97f18292361158616303f |
| crates/mu-server/src/host.rs | 3952314d32bc1bfe7dc0bb2212e31e799000954f |
| crates/mu-server/src/service.rs | c7b9826f63c8477fbffa4d465943bc67f8d0ebc4 |
| crates/mu-server/src/store.rs | 26ffa057d0eec4a2a34d33aff1fc84a1405bc35e |
| crates/mu-server/src/store/worlds.rs | efe4a37b4503ed8e9f6a3a07bcf1ebcc0c523d3c |
| docs/src/content/docs/architecture/server-and-clients.mdx | 44164f9f13b42baa81a7516ca5c36edcce0959fc |
| docs/src/content/docs/decisions/configuration-ownership.md | be3d0cecd03edb6973936d6caa3e25bcbb6581e4 |
| docs/src/content/docs/guides/configuration.md | fcbb28bb8344c2ae9e727584488ac8147ec04f5f |
| openspec/changes/live-settings-reload/.openspec.yaml | 5259ffda36b7e8113caabe2b7aabd747127ec172 |
| openspec/changes/live-settings-reload/clarify.md | 4df1a4bb0ed9be39c853afc0be8036f87c5626c2 |
| openspec/changes/live-settings-reload/design.md | 81afa693e723f960497319be6c9257d2ad6b1615 |
| openspec/changes/live-settings-reload/proposal.md | 4b0f341a265d6ebea737a188fde010343d054fef |
| openspec/changes/live-settings-reload/specs/config-store/spec.md | 87095c75a8c927584c9262f81e36042decf554b0 |
| openspec/changes/live-settings-reload/specs/line-rules/spec.md | c0f5ba8abef585a9022294a7caf454b4b4f3a362 |
| openspec/changes/live-settings-reload/specs/telnet-protocol/spec.md | 65a3388a73a92d0d29d7c13f19b0e7bbf094cf1a |
| openspec/changes/live-settings-reload/specs/world-editing/spec.md | 3534dc583c11d28295a0f51317bee5d49f365736 |
| openspec/changes/live-settings-reload/specs/world-sessions/spec.md | bd93af246606f4ab24e8f55a6aaa042613f42b11 |
| openspec/changes/live-settings-reload/tasks.md | sha256:ce751acd5749ace5b1db518335cde4602008a028f4de52f28eda411c2cbffc6a |
| openspec/review.json | absent |

## Plan review (2026-12-13)

Verdict approve at head 089d6c01d201bffc7b789f80964ea5025a2892c6.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
