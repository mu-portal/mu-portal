---
verdict: approve
phase: implementation
reviewed_at: 2026-12-26T15:40:47+00:00
head: 2646c22ccbb6afd11f059e5d3591e71fe7b48716
round: 4
next_id: 12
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
| 1 | plan | pass | c69e8f26efc13d3cfd32ddf8074210b0a68f7eb5 | 38db91cb6386506ac7fe65cece17c95009d1aa3074d99b70155565c30cab3b37 | dc0046b0d364 | approve-with-notes | 7 | 0 | 0 | 0 |  |
| 2 | implementation | pass | 4419750e265132110d80cef57994c5ef80223384 | 57182d59d084c62244a13b7c176c526a28f7fff265e367e3ca4bf2a6ce14a9fe | 70dd6ce26885 | changes-requested | 4 | 0 | 0 | 7 |  |
| 3 | implementation | retry | 70e0f7ef25e09dc8ae616213f2f1611f8fa1587d | b7d0d9e6580fa4398044b223a2f19ec8d5fd71c73a5610c2fc7b439cc1d55c4c | 70dd6ce26885 | approve | 0 | 0 | 0 | 4 |  |
| 4 | implementation | pass | 2646c22ccbb6afd11f059e5d3591e71fe7b48716 | b7d0d9e6580fa4398044b223a2f19ec8d5fd71c73a5610c2fc7b439cc1d55c4c | 70dd6ce26885 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The tab rows have a style | MET | crates/mu-tui/src/view.rs:1243 — "let names = Paragraph::new(world_tab_row(model)).style(model.part(Part::WorldTabRow));"; crates/mu-tui/src/view.rs:1120 — "let names = Paragraph::new(pane_tab_row(model, pane)).style(model.part(Part::PaneTabRow));"; crates/mu-tui/tests/app.rs:9923 — "assert_eq!(grounds(&buffer, 0, 0..80), [BAND]);"; crates/mu-tui/tests/app.rs:9937 — ".filter(\|&x\| buffer[(x, y)].bg != BAND \|\| !underlined(&buffer[(x, y)]))"; crates/mu-tui/tests/app.rs:9990 — "assert_eq!(grounds(&buffer, top - 1, left - 1..right), [BAND], "{id}");" |  | 4 |
| The built-in styles of the tab rows | MET | crates/mu-config/src/theme.rs:564 — "(Part::WorldTabRow, on_band("#a89d8d")),"; crates/mu-config/src/theme.rs:569 — "underline_color: rgb("#5c6370"),"; crates/mu-cli/tests/config_store.rs:1789 — ""theme.pane-tab-row.underline-color = \\"#5c6370\\" # default","; crates/mu-config/tests/theme.rs:225 — "assert_eq!(theme.style(part), &style, "{}", part.name());" |  | 4 |
| A row is under each thing that it shows | MET | crates/mu-tui/src/model.rs:705 — "crate::theme::patch(self.theme.style(part), self.caps.truecolor)"; crates/mu-tui/src/view.rs:825 — "buffer.set_style(rect(area).intersection(row), model.part(part));"; crates/mu-tui/src/view.rs:1259 — "model.added(Part::NoticeInfo),"; crates/mu-tui/tests/app.rs:10264 — "prop_assert_eq!(look_of(&cell), wanted, "{} in row {}", text, y);"; crates/mu-tui/tests/app.rs:10047 — "assert_eq!((cell.fg, cell.bg, cell.modifier), (FRONT, BAND, look));"; crates/mu-tui/tests/arrange.rs:3528 — "assert_eq!(buffer[cell].bg, BAND, "{cell:?}");"; crates/mu-tui/tests/arrange.rs:3572 — "assert!(below.iter().all(\|cell\| cell.bg == Color::Reset));" |  | 4 |
| An underline can have a color of its own | MET | crates/mu-config/src/theme.rs:467 — ""underline-color" => self.underline_color = Some(Color::parse(value)?),"; crates/mu-tui/src/theme.rs:90 — "out = out.underline_color(color(line, truecolor));"; crates/mu-tui/tests/app.rs:10076 — "assert!((0..80).all(\|x\| buffer[(x, 2)].underline_color == FAINT));"; crates/mu-cli/tests/client.rs:4178 — ".wait_output("the color of the underline", b"58:2::92:99:112")"; crates/mu-cli/tests/config_store.rs:1912 — ""\\"#12345\\" is no color","; crates/mu-config/tests/theme.rs:255 — "assert_eq!(error, layer("fg").1);" |  | 4 |
| Each part of the chrome has a style | MET | crates/mu-tui/src/view.rs:1314 — "let mut spans = vec![Span::styled(text, model.added(part))];"; crates/mu-tui/src/view.rs:61 — "let style = model.part(Part::Rule);"; crates/mu-cli/tests/client.rs:4023 — ".all(\|look\| look.fg == rgb(168, 157, 141) && !look.bold),"; crates/mu-cli/tests/client.rs:4066 — "rule.iter().all(\|(_, look)\| look.fg == rgb(92, 99, 112))"; crates/mu-cli/tests/client.rs:4090 — "looks.iter().all(\|look\| look.fg == rgb(168, 157, 141)),"; crates/mu-cli/tests/client.rs:4137 — "look.fg == vt100::Color::Default && look.bg == vt100::Color::Default && !look.italic" |  | 4 |
| The built-in theme | MET | crates/mu-config/src/theme.rs:575 — "(Part::Statusline, on_band("#9da5b4")),"; crates/mu-config/src/theme.rs:556 — "(Part::Tab, style("#a89d8d", false, false)),"; crates/mu-cli/tests/config_store.rs:1777 — ""theme.statusline.bg = \\"#342c42\\" # default","; crates/mu-cli/tests/client.rs:4158 — "(vec![], vec![0, 23]),"; crates/mu-config/tests/theme.rs:225 — "assert_eq!(theme.style(part), &style, "{}", part.name());" |  | 4 |
| The theme table sets each field of a style | MET | crates/mu-config/src/theme.rs:260 — ""underline-color","; crates/mu-config/src/theme.rs:499 — "("underline-color", color(self.underline_color)),"; crates/mu-config/tests/theme.rs:432 — "prop_assert_eq!(Theme::from_reply(&theme.to_reply()), Ok(theme));"; crates/mu-cli/tests/config_store.rs:1869 — ""theme.tab-focus.bold = false # clients/devices/laptop.toml","; crates/mu-cli/tests/client.rs:4191 — "look.fg == vt100::Color::Idx(2) && look.bold && look.underline" |  | 4 |
| The built-in styles of the arrange parts | MET | crates/mu-config/src/theme.rs:600 — "(Part::ArrangeBadge, marked(true)),"; crates/mu-tui/src/view.rs:971 — "style.patch(model.added(part)),"; crates/mu-config/tests/theme.rs:227 — "assert_eq!(theme.style(part).bg, None, "{}", part.name());"; crates/mu-cli/tests/client.rs:6468 — "(vec![], vec![0, 22]),"; crates/mu-tui/tests/arrange.rs:2282 — "&& point.fg == YELLOW,"; crates/mu-tui/tests/arrange.rs:1673 — "cell.modifier.contains(Modifier::BOLD) && reversed(cell) && cell.fg == YELLOW," |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The whole world tab row | crates/mu-tui/tests/app.rs: the_whole_world_tab_row | covered | pass | 4 |
| Two pane tab rows beside a rule | crates/mu-tui/tests/app.rs: two_pane_tab_rows_beside_a_rule | covered | pass | 4 |
| The column of the scroll bar | crates/mu-tui/tests/app.rs: the_column_of_the_scroll_bar | covered | pass | 4 |
| The sign before the tabs of a group | crates/mu-tui/tests/app.rs: the_sign_before_the_tabs_of_a_group | covered | pass | 4 |
| A layer sets one row | crates/mu-tui/tests/app.rs: a_layer_sets_one_row | covered | pass | 4 |
| A screen under the minimum has no band | crates/mu-tui/tests/app.rs: a_screen_under_the_minimum_has_no_band | covered | pass | 4 |
| The defaults of the tab rows | crates/mu-cli/tests/config_store.rs: the_defaults_of_the_tab_rows | covered | pass | 4 |
| A name with a background of its own | crates/mu-tui/tests/app.rs: a_name_with_a_background_of_its_own | covered | pass | 4 |
| A name with the background of the terminal | crates/mu-tui/tests/app.rs: a_name_with_the_background_of_the_terminal | covered | pass | 4 |
| A name takes off an attribute of its row | crates/mu-tui/tests/app.rs: a_name_takes_off_an_attribute_of_its_row | covered | pass | 4 |
| The mark of unseen lines on the band | crates/mu-tui/tests/app.rs: the_mark_of_unseen_lines_on_the_band | covered | pass | 4 |
| The name of the pane with the scroll keys | crates/mu-tui/tests/app.rs: the_name_of_the_pane_with_the_scroll_keys | covered | pass | 4 |
| A notice on the band of the statusline | crates/mu-tui/tests/app.rs: a_notice_on_the_band_of_the_statusline | covered | pass | 4 |
| A badge on the world tab row | crates/mu-tui/tests/arrange.rs: a_badge_on_the_world_tab_row | covered | pass | 4 |
| A touch point on the world tab row | crates/mu-tui/tests/arrange.rs: a_touch_point_on_the_world_tab_row | covered | pass | 4 |
| A badge in a pane tab row | crates/mu-tui/tests/arrange.rs: a_badge_in_a_pane_tab_row | covered | pass | 4 |
| Arrange mode on a tabs pane of many rows | crates/mu-tui/tests/arrange.rs: arrange_mode_on_a_tabs_pane_of_many_rows | covered | pass | 4 |
| One color under names of two colors | crates/mu-tui/tests/app.rs: one_color_under_names_of_two_colors | covered | pass | 4 |
| A color with no underline | crates/mu-tui/tests/app.rs: a_color_with_no_underline | covered | pass | 4 |
| An underline with no color | crates/mu-tui/tests/app.rs: an_underline_with_no_color | covered | pass | 4 |
| A name with the line in the color of its text | crates/mu-tui/tests/app.rs: a_name_with_the_line_in_the_color_of_its_text | covered | pass | 4 |
| An underline color without 24-bit color | crates/mu-tui/tests/app.rs: an_underline_color_without_24_bit_color | covered | pass | 4 |
| A bad underline color | crates/mu-cli/tests/config_store.rs: a_bad_underline_color | covered | pass | 4 |
| The tab in focus | crates/mu-cli/tests/client.rs: the_tab_in_focus | covered | pass | 4 |
| The rules and the statusline | crates/mu-cli/tests/client.rs: the_rules_and_the_statusline | covered | pass | 4 |
| A title row | crates/mu-cli/tests/client.rs: a_title_row | covered | pass | 4 |
| A game line keeps its colors | crates/mu-cli/tests/client.rs: a_game_line_keeps_its_colors | covered | pass | 4 |
| The defaults with their source | crates/mu-cli/tests/config_store.rs: the_defaults_with_their_source | covered | pass | 4 |
| No background | crates/mu-cli/tests/client.rs: no_background | covered | pass | 4 |
| A device changes one field | crates/mu-cli/tests/config_store.rs: a_device_changes_one_field | covered | pass | 4 |
| The client draws the merged style | crates/mu-cli/tests/client.rs: the_client_draws_the_merged_style | covered | pass | 4 |
| No background in arrange mode | crates/mu-cli/tests/client.rs: no_background_in_arrange_mode | covered | pass | 4 |
| A touch point | crates/mu-tui/tests/arrange.rs: a_touch_point | covered | pass | 4 |
| The large mark of the picked block | crates/mu-tui/tests/arrange.rs: the_large_mark_of_the_picked_block | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-config --locked && cargo nextest run -p mu-cli --test config_store --locked` (round 4)
- exit 0: `cargo nextest run -p mu-tui --locked` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked && cargo nextest run -p mu-cli --test client --locked` (round 4)
- exit 0: `mise run lint:changes` (round 4)
- exit 0: `mise run check && mise run docs:check` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_whole_world_tab_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_pane_tab_rows_beside_a_rule)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_column_of_the_scroll_bar)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_sign_before_the_tabs_of_a_group)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_layer_sets_one_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_under_the_minimum_has_no_band)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_defaults_of_the_tab_rows)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_name_with_a_background_of_its_own)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_name_with_the_background_of_the_terminal)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_name_takes_off_an_attribute_of_its_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_mark_of_unseen_lines_on_the_band)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_name_of_the_pane_with_the_scroll_keys)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_notice_on_the_band_of_the_statusline)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_badge_on_the_world_tab_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_touch_point_on_the_world_tab_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_badge_in_a_pane_tab_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=arrange_mode_on_a_tabs_pane_of_many_rows)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_color_under_names_of_two_colors)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_color_with_no_underline)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_underline_with_no_color)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_name_with_the_line_in_the_color_of_its_text)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_underline_color_without_24_bit_color)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_bad_underline_color)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_tab_in_focus)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_rules_and_the_statusline)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_title_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_game_line_keeps_its_colors)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_defaults_with_their_source)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_background)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_device_changes_one_field)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_client_draws_the_merged_style)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_background_in_arrange_mode)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_touch_point)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_large_mark_of_the_picked_block)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_whole_world_tab_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_pane_tab_rows_beside_a_rule)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_column_of_the_scroll_bar)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_sign_before_the_tabs_of_a_group)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_layer_sets_one_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_under_the_minimum_has_no_band)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_defaults_of_the_tab_rows)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_name_with_a_background_of_its_own)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_name_with_the_background_of_the_terminal)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_name_takes_off_an_attribute_of_its_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_mark_of_unseen_lines_on_the_band)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_name_of_the_pane_with_the_scroll_keys)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_notice_on_the_band_of_the_statusline)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_badge_on_the_world_tab_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_touch_point_on_the_world_tab_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_badge_in_a_pane_tab_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=arrange_mode_on_a_tabs_pane_of_many_rows)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_color_under_names_of_two_colors)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_color_with_no_underline)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_underline_with_no_color)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_name_with_the_line_in_the_color_of_its_text)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_underline_color_without_24_bit_color)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_bad_underline_color)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_tab_in_focus)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_rules_and_the_statusline)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_title_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_game_line_keeps_its_colors)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_defaults_with_their_source)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_background)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_device_changes_one_field)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_client_draws_the_merged_style)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_background_in_arrange_mode)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_touch_point)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_large_mark_of_the_picked_block)'` (round 4)

