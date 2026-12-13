---
verdict: approve
phase: implementation
reviewed_at: 2026-12-13T19:21:19+00:00
head: 764a26d1ad9c5a6540b22448835632a9f175a164
round: 4
next_id: 24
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
| 1 | plan | pass | f9d46f60498cf10ad85f99e511cc53b4ff4ad38b | ed6e258eea5660f7601266e85224c771ee07e0c9c902812837410928c5a1e579 | 7c41ff10a392 | changes-requested | 18 | 0 | 0 | 0 |  |
| 2 | plan | check | 089d6c01d201bffc7b789f80964ea5025a2892c6 | 07d62c6bbad35d77fa5b34d860f0ac7b2b03c91b5f781e565827092ac8a10f5f | a41bb3cdea5f | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | fd74c1f97e985c5c12dd8971e878560871fa8eaa | 69b8b46cb88fb197602e0a96613905caffb2bb320716a8663fddcf88b1cae82d | a41bb3cdea5f | changes-requested | 5 | 0 | 1 | 17 |  |
| 4 | implementation | retry | 764a26d1ad9c5a6540b22448835632a9f175a164 | 69b8b46cb88fb197602e0a96613905caffb2bb320716a8663fddcf88b1cae82d | a41bb3cdea5f | approve | 0 | 0 | 0 | 6 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A reload prints each change of a world | MET | crates/mu-core/src/world/mod.rs:695 — "(*host != old.host).then_some("host"),"; crates/mu-server/src/store.rs:816 — "WorldState::Disconnected \| WorldState::Reconnecting"; crates/mu-server/src/store.rs:1004 — "let changes = waiting(changes, portal, &id);"; crates/mu-server/src/service.rs:339 — "applied: changes.live,"; crates/mu-cli/src/config_verb.rs:134 — "return "changed, applied".to_owned();"; crates/mu-cli/src/config_verb.rs:142 — "format!("changed, {applied}{fields} {verb} at the next connect")"; crates/mu-cli/tests/world_reload.rs:318 — "["alpha/aria: changed, applied, port applies at the next connect"]"; crates/mu-cli/tests/world_reload.rs:336 — ""alpha/aria: changed, host, port, tls and login apply at the next connect""; crates/mu-cli/tests/world_reload.rs:352 — "assert_eq!(lines, ["alpha/aria: changed, applied"]);"; crates/mu-cli/tests/world_reload.rs:366 — "["alpha/aria: changed, port applies at the next connect"]"; crates/mu-cli/tests/world_reload.rs:255 — "assert_eq!(" |  | 3 |
| A change of the rules ends each capture | MET | crates/mu-core/src/session.rs:954 — "if !self.settings.rules.same_tables(&new.rules) {"; crates/mu-core/src/session.rs:955 — "self.route.reset();"; crates/mu-core/src/rules.rs:726 — "self.captures.clear();"; crates/mu-core/src/session.rs:314 — "self.rules = new.rules.clone();"; crates/mu-core/src/rules.rs:324 — "tables(self.entries()).eq(tables(other.entries()))"; crates/mu-cli/tests/live_settings.rs:200 — "assert_eq!(captured_line_after(&changed).await, ["main"]);"; crates/mu-cli/tests/live_settings.rs:206 — "assert_eq!(captured_line_after(&changed).await, ["who"]);" |  | 3 |
| The telnet framer takes new settings on an open connection | MET | crates/mu-core/src/framer.rs:533 — "let old = std::mem::replace(&mut self.settings.tune, tune);"; crates/mu-core/src/framer.rs:535 — "&& self.parser.is_enabled(Side::Local, opt::NAWS)"; crates/mu-core/src/framer.rs:370 — "out.push(Inbound::Line(self.settings.tune.charset.decode(&line)));"; crates/mu-core/tests/telnet_framer.rs:576 — "assert_eq!(framer.feed(b"\\xe9\\n"), [line("café")]);"; crates/mu-core/tests/telnet_framer.rs:593 — "assert_eq!(framer.retune(Tune::default()), Vec::<u8>::new());"; crates/mu-core/tests/telnet_framer.rs:602 — "assert!(reply.ends_with(&size), "{reply:?}");" |  | 3 |
| The telnet framer asks the game for a new character set | MET | crates/mu-core/src/framer.rs:409 — "if self.asked.is_some() \|\| !self.parser.is_enabled(Side::Local, opt::CHARSET) {"; crates/mu-core/src/framer.rs:394 — "if answer.first() == Some(&charset::ACCEPTED) && self.asked.take().is_some() {"; crates/mu-core/src/framer.rs:421 — "if std::mem::take(&mut self.crossed) && answer == charset::REJECTED {"; crates/mu-core/src/framer.rs:437 — "if asked != self.settings.tune.charset {"; crates/mu-core/src/framer.rs:537 — "if old.charset != tune.charset {"; crates/mu-core/tests/telnet_framer.rs:606 — "fn a_new_character_set_asks_the_game() {"; crates/mu-core/tests/telnet_framer.rs:617 — "assert_eq!(framer.retune(tune(Charset::Latin1)), Vec::<u8>::new());"; crates/mu-core/tests/telnet_framer.rs:626 — "assert_eq!(messages(&out), [REFUSED]);"; crates/mu-core/tests/telnet_framer.rs:637 — "assert_eq!(replies(out), request("UTF-8"));"; crates/mu-core/tests/telnet_framer.rs:658 — "assert_eq!(out, []);"; crates/mu-core/tests/telnet_framer.rs:647 — "assert_eq!(replies(out), request("UTF-8"));"; crates/mu-core/tests/telnet_framer.rs:666 — "assert_eq!(framer.retune(tune(Charset::Utf8)), request("UTF-8"));"; crates/mu-core/tests/telnet_framer.rs:732 — "prop_assert!(open.is_none(), "a second request while one is open");" |  | 4 |
| An add or a remove of a world that the engine still has | MET | crates/mu-server/src/store/worlds.rs:394 — "let connected = portal"; crates/mu-server/src/store/worlds.rs:418 — ".or(leaving.as_ref())"; crates/mu-server/src/store/worlds.rs:425 — "if connected && changes != Changes::default() {"; crates/mu-server/src/store/worlds.rs:470 — "Err(_) if applied_has => false,"; crates/mu-server/src/store.rs:1314 — ".insert(done.id.clone(), world);"; crates/mu-cli/src/config_verb.rs:134 — "return "changed, applied".to_owned();"; crates/mu-cli/tests/world_edit.rs:180 — ""characters/alpha/aria.toml\\nalpha/aria: added\\n""; crates/mu-cli/tests/world_edit.rs:836 — ""characters/alpha/aria.toml\\nalpha/aria: changed, applied\\n""; crates/mu-cli/tests/world_edit.rs:849 — "("alpha/aria: removed\\n".to_owned(), Vec::<String>::new())"; crates/mu-cli/tests/world_edit.rs:886 — ""characters/alpha/aria.toml\\nalpha/aria: changed, applied\\n""; crates/mu-cli/tests/world_edit.rs:959 — ""characters/alpha/aria.toml\\nalpha/aria: added\\n""; crates/mu-cli/tests/world_edit.rs:979 — ""characters/alpha/aria.toml\\nalpha/aria: added\\n"" |  | 3 |
| A reload applies the settings of a changed world | MET | crates/mu-core/src/session.rs:931 — "if matches!(self.conn, Conn::Connecting { .. } \| Conn::Up { .. }) {"; crates/mu-core/src/session.rs:304 — "login: self.names.login.clone(),"; crates/mu-core/src/session.rs:976 — "self.pending = Some(new);"; crates/mu-core/src/session.rs:712 — "self.parts.router.changed();"; crates/mu-cli/tests/live_settings.rs:261 — "assert_eq!((lines, list_changes(&session.server).await), (0, start));"; crates/mu-cli/tests/live_settings.rs:171 — "assert_eq!((line.as_str(), listed.as_deref()), ("a%nb", Some("%n")));"; crates/mu-core/tests/portal.rs:632 — "(Some(format!("connect aria {PW}")), false)" |  | 4 |
| A changed idle timer counts from the reload | MET | crates/mu-core/src/session.rs:958 — "let keepalive = self.settings.keepalive != new.keepalive;"; crates/mu-core/src/session.rs:967 — "live.last_keepalive = Some(now);"; crates/mu-core/src/session.rs:970 — "live.last_anti_idle = Some(now);"; crates/mu-core/tests/connection.rs:881 — "assert_eq!(wait_for(&game, start, &NOP_BYTES, 1).await, seconds(&[50]));"; crates/mu-core/tests/connection.rs:890 — "assert_eq!(wait_for(&game, start, ANTI_IDLE, 1).await, seconds(&[50]));"; crates/mu-core/tests/connection.rs:900 — "assert_eq!(wait_for(&game, start, &NOP_BYTES, 1).await, seconds(&[60]));" |  | 3 |
| A reload that turns reconnect off ends the wait | MET | crates/mu-core/src/session.rs:937 — "if waiting && matches!(self.settings.reconnect, Reconnect::Off) {"; crates/mu-core/src/session.rs:1126 — "let Reconnect::Backoff(backoff) = self.settings.reconnect else {"; crates/mu-cli/tests/live_settings.rs:294 — "let slow = "autoconnect = true\\n[reconnect]\\ninitial = 600\\nmax = 600\\n";"; crates/mu-cli/tests/live_settings.rs:315 — "wait_until(BOUND, "the end of the wait", down).await;" |  | 4 |
| A reload records the applied settings | MET | crates/mu-core/src/session.rs:930 — "let applied = settings.world.changes_from(&self.settings.world).live;"; crates/mu-core/src/world/mod.rs:681 — "let live = *charset != old.charset"; crates/mu-core/src/session.rs:946 — ".record(EventKind::Echo, Origin::System, SETTINGS_APPLIED, 0)"; crates/mu-cli/tests/live_settings.rs:174 — "(vec!["who".to_owned()], 1)"; crates/mu-cli/tests/live_settings.rs:118 — "assert_eq!((open.as_str(), game_b.connects(), lines), ("one", 0, 0));"; crates/mu-cli/tests/live_settings.rs:276 — "assert_eq!(lines.count(), 1);" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Each kind of change | crates/mu-cli/tests/world_reload.rs: each_kind_of_change_prints_once | covered | pass | 3 |
| A change is listed once | crates/mu-cli/tests/world_reload.rs: each_kind_of_change_prints_once | covered | pass | 3 |
| A comment is no change | crates/mu-cli/tests/world_reload.rs: a_comment_is_no_change | covered | pass | 3 |
| A changed script | crates/mu-cli/tests/world_reload.rs: a_changed_script | covered | pass | 3 |
| A script and a field | crates/mu-cli/tests/world_reload.rs: a_script_and_a_field | covered | pass | 3 |
| A connected world with a new host and port | crates/mu-cli/tests/world_reload.rs: a_connected_world_with_a_new_host_and_port | covered | pass | 3 |
| A connected world with a new port and a new line break | crates/mu-cli/tests/world_reload.rs: a_connected_world_with_a_new_port_and_a_new_line_break | covered | pass | 3 |
| A disconnected world with a new port | crates/mu-cli/tests/world_reload.rs: a_disconnected_world_with_a_new_port | covered | pass | 3 |
| Every field that can wait | crates/mu-cli/tests/world_reload.rs: each_field_that_can_wait | covered | pass | 3 |
| A world that waits to reconnect | crates/mu-cli/tests/world_reload.rs: a_world_that_waits_to_reconnect_with_a_new_port | covered | pass | 3 |
| A world that is connecting | crates/mu-cli/tests/world_reload.rs: a_connecting_world_with_a_new_port | covered | pass | 3 |
| A rule change during a capture | crates/mu-cli/tests/live_settings.rs: a_rule_change_during_a_capture | covered | pass | 3 |
| Another setting during a capture | crates/mu-cli/tests/live_settings.rs: another_setting_during_a_capture | covered | pass | 3 |
| A new character set | crates/mu-cli/tests/live_settings.rs: a_new_character_set | covered | pass | 4 |
| A new window size | crates/mu-core/tests/telnet_framer.rs: a_new_window_size | covered | pass | 3 |
| The same values | crates/mu-core/tests/telnet_framer.rs: the_same_tune_sends_nothing | covered | pass | 3 |
| NAWS is off | crates/mu-core/tests/telnet_framer.rs: a_new_window_size_with_naws_off | covered | pass | 3 |
| The request | crates/mu-core/tests/telnet_framer.rs: a_new_character_set_asks_the_game | covered | pass | 4 |
| CHARSET is off on the client side | crates/mu-core/tests/telnet_framer.rs: no_request_with_charset_off_on_the_client_side | covered | pass | 4 |
| The game rejects | crates/mu-core/tests/telnet_framer.rs: a_rejection_keeps_the_set_and_gives_a_message | covered | pass | 4 |
| A change while a request is open | crates/mu-core/tests/telnet_framer.rs: a_change_while_a_request_is_open | covered | pass | 4 |
| Both sides ask | crates/mu-core/tests/telnet_framer.rs: both_sides_ask | covered | pass | 4 |
| A rejection while a newer set waits | crates/mu-core/tests/telnet_framer.rs: a_rejection_while_a_newer_set_waits | covered | pass | 4 |
| An add after a hand delete | crates/mu-cli/tests/world_edit.rs: an_add_after_a_hand_delete | covered | pass | 3 |
| An add over a connected world after a hand delete | crates/mu-cli/tests/world_edit.rs: an_add_over_a_connected_world_after_a_hand_delete | covered | pass | 3 |
| A remove after a hand delete | crates/mu-cli/tests/world_edit.rs: remove_a_world_after_a_hand_delete | covered | pass | 3 |
| An add after a remove of a connected world | crates/mu-cli/tests/world_edit.rs: an_add_after_a_remove_of_a_connected_world | covered | pass | 3 |
| An add with the same values after a remove of a connected world | crates/mu-cli/tests/world_edit.rs: an_add_with_the_same_values_after_a_remove_of_a_connected_world | covered | pass | 3 |
| An add with the same values after a reload of a connected world | crates/mu-cli/tests/world_edit.rs: an_add_with_the_same_values_after_a_reload_of_a_connected_world | covered | pass | 3 |
| A connected world with a new port | crates/mu-cli/tests/live_settings.rs: a_connected_world_with_a_new_port | covered | pass | 4 |
| An automatic reconnect takes the new port | crates/mu-cli/tests/live_settings.rs: an_automatic_reconnect_takes_the_new_port | covered | pass | 4 |
| The line break of an open session | crates/mu-cli/tests/live_settings.rs: the_line_break_of_an_open_session | covered | pass | 4 |
| A new port beside a changed script | crates/mu-cli/tests/world_reload.rs: a_new_port_beside_a_changed_script | covered | pass | 4 |
| The name commands of an open session | crates/mu-cli/tests/world_reload.rs: the_name_commands_of_an_open_session | covered | pass | 4 |
| A new line rule | crates/mu-cli/tests/live_settings.rs: a_new_line_rule | covered | pass | 4 |
| A new keepalive | crates/mu-cli/tests/live_settings.rs: a_new_keepalive | covered | pass | 4 |
| A new character set | crates/mu-cli/tests/live_settings.rs: a_new_character_set | covered | pass | 3 |
| A new login waits | crates/mu-core/tests/portal.rs: a_new_login_waits_for_the_next_connect; crates/mu-cli/tests/live_settings.rs: a_new_login_records_no_line | covered | pass | 4 |
| A change of the list for an open session | crates/mu-cli/tests/live_settings.rs: the_line_break_of_an_open_session | covered | pass | 4 |
| A keepalive that a long idle time would pass | crates/mu-core/tests/connection.rs: a_shorter_keepalive_counts_from_the_reload | covered | pass | 3 |
| An anti-idle line that a long idle time would pass | crates/mu-core/tests/connection.rs: a_shorter_anti_idle_counts_from_the_reload | covered | pass | 3 |
| A keepalive with no change | crates/mu-core/tests/connection.rs: a_keepalive_with_no_change_keeps_its_time | covered | pass | 3 |
| A waiting world | crates/mu-cli/tests/live_settings.rs: a_waiting_world_with_reconnect_turned_off | covered | pass | 4 |
| A changed rule | crates/mu-cli/tests/live_settings.rs: a_new_line_rule | covered | pass | 3 |
| Only a new port | crates/mu-cli/tests/live_settings.rs: a_connected_world_with_a_new_port | covered | pass | 3 |
| A disconnected world | crates/mu-cli/tests/live_settings.rs: a_changed_setting_of_a_disconnected_world | covered | pass | 3 |
| Only a new login of a disconnected world | crates/mu-cli/tests/live_settings.rs: a_changed_setting_of_a_disconnected_world | covered | pass | 3 |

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
- exit 0: `cargo nextest run -p mu-core --test telnet_framer --locked -E 'test(=at_most_one_request_is_open)'`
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
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_shorter_keepalive_counts_from_the_reload)'`
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_shorter_anti_idle_counts_from_the_reload)'`
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_keepalive_with_no_change_keeps_its_time)'`
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=a_waiting_world_with_reconnect_turned_off)'`
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=a_changed_setting_of_a_disconnected_world)'`
- exit 0: `cargo nextest run -p mu-core --test telnet_framer --locked -E 'test(=an_accepted_game_request_closes_the_request_of_the_client)'`

