---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-20T21:56:28+00:00
head: c697085bc36cdcb1b45a7c21c7dcb3776b905593
round: 3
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
| R-11 | verify | blocker | in-change | an_echo_event_does_not_mark still passes when is_news counts every echo event: is_echo routes an echo of the player to the stream sent, which the layout default does not show and makes quiet, so keys is empty and is_news returns false before the source check. No test proves the source check of an echo event, though the requirement says whatever the layout shows. | crates/mu-model/tests/unseen.rs:285 — "fn an_echo_event_does_not_mark() {" | Give an_echo_event_does_not_mark a layout that shows sent with no quiet stream, with_streams(&["main", "sent"], &[]), as the_echo_of_a_send_that_an_output_shows_does_not_mark does, so the test fails when the ECHO arm of is_news drops its source check. |  |  | false-test |
| R-12 | verify | blocker | in-change | a_hidden_echo_gives_no_mark uses the default layout, where no output shows the stream sent and sent is quiet. So is_news returns false at keys.is_empty() (and again at the quiet filter) before the kind rule matters, and the test still passes when is_news accepts an input of the player. It cannot prove I3 or the SHALL sentence 'whatever the layout shows' for a hidden echo, and the mu-model echo tests do not set echo = hide. | crates/mu-tui/tests/app.rs:2826 — "let mut app = two_worlds().with_echo(mu_config::Echo::Hide);" | In a_hidden_echo_gives_no_mark, give the client a layout with a loud output of sent and echo hide, such as with_sent(&mut app, "hide") after two_seen_worlds(), so that only the kind rule of is_news refuses the mark. |  | severity? should-fix 0.68 | false-test |
| R-13 | verify | blocker | in-change | the requirement 'Other events give no unseen mark' is PARTIAL: The code holds every part of the sentence: each kind but a game line, a game prompt, a custom event and a script echo falls to `_ => false`. But the only test of the scenario An echo event of the player passes with the source check of the ECHO arm removed, because the layout default shows no sent (ver-1). | review > requirement — "Other events give no unseen mark" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-14 | verify | blocker | in-change | the requirement 'The tab of a world marks unseen news' is PARTIAL: The code holds: is_news gives no mark to any input event, and focus_on clears the mark. But the only test of the scenario 'A hidden echo gives no mark' is masked (ver-1). In the default layout, the route refuses the mark, so the test passes with the echo rule of is_news removed. | review > requirement — "The tab of a world marks unseen news" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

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

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A shown line gives the unseen mark | MET | crates/mu-model/src/server.rs:207 — "if (lost \|\| self.is_news(index, event, &streams, &keys)) && self.session.mark_unseen(index)"; crates/mu-model/src/server.rs:293 — ".filter(\|name\| !name.is_internal() && !layout.is_quiet(name))"; crates/mu-model/src/server.rs:298 — ".any(\|key\| loud_keys.contains(key) && (!prompt \|\| key.owner != Owner::All))"; crates/mu-model/tests/unseen.rs:129 — "assert!(!marks(&rig, \|rig\| rig.line_in(BRYN, "quiet", &["chat"])));"; crates/mu-model/tests/unseen.rs:315 — "assert!(!marks(&rig, \|rig\| rig.next_event(prompt_in("> ", &["chat"]))));"; crates/mu-model/tests/unseen.rs:245 — "assert!(marks(&rig, \|rig\| rig.next_event(echo)));" |  | 3 |
| Other events give no unseen mark | PARTIAL | crates/mu-model/src/server.rs:284 — "_ => false,"; crates/mu-model/src/server.rs:282 — "event.source.as_known() == Some(Source::SOURCE_SCRIPT)"; crates/mu-model/tests/unseen.rs:281 — "assert!(!marks(&rig, \|rig\| rig.next_event(sent_event(BRYN, 0, "look"))));"; crates/mu-model/tests/unseen.rs:163 — "assert!(!marks(&rig, \|rig\| rig.next_event(connected())));"; crates/mu-model/tests/unseen.rs:286 — "let rig = Rig::new();" | The code holds every part of the sentence: each kind but a game line, a game prompt, a custom event and a script echo falls to `_ => false`. But the only test of the scenario An echo event of the player passes with the source check of the ECHO arm removed, because the layout default shows no sent (ver-1). | 3 |
| A lost connection gives the unseen mark | MET | crates/mu-model/src/server.rs:187 — "let lost = event.kind.as_known() == Some(EventKind::EVENT_KIND_DISCONNECTED)"; crates/mu-model/src/server.rs:188 — "&& self.session.at(index).state() == WorldStatus::Connected;"; crates/mu-model/tests/unseen.rs:334 — "assert!(marks(&rig, \|rig\| rig.next_event(disconnected())));"; crates/mu-model/tests/unseen.rs:180 — "assert!(!marks(&rig, \|rig\| rig.next_event(disconnected())));" |  | 3 |
| A returned send gives the unseen mark | MET | crates/mu-model/src/texts.rs:196 — "self.session.mark_unseen(index);"; crates/mu-model/tests/unseen.rs:196 — "rig.refuse(&send, "down");"; crates/mu-model/tests/unseen.rs:197 — "assert!(unseen(&rig, ARIA));" |  | 3 |
| The mark reads the streams as the outputs show them | MET | crates/mu-model/src/server.rs:204 — "Streams::from_wire(&event.streams)"; crates/mu-model/src/server.rs:297 — "keys.iter()"; crates/mu-model/tests/unseen.rs:298 — "let rig = with_layout(&["main", "chat"], &["chat"], &["chat"], &[]);"; crates/mu-model/tests/unseen.rs:327 — "assert!(marks(&rig, \|rig\| rig.line_in(BRYN, "news", &["Bad Name!"])));" |  | 3 |
| A prompt with no visible text gives no unseen mark | MET | crates/mu-model/src/server.rs:275 — "&& !convert(&event.text, &mut world.style())"; crates/mu-model/tests/unseen.rs:157 — "assert!(!marks(&rig, \|rig\| rig.prompt(BRYN, "")));"; crates/mu-model/tests/unseen.rs:321 — "assert!(!marks(&rig, \|rig\| rig.prompt(BRYN, "\\u{1b}[1m")));" |  | 3 |
| The current world never gets the unseen mark | MET | crates/mu-model/src/state/session.rs:456 — "self.focus != Some(index) && !std::mem::replace(&mut self.worlds[index].unseen, true)"; crates/mu-model/tests/unseen.rs:342 — "assert!(!unseen(&rig, ARIA));"; crates/mu-model/tests/unseen.rs:352 — "assert!(!unseen(&rig, BRYN));" |  | 3 |
| Alt and an arrow change the current world | MET | crates/mu-tui/src/keymap.rs:765 — "keymap.bind(Chord::with(code, Modifiers::ALT), EntryId::of(entry));"; crates/mu-tui/src/keymap.rs:751 — "keymap.bind(Chord::ctrl('n'), EntryId::of("history-next"));"; crates/mu-model/src/commands.rs:85 — "plain("world-next", "switch to the next world", \|_\| {"; crates/mu-tui/tests/app.rs:429 — "assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");"; crates/mu-tui/tests/app.rs:445 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn");"; crates/mu-tui/tests/app.rs:484 — "("[alpha/aria] beta/bryn*", "[alpha/aria] beta/bryn*")" |  | 3 |
| The tab of a world marks unseen news | PARTIAL | crates/mu-model/src/server.rs:284 — "_ => false,"; crates/mu-model/src/server.rs:207 — "if (lost \|\| self.is_news(index, event, &streams, &keys)) && self.session.mark_unseen(index)"; crates/mu-model/src/state/session.rs:431 — "self.worlds[index].unseen = false;"; crates/mu-tui/src/view.rs:941 — "let mark = if world.unseen { "*" } else { "" };"; crates/mu-tui/tests/app.rs:503 — "assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");"; crates/mu-tui/tests/app.rs:2957 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn");"; crates/mu-tui/tests/app.rs:2831 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn");" | The code holds: is_news gives no mark to any input event, and focus_on clears the mark. But the only test of the scenario 'A hidden echo gives no mark' is masked (ver-1). In the default layout, the route refuses the mark, so the test passes with the echo rule of is_news removed. | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A line in main | crates/mu-model/tests/unseen.rs: a_shown_line_marks | covered | pass | 3 |
| A line of another shown stream | crates/mu-model/tests/unseen.rs: a_shown_line_of_another_stream_marks | covered | pass | 3 |
| A line that no output shows | crates/mu-model/tests/unseen.rs: a_line_that_no_output_shows_does_not_mark | covered | pass | 3 |
| A shown line of a quiet stream | crates/mu-model/tests/unseen.rs: a_shown_line_of_a_quiet_stream_does_not_mark | covered | pass | 3 |
| A line of a quiet stream and a stream that is not quiet | crates/mu-model/tests/unseen.rs: a_line_of_a_quiet_and_a_loud_stream_marks | covered | pass | 3 |
| A line that only an output of all worlds shows | crates/mu-model/tests/unseen.rs: a_line_that_only_an_output_of_all_worlds_shows_marks | covered | pass | 3 |
| A prompt with text | crates/mu-model/tests/unseen.rs: a_prompt_with_text_marks | covered | pass | 3 |
| A prompt that no output shows | crates/mu-model/tests/unseen.rs: a_prompt_that_no_output_shows_does_not_mark | covered | pass | 3 |
| A prompt that only an output of all worlds shows | crates/mu-model/tests/unseen.rs: a_prompt_that_only_an_output_of_all_worlds_shows_does_not_mark | covered | pass | 3 |
| A custom event of a script | crates/mu-model/tests/unseen.rs: a_custom_event_that_an_output_shows_marks | covered | pass | 3 |
| A custom event that no output shows | crates/mu-model/tests/unseen.rs: a_custom_event_that_no_output_shows_does_not_mark | covered | pass | 3 |
| An echo event of a script | crates/mu-model/tests/unseen.rs: the_echo_of_a_script_marks | covered | pass | 3 |
| A connect | crates/mu-model/tests/unseen.rs: a_connect_does_not_mark | covered | pass | 3 |
| A login | crates/mu-model/tests/unseen.rs: a_login_does_not_mark | covered | pass | 3 |
| A message | crates/mu-model/tests/unseen.rs: a_message_does_not_mark | covered | pass | 3 |
| A script error | crates/mu-model/tests/unseen.rs: a_script_error_does_not_mark | covered | pass | 3 |
| The echo of a send | crates/mu-model/tests/unseen.rs: the_echo_of_a_send_does_not_mark | covered | pass | 3 |
| The echo of a send that an output shows | crates/mu-model/tests/unseen.rs: the_echo_of_a_send_that_an_output_shows_does_not_mark | covered | pass | 3 |
| The send of a script | crates/mu-model/tests/unseen.rs: the_send_of_a_script_does_not_mark | covered | pass | 3 |
| An echo event of the player | crates/mu-model/tests/unseen.rs: an_echo_event_does_not_mark | partial | pass | 3 |
| The connection drops | crates/mu-model/tests/unseen.rs: a_lost_connection_marks | covered | pass | 3 |
| A lost connection that no output shows | crates/mu-model/tests/unseen.rs: a_lost_connection_that_no_output_shows_marks | covered | pass | 3 |
| A failed attempt to reconnect | crates/mu-model/tests/unseen.rs: a_failed_attempt_to_reconnect_does_not_mark | covered | pass | 3 |
| A world that never connected | crates/mu-model/tests/unseen.rs: a_disconnect_of_a_world_that_was_not_connected_does_not_mark | covered | pass | 3 |
| A refused send of a world that is not the current world | crates/mu-model/tests/unseen.rs: a_returned_send_marks | covered | pass | 3 |
| A line that an omit hides | crates/mu-model/tests/unseen.rs: a_line_that_an_omit_hides_does_not_mark | covered | pass | 3 |
| A line with a bad stream name | crates/mu-model/tests/unseen.rs: a_line_with_a_bad_stream_name_marks | covered | pass | 3 |
| An empty prompt | crates/mu-model/tests/unseen.rs: an_empty_prompt_does_not_mark | covered | pass | 3 |
| A prompt of only a color code | crates/mu-model/tests/unseen.rs: a_prompt_of_only_a_color_code_does_not_mark | covered | pass | 3 |
| A line of the current world | crates/mu-model/tests/unseen.rs: a_line_of_the_current_world_does_not_mark | covered | pass | 3 |
| The connection of the current world drops | crates/mu-model/tests/unseen.rs: a_lost_connection_of_the_current_world_does_not_mark | covered | pass | 3 |
| Next world | crates/mu-tui/tests/app.rs: alt_right_moves_focus | covered | pass | 3 |
| The second pair | crates/mu-tui/tests/app.rs: the_second_pair_moves_the_focus | covered | pass | 3 |
| Ctrl+N and Ctrl+P keep the current world | crates/mu-tui/tests/app.rs: ctrl_n_and_ctrl_p_keep_the_focus | covered | pass | 3 |
| Wrap around | crates/mu-tui/tests/app.rs: alt_left_wraps_around | covered | pass | 3 |
| Next world wraps at the end | crates/mu-tui/tests/app.rs: alt_right_wraps_at_the_end | covered | pass | 3 |
| Keys with no world | crates/mu-tui/tests/app.rs: keys_with_no_world | covered | pass | 3 |
| One world stays the current world | crates/mu-tui/tests/app.rs: one_world_keeps_focus | covered | pass | 3 |
| Activity mark | crates/mu-tui/tests/app.rs: activity_mark | covered | pass | 3 |
| An anti-idle line gives no mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_gives_no_mark | covered | pass | 3 |
| An anti-idle line in an output of all worlds gives no mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_in_a_pane_of_all_worlds_gives_no_mark | covered | pass | 3 |
| The reply to an anti-idle line gives a mark | crates/mu-tui/tests/app.rs: the_reply_to_an_anti_idle_line_gives_a_mark | covered | pass | 3 |
| An anti-idle line keeps a mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_keeps_a_mark | covered | pass | 3 |
| A hidden echo gives no mark | crates/mu-tui/tests/app.rs: a_hidden_echo_gives_no_mark | partial | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-model --test unseen --locked` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/focus|wraps|keys_with_no_world/)'` (round 3)
- exit 0: `ls .changes/unreleased` (round 3)
- exit 0: `mise run check` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_shown_line_marks)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_shown_line_of_another_stream_marks)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_that_no_output_shows_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_shown_line_of_a_quiet_stream_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_of_a_quiet_and_a_loud_stream_marks)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_that_only_an_output_of_all_worlds_shows_marks)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_prompt_with_text_marks)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_prompt_that_no_output_shows_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_prompt_that_only_an_output_of_all_worlds_shows_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_custom_event_that_an_output_shows_marks)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_custom_event_that_no_output_shows_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=the_echo_of_a_script_marks)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_connect_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_login_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_message_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_script_error_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=the_echo_of_a_send_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=the_echo_of_a_send_that_an_output_shows_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=the_send_of_a_script_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=an_echo_event_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_lost_connection_marks)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_lost_connection_that_no_output_shows_marks)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_failed_attempt_to_reconnect_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_disconnect_of_a_world_that_was_not_connected_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_returned_send_marks)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_that_an_omit_hides_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_with_a_bad_stream_name_marks)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=an_empty_prompt_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_prompt_of_only_a_color_code_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_of_the_current_world_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_lost_connection_of_the_current_world_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=alt_right_moves_focus)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_second_pair_moves_the_focus)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_n_and_ctrl_p_keep_the_focus)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=alt_left_wraps_around)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=alt_right_wraps_at_the_end)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=keys_with_no_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_world_keeps_focus)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=activity_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_gives_no_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_in_a_pane_of_all_worlds_gives_no_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_reply_to_an_anti_idle_line_gives_a_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_keeps_a_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hidden_echo_gives_no_mark)'` (round 3)