## Dropped

None.

## Lens notes

- verify: The sentence "only `modal-backdrop` adds to them" of the requirement "Each part of the chrome has a style" is in the main spec already, word for word. Another requirement of the same spec lets `arrange-content` and `arrange-drop` add to each cell that they cover, so the two texts do not agree in arrange mode. This change did not touch that behavior, so the grade does not count it.
- verify: The glossary entry "stack" got the new terms in its text, but not the two lines "Not" and "Do not say" that D7 gives to each changed entry. Task 4.3 does not list this entry, and the page says that only some entries have the lines.
- verify: The built-client tests wait on a screen that shows a synchronized update only as a whole, and the client gets its configuration before its first frame. So no wait of a changed test races the theme or half a frame.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The client sends the color to each terminal"],"with colons and in a sequence of its own"] | resolved | resolved in round 2 from fixed 6cf11fce319720c6eb1dc3b44e89726451feb9dd | 1 |  |  | D5 says the underline color goes out in a sequence of its own, but the backend writes it in one SGR group with the other changes of the cell, and Termina splits that group only past 10 parameters. So bold, underline and reverse can share its sequence, and with indexed colors the text and background colors can too. A terminal that drops a whole sequence with a colon form loses those as well, which the risk in design.md does not state. |
| R-2 | 1 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D3: Arrange mode keeps the row under its marks"],"If `row` holds a part, a mark or a touch point in `inner` takes the style of that part."] | resolved | resolved in round 2 from fixed 6cf11fce319720c6eb1dc3b44e89726451feb9dd | 1 |  |  | D3 picks the base style per pane, but a `tabs` or `statusline` pane beside another pane is taller than one row. Its center mark and its lower touch points then get the band background on cells that are in no band. |
| R-3 | 1 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D3: Arrange mode keeps the row under its marks"],"So no frame meets a band."] | resolved | resolved in round 2 from fixed 6cf11fce319720c6eb1dc3b44e89726451feb9dd | 1 |  |  | D3 says that no frame meets a band. A `tabs` or `statusline` pane has no title row, so its `inner` is the whole pane. With 3 rows and 5 columns or more it gets a frame, and the frame clears the band in the first row. |
| R-4 | 1 | 2 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"draws a plain chrome, with no underline color."] | resolved | resolved in round 2 from fixed 6cf11fce319720c6eb1dc3b44e89726451feb9dd | 1 |  |  | I2 says that a plain theme draws no underline color, but its test compares only the foreground, the background and the modifiers of a cell. A leaked underline color passes the test, and no task changes the comparison. |
| R-5 | 1 | 2 | should-fix | in-change | false-test | ["artifact",["specs/client-theme/spec.md","Scenario: An underline color without 24-bit color"],"its cells have the underline color of index 208"] | resolved | resolved in round 2 from fixed 6cf11fce319720c6eb1dc3b44e89726451feb9dd | 1 |  |  | The scenario "An underline color without 24-bit color" asks for the color of the cells of a drawn pane tab row. Task 1.2 tests only the functions `style` and `patch`, and task 2.1 leaves this scenario out of its list. |
| R-6 | 1 | 2 | should-fix | in-change | drift | ["path","crates/mu-tui/src/view.rs",271] | resolved | resolved in round 2 from fixed 6cf11fce319720c6eb1dc3b44e89726451feb9dd | 1 |  |  | D2 adds Model::added as the one helper but leaves out the same inline patch call in entry_styles (modal-match), so two forms of one rule stay. |
| R-7 | 1 | 2 | suggestion | in-change |  | ["artifact",["specs/client-theme/spec.md","Requirement: An underline can have a color of its own"],"The field `underline-color` of a part SHALL take the values of a color."] | resolved | resolved in round 2 from fixed 6cf11fce319720c6eb1dc3b44e89726451feb9dd | 1 |  | severity? should-fix 0.68 | No scenario and no item of Not covered says what `underline-color = "default"` on a name does over a row that sets a color. `patch` must keep it apart from a field that is not set, and task 1.2 does not name the value. |
| R-8 | 2 | 3 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/config_store.rs",1906] | resolved | resolved in round 3 from fixed 9c6e28361eb2b583559e7f748208055ad1c11025 | 2 |  | severity? should-fix 0.63 | The mu-cli test a_bad_underline_color still passes when the arm `underline-color` of Style::set is removed. The older check for an unknown field then refuses the same input with the same file and the same path, and the test compares only those two. |
| R-9 | 2 | 3 | blocker | in-change | false-test | ["path","crates/mu-config/tests/theme.rs",249] | resolved | resolved in round 3 from fixed 9c6e28361eb2b583559e7f748208055ad1c11025 | 2 |  | severity? should-fix 0.69 | The mu-config test a_bad_underline_color still passes when the arm `underline-color` of Style::set is removed. The older check for an unknown field gives the same path for this input, and bad_path drops the reason. |
| R-10 | 2 | 3 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-tui/src/modal.rs",481] | resolved | resolved in round 3 from fixed 9c6e28361eb2b583559e7f748208055ad1c11025 | 2 |  |  | With `underline-color` set on `modal-backdrop`, lay_backdrop now gives that color to the cells of a kitty picture. The kitty protocol reads the underline color of a placeholder as a placement id. The client sends no placement id, so the picture can go away while a modal is open. The client-overlay spec says that each cell outside the modal SHALL show what it shows with no modal. |
| R-11 | 2 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An underline can have a color of its own"] | resolved | resolved in round 3 from fixed 9c6e28361eb2b583559e7f748208055ad1c11025 | 2 |  |  | the requirement 'An underline can have a color of its own' is PARTIAL: The code does all that the requirement states. The scenario "A bad underline color" has no test that proves it: both tests with its name compare only the file and the path, and the refusal of an unknown field gives the same two. They pass with the arm `underline-color` of Style::set removed (ver-1, ver-2). An assertion on the reason `is no color` closes the gap. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261226-093408.686.yaml | bf83bf65f5bbe3b96ddb195b33e68d0f09978b92 | sha256:fdbf6b7f5fa922c49d581dbe1289e541dfb2dd3dee7f2ee926239536d8874aa8 |
| .changes/unreleased/Changed-20261226-093408.656.yaml | dd9280d527e758b74da9cdecc858c9342b4c99e8 | sha256:8c4a16f7df4e5a381e993b1035bf5ff0b8bb881cf96438d00c21fe981fa4189f |
| crates/mu-cli/tests/client.rs | cf7bc7ef3637ff4a13b5e36acf6c60e12ef42c21 | sha256:0a34e342f9fd4616cd5fcfaaa6b80365bda4e5bb6e929f8d1bbae98a1f770102 |
| crates/mu-cli/tests/config_store.rs | af19113c74ca132a600e5085979b102c9275073c | sha256:2c72ce5cef39d427ba45b49953f0de243d7d2be83cf2ac90100c33c14bbd8ecf |
| crates/mu-config/src/theme.rs | 4622094f3599d3997b44bacbb4c81032f9f99799 | sha256:9b8000488c0ebb8892d060189f5460991c6e6a83e028f87ef3036e7d62b423f8 |
| crates/mu-config/tests/theme.rs | d77f7b5c62dfa7051fd0928b35a4bb6ad61a3917 | sha256:15f3bc18639afe595d7fd45fa1403e766f5ea9acaf028dc480690b4fb563b06a |
| crates/mu-tui/src/arrange_view.rs | 0f0ff8c654350a5acae412433c881612cb649431 | sha256:b52bf331e59b3eafa2e7e78d89a00661703aedc4a582dd291f68cb042de0ea1b |
| crates/mu-tui/src/modal.rs | 48e4fb647fa295149ac32732b53ac5fe0575952a | sha256:58f5dc3463477ff9ebab1e995820f9a16e764a0b7f3b0738006a76cd7e7e6a6d |
| crates/mu-tui/src/model.rs | 8b83845fccf23e98e8dbf66091242315fdaac372 | sha256:7fb25c6faa95558ac03bfb1434bd2b02ea656053229f4e6e3efa43c4754f1b4b |
| crates/mu-tui/src/theme.rs | 260e9503d20befb8cfee96d7ffa32d49c9db19ff | sha256:b02da6e4e227a30c11691e3dc561595a7784584ccc9203e6680052216015ea1d |
| crates/mu-tui/src/view.rs | f3baacc5c493f34f2c7b3b0b724ae3246dc9240c | sha256:6ddb09a6a9bfb1f70799f044a619c0ac02f873ce1c3647fef5dfcca1d8e6625d |
| crates/mu-tui/tests/app.rs | 770bea6f965dcd2ef9da413a760c4ea2b835c026 | sha256:5e8e653b9866bfa747e33240ae8d40e589893653f45451b898514f20996a0b1b |
| crates/mu-tui/tests/arrange.rs | 573141a92d9abbd568f7a936837cad19b5cbeca2 | sha256:844102bc8bf03ccf62d324bb48df0919fa6f32c2c08f7462873b098c587a0eb3 |
| crates/mu-tui/tests/pane.rs | 3f6ed0082b34efd1841d3cf2c2cdf63822da9064 | sha256:3a8ea0f138225ff36c0b303143dfc161dfefbfb462a1046c9a3715d90d82b303 |
| crates/mu-tui/tests/pictures.rs | 5a1ad1abb7a84bcc4624c21454e78513005cd00c | sha256:6d711f78bd4da2d3c96c61ffec46d76ed3c67bfc13de407a52e38d4de684633d |
| docs/public/recordings/devices.mp4 | 3ef9ce9190c1fffaaedb0e238687616d92fad538 |  |
| docs/public/recordings/devices.png | 81c9e9393771d2de5327342024298f0342ad955d |  |
| docs/public/recordings/devices.webm | a0fd425ecb6569f7dcc5700fcdd9d7596d06d7e7 |  |
| docs/public/recordings/pairing.mp4 | b8e1ff97abbc0010ce92926d7a4e7dce9e86bee9 |  |
| docs/public/recordings/pairing.png | e633e23963f3fc85b7ad72bb4aa66a77d09aaa58 |  |
| docs/public/recordings/pairing.webm | 0821e13b7847acf6f77ed7cf5cd90a6508b2fec4 |  |
| docs/public/recordings/panes.mp4 | dec527b3d87a0e6a459dec78e6ed98f6dd8bea6d |  |
| docs/public/recordings/panes.png | a1ae8f6dd3d636cf8311c0f8a4a7b413d5f3f10c |  |
| docs/public/recordings/panes.webm | 70fb6c1a7355c6c7bcd76b7bba8f352e14faf1a1 |  |
| docs/public/recordings/stay-connected.mp4 | 675203319d71e13d0e2909dac841a0670af33755 |  |
| docs/public/recordings/stay-connected.png | 6479d8bbdad3c5fda1ce4855ef7f5b1879dec201 |  |
| docs/public/recordings/stay-connected.webm | 75797054b05853c1b43db4787f6f47cc6fac929e |  |
| docs/src/assets/pictures/arrange.png | a1ae8f6dd3d636cf8311c0f8a4a7b413d5f3f10c |  |
| docs/src/assets/pictures/arranged.png | 7c1fe5be8d84c1d5cb96c378b175b7cdef7c5f8a |  |
| docs/src/assets/pictures/back.png | 12722ba5de35b1094ae8d485312aaadd16160aad |  |
| docs/src/assets/pictures/devices.png | 81c9e9393771d2de5327342024298f0342ad955d |  |
| docs/src/assets/pictures/paired.png | 1490e599670c90e05d44d9035241673b2d5407c8 |  |
| docs/src/assets/pictures/pairing-code.png | e633e23963f3fc85b7ad72bb4aa66a77d09aaa58 |  |
| docs/src/assets/pictures/panes.png | 6479d8bbdad3c5fda1ce4855ef7f5b1879dec201 |  |
| docs/src/assets/pictures/quit-hint.png | 170b5d60b32df8ffe1a49103ace387cb0d73b597 |  |
| docs/src/assets/pictures/search.png | 191afb1ba1bdf908707ba1078c76c2158e750d34 |  |
| docs/src/content/docs/contributing/tui-style.md | 08fac895ec1a5ffc80e8f1a487373d2eaa06167a | sha256:f2dbfd075afa3009dad7431a8c0df90ff248d386c6a41b44551ecac326a3542a |
| docs/src/content/docs/decisions/client-chrome.md | a7f5a907d396dae87551e356f71d9457d87693a1 | sha256:bd9ac96280825c97f564027e3d2cc502bd34c1f13415f076bede8dcea0fde9f7 |
| docs/src/content/docs/glossary.md | d8d3872ab7670ecb03696aae622d399bf0976afc | sha256:b05903072e62941bc1cafcce887029b89e74c24e6e50d2a326c31a44c000c39e |
| docs/src/content/docs/guides/client.md | a57570ea71b69faacab62b5b70f46fd67ff5c3ff | sha256:15485a629c1131a93667907fe3c797c2a5d18278910349e3d0e2fa0a43f169c9 |
| openspec/changes/tab-row-bands/.openspec.yaml | aa93732a9e81751ccfb1d1f77d68bdcda373a308 |  |
| openspec/changes/tab-row-bands/clarify.md | 2066851c2cb45c4570792af8c28dda4daf014f57 |  |
| openspec/changes/tab-row-bands/design.md | 0320184e0e3b81307d32dd637360e49d7b73e79e |  |
| openspec/changes/tab-row-bands/explore.md | a75be6ef8aba9988d047a38869c8bcf85d8c2b91 |  |
| openspec/changes/tab-row-bands/proposal.md | 065acb996dbcd214f1bdcc7de4bf7eb222c62ab7 |  |
| openspec/changes/tab-row-bands/specs/client-theme/spec.md | 53aa9b7a29d1cf5273ba64da0746dd0071ccf613 |  |
| openspec/changes/tab-row-bands/tasks.md | sha256:6f75e46a0c13c3ba89cd1bf2c3485bbe4075513acddd9b9994454746fe610005 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-26)