## Dropped

None.

## Lens notes

- verify: R-19 and R-21 are fixed at head: the REQUEST arm of TelnetFramer::subnegotiation takes `asked` when it accepts a game request (framer.rs:394), so a later retune sends a new request. an_accepted_game_request_closes_the_request_of_the_client (telnet_framer.rs:662) fails without the take, and its first assert fails without the `crossed` swallow (framer.rs:421).
- verify: The I4 property test at_most_one_request_is_open (telnet_framer.rs:699) now models an accepted game request as closing the open request, keeps its own model of `open` and `crossed`, and does not call framer code to compute the expected state.
- verify: unlisted-edge: the `crossed` flag assumes the game answers a client request that crossed its own with REJECTED (framer.rs:420-421). A game that answers the crossed request with ACCEPTED after a retune would close the newer request with the old answer; a game that never answers it would swallow the next real REJECTED and leave `asked` open. No scenario covers it and Not covered of design.md does not list it; RFC 2066 text on crossed requests is not in the repository, so I could not confirm which answer a compliant game sends.
- verify: Retry rows R-5, R-20, R-22 and R-23 belong to the requirements of batch 2 or to requirements outside this retry, so this batch did not read them.
- verify: R-5 is gone: Settings::apply_live keeps the login of the open connection in the name settings (session.rs:303-306), changes_from counts login as waiting and not live (world/mod.rs:681-698), and a_new_login_records_no_line asserts no applied line and an unchanged list count.
- verify: R-22 is gone: a_new_login_records_no_line now compares the count of the list changes before and after the reload (live_settings.rs:257-261). Router::changed bumps that count on each publish (registry.rs:95-96), so a session that published the new login fails the test.
- verify: R-20 and R-23 are gone: the test now sets reconnect.initial = 600 and max = 600 (live_settings.rs:294). Exponential::wait never goes below the base (world/mod.rs:412-418), so the next attempt comes after BOUND, and only the check in on_replace (session.rs:936-940) gives disconnected in time.
- verify: R-19 and R-21 belong to the requirement 'The telnet framer asks the game for a new character set', which another batch grades. This batch did not read them.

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

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/src/config_verb.rs | 7245232d8b5c8b9c99eb6119c4d084d9778f6cdf |
| crates/mu-cli/src/server.rs | e60aa61231c8627eaa7a4dd3e46742ac0566d42a |
| crates/mu-cli/src/world.rs | 09c95dcac52436c7712268936e6ff489d6589401 |
| crates/mu-cli/tests/live_settings.rs | cada59e94139ccc077f4af5a8371e1117170c3c5 |
| crates/mu-cli/tests/script_watch.rs | 39bf022098d18bf84b862d01143f9b2ef3343956 |
| crates/mu-cli/tests/support/mod.rs | 163ae528eace51ae908738e81c2c04aca761e215 |
| crates/mu-cli/tests/world_config.rs | 86af434f35e2e59f0fceeb07414b943586c5e9f6 |
| crates/mu-cli/tests/world_edit.rs | d92ca25831c4b87e1b00e60a2680399b0960a559 |
| crates/mu-cli/tests/world_reload.rs | e963afcdddb54cc1fd9462d7dc16276fc236c09f |
| crates/mu-client/src/lib.rs | e79591a4aa9bb8bfcd6f47d529da2a6ce3a0c6a0 |
| crates/mu-config/src/entries.rs | c91eb0d8f86c4320e5251df88d6692912d2b6004 |
| crates/mu-config/src/layout/step.rs | c4cfc735f1cc161433ab21c0c3fd350d1183ec87 |
| crates/mu-config/src/stream.rs | 6826f82636db9cf89625939061bdda688bbccbc1 |
| crates/mu-config/tests/stream.rs | 90143cbf87302d01b62e480356b86785c7eebaa3 |
| crates/mu-core/src/command.rs | 6eff9b55488eaf185e2874f15f0f11da2925cd07 |
| crates/mu-core/src/error.rs | 85ae1d2d05ebdbd25430fd8702ee16acdca4393d |
| crates/mu-core/src/framer.rs | 2aa421632b6f3eb07f745c33f6bbd72c2629403f |
| crates/mu-core/src/journal/file.rs | 27f8eb153af42a1837f1e402d08e87f1cdbc1a26 |
| crates/mu-core/src/lib.rs | aaf3ed414941ab6fa538aa39acdaf6afe61e31a0 |
| crates/mu-core/src/player_names.rs | caf267220e0cf9172313503b3d230f5100f2f265 |
| crates/mu-core/src/portal.rs | e57223ae03c63650bd1524d4cf996bd69ed8146f |
| crates/mu-core/src/rules.rs | 14b22010fee829cfc62589d8acef78e467b3c8cf |
| crates/mu-core/src/session.rs | 246577a76c8ccf5b453cb45b8df5f2f67eed26ee |
| crates/mu-core/src/who.rs | ff8da66c3f76476e4cbf8d04a184a6d67b42820a |
| crates/mu-core/src/world/builtin.rs | 88894b478fc3ec6190cc3c6ded08c70781a9e408 |
| crates/mu-core/src/world/check.rs | 4b3e7f9ef298309e9c7b5cd73cf225e6bb4714ad |
| crates/mu-core/src/world/layer.rs | c7eccee084e4cb79574c825c313172838e24d990 |
| crates/mu-core/src/world/mod.rs | 17c3c5a05920a9dbeba28becf622044b16a0559b |
| crates/mu-core/src/world/names.rs | 00a4e9bd99ff8d1df8264243dda96e6af411b3cf |
| crates/mu-core/src/world/resolve.rs | 2e439c1be02b90be8e3c7a279910abedbc875779 |
| crates/mu-core/src/world/types/aresmush.toml | 3fccf3d861d5402251f775bc41bf68e6d85b8573 |
| crates/mu-core/src/world/types/evennia.toml | 0418f94518052a27b57eee65af5c518531050e4b |
| crates/mu-core/src/world/types/pennmush.toml | d17ff114ac3740fa9852d60a8d2ef1efbb4a3f0f |
| crates/mu-core/src/world/types/rhostmush.toml | 56179f25e25cdb0c92c537325839421ee24fa4d8 |
| crates/mu-core/src/world/types/tinymux.toml | def6534d8b14ccdfc03a39eff8399c4bf1778cd6 |
| crates/mu-core/tests/connection.rs | 7b95374d7cdfa0b491fe952648bcc0c8aeceb8a8 |
| crates/mu-core/tests/player_list.rs | 9e06a44a40d58e92beb2fa0af2f5cbbd7c38c679 |
| crates/mu-core/tests/portal.rs | 77285b9851b9127f60908dc0e1314f24ba9270f2 |
| crates/mu-core/tests/scripts.rs | 0618f93c46c3d7da9b35b1fdb1769bf1070f3cde |
| crates/mu-core/tests/telnet_framer.rs | 250b8ea99534b21f352d9b52b0ead88221026bd8 |
| crates/mu-proto/proto/mu/v1/portal.proto | 9b685ad6698ee816eaa97f18292361158616303f |
| crates/mu-server/src/convert.rs | 0b460737946ec59f464a01611fb0edfb45941679 |
| crates/mu-server/src/host.rs | 3952314d32bc1bfe7dc0bb2212e31e799000954f |
| crates/mu-server/src/service.rs | c7b9826f63c8477fbffa4d465943bc67f8d0ebc4 |
| crates/mu-server/src/store.rs | 42038df961e7956c6a87d3e9cd3da010c7b6acbb |
| crates/mu-server/src/store/worlds.rs | ca9da7f68271b0feb5d713fd4611b2f6b0247055 |
| crates/mu-tui/src/names.rs | 87920632726e3bc74312eef2f6da1ee140cace6d |
| crates/mu-tui/src/registry.rs | 04589d6840bb3bcb9850d24c81758dd144640588 |
| crates/mu-tui/src/run.rs | fe10415899ee70769477129edacc52267df71086 |
| crates/mu-tui/src/update.rs | 8b3462dd524e36e411e6110c637b9fdf3fd35ea0 |
| crates/mu-tui/tests/app.rs | 84eb79db5c7030ba2cf796d0748c2deeac0f3d53 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | dcd749fd4191589909740ae2319e7d1f830df2f7 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | b6f8e81781e738b5903756e3898f47f89b3a54d6 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_palette.snap | 41e136acb6a808b8517db2a1dc857a645ed2c413 |
| docs/src/content/docs/architecture/server-and-clients.mdx | 44164f9f13b42baa81a7516ca5c36edcce0959fc |
| docs/src/content/docs/decisions/configuration-ownership.md | be3d0cecd03edb6973936d6caa3e25bcbb6581e4 |
| docs/src/content/docs/guides/configuration.md | 1a498b0cc48427d53a5e35b8f1f5e916c81847fa |
| openspec/changes/live-settings-reload/.openspec.yaml | 5259ffda36b7e8113caabe2b7aabd747127ec172 |
| openspec/changes/live-settings-reload/clarify.md | 4df1a4bb0ed9be39c853afc0be8036f87c5626c2 |
| openspec/changes/live-settings-reload/design.md | 81afa693e723f960497319be6c9257d2ad6b1615 |
| openspec/changes/live-settings-reload/proposal.md | 4b0f341a265d6ebea737a188fde010343d054fef |
| openspec/changes/live-settings-reload/specs/config-store/spec.md | 87095c75a8c927584c9262f81e36042decf554b0 |
| openspec/changes/live-settings-reload/specs/line-rules/spec.md | a329c938b80dbe5d0eefd76c7f0fa1e3be80acce |
| openspec/changes/live-settings-reload/specs/telnet-protocol/spec.md | 65a3388a73a92d0d29d7c13f19b0e7bbf094cf1a |
| openspec/changes/live-settings-reload/specs/world-editing/spec.md | 3534dc583c11d28295a0f51317bee5d49f365736 |
| openspec/changes/live-settings-reload/specs/world-sessions/spec.md | 1113ff90d0e2490fa86921f4189986c3c9f120ab |
| openspec/changes/live-settings-reload/tasks.md | sha256:ce751acd5749ace5b1db518335cde4602008a028f4de52f28eda411c2cbffc6a |
| openspec/changes/who-player-names/.openspec.yaml | 38b5d3363e10c61ef6c27e5b1ce6eb1b2edfc6af |
| openspec/changes/who-player-names/clarify.md | 3c5999e20a2b2a6601e76f7995ffaf5e3604915c |
| openspec/changes/who-player-names/design.md | 647c916edc1d75e4349f53fbe8d809e8a595b696 |
| openspec/changes/who-player-names/proposal.md | 69ab58cc607174ff260ddb9e10381a5188f66016 |
| openspec/changes/who-player-names/review.md | e2acec4468650f6e6a4ac2fdd42315c0a0d701e3 |
| openspec/changes/who-player-names/specs/line-rules/spec.md | d476275f89bdfd9a46c8bb87803a42af8edbd900 |
| openspec/changes/who-player-names/specs/player-names/spec.md | 70e67af95cb27ac80d5d0e8c2306877576115a4c |
| openspec/changes/who-player-names/tasks.md | 7f1e6148ad5b3e3510e5d0f4b26a0bddd6e246d4 |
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
