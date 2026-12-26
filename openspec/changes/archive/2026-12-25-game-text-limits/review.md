---
verdict: approve
phase: implementation
reviewed_at: 2026-12-26T00:39:15+00:00
head: 4c44fb04a0531f5c6957ec1fd8336c3f54f83349
round: 7
next_id: 18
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
| 1 | plan | pass | 5f5a2bd6e683a00d581b5ad38e35ca1d4ba7fa88 | b375617ca54444ae8c9a2833af39b73b6807b9a146a573656c912094d50bdbbe | 3efe799d3370 | approve-with-notes | 10 | 0 | 0 | 0 |  |
| 2 | plan | check | aa9906e46e0efd58d0cccecc2911bbbd438f1929 | f9106d5a072e293041042d9e6ba39fece0bd54e308197c55ae7d36f9f265942e | c9877556a324 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 455a9b32a5ca1549162db3af169dad519d10d94a | df2d61a984a663e08c5f82a9a1436642afb3535d7434aafe021c182b62212027 | 9a208bc13c03 | changes-requested | 4 | 0 | 0 | 10 |  |
| 4 | implementation | pass | 9042f6decacdd295c9330bc2019940c1e87d5ec9 | 8a5671844a8fa3af08af11716245ec3b40df3d46a51e73bc43553131ab04b016 | 0da23d7f62a1 | changes-requested | 2 | 0 | 0 | 4 |  |
| 5 | implementation | retry | f55fa115c8a8e4ad969a009cff62d8fcde98a0a0 | 8a5671844a8fa3af08af11716245ec3b40df3d46a51e73bc43553131ab04b016 | 0da23d7f62a1 | approve | 0 | 0 | 0 | 2 |  |
| 6 | implementation | pass | 6d75ca6690aeac5253ac11ec954abd2d8fad5785 | 01d5837daa74ff60a590ab31bbbfae4114f912e54921790841b5e4b401c414fd | 0da23d7f62a1 | approve | 0 | 0 | 0 | 0 |  |
| 7 | implementation | pass | 4c44fb04a0531f5c6957ec1fd8336c3f54f83349 | 37bf1cf70174ced199613d280892e10d34ab88aed7e7a5fb53556e18facc5295 | 0da23d7f62a1 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The field game-blink sets the blink of game text | MET | crates/mu-config/src/layer.rs:368 — "game_blink: Some(false),"; crates/mu-server/src/store.rs:878 — "game_blink: merged.game_blink.unwrap_or_default(),"; crates/mu-model/src/configure.rs:42 — "self.game_blink = reply.game_blink;"; crates/mu-model/src/convert.rs:32 — "slow_blink: self.blink && self.style.slow_blink,"; crates/mu-cli/tests/config_store.rs:1084 — "assert!(has_line(&output, "game-blink = false # default"));"; crates/mu-cli/tests/config_store.rs:1093 — "let of_the_device = "game-blink = false # clients/devices/laptop.toml";"; crates/mu-cli/tests/config_store.rs:1106 — "&["clients/global.toml", "game-blink"],"; crates/mu-tui/tests/app.rs:5078 — "assert_eq!(color_and_blink(&mut app, "alarm"), (Color::Red, false));"; crates/mu-tui/tests/app.rs:5086 — "assert_eq!(color_and_blink(&mut app, "alarm"), (Color::Red, true));"; crates/mu-tui/tests/app.rs:5100 — "assert_eq!(blink, [false, true]);"; crates/mu-model/tests/lines.rs:246 — "(styles_of(true, "\\x1b[5mx"), styles_of(true, "\\x1b[6my"))," |  | 7 |
| The fields of a client layer | MET | crates/mu-config/src/layer.rs:113 — "#[serde(deny_unknown_fields)]"; crates/mu-config/src/layer.rs:124 — "pub game_blink: Option<bool>,"; crates/mu-server/src/store.rs:530 — "Err(error) => return State::Bad(Notice::whole(path, &error.to_string())),"; crates/mu-cli/tests/config_store.rs:1072 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "server"]);"; crates/mu-cli/tests/config_store.rs:1078 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "colour"]);"; crates/mu-cli/tests/config_store.rs:1117 — "for line in ["echo = \\"hide\\"", "game-blink = true"] {"; crates/mu-cli/tests/config_store.rs:1188 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml:1:"]);"; crates/mu-cli/tests/config_store.rs:1204 — "one_line_with(&output, &["clients/global.toml"]);"; crates/mu-cli/tests/config_store.rs:1548 — ""layout = \\"bare\\" # clients/global.toml","; crates/mu-cli/tests/config_store.rs:1561 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "layout"]);"; crates/mu-cli/tests/config_store.rs:1567 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "colour"]);"; crates/mu-cli/tests/config_store.rs:1662 — ""world-layouts.\\"alpha/aria\\" = \\"bare\\" # clients/global.toml"" |  | 7 |
| The core leaves hidden characters out of a line | MET | crates/mu-model/src/hidden.rs:33 — "if at >= flag_end => hidden.push(at),"; crates/mu-model/src/convert.rs:70 — "let clean = match clean_styled(&out) {"; crates/mu-model/src/state/search.rs:810 — "convert(&event.text, &mut TextStyle::default(), rules.blink)"; crates/mu-model/tests/hidden.rs:75 — "assert_eq!(texts, ["ab"; 9]);"; crates/mu-model/tests/hidden.rs:86 — "assert_eq!(game(&flags).text, flags);"; crates/mu-model/tests/hidden.rs:140 — "("gold", vec![red(1, 4)], true)"; crates/mu-model/tests/hidden.rs:268 — "prop_assert!(!holds_hidden(&text), "{text:?}");" |  | 7 |
| A line says that hidden characters were left out | MET | crates/mu-model/src/text.rs:72 — "left_out: text.left_out \|\| !gone.is_empty(),"; crates/mu-model/src/state/lines.rs:175 — "left_out: text.left_out && kind == LineKind::Game,"; crates/mu-model/tests/hidden.rs:175 — "assert_eq!((line.text.as_str(), line.left_out), ("", true));"; crates/mu-model/tests/hidden.rs:169 — "assert_eq!(says, [false, false]);"; crates/mu-model/tests/hidden.rs:206 — "(LineKind::System, "connect aria ****".to_owned(), false),"; crates/mu-model/tests/pictures.rs:113 — "(LineKind::Image { event }, false)" |  | 7 |
| A picture keeps the URL that the event names | MET | crates/mu-model/src/state/lines.rs:391 — "LineKind::Image { .. } => without_controls(text),"; crates/mu-model/src/core.rs:269 — "state.outbox.effect(Effect::AskPicture { event, url });"; crates/mu-model/tests/pictures.rs:117 — "assert_eq!(pictures_of(&rig.take().0), [(event, url.to_owned())]);" |  | 7 |
| A prompt of only hidden characters changes nothing | MET | crates/mu-model/src/server.rs:259 — "let shown = has_visible_text(&text.text);"; crates/mu-model/src/server.rs:747 — "has_visible_text(&convert(&event.text, &mut TextStyle::default(), false).text)"; crates/mu-model/tests/hidden.rs:217 — "assert_eq!(page.unfinished, Some("HP: 10>".into()));"; crates/mu-model/tests/unseen.rs:332 — "assert!(!marks(&rig, \|rig\| rig.prompt(BRYN," |  | 7 |
| What ends an unfinished line | MET | crates/mu-model/src/key.rs:74 — "Self::Game \| Self::Image { .. } \| Self::Echo(Sender::Player) => true,"; crates/mu-model/src/state/lines.rs:381 — "if kind.ends_unfinished() {"; crates/mu-model/src/server.rs:232 — "for pane in self.panes.drop_unfinished(&owner) {"; crates/mu-model/tests/unfinished.rs:69 — "assert_eq!(main_bottom(&rig), above_prompt("unknown command /nosuch"));"; crates/mu-model/tests/unfinished.rs:95 — "assert_eq!(main_bottom(&rig), (Some("> look".to_owned()), None));"; crates/mu-model/tests/unfinished.rs:141 — "([true, true], [true, true], [None, None])"; crates/mu-model/tests/unfinished.rs:154 — "assert_eq!(main_bottom(&rig), (Some("connected".to_owned()), None));" |  | 7 |
| A change with lines says if it ends the unfinished line | MET | crates/mu-model/src/outbox.rs:177 — "new.ends_unfinished \|= line.kind.ends_unfinished();"; crates/mu-model/src/outbox.rs:184 — "ends_unfinished: line.kind.ends_unfinished(),"; crates/mu-model/tests/unfinished.rs:172 — "assert_eq!(ends, [(1, false)]);"; crates/mu-model/tests/unfinished.rs:184 — "assert_eq!(ends, [(2, true)]);" |  | 7 |
| The core gives blink only with the setting | MET | crates/mu-model/src/convert.rs:32 — "slow_blink: self.blink && self.style.slow_blink,"; crates/mu-model/src/configure.rs:42 — "self.game_blink = reply.game_blink;"; crates/mu-model/tests/lines.rs:231 — "([(); 3].map(\|()\| vec![red]), Default::default())"; crates/mu-model/tests/lines.rs:247 — "([(); 3].map(\|()\| vec![slow]), [(); 3].map(\|()\| vec![rapid]))"; crates/mu-model/tests/lines.rs:263 — "[("one".to_owned(), false), ("two".to_owned(), true)]" |  | 7 |
| A pane has no limit of styles | MET | crates/mu-model/src/state/lines.rs:35 — "struct StyleId(u32);"; crates/mu-model/src/state/lines.rs:158 — "self.style_ids = first_ids();"; crates/mu-model/src/state/lines.rs:163 — "let style = chunk.intern(&mut self.style_ids, run.style);"; crates/mu-model/src/state/lines/tests.rs:139 — "assert_eq!(ends, want);"; crates/mu-model/src/state/lines/tests.rs:151 — "assert_eq!(styles_of(&store, last as u64), want);"; crates/mu-model/src/state/lines/tests.rs:171 — "assert_eq!(colors, vec![colored(Color::Named(1)); CHUNK_LINES + 2]);"; crates/mu-model/src/state/lines/tests.rs:186 — "assert_eq!(kept_styles(&store), CHUNK_LINES + 1 + 2);" |  | 7 |
| The newest page holds the unfinished line | MET | crates/mu-model/src/state/lines.rs:429 — "unfinished: pane.unfinished.clone().filter(\|_\| before.is_none()),"; crates/mu-model/src/state/lines.rs:381 — "if kind.ends_unfinished() {"; crates/mu-model/src/key.rs:74 — "Self::Game \| Self::Image { .. } \| Self::Echo(Sender::Player) => true,"; crates/mu-model/tests/lines.rs:152 — "(Some("HP: 10>".to_owned()), each([0]))"; crates/mu-model/tests/lines.rs:164 — "(None, vec![(1, "You rest.".to_owned())])" |  | 7 |
| A line has a kind and no part of the theme | MET | crates/mu-model/src/state.rs:843 — "self.push_to(key, owner, LineKind::Notice(level), &text.into());"; crates/mu-model/src/server.rs:393 — "let text = convert(&event.text, &mut style, self.game_blink);"; crates/mu-model/src/convert.rs:32 — "slow_blink: self.blink && self.style.slow_blink,"; crates/mu-model/src/state/lines.rs:388 — ".then(\|\| owner.world().unwrap_or(crate::edge::CLIENT_OWNER));"; crates/mu-model/tests/lines.rs:175 — "(LineKind::Notice(Level::Warning), "unknown command /nosuch")"; crates/mu-model/tests/lines.rs:192 — "assert_eq!((line.text.as_str(), line.runs), ("ab", vec![red]));"; crates/mu-model/tests/lines.rs:231 — "([(); 3].map(\|()\| vec![red]), Default::default())"; crates/mu-model/tests/lines.rs:284 — "(Some(ARIA), "hi")"; crates/mu-model/tests/pictures.rs:113 — "(LineKind::Image { event }, false)" |  | 7 |
| The status column has a style | MET | crates/mu-config/src/theme.rs:550 — "(Part::SourceBar, style("#c678dd", false, false)),"; crates/mu-config/src/theme.rs:186 — "Self::SourceBar => "source-bar","; crates/mu-tui/src/view.rs:1138 — "draw_status(frame, (column, y), status, source_bar);"; crates/mu-tui/src/view.rs:645 — "draw_status(frame, (list.x, y), status, source_bar);"; crates/mu-tui/src/view.rs:1153 — "cell.set_char(status.glyph()).set_style(style);"; crates/mu-cli/tests/config_store.rs:1826 — "let line = "theme.source-bar.fg = \\"#c678dd\\" # default";"; crates/mu-config/tests/theme.rs:166 — "(Part::SourceBar, style(rgb(0xc6, 0x78, 0xdd), false, false)),"; crates/mu-tui/tests/status_column.rs:444 — "[(BAR.to_owned(), color), (SIGN.to_owned(), color)]"; crates/mu-tui/tests/status_column.rs:458 — "assert_eq!((cell.symbol(), cell.fg), (BAR, Color::Green));"; crates/mu-tui/tests/status_column.rs:468 — "(Color::Reset, Color::Red)" |  | 7 |
| Each output pane has a status column | MET | crates/mu-tui/src/view.rs:1132 — "x: area.x.saturating_add(1),"; crates/mu-tui/src/view.rs:1153 — "cell.set_char(status.glyph()).set_style(style);"; crates/mu-tui/tests/status_column.rs:158 — "[row(EMPTY, "a".repeat(79)), row(EMPTY, "a")]"; crates/mu-tui/tests/status_column.rs:174 — "assert_eq!(rows(&mut app, "side"), [row(EMPTY, "two")]);"; crates/mu-tui/tests/status_column.rs:192 — "[row(BAR, support::warning("unknown command /nosuch"))]"; crates/mu-tui/tests/status_column.rs:235 — "assert_eq!(placeholders, [1, 2]);"; crates/mu-tui/tests/status_column.rs:521 — "prop_assert!(*cell == empty \|\| *cell == sign, "{y}: {cell:?} for {text:?}");" |  | 7 |
| The source bar marks each line that the game did not send | MET | crates/mu-tui/src/window.rs:119 — "LineKind::System \| LineKind::Notice(_) \| LineKind::Echo(_) => true,"; crates/mu-tui/src/window.rs:120 — "LineKind::Game \| LineKind::Image { .. } => false,"; crates/mu-tui/src/pane.rs:740 — "status: Status::of(false, text.left_out),"; crates/mu-tui/tests/status_column.rs:259 — "[row(BAR, support::system("connected"))]"; crates/mu-tui/tests/status_column.rs:273 — "row(BAR, &command[79..]),"; crates/mu-tui/tests/status_column.rs:290 — "[row(BAR, "> look"), row(BAR, "> @@")]"; crates/mu-tui/tests/status_column.rs:298 — "assert_eq!(rows(&mut app, "main"), [row(EMPTY, "🔌 connect aria ****")]);"; crates/mu-tui/tests/status_column.rs:305 — "assert_eq!(rows(&mut app, "main"), [row(EMPTY, "> look")]);"; crates/mu-tui/tests/status_column.rs:312 — "assert_eq!(rows(&mut app, "main"), [row(EMPTY, "▎🔌 connected")]);"; crates/mu-tui/tests/status_column.rs:319 — "assert_eq!(rows(&mut app, "main"), [row(EMPTY, "HP: 10>")]);"; crates/mu-tui/tests/status_column.rs:338 — "row(EMPTY, "alpha/aria: hello")," |  | 7 |
| A sign marks a line with a hidden character | MET | crates/mu-tui/src/window.rs:122 — "let status = Status::of(added, line.left_out);"; crates/mu-tui/src/pane.rs:336 — "Drawn::Unfinished => unfinished,"; crates/mu-model/src/state/lines.rs:175 — "left_out: text.left_out && kind == LineKind::Game,"; crates/mu-tui/tests/status_column.rs:349 — "assert_eq!(rows(&mut app, "main"), [row(SIGN, "gold")]);"; crates/mu-tui/tests/status_column.rs:358 — "[row(SIGN, "a".repeat(79)), row(SIGN, "a")]"; crates/mu-tui/tests/status_column.rs:366 — "assert_eq!(rows(&mut app, "main"), [row(SIGN, "HP>")]);"; crates/mu-tui/tests/status_column.rs:373 — "assert_eq!(rows(&mut app, "main"), [row(EMPTY, "a\\u{fffd}b")]);" |  | 7 |
| A cell of the status column maps to the start of its row | MET | crates/mu-tui/src/pane.rs:641 — "let x = if x.checked_add(1) == Some(geometry.x) {"; crates/mu-tui/src/pane.rs:650 — "let Drawn::Text { line, row } = drawn.drawn else {"; crates/mu-tui/tests/status_column.rs:386 — "assert_eq!(drag(&mut app, (0, FIRST), (last, FIRST)), copy(line));"; crates/mu-tui/tests/status_column.rs:393 — "assert_eq!(drag(&mut app, (4, FIRST), (0, FIRST)), copy("gold"));"; crates/mu-tui/tests/status_column.rs:401 — "assert_eq!(drag(&mut app, (0, row), (3, row)), copy("bcd"));"; crates/mu-tui/tests/status_column.rs:414 — "assert_eq!(effects, []);" |  | 7 |
| The pane shows one unfinished line | MET | crates/mu-tui/src/pane.rs:198 — "if new.ends_unfinished {"; crates/mu-tui/src/pane.rs:221 — "if line.kind.ends_unfinished() {"; crates/mu-model/src/key.rs:75 — "Self::System \| Self::Notice(_) \| Self::Echo(Sender::System) => false,"; crates/mu-tui/tests/pane.rs:363 — "assert!(!shown.iter().any(\|row\| row == "hel"), "{shown:?}");"; crates/mu-tui/tests/pane.rs:389 — "assert_eq!(shown[3], "Password:");"; crates/mu-tui/tests/app.rs:746 — "assert_eq!(rows[1..], ["HP: 10>"]);"; crates/mu-tui/tests/app.rs:771 — "assert_eq!(rows[rows.len() - 2..], ["> @@", "HP: 10>"]);" |  | 7 |
| The search view has a status column | MET | crates/mu-tui/src/view.rs:645 — "draw_status(frame, (list.x, y), status, source_bar);"; crates/mu-tui/src/view.rs:656 — "frame.buffer_mut().set_style(whole, selected);"; crates/mu-tui/src/view.rs:311 — "view.wrap_to(area.width.saturating_sub(4), &model.caps.profile);"; crates/mu-tui/src/search_view.rs:1016 — ".and_then(\|found\| Status::of(found.sent, found.left_out)),"; crates/mu-model/src/state/search.rs:807 — "let shown: Vec<String> = parts.into_iter().map(\|part\| clean(&plain(part))).collect();"; crates/mu-model/src/state/search.rs:812 — "let places = query.and_then(\|query\| query.find(&text));"; crates/mu-tui/tests/search_view.rs:2544 — "[status_row("▎", "> look"), status_row(" ", "> look")]"; crates/mu-tui/tests/search_view.rs:2552 — "assert_eq!(status_rows(&mut app), [status_row("▎", "> ab")]);"; crates/mu-tui/tests/search_view.rs:2562 — "assert_eq!(bars, ["▎", "▎"], "{rows:?}");"; crates/mu-tui/tests/search_view.rs:2570 — "assert_eq!(status_rows(&mut app), [status_row("\\u{fffd}", "gold")]);"; crates/mu-tui/tests/search_view.rs:2580 — "assert_eq!(matched(&buffer, "gold coin")[5..], [true; 4]);"; crates/mu-tui/tests/search_view.rs:2592 — "assert!(cell.modifier.contains(Modifier::REVERSED), "{cell:?}");"; crates/mu-tui/tests/search_view.rs:2599 — "assert_eq!(status_rows(&mut app), [status_row(" ", text)]);"; crates/mu-tui/tests/search_view.rs:2611 — "status_row(" ", "replay ends")," |  | 7 |
| Lines show their source | MET | crates/mu-tui/src/window.rs:119 — "LineKind::System \| LineKind::Notice(_) \| LineKind::Echo(_) => true,"; crates/mu-tui/src/view.rs:1138 — "draw_status(frame, (column, y), status, source_bar);"; crates/mu-model/src/convert.rs:67 — "walk(input, &SCREEN, &mut converter);"; crates/mu-model/src/text.rs:94 — "let prefix = if index == 0 { "> " } else { "  " };"; crates/mu-tui/tests/app.rs:325 — "assert_eq!(sent_rows(&mut app), ["> hello"]);"; crates/mu-tui/tests/app.rs:345 — ""hi there\\u{fffd}\\u{fffd}\\u{fffd}~\\u{a0}.","; crates/mu-tui/tests/app.rs:657 — "(vec![(Color::Red, Modifier::BOLD); 3], plain(6))"; crates/mu-tui/tests/app.rs:669 — "assert_eq!(rows(&mut app), ["before", "abc"]);"; crates/mu-tui/tests/status_column.rs:298 — "assert_eq!(rows(&mut app, "main"), [row(EMPTY, "🔌 connect aria ****")]);"; crates/mu-tui/tests/status_column.rs:259 — "[row(BAR, support::system("connected"))]" |  | 7 |
| An unfinished line shows once | MET | crates/mu-tui/src/pane.rs:198 — "if new.ends_unfinished {"; crates/mu-model/src/key.rs:74 — "Self::Game \| Self::Image { .. } \| Self::Echo(Sender::Player) => true,"; crates/mu-model/src/server.rs:232 — "for pane in self.panes.drop_unfinished(&owner) {"; crates/mu-model/src/server.rs:256 — "&mut self.session.at(index).style(),"; crates/mu-cli/tests/client.rs:530 — "assert_eq!(shown, [" hello"], "{}", client.contents());"; crates/mu-tui/tests/app.rs:707 — "assert_eq!(screen(&mut app)[19], "Name:");"; crates/mu-tui/tests/app.rs:715 — "assert_eq!(rows(&mut app), ["abred"]);"; crates/mu-tui/tests/app.rs:728 — "assert_eq!(looks(&cells_of(&mut app, "plain")), plain(5));"; crates/mu-tui/tests/app.rs:806 — "assert_eq!(rows(&mut app), ["a", "next"]);"; crates/mu-tui/tests/app.rs:782 — "assert_eq!(rows[rows.len() - 2..], [notice.as_str(), "HP: 10>"]);"; crates/mu-tui/tests/app.rs:798 — "assert!(!rows.iter().any(\|row\| row == "HP: 10>"), "{rows:?}");" |  | 7 |
| The client measures character widths at startup | MET | crates/mu-tui/src/run.rs:123 — ".and_then(\|()\| probe::run(terminal.backend_mut(), probe::WAIT));"; crates/mu-tui/src/probe.rs:61 — "let mut out = String::from("\\x1b[?2027$p\\x1b[?2027h\\x1b[H");"; crates/mu-tui/src/probe.rs:501 — "outcome.profile = Profile::learn(&measured);"; crates/mu-tui/src/view.rs:1132 — "x: area.x.saturating_add(1),"; crates/mu-cli/tests/client.rs:429 — "x_at(&client, 9).await;"; crates/mu-cli/tests/client.rs:439 — "x_at(&client, 3).await;"; crates/mu-cli/tests/client.rs:471 — "editor_rows(rows, 1) == ["z"]" |  | 7 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The default with its source | crates/mu-cli/tests/config_store.rs: the_default_of_game_blink | covered | pass | 7 |
| No blink by default | crates/mu-tui/tests/app.rs: game_text_does_not_blink | covered | pass | 7 |
| Blink on | crates/mu-tui/tests/app.rs: game_text_blinks_with_the_setting | covered | pass | 7 |
| A reload | crates/mu-tui/tests/app.rs: a_reload_of_game_blink_acts_on_new_lines | covered | pass | 7 |
| A device sets the field | crates/mu-cli/tests/config_store.rs: a_device_sets_game_blink | covered | pass | 7 |
| A bad value | crates/mu-cli/tests/config_store.rs: a_bad_game_blink_value | covered | pass | 7 |
| A server table | crates/mu-cli/tests/config_store.rs: a_server_table | covered | pass | 7 |
| An unknown field | crates/mu-cli/tests/config_store.rs: an_unknown_field | covered | pass | 7 |
| Not TOML | crates/mu-cli/tests/config_store.rs: not_toml | covered | pass | 7 |
| A file that cannot be read | crates/mu-cli/tests/config_store.rs: a_file_that_cannot_be_read | covered | pass | 7 |
| The three new fields | crates/mu-cli/tests/config_store.rs: the_three_new_fields | covered | pass | 7 |
| A layout table | crates/mu-cli/tests/config_store.rs: a_layout_table | covered | pass | 7 |
| An unknown field of tabs | crates/mu-cli/tests/config_store.rs: an_unknown_field_of_tabs | covered | pass | 7 |
| A world layouts table | crates/mu-cli/tests/config_store.rs: a_world_layouts_table | covered | pass | 7 |
| A character that turns the order around | crates/mu-model/tests/hidden.rs: a_direction_character_goes | covered | pass | 7 |
| Each direction character | crates/mu-model/tests/hidden.rs: each_direction_character_goes | covered | pass | 7 |
| Hidden tag characters | crates/mu-model/tests/hidden.rs: hidden_tags_go | covered | pass | 7 |
| The three flags | crates/mu-model/tests/hidden.rs: the_three_flags_stay | covered | pass | 7 |
| A flag that is not one of the three | crates/mu-model/tests/hidden.rs: another_flag_loses_its_tags | covered | pass | 7 |
| A hidden character inside a flag | crates/mu-model/tests/hidden.rs: a_hidden_character_inside_a_flag | covered | pass | 7 |
| Characters that stay | crates/mu-model/tests/hidden.rs: the_other_format_characters_stay | covered | pass | 7 |
| The style after a hidden character | crates/mu-model/tests/hidden.rs: the_style_after_a_hidden_character | covered | pass | 7 |
| A prompt | crates/mu-model/tests/hidden.rs: a_prompt_with_a_hidden_character | covered | pass | 7 |
| A line of a search | crates/mu-model/tests/hidden.rs: a_line_of_a_search | covered | pass | 7 |
| A quote | crates/mu-model/tests/hidden.rs: a_quote_of_the_line | covered | pass | 7 |
| A line with a hidden character | crates/mu-model/tests/hidden.rs: the_line_says_that_a_character_was_left_out | covered | pass | 7 |
| A line with none | crates/mu-model/tests/hidden.rs: a_line_with_none_says_no | covered | pass | 7 |
| A line of only hidden characters | crates/mu-model/tests/hidden.rs: a_line_of_only_hidden_characters | covered | pass | 7 |
| A sent line | crates/mu-model/tests/hidden.rs: a_sent_line_says_no | covered | pass | 7 |
| A notice and a line of the system | crates/mu-model/tests/hidden.rs: a_notice_and_a_line_of_the_system_say_no | covered | pass | 7 |
| A line of a picture | crates/mu-model/tests/pictures.rs: a_url_with_a_hidden_character | covered | pass | 7 |
| A URL with a hidden character | crates/mu-model/tests/pictures.rs: a_url_with_a_hidden_character | covered | pass | 7 |
| A pane with a prompt | crates/mu-model/tests/hidden.rs: a_prompt_of_only_hidden_characters_keeps_the_unfinished_line | covered | pass | 7 |
| No unseen mark | crates/mu-model/tests/unseen.rs: a_prompt_of_only_hidden_characters_does_not_mark | covered | pass | 7 |
| A notice | crates/mu-model/tests/unfinished.rs: a_notice_keeps_it | covered | pass | 7 |
| A line of the system | crates/mu-model/tests/unfinished.rs: a_line_of_the_system_keeps_it | covered | pass | 7 |
| An anti-idle line | crates/mu-model/tests/unfinished.rs: an_anti_idle_line_keeps_it | covered | pass | 7 |
| The echo in the same pane | crates/mu-model/tests/unfinished.rs: the_echo_in_the_same_pane_ends_it | covered | pass | 7 |
| The echo in another pane | crates/mu-model/tests/unfinished.rs: the_echo_in_another_pane_keeps_it | covered | pass | 7 |
| A line of a script | crates/mu-model/tests/unfinished.rs: a_line_of_a_script_ends_it | covered | pass | 7 |
| A disconnect | crates/mu-model/tests/unfinished.rs: a_disconnect_ends_it_in_each_pane | covered | pass | 7 |
| A connect | crates/mu-model/tests/unfinished.rs: a_connect_ends_it | covered | pass | 7 |
| Another world disconnects | crates/mu-model/tests/unfinished.rs: a_disconnect_of_another_world_keeps_it | covered | pass | 7 |
| Only a notice | crates/mu-model/tests/unfinished.rs: a_change_with_only_a_notice | covered | pass | 7 |
| A line of the game and a line of the system in one change | crates/mu-model/tests/unfinished.rs: a_change_with_a_game_line_and_a_line_of_the_system | covered | pass | 7 |
| Blink is off | crates/mu-model/tests/lines.rs: blink_is_off | covered | pass | 7 |
| Blink is on | crates/mu-model/tests/lines.rs: blink_is_on | covered | pass | 7 |
| A change between two lines | crates/mu-model/tests/lines.rs: a_change_of_blink_between_two_lines | covered | pass | 7 |
| More than 65536 styles | crates/mu-model/src/state/lines/tests.rs: more_than_65536_styles | covered | pass | 7 |
| More than 65536 styles in a few lines | crates/mu-model/src/state/lines/tests.rs: more_than_65536_styles_in_one_chunk | covered | pass | 7 |
| The same style in lines that follow each other | crates/mu-model/src/state/lines/tests.rs: the_first_line_of_a_chunk_has_its_styles | covered | pass | 7 |
| The first line after a reset | crates/mu-model/src/state/lines/tests.rs: the_first_line_of_a_chunk_has_its_styles | covered | pass | 7 |
| The same style in many lines | crates/mu-model/src/state/lines/tests.rs: the_styles_of_a_line_stay_after_a_freed_chunk | covered | pass | 7 |
| A prompt | crates/mu-model/tests/lines.rs: a_prompt_is_the_unfinished_line | covered | pass | 7 |
| The line after a prompt | crates/mu-model/tests/lines.rs: the_next_line_removes_the_prompt | covered | pass | 7 |
| A notice | crates/mu-model/tests/lines.rs: a_notice_has_its_kind | covered | pass | 7 |
| A line with a color of the game | crates/mu-model/tests/lines.rs: a_game_color_is_a_run | covered | pass | 7 |
| A pane of all worlds | crates/mu-model/tests/lines.rs: a_line_names_its_owner | covered | pass | 7 |
| The part shows with its source | crates/mu-cli/tests/config_store.rs: the_source_bar_shows_with_its_source | covered | pass | 7 |
| The built-in color | crates/mu-tui/tests/status_column.rs: the_built_in_color | covered | pass | 7 |
| A layer sets the part | crates/mu-tui/tests/status_column.rs: a_layer_sets_the_source_bar | covered | pass | 7 |
| A game line with a background color | crates/mu-tui/tests/status_column.rs: a_game_background_stays_out | covered | pass | 7 |
| One column less | crates/mu-tui/tests/status_column.rs: a_line_of_80_letters_takes_two_rows | covered | pass | 7 |
| Two panes next to each other | crates/mu-tui/tests/status_column.rs: two_panes_next_to_each_other | covered | pass | 7 |
| A terminal with wide glyphs | crates/mu-tui/tests/status_column.rs: the_bar_with_wide_ambiguous_characters | covered | pass | 7 |
| A picture | crates/mu-tui/tests/status_column.rs: a_picture_starts_in_the_second_column | covered | pass | 7 |
| A line of the system | crates/mu-tui/tests/status_column.rs: a_system_line_has_the_bar | covered | pass | 7 |
| A notice that wraps | crates/mu-tui/tests/status_column.rs: each_row_of_a_notice_has_the_bar | covered | pass | 7 |
| An echo and an anti-idle line | crates/mu-tui/tests/status_column.rs: an_echo_and_an_anti_idle_line_have_the_bar | covered | pass | 7 |
| A game copies a line of the system | crates/mu-tui/tests/status_column.rs: a_game_copies_a_system_line | covered | pass | 7 |
| A game copies an echo | crates/mu-tui/tests/status_column.rs: a_game_copies_an_echo | covered | pass | 7 |
| A game draws the bar | crates/mu-tui/tests/status_column.rs: a_game_draws_the_bar | covered | pass | 7 |
| A prompt | crates/mu-tui/tests/status_column.rs: a_prompt_has_no_bar | covered | pass | 7 |
| A pane of all worlds | crates/mu-tui/tests/status_column.rs: a_pane_of_all_worlds | covered | pass | 7 |
| A line of the game | crates/mu-tui/tests/status_column.rs: a_hidden_character_gives_the_sign | covered | pass | 7 |
| A line that wraps | crates/mu-tui/tests/status_column.rs: each_row_of_the_line_has_the_sign | covered | pass | 7 |
| A prompt with a hidden character | crates/mu-tui/tests/status_column.rs: a_prompt_with_a_hidden_character_has_the_sign | covered | pass | 7 |
| A control character | crates/mu-tui/tests/status_column.rs: a_control_character_gives_no_sign | covered | pass | 7 |
| A drag from the status column | crates/mu-tui/tests/status_column.rs: a_drag_from_the_column | covered | pass | 7 |
| A drag to the status column | crates/mu-tui/tests/status_column.rs: a_drag_to_the_column | covered | pass | 7 |
| The second row of a line | crates/mu-tui/tests/status_column.rs: a_drag_from_the_column_of_the_second_row | covered | pass | 7 |
| The status column of a prompt | crates/mu-tui/tests/status_column.rs: a_press_on_the_column_of_a_prompt | covered | pass | 7 |
| Replaced by the finished line | crates/mu-tui/tests/pane.rs: unfinished_line_replaced_by_line | covered | pass | 7 |
| Replaced by a new unfinished line | crates/mu-tui/tests/pane.rs: unfinished_line_replaced_by_unfinished_line | covered | pass | 7 |
| A line that does not end it | crates/mu-tui/tests/app.rs: a_login_while_a_prompt_shows | covered | pass | 7 |
| A sent line and a copy of it | crates/mu-tui/tests/search_view.rs: a_sent_line_and_a_copy_of_it | covered | pass | 7 |
| A sent line with a color code | crates/mu-tui/tests/search_view.rs: a_sent_line_with_a_color_code | covered | pass | 7 |
| A sent line of two rows | crates/mu-tui/tests/search_view.rs: a_sent_line_of_two_rows_has_the_bar | covered | pass | 7 |
| A line with a hidden character | crates/mu-tui/tests/search_view.rs: a_line_with_a_hidden_character_has_the_sign | covered | pass | 7 |
| The matched characters of a line with a hidden character | crates/mu-tui/tests/search_view.rs: the_matches_of_a_line_with_a_hidden_character | covered | pass | 7 |
| A selected sent line | crates/mu-tui/tests/search_view.rs: a_selected_sent_line_keeps_the_bar | covered | pass | 7 |
| The width of the lines | crates/mu-tui/tests/search_view.rs: a_line_of_76_letters_takes_one_row | covered | pass | 7 |
| The header and the footer of a quote | crates/mu-tui/tests/search_view.rs: the_header_and_the_footer_have_no_bar | covered | pass | 7 |
| Prefixes | crates/mu-tui/tests/app.rs: line_prefixes | covered | pass | 7 |
| Control characters | crates/mu-tui/tests/app.rs: control_characters_are_replaced | covered | pass | 7 |
| Colors | crates/mu-tui/tests/app.rs: colors | covered | pass | 7 |
| Other escape sequences | crates/mu-tui/tests/app.rs: other_escape_sequences | covered | pass | 7 |
| A line of the game that copies a system line | crates/mu-tui/tests/status_column.rs: a_game_copies_a_system_line | covered | pass | 7 |
| A line in two reads | crates/mu-cli/tests/client.rs: line_in_two_reads | covered | pass | 7 |
| A prompt with no line end | crates/mu-tui/tests/app.rs: prompt_with_no_line_end | covered | pass | 7 |
| A read that ends inside an escape sequence | crates/mu-tui/tests/app.rs: read_ends_inside_an_escape | covered | pass | 7 |
| A prompt does not carry its style | crates/mu-tui/tests/app.rs: prompt_does_not_carry_its_style | covered | pass | 7 |
| An open OSC | crates/mu-tui/tests/app.rs: open_osc | covered | pass | 7 |
| A notice while a prompt shows | crates/mu-tui/tests/app.rs: a_notice_while_a_prompt_shows | covered | pass | 7 |
| A disconnect while a prompt shows | crates/mu-tui/tests/app.rs: a_disconnect_while_a_prompt_shows | covered | pass | 7 |
| A terminal that adds code point widths | crates/mu-cli/tests/client.rs: probe_adds_code_point_widths | covered | pass | 7 |
| A terminal that does not answer | crates/mu-cli/tests/client.rs: probe_with_no_answer | covered | pass | 7 |
| A late answer | crates/mu-cli/tests/client.rs: late_answer | covered | pass | 7 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-model --lib --locked` (round 7)
- exit 0: `cargo nextest run -p mu-model --locked` (round 7)
- exit 0: `cargo nextest run -p mu-config -p mu-server -p mu-cli --locked -E 'test(/game_blink|field_path|defaults|layer/)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/blink/)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --locked` (round 7)
- exit 0: `cargo nextest run -p mu-config -p mu-cli --locked -E 'test(/theme|source_bar|built/)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test client --locked` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked` (round 7)
- exit 0: `ls .changes/unreleased` (round 7)
- exit 0: `mise run check` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=late_answer)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=line_in_two_reads)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=probe_adds_code_point_widths)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=probe_with_no_answer)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_bad_game_blink_value)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_device_sets_game_blink)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_file_that_cannot_be_read)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_layout_table)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_server_table)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_world_layouts_table)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_tabs)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=not_toml)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_default_of_game_blink)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_source_bar_shows_with_its_source)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_three_new_fields)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/::more_than_65536_styles$/)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/::more_than_65536_styles_in_one_chunk$/)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/::the_first_line_of_a_chunk_has_its_styles$/)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/::the_styles_of_a_line_stay_after_a_freed_chunk$/)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=a_direction_character_goes)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=a_hidden_character_inside_a_flag)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=a_line_of_a_search)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=a_line_of_only_hidden_characters)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=a_line_with_none_says_no)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=a_notice_and_a_line_of_the_system_say_no)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=a_prompt_of_only_hidden_characters_keeps_the_unfinished_line)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=a_prompt_with_a_hidden_character)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=a_quote_of_the_line)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=a_sent_line_says_no)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=another_flag_loses_its_tags)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=each_direction_character_goes)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=hidden_tags_go)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=the_line_says_that_a_character_was_left_out)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=the_other_format_characters_stay)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=the_style_after_a_hidden_character)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test hidden --locked -E 'test(=the_three_flags_stay)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_change_of_blink_between_two_lines)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_game_color_is_a_run)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_line_names_its_owner)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_notice_has_its_kind)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_prompt_is_the_unfinished_line)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=blink_is_off)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=blink_is_on)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=the_next_line_removes_the_prompt)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test pictures --locked -E 'test(=a_url_with_a_hidden_character)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test unfinished --locked -E 'test(=a_change_with_a_game_line_and_a_line_of_the_system)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test unfinished --locked -E 'test(=a_change_with_only_a_notice)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test unfinished --locked -E 'test(=a_connect_ends_it)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test unfinished --locked -E 'test(=a_disconnect_ends_it_in_each_pane)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test unfinished --locked -E 'test(=a_disconnect_of_another_world_keeps_it)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test unfinished --locked -E 'test(=a_line_of_a_script_ends_it)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test unfinished --locked -E 'test(=a_line_of_the_system_keeps_it)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test unfinished --locked -E 'test(=a_notice_keeps_it)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test unfinished --locked -E 'test(=an_anti_idle_line_keeps_it)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test unfinished --locked -E 'test(=the_echo_in_another_pane_keeps_it)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test unfinished --locked -E 'test(=the_echo_in_the_same_pane_ends_it)'` (round 7)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_prompt_of_only_hidden_characters_does_not_mark)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_disconnect_while_a_prompt_shows)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_login_while_a_prompt_shows)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_notice_while_a_prompt_shows)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_reload_of_game_blink_acts_on_new_lines)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=colors)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=control_characters_are_replaced)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=game_text_blinks_with_the_setting)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=game_text_does_not_blink)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=line_prefixes)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=open_osc)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=other_escape_sequences)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=prompt_does_not_carry_its_style)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=prompt_with_no_line_end)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=read_ends_inside_an_escape)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=unfinished_line_replaced_by_unfinished_line)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_line_of_76_letters_takes_one_row)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_line_with_a_hidden_character_has_the_sign)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_selected_sent_line_keeps_the_bar)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_sent_line_and_a_copy_of_it)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_sent_line_of_two_rows_has_the_bar)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_sent_line_with_a_color_code)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_header_and_the_footer_have_no_bar)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_matches_of_a_line_with_a_hidden_character)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_control_character_gives_no_sign)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_drag_from_the_column)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_drag_from_the_column_of_the_second_row)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_drag_to_the_column)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_game_background_stays_out)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_game_copies_a_system_line)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_game_copies_an_echo)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_game_draws_the_bar)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_hidden_character_gives_the_sign)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_layer_sets_the_source_bar)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_line_of_80_letters_takes_two_rows)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_pane_of_all_worlds)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_picture_starts_in_the_second_column)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_press_on_the_column_of_a_prompt)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_prompt_has_no_bar)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_prompt_with_a_hidden_character_has_the_sign)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=a_system_line_has_the_bar)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=an_echo_and_an_anti_idle_line_have_the_bar)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=each_row_of_a_notice_has_the_bar)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=each_row_of_the_line_has_the_sign)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=the_bar_with_wide_ambiguous_characters)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=the_built_in_color)'` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test status_column --locked -E 'test(=two_panes_next_to_each_other)'` (round 7)
- exit 0: `mise run docs:check` (round 7)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=unfinished_line_replaced_by_line)'` (round 7)