Verdict approve-with-notes at head c69e8f26efc13d3cfd32ddf8074210b0a68f7eb5.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | should-fix | in-change | D5 says the underline color goes out in a sequence of its own, but the backend writes it in one SGR group with the other changes of the cell, and Termina splits that group only past 10 parameters. So bold, underline and reverse can share its sequence, and with indexed colors the text and background colors can too. A terminal that drops a whole sequence with a colon form loses those as well, which the risk in design.md does not state. | design.md > D5: The client sends the color to each terminal — "with colons and in a sequence of its own" | Correct D5: the color is one parameter, but it can share its sequence with other attributes and colors. Add to the first risk that a terminal which drops the whole sequence also loses those, and that a layer with underline-color = "default" on pane-tab-row avoids the form. |  |  | wrong-behaviour |
| R-2 | plan-edges | should-fix | in-change | D3 picks the base style per pane, but a `tabs` or `statusline` pane beside another pane is taller than one row. Its center mark and its lower touch points then get the band background on cells that are in no band. | design.md > D3: Arrange mode keeps the row under its marks — "If `row` holds a part, a mark or a touch point in `inner` takes the style of that part." | In D3, take the base from the row part only for a cell in the first row of the pane, and the empty style for each other cell. In task 3.1, add a test in `crates/mu-tui/tests/arrange.rs` with the lines `output`, `editor below main` and `tabs right of main`: the mark in the center of the tabs pane has no background color. |  |  | wrong-behaviour |
| R-3 | plan-edges | should-fix | in-change | D3 says that no frame meets a band. A `tabs` or `statusline` pane has no title row, so its `inner` is the whole pane. With 3 rows and 5 columns or more it gets a frame, and the frame clears the band in the first row. | design.md > D3: Arrange mode keeps the row under its marks — "So no frame meets a band." | Correct the statement in D3 and decide the case: draw the top line of the frame on the row part, or list the frame of a tall `tabs` or `statusline` pane under `## Not covered`. If the band stays, assert the background of the first row of that pane in the test of task 3.1 with `tabs right of main`. |  |  | wrong-behaviour |
| R-4 | plan-edges | should-fix | in-change | I2 says that a plain theme draws no underline color, but its test compares only the foreground, the background and the modifiers of a cell. A leaked underline color passes the test, and no task changes the comparison. | design.md > Invariants — "draws a plain chrome, with no underline color." | In task 2.2, let the check of `a_plain_theme_draws_plain_chrome` in `crates/mu-tui/tests/app.rs` compare `cell.underline_color` with `Color::Reset` too. |  |  | false-test |
| R-5 | plan-edges | should-fix | in-change | The scenario "An underline color without 24-bit color" asks for the color of the cells of a drawn pane tab row. Task 1.2 tests only the functions `style` and `patch`, and task 2.1 leaves this scenario out of its list. | specs/client-theme/spec.md > Scenario: An underline color without 24-bit color — "its cells have the underline color of index 208" | Add the scenario to the list of task 2.1: in `crates/mu-tui/tests/app.rs`, draw a pane tab row without 24-bit color and with `pane-tab-row.underline-color` of `#ff8700`, and assert `Color::Indexed(208)` as the underline color of each cell. |  |  | false-test |
| R-6 | plan-fit | should-fix | in-change | D2 adds Model::added as the one helper but leaves out the same inline patch call in entry_styles (modal-match), so two forms of one rule stay. | crates/mu-tui/src/view.rs:271 — "matched: crate::theme::patch(model.theme.style(Part::ModalMatch), truecolor)," | In D2 and task 2.1, have entry_styles use model.added(Part::ModalMatch) too. |  |  | drift |
| R-7 | plan-edges | suggestion | in-change | No scenario and no item of Not covered says what `underline-color = "default"` on a name does over a row that sets a color. `patch` must keep it apart from a field that is not set, and task 1.2 does not name the value. | specs/client-theme/spec.md > Requirement: An underline can have a color of its own — "The field `underline-color` of a part SHALL take the values of a color." | Add `default` to the values of task 1.2: `patch` sets the underline color to `Reset` for it and leaves it out for a field that is not set. A scenario beside "A name with the background of the terminal" can state the result. |  | severity? should-fix 0.68 |  |

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
