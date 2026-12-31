---
verdict: approve
phase: implementation
reviewed_at: 2026-12-31T02:42:43+00:00
head: f8a52d6a352f1721d79c0bdf1f75fe81064f731c
round: 4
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
| 1 | plan | pass | 4c48d0f587c3fb9d3709afa13196e376ac649219 | 13b5ee53fe7cc6ae31c7955911978d4e5b1f45ef5e20bb0134618e2a14ded522 | ee483b8a4ff7 | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | 4801b63527cd9fa78fc83125e84ebeaa78df387f | 7d38346523ddd51575aa03fc5687ab070e5091563d5deb242efeb140dab212ad | 6a620ea43377 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | fb8a5f76a4bc1f53feb3eaaf9c94eb4fa2332c40 | e6383cccb4bd33d93223d2643212d3934c5f6422d94e04b089224bff650e6cdd | 7f7f03e663c5 | approve | 0 | 0 | 0 | 15 |  |
| 4 | implementation | pass | f8a52d6a352f1721d79c0bdf1f75fe81064f731c | aca65328074c7403058683c814df67a5dc03a4c55f719af6c4e146e8aee77165 | c352df7076c7 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The modal closes before the alert bar | MET | crates/mu-tui/src/update.rs:509 — "if model.arranges() && model.modal.is_none() {"; crates/mu-tui/src/update.rs:1405 — "if !left {"; crates/mu-config/src/default-keys.toml:78 — "esc = "modal-close""; crates/mu-tui/tests/arrange.rs:4356 — "assert!(row.starts_with(" ADD"), "{row}");"; crates/mu-tui/tests/update.rs:2823 — "assert_eq!((first, model.shows_an_alert()), ((true, true), false));"; crates/mu-tui/tests/update.rs:3621 — "&& title(&model) == "Commands"" |  | 4 |
| The rows of the streams take arrange parts | MET | crates/mu-tui/src/view.rs:1225 — "let base = model.part(Part::ArrangeRow);"; crates/mu-tui/src/view.rs:1231 — "base.patch(model.added(Part::ArrangeKey)),"; crates/mu-tui/src/view.rs:1236 — "frame.render_widget(Paragraph::new(Line::from(spans)).style(base), row);"; crates/mu-tui/src/view.rs:1135 — "style.patch(model.added(Part::ArrangeBadge)),"; crates/mu-tui/tests/arrange.rs:4433 — "assert!(label.iter().all(\|cell\| cell.fg == grey), "{label:?}");"; crates/mu-tui/tests/arrange.rs:4526 — "assert_eq!(underlined, [true, false]);"; crates/mu-tui/tests/arrange.rs:3684 — "assert!(cell.fg == part && cell.modifier.contains(badge), "{cell:?}");" |  | 4 |
| Arrange mode sets what a pane leaves out | MET | crates/mu-tui/src/arrange.rs:523 — "LineKind::Omit(block) => with_patterns(layout, block, text, \|omit\| TableChange {"; crates/mu-tui/src/arrange.rs:1038 — "(LineKind::Omit(block), table.omit.to_texts().join(" "))"; crates/mu-tui/tests/arrange.rs:3531 — "assert_eq!(omit, Some(vec!["pages".to_owned()]), "{plan:?}");"; crates/mu-tui/tests/arrange.rs:3569 — "assert_eq!(omit_of(&app, "main"), Vec::<String>::new());"; crates/mu-tui/tests/arrange.rs:3582 — "assert_eq!(app.layout(), &before);" |  | 4 |
| The picked output shows its stream lists | MET | crates/mu-tui/src/arrange_view.rs:1042 — "let mut texts = vec![format!("shows {}", table.shown_patterns(block).join(" "))];"; crates/mu-tui/src/arrange_view.rs:1055 — "if width == 0 \|\| bottom.saturating_sub(top) < count {"; crates/mu-tui/src/arrange_view.rs:185 — "\|\| self.lists.iter().any(\|row\| row.area.holds(x, y))"; crates/mu-tui/tests/arrange.rs:3670 — "("shows main notices", "omits pages", first + 1)"; crates/mu-tui/tests/arrange.rs:3765 — "assert_eq!((lists_at(9), lists_at(10)), (0, 2));" |  | 4 |
| Arrange mode names the streams that no pane shows | MET | crates/mu-tui/src/arrange_view.rs:706 — ".filter(\|(_, room)\| *room >= count)"; crates/mu-tui/src/arrange_view.rs:715 — "names: format!("{UNSHOWN_LABEL}{}", text(fitting(&names, room))),"; crates/mu-tui/src/geometry.rs:37 — "height.saturating_sub(1 + u16::from(!mode.unshown().is_empty()))"; crates/mu-tui/tests/arrange.rs:4035 — "assert_eq!(rows(&mut app)[22], " No pane shows: chan-public · ' list");"; crates/mu-tui/tests/arrange.rs:4446 — "assert_eq!(row.trim_end(), " No pane shows: chan-public");" |  | 4 |
| A stream is unshown if no pane shows its line | MET | crates/mu-config/src/layout/mod.rs:292 — ".flat_map(\|set\| self.missing(world, set))"; crates/mu-config/src/layout/mod.rs:286 — ".filter(\|name\| !seen.iter().any(\|set\| set.as_ref().contains(name)))"; crates/mu-model/src/state.rs:1094 — "let missing = layout.missing(name, names).into_iter().cloned().collect();"; crates/mu-model/src/state/streams.rs:59 — "keep(&mut self.sets, &seen, SETS_MAX);"; crates/mu-tui/tests/arrange.rs:4169 — "assert_eq!(row_after(&lines, &["pages", "main"]), None);"; crates/mu-model/tests/streams.rs:70 — "assert_eq!((held("old"), held("again")), (false, true));" |  | 4 |
| A box lists the unshown streams | MET | crates/mu-tui/src/arrange.rs:1148 — "self.modal = Some(Modal::unshown(&mode.unshown));"; crates/mu-tui/src/modal.rs:44 — "\|block\| format!("{block} omits it"),"; crates/mu-tui/src/arrange.rs:1287 — "(Hit::Unshown, Hit::Unshown) => self.arrange_act(ArrangeAct::ListUnshown),"; crates/mu-tui/tests/arrange.rs:4256 — ""pages        main omits it","; crates/mu-tui/tests/arrange.rs:4300 — "assert_eq!((app.arranges(), box_shows(&mut app)), (false, false));" |  | 4 |
| The box cuts a long name | MET | crates/mu-tui/src/modal.rs:233 — "let room = width.saturating_sub(GAP + longest).max(LEAST_NAME);"; crates/mu-tui/tests/arrange.rs:4376 — "rows.iter().any(\|row\| row.contains("…  no pane shows it"))," |  | 4 |
| The show line lists the streams that the client saw | MET | crates/mu-tui/src/arrange.rs:1006 — "LineKind::Show(_) \| LineKind::Omit(_) => self.core().snapshot().streams,"; crates/mu-model/src/state/streams.rs:51 — "keep(&mut self.names, name.as_str(), SEEN_MAX);"; crates/mu-tui/tests/arrange.rs:3625 — "assert!(row.starts_with(" OMIT main-2  chan-public  "), "{row}");"; crates/mu-model/tests/streams.rs:29 — "assert_eq!((held("s0"), held("s1"), held("new")), (true, false, true));" |  | 4 |
| The default keys of arrange mode | MET | crates/mu-config/src/default-keys.toml:133 — "";" = "arrange-omit""; crates/mu-config/src/default-keys.toml:134 — ""'" = "arrange-list-unshown""; crates/mu-tui/tests/arrange.rs:3523 — "assert!(row.starts_with(" OMIT main "), "{row}");"; crates/mu-tui/tests/arrange.rs:1036 — "assert!(app.arranges() && asks(&mut app), "Ctrl+{c}");" |  | 4 |
| The last row of arrange mode names the state and its keys | MET | crates/mu-tui/src/arrange_view.rs:550 — "streams("arrange-omit", ArrangeAct::Omit, "omits"),"; crates/mu-tui/tests/arrange.rs:1898 — "" C notices  h/j/k/l move · , name · . shows · ; omits · - hide · esc drop""; crates/mu-tui/tests/arrange.rs:1909 — "" D editor → B main  h/j/k/l side · = stack · esc drop"" |  | 4 |
| The last row of arrange mode fits the screen | MET | crates/mu-tui/src/arrange_view.rs:621 — "while row_width(columns_of(label), parts.iter()) > scene.screen.0 {"; crates/mu-tui/tests/arrange.rs:2166 — "assert_eq!((holds, lacks), ([true; 4], [false; 2]), "{row}");"; crates/mu-tui/tests/arrange.rs:2203 — "prop_assert!(row.width() <= width, "{}", row.text());" |  | 4 |
| Arrange mode has its own key context | MET | crates/mu-tui/src/update.rs:509 — "if model.arranges() && model.modal.is_none() {"; crates/mu-tui/src/update.rs:1089 — "if let Some(open) = &model.modal {"; crates/mu-tui/tests/arrange.rs:998 — "assert!(app.arranges() && app.focused().map(str::to_owned) == focused);"; crates/mu-tui/tests/arrange.rs:4334 — "assert!(row.starts_with(" ARRANGE "), "{row}");" |  | 4 |
| A placed new block stays picked | MET | crates/mu-tui/src/arrange.rs:707 — "self.picked = new.map(Pick::Shown);"; crates/mu-tui/src/arrange.rs:474 — "self.message = Some(format!("place the {} first", kind.word()));"; crates/mu-tui/tests/arrange.rs:3354 — "assert!(row.contains(" main-2  "), "{row}");"; crates/mu-tui/tests/arrange.rs:3634 — "assert!(row.contains("place") && !row.contains("OMIT"), "{row}");" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Esc closes the modal and keeps the alert bar | [{"file":"crates/mu-tui/tests/update.rs","test":"esc_closes_the_modal_and_keeps_the_alert_bar"},{"file":"crates/mu-tui/tests/app.rs","test":"esc_dismisses_the_alert"}] | covered | pass | 4 |
| A box of arrange mode closes | [{"file":"crates/mu-tui/tests/arrange.rs","test":"esc_under_the_box_goes_back_to_the_mode"}] | covered | pass | 4 |
| The row of the unshown streams | [{"file":"crates/mu-tui/tests/arrange.rs","test":"the_unshown_row_has_the_style_of_the_last_row"}] | covered | pass | 4 |
| Leave pages out of main | [{"file":"crates/mu-tui/tests/arrange.rs","test":"the_omit_line_leaves_pages_out_of_main"}] | covered | pass | 4 |
| An empty text leaves out nothing | [{"file":"crates/mu-tui/tests/arrange.rs","test":"an_empty_omit_line_leaves_out_nothing"}] | covered | pass | 4 |
| Undo the omit | [{"file":"crates/mu-tui/tests/arrange.rs","test":"an_undo_takes_the_omit_back"}] | covered | pass | 4 |
| A bad pattern | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_refused_omit_keeps_the_line"}] | covered | pass | 4 |
| The notices stay | [{"file":"crates/mu-tui/tests/arrange.rs","test":"an_omit_of_the_notices_keeps_the_line"}] | covered | pass | 4 |
| An editor leaves out nothing | [{"file":"crates/mu-tui/tests/arrange.rs","test":"an_editor_leaves_out_nothing"}] | covered | pass | 4 |
| Both lists of main | [{"file":"crates/mu-tui/tests/arrange.rs","test":"the_picked_pane_shows_both_lists"}] | covered | pass | 4 |
| Nothing left out | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_pane_with_no_omit_shows_one_list"}] | covered | pass | 4 |
| No pick | [{"file":"crates/mu-tui/tests/arrange.rs","test":"no_pick_shows_no_list"}] | covered | pass | 4 |
| A list wider than the pane | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_wide_list_ends_with_dots"}] | covered | pass | 4 |
| A pane with no room | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_small_pane_shows_no_list"},{"file":"crates/mu-tui/tests/arrange.rs","test":"both_lists_need_room_for_both"}] | covered | pass | 4 |
| A long key name | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_long_key_name_leaves_out_the_key"}] | covered | pass | 4 |
| A channel with no pane | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_channel_with_no_pane_is_named"}] | covered | pass | 4 |
| Every stream shows | [{"file":"crates/mu-tui/tests/arrange.rs","test":"no_row_when_each_stream_shows"}] | covered | pass | 4 |
| The row goes away | [{"file":"crates/mu-tui/tests/arrange.rs","test":"the_row_goes_away_with_an_undo"}] | covered | pass | 4 |
| More names than fit | [{"file":"crates/mu-tui/tests/arrange.rs","test":"names_with_no_room_are_counted"},{"file":"crates/mu-tui/tests/arrange.rs","test":"names_show_at_their_exact_width"},{"file":"crates/mu-tui/tests/arrange.rs","test":"the_row_of_unshown_streams_fits_each_width"}] | covered | pass | 4 |
| A key of the player | [{"file":"crates/mu-tui/tests/arrange.rs","test":"the_row_shows_the_bound_key"}] | covered | pass | 4 |
| A page that main shows | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_page_that_main_shows_is_not_named"}] | covered | pass | 4 |
| A page that main omits | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_page_that_main_omits_is_named"},{"file":"crates/mu-tui/tests/arrange.rs","test":"the_row_goes_away_with_an_undo"}] | covered | pass | 4 |
| A page that main shows and a side pane omits | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_page_that_main_shows_is_not_named_for_another_omit"}] | covered | pass | 4 |
| A pane of another world | [{"file":"crates/mu-tui/tests/arrange.rs","test":"an_omit_of_another_world_is_not_named"}] | covered | pass | 4 |
| A page that another pane shows | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_page_in_another_pane_is_not_named"}] | covered | pass | 4 |
| A name that no line had yet | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_typed_omit_name_is_named"}] | covered | pass | 4 |
| A quiet stream | [{"file":"crates/mu-config/tests/layout.rs","test":"a_quiet_stream_is_not_unshown"}] | covered | pass | 4 |
| A stream of another world | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_stream_of_another_world_is_not_named"}] | covered | pass | 4 |
| The oldest set goes | [{"file":"crates/mu-model/tests/streams.rs","test":"the_oldest_set_of_streams_goes"}] | covered | pass | 4 |
| The box names the reason | [{"file":"crates/mu-tui/tests/arrange.rs","test":"the_box_names_the_reason"}] | covered | pass | 4 |
| A click on the row | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_click_on_the_row_opens_the_box"}] | covered | pass | 4 |
| Esc closes the box only | [{"file":"crates/mu-tui/tests/arrange.rs","test":"esc_under_the_box_goes_back_to_the_mode"}] | covered | pass | 4 |
| Nothing to list | [{"file":"crates/mu-tui/tests/arrange.rs","test":"no_box_with_nothing_to_list"}] | covered | pass | 4 |
| The mode ends under the box | [{"file":"crates/mu-tui/tests/arrange.rs","test":"the_end_of_the_mode_closes_the_box"}] | covered | pass | 4 |
| A long name | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_long_name_is_cut_and_the_reason_stays"}] | covered | pass | 4 |
| Complete a stream | [{"file":"crates/mu-tui/tests/arrange.rs","test":"complete_a_stream"}] | covered | pass | 4 |
| No internal stream | [{"file":"crates/mu-model/tests/streams.rs","test":"the_snapshot_names_each_stream_seen_with_no_internal_one"}] | covered | pass | 4 |
| The oldest goes | [{"file":"crates/mu-model/tests/streams.rs","test":"the_stream_seen_longest_ago_goes"}] | covered | pass | 4 |
| Complete a stream on the omit line | [{"file":"crates/mu-tui/tests/arrange.rs","test":"the_omit_line_completes_a_stream"}] | covered | pass | 4 |
| Ctrl+C quits in arrange mode | [{"file":"crates/mu-tui/tests/arrange.rs","test":"ctrl_c_and_ctrl_d_quit_in_arrange_mode"},{"file":"crates/mu-cli/tests/client.rs","test":"ctrl_c_still_quits"}] | covered | pass | 4 |
| Ctrl+D quits in arrange mode | [{"file":"crates/mu-tui/tests/arrange.rs","test":"ctrl_c_and_ctrl_d_quit_in_arrange_mode"}] | covered | pass | 4 |
| Another key cancels a quit in arrange mode | [{"file":"crates/mu-tui/tests/arrange.rs","test":"only_an_answer_ends_the_question_in_arrange_mode"}] | covered | pass | 4 |
| The wheel does nothing in arrange mode | [{"file":"crates/mu-tui/tests/arrange.rs","test":"the_wheel_does_nothing_in_arrange_mode"}] | covered | pass | 4 |
| The key j places below | [{"file":"crates/mu-tui/tests/arrange.rs","test":"the_key_j_places_below"}] | covered | pass | 4 |
| An arrow key still moves | [{"file":"crates/mu-tui/tests/arrange.rs","test":"an_arrow_key_still_moves"}] | covered | pass | 4 |
| The letter w | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_built_in_name"}] | covered | pass | 4 |
| The semicolon opens the omit line | [{"file":"crates/mu-tui/tests/arrange.rs","test":"the_omit_line_leaves_pages_out_of_main"}] | covered | pass | 4 |
| The row with no pick | [{"file":"crates/mu-tui/tests/arrange.rs","test":"the_row_with_no_pick"}] | covered | pass | 4 |
| The row of a pick | [{"file":"crates/mu-tui/tests/arrange.rs","test":"the_row_of_a_pick"}] | covered | pass | 4 |
| The row of a second block | [{"file":"crates/mu-tui/tests/arrange.rs","test":"the_row_of_a_second_block"}] | covered | pass | 4 |
| A removed movement letter | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_removed_movement_letter"}] | covered | pass | 4 |
| A narrow screen with no pick | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_narrow_screen_with_no_pick"}] | covered | pass | 4 |
| A narrow screen with a pick | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_narrow_screen_with_a_pick"}] | covered | pass | 4 |
| The row at its own width | [{"file":"crates/mu-tui/tests/arrange.rs","test":"the_row_at_its_own_width"}] | covered | pass | 4 |
| One column under the width of the row | [{"file":"crates/mu-tui/tests/arrange.rs","test":"one_column_under_the_width_of_the_row"}] | covered | pass | 4 |
| The undo part goes first | [{"file":"crates/mu-tui/tests/arrange.rs","test":"the_undo_part_goes_first"}] | covered | pass | 4 |
| A pick at 80 columns | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_pick_at_80_columns"}] | covered | pass | 4 |
| An entry of the panes does nothing | [{"file":"crates/mu-tui/tests/arrange.rs","test":"an_entry_of_the_panes_does_nothing_in_arrange_mode"}] | covered | pass | 4 |
| An arrange entry is no command | [{"file":"crates/mu-tui/tests/arrange.rs","test":"an_arrange_entry_is_no_command"}] | covered | pass | 4 |
| A letter under the box picks no block | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_letter_under_the_box_picks_no_block"}] | covered | pass | 4 |
| Add and name | [{"file":"crates/mu-tui/tests/arrange.rs","test":"add_and_name"}] | covered | pass | 4 |
| Name before the place | [{"file":"crates/mu-tui/tests/arrange.rs","test":"name_before_the_place"},{"file":"crates/mu-tui/tests/arrange.rs","test":"a_new_block_opens_no_line"}] | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-config -p mu-model --test layout --test streams --locked` (round 4)
- exit 0: `cargo nextest run -p mu-model --test streams --locked` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --test keymap --locked` (round 4)
- exit 0: `mise run check` (round 4)
- exit 0: `mise run docs:check` (round 4)
- exit 0: `mise run lint:changes` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=esc_closes_the_modal_and_keeps_the_alert_bar)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=esc_dismisses_the_alert)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=esc_under_the_box_goes_back_to_the_mode)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_unshown_row_has_the_style_of_the_last_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_omit_line_leaves_pages_out_of_main)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_empty_omit_line_leaves_out_nothing)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_undo_takes_the_omit_back)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_refused_omit_keeps_the_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_omit_of_the_notices_keeps_the_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_editor_leaves_out_nothing)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_picked_pane_shows_both_lists)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_pane_with_no_omit_shows_one_list)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=no_pick_shows_no_list)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_wide_list_ends_with_dots)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_small_pane_shows_no_list)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=both_lists_need_room_for_both)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_long_key_name_leaves_out_the_key)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_channel_with_no_pane_is_named)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=no_row_when_each_stream_shows)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_goes_away_with_an_undo)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=names_with_no_room_are_counted)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=names_show_at_their_exact_width)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_of_unshown_streams_fits_each_width)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_shows_the_bound_key)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_page_that_main_shows_is_not_named)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_page_that_main_omits_is_named)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_page_that_main_shows_is_not_named_for_another_omit)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_omit_of_another_world_is_not_named)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_page_in_another_pane_is_not_named)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_typed_omit_name_is_named)'` (round 4)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_quiet_stream_is_not_unshown)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_stream_of_another_world_is_not_named)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test streams --locked -E 'test(=the_oldest_set_of_streams_goes)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_box_names_the_reason)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_on_the_row_opens_the_box)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=no_box_with_nothing_to_list)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_end_of_the_mode_closes_the_box)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_long_name_is_cut_and_the_reason_stays)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=complete_a_stream)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test streams --locked -E 'test(=the_snapshot_names_each_stream_seen_with_no_internal_one)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test streams --locked -E 'test(=the_stream_seen_longest_ago_goes)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_omit_line_completes_a_stream)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=ctrl_c_and_ctrl_d_quit_in_arrange_mode)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=ctrl_c_still_quits)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=only_an_answer_ends_the_question_in_arrange_mode)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_wheel_does_nothing_in_arrange_mode)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_key_j_places_below)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_arrow_key_still_moves)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_built_in_name)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_with_no_pick)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_of_a_pick)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_of_a_second_block)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_removed_movement_letter)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_narrow_screen_with_no_pick)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_narrow_screen_with_a_pick)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_at_its_own_width)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=one_column_under_the_width_of_the_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_undo_part_goes_first)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_pick_at_80_columns)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_entry_of_the_panes_does_nothing_in_arrange_mode)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_arrange_entry_is_no_command)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_letter_under_the_box_picks_no_block)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=add_and_name)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=name_before_the_place)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_new_block_opens_no_line)'` (round 4)

