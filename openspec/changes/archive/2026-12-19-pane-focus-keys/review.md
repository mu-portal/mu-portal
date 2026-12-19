---
verdict: approve
phase: implementation
reviewed_at: 2026-12-19T12:54:10+00:00
head: 0db15a1c4b28de1e048ae5ac63521720618fdb59
round: 4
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

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-10 | suggestion | deferred | No test runs a real terminal; the owner checks Alt+Up and Alt+Down by hand in Ghostty on macOS | https://github.com/seanb4t/mu-portal/issues/669 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 03f6a621e73863a515383274049684d28f852c12 | 99d80ce6665fde5658cdfabc0e7fcccf666e040ce1cd75ac27bbc5735ddfec78 | 0d36f28c5dd3 | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | 4ea735d20b5d89ca440ed285319fface11a07962 | 83c2e5efff1c16c29724b11b72b128509e395be5b50a1a6923f335b5be4d0938 | 4c3e834ff72d | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | f87808467d6e2b821ae20f27d33aab14d537b010 | 3253843d3ec847c37ee4d3b04d16794dec15bd005456faa739019ea47f53659a | 4c3e834ff72d | approve | 0 | 0 | 0 | 11 |  |
| 4 | implementation | pass | 0db15a1c4b28de1e048ae5ac63521720618fdb59 | 3253843d3ec847c37ee4d3b04d16794dec15bd005456faa739019ea47f53659a | 4c3e834ff72d | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Each front end runs an entry the same way | MET | crates/mu-tui/src/update.rs:1002 — "pub(crate) fn run_entry(model: &mut Model, entry: EntryId, arg: Option<String>) -> Vec<Effect> {"; crates/mu-tui/src/update.rs:555 — "let mut effects = run_entry(model, entry, None);"; crates/mu-tui/src/update.rs:1182 — "run_entry(model, entry, arg)"; crates/mu-tui/src/update.rs:1420 — "(Some(entry), Sent::Entry(call)) => run_entry(model, entry, call.arg),"; crates/mu-model/src/commands.rs:391 — "return Err(format!("{shown} is not a command, because {reason}"));"; crates/mu-tui/src/keymap.rs:715 — "keymap.bind(Chord::with(code, Modifiers::ALT), EntryId::of(entry));"; crates/mu-cli/tests/client.rs:1098 — "for input in [ALT_RIGHT, b"/focus-next\\r"] {"; crates/mu-cli/tests/client.rs:1102 — ".wait_top("the focus on beta/bryn", \|top\| top.contains("[beta/bryn]"))"; crates/mu-cli/tests/client.rs:4534 — "client.send(b"focus-next\\r");"; crates/mu-tui/tests/app.rs:2070 — "bad_command(&mut app, "/undo", "not a command")," |  | 4 |
| The keys table binds a key to an entry | MET | crates/mu-tui/src/keymap.rs:715 — "keymap.bind(Chord::with(code, Modifiers::ALT), EntryId::of(entry));"; crates/mu-tui/src/keymap.rs:542 — "keymap.unbind_clashes(sequence);"; crates/mu-tui/src/keymap.rs:563 — "Binding::None => keymap.bind(chord, EntryId::of("ignore")),"; crates/mu-tui/src/keymap.rs:701 — "keymap.bind(Chord::ctrl('n'), EntryId::of("history-next"));"; crates/mu-cli/tests/client.rs:1579 — ""\\"alt+right\\" = \\"focus-prev\\"","; crates/mu-cli/tests/client.rs:1600 — ""\\"ctrl+n\\" = \\"focus-next\\"","; crates/mu-cli/tests/client.rs:1622 — "client.rows()[0].contains("[alpha/aria]"),"; crates/mu-cli/tests/client.rs:1538 — ".wait_top("the focus", \|top\| top.contains(&focus))"; crates/mu-config/tests/keys.rs:106 — "[parse("alt+.").to_string(), parse("alt+period").to_string()]," |  | 4 |
| The blocks of the screen | MET | crates/mu-config/src/layout/block.rs:67 — "max: 8,"; crates/mu-config/src/layout/block.rs:76 — "max: 4,"; crates/mu-tui/src/keymap.rs:710 — "(KeyCode::Right, "focus-next"),"; crates/mu-tui/src/keymap.rs:715 — "keymap.bind(Chord::with(code, Modifiers::ALT), EntryId::of(entry));"; crates/mu-cli/tests/client.rs:1896 — "client.send(ALT_RIGHT);"; crates/mu-cli/tests/client.rs:1910 — "("beta/bryn", "hi")"; crates/mu-cli/tests/client.rs:1913 — "client.rows().iter().all(\|row\| !row.contains("alpha/aria")),"; crates/mu-cli/tests/layout.rs:326 — "bad_layout(&lines, &[FILE, "output"]).await;"; crates/mu-cli/tests/layout.rs:345 — "bad_layout(&["editor"], &[FILE, "main"]).await;" |  | 4 |
| A layout can hold several editors | MET | crates/mu-config/src/layout/tree.rs:250 — ""an earlier line places a block with this id, so give this block its own id with `as`","; crates/mu-tui/src/model.rs:583 — ".get(&PaneKey::new(Owner::of(self.focused()), id.clone()))"; crates/mu-tui/src/keymap.rs:712 — "(KeyCode::Left, "focus-prev"),"; crates/mu-tui/tests/app.rs:3481 — "assert_eq!(text_of(&app, "alpha/aria", "scratch"), "two");"; crates/mu-tui/tests/app.rs:3494 — "[("alpha/aria", "two")]"; crates/mu-tui/tests/app.rs:3505 — "press(&mut app, alt(KeyCode::Right));"; crates/mu-tui/tests/app.rs:3508 — "assert_eq!(app.input(), "two");"; crates/mu-cli/tests/layout.rs:331 — "bad_layout(&["editor", "editor above editor"], &["line 2", "editor"]).await;"; crates/mu-cli/tests/layout.rs:338 — "bad_layout(&lines, &[FILE, "editor"]).await;" |  | 4 |
| The built-in styles of the entry view parts | MET | crates/mu-config/src/theme.rs:452 — "(Part::ModalHeading, style("#c678dd", true, false)),"; crates/mu-config/src/theme.rs:453 — "(Part::ModalKey, style("#e5c07b", false, false)),"; crates/mu-config/src/theme.rs:458 — "reverse: Some(true),"; crates/mu-tui/src/keymap.rs:710 — "(KeyCode::Right, "focus-next"),"; crates/mu-tui/src/entry_view.rs:419 — "Span::styled(self.keys_text(id).to_owned(), styles.key),"; crates/mu-tui/src/entry_view.rs:699 — "Span::styled(text, if on { base.patch(style) } else { base })"; crates/mu-tui/tests/app.rs:5534 — "let keys = modal_cells(&app, &buffer, focus, "alt+right");"; crates/mu-tui/tests/app.rs:5540 — ") && keys.iter().all(\|cell\| cell.fg == xterm(0xe5, 0xc0, 0x7b))"; crates/mu-tui/tests/app.rs:5522 — "first && !second && row.starts_with("send ") && next.starts_with("send-lines "),"; crates/mu-cli/tests/client.rs:4573 — ".is_some_and(\|cell\| cell.underline() && !cell.inverse())" |  | 4 |
| The keys of an entry come from the keymaps in use | MET | crates/mu-tui/src/keymap.rs:710 — "(KeyCode::Right, "focus-next"),"; crates/mu-tui/src/keymap.rs:711 — "(KeyCode::Down, "focus-next"),"; crates/mu-tui/src/entry_view.rs:148 — "let chords = keymap.keys_of(id).into_iter().map(\|chord\| {"; crates/mu-tui/src/entry_view.rs:141 — "let keymap = if !is_modal(id) {"; crates/mu-tui/tests/update.rs:3256 — "send.contains("enter, ctrl+m") && quit.contains("ctrl+c, ctrl+d"),"; crates/mu-tui/tests/app.rs:7839 — "assert!(help_has(&app, "alt+right, alt+down, ctrl+g f n"));"; crates/mu-tui/tests/app.rs:5187 — "assert!(row.contains("enter"), "{row}");"; crates/mu-cli/tests/client.rs:4377 — "["alt+right", "alt+down", "alt+n"]"; crates/mu-cli/tests/client.rs:4399 — "!row.contains("alt+right") && row.contains("alt+down")," |  | 4 |
| The keys of an entry show its key sequences | MET | crates/mu-tui/src/entry_view.rs:162 — "chords"; crates/mu-tui/src/entry_view.rs:163 — ".chain(sequences)"; crates/mu-tui/src/entry_view.rs:717 — ".unwrap_or_else(\|\| LEADER.to_owned())"; crates/mu-tui/src/keymap.rs:733 — "keymap.bind(Self::leader_chord(), EntryId::of("leader"));"; crates/mu-tui/tests/app.rs:7839 — "assert!(help_has(&app, "alt+right, alt+down, ctrl+g f n"));"; crates/mu-tui/tests/app.rs:7854 — ""ctrl+o l n""; crates/mu-tui/tests/app.rs:7868 — "assert!(help_after(&[("ctrl+g", "none")], "leader l n"));" |  | 4 |
| The default sequences of the panes | MET | crates/mu-tui/src/keymap.rs:596 — "pub const DEFAULT_SEQUENCES: [(&'static str, &'static str); 14] = ["; crates/mu-tui/src/keymap.rs:715 — "keymap.bind(Chord::with(code, Modifiers::ALT), EntryId::of(entry));"; crates/mu-tui/src/keymap.rs:737 — "keymap.bind_sequence(sequence, EntryId::of(entry));"; crates/mu-tui/tests/app.rs:7781 — "press(&mut app, alt(KeyCode::Right));"; crates/mu-tui/tests/app.rs:7782 — "let moved = top(&mut app) == "alpha/aria [beta/bryn]";"; crates/mu-tui/tests/app.rs:7774 — "press_all(&mut app, &[ctrl_g(), letter('h')]);"; crates/mu-tui/tests/arrange.rs:781 — "assert!(app.arranges());"; crates/mu-tui/tests/arrange.rs:142 — "rows[23].starts_with("enter save  esc cancel  a-z pick")," |  | 4 |
| Keys move the focus | MET | crates/mu-tui/src/keymap.rs:710 — "(KeyCode::Right, "focus-next"),"; crates/mu-tui/src/keymap.rs:715 — "keymap.bind(Chord::with(code, Modifiers::ALT), EntryId::of(entry));"; crates/mu-tui/src/keymap.rs:701 — "keymap.bind(Chord::ctrl('n'), EntryId::of("history-next"));"; crates/mu-tui/tests/app.rs:429 — "assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");"; crates/mu-tui/tests/app.rs:484 — "("[alpha/aria] beta/bryn*", "[alpha/aria] beta/bryn*")"; crates/mu-tui/tests/app.rs:472 — "("alpha/aria [beta/bryn]", "[alpha/aria] beta/bryn")"; crates/mu-tui/tests/keymap.rs:426 — "fn the_focus_keys_are_off_ctrl_n_and_ctrl_p() {" |  | 4 |
| Each world keeps its own scroll position | MET | crates/mu-tui/src/keymap.rs:712 — "(KeyCode::Left, "focus-prev"),"; crates/mu-tui/tests/app.rs:871 — "("alpha/aria [beta/bryn]", before)" |  | 4 |
| Alt+Enter sends each line as a command | MET | crates/mu-tui/src/keymap.rs:670 — "Chord::with(KeyCode::Enter, Modifiers::ALT),"; crates/mu-tui/tests/app.rs:1098 — "assert_eq!(app.focused(), Some("beta/bryn"));"; crates/mu-tui/tests/app.rs:1101 — "[("alpha/aria", "two")]"; crates/mu-cli/tests/client.rs:789 — "(Some(one), Some(two)) => one < two && editor_rows(rows, 1) == [""]," |  | 4 |
| The sends to a world go in order | MET | crates/mu-tui/src/keymap.rs:667 — "keymap.bind(Chord::plain(KeyCode::Enter), EntryId::of("send"));"; crates/mu-tui/tests/app.rs:1157 — "assert_eq!(press(&mut app, key(KeyCode::Enter)), []);"; crates/mu-tui/tests/app.rs:1237 — "[("beta/bryn", "one")]"; crates/mu-tui/tests/app.rs:1221 — "assert_eq!(update(&mut app, Msg::Reply(taken(&first))), []);" |  | 4 |
| A refusal changes only its world | MET | crates/mu-tui/src/keymap.rs:710 — "(KeyCode::Right, "focus-next"),"; crates/mu-tui/tests/app.rs:2475 — "assert_eq!(app.input(), "typed");"; crates/mu-tui/tests/app.rs:2480 — "assert_eq!(app.input(), "b1");"; crates/mu-tui/tests/app.rs:2482 — "assert_eq!(app.input(), "b2");" |  | 4 |
| The client takes back the texts that wait when the stream ends | MET | crates/mu-tui/src/keymap.rs:710 — "(KeyCode::Right, "focus-next"),"; crates/mu-tui/tests/app.rs:1400 — ""2 lines that waited went back""; crates/mu-tui/tests/app.rs:1878 — "assert!(shows(&mut app, "1 line of alpha/aria, 1 line of beta/bryn"));"; crates/mu-tui/tests/app.rs:1882 — "assert_eq!(app.input(), "b2");"; crates/mu-tui/tests/app.rs:1422 — "assert_eq!(app.input(), "two");" |  | 4 |
| Each world keeps an input history | MET | crates/mu-model/src/history.rs:6 — "pub const HISTORY_LIMIT: usize = 1000;"; crates/mu-tui/src/update.rs:1311 — "let Some(text) = world.and_then(\|world\| model.core().older(world, draft)) else {"; crates/mu-tui/tests/app.rs:2281 — "assert_eq!(app.input(), "");"; crates/mu-tui/tests/app.rs:2290 — "assert_eq!(app.history("alpha/aria"), Some(vec!["one", "two"]));"; crates/mu-model/tests/history.rs:15 — "fn history_drops_the_oldest_past_1000() {" |  | 4 |
| Each world keeps its own editor | MET | crates/mu-tui/src/keymap.rs:712 — "(KeyCode::Left, "focus-prev"),"; crates/mu-tui/tests/app.rs:2399 — "assert_eq!(app.input(), "other");"; crates/mu-tui/tests/app.rs:2409 — "assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");"; crates/mu-tui/tests/app.rs:2428 — "assert_eq!(app.input(), "draft");" |  | 4 |
| Ctrl+P and Ctrl+N act as Up and Down | MET | crates/mu-tui/src/keymap.rs:700 — "keymap.bind(Chord::ctrl('p'), EntryId::of("history-prev"));"; crates/mu-tui/src/update.rs:1305 — "if textarea.cursor().0 > 0 {"; crates/mu-tui/tests/app.rs:2361 — "assert_eq!((older.as_str(), app.input().as_str()), ("one", "draft"));"; crates/mu-tui/tests/app.rs:2371 — "assert_eq!(app.input(), "ax\\nb");" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A key and a command give the same focus | crates/mu-cli/tests/client.rs: a_key_and_a_command_give_the_same_focus | covered | pass | 4 |
| An editing entry is not a command | crates/mu-tui/tests/app.rs: an_editing_entry_is_not_a_command | covered | pass | 4 |
| The palette and a key give the same focus | crates/mu-cli/tests/client.rs: the_palette_and_a_key_give_the_same_focus | covered | pass | 4 |
| A new binding | crates/mu-cli/tests/client.rs: a_new_binding | covered | pass | 4 |
| The default keys stay | crates/mu-cli/tests/client.rs: the_default_keys_stay | covered | pass | 4 |
| A removed binding | crates/mu-cli/tests/client.rs: a_removed_binding | covered | pass | 4 |
| A binding replaces a default | crates/mu-cli/tests/client.rs: a_binding_replaces_a_default | covered | pass | 4 |
| A layer brings back the old focus keys | crates/mu-cli/tests/client.rs: a_layer_brings_back_the_old_focus_keys | covered | pass | 4 |
| None on a key with a modifier | crates/mu-cli/tests/client.rs: none_on_a_key_with_a_modifier | covered | pass | 4 |
| No tabs | crates/mu-cli/tests/client.rs: no_tabs | covered | pass | 4 |
| The editor alone | crates/mu-cli/tests/layout.rs: the_editor_alone | covered | pass | 4 |
| Nine outputs | crates/mu-cli/tests/layout.rs: nine_outputs | covered | pass | 4 |
| Two editors keep two texts | crates/mu-tui/tests/app.rs: two_editors_keep_two_texts | covered | pass | 4 |
| Enter sends the editor with the input focus | crates/mu-tui/tests/app.rs: enter_sends_the_editor_with_the_input_focus | covered | pass | 4 |
| One text for each world | crates/mu-tui/tests/app.rs: one_text_for_each_world | covered | pass | 4 |
| A second editor with no id | crates/mu-cli/tests/layout.rs: a_second_editor_with_no_id | covered | pass | 4 |
| Five editors | crates/mu-cli/tests/layout.rs: five_editors | covered | pass | 4 |
| The selected row | crates/mu-tui/tests/app.rs: the_selected_row | covered | pass | 4 |
| A heading and a key | crates/mu-tui/tests/app.rs: a_heading_and_a_key | covered | pass | 4 |
| A theme that changes the selection | crates/mu-cli/tests/client.rs: a_theme_that_changes_the_selection | covered | pass | 4 |
| The keys of an entry | crates/mu-tui/tests/update.rs: the_keys_of_an_entry; crates/mu-tui/tests/app.rs: the_help_lists_a_default_sequence | covered | pass | 4 |
| The keys of an arrange entry | crates/mu-tui/tests/app.rs: the_help_lists_the_keys_of_arrange_mode | covered | pass | 4 |
| The keys of a layer | crates/mu-cli/tests/client.rs: the_keys_of_a_layer | covered | pass | 4 |
| A removed key does not show | crates/mu-cli/tests/client.rs: a_removed_key_does_not_show | covered | pass | 4 |
| A default sequence | crates/mu-tui/tests/app.rs: the_help_lists_a_default_sequence | covered | pass | 4 |
| A sequence follows the leader key | crates/mu-tui/tests/app.rs: a_sequence_follows_the_leader_key | covered | pass | 4 |
| A sequence with no leader key | crates/mu-tui/tests/app.rs: a_sequence_with_no_leader_key | covered | pass | 4 |
| The leader opens the help | crates/mu-tui/tests/app.rs: the_leader_opens_the_help | covered | pass | 4 |
| The leader starts arrange mode | crates/mu-tui/tests/arrange.rs: the_leader_starts_arrange_mode; crates/mu-tui/tests/arrange.rs: the_letters | covered | pass | 4 |
| Each default key of an entry still works | crates/mu-tui/tests/app.rs: each_default_chord_still_works | covered | pass | 4 |
| Next world | crates/mu-tui/tests/app.rs: alt_right_moves_focus | covered | pass | 4 |
| The second pair | crates/mu-tui/tests/app.rs: the_second_pair_moves_the_focus | covered | pass | 4 |
| Ctrl+N and Ctrl+P keep the focus | crates/mu-tui/tests/app.rs: ctrl_n_and_ctrl_p_keep_the_focus | covered | pass | 4 |
| Wrap around | crates/mu-tui/tests/app.rs: alt_left_wraps_around | covered | pass | 4 |
| Next world wraps at the end | crates/mu-tui/tests/app.rs: alt_right_wraps_at_the_end | covered | pass | 4 |
| Keys with no world | crates/mu-tui/tests/app.rs: keys_with_no_world | covered | pass | 4 |
| One world keeps the focus | crates/mu-tui/tests/app.rs: one_world_keeps_focus | covered | pass | 4 |
| Activity mark | crates/mu-tui/tests/app.rs: activity_mark | covered | pass | 4 |
| An anti-idle line gives no mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_gives_no_mark | covered | pass | 4 |
| An anti-idle line in a pane of all worlds gives no mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_in_a_pane_of_all_worlds_gives_no_mark | covered | pass | 4 |
| The reply to an anti-idle line gives a mark | crates/mu-tui/tests/app.rs: the_reply_to_an_anti_idle_line_gives_a_mark | covered | pass | 4 |
| An anti-idle line keeps a mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_keeps_a_mark | covered | pass | 4 |
| A hidden echo gives a mark | crates/mu-tui/tests/app.rs: a_hidden_echo_marks_a_world_out_of_focus | covered | pass | 4 |
| Back to a scrolled world | crates/mu-tui/tests/app.rs: back_to_a_scrolled_world | covered | pass | 4 |
| Each line is a command | crates/mu-tui/tests/app.rs: each_line_is_a_command; crates/mu-cli/tests/client.rs: alt_enter_sends_each_line | covered | pass | 4 |
| The focus moves between two lines | crates/mu-tui/tests/app.rs: focus_moves_between_two_lines | covered | pass | 4 |
| Two sends of Enter | crates/mu-tui/tests/app.rs: sends_to_a_world_go_one_at_a_time | covered | pass | 4 |
| A send while lines wait | crates/mu-tui/tests/app.rs: send_goes_after_the_lines_that_wait | covered | pass | 4 |
| A send of each line while a send waits | crates/mu-tui/tests/app.rs: lines_go_after_a_send_with_the_same_text | covered | pass | 4 |
| A send to another world | crates/mu-tui/tests/app.rs: send_to_another_world_does_not_wait | covered | pass | 4 |
| An answer names its send | crates/mu-tui/tests/app.rs: an_answer_names_its_send | covered | pass | 4 |
| A refusal out of focus | crates/mu-tui/tests/app.rs: a_refusal_out_of_focus | covered | pass | 4 |
| The stream ends while lines wait | crates/mu-tui/tests/app.rs: the_stream_ends_while_lines_wait | covered | pass | 4 |
| Lines of two worlds wait | crates/mu-tui/tests/app.rs: lines_of_two_worlds_wait | covered | pass | 4 |
| The server resets while lines wait | crates/mu-tui/tests/app.rs: the_server_resets_while_lines_wait | covered | pass | 4 |
| A send enters the history | crates/mu-tui/tests/app.rs: a_send_enters_the_history | covered | pass | 4 |
| A pose is one entry | crates/mu-tui/tests/app.rs: a_pose_is_one_entry | covered | pass | 4 |
| No empty entry | crates/mu-tui/tests/app.rs: no_empty_entry | covered | pass | 4 |
| Each world has its own history | crates/mu-tui/tests/app.rs: each_world_has_its_own_history | covered | pass | 4 |
| No repeat | crates/mu-tui/tests/app.rs: no_repeat | covered | pass | 4 |
| An escaped slash in the history | crates/mu-tui/tests/app.rs: an_escaped_slash_in_the_history | covered | pass | 4 |
| Down with no walk | crates/mu-tui/tests/app.rs: down_with_no_walk | covered | pass | 4 |
| A send during a walk | crates/mu-tui/tests/app.rs: a_send_during_a_walk | covered | pass | 4 |
| A focus change keeps each editor | crates/mu-tui/tests/app.rs: a_focus_change_keeps_each_editor | covered | pass | 4 |
| A walk stays with its world | crates/mu-tui/tests/app.rs: a_walk_stays_with_its_world | covered | pass | 4 |
| Ctrl+P and Ctrl+N walk the history | crates/mu-tui/tests/app.rs: ctrl_p_and_ctrl_n_walk_the_history | covered | pass | 4 |
| Ctrl+P inside a pose moves the cursor | crates/mu-tui/tests/app.rs: ctrl_p_inside_a_pose_moves_the_cursor | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-tui --test keymap --locked` (round 4)
- exit 0: `cargo nextest run -p mu-tui --locked` (round 4)
- exit 0: `cargo nextest run -p mu-cli --locked` (round 4)
- exit 0: `mise run docs:check` (round 4)
- exit 0: `mise run lint:changes` (round 4)
- exit 0: `mise run check` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_key_and_a_command_give_the_same_focus)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_editing_entry_is_not_a_command)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_palette_and_a_key_give_the_same_focus)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_new_binding)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_default_keys_stay)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_removed_binding)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_binding_replaces_a_default)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_layer_brings_back_the_old_focus_keys)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=none_on_a_key_with_a_modifier)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_tabs)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_editor_alone)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=nine_outputs)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_editors_keep_two_texts)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_sends_the_editor_with_the_input_focus)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_text_for_each_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_second_editor_with_no_id)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=five_editors)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_selected_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_heading_and_a_key)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_theme_that_changes_the_selection)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_keys_of_an_entry)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_help_lists_a_default_sequence)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_help_lists_the_keys_of_arrange_mode)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_keys_of_a_layer)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_removed_key_does_not_show)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_sequence_follows_the_leader_key)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_sequence_with_no_leader_key)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_the_help)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_leader_starts_arrange_mode)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_letters)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=each_default_chord_still_works)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=alt_right_moves_focus)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_second_pair_moves_the_focus)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_n_and_ctrl_p_keep_the_focus)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=alt_left_wraps_around)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=alt_right_wraps_at_the_end)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=keys_with_no_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_world_keeps_focus)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=activity_mark)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_gives_no_mark)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_in_a_pane_of_all_worlds_gives_no_mark)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_reply_to_an_anti_idle_line_gives_a_mark)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_keeps_a_mark)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hidden_echo_marks_a_world_out_of_focus)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=back_to_a_scrolled_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=each_line_is_a_command)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=alt_enter_sends_each_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=focus_moves_between_two_lines)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=sends_to_a_world_go_one_at_a_time)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=send_goes_after_the_lines_that_wait)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=lines_go_after_a_send_with_the_same_text)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=send_to_another_world_does_not_wait)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_answer_names_its_send)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refusal_out_of_focus)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_stream_ends_while_lines_wait)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=lines_of_two_worlds_wait)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_server_resets_while_lines_wait)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_send_enters_the_history)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_pose_is_one_entry)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_empty_entry)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=each_world_has_its_own_history)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_repeat)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_escaped_slash_in_the_history)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=down_with_no_walk)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_send_during_a_walk)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_focus_change_keeps_each_editor)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_walk_stays_with_its_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_p_and_ctrl_n_walk_the_history)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_p_inside_a_pose_moves_the_cursor)'` (round 4)

