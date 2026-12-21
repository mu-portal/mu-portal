---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-21T16:03:28+00:00
head: 4cdf1b5656633e4222899c20aef4c672f827b466
round: 3
next_id: 13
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
| R-11 | verify | blocker | in-change | The requirement says that each `Connect` call starts k again. The code clears the count only for a call that starts a connect. After 5 failed connects, a `Connect` whose read of the secret fails, or one sent while an attempt is connecting, leaves k, so the next refused connect waits up to 60 seconds and not 1. | specs/world-connection/spec.md > Requirement: The wait before each attempt grows — "A `Connect` call, a stable connection and a failed read of the secret SHALL start `k` again." | Correct the sentence of the spec, not the code: write "A `Connect` call that starts a connect, a stable connection and a failed read of the secret SHALL start `k` again." This agrees with D3 and with the requirement "The waits after a failed read of the secret". The test `connect_during_a_wait` then covers it. |  | severity? should-fix 0.77 | unmet-requirement |
| R-12 | verify | blocker | in-change | the requirement 'The wait before each attempt grows' is PARTIAL: Both scenarios hold, and so do the formula, the reset by a failed read and the reset by a stable connection. The code breaks "A `Connect` call, a stable connection and a failed read of the secret SHALL start `k` again." for one input: a world after 5 failed connects gets a `Connect` call whose read of the secret fails. k stays at 5, so the next refused connect waits as attempt 6 and not as attempt 1. The code follows D3, so the sentence of the spec is what to correct (ver-1). | review > requirement — "The wait before each attempt grows" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 0996034705a13fefe85de36e4a1bf0978a592103 | 7430d5c1fc22cdc609c506ce6763ba3bb24345968c47e7ccf787da4bfd283737 | 37aea1d92eb7 | changes-requested | 10 | 0 | 0 | 0 |  |
| 2 | plan | check | 4db26dae09c10666c9c50c0bb810ce142cc1fe05 | 5a15f5b55b66c41a98f915505b6db3ca22f4fce0daa981d8f3e180b3726136e5 | a69c8f066f31 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 4cdf1b5656633e4222899c20aef4c672f827b466 | 0921dd7ffc9c852dd3e77afad03a49805cc45e097d2dce32b5ceeaf2e29c08e7 | a69c8f066f31 | changes-requested | 2 | 0 | 0 | 10 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The quit pattern is a regex | MET | crates/mu-core/src/world/mod.rs:414 — "check::name_pattern("quit_pattern", text, false).map(Self)"; crates/mu-core/src/world/resolve.rs:564 — "text.filter(\|text\| !text.is_empty())"; crates/mu-core/src/session.rs:377 — "self.quit_pattern.clone_from(quit_pattern);"; crates/mu-cli/tests/world_config.rs:1213 — "fails_naming(&config.list(), &["games/alpha.toml", "quit_pattern"]);"; crates/mu-cli/tests/world_config.rs:1224 — ""quit_pattern = \\"^(QUIT\|LOGOUT)$\\"","; crates/mu-cli/tests/world_config.rs:1233 — "assert!(!text.contains("quit_pattern"), "{text}");"; crates/mu-cli/tests/live_settings.rs:333 — "Some(WorldState::WORLD_STATE_DISCONNECTED)" |  | 3 |
| Each built-in type sets a quit pattern | MET | crates/mu-core/src/world/types/tinymux.toml:3 — "quit_pattern = '(?i)^quit$'"; crates/mu-core/src/world/types/aresmush.toml:2 — "quit_pattern = '(?i)^quit$'"; crates/mu-core/src/world/types/evennia.toml:2 — "quit_pattern = '(?i)^quit$'"; crates/mu-cli/tests/world_config.rs:1264 — "has_line_from(&text, "quit_pattern = \\"(?i)^quit$\\"", origin);" |  | 3 |
| Built-in types set only quirks and line rules | MET | crates/mu-core/src/world/layer.rs:449 — "quit_pattern: Option<String>,"; crates/mu-core/src/world/resolve.rs:132 — "format!("{name} is the name of a built-in type"),"; crates/mu-core/tests/world_config.rs:450 — "assert_eq!(rest, LayerFields::default(), "{}", layer.origin);"; crates/mu-core/tests/world_config.rs:492 — "assert!(!seen.contains(&next), "{name}: a loop through {next}");"; crates/mu-cli/tests/world_config.rs:2022 — "has_line(&succeeds(&config.show("alpha/aria")), "columns = 100");"; crates/mu-cli/tests/world_config.rs:2028 — "fails_naming(&config.list(), &["types/tinymux.toml", "tinymux"]);"; crates/mu-cli/tests/world_config.rs:1275 — "has_line(&text, "line_break = \\"%r\\"");" |  | 3 |
| The tables and arrays of a layer | MET | crates/mu-core/src/world/layer.rs:253 — "/// The factor between two waits after failed reads of the secret."; crates/mu-core/src/world/layer.rs:256 — "/// The cap of each wait after a failed read of the secret, in seconds."; crates/mu-core/src/world/layer.rs:379 — "#[serde(deny_unknown_fields)]"; crates/mu-cli/tests/world_config.rs:526 — "fails_naming(&config.list(), &["games/alpha.toml", field]);"; crates/mu-cli/tests/world_config.rs:1394 — "fails_naming(&config.list(), &["games/alpha.toml", "keepalive.command"]);"; crates/mu-cli/tests/world_config.rs:485 — "has_line(tls, "enabled = true # global.toml");"; crates/mu-cli/tests/world_config.rs:1861 — "fails_naming(&config.list(), &["games/alpha.toml", "scripts"]);"; crates/mu-cli/tests/world_config.rs:898 — "fails_naming(&with_names(line).list(), &["games/alpha.toml", field]);"; crates/mu-cli/tests/world_config.rs:1711 — "fails_naming(&config.list(), &["games/alpha.toml", "rules: "]);"; crates/mu-cli/tests/world_config.rs:1759 — "fails_naming(&config.list(), &["games/alpha.toml", field]);"; crates/mu-core/tests/world_config.rs:401 — "assert_eq!(waits, [1, 3, 9, 27, 50]);" |  | 3 |
| Each value is in its range | MET | crates/mu-core/src/world/check.rs:406 — "1..=MAX_SECRET_FACTOR,"; crates/mu-core/src/world/check.rs:411 — "fields.secret_max,"; crates/mu-core/src/world/check.rs:416 — "if value.is_some_and(\|value\| !range.contains(&value)) {"; crates/mu-cli/tests/world_config.rs:560 — "("reconnect.secret_factor", 10),"; crates/mu-cli/tests/world_config.rs:569 — "fails_naming(&config.list(), &["games/alpha.toml", field]);"; crates/mu-cli/tests/world_config.rs:631 — "fails_naming(&config.list(), &["games/alpha.toml", "reconnect.attempts"]);"; crates/mu-cli/tests/world_config.rs:1608 — "fails_naming(&config.list(), &["games/alpha.toml", "match_kib"]);" |  | 3 |
| The connection fields have defaults | MET | crates/mu-core/src/world/mod.rs:500 — "const SECRET_FACTOR: u32 = 4;"; crates/mu-core/src/world/mod.rs:503 — "const SECRET_MAX: u32 = 600;"; crates/mu-core/src/world/resolve.rs:320 — "secret_factor: Some(defaults.reconnect.secret_factor()),"; crates/mu-cli/src/world.rs:628 — ""reconnect.secret_factor" => i64::from(backoff?.secret_factor()).into(),"; crates/mu-cli/tests/world_config.rs:1569 — "("reconnect", "secret_factor = 4 # default"),"; crates/mu-cli/tests/world_config.rs:1570 — "("reconnect", "secret_max = 600 # default")," |  | 3 |
| A failed read of the secret gets more attempts | MET | crates/mu-core/src/session.rs:1382 — "self.failed = self.failed.saturating_add(1);"; crates/mu-core/src/secret.rs:195 — "Self::TimedOut(_) \| Self::Store { .. } => false,"; crates/mu-core/tests/connection.rs:1118 — "assert!(texts[2].contains("3 attempts"), "{texts:?}");"; crates/mu-cli/tests/connection.rs:359 — "assert!(failed.text.contains("item not found"), "{}", failed.text);" |  | 3 |
| The waits after a failed read of the secret | MET | crates/mu-core/src/session.rs:1344 — "FailureKind::Secret => backoff.secret_wait(count, draw),"; crates/mu-core/src/world/mod.rs:586 — "self.waits(self.secret_max)"; crates/mu-core/tests/connection.rs:1158 — "assert!(starts_at(wait, base), "read {read} waited {wait:?}");"; crates/mu-core/tests/world_config.rs:401 — "assert_eq!(waits, [1, 3, 9, 27, 50]);" |  | 3 |
| The event of a failed read names the next attempt | MET | crates/mu-core/src/session.rs:1389 — "text.push_str(", and the next attempt is in ");"; crates/mu-core/src/session.rs:2232 — "assert_eq!(texts, ["119 s", "2 min", "2 min", "3 min", "10 min"]);"; crates/mu-core/tests/connection.rs:1216 — "texts[0].ends_with("the next attempt is in 1 s")," |  | 3 |
| A command ends a read of the secret at a reconnect | MET | crates/mu-core/src/session.rs:785 — "Conn::Reading { read } => Step::Secret(read.await),"; crates/mu-core/src/session.rs:1527 — "let password = self.read_secret().await.map_err(\|failure\| failure.error)?;"; crates/mu-core/tests/connection.rs:1297 — "assert_eq!((start.elapsed(), store.ended()), (Duration::ZERO, 1));"; crates/mu-core/tests/connection.rs:1315 — "assert_eq!(start.elapsed(), Duration::from_secs(60));" |  | 3 |
| A close after a quit command is a wish of the player | MET | crates/mu-core/src/session.rs:1318 — "matches!(cause, Cause::Closed \| Cause::Lost) && quit.is_some_and(Quit::explains_an_end);"; crates/mu-core/src/session.rs:1477 — "live.quit = Some(Quit::Writing);"; crates/mu-core/tests/connection.rs:1438 — "(state_after_quit(10).await, state_after_quit(11).await),"; crates/mu-cli/tests/connection.rs:387 — "assert_eq!(game.connects(), 1);" |  | 3 |
| A quit pattern that fails counts as no match | MET | crates/mu-core/src/session.rs:2132 — "let (written, error) = self.write_player_line(&text, depth).await;"; crates/mu-core/src/player_names.rs:186 — "guard.turn_off(subject);"; crates/mu-core/tests/connection.rs:1546 — "assert_eq!(errors.len(), 1, "{errors:#?}");"; crates/mu-core/tests/connection.rs:1572 — "EventKind::Disconnected," |  | 3 |
| A reconnect stops when the secret is gone | MET | crates/mu-core/src/session.rs:1365 — "Err(failure) if failure.needs_person => Err(failure.error),"; crates/mu-server/src/secrets.rs:307 — "if error.needs_person() {"; crates/mu-core/tests/connection.rs:1251 — "assert_eq!(state(&portal), WorldState::Disconnected, "{texts:?}");"; crates/mu-server/src/secrets.rs:930 — "assert_eq!((error.needs_person(), runs), (true, 0), "{error}");" |  | 3 |
| A world reconnects after a drop | MET | crates/mu-core/src/session.rs:1319 — "if wished \|\| !cause.reconnects() {"; crates/mu-core/src/session.rs:1365 — "Err(failure) if failure.needs_person => Err(failure.error),"; crates/mu-core/src/session.rs:1301 — "\|\| self.parts.stopped.load(Ordering::Acquire);"; crates/mu-core/src/connection.rs:83 — "!matches!(self, Self::Requested(_) \| Self::Journal \| Self::Refused)"; crates/mu-cli/tests/connection.rs:281 — "assert_state(&session, WorldState::WORLD_STATE_RECONNECTING).await;"; crates/mu-cli/tests/connection.rs:302 — "assert_eq!(game.connects(), 1);"; crates/mu-cli/tests/connection.rs:314 — "assert_state(&session, WorldState::WORLD_STATE_DISCONNECTED).await;"; crates/mu-cli/tests/tls.rs:448 — "assert_state(&session, WorldState::WORLD_STATE_DISCONNECTED).await;"; crates/mu-cli/tests/tls.rs:475 — "assert_state(&session, WorldState::WORLD_STATE_DISCONNECTED).await;"; crates/mu-cli/tests/connection.rs:385 — "assert_state(&session, WorldState::WORLD_STATE_DISCONNECTED).await;" |  | 3 |
| The wait before each attempt grows | PARTIAL | crates/mu-core/src/session.rs:1334 — "Some((last, count)) if last == kind => count.saturating_add(1),"; crates/mu-core/src/session.rs:1527 — "let password = self.read_secret().await.map_err(\|failure\| failure.error)?;"; crates/mu-core/src/world/mod.rs:475 — ".checked_pow(attempt.saturating_sub(1))"; crates/mu-core/tests/connection.rs:526 — "assert!(within_bounds(wait, k), "attempt {k} waited {wait:?}");"; crates/mu-core/tests/connection.rs:1173 — "assert!(is_first(wait), "{wait:?}");"; crates/mu-core/src/world/mod.rs:1141 — "proptest::prop_assert!(top > 0.15, "the extra time reached only {top}");" | Both scenarios hold, and so do the formula, the reset by a failed read and the reset by a stable connection. The code breaks "A `Connect` call, a stable connection and a failed read of the secret SHALL start `k` again." for one input: a world after 5 failed connects gets a `Connect` call whose read of the secret fails. k stays at 5, so the next refused connect waits as attempt 6 and not as attempt 1. The code follows D3, so the sentence of the spec is what to correct (ver-1). | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A pattern that does not compile | crates/mu-cli/tests/world_config.rs: a_quit_pattern_that_does_not_compile | covered | pass | 3 |
| A character replaces the pattern of the type | crates/mu-cli/tests/world_config.rs: a_character_replaces_the_quit_pattern | covered | pass | 3 |
| An empty pattern turns the pattern of the type off | crates/mu-cli/tests/world_config.rs: an_empty_quit_pattern | covered | pass | 3 |
| A world with no built-in type | crates/mu-cli/tests/world_config.rs: a_world_with_no_quit_pattern | covered | pass | 3 |
| A reload gives an open session a new pattern | crates/mu-cli/tests/live_settings.rs: a_new_quit_pattern | covered | pass | 3 |
| The quit pattern of each built-in type | crates/mu-cli/tests/world_config.rs: the_quit_pattern_of_each_built_in_type | covered | pass | 3 |
| Each built-in type reads as quirks | crates/mu-core/tests/world_config.rs: built_in_types_hold_only_quirks_rules_and_scripts | covered | pass | 3 |
| A global preference is not hidden by a type | crates/mu-cli/tests/world_config.rs: global_preference_is_not_hidden_by_a_type | covered | pass | 3 |
| A user type with a built-in name | crates/mu-cli/tests/world_config.rs: user_type_with_a_built_in_name | covered | pass | 3 |
| A built-in type that extends another | crates/mu-cli/tests/world_config.rs: built_in_type_that_extends_another | covered | pass | 3 |
| A built-in type extends only a built-in type | crates/mu-core/tests/world_config.rs: built_in_type_extends_only_a_built_in_type | covered | pass | 3 |
| An unknown mode | crates/mu-cli/tests/world_config.rs: unknown_mode | covered | pass | 3 |
| A keepalive command | crates/mu-cli/tests/world_config.rs: a_keepalive_command_is_an_error | covered | pass | 3 |
| A pin from the game and TLS from the global layer | crates/mu-cli/tests/world_config.rs: pin_from_the_game_and_tls_from_the_global_layer | covered | pass | 3 |
| A scripts array in a layer file | crates/mu-cli/tests/world_config.rs: a_scripts_array_in_a_layer_file | covered | pass | 3 |
| A wrong names table | crates/mu-cli/tests/world_config.rs: a_wrong_names_table | covered | pass | 3 |
| An array of rules | crates/mu-cli/tests/world_config.rs: an_array_of_rules | covered | pass | 3 |
| A wrong disable table | crates/mu-cli/tests/world_config.rs: a_wrong_disable_table | covered | pass | 3 |
| The edges of each range | crates/mu-cli/tests/world_config.rs: edges_of_each_range | covered | pass | 3 |
| The edges of the attempts | crates/mu-cli/tests/world_config.rs: edges_of_the_attempts | covered | pass | 3 |
| The edges of match_kib | crates/mu-cli/tests/world_config.rs: the_edges_of_match_kib | covered | pass | 3 |
| The defaults | crates/mu-cli/tests/world_config.rs: connection_defaults | covered | pass | 3 |
| A store that cannot be reached for a moment | crates/mu-core/tests/connection.rs: a_store_that_fails_for_a_moment | covered | pass | 3 |
| An op that fails at a reconnect | crates/mu-cli/tests/connection.rs: an_op_that_fails_at_a_reconnect | covered | pass | 3 |
| A read that runs out of time | crates/mu-core/tests/connection.rs: a_read_that_runs_out_of_time | covered | pass | 3 |
| The last attempt is a failed read | crates/mu-core/tests/connection.rs: the_last_attempt_is_a_failed_read | covered | pass | 3 |
| Failed reads and failed connects share the limit | crates/mu-core/tests/connection.rs: failed_reads_and_connects_share_the_limit | covered | pass | 3 |
| The waits with the defaults | crates/mu-core/tests/connection.rs: the_secret_waits_with_the_defaults | covered | pass | 3 |
| A first wait over the cap of a failed read | crates/mu-core/src/world/mod.rs: the_first_secret_wait_over_the_cap | covered | pass | 3 |
| The largest values | crates/mu-core/src/world/mod.rs: the_largest_secret_waits | covered | pass | 3 |
| A failed connect after failed reads | crates/mu-core/tests/connection.rs: a_failed_connect_after_failed_reads | covered | pass | 3 |
| A failed read after failed connects | crates/mu-core/tests/connection.rs: a_failed_read_after_failed_connects | covered | pass | 3 |
| A failed read after a Connect call | crates/mu-core/tests/connection.rs: a_failed_read_after_a_connect_call | covered | pass | 3 |
| The values of a layer | crates/mu-core/tests/world_config.rs: the_secret_waits_of_a_layer | covered | pass | 3 |
| A short and a long wait | crates/mu-core/tests/connection.rs: the_event_names_the_next_attempt | covered | pass | 3 |
| The edge between seconds and minutes | crates/mu-core/src/session.rs: the_text_of_a_wait | covered | pass | 3 |
| Disconnect during a read | crates/mu-core/tests/connection.rs: disconnect_during_a_read | covered | pass | 3 |
| Connect during a read | crates/mu-core/tests/connection.rs: connect_during_a_read | covered | pass | 3 |
| Connect during a read, with a store that fails | crates/mu-core/tests/connection.rs: connect_during_a_read_with_a_store_that_fails | covered | pass | 3 |
| A send during a read | crates/mu-core/tests/connection.rs: send_during_a_read | covered | pass | 3 |
| The end of an attempt during a read | crates/mu-core/tests/connection.rs: a_removed_world_during_a_read, a_stop_during_a_read, reconnect_off_during_a_read | covered | pass | 3 |
| New settings during a read | crates/mu-core/tests/connection.rs: new_settings_during_a_read | covered | pass | 3 |
| The player quits | crates/mu-cli/tests/connection.rs: quit_does_not_reconnect | covered | pass | 3 |
| The edge of the time | crates/mu-core/tests/connection.rs: the_edge_of_the_quit_time | covered | pass | 3 |
| Another line after the quit command | crates/mu-core/tests/connection.rs: a_line_after_the_quit_command | covered | pass | 3 |
| Later lines and the time | crates/mu-core/tests/connection.rs: later_lines_and_the_quit_time | covered | pass | 3 |
| A line that only holds the word | crates/mu-core/tests/connection.rs: a_line_that_only_holds_quit | covered | pass | 3 |
| An alias of a script | crates/mu-core/tests/scripts.rs: an_alias_quits | covered | pass | 3 |
| A script that changes the quit command | crates/mu-core/tests/scripts.rs: a_script_changes_the_quit_command | covered | pass | 3 |
| A handler quits | crates/mu-core/tests/scripts.rs: a_handler_quits | covered | pass | 3 |
| The connection is lost after the quit command | crates/mu-core/tests/connection.rs: a_quit_whose_write_fails | covered | pass | 3 |
| The write of the quit command hangs | crates/mu-core/tests/connection.rs: a_quit_whose_write_hangs | covered | pass | 3 |
| A line of the server is no quit command | crates/mu-core/tests/connection.rs: an_anti_idle_quit_reconnects | covered | pass | 3 |
| A world with no quit pattern | crates/mu-core/tests/connection.rs: a_world_with_no_quit_pattern_reconnects | covered | pass | 3 |
| A quit command on an earlier connection | crates/mu-core/tests/connection.rs: a_quit_on_an_earlier_connection | covered | pass | 3 |
| A pattern over the limit of steps | crates/mu-core/tests/connection.rs: a_quit_pattern_over_the_limit, the_error_of_a_quit_pattern_follows_the_write | covered | pass | 3 |
| A secret that is gone at a reconnect | crates/mu-core/tests/connection.rs: secret_gone_at_reconnect_stops | covered | pass | 3 |
| Each cause that only the user can repair | crates/mu-core/tests/connection.rs: each_cause_that_a_person_must_repair_stops | covered | pass | 3 |
| A token of 1Password that cannot be used | crates/mu-server/src/secrets.rs: a_token_that_cannot_be_used_needs_a_person | covered | pass | 3 |
| The token of 1Password is gone at a reconnect | crates/mu-cli/tests/secret_verb.rs: the_token_is_gone_at_a_reconnect | covered | pass | 3 |
| The game closes the connection | crates/mu-cli/tests/connection.rs: game_close_reconnects | covered | pass | 3 |
| The player disconnects | crates/mu-cli/tests/connection.rs: player_disconnect_does_not_reconnect | covered | pass | 3 |
| Reconnect off | crates/mu-cli/tests/connection.rs: reconnect_off_stays_disconnected | covered | pass | 3 |
| A refused certificate | crates/mu-cli/tests/tls.rs: refused_certificate_does_not_reconnect | covered | pass | 3 |
| A TLS host that is not a valid server name | crates/mu-cli/tests/tls.rs: bad_host_does_not_reconnect | covered | pass | 3 |
| The waits of a game that refuses every connect | crates/mu-core/tests/connection.rs: waits_grow_until_the_last_attempt | covered | pass | 3 |
| The extra time at its cap | crates/mu-core/src/world/mod.rs: extra_time_reaches_its_cap | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-core -p mu-cli --locked -E 'test(/secret_wait|first_secret|edges_of_each_range|connection_defaults|waits_grow/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core -p mu-cli --locked -E 'test(/quit_pattern|built_in_types_hold/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/secrets/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/during_a_read/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/at_a_reconnect/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/quit/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/quit/)'` (round 3)
- exit 0: `ls .changes/unreleased` (round 3)
- exit 0: `mise run check` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test connection --locked -E 'test(=an_op_that_fails_at_a_reconnect)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test connection --locked -E 'test(=game_close_reconnects)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test connection --locked -E 'test(=player_disconnect_does_not_reconnect)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test connection --locked -E 'test(=quit_does_not_reconnect)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test connection --locked -E 'test(=reconnect_off_stays_disconnected)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=a_new_quit_pattern)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --locked -E 'test(=the_token_is_gone_at_a_reconnect)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=bad_host_does_not_reconnect)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=refused_certificate_does_not_reconnect)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_character_replaces_the_quit_pattern)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_keepalive_command_is_an_error)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_quit_pattern_that_does_not_compile)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_scripts_array_in_a_layer_file)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_world_with_no_quit_pattern)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_wrong_disable_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_wrong_names_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_array_of_rules)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_empty_quit_pattern)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=built_in_type_that_extends_another)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=connection_defaults)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=edges_of_each_range)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=edges_of_the_attempts)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=global_preference_is_not_hidden_by_a_type)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pin_from_the_game_and_tls_from_the_global_layer)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_match_kib)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_quit_pattern_of_each_built_in_type)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=unknown_mode)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=user_type_with_a_built_in_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/::the_text_of_a_wait$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/::extra_time_reaches_its_cap$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/::the_first_secret_wait_over_the_cap$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/::the_largest_secret_waits$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_failed_connect_after_failed_reads)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_failed_read_after_a_connect_call)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_failed_read_after_failed_connects)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_line_after_the_quit_command)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_line_that_only_holds_quit)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_quit_on_an_earlier_connection)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_quit_pattern_over_the_limit)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_quit_whose_write_fails)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_quit_whose_write_hangs)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_read_that_runs_out_of_time)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_removed_world_during_a_read)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_stop_during_a_read)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_store_that_fails_for_a_moment)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_world_with_no_quit_pattern_reconnects)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=an_anti_idle_quit_reconnects)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=connect_during_a_read)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=connect_during_a_read_with_a_store_that_fails)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=disconnect_during_a_read)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=each_cause_that_a_person_must_repair_stops)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=failed_reads_and_connects_share_the_limit)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=later_lines_and_the_quit_time)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=new_settings_during_a_read)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=reconnect_off_during_a_read)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=secret_gone_at_reconnect_stops)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=send_during_a_read)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=the_edge_of_the_quit_time)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=the_error_of_a_quit_pattern_follows_the_write)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=the_event_names_the_next_attempt)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=the_last_attempt_is_a_failed_read)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=the_secret_waits_with_the_defaults)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=waits_grow_until_the_last_attempt)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_handler_quits)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_script_changes_the_quit_command)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=an_alias_quits)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=built_in_type_extends_only_a_built_in_type)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=built_in_types_hold_only_quirks_rules_and_scripts)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=the_secret_waits_of_a_layer)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/::a_token_that_cannot_be_used_needs_a_person$/)'` (round 3)

