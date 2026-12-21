---
verdict: approve
phase: implementation
reviewed_at: 2026-12-20T23:44:52+00:00
head: c40fa62588b6cba186131b0d9273c39164907743
round: 6
next_id: 15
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

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-9 | suggestion | deferred | a proptest of no output, no mark over generated layouts is worth having but is not needed to fix the bug | https://github.com/seanb4t/mu-portal/issues/713 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | fcc6505c5729022379da75a788f7ac6938980779 | e85e95b617cf386b69a702f98fc4854da746625291805679ce694552af82940e | 228b228b7d4c | approve-with-notes | 10 | 0 | 0 | 0 |  |
| 2 | plan | check | 1a57b16185b24d6eb5c200f04364b2a688429046 | 9c7cffa09972ee27e41fae62be22bca354984b5ae5699f2f495ce18bc3c95cc8 | 4069288dc000 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | c697085bc36cdcb1b45a7c21c7dcb3776b905593 | 80448c91c34642cb623762b852101cc3a18129fc4c0a4d35319f7eb173bdc9b4 | 4069288dc000 | changes-requested | 4 | 0 | 0 | 8 |  |
| 4 | implementation | retry | 24b06ec5ae5f9d1b8d11f07691c3adafd16da146 | 80448c91c34642cb623762b852101cc3a18129fc4c0a4d35319f7eb173bdc9b4 | 4069288dc000 | approve | 0 | 0 | 0 | 4 |  |
| 5 | implementation | pass | 901238b30a8f1d1df38bb30298913222625c5c64 | cd321b4f8dbb99863d95b1e057262b2987e314154d4e48a9864f76d1ff7adffe | 1a6cabd28da5 | approve | 0 | 0 | 0 | 0 |  |
| 6 | implementation | pass | c40fa62588b6cba186131b0d9273c39164907743 | d664c7d589a454d438ebbc192c766d518c6719d1d743f8081b6b26eb0cbe5388 | 0f6afffa0644 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A shown line gives the unseen mark | MET | crates/mu-model/src/server.rs:277 — "Some(EventKind::EVENT_KIND_LINE) => is_game(event),"; crates/mu-model/src/server.rs:298 — ".filter(\|name\| !name.is_internal() && !layout.is_quiet(name))"; crates/mu-model/src/server.rs:303 — "loud_keys.contains(key) && !(prompt && matches!(key.owner, Owner::Worlds(_)))"; crates/mu-model/tests/unseen.rs:131 — "assert!(!marks(&rig, \|rig\| rig.line_in(BRYN, "quiet", &["chat"])));"; crates/mu-model/tests/unseen.rs:317 — "assert!(!marks(&rig, \|rig\| rig.next_event(prompt_in("> ", &["chat"]))));"; crates/mu-model/tests/unseen.rs:311 — "assert!(marks(&rig, \|rig\| rig.line_in(BRYN, "news", &["chat"])));" |  | 6 |
| Other events give no unseen mark | MET | crates/mu-model/src/server.rs:286 — "Some(EventKind::EVENT_KIND_ECHO) => {"; crates/mu-model/src/server.rs:289 — "_ => false,"; crates/mu-model/src/server.rs:178 — "if event.kind.as_known() == Some(EventKind::EVENT_KIND_TYPED) {"; crates/mu-model/tests/unseen.rs:283 — "assert!(!marks(&rig, \|rig\| rig.next_event(sent_event(BRYN, 0, "look"))));"; crates/mu-model/tests/unseen.rs:288 — "let rig = with_streams(&["main", "sent"], &[]);"; crates/mu-model/tests/unseen.rs:165 — "assert!(!marks(&rig, \|rig\| rig.next_event(connected())));" |  | 6 |
| A lost connection gives the unseen mark | MET | crates/mu-model/src/server.rs:189 — "let lost = event.kind.as_known() == Some(EventKind::EVENT_KIND_DISCONNECTED)"; crates/mu-model/src/server.rs:201 — "let goes = self.session.ask_again();"; crates/mu-model/src/server.rs:211 — "if (lost \|\| self.is_news(index, event, &streams, &keys)) && self.session.mark_unseen(index)"; crates/mu-model/tests/unseen.rs:334 — "let rig = with_streams(&["chat"], &[]);"; crates/mu-model/tests/unseen.rs:182 — "assert!(!marks(&rig, \|rig\| rig.next_event(disconnected())));"; crates/mu-model/tests/unseen.rs:388 — ".any(\|effect\| matches!(effect, Effect::ListWorlds))" |  | 6 |
| A returned send gives the unseen mark | MET | crates/mu-model/src/texts.rs:196 — "self.session.mark_unseen(index);"; crates/mu-model/tests/unseen.rs:198 — "rig.refuse(&send, "down");"; crates/mu-model/tests/unseen.rs:199 — "assert!(unseen(&rig, ARIA));" |  | 6 |
| The mark reads the streams as the outputs show them | MET | crates/mu-model/src/server.rs:208 — "Streams::from_wire(&event.streams)"; crates/mu-model/src/server.rs:302 — "keys.iter().any(\|key\| {"; crates/mu-model/tests/unseen.rs:300 — "let rig = with_layout(&["main", "chat"], &["chat"], &["chat"], &[]);"; crates/mu-model/tests/unseen.rs:329 — "assert!(marks(&rig, \|rig\| rig.line_in(BRYN, "news", &["Bad Name!"])));" |  | 6 |
| A prompt with no visible text gives no unseen mark | MET | crates/mu-model/src/server.rs:280 — "&& !convert(&event.text, &mut world.style())"; crates/mu-model/tests/unseen.rs:159 — "assert!(!marks(&rig, \|rig\| rig.prompt(BRYN, "")));"; crates/mu-model/tests/unseen.rs:323 — "assert!(!marks(&rig, \|rig\| rig.prompt(BRYN, "\\u{1b}[1m")));" |  | 6 |
| The current world never gets the unseen mark | MET | crates/mu-model/src/state/session.rs:456 — "self.focus != Some(index) && !std::mem::replace(&mut self.worlds[index].unseen, true)"; crates/mu-model/tests/unseen.rs:344 — "assert!(!unseen(&rig, ARIA));"; crates/mu-model/tests/unseen.rs:354 — "assert!(!unseen(&rig, BRYN));" |  | 6 |
| Alt and an arrow change the current world | MET | crates/mu-tui/src/keymap.rs:765 — "keymap.bind(Chord::with(code, Modifiers::ALT), EntryId::of(entry));"; crates/mu-tui/src/keymap.rs:760 — "(KeyCode::Right, "world-next"),"; crates/mu-tui/tests/app.rs:429 — "assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");"; crates/mu-tui/tests/app.rs:445 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn");"; crates/mu-tui/tests/app.rs:484 — "("[alpha/aria] beta/bryn*", "[alpha/aria] beta/bryn*")"; crates/mu-tui/tests/app.rs:453 — "assert_eq!(top(&mut app), "no worlds");" |  | 6 |
| The tab of a world marks unseen news | MET | crates/mu-model/src/server.rs:211 — "if (lost \|\| self.is_news(index, event, &streams, &keys)) && self.session.mark_unseen(index)"; crates/mu-model/src/server.rs:289 — "_ => false,"; crates/mu-model/src/state/session.rs:431 — "self.worlds[index].unseen = false;"; crates/mu-tui/src/view.rs:941 — "let mark = if world.unseen { "*" } else { "" };"; crates/mu-tui/tests/app.rs:2829 — "with_echo_layout(&mut app, SENT_WITH_TABS, "hide");"; crates/mu-tui/tests/app.rs:2834 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn");"; crates/mu-tui/tests/app.rs:2959 — "assert_eq!(sent_rows(&mut app), ["beta/bryn: > @@"]);"; crates/mu-tui/tests/app.rs:503 — "assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");" |  | 6 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A line in main | crates/mu-model/tests/unseen.rs: a_shown_line_marks | covered | pass | 6 |
| A line of another shown stream | crates/mu-model/tests/unseen.rs: a_shown_line_of_another_stream_marks | covered | pass | 6 |
| A line that no output shows | crates/mu-model/tests/unseen.rs: a_line_that_no_output_shows_does_not_mark | covered | pass | 6 |
| A shown line of a quiet stream | crates/mu-model/tests/unseen.rs: a_shown_line_of_a_quiet_stream_does_not_mark | covered | pass | 6 |
| A line of a quiet stream and a stream that is not quiet | crates/mu-model/tests/unseen.rs: a_line_of_a_quiet_and_a_loud_stream_marks | covered | pass | 6 |
| A line that only an output of all worlds shows | crates/mu-model/tests/unseen.rs: a_line_that_only_an_output_of_all_worlds_shows_marks | covered | pass | 6 |
| A prompt with text | crates/mu-model/tests/unseen.rs: a_prompt_with_text_marks | covered | pass | 6 |
| A prompt that no output shows | crates/mu-model/tests/unseen.rs: a_prompt_that_no_output_shows_does_not_mark | covered | pass | 6 |
| A prompt that only an output of all worlds shows | crates/mu-model/tests/unseen.rs: a_prompt_that_only_an_output_of_all_worlds_shows_does_not_mark | covered | pass | 6 |
| A custom event of a script | crates/mu-model/tests/unseen.rs: a_custom_event_that_an_output_shows_marks | covered | pass | 6 |
| A custom event that no output shows | crates/mu-model/tests/unseen.rs: a_custom_event_that_no_output_shows_does_not_mark | covered | pass | 6 |
| An echo event of a script | crates/mu-model/tests/unseen.rs: the_echo_of_a_script_marks | covered | pass | 6 |
| A connect | crates/mu-model/tests/unseen.rs: a_connect_does_not_mark | covered | pass | 6 |
| A login | crates/mu-model/tests/unseen.rs: a_login_does_not_mark | covered | pass | 6 |
| A message | crates/mu-model/tests/unseen.rs: a_message_does_not_mark | covered | pass | 6 |
| A script error | crates/mu-model/tests/unseen.rs: a_script_error_does_not_mark | covered | pass | 6 |
| The echo of a send | crates/mu-model/tests/unseen.rs: the_echo_of_a_send_does_not_mark | covered | pass | 6 |
| The echo of a send that an output shows | crates/mu-model/tests/unseen.rs: the_echo_of_a_send_that_an_output_shows_does_not_mark | covered | pass | 6 |
| The send of a script | crates/mu-model/tests/unseen.rs: the_send_of_a_script_does_not_mark | covered | pass | 6 |
| An echo event of the player | crates/mu-model/tests/unseen.rs: an_echo_event_does_not_mark | covered | pass | 6 |
| The connection drops | crates/mu-model/tests/unseen.rs: a_lost_connection_marks | covered | pass | 6 |
| A lost connection that no output shows | crates/mu-model/tests/unseen.rs: a_lost_connection_that_no_output_shows_marks | covered | pass | 6 |
| A list that is older than a connect | crates/mu-model/tests/unseen.rs: a_lost_connection_after_a_list_older_than_a_connect_marks | covered | pass | 6 |
| A failed attempt to reconnect | crates/mu-model/tests/unseen.rs: a_failed_attempt_to_reconnect_does_not_mark | covered | pass | 6 |
| A world that never connected | crates/mu-model/tests/unseen.rs: a_disconnect_of_a_world_that_was_not_connected_does_not_mark | covered | pass | 6 |
| A refused send of a world that is not the current world | crates/mu-model/tests/unseen.rs: a_returned_send_marks | covered | pass | 6 |
| A line that an omit hides | crates/mu-model/tests/unseen.rs: a_line_that_an_omit_hides_does_not_mark | covered | pass | 6 |
| A line with a bad stream name | crates/mu-model/tests/unseen.rs: a_line_with_a_bad_stream_name_marks | covered | pass | 6 |
| An empty prompt | crates/mu-model/tests/unseen.rs: an_empty_prompt_does_not_mark | covered | pass | 6 |
| A prompt of only a color code | crates/mu-model/tests/unseen.rs: a_prompt_of_only_a_color_code_does_not_mark | covered | pass | 6 |
| A line of the current world | crates/mu-model/tests/unseen.rs: a_line_of_the_current_world_does_not_mark | covered | pass | 6 |
| The connection of the current world drops | crates/mu-model/tests/unseen.rs: a_lost_connection_of_the_current_world_does_not_mark | covered | pass | 6 |
| Next world | crates/mu-tui/tests/app.rs: alt_right_moves_focus | covered | pass | 6 |
| The second pair | crates/mu-tui/tests/app.rs: the_second_pair_moves_the_focus | covered | pass | 6 |
| Ctrl+N and Ctrl+P keep the current world | crates/mu-tui/tests/app.rs: ctrl_n_and_ctrl_p_keep_the_focus | covered | pass | 6 |
| Wrap around | crates/mu-tui/tests/app.rs: alt_left_wraps_around | covered | pass | 6 |
| Next world wraps at the end | crates/mu-tui/tests/app.rs: alt_right_wraps_at_the_end | covered | pass | 6 |
| Keys with no world | crates/mu-tui/tests/app.rs: keys_with_no_world | covered | pass | 6 |
| One world stays the current world | crates/mu-tui/tests/app.rs: one_world_keeps_focus | covered | pass | 6 |
| Activity mark | crates/mu-tui/tests/app.rs: activity_mark | covered | pass | 6 |
| An anti-idle line gives no mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_gives_no_mark | covered | pass | 6 |
| An anti-idle line in an output of all worlds gives no mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_in_a_pane_of_all_the_worlds_gives_no_mark | covered | pass | 6 |
| The reply to an anti-idle line gives a mark | crates/mu-tui/tests/app.rs: the_reply_to_an_anti_idle_line_gives_a_mark | covered | pass | 6 |
| An anti-idle line keeps a mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_keeps_a_mark | covered | pass | 6 |
| A hidden echo gives no mark | crates/mu-tui/tests/app.rs: a_hidden_echo_gives_no_mark | covered | pass | 6 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/focus|wraps|keys_with_no_world/)'` (round 6)
- exit 0: `ls .changes/unreleased` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_shown_line_marks)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_shown_line_of_another_stream_marks)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_that_no_output_shows_does_not_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_shown_line_of_a_quiet_stream_does_not_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_of_a_quiet_and_a_loud_stream_marks)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_that_only_an_output_of_all_worlds_shows_marks)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_prompt_with_text_marks)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_prompt_that_no_output_shows_does_not_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_prompt_that_only_an_output_of_all_worlds_shows_does_not_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_custom_event_that_an_output_shows_marks)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_custom_event_that_no_output_shows_does_not_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=the_echo_of_a_script_marks)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_connect_does_not_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_login_does_not_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_message_does_not_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_script_error_does_not_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=the_echo_of_a_send_does_not_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=the_echo_of_a_send_that_an_output_shows_does_not_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=the_send_of_a_script_does_not_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=an_echo_event_does_not_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_lost_connection_marks)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_lost_connection_that_no_output_shows_marks)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_disconnect_of_a_world_that_was_not_connected_does_not_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_returned_send_marks)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_that_an_omit_hides_does_not_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_with_a_bad_stream_name_marks)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=an_empty_prompt_does_not_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_prompt_of_only_a_color_code_does_not_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_of_the_current_world_does_not_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_lost_connection_of_the_current_world_does_not_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=alt_right_moves_focus)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_second_pair_moves_the_focus)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_n_and_ctrl_p_keep_the_focus)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=alt_left_wraps_around)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=alt_right_wraps_at_the_end)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=keys_with_no_world)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_world_keeps_focus)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=activity_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_gives_no_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_reply_to_an_anti_idle_line_gives_a_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_keeps_a_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hidden_echo_gives_no_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_lost_connection_after_a_list_older_than_a_connect_marks)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked` (round 6)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_failed_attempt_to_reconnect_does_not_mark)'` (round 6)
- exit 0: `mise run check` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_in_a_pane_of_all_the_worlds_gives_no_mark)'` (round 6)

