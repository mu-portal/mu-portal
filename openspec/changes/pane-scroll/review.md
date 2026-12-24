---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-24T18:39:04+00:00
head: 6c9850378396de9832a648db3e9cabb5688231a5
round: 3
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
| R-13 | verify | blocker | in-change | The decision page Layout model gives the rule of the scroll keys but no reason for it. Line 34 says which pane has them by default, that scroll-next gives them to another pane, and that the output in front of main moves. No sentence there, and nothing under the heading Reason, says why. | tasks.md > 4. Documentation — "Verify by a read of `docs/src/content/docs/decisions/layout-model.md`: a reader learns the same rule and its reason." | Add the reason to layout-model.md, in line 34 or under Reason: the editor always keeps the focus, so the scroll keys need a pane of their own, and in a stack they move the output in front because it is the one that the reader sees. |  |  | unmet-requirement |
| R-15 | verify | blocker | in-change | the requirement 'The wheel scrolls the pane under the pointer' is PARTIAL: The code does what the SHALL sentences state, and eight of the nine scenarios hold with a test. The scenario "Another entry on the wheel" does not hold as written: "the top row shows `[beta/bryn]`". Its layout has no `tabs` line, so after the wheel step the top row shows the titles of `main` and `chat`. The spec text is wrong here, not the code. The test asserts only the current world. Finding ver-1 gives the fix. | review > requirement — "The wheel scrolls the pane under the pointer" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-14 | verify | should-fix | in-change | The scenario "Another entry on the wheel" says that the top row shows `[beta/bryn]`, but its layout has no `tabs` line, so its top row holds the titles `[main]` and `[chat]`. Only `draw_tabs` writes the names of the worlds. The test asserts `app.focused()` and never reads the top row, so it hides that the THEN of the scenario cannot hold. | crates/mu-tui/tests/app.rs:8999 — "assert_eq!(app.focused(), Some("beta/bryn"));" | Give the layout of this scenario a line `tabs above main`, use that layout in the test, and assert that the top row contains `[beta/bryn]`. Or change the THEN to say that the current world is `beta/bryn`, which the test already asserts. The code needs no change. |  |  | false-test |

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

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The scroll parts have a style | MET | crates/mu-config/src/theme.rs:180 — "Self::TitleScroll => "title-scroll","; crates/mu-config/src/theme.rs:181 — "Self::ScrollUnseen => "scroll-unseen","; crates/mu-tui/src/view.rs:779 — "Paragraph::new(cell.name).style(model.part(Part::TitleScroll)),"; crates/mu-tui/src/pane.rs:964 — ".end_style(state.window.look().part(Part::ScrollUnseen))"; crates/mu-cli/tests/config_store.rs:1788 — ""theme.title-scroll.fg = \\"green\\" # clients/global.toml","; crates/mu-cli/tests/config_store.rs:1789 — ""theme.scroll-unseen.fg = \\"red\\" # clients/global.toml"," |  | 3 |
| The built-in styles of the scroll parts | MET | crates/mu-config/src/theme.rs:541 — "..style("#61afef", true, false)"; crates/mu-config/src/theme.rs:544 — "(Part::ScrollUnseen, style("#e5c07b", true, false)),"; crates/mu-config/tests/theme.rs:211 — "assert_eq!(theme.style(part), &style, "{}", part.name());"; crates/mu-cli/tests/config_store.rs:1773 — ""theme.title-scroll.reverse = true # default","; crates/mu-cli/tests/config_store.rs:1774 — ""theme.scroll-unseen.fg = \\"#e5c07b\\" # default"," |  | 3 |
| The default sequences of the panes | MET | crates/mu-config/src/default-keys.toml:67 — ""leader s n" = "scroll-next""; crates/mu-tui/src/keymap.rs:422 — "for (sequence, entry) in default_keys().of(context) {"; crates/mu-tui/src/update.rs:1432 — "Action::ScrollNext => {"; crates/mu-tui/tests/app.rs:9241 — "assert_eq!(reversed_titles(&mut app), ["[chat]"]);"; crates/mu-tui/tests/app.rs:7948 — "assert!(help_has(&app, "leader"));"; crates/mu-tui/tests/arrange.rs:1023 — "assert!(app.arranges());"; crates/mu-tui/tests/arrange.rs:1741 — "assert_eq!(last_row(&mut app), NO_PICK);"; crates/mu-tui/tests/app.rs:7982 — "assert!(moved && help_has(&app, "world-next"));"; crates/mu-tui/tests/app.rs:7965 — "assert!(top.contains("IC lines"), "{top}");"; crates/mu-tui/tests/app.rs:7973 — "assert!(rows(&mut app).contains(&warning), "{:?}", rows(&mut app));"; crates/mu-tui/tests/app.rs:7783 — "assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");"; crates/mu-tui/tests/app.rs:7791 — "assert!(top.starts_with("[alpha/aria] "), "{top}");"; crates/mu-tui/tests/update.rs:5859 — ""[comms] \| all [chan-public] chan-weather"" |  | 3 |
| A scrolled pane marks the newer lines below | MET | crates/mu-tui/src/pane.rs:340 — "if self.anchor.is_none() && anchor.is_some() {"; crates/mu-tui/src/pane.rs:348 — "self.anchor.is_some() && self.end().0 > self.left_at"; crates/mu-tui/src/pane.rs:960 — "let unseen = state.has_unseen() && full.height > 1;"; crates/mu-tui/src/pane.rs:963 — ".end_symbol(unseen.then_some(UNSEEN))"; crates/mu-tui/tests/pane.rs:1038 — "assert_eq!(last_column(&buf)[2], MARK);"; crates/mu-tui/tests/pane.rs:1052 — "assert!(has_bar(&buf) && !last_column(&buf).contains(&MARK));"; crates/mu-tui/tests/pane.rs:1063 — "assert_eq!(last_column(&buf)[2], MARK);"; crates/mu-tui/tests/pane.rs:1076 — "assert!(!last_column(&buf).contains(&MARK));"; crates/mu-tui/tests/pane.rs:1085 — "assert!(!last_column(&buf).contains(&MARK));"; crates/mu-tui/tests/pane.rs:1095 — "assert_eq!(last_column(&buf)[2..], [MARK, " "]);"; crates/mu-tui/tests/pane.rs:1103 — "assert_eq!(last_column(&buf), [BAR[0]]);"; crates/mu-tui/tests/pane.rs:1126 — "assert_eq!(below_title(&mut pane, 1, true), ["title", "Name:"]);"; crates/mu-tui/tests/pane.rs:1197 — "proptest::prop_assert_eq!(last_column(&buf).contains(&MARK), waits);" |  | 3 |
| The wheel scrolls the pane under the pointer | PARTIAL | crates/mu-tui/src/update.rs:1138 — ".filter(\|pane\| geometry::holds_output(pane))"; crates/mu-tui/src/update.rs:1139 — ".or_else(\|\| geometry::default_place(model, &solved))"; crates/mu-tui/tests/app.rs:8903 — "["40", "40", "37"]"; crates/mu-tui/tests/app.rs:8999 — "assert_eq!(app.focused(), Some("beta/bryn"));"; crates/mu-cli/tests/client.rs:4781 — "shows(&main) && !shows(&chat)" | The code does what the SHALL sentences state, and eight of the nine scenarios hold with a test. The scenario "Another entry on the wheel" does not hold as written: "the top row shows `[beta/bryn]`". Its layout has no `tabs` line, so after the wheel step the top row shows the titles of `main` and `chat`. The spec text is wrong here, not the code. The test asserts only the current world. Finding ver-1 gives the fix. | 3 |
| One output pane has the scroll keys | MET | crates/mu-tui/src/update.rs:1546 — "let place = geometry::scroll_place(model, &solved)?;"; crates/mu-tui/src/update.rs:1549 — "let pane = block.and_then(\|block\| model.pane_of_block(&block));"; crates/mu-tui/tests/app.rs:9017 — "assert_ne!(newest(&mut app, "chat"), "40");"; crates/mu-tui/tests/app.rs:9039 — "assert_eq!(reversed_titles(&mut app), ["[dm]"]);" |  | 3 |
| The default pane of the scroll keys | MET | crates/mu-tui/src/geometry.rs:91 — ".pane_of(&model.seen.world_block)"; crates/mu-tui/src/geometry.rs:92 — ".or_else(\|\| output_places(solved).next())"; crates/mu-tui/tests/app.rs:9057 — "!chat.starts_with("40") && main.starts_with("40"),"; crates/mu-tui/tests/app.rs:9088 — "assert!(!rows.iter().any(\|row\| row.starts_with("40")), "{rows:#?}");" |  | 3 |
| The entry scroll-next gives the scroll keys to the next output pane | MET | crates/mu-tui/src/update.rs:1563 — "let next = places[(at + 1) % places.len()];"; crates/mu-config/src/default-keys.toml:51 — ""alt+s" = "scroll-next""; crates/mu-tui/tests/app.rs:9095 — "assert_eq!(reversed_titles(&mut app), ["[chat]"]);"; crates/mu-tui/tests/app.rs:9129 — "assert_eq!(reversed_titles(&mut app), ["[dm]"]);" |  | 3 |
| The scroll keys stay with their block | MET | crates/mu-tui/src/model.rs:260 — "self.scroll_block = Some(swap.to.id.clone());"; crates/mu-tui/src/geometry.rs:101 — ".and_then(\|id\| solved.pane_of(id))"; crates/mu-tui/tests/app.rs:9168 — "assert_ne!(newest(&mut app, "pages"), "40");"; crates/mu-tui/tests/app.rs:9203 — "assert_eq!(reversed_titles(&mut app), ["[dm]"]);" |  | 3 |
| The title row shows the pane with the scroll keys | MET | crates/mu-tui/src/view.rs:758 — "if Some(pane) == default_place(model, solved) {"; crates/mu-tui/src/view.rs:779 — "Paragraph::new(cell.name).style(model.part(Part::TitleScroll)),"; crates/mu-tui/tests/app.rs:9220 — "assert_eq!(looks(&cells[..6]), vec![look; 6]);"; crates/mu-tui/tests/app.rs:9232 — "assert_eq!(reversed_titles(&mut app), [""; 0]);" |  | 3 |
| A typed scroll command keeps the scroll position | MET | crates/mu-tui/src/update.rs:1651 — "let scrolled = entry.entry().group == Group::Scroll;"; crates/mu-tui/src/update.rs:1406 — "if !scrolled {"; crates/mu-tui/tests/app.rs:9272 — "assert_eq!(rows, pane_rows(&mut pressed));"; crates/mu-tui/tests/app.rs:9285 — "assert!(refused[17].contains(warning), "{refused:?}");"; crates/mu-tui/tests/app.rs:9296 — "assert_eq!(pane_rows(&mut app), bottom);" |  | 3 |
| Keys and the mouse scroll the pane | MET | crates/mu-tui/src/update.rs:1428 — "Action::ScrollPage(pages) => scroll(model, over, \|state\| state.scroll_pages(pages)),"; crates/mu-tui/src/update.rs:1407 — "in_pane(model, model.focused_pane(), PaneState::to_bottom);"; crates/mu-tui/src/pane.rs:609 — "let step = page_step(usize::from(geometry.height));"; crates/mu-tui/tests/app.rs:854 — "assert_eq!((rows[0].as_str(), rows[17].as_str()), ("20", "37"));"; crates/mu-tui/tests/app.rs:9307 — "assert_eq!(["main", "dm"].map(\|id\| newest(&mut app, id)), ["40", "37"]);" |  | 3 |
| Keys scroll the pane to its ends | MET | crates/mu-config/src/default-keys.toml:49 — ""alt+home" = "scroll-top""; crates/mu-config/src/default-keys.toml:50 — ""alt+end" = "scroll-bottom""; crates/mu-tui/src/update.rs:1430 — "Action::ScrollTop => scroll(model, over, PaneState::to_top),"; crates/mu-tui/src/update.rs:1431 — "Action::ScrollBottom => scroll(model, over, PaneState::to_bottom),"; crates/mu-tui/src/update.rs:1546 — "let place = geometry::scroll_place(model, &solved)?;"; crates/mu-tui/src/pane.rs:495 — "self.set_anchor((!fits).then_some(top));"; crates/mu-tui/tests/app.rs:1988 — "("1", "40")"; crates/mu-tui/tests/app.rs:8801 — "assert_eq!(pane_texts(&mut app, "side")[0], "1");" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The theme sets the scroll parts | crates/mu-cli/tests/config_store.rs: the_theme_sets_the_scroll_parts | covered | pass | 3 |
| The defaults of the scroll parts | crates/mu-cli/tests/config_store.rs: the_defaults_of_the_scroll_parts | covered | pass | 3 |
| The leader opens the help | crates/mu-tui/tests/app.rs: the_leader_opens_the_help | covered | pass | 3 |
| The leader starts arrange mode | crates/mu-tui/tests/arrange.rs: the_leader_starts_arrange_mode | covered | pass | 3 |
| Each default key of an entry still works | crates/mu-tui/tests/app.rs: each_default_chord_still_works | covered | pass | 3 |
| The leader opens a quote | crates/mu-tui/tests/app.rs: the_leader_opens_a_quote | covered | pass | 3 |
| The leader stops a send | crates/mu-tui/tests/app.rs: the_leader_stops_a_send | covered | pass | 3 |
| The leader changes the world | crates/mu-tui/tests/app.rs: the_leader_changes_the_world | covered | pass | 3 |
| The old focus letter does nothing | crates/mu-tui/tests/app.rs: the_old_focus_letter_does_nothing | covered | pass | 3 |
| The leader steps a tab | crates/mu-tui/tests/update.rs: the_leader_steps_a_tab | covered | pass | 3 |
| The leader gives the scroll keys to the next pane | crates/mu-tui/tests/app.rs: the_leader_gives_the_scroll_keys_to_the_next_pane | covered | pass | 3 |
| A new line below a scrolled pane | crates/mu-tui/tests/pane.rs: a_new_line_below_a_scrolled_pane | covered | pass | 3 |
| A scroll with no new line | crates/mu-tui/tests/pane.rs: a_scroll_with_no_new_line | covered | pass | 3 |
| Forward, but not to the bottom | crates/mu-tui/tests/pane.rs: forward_but_not_to_the_bottom | covered | pass | 3 |
| The mark goes at the bottom | crates/mu-tui/tests/pane.rs: the_mark_goes_at_the_bottom | covered | pass | 3 |
| An unfinished line gives no mark | crates/mu-tui/tests/pane.rs: an_unfinished_line_gives_no_mark | covered | pass | 3 |
| The mark above an unfinished line | crates/mu-tui/tests/pane.rs: the_mark_above_an_unfinished_line | covered | pass | 3 |
| A scroll bar of one row | crates/mu-tui/tests/pane.rs: a_scroll_bar_of_one_row | covered | pass | 3 |
| A pane with room for the unfinished line only | crates/mu-tui/tests/pane.rs: a_pane_with_room_for_the_unfinished_line_only | covered | pass | 3 |
| The wheel over another pane | crates/mu-tui/tests/app.rs: the_wheel_over_another_pane | covered | pass | 3 |
| The wheel over a title row | crates/mu-tui/tests/app.rs: the_wheel_over_a_title_row | covered | pass | 3 |
| The wheel over a stack | crates/mu-tui/tests/app.rs: the_wheel_over_a_stack | covered | pass | 3 |
| The wheel over a pane with tabs | crates/mu-tui/tests/app.rs: the_wheel_over_a_pane_with_tabs | covered | pass | 3 |
| The wheel over the editor | crates/mu-tui/tests/app.rs: the_wheel_over_the_editor | covered | pass | 3 |
| The wheel over an output with no line | crates/mu-tui/tests/app.rs: the_wheel_over_an_output_with_no_line | covered | pass | 3 |
| Another scroll entry on the wheel | crates/mu-tui/tests/app.rs: another_scroll_entry_on_the_wheel | covered | pass | 3 |
| Another entry on the wheel | crates/mu-tui/tests/app.rs: another_entry_on_the_wheel | partial | pass | 3 |
| The wheel keeps the pane of the scroll keys | crates/mu-tui/tests/app.rs: the_wheel_keeps_the_pane_of_the_scroll_keys | covered | pass | 3 |
| The scroll keys move the chosen pane | crates/mu-tui/tests/app.rs: the_scroll_keys_move_the_chosen_pane | covered | pass | 3 |
| A typed scroll command moves the chosen pane | crates/mu-tui/tests/app.rs: a_typed_scroll_command_moves_the_chosen_pane | covered | pass | 3 |
| The chosen pane has no line | crates/mu-tui/tests/app.rs: the_chosen_pane_has_no_line | covered | pass | 3 |
| Another output in front of main | crates/mu-tui/tests/app.rs: another_output_in_front_of_main | covered | pass | 3 |
| The screen has no room for main | crates/mu-tui/tests/app.rs: the_screen_has_no_room_for_main | covered | pass | 3 |
| The next output pane | crates/mu-tui/tests/app.rs: the_next_output_pane | covered | pass | 3 |
| Around the end | crates/mu-tui/tests/app.rs: around_the_end | covered | pass | 3 |
| A stack is one pane | crates/mu-tui/tests/app.rs: a_stack_is_one_pane | covered | pass | 3 |
| The order of the screen | crates/mu-tui/tests/app.rs: the_order_of_the_screen | covered | pass | 3 |
| One stack on the screen | crates/mu-tui/tests/app.rs: one_stack_on_the_screen | covered | pass | 3 |
| One output pane | crates/mu-tui/tests/app.rs: one_output_pane | covered | pass | 3 |
| A hidden block gives the scroll keys back | crates/mu-tui/tests/app.rs: a_hidden_block_gives_the_scroll_keys_back | covered | pass | 3 |
| A renamed block keeps the scroll keys | crates/mu-tui/tests/app.rs: a_renamed_block_keeps_the_scroll_keys | covered | pass | 3 |
| Another block in front of the stack | crates/mu-tui/tests/app.rs: another_block_in_front_of_the_stack | covered | pass | 3 |
| A world whose layout has no such block | crates/mu-tui/tests/app.rs: a_world_whose_layout_has_no_such_block | covered | pass | 3 |
| The chosen pane | crates/mu-tui/tests/app.rs: the_chosen_pane | covered | pass | 3 |
| Back at the pane of the world | crates/mu-tui/tests/app.rs: back_at_the_pane_of_the_world | covered | pass | 3 |
| A typed page up | crates/mu-tui/tests/app.rs: a_typed_page_up | covered | pass | 3 |
| Two typed pages | crates/mu-tui/tests/app.rs: two_typed_pages | covered | pass | 3 |
| A refused scroll command | crates/mu-tui/tests/app.rs: a_refused_scroll_command | covered | pass | 3 |
| Another command returns the pane | crates/mu-tui/tests/app.rs: another_command_returns_the_pane | covered | pass | 3 |
| Back and forward | crates/mu-tui/tests/app.rs: back_and_forward | covered | pass | 3 |
| A new line while scrolled back | crates/mu-tui/tests/app.rs: new_line_while_scrolled_back | covered | pass | 3 |
| Enter returns to the bottom | crates/mu-tui/tests/app.rs: enter_returns_to_the_bottom | covered | pass | 3 |
| The mouse wheel | crates/mu-tui/tests/app.rs: mouse_wheel_scrolls_three_rows | covered | pass | 3 |
| A pane of one row | crates/mu-tui/tests/app.rs: page_up_does_nothing_below_the_minimum | covered | pass | 3 |
| A pane of no rows | crates/mu-tui/tests/app.rs: page_keys_do_nothing_below_the_minimum | covered | pass | 3 |
| PageUp in a layout with no main | crates/mu-tui/tests/app.rs: page_up_in_a_layout_with_no_main | covered | pass | 3 |
| Enter returns the pane of the world to the bottom in a layout with no main | crates/mu-tui/tests/app.rs: enter_returns_the_pane_of_the_world_to_the_bottom_in_a_layout_with_no_main | covered | pass | 3 |
| Enter keeps the place of another pane | crates/mu-tui/tests/app.rs: enter_keeps_the_place_of_another_pane | covered | pass | 3 |
| Top and bottom | crates/mu-tui/tests/app.rs: top_and_bottom | covered | pass | 3 |
| Top in a layout with no main | crates/mu-tui/tests/app.rs: top_in_a_layout_with_no_main | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-tui --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked` (round 3)
- exit 0: `cargo nextest run -p mu-config -p mu-cli --locked` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked` (round 3)
- exit 0: `mise run lint:changes` (round 3)
- exit 0: `mise run check && mise run docs:check` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_defaults_of_the_scroll_parts)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_theme_sets_the_scroll_parts)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hidden_block_gives_the_scroll_keys_back)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_scroll_command)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_renamed_block_keeps_the_scroll_keys)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_stack_is_one_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_typed_page_up)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_typed_scroll_command_moves_the_chosen_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_world_whose_layout_has_no_such_block)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=another_block_in_front_of_the_stack)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=another_command_returns_the_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=another_entry_on_the_wheel)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=another_output_in_front_of_main)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=another_scroll_entry_on_the_wheel)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=around_the_end)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=back_and_forward)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=back_at_the_pane_of_the_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=each_default_chord_still_works)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_keeps_the_place_of_another_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_returns_the_pane_of_the_world_to_the_bottom_in_a_layout_with_no_main)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_returns_to_the_bottom)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=mouse_wheel_scrolls_three_rows)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=new_line_while_scrolled_back)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_output_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_stack_on_the_screen)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=page_keys_do_nothing_below_the_minimum)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=page_up_does_nothing_below_the_minimum)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=page_up_in_a_layout_with_no_main)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_chosen_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_chosen_pane_has_no_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_changes_the_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_gives_the_scroll_keys_to_the_next_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_a_quote)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_the_help)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_stops_a_send)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_next_output_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_old_focus_letter_does_nothing)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_order_of_the_screen)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_screen_has_no_room_for_main)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_scroll_keys_move_the_chosen_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_wheel_keeps_the_pane_of_the_scroll_keys)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_wheel_over_a_pane_with_tabs)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_wheel_over_a_stack)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_wheel_over_a_title_row)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_wheel_over_an_output_with_no_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_wheel_over_another_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_wheel_over_the_editor)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=top_and_bottom)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=top_in_a_layout_with_no_main)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_typed_pages)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_leader_starts_arrange_mode)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=a_new_line_below_a_scrolled_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=a_pane_with_room_for_the_unfinished_line_only)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=a_scroll_bar_of_one_row)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=a_scroll_with_no_new_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=an_unfinished_line_gives_no_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=forward_but_not_to_the_bottom)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=the_mark_above_an_unfinished_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=the_mark_goes_at_the_bottom)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_leader_steps_a_tab)'` (round 3)

