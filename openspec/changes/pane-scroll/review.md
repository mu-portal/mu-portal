---
verdict: approve
phase: implementation
reviewed_at: 2026-12-25T13:52:17+00:00
head: 9df31f1462f1230d3c3688c31e0bd861283edf47
round: 7
next_id: 17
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
| 1 | plan | pass | ce36fffb7c8086d4f07359cfe9fcdb372650d4de | fed7a45dbadcec71e6a4e5a75f292c65a5ffdc4e1b81d4958e403f30fdbef938 | 5d851e75b7ff | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | cd776403da647f71968af43fbadf7e1448c1bb2f | d0976cae22bcad774fd12612ab44e33551e52531eb3b53172e04ea767affc6a5 | 4c36b4bbc18e | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 6c9850378396de9832a648db3e9cabb5688231a5 | 1c0fc7de1fa87fa07a0970f089362d2fa42a1cab52f341dc65b956e748d8059d | 4c36b4bbc18e | changes-requested | 3 | 0 | 0 | 12 |  |
| 4 | implementation | pass | 69b828cb50f200afbc534d79b1dfe54e3b1bad8e | 01bd6da43c227b91fabeed33fc0de37244465fe17d81fd88c31d330f486cc85f | 765b6b27f5f1 | approve | 0 | 0 | 0 | 3 |  |
| 5 | implementation | pass | 2201b6edd36dbc5f8d39675e6e88efd234a8582c | 9f3a45242d17f3587058f7f431734b1a1de5c2a723ee729a4e672d636b2837e7 | 2aadc3e3c8b2 | approve | 0 | 0 | 0 | 0 |  |
| 6 | implementation | pass | 64ecf1adc045a32cbd7f92e693c861bb47134bb2 | 9f3a45242d17f3587058f7f431734b1a1de5c2a723ee729a4e672d636b2837e7 | 2aadc3e3c8b2 | approve | 0 | 0 | 0 | 0 |  |
| 7 | implementation | pass | 9df31f1462f1230d3c3688c31e0bd861283edf47 | 9f3a45242d17f3587058f7f431734b1a1de5c2a723ee729a4e672d636b2837e7 | 2aadc3e3c8b2 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The scroll parts have a style | MET | crates/mu-config/src/theme.rs:181 — "Self::TitleScroll => "title-scroll","; crates/mu-config/src/theme.rs:182 — "Self::ScrollUnseen => "scroll-unseen","; crates/mu-tui/src/view.rs:787 — "Paragraph::new(cell.name).style(model.part(Part::TitleScroll)),"; crates/mu-tui/src/pane.rs:965 — ".end_style(state.window.look().part(Part::ScrollUnseen))"; crates/mu-cli/tests/config_store.rs:1788 — ""theme.title-scroll.fg = \\"green\\" # clients/global.toml","; crates/mu-cli/tests/config_store.rs:1789 — ""theme.scroll-unseen.fg = \\"red\\" # clients/global.toml"," |  | 7 |
| The built-in styles of the scroll parts | MET | crates/mu-config/src/theme.rs:542 — "..style("#61afef", true, false)"; crates/mu-config/src/theme.rs:545 — "(Part::ScrollUnseen, style("#e5c07b", true, false)),"; crates/mu-config/tests/theme.rs:159 — "..style(rgb(0x61, 0xaf, 0xef), true, false)"; crates/mu-config/tests/theme.rs:164 — "style(rgb(0xe5, 0xc0, 0x7b), true, false),"; crates/mu-cli/tests/config_store.rs:1773 — ""theme.title-scroll.reverse = true # default","; crates/mu-cli/tests/config_store.rs:1774 — ""theme.scroll-unseen.fg = \\"#e5c07b\\" # default"," |  | 7 |
| The default sequences of the panes | MET | crates/mu-config/src/default-keys.toml:67 — ""leader s n" = "scroll-next""; crates/mu-tui/src/keymap.rs:422 — "for (sequence, entry) in default_keys().of(context) {"; crates/mu-tui/src/update.rs:1433 — "Action::ScrollNext => {"; crates/mu-tui/tests/app.rs:9449 — "assert_eq!(reversed_titles(&mut app), ["[chat]"]);"; crates/mu-tui/tests/app.rs:7948 — "assert!(help_has(&app, "leader"));"; crates/mu-tui/tests/arrange.rs:1023 — "assert!(app.arranges());"; crates/mu-tui/tests/arrange.rs:1741 — "assert_eq!(last_row(&mut app), NO_PICK);"; crates/mu-tui/tests/app.rs:7980 — "let moved = top(&mut app) == "alpha/aria [beta/bryn]";"; crates/mu-tui/tests/app.rs:7965 — "assert!(top.contains("IC lines"), "{top}");"; crates/mu-tui/tests/app.rs:7973 — "assert!(rows(&mut app).contains(&warning), "{:?}", rows(&mut app));"; crates/mu-tui/tests/app.rs:7783 — "assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");"; crates/mu-tui/tests/app.rs:7791 — "assert!(top.starts_with("[alpha/aria] "), "{top}");"; crates/mu-tui/tests/update.rs:5859 — ""[comms] \| all [chan-public] chan-weather"" |  | 7 |
| A scrolled pane marks the newer lines below | MET | crates/mu-tui/src/pane.rs:340 — "if self.anchor.is_none() && anchor.is_some() {"; crates/mu-tui/src/pane.rs:348 — "self.anchor.is_some() && self.end().0 > self.left_at"; crates/mu-tui/src/pane.rs:961 — "let unseen = state.has_unseen() && full.height > 1;"; crates/mu-tui/src/pane.rs:964 — ".end_symbol(unseen.then_some(UNSEEN))"; crates/mu-tui/tests/pane.rs:1038 — "assert_eq!(last_column(&buf)[2], MARK);"; crates/mu-tui/tests/pane.rs:1052 — "assert!(has_bar(&buf) && !last_column(&buf).contains(&MARK));"; crates/mu-tui/tests/pane.rs:1063 — "assert_eq!(last_column(&buf)[2], MARK);"; crates/mu-tui/tests/pane.rs:1076 — "assert!(!last_column(&buf).contains(&MARK));"; crates/mu-tui/tests/pane.rs:1085 — "assert!(!last_column(&buf).contains(&MARK));"; crates/mu-tui/tests/pane.rs:1095 — "assert_eq!(last_column(&buf)[2..], [MARK, " "]);"; crates/mu-tui/tests/pane.rs:1103 — "assert_eq!(last_column(&buf), [BAR[0]]);"; crates/mu-tui/tests/pane.rs:1126 — "assert_eq!(below_title(&mut pane, 1, true), ["title", "Name:"]);"; crates/mu-tui/tests/pane.rs:1197 — "proptest::prop_assert_eq!(last_column(&buf).contains(&MARK), waits);" |  | 7 |
| The wheel scrolls the pane under the pointer | MET | crates/mu-tui/src/update.rs:1139 — ".filter(\|pane\| geometry::holds_output(pane))"; crates/mu-tui/src/update.rs:1140 — ".or_else(\|\| geometry::default_place(model, &solved))"; crates/mu-tui/tests/app.rs:8903 — "["40", "40", "37"]"; crates/mu-tui/tests/app.rs:9004 — "assert!(after.contains("[beta/bryn]"), "{after}");"; crates/mu-tui/tests/update.rs:6274 — "prop_assert_eq!(reversed(&drawn(&mut model, 80, 24)), titles);"; crates/mu-cli/tests/client.rs:4781 — "shows(&main) && !shows(&chat)" |  | 7 |
| One output pane has the scroll keys | MET | crates/mu-tui/src/update.rs:1547 — "let place = geometry::scroll_place(model, &solved)?;"; crates/mu-tui/src/update.rs:1550 — "let pane = block.and_then(\|block\| model.pane_of_block(&block));"; crates/mu-tui/tests/app.rs:9022 — "assert_ne!(newest(&mut app, "chat"), "40");"; crates/mu-tui/tests/app.rs:9044 — "assert_eq!(reversed_titles(&mut app), ["[dm]"]);" |  | 7 |
| The default pane of the scroll keys | MET | crates/mu-tui/src/geometry.rs:91 — ".pane_of(&model.seen.world_block)"; crates/mu-tui/src/geometry.rs:92 — ".or_else(\|\| output_places(solved).next())"; crates/mu-tui/tests/app.rs:9062 — "!chat.starts_with("40") && main.starts_with("40"),"; crates/mu-tui/tests/app.rs:9093 — "assert!(!rows.iter().any(\|row\| row.starts_with("40")), "{rows:#?}");" |  | 7 |
| The entry scroll-next gives the scroll keys to the next output pane | MET | crates/mu-tui/src/update.rs:1561 — "if places.len() < 2 {"; crates/mu-tui/src/update.rs:1568 — "let next = places[(at + 1) % places.len()];"; crates/mu-config/src/default-keys.toml:51 — ""alt+s" = "scroll-next""; crates/mu-tui/tests/app.rs:9100 — "assert_eq!(reversed_titles(&mut app), ["[chat]"]);"; crates/mu-tui/tests/app.rs:9134 — "assert_eq!(reversed_titles(&mut app), ["[dm]"]);"; crates/mu-tui/tests/app.rs:9171 — "assert_eq!(reversed_titles(&mut app), ["[dm]"]);" |  | 7 |
| The scroll keys stay with their block | MET | crates/mu-tui/src/geometry.rs:102 — ".and_then(\|id\| solved.pane_of(id))"; crates/mu-tui/src/model.rs:264 — "self.scroll_block = Some(swap.to.id.clone());"; crates/mu-tui/tests/app.rs:9232 — "assert_eq!(reversed_titles(&mut app), ["[pages]"]);"; crates/mu-tui/tests/app.rs:9287 — "assert_eq!(reversed_titles(&mut app), ["[dm]"]);"; crates/mu-tui/tests/app.rs:9293 — "assert_eq!(reversed_titles(&mut app), ["[dm]"]);"; crates/mu-tui/tests/app.rs:9328 — "assert_eq!(reversed_titles(&mut app), ["[dm]"]);" |  | 7 |
| The choice of a pane for the scroll keys ends | MET | crates/mu-tui/src/update.rs:1569 — "model.scroll_block = if Some(next) == geometry::default_place(model, &solved) {"; crates/mu-tui/src/model.rs:267 — "self.scroll_block = None;"; crates/mu-tui/tests/app.rs:9246 — "assert_eq!(reversed_titles(&mut app), [""; 0]);"; crates/mu-tui/tests/app.rs:9211 — "assert_eq!(newest(&mut app, "chat"), "40");" |  | 7 |
| The title row shows the pane with the scroll keys | MET | crates/mu-tui/src/view.rs:758 — "if Some(pane) == default_place(model, solved) {"; crates/mu-tui/src/view.rs:787 — "Paragraph::new(cell.name).style(model.part(Part::TitleScroll)),"; crates/mu-tui/tests/app.rs:9345 — "assert_eq!(looks(&cells[..6]), vec![look; 6]);"; crates/mu-tui/tests/app.rs:9364 — "assert!(title.ends_with("[dm]"), "{title}");"; crates/mu-tui/tests/app.rs:9389 — "assert_eq!(title(true), plain);"; crates/mu-tui/tests/app.rs:9440 — "assert_eq!(reversed_titles(&mut app), [""; 0]);" |  | 7 |
| A typed scroll command keeps the scroll position | MET | crates/mu-tui/src/update.rs:1407 — "if !scrolled {"; crates/mu-tui/src/update.rs:1656 — "let scrolled = entry.entry().group == Group::Scroll;"; crates/mu-model/src/commands.rs:434 — "let given = arity(entry.arg(), parse.arg.map(str::to_owned), &shown)?;"; crates/mu-tui/tests/app.rs:9480 — "assert_eq!(rows, pane_rows(&mut pressed));"; crates/mu-tui/tests/app.rs:9492 — "assert_eq!(pane_texts(&mut app, "main"), rows);"; crates/mu-tui/tests/app.rs:9513 — "assert!(refused[17].contains(warning), "{refused:?}");"; crates/mu-tui/tests/app.rs:9524 — "assert_eq!(pane_rows(&mut app), bottom);" |  | 7 |
| Keys and the mouse scroll the pane | MET | crates/mu-tui/src/update.rs:1429 — "Action::ScrollPage(pages) => scroll(model, over, \|state\| state.scroll_pages(pages)),"; crates/mu-tui/src/update.rs:1547 — "let place = geometry::scroll_place(model, &solved)?;"; crates/mu-tui/src/update.rs:1407 — "if !scrolled {"; crates/mu-tui/src/pane.rs:975 — "if rows > 1 { rows - 1 } else { 1 }"; crates/mu-tui/src/registry.rs:395 — "Action::ScrollRows(-3),"; crates/mu-tui/tests/app.rs:817 — "assert_eq!(pane_rows(&mut app).last().unwrap(), "35");"; crates/mu-tui/tests/app.rs:826 — "assert_eq!(pane_rows(&mut app), before);"; crates/mu-tui/tests/app.rs:840 — "assert_eq!(pane_rows(&mut app).last().unwrap(), "You say, \\"hi\\"");"; crates/mu-tui/tests/app.rs:854 — "assert_eq!((rows[0].as_str(), rows[17].as_str()), ("20", "37"));"; crates/mu-tui/tests/app.rs:886 — "assert!(rows[19].starts_with("30 "), "{rows:#?}");"; crates/mu-tui/tests/app.rs:901 — "assert_eq!(rows, ["need 40x8, have 80x2", ""]);"; crates/mu-tui/tests/app.rs:8778 — "assert_eq!(pane_texts(&mut app, "chat").last().unwrap(), "40");"; crates/mu-tui/tests/app.rs:8792 — "pane_texts(&mut app, "side").last().unwrap(),"; crates/mu-tui/tests/app.rs:9535 — "assert_eq!(["main", "dm"].map(\|id\| newest(&mut app, id)), ["40", "37"]);" |  | 7 |
| Keys scroll the pane to its ends | MET | crates/mu-tui/src/update.rs:1431 — "Action::ScrollTop => scroll(model, over, PaneState::to_top),"; crates/mu-tui/src/update.rs:1432 — "Action::ScrollBottom => scroll(model, over, PaneState::to_bottom),"; crates/mu-config/src/default-keys.toml:49 — ""alt+home" = "scroll-top""; crates/mu-tui/tests/app.rs:1988 — "("1", "40")"; crates/mu-tui/tests/app.rs:8801 — "assert_eq!(pane_texts(&mut app, "side")[0], "1");" |  | 7 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The theme sets the scroll parts | crates/mu-cli/tests/config_store.rs: the_theme_sets_the_scroll_parts | covered | pass | 7 |
| The defaults of the scroll parts | crates/mu-cli/tests/config_store.rs: the_defaults_of_the_scroll_parts | covered | pass | 7 |
| The leader opens the help | crates/mu-tui/tests/app.rs: the_leader_opens_the_help | covered | pass | 7 |
| The leader starts arrange mode | crates/mu-tui/tests/arrange.rs: the_leader_starts_arrange_mode | covered | pass | 7 |
| Each default key of an entry still works | crates/mu-tui/tests/app.rs: each_default_chord_still_works | covered | pass | 7 |
| The leader opens a quote | crates/mu-tui/tests/app.rs: the_leader_opens_a_quote | covered | pass | 7 |
| The leader stops a send | crates/mu-tui/tests/app.rs: the_leader_stops_a_send | covered | pass | 7 |
| The leader changes the world | crates/mu-tui/tests/app.rs: the_leader_changes_the_world | covered | pass | 7 |
| The old focus letter does nothing | crates/mu-tui/tests/app.rs: the_old_focus_letter_does_nothing | covered | pass | 7 |
| The leader steps a tab | crates/mu-tui/tests/update.rs: the_leader_steps_a_tab | covered | pass | 7 |
| The leader gives the scroll keys to the next pane | crates/mu-tui/tests/app.rs: the_leader_gives_the_scroll_keys_to_the_next_pane | covered | pass | 7 |
| A new line below a scrolled pane | crates/mu-tui/tests/pane.rs: a_new_line_below_a_scrolled_pane | covered | pass | 7 |
| A scroll with no new line | crates/mu-tui/tests/pane.rs: a_scroll_with_no_new_line | covered | pass | 7 |
| Forward, but not to the bottom | crates/mu-tui/tests/pane.rs: forward_but_not_to_the_bottom | covered | pass | 7 |
| The mark goes at the bottom | crates/mu-tui/tests/pane.rs: the_mark_goes_at_the_bottom | covered | pass | 7 |
| An unfinished line gives no mark | crates/mu-tui/tests/pane.rs: an_unfinished_line_gives_no_mark | covered | pass | 7 |
| The mark above an unfinished line | crates/mu-tui/tests/pane.rs: the_mark_above_an_unfinished_line | covered | pass | 7 |
| A scroll bar of one row | crates/mu-tui/tests/pane.rs: a_scroll_bar_of_one_row | covered | pass | 7 |
| A pane with room for the unfinished line only | crates/mu-tui/tests/pane.rs: a_pane_with_room_for_the_unfinished_line_only | covered | pass | 7 |
| The wheel over another pane | crates/mu-tui/tests/app.rs: the_wheel_over_another_pane | covered | pass | 7 |
| The wheel over a title row | crates/mu-tui/tests/app.rs: the_wheel_over_a_title_row | covered | pass | 7 |
| The wheel over a stack | crates/mu-tui/tests/app.rs: the_wheel_over_a_stack | covered | pass | 7 |
| The wheel over a pane with tabs | crates/mu-tui/tests/app.rs: the_wheel_over_a_pane_with_tabs | covered | pass | 7 |
| The wheel over the editor | crates/mu-tui/tests/app.rs: the_wheel_over_the_editor | covered | pass | 7 |
| The wheel over an output with no line | crates/mu-tui/tests/app.rs: the_wheel_over_an_output_with_no_line | covered | pass | 7 |
| Another scroll entry on the wheel | crates/mu-tui/tests/app.rs: another_scroll_entry_on_the_wheel | covered | pass | 7 |
| Another entry on the wheel | crates/mu-tui/tests/app.rs: another_entry_on_the_wheel | covered | pass | 7 |
| The wheel keeps the pane of the scroll keys | crates/mu-tui/tests/app.rs: the_wheel_keeps_the_pane_of_the_scroll_keys | covered | pass | 7 |
| The scroll keys move the chosen pane | crates/mu-tui/tests/app.rs: the_scroll_keys_move_the_chosen_pane | covered | pass | 7 |
| A typed scroll command moves the chosen pane | crates/mu-tui/tests/app.rs: a_typed_scroll_command_moves_the_chosen_pane | covered | pass | 7 |
| The chosen pane has no line | crates/mu-tui/tests/app.rs: the_chosen_pane_has_no_line | covered | pass | 7 |
| Another output in front of main | crates/mu-tui/tests/app.rs: another_output_in_front_of_main | covered | pass | 7 |
| The screen has no room for main | crates/mu-tui/tests/app.rs: the_screen_has_no_room_for_main | covered | pass | 7 |
| The next output pane | crates/mu-tui/tests/app.rs: the_next_output_pane | covered | pass | 7 |
| Around the end | crates/mu-tui/tests/app.rs: around_the_end | covered | pass | 7 |
| A stack is one pane | crates/mu-tui/tests/app.rs: a_stack_is_one_pane | covered | pass | 7 |
| The order of the screen | crates/mu-tui/tests/app.rs: the_order_of_the_screen | covered | pass | 7 |
| One stack on the screen | crates/mu-tui/tests/app.rs: one_stack_on_the_screen | covered | pass | 7 |
| One output pane | crates/mu-tui/tests/app.rs: one_output_pane | covered | pass | 7 |
| One output pane keeps the choice | crates/mu-tui/tests/app.rs: one_output_pane_keeps_the_choice | covered | pass | 7 |
| A hidden block gives the scroll keys back | crates/mu-tui/tests/app.rs: a_hidden_block_gives_the_scroll_keys_back | covered | pass | 7 |
| A renamed block keeps the scroll keys | crates/mu-tui/tests/app.rs: a_renamed_block_keeps_the_scroll_keys | covered | pass | 7 |
| A rename that goes back with its world | crates/mu-tui/tests/app.rs: a_rename_that_goes_back_with_its_world | covered | pass | 7 |
| A rename that goes back in a shared layout | crates/mu-tui/tests/app.rs: a_rename_that_goes_back_in_a_shared_layout | covered | pass | 7 |
| Another block in front of the stack | crates/mu-tui/tests/app.rs: another_block_in_front_of_the_stack | covered | pass | 7 |
| A world whose layout has no such block | crates/mu-tui/tests/app.rs: a_world_whose_layout_has_no_such_block | covered | pass | 7 |
| Another block takes the name | crates/mu-tui/tests/app.rs: another_block_takes_the_name | covered | pass | 7 |
| The choice of the default pane | crates/mu-tui/tests/app.rs: the_choice_of_the_default_pane | covered | pass | 7 |
| The chosen pane | crates/mu-tui/tests/app.rs: the_chosen_pane | covered | pass | 7 |
| A narrow stack | crates/mu-tui/tests/app.rs: a_narrow_stack | covered | pass | 7 |
| A narrow stack in arrange mode | crates/mu-tui/tests/app.rs: a_narrow_stack_in_arrange_mode | covered | pass | 7 |
| Back at the pane of the world | crates/mu-tui/tests/app.rs: back_at_the_pane_of_the_world | covered | pass | 7 |
| A typed page up | crates/mu-tui/tests/app.rs: a_typed_page_up | covered | pass | 7 |
| Two typed pages | crates/mu-tui/tests/app.rs: two_typed_pages | covered | pass | 7 |
| A typed scroll-next | crates/mu-tui/tests/app.rs: a_typed_scroll_next | covered | pass | 7 |
| A page up that the send-lines key runs | crates/mu-tui/tests/app.rs: a_page_up_that_the_send_lines_key_runs | covered | pass | 7 |
| A refused scroll command | crates/mu-tui/tests/app.rs: a_refused_scroll_command | covered | pass | 7 |
| Another command returns the pane | crates/mu-tui/tests/app.rs: another_command_returns_the_pane | covered | pass | 7 |
| Back and forward | crates/mu-tui/tests/app.rs: back_and_forward | covered | pass | 7 |
| A new line while scrolled back | crates/mu-tui/tests/app.rs: new_line_while_scrolled_back | covered | pass | 7 |
| Enter returns to the bottom | crates/mu-tui/tests/app.rs: enter_returns_to_the_bottom | covered | pass | 7 |
| The mouse wheel | crates/mu-tui/tests/app.rs: mouse_wheel_scrolls_three_rows | covered | pass | 7 |
| A pane of one row | crates/mu-tui/tests/app.rs: page_up_does_nothing_below_the_minimum | covered | pass | 7 |
| A pane of no rows | crates/mu-tui/tests/app.rs: page_keys_do_nothing_below_the_minimum | covered | pass | 7 |
| PageUp in a layout with no main | crates/mu-tui/tests/app.rs: page_up_in_a_layout_with_no_main | covered | pass | 7 |
| Enter returns the pane of the world to the bottom in a layout with no main | crates/mu-tui/tests/app.rs: enter_returns_the_pane_of_the_world_to_the_bottom_in_a_layout_with_no_main | covered | pass | 7 |
| Enter keeps the place of another pane | crates/mu-tui/tests/app.rs: enter_keeps_the_place_of_another_pane | covered | pass | 7 |
| Top and bottom | crates/mu-tui/tests/app.rs: top_and_bottom | covered | pass | 7 |
| Top in a layout with no main | crates/mu-tui/tests/app.rs: top_in_a_layout_with_no_main | covered | pass | 7 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-tui --locked` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test client --locked` (round 7)
- exit 0: `cargo nextest run -p mu-config -p mu-cli --locked` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked` (round 7)
- exit 0: `mise run lint:changes` (round 7)
- exit 0: `mise run check && mise run docs:check` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_defaults_of_the_scroll_parts)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_theme_sets_the_scroll_parts)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hidden_block_gives_the_scroll_keys_back)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_narrow_stack)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_narrow_stack_in_arrange_mode)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_page_up_that_the_send_lines_key_runs)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_scroll_command)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_rename_that_goes_back_in_a_shared_layout)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_rename_that_goes_back_with_its_world)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_renamed_block_keeps_the_scroll_keys)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_stack_is_one_pane)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_typed_page_up)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_typed_scroll_command_moves_the_chosen_pane)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_typed_scroll_next)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_world_whose_layout_has_no_such_block)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=another_block_in_front_of_the_stack)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=another_block_takes_the_name)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=another_command_returns_the_pane)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=another_entry_on_the_wheel)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=another_output_in_front_of_main)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=another_scroll_entry_on_the_wheel)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=around_the_end)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=back_and_forward)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=back_at_the_pane_of_the_world)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=each_default_chord_still_works)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_keeps_the_place_of_another_pane)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_returns_the_pane_of_the_world_to_the_bottom_in_a_layout_with_no_main)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_returns_to_the_bottom)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=mouse_wheel_scrolls_three_rows)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=new_line_while_scrolled_back)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_output_pane)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_output_pane_keeps_the_choice)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_stack_on_the_screen)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=page_keys_do_nothing_below_the_minimum)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=page_up_does_nothing_below_the_minimum)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=page_up_in_a_layout_with_no_main)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_choice_of_the_default_pane)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_chosen_pane)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_chosen_pane_has_no_line)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_changes_the_world)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_gives_the_scroll_keys_to_the_next_pane)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_a_quote)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_the_help)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_stops_a_send)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_next_output_pane)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_old_focus_letter_does_nothing)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_order_of_the_screen)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_screen_has_no_room_for_main)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_scroll_keys_move_the_chosen_pane)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_wheel_keeps_the_pane_of_the_scroll_keys)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_wheel_over_a_pane_with_tabs)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_wheel_over_a_stack)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_wheel_over_a_title_row)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_wheel_over_an_output_with_no_line)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_wheel_over_another_pane)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_wheel_over_the_editor)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=top_and_bottom)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=top_in_a_layout_with_no_main)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_typed_pages)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_leader_starts_arrange_mode)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=a_new_line_below_a_scrolled_pane)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=a_pane_with_room_for_the_unfinished_line_only)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=a_scroll_bar_of_one_row)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=a_scroll_with_no_new_line)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=an_unfinished_line_gives_no_mark)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=forward_but_not_to_the_bottom)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=the_mark_above_an_unfinished_line)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=the_mark_goes_at_the_bottom)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_leader_steps_a_tab)'` (round 7)

## Dropped

None.

## Lens notes

- verify: The read checks of tasks 4.1 to 4.4 hold: guides/client.md, start/client.md, guides/layouts.md, decisions/layout-model.md, guides/commands.md and glossary.md each make their statement. layout-model.md line 58 gives the reason of the rule.
- verify: D7 says that each writer of the anchor calls set_anchor. set_pictures in crates/mu-tui/src/pane.rs still sets only the byte of an anchor that is already set, which does not change left_at, so the behavior is right.
- verify: The 18 leader sequences of default-keys.toml are the 18 of the requirement, each with its entry, and the panes bind no other sequence.
- verify: The change adds one test for this requirement, the_leader_gives_the_scroll_keys_to_the_next_pane. It is synchronous and relies on no wait. The tests of the other eight scenarios are older than the change.
- verify: This batch read the code of D9 for the entry, the keys and the registry, and the path of scroll-next through D3, D4 and D6. The tests and the code of the other requirements belong to the other batches.
- verify: This batch read D7, I3 and I4 in the code. The other decisions and invariants, and the read checks of tasks.md, belong to the requirements of the other batches.
- verify: I3 and I4 hold: crates/mu-tui/src/pane.rs enforces both, and the tests no_mark_at_the_bottom and the_mark_stays_in_the_scroll_bar exist in crates/mu-tui/tests/pane.rs.
- verify: set_pictures in crates/mu-tui/src/pane.rs writes anchor.byte without set_anchor. It only changes the byte of an anchor that is already set, so left_at stays correct.
- verify: The style check in a_new_line_below_a_scrolled_pane maps a literal color with the same library call as the client. It still fails if the client draws the mark with another part of a different color or weight.
- verify: The new test of crates/mu-cli/tests/client.rs waits for rows that the client drew, so its waits prove the state of the client that the wheel step needs.
- verify: R-14 and R-15 are gone at head: the scenario "Another entry on the wheel" has a tabs line, and its test reads the top row.
- verify: I1 and I2 are enforced at their Enforced: paths, and their property tests exist. I3, I4 and the read checks belong to other batches.
- verify: The read checks of tasks.md belong to batch 1, so this batch did not read the documents.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Requirement: The entry scroll-next gives the scroll keys to the next output pane"],"IF the layout has one output pane, THEN the entry SHALL change nothing."] | resolved | resolved in round 3 from fixed cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  |  | D3 and D4 do not say which placed pane is the pane of the world when `main` is behind another output of its stack, and each reading breaks a requirement. In a stack of `main` and `notices` with `notices` in front, `focused_pane` is the hidden pane of `main`. If the world pane is the one whose front block is the world block, as `is_world_pane` tests, Alt+S in a layout with this one output pane chooses `notices` and turns its title to reverse, so it does change something. If it is the stack that holds the world block, D4 sets the field to `None` there, the scroll keys move the hidden `main`, and no key can scroll `notices`. Invariant I2 is also false in this state, because the pane with the scroll keys is not on the screen. |
| R-2 | 1 | 3 | blocker | deviates-design | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Requirement: The wheel scrolls the pane under the pointer"],"Over each other cell, the client SHALL scroll the pane of the current world."] | resolved | resolved in round 3 from fixed cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  | scope? in-change 0.88; severity? should-fix 0.77 | A wheel step over an output that got no line yet scrolls the pane of the world. The core makes the pane of an output other than the world's only at its first line, so `pane_of_block` gives None, `output_at` gives None, and D2 falls back to `focused_pane`. A `dm` pane before the first page is the common case. |
| R-3 | 1 | 3 | blocker | deviates-design | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Requirement: One output pane has the scroll keys"],"Each scroll entry that a key, a key sequence, a typed command or the list of commands runs SHALL scroll the pane that has the scroll keys."] | resolved | resolved in round 3 from fixed cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  | scope? in-change 0.61; severity? should-fix 0.72 | When the chosen output got no line yet, PageUp and each other scroll entry move the pane of the world, while the title row shows the chosen name in reverse. `Model::scroll_pane` falls back to `focused_pane` when the block in front has no `PaneId`, but `scroll_place` still gives the chosen place. |
| R-4 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: scroll-next steps through the placed panes"],"in the order of `Solved::panes`, which is the order of the plan"] | resolved | resolved in round 3 from fixed cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  |  | D4 says that the order of `Solved::panes` is the order of the plan, but the solver pushes the panes in the order of the tree. The order of the plan is the order of its lines, which `Layout::ids_of` gives and `editor_next` uses. With `output`, `output as chat right of main` and `output as dm right of main`, the plan order is main, chat, dm, and `Solved::panes` gives main, dm, chat. So Alt+S goes to `dm` first, against the order that the requirement states. |
| R-5 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I2: If the layout on the screen has an output, a pane on the screen has the scroll keys."] | resolved | resolved in round 3 from fixed cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  |  | I2 does not hold with the rule of D3. The pane of the world stays `main` when another output is in front of its stack, and the solver cuts the last panes when the screen has too little room. In both cases the default `focused_pane` is not on the screen. D3 also does not say if a stack with `main` behind `chat` is the pane of the world, so a choice of `chat` there can move the hidden `main`. The property test varies neither input. |
| R-6 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/output-pane/spec.md","Requirement: A scrolled pane marks the newer lines below"],"the last cell of its scroll bar SHALL show `\\u2193`"] | resolved | resolved in round 3 from fixed cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  |  | No task tests the mark on a scroll bar of zero rows. A pane with one row for lines gives that row to the unfinished line, so the bar has the height 0 while it still counts as shown. A write at the last cell of that bar goes to the row above, the title row, or underflows at row 0. A pane of text can have 2 rows with its title row, so a prompt in a small pane reaches this. |
| R-7 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D3: The model holds the id of the chosen block"],"It gives `None` if no pane on the screen holds it, or if that pane is the pane of the world."] | resolved | resolved in round 3 from fixed cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  |  | D3 puts a pane-of-the-world test in geometry::scroll_place, but view.rs already has is_world_pane for a placed pane. Neither D3 nor Reuse names it, so the plan allows a second copy of the rule. |
| R-8 | 1 | 3 | should-fix | deviates-design | drift | ["artifact",["design.md","D2: The wheel uses the lookup of the press"],"holds the lookup that `press_left` has now, and `press_left` calls it for an output"] | resolved | resolved in round 3 from fixed cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  | scope? in-change 0.93; severity? suggestion 0.64 | press_left still needs its own solved_now, pane_at and front for borders and editors. Calling output_at(column, row) for an output repeats that lookup, so it exists twice, against the goal of one function. |
| R-9 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D4: scroll-next steps through the placed panes"],"It finds the pane that has the scroll keys and takes the next one, and after the last one the first."] | resolved | resolved in round 3 from fixed cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  | severity? should-fix 0.78 | D4 does not say where `scroll-next` starts when the pane that has the scroll keys is not in the list of the placed panes, such as a pane of the world that the screen cut. The pattern `editor_next` takes the place 0 then, so Alt+S skips the first output on the screen. |
| R-10 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I1: A wheel step moves at most one pane, and never changes which pane has the scroll keys."] | resolved | resolved in round 3 from fixed cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  | severity? should-fix 0.78 | I1 says that a wheel step never changes which pane has the scroll keys. A layer can bind the wheel to `scroll-next`, and then the step changes it. The spec limits its rule to the six scroll entries, but I1 does not. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/terminal-client/spec.md","Requirement: A typed scroll command keeps the scroll position"],"WHEN the user presses Enter on a scroll command, only that command SHALL move a pane."] | resolved | resolved in round 3 from fixed cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  | severity? should-fix 0.67 | The plan does not say what Enter does with a scroll command that the core refuses, such as `/scroll-top 3`. No entry runs, so D8 returns the pane of the world to the bottom, but the requirement reads as if only the command moves a pane. |
| R-12 | 1 | 3 | suggestion | deviates-design |  | ["artifact",["design.md","D7: The pane records its end when it leaves the bottom"],"After the render of the scroll bar, the pane writes `\\u2193` in the last cell of the bar"] | resolved | resolved in round 3 from fixed cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  | scope? in-change 0.93; severity? should-fix 0.72 | D7 writes the arrow into the buffer after the Scrollbar render. The ratatui Scrollbar that the pane already builds has an end symbol and an end style for the last cell of the bar, and D7 does not name them. |
| R-13 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. Documentation"],"Verify by a read of `docs/src/content/docs/decisions/layout-model.md`: a reader learns the same rule and its reason."] | resolved | resolved in round 4 from fixed c1c1b7931ea2ef27e28a4d7a8b4973e2c2cce522 | 3 |  |  | The decision page Layout model gives the rule of the scroll keys but no reason for it. Line 34 says which pane has them by default, that scroll-next gives them to another pane, and that the output in front of main moves. No sentence there, and nothing under the heading Reason, says why. |
| R-14 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",8999] | resolved | resolved in round 4 from fixed 4d4404d6d9b82b649c83bcc2cdaf4ccb53f44c8b | 3 |  |  | The scenario "Another entry on the wheel" says that the top row shows `[beta/bryn]`, but its layout has no `tabs` line, so its top row holds the titles `[main]` and `[chat]`. Only `draw_tabs` writes the names of the worlds. The test asserts `app.focused()` and never reads the top row, so it hides that the THEN of the scenario cannot hold. |
| R-15 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The wheel scrolls the pane under the pointer"] | resolved | resolved in round 4 from fixed 4d4404d6d9b82b649c83bcc2cdaf4ccb53f44c8b | 3 |  |  | the requirement 'The wheel scrolls the pane under the pointer' is PARTIAL: The code does what the SHALL sentences state, and eight of the nine scenarios hold with a test. The scenario "Another entry on the wheel" does not hold as written: "the top row shows `[beta/bryn]`". Its layout has no `tabs` line, so after the wheel step the top row shows the titles of `main` and `chat`. The spec text is wrong here, not the code. The test asserts only the current world. Finding ver-1 gives the fix. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261224-132456.428.yaml | 83d5fd518200b84bdaa8b278e298f10f3556cc6d | sha256:d0c965ab7fe4d14b639f817126d8780c208edad67b46f2d75ca0adb46cbd8143 |
| .changes/unreleased/Added-20261224-132456.460.yaml | e299fb461dce4ecfc314031c1a169b2c02ad567c | sha256:a19ef483509450b40e341744b812bbf843f10a11e87389fa61e48e4951c54a8c |
| .changes/unreleased/Changed-20261224-132456.491.yaml | 4124b4d210e44c9900204a4b3a03ef11f6701e61 | sha256:23be30d625459591f4a7f340db7f5ba55153c012e49e785538dd9208ae1f0988 |
| .changes/unreleased/Changed-20261224-132456.525.yaml | e6c373bc142d62f78825dd293eccb311300cb00f | sha256:f1ac8841d628204ae00c8bf94b062b1512a5222d9e0507668f08423d19b0c21c |
| .changes/unreleased/Fixed-20261224-132456.559.yaml | ce6847fd7bacc1875727fb924b9790ce6d8bb56e | sha256:bebfe4a9e2b056157916f2f0b168102342f01c0dc82622e587d456043a7612a7 |
| crates/mu-cli/tests/client.rs | f4f3a28aa61ff6c0e0e732e25179f68fddb11bd3 | sha256:af89054d34d921cea3c83cd10c48804279a917b7024e47eb02c37e5357921666 |
| crates/mu-cli/tests/config_store.rs | 9d4f06c32647d49c5d15742b17c7224d1c529981 | sha256:edb48b2a59e9953edb65b76b95eef161c53dfdfba03fa4a0a4682486ca945ae7 |
| crates/mu-config/src/default-keys.toml | 23f059ad70fe14a9412e0f1cc6106f97c83b87f0 | sha256:72106d8f473749335701add974fbc56a476cb15f6e325027aa8d7080bcdac866 |
| crates/mu-config/src/entries.rs | 30b63470f7c8390612d38ed66eb4720321d84667 | sha256:f9bda00551551c64e047d317dc19b2e84af26c032faacbc4145683b6b6a9c4df |
| crates/mu-config/src/theme.rs | fa9c487d6295fe5fcba76ddaeaddf6d5c8cf8051 | sha256:a70358f76d8de7021a30343dba3f33af60e37b7cdaaba5c40832f19bacd79db0 |
| crates/mu-config/tests/theme.rs | eb772f583be8dab8e51fe86c4ea9da3eea1a68f1 | sha256:880fe0b927f453b9e7337568fb9a0726d4ea3bfc005ae7dddca793d826522d8a |
| crates/mu-tui/src/geometry.rs | b9346867a6fb3ae3f7dca7ed8c1bba76965553ba | sha256:e4b478c0f10c6e4ee686c923c14a48d532d20f1a7bbbd68c5bef70f637c4b0ac |
| crates/mu-tui/src/model.rs | 8daaa122e68e233297bf3a98059c1256aeef57a8 | sha256:c9e27c20c500aa13f1f7a4e630ec61c9cafdbe4be7677edd01d86028bae5e2c0 |
| crates/mu-tui/src/pane.rs | d041c961ff5657f5aff634f9f10effe4870c00b1 | sha256:ae76a428348e2e9db72b479172aa61a507ce49c3d7fc9be6d0aa373e79137414 |
| crates/mu-tui/src/registry.rs | 04fad7f7e5e49acdd46ed628ad7b8f833dd53ed0 | sha256:b138de966f077c295c2076f38829966652e1472079396febb9e8c1ec40a1871f |
| crates/mu-tui/src/update.rs | 25a9f2ffba440d3d31a353c7d2e117db6ca6c065 | sha256:a52e4370021a07f3732bcc8101e3bdf425db0818ce2db821b5c3c5d6ba235161 |
| crates/mu-tui/src/view.rs | 4665039166d2de111b11dff5685085887252bf05 | sha256:fce4e05a5ae438f8aef2165d1a481a3be8b3cd2b9a8e84dadfd7a7e40aea8679 |
| crates/mu-tui/src/window.rs | 04541bfa726e21ee95fc9672e6045f803b4c9923 | sha256:b1401e1c926a46f83e101db0a1e8a410d27bdfed07f3fd37f3e0fd2d01df611c |
| crates/mu-tui/tests/app.rs | e4f92e1ade3d2ce7613c29443bafa38bd56b48e9 | sha256:21d7f21f6831a8510ec8118f915ee9ffeb79edf9cfd90b95ea8d9ff2f11b4472 |
| crates/mu-tui/tests/pane.rs | 0ade4e5138e5d1482b731bc2e863280b39018e17 | sha256:f71b1f98b41f1e2b9856f9d55fbfb3110a9a2cbc57a11c3f79e06ebdae6fdf5c |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | 6dda40f19d68e06d97ec474303af40d02f03418f | sha256:e89ee342dcfd99d307d1d94cfc789f8c3f79f90e131ffabf07c6add7f0455ea2 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | d8b1cb5c4a92747b68afdade98c4b3cb3d5a0ecf | sha256:0d9813be0f28eca9e5e79b947c62dc2397bfa74f6022be55bd63b64ccb9502fe |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_scroll_marks.snap | 88d0cffd36493240d4bc97ab6658ca9a76621147 | sha256:f0c9c68085c979567f087f0d844b4f42a2ffc44c768e3d1fc4587f6ae8c508a1 |
| crates/mu-tui/tests/update.rs | 419442157ab41cff586f3ebd22ba5a18b8e4d092 | sha256:0e57dcd37ddd19b3564b04038c0bb68bc5d6bbf030b17ed20f4e7111bc39ad0a |
| docs/src/content/docs/decisions/command-names.md | 7224444e12733d135424d2b72c84e9498c9d4ddf | sha256:e8bf62772af26dc74ac4f447cbb268d9a8e78b40f2041996b3293fa10c5af762 |
| docs/src/content/docs/decisions/layout-model.md | 97af3358fa07314fefc89096e4562867beaeb766 | sha256:fff979c924c4b9c007d984d816d8cf5a309438459b24d2556b5d312a87caecf8 |
| docs/src/content/docs/glossary.md | 1f8f265e15748aecbf3ee14087527d09364b7635 | sha256:2a569c29d843c398680bfe17cfc3863c19bacc6c915b6d47727ca19d93596fe0 |
| docs/src/content/docs/guides/client.md | 509ee3b6d69180d063cdbb73fd53137df4a6bb3c | sha256:04eba7d38bbdd42341ba8cee5f8a2925430aa2dec1b622b187c3fac078c4c359 |
| docs/src/content/docs/guides/commands.md | 04dae4043aa4da24e38843d7ddd742015eaf388c | sha256:a2d0fd0c648382e8ffa14dc688ce91b88e267947f4f7f7e9d25cc25ab89d18e7 |
| docs/src/content/docs/guides/layouts.md | b639945276d6ce0bdbfe49958dbaf6af348d8efa | sha256:d350ac79d473898cc2b88eccb8965b1266bbe77c29342df51697922d6ea82541 |
| docs/src/content/docs/start/client.md | 8f70e0cc31b12ceef336746c5c456f16bb6a4854 | sha256:ecedad8450dd2956a83d5b67cb7506f9a5eb5883fbd663558ad2d990290649ad |
| openspec/changes/pane-scroll/.openspec.yaml | 912f1ca80598fb926da0a0384c5476deee9c701c |  |
| openspec/changes/pane-scroll/clarify.md | ec4e33bf4b79fa3cdfbcc625c73726d789163a82 |  |
| openspec/changes/pane-scroll/design.md | c9bf95302e38dadec4a9af90a53bd5342e0cb260 |  |
| openspec/changes/pane-scroll/explore.md | 30544af5f51ed15f530f0e4eef19b5972b730d02 |  |
| openspec/changes/pane-scroll/proposal.md | af956e8af461788d76e0f4d8f7134755769e5bbe |  |
| openspec/changes/pane-scroll/specs/client-theme/spec.md | 964d4f790ebb6f91e8e0afbb863836fa24a4a747 |  |
| openspec/changes/pane-scroll/specs/key-sequences/spec.md | d7c1bb5fb88678cd6405a0907dc9a81a20540cea |  |
| openspec/changes/pane-scroll/specs/output-pane/spec.md | a64efe72ae3de26f79e362579f4b49ba47403db0 |  |
| openspec/changes/pane-scroll/specs/terminal-client/spec.md | 0c1b004c802a4c7549f2db5a9bae97f42b4d285d |  |
| openspec/changes/pane-scroll/tasks.md | sha256:93efe4eed277a4bc256d5b04893f3e14336a639071414c9e89a3939a8f4d97b2 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-24)

Verdict approve at head cd776403da647f71968af43fbadf7e1448c1bb2f.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
