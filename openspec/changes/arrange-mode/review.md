---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-21T17:32:55+00:00
head: c3e48e2947195c0feb4699cac6f79a6e11acdf10
round: 4
next_id: 33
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
| R-17 | verify | blocker | in-change | In one_key_is_enough, the check that no warning names keys.arrange runs while arrange mode is on. The mode draws a frame over the outer cells of each pane, so a warning line in the output pane starts with a frame character or sits under the bottom rule. is_warning(row.trim_start()) then cannot match. The assertion passes even when the client warns about a good keymap, for example with the `if refused` guard removed so that the warning always shows. The scenario's THEN 'the screen shows no warning line that contains keys.arrange' is not tested for this input. | crates/mu-cli/tests/client.rs:6302 — "!warns_of_the_arrange_keys(&client.rows())," | In one_key_is_enough, assert !warns_of_the_arrange_keys(&client.rows()) right after with_layer returns, before start_arrange. The greeting already proves that configure ran, because mu-cli/src/client.rs:171 passes the fetched configuration into Setup and Model::new configures at once. Keep the mode check as it is. |  | severity? should-fix 0.74 | false-test |
| R-18 | verify | blocker | in-change | arrange-picked goes to the mark of the pane that holds the picked block, not to the mark of the picked block. Pick a block behind the front of a stack: its title-row mark gets no arrange-picked, and the large mark or badge of the unpicked front block gets it. | specs/client-theme/spec.md > Requirement: An arrange part adds to the style under it — "`arrange-badge` SHALL add to the part of the pane for a badge, `arrange-picked` for the mark of the picked block" | In draw_arrange, add arrange-picked to the pane mark only when pane.front is the picked block. Also add it to the title-row mark of the picked block. Add a test: the layout STACK, press b, and check that the B in the title row has the arrange-picked style and the large A does not. |  | severity? should-fix 0.60 | unmet-requirement |
| R-19 | verify | blocker | in-change | A drag that starts on a hit cell of a touch point moves no block. While a block is picked, a press on the stack point or an arrow of a pane, or on a cell beside one, sets no block drag, because the drag block is taken only for Hit::Pane. The release in another pane then falls to the catch-all arm, which ends the drag. Input: pick `a` in the layout `default`, press on the stack point of the output, drag onto the editor and release: the layout does not change. The requirement and D7 ('in another pane: the drop of a drag') both say that the block of the pressed pane moves. | crates/mu-tui/src/arrange.rs:683 — "Hit::Pane { pane } => overlay.pane(pane).and_then(\|pane\| pane.front.clone())," | In arrange_mouse, start the block drag for a press on Hit::Point too, using the front block of the point's pane. In arrange_release, send (Hit::Point, at) to arrange_drop when `at` is in another pane. Add a test that drags from the stack point of one pane to another pane and checks the new layout line. |  |  | unmet-requirement |
| R-20 | verify | blocker | in-change | no_neighbor_on_that_side passes with the reason removed. The pick stays after the refused move, so with no message the last row is the pick row ` C notices  h/j/k/l move ...`. Its label already contains `notices`, so the assertion holds without the reason that the requirement asks for. | crates/mu-tui/tests/arrange.rs:398 — "assert!(row.contains("notices"), "{row}");" | Assert that the last row is the reason alone: for example, that it does not start with ` C notices` and contains `no pane is right of notices`, or that its cells have the style of `notice-warning`. |  | severity? should-fix 0.64 | false-test |
| R-21 | verify | blocker | in-change | a_new_block_has_no_neighbor passes with the reason removed. The new block stays picked after `j`, so with no message the last row is ` F statusline  mark onto · esc drop`. Its label holds `statusline`, so the assertion does not depend on the reason. | crates/mu-tui/tests/arrange.rs:410 — "assert!(row.contains("statusline"), "{row}");" | Assert the reason itself: that the row contains `is a new block` and does not start with ` F statusline`, or that its cells have the style of `notice-warning`. |  |  | false-test |
| R-22 | verify | blocker | in-change | The test the_mouse_on_an_arrow asserts that the hovered ▼ at column 28, row 19 is reversed. That cell lies inside the landing area, the rows 15 to 19 and the columns 1 to 55. draw_arrange patches arrange-drop (reverse) over the whole landing after it draws the points. So the assertion still passes if the draw gives the lit point arrange-touch and not arrange-touch-active. No other test reads the style of a lit point outside a landing area. The part of the requirement that adds arrange-touch-active to the point under the mouse has no test that fails without it. | crates/mu-tui/tests/arrange.rs:2187 — "assert!(reversed(at(&buffer, 28, 19)) && !reversed(at(&buffer, 28, 4)));" | In the_mouse_on_an_arrow_of_the_picked_pane, also assert that the hovered ◀ at column 57, row 11 is bold and reversed. That cell is outside the landing area, which is the left third of main. Or assert in the_mouse_on_an_arrow that the cell of ▼ is bold, which arrange-drop does not add. |  |  | false-test |
| R-23 | verify | blocker | in-change | In a_pane_with_no_room_for_the_point, the pane side spans the columns 71 to 80, and the badge CTRL+B spans 72 to 79. So the cell of the stack point would be column 81, off the 80-column screen. If the inside check of points_of is removed, Buffer::set_stringn clips the write at the right edge, and find_in reads only the columns of side, so the test still passes. The property test a_click_on_each_shown_point_acts_on_it does not use this layout, and the_overlay_stays_inside_each_pane does not read the points. The scenario 'A pane with no room for the point' therefore has no test that fails without the behavior. The rule for a cell on the frame is untested too. | crates/mu-tui/tests/arrange.rs:2176 — "assert_eq!(find_in(&app, &buffer, "side", "◆"), None);" | In a_pane_with_no_room_for_the_point, assert on the Overlay that the pane of side has no point of the kind PointKind::Stack. Also add a case where the cell of the point falls on the frame, such as a side of 11 columns with CTRL+B, and assert that no cell of the screen holds ◆. |  |  | false-test |
| R-24 | verify | blocker | in-change | a_late_release_saves_nothing still passes with the end of the drag in Model::start_arrange (arrange.rs:555-560) removed. The forget_press in arrange_save drops the drag at Enter anyway, so the late drag and release outside the mode find no drag. The test never sends a mouse report while the mode is on, which is the case where a drag kept across the start would go on. | crates/mu-tui/tests/arrange.rs:2733 — "fn a_late_release_saves_nothing() {" | In a_late_release_saves_nothing (or a new test), send a Drag report to another column while the mode is on, after the start and before Enter, and assert that the divider stays in column 51. That report reaches Edits::drag_mut in arrange_mouse, so the test then fails if start_arrange keeps the drag. |  |  | false-test |
| R-25 | verify | blocker | in-change | the requirement 'An arrange keymap with no key to leave the mode is refused' is PARTIAL: The code holds for the whole requirement, but the scenario 'One key is enough' has no test that fails without its behaviour. Its only test, one_key_is_enough, checks for no warning line while arrange mode is on. There the frame covers the first column of each pane, so the check cannot fail (ver-1). The other four scenarios are covered. | review > requirement — "An arrange keymap with no key to leave the mode is refused" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-26 | verify | blocker | in-change | the requirement 'An arrange part adds to the style under it' is PARTIAL: The sentence says "arrange-picked for the mark of the picked block". Input: the layout with `output as notices with main`, arrange mode on, press b to pick notices, which sits behind main. The title-row mark B of notices gets no arrange-picked (view.rs:850), and the large mark A of main, which is not picked, gets it (view.rs:831, because the pane state is Picked for any block of the pane). The other parts of the sentence hold and their scenarios are tested. | review > requirement — "An arrange part adds to the style under it" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-27 | verify | blocker | in-change | the requirement 'Arrange mode moves a block with a drag' is PARTIAL: The sentence 'a drag that starts in a block, off a border that a drag can move, and ends on another block SHALL move the first block' fails for a press on a hit cell of a touch point: after a pick, a drag from the stack point of one pane to another pane moves nothing (ver-1). Both scenarios hold and are tested. | review > requirement — "Arrange mode moves a block with a drag" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-28 | verify | blocker | in-change | the requirement 'A movement key moves a picked block past its neighbor' is PARTIAL: The code holds. The scenario 'No neighbor on that side' has no test that fails without the reason: the label of the kept pick also contains `notices` (ver-2). | review > requirement — "A movement key moves a picked block past its neighbor" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-29 | verify | blocker | in-change | the requirement 'A new block needs a second block' is PARTIAL: The code holds. The scenario 'A new block has no neighbor' has no test that fails without the reason: the label of the new pick also contains `statusline` (ver-3). | review > requirement — "A new block needs a second block" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-30 | verify | blocker | in-change | the requirement 'A picked block shows a stack point on each other pane' is PARTIAL: The code holds the requirement. But the only test of the scenario 'A pane with no room for the point' still passes when the inside check of points_of is removed: the cell of the point is column 81, off the screen, and the buffer clips the write (ver-2). | review > requirement — "A picked block shows a stack point on each other pane" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-31 | verify | blocker | in-change | the requirement 'The touch point under the mouse lights' is PARTIAL: The code holds the requirement. But in 'The mouse on an arrow', the reversed ▼ lies inside the landing area, which arrange-drop also reverses. So no test fails if the lit point gets arrange-touch and not arrange-touch-active (ver-1). | review > requirement — "The touch point under the mouse lights" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-32 | verify | blocker | in-change | the requirement 'The start of arrange mode ends a drag of a border' is PARTIAL: The code holds, but the only test of the scenario "A late release saves nothing" passes with the end of the drag in start_arrange removed, because arrange_save drops the drag at Enter (ver-1). No test sends a mouse report while the mode is on after such a start, so the sentence "A later report of the mouse SHALL NOT go on with the drag." has no test that fails without it. | review > requirement — "The start of arrange mode ends a drag of a border" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 5154dc6f8fc13bec54a18f5e59eaa043073e6f69 | 190316b87bf55a558cfc57a6aa1091e5a47cd190af9fa841cdabb9486d144f1a | 0500a2e54622 | changes-requested | 16 | 0 | 0 | 0 |  |
| 2 | plan | check | 354cefc479a6d9db2463b5975e926a4e0cacaf89 | bc2377e733d025ec33b7a068159d86df162b874922bbec720c07badb0d5e229e | 97b943bad38b | approve | 0 | 0 | 0 | 0 |  |
| 3 | plan | check | 361c648f0d3ba0342f6ca5b5c9447454f0a013e5 | 1e53df461d683204df69e6e416620ace075dcdf1d5449183c5dc36ddab94ebad | 97b943bad38b | approve | 0 | 0 | 0 | 0 |  |
| 4 | implementation | pass | c3e48e2947195c0feb4699cac6f79a6e11acdf10 | ecf56371cb858892637ab045d2a4f270b622ef1bce78311fc23378cc49c6a846 | 34d5cc5c25ca | changes-requested | 16 | 0 | 0 | 16 |  |