## Dropped

None.

## Lens notes

- verify: All ten tasks of apply.json are done, and every verification run passed.
- verify: Read check of task 3.1 holds: docs/src/content/docs/guides/client.md, The unseen mark, lists the events that mark, says the drop of a live connection marks, and names a failed attempt to reconnect and the echo of a send among the events that give no mark.
- verify: Read check of task 3.2 holds: docs/src/content/docs/guides/layouts.md, Quiet streams, says an output that shows a quiet stream shows its lines, but those lines give no mark.
- verify: the_echo_of_a_send_does_not_mark uses the layout default, which shows no sent, so on its own it does not prove the kind check of an input; the_echo_of_a_send_that_an_output_shows_does_not_mark and the_send_of_a_script_does_not_mark prove that check, so no finding.
- verify: The waits: the tests of unseen.rs feed the core through the Rig and read the snapshot after; they rely on no wait.
- verify: Invariants I1, I2 and I3 are enforced at the paths that design.md names, and each named test exists.
- verify: Decisions D1 to D4 match the code: is_news in server.rs, the double route with the quiet and mu streams removed, the state read before World::note, and give_back unchanged in texts.rs.
- verify: No row of prior.json is raised again: the omit, the current world, the lost connection with no output, the bad stream name, the color-code prompt and the send of a script each have code and a test at head.
- verify: The read checks of tasks.md belong to batch 1, so this batch reads none.
- verify: an_anti_idle_line_gives_no_mark (unchanged) is also refused by the route in the default layout, but an_anti_idle_line_in_a_pane_of_all_worlds_gives_no_mark uses a layout with sent loud and in a pane, so the kind rule of is_news is what it proves.
- verify: D5 holds: view.rs draws the mark from the field unseen of the snapshot, and the diff changes no code of mu-tui.
- verify: The tests of this batch are synchronous model tests with no wait.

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
| R-11 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-model/tests/unseen.rs",285] | fixed | d69356982eecbe5bef36178ff54041e104aa4230 | 3 |  |  | an_echo_event_does_not_mark still passes when is_news counts every echo event: is_echo routes an echo of the player to the stream sent, which the layout default does not show and makes quiet, so keys is empty and is_news returns false before the source check. No test proves the source check of an echo event, though the requirement says whatever the layout shows. |
| R-12 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",2826] | fixed | d69356982eecbe5bef36178ff54041e104aa4230 | 3 |  | severity? should-fix 0.68 | a_hidden_echo_gives_no_mark uses the default layout, where no output shows the stream sent and sent is quiet. So is_news returns false at keys.is_empty() (and again at the quiet filter) before the kind rule matters, and the test still passes when is_news accepts an input of the player. It cannot prove I3 or the SHALL sentence 'whatever the layout shows' for a hidden echo, and the mu-model echo tests do not set echo = hide. |
| R-13 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Other events give no unseen mark"] | fixed | d69356982eecbe5bef36178ff54041e104aa4230 | 3 |  |  | the requirement 'Other events give no unseen mark' is PARTIAL: The code holds every part of the sentence: each kind but a game line, a game prompt, a custom event and a script echo falls to `_ => false`. But the only test of the scenario An echo event of the player passes with the source check of the ECHO arm removed, because the layout default shows no sent (ver-1). |
| R-14 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The tab of a world marks unseen news"] | fixed | d69356982eecbe5bef36178ff54041e104aa4230 | 3 |  |  | the requirement 'The tab of a world marks unseen news' is PARTIAL: The code holds: is_news gives no mark to any input event, and focus_on clears the mark. But the only test of the scenario 'A hidden echo gives no mark' is masked (ver-1). In the default layout, the route refuses the mark, so the test passes with the echo rule of is_news removed. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Fixed-20261220-164937.691.yaml | 7b7e42dca2cc8a99691b2f91bf7b30524cab1556 | sha256:35016c8f58e0aae6c9be28bb2c6125caf1eb34a85033bd9d1e0e35df8d7e7ef0 |
| crates/mu-model/src/server.rs | 5a3a9b68b21fe613d03faf2986f6609946554ad9 | sha256:df083d38e57beec99f8da3006e6b40946e7b06383e6d5f7cf4cf6b7a6266d17a |
| crates/mu-model/tests/support/mod.rs | 08202393e2a756b4b9b8b54af3d6c44a8f92f94b | sha256:070f702a874cc0d8b422bd17d8639cfc4f3d5a1c5951cea3b699c041157bccda |
| crates/mu-model/tests/unseen.rs | 0e3eb6188a2f76f0144eb62bb0f9e0e67a9a9604 | sha256:8147e3509a1d96a52c8e2010e2bff0d62e50d4582d6279587bb1ceee3adc714f |
| crates/mu-tui/tests/app.rs | 31d1cc8ad9f05bfa78debae8e2d59be3a9f478ca | sha256:f42c06a5681489c84d2e298bd67b1aa3afcc36fd1b27e199df9d73d195fed6b2 |
| docs/src/content/docs/guides/client.md | 70fdea4564eff1b3ddf601a50ae1761a5c79b7c6 | sha256:323a114f90eb6b5d4787eb0f828364a96944a3b5a521d41630e526d65d597c4d |
| docs/src/content/docs/guides/layouts.md | b6e4e6e2ba18a7beea5dd08c445bc4c554475999 | sha256:d700f6e8cca8e58fc576f10fb3faa86ae47e5482e87514983155451a6cf66ff4 |
| openspec/changes/activity-mark/.openspec.yaml | 211f73ac57112b78df283b56626a80bc44853b15 |  |
| openspec/changes/activity-mark/clarify.md | 36bcb2a069bfa41484ea40d1fa9dce55bf5c3478 |  |
| openspec/changes/activity-mark/design.md | c3824c31a7ecd20dc15a3c06a5a385f853862488 |  |
| openspec/changes/activity-mark/explore.md | 78aaf58b42598609c0fd8d40761b1c2ba606317c |  |
| openspec/changes/activity-mark/proposal.md | b44e71723bcfd17e8e4b96ec2a049cf2826cb77b |  |
| openspec/changes/activity-mark/specs/client-model/spec.md | 4e8d8dc8a769d2ea9127bd6cfe3d86c20f71bb4b |  |
| openspec/changes/activity-mark/specs/terminal-client/spec.md | 942a57eca95712499a86a6845bef33f128b7db30 |  |
| openspec/changes/activity-mark/tasks.md | sha256:02005774fbd0f80a932982d2714c9d3ab9572da2d311b49322a6209de689e375 |  |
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