## Dropped

None.

## Lens notes

- verify: The requirement "Built-in types set only quirks and line rules" lists names.commands and names.patterns only, but each built-in type also sets names.who and names.pages, and tinymux, aresmush and evennia set names.reply. Other live requirements demand that ("The type `tinymux` SHALL set `names.reply`" in openspec/specs/world-config/spec.md, and names.who in openspec/specs/player-names/spec.md), and the gap is in the main spec before this change. So the code gives the right result and the grade stays MET. The delta restates the sentence, so the author can add the three names there.
- verify: The requirement "The tables and arrays of a layer" does not name the table quote or the names fields who, reply and pages, which other live requirements define. The main spec has the same gap before this change, so it lowers no grade.
- verify: The test a_new_quit_pattern sets the pattern `^logout$` in the character file, where the scenario sets `^bye$` in the game file. The path through the reload and the open session is the same, and the pattern of tinymux does not match `logout`, so the test fails without the reload of the pattern.
- verify: The read checks of tasks 1.3 and 2.5 hold: guides/configuration.md and guides/secrets.md make each statement.
- verify: Batch 1 read the source of session.rs for the reload and the quit pattern. The connection tests and crates/mu-server/src/secrets.rs belong to the requirements of batches 2 and 3, and this batch did not judge them.
- verify: The mapping of KeychainError::NeedsPerson to SecretError::Refused in crates/mu-server/src/secrets.rs has no test of its own. The code maps it, and no scenario names it.
- verify: Batch 3 graded only its two requirements. The read checks of tasks.md belong to batch 1.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-connection/spec.md","Requirement: A reconnect stops when the secret is gone"],"The same causes count for the token of 1Password."] | resolved | resolved in round 3 from fixed 4db26dae09c10666c9c50c0bb810ce142cc1fe05 | 1 |  | severity? should-fix 0.63 | The spec applies each person-only cause to the 1Password token, but no decision checks the token for a line break or one to four stars, nor a Keychain token for an empty value. `op` then fails as `Store`, and the world retries. |
| R-2 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Risks / Trade-offs"],"The tests of `crates/mu-core/tests/connection.rs` for a stop, a retire and a replace stay and must pass with no edit."] | resolved | resolved in round 3 from fixed 4db26dae09c10666c9c50c0bb810ce142cc1fe05 | 1 |  |  | The mitigation for the split of `connect` cites tests for a stop and a retire in `crates/mu-core/tests/connection.rs`. That file has none: they are in `crates/mu-core/tests/portal.rs`, so the named file passes with those checks broken. |
| R-3 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/world-connection/spec.md","Requirement: The waits after a failed read of the secret"],"A drop, a failed connect and a `Connect` call that starts a connect SHALL start `n` again."] | resolved | resolved in round 3 from fixed 4db26dae09c10666c9c50c0bb810ce142cc1fe05 | 1 |  |  | No planned test shows that a failed connect, a drop or a Connect call starts the count n of failed reads again: in each scenario the failed read after a connect is the first failed read, so n is 1 with or without the reset. |
| R-4 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/world-connection/spec.md","Requirement: The event of a failed read names the next attempt"],"Both SHALL be rounded to the nearest number."] | resolved | resolved in round 3 from fixed 4db26dae09c10666c9c50c0bb810ce142cc1fe05 | 1 |  |  | The planned values 119.4, 119.6 and 600 seconds do not test the rounding of minutes: a text that cuts the minutes down gives the same three texts, and also a number from 10 to 12 for the sixth read. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/world-connection/spec.md","Requirement: A close after a quit command is a wish of the player"],"A later line SHALL NOT change the 10 seconds, unless it is a quit command too."] | resolved | resolved in round 3 from fixed 4db26dae09c10666c9c50c0bb810ce142cc1fe05 | 1 |  |  | No planned test shows that a later line leaves the 10 seconds as they are, or that a second quit command starts them again: the scenario with `look` closes the connection at once, so a build in which each line extends the time passes. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/world-connection/spec.md","Requirement: The waits after a failed read of the secret"],"with the values of the table `reconnect`"] | resolved | resolved in round 3 from fixed 4db26dae09c10666c9c50c0bb810ce142cc1fe05 | 1 |  |  | No planned test shows that a value of secret_factor or secret_max from a layer file reaches the waits: the range test reads only the exit status, and the other tests use the defaults or a policy made by hand. A resolver that never calls with_secret passes them all. |
| R-7 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D7: The session marks a quit command before the write"],"So a quit whose write fails counts too."] | resolved | resolved in round 3 from fixed 4db26dae09c10666c9c50c0bb810ce142cc1fe05 | 1 |  | severity? should-fix 0.70 | A quit command whose write hangs ends after WRITE_TIMEOUT, which is also 10 seconds. The mark comes before the write, so in real time the drop comes just after the limit and the world reconnects, against the sentence of D7. The paused clock gives exactly 10 seconds and hides it. |
| R-8 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D2: The read of an automatic attempt is a state of the connection"],"`Disconnect`, a retire and the stop of the server go through `down`, which drops the future."] | resolved | resolved in round 3 from fixed 4db26dae09c10666c9c50c0bb810ce142cc1fe05 | 1 |  |  | D2 says what a retire, a stop of the server and a new configuration with reconnect.mode = "off" do during a read, and no planned test sends one of them to the new state Reading. The waiting and the connecting state have such tests. |
| R-9 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I4: An error of the quit pattern never holds the line. Enforced: `crates/mu-core/src/player_names.rs`."] | resolved | resolved in round 3 from fixed 4db26dae09c10666c9c50c0bb810ce142cc1fe05 | 1 |  |  | I4 names player_names.rs as its enforcement point, but the session decides if the line goes out. A script error that is recorded before the write holds the line while a failing journal is tried again, and drops it when the tries end. |
| R-10 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I2: No wait after a failed read is more than 1.2 times `secret_max`, and no count makes the wait panic."] | resolved | resolved in round 3 from fixed 4db26dae09c10666c9c50c0bb810ce142cc1fe05 | 1 |  |  | The bound of the waits after a failed read holds over all values of initial, secret_factor, secret_max and n, and the planned tests take a few points. No point has secret_factor = 1, and the test of the largest values has no lower bound. |
| R-11 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-connection/spec.md","Requirement: The wait before each attempt grows"],"A `Connect` call, a stable connection and a failed read of the secret SHALL start `k` again."] | fixed | 3ba8926cd9d3e6c90d47da6a38f2138a08eaaac6 | 3 |  | severity? should-fix 0.77 | The requirement says that each `Connect` call starts k again. The code clears the count only for a call that starts a connect. After 5 failed connects, a `Connect` whose read of the secret fails, or one sent while an attempt is connecting, leaves k, so the next refused connect waits up to 60 seconds and not 1. |
| R-12 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The wait before each attempt grows"] | fixed | 3ba8926cd9d3e6c90d47da6a38f2138a08eaaac6 | 3 |  |  | the requirement 'The wait before each attempt grows' is PARTIAL: Both scenarios hold, and so do the formula, the reset by a failed read and the reset by a stable connection. The code breaks "A `Connect` call, a stable connection and a failed read of the secret SHALL start `k` again." for one input: a world after 5 failed connects gets a `Connect` call whose read of the secret fails. k stays at 5, so the next refused connect waits as attempt 6 and not as attempt 1. The code follows D3, so the sentence of the spec is what to correct (ver-1). |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Fixed-20261221-104014.067.yaml | 52d69bba2606353a0ef91755359beaf8fff03945 | sha256:d74c09c97d2f7647ef08c109424f80e4740ac30586bf346e478b2c26292b0b15 |
| .changes/unreleased/Fixed-20261221-104014.186.yaml | aad52013214187e52dd62e381bd6d3f3d3f1762a | sha256:84dfb44ebc365023882fd109187758867f3dc224367321d28ce42c861a255a4e |
| crates/mu-cli/src/world.rs | 231512b0bf2b85bba1ae1dde1f4957f8d052cdf5 | sha256:11be91ebae6d863ecdb657b7e328684bb03dd1ab0f695f940fae4432e664a729 |
| crates/mu-cli/tests/connection.rs | bd9e03bff8e45c5e04d44ea6153a3704c5365cc9 | sha256:e58f009d88ad322f5fd9a5bfb81df5f2f843c27f82d494b8e0c85a5005261068 |
| crates/mu-cli/tests/live_settings.rs | 4d6460cf94841c195c2f53b1aaceefa8767274cd | sha256:29c9fcc0c45857735aa67339b88a0cf254a26f0e63c350715d30aa6e604e33da |
| crates/mu-cli/tests/secret_verb.rs | 1d3b8889c3a14da7bdda68d09a10556bb94e75f5 | sha256:baed14970e90e0a907e9f6d749ba81eb34ac5d5ad1958441b8dc492be3c35ba1 |
| crates/mu-cli/tests/world_config.rs | 8e9570b8c7b33a87b75639c619fd15304ef50830 | sha256:49912b92f7e76a7774b7bfdef73c2d3bc18b82bc5ce656592693535acaf00660 |
| crates/mu-core/src/lib.rs | 9bf343cb7e8385cdc6c3f5a313417fa9894243d2 | sha256:32c9baadc4cbace2d73bde9d241be8b0d41e8816ce748eca8c6512486f1a7346 |
| crates/mu-core/src/portal.rs | f198db65a4e5e841818d60c8f202a22646db1cf6 | sha256:9994f7dc28cd17027fef1bc2ebf23ee48b8541d4881ab059d24b1492584461cf |
| crates/mu-core/src/secret.rs | 747617914798f6c995ceaff5c84ef8643a90782d | sha256:8a633b8c67cee2f16983797b900e9602eeb99497d227ffe762a27047ee6dc324 |
| crates/mu-core/src/session.rs | d4fedbae007b9fb330ee28736eb3eb7989351a0c | sha256:9601b02dde3c1459c763905e659ee3014da7434f7389685ff4aa51cd9ed37baa |
| crates/mu-core/src/world/check.rs | cf6620f6f6285624ce4d89a81efb53aa4a7306dd | sha256:6d993c66b17df5fa1d89feba6b10d867fa8f1ad647068bc0480194ab6a3cc21a |
| crates/mu-core/src/world/layer.rs | f93acee75b18d1d7f04cc6846c684c52807d22a7 | sha256:7ab28344e010aaa1357f320e08ccab63b7e102d94acced0f9da3a2aa5387c13c |
| crates/mu-core/src/world/mod.rs | bf1f063b58ac3c3a32ed0963278cf5886ba4276e | sha256:c037a1ac4d302d40f17bd509282436438098f453c36f7bee056eaa54ea94fa75 |
| crates/mu-core/src/world/resolve.rs | 4ba55d239b9025cbcd9c2fd3df1a16509374cbbb | sha256:54c692cfdcb2a7dadafe4a767cfa31ae3acb8e45eb30cea21cdd27377cd6fedd |
| crates/mu-core/src/world/types/aresmush.toml | de84ba0d84f7122d1c5f6c63b3f5437ceaa06103 | sha256:3c594ac382855181f3f85ef8120e755e95b11bf917cf132841c9e42919f9aeef |
| crates/mu-core/src/world/types/evennia.toml | 3f613e259df263eeaaa6feb4d4a81b3c44e65c72 | sha256:3c594ac382855181f3f85ef8120e755e95b11bf917cf132841c9e42919f9aeef |
| crates/mu-core/src/world/types/tinymux.toml | 45ee52bdc94ba86950a19c1285293bf8f30dfc39 | sha256:3c594ac382855181f3f85ef8120e755e95b11bf917cf132841c9e42919f9aeef |
| crates/mu-core/tests/connection.rs | 0c047bb4cc843bf2c73501784a7842525898521e | sha256:e74ab7dd6fbc04c94cb73d2743577613b948c4621808cea5e9d47338c7d9dbd0 |
| crates/mu-core/tests/scripts.rs | 3c80c934e177f8c5585171a4e408b5eef6e51a03 | sha256:ec963a6fc61135c458ab0fa142c5741e1434ed6b8e5b17c212c1af8577811852 |
| crates/mu-core/tests/world_config.rs | 20690812463442e8427be90df08e8d26baecb87b | sha256:7c1902b4cb765a956b3eac95014e56e43177406f38a15d34caad75798e30a682 |
| crates/mu-server/src/secrets.rs | 7f10dc672449907d5a6f19e1f4ecae359c14aa88 | sha256:675995910721d1e420431d2456a92ccc240fbe53a818b8f72cd3b4bf98e5f200 |
| docs/src/content/docs/decisions/world-type-profiles.md | 9fe0e46029bd0f50bad49b46cf5f2ca43a2e77a6 | sha256:9b690a5ab6351e2ca8541913c8d2499648fb05c326d07fe83ee51e19c43fc7be |
| docs/src/content/docs/guides/configuration.md | 669ff7fc12241cd948ef701f8403eccf10276b82 | sha256:03b332deb02b3ad752f7661686aca72d25fbeca3edcf450557bea793ba4fb6e0 |
| docs/src/content/docs/guides/secrets.md | 8efa3bd8749648604f9cce1a574f2151af185a12 | sha256:08560199a0c8ec4dfdd0e4ca13225fd0b3da0a178667044e800d6c7610201a7f |
| openspec/changes/reconnect-rules/.openspec.yaml | 3739c60cc5c635bca877d78a4a35a1035e074a45 |  |
| openspec/changes/reconnect-rules/clarify.md | d63470369a0c70d12dca659b036543fb41ed7c36 |  |
| openspec/changes/reconnect-rules/design.md | 3839e1b70f16f1235e57ec6ee94a169ee216e787 |  |
| openspec/changes/reconnect-rules/explore.md | c5d30ccbf2ed2a18575adbca00a0a51de9900cca |  |
| openspec/changes/reconnect-rules/proposal.md | d9c6e3aed7282e51622e71727567278502e75e8a |  |
| openspec/changes/reconnect-rules/specs/world-config/spec.md | 79597fa64ba3079b2ea223758ae90934f6d752fe |  |
| openspec/changes/reconnect-rules/specs/world-connection/spec.md | c52f252cf34f4452302971d2c0b39c7a59071f8f |  |
| openspec/changes/reconnect-rules/tasks.md | sha256:183e9bbbbdd97c35212c1f6149d7f68c25050db293d7bd61c5c6cdcdccf9e41e |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-21)

Verdict approve at head 4db26dae09c10666c9c50c0bb810ce142cc1fe05.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
