---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-25T17:23:49+00:00
head: 455a9b32a5ca1549162db3af169dad519d10d94a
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
| R-11 | verify | blocker | in-change | On a terminal that draws an ambiguous character two cells wide, the text of a row with the source bar does not start in the second column. The buffer gives the glyph one cell, so the diff gives the text cell directly after it, and the backend writes that cell with no cursor move. The cursor of that terminal is already in the third column, so the text starts there. The scenario `A terminal with wide glyphs` asks for the second column. Its test reads a TestBackend buffer, which holds no terminal widths, so it cannot see this. | crates/mu-tui/src/view.rs:1153 — "cell.set_char(status.glyph()).set_style(style);" | When the profile gives the glyph more than one cell, make the output move the cursor to the second column before it writes the next cell of the row. Add a test on the bytes that the real backend writes for a notice row with a profile of two cells. If the owner accepts the shift, as A4 of explore.md does, change the scenario and the sentence on the style page to say so. |  | severity? should-fix 0.76 | wrong-behaviour |
| R-12 | verify | blocker | in-change | `a_press_on_the_column_of_a_prompt` does not press the row of the prompt. It presses row 3 of the screen, directly below the line `hello`. The pane draws a prompt on its last row, which is row 19 in this layout. Row 3 is empty, so `PaneState::position` gives none because no drawn row has that y. The test passes also if the status column of a prompt starts a selection. | crates/mu-tui/tests/status_column.rs:409 — "let effects = drag(&mut app, (0, FIRST + 1), (3, FIRST));" | Press the status column of row 19, and first assert that this row shows `HP: 10>`. Make sure that the test fails when `position` gives a position for `Drawn::Unfinished`. |  |  | false-test |
| R-14 | verify | blocker | in-change | the requirement 'Each output pane has a status column' is PARTIAL: The scenario `A terminal with wide glyphs` says "the text starts in the second column". Input with the wrong result: a notice on a terminal that draws U+258E two cells wide. The client writes the glyph and then the text with no cursor move, so the text starts in the third column (ver-1). The test reads only the buffer. The other three scenarios hold and have tests. | review > requirement — "Each output pane has a status column" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-15 | verify | blocker | in-change | the requirement 'A cell of the status column maps to the start of its row' is PARTIAL: The code holds for each scenario. The scenario `The status column of a prompt` has no test that fails without its behavior: its test presses the empty row 3, and the prompt is on row 19 (ver-2). The other three scenarios have tests. | review > requirement — "A cell of the status column maps to the start of its row" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 5f5a2bd6e683a00d581b5ad38e35ca1d4ba7fa88 | b375617ca54444ae8c9a2833af39b73b6807b9a146a573656c912094d50bdbbe | 3efe799d3370 | approve-with-notes | 10 | 0 | 0 | 0 |  |
| 2 | plan | check | aa9906e46e0efd58d0cccecc2911bbbd438f1929 | f9106d5a072e293041042d9e6ba39fece0bd54e308197c55ae7d36f9f265942e | c9877556a324 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 455a9b32a5ca1549162db3af169dad519d10d94a | df2d61a984a663e08c5f82a9a1436642afb3535d7434aafe021c182b62212027 | 9a208bc13c03 | changes-requested | 4 | 0 | 0 | 10 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The field game-blink sets the blink of game text | MET | crates/mu-config/src/layer.rs:124 — "pub game_blink: Option<bool>,"; crates/mu-config/src/layer.rs:368 — "game_blink: Some(false),"; crates/mu-server/src/service.rs:351 — "game_blink: config.game_blink,"; crates/mu-model/src/configure.rs:42 — "self.game_blink = reply.game_blink;"; crates/mu-model/src/convert.rs:32 — "slow_blink: self.blink && self.style.slow_blink,"; crates/mu-cli/tests/config_store.rs:1084 — "assert!(has_line(&output, "game-blink = false # default"));"; crates/mu-cli/tests/config_store.rs:1093 — "let of_the_device = "game-blink = false # clients/devices/laptop.toml";"; crates/mu-cli/tests/config_store.rs:1106 — "&["clients/global.toml", "game-blink"],"; crates/mu-tui/tests/app.rs:5079 — "assert_eq!(color_and_blink(&mut app, "alarm"), (Color::Red, false));"; crates/mu-tui/tests/app.rs:5087 — "assert_eq!(color_and_blink(&mut app, "alarm"), (Color::Red, true));"; crates/mu-tui/tests/app.rs:5101 — "assert_eq!(blink, [false, true]);" |  | 3 |
| The fields of a client layer | MET | crates/mu-config/src/layer.rs:113 — "#[serde(deny_unknown_fields)]"; crates/mu-config/src/layer.rs:121 — "rename = "game-blink","; crates/mu-server/src/store.rs:818 — "Some(State::Bad(notice)) => notices.push(notice.clone()),"; crates/mu-cli/tests/config_store.rs:1072 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "server"]);"; crates/mu-cli/tests/config_store.rs:1078 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "colour"]);"; crates/mu-cli/tests/config_store.rs:1117 — "for line in ["echo = \\"hide\\"", "game-blink = true"] {"; crates/mu-cli/tests/config_store.rs:1188 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml:1:"]);"; crates/mu-cli/tests/config_store.rs:1204 — "one_line_with(&output, &["clients/global.toml"]);"; crates/mu-cli/tests/config_store.rs:1548 — ""layout = \\"bare\\" # clients/global.toml","; crates/mu-cli/tests/config_store.rs:1561 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "layout"]);"; crates/mu-cli/tests/config_store.rs:1567 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "colour"]);"; crates/mu-cli/tests/config_store.rs:1662 — ""world-layouts.\\"alpha/aria\\" = \\"bare\\" # clients/global.toml"" |  | 3 |
| The core leaves hidden characters out of a line | MET | crates/mu-model/src/hidden.rs:31 — "'\\u{202A}'..='\\u{202E}' \| '\\u{2066}'..='\\u{2069}' => hidden.push(at),"; crates/mu-model/src/hidden.rs:32 — "'\\u{E0000}'..='\\u{E007F}' if at >= flag_end => hidden.push(at),"; crates/mu-model/src/convert.rs:70 — "let clean = match clean_styled(&out) {"; crates/mu-model/src/state/search.rs:813 — "convert(&event.text, &mut TextStyle::default(), rules.blink)"; crates/mu-model/tests/hidden.rs:75 — "assert_eq!(texts, ["ab"; 9]);"; crates/mu-model/tests/hidden.rs:131 — "("gold", vec![red(1, 4)], true)"; crates/mu-model/tests/hidden.rs:259 — "prop_assert!(!holds_hidden(&text), "{text:?}");" |  | 3 |
| A line says that hidden characters were left out | MET | crates/mu-model/src/text.rs:71 — "left_out: text.left_out \|\| !gone.is_empty(),"; crates/mu-model/src/state/lines.rs:174 — "left_out: text.left_out && kind == LineKind::Game,"; crates/mu-model/tests/hidden.rs:154 — "assert!(game(&format!("g{RLO}old")).left_out);"; crates/mu-model/tests/hidden.rs:176 — "(LineKind::Echo(Sender::Player), "> gold", false)"; crates/mu-model/tests/pictures.rs:113 — "(LineKind::Image { event }, false)" |  | 3 |
| A picture keeps the URL that the event names | MET | crates/mu-model/src/state/lines.rs:390 — "LineKind::Image { .. } => without_controls(text),"; crates/mu-model/src/core.rs:269 — "state.outbox.effect(Effect::AskPicture { event, url });"; crates/mu-tui/src/window.rs:131 — "url: line.text,"; crates/mu-model/tests/pictures.rs:117 — "assert_eq!(pictures_of(&rig.take().0), [(event, url.to_owned())]);" |  | 3 |
| A prompt of only hidden characters changes nothing | MET | crates/mu-model/src/server.rs:258 — "let shown = has_visible_text(&text.text);"; crates/mu-model/src/server.rs:746 — "has_visible_text(&convert(&event.text, &mut TextStyle::default(), false).text)"; crates/mu-model/tests/hidden.rs:208 — "assert_eq!(page.unfinished, Some("HP: 10>".into()));"; crates/mu-model/tests/unseen.rs:332 — "assert!(!marks(&rig, \|rig\| rig.prompt(BRYN, "\\u{202E} ")));" |  | 3 |
| What ends an unfinished line | MET | crates/mu-model/src/key.rs:74 — "Self::Game \| Self::Image { .. } \| Self::Echo(Sender::Player) => true,"; crates/mu-model/src/state/lines.rs:380 — "if kind.ends_unfinished() {"; crates/mu-model/src/server.rs:232 — "for pane in self.panes.drop_unfinished(&owner) {"; crates/mu-model/tests/unfinished.rs:69 — "assert_eq!(main_bottom(&rig), above_prompt("unknown command /nosuch"));"; crates/mu-model/tests/unfinished.rs:95 — "assert_eq!(main_bottom(&rig), (Some("> look".to_owned()), None));"; crates/mu-model/tests/unfinished.rs:141 — "([true, true], [true, true], [None, None])" |  | 3 |
| A change with lines says if it ends the unfinished line | MET | crates/mu-model/src/outbox.rs:177 — "new.ends_unfinished \|= line.kind.ends_unfinished();"; crates/mu-model/src/outbox.rs:184 — "ends_unfinished: line.kind.ends_unfinished(),"; crates/mu-model/tests/unfinished.rs:172 — "assert_eq!(ends, [(1, false)]);"; crates/mu-model/tests/unfinished.rs:184 — "assert_eq!(ends, [(2, true)]);"; crates/mu-model/tests/changes.rs:1157 — "prop_assert_eq!(panes, want_panes);" |  | 3 |
| The core gives blink only with the setting | MET | crates/mu-model/src/convert.rs:32 — "slow_blink: self.blink && self.style.slow_blink,"; crates/mu-model/src/configure.rs:42 — "self.game_blink = reply.game_blink;"; crates/mu-model/src/state/fill.rs:483 — "let rules = LineRules::new(&line_break, self.game_blink);"; crates/mu-model/tests/lines.rs:231 — "([(); 3].map(\|()\| vec![red]), Default::default())"; crates/mu-model/tests/lines.rs:263 — "[("one".to_owned(), false), ("two".to_owned(), true)]" |  | 3 |
| A pane has no limit of styles | MET | crates/mu-model/src/state/lines.rs:35 — "struct StyleId(u32);"; crates/mu-model/src/state/lines.rs:157 — "self.style_ids = first_ids();"; crates/mu-model/src/state/lines.rs:162 — "let style = chunk.intern(&mut self.style_ids, run.style);"; crates/mu-model/src/state/lines/tests.rs:139 — "assert_eq!(ends, want);"; crates/mu-model/src/state/lines/tests.rs:151 — "assert_eq!(styles_of(&store, last as u64), want);"; crates/mu-model/src/state/lines/tests.rs:171 — "assert_eq!(colors, vec![colored(Color::Named(1)); CHUNK_LINES + 2]);" |  | 3 |
| The newest page holds the unfinished line | MET | crates/mu-model/src/state/lines.rs:428 — "unfinished: pane.unfinished.clone().filter(\|_\| before.is_none()),"; crates/mu-model/src/state/lines.rs:380 — "if kind.ends_unfinished() {"; crates/mu-model/src/key.rs:74 — "Self::Game \| Self::Image { .. } \| Self::Echo(Sender::Player) => true,"; crates/mu-model/tests/lines.rs:152 — "(Some("HP: 10>".to_owned()), each([0]))"; crates/mu-model/tests/lines.rs:164 — "(None, vec![(1, "You rest.".to_owned())])" |  | 3 |
| A line has a kind and no part of the theme | MET | crates/mu-model/src/convert.rs:32 — "slow_blink: self.blink && self.style.slow_blink,"; crates/mu-model/src/server.rs:392 — "let text = convert(&event.text, &mut style, self.game_blink);"; crates/mu-model/src/state/lines.rs:387 — ".then(\|\| owner.world().unwrap_or(crate::edge::CLIENT_OWNER));"; crates/mu-model/tests/lines.rs:175 — "(LineKind::Notice(Level::Warning), "unknown command /nosuch")"; crates/mu-model/tests/lines.rs:192 — "assert_eq!((line.text.as_str(), line.runs), ("ab", vec![red]));"; crates/mu-model/tests/lines.rs:231 — "([(); 3].map(\|()\| vec![red]), Default::default())"; crates/mu-model/tests/lines.rs:247 — "([(); 3].map(\|()\| vec![slow]), [(); 3].map(\|()\| vec![rapid]))"; crates/mu-model/tests/lines.rs:284 — "(Some(ARIA), "hi")" |  | 3 |
| The status column has a style | MET | crates/mu-config/src/theme.rs:550 — "(Part::SourceBar, style("#c678dd", false, false)),"; crates/mu-config/src/theme.rs:186 — "Self::SourceBar => "source-bar","; crates/mu-tui/src/view.rs:1138 — "draw_status(frame, (column, y), status, source_bar);"; crates/mu-tui/src/view.rs:1132 — "x: area.x.saturating_add(1),"; crates/mu-tui/src/view.rs:645 — "draw_status(frame, (list.x, y), status, source_bar);"; crates/mu-config/tests/theme.rs:166 — "(Part::SourceBar, style(rgb(0xc6, 0x78, 0xdd), false, false)),"; crates/mu-cli/tests/config_store.rs:1826 — "let line = "theme.source-bar.fg = \\"#c678dd\\" # default";"; crates/mu-tui/tests/status_column.rs:441 — "[(BAR.to_owned(), color), (SIGN.to_owned(), color)]"; crates/mu-tui/tests/status_column.rs:455 — "assert_eq!((cell.symbol(), cell.fg), (BAR, Color::Green));"; crates/mu-tui/tests/status_column.rs:465 — "(Color::Reset, Color::Red)" |  | 3 |
| Each output pane has a status column | PARTIAL | crates/mu-tui/src/view.rs:1132 — "x: area.x.saturating_add(1),"; crates/mu-tui/src/view.rs:1153 — "cell.set_char(status.glyph()).set_style(style);"; crates/mu-tui/tests/status_column.rs:158 — "[row(EMPTY, "a".repeat(79)), row(EMPTY, "a")]"; crates/mu-tui/tests/status_column.rs:235 — "assert_eq!(placeholders, [1, 2]);" | The scenario `A terminal with wide glyphs` says "the text starts in the second column". Input with the wrong result: a notice on a terminal that draws U+258E two cells wide. The client writes the glyph and then the text with no cursor move, so the text starts in the third column (ver-1). The test reads only the buffer. The other three scenarios hold and have tests. | 3 |
| The source bar marks each line that the game did not send | MET | crates/mu-tui/src/window.rs:120 — "LineKind::System \| LineKind::Notice(_) \| LineKind::Echo(_) => true,"; crates/mu-tui/src/pane.rs:335 — "Drawn::Text { line, .. } => window.line(line.0)?.status,"; crates/mu-tui/tests/status_column.rs:272 — "row(BAR, &command[..79]),"; crates/mu-tui/tests/status_column.rs:290 — "[row(BAR, "> look"), row(BAR, "> @@")]"; crates/mu-tui/tests/status_column.rs:298 — "assert_eq!(rows(&mut app, "main"), [row(EMPTY, "🔌 connect aria ****")]);" |  | 3 |
| A sign marks a line with a hidden character | MET | crates/mu-tui/src/window.rs:86 — "(false, true) => Some(Self::LeftOut),"; crates/mu-tui/src/pane.rs:739 — "status: Status::of(false, text.left_out),"; crates/mu-model/src/state/lines.rs:174 — "left_out: text.left_out && kind == LineKind::Game,"; crates/mu-tui/tests/status_column.rs:349 — "assert_eq!(rows(&mut app, "main"), [row(SIGN, "gold")]);"; crates/mu-tui/tests/status_column.rs:366 — "assert_eq!(rows(&mut app, "main"), [row(SIGN, "HP>")]);" |  | 3 |
| A cell of the status column maps to the start of its row | PARTIAL | crates/mu-tui/src/pane.rs:640 — "let x = if x.checked_add(1) == Some(geometry.x) {"; crates/mu-tui/tests/status_column.rs:386 — "assert_eq!(drag(&mut app, (0, FIRST), (last, FIRST)), copy(line));"; crates/mu-tui/tests/status_column.rs:409 — "let effects = drag(&mut app, (0, FIRST + 1), (3, FIRST));" | The code holds for each scenario. The scenario `The status column of a prompt` has no test that fails without its behavior: its test presses the empty row 3, and the prompt is on row 19 (ver-2). The other three scenarios have tests. | 3 |
| The pane shows one unfinished line | MET | crates/mu-tui/src/pane.rs:198 — "if new.ends_unfinished {"; crates/mu-model/src/key.rs:75 — "Self::System \| Self::Notice(_) \| Self::Echo(Sender::System) => false,"; crates/mu-tui/tests/app.rs:746 — "assert_eq!(rows[1..], ["HP: 10>"]);"; crates/mu-tui/tests/app.rs:715 — "assert_eq!(rows(&mut app), ["abred"]);"; crates/mu-tui/tests/pane.rs:362 — "assert_eq!(shown.iter().rfind(\|row\| !row.is_empty()).unwrap(), "hello");"; crates/mu-tui/tests/pane.rs:373 — "assert_eq!(shown[3], "Password:");" |  | 3 |
| The search view has a status column | MET | crates/mu-tui/src/view.rs:645 — "draw_status(frame, (list.x, y), status, source_bar);"; crates/mu-tui/src/view.rs:656 — "frame.buffer_mut().set_style(whole, selected);"; crates/mu-tui/src/view.rs:311 — "view.wrap_to(area.width.saturating_sub(4), &model.caps.profile);"; crates/mu-tui/src/search_view.rs:1016 — ".and_then(\|found\| Status::of(found.sent, found.left_out)),"; crates/mu-tui/src/window.rs:85 — "(true, _) => Some(Self::Source),"; crates/mu-model/src/state/search.rs:810 — "let text = clean(&plain(&event.text));"; crates/mu-model/src/state/search.rs:813 — "convert(&event.text, &mut TextStyle::default(), rules.blink)"; crates/mu-tui/tests/search_view.rs:2544 — "[status_row("▎", "> look"), status_row(" ", "> look")]"; crates/mu-tui/tests/search_view.rs:2552 — "assert_eq!(status_rows(&mut app), [status_row("▎", "> ab")]);"; crates/mu-tui/tests/search_view.rs:2562 — "assert_eq!(bars, ["▎", "▎"], "{rows:?}");"; crates/mu-tui/tests/search_view.rs:2570 — "assert_eq!(status_rows(&mut app), [status_row("\\u{fffd}", "gold")]);"; crates/mu-tui/tests/search_view.rs:2580 — "assert_eq!(matched(&buffer, "gold coin")[5..], [true; 4]);"; crates/mu-tui/tests/search_view.rs:2592 — "assert!(cell.modifier.contains(Modifier::REVERSED), "{cell:?}");"; crates/mu-tui/tests/search_view.rs:2599 — "assert_eq!(status_rows(&mut app), [status_row(" ", text)]);"; crates/mu-tui/tests/search_view.rs:2609 — "status_row(" ", "replay starts")," |  | 3 |
| Lines show their source | MET | crates/mu-tui/src/window.rs:120 — "LineKind::System \| LineKind::Notice(_) \| LineKind::Echo(_) => true,"; crates/mu-tui/src/view.rs:1138 — "draw_status(frame, (column, y), status, source_bar);"; crates/mu-model/src/convert.rs:67 — "walk(input, &SCREEN, &mut converter);"; crates/mu-model/src/text.rs:89 — "let prefix = if index == 0 { "> " } else { "  " };"; crates/mu-tui/tests/app.rs:325 — "assert_eq!(sent_rows(&mut app), ["> hello"]);"; crates/mu-tui/tests/app.rs:345 — ""hi there\\u{fffd}\\u{fffd}\\u{fffd}~\\u{a0}.","; crates/mu-tui/tests/app.rs:657 — "(vec![(Color::Red, Modifier::BOLD); 3], plain(6))"; crates/mu-tui/tests/app.rs:669 — "assert_eq!(rows(&mut app), ["before", "abc"]);"; crates/mu-tui/tests/status_column.rs:298 — "assert_eq!(rows(&mut app, "main"), [row(EMPTY, "🔌 connect aria ****")]);"; crates/mu-tui/tests/status_column.rs:259 — "[row(BAR, support::system("connected"))]" |  | 3 |
| An unfinished line shows once | MET | crates/mu-model/src/key.rs:74 — "Self::Game \| Self::Image { .. } \| Self::Echo(Sender::Player) => true,"; crates/mu-model/src/server.rs:232 — "for pane in self.panes.drop_unfinished(&owner) {"; crates/mu-model/src/server.rs:255 — "&mut self.session.at(index).style(),"; crates/mu-tui/src/pane.rs:198 — "if new.ends_unfinished {"; crates/mu-cli/tests/client.rs:529 — "assert_eq!(shown, ["hello"], "{}", client.contents());"; crates/mu-tui/tests/app.rs:707 — "assert_eq!(screen(&mut app)[19], "Name:");"; crates/mu-tui/tests/app.rs:715 — "assert_eq!(rows(&mut app), ["abred"]);"; crates/mu-tui/tests/app.rs:728 — "assert_eq!(looks(&cells_of(&mut app, "plain")), plain(5));"; crates/mu-tui/tests/app.rs:807 — "assert_eq!(rows(&mut app), ["a", "next"]);"; crates/mu-tui/tests/app.rs:783 — "assert_eq!(rows.last().unwrap(), "HP: 10>");"; crates/mu-tui/tests/app.rs:798 — "assert!(rows.last().unwrap().ends_with("disconnected"), "{rows:?}");"; crates/mu-tui/tests/pane.rs:373 — "assert_eq!(shown[3], "Password:");" |  | 3 |
| The client measures character widths at startup | MET | crates/mu-tui/src/probe.rs:61 — "let mut out = String::from("\\x1b[?2027$p\\x1b[?2027h\\x1b[H");"; crates/mu-tui/src/probe.rs:501 — "outcome.profile = Profile::learn(&measured);"; crates/mu-tui/src/view.rs:1132 — "x: area.x.saturating_add(1),"; crates/mu-cli/tests/client.rs:412 — "(0..24).any(\|row\| has(screen, row, 1, "👨") && has(screen, row, col, "x"))"; crates/mu-cli/tests/client.rs:429 — "x_at(&client, 9).await;"; crates/mu-cli/tests/client.rs:439 — "x_at(&client, 3).await;"; crates/mu-cli/tests/client.rs:471 — "editor_rows(rows, 1) == ["z"]" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The default with its source | crates/mu-cli/tests/config_store.rs: the_default_of_game_blink | covered | pass | 3 |
| No blink by default | crates/mu-tui/tests/app.rs: game_text_does_not_blink | covered | pass | 3 |
| Blink on | crates/mu-tui/tests/app.rs: game_text_blinks_with_the_setting | covered | pass | 3 |
| A reload | crates/mu-tui/tests/app.rs: a_reload_of_game_blink_acts_on_new_lines | covered | pass | 3 |
| A device sets the field | crates/mu-cli/tests/config_store.rs: a_device_sets_game_blink | covered | pass | 3 |
| A bad value | crates/mu-cli/tests/config_store.rs: a_bad_game_blink_value | covered | pass | 3 |
| A server table | crates/mu-cli/tests/config_store.rs: a_server_table | covered | pass | 3 |
| An unknown field | crates/mu-cli/tests/config_store.rs: an_unknown_field | covered | pass | 3 |
| Not TOML | crates/mu-cli/tests/config_store.rs: not_toml | covered | pass | 3 |
| A file that cannot be read | crates/mu-cli/tests/config_store.rs: a_file_that_cannot_be_read | covered | pass | 3 |
| The three new fields | crates/mu-cli/tests/config_store.rs: the_three_new_fields | covered | pass | 3 |
| A layout table | crates/mu-cli/tests/config_store.rs: a_layout_table | covered | pass | 3 |
| An unknown field of tabs | crates/mu-cli/tests/config_store.rs: an_unknown_field_of_tabs | covered | pass | 3 |
| A world layouts table | crates/mu-cli/tests/config_store.rs: a_world_layouts_table | covered | pass | 3 |
| A character that turns the order around | crates/mu-model/tests/hidden.rs: a_direction_character_goes | covered | pass | 3 |
| Each direction character | crates/mu-model/tests/hidden.rs: each_direction_character_goes | covered | pass | 3 |
| Hidden tag characters | crates/mu-model/tests/hidden.rs: hidden_tags_go | covered | pass | 3 |
| The three flags | crates/mu-model/tests/hidden.rs: the_three_flags_stay | covered | pass | 3 |
| A flag that is not one of the three | crates/mu-model/tests/hidden.rs: another_flag_loses_its_tags | covered | pass | 3 |
| A hidden character inside a flag | crates/mu-model/tests/hidden.rs: a_hidden_character_inside_a_flag | covered | pass | 3 |
| Characters that stay | crates/mu-model/tests/hidden.rs: the_other_format_characters_stay | covered | pass | 3 |
| The style after a hidden character | crates/mu-model/tests/hidden.rs: the_style_after_a_hidden_character | covered | pass | 3 |
| A prompt | crates/mu-model/tests/hidden.rs: a_prompt_with_a_hidden_character | covered | pass | 3 |
| A line of a search | crates/mu-model/tests/hidden.rs: a_line_of_a_search | covered | pass | 3 |
| A quote | crates/mu-model/tests/hidden.rs: a_quote_of_the_line | covered | pass | 3 |
| A line with a hidden character | crates/mu-model/tests/hidden.rs: the_line_says_that_a_character_was_left_out | covered | pass | 3 |
| A line with none | crates/mu-model/tests/hidden.rs: a_line_with_none_says_no | covered | pass | 3 |
| A line of only hidden characters | crates/mu-model/tests/hidden.rs: a_line_of_only_hidden_characters | covered | pass | 3 |
| A sent line | crates/mu-model/tests/hidden.rs: a_sent_line_says_no | covered | pass | 3 |
| A notice and a line of the system | crates/mu-model/tests/hidden.rs: a_notice_and_a_line_of_the_system_say_no | covered | pass | 3 |
| A line of a picture | crates/mu-model/tests/pictures.rs: a_url_with_a_hidden_character | covered | pass | 3 |
| A URL with a hidden character | crates/mu-model/tests/pictures.rs: a_url_with_a_hidden_character | covered | pass | 3 |
| A pane with a prompt | crates/mu-model/tests/hidden.rs: a_prompt_of_only_hidden_characters_keeps_the_unfinished_line | covered | pass | 3 |
| No unseen mark | crates/mu-model/tests/unseen.rs: a_prompt_of_only_hidden_characters_does_not_mark | covered | pass | 3 |
| A notice | crates/mu-model/tests/unfinished.rs: a_notice_keeps_it | covered | pass | 3 |
| A line of the system | crates/mu-model/tests/unfinished.rs: a_line_of_the_system_keeps_it | covered | pass | 3 |
| An anti-idle line | crates/mu-model/tests/unfinished.rs: an_anti_idle_line_keeps_it | covered | pass | 3 |
| The echo in the same pane | crates/mu-model/tests/unfinished.rs: the_echo_in_the_same_pane_ends_it | covered | pass | 3 |
| The echo in another pane | crates/mu-model/tests/unfinished.rs: the_echo_in_another_pane_keeps_it | covered | pass | 3 |
| A line of a script | crates/mu-model/tests/unfinished.rs: a_line_of_a_script_ends_it | covered | pass | 3 |
| A disconnect | crates/mu-model/tests/unfinished.rs: a_disconnect_ends_it_in_each_pane | covered | pass | 3 |
| A connect | crates/mu-model/tests/unfinished.rs: a_connect_ends_it | covered | pass | 3 |
| Another world disconnects | crates/mu-model/tests/unfinished.rs: a_disconnect_of_another_world_keeps_it | covered | pass | 3 |
| Only a notice | crates/mu-model/tests/unfinished.rs: a_change_with_only_a_notice | covered | pass | 3 |
| A line of the game and a line of the system in one change | crates/mu-model/tests/unfinished.rs: a_change_with_a_game_line_and_a_line_of_the_system | covered | pass | 3 |
| Blink is off | crates/mu-model/tests/lines.rs: blink_is_off | covered | pass | 3 |
| Blink is on | crates/mu-model/tests/lines.rs: blink_is_on | covered | pass | 3 |
| A change between two lines | crates/mu-model/tests/lines.rs: a_change_of_blink_between_two_lines | covered | pass | 3 |
| More than 65536 styles | crates/mu-model/src/state/lines/tests.rs: more_than_65536_styles | covered | pass | 3 |
| More than 65536 styles in a few lines | crates/mu-model/src/state/lines/tests.rs: more_than_65536_styles_in_one_chunk | covered | pass | 3 |
| The same style in lines that follow each other | crates/mu-model/src/state/lines/tests.rs: the_first_line_of_a_chunk_has_its_styles | covered | pass | 3 |
| The first line after a reset | crates/mu-model/src/state/lines/tests.rs: the_first_line_of_a_chunk_has_its_styles | covered | pass | 3 |
| The same style in many lines | crates/mu-model/src/state/lines/tests.rs: the_styles_of_a_line_stay_after_a_freed_chunk | covered | pass | 3 |
| A prompt | crates/mu-model/tests/lines.rs: a_prompt_is_the_unfinished_line | covered | pass | 3 |
| The line after a prompt | crates/mu-model/tests/lines.rs: the_next_line_removes_the_prompt | covered | pass | 3 |
| A notice | crates/mu-model/tests/lines.rs: a_notice_has_its_kind | covered | pass | 3 |
| A line with a color of the game | crates/mu-model/tests/lines.rs: a_game_color_is_a_run | covered | pass | 3 |
| A pane of all worlds | crates/mu-model/tests/lines.rs: a_line_names_its_owner | covered | pass | 3 |
| The part shows with its source | crates/mu-cli/tests/config_store.rs: the_source_bar_shows_with_its_source | covered | pass | 3 |
| The built-in color | crates/mu-tui/tests/status_column.rs: the_built_in_color | covered | pass | 3 |
| A layer sets the part | crates/mu-tui/tests/status_column.rs: a_layer_sets_the_source_bar | covered | pass | 3 |
| A game line with a background color | crates/mu-tui/tests/status_column.rs: a_game_background_stays_out | covered | pass | 3 |
| One column less | crates/mu-tui/tests/status_column.rs: a_line_of_80_letters_takes_two_rows | covered | pass | 3 |
| Two panes next to each other | crates/mu-tui/tests/status_column.rs: two_panes_next_to_each_other | covered | pass | 3 |
| A terminal with wide glyphs | crates/mu-tui/tests/status_column.rs: the_bar_with_wide_ambiguous_characters | partial | pass | 3 |
| A picture | crates/mu-tui/tests/status_column.rs: a_picture_starts_in_the_second_column | covered | pass | 3 |
| A line of the system | crates/mu-tui/tests/status_column.rs: a_system_line_has_the_bar | covered | pass | 3 |
| A notice that wraps | crates/mu-tui/tests/status_column.rs: each_row_of_a_notice_has_the_bar | covered | pass | 3 |
| An echo and an anti-idle line | crates/mu-tui/tests/status_column.rs: an_echo_and_an_anti_idle_line_have_the_bar | covered | pass | 3 |
| A game copies a line of the system | crates/mu-tui/tests/status_column.rs: a_game_copies_a_system_line | covered | pass | 3 |
| A game copies an echo | crates/mu-tui/tests/status_column.rs: a_game_copies_an_echo | covered | pass | 3 |
| A game draws the bar | crates/mu-tui/tests/status_column.rs: a_game_draws_the_bar | covered | pass | 3 |
| A prompt | crates/mu-tui/tests/status_column.rs: a_prompt_has_no_bar | covered | pass | 3 |
| A pane of all worlds | crates/mu-tui/tests/status_column.rs: a_pane_of_all_worlds | covered | pass | 3 |
| A line of the game | crates/mu-tui/tests/status_column.rs: a_hidden_character_gives_the_sign | covered | pass | 3 |
| A line that wraps | crates/mu-tui/tests/status_column.rs: each_row_of_the_line_has_the_sign | covered | pass | 3 |
| A prompt with a hidden character | crates/mu-tui/tests/status_column.rs: a_prompt_with_a_hidden_character_has_the_sign | covered | pass | 3 |
| A control character | crates/mu-tui/tests/status_column.rs: a_control_character_gives_no_sign | covered | pass | 3 |
| A drag from the status column | crates/mu-tui/tests/status_column.rs: a_drag_from_the_column | covered | pass | 3 |
| A drag to the status column | crates/mu-tui/tests/status_column.rs: a_drag_to_the_column | covered | pass | 3 |
| The second row of a line | crates/mu-tui/tests/status_column.rs: a_drag_from_the_column_of_the_second_row | covered | pass | 3 |
| The status column of a prompt | crates/mu-tui/tests/status_column.rs: a_press_on_the_column_of_a_prompt | missing | not-run | 3 |
| Replaced by the finished line | crates/mu-tui/tests/pane.rs: unfinished_line_replaced_by_line | covered | pass | 3 |
| Replaced by a new unfinished line | crates/mu-tui/tests/pane.rs: unfinished_line_replaced_by_unfinished_line | covered | pass | 3 |
| A line that does not end it | crates/mu-tui/tests/app.rs: a_login_while_a_prompt_shows | covered | pass | 3 |
| A sent line and a copy of it | crates/mu-tui/tests/search_view.rs: a_sent_line_and_a_copy_of_it | covered | pass | 3 |
| A sent line with a color code | crates/mu-tui/tests/search_view.rs: a_sent_line_with_a_color_code | covered | pass | 3 |
| A sent line of two rows | crates/mu-tui/tests/search_view.rs: a_sent_line_of_two_rows_has_the_bar | covered | pass | 3 |
| A line with a hidden character | crates/mu-tui/tests/search_view.rs: a_line_with_a_hidden_character_has_the_sign | covered | pass | 3 |
| The matched characters of a line with a hidden character | crates/mu-tui/tests/search_view.rs: the_matches_of_a_line_with_a_hidden_character | covered | pass | 3 |
| A selected sent line | crates/mu-tui/tests/search_view.rs: a_selected_sent_line_keeps_the_bar | covered | pass | 3 |
| The width of the lines | crates/mu-tui/tests/search_view.rs: a_line_of_76_letters_takes_one_row | covered | pass | 3 |
| The header and the footer of a quote | crates/mu-tui/tests/search_view.rs: the_header_and_the_footer_have_no_bar | covered | pass | 3 |
| Prefixes | crates/mu-tui/tests/app.rs: line_prefixes | covered | pass | 3 |
| Control characters | crates/mu-tui/tests/app.rs: control_characters_are_replaced | covered | pass | 3 |
| Colors | crates/mu-tui/tests/app.rs: colors | covered | pass | 3 |
| Other escape sequences | crates/mu-tui/tests/app.rs: other_escape_sequences | covered | pass | 3 |
| A line of the game that copies a system line | crates/mu-tui/tests/status_column.rs: a_game_copies_a_system_line | covered | pass | 3 |
| A line in two reads | crates/mu-cli/tests/client.rs: line_in_two_reads | covered | pass | 3 |
| A prompt with no line end | crates/mu-tui/tests/app.rs: prompt_with_no_line_end | covered | pass | 3 |
| A read that ends inside an escape sequence | crates/mu-tui/tests/app.rs: read_ends_inside_an_escape | covered | pass | 3 |
| A prompt does not carry its style | crates/mu-tui/tests/app.rs: prompt_does_not_carry_its_style | covered | pass | 3 |
| An open OSC | crates/mu-tui/tests/app.rs: open_osc | covered | pass | 3 |
| A notice while a prompt shows | crates/mu-tui/tests/app.rs: a_notice_while_a_prompt_shows | covered | pass | 3 |
| A disconnect while a prompt shows | crates/mu-tui/tests/app.rs: a_disconnect_while_a_prompt_shows | covered | pass | 3 |
| A terminal that adds code point widths | crates/mu-cli/tests/client.rs: probe_adds_code_point_widths | covered | pass | 3 |
| A terminal that does not answer | crates/mu-cli/tests/client.rs: probe_with_no_answer | covered | pass | 3 |
| A late answer | crates/mu-cli/tests/client.rs: late_answer | covered | pass | 3 |

### Not run

- The status column of a prompt: The test presses an empty row and not the row of the prompt. `press_on_the_unfinished_line` in app.rs presses the text of a prompt, not its status column.

## Verification runs

- exit 0: `cargo nextest run -p mu-model --lib --locked` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/blink/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked` (round 3)
- exit 0: `cargo nextest run -p mu-config -p mu-cli --locked -E 'test(/theme|source_bar|built/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked` (round 3)
- exit 0: `ls .changes/unreleased` (round 3)
- exit 0: `mise run check` (round 3)
- exit 0: `mise run docs:check` (round 3)
- exit 0: `cargo nextest run -p mu-config -p mu-server -p mu-cli --locked -E 'test(/game_blink|field_path|defaults|layer/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=late_answer)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=line_in_two_reads)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=probe_adds_code_point_widths)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=probe_with_no_answer)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_bad_game_blink_value)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_device_sets_game_blink)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_file_that_cannot_be_read)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_layout_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_server_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_world_layouts_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_tabs)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=not_toml)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_default_of_game_blink)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_source_bar_shows_with_its_source)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_three_new_fields)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/::more_than_65536_styles$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/::more_than_65536_styles_in_one_chunk$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/::the_first_line_of_a_chunk_has_its_styles$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/::the_styles_of_a_line_stay_after_a_freed_chunk$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=a_direction_character_goes)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=a_hidden_character_inside_a_flag)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=a_line_of_a_search)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=a_line_of_only_hidden_characters)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=a_line_with_none_says_no)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=a_notice_and_a_line_of_the_system_say_no)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=a_prompt_of_only_hidden_characters_keeps_the_unfinished_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=a_prompt_with_a_hidden_character)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=a_quote_of_the_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=a_sent_line_says_no)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=another_flag_loses_its_tags)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=each_direction_character_goes)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=hidden_tags_go)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=the_line_says_that_a_character_was_left_out)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=the_other_format_characters_stay)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=the_style_after_a_hidden_character)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=the_three_flags_stay)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_change_of_blink_between_two_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_game_color_is_a_run)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_line_names_its_owner)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_notice_has_its_kind)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_prompt_is_the_unfinished_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=blink_is_off)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=blink_is_on)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=the_next_line_removes_the_prompt)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test pictures --locked -E 'test(=a_url_with_a_hidden_character)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unfinished --locked -E 'test(=a_change_with_a_game_line_and_a_line_of_the_system)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unfinished --locked -E 'test(=a_change_with_only_a_notice)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unfinished --locked -E 'test(=a_connect_ends_it)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unfinished --locked -E 'test(=a_disconnect_ends_it_in_each_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unfinished --locked -E 'test(=a_disconnect_of_another_world_keeps_it)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unfinished --locked -E 'test(=a_line_of_a_script_ends_it)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unfinished --locked -E 'test(=a_line_of_the_system_keeps_it)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unfinished --locked -E 'test(=a_notice_keeps_it)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unfinished --locked -E 'test(=an_anti_idle_line_keeps_it)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unfinished --locked -E 'test(=the_echo_in_another_pane_keeps_it)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unfinished --locked -E 'test(=the_echo_in_the_same_pane_ends_it)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_prompt_of_only_hidden_characters_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_disconnect_while_a_prompt_shows)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_login_while_a_prompt_shows)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_notice_while_a_prompt_shows)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_reload_of_game_blink_acts_on_new_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=control_characters_are_replaced)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=game_text_blinks_with_the_setting)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=game_text_does_not_blink)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=line_prefixes)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=open_osc)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=other_escape_sequences)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=prompt_does_not_carry_its_style)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=prompt_with_no_line_end)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=read_ends_inside_an_escape)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=unfinished_line_replaced_by_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=unfinished_line_replaced_by_unfinished_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_line_of_76_letters_takes_one_row)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_line_with_a_hidden_character_has_the_sign)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_selected_sent_line_keeps_the_bar)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_sent_line_and_a_copy_of_it)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_sent_line_of_two_rows_has_the_bar)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_sent_line_with_a_color_code)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_header_and_the_footer_have_no_bar)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_matches_of_a_line_with_a_hidden_character)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_control_character_gives_no_sign)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_drag_from_the_column)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_drag_from_the_column_of_the_second_row)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_drag_to_the_column)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_game_background_stays_out)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_game_copies_a_system_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_game_copies_an_echo)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_game_draws_the_bar)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_hidden_character_gives_the_sign)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_layer_sets_the_source_bar)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_line_of_80_letters_takes_two_rows)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_pane_of_all_worlds)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_picture_starts_in_the_second_column)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_prompt_has_no_bar)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_prompt_with_a_hidden_character_has_the_sign)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_system_line_has_the_bar)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=an_echo_and_an_anti_idle_line_have_the_bar)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=each_row_of_a_notice_has_the_bar)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=each_row_of_the_line_has_the_sign)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=the_bar_with_wide_ambiguous_characters)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=the_built_in_color)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=two_panes_next_to_each_other)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=colors)'` (round 3)

## Dropped

None.

## Lens notes

- verify: The read checks of tasks 1.1, 2.4, 3.4, 4.2, 5.4 and 6.2 hold. Each named document makes its statement at head. The agreement of design.md with the two Unicode sources was judged without opening those sources.
- verify: a_bad_game_blink_value asserts the file and the field name, as its scenario asks. A layer with no field game-blink would give a line with the same two texts, because an unknown field also gives a notice. The other game-blink tests fail in that case, and this test fails if the field accepts a string.
- verify: color_and_blink in crates/mu-tui/tests/app.rs reads the first cell of the text only. blink_is_off and blink_is_on in crates/mu-model/tests/lines.rs assert the exact styles of the runs.
- verify: The scenario A reload is tested in parts: the terminal client applies two configurations, and the tests of mu config show read the field from the layer files through the server. No one test runs mu config reload with game-blink.
- verify: This batch read the code of D1 to D8 and found no departure from the design. The tests of the requirements outside this batch are for the other batches.
- verify: unlisted-edge: the echo of a sent line loses its hidden characters before it splits at the line break of the world. So a sent text with a hidden character inside the characters of the line break, such as a percent sign, U+202E and r, shows two rows, while the game gets no line break there.
- verify: The comment at crates/mu-model/tests/changes.rs:90 still says that new lines remove the unfinished line. That is no longer true for a notice, which is the line of that test.
- verify: This batch read the tests of its own requirements. It did not read the tests of mu-tui, mu-cli and mu-config, which belong to other batches.
- verify: This batch read the code of D1, D2, D3, D5 and D6 in mu-model, and the client side of D5 in crates/mu-tui/src/pane.rs. The other decisions belong to the requirements of the other batches.
- verify: The tests of the search view check the glyph and the attribute reverse of its status column, but none checks the color of source-bar there. No scenario asks for it, and draw_found passes the style of Part::SourceBar to the same draw_status as the output pane.
- verify: On a marked or a selected row of the search view, the styles modal-marked and modal-selected add to the cell of the status column. D8 of design.md states this, and both are parts of the chrome, so no style of a game reaches the cell.
- verify: The rules between the panes use the same one-cell write as the glyphs of the status column, so ver-1 names a limit that `draw_rules` already had. Only the status column has a scenario for it. The search view draws its glyphs with the same function.
- verify: No test draws a line of a script in the terminal client. The core gives it the kind `Game`, so it takes the same path as a line of the game, and no scenario of this batch asks for it.
- verify: `the_bar_with_wide_ambiguous_characters` uses a system line where the scenario names a notice. Both kinds take the same path in `Look::line` and `draw_status`.
- verify: the_matches_of_a_line_with_a_hidden_character checks the style of the nine text cells of the row. It does not check the style of the status cell of that row, which the code draws with source-bar and not with modal-match.
- verify: This batch graded three requirements of terminal-client. It did not check the read checks of tasks.md, which belong to batch 1.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Reuse"],"The glyphs of the status column use `draw_text` of `crates/mu-tui/src/pane.rs`."] | resolved | resolved in round 3 from fixed aa9906e46e0efd58d0cccecc2911bbbd438f1929 | 1 |  |  | The design draws the glyphs with draw_text and says they always take one cell, as the rules do. The rules use set_char, and draw_text replaces a grapheme wider than its room with U+FFFD. On a terminal whose probe gives an ambiguous character two cells, a one-cell draw of the source bar shows the sign for a hidden character on each notice, system line and echo. |
| R-2 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Migration Plan"],"An older `mu` refuses a layer with `game-blink`, as it refuses each unknown field. A rollback thus needs the removal of that field."] | resolved | resolved in round 3 from fixed aa9906e46e0efd58d0cccecc2911bbbd438f1929 | 1 |  |  | The rollback names only the removal of game-blink. A layer that sets the new table [theme.source-bar] also makes an older mu refuse the whole layer, because an unknown theme part makes a layer bad. |
| R-3 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D8: The search view draws the same column in its padding"],"A sent line goes through `clean` before the line breaks go in."] | resolved | resolved in round 3 from fixed aa9906e46e0efd58d0cccecc2911bbbd438f1929 | 1 |  |  | D8 sends a sent line of a search through clean and does not say that plain stays. Today plain removes the escape codes of a sent line. clean only maps each control character, so a sent line with a color code would show U+FFFD and the rest of the code, against the present requirement for a page of a search. |
| R-4 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","3. The unfinished line"],"Add the test `a_line_that_does_not_end_the_unfinished_line` to `crates/mu-tui/tests/pane.rs`"] | resolved | resolved in round 3 from fixed aa9906e46e0efd58d0cccecc2911bbbd438f1929 | 1 |  |  | ped-1: No test of task 3.3 reaches the changed PaneState::append. A test in tests/pane.rs cannot call it, because it is pub(crate). A notice with an alert and a disconnect each change another part first, so the client takes a snapshot and reads the prompt again from the core. The three planned tests pass while append still removes each prompt.; pap-5: Task 3.3 changes only PaneState::append and puts the test of a line that does not end the unfinished line into tests/pane.rs. That file is outside the crate and cannot call append. The public push_line, which it can call, always removes the unfinished line, and no decision changes it. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/client-model/spec.md","Scenario: More than 65536 styles"],"**WHEN** the game sends 70000 lines, each with another 24-bit color"] | resolved | resolved in round 3 from fixed aa9906e46e0efd58d0cccecc2911bbbd438f1929 | 1 |  |  | The test `more_than_65536_styles` does not test the 32-bit id. With 70000 lines of one color each, no chunk of 4096 lines gets more than 4097 styles. So the test also passes with ids of 16 bits in each chunk, and a chunk whose lines hold many styles then loses colors. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D6: Each chunk of lines holds its own styles"],"for the newest chunk only, and clears it when a new chunk starts"] | resolved | resolved in round 3 from fixed aa9906e46e0efd58d0cccecc2911bbbd438f1929 | 1 |  |  | No planned test names the first line of a new chunk. Today push gets the ids of the styles before it makes the chunk. If that order stays after D6, the first line of each chunk holds ids of the old chunk and loses or changes its color. `the_styles_of_a_line_stay_after_a_freed_chunk` shows this only if it happens to read that one line. |
| R-7 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D1: One function in the core leaves the hidden characters out"],"The end of each run moves as `clean_styled` moves it today for a replaced character. A run that then holds no character goes."] | resolved | resolved in round 3 from fixed aa9906e46e0efd58d0cccecc2911bbbd438f1929 | 1 |  |  | hidden.rs gets its own copy of the run-offset move that clean_styled already holds. D1 names clean_styled as the model to follow, not one shared helper, and clean_styled also applies the new rule. |
| R-8 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D1: One function in the core leaves the hidden characters out"],"Unicode has no property for the three sequences (explore.md, P3)."] | resolved | resolved in round 3 from fixed aa9906e46e0efd58d0cccecc2911bbbd438f1929 | 1 |  | severity? should-fix 0.74 | D1 rejects icu_properties partly because Unicode has no property for the three tag sequences. Unicode has one, RGI_Emoji_Tag_Sequence, and the data of the crate names it. The other reason, a set of two short ranges, still holds, so the decision does not change. |
| R-9 | 1 | 3 | suggestion | in-change |  | ["artifact",["tasks.md","1. Hidden characters in the client core"],"with the property tests `the_rule_runs_two_times` and `the_runs_stay_on_their_characters` beside it"] | resolved | resolved in round 3 from fixed aa9906e46e0efd58d0cccecc2911bbbd438f1929 | 1 |  | severity? should-fix 0.65 | The plan does not say what text the property tests of I1 to I3 make. A text of random characters almost never holds one of the nine direction characters, and never a black flag with its tag characters. Such a test passes with no rule at all. |
| R-10 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/client-model/spec.md","Requirement: A line says that hidden characters were left out"],"A line of a picture, a line of the system, a notice and an echo SHALL always say no."] | resolved | resolved in round 3 from fixed aa9906e46e0efd58d0cccecc2911bbbd438f1929 | 1 |  |  | The requirement says that a line of a picture, a line of the system and a notice always say no. A scenario and a test exist only for an echo. A hidden character in a picture URL, in a notice such as `/nosuch` with U+202E, or in a line of the system has neither. |
| R-11 | 3 | 3 | blocker | in-change | wrong-behaviour | ["path","crates/mu-tui/src/view.rs",1153] | fixed | e3be520d38181ac267b6a62ef652656d2c8e999b | 3 |  | severity? should-fix 0.76 | On a terminal that draws an ambiguous character two cells wide, the text of a row with the source bar does not start in the second column. The buffer gives the glyph one cell, so the diff gives the text cell directly after it, and the backend writes that cell with no cursor move. The cursor of that terminal is already in the third column, so the text starts there. The scenario `A terminal with wide glyphs` asks for the second column. Its test reads a TestBackend buffer, which holds no terminal widths, so it cannot see this. |
| R-12 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/status_column.rs",409] | fixed | ca22ec20cddd97f036a6fd60d841460e7d1fbd8b | 3 |  |  | `a_press_on_the_column_of_a_prompt` does not press the row of the prompt. It presses row 3 of the screen, directly below the line `hello`. The pane draws a prompt on its last row, which is row 19 in this layout. Row 3 is empty, so `PaneState::position` gives none because no drawn row has that y. The test passes also if the status column of a prompt starts a selection. |
| R-14 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Each output pane has a status column"] | fixed | e3be520d38181ac267b6a62ef652656d2c8e999b | 3 |  |  | the requirement 'Each output pane has a status column' is PARTIAL: The scenario `A terminal with wide glyphs` says "the text starts in the second column". Input with the wrong result: a notice on a terminal that draws U+258E two cells wide. The client writes the glyph and then the text with no cursor move, so the text starts in the third column (ver-1). The test reads only the buffer. The other three scenarios hold and have tests. |
| R-15 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A cell of the status column maps to the start of its row"] | fixed | ca22ec20cddd97f036a6fd60d841460e7d1fbd8b | 3 |  |  | the requirement 'A cell of the status column maps to the start of its row' is PARTIAL: The code holds for each scenario. The scenario `The status column of a prompt` has no test that fails without its behavior: its test presses the empty row 3, and the prompt is on row 19 (ver-2). The other three scenarios have tests. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261225-120830.290.yaml | 760b8ef364f7baaba8d9a1c9099ed8e08bb60ef0 | sha256:c19cc9d0a1d6ed4f24df49cdf7b12b103c6c657175ae47459019826f902c0668 |
| .changes/unreleased/Added-20261225-120830.313.yaml | f95effa085410e46b6e65b1b5129f40cfc36a6c2 | sha256:8a9d9a188674240933183981dd6db9dd2041554f87f111e6ed3e8d3152ebf5b6 |
| .changes/unreleased/Changed-20261225-120830.302.yaml | 26e4415f3d2ae1f64b2762d600fab372bce9cd15 | sha256:bc67f182b027fc760d764ecd91651ffd71671a1a568b7673e219b46b56ca7613 |
| .changes/unreleased/Changed-20261225-120830.323.yaml | 27e31a845c24d5b9eb61847f6493fd5f32134320 | sha256:886bb16fd2947713e93f40cb2d4779a450ad6be6dc4154477424bf0217c22d1b |
| .changes/unreleased/Changed-20261225-120830.338.yaml | b8ea72d11b126bb67852b98ef78477f8658565bb | sha256:7219bdec8665638dcc60edf37b483a1b6a226b449fe888ce9bafee42656bd935 |
| .changes/unreleased/Fixed-20261225-120830.349.yaml | f2bf271e2c4bb1bb003237e06bf91240eaacb66c | sha256:9fe774f2110449180b5de9f8814d288b9ae366aa352f7b0ce76bec3fde4ea04e |
| .changes/unreleased/Fixed-20261225-120830.359.yaml | ebc93c50527a17984e5c9eca96974cbe6733be08 | sha256:0999ac3578f39f75ced00385e3e771d6cc39b4d5292f47c5e5dc5c8fed90d6ad |
| crates/mu-cli/src/config_verb.rs | a0c0fc125fd18a98623cc12b42a5a6fdf6218b87 | sha256:74ac68e9d7bcd13653849d66813ec7d2ceae16b278ce4583ad9342eb502f0424 |
| crates/mu-cli/tests/client.rs | a65dbc28d2763dbfc20f3643bc2e6db0d57828a1 | sha256:71dbfa52b6111fa894bf091f1f6f2f8e3ac4d3fd465dc12776e26a2eaf28df1c |
| crates/mu-cli/tests/config_store.rs | 36f2a9bc87279a4a591e733f8bf7d036c22c961b | sha256:6c6484d0faae2ed5b2283cf9b5590b043f7f9ed3609f8e273562763d87310425 |
| crates/mu-cli/tests/screen_text.rs | 8a7ac3d2e7858b1c1f089b10b822d2d939848c7f | sha256:8a86f20c5b50667e18a17e17bd178fef43090182fb2444156a74dd1fd00c399c |
| crates/mu-cli/tests/support/mod.rs | 19c4564af325c43882000357de331c361e759c7b | sha256:e88a380d46382790aa82a6b6638e8466ee732a2e3876b4566a98651f686886f8 |
| crates/mu-cli/tests/support/process.rs | 5c00a52b83142b5b332aff6f7ad209067f61477c | sha256:235818ce47e440e116539da796f1ebc13730e2c65a0e8b32a1ab59bb1561a355 |
| crates/mu-config/src/layer.rs | 4f767b1adaf325f16b93ab22c5fe09c8bc987e51 | sha256:687795b3c00af753666bcec144dd1b946bbc35e0ddc51d5bc19cd9a39a9a5841 |
| crates/mu-config/src/theme.rs | 3adbea7ab8ec6e3a5e5ac139e13ded337c361f3d | sha256:b6f413936d96ceebb86bef3d954c9e35b7c91a2e11a0a51fcc85505ec9620df0 |
| crates/mu-config/tests/theme.rs | d47a2319ff28dc2f4f914e7be12e00d8e108842a | sha256:1a1a8cfe7043d670b7bc491972719bbf4da1e0ad10988048f4e9883f02be4518 |
| crates/mu-model/src/configure.rs | bd9a9ffa26c25a306860ba02378b0bd0a3f43191 | sha256:98f1fb0a94506e5f06d2c5449ac0afca0131dbf2b3126e0ecfa0b338718c2439 |
| crates/mu-model/src/convert.rs | 2da3d1261e7c939598fc4812415bcac46b4328b5 | sha256:1ff39f4911ef76fc9ff2b414345be12f59322f5a354be50dc48fd853deb69e25 |
| crates/mu-model/src/edge.rs | 225776ad1d84ba15e6efb832fe60846c03adc49b | sha256:18195cb52239eed873bb9140b00f9eb65a6a30ee9be111d47e368eed7346039d |
| crates/mu-model/src/hidden.rs | 282a283184cd54a977baaabd53bf6375c0957e0d | sha256:9faad6242f4dcd592253cec6076948b150e87948f19433e3a15576646c815755 |
| crates/mu-model/src/key.rs | 4cc3f00cdf4cdac547c6f7c237ba203b724aca34 | sha256:9921c7b7b399add984819505355f9e87000f210ece65756f747b57d8f353618d |
| crates/mu-model/src/lib.rs | 6d5f26f67d962d8405474018894304fb678e8793 | sha256:ba31acd53abd4e37aaf29ffcfec16576e57be175f3955916cb54cf49086dcd08 |
| crates/mu-model/src/outbox.rs | 1f017e6f7d8c90c611cb5b43c7836427106be91a | sha256:2d15015191389e6cdffa9a7eb1c97fedff46f1ac1f60d9db91f566e0eb39dbbe |
| crates/mu-model/src/server.rs | 5a7a73ab93e26cebc292387d846aa0a8bbd09cc7 | sha256:e7677594697007e3a2bb9d21c60febc39d4b2d1fdc4bad319c666b7d2ca155f9 |
| crates/mu-model/src/state.rs | 5849cd61ea7dd8a29e3559e5be7012698952f0e3 | sha256:d2350fe715bcd9a9e38f73aaa542cd98afc3c033bb46579527b69691ed5e32d7 |
| crates/mu-model/src/state/fill.rs | 2e415685e0af13499634e3fb2d3138213e29a12c | sha256:08aa8dc57e2ed882fe05f7f3a99de6bcf62c9551c78dfb040bcef489e9f9f003 |
| crates/mu-model/src/state/lines.rs | bf9cd760904c00e210b7175cb7d89f7d8ae546cb | sha256:efb78ad89134193d0ba204eb3b7de9d2059c4cb2abe92aa836b40ca6ff1d6a30 |
| crates/mu-model/src/state/lines/tests.rs | adad5ba256d000162069b443b1d7c532cf5bf0cd | sha256:31b986021edea3007bafe1d1e23946fbbd4e6aa8baa11a6c49329b1f66fe3b55 |
| crates/mu-model/src/state/search.rs | b8ff732aa1d7fb43592e3345eebc9a51b688a67d | sha256:0af1f4993c89c507608aa31137f1199b248e39e7a38583d61dc9f94163867618 |
| crates/mu-model/src/text.rs | 2470d57c41193e32000a40c4444ba16deaafe42f | sha256:65aee4a57d6a7cdbf7fc2127fc397137f0146fc2fa450185e0f520bc4320c019 |
| crates/mu-model/tests/changes.rs | f65a39a3cf4b3c6d894735e57c47a6ae994e6fce | sha256:9cf83423372b3c5ffdeb6e729ee11dcae3385463a8c42bb0792790d0f7712a2b |
| crates/mu-model/tests/convert.rs | ad64015161db64f91a04d53d8c74c745c3a144b4 | sha256:a23053631d11c71ad8daa1cc90a2c12e668bf7e48eba347aa9058eb3d76b74d0 |
| crates/mu-model/tests/hidden.rs | 228dc1262b7ad7a160c1d16f3ce0cf2839e0b590 | sha256:38ee0669c342c4e321201c69694e96441d04cf46b1aeacb64ffb82df4d2ead68 |
| crates/mu-model/tests/lines.rs | 08f3ccbebdb2341b6a5e7cf590d5acd922f39ebc | sha256:0eded85c5c1fd6014a20d3a7fee45a74f2f477e24a19339e9aa1b3741a82b71e |
| crates/mu-model/tests/pictures.rs | 8f905a5d635b7276b0580bad35b1714247c5765b | sha256:5085f62eb96ce8d1d6f3cc22fc51dc220931ddc02aa26bdd607affc2d295166e |
| crates/mu-model/tests/quote.rs | 47ca68afca2a3591d1536d905706a62f2333e311 | sha256:211cc2aafed12a6e9c8b71b6c9c21a01c985f3e8322112c6ef3af86f0e6220cc |
| crates/mu-model/tests/search.rs | f93ef2c65821a5510b70cf7c06279a9bc4f8829e | sha256:0bcfb0a42ba238818096021ba12388fa48c623bffde5ed7f58bef9554e0e824a |
| crates/mu-model/tests/support/mod.rs | 5b96a21dca262747d9e38f7a5da952a02ac2993c | sha256:5ce8ddab07cb523d9f76a119f39c0bbdb54596817280cd2a849f956f41875b08 |
| crates/mu-model/tests/unfinished.rs | 741045aa39d57678a9e10169671fa964b21cb416 | sha256:de8ad3a8901439a90780c5165bce8f5dc137e6ed206b5d6ded747fe602224c91 |
| crates/mu-model/tests/unseen.rs | 7de88eca188ce3e15faabada305ec8441021ed98 | sha256:9a44e3f36a99c5e082fb4466fe52fcf148eac91fdeaa4c61d588960065f02dc1 |
| crates/mu-proto/proto/mu/v1/portal.proto | 10e96618f287bd9057ec0ca3fde6c977ac65a3bd | sha256:1cd003a1bf71a85f0c7ae0a8287106319e4f670dd0f3ce8842a06f69be15d9d6 |
| crates/mu-server/src/service.rs | e557a9ae768f9027c4fe6221c8289f76b4d62d83 | sha256:807ccee2493ac13c449a21e9e0edb2bc1656031f29e22a8a15e4ceccdfa7280d |
| crates/mu-server/src/store.rs | 0336219a5320fe2c98f9ff0fd0f0d67c070719f7 | sha256:394ffe10e5cf78d2a44c98244a1634431c90905b274bd31572f7049007f56308 |
| crates/mu-tui/examples/image-pane.rs | 2a097517096d754821de3c3c0b42a7f2e1519eaf | sha256:211cc2aafed12a6e9c8b71b6c9c21a01c985f3e8322112c6ef3af86f0e6220cc |
| crates/mu-tui/src/model/panes.rs | 5f70b5ac4d3bdd4dfc3685507d0ddd167326c77e | sha256:b872bfbfc1cd8e794890a6d8aa172c56b06f951ddc9aae036457553630fd767d |
| crates/mu-tui/src/pane.rs | 87b64401c7e13acdced11cfea65aab8b7942ae78 | sha256:565fc33f35abac9421ede1fc69af1936796ffd2931e7feb834c18d5dad189944 |
| crates/mu-tui/src/search_view.rs | f268f270046625b1ddc068ef68cdd679cde3383c | sha256:6ff0914acc25238f1b442f834d50dd854b7b2cdf5bfc160c393d491e89fde808 |
| crates/mu-tui/src/view.rs | cee4e2ac9cc8f4a3cae7cbb14117f742fff266ec | sha256:3813eca16def7f8ac006865562e7fe645d5b2113fa6531184a071887ca428aa6 |
| crates/mu-tui/src/window.rs | 1b8492b798d505ebe052c8a13e77e4743f5a717f | sha256:56b41705a4e4aeb657dcccbb520b4fcaeffca77a736148ef7d3d91d92a45bbd9 |
| crates/mu-tui/tests/app.rs | ee9d7a222c24c21c124cbc730e3f9bead2e5a392 | sha256:a43a860b41ec463dd7c9badc04055dba3a5e6f47e8ca840ea8e5c2a345d1f231 |
| crates/mu-tui/tests/arrange.rs | 244b600a1a3993cb879e87a80d72b8258be0574a | sha256:46ff959e4c91f01aab1bdd46e63e0b03954851dbeaa4194200f1844c6a446da0 |
| crates/mu-tui/tests/pane.rs | eeac31dd7742828966ed364f911f3d819ec0069b | sha256:76797d6ce6dc5252a8e5948f536283d8c4bbc160fc7aaa64056a2ebbc888d0bf |
| crates/mu-tui/tests/pictures.rs | 9829f1213faec73b557164fb75222e09c85ed987 | sha256:bf224bf1e4c0dc9191c9756a0bd7e7c361b34da08c81bf366fb66ed3079d714a |
| crates/mu-tui/tests/search_view.rs | f0c9c0ce3ce4871e1db35a42370283f9e7dfadf7 | sha256:75e3c0812f0adca00579a3eb65cf19f98cd1be529ac87c6776e5a5a7a07bb38d |
| crates/mu-tui/tests/snapshots/app__first_view_snapshot.snap | bd8e83fe93461eed7a267edbd4b11488367029ce | sha256:2beba48fd6c939196a29c09b17bbad976549da63567be2dfabaa3a686ac68add |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | 08f63e7796073d42821e3d6d1c113053b1b555fe | sha256:d3f43a55d8e94c9c02e0064d79a7620dc44d7c8b193ef09072e917133048f087 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_statusline_notice.snap | da5548f17e4dd326a368b94c1569b8df48319603 | sha256:84389439cc666661ef438655541b071d80e6c11e7f549711ac0ab1858b716184 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_system_line.snap | b76b2019cf738ea1afc80c81973cafe83a1c01b0 | sha256:d30c4b8e4427ef6afa5692110a183462dd37d712773a8d7bf84e29ea458e4918 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_warning_alert.snap | 8b43cdf86519142b114cbda270927d9c7474e1d1 | sha256:49073540af1b91c74c158137f83e9a751ec967b2f02e9bc50ac80986d268464e |
| crates/mu-tui/tests/snapshots/app__the_look_of_an_error_alert.snap | 8e77c09aa9a3b76dad000a0228dc3de5fc839b81 | sha256:9b82f67cd12e7dd814c9a8bc4fafee0a22d4f93d3f3cbfe937b15f43da151410 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | 409e6eb10182dbde3e07860c1083cc7a44442bb2 | sha256:252ac6f50876e742671ca9cf50d31fbf651842429ba9919b1a36f01fa80888d6 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_page.snap | c54de0e3314a9d738a6dd7a0cf4af575a5be2c74 | sha256:2a8f14f640573b93b915c147dcd93b239003a241a2ea5d62a4c85ca57c6100dc |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_palette.snap | edba5cbd0ee8e2af4b7dad5de6048b2bc6b503e3 | sha256:3ddac2b66c12c7a6a98073946a338c2c63072e3434c08ea87a04bbe1a4ea3f65 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_scroll_marks.snap | 090b3d31d3c65aa206d3e7e8f3d6d014b8cdc390 | sha256:92aa1af10307d904f2fc0cb001ba40d8ecb99ccd39a91063d027251b2e05c6f8 |
| crates/mu-tui/tests/status_column.rs | 1f99af5d5a5e660bc6138e9d322972c0d8a8d0c9 | sha256:8082dc2879bb441fef4947b3b6a60ca449bbd5bd75cc5722e00d0c941fa315df |
| crates/mu-tui/tests/support/mod.rs | c9a366746b6de1c5d456e8e27300a6a37be70423 | sha256:cfbe627e45622090c101cd3d92c54796a64d78ad78b62191b964fce67a1503e7 |
| crates/mu-tui/tests/update.rs | 18f2404cd738ca6e353173d70999ee3c85db778c | sha256:0a2534b00cf64d8c8c1b2129534e2ec992d79bbcc8e821e0376e7cb5a6e6941a |
| docs/src/content/docs/contributing/tui-style.md | 3e965f6d81b00cb1db14436892f1998c7a3f3df4 | sha256:8e82e8c0ce084d77f202f7b6051f3e1ea9d13fd3f57cca041f8baa1c4ada5a4f |
| docs/src/content/docs/decisions/client-chrome.md | 1c4aa02229bc4399af9d639aa7b55555064eedf8 | sha256:d664925e21e6c107cb3fe4d1c9738e3525ce524d2931cd848a15bbc257e863c9 |
| docs/src/content/docs/decisions/output-pane.md | 2419b5f00619802fd706e6949937fb98f0871593 | sha256:4bd3de3e63f18758194327594990be6a6150e8e13f4f6a78d68b12828fdbcb04 |
| docs/src/content/docs/glossary.md | a21f946e97940d4db773d33594b4f9eea0e9aeda | sha256:ff30c563a741b3001d310dfbb50d08d105a756b65dbd2e7c36e3dcf41c745bb4 |
| docs/src/content/docs/guides/client.md | c8a572f8e0cdbbfc7e2b5e956183249e47e52c38 | sha256:24faac2d3a1181c7ce0e456a84135f9b240de8e71c8ee098a1a02bce9340c726 |
| docs/src/content/docs/guides/layouts.md | 038b62f4e7512f216de8adbf026f0314200bbec7 | sha256:c252a55392c8db079f503f6ea85ae1d5dff767bbdda21a8ceb6892d3933e21d8 |
| openspec/changes/game-text-limits/.openspec.yaml | a0a6a1f402f89479fb225f707652e008c494b59a |  |
| openspec/changes/game-text-limits/clarify.md | 293a7d7f6697a7f27e0478b8e031d882337e1588 |  |
| openspec/changes/game-text-limits/design.md | b0e92ca19cae4d38f0c7f99a5e1dd662d2665508 |  |
| openspec/changes/game-text-limits/explore.md | cb8d178c87a75c5b18e5dc6d89230b40956cb16f |  |
| openspec/changes/game-text-limits/proposal.md | cfd228633aef0a813415d8f5237624b4565c3dbf |  |
| openspec/changes/game-text-limits/specs/client-config/spec.md | 3a49aa7c2fb3d1b913d8fa8eaf302dd59a0c7dee |  |
| openspec/changes/game-text-limits/specs/client-model/spec.md | 9f780b498ab1d1ca4ff564a7aa471d1e6337647b |  |
| openspec/changes/game-text-limits/specs/client-theme/spec.md | d609cea51325c50541f4c2ef49a9c470f60549c9 |  |
| openspec/changes/game-text-limits/specs/output-pane/spec.md | b846ec02cd8dc9d51a3a141dae290202866e2072 |  |
| openspec/changes/game-text-limits/specs/search-view/spec.md | 8299c744318f6982c47c41799390cd948b757b48 |  |
| openspec/changes/game-text-limits/specs/terminal-client/spec.md | 779941e94e0b9972f2b61a5d4848eed36bc071c1 |  |
| openspec/changes/game-text-limits/tasks.md | sha256:8939ff607f8eb0905607602e7fe4e97628c16939af5bf83b3dcac95735142c54 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-24)

Verdict approve at head aa9906e46e0efd58d0cccecc2911bbbd438f1929.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