## Dropped

None.

## Lens notes

- verify: The four read checks of task 5.1 hold: layouts.md, commands.md, glossary.md and command-names.md each make the statement of the task.
- verify: The tests of this requirement in crates/mu-tui/tests/update.rs and app.rs passed in run 5, mise run check.
- verify: In the_end_of_the_mode_closes_the_box, the cases of the failed save and of the world change rely on the close at the end of Model::sync.
- verify: unlisted-edge: an output pane of one row whose pick key is removed has no mark, so its list row and its arrows share that row. In a pane of 18 or more columns an arrow can replace a character of a long list.
- verify: unlisted-edge: an output name so long that `<block> omits it` and 8 columns of a stream name do not fit the box gets a cut reason. No scenario covers it, and `## Not covered` of design.md does not list it.
- verify: No test has two outputs that omit one stream, or an output of another world that omits a stream that a line held, so only the code read shows that the box names the first output that takes the current world.
- verify: The decisions D1, D2, D5, D6 and D7 were compared with the code of arrange.rs, arrange_view.rs, update.rs, model.rs, geometry.rs and modal.rs, and no drift was found.
- verify: The new and changed tests of arrange.rs run update and draw in one thread, so they hold no wait that can race.
- verify: The scenario "An entry of the panes does nothing" names Ctrl+N, which by default runs history-next and not a move of the current world. The test uses Alt+Right, which is the stronger check.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Scenario: The mode ends under the box"],"**THEN** no box shows, and arrange mode is off"] | resolved | resolved in round 3 from fixed 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | D6 closes the box only in `end_edit`, but a new configuration ends arrange mode through `follow_edit`, which never calls `Model::end_edit`. The box stays open with the mode off, against the scenario. A failed save and a change of the current world end the mode on the same path. |
| R-2 | 1 | 3 | blocker | deviates-design | wrong-behaviour | ["artifact",["specs/layout-editing/spec.md","Requirement: A stream is unshown if no pane shows its line"],"A pattern of an `omit` with no `*` and no `?` SHALL count as a line of that one stream."] | resolved | resolved in round 3 from fixed 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  | severity? should-fix 0.78 | A plain `omit` name of one output is listed as unshown although another output shows each line of that stream. Input: layout `default` plus `side` with `show = ["*"]` and `omit = ["pages"]`, and a page line in the streams `pages` and `main`. `main` shows the page, but the extra set of `pages` alone matches no `show` of `main` and the `omit` of `side`, so the row says `No pane shows: pages`. Page and channel rules of the built-in game types give such lines. |
| R-3 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D6: The box is one more content of a modal"],"`end_edit` closes it."] | resolved | resolved in round 3 from fixed 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | D6 closes the box in `end_edit`, but the end of the mode that the scenario names does not run it. A new configuration, a failed save and a change of the current world end the edit in the core, and the client then runs `follow_edit`, which calls `edits.end()` and clears the edit id. `follow_focus` closes only four named kinds of modal. The box then stays open over a client with the mode off. |
| R-4 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Requirement: Arrange mode names the streams that no pane shows"],"Names with no room SHALL be counted as `+N`."] | resolved | resolved in round 3 from fixed 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | No test puts the row of unshown streams at its exact width and one column under it. The one scenario on the fit has 40 columns, where three names miss by 7 columns and two by 2. A fit that is one column off, or that forgets the columns of `+N`, passes it. The last row has both of these edges as scenarios. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Requirement: The picked output shows its stream lists"],"A pane with no room for the rows below the mark SHALL show neither."] | resolved | resolved in round 3 from fixed 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | No test has a pane with room for `shows` but not for `omits` below the mark. The requirement says that such a pane shows neither. The planned small pane has no `omit` and no row at all below the mark, so code that draws the first row and drops the second passes. |
| R-6 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: The picked output shows its stream lists"],"These cells SHALL NOT have the style `arrange-content`."] | resolved | resolved in round 3 from fixed 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | No decision and no test holds the rule on the style of the new rows. The draw code adds `arrange-content` to each cell of the pane that `PaneView::covers` does not name, and `covers` knows only the frame, the mark and the touch points. D8 does not name `covers`, so the two rows can be dim with each planned test green. |
| R-7 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Scenario: The notices stay"],"**THEN** the line stays open, the last row holds a reason that contains `notices`, and the layout does not change"] | resolved | resolved in round 3 from fixed 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | Task 2.1 names one test for two scenarios of a refused text. `!pages` fails in `Patterns::read`, and `notices` is a good pattern that `layout.apply` refuses later. A test of one of them does not prove the other. |
| R-8 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Scenario: A letter under the box picks no block"],"**THEN** no box shows, arrange mode is on, and no block is picked"] | resolved | resolved in round 3 from fixed 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | No test of task 4.2 names the THEN step that no block is picked. `no_key_under_the_box_reaches_the_editor` checks the editor, and `esc_under_the_box_goes_back_to_the_mode` checks the mode. Today arrange mode takes each key before the modal, so a letter that still picks a block is the likely defect. |
| R-9 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D4: The layout computes the list"],"For each set that no output shows, it takes the names of `Layout::unshown`."] | resolved | resolved in round 3 from fixed 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | D4 writes a second copy of the rule of the warning: if no output shows the line, take Layout::unshown. route in mu-model holds that rule. unshown alone does not hold it, so the list and the warning can change apart. |
| R-10 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D3: The core keeps the sets of streams"],"`SeenStreams` also keeps the last 256 pairs of a world and a set of streams, without internal streams, and the one seen last goes to the back."] | resolved | resolved in round 3 from fixed 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | The seen sets of D3 need the same bounded, move-to-back list that SeenStreams::see already holds for names. The design plans a second block beside it and names no shared helper. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Goals / Non-Goals"],"The list of unshown streams and the warning use the same function, so they agree."] | resolved | resolved in round 3 from fixed 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | The fit of the new row and the agreement of the list with the routing hold over open domains, and the plan has only examples for them. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/layout-editing/spec.md","Requirement: A box lists the unshown streams"],"`<block> omits it` for the first output of the plan whose `omit` matches it"] | resolved | resolved in round 3 from fixed 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  | severity? should-fix 0.66 | The box can name an output that never takes the current world. With `side` of `worlds = ["beta/*"]` and `omit = ["pages"]`, and `alpha/aria` as the current world, an unshown `pages` gets `side omits it`. The warning reads only the outputs that admit the world. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D4: The layout computes the list"],"It does the same for a set of one name for each pattern of an `omit` with no `*` and no `?`."] | resolved | resolved in round 3 from fixed 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  | severity? should-fix 0.75 | A plain pattern is not always a stream name. `Pattern` takes `_foo`, `-foo` and `__player_names`, and `StreamName::new` refuses each of them. D4 makes a set of one stream from the pattern and does not say what happens then, so an `expect` there ends the client, and `StreamName::stored` would list an internal stream. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D8: The rows of the picked pane"],"The overlay of the pane of a picked output holds the rows `shows \\u2026` and `omits \\u2026`, below the mark and inside the frame."] | resolved | resolved in round 3 from fixed 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | The rows of D8 must end with an ellipsis when too wide, but D8 and Reuse name no cut helper. arrange_view has none for this, while the crate has Profile::cut and the constant ELLIPSIS. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D2: The omit line is a kind of the text line"],"It reads the text with `Patterns::read`, as `Show` does, and sets `TableChange::omit`."] | resolved | resolved in round 3 from fixed 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | The accept of the Omit line differs from the Show arm only in the field of TableChange that it sets. D2 does not say that the two share one arm. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261230-195356.345.yaml | d40daad7cf96c0697b09a49973b5778559569950 | sha256:286ac2a42dc7cbf256f71715c694dc28dd7428109b0d54ae1e930281804fae38 |
| crates/mu-config/src/default-keys.toml | 8866f364eaa28ceb8c54ac3e6aacd60d9648f3d4 | sha256:507e9c5f5e21911e33a9328051aaa14cc85f566bbc957d3337dc85b8435762ae |
| crates/mu-config/src/entries.rs | 750d48368db2cce7fda07cbf1e2294105839db74 | sha256:2a06041553f7f5ba56e552b82bcd115a8ce31f80b5775787621c67af298bc7e2 |
| crates/mu-config/src/layout/mod.rs | bfc6116c11926d4d8f6f669e2c09e70abba3ff51 | sha256:a6aab1046696ccf759dbda955091be4d4815ea7977d3bad6f379e0e6805ecc19 |
| crates/mu-config/src/layout/solve.rs | b150c1a45fc2c0a0d51d8a12c6e6a0d5817a4a11 | sha256:4c8770590d0eb6d410e16a78a91460239ff66054c348f3551682b618a97db86a |
| crates/mu-config/src/layout/table.rs | 4e05ab598e4e772057aa7f0d568d98328d0f867a | sha256:91c12cd9fd11d3b40ed3bf1f2f44a3586f7d71911e829fe9cfaae3c56f6dc5ed |
| crates/mu-config/tests/layout.rs | 06e661932c8c04296c2e6387ca2b9988b8316c37 | sha256:62d5f4b31f23bf5dc8720aabca8e9de8d98be9453fe981f5d87eb4c25af391d2 |
| crates/mu-model/src/core.rs | 6e9f2af87366b2de734cc3b12f64512b735fc45d | sha256:5a591e773e6b6813695fd2822d1cdefe841ac0db8b566609214a692fae5a20d7 |
| crates/mu-model/src/edge.rs | 468606fe61eda31ac20e9653d145a7f6f3321591 | sha256:f087d353354d8c5c82ee77c77dd42c6b2961dbfc95108ac839c0b5c072dc90b6 |
| crates/mu-model/src/server.rs | 37712050d2d9f44fa5d1ba7edfb833ce97cd63b0 | sha256:c92195b6b545c7e66d32ee53a18f318d890af6802922f5389a7ea89570f99bc3 |
| crates/mu-model/src/state.rs | ede9ce281a343bccd40f1354160b9b54564bcbb3 | sha256:0e7a9885b284eebfce81d64ab4ae77e327e2a60ed33830f26731694188b0588d |
| crates/mu-model/src/state/streams.rs | 4c9a8764ba7a8d88e6ec4dd0fc61f1aaef407f82 | sha256:b401ed664a2b4b66f1af3663af45b5e32ba67e33a1a83167ffb548bdbd14b674 |
| crates/mu-model/tests/changes.rs | 4d6924b6b9eeab1f289fa836a25c1c79c086e462 | sha256:fea05797ef8ad7736585d1e5ee818f21290536282a0895a08fc40bb4210e3382 |
| crates/mu-model/tests/load.rs | 87a7f80472b93ba9815675ac86e806917e5a4170 | sha256:a5c539bafa74a29f7f9edb52e60c8d73446c1b2ce91380d7b3a9e6a635c57c29 |
| crates/mu-model/tests/streams.rs | 689016835f4800d6a97c74bef4882c6ebfa91432 | sha256:17c8dba43d88d67a0fba8fbe1bfa164ba470c19a78634aad4b6753f298cc8da6 |
| crates/mu-model/tests/world_ids.rs | 9c32f2322f9d2be850f59464f18c453416d7becb | sha256:68a5c9a36ec1db207acfa74fd82960f42e931e7233d319cd2a9eb14348c03811 |
| crates/mu-tui/src/arrange.rs | f26dcf2feb7d32d6d9c2977639238ecb0afb13af | sha256:0415ee3d76011a8fd2b6697c74606a80db8ff53a80098402c8630e102c11003b |
| crates/mu-tui/src/arrange_view.rs | c015dd57eee943ccfbe4a64bd45fdebd759995d4 | sha256:4a5091fe08e8fe6c182cc1958a46e737662cb78fff215db709e7dc0e1c5c9e60 |
| crates/mu-tui/src/dictionary.rs | d713a49213676ea24621b940b63a24bb7560c61f | sha256:32e41236cea774048239a09e0d99747602b278464abfe77b343dfeff84326ff4 |
| crates/mu-tui/src/geometry.rs | 2dbe5e76610c7f2909b749cc9203ea7489d5746e | sha256:f69f33e744ff2e7e778cb28ed4a65d9ade65c429a24b25b6b61d539704ebd36d |
| crates/mu-tui/src/modal.rs | b28667a144cdcc23b59eb4a3fccb4b1eacb4793c | sha256:ffd1886e901fc469455d694fd6847940fd45baa3bd9d1d4749c12f1f82a2bafd |
| crates/mu-tui/src/model.rs | bf668771bb986e1005fa5ecca3628da3e86e71d8 | sha256:7ad69ee9eb72bf298a413a47b57f1f105540225b4546b1c4d30dbfdcecac3720 |
| crates/mu-tui/src/registry.rs | 1aa1b9b3956d71ad2344f0e816e75383b9900196 | sha256:db34c70d398486dafc267464595b5509dcbba015927900d8ace948f0a7987a65 |
| crates/mu-tui/src/update.rs | e7fdbf0708bb0afd4e6141a9b78307be32c15500 | sha256:104e777c0225f1fa0910851ced07388c83a15b5265dc405c1a7cb647f9775664 |
| crates/mu-tui/src/view.rs | ef07d92784d8d3bd01c751d1fcdf259d6ffabb06 | sha256:da0485d59a44f40c7fdf4f09f7cb430788314b52f2e15ce3babc1774b07c69ac |
| crates/mu-tui/tests/arrange.rs | 2b7ae3ffe488da6f33ff8d73a3d2e5a4a7415a48 | sha256:8e72d05fbf7ce4b5c75f2bfed9709e8eda5c1f25adc7dedc51a9dc3f7ef542b3 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | a0eb2b69aa40c938bc64cf0b058d85b56562fbb8 | sha256:d429462fdffc27eed48b7a3c58c65bf63fd87350da6ee53280a32540787b7a34 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | bcd257a9dc367911ae741bd43a5ea10f67d56d6e | sha256:6f868e784ec572d9d684ba86bf947932686ea26b047c028d45432ef5e59b8a1d |
| crates/mu-tui/tests/snapshots/arrange__the_look_of_a_pick.snap | 5bf7a1a491f3a46cd06adbcc39e9db07cf137e39 | sha256:f779deac3057a17040af00b267d78c3fe022d2e5c9fdfbdd901a3ed85f94e5dc |
| crates/mu-tui/tests/snapshots/arrange__the_look_of_the_omit_line.snap | df8d3f2e31a0453e7ffe7994d928897f43ea0dd3 | sha256:0caef76ce4b4ca670dfc2ce4625306944fd245645a5acb66102e91d2382b75cb |
| crates/mu-tui/tests/snapshots/arrange__the_look_of_the_unshown_box.snap | 630721c38c69bc0441150522b0b3692211d9fc31 | sha256:b41f7e1ea4d39a3df1459db8290ae00083a6c8323e854062f8d52e563ddbded2 |
| docs/src/content/docs/architecture/terminal-client.mdx | 6f2f080c7ea3bd20fffb1762fd52dfb04c856edc | sha256:62bf377b0cd72b7c6b2347505c36691d8c015e2a758b7ac70b34d1727e775fa5 |
| docs/src/content/docs/contributing/tui-style.md | 0d55938cbec5e1eb0bb4ca1edf6d0ec6029a161d | sha256:3d09c54542d9326a0d87dc7723205ac66156bef137bdfcc897addb0db41eb4a8 |
| docs/src/content/docs/decisions/command-names.md | 49444d80b8cc3902025b8f7b60a499d3557bea44 | sha256:e6fa6ccb4d89bfe3302c23af144cca1ad3f022ef99c25ec45e9a47a0505db9b9 |
| docs/src/content/docs/glossary.md | 709a8e73011d4f2c1d95b1ac44d4f5fdce50d003 | sha256:608d60313ed4470785730cdef091b5b28228a9a62c0596f5583b76789ebcceaa |
| docs/src/content/docs/guides/client.md | 0fdaa9122a0e646083d66c1f5e0dc0958e650e9b | sha256:82bd2f5bee9c2aa2618d8ac117a43c65ee81b7331db9ebf4dc7fb77d5664b6de |
| docs/src/content/docs/guides/commands.md | 6150d7f2eca13d0fa69db88093be731fb9b467c6 | sha256:9cb8af514dd415ded050c316ff709b258a35eb7d7117b006859d3e58ea2d2327 |
| docs/src/content/docs/guides/layouts.md | 1b48b588b8338a7c2bd3a330fabf160b1cd57d13 | sha256:3e262cdd702eaa177703381454a2acfa266edbb268a6899cdbf2c6518cd0f6f9 |
| openspec/changes/arrange-omit/.openspec.yaml | 19a1e4b3c817fa65f2a723277c68857e1f7b0e16 |  |
| openspec/changes/arrange-omit/clarify.md | c3e9d2047ce919e03f85ab2f7483123181d09b9b |  |
| openspec/changes/arrange-omit/design.md | 2d8eca1eb23340f3ee0a330655f7c24ca0229edc |  |
| openspec/changes/arrange-omit/explore.md | 92230f04da57bbfc14c8118d1ad565d58fca648f |  |
| openspec/changes/arrange-omit/proposal.md | 743dbe1f97f5086d01be7ad26491c35e1d2242a1 |  |
| openspec/changes/arrange-omit/specs/client-overlay/spec.md | 518076e22a00e094bb3a68fec303ee4f0a19818c |  |
| openspec/changes/arrange-omit/specs/client-theme/spec.md | 9d202ce0f4aa26c175f7f5ca10e02a2b26df68a5 |  |
| openspec/changes/arrange-omit/specs/layout-editing/spec.md | 9ae420648d8f90af678fbb70f6197a6cb42da024 |  |
| openspec/changes/arrange-omit/tasks.md | sha256:f9d8f266318f638fe5f9619d7a8d5b41c30d0324992028c0275b0bfec28c0ea7 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-31)

Verdict approve at head 4801b63527cd9fa78fc83125e84ebeaa78df387f.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
