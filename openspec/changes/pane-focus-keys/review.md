---
verdict: approve
phase: implementation
reviewed_at: 2026-12-19T12:38:12+00:00
head: f87808467d6e2b821ae20f27d33aab14d537b010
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

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Each front end runs an entry the same way | MET | crates/mu-tui/src/keymap.rs:713 — "keymap.bind(Chord::with(code, Modifiers::ALT), EntryId::of(entry));"; crates/mu-tui/src/update.rs:1420 — "(Some(entry), Sent::Entry(call)) => run_entry(model, entry, call.arg),"; crates/mu-tui/src/update.rs:1182 — "run_entry(model, entry, arg)"; crates/mu-model/src/commands.rs:391 — "return Err(format!("{shown} is not a command, because {reason}"));"; crates/mu-cli/tests/client.rs:1098 — "for input in [ALT_RIGHT, b"/focus-next\\r"] {"; crates/mu-tui/tests/app.rs:2070 — "bad_command(&mut app, "/undo", "not a command"),"; crates/mu-cli/tests/client.rs:4520 — ".wait_top("the focus on beta/bryn", \|top\| top.contains("[beta/bryn]"))" |  | 3 |
| The keys table binds a key to an entry | MET | crates/mu-tui/src/keymap.rs:708 — "(KeyCode::Right, "focus-next"),"; crates/mu-tui/src/keymap.rs:699 — "keymap.bind(Chord::ctrl('n'), EntryId::of("history-next"));"; crates/mu-tui/src/keymap.rs:562 — "Binding::None => keymap.bind(chord, EntryId::of("ignore")),"; crates/mu-tui/src/keymap.rs:541 — "keymap.unbind_clashes(sequence);"; crates/mu-cli/tests/client.rs:1558 — "ALT_RIGHT,"; crates/mu-cli/tests/client.rs:1579 — ""\\"alt+right\\" = \\"focus-prev\\"","; crates/mu-cli/tests/client.rs:1590 — ""\\"ctrl+n\\" = \\"focus-next\\"","; crates/mu-cli/tests/client.rs:1612 — "client.rows()[0].contains("[alpha/aria]"),"; crates/mu-cli/tests/client.rs:1630 — "assert_eq!(event.text, "hi!");" |  | 3 |
| The blocks of the screen | MET | crates/mu-tui/src/keymap.rs:708 — "(KeyCode::Right, "focus-next"),"; crates/mu-tui/src/keymap.rs:713 — "keymap.bind(Chord::with(code, Modifiers::ALT), EntryId::of(entry));"; crates/mu-config/src/layout/mod.rs:160 — "format!("a layout holds `{}` at most {} times", row.name, row.max),"; crates/mu-cli/tests/client.rs:1886 — "client.send(ALT_RIGHT);"; crates/mu-cli/tests/client.rs:1899 — "(event.world.as_str(), event.text.as_str()),"; crates/mu-cli/tests/client.rs:1903 — "client.rows().iter().all(\|row\| !row.contains("alpha/aria")),"; crates/mu-cli/tests/layout.rs:326 — "bad_layout(&lines, &[FILE, "output"]).await;"; crates/mu-cli/tests/layout.rs:345 — "bad_layout(&["editor"], &[FILE, "main"]).await;" |  | 3 |
| A layout can hold several editors | MET | crates/mu-tui/src/keymap.rs:710 — "(KeyCode::Left, "focus-prev"),"; crates/mu-tui/src/model.rs:583 — ".get(&PaneKey::new(Owner::of(self.focused()), id.clone()))"; crates/mu-tui/tests/app.rs:3505 — "press(&mut app, alt(KeyCode::Right));"; crates/mu-tui/tests/app.rs:3506 — "assert_eq!(app.input(), "");"; crates/mu-tui/tests/app.rs:3508 — "assert_eq!(app.input(), "two");"; crates/mu-tui/tests/app.rs:3494 — "[("alpha/aria", "two")]"; crates/mu-cli/tests/layout.rs:331 — "bad_layout(&["editor", "editor above editor"], &["line 2", "editor"]).await;"; crates/mu-cli/tests/layout.rs:338 — "bad_layout(&lines, &[FILE, "editor"]).await;" |  | 3 |
| The built-in styles of the entry view parts | MET | crates/mu-config/src/theme.rs:452 — "(Part::ModalHeading, style("#c678dd", true, false)),"; crates/mu-config/src/theme.rs:453 — "(Part::ModalKey, style("#e5c07b", false, false)),"; crates/mu-tui/src/view.rs:276 — "let selected = crate::theme::patch(model.theme.style(Part::ModalSelected), truecolor);"; crates/mu-tui/src/keymap.rs:708 — "(KeyCode::Right, "focus-next"),"; crates/mu-tui/tests/app.rs:5534 — "let keys = modal_cells(&app, &buffer, focus, "alt+right");"; crates/mu-tui/tests/app.rs:5522 — "first && !second && row.starts_with("send ") && next.starts_with("send-lines "),"; crates/mu-cli/tests/client.rs:4557 — ".is_some_and(\|cell\| cell.underline() && !cell.inverse())"; crates/mu-config/tests/theme.rs:157 — "assert_eq!(theme.style(part), &style, "{}", part.name());" |  | 3 |
| The keys of an entry come from the keymaps in use | MET | crates/mu-tui/src/entry_view.rs:141 — "let keymap = if !is_modal(id) {"; crates/mu-tui/src/entry_view.rs:148 — "let chords = keymap.keys_of(id).into_iter().map(\|chord\| {"; crates/mu-tui/src/keymap.rs:708 — "(KeyCode::Right, "focus-next"),"; crates/mu-tui/tests/update.rs:3256 — "send.contains("enter, ctrl+m") && quit.contains("ctrl+c, ctrl+d"),"; crates/mu-tui/tests/app.rs:7839 — "assert!(help_has(&app, "alt+right, alt+down, ctrl+g f n"));"; crates/mu-tui/tests/app.rs:5187 — "assert!(row.contains("enter"), "{row}");"; crates/mu-cli/tests/client.rs:4364 — ".is_some_and(\|row\| row.contains("alt+right") && row.contains("alt+n"))"; crates/mu-cli/tests/client.rs:4383 — "!row.contains("alt+right") && row.contains("alt+down")," |  | 3 |
| The keys of an entry show its key sequences | MET | crates/mu-tui/src/entry_view.rs:162 — ".chain(sequences)"; crates/mu-tui/src/entry_view.rs:709 — ".find_map(Chord::name)"; crates/mu-tui/src/entry_view.rs:717 — ".unwrap_or_else(\|\| LEADER.to_owned())"; crates/mu-tui/tests/app.rs:7839 — "assert!(help_has(&app, "alt+right, alt+down, ctrl+g f n"));"; crates/mu-tui/tests/app.rs:7853 — "&[("ctrl+o", "leader"), ("ctrl+g", "none")],"; crates/mu-tui/tests/app.rs:7868 — "assert!(help_after(&[("ctrl+g", "none")], "leader l n"));" |  | 3 |
| The default sequences of the panes | MET | crates/mu-tui/src/keymap.rs:596 — "("leader f n", "focus-next"),"; crates/mu-tui/src/keymap.rs:732 — "for (text, entry) in Self::DEFAULT_SEQUENCES {"; crates/mu-tui/src/keymap.rs:708 — "(KeyCode::Right, "focus-next"),"; crates/mu-tui/tests/app.rs:7775 — "assert!(help_has(&app, "leader"));"; crates/mu-tui/tests/arrange.rs:781 — "assert!(app.arranges());"; crates/mu-tui/tests/arrange.rs:142 — "rows[23].starts_with("enter save  esc cancel  a-z pick"),"; crates/mu-tui/tests/app.rs:7782 — "let moved = top(&mut app) == "alpha/aria [beta/bryn]";" |  | 3 |
| Keys move the focus | MET | crates/mu-tui/src/keymap.rs:708 — "(KeyCode::Right, "focus-next"),"; crates/mu-tui/src/keymap.rs:699 — "keymap.bind(Chord::ctrl('n'), EntryId::of("history-next"));"; crates/mu-tui/tests/app.rs:467 — "press(&mut app, alt(KeyCode::Down));"; crates/mu-tui/tests/app.rs:484 — "("[alpha/aria] beta/bryn*", "[alpha/aria] beta/bryn*")"; crates/mu-tui/tests/app.rs:429 — "assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");" |  | 3 |
| Each world keeps its own scroll position | MET | crates/mu-tui/src/keymap.rs:710 — "(KeyCode::Left, "focus-prev"),"; crates/mu-tui/tests/app.rs:871 — "("alpha/aria [beta/bryn]", before)" |  | 3 |
| Alt+Enter sends each line as a command | MET | crates/mu-tui/src/keymap.rs:669 — "EntryId::of("send-lines"),"; crates/mu-tui/tests/app.rs:1098 — "assert_eq!(app.focused(), Some("beta/bryn"));"; crates/mu-cli/tests/client.rs:789 — "(Some(one), Some(two)) => one < two && editor_rows(rows, 1) == [""]," |  | 3 |
| The sends to a world go in order | MET | crates/mu-tui/src/keymap.rs:708 — "(KeyCode::Right, "focus-next"),"; crates/mu-tui/tests/app.rs:1237 — "[("beta/bryn", "one")]"; crates/mu-tui/tests/app.rs:1220 — "assert_eq!((second.text(), second.id() == first.id()), ("one", false));" |  | 3 |
| A refusal changes only its world | MET | crates/mu-tui/src/keymap.rs:708 — "(KeyCode::Right, "focus-next"),"; crates/mu-tui/tests/app.rs:2480 — "assert_eq!(app.input(), "b1");" |  | 3 |
| The client takes back the texts that wait when the stream ends | MET | crates/mu-tui/src/keymap.rs:708 — "(KeyCode::Right, "focus-next"),"; crates/mu-tui/tests/app.rs:1882 — "assert_eq!(app.input(), "b2");"; crates/mu-tui/tests/app.rs:1400 — ""2 lines that waited went back"" |  | 3 |
| Each world keeps an input history | MET | crates/mu-tui/src/update.rs:1311 — "let Some(text) = world.and_then(\|world\| model.core().older(world, draft)) else {"; crates/mu-tui/tests/app.rs:2279 — "press(&mut app, alt(KeyCode::Right));"; crates/mu-tui/tests/app.rs:2281 — "assert_eq!(app.input(), "");" |  | 3 |
| Each world keeps its own editor | MET | crates/mu-tui/src/keymap.rs:708 — "(KeyCode::Right, "focus-next"),"; crates/mu-tui/tests/app.rs:2409 — "assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");"; crates/mu-tui/tests/app.rs:2397 — "assert_eq!(app.input(), "draft");" |  | 3 |
| Ctrl+P and Ctrl+N act as Up and Down | MET | crates/mu-tui/src/keymap.rs:698 — "keymap.bind(Chord::ctrl('p'), EntryId::of("history-prev"));"; crates/mu-tui/src/update.rs:1305 — "if textarea.cursor().0 > 0 {"; crates/mu-tui/tests/app.rs:2361 — "assert_eq!((older.as_str(), app.input().as_str()), ("one", "draft"));"; crates/mu-tui/tests/app.rs:2371 — "assert_eq!(app.input(), "ax\\nb");" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A key and a command give the same focus | crates/mu-cli/tests/client.rs: a_key_and_a_command_give_the_same_focus | covered | pass | 3 |
| An editing entry is not a command | crates/mu-tui/tests/app.rs: an_editing_entry_is_not_a_command | covered | pass | 3 |
| The palette and a key give the same focus | crates/mu-cli/tests/client.rs: the_palette_and_a_key_give_the_same_focus | covered | pass | 3 |
| A new binding | crates/mu-cli/tests/client.rs: a_new_binding | covered | pass | 3 |
| The default keys stay | crates/mu-cli/tests/client.rs: the_default_keys_stay | covered | pass | 3 |
| A removed binding | crates/mu-cli/tests/client.rs: a_removed_binding | covered | pass | 3 |
| A binding replaces a default | crates/mu-cli/tests/client.rs: a_binding_replaces_a_default | covered | pass | 3 |
| A layer brings back the old focus keys | crates/mu-cli/tests/client.rs: a_layer_brings_back_the_old_focus_keys | covered | pass | 3 |
| None on a key with a modifier | crates/mu-cli/tests/client.rs: none_on_a_key_with_a_modifier | covered | pass | 3 |
| No tabs | crates/mu-cli/tests/client.rs: no_tabs | covered | pass | 3 |
| The editor alone | crates/mu-cli/tests/layout.rs: the_editor_alone | covered | pass | 3 |
| Nine outputs | crates/mu-cli/tests/layout.rs: nine_outputs | covered | pass | 3 |
| Two editors keep two texts | crates/mu-tui/tests/app.rs: two_editors_keep_two_texts | covered | pass | 3 |
| Enter sends the editor with the input focus | crates/mu-tui/tests/app.rs: enter_sends_the_editor_with_the_input_focus | covered | pass | 3 |
| One text for each world | crates/mu-tui/tests/app.rs: one_text_for_each_world | covered | pass | 3 |
| A second editor with no id | crates/mu-cli/tests/layout.rs: a_second_editor_with_no_id | covered | pass | 3 |
| Five editors | crates/mu-cli/tests/layout.rs: five_editors | covered | pass | 3 |
| The selected row | crates/mu-tui/tests/app.rs: the_selected_row | covered | pass | 3 |
| A heading and a key | crates/mu-tui/tests/app.rs: a_heading_and_a_key | covered | pass | 3 |
| A theme that changes the selection | crates/mu-cli/tests/client.rs: a_theme_that_changes_the_selection | covered | pass | 3 |
| The keys of an entry | crates/mu-tui/tests/update.rs: the_keys_of_an_entry; crates/mu-tui/tests/app.rs: the_help_lists_a_default_sequence | covered | pass | 3 |
| The keys of an arrange entry | crates/mu-tui/tests/app.rs: the_help_lists_the_keys_of_arrange_mode | covered | pass | 3 |
| The keys of a layer | crates/mu-cli/tests/client.rs: the_keys_of_a_layer; crates/mu-cli/tests/client.rs: a_removed_key_does_not_show | covered | pass | 3 |
| A removed key does not show | crates/mu-cli/tests/client.rs: a_removed_key_does_not_show | covered | pass | 3 |
| A default sequence | crates/mu-tui/tests/app.rs: the_help_lists_a_default_sequence | covered | pass | 3 |
| A sequence follows the leader key | crates/mu-tui/tests/app.rs: a_sequence_follows_the_leader_key | covered | pass | 3 |
| A sequence with no leader key | crates/mu-tui/tests/app.rs: a_sequence_with_no_leader_key | covered | pass | 3 |
| The leader opens the help | crates/mu-tui/tests/app.rs: the_leader_opens_the_help | covered | pass | 3 |
| The leader starts arrange mode | crates/mu-tui/tests/arrange.rs: the_leader_starts_arrange_mode; crates/mu-tui/tests/arrange.rs: the_letters | covered | pass | 3 |
| Each default key of an entry still works | crates/mu-tui/tests/app.rs: each_default_chord_still_works | covered | pass | 3 |
| Next world | crates/mu-tui/tests/app.rs: alt_right_moves_focus | covered | pass | 3 |
| The second pair | crates/mu-tui/tests/app.rs: the_second_pair_moves_the_focus | covered | pass | 3 |
| Ctrl+N and Ctrl+P keep the focus | crates/mu-tui/tests/app.rs: ctrl_n_and_ctrl_p_keep_the_focus | covered | pass | 3 |
| Wrap around | crates/mu-tui/tests/app.rs: alt_left_wraps_around | covered | pass | 3 |
| Next world wraps at the end | crates/mu-tui/tests/app.rs: alt_right_wraps_at_the_end | covered | pass | 3 |
| Keys with no world | crates/mu-tui/tests/app.rs: keys_with_no_world | covered | pass | 3 |
| One world keeps the focus | crates/mu-tui/tests/app.rs: one_world_keeps_focus | covered | pass | 3 |
| Activity mark | crates/mu-tui/tests/app.rs: activity_mark | covered | pass | 3 |
| An anti-idle line gives no mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_gives_no_mark | covered | pass | 3 |
| An anti-idle line in a pane of all worlds gives no mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_in_a_pane_of_all_worlds_gives_no_mark | covered | pass | 3 |
| The reply to an anti-idle line gives a mark | crates/mu-tui/tests/app.rs: the_reply_to_an_anti_idle_line_gives_a_mark | covered | pass | 3 |
| An anti-idle line keeps a mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_keeps_a_mark | covered | pass | 3 |
| A hidden echo gives a mark | crates/mu-tui/tests/app.rs: a_hidden_echo_marks_a_world_out_of_focus | covered | pass | 3 |
| Back to a scrolled world | crates/mu-tui/tests/app.rs: back_to_a_scrolled_world | covered | pass | 3 |
| Each line is a command | crates/mu-tui/tests/app.rs: each_line_is_a_command; crates/mu-cli/tests/client.rs: alt_enter_sends_each_line | covered | pass | 3 |
| The focus moves between two lines | crates/mu-tui/tests/app.rs: focus_moves_between_two_lines | covered | pass | 3 |
| Two sends of Enter | crates/mu-tui/tests/app.rs: sends_to_a_world_go_one_at_a_time | covered | pass | 3 |
| A send while lines wait | crates/mu-tui/tests/app.rs: send_goes_after_the_lines_that_wait | covered | pass | 3 |
| A send of each line while a send waits | crates/mu-tui/tests/app.rs: lines_go_after_a_send_with_the_same_text | covered | pass | 3 |
| A send to another world | crates/mu-tui/tests/app.rs: send_to_another_world_does_not_wait | covered | pass | 3 |
| An answer names its send | crates/mu-tui/tests/app.rs: an_answer_names_its_send | covered | pass | 3 |
| A refusal out of focus | crates/mu-tui/tests/app.rs: a_refusal_out_of_focus | covered | pass | 3 |
| The stream ends while lines wait | crates/mu-tui/tests/app.rs: the_stream_ends_while_lines_wait | covered | pass | 3 |
| Lines of two worlds wait | crates/mu-tui/tests/app.rs: lines_of_two_worlds_wait | covered | pass | 3 |
| The server resets while lines wait | crates/mu-tui/tests/app.rs: the_server_resets_while_lines_wait | covered | pass | 3 |
| A send enters the history | crates/mu-tui/tests/app.rs: a_send_enters_the_history | covered | pass | 3 |
| A pose is one entry | crates/mu-tui/tests/app.rs: a_pose_is_one_entry | covered | pass | 3 |
| No empty entry | crates/mu-tui/tests/app.rs: no_empty_entry | covered | pass | 3 |
| Each world has its own history | crates/mu-tui/tests/app.rs: each_world_has_its_own_history | covered | pass | 3 |
| No repeat | crates/mu-tui/tests/app.rs: no_repeat | covered | pass | 3 |
| An escaped slash in the history | crates/mu-tui/tests/app.rs: an_escaped_slash_in_the_history | covered | pass | 3 |
| Down with no walk | crates/mu-tui/tests/app.rs: down_with_no_walk | covered | pass | 3 |
| A send during a walk | crates/mu-tui/tests/app.rs: a_send_during_a_walk | covered | pass | 3 |
| A focus change keeps each editor | crates/mu-tui/tests/app.rs: a_focus_change_keeps_each_editor | covered | pass | 3 |
| A walk stays with its world | crates/mu-tui/tests/app.rs: a_walk_stays_with_its_world | covered | pass | 3 |
| Ctrl+P and Ctrl+N walk the history | crates/mu-tui/tests/app.rs: ctrl_p_and_ctrl_n_walk_the_history | covered | pass | 3 |
| Ctrl+P inside a pose moves the cursor | crates/mu-tui/tests/app.rs: ctrl_p_inside_a_pose_moves_the_cursor | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-tui --test keymap --locked` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked` (round 3)
- exit 0: `mise run docs:check` (round 3)
- exit 0: `mise run lint:changes` (round 3)
- exit 0: `mise run check` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_key_and_a_command_give_the_same_focus)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_editing_entry_is_not_a_command)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_palette_and_a_key_give_the_same_focus)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_new_binding)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_default_keys_stay)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_removed_binding)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_binding_replaces_a_default)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_layer_brings_back_the_old_focus_keys)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=none_on_a_key_with_a_modifier)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_tabs)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_editor_alone)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=nine_outputs)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_editors_keep_two_texts)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_sends_the_editor_with_the_input_focus)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_text_for_each_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_second_editor_with_no_id)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=five_editors)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_selected_row)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_heading_and_a_key)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_theme_that_changes_the_selection)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_keys_of_an_entry)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_help_lists_a_default_sequence)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_help_lists_the_keys_of_arrange_mode)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_keys_of_a_layer)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_removed_key_does_not_show)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_sequence_follows_the_leader_key)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_sequence_with_no_leader_key)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_the_help)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_leader_starts_arrange_mode)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_letters)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=each_default_chord_still_works)'` (round 3)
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
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hidden_echo_marks_a_world_out_of_focus)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=back_to_a_scrolled_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=each_line_is_a_command)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=alt_enter_sends_each_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=focus_moves_between_two_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=sends_to_a_world_go_one_at_a_time)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=send_goes_after_the_lines_that_wait)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=lines_go_after_a_send_with_the_same_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=send_to_another_world_does_not_wait)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_answer_names_its_send)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refusal_out_of_focus)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_stream_ends_while_lines_wait)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=lines_of_two_worlds_wait)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_server_resets_while_lines_wait)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_send_enters_the_history)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_pose_is_one_entry)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_empty_entry)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=each_world_has_its_own_history)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_repeat)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_escaped_slash_in_the_history)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=down_with_no_walk)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_send_during_a_walk)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_focus_change_keeps_each_editor)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_walk_stays_with_its_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_p_and_ctrl_n_walk_the_history)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_p_inside_a_pose_moves_the_cursor)'` (round 3)

