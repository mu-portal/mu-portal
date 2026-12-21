---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-21T19:05:40+00:00
head: f8ac02dc0e81a365ef5957ca473f6b3f84e0319d
round: 8
next_id: 43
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
| R-28 | verify | blocker | in-change | the requirement 'A movement key moves a picked block past its neighbor' is PARTIAL: The code holds the requirement. But the only test of the scenario 'The neighbor with the longer edge' passes with the cell count removed. In its layout, main has both the longer edge and the lower slot, so the tie-break alone also gives main (ver-2). The other three scenarios are covered. | review > requirement — "A movement key moves a picked block past its neighbor" | change the code or the test so that the requirement is met, or change the delta spec | new-evidence |  | unmet-requirement |
| R-39 | verify | blocker | in-change | The row of a pick and the row of a new block always hold the part `mark onto`, even when no pick entry has a key or a wheel step. The requirement says that such a part is left out. The code already does this for `mark pick`, which it builds only when a slot has a key. Input: `[keys.arrange]` binds each of the 22 default mark letters to `none`, and the user clicks a pane to pick it. The last row shows `mark onto`, but no key can name a second block. | crates/mu-tui/src/arrange_view.rs:466 — "let onto = Some(note("mark", "onto"));" | In row_parts, compute `marked` before the early return and build `onto` as `marked.then(\|\| note("mark", "onto"))`. Add a test that unbinds every pick key, clicks a pane, and asserts that the last row does not contain `onto`. |  | severity? should-fix 0.67 | unmet-requirement |
| R-40 | verify | blocker | in-change | the_neighbor_with_the_longer_edge still passes when the comparison of the cell count is removed from `neighbor`. The tabs (slot 1) touch main (slot 2, 55 cells) and notices (slot 3, 24 cells) below them. The tie-break on the lower slot also picks main. So no test fails if the neighbor is chosen by slot alone. The scenario uses the same layout, so it cannot tell the two rules apart either. | crates/mu-tui/tests/arrange.rs:374 — "keys(&mut app, "aj");" | Change the scenario and the test to a layout where the neighbor with the longer edge has the higher slot. One example is `output`, `output as side right of main, 70%` and `editor at bottom`: pick the editor, press `k`, and expect `editor above side`. |  |  | false-test |
| R-42 | verify | blocker | in-change | the requirement 'A wheel step names a mark or a part that has no key' is PARTIAL: The sentence says "A part whose entries have neither SHALL be left out." Input: `[keys.arrange]` binds each of the 22 default mark letters to `none`, and the user clicks a pane to pick its block. The last row still shows the part `mark onto`, though no pick entry has a key or a wheel step (ver-1). The code does leave out `mark pick` in that case. The wheel-step mark and the wheel-step part hold, and both scenarios are tested. | review > requirement — "A wheel step names a mark or a part that has no key" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-41 | verify | should-fix | in-change | design.md says that a click on a pane while the list of arrange-add shows keeps what a mark key does: the row says that the block is not in the list. The code does something else. arrange_release sends that click to Arrange::click, which closes the list and picks the block of the pane. A mark key in the same state sets the message instead (Arrange::pick, arrange.rs:376-383). design.md records no deviation. | design.md > Not covered — "the code keeps what a mark key does there today: the row says that the block is not in the list." | Pick one. Either make a click on a pane or a title row while mode.adding is on set the message that Arrange::pick sets for a block of the screen, or change the entry in Not covered of design.md to say that such a click closes the list and picks the block. |  |  | drift |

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
| 5 | implementation | retry | d82c4de35b5741f99ccbf96c7c7a55ce529bd548 | ecf56371cb858892637ab045d2a4f270b622ef1bce78311fc23378cc49c6a846 | 34d5cc5c25ca | approve-with-notes | 1 | 0 | 0 | 16 |  |
| 6 | implementation | narrow | 7a195326253523a6424a632fdec9a9a6bbdb8386 | ecf56371cb858892637ab045d2a4f270b622ef1bce78311fc23378cc49c6a846 | 34d5cc5c25ca | changes-requested | 5 | 0 | 1 | 0 |  |
| 7 | implementation | retry | e8c14df33a1e85c0b2cce127e85179be6d58ec34 | ecf56371cb858892637ab045d2a4f270b622ef1bce78311fc23378cc49c6a846 | 34d5cc5c25ca | approve-with-notes | 0 | 1 | 0 | 5 |  |
| 8 | implementation | pass | f8ac02dc0e81a365ef5957ca473f6b3f84e0319d | ecf56371cb858892637ab045d2a4f270b622ef1bce78311fc23378cc49c6a846 | 34d5cc5c25ca | changes-requested | 4 | 0 | 0 | 0 |  |

## Judge