## Dropped

None.

## Lens notes

- verify: No task is open: apply.json lists all 6 tasks done, and tasks.md has no Post-merge group.
- verify: The three read checks of task 3.1 hold at head: client.md lines 615-621 and 842 name the focus keys, what Ctrl+P and Ctrl+N do, the layer that brings the old keys back, and Alt+Up, Alt+Down and the leader sequences for macOS terminals; first-run.md lines 66-69 name the focus keys and Ctrl+P and Ctrl+N with Up and Down.
- verify: I1 holds: keymap.rs lines 700-716 bind Ctrl+P and Ctrl+N to the history entries and the four Alt arrows to the focus entries, and the_focus_keys_are_off_ctrl_n_and_ctrl_p in crates/mu-tui/tests/keymap.rs asserts all six. I2 has its test the_guide_lists_every_default_key at crates/mu-tui/tests/keymap.rs:385.
- verify: Wait: a_key_and_a_command_give_the_same_focus sends Alt+Right after wait_greeting, which waits for the greeting row of alpha/aria only. move_focus in crates/mu-model/src/commands.rs:517 needs beta/bryn in the worlds the client showed. I did not trace when the client learns beta/bryn relative to that greeting, so I cannot name a failing order; the same wait served the earlier Ctrl+N press of this test.
- verify: The layer tests wait with wait_greeting only. That proves the layer is in the panes keymap: crates/mu-cli/src/client.rs:159-173 fetches the client configuration before it builds the core, and Model::new (crates/mu-tui/src/model.rs:145-146) applies it before the first frame. So no unproven-wait.
- verify: Each changed layer test distinguishes the code under test: without the layer, Alt+Right in a_binding_replaces_a_default gives beta/bryn, not gamma/gil; Ctrl+N in a_layer_brings_back_the_old_focus_keys runs history-next and keeps alpha/aria; Alt+Right in a_removed_binding gives beta/bryn.
- verify: The key syntax parts of the SHALL sentence are code from before the change, in mu-config. crates/mu-config/tests/keys.rs covers them, and mise run check passed with exit 0.
- verify: a_new_binding and none_on_a_key_with_a_modifier have no change in the diff. They still hold for their scenarios at head.
- verify: The blocks of the screen: no_tabs sends ALT_RIGHT (b"\\x1b[1;3C") and asserts both the beta/bryn greeting on screen and the player event (beta/bryn, hi). With Alt+Right unbound the key falls through to the editor, the focus stays on alpha/aria, and both the wait and the event assertion fail, so the test is not masked.
- verify: A layout can hold several editors: one_text_for_each_world presses Alt+Right then Alt+Left and asserts app.input() is empty then two, and that scratch of beta/bryn is empty. Without either binding the focus does not move and an assertion fails.
- verify: The scenarios The editor alone, Nine outputs, A second editor with no id and Five editors are unchanged by this change. Their tests in crates/mu-cli/tests/layout.rs go through bad_layout, which asserts exactly one stderr line with each text, exit code 1 and empty stdout, and the verification runs passed them.
- verify: The sentence part 'The editors of a world SHALL share the input history' has no scenario in the delta. It holds at head: the_editors_share_the_history in crates/mu-tui/tests/app.rs:3582 sends from editor, then walks Up in scratch and gets one.
- verify: Wait in no_tabs: attached_showing waits for the alpha/aria greeting before ALT_RIGHT, and no_tabs waits for the beta/bryn greeting on the client's own screen before it sends hi, so the focus state is proven in the client under test. The last assertion (no row holds alpha/aria) assumes the custom layout is already in use when the greeting shows. I could not name an order in which it arrives later, so this is no finding.
- verify: Batch 4 grades one requirement. Open tasks and read checks belong to batch 1. apply.json lists all six tasks as done.
- verify: a_heading_and_a_key finds `alt+right` in the row of focus-next with row.find(..).expect, so the test panics if the default keymap stops binding Alt+Right. The cell color check then proves the modal-key style.
- verify: The pty test a_theme_that_changes_the_selection waits on the screen until its condition holds. That wait checks the asserted state itself, so it is not an unproven wait. CTRL_SHIFT_P passed (run 26), so the palette still opens now that Ctrl+P runs history-prev.
- verify: Batch 5 grades only its two requirements; the read checks of tasks.md belong to batch 1.
- verify: The waits of the_keys_of_a_layer and a_removed_key_does_not_show rest on open_help and wait_rows on the row of focus-next. The keys of a row are computed in EntryView::new at the open of the help from the keymap that configure() set from seen.configuration; the layer reaches the client in the server state before the greeting that attached_env waits for, and a_removed_key_does_not_show also requires alt+down in the row, so a partly drawn row cannot pass. No order in which either test fails with correct code was found, so no unproven-wait finding.
- verify: The help code (crates/mu-tui/src/entry_view.rs EntryView::new, leader_text, sequence_text) is unchanged by the change; the grades rest on the new bind order in Keymap::default (Alt+Right then Alt+Down for focus-next) and on keys_of returning chords in bind order.
- verify: DEFAULT_SEQUENCES at crates/mu-tui/src/keymap.rs:596-611 holds exactly the 14 sequences that the requirement lists; the only other bind_sequence call (keymap.rs:547) binds the sequences of a configured layer, not a default.
- verify: help_has (crates/mu-tui/tests/app.rs:2092) checks Layout::Help, so the_leader_opens_the_help asserts the THEN of its scenario.
- verify: Without the Alt+Right binding, Keymap::get falls back to plain Right, which has no entry, so each_default_chord_still_works fails on a missing binding; the old Ctrl+N binding gives no masking because the test presses Alt+Right.
- verify: Every verification run passed (0 failed); each test named in the matrix is in verification-runs.txt or ran in the full mu-tui and mu-cli runs.
- verify: ctrl_p_inside_a_pose_moves_the_cursor would also pass with the Ctrl+P binding at crates/mu-tui/src/keymap.rs:700 removed, because the editor library moves the cursor up on Ctrl+P by itself. The scenario still holds and the test fails if history_prev ignores the cursor row (update.rs:1305); the binding itself is guarded by ctrl_p_and_ctrl_n_walk_the_history and the_focus_keys_are_off_ctrl_n_and_ctrl_p, so no finding.
- verify: The new pty tests alt_down_moves_the_focus_in_a_terminal and alt_up_moves_the_focus_back_in_a_terminal (crates/mu-cli/tests/client.rs:1587, 1592) send the key after wait_greeting, the old helper that key_gives_focus uses. A comment at client.rs:810 says the client drops keys during the replay; I could not name an order of events in which the greeting shows and a later key is still dropped, so no unproven-wait finding.
- verify: Prior rows R-4 to R-7 and R-9 are fixed at head: ctrl_n_and_ctrl_p_keep_the_focus checks after each key, and back_to_a_scrolled_world, focus_moves_between_two_lines, a_walk_stays_with_its_world and focus_is_always_valid press the Alt keys and assert the move.
- verify: Decisions D1, D2 and D3 match the code: the Alt arrows are bound in the order Right, Down, Left, Up, and Ctrl+P and Ctrl+N bind history-prev and history-next exactly, with NO_FALLBACK unchanged. Invariant I1 is enforced at keymap.rs and tested by the_focus_keys_are_off_ctrl_n_and_ctrl_p.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"Client: move the pane keys for the focus between worlds off Ctrl+N and Ctrl+P."] | resolved | resolved in round 3 from fixed b4824d7bad3e300a39cd3c89db6572e86c806be1 | 1 |  |  | The main spec client-commands keeps Ctrl+N as the key that moves the focus in two scenarios, and no delta of the change modifies them. After the archive, the spec contradicts the goal and the change's own scenario, and task 2.2 moves their pty test to Alt+Right, away from its scenario. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The help lists `focus-next` as `alt+right, alt+down, ctrl+g f n`."] | resolved | resolved in round 3 from fixed b4824d7bad3e300a39cd3c89db6572e86c806be1 | 1 |  |  | The main spec client-theme has the scenario 'A heading and a key', whose THEN needs `ctrl+n` in the row of `focus-next`. The change removes that key from the row, and no delta modifies the scenario, so it is false after the archive. |
| R-3 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","What Changes"],"Esc then an arrow is the code that a terminal sends for Alt and that arrow."] | resolved | resolved in round 3 from fixed b4824d7bad3e300a39cd3c89db6572e86c806be1 | 1 |  |  | The proposal says that Esc then an arrow is the code of Alt and that arrow, so the TinyFugue Esc+Left is the new key. At head, termina reads Esc Esc as Escape alone, so Esc before a legacy arrow code (`\\x1b\\x1b[D`) gives alert-dismiss and the text `[D` in the editor. Only `CSI 1;3D` reaches the new binding. |
| R-4 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: Ctrl+N and Ctrl+P keep the focus"],"**WHEN** the user presses Ctrl+N and then Ctrl+P"] | resolved | resolved in round 3 from fixed b4824d7bad3e300a39cd3c89db6572e86c806be1 | 1 |  |  | The scenario Ctrl+N and Ctrl+P keep the focus checks the top row only after both keys. With two worlds the old bindings move next and then back, so the planned test passes with Ctrl+N and Ctrl+P still bound to the focus entries. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",833] | resolved | resolved in round 3 from fixed b4824d7bad3e300a39cd3c89db6572e86c806be1 | 1 |  |  | back_to_a_scrolled_world, the test of Back to a scrolled world, still passes unchanged after the change: Ctrl+N and Ctrl+P then walk an empty history, the focus never moves, and the pane rows stay equal. Task 2.1 finds the presses to change only by failing tests. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",1055] | resolved | resolved in round 3 from fixed b4824d7bad3e300a39cd3c89db6572e86c806be1 | 1 |  |  | focus_moves_between_two_lines, the test of The focus moves between two lines, passes unchanged after the change: Ctrl+N becomes history-next on an empty editor, and the send of two still goes to alpha/aria with no focus move at all. |
| R-7 | 1 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",2340] | resolved | resolved in round 3 from fixed b4824d7bad3e300a39cd3c89db6572e86c806be1 | 1 |  |  | a_walk_stays_with_its_world passes unchanged after the change: Ctrl+N ends the walk to draft and Ctrl+P walks back to one, so both assertions hold with no focus move. |
| R-8 | 1 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",4368] | resolved | resolved in round 3 from fixed b4824d7bad3e300a39cd3c89db6572e86c806be1 | 1 |  |  | a_removed_key_does_not_show binds ctrl+n to none and asserts the row has no ctrl+n. After the change that holds whatever alt+right does, and task 2.2 only changes tests that expect ctrl+n, not one that expects its absence. |
| R-9 | 1 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",935] | resolved | resolved in round 3 from fixed b4824d7bad3e300a39cd3c89db6572e86c806be1 | 1 |  |  | The property test focus_is_always_valid presses ctrl n and ctrl p for its Next and Previous steps. After the change those run the history entries, the focus never moves by key, and the property passes without testing the wrap of either direction. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"\\u2192 Alt+Up and Alt+Down, and the leader sequences, still work. The guide says so."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/669; reason: No test runs a real terminal; the owner checks Alt+Up and Alt+Down by hand in Ghostty on macOS |  |  | severity? should-fix 0.68 | The mitigation of the Ghostty and Terminal.app risk depends on Alt+Up and Alt+Down reaching mu on macOS. The exploration accepted that on the condition of a check by hand in Ghostty, but no task does that check, and the proposal calls the keys untested. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["dependency",["termina@0.4.0","src/parse.rs"],191] | resolved | resolved in round 3 from fixed b4824d7bad3e300a39cd3c89db6572e86c806be1 | 1 |  | severity? should-fix 0.78 | A terminal that sends Alt+Left as Esc followed by the arrow code in one write (ESC ESC [ D) reaches mu as Escape, then the typed text [D: termina reads ESC ESC as Escape and restarts at the next byte. The proposal says Esc then an arrow is the Alt code, and Not covered lists only the slow two-press case. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["artifact",["proposal.md","What Changes"],"Ctrl+Alt+Left and Ctrl+Alt+Right keep their meaning in the editor: the start and the end of the line."] | resolved | resolved in round 3 from fixed b4824d7bad3e300a39cd3c89db6572e86c806be1 | 1 |  |  | The proposal says Ctrl+Alt+Left and Ctrl+Alt+Right keep their editor meaning, but no scenario or planned test presses a focus key with an extra modifier. Keymap::get falls back to the plain arrow, which has no entry, so it holds today with no test to keep it. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Changed-20261219-072857.859.yaml | 23df7cf55e926a59b88960da11ee5db6db210162 | sha256:d1e191c1b3814086bd44788eff5c2d4f364a0ecd58635a6696bcf1e40abcad6c |
| crates/mu-cli/tests/client.rs | eb6ff954428798f43ae823eb5441ec519b22d37d | sha256:fba66450ee91bf2a0231909520f10d7a43014cc2dd63f63afe3360f9c905c001 |
| crates/mu-tui/src/keymap.rs | f65683b9f3ab79bccd4195b38f0fc52b95695922 | sha256:181d24bdd34447a60fb605bc2e1e33d98f42a443eb8be53b4cb72cd9307dff5f |
| crates/mu-tui/tests/app.rs | 3090fbb49700617b0f236e3a20db210fb0471c51 | sha256:1ce2db98ae874b2b649bb6b25556490f61b0c852a2cfd403469aeb65595e56f2 |
| crates/mu-tui/tests/arrange.rs | 2c09ae0c0b940fa0d81eee7e8b70e695edc0b0d6 | sha256:73baa3cca261254c251817a230660dbe8e8583f7a467ed555e8d7c709446e336 |
| crates/mu-tui/tests/editor.rs | 31bc253d2336dcd33a50d2316ae4b0cd4b5fb1af | sha256:84bd646476732ba535c23b3408c5d98cd961e5b65ea14db6c6373118b14f62e2 |
| crates/mu-tui/tests/history_search.rs | a1811743fa91a074f383bacc22261f5d197ab9f6 | sha256:abb8f84d7eeb75feff481a871210b464128ebc6a18a42e762e6079267a107dc6 |
| crates/mu-tui/tests/keymap.rs | 36570b0053b99a3171a261b1028b896e71a30c07 | sha256:70d79f2d26fa18d60ebda52d6d4734da3be40e8a59f3e08a5a2665ffd5699f0c |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | 0f5e0d1fe071b2bd3a5d38bf14dfab2a7703e3e5 | sha256:8e12efee3951a733c51852d0fd537a114c0c9062c09148d91f62b48c0da85dff |
| crates/mu-tui/tests/update.rs | 40eb7af97efd0d1253874a05ead9176312d8c41a | sha256:dad97b6a6665a363a9ac393dffe27f2e8b143dfd3f43223d3a00122db0cc87e4 |
| docs/src/content/docs/guides/client.md | 6e4c306e5057cb66916a95f0370509227ac3cd14 | sha256:041d6b333822e3a92c37048993c94c5c89a570775bfc904706c15b253abb1f24 |
| docs/src/content/docs/guides/first-run.md | ffa0271c5381e8a1efbd8ace39e191a401ca3130 | sha256:75b64c1e438af3827ec09021fb7d99de568f9a53014fdc5a101eb1615094b8ee |
| openspec/changes/pane-focus-keys/.openspec.yaml | befbe6bd3ef9fb31e05d9c0d1877d0068ce344b8 |  |
| openspec/changes/pane-focus-keys/clarify.md | 8e921793b4a09b967a8c2f5778bef0900c3d15bf |  |
| openspec/changes/pane-focus-keys/design.md | fbca3ba2a73c587cccb9bbdde573d0d6eaf74787 |  |
| openspec/changes/pane-focus-keys/explore.md | 8ae612d5707e181abd6c4619cf240ea7de894d02 |  |
| openspec/changes/pane-focus-keys/proposal.md | ee73ad0e83128d953f227bccd728739f12d65330 |  |
| openspec/changes/pane-focus-keys/specs/client-commands/spec.md | ed27b4b857a191c1a7ed13f4919b27e867622a8f |  |
| openspec/changes/pane-focus-keys/specs/client-config/spec.md | a0b55705374460ab6498e5eb53320645616d4572 |  |
| openspec/changes/pane-focus-keys/specs/client-layout/spec.md | 64f184485355ff6c0b80e81edfaac8191b4a20c0 |  |
| openspec/changes/pane-focus-keys/specs/client-theme/spec.md | dfdfba168ffcceb874433b53179f350ca9cd7269 |  |
| openspec/changes/pane-focus-keys/specs/entry-view/spec.md | ac324274356e872ce5e9befac1ba7208e8fd42c7 |  |
| openspec/changes/pane-focus-keys/specs/key-sequences/spec.md | 8f1c5a21328000b29fbe1b7edbdd344a8d061e89 |  |
| openspec/changes/pane-focus-keys/specs/terminal-client/spec.md | 58c5ae4e05951c4eb98fedc0c792eb08d199f76f |  |
| openspec/changes/pane-focus-keys/tasks.md | sha256:4f0b9c2eb26758a9115220831d0cac0862bff42f0ec797139d05b29736671639 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-19)

Verdict approve at head 4ea735d20b5d89ca440ed285319fface11a07962.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