## Judge

judge: 16 questions, 0.001 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| An arrange keymap with no key to leave the mode is refused | PARTIAL | crates/mu-tui/src/config.rs:21 — ".any(\|entry\| !keymap.keys_of(entry).is_empty() \|\| !keymap.wheel_of(entry).is_empty())"; crates/mu-tui/src/config.rs:78 — "self.keys.set_keymap(context, Keymap::arrange());"; crates/mu-tui/src/config.rs:102 — "self.say(Level::Warning, &no_leave_key(), true);"; crates/mu-cli/tests/client.rs:6256 — "warns_of_the_arrange_keys(&client.rows()),"; crates/mu-cli/tests/client.rs:6302 — "!warns_of_the_arrange_keys(&client.rows()),"; crates/mu-cli/tests/config_store.rs:471 — "assert!(!stderr.contains("clients/global.toml"), "{stderr}");" | The code holds for the whole requirement, but the scenario 'One key is enough' has no test that fails without its behaviour. Its only test, one_key_is_enough, checks for no warning line while arrange mode is on. There the frame covers the first column of each pane, so the check cannot fail (ver-1). The other four scenarios are covered. | 4 |
| Arrange mode has theme parts | MET | crates/mu-config/src/theme.rs:191 — "Self::ArrangePane1 => "arrange-pane-1","; crates/mu-tui/src/view.rs:828 — "let boxed = Boxed::bordered().border_type(border).border_style(style);"; crates/mu-tui/tests/arrange.rs:1621 — "let mut app = laptop_set(None, &[], &[("arrange-pane-1.fg", "\\"green\\"")]);"; crates/mu-tui/tests/arrange.rs:1318 — ".all(\|cell\| cell.fg == YELLOW && cell.modifier.contains(Modifier::ITALIC))," |  | 4 |
| An arrange part adds to the style under it | PARTIAL | crates/mu-tui/src/view.rs:839 — "Form::Badge => style.patch(added(Part::ArrangeBadge)).patch(picked),"; crates/mu-tui/src/view.rs:812 — "cell.set_style(content);"; crates/mu-tui/src/view.rs:902 — "let label = model.part(row.label_part).patch(added(Part::ArrangeBadge));"; crates/mu-tui/src/view.rs:904 — "let key = base.patch(added(Part::ArrangeKey));"; crates/mu-tui/tests/arrange.rs:1643 — "cell.modifier.contains(Modifier::UNDERLINED) && !reversed(cell) && cell.fg == BLUE,"; crates/mu-tui/tests/arrange.rs:1332 — "line.iter().all(\|cell\| dim(cell) && cell.fg == Color::Red)," | The sentence says "arrange-picked for the mark of the picked block". Input: the layout with `output as notices with main`, arrange mode on, press b to pick notices, which sits behind main. The title-row mark B of notices gets no arrange-picked (view.rs:850), and the large mark A of main, which is not picked, gets it (view.rs:831, because the pane state is Picked for any block of the pane). The other parts of the sentence hold and their scenarios are tested. | 4 |
| The built-in styles of the arrange parts | MET | crates/mu-config/src/theme.rs:551 — "(Part::ArrangePane1, style("#61afef", false, false)),"; crates/mu-config/src/theme.rs:573 — "(Part::ArrangeTouch, marked(false)),"; crates/mu-config/tests/theme.rs:202 — "assert_eq!(theme.style(part).bg, None, "{}", part.name());"; crates/mu-cli/tests/client.rs:6365 — "assert_eq!(colored, [], "{}", client.contents());"; crates/mu-tui/tests/arrange.rs:1657 — "cell.modifier.contains(Modifier::BOLD) && reversed(cell) && cell.fg == YELLOW," |  | 4 |
| Arrange mode marks each block | MET | crates/mu-tui/src/arrange_view.rs:822 — "let mark = front"; crates/mu-tui/src/arrange.rs:586 — "/// A key in arrange mode. The arrange keymap gives its entry, and no key reaches the editor."; crates/mu-tui/tests/arrange.rs:274 — "assert_eq!(badges, [" A ", " C ", " D "], "{:#?}", rows_of(&buffer));"; crates/mu-tui/tests/arrange.rs:288 — "assert_eq!(app.input(), "draft");" |  | 4 |
| Arrange mode moves a block with a drag | PARTIAL | crates/mu-tui/src/arrange.rs:683 — "Hit::Pane { pane } => overlay.pane(pane).and_then(\|pane\| pane.front.clone()),"; crates/mu-tui/src/arrange.rs:786 — "_ => mode.end_drag(),"; crates/mu-tui/tests/arrange.rs:587 — "assert_eq!(app.layout().lines()[2], "output as notices right of main");" | The sentence 'a drag that starts in a block, off a border that a drag can move, and ends on another block SHALL move the first block' fails for a press on a hit cell of a touch point: after a pick, a drag from the stack point of one pane to another pane moves nothing (ver-1). Both scenarios hold and are tested. | 4 |
| The default keys of arrange mode | MET | crates/mu-tui/src/keymap.rs:450 — "for (letter, _, entry) in MOVES {"; crates/mu-tui/src/keymap.rs:473 — "keymap.bind(Chord::ctrl('c'), EntryId::of("client-quit"));"; crates/mu-tui/tests/arrange.rs:338 — "usize::from(output) < tabs && tabs < usize::from(editor),"; crates/mu-tui/tests/arrange.rs:888 — "assert!(!effects.contains(&Effect::Quit), "{effects:?}");" |  | 4 |
| The marks and the last row show the keys of the arrange keymap | MET | crates/mu-tui/src/arrange.rs:164 — "pick_key(keymap, Slot::at(index)?).map(\|key\| key.to_uppercase())"; crates/mu-tui/src/arrange_view.rs:349 — "text: if name == "plus" { "+".to_owned() } else { name },"; crates/mu-tui/tests/arrange.rs:981 — "assert!(row.contains("s save") && !row.contains("enter"), "{row}");"; crates/mu-tui/tests/arrange.rs:1761 — "assert!(row.contains("+ add") && !row.contains("plus"), "{row}");" |  | 4 |
| The default marks skip the movement letters | MET | crates/mu-tui/src/keymap.rs:465 — "let marks = ('a'..='z').filter(\|letter\| MOVES.iter().all(\|(each, _, _)\| each != letter));"; crates/mu-tui/tests/keymap.rs:149 — "[["g"], ["i"], ["m"], ["z"]]"; crates/mu-tui/tests/arrange.rs:1891 — "assert!(row.starts_with(" I editor"), "{row}");"; crates/mu-tui/tests/arrange.rs:1866 — "assert!(row.starts_with(" ARRANGE"), "{row}");" |  | 4 |
| A wheel step names a mark or a part that has no key | MET | crates/mu-tui/src/arrange.rs:127 — "let step = keymap.wheel_of(entry).into_iter().next()?;"; crates/mu-tui/src/arrange_view.rs:359 — "(!keys.is_empty()).then(\|\| RowPart {"; crates/mu-tui/tests/arrange.rs:1574 — "assert!(rows[0].contains(" WHEEL-UP "), "{rows:#?}");"; crates/mu-tui/tests/arrange.rs:1769 — "assert!(row.contains("wheel-down save"), "{row}");" |  | 4 |
| The last row names a pick slot with no key | MET | crates/mu-tui/src/arrange_view.rs:442 — "unmarked.map(\|slot\| note(&slot.entry(), "no key")),"; crates/mu-tui/tests/arrange.rs:1781 — "assert!(row.contains("arrange-pick-2 no key"), "{row}");"; crates/mu-tui/tests/arrange.rs:1785 — "row.starts_with(" main ") && row.contains("esc drop")," |  | 4 |
| A movement key moves a picked block past its neighbor | PARTIAL | crates/mu-tui/src/arrange.rs:264 — ".max_by(\|(cells, pane), (other_cells, other)\| {"; crates/mu-tui/src/arrange.rs:427 — "self.message = Some(format!("no pane is {} {id}", side.words()));"; crates/mu-tui/tests/arrange.rs:377 — "assert!(lines.contains(&"tabs below main".to_owned()), "{lines:?}");"; crates/mu-tui/tests/arrange.rs:398 — "assert!(row.contains("notices"), "{row}");" | The code holds. The scenario 'No neighbor on that side' has no test that fails without the reason: the label of the kept pick also contains `notices` (ver-2). | 4 |
| A new block needs a second block | PARTIAL | crates/mu-tui/src/arrange.rs:422 — ""{} is a new block, so name a second block with its mark first","; crates/mu-tui/tests/arrange.rs:410 — "assert!(row.contains("statusline"), "{row}");" | The code holds. The scenario 'A new block has no neighbor' has no test that fails without the reason: the label of the new pick also contains `statusline` (ver-3). | 4 |
| Arrange mode frames each pane | MET | crates/mu-tui/src/arrange_view.rs:820 — "let framed = inner.height >= FRAME.0 && inner.width >= FRAME.1;"; crates/mu-tui/src/view.rs:828 — "let boxed = Boxed::bordered().border_type(border).border_style(style);"; crates/mu-tui/tests/arrange.rs:1180 — "assert_eq!(corners, ["┌", "┐", "└", "┘"], "{rows:#?}");"; crates/mu-tui/tests/arrange.rs:1216 — "assert_eq!(corners, ["╔", "╗", "┌"], "{rows:#?}");"; crates/mu-tui/tests/arrange.rs:1252 — "assert!(!rows.iter().any(\|row\| row.contains(CORNERS)), "{rows:#?}");" |  | 4 |
| Arrange mode dims the text of the panes | MET | crates/mu-tui/src/view.rs:809 — "if !pane.covers(x, y)"; crates/mu-tui/src/arrange_view.rs:162 — "\|\| self.points.iter().any(\|point\| point.cell == (x, y))"; crates/mu-tui/tests/arrange.rs:1303 — "assert!(corner.symbol() == "┌" && !dim(corner));"; crates/mu-tui/tests/arrange.rs:1306 — "assert!(!cells_of(&buffer, "aria.").into_iter().any(dim));" |  | 4 |
| The mark of a pane shows in its center | MET | crates/mu-tui/src/arrange_view.rs:765 — "&& inner.height >= LARGE_ROWS"; crates/mu-tui/src/arrange_view.rs:744 — "x: inner.x + inner.width.saturating_sub(width) / 2,"; crates/mu-tui/tests/arrange.rs:1343 — "assert_eq!(text_at(&buffer, 1, 39..=41), " A ");"; crates/mu-tui/tests/arrange.rs:1375 — "assert_large(&buffer, 9..=12, 37..=44);"; crates/mu-tui/tests/arrange.rs:1454 — "assert_eq!(area_of(&app, "side").2, 11);" |  | 4 |
| A stack shows the mark of each block in its title row | MET | crates/mu-tui/src/geometry.rs:129 — "if model.arranges() && pane.blocks.len() > 1 {"; crates/mu-tui/src/geometry.rs:111 — ".map_or(0, \|mark\| width(mark).saturating_add(gap));"; crates/mu-tui/tests/arrange.rs:1533 — "title.contains("A [main]") && title.contains("B notices"),"; crates/mu-tui/tests/arrange.rs:1563 — "title.contains("F2 [main]") && title.contains("CTRL+A notices")," |  | 4 |
| Each pane of arrange mode has a color | MET | crates/mu-tui/src/arrange_view.rs:722 — "let turn = at % count;"; crates/mu-tui/src/arrange_view.rs:730 — ".map(\|step\| (turn + step) % count)"; crates/mu-tui/tests/arrange.rs:1590 — "assert_eq!(colors, [BLUE, YELLOW, PURPLE, GREEN, CYAN]);"; crates/mu-tui/tests/arrange.rs:1607 — "assert_eq!(badge(&app, &buffer, "editor", "G").fg, YELLOW);"; crates/mu-tui/tests/arrange.rs:1615 — "assert_eq!(badge(&app, &buffer, "editor", "G").fg, BLUE);" |  | 4 |
| A click in arrange mode picks a block | MET | crates/mu-tui/src/arrange.rs:778 — "let ends = mode.picks_one_of(&view.blocks);"; crates/mu-tui/src/arrange.rs:765 — "if let Some(id) = block {"; crates/mu-tui/src/arrange.rs:455 — "self.picked = (!ends).then_some(Pick::Shown(id));"; crates/mu-tui/tests/arrange.rs:2234 — "assert_eq!(at(&buffer, 57, 4).symbol(), "┏");"; crates/mu-tui/tests/arrange.rs:2252 — "assert!(last_row(&mut app).starts_with(" B main "));"; crates/mu-tui/tests/arrange.rs:2263 — "assert!(last_row(&mut app).starts_with(" B notices"));" |  | 4 |
| A picked block shows arrows on each pane | MET | crates/mu-tui/src/arrange_view.rs:605 — "x + inner.width.saturating_sub(1) / 2,"; crates/mu-tui/src/arrange_view.rs:614 — "} else if inner.width >= ARROWS_COLUMNS && inner.height > 0 {"; crates/mu-tui/src/arrange_view.rs:663 — "let other = neighbor(scene.solved, order, pane, side)?;"; crates/mu-tui/tests/arrange.rs:2119 — "symbols(&buffer, [(28, 4), (28, 19), (1, 11), (55, 11)]),"; crates/mu-tui/tests/arrange.rs:2132 — "symbols(&buffer, [(2, 1), (5, 1), (76, 1), (79, 1)]),"; crates/mu-tui/tests/arrange.rs:2145 — "symbols(&buffer, [(57, 11), (68, 4), (68, 19), (80, 11)])," |  | 4 |
| A picked block shows a stack point on each other pane | PARTIAL | crates/mu-tui/src/arrange_view.rs:683 — "mark.area.x + mark.area.width + 1,"; crates/mu-tui/src/arrange_view.rs:693 — "if inside.holds(cell.0, cell.1) && points.iter().all(\|point\| point.cell != cell) {"; crates/mu-tui/tests/arrange.rs:2157 — "assert_eq!(symbols(&buffer, [(33, 13), (43, 1)]), ["◆", "◆"]);"; crates/mu-tui/tests/arrange.rs:2176 — "assert_eq!(find_in(&app, &buffer, "side", "◆"), None);" | The code holds the requirement. But the only test of the scenario 'A pane with no room for the point' still passes when the inside check of points_of is removed: the cell of the point is column 81, off the screen, and the buffer clips the write (ver-2). | 4 |
| A click on a touch point moves the picked block | MET | crates/mu-tui/src/arrange.rs:753 — ") if pane == at && kind == at_kind => {"; crates/mu-tui/src/arrange_view.rs:639 — "inner.holds(*at, row) && near == 1"; crates/mu-tui/tests/arrange.rs:2273 — "lines.iter().any(\|line\| line == "tabs below main"),"; crates/mu-tui/tests/arrange.rs:2303 — ".any(\|line\| line == "output as notices with main"),"; crates/mu-tui/tests/arrange.rs:2352 — "assert_eq!(app.layout().lines(), NARROW_SIDE);"; crates/mu-tui/tests/arrange.rs:2364 — "assert!(row.contains("editor") && !row.contains("ARRANGE"), "{row}");" |  | 4 |
| The touch point under the mouse lights | PARTIAL | crates/mu-tui/src/view.rs:857 — "let part = if point.lit {"; crates/mu-tui/src/arrange_view.rs:902 — "points.find(\|point\| point.lit).map(\|point\| point.landing)"; crates/mu-tui/tests/arrange.rs:2187 — "assert!(reversed(at(&buffer, 28, 19)) && !reversed(at(&buffer, 28, 4)));"; crates/mu-tui/tests/arrange.rs:2209 — "assert!(reversed(at(&buffer, 10, 10)) && !reversed(at(&buffer, 30, 10)));" | The code holds the requirement. But in 'The mouse on an arrow', the reversed ▼ lies inside the landing area, which arrange-drop also reverses. So no test fails if the lit point gets arrange-touch and not arrange-touch-active (ver-1). | 4 |
| A border moves in arrange mode | MET | crates/mu-tui/src/arrange.rs:692 — "self.edits.start_drag(layout, border, column, row);"; crates/mu-tui/src/arrange.rs:743 — "return mode.resized(from, layout, refused);"; crates/mu-tui/src/arrange.rs:650 — "self.edits.forget_press();"; crates/mu-tui/src/view.rs:92 — "let (column, row) = model.edits.hover()?;"; crates/mu-tui/tests/arrange.rs:2643 — "assert_eq!(key(&mut app, KeyCode::Escape, Modifiers::NONE), []);"; crates/mu-tui/tests/arrange.rs:2672 — "assert_eq!(divider(&app), 39);"; crates/mu-tui/tests/arrange.rs:2686 — "assert_eq!(divider(&app), 55);" |  | 4 |
| The start of arrange mode ends a drag of a border | PARTIAL | crates/mu-tui/src/arrange.rs:555 — "if let Some(Release::Moved(refused)) = self.edits.release(&self.seen.layout.layout) {"; crates/mu-tui/src/arrange.rs:556 — "self.end_edit(true);"; crates/mu-tui/tests/arrange.rs:2710 — "assert!(size.is_some_and(\|size\| size > 30), "{plan:?}");"; crates/mu-tui/tests/arrange.rs:2755 — "assert_eq!(divider(&app), 50);" | The code holds, but the only test of the scenario "A late release saves nothing" passes with the end of the drag in start_arrange removed, because arrange_save drops the drag at Enter (ver-1). No test sends a mouse report while the mode is on after such a start, so the sentence "A later report of the mouse SHALL NOT go on with the drag." has no test that fails without it. | 4 |
| The last row of arrange mode names the state and its keys | MET | crates/mu-tui/src/arrange_view.rs:450 — "return ("ARRANGE".to_owned(), parts);"; crates/mu-tui/src/arrange_view.rs:464 — "let label = format!("{picked} → {}", named(mark(second), second.as_str()));"; crates/mu-tui/tests/arrange.rs:1732 — "" C notices  h/j/k/l move · mark onto · </> size · - hide · esc drop""; crates/mu-tui/tests/arrange.rs:1743 — "" D editor → B main  h/j/k/l side · = stack · esc drop"" |  | 4 |
| The last row shows the undo, the list of blocks and a refused change | MET | crates/mu-tui/src/arrange_view.rs:444 — "mode.undoes()"; crates/mu-tui/src/arrange_view.rs:432 — "return ("ADD".to_owned(), parts);"; crates/mu-tui/src/view.rs:900 — "spans.push(Span::styled(row.text(), model.part(Part::NoticeWarning)));"; crates/mu-tui/src/arrange.rs:697 — "mode.forget_message();"; crates/mu-tui/tests/arrange.rs:1797 — "" ARRANGE  mark pick · + add · ctrl+z undo · enter save · esc cancel""; crates/mu-tui/tests/arrange.rs:1846 — "assert_eq!(cell.fg, YELLOW, "{cell:?}");" |  | 4 |
| The last row of arrange mode fits the screen | MET | crates/mu-tui/src/arrange_view.rs:509 — "let Some(last) = parts.iter().rposition(\|part\| !part.keep) else {"; crates/mu-tui/src/arrange_view.rs:447 — "part_of(keymap, &[("arrange-save", ArrangeAct::Save)], "save", true),"; crates/mu-tui/tests/arrange.rs:1971 — "assert_eq!(last_row_at(&mut app, 53), NO_PICK);"; crates/mu-tui/tests/arrange.rs:1980 — "" ARRANGE  mark pick · enter save · esc cancel""; crates/mu-tui/tests/arrange.rs:1989 — "assert_eq!(last_row_at(&mut app, 60), NO_PICK);" |  | 4 |
| A click on the last row runs its entry | MET | crates/mu-tui/src/arrange_view.rs:322 — "part.act.or_else(\|\| {"; crates/mu-tui/src/arrange.rs:758 — "(Hit::Row(Some(act)), Hit::Row(Some(at))) if act == at => self.arrange_act(act),"; crates/mu-tui/tests/arrange.rs:2513 — "assert_eq!(click_row(&mut app, "<"), []);"; crates/mu-tui/tests/arrange.rs:2531 — "assert_eq!(app.layout().lines(), DEFAULT[..4]);"; crates/mu-tui/tests/arrange.rs:2469 — "matches!(effects.as_slice(), [Effect::SaveLayout { .. }])," |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| No key leaves the mode | crates/mu-cli/tests/client.rs: no_key_leaves_the_mode | covered | pass | 4 |
| One key is enough | crates/mu-cli/tests/client.rs: one_key_is_enough | partial | pass | 4 |
| A wheel step is enough | crates/mu-cli/tests/client.rs: a_wheel_step_is_enough | covered | pass | 4 |
| The layer stays good | crates/mu-cli/tests/config_store.rs: the_layer_stays_good | covered | pass | 4 |
| A new configuration with a good keymap | crates/mu-cli/tests/client.rs: a_new_configuration_with_a_good_keymap | covered | pass | 4 |
| A layer sets the part of a pane | crates/mu-tui/tests/arrange.rs: a_layer_sets_the_part_of_a_pane | covered | pass | 4 |
| A layer changes one field of a part | crates/mu-tui/tests/arrange.rs: a_layer_changes_one_field_of_a_part | covered | pass | 4 |
| A layer changes the badge | crates/mu-tui/tests/arrange.rs: a_layer_changes_the_badge | covered | pass | 4 |
| A key name of the last row | crates/mu-tui/tests/arrange.rs: a_key_name_of_the_last_row | covered | pass | 4 |
| The label of the last row | crates/mu-tui/tests/arrange.rs: the_label_of_the_last_row | covered | pass | 4 |
| The text of a game keeps its color | crates/mu-tui/tests/arrange.rs: the_text_of_a_game_keeps_its_color | covered | pass | 4 |
| No background in arrange mode | crates/mu-cli/tests/client.rs: no_background_in_arrange_mode | covered | pass | 4 |
| A touch point | crates/mu-tui/tests/arrange.rs: a_touch_point | covered | pass | 4 |
| The large mark of the picked block | crates/mu-tui/tests/arrange.rs: the_large_mark_of_the_picked_block | covered | pass | 4 |
| The letters | crates/mu-tui/tests/arrange.rs: the_letters; crates/mu-tui/tests/arrange.rs: the_look_of_arrange_mode | covered | pass | 4 |
| Typing in arrange mode | crates/mu-tui/tests/arrange.rs: typing_in_arrange_mode | covered | pass | 4 |
| A drag to the right edge | crates/mu-tui/tests/arrange.rs: a_drag_to_the_right_edge | covered | pass | 4 |
| The part where the block lands | crates/mu-tui/tests/arrange.rs: the_part_where_the_block_lands | covered | pass | 4 |
| Ctrl+C quits in arrange mode | crates/mu-tui/tests/arrange.rs: ctrl_c_quits_in_arrange_mode | covered | pass | 4 |
| Ctrl+D quits in arrange mode | crates/mu-tui/tests/arrange.rs: ctrl_d_quits_in_arrange_mode | covered | pass | 4 |
| Another key cancels a quit in arrange mode | crates/mu-tui/tests/arrange.rs: another_key_cancels_a_quit_in_arrange_mode | covered | pass | 4 |
| The wheel does nothing in arrange mode | crates/mu-tui/tests/arrange.rs: the_wheel_does_nothing_in_arrange_mode | covered | pass | 4 |
| The key j places below | crates/mu-tui/tests/arrange.rs: the_key_j_places_below | covered | pass | 4 |
| An arrow key still moves | crates/mu-tui/tests/arrange.rs: an_arrow_key_still_moves | covered | pass | 4 |
| A rebound pick key moves the mark | crates/mu-tui/tests/arrange.rs: a_rebound_pick_key_moves_the_mark | covered | pass | 4 |
| The last row follows a rebind | crates/mu-tui/tests/arrange.rs: the_last_row_follows_a_rebind | covered | pass | 4 |
| The plus key | crates/mu-tui/tests/arrange.rs: the_plus_key | covered | pass | 4 |
| A movement letter is no mark | crates/mu-tui/tests/arrange.rs: a_movement_letter_is_no_mark | covered | pass | 4 |
| The mark of the eighth block | crates/mu-tui/tests/arrange.rs: the_mark_of_the_eighth_block | covered | pass | 4 |
| A pick slot bound to a wheel step | crates/mu-tui/tests/arrange.rs: a_pick_slot_bound_to_a_wheel_step | covered | pass | 4 |
| A part bound to a wheel step | crates/mu-tui/tests/arrange.rs: a_part_bound_to_a_wheel_step | covered | pass | 4 |
| A slot with no key | crates/mu-tui/tests/arrange.rs: a_slot_with_no_key | covered | pass | 4 |
| Past the neighbor on the left | crates/mu-tui/tests/arrange.rs: past_the_neighbor_on_the_left | covered | pass | 4 |
| The neighbor with the longer edge | crates/mu-tui/tests/arrange.rs: the_neighbor_with_the_longer_edge | covered | pass | 4 |
| Two neighbors with the same edge | crates/mu-tui/tests/arrange.rs: two_neighbors_with_the_same_edge | covered | pass | 4 |
| No neighbor on that side | crates/mu-tui/tests/arrange.rs: no_neighbor_on_that_side | partial | pass | 4 |
| A new block has no neighbor | crates/mu-tui/tests/arrange.rs: a_new_block_has_no_neighbor | partial | pass | 4 |
| The frame of the output | crates/mu-tui/tests/arrange.rs: the_frame_of_the_output | covered | pass | 4 |
| The frame of the picked pane | crates/mu-tui/tests/arrange.rs: the_frame_of_the_picked_pane | covered | pass | 4 |
| The frame of the second block | crates/mu-tui/tests/arrange.rs: the_frame_of_the_second_block | covered | pass | 4 |
| The frame below a title row | crates/mu-tui/tests/arrange.rs: the_frame_below_a_title_row | covered | pass | 4 |
| A pane of three rows has a frame | crates/mu-tui/tests/arrange.rs: a_pane_of_three_rows_has_a_frame | covered | pass | 4 |
| A pane of two rows has no frame | crates/mu-tui/tests/arrange.rs: a_pane_of_two_rows_has_no_frame | covered | pass | 4 |
| The frame goes away | crates/mu-tui/tests/arrange.rs: the_frame_goes_away | covered | pass | 4 |
| A line of a world | crates/mu-tui/tests/arrange.rs: a_line_of_a_world | covered | pass | 4 |
| A badge in a pane of one row | crates/mu-tui/tests/arrange.rs: a_badge_in_a_pane_of_one_row | covered | pass | 4 |
| A large mark | crates/mu-tui/tests/arrange.rs: a_large_mark | covered | pass | 4 |
| A large mark in six rows | crates/mu-tui/tests/arrange.rs: a_large_mark_in_six_rows | covered | pass | 4 |
| A badge one row short | crates/mu-tui/tests/arrange.rs: a_badge_one_row_short | covered | pass | 4 |
| A large mark in twelve columns | crates/mu-tui/tests/arrange.rs: a_large_mark_in_twelve_columns | covered | pass | 4 |
| A badge one column short | crates/mu-tui/tests/arrange.rs: a_badge_one_column_short | covered | pass | 4 |
| A badge in a small frame | crates/mu-tui/tests/arrange.rs: a_badge_in_a_small_frame | covered | pass | 4 |
| A mark of two characters | crates/mu-tui/tests/arrange.rs: a_mark_of_two_characters | covered | pass | 4 |
| A mark that is not ASCII | crates/mu-tui/tests/arrange.rs: a_mark_that_is_not_ascii | covered | pass | 4 |
| The badge of the picked block | crates/mu-tui/tests/arrange.rs: the_badge_of_the_picked_block | covered | pass | 4 |
| Two blocks of a stack | crates/mu-tui/tests/arrange.rs: two_blocks_of_a_stack; the_look_of_a_stack_in_arrange_mode | covered | pass | 4 |
| Marks of more than one character | crates/mu-tui/tests/arrange.rs: marks_of_more_than_one_character | covered | pass | 4 |
| Five panes | crates/mu-tui/tests/arrange.rs: five_panes | covered | pass | 4 |
| The seventh pane touches the first | crates/mu-tui/tests/arrange.rs: the_seventh_pane_touches_the_first | covered | pass | 4 |
| The seventh pane touches each color | crates/mu-tui/tests/arrange.rs: the_seventh_pane_touches_each_color | covered | pass | 4 |
| A click picks | crates/mu-tui/tests/arrange.rs: a_click_picks | covered | pass | 4 |
| A click on the picked pane | crates/mu-tui/tests/arrange.rs: a_click_on_the_picked_pane | covered | pass | 4 |
| A click on another pane | crates/mu-tui/tests/arrange.rs: a_click_on_another_pane | covered | pass | 4 |
| A click on a name of a stack | crates/mu-tui/tests/arrange.rs: a_click_on_a_name_of_a_stack | covered | pass | 4 |
| A click on a name below a rule | crates/mu-tui/tests/arrange.rs: a_click_on_a_name_below_a_rule | covered | pass | 4 |
| No arrow before a pick | crates/mu-tui/tests/arrange.rs: no_arrow_before_a_pick | covered | pass | 4 |
| The arrows of a pane with a frame | crates/mu-tui/tests/arrange.rs: the_arrows_of_a_pane_with_a_frame | covered | pass | 4 |
| The arrows of a pane of one row | crates/mu-tui/tests/arrange.rs: the_arrows_of_a_pane_of_one_row | covered | pass | 4 |
| The arrows of the picked pane | crates/mu-tui/tests/arrange.rs: the_arrows_of_the_picked_pane | covered | pass | 4 |
| The stack points | crates/mu-tui/tests/arrange.rs: the_stack_points | covered | pass | 4 |
| A pane with no room for the point | crates/mu-tui/tests/arrange.rs: a_pane_with_no_room_for_the_point | partial | pass | 4 |
| An arrow of another pane | crates/mu-tui/tests/arrange.rs: an_arrow_of_another_pane | covered | pass | 4 |
| A click on an arrow of the picked pane | crates/mu-tui/tests/arrange.rs: a_click_on_an_arrow_of_the_picked_pane | covered | pass | 4 |
| A stack point | crates/mu-tui/tests/arrange.rs: a_stack_point | covered | pass | 4 |
| The cell beside a point | crates/mu-tui/tests/arrange.rs: the_cell_beside_a_point | covered | pass | 4 |
| A cell beside two points | crates/mu-tui/tests/arrange.rs: a_cell_beside_two_points | covered | pass | 4 |
| A stack point that the rules refuse | crates/mu-tui/tests/arrange.rs: a_stack_point_that_the_rules_refuse | covered | pass | 4 |
| The mouse on an arrow | crates/mu-tui/tests/arrange.rs: the_mouse_on_an_arrow | partial | pass | 4 |
| The mouse moves away | crates/mu-tui/tests/arrange.rs: the_mouse_moves_away | covered | pass | 4 |
| The mouse on an arrow of the picked pane | crates/mu-tui/tests/arrange.rs: the_mouse_on_an_arrow_of_the_picked_pane | covered | pass | 4 |
| A drag of a divider in the mode | crates/mu-tui/tests/arrange.rs: a_drag_of_a_divider_in_the_mode | covered | pass | 4 |
| Enter saves the new size | crates/mu-tui/tests/arrange.rs: enter_saves_the_new_size | covered | pass | 4 |
| Undo takes the drag back | crates/mu-tui/tests/arrange.rs: undo_takes_the_drag_back | covered | pass | 4 |
| Esc restores the size | crates/mu-tui/tests/arrange.rs: esc_restores_the_size | covered | pass | 4 |
| The rule under the mouse in the mode | crates/mu-tui/tests/arrange.rs: the_rule_under_the_mouse_in_the_mode | covered | pass | 4 |
| Enter during a drag | crates/mu-tui/tests/arrange.rs: enter_during_a_drag | covered | pass | 4 |
| Esc during a drag | crates/mu-tui/tests/arrange.rs: esc_during_a_drag | covered | pass | 4 |
| The mode starts during a drag | crates/mu-tui/tests/arrange.rs: the_mode_starts_during_a_drag | covered | pass | 4 |
| The old layout does not come back | crates/mu-tui/tests/arrange.rs: the_old_layout_does_not_come_back | covered | pass | 4 |
| A late release saves nothing | crates/mu-tui/tests/arrange.rs: a_late_release_saves_nothing | partial | pass | 4 |
| Esc after such a start | crates/mu-tui/tests/arrange.rs: esc_after_such_a_start | covered | pass | 4 |
| The row with no pick | crates/mu-tui/tests/arrange.rs: the_row_with_no_pick | covered | pass | 4 |
| The row of a pick | crates/mu-tui/tests/arrange.rs: the_row_of_a_pick | covered | pass | 4 |
| The row of a second block | crates/mu-tui/tests/arrange.rs: the_row_of_a_second_block | covered | pass | 4 |
| A removed movement letter | crates/mu-tui/tests/arrange.rs: a_removed_movement_letter | covered | pass | 4 |
| The undo part | crates/mu-tui/tests/arrange.rs: the_undo_part | covered | pass | 4 |
| The list of blocks | crates/mu-tui/tests/arrange.rs: the_list_of_blocks | covered | pass | 4 |
| A new block | crates/mu-tui/tests/arrange.rs: a_new_block | covered | pass | 4 |
| A block of the list with no key | crates/mu-tui/tests/arrange.rs: a_block_of_the_list_with_no_key | covered | pass | 4 |
| The reason of a refused change | crates/mu-tui/tests/arrange.rs: the_reason_of_a_refused_change | covered | pass | 4 |
| A narrow screen with no pick | crates/mu-tui/tests/arrange.rs: a_narrow_screen_with_no_pick | covered | pass | 4 |
| A narrow screen with a pick | crates/mu-tui/tests/arrange.rs: a_narrow_screen_with_a_pick | covered | pass | 4 |
| The row at its own width | crates/mu-tui/tests/arrange.rs: the_row_at_its_own_width | covered | pass | 4 |
| One column under the width of the row | crates/mu-tui/tests/arrange.rs: one_column_under_the_width_of_the_row | covered | pass | 4 |
| The undo part goes first | crates/mu-tui/tests/arrange.rs: the_undo_part_goes_first | covered | pass | 4 |
| A click on save | crates/mu-tui/tests/arrange.rs: a_click_on_save | covered | pass | 4 |
| A click on cancel | crates/mu-tui/tests/arrange.rs: a_click_on_cancel | covered | pass | 4 |
| A click on undo | crates/mu-tui/tests/arrange.rs: a_click_on_undo | covered | pass | 4 |
| Add with the mouse alone | crates/mu-tui/tests/arrange.rs: add_with_the_mouse_alone | covered | pass | 4 |
| A click on one key of a part | crates/mu-tui/tests/arrange.rs: a_click_on_one_key_of_a_part | covered | pass | 4 |
| A click on a word with no entry | crates/mu-tui/tests/arrange.rs: a_click_on_a_word_with_no_entry | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate arrange-mode --strict` (round 4)
- exit 0: `cargo nextest run -p mu-config --test theme --locked` (round 4)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'binary(keymap) + test(a_slot_is_in_its_range)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'binary(keymap) + binary(arrange) + binary(app)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked` (round 4)
- exit 0: `mise run deny && cargo nextest run -p mu-cli --test workspace_boundary --locked` (round 4)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'binary(arrange) + test(the_next_color_wraps_to_the_first)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(the_look_of)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(leaves_the_mode) + test(one_key_is_enough) + test(a_wheel_step_is_enough) + test(a_new_configuration_with_a_good_keymap) + test(no_background_in_arrange_mode) + test(the_layer_stays_good)'` (round 4)
- exit 0: `mise run lint:changes` (round 4)
- exit 0: `mise run check` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_new_configuration_with_a_good_keymap)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_wheel_step_is_enough)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_background_in_arrange_mode)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_key_leaves_the_mode)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=one_key_is_enough)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_layer_stays_good)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_badge_in_a_pane_of_one_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_badge_in_a_small_frame)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_badge_one_column_short)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_badge_one_row_short)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_block_of_the_list_with_no_key)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_cell_beside_two_points)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_on_a_name_below_a_rule)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_on_a_name_of_a_stack)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_on_a_word_with_no_entry)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_on_an_arrow_of_the_picked_pane)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_on_another_pane)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_on_cancel)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_on_one_key_of_a_part)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_on_save)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_on_the_picked_pane)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_on_undo)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_picks)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_drag_of_a_divider_in_the_mode)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_drag_to_the_right_edge)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_key_name_of_the_last_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_large_mark)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_large_mark_in_six_rows)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_large_mark_in_twelve_columns)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_late_release_saves_nothing)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_layer_changes_one_field_of_a_part)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_layer_changes_the_badge)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_layer_sets_the_part_of_a_pane)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_line_of_a_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_mark_of_two_characters)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_mark_that_is_not_ascii)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_movement_letter_is_no_mark)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_narrow_screen_with_a_pick)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_narrow_screen_with_no_pick)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_new_block)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_new_block_has_no_neighbor)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_pane_of_three_rows_has_a_frame)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_pane_of_two_rows_has_no_frame)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_pane_with_no_room_for_the_point)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_part_bound_to_a_wheel_step)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_pick_slot_bound_to_a_wheel_step)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_rebound_pick_key_moves_the_mark)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_removed_movement_letter)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_slot_with_no_key)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_stack_point)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_stack_point_that_the_rules_refuse)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_touch_point)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=add_with_the_mouse_alone)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_arrow_key_still_moves)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_arrow_of_another_pane)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=another_key_cancels_a_quit_in_arrange_mode)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=ctrl_c_quits_in_arrange_mode)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=ctrl_d_quits_in_arrange_mode)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=enter_during_a_drag)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=enter_saves_the_new_size)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=esc_after_such_a_start)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=esc_during_a_drag)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=esc_restores_the_size)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=five_panes)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=marks_of_more_than_one_character)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=no_arrow_before_a_pick)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=no_neighbor_on_that_side)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=one_column_under_the_width_of_the_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=past_the_neighbor_on_the_left)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_arrows_of_a_pane_of_one_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_arrows_of_a_pane_with_a_frame)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_arrows_of_the_picked_pane)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_badge_of_the_picked_block)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_cell_beside_a_point)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_frame_below_a_title_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_frame_goes_away)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_frame_of_the_output)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_frame_of_the_picked_pane)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_frame_of_the_second_block)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_key_j_places_below)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_label_of_the_last_row)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_large_mark_of_the_picked_block)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_last_row_follows_a_rebind)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_letters)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_list_of_blocks)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_look_of_a_stack_in_arrange_mode)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_look_of_arrange_mode)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_mark_of_the_eighth_block)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_mode_starts_during_a_drag)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_mouse_moves_away)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_mouse_on_an_arrow)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_mouse_on_an_arrow_of_the_picked_pane)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_neighbor_with_the_longer_edge)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_old_layout_does_not_come_back)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_part_where_the_block_lands)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_plus_key)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_reason_of_a_refused_change)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_at_its_own_width)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_of_a_pick)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_of_a_second_block)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_with_no_pick)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_rule_under_the_mouse_in_the_mode)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_seventh_pane_touches_each_color)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_seventh_pane_touches_the_first)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_stack_points)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_text_of_a_game_keeps_its_color)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_undo_part)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_undo_part_goes_first)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_wheel_does_nothing_in_arrange_mode)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=two_blocks_of_a_stack)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=two_neighbors_with_the_same_edge)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=typing_in_arrange_mode)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=undo_takes_the_drag_back)'` (round 4)

## Dropped

None.

## Lens notes

- verify: The code holds for the whole SHALL sentence. config.rs:77-78 keeps Keymap::arrange() when leaves() finds no chord and no wheel step for any of the three entries, config.rs:102 says a Level::Warning notice, kept, that names keys.arrange and the three entries, and no server check was added. check_keys refuses a key sequence outside [keys] (mu-config/src/layer.rs:392), so keys_of and wheel_of see every binding that could leave the mode.
- verify: Waits: the client tests wait for the greeting before they press Alt+L. mu-cli/src/client.rs:166-171 fetches the configuration before the core starts, and mu-tui/src/model.rs:146-147 configures in Model::new, so the arrange keymap is in place before the first key. In a_new_configuration_with_a_good_keymap, the wait for the laptop.toml notice proves that the reload holding the new global.toml was applied. The picked tabs pane shows only a below arrow at its right end (arrange_view.rs:662-664), so the row-1 check cannot pass before `x` hides the tabs.
- verify: Read checks of tasks 2.2, 2.3, 3.3, 7.5, 8.3, 9.2 and 10.1 were read at head, and each document makes its statement. The registry descriptions and the default keys agree with commands.md.
- verify: Every task in apply.json is done. The workflow follow-up items are not tasks.
- verify: D10 and I5 are enforced in crates/mu-tui/src/config.rs as stated. The test no_key_leaves_the_mode exists.
- verify: The layer tests of the tui crate put the field into the theme map of the reply, not into clients/global.toml. Theme::from_reply reads it through Part::named and Theme::from_table, the same code that the server uses for a layer, so a wrong part name still fails them. The merge of one field across layers is older generic code of the server.
- verify: no_background_in_arrange_mode does not show arrange-drop or arrange-touch-active. the_built_in_values in crates/mu-config/tests/theme.rs asserts bg None for each arrange part, so those two are covered there.
- verify: The read checks of tasks.md belong to batch 1. This batch did not read them.
- verify: A press on a title row with no movable border above it, such as a stack in row 1, starts a drag of Edits with no border. A release in another pane then goes to the catch-all arm of arrange_release, so the block does not move either. The fix of ver-1 can cover this input too. D7 makes a press on a title row a border drag, and the requirement sentence excludes only a border that a drag can move. Confidence 0.6: release() for a drag with no border was not read.
- verify: unlisted-edge: the dim style of arrange-content goes only to the cells below a title row (the inner area). The title row of a stack is not dimmed, and no scenario says whether its names count as text of the pane.
- verify: Batch 3 checks no read check of tasks.md, as the batch rules say. Each task in apply.json is done.
- verify: The property test the_overlay_stays_inside_each_pane (I2) checks the inner area, the mark and the title marks of each pane, but not the cells of its touch points. points_of keeps the points inside the inner area, so the code holds I2.
- verify: unlisted-edge: in a pane with no frame and at least 18 columns, a long badge such as WHEEL-DOWN covers the cells of ▲ and ▼, and the arrows are drawn over the mark. No scenario covers this, and Not covered of design.md does not list it.
- verify: All 11 verification runs passed. The tests of this batch are in run 5 (cargo nextest run -p mu-tui --test arrange --locked).
- verify: unlisted-edge: a key of the mode during a drag of a border in the mode, such as Ctrl+Z. The drag resizes the layout of its press on each report (edits.rs move_to on self.from), so after Ctrl+Z the next report puts the undone step back, and the release pushes that layout as one step. No scenario covers it, and Not covered lists only a key during a drag of a block.
- verify: The property test the_last_row_fits_each_width checks the fewest drops with Row::width_with, which uses row_width, the helper the fit itself uses. A miscount in row_width would hide there, but the example tests the_row_at_its_own_width and one_column_under_the_width_of_the_row compare exact text at 53 and 52 columns and would catch it. The main bound reads the width of the row text, so it is no tautology.
- verify: Prior rows R-4, R-5 and R-8 (plan phase, fixed) hold at head: I9 is now conditioned on the label and the kept parts fitting, the_row_at_its_own_width and one_column_under_the_width_of_the_row test 53 and 52 columns, and the cancel that ends the mode calls forget_press (arrange.rs:650), which esc_during_a_drag tests.
- verify: D8 holds at head: start_arrange takes the drag with Edits::release and ends the edit of the drag with a save before begin_edit, and arrange_save and the ending cancel both call forget_press. I6, I7 and I9 have their Enforced paths and their tests.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["specs/layout-editing/spec.md","Requirement: Arrange mode dims the text of the panes"],"The cells of a frame, of a mark and of a touch point SHALL NOT have that style."] | resolved | resolved in round 4 from fixed 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | D11 adds arrange-content (dim) to each cell of a pane before it draws the frames, the marks and the points, and a ratatui style only adds modifiers, so those cells stay dim against the requirement. |
| R-2 | 1 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: A click in arrange mode picks a block"],"A click on the mark or the name of a block in a title row SHALL pick that block."] | resolved | resolved in round 4 from fixed 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  | severity? blocker 0.72 | pap-2: D7 ends every press on a border as a resize, but a title row below another pane is a border press, so a click on a name in that title row never picks its block, against C12 and the requirement.; ped-8: A press on a title row below a rule is a press on a border, because it moves the rule above it. D7 ends a press on a border as a resize, so a still click on a name in that title row picks nothing. The only planned test, a_click_on_a_name_of_a_stack, uses a stack in row 1, which has no border above it. |
| R-3 | 1 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["tasks.md","8. The borders in the mode"],"Make `start_arrange` of `crates/mu-tui/src/model/edits.rs` end a drag of a border with the code of a release"] | resolved | resolved in round 4 from fixed 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | Task 8.2 and I6 put the end of the drag in Edits::start_arrange, which cannot save; Model::start_arrange calls begin_edit first, which reuses the open drag edit, so no save happens and Esc returns the old size. |
| R-4 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I9: The last row is never wider than the screen."] | resolved | resolved in round 4 from fixed 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | I9 says the last row is never wider than the screen, but a label with a block id of up to 64 characters, or the floor that Not covered lists, makes the kept parts wider than the screen. The property test the_last_row_fits_each_width has no stated domain: if it reads the Buffer it always passes, because the buffer clips; if it reads the Overlay over all ids it fails. |
| R-5 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Requirement: The last row of arrange mode fits the screen"],"IF the last row is wider than the screen, THEN the client SHALL drop whole parts until the row fits."] | resolved | resolved in round 4 from fixed 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | No planned test puts the screen width equal to the width of the row. The row with no pick is 53 columns, and the tests use 40, 60 and 80 columns. So a fit that drops a part at exactly 53 columns passes every planned test, and so does a fit that drops too much, because I9 asserts only an upper bound. |
| R-6 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Requirement: Arrange mode frames each pane"],"the client SHALL draw a frame over the outer cells of each pane that has at least 3 rows and 5 columns below its title row."] | resolved | resolved in round 4 from fixed 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | A frame needs 3 rows below a title row, and a pane of text can have 2 rows. Every unframed pane in the planned tests has 1 row, so a check that frames a 2-row pane passes all of them. |
| R-7 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Requirement: The mark of a pane shows in its center"],"IF the pane has a frame, at least 6 rows, 8 columns for each character of the mark and 4 more, and a mark of printable ASCII characters only, THEN the mark SHALL be large"] | resolved | resolved in round 4 from fixed 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | The large mark needs 6 rows and 8 columns per character plus 4. The planned tests use an output of 17 rows and 80 columns, or panes far below the limit. No test sits at 6 rows or 12 columns, or one under them, though a pane can have 10 columns. |
| R-8 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/layout-editing/spec.md","Requirement: A border moves in arrange mode"],"IF the mode ends during the drag, THEN the drag SHALL end too, and a later report of the mouse SHALL change nothing."] | resolved | resolved in round 4 from fixed 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | Esc ends the mode through take_arrange, which leaves the drag of a border in Edits. The only planned test of a mode that ends during a drag is enter_during_a_drag, and esc_restores_the_size runs after the release. If Esc during a drag keeps the drag, the next report moves the border again, and the release outside the mode saves it. |
| R-9 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/layout-editing/spec.md","Requirement: Each pane of arrange mode has a color"],"a pane SHALL take the part of its turn: 1 to 6, then 1 again."] | resolved | resolved in round 4 from fixed 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | The search for the next free part has to wrap from arrange-pane-6 back to arrange-pane-1. In every planned color test the search starts at part 1, so it never passes 6. An off-by-one in the wrap could index a seventh part or skip part 1, and no planned test would catch it. |
| R-10 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I4: A pick slot is a number from 1 to `PICK_SLOTS`."] | resolved | resolved in round 4 from fixed 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | I4 limits Slot to the range 1 to PICK_SLOTS, but its test only compares PICK_SLOTS with the count of the pick entries. No task checks a Slot of 0 or of PICK_SLOTS + 1, so a constructor that accepts 0 passes the test. That brings back the bug of #275, where saturating_sub maps slot 0 to block 1. |
| R-11 | 1 | 4 | should-fix | in-change | next-change | ["path","crates/mu-cli/tests/workspace_boundary.rs",178] | resolved | resolved in round 4 from fixed 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  | severity? blocker 0.75 | The crate dependency allowlist is the source of the dependency rules, but no task adds tui-big-text to the mu-tui row, so the boundary test fails when the crate lands. |
| R-12 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","D3: One model of the overlay, for the draw and for the mouse"],"as `title_cells` and `click_title` do today in two files"] | resolved | resolved in round 4 from fixed 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | The rejected alternative of D3 cites title_cells and click_title as two copies of one geometry, but click_title reads title_cells of geometry.rs, as the Reuse section itself says. |
| R-13 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"The frame uses the widget `Block` of ratatui, as the box of a modal does in `crates/mu-tui/src/modal.rs`."] | resolved | resolved in round 4 from fixed 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | Reuse says the box of a modal uses Block in modal.rs, but modal.rs imports no widget; the bordered Block is in list_frame of view.rs. |
| R-14 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","D8: A border in the mode, and the start of the mode during a drag"],"The end of the mode, by `arrange-save`, by `arrange-cancel` or by a new configuration, drops a drag that is on."] | resolved | resolved in round 4 from fixed 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | D8 says a new configuration ends the mode, but configure only rebuilds the keymaps and the theme; the other ends of the mode go through Edits::end, which already drops a drag. |
| R-15 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"Test: `a_click_on_each_shown_point_acts_on_it` in `crates/mu-tui/tests/arrange.rs`."] | resolved | resolved in round 4 from fixed 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | I1 is a claim over every screen size and pick, but its test only enumerates the built-in layouts at fixed sizes. The geometry of the points moves with the size: the middle of a side, the center of a badge and the room for a stack point. |
| R-16 | 1 | 4 | suggestion | in-change |  | ["artifact",["specs/layout-editing/spec.md","Requirement: A click on a touch point moves the picked block"],"WHEN the user clicks an arrow or a stack point, or a cell beside it in its row inside its pane, the client SHALL change the layout."] | resolved | resolved in round 4 from fixed 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  | severity? should-fix 0.63 | Hit cells of two touch points can overlap. Take a framed pane of 3 rows and 10 columns: the badge is in columns 4 to 6 of row 2 and ◆ is in column 8, while ▶ is in column 10 of row 2. Column 9 is then a hit cell of both. No scenario and no entry of Not covered says which one acts, and the I1 test clicks only the cells of the points. |
| R-17 | 4 | 4 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",6302] | fixed | b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  | severity? should-fix 0.74 | In one_key_is_enough, the check that no warning names keys.arrange runs while arrange mode is on. The mode draws a frame over the outer cells of each pane, so a warning line in the output pane starts with a frame character or sits under the bottom rule. is_warning(row.trim_start()) then cannot match. The assertion passes even when the client warns about a good keymap, for example with the `if refused` guard removed so that the warning always shows. The scenario's THEN 'the screen shows no warning line that contains keys.arrange' is not tested for this input. |
| R-18 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-theme/spec.md","Requirement: An arrange part adds to the style under it"],"`arrange-badge` SHALL add to the part of the pane for a badge, `arrange-picked` for the mark of the picked block"] | fixed | b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  | severity? should-fix 0.60 | arrange-picked goes to the mark of the pane that holds the picked block, not to the mark of the picked block. Pick a block behind the front of a stack: its title-row mark gets no arrange-picked, and the large mark or badge of the unpicked front block gets it. |
| R-19 | 4 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-tui/src/arrange.rs",683] | fixed | b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | A drag that starts on a hit cell of a touch point moves no block. While a block is picked, a press on the stack point or an arrow of a pane, or on a cell beside one, sets no block drag, because the drag block is taken only for Hit::Pane. The release in another pane then falls to the catch-all arm, which ends the drag. Input: pick `a` in the layout `default`, press on the stack point of the output, drag onto the editor and release: the layout does not change. The requirement and D7 ('in another pane: the drop of a drag') both say that the block of the pressed pane moves. |
| R-20 | 4 | 4 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/arrange.rs",398] | fixed | b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  | severity? should-fix 0.64 | no_neighbor_on_that_side passes with the reason removed. The pick stays after the refused move, so with no message the last row is the pick row ` C notices  h/j/k/l move ...`. Its label already contains `notices`, so the assertion holds without the reason that the requirement asks for. |
| R-21 | 4 | 4 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/arrange.rs",410] | fixed | b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | a_new_block_has_no_neighbor passes with the reason removed. The new block stays picked after `j`, so with no message the last row is ` F statusline  mark onto · esc drop`. Its label holds `statusline`, so the assertion does not depend on the reason. |
| R-22 | 4 | 4 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/arrange.rs",2187] | fixed | b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | The test the_mouse_on_an_arrow asserts that the hovered ▼ at column 28, row 19 is reversed. That cell lies inside the landing area, the rows 15 to 19 and the columns 1 to 55. draw_arrange patches arrange-drop (reverse) over the whole landing after it draws the points. So the assertion still passes if the draw gives the lit point arrange-touch and not arrange-touch-active. No other test reads the style of a lit point outside a landing area. The part of the requirement that adds arrange-touch-active to the point under the mouse has no test that fails without it. |
| R-23 | 4 | 4 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/arrange.rs",2176] | fixed | b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | In a_pane_with_no_room_for_the_point, the pane side spans the columns 71 to 80, and the badge CTRL+B spans 72 to 79. So the cell of the stack point would be column 81, off the 80-column screen. If the inside check of points_of is removed, Buffer::set_stringn clips the write at the right edge, and find_in reads only the columns of side, so the test still passes. The property test a_click_on_each_shown_point_acts_on_it does not use this layout, and the_overlay_stays_inside_each_pane does not read the points. The scenario 'A pane with no room for the point' therefore has no test that fails without the behavior. The rule for a cell on the frame is untested too. |
| R-24 | 4 | 4 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/arrange.rs",2733] | fixed | b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | a_late_release_saves_nothing still passes with the end of the drag in Model::start_arrange (arrange.rs:555-560) removed. The forget_press in arrange_save drops the drag at Enter anyway, so the late drag and release outside the mode find no drag. The test never sends a mouse report while the mode is on, which is the case where a drag kept across the start would go on. |
| R-25 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An arrange keymap with no key to leave the mode is refused"] | fixed | b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | the requirement 'An arrange keymap with no key to leave the mode is refused' is PARTIAL: The code holds for the whole requirement, but the scenario 'One key is enough' has no test that fails without its behaviour. Its only test, one_key_is_enough, checks for no warning line while arrange mode is on. There the frame covers the first column of each pane, so the check cannot fail (ver-1). The other four scenarios are covered. |
| R-26 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An arrange part adds to the style under it"] | fixed | b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | the requirement 'An arrange part adds to the style under it' is PARTIAL: The sentence says "arrange-picked for the mark of the picked block". Input: the layout with `output as notices with main`, arrange mode on, press b to pick notices, which sits behind main. The title-row mark B of notices gets no arrange-picked (view.rs:850), and the large mark A of main, which is not picked, gets it (view.rs:831, because the pane state is Picked for any block of the pane). The other parts of the sentence hold and their scenarios are tested. |
| R-27 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Arrange mode moves a block with a drag"] | fixed | b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | the requirement 'Arrange mode moves a block with a drag' is PARTIAL: The sentence 'a drag that starts in a block, off a border that a drag can move, and ends on another block SHALL move the first block' fails for a press on a hit cell of a touch point: after a pick, a drag from the stack point of one pane to another pane moves nothing (ver-1). Both scenarios hold and are tested. |
| R-28 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A movement key moves a picked block past its neighbor"] | fixed | b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | the requirement 'A movement key moves a picked block past its neighbor' is PARTIAL: The code holds. The scenario 'No neighbor on that side' has no test that fails without the reason: the label of the kept pick also contains `notices` (ver-2). |
| R-29 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A new block needs a second block"] | fixed | b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | the requirement 'A new block needs a second block' is PARTIAL: The code holds. The scenario 'A new block has no neighbor' has no test that fails without the reason: the label of the new pick also contains `statusline` (ver-3). |
| R-30 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A picked block shows a stack point on each other pane"] | fixed | b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | the requirement 'A picked block shows a stack point on each other pane' is PARTIAL: The code holds the requirement. But the only test of the scenario 'A pane with no room for the point' still passes when the inside check of points_of is removed: the cell of the point is column 81, off the screen, and the buffer clips the write (ver-2). |
| R-31 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The touch point under the mouse lights"] | fixed | b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | the requirement 'The touch point under the mouse lights' is PARTIAL: The code holds the requirement. But in 'The mouse on an arrow', the reversed ▼ lies inside the landing area, which arrange-drop also reverses. So no test fails if the lit point gets arrange-touch and not arrange-touch-active (ver-1). |
| R-32 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The start of arrange mode ends a drag of a border"] | fixed | b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | the requirement 'The start of arrange mode ends a drag of a border' is PARTIAL: The code holds, but the only test of the scenario "A late release saves nothing" passes with the end of the drag in start_arrange removed, because arrange_save drops the drag at Enter (ver-1). No test sends a mouse report while the mode is on after such a start, so the sentence "A later report of the mouse SHALL NOT go on with the drag." has no test that fails without it. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Changed-20261221-121306.852.yaml | cedc864332c7bc21b2d610fcd72d4c2982e87ffe | sha256:0ac54d806eff16d60aaaf71e5f9cc40c350ebad1a82dd034967087512e1ea984 |
| Cargo.lock | 210ab7a54ff4b8677787e60aa3ddc6db5c023080 | sha256:03b11780fa6a8dfb74b2c23e94bc40100c1f9520bc5e3cd7b18edbb6eb358e46 |
| Cargo.toml | 35cf52f56bcd981afe0658ff43936e26463d02d1 | sha256:189258508cae8bbbdc91a77f9e9fe7426327c5181e7b41405ebfb65d3fcba5fd |
| crates/mu-cli/tests/client.rs | 5fdd6eb889bb2fd2ea8fb9be78ac76edaa709445 | sha256:93b9bbf14fff5e750bfc1bce9dc1f15457a52189cdd31e6e40b152affeacb027 |
| crates/mu-cli/tests/config_store.rs | 7d90496e2121d485ad51ef58fa541999a01fa4a6 | sha256:2b741db3494cb2be7ce7cbca612ab8c8c58da99b2665566f514a0a289abf6eac |
| crates/mu-cli/tests/workspace_boundary.rs | e6a0d93cdcdf52323d76e34d73fde412597c8ad9 | sha256:49178934f6c428e4b5133578e25747f221684864100e9d420d942104a89a6911 |
| crates/mu-config/src/entries.rs | 9a8ae08a56b547533aac6f3ffb05b5bb1189e074 | sha256:171ceefe305e9b42b1f15dd34d3d947a8385b4bb550f5c27c7ff318f94d0ddb9 |
| crates/mu-config/src/lib.rs | a0fb163935f5976dc8bc85dd7f471bde0a0d1c2c | sha256:6df747c01785fae850dd519183e55fcdce47a65adf23b3b0814977ef92caed28 |
| crates/mu-config/src/theme.rs | d4ce46c507448c214903e27dc57973059fb32f7a | sha256:01ca07671f8bb2c2c795b38610f79f112550a3aeb617714aa892087c08d84972 |
| crates/mu-config/tests/theme.rs | b77ec4de70af9b5bd0876fd34af995c35bb37b04 | sha256:ceb12bf6d684817e46c3a2d3f8058972682826e2639edf3f8eec0fe193490ab1 |
| crates/mu-tui/Cargo.toml | f34776602b7224904a30ff510f741e7f355a72cf | sha256:332839472a54d6cc868ce94eb60530249fc8e3d4855ef83e2e2c1b869450214e |
| crates/mu-tui/src/arrange.rs | d84d468b4676198a7a9ca904a7935ce88055ac8d | sha256:c0942d414b90aed2b0eea5d285273ca525ab10ce5e3da3915e92540330d70566 |
| crates/mu-tui/src/arrange_view.rs | 83016c3a529ec7b0ed9fbadbc1d1e7a6e9dcd7e4 | sha256:fad7ad5fb958a14af901670b416daa61d760e5df472371193b79d0d6d4cdc3e6 |
| crates/mu-tui/src/config.rs | 55844b6e57806dba47dad52f5a48dad73f759283 | sha256:c947913ef50e12d065405edbc21486fb7ff55fd1ee2afb60208d9305aa14d7ad |
| crates/mu-tui/src/geometry.rs | 4d7392f6566e7b483cc4ac768f35299c4dbb2200 | sha256:3b9d7eb93478c67300689e2f784c4a36ed17e522d4b77327a57f0e9463877847 |
| crates/mu-tui/src/keymap.rs | eb406fb25b8984fc436ba7d7fef6e80eaff72047 | sha256:40667ebd1b6481f1d3b60157cf7857eff4c5b61ac436f0d0dfc03c368940247a |
| crates/mu-tui/src/lib.rs | ea4b34e4862dd5fceefc0744cf6e598c03fd07eb | sha256:fed89a28dd423dd1215a957d7513503b644acfe46d7eff6fa46130953fdd576b |
| crates/mu-tui/src/model/edits.rs | 34065e35dfb0a8ea0c395629b4060207209c254e | sha256:4404d84d915f79c7de11f9ec7dd83d0190e752f797256019a963bd056ba6e9cf |
| crates/mu-tui/src/pane.rs | 5d592998b641b8fa5438bf4af0ef30f887a564ba | sha256:c8327b9c93886196c8add4d456d049bb513b98d0392417ecc01a07ef192b2b9b |
| crates/mu-tui/src/probe.rs | a5d3356e2f572a89443ba871eaf841d7dfbd023b | sha256:62582926acac6305cbfa4f3d08bc4f10831564b660c0b8f3ed448d789bfb08e6 |
| crates/mu-tui/src/registry.rs | 6c16f44dd0e4aa801ba2daccf35ad0afe15675d9 | sha256:565e9f15926ea85a53abd02f8c2885c4280bde846fef5a9b1cd02a53a04f988f |
| crates/mu-tui/src/update.rs | 2f801d7bf4e5eaa9bcd766fd7634cf5833d7f8c4 | sha256:ef6c59a04e252855e6b810aedd026c327a3a2ccf2bd543f31e1f3555cfb15309 |
| crates/mu-tui/src/view.rs | 48582e4de1168c0808f263e90846d082108e581d | sha256:8ea92d30ec7bb64a5ac84bb869cde512c2845583bf0c180d60f334108b5bc84b |
| crates/mu-tui/tests/arrange.proptest-regressions | 2d68e5b238b5c74f618d7200413f4a853cc35c57 | sha256:dd72202f72b493c08c4c70f2d0acd9239d8aad0fa671ef55230c35bae73d2f8a |
| crates/mu-tui/tests/arrange.rs | d3ad21797d4e4cec16388a2e856797a53c366892 | sha256:11d5257a8385a3148a9d1cf1cf2b8a0f9ffde83b9a4ccaff50881f06587f197c |
| crates/mu-tui/tests/keymap.rs | 943dbc2d3742bd4b7f97e432e2967d6281b6b474 | sha256:cca675357d514d2fc0be25a870aea8d87d80a78b52c9825a2d5ccfaafbee1b66 |
| crates/mu-tui/tests/snapshots/arrange__the_look_of_a_pick.snap | 0ad9c77e3c5579c112c9e2a81ab8419183c5f4a3 | sha256:211b1cd24ef6e35dd16476ebb3ca6480aae5043ddf0242e0b81a6e4937e63c73 |
| crates/mu-tui/tests/snapshots/arrange__the_look_of_a_second_block.snap | ad7b3ce3fcc87c3007288d0a401481d99dbe2f2e | sha256:eb8d76f15a7db40a4257954736c3e3d3d5c5cb4e35a93641a39a24adf4c24fa4 |
| crates/mu-tui/tests/snapshots/arrange__the_look_of_a_stack_in_arrange_mode.snap | f52cb1d99974fa481a72277bdcbaca2fd560d31a | sha256:5470ea23a31e9d9175598100283cda5ea84e11b9e614ec2ba28ac68b2a5795fb |
| crates/mu-tui/tests/snapshots/arrange__the_look_of_arrange_mode.snap | 3a478efbf9971efbe2773ee4b8222576c0814f9b | sha256:35bae0a8688521782e3cb8b6a398230ac1415aca744dd5f5d40558ff7939cda0 |
| crates/mu-tui/tests/snapshots/arrange__the_look_of_the_list_of_blocks.snap | b86937e1fb8e3c31e95cd2fdec1e1d41f121d3ef | sha256:09eda102209e63beee801b639d95d37c914c76e054a102b78ba750b1caa7dc12 |
| deny.toml | e5b9e7c97194728d424f3c27d617b5a1651dc876 | sha256:4eb43fc981be178aaed3ec9a790d3a3fb26fda925237aea6649616a0ef1fbff4 |
| docs/src/content/docs/architecture/terminal-client.mdx | 188d4a9b2efe6874721100ccf1aa2aadbcffa39f | sha256:84f4709f8320830949d3331304a7b90f10fc02bb90d8b15be42eca84a2cc94db |
| docs/src/content/docs/contributing/tui-style.md | 4119961680875e379695fbd1496a5a86c2d81e1f | sha256:a5385b1868cb618d856759354fabba3d17a80b1cb23934c14f0a4eef48d0dce2 |
| docs/src/content/docs/decisions/client-chrome.md | 09f56a2f925943f23633b2100b6a75cba2a96b15 | sha256:973b77f2f144d318b11926c1bd75afc5d7036f74cfc0a255b44d3fcc9eb17be8 |
| docs/src/content/docs/glossary.md | f364e153caaf4d569cc3aeefc5bb4195d7d8416b | sha256:c32dd559715db68c291802d5e19c8e2eee6ffd93df56915f57c3c00f410cef25 |
| docs/src/content/docs/guides/client.md | 013572b89219e2d2c368125a0ab8826c9aaa5b36 | sha256:924dc16eca1e19c10249a6ac7a401996f36e5971cc85c53abdc7a3a9a03bc0f8 |
| docs/src/content/docs/guides/commands.md | 53dbd54d2a99ffdbb3c62fac7c9f03ff77e58c70 | sha256:f69479f09ec845de6e816f02c9cf9bee2b1c46d4c494f2a1ab7292841c9dd806 |
| docs/src/content/docs/guides/layouts.md | a345514e2b7d871f6ddb8d179f63098b0fe34357 | sha256:6ae7c87d5556a34ed90440d948e2200a7ba7e8d250e1f855bc9fbc45189b4174 |
| openspec/changes/arrange-mode/.openspec.yaml | 58d5fe17c60c88c195f2d80f0d2937e801450aeb |  |
| openspec/changes/arrange-mode/clarify.md | c6ac4cf45f91b3518b16afdde15f0b8bc6ca64f0 |  |
| openspec/changes/arrange-mode/design.md | 62fc2f3a196abf72f8df21a3bade438f236e417d |  |
| openspec/changes/arrange-mode/explore.md | c49fee5516267f0a67c861f231a82dfe187c18ef |  |
| openspec/changes/arrange-mode/proposal.md | 3eb0006e0bf1cd18d30ab0f0cca5de37c83eedf0 |  |
| openspec/changes/arrange-mode/specs/client-config/spec.md | 97c13b24fb15a6c1ccd6a1e3f514c33f0511cfb8 |  |
| openspec/changes/arrange-mode/specs/client-theme/spec.md | d6594a843b06289e89bbc130986f0b23f02f85f9 |  |
| openspec/changes/arrange-mode/specs/layout-editing/spec.md | 85e55cc3692a6891cacc5885597a32acc002c384 |  |
| openspec/changes/arrange-mode/tasks.md | sha256:6b96e5d659fbad379b34ace90c34d21cdc6233c2e934e8fdad53664020c394df |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-21)

Verdict approve at head 361c648f0d3ba0342f6ca5b5c9447454f0a013e5.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