judge: 6 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| An arrange keymap with no key to leave the mode is refused | MET | crates/mu-tui/src/config.rs:21 — ".any(\|entry\| !keymap.keys_of(entry).is_empty() \|\| !keymap.wheel_of(entry).is_empty())"; crates/mu-tui/src/config.rs:77 — "if context == KeyContext::Arrange && !leaves(&keymap) {"; crates/mu-tui/src/config.rs:78 — "self.keys.set_keymap(context, Keymap::arrange());"; crates/mu-tui/src/config.rs:27 — ""keys.arrange binds no key to {}, {} or {}, so arrange mode uses its default keys","; crates/mu-cli/tests/client.rs:6268 — "client.send(b"x");"; crates/mu-cli/tests/client.rs:6275 — "client.rows()[0].contains("[alpha/aria]"),"; crates/mu-cli/tests/client.rs:6296 — "!warns_of_the_arrange_keys(&client.rows()),"; crates/mu-cli/tests/client.rs:6315 — "client.send(&mouse("wheel-down", 10, 10));"; crates/mu-cli/tests/client.rs:6343 — "wait_row(&client, 1, "the output on the first row", \|row\| {"; crates/mu-cli/tests/config_store.rs:471 — "assert!(!stderr.contains("clients/global.toml"), "{stderr}");" |  | 8 |
| Arrange mode has theme parts | MET | crates/mu-config/src/theme.rs:193 — "Self::ArrangePane1 => "arrange-pane-1","; crates/mu-config/src/theme.rs:222 — "crate::names::by_name(&Self::ALL, Self::name, name)"; crates/mu-tui/src/view.rs:832 — "let boxed = Boxed::bordered().border_type(border).border_style(style);"; crates/mu-tui/src/view.rs:848 — "Form::Badge => style.patch(added(Part::ArrangeBadge)).patch(picked(mark)),"; crates/mu-tui/tests/arrange.rs:1627 — "let mut app = laptop_set(None, &[], &[("arrange-pane-1.fg", "\\"green\\"")]);"; crates/mu-tui/tests/arrange.rs:1324 — ".all(\|cell\| cell.fg == YELLOW && cell.modifier.contains(Modifier::ITALIC))," |  | 8 |
| An arrange part adds to the style under it | MET | crates/mu-tui/src/view.rs:816 — "cell.set_style(content);"; crates/mu-tui/src/view.rs:881 — ".set_stringn(x, y, point.kind.symbol(), 1, style.patch(added(part)));"; crates/mu-tui/src/view.rs:887 — ".set_style(rect(landing), added(Part::ArrangeDrop));"; crates/mu-tui/src/view.rs:911 — "let label = model.part(row.label_part).patch(added(Part::ArrangeBadge));"; crates/mu-tui/src/view.rs:913 — "let key = base.patch(added(Part::ArrangeKey));"; crates/mu-tui/src/arrange_view.rs:837 — "picked: picked.is_some() && front.as_ref() == picked,"; crates/mu-tui/tests/arrange.rs:1649 — "cell.modifier.contains(Modifier::UNDERLINED) && !reversed(cell) && cell.fg == BLUE,"; crates/mu-tui/tests/arrange.rs:1925 — "assert_eq!(colors("enter"), [YELLOW; 5]);"; crates/mu-tui/tests/arrange.rs:1947 — "&& label.fg == BLUE,"; crates/mu-tui/tests/arrange.rs:1338 — "line.iter().all(\|cell\| dim(cell) && cell.fg == Color::Red)," |  | 8 |
| The built-in styles of the arrange parts | MET | crates/mu-config/src/theme.rs:553 — "(Part::ArrangePane1, style("#61afef", false, false)),"; crates/mu-config/src/theme.rs:575 — "(Part::ArrangeTouch, marked(false)),"; crates/mu-config/src/theme.rs:578 — "(Part::ArrangeKey, style("#e5c07b", false, false)),"; crates/mu-config/tests/theme.rs:202 — "assert_eq!(theme.style(part).bg, None, "{}", part.name());"; crates/mu-cli/tests/client.rs:6363 — ".filter(\|(_, look)\| look.bg != vt100::Color::Default)"; crates/mu-tui/tests/arrange.rs:2249 — "&& point.fg == YELLOW,"; crates/mu-tui/tests/arrange.rs:1663 — "cell.modifier.contains(Modifier::BOLD) && reversed(cell) && cell.fg == YELLOW," |  | 8 |
| Arrange mode marks each block | MET | crates/mu-tui/src/arrange_view.rs:832 — "let mark = front"; crates/mu-tui/src/arrange.rs:596 — "self.keys.disarm_key();"; crates/mu-tui/tests/arrange.rs:274 — "assert_eq!(badges, [" A ", " C ", " D "], "{:#?}", rows_of(&buffer));"; crates/mu-tui/tests/arrange.rs:288 — "assert_eq!(app.input(), "draft");"; crates/mu-tui/tests/snapshots/arrange__the_look_of_arrange_mode.snap:13 — "▀██▀▀█▄" |  | 8 |
| Arrange mode moves a block with a drag | MET | crates/mu-tui/src/arrange.rs:699 — "Hit::Pane { pane } \| Hit::Point { pane, .. } \| Hit::Title { pane, .. } => {"; crates/mu-tui/src/arrange.rs:823 — "(Hit::Pane { .. } \| Hit::Point { .. } \| Hit::Title { .. }, _) => {"; crates/mu-tui/src/arrange_view.rs:916 — "let landing = scene.mode.landing(scene.solved).map_or_else("; crates/mu-tui/tests/arrange.rs:593 — "assert_eq!(app.layout().lines()[2], "output as notices right of main");"; crates/mu-tui/tests/arrange.rs:632 — "assert!(right.into_iter().all(reversed), "{:#?}", rows_of(&buffer));" |  | 8 |
| The default keys of arrange mode | MET | crates/mu-tui/src/keymap.rs:450 — "for (letter, _, entry) in MOVES {"; crates/mu-tui/src/keymap.rs:474 — "keymap.bind(Chord::ctrl('d'), EntryId::of("client-quit"));"; crates/mu-tui/tests/keymap.rs:140 — "[["h", "left"], ["j", "down"], ["k", "up"], ["l", "right"]]"; crates/mu-tui/tests/arrange.rs:894 — "assert!(!effects.contains(&Effect::Quit), "{effects:?}");"; crates/mu-tui/tests/arrange.rs:908 — "assert_eq!(rows(&mut app), before, "{kind:?}");" |  | 8 |
| The marks and the last row show the keys of the arrange keymap | MET | crates/mu-tui/src/arrange.rs:164 — "pick_key(keymap, Slot::at(index)?).map(\|key\| key.to_uppercase())"; crates/mu-tui/src/arrange_view.rs:354 — "text: if name == "plus" { "+".to_owned() } else { name },"; crates/mu-tui/tests/arrange.rs:957 — "" F2 ","; crates/mu-tui/tests/arrange.rs:987 — "assert!(row.contains("s save") && !row.contains("enter"), "{row}");"; crates/mu-tui/tests/arrange.rs:1767 — "assert!(row.contains("+ add") && !row.contains("plus"), "{row}");" |  | 8 |
| The default marks skip the movement letters | MET | crates/mu-tui/src/keymap.rs:465 — "let marks = ('a'..='z').filter(\|letter\| MOVES.iter().all(\|(each, _, _)\| each != letter));"; crates/mu-tui/tests/keymap.rs:149 — "[["g"], ["i"], ["m"], ["z"]]"; crates/mu-tui/tests/arrange.rs:1872 — "assert!(row.starts_with(" ARRANGE"), "{row}");"; crates/mu-tui/tests/arrange.rs:1897 — "assert!(row.starts_with(" I editor"), "{row}");" |  | 8 |
| A wheel step names a mark or a part that has no key | PARTIAL | crates/mu-tui/src/arrange.rs:127 — "let step = keymap.wheel_of(entry).into_iter().next()?;"; crates/mu-tui/src/arrange_view.rs:466 — "let onto = Some(note("mark", "onto"));"; crates/mu-tui/tests/arrange.rs:1580 — "assert!(rows[0].contains(" WHEEL-UP "), "{rows:#?}");"; crates/mu-tui/tests/arrange.rs:1775 — "assert!(row.contains("wheel-down save"), "{row}");" | The sentence says "A part whose entries have neither SHALL be left out." Input: `[keys.arrange]` binds each of the 22 default mark letters to `none`, and the user clicks a pane to pick its block. The last row still shows the part `mark onto`, though no pick entry has a key or a wheel step (ver-1). The code does leave out `mark pick` in that case. The wheel-step mark and the wheel-step part hold, and both scenarios are tested. | 8 |
| The last row names a pick slot with no key | MET | crates/mu-tui/src/arrange_view.rs:447 — "unmarked.map(\|slot\| note(&slot.entry(), "no key")),"; crates/mu-tui/src/arrange.rs:818 — "mode.click(front, ends);"; crates/mu-tui/tests/arrange.rs:1787 — "assert!(row.contains("arrange-pick-2 no key"), "{row}");"; crates/mu-tui/tests/arrange.rs:1791 — "row.starts_with(" main ") && row.contains("esc drop")," |  | 8 |
| A movement key moves a picked block past its neighbor | PARTIAL | crates/mu-tui/src/arrange.rs:264 — ".max_by(\|(cells, pane), (other_cells, other)\| {"; crates/mu-tui/src/arrange.rs:431 — "self.message = Some(format!("no pane is {} {id}", side.words()));"; crates/mu-tui/tests/arrange.rs:387 — "assert!(lines.contains(&"editor above main".to_owned()), "{lines:?}");"; crates/mu-tui/tests/arrange.rs:399 — "assert_eq!(row.trim(), "no pane is right of notices");"; crates/mu-tui/tests/arrange.rs:376 — "assert!(lines.contains(&"tabs below main".to_owned()), "{lines:?}");" | The code holds the requirement. But the only test of the scenario 'The neighbor with the longer edge' passes with the cell count removed. In its layout, main has both the longer edge and the lower slot, so the tie-break alone also gives main (ver-2). The other three scenarios are covered. | 8 |
| A new block needs a second block | MET | crates/mu-tui/src/arrange.rs:423 — "let Pick::Shown(id) = pick else {"; crates/mu-tui/tests/arrange.rs:409 — "assert_eq!(app.layout().lines(), lines);"; crates/mu-tui/tests/arrange.rs:414 — "row.contains("statusline is a new block") && !row.starts_with(" F statusline")," |  | 8 |
| Arrange mode frames each pane | MET | crates/mu-tui/src/arrange_view.rs:830 — "let framed = inner.height >= FRAME.0 && inner.width >= FRAME.1;"; crates/mu-tui/src/view.rs:832 — "let boxed = Boxed::bordered().border_type(border).border_style(style);"; crates/mu-tui/tests/arrange.rs:1195 — "assert_eq!(area_of(&app, "main"), (0, 2, 80, 17));"; crates/mu-tui/tests/arrange.rs:1222 — "assert_eq!(corners, ["╔", "╗", "┌"], "{rows:#?}");"; crates/mu-tui/tests/arrange.rs:1258 — "assert!(!rows.iter().any(\|row\| row.contains(CORNERS)), "{rows:#?}");" |  | 8 |
| Arrange mode dims the text of the panes | MET | crates/mu-tui/src/view.rs:813 — "if !pane.covers(x, y)"; crates/mu-tui/src/arrange_view.rs:165 — "on_frame"; crates/mu-tui/tests/arrange.rs:1307 — "assert!(cells_of(&buffer, "aria.").into_iter().all(dim));"; crates/mu-tui/tests/arrange.rs:1309 — "assert!(corner.symbol() == "┌" && !dim(corner));" |  | 8 |
| The mark of a pane shows in its center | MET | crates/mu-tui/src/arrange_view.rs:770 — "&& inner.height >= LARGE_ROWS"; crates/mu-tui/src/arrange_view.rs:771 — "&& inner.width >= large.saturating_add(LARGE_MARGIN)"; crates/mu-tui/src/arrange_view.rs:749 — "x: inner.x + inner.width.saturating_sub(width) / 2,"; crates/mu-tui/src/arrange_view.rs:781 — "let badge = u16::try_from(text.width())"; crates/mu-tui/src/arrange_view.rs:834 — ".and_then(\|id\| mark_of(order, id, scene.keymap))"; crates/mu-tui/tests/arrange.rs:1349 — "assert_eq!(text_at(&buffer, 1, 39..=41), " A ");"; crates/mu-tui/tests/arrange.rs:1381 — "assert_large(&buffer, 9..=12, 37..=44);"; crates/mu-tui/tests/arrange.rs:1403 — "assert_large(&buffer, 4..=7, 37..=44);"; crates/mu-tui/tests/arrange.rs:1461 — "assert_framed_badge(&app, &buffer, "side", "B");"; crates/mu-tui/tests/arrange.rs:1500 — "assert_large(&buffer, 9..=12, 41..=48);"; crates/mu-tui/tests/arrange.rs:1529 — "assert_eq!(text_at(&draw(&mut app), 21, 39..=41), "║C║");" |  | 8 |
| A stack shows the mark of each block in its title row | MET | crates/mu-tui/src/arrange_view.rs:844 — "stack.then(\|\| mark_of(order, id, scene.keymap)).flatten()"; crates/mu-tui/src/geometry.rs:111 — ".map_or(0, \|mark\| width(mark).saturating_add(gap));"; crates/mu-tui/src/view.rs:950 — "spans.push(Span::raw(TITLE_GAP));"; crates/mu-tui/tests/arrange.rs:1539 — "title.contains("A [main]") && title.contains("B notices"),"; crates/mu-tui/tests/arrange.rs:1554 — "assert!(spans.0 < 8 && spans.1 < 4, "{:#?}", rows_of(&buffer));"; crates/mu-tui/tests/arrange.rs:1569 — "title.contains("F2 [main]") && title.contains("CTRL+A notices")," |  | 8 |
| Each pane of arrange mode has a color | MET | crates/mu-tui/src/arrange_view.rs:904 — "placed.sort_by_key(\|pane\| slot(pane));"; crates/mu-tui/src/arrange_view.rs:735 — ".map(\|step\| (turn + step) % count)"; crates/mu-tui/src/arrange_view.rs:737 — "taken.push(free.unwrap_or(turn));"; crates/mu-tui/src/arrange.rs:239 — "if gap.is_some_and(\|gap\| gap <= 1) {"; crates/mu-tui/tests/arrange.rs:1596 — "assert_eq!(colors, [BLUE, YELLOW, PURPLE, GREEN, CYAN]);"; crates/mu-tui/tests/arrange.rs:1613 — "assert_eq!(badge(&app, &buffer, "editor", "G").fg, YELLOW);"; crates/mu-tui/tests/arrange.rs:1621 — "assert_eq!(badge(&app, &buffer, "editor", "G").fg, BLUE);"; crates/mu-tui/src/arrange_view.rs:964 — "assert_eq!(" |  | 8 |
| A click in arrange mode picks a block | MET | crates/mu-tui/src/arrange.rs:817 — "let ends = mode.picks_one_of(&view.blocks);"; crates/mu-tui/src/arrange.rs:800 — "let ends = mode.picked.as_ref().map(Pick::id) == Some(&id);"; crates/mu-tui/src/arrange.rs:458 — "self.second = None;"; crates/mu-tui/src/arrange.rs:459 — "self.picked = (!ends).then_some(Pick::Shown(id));"; crates/mu-tui/tests/arrange.rs:2259 — "assert!(last_row(&mut app).starts_with(" C notices"));"; crates/mu-tui/tests/arrange.rs:2269 — "assert!(last_row(&mut app).starts_with(" ARRANGE"));"; crates/mu-tui/tests/arrange.rs:2279 — "assert_eq!(at(&buffer, 57, 4).symbol(), "┌");"; crates/mu-tui/tests/arrange.rs:2289 — "assert!(last_row(&mut app).starts_with(" B notices"));"; crates/mu-tui/tests/arrange.rs:2349 — "assert_eq!([area_of(&app, "main"), area_of(&app, "low")], before);" |  | 8 |
| A picked block shows arrows on each pane | MET | crates/mu-tui/src/arrange_view.rs:610 — "x + inner.width.saturating_sub(1) / 2,"; crates/mu-tui/src/arrange_view.rs:619 — "} else if inner.width >= ARROWS_COLUMNS && inner.height > 0 {"; crates/mu-tui/src/arrange_view.rs:668 — "let other = neighbor(scene.solved, order, pane, side)?;"; crates/mu-tui/src/arrange_view.rs:890 — "if scene.mode.picked().is_some() {"; crates/mu-tui/tests/arrange.rs:2113 — "!above.iter().any(\|cell\| POINTS.contains(&cell.symbol())),"; crates/mu-tui/tests/arrange.rs:2125 — "symbols(&buffer, [(28, 4), (28, 19), (1, 11), (55, 11)]),"; crates/mu-tui/tests/arrange.rs:2138 — "symbols(&buffer, [(2, 1), (5, 1), (76, 1), (79, 1)]),"; crates/mu-tui/tests/arrange.rs:2152 — "["◀", "▲", "▼", "┃"]," |  | 8 |
| A picked block shows a stack point on each other pane | MET | crates/mu-tui/src/arrange_view.rs:683 — "if view.state != PaneState::Picked"; crates/mu-tui/src/arrange_view.rs:688 — "mark.area.x + mark.area.width + 1,"; crates/mu-tui/src/arrange_view.rs:698 — "if inside.holds(cell.0, cell.1) && points.iter().all(\|point\| point.cell != cell) {"; crates/mu-tui/tests/arrange.rs:2163 — "assert_eq!(symbols(&buffer, [(33, 13), (43, 1)]), ["◆", "◆"]);"; crates/mu-tui/tests/arrange.rs:2164 — "assert_eq!(find_in(&app, &buffer, "notices", "◆"), None);"; crates/mu-tui/tests/arrange.rs:2186 — "assert!(!has_stack_point(&app, "side"));" |  | 8 |
| A click on a touch point moves the picked block | MET | crates/mu-tui/src/arrange_view.rs:644 — "inner.holds(*at, row) && near == 1"; crates/mu-tui/src/arrange_view.rs:671 — "beside(side, view.front.clone()?, pane.area)"; crates/mu-tui/src/arrange_view.rs:705 — "place: Place::With(front.clone()),"; crates/mu-tui/src/arrange.rs:787 — "if let Some(shown) = mode.place_with(layout, place) {"; crates/mu-tui/src/arrange.rs:363 — "self.message = Some(error.to_string());"; crates/mu-tui/tests/arrange.rs:2299 — "lines.iter().any(\|line\| line == "tabs below main"),"; crates/mu-tui/tests/arrange.rs:2314 — ".any(\|line\| line.starts_with("output as notices left of main")),"; crates/mu-tui/tests/arrange.rs:2329 — ".any(\|line\| line == "output as notices with main"),"; crates/mu-tui/tests/arrange.rs:2356 — "assert_eq!(click(&mut app, 29, 19), []);"; crates/mu-tui/tests/arrange.rs:2378 — "assert_eq!(app.layout().lines(), NARROW_SIDE);"; crates/mu-tui/tests/arrange.rs:2391 — ""line 3, `editor`: only `output` blocks share a pane"" |  | 8 |
| The touch point under the mouse lights | MET | crates/mu-tui/src/arrange_view.rs:647 — "point.lit = mouse.is_some_and(\|(at, at_row)\| at_row == row && point.hit.contains(&at));"; crates/mu-tui/src/arrange_view.rs:919 — "points.find(\|point\| point.lit).map(\|point\| point.landing)"; crates/mu-tui/src/arrange_view.rs:669 — "beside(side, (scene.front)(other)?, other.area)"; crates/mu-tui/src/view.rs:867 — "Part::ArrangeTouchActive"; crates/mu-tui/src/view.rs:887 — ".set_style(rect(landing), added(Part::ArrangeDrop));"; crates/mu-tui/tests/arrange.rs:2210 — "assert!(cells(&buffer, 15..=19, 2..=54).into_iter().all(reversed));"; crates/mu-tui/tests/arrange.rs:2221 — "assert!(at(&buffer, 28, 19).symbol() == "▼" && !reversed(at(&buffer, 28, 19)));"; crates/mu-tui/tests/arrange.rs:2231 — "assert!(reversed(at(&buffer, 10, 10)) && !reversed(at(&buffer, 30, 10)));"; crates/mu-tui/tests/arrange.rs:2235 — "assert!(reversed(at(&buffer, 57, 11)) && !reversed(at(&buffer, 68, 4)));" |  | 8 |
| A border moves in arrange mode | MET | crates/mu-tui/src/arrange.rs:704 — "if border.is_some() {"; crates/mu-tui/src/arrange.rs:722 — "if let Some(layout) = drag.move_to(column, row) {"; crates/mu-tui/src/arrange.rs:775 — "return mode.resized(from, layout, refused);"; crates/mu-tui/src/arrange.rs:583 — "self.edits.forget_press();"; crates/mu-tui/src/view.rs:92 — "let (column, row) = model.edits.hover()?;"; crates/mu-tui/tests/arrange.rs:2662 — "assert_eq!(divider(&app), 55);"; crates/mu-tui/tests/arrange.rs:2683 — "cell.modifier.contains(Modifier::BOLD) && cell.fg == BLUE,"; crates/mu-tui/tests/arrange.rs:2714 — "assert_eq!(divider(&app), 55);" |  | 8 |
| The start of arrange mode ends a drag of a border | MET | crates/mu-tui/src/arrange.rs:559 — "if let Some(Release::Moved(refused)) = self.edits.release(&self.seen.layout.layout) {"; crates/mu-tui/src/arrange.rs:560 — "self.end_edit(true);"; crates/mu-tui/tests/arrange.rs:2738 — "assert!(size.is_some_and(\|size\| size > 30), "{plan:?}");"; crates/mu-tui/tests/arrange.rs:2768 — "assert_eq!(mouse(&mut app, MouseEventKind::Drag(left), 30, 9), []);"; crates/mu-tui/tests/arrange.rs:2787 — "assert_eq!(divider(&app), 50);" |  | 8 |
| The last row of arrange mode names the state and its keys | MET | crates/mu-tui/src/arrange_view.rs:455 — "return ("ARRANGE".to_owned(), parts);"; crates/mu-tui/src/arrange_view.rs:469 — "let label = format!("{picked} → {}", named(mark(second), second.as_str()));"; crates/mu-tui/src/arrange_view.rs:486 — "part_of(keymap, &MOVES, "move", false),"; crates/mu-tui/tests/arrange.rs:1738 — "" C notices  h/j/k/l move · mark onto · </> size · - hide · esc drop""; crates/mu-tui/tests/arrange.rs:1749 — "" D editor → B main  h/j/k/l side · = stack · esc drop""; crates/mu-tui/tests/arrange.rs:1759 — "assert!(row.contains("left/j/k/l move"), "{row}");" |  | 8 |
| The last row shows the undo, the list of blocks and a refused change | MET | crates/mu-tui/src/arrange_view.rs:449 — "mode.undoes()"; crates/mu-tui/src/arrange_view.rs:437 — "return ("ADD".to_owned(), parts);"; crates/mu-tui/src/arrange_view.rs:479 — "Pick::New(..) => vec![onto, drop],"; crates/mu-tui/src/view.rs:909 — "spans.push(Span::styled(row.text(), model.part(Part::NoticeWarning)));"; crates/mu-tui/tests/arrange.rs:1803 — "" ARRANGE  mark pick · + add · ctrl+z undo · enter save · esc cancel""; crates/mu-tui/tests/arrange.rs:1817 — "" ADD  C tabs · D output · E editor · F statusline · esc cancel""; crates/mu-tui/tests/arrange.rs:1852 — "assert_eq!(cell.fg, YELLOW, "{cell:?}");" |  | 8 |
| The last row of arrange mode fits the screen | MET | crates/mu-tui/src/arrange_view.rs:513 — "while row_width(label_width, &parts) > scene.screen.0 {"; crates/mu-tui/src/arrange_view.rs:514 — "let Some(last) = parts.iter().rposition(\|part\| !part.keep) else {"; crates/mu-tui/tests/arrange.rs:1986 — "" ARRANGE  mark pick · enter save · esc cancel""; crates/mu-tui/tests/arrange.rs:1995 — "assert_eq!(last_row_at(&mut app, 60), NO_PICK);"; crates/mu-tui/tests/arrange.rs:2023 — "prop_assert!(row.width_with(last) > width, "{} + {}", row.text(), last.text());" |  | 8 |
| A click on the last row runs its entry | MET | crates/mu-tui/src/arrange_view.rs:327 — "part.act.or_else(\|\| {"; crates/mu-tui/src/arrange_view.rs:569 — "return Hit::Row(self.row.act_at(column));"; crates/mu-tui/src/arrange.rs:791 — "(Hit::Row(Some(act)), Hit::Row(Some(at))) if act == at => self.arrange_act(act),"; crates/mu-tui/tests/arrange.rs:2497 — "matches!(effects.as_slice(), [Effect::SaveLayout { .. }]),"; crates/mu-tui/tests/arrange.rs:2546 — ".any(\|line\| line == "output as notices right of main, 25%"),"; crates/mu-tui/tests/arrange.rs:2559 — "assert_eq!(app.layout().lines(), DEFAULT[..4]);" |  | 8 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| No key leaves the mode | crates/mu-cli/tests/client.rs: no_key_leaves_the_mode | covered | pass | 8 |
| One key is enough | crates/mu-cli/tests/client.rs: one_key_is_enough | covered | pass | 8 |
| A wheel step is enough | crates/mu-cli/tests/client.rs: a_wheel_step_is_enough | covered | pass | 8 |
| The layer stays good | crates/mu-cli/tests/config_store.rs: the_layer_stays_good | covered | pass | 8 |
| A new configuration with a good keymap | crates/mu-cli/tests/client.rs: a_new_configuration_with_a_good_keymap | covered | pass | 8 |
| A layer sets the part of a pane | crates/mu-tui/tests/arrange.rs: a_layer_sets_the_part_of_a_pane | covered | pass | 8 |
| A layer changes one field of a part | crates/mu-tui/tests/arrange.rs: a_layer_changes_one_field_of_a_part | covered | pass | 8 |
| A layer changes the badge | crates/mu-tui/tests/arrange.rs: a_layer_changes_the_badge | covered | pass | 8 |
| A key name of the last row | crates/mu-tui/tests/arrange.rs: a_key_name_of_the_last_row | covered | pass | 8 |
| The label of the last row | crates/mu-tui/tests/arrange.rs: the_label_of_the_last_row | covered | pass | 8 |
| The text of a game keeps its color | crates/mu-tui/tests/arrange.rs: the_text_of_a_game_keeps_its_color | covered | pass | 8 |
| No background in arrange mode | crates/mu-cli/tests/client.rs: no_background_in_arrange_mode | covered | pass | 8 |
| A touch point | crates/mu-tui/tests/arrange.rs: a_touch_point | covered | pass | 8 |
| The large mark of the picked block | crates/mu-tui/tests/arrange.rs: the_large_mark_of_the_picked_block | covered | pass | 8 |
| The letters | crates/mu-tui/tests/arrange.rs: the_letters; crates/mu-tui/tests/arrange.rs: the_look_of_arrange_mode | covered | pass | 8 |
| Typing in arrange mode | crates/mu-tui/tests/arrange.rs: typing_in_arrange_mode | covered | pass | 8 |
| A drag to the right edge | crates/mu-tui/tests/arrange.rs: a_drag_to_the_right_edge | covered | pass | 8 |
| The part where the block lands | crates/mu-tui/tests/arrange.rs: the_part_where_the_block_lands | covered | pass | 8 |
| Ctrl+C quits in arrange mode | crates/mu-tui/tests/arrange.rs: ctrl_c_quits_in_arrange_mode | covered | pass | 8 |
| Ctrl+D quits in arrange mode | crates/mu-tui/tests/arrange.rs: ctrl_d_quits_in_arrange_mode | covered | pass | 8 |
| Another key cancels a quit in arrange mode | crates/mu-tui/tests/arrange.rs: another_key_cancels_a_quit_in_arrange_mode | covered | pass | 8 |
| The wheel does nothing in arrange mode | crates/mu-tui/tests/arrange.rs: the_wheel_does_nothing_in_arrange_mode | covered | pass | 8 |
| The key j places below | crates/mu-tui/tests/arrange.rs: the_key_j_places_below | covered | pass | 8 |
| An arrow key still moves | crates/mu-tui/tests/arrange.rs: an_arrow_key_still_moves | covered | pass | 8 |
| A rebound pick key moves the mark | crates/mu-tui/tests/arrange.rs: a_rebound_pick_key_moves_the_mark | covered | pass | 8 |
| The last row follows a rebind | crates/mu-tui/tests/arrange.rs: the_last_row_follows_a_rebind | covered | pass | 8 |
| The plus key | crates/mu-tui/tests/arrange.rs: the_plus_key | covered | pass | 8 |
| A movement letter is no mark | crates/mu-tui/tests/arrange.rs: a_movement_letter_is_no_mark | covered | pass | 8 |
| The mark of the eighth block | crates/mu-tui/tests/arrange.rs: the_mark_of_the_eighth_block | covered | pass | 8 |
| A pick slot bound to a wheel step | crates/mu-tui/tests/arrange.rs: a_pick_slot_bound_to_a_wheel_step | covered | pass | 8 |
| A part bound to a wheel step | crates/mu-tui/tests/arrange.rs: a_part_bound_to_a_wheel_step | covered | pass | 8 |
| A slot with no key | crates/mu-tui/tests/arrange.rs: a_slot_with_no_key | covered | pass | 8 |
| Past the neighbor on the left | crates/mu-tui/tests/arrange.rs: past_the_neighbor_on_the_left | covered | pass | 8 |
| The neighbor with the longer edge | crates/mu-tui/tests/arrange.rs: the_neighbor_with_the_longer_edge | partial | pass | 8 |
| Two neighbors with the same edge | crates/mu-tui/tests/arrange.rs: two_neighbors_with_the_same_edge | covered | pass | 8 |
| No neighbor on that side | crates/mu-tui/tests/arrange.rs: no_neighbor_on_that_side | covered | pass | 8 |
| A new block has no neighbor | crates/mu-tui/tests/arrange.rs: a_new_block_has_no_neighbor | covered | pass | 8 |
| The frame of the output | crates/mu-tui/tests/arrange.rs: the_frame_of_the_output | covered | pass | 8 |
| The frame of the picked pane | crates/mu-tui/tests/arrange.rs: the_frame_of_the_picked_pane | covered | pass | 8 |
| The frame of the second block | crates/mu-tui/tests/arrange.rs: the_frame_of_the_second_block | covered | pass | 8 |
| The frame below a title row | crates/mu-tui/tests/arrange.rs: the_frame_below_a_title_row | covered | pass | 8 |
| A pane of three rows has a frame | crates/mu-tui/tests/arrange.rs: a_pane_of_three_rows_has_a_frame | covered | pass | 8 |
| A pane of two rows has no frame | crates/mu-tui/tests/arrange.rs: a_pane_of_two_rows_has_no_frame | covered | pass | 8 |
| The frame goes away | crates/mu-tui/tests/arrange.rs: the_frame_goes_away | covered | pass | 8 |
| A line of a world | crates/mu-tui/tests/arrange.rs: a_line_of_a_world | covered | pass | 8 |
| A badge in a pane of one row | crates/mu-tui/tests/arrange.rs: a_badge_in_a_pane_of_one_row | covered | pass | 8 |
| A large mark | crates/mu-tui/tests/arrange.rs: a_large_mark | covered | pass | 8 |
| A large mark in six rows | crates/mu-tui/tests/arrange.rs: a_large_mark_in_six_rows | covered | pass | 8 |
| A badge one row short | crates/mu-tui/tests/arrange.rs: a_badge_one_row_short | covered | pass | 8 |
| A large mark in twelve columns | crates/mu-tui/tests/arrange.rs: a_large_mark_in_twelve_columns | covered | pass | 8 |
| A badge one column short | crates/mu-tui/tests/arrange.rs: a_badge_one_column_short | covered | pass | 8 |
| A badge in a small frame | crates/mu-tui/tests/arrange.rs: a_badge_in_a_small_frame | covered | pass | 8 |
| A mark of two characters | crates/mu-tui/tests/arrange.rs: a_mark_of_two_characters | covered | pass | 8 |
| A mark that is not ASCII | crates/mu-tui/tests/arrange.rs: a_mark_that_is_not_ascii | covered | pass | 8 |
| The badge of the picked block | crates/mu-tui/tests/arrange.rs: the_badge_of_the_picked_block | covered | pass | 8 |
| Two blocks of a stack | crates/mu-tui/tests/arrange.rs: two_blocks_of_a_stack; the_look_of_a_stack_in_arrange_mode | covered | pass | 8 |
| Marks of more than one character | crates/mu-tui/tests/arrange.rs: marks_of_more_than_one_character | covered | pass | 8 |
| Five panes | crates/mu-tui/tests/arrange.rs: five_panes | covered | pass | 8 |
| The seventh pane touches the first | crates/mu-tui/tests/arrange.rs: the_seventh_pane_touches_the_first | covered | pass | 8 |
| The seventh pane touches each color | crates/mu-tui/tests/arrange.rs: the_seventh_pane_touches_each_color | covered | pass | 8 |
| A click picks | crates/mu-tui/tests/arrange.rs: a_click_picks | covered | pass | 8 |
| A click on the picked pane | crates/mu-tui/tests/arrange.rs: a_click_on_the_picked_pane | covered | pass | 8 |
| A click on another pane | crates/mu-tui/tests/arrange.rs: a_click_on_another_pane | covered | pass | 8 |
| A click on a name of a stack | crates/mu-tui/tests/arrange.rs: a_click_on_a_name_of_a_stack | covered | pass | 8 |
| A click on a name below a rule | crates/mu-tui/tests/arrange.rs: a_click_on_a_name_below_a_rule | covered | pass | 8 |
| No arrow before a pick | crates/mu-tui/tests/arrange.rs: no_arrow_before_a_pick | covered | pass | 8 |
| The arrows of a pane with a frame | crates/mu-tui/tests/arrange.rs: the_arrows_of_a_pane_with_a_frame | covered | pass | 8 |
| The arrows of a pane of one row | crates/mu-tui/tests/arrange.rs: the_arrows_of_a_pane_of_one_row | covered | pass | 8 |
| The arrows of the picked pane | crates/mu-tui/tests/arrange.rs: the_arrows_of_the_picked_pane | covered | pass | 8 |
| The stack points | crates/mu-tui/tests/arrange.rs: the_stack_points | covered | pass | 8 |
| A pane with no room for the point | crates/mu-tui/tests/arrange.rs: a_pane_with_no_room_for_the_point | covered | pass | 8 |
| An arrow of another pane | crates/mu-tui/tests/arrange.rs: an_arrow_of_another_pane | covered | pass | 8 |
| A click on an arrow of the picked pane | crates/mu-tui/tests/arrange.rs: a_click_on_an_arrow_of_the_picked_pane | covered | pass | 8 |
| A stack point | crates/mu-tui/tests/arrange.rs: a_stack_point | covered | pass | 8 |
| The cell beside a point | crates/mu-tui/tests/arrange.rs: the_cell_beside_a_point | covered | pass | 8 |
| A cell beside two points | crates/mu-tui/tests/arrange.rs: a_cell_beside_two_points | covered | pass | 8 |
| A stack point that the rules refuse | crates/mu-tui/tests/arrange.rs: a_stack_point_that_the_rules_refuse | covered | pass | 8 |
| The mouse on an arrow | crates/mu-tui/tests/arrange.rs: the_mouse_on_an_arrow | covered | pass | 8 |
| The mouse moves away | crates/mu-tui/tests/arrange.rs: the_mouse_moves_away | covered | pass | 8 |
| The mouse on an arrow of the picked pane | crates/mu-tui/tests/arrange.rs: the_mouse_on_an_arrow_of_the_picked_pane | covered | pass | 8 |
| A drag of a divider in the mode | crates/mu-tui/tests/arrange.rs: a_drag_of_a_divider_in_the_mode | covered | pass | 8 |
| Enter saves the new size | crates/mu-tui/tests/arrange.rs: enter_saves_the_new_size | covered | pass | 8 |
| Undo takes the drag back | crates/mu-tui/tests/arrange.rs: undo_takes_the_drag_back | covered | pass | 8 |
| Esc restores the size | crates/mu-tui/tests/arrange.rs: esc_restores_the_size | covered | pass | 8 |
| The rule under the mouse in the mode | crates/mu-tui/tests/arrange.rs: the_rule_under_the_mouse_in_the_mode | covered | pass | 8 |
| Enter during a drag | crates/mu-tui/tests/arrange.rs: enter_during_a_drag | covered | pass | 8 |
| Esc during a drag | crates/mu-tui/tests/arrange.rs: esc_during_a_drag | covered | pass | 8 |
| The mode starts during a drag | crates/mu-tui/tests/arrange.rs: the_mode_starts_during_a_drag | covered | pass | 8 |
| The old layout does not come back | crates/mu-tui/tests/arrange.rs: the_old_layout_does_not_come_back | covered | pass | 8 |
| A late release saves nothing | crates/mu-tui/tests/arrange.rs: a_late_release_saves_nothing | covered | pass | 8 |
| Esc after such a start | crates/mu-tui/tests/arrange.rs: esc_after_such_a_start | covered | pass | 8 |
| The row with no pick | crates/mu-tui/tests/arrange.rs: the_row_with_no_pick | covered | pass | 8 |
| The row of a pick | crates/mu-tui/tests/arrange.rs: the_row_of_a_pick | covered | pass | 8 |
| The row of a second block | crates/mu-tui/tests/arrange.rs: the_row_of_a_second_block | covered | pass | 8 |
| A removed movement letter | crates/mu-tui/tests/arrange.rs: a_removed_movement_letter | covered | pass | 8 |
| The undo part | crates/mu-tui/tests/arrange.rs: the_undo_part | covered | pass | 8 |
| The list of blocks | crates/mu-tui/tests/arrange.rs: the_list_of_blocks | covered | pass | 8 |
| A new block | crates/mu-tui/tests/arrange.rs: a_new_block | covered | pass | 8 |
| A block of the list with no key | crates/mu-tui/tests/arrange.rs: a_block_of_the_list_with_no_key | covered | pass | 8 |
| The reason of a refused change | crates/mu-tui/tests/arrange.rs: the_reason_of_a_refused_change | covered | pass | 8 |
| A narrow screen with no pick | crates/mu-tui/tests/arrange.rs: a_narrow_screen_with_no_pick | covered | pass | 8 |
| A narrow screen with a pick | crates/mu-tui/tests/arrange.rs: a_narrow_screen_with_a_pick | covered | pass | 8 |
| The row at its own width | crates/mu-tui/tests/arrange.rs: the_row_at_its_own_width | covered | pass | 8 |
| One column under the width of the row | crates/mu-tui/tests/arrange.rs: one_column_under_the_width_of_the_row | covered | pass | 8 |
| The undo part goes first | crates/mu-tui/tests/arrange.rs: the_undo_part_goes_first | covered | pass | 8 |
| A click on save | crates/mu-tui/tests/arrange.rs: a_click_on_save | covered | pass | 8 |
| A click on cancel | crates/mu-tui/tests/arrange.rs: a_click_on_cancel | covered | pass | 8 |
| A click on undo | crates/mu-tui/tests/arrange.rs: a_click_on_undo | covered | pass | 8 |
| Add with the mouse alone | crates/mu-tui/tests/arrange.rs: add_with_the_mouse_alone | covered | pass | 8 |
| A click on one key of a part | crates/mu-tui/tests/arrange.rs: a_click_on_one_key_of_a_part | covered | pass | 8 |
| A click on a word with no entry | crates/mu-tui/tests/arrange.rs: a_click_on_a_word_with_no_entry | covered | pass | 8 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate arrange-mode --strict` (round 8)
- exit 0: `cargo nextest run -p mu-config --test theme --locked` (round 8)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'binary(keymap) + test(a_slot_is_in_its_range)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'binary(keymap) + binary(arrange) + binary(app)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked` (round 8)
- exit 0: `mise run deny && cargo nextest run -p mu-cli --test workspace_boundary --locked` (round 8)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'binary(arrange) + test(the_next_color_wraps_to_the_first)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(the_look_of)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(leaves_the_mode) + test(one_key_is_enough) + test(a_wheel_step_is_enough) + test(a_new_configuration_with_a_good_keymap) + test(no_background_in_arrange_mode) + test(the_layer_stays_good)'` (round 8)
- exit 0: `mise run lint:changes` (round 8)
- exit 0: `mise run check` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_new_configuration_with_a_good_keymap)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_wheel_step_is_enough)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_background_in_arrange_mode)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_key_leaves_the_mode)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=one_key_is_enough)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_layer_stays_good)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_badge_in_a_pane_of_one_row)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_badge_in_a_small_frame)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_badge_one_column_short)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_badge_one_row_short)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_block_of_the_list_with_no_key)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_cell_beside_two_points)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_on_a_name_below_a_rule)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_on_a_name_of_a_stack)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_on_a_word_with_no_entry)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_on_an_arrow_of_the_picked_pane)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_on_another_pane)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_on_cancel)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_on_one_key_of_a_part)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_on_save)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_on_the_picked_pane)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_on_undo)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_click_picks)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_drag_of_a_divider_in_the_mode)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_drag_to_the_right_edge)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_key_during_a_drag_of_a_border_in_the_mode)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_key_name_of_the_last_row)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_large_mark)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_large_mark_in_six_rows)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_large_mark_in_twelve_columns)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_late_release_saves_nothing)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_layer_changes_one_field_of_a_part)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_layer_changes_the_badge)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_layer_sets_the_part_of_a_pane)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_line_of_a_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_mark_of_two_characters)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_mark_that_is_not_ascii)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_movement_letter_is_no_mark)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_narrow_screen_with_a_pick)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_narrow_screen_with_no_pick)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_new_block)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_new_block_has_no_neighbor)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_pane_of_three_rows_has_a_frame)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_pane_of_two_rows_has_no_frame)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_pane_with_no_room_for_the_point)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_part_bound_to_a_wheel_step)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_pick_slot_bound_to_a_wheel_step)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_press_in_a_pane_and_a_release_on_its_title_row)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_press_on_a_point_and_a_release_in_its_pane)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_press_on_a_point_and_a_release_on_the_title_row)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_rebound_pick_key_moves_the_mark)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_removed_movement_letter)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_size_key_at_the_limit_is_no_step_of_the_undo_list)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_slot_with_no_key)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_stack_point)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_stack_point_that_the_rules_refuse)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_touch_point)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=add_with_the_mouse_alone)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_arrow_key_still_moves)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_arrow_of_another_pane)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=another_key_cancels_a_quit_in_arrange_mode)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=ctrl_c_quits_in_arrange_mode)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=ctrl_d_quits_in_arrange_mode)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=enter_during_a_drag)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=enter_saves_the_new_size)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=esc_after_such_a_start)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=esc_during_a_drag)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=esc_restores_the_size)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=five_panes)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=marks_of_more_than_one_character)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=no_arrow_before_a_pick)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=no_neighbor_on_that_side)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=one_column_under_the_width_of_the_row)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=past_the_neighbor_on_the_left)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_arrows_of_a_pane_of_one_row)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_arrows_of_a_pane_with_a_frame)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_arrows_of_the_picked_pane)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_badge_in_front_of_the_picked_block_of_a_stack)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_badge_in_front_of_the_second_block_of_a_stack)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_badge_of_the_picked_block)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_cell_beside_a_point)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_frame_below_a_title_row)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_frame_goes_away)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_frame_of_the_output)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_frame_of_the_picked_pane)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_frame_of_the_second_block)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_key_j_places_below)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_label_of_the_last_row)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_large_mark_of_the_picked_block)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_last_row_follows_a_rebind)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_letters)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_list_of_blocks)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_look_of_a_stack_in_arrange_mode)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_look_of_arrange_mode)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_mark_of_the_eighth_block)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_mode_starts_during_a_drag)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_mouse_moves_away)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_mouse_on_an_arrow)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_mouse_on_an_arrow_of_the_picked_pane)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_neighbor_with_the_longer_edge)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_old_layout_does_not_come_back)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_part_where_the_block_lands)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_plus_key)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_reason_of_a_refused_change)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_at_its_own_width)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_of_a_pick)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_of_a_second_block)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_with_no_pick)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_rule_under_the_mouse_in_the_mode)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_seventh_pane_touches_each_color)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_seventh_pane_touches_the_first)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_stack_points)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_text_of_a_game_keeps_its_color)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_undo_part)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_undo_part_goes_first)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_wheel_does_nothing_in_arrange_mode)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=two_blocks_of_a_stack)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=two_neighbors_with_the_same_edge)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=typing_in_arrange_mode)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=undo_takes_the_drag_back)'` (round 8)

## Dropped

None.

## Lens notes

- verify: one_key_is_enough reads the screen for no warning right after the greeting. The wait proves the state: mu client fetches the configuration before it makes the core (crates/mu-cli/src/client.rs:170-171), and Model::new runs configure before the first frame (crates/mu-tui/src/model.rs:146-147), so a wrong warning would already show. The fix of R-17 holds.
- verify: a_new_configuration_with_a_good_keymap waits for the notice of clients/devices/laptop.toml. That notice comes in the same reply as the new bindings (crates/mu-model/src/configure.rs:44-57), and the model runs configure on the snapshot that shows it (crates/mu-tui/src/model.rs:221-227), so the wait proves the new keymap in the client.
- verify: Each read check of tasks.md holds at head: client.md (pane color and badge, 256 colors, a binding replaces its default, the three entries that leave and the refused table), tui-style.md, client-chrome.md, commands.md (both checks), layouts.md (both checks), glossary.md and terminal-client.mdx.
- verify: D10 and I5 hold: crates/mu-tui/src/config.rs builds the arrange keymap, checks keys_of and wheel_of of the three entries, keeps Keymap::arrange() and warns with Model::say, for each configuration. The test of I5 exists.
- verify: The tests of a layer in crates/mu-tui/tests/arrange.rs (laptop_set) put the field into the theme map of the reply, which is what the server sends after its merge of the layers. The merge on the server is generic code that this change does not touch, and the reply still runs through Theme::from_reply, Part::named and the draw of the client, so the THEN of each scenario rests on the code of the change.
- verify: The tests of the arrange parts read the built-in theme through support::builtin_theme, which calls mu_config::theme::Theme::builtin, and compare with literal colors (BLUE, YELLOW, GRAY), so they are no tautology.
- verify: no_background_in_arrange_mode waits for row 24 to show the label of the pick. A frame writes its changed cells in the order of the buffer, so the rows above are written before row 24 of the same frame, and the wait proves the screen of the pick in the parser of the test.
- verify: Batch 3: the read checks of tasks.md belong to batch 1, and apply.json lists no open task.
- verify: unlisted-edge: the picked block and the second block in one stack pane. The pane gets the heavy frame (PaneState::Picked wins), and no scenario says which frame it gets.
- verify: The tests of this batch are synchronous updates on a Client and a TestBackend buffer. They rely on no wait, so no unproven-wait applies.
- verify: Prior rows R-19, R-20, R-21, R-27, R-28 and R-29 of this batch's requirements are fixed at head: a press on a touch point starts a block drag (arrange.rs:699), and no_neighbor_on_that_side and a_new_block_has_no_neighbor now assert the words of the reason.
- verify: unlisted-edge: a pane whose block in front has no mark, because its slot has no key and no wheel step, shows no stack point while a block is picked (points_of needs view.mark, arrange_view.rs:684). No scenario covers this, and Not covered of design.md lists only a pane with no room for the point.
- verify: The stack-point rule 'IF that cell is on the frame ... THEN the pane SHALL show no stack point' is in the code (arrange_view.rs:691-698), but no test puts the cell of a point on a frame. The scenario of the requirement tests only a cell outside the pane, so no grade is lowered.
- verify: The requirement 'The touch point under the mouse lights' also lights a point when the mouse is on a cell beside it (with_hits, arrange_view.rs:647). Each hover test puts the mouse on the point itself. No scenario names the cell beside, so no grade is lowered.
- verify: No test in this batch relies on a wait: each test drives the model synchronously through update and draw.
- verify: Each row of prior.json that belongs to this batch (R-22, R-23, R-30, R-31, R-33, R-34, R-37, R-38) was read at head. Its defect is gone, so no finding raises it again.
- verify: unlisted-edge: a key of the mode during a drag of a border in the mode. end_border_drag (crates/mu-tui/src/arrange.rs:742), from the head commit, ends the drag as a release does, so the border stops following the mouse while the button is still down. No scenario covers it and Not covered of design.md lists only a key during a drag of a block. The result keeps the undo list in order, and no stated scenario gives a wrong result on it.
- verify: unlisted-edge: the reason of a refused change wider than the screen, for example the new-block reason with a block id of ID_MAX characters at 80 columns. row_of (crates/mu-tui/src/arrange_view.rs:500) returns the reason row before the fit, so the buffer cuts it at the edge. The fit sentence speaks of parts, and the reason row has none.
- verify: the_old_layout_does_not_come_back still holds its THEN if the drag end in Model::start_arrange (arrange.rs:559-564) is removed, because end_border_drag ends the drag at the key a. The other three scenario tests of the requirement fail on that removal: the_mode_starts_during_a_drag (no save at Alt+L), esc_after_such_a_start (Esc restores 55) and a_late_release_saves_nothing (the drag report at column 30 moves the divider). So the requirement keeps a test that fails without its code.
- verify: Batch 5 reads no read check of tasks.md, as the batch rules say. All tasks of apply.json are done.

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
| R-17 | 4 | 5 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",6302] | resolved | resolved in round 5 from fixed b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  | severity? should-fix 0.74 | In one_key_is_enough, the check that no warning names keys.arrange runs while arrange mode is on. The mode draws a frame over the outer cells of each pane, so a warning line in the output pane starts with a frame character or sits under the bottom rule. is_warning(row.trim_start()) then cannot match. The assertion passes even when the client warns about a good keymap, for example with the `if refused` guard removed so that the warning always shows. The scenario's THEN 'the screen shows no warning line that contains keys.arrange' is not tested for this input. |
| R-18 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-theme/spec.md","Requirement: An arrange part adds to the style under it"],"`arrange-badge` SHALL add to the part of the pane for a badge, `arrange-picked` for the mark of the picked block"] | resolved | resolved in round 5 from fixed b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  | severity? should-fix 0.60 | arrange-picked goes to the mark of the pane that holds the picked block, not to the mark of the picked block. Pick a block behind the front of a stack: its title-row mark gets no arrange-picked, and the large mark or badge of the unpicked front block gets it. |
| R-19 | 4 | 5 | blocker | in-change | unmet-requirement | ["path","crates/mu-tui/src/arrange.rs",683] | resolved | resolved in round 5 from fixed b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | A drag that starts on a hit cell of a touch point moves no block. While a block is picked, a press on the stack point or an arrow of a pane, or on a cell beside one, sets no block drag, because the drag block is taken only for Hit::Pane. The release in another pane then falls to the catch-all arm, which ends the drag. Input: pick `a` in the layout `default`, press on the stack point of the output, drag onto the editor and release: the layout does not change. The requirement and D7 ('in another pane: the drop of a drag') both say that the block of the pressed pane moves. |
| R-20 | 4 | 5 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/arrange.rs",398] | resolved | resolved in round 5 from fixed b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  | severity? should-fix 0.64 | no_neighbor_on_that_side passes with the reason removed. The pick stays after the refused move, so with no message the last row is the pick row ` C notices  h/j/k/l move ...`. Its label already contains `notices`, so the assertion holds without the reason that the requirement asks for. |
| R-21 | 4 | 5 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/arrange.rs",410] | resolved | resolved in round 5 from fixed b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | a_new_block_has_no_neighbor passes with the reason removed. The new block stays picked after `j`, so with no message the last row is ` F statusline  mark onto · esc drop`. Its label holds `statusline`, so the assertion does not depend on the reason. |
| R-22 | 4 | 5 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/arrange.rs",2187] | resolved | resolved in round 5 from fixed b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | The test the_mouse_on_an_arrow asserts that the hovered ▼ at column 28, row 19 is reversed. That cell lies inside the landing area, the rows 15 to 19 and the columns 1 to 55. draw_arrange patches arrange-drop (reverse) over the whole landing after it draws the points. So the assertion still passes if the draw gives the lit point arrange-touch and not arrange-touch-active. No other test reads the style of a lit point outside a landing area. The part of the requirement that adds arrange-touch-active to the point under the mouse has no test that fails without it. |
| R-23 | 4 | 5 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/arrange.rs",2176] | resolved | resolved in round 5 from fixed b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | In a_pane_with_no_room_for_the_point, the pane side spans the columns 71 to 80, and the badge CTRL+B spans 72 to 79. So the cell of the stack point would be column 81, off the 80-column screen. If the inside check of points_of is removed, Buffer::set_stringn clips the write at the right edge, and find_in reads only the columns of side, so the test still passes. The property test a_click_on_each_shown_point_acts_on_it does not use this layout, and the_overlay_stays_inside_each_pane does not read the points. The scenario 'A pane with no room for the point' therefore has no test that fails without the behavior. The rule for a cell on the frame is untested too. |
| R-24 | 4 | 5 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/arrange.rs",2733] | resolved | resolved in round 5 from fixed b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | a_late_release_saves_nothing still passes with the end of the drag in Model::start_arrange (arrange.rs:555-560) removed. The forget_press in arrange_save drops the drag at Enter anyway, so the late drag and release outside the mode find no drag. The test never sends a mouse report while the mode is on, which is the case where a drag kept across the start would go on. |
| R-25 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An arrange keymap with no key to leave the mode is refused"] | resolved | resolved in round 5 from fixed b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | the requirement 'An arrange keymap with no key to leave the mode is refused' is PARTIAL: The code holds for the whole requirement, but the scenario 'One key is enough' has no test that fails without its behaviour. Its only test, one_key_is_enough, checks for no warning line while arrange mode is on. There the frame covers the first column of each pane, so the check cannot fail (ver-1). The other four scenarios are covered. |
| R-26 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An arrange part adds to the style under it"] | resolved | resolved in round 5 from fixed b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | the requirement 'An arrange part adds to the style under it' is PARTIAL: The sentence says "arrange-picked for the mark of the picked block". Input: the layout with `output as notices with main`, arrange mode on, press b to pick notices, which sits behind main. The title-row mark B of notices gets no arrange-picked (view.rs:850), and the large mark A of main, which is not picked, gets it (view.rs:831, because the pane state is Picked for any block of the pane). The other parts of the sentence hold and their scenarios are tested. |
| R-27 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Arrange mode moves a block with a drag"] | resolved | resolved in round 5 from fixed b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | the requirement 'Arrange mode moves a block with a drag' is PARTIAL: The sentence 'a drag that starts in a block, off a border that a drag can move, and ends on another block SHALL move the first block' fails for a press on a hit cell of a touch point: after a pick, a drag from the stack point of one pane to another pane moves nothing (ver-1). Both scenarios hold and are tested. |
| R-28 | 4 | 8 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A movement key moves a picked block past its neighbor"] | fixed | 9c0f15a59ff6a9f1c23123479ae73d186dc8c96c | 8 |  |  | the requirement 'A movement key moves a picked block past its neighbor' is PARTIAL: The code holds. The scenario 'No neighbor on that side' has no test that fails without the reason: the label of the kept pick also contains `notices` (ver-2). |
| R-29 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A new block needs a second block"] | resolved | resolved in round 5 from fixed b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | the requirement 'A new block needs a second block' is PARTIAL: The code holds. The scenario 'A new block has no neighbor' has no test that fails without the reason: the label of the new pick also contains `statusline` (ver-3). |
| R-30 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A picked block shows a stack point on each other pane"] | resolved | resolved in round 5 from fixed b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | the requirement 'A picked block shows a stack point on each other pane' is PARTIAL: The code holds the requirement. But the only test of the scenario 'A pane with no room for the point' still passes when the inside check of points_of is removed: the cell of the point is column 81, off the screen, and the buffer clips the write (ver-2). |
| R-31 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The touch point under the mouse lights"] | resolved | resolved in round 5 from fixed b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | the requirement 'The touch point under the mouse lights' is PARTIAL: The code holds the requirement. But in 'The mouse on an arrow', the reversed ▼ lies inside the landing area, which arrange-drop also reverses. So no test fails if the lit point gets arrange-touch and not arrange-touch-active (ver-1). |
| R-32 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The start of arrange mode ends a drag of a border"] | resolved | resolved in round 5 from fixed b2ba15691d072ac88f49b15af3d3f94499a81082 | 4 |  |  | the requirement 'The start of arrange mode ends a drag of a border' is PARTIAL: The code holds, but the only test of the scenario "A late release saves nothing" passes with the end of the drag in start_arrange removed, because arrange_save drops the drag at Enter (ver-1). No test sends a mouse report while the mode is on after such a start, so the sentence "A later report of the mouse SHALL NOT go on with the drag." has no test that fails without it. |
| R-33 | 5 | 7 | blocker | in-change | unmet-requirement | ["artifact",["design.md","D7: Touch points and clicks"],"in the same pane, and not on one point: a click on the pane, which picks, changes the pick or ends it"] | resolved | resolved in round 7 from fixed 0eb8c58f81488fcf10781b1f0909ce9f1d62a5be | 6 |  | severity? should-fix 0.84 | A press on a touch point and a release on a cell of the same pane that is not a point is no click on the pane. The arm of the fix for R-19 sends it to arrange_drop, which refuses the press's own pane (drop_target) and ends the drag. So nothing happens. D7 says that a release in the same pane, not on one point, is a click on the pane, and design.md records no deviation. The behaviour was the same before the fix, but the line changed for it. |
| R-34 | 6 | 7 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/arrange.rs",2391] | resolved | resolved in round 7 from fixed 0eb8c58f81488fcf10781b1f0909ce9f1d62a5be | 6 |  | severity? should-fix 0.60 | a_stack_point_that_the_rules_refuse still passes with the reason removed. A refused change keeps the pick, so with no message the last row is the pick row ` C editor  h/j/k/l move ...`. Its label holds `editor` and no `ARRANGE`, so the assertion does not depend on the reason that the requirement asks for. |
| R-35 | 6 | 7 | should-fix | in-change | drift | ["artifact",["design.md","D4: The frame, the badge and the large mark"],"For the picked block those two cells hold `\\u2503`, and for the second block `\\u2551`, so a pane with no frame also shows its state by a shape."] | resolved | resolved in round 7 from fixed 0eb8c58f81488fcf10781b1f0909ce9f1d62a5be | 6 |  |  | D4 gives the bars of the second block to its own badge, but draw_mark gives the double bars to the badge of the block in front of the pane of the second block. Name a block behind the front of a stack as the second block in a pane small enough for a badge: the badge of the front block, which is not the second block, shows the double bars. The fix of R-18 made the heavy bars follow mark.picked, but the double bars still follow the state of the pane. design.md records no deviation. |
| R-36 | 6 | 7 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The letters"] | refuted | The two tests of the row ran alone with exit code 0 in the runs file of round 6: the_letters and the_look_of_arrange_mode. The row also names the snapshot file of the second test, which is a file and not a test, so no run can name it. |  |  |  | covered row 'The letters' has no verification run |
| R-37 | 6 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A click in arrange mode picks a block"] | resolved | resolved in round 7 from fixed 0eb8c58f81488fcf10781b1f0909ce9f1d62a5be | 6 |  |  | the requirement 'A click in arrange mode picks a block' is PARTIAL: The sentence says "WHEN the user presses and releases the left button in one pane in arrange mode, off a touch point, the client SHALL pick the block in front of that pane." Input: the layout default, 80 by 24, arrange mode on, press at column 10 of row 10 in main and release at column 60 of row 2, the title row of main. The release is Hit::Title, so arrange_release sends it to arrange_drop, which refuses the own pane, and no block is picked (ver-1). The five scenarios hold and are tested. |
| R-38 | 6 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A click on a touch point moves the picked block"] | resolved | resolved in round 7 from fixed 0eb8c58f81488fcf10781b1f0909ce9f1d62a5be | 6 |  |  | the requirement 'A click on a touch point moves the picked block' is PARTIAL: The code holds the requirement. But the only test of the scenario 'A stack point that the rules refuse' passes with the reason removed: the refused change keeps the pick, and the pick row ` C editor ...` also contains `editor` and no `ARRANGE` (ver-2). The other five scenarios are covered. |
| R-39 | 8 | 8 | blocker | in-change | unmet-requirement | ["path","crates/mu-tui/src/arrange_view.rs",466] | fixed | 9c0f15a59ff6a9f1c23123479ae73d186dc8c96c | 8 |  | severity? should-fix 0.67 | The row of a pick and the row of a new block always hold the part `mark onto`, even when no pick entry has a key or a wheel step. The requirement says that such a part is left out. The code already does this for `mark pick`, which it builds only when a slot has a key. Input: `[keys.arrange]` binds each of the 22 default mark letters to `none`, and the user clicks a pane to pick it. The last row shows `mark onto`, but no key can name a second block. |
| R-40 | 8 | 8 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/arrange.rs",374] | fixed | 9c0f15a59ff6a9f1c23123479ae73d186dc8c96c | 8 |  |  | the_neighbor_with_the_longer_edge still passes when the comparison of the cell count is removed from `neighbor`. The tabs (slot 1) touch main (slot 2, 55 cells) and notices (slot 3, 24 cells) below them. The tie-break on the lower slot also picks main. So no test fails if the neighbor is chosen by slot alone. The scenario uses the same layout, so it cannot tell the two rules apart either. |
| R-41 | 8 | 8 | should-fix | in-change | drift | ["artifact",["design.md","Not covered"],"the code keeps what a mark key does there today: the row says that the block is not in the list."] | fixed | 9c0f15a59ff6a9f1c23123479ae73d186dc8c96c | 8 |  |  | design.md says that a click on a pane while the list of arrange-add shows keeps what a mark key does: the row says that the block is not in the list. The code does something else. arrange_release sends that click to Arrange::click, which closes the list and picks the block of the pane. A mark key in the same state sets the message instead (Arrange::pick, arrange.rs:376-383). design.md records no deviation. |
| R-42 | 8 | 8 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A wheel step names a mark or a part that has no key"] | fixed | 9c0f15a59ff6a9f1c23123479ae73d186dc8c96c | 8 |  |  | the requirement 'A wheel step names a mark or a part that has no key' is PARTIAL: The sentence says "A part whose entries have neither SHALL be left out." Input: `[keys.arrange]` binds each of the 22 default mark letters to `none`, and the user clicks a pane to pick its block. The last row still shows the part `mark onto`, though no pick entry has a key or a wheel step (ver-1). The code does leave out `mark pick` in that case. The wheel-step mark and the wheel-step part hold, and both scenarios are tested. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Changed-20261221-121306.852.yaml | cedc864332c7bc21b2d610fcd72d4c2982e87ffe | sha256:0ac54d806eff16d60aaaf71e5f9cc40c350ebad1a82dd034967087512e1ea984 |
| Cargo.lock | 210ab7a54ff4b8677787e60aa3ddc6db5c023080 | sha256:03b11780fa6a8dfb74b2c23e94bc40100c1f9520bc5e3cd7b18edbb6eb358e46 |
| Cargo.toml | 35cf52f56bcd981afe0658ff43936e26463d02d1 | sha256:189258508cae8bbbdc91a77f9e9fe7426327c5181e7b41405ebfb65d3fcba5fd |
| crates/mu-cli/tests/client.rs | e09efb7781c6e81bbf92a623d83537b58fda2d58 | sha256:8ed23bd48e5ed5e69e17a8cbaff578321f18025985c421e500c8e9ccfc7b5b62 |
| crates/mu-cli/tests/config_store.rs | 7d90496e2121d485ad51ef58fa541999a01fa4a6 | sha256:2b741db3494cb2be7ce7cbca612ab8c8c58da99b2665566f514a0a289abf6eac |
| crates/mu-cli/tests/workspace_boundary.rs | e6a0d93cdcdf52323d76e34d73fde412597c8ad9 | sha256:49178934f6c428e4b5133578e25747f221684864100e9d420d942104a89a6911 |
| crates/mu-config/src/entries.rs | 9a8ae08a56b547533aac6f3ffb05b5bb1189e074 | sha256:171ceefe305e9b42b1f15dd34d3d947a8385b4bb550f5c27c7ff318f94d0ddb9 |
| crates/mu-config/src/lib.rs | a0fb163935f5976dc8bc85dd7f471bde0a0d1c2c | sha256:6df747c01785fae850dd519183e55fcdce47a65adf23b3b0814977ef92caed28 |
| crates/mu-config/src/theme.rs | ee4e2ed91897aca183e4021020184d03848fa2b0 | sha256:df4ee5da8169bd28ef2598b73be514bc3c4b156939340bb0c1e6613eb5c16e19 |
| crates/mu-config/tests/theme.rs | b77ec4de70af9b5bd0876fd34af995c35bb37b04 | sha256:ceb12bf6d684817e46c3a2d3f8058972682826e2639edf3f8eec0fe193490ab1 |
| crates/mu-tui/Cargo.toml | f34776602b7224904a30ff510f741e7f355a72cf | sha256:332839472a54d6cc868ce94eb60530249fc8e3d4855ef83e2e2c1b869450214e |
| crates/mu-tui/src/arrange.rs | 494745d292b2105442f0ab3ff7abb5dc0f87ccc6 | sha256:652f551bcd50104df9c6e2e7496abf82f22470f31fbad7ff48d29aff296aec56 |
| crates/mu-tui/src/arrange_view.rs | 0285230216273bb7395acdd5062dedb2178d646c | sha256:5a214cae665276aa5a05b0fc78aa144e7299271966ea96d0596ee8d0109329fa |
| crates/mu-tui/src/config.rs | 55844b6e57806dba47dad52f5a48dad73f759283 | sha256:c947913ef50e12d065405edbc21486fb7ff55fd1ee2afb60208d9305aa14d7ad |
| crates/mu-tui/src/geometry.rs | 4d7392f6566e7b483cc4ac768f35299c4dbb2200 | sha256:3b9d7eb93478c67300689e2f784c4a36ed17e522d4b77327a57f0e9463877847 |
| crates/mu-tui/src/keymap.rs | eb406fb25b8984fc436ba7d7fef6e80eaff72047 | sha256:40667ebd1b6481f1d3b60157cf7857eff4c5b61ac436f0d0dfc03c368940247a |
| crates/mu-tui/src/lib.rs | ea4b34e4862dd5fceefc0744cf6e598c03fd07eb | sha256:fed89a28dd423dd1215a957d7513503b644acfe46d7eff6fa46130953fdd576b |
| crates/mu-tui/src/model/edits.rs | 34065e35dfb0a8ea0c395629b4060207209c254e | sha256:4404d84d915f79c7de11f9ec7dd83d0190e752f797256019a963bd056ba6e9cf |
| crates/mu-tui/src/pane.rs | 5d592998b641b8fa5438bf4af0ef30f887a564ba | sha256:c8327b9c93886196c8add4d456d049bb513b98d0392417ecc01a07ef192b2b9b |
| crates/mu-tui/src/probe.rs | a5d3356e2f572a89443ba871eaf841d7dfbd023b | sha256:62582926acac6305cbfa4f3d08bc4f10831564b660c0b8f3ed448d789bfb08e6 |
| crates/mu-tui/src/registry.rs | 6c16f44dd0e4aa801ba2daccf35ad0afe15675d9 | sha256:565e9f15926ea85a53abd02f8c2885c4280bde846fef5a9b1cd02a53a04f988f |
| crates/mu-tui/src/update.rs | d34c6067c92c4d37933597f7d8fb094d648e175b | sha256:a0116176ffd79d4a3f4ed861bd203e242be3052aa0b27fc67ac2a42145a46de9 |
| crates/mu-tui/src/view.rs | 0e86a432fef9cb2765348cbf8dc4e6b5710d208d | sha256:badcc317c339e8a26072d80117da8f15d3fa3ad9a7f333dd24b7e27b78f94619 |
| crates/mu-tui/tests/arrange.proptest-regressions | 2d68e5b238b5c74f618d7200413f4a853cc35c57 | sha256:dd72202f72b493c08c4c70f2d0acd9239d8aad0fa671ef55230c35bae73d2f8a |
| crates/mu-tui/tests/arrange.rs | d8de86ca65c7734221d6b741cff3f9ae50c0fd55 | sha256:da53438c261f527eae92ace308ebd7911683855f89926d1feb7484c21dbae5f4 |
| crates/mu-tui/tests/keymap.rs | 943dbc2d3742bd4b7f97e432e2967d6281b6b474 | sha256:cca675357d514d2fc0be25a870aea8d87d80a78b52c9825a2d5ccfaafbee1b66 |
| crates/mu-tui/tests/snapshots/arrange__the_look_of_a_pick.snap | 0ad9c77e3c5579c112c9e2a81ab8419183c5f4a3 | sha256:211b1cd24ef6e35dd16476ebb3ca6480aae5043ddf0242e0b81a6e4937e63c73 |
| crates/mu-tui/tests/snapshots/arrange__the_look_of_a_second_block.snap | ad7b3ce3fcc87c3007288d0a401481d99dbe2f2e | sha256:eb8d76f15a7db40a4257954736c3e3d3d5c5cb4e35a93641a39a24adf4c24fa4 |
| crates/mu-tui/tests/snapshots/arrange__the_look_of_a_stack_in_arrange_mode.snap | f52cb1d99974fa481a72277bdcbaca2fd560d31a | sha256:5470ea23a31e9d9175598100283cda5ea84e11b9e614ec2ba28ac68b2a5795fb |
| crates/mu-tui/tests/snapshots/arrange__the_look_of_arrange_mode.snap | 3a478efbf9971efbe2773ee4b8222576c0814f9b | sha256:35bae0a8688521782e3cb8b6a398230ac1415aca744dd5f5d40558ff7939cda0 |
| crates/mu-tui/tests/snapshots/arrange__the_look_of_the_list_of_blocks.snap | b86937e1fb8e3c31e95cd2fdec1e1d41f121d3ef | sha256:09eda102209e63beee801b639d95d37c914c76e054a102b78ba750b1caa7dc12 |
| deny.toml | e5b9e7c97194728d424f3c27d617b5a1651dc876 | sha256:4eb43fc981be178aaed3ec9a790d3a3fb26fda925237aea6649616a0ef1fbff4 |
| docs/src/content/docs/architecture/terminal-client.mdx | 188d4a9b2efe6874721100ccf1aa2aadbcffa39f | sha256:84f4709f8320830949d3331304a7b90f10fc02bb90d8b15be42eca84a2cc94db |
| docs/src/content/docs/contributing/tui-style.md | 98d70d143ccaabe5717cb76054939ce204131ed7 | sha256:0a914bf649fca8abf9211d426542537857234b5b6e0938a92c87e51837accede |
| docs/src/content/docs/decisions/client-chrome.md | 7eadffa29389ef5632325d1775c79e931828727b | sha256:b0bfc8e97a5fc480efb9c712f6f989ce5133a3b019d020ccd104aef9b3970c99 |
| docs/src/content/docs/glossary.md | b67e74d8a5cd5c498f0d3d00714d1427b392c0ff | sha256:860276c592470c19abffbf26f864bbc61199c6d3901251cb7b99454eaf35c74b |
| docs/src/content/docs/guides/client.md | f856fdfdedc44b44c49cb818167000678d074bf5 | sha256:6204d34e5ab3b31f22bae9f4ecdd2ae5ac5b1af1eab68d2475ded621dcb573b5 |
| docs/src/content/docs/guides/commands.md | 53dbd54d2a99ffdbb3c62fac7c9f03ff77e58c70 | sha256:f69479f09ec845de6e816f02c9cf9bee2b1c46d4c494f2a1ab7292841c9dd806 |
| docs/src/content/docs/guides/layouts.md | 75bf0b189218b26bdc4b94fa25999402fd98e8db | sha256:879b530c9757bc49700bcb750bc1496671adcf3d892b3a5ca9f50e78950da8e6 |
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