## Dropped

None.

## Lens notes

- verify: All 51 verification runs passed (exit 0), including mise run check and the full mu-model and mu-tui app suites.
- verify: Read checks of tasks 3.1 (guides/client.md, section The unseen mark) and 3.2 (guides/layouts.md, section Quiet streams) hold: client.md lists the events that mark, says a lost connection marks, and says a failed attempt to reconnect and the echo of a send do not; layouts.md says the lines of a quiet stream give no mark even in an output that shows them.
- verify: the_echo_of_a_send_does_not_mark runs on the layout default, where no output shows sent and sent is quiet, so the route alone also refuses the mark there. The scenario names the layout default, so the test proves its THEN; the kind rule of is_news for an input event is proved by the_echo_of_a_send_that_an_output_shows_does_not_mark, whose layout shows sent with no quiet stream.
- verify: Prior row R-11 is gone: an_echo_event_does_not_mark now uses a layout that shows main and sent with no quiet stream, so an ECHO arm that accepted every source would mark and fail the test.
- verify: The prompt check of is_news (Owner::Worlds) and the prompt path of on_event (key.owner.is_shared(), which matches Owner::Worlds) agree on which pane shows no prompt.
- verify: Invariants I1 to I3: enforced at the named paths (mark_unseen in session.rs checks the focus; is_news and the lost check in server.rs), and each named test exists at head.
- verify: No test of the change relies on a wait: the rig feeds each input to the core synchronously and reads the snapshot after it.
- verify: R-12 and R-14 (prior rows, resolved): a_hidden_echo_gives_no_mark now uses SENT_WITH_TABS with echo hide. That layout shows the stream sent and has no quiet line, and route does not read the echo setting, so keys and loud_keys both hold the sent pane. The test now fails if is_news accepts an input of the player. Nothing raised again.
- verify: an_anti_idle_line_gives_no_mark runs in the default layout, where no output shows sent, so the route alone refuses the mark there. The kind rule for an anti-idle input is proved by an_anti_idle_line_in_a_pane_of_all_the_worlds_gives_no_mark: its shared sent pane is in keys and in loud_keys, and an input is no prompt, so that test fails without the kind rule.
- verify: activity_mark gives only the game line of the reply and does not send ping through the API. The THEN (beta/bryn* and then [beta/bryn] with no *) is asserted exactly, and the echo of the send gives no mark by the rule of is_news, so the missing send step weakens no THEN.
- verify: The keys of the requirement 'Alt and an arrow change the current world' are unchanged by the diff: crates/mu-tui/src/keymap.rs binds Alt with Right/Down to world-next and Left/Up to world-prev. The seven key tests passed in verification-runs.txt, lines 33 to 39.
- verify: Read checks of tasks.md are left to batch 1, as the batch rule says.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: A pane must show the event in a stream that is neither quiet nor a stream of mu"],"The check uses the route of `crates/mu-model/src/state.rs`, so it follows each later rule of where a line goes."] | resolved | resolved in round 3 from fixed 1a57b16185b24d6eb5c200f04364b2a688429046 | 1 |  |  | D2 routes only the loud streams, but an output's omit vetoes the whole line on all its streams, so a line that no pane shows can still mark. |
| R-2 | 1 | 1 | should-fix | deviates-design | next-change | ["artifact",["design.md","D5: The terminal client keeps no rule of its own"],"because OpenSpec cannot drop the one scenario of a hidden echo from a modified requirement."] | refuted | openspec validate --strict refuses a MODIFIED requirement that drops a scenario name (MODIFIED omits scenario), and the old scenario A hidden echo gives a mark cannot stay, so the split is needed |  |  | scope? in-change 0.83 | D5 rejects a MODIFIED delta because OpenSpec cannot change one scenario of it, but this repo already changed scenarios of this very requirement under MODIFIED. |
| R-3 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: A pane must show the event in a stream that is neither quiet nor a stream of mu"],"`is_news` removes the quiet streams of the layout of the world and the streams of mu from the streams of the event, and asks `route` for the panes of the rest."] | resolved | resolved in round 3 from fixed 1a57b16185b24d6eb5c200f04364b2a688429046 | 1 |  |  | D2 drops the quiet streams before it asks route, but an output that omits one stream of a line shows none of it. A line in main and a quiet omitted stream (such as chan-ooc) shows in no pane, yet is_news finds main and marks, so I2 fails, and no task tests an omit. |
| R-4 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: A world with the focus never gets the mark. Enforced: `crates/mu-model/src/state/session.rs`. Test: `an_unseen_world` in `crates/mu-model/tests/snapshot.rs`."] | resolved | resolved in round 3 from fixed 1a57b16185b24d6eb5c200f04364b2a688429046 | 1 |  |  | The test named for I1 gives its one line to beta/bryn, not to the world with the focus, so it passes with the focus check of mark_unseen removed. No planned test gives news or a lost connection to the world with the focus, and D3 adds a new path that marks. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/client-model/spec.md","Requirement: A lost connection gives the unseen mark"],"the core SHALL mark that world as unseen, whatever the layout shows."] | resolved | resolved in round 3 from fixed 1a57b16185b24d6eb5c200f04364b2a688429046 | 1 |  |  | The requirement marks a lost connection whatever the layout shows, but task 1.3 plans a_lost_connection_marks with no layout, so the system line shows in main. A rule that put the disconnect through the pane check of is_news would still pass it. |
| R-6 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-config/src/stream.rs",155] | resolved | resolved in round 3 from fixed 1a57b16185b24d6eb5c200f04364b2a688429046 | 1 |  | severity? should-fix 0.71 | The panes show an event in Streams::from_wire of its streams, which gives main for an empty, too long or bad list. D2 starts from the streams of the event, so a list with a bad name can show in main and give no mark. No scenario and no line of Not covered names it. |
| R-7 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D1: The kind and the source of an event decide if it can be news"],"It accepts a line from the game, a prompt from the game with text, a custom event, and an echo event from a script."] | resolved | resolved in round 3 from fixed 1a57b16185b24d6eb5c200f04364b2a688429046 | 1 |  | severity? should-fix 0.75 | A prompt whose text is only escape codes or spaces shows an empty unfinished line, but D1 does not say if it is a prompt with text. A check on the raw text marks it, and no scenario or line of Not covered decides it. |
| R-8 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-core/src/event.rs",157] | resolved | resolved in round 3 from fixed 1a57b16185b24d6eb5c200f04364b2a688429046 | 1 |  | severity? should-fix 0.78 | An input of a script (kind input, source script) is no echo for on_event, so it shows in main as a game line. It marks today, and D1 drops its mark, but no scenario and no line of Not covered names it. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Goals / Non-Goals"],"The rule reads the same route as the lines of the panes, so a mark never comes for a line that no pane shows."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/713; reason: a proptest of no output, no mark over generated layouts is worth having but is not needed to fix the bug |  |  |  | The rule that a mark never comes for a line that no pane shows ranges over every layout (show, omit, quiet, all_worlds) and every stream list, an unbounded domain that the example tests sample at a few points, and ped-1 shows a point they miss. |
| R-10 | 1 | 3 | should-fix | in-change | next-change | ["artifact",["review","intent"],"Keys move the focus between worlds"] | resolved | resolved in round 3 from fixed 1a57b16185b24d6eb5c200f04364b2a688429046 | 1 |  |  | the requirement 'Keys move the focus between worlds' carries no item of the proposal's What Changes and no part of the goal |
| R-11 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-model/tests/unseen.rs",285] | resolved | resolved in round 4 from fixed d69356982eecbe5bef36178ff54041e104aa4230 | 3 |  |  | an_echo_event_does_not_mark still passes when is_news counts every echo event: is_echo routes an echo of the player to the stream sent, which the layout default does not show and makes quiet, so keys is empty and is_news returns false before the source check. No test proves the source check of an echo event, though the requirement says whatever the layout shows. |
| R-12 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",2826] | resolved | resolved in round 4 from fixed d69356982eecbe5bef36178ff54041e104aa4230 | 3 |  | severity? should-fix 0.68 | a_hidden_echo_gives_no_mark uses the default layout, where no output shows the stream sent and sent is quiet. So is_news returns false at keys.is_empty() (and again at the quiet filter) before the kind rule matters, and the test still passes when is_news accepts an input of the player. It cannot prove I3 or the SHALL sentence 'whatever the layout shows' for a hidden echo, and the mu-model echo tests do not set echo = hide. |
| R-13 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Other events give no unseen mark"] | resolved | resolved in round 4 from fixed d69356982eecbe5bef36178ff54041e104aa4230 | 3 |  |  | the requirement 'Other events give no unseen mark' is PARTIAL: The code holds every part of the sentence: each kind but a game line, a game prompt, a custom event and a script echo falls to `_ => false`. But the only test of the scenario An echo event of the player passes with the source check of the ECHO arm removed, because the layout default shows no sent (ver-1). |
| R-14 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The tab of a world marks unseen news"] | resolved | resolved in round 4 from fixed d69356982eecbe5bef36178ff54041e104aa4230 | 3 |  |  | the requirement 'The tab of a world marks unseen news' is PARTIAL: The code holds: is_news gives no mark to any input event, and focus_on clears the mark. But the only test of the scenario 'A hidden echo gives no mark' is masked (ver-1). In the default layout, the route refuses the mark, so the test passes with the echo rule of is_news removed. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Fixed-20261220-164937.691.yaml | 7b7e42dca2cc8a99691b2f91bf7b30524cab1556 | sha256:35016c8f58e0aae6c9be28bb2c6125caf1eb34a85033bd9d1e0e35df8d7e7ef0 |
| crates/mu-model/src/server.rs | 3df4837b7701624db4b5d5ac4fb117956c8a6f34 | sha256:9a3fb99042285caeac7626fad86f8ca1c733a8380350ca0a3c1842489596254a |
| crates/mu-model/tests/support/mod.rs | 1d1a4c6d37a122be9a3d78f13b336dcfa019d92c | sha256:2cf330094c312c99ebb9916977e4be5ed9a8ec8705c1cc10595099bccad74126 |
| crates/mu-model/tests/unseen.rs | 804673871a219dabae8f11ff8280987e25227034 | sha256:f6a53510ceefac1e0d0c756cdf1812d2286b0dc01dedac86c84aba8cf9afea77 |
| crates/mu-tui/tests/app.rs | 4f20a24d938d3edc8167dcec5166866ac7946a32 | sha256:54904513bde854836aa4a1170bdcad8121e38648655199c6eeaf0d93b1a80851 |
| docs/src/content/docs/guides/client.md | f33d6557b0cb12058861cf84bb200084b7e4b2f4 | sha256:c341014e7c18a6e8241225b9ce764dbb8472d7808e2e51701354b6768fe8307e |
| docs/src/content/docs/guides/first-run.md | bd12f7fd2acb713ddc89b3943515247febcede9c | sha256:d09b010883d073924eb9c5a9d97cd786ee3075c3ec365b7f864a74584791c0b8 |
| docs/src/content/docs/guides/layouts.md | 2a956c574f18d3bd5a010453836ee25dd5f0ac02 | sha256:d700f6e8cca8e58fc576f10fb3faa86ae47e5482e87514983155451a6cf66ff4 |
| openspec/changes/activity-mark/.openspec.yaml | 211f73ac57112b78df283b56626a80bc44853b15 |  |
| openspec/changes/activity-mark/clarify.md | 36bcb2a069bfa41484ea40d1fa9dce55bf5c3478 |  |
| openspec/changes/activity-mark/design.md | 81eb48c596577a55fd7c1de48826a748e909329a |  |
| openspec/changes/activity-mark/explore.md | 78aaf58b42598609c0fd8d40761b1c2ba606317c |  |
| openspec/changes/activity-mark/proposal.md | 13ab1ef47ebae23f74113f96beecc62c070e821d |  |
| openspec/changes/activity-mark/specs/client-model/spec.md | 8cab2ffa9253c0cd196e19e09086fe502cf7b6f9 |  |
| openspec/changes/activity-mark/specs/terminal-client/spec.md | 032415f4a2de20152c0b5cde23c076333bf2999e |  |
| openspec/changes/activity-mark/tasks.md | sha256:b0b4f39b9f61c32e82195febe012c69cbff53a10fbe52b1b93adb169553c9862 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-20)

Verdict approve at head 1a57b16185b24d6eb5c200f04364b2a688429046.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