## Dropped

None.

## Lens notes

- verify: Each read check of tasks.md holds at head: design.md, guides/client.md, guides/layouts.md, contributing/tui-style.md, decisions/output-pane.md, decisions/client-chrome.md and glossary.md. The two Unicode sources of task 1.1 were not opened, because they are outside the repository.
- verify: The scenarios of blink on the screen start from a configuration reply in the test, and not from a file and `mu config reload`. The tests of config_store.rs prove the way from the layer file to that reply.
- verify: D1 says that the helper for the ends of the runs takes the new length of each character. The helper `without` of crates/mu-model/src/text.rs takes the bytes of the characters that go. The rule and the control map still share this one helper, so this has no consequence.
- verify: The text of an image line can hold a hidden character. This is the exception that D2 and I1 of design.md record, and the requirement `A picture keeps the URL that the event names` needs it, so it lowers no grade.
- verify: The tests of this batch drive the core with no driver and no other thread, so none of them relies on a wait.
- verify: Batch 3 grades two requirements and reads no read check of tasks.md, because batch 1 reads them.
- verify: This batch read the code and the tests of its one requirement, and D7 and D8 only as far as they set the style of the status column. The other batches read the other decisions and invariants.
- verify: No test reads the color of the status column in the search view. The tests there read the glyph and the attribute reverse. The code at crates/mu-tui/src/view.rs:645 passes the style of source-bar, and no scenario of this requirement names the search view.
- verify: The test a_layer_sets_the_source_bar gives the client a reply with the field, not a file clients/global.toml. The merge of a layer into the reply is generic over the parts of the theme, and the earlier tests of the theme in crates/mu-cli/tests/config_store.rs cover it.
- verify: unlisted-edge: a new client with an older server gets a theme with no source-bar entry, so the bar and the sign show in the default color of the terminal.
- verify: In a pane with free rows, the newest line stays at the top and the unfinished line is on the last row, so empty rows are between them. The tests of `A line that does not end it` compare the rows that are not empty. The placement is the same as before this change.
- verify: No test in the diff reads the status column of an image line or of a line of a script on the screen. The code gives neither a source bar, by the match of the kinds in crates/mu-tui/src/window.rs, and no scenario asks for a screen check.
- verify: The tests of this batch run the client, its core and the drawn buffer in one thread, so none of them has a wait.
- verify: the_matches_of_a_line_with_a_hidden_character checks the style of the nine cells of the text and only the symbol of the status cell. The code gives the status cell the style of source-bar alone, so the scenario holds.
- verify: R-16 and R-17 are fixed at head: a_notice_while_a_prompt_shows dismisses the alert bar before it reads the row of the notice.
- verify: No single test puts the system line and its copy by the game on one screen. Three tests together assert each part of that scenario.
- verify: Batch 7 read no read check of tasks.md, because batch 1 reads them. apply.json lists no open task.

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
| R-11 | 3 | 4 | blocker | in-change | wrong-behaviour | ["path","crates/mu-tui/src/view.rs",1153] | resolved | resolved in round 4 from fixed e3be520d38181ac267b6a62ef652656d2c8e999b | 3 |  | severity? should-fix 0.76 | On a terminal that draws an ambiguous character two cells wide, the text of a row with the source bar does not start in the second column. The buffer gives the glyph one cell, so the diff gives the text cell directly after it, and the backend writes that cell with no cursor move. The cursor of that terminal is already in the third column, so the text starts there. The scenario `A terminal with wide glyphs` asks for the second column. Its test reads a TestBackend buffer, which holds no terminal widths, so it cannot see this. |
| R-12 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/status_column.rs",409] | resolved | resolved in round 4 from fixed ca22ec20cddd97f036a6fd60d841460e7d1fbd8b | 3 |  |  | `a_press_on_the_column_of_a_prompt` does not press the row of the prompt. It presses row 3 of the screen, directly below the line `hello`. The pane draws a prompt on its last row, which is row 19 in this layout. Row 3 is empty, so `PaneState::position` gives none because no drawn row has that y. The test passes also if the status column of a prompt starts a selection. |
| R-14 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Each output pane has a status column"] | resolved | resolved in round 4 from fixed e3be520d38181ac267b6a62ef652656d2c8e999b | 3 |  |  | the requirement 'Each output pane has a status column' is PARTIAL: The scenario `A terminal with wide glyphs` says "the text starts in the second column". Input with the wrong result: a notice on a terminal that draws U+258E two cells wide. The client writes the glyph and then the text with no cursor move, so the text starts in the third column (ver-1). The test reads only the buffer. The other three scenarios hold and have tests. |
| R-15 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A cell of the status column maps to the start of its row"] | resolved | resolved in round 4 from fixed ca22ec20cddd97f036a6fd60d841460e7d1fbd8b | 3 |  |  | the requirement 'A cell of the status column maps to the start of its row' is PARTIAL: The code holds for each scenario. The scenario `The status column of a prompt` has no test that fails without its behavior: its test presses the empty row 3, and the prompt is on row 19 (ver-2). The other three scenarios have tests. |
| R-16 | 4 | 5 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",780] | resolved | resolved in round 5 from fixed 48fcb74db99f59890676d39118a118782f9752ca | 4 |  |  | `a_notice_while_a_prompt_shows` does not read the line of the notice. `/nosuch` gives a warning, so the alert bar shows the same text over the top row of the pane, which is the only row of the notice here. The test reads that row with no dismiss. `draw_alert_bar` thus gives the expected text, also if the pane gets no line for the notice. No other test checks on the screen that the notice shows above the prompt. |
| R-17 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An unfinished line shows once"] | resolved | resolved in round 5 from fixed 48fcb74db99f59890676d39118a118782f9752ca | 4 |  |  | the requirement 'An unfinished line shows once' is PARTIAL: The code holds for the sentence and for each scenario. The scenario `A notice while a prompt shows` has no screen test that fails if the row of the notice is missing. `a_notice_while_a_prompt_shows` reads the alert bar, which covers that row and shows the same text (ver-1). The other six scenarios have tests that hold. |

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
| crates/mu-cli/tests/client.rs | 1cf0374fbec82f4952746994e7511ab709e22213 | sha256:2f5c7957a64ac4b72b7332ae75eef024143d8b6f62e34f7ccf2e4084065409b0 |
| crates/mu-cli/tests/config_store.rs | 36f2a9bc87279a4a591e733f8bf7d036c22c961b | sha256:6c6484d0faae2ed5b2283cf9b5590b043f7f9ed3609f8e273562763d87310425 |
| crates/mu-cli/tests/screen_text.rs | 8a7ac3d2e7858b1c1f089b10b822d2d939848c7f | sha256:8a86f20c5b50667e18a17e17bd178fef43090182fb2444156a74dd1fd00c399c |
| crates/mu-cli/tests/support/mod.rs | 19c4564af325c43882000357de331c361e759c7b | sha256:e88a380d46382790aa82a6b6638e8466ee732a2e3876b4566a98651f686886f8 |
| crates/mu-cli/tests/support/process.rs | 5c00a52b83142b5b332aff6f7ad209067f61477c | sha256:235818ce47e440e116539da796f1ebc13730e2c65a0e8b32a1ab59bb1561a355 |
| crates/mu-config/src/ansi.rs | 5c4e531bbf161d789e6103f74b3e4257b0d70785 | sha256:792969ef092cb575956a3dacbb96eaf704ca5e75493bf9b2ff88997580982953 |
| crates/mu-config/src/layer.rs | 4f767b1adaf325f16b93ab22c5fe09c8bc987e51 | sha256:687795b3c00af753666bcec144dd1b946bbc35e0ddc51d5bc19cd9a39a9a5841 |
| crates/mu-config/src/theme.rs | 3adbea7ab8ec6e3a5e5ac139e13ded337c361f3d | sha256:b6f413936d96ceebb86bef3d954c9e35b7c91a2e11a0a51fcc85505ec9620df0 |
| crates/mu-config/tests/theme.rs | d47a2319ff28dc2f4f914e7be12e00d8e108842a | sha256:1a1a8cfe7043d670b7bc491972719bbf4da1e0ad10988048f4e9883f02be4518 |
| crates/mu-core/src/journal.rs | dba9f7d13931d4531a5bdb2dae63e540b6198c19 | sha256:ff2b482bb7e5a412082b0ff6faeb2da0bd43e56811f9390a62efc11a805c7461 |
| crates/mu-core/src/journal/file.rs | 3e431adcc37adb201cf1e5eb35205d7b60d3376a | sha256:7929bc06f659ba9fee5cdf9e29b77068bba58c6248c3fb7e2fc81943d7819abd |
| crates/mu-model/src/configure.rs | bd9a9ffa26c25a306860ba02378b0bd0a3f43191 | sha256:98f1fb0a94506e5f06d2c5449ac0afca0131dbf2b3126e0ecfa0b338718c2439 |
| crates/mu-model/src/convert.rs | 2da3d1261e7c939598fc4812415bcac46b4328b5 | sha256:1ff39f4911ef76fc9ff2b414345be12f59322f5a354be50dc48fd853deb69e25 |
| crates/mu-model/src/edge.rs | 4be0ee96d8a428f273068843b1413c2675b1a9cd | sha256:75c3a7519906f2bcf23798ca38ce0e3f8758c760d1510122092a56cc613e4bc3 |
| crates/mu-model/src/hidden.rs | 97f4b897111b463df1286cb18386c9ee2d1332d1 | sha256:9715874362d336fe1e7cf1fb43961a60ceaed53d7fd6dd4aea800761f4f189e3 |
| crates/mu-model/src/key.rs | 4cc3f00cdf4cdac547c6f7c237ba203b724aca34 | sha256:9921c7b7b399add984819505355f9e87000f210ece65756f747b57d8f353618d |
| crates/mu-model/src/lib.rs | 6d5f26f67d962d8405474018894304fb678e8793 | sha256:ba31acd53abd4e37aaf29ffcfec16576e57be175f3955916cb54cf49086dcd08 |
| crates/mu-model/src/outbox.rs | 1f017e6f7d8c90c611cb5b43c7836427106be91a | sha256:2d15015191389e6cdffa9a7eb1c97fedff46f1ac1f60d9db91f566e0eb39dbbe |
| crates/mu-model/src/server.rs | dee2098117fea93068b5b94dd6777007e1520275 | sha256:b456f4402634fb92393d6c2e11ccdbdf20a63c90178b870c413bb624364e92ed |
| crates/mu-model/src/state.rs | 5849cd61ea7dd8a29e3559e5be7012698952f0e3 | sha256:d2350fe715bcd9a9e38f73aaa542cd98afc3c033bb46579527b69691ed5e32d7 |
| crates/mu-model/src/state/fill.rs | 2e415685e0af13499634e3fb2d3138213e29a12c | sha256:08aa8dc57e2ed882fe05f7f3a99de6bcf62c9551c78dfb040bcef489e9f9f003 |
| crates/mu-model/src/state/lines.rs | 2fa7ef2b5079c087ddc82bfebdaa7e3cd00ca1e9 | sha256:7c56783cd778ff59c5f3055549805b730cd9a6ecf0694f9e8dcc009b054e33db |
| crates/mu-model/src/state/lines/tests.rs | 171a0cfd045f54ec598b0e59acca97f579bcbb94 | sha256:298eb567fa5cd0e0f550277f54e0c1d96c1faa6490385321cfdf7d8201c2ab3b |
| crates/mu-model/src/state/search.rs | 1315ae20ceb529024b5996d34f247da2885927f2 | sha256:9a6686570675443e124d9b4ac7f907f968133b3b3521c5389c60dfe67953e9d7 |
| crates/mu-model/src/text.rs | f0a3596312d1f5c67d767ea02a99783534747617 | sha256:be225d889b02b636a0dd43e71ad3fe6cd51cfd1060be678ae788849c72c052e9 |
| crates/mu-model/tests/changes.rs | 16eb82b033bd4f56f2241e499fb381ccfa21c24d | sha256:8eaabda763ef85c554dad59b744a941d23f42dcd37e97c08954bb0b5da6850e1 |
| crates/mu-model/tests/convert.rs | ad64015161db64f91a04d53d8c74c745c3a144b4 | sha256:a23053631d11c71ad8daa1cc90a2c12e668bf7e48eba347aa9058eb3d76b74d0 |
| crates/mu-model/tests/fill.rs | 7f99a8e84204db761c4e85e24d2e5875075c0a81 | sha256:162c3ca3fe73bd5eec746ce772f7580687195f384de3657f763021b21504256b |
| crates/mu-model/tests/hidden.rs | 37e97c622806749f3e152300a4514efc6f5a5394 | sha256:26c9a24e9d3d0495513b71b4cdfa3687f0d3965c62cc89bd1d6b438e1cecda46 |
| crates/mu-model/tests/lines.rs | 08f3ccbebdb2341b6a5e7cf590d5acd922f39ebc | sha256:0eded85c5c1fd6014a20d3a7fee45a74f2f477e24a19339e9aa1b3741a82b71e |
| crates/mu-model/tests/pictures.rs | 8f905a5d635b7276b0580bad35b1714247c5765b | sha256:5085f62eb96ce8d1d6f3cc22fc51dc220931ddc02aa26bdd607affc2d295166e |
| crates/mu-model/tests/quote.rs | 47ca68afca2a3591d1536d905706a62f2333e311 | sha256:211cc2aafed12a6e9c8b71b6c9c21a01c985f3e8322112c6ef3af86f0e6220cc |
| crates/mu-model/tests/search.rs | ee1efd57c8bc579f6636f2274477cdf6bc4296c6 | sha256:eb8ae06e7813d30b32dbc0e5222662b2b341da612cbd25524bf6dbd9627b688a |
| crates/mu-model/tests/support/mod.rs | 5b96a21dca262747d9e38f7a5da952a02ac2993c | sha256:5ce8ddab07cb523d9f76a119f39c0bbdb54596817280cd2a849f956f41875b08 |
| crates/mu-model/tests/unfinished.rs | 741045aa39d57678a9e10169671fa964b21cb416 | sha256:de8ad3a8901439a90780c5165bce8f5dc137e6ed206b5d6ded747fe602224c91 |
| crates/mu-model/tests/unseen.rs | 7de88eca188ce3e15faabada305ec8441021ed98 | sha256:9a44e3f36a99c5e082fb4466fe52fcf148eac91fdeaa4c61d588960065f02dc1 |
| crates/mu-proto/proto/mu/v1/portal.proto | 10e96618f287bd9057ec0ca3fde6c977ac65a3bd | sha256:1cd003a1bf71a85f0c7ae0a8287106319e4f670dd0f3ce8842a06f69be15d9d6 |
| crates/mu-server/src/service.rs | e557a9ae768f9027c4fe6221c8289f76b4d62d83 | sha256:807ccee2493ac13c449a21e9e0edb2bc1656031f29e22a8a15e4ceccdfa7280d |
| crates/mu-server/src/store.rs | 0336219a5320fe2c98f9ff0fd0f0d67c070719f7 | sha256:394ffe10e5cf78d2a44c98244a1634431c90905b274bd31572f7049007f56308 |
| crates/mu-tui/examples/image-pane.rs | 2a097517096d754821de3c3c0b42a7f2e1519eaf | sha256:211cc2aafed12a6e9c8b71b6c9c21a01c985f3e8322112c6ef3af86f0e6220cc |
| crates/mu-tui/src/model/panes.rs | 5f70b5ac4d3bdd4dfc3685507d0ddd167326c77e | sha256:b872bfbfc1cd8e794890a6d8aa172c56b06f951ddc9aae036457553630fd767d |
| crates/mu-tui/src/pane.rs | a9a8f06762adc301f8a3c20ed9b924e3b27b5d04 | sha256:01b44cceb9311a0e1a55d5eae00b5c4eb32c0e30d4827fe18d2b58c04b312c26 |
| crates/mu-tui/src/search_view.rs | f268f270046625b1ddc068ef68cdd679cde3383c | sha256:6ff0914acc25238f1b442f834d50dd854b7b2cdf5bfc160c393d491e89fde808 |
| crates/mu-tui/src/view.rs | 6fd2e31e4a964d91d9da4d07fb0f449265eafe84 | sha256:c2a912a0ba4e049a7a72608ea9f8d770517b9c7c1d005282f6ec9fae438f2c04 |
| crates/mu-tui/src/window.rs | b5446426e72f239fee1773abd3a4b3614479d638 | sha256:95a320ad256361488f0feb569c1283602f4c200f1a7645356508a527e95051f7 |
| crates/mu-tui/tests/app.rs | 1afcc5867f7318c2780ac8ee1a75b4282963dc5c | sha256:41a0c8d4eb33603851caa5c918669a48fc0706524456a1dc0819d474be4a1314 |
| crates/mu-tui/tests/arrange.rs | 94a4c1f66226ef96ae8104bda7d8bf7bee1c2d03 | sha256:8170ca4dfdd44f0ff94c0d5315bc7648673e00757016db8a80ea85ae15542460 |
| crates/mu-tui/tests/pane.rs | 0eedc47b5538122dce167861faf690f319dc1519 | sha256:2061cf70345bfa563475fb9697922fac6244ef019a0653fe208c28da7158ee58 |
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
| crates/mu-tui/tests/status_column.rs | 296c8860e136d14faf20fd5fa4c0e9fa26b20e4e | sha256:fc1e0a9c9a139fe3b7798656a71aebb64e78bcd9d4fa06f7d647e6760e1686fb |
| crates/mu-tui/tests/support/mod.rs | e0e10e8930b4be559443398f0421827923425ba6 | sha256:80d280319588fec07a52fdc518fe9e462a4752a42a559122cfc74872660d8a0a |
| crates/mu-tui/tests/update.rs | 5df76c588db80a05808a31ae315444230ab3bb40 | sha256:00d321ea5ee497804e8ff01f59d1d16758b823625ec687eac3e4f7d78e61e6ef |
| docs/pictures/tapes/pairing-host.tape | 54890b2932c81f0ebe6c2cba38a416f36780a057 | sha256:d7177a3b85d07d695848b99608f3e64d4ac1e3db7e708379003ab938496d52c6 |
| docs/public/recordings/devices.mp4 | 6c38b370d92a11a3f35b010dcb7f0ee17f0b2947 |  |
| docs/public/recordings/devices.png | 1bc79c0000a8f75a92dcdfd8b29e334b5d3b8d67 |  |
| docs/public/recordings/devices.webm | 91765fda373ab80152deba9d5cb4ff8b0cb786fc |  |
| docs/public/recordings/pairing.mp4 | 687185c1b6d81f27abde888dc80519c3ad324973 |  |
| docs/public/recordings/pairing.png | ca933dee54420a18a77f71bb3dc31ceef2f2edf1 |  |
| docs/public/recordings/pairing.webm | bc4e8dd62ef08ef839fcfecbe0148967203a6b51 |  |
| docs/public/recordings/panes.mp4 | 2ead9ed83715ff0c8c6f6cd07d1c9bb1bed2c1c5 |  |
| docs/public/recordings/panes.png | 3af7323265ed29d50d9dcde6dcd9b2c1c42c014c |  |
| docs/public/recordings/panes.webm | b59744fe730a12967615db1d4b559cb30e093d3a |  |
| docs/public/recordings/stay-connected.mp4 | 499e53f899834927e415176fa2d02a0b5b1da66e |  |
| docs/public/recordings/stay-connected.png | 5f2da51220af6c793967b3ff0722d06299ed2068 |  |
| docs/public/recordings/stay-connected.webm | f92e0abaeed6706320bbbb23fba414bca471f3e3 |  |
| docs/src/assets/pictures/arrange.png | 3af7323265ed29d50d9dcde6dcd9b2c1c42c014c |  |
| docs/src/assets/pictures/arranged.png | a35390cdd6785e18b058c9098f6ec24c55e6ced9 |  |
| docs/src/assets/pictures/back.png | 43f85fdb6f5204614eb82672bb5ee44f07005f4e |  |
| docs/src/assets/pictures/devices.png | 1bc79c0000a8f75a92dcdfd8b29e334b5d3b8d67 |  |
| docs/src/assets/pictures/paired.png | 0cceccef7d757cb7890bd65421b3cc70177ae93e |  |
| docs/src/assets/pictures/pairing-code.png | ca933dee54420a18a77f71bb3dc31ceef2f2edf1 |  |
| docs/src/assets/pictures/panes.png | 5f2da51220af6c793967b3ff0722d06299ed2068 |  |
| docs/src/assets/pictures/quit-hint.png | 915dc3dda5261a0a5ea31ddc1ad01adeb5ad0ecf |  |
| docs/src/assets/pictures/search.png | b9debfdcf974e99079236c8a24ee456a6a5aff38 |  |
| docs/src/content/docs/contributing/tui-style.md | 5ece29955e6de32d6b9cc25ead990bcf0a2f67a1 | sha256:7417e1cc351a73080b07036d037be81941e9b2b5f8dbefe0e1d71c44395c3569 |
| docs/src/content/docs/decisions/client-chrome.md | 1c4aa02229bc4399af9d639aa7b55555064eedf8 | sha256:d664925e21e6c107cb3fe4d1c9738e3525ce524d2931cd848a15bbc257e863c9 |
| docs/src/content/docs/decisions/output-pane.md | 2419b5f00619802fd706e6949937fb98f0871593 | sha256:4bd3de3e63f18758194327594990be6a6150e8e13f4f6a78d68b12828fdbcb04 |
| docs/src/content/docs/glossary.md | c59f9f1175670f5232c909262ec94b8a149ed5ed | sha256:27f9efa9fab1687a54dbe1c58e1fe22f6ddaad9e8db5604b85704321ea33b5a9 |
| docs/src/content/docs/guides/client.md | 17f08e2016ff9ed08d981ad2ed64c58c56421da5 | sha256:48c7b21a05c8a0643bf7d6246d2fc285437e32ce8eea805caedf8a4869274850 |
| docs/src/content/docs/guides/layouts.md | 038b62f4e7512f216de8adbf026f0314200bbec7 | sha256:c252a55392c8db079f503f6ea85ae1d5dff767bbdda21a8ceb6892d3933e21d8 |
| docs/src/content/docs/start/first-run.md | 2bfa48d81a7eb5fbd6a731a3dccd96d61b8f2498 | sha256:7e284146400e9dc07cfd11ad0e1ec767a63b283565c16acb64b020ea384511de |
| docs/src/content/docs/start/first-world.md | 28e96007c72c877c0ec7ebbd319d4d5c3dd337f6 | sha256:3ad9ac5a685f678feea0a175d535aeab65ab8d2ae7c1f2ca8e46213af78c528f |
| openspec/changes/game-text-limits/.openspec.yaml | a0a6a1f402f89479fb225f707652e008c494b59a |  |
| openspec/changes/game-text-limits/clarify.md | 293a7d7f6697a7f27e0478b8e031d882337e1588 |  |
| openspec/changes/game-text-limits/design.md | f9d2eff74fde4b88285dcd9f44e491ae86635f69 |  |
| openspec/changes/game-text-limits/explore.md | cb8d178c87a75c5b18e5dc6d89230b40956cb16f |  |
| openspec/changes/game-text-limits/proposal.md | cfd228633aef0a813415d8f5237624b4565c3dbf |  |
| openspec/changes/game-text-limits/specs/client-config/spec.md | 3a49aa7c2fb3d1b913d8fa8eaf302dd59a0c7dee |  |
| openspec/changes/game-text-limits/specs/client-model/spec.md | 9f780b498ab1d1ca4ff564a7aa471d1e6337647b |  |
| openspec/changes/game-text-limits/specs/client-theme/spec.md | d609cea51325c50541f4c2ef49a9c470f60549c9 |  |
| openspec/changes/game-text-limits/specs/output-pane/spec.md | 2917428f28db7eb5e3cc74080465f865e08a977b |  |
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