## Dropped

None.

## Lens notes

- verify: The sentence of 'Each front end runs an entry the same way' is unchanged from the main spec. At head a key (update.rs:555), a command (update.rs:1420) and the palette (update.rs:1182) all end in run_entry, and commands.rs:391 refuses an editing entry as a command.
- verify: a_key_and_a_command_give_the_same_focus sends ALT_RIGHT (\\x1b[1;3C) after wait_greeting, which waits for the client itself to draw the greeting of alpha/aria, so the client is in raw mode and reading keys. Without the Alt+Right binding the focus stays on alpha/aria and wait_top fails, so the test fails without the behavior.
- verify: the_palette_and_a_key_give_the_same_focus opens the list with CTRL_SHIFT_P in the kitty encoding (\\x1b[112;6u), so the new Ctrl+P binding to history-prev does not reach it. The 'as after Alt+Right' part rests on the key test of the first scenario.
- verify: Invariants I1 and I2 hold: Keymap::default binds Ctrl+N and Ctrl+P only to history-next and history-prev (keymap.rs:698-699), and the tests the_focus_keys_are_off_ctrl_n_and_ctrl_p and the_guide_lists_every_default_key exist in crates/mu-tui/tests/keymap.rs.
- verify: Decisions D1 to D4 match the code and the guides: the Alt arrows bind in the order of D1, the Ctrl+P and Ctrl+N binding is exact, the pty tests use \\x1b[1;3C and \\x1b[1;3D, and the layer example drops its ctrl+n line.
- verify: Both read checks of task 3.1 hold: client.md (Default keys, and Keys that a terminal does not send) and first-run.md (the key table) make their statements.
- verify: All six verification runs exited 0. Every task of apply.json is done.
- verify: Waits: key_gives_focus and a_removed_binding send keys after with_layer, which waits for the greeting. The client gets the layer bindings before the core starts (crates/mu-cli/src/client.rs:159-173, Setup.configuration), so the panes keymap holds the layer from the first frame, and the greeting wait proves that state. No unproven-wait.
- verify: Masking: a_binding_replaces_a_default would see beta/bryn if the default Alt+Right stayed first in the keymap; a_removed_binding would see beta/bryn if none fell back to the default; a_layer_brings_back_the_old_focus_keys would stay on alpha/aria without the layer, since Ctrl+N now runs history-next. Each test fails without its behavior.
- verify: The key-name parts of the SHALL sentence (plus, period, uppercase and control characters) are unchanged by this change and are enforced in crates/mu-config/src/key.rs key_of, with tests in crates/mu-config/tests/keys.rs.
- verify: The delta keeps every scenario of the main spec of this requirement and adds A layer brings back the old focus keys.
- verify: no_tabs waits for the row 'Welcome, bryn.' before it sends hi. With no tabs the main output shows only the world in focus, so the row is drawn by the client from its own focus state; the wait proves the state that the send needs.
- verify: one_text_for_each_world is not masked: with Alt+Right unbound, Keymap::get falls back to plain Right, which has no entry, so the focus stays on alpha/aria and app.input() stays 'two', and the first assertion fails.
- verify: The scenarios The editor alone, Nine outputs, A second editor with no id, Five editors, Two editors keep two texts and Enter sends the editor with the input focus press no focus key; their tests are unchanged by the diff and passed in run 'cargo nextest run -p mu-cli --locked' and 'cargo nextest run -p mu-tui --locked'.
- verify: D1 holds for this batch: Keymap::default binds Alt+Right, Alt+Down to focus-next and Alt+Left, Alt+Up to focus-prev in that order (crates/mu-tui/src/keymap.rs:707-714), so alt+right is the first key of the focus-next row.
- verify: a_theme_that_changes_the_selection is unchanged by the diff and checks the four cells of the name send, not every cell of the row; it still fails if modal-selected is not applied or if reverse stays on.
- verify: The doc comment of Keymap::default at crates/mu-tui/src/keymap.rs:630 runs past the wrap width of the lines around it; cosmetic, no consequence.
- verify: Batch 5 reads no read check of tasks.md; batch 1 does.
- verify: Waits: a_removed_key_does_not_show reads client.rows() after a wait for the focus-next row only. The pty helper holds bytes of a synchronized update until its end (crates/mu-cli/tests/support/process.rs shown), so the screen never shows half a frame, and the row read after the wait is whole. No unproven-wait.
- verify: Invariant I1: the test the_focus_keys_are_off_ctrl_n_and_ctrl_p exists at crates/mu-tui/tests/keymap.rs:426, and Keymap::default binds Ctrl+N and Ctrl+P to the history entries only (crates/mu-tui/src/keymap.rs:698-699).
- verify: The code that builds the keys of an entry (EntryView::new and leader_text in crates/mu-tui/src/entry_view.rs) is unchanged by the change; the new rows come from the bind order Right, Down in Keymap::default (crates/mu-tui/src/keymap.rs:707-714).
- verify: The SHALL sentence lists 14 sequences; Keymap::DEFAULT_SEQUENCES at crates/mu-tui/src/keymap.rs:595-610 holds exactly those 14, and Keymap::default binds them at lines 732-737 and nothing else as a sequence. the_default_sequences_follow_the_leader compares the bound sequences with the same constant, so the literal list is checked against the spec only by review and by the_guide_lists_every_default_key against the guide table. That test is not added or changed by the diff, so no finding.
- verify: each_default_chord_still_works fails without the Alt+Right binding: Keymap::get falls back to plain Right, which has no entry in Keymap::default, so the focus does not move and the top row stays at [alpha/aria] beta/bryn.
- verify: Invariant I1 holds: crates/mu-tui/src/keymap.rs:698-714 binds Ctrl+P and Ctrl+N to the history entries and the four Alt arrows to the focus entries, and the_focus_keys_are_off_ctrl_n_and_ctrl_p in crates/mu-tui/tests/keymap.rs:426 asserts it with get_exact.
- verify: ctrl_p_inside_a_pose_moves_the_cursor (crates/mu-tui/tests/app.rs:2365) still passes if the Ctrl+P binding at crates/mu-tui/src/keymap.rs:698 is removed, because ratatui-textarea at rev 462cce4 (src/textarea.rs:403) moves the cursor up on Ctrl+P. No input inside a pose tells the two apart, and the binding is pinned by ctrl_p_and_ctrl_n_walk_the_history and by the keymap test, so this is no finding.
- verify: The property test focus_is_always_valid (crates/mu-tui/tests/app.rs:971) asserts only that the focus is valid, so it would pass with the Alt keys unbound. It is the test of no scenario of this batch; the direct focus tests cover the moves.
- verify: All six verification runs passed, including cargo nextest run -p mu-tui --locked and -p mu-cli --locked.
- verify: The tests of this batch are model-level tests through update() with no waits, so no wait needed a check.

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
| crates/mu-cli/tests/client.rs | fa47671456e6b3c157ff2f38f0432521edefa4f6 | sha256:bf1176ccc774399846c8e7db83bb0b6e698a87cf25e563f690d93a8e534c1bc1 |
| crates/mu-tui/src/keymap.rs | 34d6d0059250c5d3b363adc3288c9d1ec5015771 | sha256:5a503491dbcb61893805d54bd320890dbe7041db5a6b4b422d303953f7ac984e |
| crates/mu-tui/tests/app.rs | 3090fbb49700617b0f236e3a20db210fb0471c51 | sha256:1ce2db98ae874b2b649bb6b25556490f61b0c852a2cfd403469aeb65595e56f2 |
| crates/mu-tui/tests/arrange.rs | 2c09ae0c0b940fa0d81eee7e8b70e695edc0b0d6 | sha256:73baa3cca261254c251817a230660dbe8e8583f7a467ed555e8d7c709446e336 |
| crates/mu-tui/tests/editor.rs | 31bc253d2336dcd33a50d2316ae4b0cd4b5fb1af | sha256:84bd646476732ba535c23b3408c5d98cd961e5b65ea14db6c6373118b14f62e2 |
| crates/mu-tui/tests/history_search.rs | a1811743fa91a074f383bacc22261f5d197ab9f6 | sha256:abb8f84d7eeb75feff481a871210b464128ebc6a18a42e762e6079267a107dc6 |
| crates/mu-tui/tests/keymap.rs | 36570b0053b99a3171a261b1028b896e71a30c07 | sha256:70d79f2d26fa18d60ebda52d6d4734da3be40e8a59f3e08a5a2665ffd5699f0c |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | 0f5e0d1fe071b2bd3a5d38bf14dfab2a7703e3e5 | sha256:8e12efee3951a733c51852d0fd537a114c0c9062c09148d91f62b48c0da85dff |
| crates/mu-tui/tests/update.rs | 40eb7af97efd0d1253874a05ead9176312d8c41a | sha256:dad97b6a6665a363a9ac393dffe27f2e8b143dfd3f43223d3a00122db0cc87e4 |
| docs/src/content/docs/guides/client.md | 0f8e7d07823b9059ea8e0321eab7ce276a44bb7d | sha256:b931314f63beadba82c4fb1ff6d6e9359ddf9b28e647f2677ab302984cbaa287 |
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