## Dropped

None.

## Lens notes

- verify: This batch read D9 in full, and D3, D6 and D7 only where the two theme parts are used. The other decisions, the waits and the tests of mu-tui belong to the requirements of batches 2 to 5.
- verify: The other five read checks of tasks 4.1 to 4.4 hold: guides/client.md, start/client.md, guides/layouts.md, guides/commands.md and glossary.md make their statements.
- verify: The 18 leader sequences of [keys] in default-keys.toml match the list of the requirement one to one, with no extra sequence.
- verify: This batch read the code of D1 to D4, D6, D8 and the keys and the entry of D9. It did not check D5 beyond follow_swaps, nor D7, nor the theme values of D9, because they serve requirements of other batches.
- verify: No test compares the full list of the default sequences with the list of the requirement. Sequences with no scenario, such as leader w p, rest on a read of default-keys.toml.
- verify: This batch read decision D7, the invariants I3 and I4, the tests that the diff adds to crates/mu-tui/tests/pane.rs, and the snapshot test the_look_of_the_scroll_marks. The other decisions, the invariants I1 and I2 and the other new tests belong to requirements of the other batches, and this batch did not judge them.
- verify: D7 says that each writer of the anchor calls set_anchor. PaneState::set_pictures still writes anchor.byte in place. It never changes the anchor between None and Some, so left_at and the mark stay correct, and the doc comment of set_anchor limits the rule to a change of the line.
- verify: The source of the pinned ratatui-widgets was not found in the default cargo registry path, so the claim of D7 about a bar of one row rests on the test a_scroll_bar_of_one_row, which asserts that the thumb still shows.
- verify: unlisted-edge: when `scroll-next` comes back to the default pane, it stores no block, as D4 says. After a switch to a world with another default pane, the scroll keys go to that default pane, also when the earlier pane is on the screen there. The spec does not say that a return to the default pane is no choice.
- verify: I1 and I2 hold: the code is at the `Enforced:` paths and the two property tests are in crates/mu-tui/tests/update.rs. For I3 and I4, this batch checked only that the tests exist, because batch 3 grades the mark.
- verify: Batch 1 owns the read checks of tasks.md, so this batch did not read the pages of the docs.
- verify: Batch 5 grades one requirement. The read checks of tasks.md and the other requirements belong to the other batches.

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
| R-13 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. Documentation"],"Verify by a read of `docs/src/content/docs/decisions/layout-model.md`: a reader learns the same rule and its reason."] | fixed | c1c1b7931ea2ef27e28a4d7a8b4973e2c2cce522 | 3 |  |  | The decision page Layout model gives the rule of the scroll keys but no reason for it. Line 34 says which pane has them by default, that scroll-next gives them to another pane, and that the output in front of main moves. No sentence there, and nothing under the heading Reason, says why. |
| R-14 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",8999] | fixed | 4d4404d6d9b82b649c83bcc2cdaf4ccb53f44c8b | 3 |  |  | The scenario "Another entry on the wheel" says that the top row shows `[beta/bryn]`, but its layout has no `tabs` line, so its top row holds the titles `[main]` and `[chat]`. Only `draw_tabs` writes the names of the worlds. The test asserts `app.focused()` and never reads the top row, so it hides that the THEN of the scenario cannot hold. |
| R-15 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The wheel scrolls the pane under the pointer"] | fixed | 4d4404d6d9b82b649c83bcc2cdaf4ccb53f44c8b | 3 |  |  | the requirement 'The wheel scrolls the pane under the pointer' is PARTIAL: The code does what the SHALL sentences state, and eight of the nine scenarios hold with a test. The scenario "Another entry on the wheel" does not hold as written: "the top row shows `[beta/bryn]`". Its layout has no `tabs` line, so after the wheel step the top row shows the titles of `main` and `chat`. The spec text is wrong here, not the code. The test asserts only the current world. Finding ver-1 gives the fix. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261224-132456.428.yaml | 83d5fd518200b84bdaa8b278e298f10f3556cc6d | sha256:d0c965ab7fe4d14b639f817126d8780c208edad67b46f2d75ca0adb46cbd8143 |
| .changes/unreleased/Added-20261224-132456.460.yaml | e299fb461dce4ecfc314031c1a169b2c02ad567c | sha256:a19ef483509450b40e341744b812bbf843f10a11e87389fa61e48e4951c54a8c |
| .changes/unreleased/Changed-20261224-132456.491.yaml | 4124b4d210e44c9900204a4b3a03ef11f6701e61 | sha256:23be30d625459591f4a7f340db7f5ba55153c012e49e785538dd9208ae1f0988 |
| .changes/unreleased/Changed-20261224-132456.525.yaml | e6c373bc142d62f78825dd293eccb311300cb00f | sha256:f1ac8841d628204ae00c8bf94b062b1512a5222d9e0507668f08423d19b0c21c |
| .changes/unreleased/Fixed-20261224-132456.559.yaml | e96feb8ff45541ae34bf3f3b46cd8dd5a4754413 | sha256:7838b8f94d5f6c22f68fddbc483ed421c87ef8e072d066cc4156cd4bb6c63b41 |
| crates/mu-cli/tests/client.rs | f4f3a28aa61ff6c0e0e732e25179f68fddb11bd3 | sha256:af89054d34d921cea3c83cd10c48804279a917b7024e47eb02c37e5357921666 |
| crates/mu-cli/tests/config_store.rs | 9d4f06c32647d49c5d15742b17c7224d1c529981 | sha256:edb48b2a59e9953edb65b76b95eef161c53dfdfba03fa4a0a4682486ca945ae7 |
| crates/mu-config/src/default-keys.toml | 23f059ad70fe14a9412e0f1cc6106f97c83b87f0 | sha256:72106d8f473749335701add974fbc56a476cb15f6e325027aa8d7080bcdac866 |
| crates/mu-config/src/entries.rs | 30b63470f7c8390612d38ed66eb4720321d84667 | sha256:f9bda00551551c64e047d317dc19b2e84af26c032faacbc4145683b6b6a9c4df |
| crates/mu-config/src/theme.rs | e421d39e3b9c541193cd40efae5b955d53f7e39e | sha256:218c4f86df28dedd1ee4c6633df5cf7175a2e88cb2063c6545f1e38f07baaf68 |
| crates/mu-config/tests/theme.rs | eb772f583be8dab8e51fe86c4ea9da3eea1a68f1 | sha256:880fe0b927f453b9e7337568fb9a0726d4ea3bfc005ae7dddca793d826522d8a |
| crates/mu-tui/src/geometry.rs | 016482bda06e65a7d133a5823ed556255ff4db24 | sha256:c70c03e18f4bf3b9f814a5c06c68922876915b4eb095480d406f0a50c7670901 |
| crates/mu-tui/src/model.rs | 66484fd0465ed7f5a2ae282b5fa786cc89d78902 | sha256:7855fa260e4eae2665a1b859d0b0cfe381f873a033ae872cb7c61318831040a7 |
| crates/mu-tui/src/pane.rs | 60df4f79b6038d55bed1a2b86c52b686bee0700b | sha256:9d80e5b7f16857ed5483d6de345b7e8d56d8d3cfe7967640137623cb04b10266 |
| crates/mu-tui/src/registry.rs | 0cfb3223965b3ad30acd7af59bc511977d938f92 | sha256:d70bd2345303b409f0467997b99bcc924124bf22026b01f2607a583b5646e9e0 |
| crates/mu-tui/src/update.rs | dab0812ba8f6a8c8bc43fdc9ea2550b31155b576 | sha256:d04e2c7fcc6dcd2ce19a4dbe9b5a87ee0919d473d345132f5686243828becc9a |
| crates/mu-tui/src/view.rs | 1491537aa9e9dcd768c421d23d1883491a0e699e | sha256:52eb840673a89242a1cec257704cb8ae055b08cf59930146fb4c2369a9eb70ae |
| crates/mu-tui/src/window.rs | 04541bfa726e21ee95fc9672e6045f803b4c9923 | sha256:b1401e1c926a46f83e101db0a1e8a410d27bdfed07f3fd37f3e0fd2d01df611c |
| crates/mu-tui/tests/app.rs | 54244afede48fb89fd6b0be723843521ba83b162 | sha256:1ffd49fb23677a660df99df55fa38a4921b9c5880a5877bf07585643bbba1606 |
| crates/mu-tui/tests/pane.rs | cc26caf13ae9437186a404b8a25ba8d9a5f3d31a | sha256:1b6a5d091d84b994b4cda466e3c27bdb62d329bdba5f6515aa64901ec957db80 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | 6dda40f19d68e06d97ec474303af40d02f03418f | sha256:e89ee342dcfd99d307d1d94cfc789f8c3f79f90e131ffabf07c6add7f0455ea2 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | d8b1cb5c4a92747b68afdade98c4b3cb3d5a0ecf | sha256:0d9813be0f28eca9e5e79b947c62dc2397bfa74f6022be55bd63b64ccb9502fe |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_scroll_marks.snap | 88d0cffd36493240d4bc97ab6658ca9a76621147 | sha256:f0c9c68085c979567f087f0d844b4f42a2ffc44c768e3d1fc4587f6ae8c508a1 |
| crates/mu-tui/tests/update.rs | beb2372e73fd637e5a57c9223560a8286333eeec | sha256:eaea7dec91f95375ee9cdaaa2a2dcc0e58ef7a18edaea85471e98ad0930500c5 |
| docs/src/content/docs/decisions/command-names.md | 7224444e12733d135424d2b72c84e9498c9d4ddf | sha256:e8bf62772af26dc74ac4f447cbb268d9a8e78b40f2041996b3293fa10c5af762 |
| docs/src/content/docs/decisions/layout-model.md | 33a854a81ac12d41f55ece640532e2a46e083ea6 | sha256:95e8261ad142faad4baad72814bdf5d1aac57ba0abe29f86a2d20fe7ca52906e |
| docs/src/content/docs/glossary.md | 1f8f265e15748aecbf3ee14087527d09364b7635 | sha256:2a569c29d843c398680bfe17cfc3863c19bacc6c915b6d47727ca19d93596fe0 |
| docs/src/content/docs/guides/client.md | 95ba6400c7e3800aeb417c08a3a6f13042c37a69 | sha256:282800f1d714c93c600abad9feaa2a6f161020e3e0ea1e4d014a5191259f1c50 |
| docs/src/content/docs/guides/commands.md | 80509e7f4d3253a06bdb9540e8c39977a316c283 | sha256:a0b8c0ffe02a7a954c1d456330b02ae2b35a17b017bf3bf4245e40bdee0bd8ad |
| docs/src/content/docs/guides/layouts.md | b639945276d6ce0bdbfe49958dbaf6af348d8efa | sha256:d350ac79d473898cc2b88eccb8965b1266bbe77c29342df51697922d6ea82541 |
| docs/src/content/docs/start/client.md | 8f70e0cc31b12ceef336746c5c456f16bb6a4854 | sha256:ecedad8450dd2956a83d5b67cb7506f9a5eb5883fbd663558ad2d990290649ad |
| openspec/changes/pane-scroll/.openspec.yaml | 912f1ca80598fb926da0a0384c5476deee9c701c |  |
| openspec/changes/pane-scroll/clarify.md | ec4e33bf4b79fa3cdfbcc625c73726d789163a82 |  |
| openspec/changes/pane-scroll/design.md | 9fa4f8b46518ecff6c3ae3a765b90f26de687a43 |  |
| openspec/changes/pane-scroll/explore.md | 30544af5f51ed15f530f0e4eef19b5972b730d02 |  |
| openspec/changes/pane-scroll/proposal.md | 78d3f78ac373a252b2479e07452d8a558464ac16 |  |
| openspec/changes/pane-scroll/specs/client-theme/spec.md | 964d4f790ebb6f91e8e0afbb863836fa24a4a747 |  |
| openspec/changes/pane-scroll/specs/key-sequences/spec.md | d7c1bb5fb88678cd6405a0907dc9a81a20540cea |  |
| openspec/changes/pane-scroll/specs/output-pane/spec.md | a64efe72ae3de26f79e362579f4b49ba47403db0 |  |
| openspec/changes/pane-scroll/specs/terminal-client/spec.md | d231dbd3c6c2c38a52000b3ea55dc01e42d794f7 |  |
| openspec/changes/pane-scroll/tasks.md | sha256:cdf0f04fd7e13c680510bb22698f59eb648c3de4ef54d3d3360dcb2ae09561eb |  |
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
