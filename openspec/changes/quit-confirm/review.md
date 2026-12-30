---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-30T16:21:56+00:00
head: cfbe40d38fb8d088922c1a65d5c5953ed020ead7
round: 5
next_id: 25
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
| R-19 | verify | blocker | in-change | ctrl_c_ends_the_sequence still passes when the check that stops Ctrl+C from acting as `c` after the leader is removed. Ctrl+G and Ctrl+C then run `leader c`, which opens the list of commands. That also empties the waiting steps and shows no confirm box, so the first assertion holds. The second Ctrl+C then opens the confirm box through the binding of `client-quit` in [keys.modal], so the last assertion holds too. No other test presses Ctrl+C after the leader. | crates/mu-tui/tests/app.rs:8309 — "assert!(app.waiting().is_empty() && !asks(&mut app));" | In ctrl_c_ends_the_sequence, also assert `app.modal().is_none()` after Ctrl+G and Ctrl+C, before the second Ctrl+C. |  | severity? suggestion 0.68 | false-test |
| R-22 | verify | blocker | in-change | the requirement 'A key that is not a next key ends the sequence' is PARTIAL: The code does all that the requirement states. The gap is in the tests, for the sentence "That key SHALL do nothing else. This SHALL hold for Esc, for Ctrl+C". The only test of Ctrl+C still passes if Ctrl+G and Ctrl+C open the list of commands through `leader c`. See ver-1. | review > requirement — "A key that is not a next key ends the sequence" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-23 | verify | blocker | in-change | the requirement 'The client restores the terminal' is PARTIAL: The code does all that the requirement states. The gap is in the test of the scenario 'Bracketed paste at the start and at exit', for 'before its first frame'. The test reads the output at the greeting, which comes in a later frame than the first one, so a mode that goes on between the two passes. See ver-1. | review > requirement — "The client restores the terminal" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-24 | verify | blocker | in-change | the requirement 'The client turns on the kitty keyboard protocol' is PARTIAL: The code does all that the requirement states. The gap is in the test of the scenario 'A terminal with the protocol', for 'before its first frame'. The test checks only that the push is in the output when the greeting shows, which is after the first frame, so a later push passes. See ver-2. | review > requirement — "The client turns on the kitty keyboard protocol" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-20 | verify | should-fix | in-change | The test of 'Bracketed paste at the start and at exit' does not prove 'before its first frame'. It reads the output after the greeting shows. The client draws its first frame before it takes any change of its core, so the greeting comes in a later frame. A client that turns on mode 2004 between those two frames passes the test. | crates/mu-cli/tests/client.rs:844 — "assert!(holds(&client.output(), on.as_bytes()));" | In a_mode_at_the_start_and_at_exit, assert that the first place of the sequence that turns the mode on is before the first place of BEGIN_UPDATE in the output. |  |  | false-test |
| R-21 | verify | should-fix | in-change | The test of 'A terminal with the protocol' does not prove 'before its first frame'. It checks only that the push is in the output when the greeting shows, and the first frame of the client comes before the frame with the greeting. A client that pushes the flag after its first frame passes the test. | crates/mu-cli/tests/client.rs:964 — "assert!(holds(&client.output(), PUSH_FLAG));" | In terminal_with_kitty_keyboard, assert that the first place of PUSH_FLAG is before the first place of BEGIN_UPDATE in the output. |  |  | false-test |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 0081b8e5d806e745847437d10fb8530a87abf7e7 | f713ddeb9b8b0de3add38a7547591393aa56de9ec0f9880cc5b94bf6b07d5205 | 7092266a88ea | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | 4790c3427bf514ecfa3d64fb1103e25ff1600508 | 1627f7a5424374ad21057b153b52e720d707e1bd5c48563d4ce010d89779e5da | aef017a46c11 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 76e5242f6a1f33f4d9f90b958a299a8b3f28eb97 | e2c2ff046f6015a2004c88fea0667465fb0bb9730b5a29da331bbf0ad58eae6c | aef017a46c11 | changes-requested | 3 | 0 | 0 | 15 |  |
| 4 | implementation | retry | 705e9c9440d9ec34a355e9f45b33ac8ff1df7446 | e2c2ff046f6015a2004c88fea0667465fb0bb9730b5a29da331bbf0ad58eae6c | aef017a46c11 | approve | 0 | 0 | 0 | 3 |  |
| 5 | implementation | pass | cfbe40d38fb8d088922c1a65d5c5953ed020ead7 | 797cdf7028a06325181b7526079bb2ac3ca739d1665cdc07017b7c8d19e3a53b | fb8bd20856b4 | changes-requested | 6 | 0 | 0 | 0 |  |

## Judge

judge: 6 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The command client-quit leaves if nothing is lost | MET | crates/mu-tui/src/update.rs:1353 — "if model.losses().is_empty() {"; crates/mu-tui/src/update.rs:1365 — "model.sync();"; crates/mu-tui/src/update.rs:1803 — "model.pose().set_text("");"; crates/mu-tui/src/drafts.rs:300 — "text.len() > DRAFT_MAX \|\| state.draft.known_id().is_some_and(is_unsaved)"; crates/mu-tui/src/drafts.rs:302 — "Owner::Client \| Owner::Worlds(_) => true,"; crates/mu-tui/tests/question.rs:643 — "assert_eq!(quit_from_the_list(&mut app), [Effect::Quit]);"; crates/mu-tui/tests/question.rs:651 — "assert!(says(&mut app, ONE_LINE));"; crates/mu-tui/tests/question.rs:660 — "assert_eq!((asks(&mut app), app.modal().is_none()), (true, true));"; crates/mu-tui/tests/question.rs:673 — "assert!(says(&mut app, LOST));"; crates/mu-tui/tests/question.rs:683 — "assert!(says(&mut app, LOST));"; crates/mu-tui/tests/question.rs:704 — "assert!(ends(&key(&mut app, KeyCode::Enter)));"; crates/mu-cli/tests/client.rs:1278 — "wait_text(&client, "1 line not sent yet is dropped").await;"; crates/mu-cli/tests/client.rs:1306 — "shows_help(rows) && rows.iter().any(\|row\| row.contains("│ world-connect"))"; crates/mu-cli/tests/drafts.rs:288 — "client.send(b"/client-quit\\r");" |  | 5 |
| The table keys.confirm binds the keys of the confirm box | MET | crates/mu-config/src/default-keys.toml:159 — "[keys.confirm]"; crates/mu-server/src/store.rs:889 — "confirm_bindings: keys.confirm.into_iter().collect(),"; crates/mu-tui/src/update.rs:585 — "match keymap.get_exact(key).map(\|bound\| bound.entry.entry().name) {"; crates/mu-tui/tests/question.rs:381 — "assert!(ends(&key(&mut app, KeyCode::Char('y'))));"; crates/mu-tui/tests/question.rs:392 — "Some(vec!["enter leaves, esc stays".to_owned()])"; crates/mu-cli/tests/config_store.rs:522 — "let line = "\\n\\"q\\" = \\"modal-close\\" # clients/devices/laptop.toml\\n";"; crates/mu-server/tests/store.rs:156 — "[pair("q", "modal-close"), pair("y", "none")]"; crates/mu-config/tests/keys.rs:436 — "bound("space", "modal-run")," |  | 5 |
| A bad binding of a confirm key makes its layer bad | MET | crates/mu-config/src/layer.rs:582 — "if context == KeyContext::Confirm"; crates/mu-config/src/layer.rs:640 — "if !entry.contexts.has(context) {"; crates/mu-cli/tests/config_store.rs:558 — "&["clients/global.toml", "ctrl+c", "client-quit"],"; crates/mu-cli/tests/config_store.rs:570 — "&["clients/global.toml", "wheel-down"],"; crates/mu-config/tests/keys.rs:352 — "assert_eq!(taken, ["modal-close", "modal-run"]);" |  | 5 |
| A confirm keymap with no answer is refused | MET | crates/mu-tui/src/config.rs:26 — "KeyContext::Confirm if !ANSWERS.iter().all(is_bound) => Some(format!("; crates/mu-tui/src/config.rs:78 — "let keymap = why.as_ref().map_or(keymap, \|_\| Keymap::default_of(context));"; crates/mu-tui/tests/question.rs:884 — "assert_eq!(key(&mut app, KeyCode::Char('y')), []);"; crates/mu-tui/tests/question.rs:894 — "assert!(ends(&key(&mut app, KeyCode::Enter)));"; crates/mu-tui/tests/question.rs:913 — "assert_eq!(confirm_warning(&app), None);"; crates/mu-cli/tests/config_store.rs:547 — "assert!(!stderr.contains("clients/global.toml"), "{stderr}");" |  | 5 |
| A bad binding of a modal key makes its layer bad | MET | crates/mu-config/src/layer.rs:303 — "CONFIRM_TABLE => Ok(KeyContext::Confirm),"; crates/mu-config/src/layer.rs:641 — "return Err(error(not_in(context, entry)));"; crates/mu-cli/tests/config_store.rs:418 — "&["clients/global.toml", "ctrl+n", "world-next"],"; crates/mu-cli/tests/config_store.rs:427 — "&["clients/global.toml", "alt+x", "modal-run"],"; crates/mu-cli/tests/config_store.rs:437 — "stderr_has(&show_dir(&dir).await, &["clients/global.toml", "editor"]);" |  | 5 |
| The keys table holds the panes context | MET | crates/mu-config/src/layer.rs:307 — "the only tables in keys are modal, completion, arrange and confirm"; crates/mu-config/src/entries.rs:310 — "answer("modal-close"),"; crates/mu-cli/tests/client.rs:4980 — "rows.iter().any(\|row\| row.contains("╭Commands"))"; crates/mu-cli/tests/config_store.rs:485 — "&["clients/global.toml", "alt+s", "arrange-save"]," |  | 5 |
| A bad key sequence makes its layer bad | MET | crates/mu-config/src/layer.rs:577 — "if is_sequence && context != KeyContext::Panes {"; crates/mu-cli/tests/config_store.rs:2432 — "stderr_has(&show_dir(&dir).await, &["clients/global.toml", "ctrl+o x"]);"; crates/mu-config/tests/keys.rs:705 — ""ctrl+o x is a key sequence, and only the table keys takes one""; crates/mu-config/tests/keys.rs:653 — "("ctrl+o a b c d", "", "at most 4 keys")," |  | 5 |
| A small screen takes only a quit and its answer | MET | crates/mu-tui/src/update.rs:486 — "if model.asks_to_leave {"; crates/mu-tui/src/update.rs:491 — "Some(bound) if bound.entry == EntryId::of("client-quit") => {"; crates/mu-tui/src/update.rs:429 — "if model.asks_to_leave \|\| model.too_small() \|\| model.seen.load.is_some() {"; crates/mu-tui/src/update.rs:1072 — "if model.asks_to_leave \|\| model.too_small() \|\| model.seen.load.is_some() {"; crates/mu-tui/src/config.rs:127 — "self.keys.end_sequence();"; crates/mu-tui/tests/app.rs:8695 — "assert_eq!((effects, app.input().as_str()), (vec![], "draft"));"; crates/mu-tui/tests/app.rs:8707 — "assert_eq!((effects, app.input().as_str()), (vec![], ""));"; crates/mu-tui/tests/app.rs:8719 — "assert_eq!((app.waiting().is_empty(), app.input().as_str()), (true, ""));"; crates/mu-tui/tests/app.rs:8742 — "assert_eq!(after, "need 40x8, have 30x24");"; crates/mu-tui/tests/app.rs:8650 — "assert_eq!(rows[0], format!("1 unsent; {LEAVE}"));"; crates/mu-cli/tests/client.rs:5703 — "client.quit().await;" |  | 5 |
| The client needs a screen of 40 columns and 8 rows | MET | crates/mu-tui/src/view.rs:128 — "if model.too_small() {"; crates/mu-tui/src/view.rs:206 — "let text = short_question(model).unwrap_or_else(\|\| {"; crates/mu-tui/src/question.rs:47 — "format!("{losses}leave? {yes} yes, {no} no")"; crates/mu-tui/tests/app.rs:8582 — "assert_eq!(rows[0], "need 40x8, have 39x24");"; crates/mu-tui/tests/app.rs:8589 — "assert_eq!(rows[0], "need 40x8, have 80x7");"; crates/mu-tui/tests/app.rs:8595 — "assert_eq!(rows_sized(&mut app, 1, 1), ["n"]);"; crates/mu-tui/tests/app.rs:8615 — "assert!(rows[1..].iter().all(String::is_empty), "{rows:#?}");"; crates/mu-tui/tests/app.rs:8641 — "assert_eq!(rows[0], format!("1 unsent; {LEAVE}"));"; crates/mu-tui/tests/app.rs:8730 — "assert_eq!(rows_sized(&mut app, 39, 24)[0], LEAVE);"; crates/mu-cli/tests/client.rs:5694 — ".wait_screen("a hidden cursor", vt100::Screen::hide_cursor)" |  | 5 |
| A snapshot names the drafts that are not saved | MET | crates/mu-model/src/state/drafts.rs:79 — "let ids: HashSet<_> = ids.chain(&self.without_file).copied().collect();"; crates/mu-model/src/drafts.rs:214 — "ids: self.0.iter().map(\|each\| each.id).collect(),"; crates/mu-model/src/state.rs:980 — "\|\| a.unsaved_drafts != b.unsaved_drafts"; crates/mu-model/tests/drafts.rs:285 — "assert_eq!(change, Some(parts(&[StatePart::Drafts])));"; crates/mu-model/tests/drafts.rs:363 — "assert_eq!(written(Err(disk_full(&[draft]))), named_ids(&[draft]));"; crates/mu-model/tests/drafts.rs:1004 — "assert_eq!(unsaved(&client), named_ids(&[notes]));"; crates/mu-model/tests/drafts.rs:1059 — "assert_eq!(rig.core.snapshot().unsaved_drafts, named_ids(&[draft]));" |  | 5 |
| The default keys of the modal context | MET | crates/mu-config/src/default-keys.toml:88 — ""ctrl+c" = "client-quit""; crates/mu-tui/src/update.rs:1371 — "model.modal = None;"; crates/mu-tui/src/update.rs:1372 — "model.asks_to_leave = true;"; crates/mu-tui/tests/app.rs:1619 — "assert!(app.modal().is_none() && asks(&mut app), "Ctrl+{c}");"; crates/mu-tui/tests/app.rs:1620 — "assert!(enter_leaves(&mut app), "Ctrl+{c}");"; crates/mu-tui/tests/app.rs:1573 — "assert!(shows(&mut app, "1 line not sent yet is dropped"));"; crates/mu-tui/tests/update.rs:2804 — "input == "/modal-run" && effects.is_empty() && notice.contains("/modal-run")," |  | 5 |
| The default keys of the completion context | MET | crates/mu-config/src/default-keys.toml:111 — ""ctrl+d" = "client-quit""; crates/mu-tui/src/update.rs:692 — "if let Some(bound) = keys.get_exact(&key) {"; crates/mu-tui/src/update.rs:1371 — "model.modal = None;"; crates/mu-tui/tests/app.rs:1632 — "assert!(menu_rows(&app).is_none() && asks(&mut app));"; crates/mu-tui/tests/app.rs:1633 — "assert!(enter_leaves(&mut app));"; crates/mu-tui/tests/app.rs:7384 — "assert_eq!((after_tab, menu_selected(&app)), (Some(1), Some(0)));"; crates/mu-tui/tests/app.rs:7494 — "(true, "/disc".to_owned())"; crates/mu-tui/tests/app.rs:2220 — "Some(before)" |  | 5 |
| A key of client-quit opens the confirm box | MET | crates/mu-tui/src/update.rs:1336 — "if action == Action::Quit && press.is_some() {"; crates/mu-tui/src/update.rs:1372 — "model.asks_to_leave = true;"; crates/mu-tui/tests/question.rs:210 — "(asks(&mut app), text(&app, "editor")),"; crates/mu-tui/tests/question.rs:261 — "assert!(!ends(&effects) && asks(&mut app), "{context:?}");"; crates/mu-tui/tests/question.rs:273 — "assert_eq!((asks(&mut app), app.modal().is_none()), (false, true));" |  | 5 |
| Only the keys of the confirm context answer the box | MET | crates/mu-tui/src/update.rs:585 — "match keymap.get_exact(key).map(\|bound\| bound.entry.entry().name) {"; crates/mu-tui/src/update.rs:1072 — "if model.asks_to_leave \|\| model.too_small() \|\| model.seen.load.is_some() {"; crates/mu-tui/tests/question.rs:283 — "assert_eq!(key(&mut app, code), [Effect::Quit], "{code:?}");"; crates/mu-tui/tests/question.rs:339 — "assert_eq!(press(&mut app, code, held), [], "{held:?} {code:?}");"; crates/mu-tui/tests/question.rs:360 — "assert_eq!(rows_of(&mut app, BIG), before);"; crates/mu-cli/tests/client.rs:360 — ".all(\|world\| world.state == WorldState::WORLD_STATE_CONNECTED)" |  | 5 |
| A key of client-quit can also confirm | MET | crates/mu-tui/src/update.rs:586 — "Some("modal-run") => return vec![Effect::Quit],"; crates/mu-tui/tests/question.rs:370 — "assert_eq!(app.notices_of(mu_tui::Level::Warning), [""; 0]);"; crates/mu-tui/tests/question.rs:373 — "assert!(ends(&ctrl(&mut app, 'c')));" |  | 5 |
| Only an answer closes the confirm box | MET | crates/mu-tui/src/update.rs:587 — "Some("modal-close") => model.asks_to_leave = false,"; crates/mu-tui/tests/question.rs:403 — "assert_eq!((small[0].as_str(), asks(&mut app)), (SHORT, true));"; crates/mu-tui/tests/question.rs:412 — "assert!(asks(&mut app));"; crates/mu-tui/tests/question.rs:443 — "assert!(ends(&key(&mut app, KeyCode::Char('y'))));"; crates/mu-tui/tests/question.rs:1079 — "prop_assert!(support::sends_of(&effects).is_empty(), "{:?}", act);" |  | 5 |
| The confirm box names the lines that the quit drops | MET | crates/mu-tui/src/question.rs:32 — "count => Some(format!("{count} lines not sent yet are dropped")),"; crates/mu-tui/src/model.rs:628 — "lines: usize::try_from(self.seen.unsent).unwrap_or(usize::MAX),"; crates/mu-tui/tests/question.rs:464 — "assert!(says(&mut app, ONE_LINE));"; crates/mu-tui/tests/question.rs:466 — "assert_eq!(box_of(&mut app), Some(vec![KEYS.to_owned()]));" |  | 5 |
| The confirm box tells that unsaved drafts are lost | MET | crates/mu-tui/src/drafts.rs:300 — "text.len() > DRAFT_MAX \|\| state.draft.known_id().is_some_and(is_unsaved)"; crates/mu-tui/src/drafts.rs:302 — "Owner::Client \| Owner::Worlds(_) => true,"; crates/mu-model/src/state/drafts.rs:79 — "let ids: HashSet<_> = ids.chain(&self.without_file).copied().collect();"; crates/mu-tui/tests/question.rs:507 — "assert!(says(&mut app, LOST));"; crates/mu-tui/tests/question.rs:540 — "assert_eq!(says(&mut app, LOST), is_lost, "{length} bytes");"; crates/mu-tui/tests/question.rs:577 — "assert_eq!(box_of(&mut app), Some(vec![KEYS.to_owned()]));" |  | 5 |
| The confirm box starts a save of the drafts | MET | crates/mu-tui/src/update.rs:1364 — "model.core().flush_drafts();"; crates/mu-tui/tests/question.rs:608 — "assert!(says(&mut app, LOST));"; crates/mu-tui/tests/question.rs:618 — "assert_eq!(rows.only(), Some("hi"));" |  | 5 |
| The confirm box names its keys | MET | crates/mu-tui/src/question.rs:57 — "format!("{} leaves, {stays} stays", leaves.join(" or "))"; crates/mu-tui/src/view.rs:438 — "crate::modal::lay_backdrop(frame.buffer_mut(), model.added(Part::ModalBackdrop));"; crates/mu-tui/tests/question.rs:732 — "assert!(!draw(&mut app, BIG).backend().cursor_visible());"; crates/mu-tui/tests/question.rs:758 — "assert_eq!(box_of(&mut app), Some(vec!["y leaves, n stays".to_owned()]));"; crates/mu-tui/tests/question.rs:798 — "assert_eq!(box_on(&mut app, (40, 8)), Some(rows.to_vec()));" |  | 5 |
| A small screen asks in its first row | MET | crates/mu-tui/src/question.rs:47 — "format!("{losses}leave? {yes} yes, {no} no")"; crates/mu-tui/src/view.rs:206 — "let text = short_question(model).unwrap_or_else(\|\| {"; crates/mu-tui/tests/question.rs:820 — "assert_eq!(rows.remove(0), SHORT);"; crates/mu-tui/tests/question.rs:835 — "assert_eq!(first, format!("2 unsent, unsaved draft; {SHORT}"));" |  | 5 |
| The box of a catch-up asks in its last part | MET | crates/mu-tui/src/view.rs:228 — "let state = short_question(model).or_else(\|\| {"; crates/mu-tui/tests/question.rs:853 — "assert_eq!(shown, [true, true, false]);"; crates/mu-tui/tests/question.rs:862 — "assert!(shows(&mut app, &format!("1 unsent; {SHORT}")));" |  | 5 |
| A whole name shows its argument and description | MET | crates/mu-tui/src/completion.rs:409 — "format!("{}  {}", crate::entry_view::arg_text(id), entry.description),"; crates/mu-tui/src/registry.rs:759 — ""leave the client; it asks first if a key runs it or a text is lost","; crates/mu-tui/src/view.rs:1392 — "let (after_name, hint) = crate::completion::hint(&text, cursor)?;"; crates/mu-tui/src/editor.rs:121 — "let room = usize::from(self.area.right().saturating_sub(x));"; crates/mu-tui/tests/app.rs:6930 — ""/world-switch <world>  switch to a world by its name or its place","; crates/mu-tui/tests/app.rs:6943 — ""/world-connect [world]  connect a world, the current world by default""; crates/mu-tui/tests/app.rs:6953 — ""/client-quit  leave the client; it asks first if a key runs it or a text is lost""; crates/mu-tui/tests/app.rs:6961 — "assert_eq!(editor_row(&mut app), "/world-switch b");"; crates/mu-tui/tests/app.rs:6972 — "assert_eq!(row, "/world-connect [world]  connect a world,");"; crates/mu-tui/tests/app.rs:6980 — "assert_eq!(app.input(), "/client-quit");" |  | 5 |
| The detail area shows the selected entry | MET | crates/mu-tui/src/registry.rs:759 — ""leave the client; it asks first if a key runs it or a text is lost","; crates/mu-tui/src/entry_view.rs:428 — "Span::styled(self.keys_text(id).to_owned(), styles.key),"; crates/mu-tui/src/entry_view.rs:470 — "if keys.is_empty() { "no key" } else { keys }"; crates/mu-tui/src/view.rs:866 — "let rule = crate::entry_view::rule(usize::from(area.width), None, styles);"; crates/mu-tui/tests/app.rs:6412 — "&& detail.starts_with("ctrl+c, ctrl+d · leave the client")"; crates/mu-tui/tests/app.rs:6413 — "&& detail.ends_with("a text is lost")"; crates/mu-tui/tests/app.rs:6424 — "detail_of(&app, &buffer).starts_with("no key · set the layout of this device")," |  | 5 |
| Esc keeps the editor | MET | crates/mu-tui/src/update.rs:1371 — "model.modal = None;"; crates/mu-tui/src/update.rs:1372 — "model.asks_to_leave = true;"; crates/mu-tui/src/update.rs:587 — "Some("modal-close") => model.asks_to_leave = false,"; crates/mu-tui/src/update.rs:1401 — "model.modal = None;"; crates/mu-tui/tests/history_search.rs:1014 — "assert!(asks(&mut app));"; crates/mu-tui/tests/history_search.rs:1016 — "assert!(!asks(&mut app));"; crates/mu-tui/tests/history_search.rs:1017 — "assert_eq!((title(&app), app.input()), (None, "draft".to_owned()));"; crates/mu-tui/tests/history_search.rs:1115 — "assert_eq!(app.input(), "dra-ft");"; crates/mu-tui/tests/history_search.rs:1125 — "assert_eq!(app.input(), "one");"; crates/mu-tui/tests/history_search.rs:1201 — "prop_assert_eq!(&(app.input(), app.walk(ARIA)), &before, "{:?}", act);" |  | 5 |
| A key that is not a next key ends the sequence | PARTIAL | crates/mu-tui/src/update.rs:517 — "Stepped::Waits \| Stepped::Ended => return Vec::new(),"; crates/mu-tui/src/model/keys.rs:121 — "Next::Stop => {"; crates/mu-tui/src/keymap.rs:345 — "(!waiting.is_empty() && exact != Chord::ctrl('c') && exact != Chord::ctrl('d'))"; crates/mu-tui/tests/app.rs:8283 — "assert_eq!((alert, waiting, app.shows_an_alert()), (true, true, false));"; crates/mu-tui/tests/app.rs:8309 — "assert!(app.waiting().is_empty() && !asks(&mut app));"; crates/mu-tui/tests/app.rs:1641 — "assert_eq!((effects, app.waiting().is_empty()), (vec![], true));" | The code does all that the requirement states. The gap is in the tests, for the sentence "That key SHALL do nothing else. This SHALL hold for Esc, for Ctrl+C". The only test of Ctrl+C still passes if Ctrl+G and Ctrl+C open the list of commands through `leader c`. See ver-1. | 5 |
| The default keys of arrange mode | MET | crates/mu-config/src/default-keys.toml:156 — ""ctrl+c" = "client-quit""; crates/mu-tui/src/arrange.rs:1012 — "crate::update::run_entry(self, bound.entry, arg)"; crates/mu-tui/src/update.rs:1372 — "model.asks_to_leave = true;"; crates/mu-tui/src/update.rs:586 — "Some("modal-run") => return vec![Effect::Quit],"; crates/mu-tui/tests/arrange.rs:1035 — "assert!(app.arranges() && asks(&mut app), "Ctrl+{c}");"; crates/mu-tui/tests/arrange.rs:1037 — "assert_eq!(effects, [Effect::Quit], "Ctrl+{c}");"; crates/mu-tui/tests/arrange.rs:1055 — "assert!(app.arranges() && !asks(&mut app));"; crates/mu-tui/tests/arrange.rs:1069 — "assert_eq!(rows(&mut app), before, "{kind:?}");" |  | 5 |
| A catch-up takes only a quit and its answer | MET | crates/mu-tui/src/update.rs:486 — "if model.asks_to_leave {"; crates/mu-tui/src/update.rs:565 — "drop_typed(model, &key, is_bound);"; crates/mu-tui/src/update.rs:588 — "_ => drop_typed(model, key, is_silent),"; crates/mu-tui/src/update.rs:1072 — "if model.asks_to_leave \|\| model.too_small() \|\| model.seen.load.is_some() {"; crates/mu-tui/tests/update.rs:4461 — "assert!(says_dropped(&mut model) && !asks(&mut model));"; crates/mu-tui/tests/update.rs:4414 — "assert_eq!(enter(&mut model), [Effect::Quit]);"; crates/mu-cli/tests/client.rs:338 — "assert_eq!(text, "marker");" |  | 5 |
| No input of a catch-up acts after it | MET | crates/mu-tui/src/model.rs:389 — "self.keys.end_sequence();"; crates/mu-tui/src/config.rs:127 — "self.keys.end_sequence();"; crates/mu-tui/tests/update.rs:4423 — "assert_eq!(model.input(), "hi");"; crates/mu-tui/tests/update.rs:4439 — "assert!(!effects.contains(&Effect::Quit), "{effects:?}");"; crates/mu-tui/tests/question.rs:412 — "assert!(asks(&mut app));"; crates/mu-cli/tests/client.rs:346 — "assert_eq!(text, "marker");" |  | 5 |
| The client restores the terminal | PARTIAL | crates/mu-tui/src/screen.rs:237 — "pub fn leave(out: &mut impl Write, restore: &Restore) -> io::Result<()> {"; crates/mu-tui/src/screen.rs:318 — "let _ = leave(out, &hook_restore);"; crates/mu-cli/tests/client.rs:627 — "assert_eq!(off, [true; 5], "{}", output.escape_ascii());"; crates/mu-cli/tests/client.rs:844 — "assert!(holds(&client.output(), on.as_bytes()));" | The code does all that the requirement states. The gap is in the test of the scenario 'Bracketed paste at the start and at exit', for 'before its first frame'. The test reads the output at the greeting, which comes in a later frame than the first one, so a mode that goes on between the two passes. See ver-1. | 5 |
| The client turns on the kitty keyboard protocol | PARTIAL | crates/mu-tui/src/run.rs:129 — "screen::push_keyboard_flag(terminal.backend_mut(), &restore)?;"; crates/mu-tui/tests/probe.rs:438 — "assert!(keyboard.is_some() && keyboard < da1, "{keyboard:?} {da1:?}");"; crates/mu-cli/tests/client.rs:964 — "assert!(holds(&client.output(), PUSH_FLAG));" | The code does all that the requirement states. The gap is in the test of the scenario 'A terminal with the protocol', for 'before its first frame'. The test checks only that the push is in the output when the greeting shows, which is after the first frame, so a later push passes. See ver-2. | 5 |
| A notice says that a catch-up dropped text | MET | crates/mu-tui/src/model.rs:390 — "if std::mem::take(&mut self.dropped) {"; crates/mu-tui/src/update.rs:595 — "model.dropped \|= model.seen.load.is_some();"; crates/mu-tui/tests/update.rs:4508 — "assert!(says_dropped(&mut model));"; crates/mu-tui/tests/update.rs:4526 — "assert!(says_dropped(&mut model), "a Reset to {last}");"; crates/mu-tui/tests/update.rs:4545 — "assert!(!says_dropped(&mut model));" |  | 5 |
| A catch-up goes on after a lost stream | MET | crates/mu-tui/src/view.rs:228 — "let state = short_question(model).or_else(\|\| {"; crates/mu-tui/tests/app.rs:9060 — "holds(&rows, "2 of 8 events") && !holds(&rows, "disconnected"),"; crates/mu-tui/tests/app.rs:9138 — "holds(&rows, LEAVE) && !holds(&rows, "disconnected"),"; crates/mu-tui/tests/update.rs:4298 — "assert!(stream(&mut model, ClientEvent::Resumed { last_seq: 4 }));" |  | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Quit | [{"file":"crates/mu-cli/tests/client.rs","test":"quit_by_command"},{"file":"crates/mu-tui/tests/question.rs","test":"a_command_with_nothing_to_lose_leaves"}] | covered | pass | 5 |
| Quit from the list of commands | [{"file":"crates/mu-tui/tests/question.rs","test":"a_command_with_nothing_to_lose_leaves"}] | covered | pass | 5 |
| A line waits | [{"file":"crates/mu-cli/tests/client.rs","test":"a_quit_command_while_a_text_waits"},{"file":"crates/mu-tui/tests/question.rs","test":"a_command_asks_while_a_line_waits"}] | covered | pass | 5 |
| A line waits, from the list of commands | [{"file":"crates/mu-tui/tests/question.rs","test":"the_list_of_commands_asks_while_a_line_waits"}] | covered | pass | 5 |
| A draft that is not saved | [{"file":"crates/mu-tui/tests/question.rs","test":"a_command_asks_with_a_failed_save_in_another_editor"}] | covered | pass | 5 |
| A text whose save did not start | [{"file":"crates/mu-tui/tests/question.rs","test":"a_command_asks_with_a_text_that_no_save_took"}] | covered | pass | 5 |
| Only the draft of the command failed | [{"file":"crates/mu-tui/tests/question.rs","test":"a_failed_save_of_the_command_itself_is_no_loss"}] | covered | pass | 5 |
| Only the command in the editor | [{"file":"crates/mu-cli/tests/drafts.rs","test":"a_quit_command_with_no_data_directory"},{"file":"crates/mu-tui/tests/question.rs","test":"a_command_with_no_file_and_no_other_text_leaves"}] | covered | pass | 5 |
| A command with no world in focus | [{"file":"crates/mu-cli/tests/client.rs","test":"a_command_with_no_world_in_focus"}] | covered | pass | 5 |
| A key that confirms | [{"file":"crates/mu-tui/tests/question.rs","test":"a_key_of_a_layer_confirms"}] | covered | pass | 5 |
| Space bound to none | [{"file":"crates/mu-tui/tests/question.rs","test":"space_bound_to_none_does_nothing"}] | covered | pass | 5 |
| The source of a confirm key | [{"file":"crates/mu-cli/tests/config_store.rs","test":"the_source_of_a_confirm_key"}] | covered | pass | 5 |
| Another entry | [{"file":"crates/mu-cli/tests/config_store.rs","test":"another_entry_in_the_confirm_table"},{"file":"crates/mu-config/tests/keys.rs","test":"the_confirm_table_takes_only_its_two_answers"}] | covered | pass | 5 |
| A wheel step | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_wheel_step_in_the_confirm_table"},{"file":"crates/mu-config/tests/keys.rs","test":"a_wheel_step_in_the_confirm_table"}] | covered | pass | 5 |
| No key cancels | [{"file":"crates/mu-tui/tests/question.rs","test":"a_confirm_keymap_with_no_answer_is_refused"}] | covered | pass | 5 |
| No key confirms | [{"file":"crates/mu-tui/tests/question.rs","test":"a_confirm_keymap_with_no_answer_is_refused"}] | covered | pass | 5 |
| One key for each answer is enough | [{"file":"crates/mu-tui/tests/question.rs","test":"one_key_for_each_answer_is_enough"}] | covered | pass | 5 |
| The layer stays good | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_layer_with_no_key_that_cancels_stays_good"}] | covered | pass | 5 |
| An entry of the panes in the modal table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_entry_of_the_panes_in_the_modal_table"},{"file":"crates/mu-config/tests/keys.rs","test":"an_entry_of_the_panes_in_the_modal_table"}] | covered | pass | 5 |
| A modal entry in the keys table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_modal_entry_in_the_keys_table"},{"file":"crates/mu-config/tests/keys.rs","test":"a_modal_entry_in_the_keys_table"}] | covered | pass | 5 |
| An unknown key context | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_unknown_key_context"},{"file":"crates/mu-config/tests/keys.rs","test":"an_unknown_key_context"}] | covered | pass | 5 |
| The palette on a key of a layer | [{"file":"crates/mu-cli/tests/client.rs","test":"the_palette_on_a_key_of_a_layer"}] | covered | pass | 5 |
| An arrange entry in the keys table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_arrange_entry_in_the_keys_table"}] | covered | pass | 5 |
| Too many steps | [{"file":"crates/mu-cli/tests/config_store.rs","test":"too_many_steps"}] | covered | pass | 5 |
| Two names of one sequence | [{"file":"crates/mu-cli/tests/config_store.rs","test":"two_names_of_one_sequence"}] | covered | pass | 5 |
| Four steps are a sequence | [{"file":"crates/mu-cli/tests/config_store.rs","test":"four_steps_are_a_sequence"}] | covered | pass | 5 |
| The leader after the first step | [{"file":"crates/mu-cli/tests/config_store.rs","test":"the_leader_after_the_first_step"}] | covered | pass | 5 |
| Esc as a later step | [{"file":"crates/mu-cli/tests/config_store.rs","test":"esc_as_a_later_step"}] | covered | pass | 5 |
| A wheel step in a sequence | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_wheel_step_in_a_sequence"}] | covered | pass | 5 |
| A sequence that binds the leader | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_sequence_that_binds_the_leader"}] | covered | pass | 5 |
| A sequence in the modal table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_sequence_in_the_modal_table"}] | covered | pass | 5 |
| A bad step | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_bad_step_in_a_sequence"}] | covered | pass | 5 |
| A sequence in the confirm table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_sequence_in_the_confirm_table"},{"file":"crates/mu-config/tests/keys.rs","test":"a_sequence_in_another_table"}] | covered | pass | 5 |
| Typing does nothing | [{"file":"crates/mu-tui/tests/app.rs","test":"typing_does_nothing"}] | covered | pass | 5 |
| A paste does nothing | [{"file":"crates/mu-tui/tests/app.rs","test":"a_paste_does_nothing"}] | covered | pass | 5 |
| Quit works | [{"file":"crates/mu-tui/tests/app.rs","test":"quit_acts_on_a_small_screen"},{"file":"crates/mu-cli/tests/client.rs","test":"quit_works_on_a_small_screen"}] | covered | pass | 5 |
| Esc keeps the client | [{"file":"crates/mu-tui/tests/app.rs","test":"esc_keeps_the_client_on_a_small_screen"}] | covered | pass | 5 |
| A question of the command on a small screen | [{"file":"crates/mu-tui/tests/app.rs","test":"a_question_of_the_command_on_a_small_screen"}] | covered | pass | 5 |
| A key sequence ends | [{"file":"crates/mu-tui/tests/app.rs","test":"a_key_sequence_ends"}] | covered | pass | 5 |
| A screen at the minimum | [{"file":"crates/mu-tui/tests/app.rs","test":"a_screen_at_the_minimum"}] | covered | pass | 5 |
| A screen one column too narrow | [{"file":"crates/mu-tui/tests/app.rs","test":"a_screen_one_column_too_narrow"},{"file":"crates/mu-tui/tests/app.rs","test":"only_the_notice_shows_below_the_minimum"},{"file":"crates/mu-cli/tests/client.rs","test":"a_screen_one_column_too_narrow_hides_the_cursor"}] | covered | pass | 5 |
| A screen one row too short | [{"file":"crates/mu-tui/tests/app.rs","test":"a_screen_one_row_too_short"},{"file":"crates/mu-tui/tests/app.rs","test":"only_the_notice_shows_below_the_minimum"}] | covered | pass | 5 |
| A screen of one cell | [{"file":"crates/mu-tui/tests/app.rs","test":"a_screen_of_one_cell"}] | covered | pass | 5 |
| A quit warning on a small screen | [{"file":"crates/mu-tui/tests/app.rs","test":"a_quit_warning_on_a_small_screen"}] | covered | pass | 5 |
| The line is sent while a quit waits | [{"file":"crates/mu-tui/tests/app.rs","test":"the_line_is_sent_while_a_quit_waits"}] | covered | pass | 5 |
| The screen grows back | [{"file":"crates/mu-tui/tests/app.rs","test":"the_screen_grows_back"}] | covered | pass | 5 |
| A save that fails and then works | [{"file":"crates/mu-model/tests/drafts.rs","test":"the_snapshot_names_a_draft_from_its_failure_until_a_save_works"},{"file":"crates/mu-model/tests/drafts.rs","test":"one_draft_fails_while_another_one_is_saved"}] | covered | pass | 5 |
| One of two drafts fails | [{"file":"crates/mu-model/tests/drafts.rs","test":"one_draft_fails_while_another_one_is_saved"}] | covered | pass | 5 |
| A save that runs | [{"file":"crates/mu-model/tests/drafts.rs","test":"the_snapshot_names_a_draft_from_its_failure_until_a_save_works"}] | covered | pass | 5 |
| A client with no file | [{"file":"crates/mu-model/tests/drafts.rs","test":"a_core_with_no_file"}] | covered | pass | 5 |
| A file that does not open | [{"file":"crates/mu-model/tests/drafts.rs","test":"a_save_after_the_file_did_not_open_fails_at_once"},{"file":"crates/mu-model/tests/drafts.rs","test":"a_client_whose_file_does_not_open_names_only_a_text_that_is_left"}] | covered | pass | 5 |
| Ctrl+C still quits | [{"file":"crates/mu-tui/tests/app.rs","test":"ctrl_c_and_ctrl_d_quit_from_a_modal"},{"file":"crates/mu-tui/tests/question.rs","test":"the_question_takes_the_place_of_the_help"}] | covered | pass | 5 |
| Ctrl+D quits from a modal | [{"file":"crates/mu-tui/tests/app.rs","test":"ctrl_c_and_ctrl_d_quit_from_a_modal"}] | covered | pass | 5 |
| Ctrl+C with a text that waits closes the modal | [{"file":"crates/mu-tui/tests/app.rs","test":"ctrl_c_with_a_text_that_waits_closes_the_modal"}] | covered | pass | 5 |
| A modal entry is no command | [{"file":"crates/mu-tui/tests/update.rs","test":"a_modal_entry_is_no_command"}] | covered | pass | 5 |
| Tab moves the selection of the menu | [{"file":"crates/mu-tui/tests/app.rs","test":"tab_moves_the_selection_of_the_menu"}] | covered | pass | 5 |
| Ctrl+Space closes the menu | [{"file":"crates/mu-tui/tests/app.rs","test":"ctrl_space_closes_the_menu"}] | covered | pass | 5 |
| Ctrl+D quits from the menu | [{"file":"crates/mu-tui/tests/app.rs","test":"ctrl_d_quits_from_the_menu"}] | covered | pass | 5 |
| Tab in the help does nothing | [{"file":"crates/mu-tui/tests/app.rs","test":"tab_in_the_help_does_nothing"}] | covered | pass | 5 |
| Ctrl+C and Ctrl+D | [{"file":"crates/mu-tui/tests/question.rs","test":"ctrl_c_and_ctrl_d_ask"}] | covered | pass | 5 |
| A held key | [{"file":"crates/mu-tui/tests/question.rs","test":"a_held_key_never_leaves"},{"file":"crates/mu-cli/tests/client.rs","test":"a_held_ctrl_d_keeps_the_client"}] | covered | pass | 5 |
| A key sequence | [{"file":"crates/mu-tui/tests/question.rs","test":"a_key_sequence_asks"}] | covered | pass | 5 |
| A wheel step | [{"file":"crates/mu-tui/tests/question.rs","test":"a_wheel_step_asks"}] | covered | pass | 5 |
| An open help | [{"file":"crates/mu-tui/tests/question.rs","test":"the_question_takes_the_place_of_the_help"}] | covered | pass | 5 |
| Enter leaves | [{"file":"crates/mu-cli/tests/client.rs","test":"ctrl_c_quits_client_only"},{"file":"crates/mu-cli/tests/client.rs","test":"modes_at_exit"},{"file":"crates/mu-tui/tests/question.rs","test":"enter_and_space_leave"}] | covered | pass | 5 |
| Space leaves | [{"file":"crates/mu-tui/tests/question.rs","test":"enter_and_space_leave"}] | covered | pass | 5 |
| Esc stays | [{"file":"crates/mu-tui/tests/question.rs","test":"esc_stays"}] | covered | pass | 5 |
| Another key does nothing | [{"file":"crates/mu-tui/tests/question.rs","test":"another_key_does_nothing"},{"file":"crates/mu-tui/tests/question.rs","test":"no_other_input_answers_the_question"}] | covered | pass | 5 |
| A key with a modifier does nothing | [{"file":"crates/mu-tui/tests/question.rs","test":"a_key_with_a_modifier_does_nothing"}] | covered | pass | 5 |
| A paste and the mouse do nothing | [{"file":"crates/mu-tui/tests/question.rs","test":"a_paste_and_the_mouse_do_nothing"}] | covered | pass | 5 |
| Ctrl+C confirms | [{"file":"crates/mu-tui/tests/question.rs","test":"ctrl_c_can_confirm"}] | covered | pass | 5 |
| A new size | [{"file":"crates/mu-tui/tests/question.rs","test":"a_new_size_keeps_the_question"}] | covered | pass | 5 |
| The end of a catch-up | [{"file":"crates/mu-tui/tests/question.rs","test":"the_end_of_a_catch_up_keeps_the_question"}] | covered | pass | 5 |
| The start of a catch-up | [{"file":"crates/mu-tui/tests/question.rs","test":"the_start_of_a_catch_up_keeps_the_question"}] | covered | pass | 5 |
| The server is lost | [{"file":"crates/mu-tui/tests/question.rs","test":"a_lost_server_keeps_the_question"}] | covered | pass | 5 |
| A new configuration | [{"file":"crates/mu-tui/tests/question.rs","test":"a_new_configuration_keeps_the_question_and_gives_it_new_keys"}] | covered | pass | 5 |
| Two lines wait | [{"file":"crates/mu-tui/tests/question.rs","test":"the_box_counts_the_lines_that_wait"},{"file":"crates/mu-tui/tests/question.rs","test":"the_box_counts_the_lines_of_each_world"}] | covered | pass | 5 |
| The count follows | [{"file":"crates/mu-tui/tests/question.rs","test":"the_box_counts_the_lines_that_wait"}] | covered | pass | 5 |
| Nothing to lose | [{"file":"crates/mu-tui/tests/question.rs","test":"a_box_with_nothing_to_lose_has_only_its_keys"}] | covered | pass | 5 |
| A file that takes no write | [{"file":"crates/mu-tui/tests/question.rs","test":"a_failed_save_is_a_loss"}] | covered | pass | 5 |
| A client with no file | [{"file":"crates/mu-tui/tests/question.rs","test":"a_client_with_no_file_loses_its_text"},{"file":"crates/mu-cli/tests/drafts.rs","test":"a_quit_with_no_data_directory"}] | covered | pass | 5 |
| A text over the limit | [{"file":"crates/mu-tui/tests/question.rs","test":"a_text_over_the_limit_is_a_loss_and_one_at_the_limit_is_none"}] | covered | pass | 5 |
| A text at the limit | [{"file":"crates/mu-tui/tests/question.rs","test":"a_text_over_the_limit_is_a_loss_and_one_at_the_limit_is_none"}] | covered | pass | 5 |
| A text of no world | [{"file":"crates/mu-tui/tests/question.rs","test":"a_text_of_no_world_is_a_loss"}] | covered | pass | 5 |
| The draft of another editor | [{"file":"crates/mu-tui/tests/question.rs","test":"a_failed_save_of_an_editor_that_is_empty_now_is_no_loss"}] | covered | pass | 5 |
| An empty editor | [{"file":"crates/mu-tui/tests/question.rs","test":"an_empty_editor_is_no_loss"}] | covered | pass | 5 |
| A save that runs | [{"file":"crates/mu-tui/tests/question.rs","test":"a_save_that_runs_is_no_loss"}] | covered | pass | 5 |
| A first save that fails | [{"file":"crates/mu-tui/tests/question.rs","test":"the_question_starts_a_save_and_names_its_failure"}] | covered | pass | 5 |
| A file that takes writes again | [{"file":"crates/mu-tui/tests/question.rs","test":"the_question_runs_a_failed_save_again"}] | covered | pass | 5 |
| The default keys | [{"file":"crates/mu-tui/tests/question.rs","test":"the_box_hides_the_cursor"},{"file":"crates/mu-tui/tests/question.rs","test":"a_box_with_nothing_to_lose_has_only_its_keys"}] | covered | pass | 5 |
| Other keys | [{"file":"crates/mu-tui/tests/question.rs","test":"the_box_names_the_keys_of_a_layer"}] | covered | pass | 5 |
| The smallest screen | [{"file":"crates/mu-tui/tests/question.rs","test":"each_row_is_whole_on_the_smallest_screen"},{"file":"crates/mu-tui/tests/question.rs","test":"the_look_of_the_box"}] | covered | pass | 5 |
| Nothing to lose | [{"file":"crates/mu-tui/tests/question.rs","test":"a_small_screen_asks_in_its_first_row"}] | covered | pass | 5 |
| Lines wait | [{"file":"crates/mu-tui/tests/question.rs","test":"a_small_screen_names_the_losses"}] | covered | pass | 5 |
| Lines and a draft | [{"file":"crates/mu-tui/tests/question.rs","test":"a_small_screen_names_the_losses"}] | covered | pass | 5 |
| The question in the box | [{"file":"crates/mu-tui/tests/question.rs","test":"the_box_of_a_catch_up_asks"}] | covered | pass | 5 |
| A line waits | [{"file":"crates/mu-tui/tests/question.rs","test":"the_box_of_a_catch_up_counts_the_lines_that_wait"}] | covered | pass | 5 |
| A required argument | [{"file":"crates/mu-tui/tests/app.rs","test":"the_hint_of_a_required_argument"}] | covered | pass | 5 |
| An optional argument with no space yet | [{"file":"crates/mu-tui/tests/app.rs","test":"the_hint_of_an_optional_argument"}] | covered | pass | 5 |
| No argument | [{"file":"crates/mu-tui/tests/app.rs","test":"the_hint_of_an_entry_with_no_argument"}] | covered | pass | 5 |
| A typed argument hides the hint | [{"file":"crates/mu-tui/tests/app.rs","test":"a_typed_argument_hides_the_hint"}] | covered | pass | 5 |
| The hint stops at the edge | [{"file":"crates/mu-tui/tests/app.rs","test":"the_hint_stops_at_the_edge"}] | covered | pass | 5 |
| A hint is not part of the text | [{"file":"crates/mu-tui/tests/app.rs","test":"a_hint_is_not_part_of_the_text"},{"file":"crates/mu-tui/tests/app.rs","test":"the_hint_of_an_entry_with_no_argument"}] | covered | pass | 5 |
| The detail of the selected entry | [{"file":"crates/mu-tui/tests/app.rs","test":"the_detail_of_the_selected_entry"}] | covered | pass | 5 |
| An entry with no key | [{"file":"crates/mu-tui/tests/app.rs","test":"an_entry_with_no_key"}] | covered | pass | 5 |
| Esc keeps the text and the cursor | [{"file":"crates/mu-tui/tests/history_search.rs","test":"esc_keeps_the_text_and_the_cursor"}] | covered | pass | 5 |
| Ctrl+C closes the search | [{"file":"crates/mu-tui/tests/history_search.rs","test":"ctrl_c_closes_the_search"}] | covered | pass | 5 |
| Esc during a walk | [{"file":"crates/mu-tui/tests/history_search.rs","test":"esc_during_a_walk"}] | covered | pass | 5 |
| Esc ends the sequence and keeps the alert | [{"file":"crates/mu-tui/tests/app.rs","test":"esc_ends_the_sequence_and_keeps_the_alert"}] | covered | pass | 5 |
| A wrong key does nothing | [{"file":"crates/mu-tui/tests/app.rs","test":"a_wrong_key_does_nothing"}] | covered | pass | 5 |
| Ctrl+C ends the sequence and does not quit | [{"file":"crates/mu-tui/tests/app.rs","test":"ctrl_c_ends_the_sequence"}] | covered | pass | 5 |
| Ctrl+D ends the sequence and does not disconnect | [{"file":"crates/mu-tui/tests/app.rs","test":"ctrl_d_ends_the_sequence"}] | covered | pass | 5 |
| Ctrl+C quits in arrange mode | [{"file":"crates/mu-tui/tests/arrange.rs","test":"ctrl_c_and_ctrl_d_quit_in_arrange_mode"}] | covered | pass | 5 |
| Ctrl+D quits in arrange mode | [{"file":"crates/mu-tui/tests/arrange.rs","test":"ctrl_c_and_ctrl_d_quit_in_arrange_mode"}] | covered | pass | 5 |
| Another key cancels a quit in arrange mode | [{"file":"crates/mu-tui/tests/arrange.rs","test":"only_an_answer_ends_the_question_in_arrange_mode"}] | covered | pass | 5 |
| The wheel does nothing in arrange mode | [{"file":"crates/mu-tui/tests/arrange.rs","test":"the_wheel_does_nothing_in_arrange_mode"}] | covered | pass | 5 |
| The key j places below | [{"file":"crates/mu-tui/tests/arrange.rs","test":"the_key_j_places_below"}] | covered | pass | 5 |
| An arrow key still moves | [{"file":"crates/mu-tui/tests/arrange.rs","test":"an_arrow_key_still_moves"}] | covered | pass | 5 |
| The letter w | [{"file":"crates/mu-tui/tests/arrange.rs","test":"a_built_in_name"}] | covered | pass | 5 |
| Quit during a catch-up | [{"file":"crates/mu-cli/tests/client.rs","test":"quit_during_a_catch_up"},{"file":"crates/mu-tui/tests/question.rs","test":"the_box_of_a_catch_up_asks"}] | covered | pass | 5 |
| Keys, a paste and the mouse do nothing | [{"file":"crates/mu-cli/tests/client.rs","test":"input_during_a_catch_up_is_lost"},{"file":"crates/mu-tui/tests/update.rs","test":"no_input_acts_during_a_catch_up"}] | covered | pass | 5 |
| A key sequence of quit | [{"file":"crates/mu-tui/tests/update.rs","test":"a_key_sequence_quits_during_a_catch_up"}] | covered | pass | 5 |
| Esc keeps the client | [{"file":"crates/mu-tui/tests/update.rs","test":"esc_keeps_the_client_during_a_catch_up"}] | covered | pass | 5 |
| A letter while the quit waits | [{"file":"crates/mu-tui/tests/update.rs","test":"a_letter_while_the_quit_of_a_catch_up_waits"}] | covered | pass | 5 |
| Keys act after the live point | [{"file":"crates/mu-tui/tests/update.rs","test":"keys_act_after_the_live_point"}] | covered | pass | 5 |
| A key sequence does not cross the live point | [{"file":"crates/mu-tui/tests/update.rs","test":"a_key_sequence_does_not_cross_the_live_point"}] | covered | pass | 5 |
| A quit crosses the live point | [{"file":"crates/mu-tui/tests/update.rs","test":"a_quit_crosses_the_live_point"},{"file":"crates/mu-tui/tests/question.rs","test":"the_end_of_a_catch_up_keeps_the_question"}] | covered | pass | 5 |
| More mouse reports than the terminal holds | [{"file":"crates/mu-cli/tests/client.rs","test":"a_thousand_mouse_reports_during_a_catch_up"},{"file":"crates/mu-tui/tests/question.rs","test":"the_box_of_a_catch_up_asks"}] | covered | pass | 5 |
| The modes at exit | [{"file":"crates/mu-cli/tests/client.rs","test":"modes_at_exit"}] | covered | pass | 5 |
| Mode 2027 was already on | [{"file":"crates/mu-cli/tests/client.rs","test":"mode_2027_already_on"}] | covered | pass | 5 |
| Bracketed paste at the start and at exit | [{"file":"crates/mu-cli/tests/client.rs","test":"bracketed_paste_at_the_start_and_at_exit"},{"file":"crates/mu-tui/tests/screen.rs","test":"enter_turns_on_bracketed_paste"},{"file":"crates/mu-tui/tests/screen.rs","test":"leave_turns_off_bracketed_paste"}] | partial | pass | 5 |
| Mode 2026 at exit | [{"file":"crates/mu-cli/tests/client.rs","test":"mode_2026_at_exit"}] | covered | pass | 5 |
| A panic in the middle of a frame | [{"file":"crates/mu-tui/tests/screen.rs","test":"leave_turns_off_mode_2026_first"}] | covered | pass | 5 |
| A terminal with the protocol | [{"file":"crates/mu-cli/tests/client.rs","test":"terminal_with_kitty_keyboard"},{"file":"crates/mu-tui/tests/screen.rs","test":"leave_pops_the_keyboard_flag_only_after_a_push"}] | partial | pass | 5 |
| A terminal without the protocol | [{"file":"crates/mu-cli/tests/client.rs","test":"terminal_without_kitty_keyboard"},{"file":"crates/mu-tui/tests/probe.rs","test":"no_keyboard_answer_means_no_protocol"}] | covered | pass | 5 |
| Shift+Enter with the protocol | [{"file":"crates/mu-cli/tests/client.rs","test":"shift_enter_with_kitty_keyboard"}] | covered | pass | 5 |
| A late answer of the kitty keyboard query | [{"file":"crates/mu-cli/tests/client.rs","test":"late_kitty_keyboard_answer"}] | covered | pass | 5 |
| A line typed across the live point | [{"file":"crates/mu-tui/tests/update.rs","test":"a_line_typed_across_the_live_point"}] | covered | pass | 5 |
| A dropped paste | [{"file":"crates/mu-tui/tests/update.rs","test":"a_dropped_paste_says_so"}] | covered | pass | 5 |
| A second Reset | [{"file":"crates/mu-tui/tests/update.rs","test":"a_second_reset_keeps_the_dropped_text"}] | covered | pass | 5 |
| A Reset to an empty journal | [{"file":"crates/mu-tui/tests/update.rs","test":"a_second_reset_keeps_the_dropped_text"}] | covered | pass | 5 |
| Keys that type no text | [{"file":"crates/mu-tui/tests/update.rs","test":"keys_that_type_no_text_drop_none"}] | covered | pass | 5 |
| The stream ends in the middle | [{"file":"crates/mu-tui/tests/app.rs","test":"the_box_shows_disconnected"},{"file":"crates/mu-tui/tests/update.rs","test":"a_resume_moves_the_end_of_the_catch_up"}] | covered | pass | 5 |
| The resume has nothing to read | [{"file":"crates/mu-tui/tests/update.rs","test":"a_resume_with_nothing_to_read_ends_the_catch_up"}] | covered | pass | 5 |
| The journal dropped events before the resume | [{"file":"crates/mu-tui/tests/app.rs","test":"the_box_counts_the_numbers_of_dropped_events"},{"file":"crates/mu-tui/tests/update.rs","test":"a_resume_after_dropped_events"}] | covered | pass | 5 |
| A quit while the stream is lost | [{"file":"crates/mu-tui/tests/app.rs","test":"the_question_shows_in_place_of_disconnected"}] | covered | pass | 5 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-config --locked` (round 5)
- exit 0: `cargo nextest run -p mu-server -p mu-model -p mu-cli --test store --test config_store --locked` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --test changes --locked` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --test arrange --test keymap --locked` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --test drafts --test draft_list --locked` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --test app --locked` (round 5)
- exit 0: `cargo nextest run -p mu-tui --locked` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --test drafts --test presence --locked` (round 5)
- exit 0: `mise run docs:check` (round 5)
- exit 0: `mise run lint:changes` (round 5)
- exit 0: `mise run check` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_command_with_no_world_in_focus)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_held_ctrl_d_keeps_the_client)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_quit_command_while_a_text_waits)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_screen_one_column_too_narrow_hides_the_cursor)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_thousand_mouse_reports_during_a_catch_up)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=bracketed_paste_at_the_start_and_at_exit)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=ctrl_c_quits_client_only)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=input_during_a_catch_up_is_lost)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=late_kitty_keyboard_answer)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=mode_2026_at_exit)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=mode_2027_already_on)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=modes_at_exit)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=quit_by_command)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=quit_during_a_catch_up)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=quit_works_on_a_small_screen)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=shift_enter_with_kitty_keyboard)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=terminal_with_kitty_keyboard)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=terminal_without_kitty_keyboard)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_palette_on_a_key_of_a_layer)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_bad_step_in_a_sequence)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_layer_with_no_key_that_cancels_stays_good)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_modal_entry_in_the_keys_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_sequence_in_the_confirm_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_sequence_in_the_modal_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_sequence_that_binds_the_leader)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_wheel_step_in_a_sequence)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_wheel_step_in_the_confirm_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_arrange_entry_in_the_keys_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_entry_of_the_panes_in_the_modal_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_key_context)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=another_entry_in_the_confirm_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=esc_as_a_later_step)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=four_steps_are_a_sequence)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_leader_after_the_first_step)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_source_of_a_confirm_key)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=too_many_steps)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=two_names_of_one_sequence)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_quit_command_with_no_data_directory)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_quit_with_no_data_directory)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test keys --locked -E 'test(=a_modal_entry_in_the_keys_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test keys --locked -E 'test(=a_sequence_in_another_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test keys --locked -E 'test(=a_wheel_step_in_the_confirm_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test keys --locked -E 'test(=an_entry_of_the_panes_in_the_modal_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test keys --locked -E 'test(=an_unknown_key_context)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test keys --locked -E 'test(=the_confirm_table_takes_only_its_two_answers)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_client_whose_file_does_not_open_names_only_a_text_that_is_left)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_core_with_no_file)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=a_save_after_the_file_did_not_open_fails_at_once)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=one_draft_fails_while_another_one_is_saved)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drafts --locked -E 'test(=the_snapshot_names_a_draft_from_its_failure_until_a_save_works)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hint_is_not_part_of_the_text)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_key_sequence_ends)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_paste_does_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_question_of_the_command_on_a_small_screen)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_quit_warning_on_a_small_screen)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_at_the_minimum)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_of_one_cell)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_one_column_too_narrow)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_one_row_too_short)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_typed_argument_hides_the_hint)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_wrong_key_does_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_entry_with_no_key)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_c_and_ctrl_d_quit_from_a_modal)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_c_ends_the_sequence)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_c_with_a_text_that_waits_closes_the_modal)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_d_ends_the_sequence)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_d_quits_from_the_menu)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_space_closes_the_menu)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=esc_ends_the_sequence_and_keeps_the_alert)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=esc_keeps_the_client_on_a_small_screen)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=only_the_notice_shows_below_the_minimum)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=quit_acts_on_a_small_screen)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_in_the_help_does_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_moves_the_selection_of_the_menu)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_box_counts_the_numbers_of_dropped_events)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_box_shows_disconnected)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_detail_of_the_selected_entry)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_of_a_required_argument)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_of_an_entry_with_no_argument)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_of_an_optional_argument)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_stops_at_the_edge)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_line_is_sent_while_a_quit_waits)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_question_shows_in_place_of_disconnected)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_screen_grows_back)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=typing_does_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_built_in_name)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_arrow_key_still_moves)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=ctrl_c_and_ctrl_d_quit_in_arrange_mode)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=only_an_answer_ends_the_question_in_arrange_mode)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_key_j_places_below)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_wheel_does_nothing_in_arrange_mode)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=ctrl_c_closes_the_search)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=esc_during_a_walk)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=esc_keeps_the_text_and_the_cursor)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test probe --locked -E 'test(=no_keyboard_answer_means_no_protocol)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_box_with_nothing_to_lose_has_only_its_keys)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_client_with_no_file_loses_its_text)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_command_asks_while_a_line_waits)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_command_asks_with_a_failed_save_in_another_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_command_asks_with_a_text_that_no_save_took)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_command_with_no_file_and_no_other_text_leaves)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_command_with_nothing_to_lose_leaves)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_confirm_keymap_with_no_answer_is_refused)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_failed_save_is_a_loss)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_failed_save_of_an_editor_that_is_empty_now_is_no_loss)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_failed_save_of_the_command_itself_is_no_loss)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_held_key_never_leaves)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_key_of_a_layer_confirms)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_key_sequence_asks)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_key_with_a_modifier_does_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_lost_server_keeps_the_question)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_new_configuration_keeps_the_question_and_gives_it_new_keys)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_new_size_keeps_the_question)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_paste_and_the_mouse_do_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_save_that_runs_is_no_loss)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_small_screen_asks_in_its_first_row)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_small_screen_names_the_losses)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_text_of_no_world_is_a_loss)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_text_over_the_limit_is_a_loss_and_one_at_the_limit_is_none)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=a_wheel_step_asks)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=an_empty_editor_is_no_loss)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=another_key_does_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=ctrl_c_and_ctrl_d_ask)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=ctrl_c_can_confirm)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=each_row_is_whole_on_the_smallest_screen)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=enter_and_space_leave)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=esc_stays)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=no_other_input_answers_the_question)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=one_key_for_each_answer_is_enough)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=space_bound_to_none_does_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=the_box_counts_the_lines_of_each_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=the_box_counts_the_lines_that_wait)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=the_box_hides_the_cursor)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=the_box_names_the_keys_of_a_layer)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=the_box_of_a_catch_up_asks)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=the_box_of_a_catch_up_counts_the_lines_that_wait)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=the_end_of_a_catch_up_keeps_the_question)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=the_list_of_commands_asks_while_a_line_waits)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=the_look_of_the_box)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=the_question_runs_a_failed_save_again)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=the_question_starts_a_save_and_names_its_failure)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=the_question_takes_the_place_of_the_help)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test question --locked -E 'test(=the_start_of_a_catch_up_keeps_the_question)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test screen --locked -E 'test(=enter_turns_on_bracketed_paste)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test screen --locked -E 'test(=leave_pops_the_keyboard_flag_only_after_a_push)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test screen --locked -E 'test(=leave_turns_off_bracketed_paste)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test screen --locked -E 'test(=leave_turns_off_mode_2026_first)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_dropped_paste_says_so)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_key_sequence_does_not_cross_the_live_point)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_key_sequence_quits_during_a_catch_up)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_letter_while_the_quit_of_a_catch_up_waits)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_line_typed_across_the_live_point)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_modal_entry_is_no_command)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_quit_crosses_the_live_point)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_resume_after_dropped_events)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_resume_moves_the_end_of_the_catch_up)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_resume_with_nothing_to_read_ends_the_catch_up)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_second_reset_keeps_the_dropped_text)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=esc_keeps_the_client_during_a_catch_up)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=keys_act_after_the_live_point)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=keys_that_type_no_text_drop_none)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=no_input_acts_during_a_catch_up)'` (round 5)

## Dropped

None.

## Lens notes

- verify: The three read checks of task 5.2 hold: guides/client.md (Leave the client, The keys of the confirm box), guides/commands.md line 238 and the entry confirm box of glossary.md.
- verify: The glossary entry confirm box says that the box is not a modal, and the requirement 'The confirm box names its keys' calls it a modal. The entry means the key table, so the read check still holds.
- verify: This batch read the tests that cover its requirement and the whole of crates/mu-tui/tests/question.rs. It did not read each other changed test, which belongs to the requirements of the batches 2 to 12.
- verify: The read checks of tasks.md belong to batch 1, so this batch judged none of them.
- verify: The tests of the refused confirm keymap read the kept warning notices of the core and not the drawn row. The same call Core::say with keep draws the line, so a lost warning still fails the test.
- verify: This batch checked decisions D3, D5, D6 and D7 only in the code that its two requirements use. The read checks of tasks.md belong to batch 1.
- verify: The wait of quit_works_on_a_small_screen holds: the notice on the screen comes from a frame that already set the small size in the model, and the question shows before Enter is sent.
- verify: The defect of R-16 and R-18 is gone: a_core_with_no_file clears a draft in a client with no file, where no count changes, so only the compare of unsaved_drafts names the part of the drafts.
- verify: unlisted-edge: a save that starts before the core knows that the file did not open is not named between the answer NotOpen and the end of that save. The answer of the save follows directly in the same queue and names it. The terminal client does not reach this before a question, because save_drafts takes only an editor whose first answer came.
- verify: The test ctrl_d_quits_from_the_menu proves its scenario, but not the row "ctrl+d" of [keys.completion] by itself. With no such row, on_menu_key closes the menu and gives the key to the panes, which also bind Ctrl+D to client-quit. The change does not touch that row, and the scenario holds either way, so this is no finding.
- verify: This batch read only the code and the tests of its two requirements. It judged the shared code of the question (ask_to_leave, quit_key, answer_question, draw_question) as far as these scenarios use it. The other batches grade the rest.
- verify: The old helper a_text_waits in crates/mu-cli/tests/client.rs:1269 waits for a top row that contains 'alpha/aria', which can hold before the text waits. No order of events makes a_quit_command_while_a_text_waits fail with correct code: the relay stalls before the text goes, and the client reads the text and the command in order.
- verify: The scenarios that ask for an exit with status 0 rest on Effect::Quit in crates/mu-tui/tests/question.rs, and on the exit status that PtyClient::quit asserts on the built binary.
- verify: The requirement says that the hint starts one column after the name. For an entry with no argument the scenario No argument shows two spaces, and the code gives two. The standing spec has the same sentence and the same two spaces, so this change did not add the difference, and the code follows the scenario.
- verify: The test the_hint_stops_at_the_edge uses an editor as wide as the screen, so the edge of the screen buffer also stops the hint there. The scenario asks for exactly this screen. By a read, draw_ghost in crates/mu-tui/src/editor.rs cuts at the right edge of the area of the editor.
- verify: The hint of /client-quit with the new description is exactly 80 columns wide, so a narrower editor cuts its end, as the requirement says.
- verify: The mutation in ver-1 comes from a read of the code. No test ran for it.
- verify: The check in crates/mu-tui/src/keymap.rs is older than this change. The change rewrote the assertions of the test that covers it.
- verify: This batch read decision D4 in the code, and the parts of D3 and D5 that a key sequence reaches. The other decisions belong to the other batches.
- verify: The tests of this requirement check the effect that ends the client, not the exit status of a process. The run loop returns on that effect at crates/mu-tui/src/run.rs:367.
- verify: ver-1 and ver-2 are gaps of the tests only. The code writes both sequences before the event loop draws its first frame, in run.rs lines 115 to 133.
- verify: The helper of ver-1 also serves the test of mode 1004, so one fix covers both modes.
- verify: unlisted-edge: a layer binds a letter to `none` in `[keys]`, and the user presses that letter while a quit waits during a catch-up. The confirm keymap does not silence it, so it counts as dropped text, although it types nothing in the panes.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"a key of `client-quit` opens a confirm box, and no press of that key ends the client."] | resolved | resolved in round 3 from fixed 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | pap-1: Four scenarios of the standing requirement 'The client restores the terminal' end the client with two presses of Ctrl+C. After the change that leaves the client open, and the delta of terminal-client does not modify them.; pap-2: Two scenarios of the standing requirement 'The client turns on the kitty keyboard protocol' end the client with two presses of Ctrl+C. After the change the client stays open, and the delta of terminal-client does not modify them. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-quit/spec.md","Requirement: Only the keys of the confirm context answer the box"],"a key that the confirm context binds to `modal-run` SHALL end the client"] | resolved | resolved in round 3 from fixed 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | The standing scenario 'Keys that type no text' presses Ctrl+C and then Enter during a catch-up and expects the client to reach the live point. After the change that Enter ends the client, and the delta does not modify the scenario. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-config/spec.md","Scenario: Space bound to none"],"**THEN** the client still runs, and the box with the title `leave the client?` shows `enter leaves, esc stays`"] | resolved | resolved in round 3 from fixed 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | No task names a test for the scenarios "Space bound to none" and "A key that confirms" of the new table. Task 1.1 tests only mu-config, task 1.2 lists five other scenarios, and task 5.1 builds the docs. |
| R-4 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",[".openspec.yaml","goal"],"quit never loses the text of an editor without a clear warning."] | resolved | resolved in round 3 from fixed 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | D6 counts only the text of an editor of a world. Text typed with no current world has no draft, so a quit loses it and the box names no loss. The goal asks for a clear warning, and no artifact records this exception. |
| R-5 | 1 | 3 | should-fix | in-change | unmet-requirement | ["path","openspec/specs/terminal-client/spec.md",363] | resolved | resolved in round 3 from fixed 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | Six scenarios of two requirements that the change does not modify still end the client with Ctrl+C two times. After the change those two presses leave the box open, so no exit sequence is written. |
| R-6 | 1 | 3 | should-fix | in-change | unmet-requirement | ["path","openspec/specs/terminal-client/spec.md",1223] | resolved | resolved in round 3 from fixed 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | The scenario "Keys that type no text" of an unmodified requirement presses Ctrl+C and then Enter during a catch-up and expects the client to reach the end of the catch-up. After the change that Enter ends the client. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I2: No press of a key of `client-quit` ends the client."] | resolved | resolved in round 3 from fixed 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | Nothing enforces I2 for a key that both tables bind. With "ctrl+c" = "modal-run" in [keys.confirm], or "enter" = "client-quit" in [keys], the second press or the repeat of the held key ends the client. |
| R-8 | 1 | 3 | should-fix | deviates-design | unmet-requirement | ["artifact",["specs/client-commands/spec.md","Requirement: The command client-quit leaves if nothing is lost"],"A line that the user types for the command itself SHALL NOT count as such a text."] | resolved | resolved in round 3 from fixed 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  | scope? in-change 0.80 | D6 joins one global "a write failed" flag with "any editor holds a text", so /client-quit opens the box when every remaining draft is saved. Example: `notes` holds a saved `hi`, the file then takes no write, and the pause saves the typed `/client-quit`, which fails. |
| R-9 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: One function opens the question"],"`quit_command` starts the saves too. Then it ends the client if nothing is lost"] | resolved | resolved in round 3 from fixed 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | No test covers /client-quit for a text whose save never started, in a client with no file. The decision reads the last snapshot, and D4 names no new snapshot after `save_drafts`, so the client can end with no question. The scenario with /client-quit and no file has only empty editors. |
| R-10 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/client-quit/spec.md","Requirement: The confirm box tells that unsaved drafts are lost"],"and for a text over 1,048,576 bytes"] | resolved | resolved in round 3 from fixed 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | Only the value one past the limit is tested for the row of a text that is too large. A text of exactly 1,048,576 bytes, which is saved, has no test in the client, so a `>=` in `too_large_draft` would pass every planned test. |
| R-11 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D6: What the quit loses"],"It is true while the core holds the reason of a failed write, or while a client with no file holds a text."] | resolved | resolved in round 3 from fixed 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | D6 states drafts_unsaved as its own rule, a failed write or a text with no file. Drafts::unsaved already holds both terms, and the design does not make the two share them. |
| R-12 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D5: The question takes each input first"],"A key that runs nothing, that no binding silences and that would type a character counts as dropped text"] | resolved | resolved in round 3 from fixed 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | D5 writes the test for dropped typed text a third time. The small screen and the load key path of update.rs each hold it already, and both stay. |
| R-13 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D7: How the question shows"],"The names of the keys come from `keys_of` in the order of the keymap, through `Chord::name`."] | resolved | resolved in round 3 from fixed 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | D7 builds the key names of the box from keys_of and Chord::name, and names no use of first_key, which already gives the first key name of an entry. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"Each one changes to the box or goes. The tasks name the files."] | resolved | resolved in round 3 from fixed 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | The risk on the tests of the two presses says that the tasks name the files, but no task names crates/mu-cli/tests/presence.rs, whose client then never exits. Only the full check of task 6.1 finds it. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/client-commands/spec.md","Scenario: A line waits"],"after the second Enter the client exits with status 0"] | resolved | resolved in round 3 from fixed 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | A held Enter on /client-quit can answer the box that it opens. The terminal repeats the key as further presses, so the repeat confirms and the lines that wait are lost before a person reads the box. |
| R-16 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-model/tests/drafts.rs",355] | resolved | resolved in round 4 from fixed 863662171fe2f6cd2defaa77ab4cc47353ccb230 | 3 |  | severity? should-fix 0.61 | The test of the change that names the drafts still passes without the new compare of `unsaved_drafts` in `differs`. Each answer that it feeds also lowers `drafts_waiting`, and the older compare of that count then names the drafts. The second assertion is weaker still: `flush_drafts` queues a change of its own that the test does not take before the answer, so that change alone satisfies it. The new compare alone decides in a client with no file, where no count changes, and no test checks a change there. |
| R-17 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/history_search.rs",1014] | resolved | resolved in round 4 from fixed 863662171fe2f6cd2defaa77ab4cc47353ccb230 | 3 |  |  | The last assertion of ctrl_c_closes_the_search stands for 'after Esc no modal shows', but it cannot see the confirm box. title reads Model::modal, which is already none after Ctrl+C, and the editor holds draft with the box open too. If Esc left the box open, this test would still pass. |
| R-18 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A snapshot names the drafts that are not saved"] | resolved | resolved in round 4 from fixed 863662171fe2f6cd2defaa77ab4cc47353ccb230 | 3 |  |  | the requirement 'A snapshot names the drafts that are not saved' is PARTIAL: The code does all that the requirement states. The gap is in the tests, for the sentence "WHEN the named drafts change, the core SHALL give a change that names the part of the drafts." The only test of it passes without the compare of `unsaved_drafts` (state.rs:980), because `drafts_waiting` changes in the same step. After the second save it also passes on the change that `flush_drafts` queued before the answer. See ver-1. |
| R-19 | 5 | 5 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",8309] | fixed | e06234c67e395ee7d6893db57b43c40c14b575cf | 5 |  | severity? suggestion 0.68 | ctrl_c_ends_the_sequence still passes when the check that stops Ctrl+C from acting as `c` after the leader is removed. Ctrl+G and Ctrl+C then run `leader c`, which opens the list of commands. That also empties the waiting steps and shows no confirm box, so the first assertion holds. The second Ctrl+C then opens the confirm box through the binding of `client-quit` in [keys.modal], so the last assertion holds too. No other test presses Ctrl+C after the leader. |
| R-20 | 5 | 5 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",844] | fixed | e06234c67e395ee7d6893db57b43c40c14b575cf | 5 |  |  | The test of 'Bracketed paste at the start and at exit' does not prove 'before its first frame'. It reads the output after the greeting shows. The client draws its first frame before it takes any change of its core, so the greeting comes in a later frame. A client that turns on mode 2004 between those two frames passes the test. |
| R-21 | 5 | 5 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",964] | fixed | e06234c67e395ee7d6893db57b43c40c14b575cf | 5 |  |  | The test of 'A terminal with the protocol' does not prove 'before its first frame'. It checks only that the push is in the output when the greeting shows, and the first frame of the client comes before the frame with the greeting. A client that pushes the flag after its first frame passes the test. |
| R-22 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A key that is not a next key ends the sequence"] | fixed | e06234c67e395ee7d6893db57b43c40c14b575cf | 5 |  |  | the requirement 'A key that is not a next key ends the sequence' is PARTIAL: The code does all that the requirement states. The gap is in the tests, for the sentence "That key SHALL do nothing else. This SHALL hold for Esc, for Ctrl+C". The only test of Ctrl+C still passes if Ctrl+G and Ctrl+C open the list of commands through `leader c`. See ver-1. |
| R-23 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The client restores the terminal"] | fixed | e06234c67e395ee7d6893db57b43c40c14b575cf | 5 |  |  | the requirement 'The client restores the terminal' is PARTIAL: The code does all that the requirement states. The gap is in the test of the scenario 'Bracketed paste at the start and at exit', for 'before its first frame'. The test reads the output at the greeting, which comes in a later frame than the first one, so a mode that goes on between the two passes. See ver-1. |
| R-24 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The client turns on the kitty keyboard protocol"] | fixed | e06234c67e395ee7d6893db57b43c40c14b575cf | 5 |  |  | the requirement 'The client turns on the kitty keyboard protocol' is PARTIAL: The code does all that the requirement states. The gap is in the test of the scenario 'A terminal with the protocol', for 'before its first frame'. The test checks only that the push is in the output when the greeting shows, which is after the first frame, so a later push passes. See ver-2. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Changed-20261230-094837.590.yaml | c467422fbf482653b33ba40b2637e1ead4d71ba3 | sha256:01f2a212193d48c373b78c58c5fa9ef17ab2e51d2ffdf2a94d46591865d22282 |
| crates/mu-cli/src/config_verb.rs | e8a77853ea78bc6d15d5767841378511d11b9ccb | sha256:f2eb0c3c2dae372d672ba8904eb96c0e1824ce1064467c228180ba8258b2bcff |
| crates/mu-cli/tests/client.rs | 231f28ba9e39a0b2c784cd2619e45f827be1e6cc | sha256:7ce312046b5a05b7735f4ef6ae7c846dac47dcf3fc2796d4a9c112f621405f7c |
| crates/mu-cli/tests/config_store.rs | ad5ee91d17a07b949225d3bca0dfb87b2695591a | sha256:9923bdedf6c0097e8c09d9895aa9077c90a7303ba54be4ec300c722e99c20434 |
| crates/mu-cli/tests/drafts.rs | edfed16ddec56e7a7cf479d349f7ba7612c7c098 | sha256:a4a95f6984a5f6fb324fe57b11b0c1ef956fc36e83218b6d81ec63642a312ade |
| crates/mu-cli/tests/presence.rs | 4cf17c4c2819a112cbeffe7fe1add6864b5e2fb1 | sha256:7080dffe81a292335c6978c0e61cb6f6101bd7dc4cba021c8b08db2852dda973 |
| crates/mu-cli/tests/support/process.rs | 3fbec82ffe626fae167cca6153babdb0b7026c99 | sha256:72896df1fc6a12d56448c203902f3b6b3d224f10f965fa81842d287eeec2a513 |
| crates/mu-config/src/default-keys.toml | 2d81faa480da1862818778a3bcb671874028c7d5 | sha256:391a057cc1fd982306df3e2f05627f0db48ef29817b1441e98a614da670b2457 |
| crates/mu-config/src/entries.rs | 26f67d7956baf4da14e7219ac226c55b5a6cd1b8 | sha256:9f93925fe848488cb53c97b5c082d3457e5494322a6bf322b8ce88e2e31acbed |
| crates/mu-config/src/layer.rs | b4b5b6c7015b2c2eac2b649348c827d74e3851ec | sha256:2474c766a66e9e1015f21e2ec31435478fa7c6714b681df03a72f29c0e196848 |
| crates/mu-config/src/lib.rs | ef390db5182e75083092bf832f5768b0fd8064f4 | sha256:5dcead042bac38d22e28a0b4bd0f95dd1a77687ae469f06a67c598ac465e02f3 |
| crates/mu-config/tests/keys.rs | 27ccee3a39457044c6ebba42a9a91d8c8202ce5e | sha256:0fcb93384059f9d27b8ddc404bb2d2d2b300cc655c75196a7a1c1dad737504c5 |
| crates/mu-model/src/calls.rs | 16db41b9d5ede0ab6780bb4e5b7956ff1caa57a4 | sha256:e2fe0fe527b54fe740dd886248493f9a43a63f64f40277e2b8027b86bc032df7 |
| crates/mu-model/src/configure.rs | fb33d0a2902b3ce7ea996a24797768486fe2469d | sha256:9d157ceafcfc4eb681ed438d60e2a1c065001621c6ff20de52fd7cd771a166be |
| crates/mu-model/src/drafts.rs | ed24f26f8b8b8955eb10a6d4b88062a4070da268 | sha256:c3ce5eb846528592bbd243f1b7f97686edd0040ea02767a27c8d495764657fac |
| crates/mu-model/src/drive.rs | ee8daf5a429f71bd24d19c0d5147a678520d0761 | sha256:a804f5506bea58619e82a7a3164b47cc8a7bd4c73ce1fdef379abec275ab8eb1 |
| crates/mu-model/src/edge.rs | e35d24d8ea99fccf4db25785afaaa5f8782c0274 | sha256:af72405e599581d378343c9188c58cb337186c7f65e5d74611a6a17f08c328a1 |
| crates/mu-model/src/input.rs | 8c25201e3720ebda8bf517d09c719ef98fdaa464 | sha256:7c940fa5522cb8c8079dfda5df5b8bfb0d9c7456aa614d3715120e781fc0231e |
| crates/mu-model/src/lib.rs | 9f60fdfd4464deb63f4c79a11bcd1bed82f0732f | sha256:fe9f655feee8c72929cdfc1b1260b7f28ab7c752123845414b0a4a36665cd5dc |
| crates/mu-model/src/state.rs | 45ffef5e3d399893eb3f9a6dfd6f2f5aec4a4afb | sha256:01a572c3f74f80b096bad6357f66f22b045b16bc2089bdc4986d3c3a709e108b |
| crates/mu-model/src/state/drafts.rs | 81a4c3847aa4350e0559d912a738e2adeae3a521 | sha256:e643299e223132d9b0fefe8dc619be1e2e8e8f068394046aa1283f757a999aad |
| crates/mu-model/tests/changes.rs | 7d6f1bd18dcda8525e13690b1e177591eb90794d | sha256:62fad3ba0c3539aa0969fd716ee4a636c7b4e5d13a7041290327221041df7049 |
| crates/mu-model/tests/drafts.rs | c7671b813b827fa1f508507a34a6502b7595e05a | sha256:bad699e87e1d49e0e88fb40a88d476c98904b161a5149eda87456230bfe72ed5 |
| crates/mu-proto/proto/mu/v1/portal.proto | 375b5597f4e6d29cb72d60e250ae8a92e4b53491 | sha256:9d030f503c70b2ec50171bc8506ca98cb0b6ff9add3e7de8c4e8d60d814f4f83 |
| crates/mu-server/src/service.rs | 0ceb7ec25e571b1a43e1bbcd45ef78fbf59745a2 | sha256:70b20c458e2723507cef91a7d3e58e99d85442a327d3138b5652fd67e39ab5e3 |
| crates/mu-server/src/store.rs | b1226f70d480a8bf1b837d8bada9cc4e142e0d31 | sha256:b74747ce32fe834782816638bbf8bb87470003426a306bc4502208acd041cf88 |
| crates/mu-server/tests/store.rs | 9ff4ac7b5f526af68a187f5904a6e5b7ba83acdb | sha256:94fdcaca96b152ccc3f187a33a7b8099059b8f0d5d5c9ca4ebdfc731f805c87c |
| crates/mu-tui/src/arrange.rs | 6bcfcfbc702ce64609d9b3bbc2ce8bcfbc511703 | sha256:903871aa8b0db89fcab80921278adcad2a63d1b2ea4ea7c8ce6cb1c6b6c49ae0 |
| crates/mu-tui/src/arrange_view.rs | 158805ae76c91bf2b8aa6783245a2a3caf216270 | sha256:2f7fa44a1f2a7dc3700e28abf4eb657201cf2f3a64284f94caa6620c5f22ae2c |
| crates/mu-tui/src/config.rs | 4d642a0b98cfd0cffaaef19f56af226093265c95 | sha256:6bba1c742808835f93e9bc6408dcf928d50a3bcd8253b9a3051b6b724c099bd8 |
| crates/mu-tui/src/drafts.rs | 816c825bb735755bbd159510ac1e22a5d3f8a29b | sha256:f20cb50a5ce455cfe0befd29a7feb03c8c4205e0111a00cf667dac060e872e2e |
| crates/mu-tui/src/entry_view.rs | 5e78db45183e063de4516cd44ae774ab9b9635f2 | sha256:192e4470b4778634f09278408465ccab9fa9f989a24be747f95f1005bdba9c0d |
| crates/mu-tui/src/keymap.rs | 2a44c370d63dc0bc600786513a5eb28813ee82be | sha256:a3dc2b192061afc0763ce1363a76f90a11682da9c73eb6039af227e8d7dae84f |
| crates/mu-tui/src/lib.rs | 4cbb9ca81b0f291cb3404ec1fb68eea199e515bb | sha256:99a30cd766852ca49b666ba4cb19ac1ac34c8cf11072c467854f7dd15d2a0f8a |
| crates/mu-tui/src/model.rs | fc6e2ace3f0960c7612d6ab4be89af18f51f6a7c | sha256:60a419a2135f1d5b795d5bcac6d7bde9633ce50d0517bf536d45e82be73c047f |
| crates/mu-tui/src/model/editors.rs | 258d871e21a2eacde3dc11c98f627739950bb1de | sha256:e4143ccb470e50c5030f592cf57988e5a264b643fc8da563393d9084c72e9204 |
| crates/mu-tui/src/model/keys.rs | fffe7f0dbb6eed9a7da3c5393c7c1f87de540549 | sha256:241d90c70ad900a8dd35321c1604dd5c9eb63a54d66d3aa5bd96e782a01ee47b |
| crates/mu-tui/src/question.rs | 57c8e0021f639ce021164b7a70f6fba786b545b6 | sha256:3a258112b8a93f1d38a13ab159bd980486381306f20e78a0e4b93aa6b3a7a65a |
| crates/mu-tui/src/registry.rs | 52e79e84cd4815db237b1c81171a018880ba2dca | sha256:9f2c26952a02a5d7f44738f6a608cb037c5605520acfed9c00005fa5e16e8aac |
| crates/mu-tui/src/update.rs | 315082c5037ec6b54ec8e6f00a113c5e58647262 | sha256:440ddec96bde89aa35c26e18a443507225ee47916bd2ceb3bc73e867f3f53cef |
| crates/mu-tui/src/view.rs | 56da968c3a73eef173cac0bb3819e1eff128608f | sha256:2ecf6f68663a26bb64bafa3a2541c2dc2d9d7861ec602acef2fbf6eaa6663563 |
| crates/mu-tui/tests/app.rs | a8a30e1f466f6f47989ac82f3348c15d8eb4245f | sha256:64611a1c732ce9d4350171b2c957103bc53acea4550b7b759a1c740938085a9c |
| crates/mu-tui/tests/arrange.rs | 8dd9c45c98b0f7c7f552a7b4f9ddaf1de7f70f01 | sha256:9c6a3ffe559246fde3e2529e156be45ab8f4f022e50bccf5b51d7b04b2c04654 |
| crates/mu-tui/tests/draft_list.rs | 670b572923f8d7e46213ff0a53dfe50fa1ca229d | sha256:1c24427e95490bf67eb607c66ac8d243bc0320cbdd07dda12284f0409502e06c |
| crates/mu-tui/tests/drafts.rs | 20e480a837078b99175dca472d492cdecd8497c2 | sha256:31750992674fbbc4203b7609da3c85da8c4d5649c939cc13a85a982fdb5bf601 |
| crates/mu-tui/tests/history_search.rs | ab49c64c6ab53606820813f6d295f0f7f6e11804 | sha256:fbc954ab50a63ef9bc60828cf427d922653e30715fbeca911d36bc934822b2f5 |
| crates/mu-tui/tests/question.rs | f49814aa6a90b569a82237b7c56115e71cce1b0d | sha256:26a45aa41dc33562f0d5e5514ed713c15fbae068e0d98cf30fc34c8eb279a5e4 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_box_of_a_catch_up.snap | 4ab5fd2c4777aeebb9bb256ffddaba1c1cf98bfa | sha256:2b70650b571f3063fb743782bea855989928874f6ab769719dea9331cca0e7d4 |
| crates/mu-tui/tests/snapshots/question__the_box_on_40_columns.snap | bc777450dcbf8730820d39642ee8b07c04915ae0 | sha256:23ef7df580964ba866937569a4118a36f9dff7931eb6147a000bc77a8d624fa4 |
| crates/mu-tui/tests/snapshots/question__the_box_on_80_columns.snap | 97ac71d7a440a9b2d4b6c49033118ac9f9e712b1 | sha256:80f141f9bc67ebff53beb2b02fa217dead5d499ca8ddb84b5b510a5ab1f931ba |
| crates/mu-tui/tests/support/mod.rs | 1a91b91b8678cf40eed1bc13f34dc15fb35c6503 | sha256:ddd84e950d071f4c9898889f5c1a79612491cb70786ada54981a69fa2cc61aa1 |
| crates/mu-tui/tests/support/rows.rs | 2d8e080f9649855a1246b20d200cd3dbeec50c4e | sha256:344eb4b2ac10409c90494e83dcbfec78b0c22408930682bc3702a554e5d0798b |
| crates/mu-tui/tests/update.rs | fbf92f83b889ffaa2b8898f4d1972949f7661c75 | sha256:4933686bfce241a7dcfaee11a8949b824029ecb1bb27f64171775e9b242fa608 |
| docs/keys/tables.mjs | 53674bab34c12fa0bf2314d4524603fe32d5ac33 | sha256:6834be4136b6abd7b2b5fabc14dd6c92f097deb6347c59fb877481647ab07b7f |
| docs/keys/test/tables.test.mjs | 0cde509a80a82526cb83017672e1b52e5571bdcf | sha256:4825fb764749c98b816c01fd2c820c263ba7fb721c61bf5302f2f13b6cb2b64e |
| docs/pictures/tapes/stay-connected.tape | 6b0da0446790af4115a582ba367f3a95dfaaa25c | sha256:262ddb4473ba1b6c60e2ae84bdf0858457766b9ab43c91c2aa16df5cbd5b28d2 |
| docs/public/recordings/stay-connected.mp4 | 9f85539042d120d95f1196edea3e797fce0380e3 |  |
| docs/public/recordings/stay-connected.webm | d7530bd4cbf766200a017f7529c808a7bf300386 |  |
| docs/src/assets/pictures/quit-hint.png | 7428b6c609311995fe7b354231c06532005e8652 |  |
| docs/src/assets/pictures/search.png | 8debf7084a840f09f8e42ad8caaec43e96e31878 |  |
| docs/src/content/docs/architecture/terminal-client.mdx | 5b02c3b1b0bb076c7569734b925739a33323d51e | sha256:450cca57021559b6bb4983b91c519dd0fd87ee2ee2720f5965c4667860f6f2b4 |
| docs/src/content/docs/contributing/tui-style.md | 0803cbed2e92f37193c07ed0fbbfe3d9feebb747 | sha256:0bfaec0397f5db41deaa4ba70e1e3483cb6a1736ca01ba77b5714a846d288f7c |
| docs/src/content/docs/decisions/terminal-client-architecture.md | 49eaaf78b627964729582a37b71ca90ee7f422be | sha256:18a3165b8d468e886b727acf711cd96047e3d37e84b516542d9b27d7e8490c30 |
| docs/src/content/docs/glossary.md | 0f8fd3adeb264093ed22a3f3603213a6a011f88e | sha256:7b4d0478f51fed9acafb5d5075395d7bc23dad46bc24a1e5f367398d4c574157 |
| docs/src/content/docs/guides/client.md | 0eb2709922ca5edeea2763b7ab00cff92855d683 | sha256:27508daa21e55b98e01cc6a795d918c3cb0b96661661419b71966ca77904e5ec |
| docs/src/content/docs/guides/commands.md | 0d613b9c6c057b285f77e81f4816aa128f601a02 | sha256:8fad97aee635ed90651c5dffb25d02eaf0bf5823483611461a4b88e11d69cab5 |
| docs/src/content/docs/index.mdx | ec145b91491aaeb61a3462da6dd63e588f19f9de | sha256:5d16c1f6e99a65770613d6b0ed4079ff74499dfd0f49fd2983f0562b15d93878 |
| docs/src/content/docs/start/client.md | 7eecb83a508a7c71e26418c7bbdc8fe4bb9f6ffe | sha256:ed28b99f01752b42d80b338e85422ee60c4eb0a5d362d9eda1e04ef067f45ebc |
| docs/src/content/docs/start/first-world.md | 2b894b8c8fdb95c5a919f1a3975499232a9e20a0 | sha256:4d254965add23428d4037d70992fb7006448956026630ade952dceaead533e5a |
| openspec/changes/quit-confirm/.openspec.yaml | e74b895361a4072a12cf6f4ad4a5c7e801dcf704 |  |
| openspec/changes/quit-confirm/clarify.md | 588e9cf459ef9baf3a9857df468b58ad5d36c90a |  |
| openspec/changes/quit-confirm/design.md | 5b39be2d6e41bba572f75a99450568c3f3872d83 |  |
| openspec/changes/quit-confirm/explore.md | 9c5f1ab07cb2eef4c1db0dd301f535e180c403cb |  |
| openspec/changes/quit-confirm/proposal.md | 32696307a2f6df6652f83d10866b79789f096be2 |  |
| openspec/changes/quit-confirm/specs/client-commands/spec.md | d9807338ada08995383f45d93a9329f3ad3848c7 |  |
| openspec/changes/quit-confirm/specs/client-config/spec.md | 6fa43553941b51114fcb1db4c55665566f222f30 |  |
| openspec/changes/quit-confirm/specs/client-layout/spec.md | 6337ed8653ab806a8b2f8acbc93909a6f90f5e76 |  |
| openspec/changes/quit-confirm/specs/client-model/spec.md | e8a4384905e990c8ce5809f094f0824ece13de68 |  |
| openspec/changes/quit-confirm/specs/client-notices/spec.md | 35c31f8f34607a9dc23970b110cc94dcba5cc194 |  |
| openspec/changes/quit-confirm/specs/client-overlay/spec.md | 362603e809db53574def16309a7e929f329613d5 |  |
| openspec/changes/quit-confirm/specs/client-quit/spec.md | e13622b49f1fb5b24ae9e72ecb3a8a6056ff364d |  |
| openspec/changes/quit-confirm/specs/command-completion/spec.md | aa88325a4064d7eb803d9d1520e8903165974855 |  |
| openspec/changes/quit-confirm/specs/entry-view/spec.md | 51ff7176777d07d3a90af052bfebbfcf42d9bde7 |  |
| openspec/changes/quit-confirm/specs/history-search/spec.md | 93ae115e10745e2af18a3ba1e7f6f85ba32c1a5a |  |
| openspec/changes/quit-confirm/specs/key-sequences/spec.md | eeca930b70dc917a328ef6830cd57374b2d901da |  |
| openspec/changes/quit-confirm/specs/layout-editing/spec.md | 8e8a9d1bdf1c43289f1c104d108d64519ab5311c |  |
| openspec/changes/quit-confirm/specs/terminal-client/spec.md | d1adce1f4e92e0511012575985c10fab78dded07 |  |
| openspec/changes/quit-confirm/tasks.md | sha256:23dabc23dcf4a167db5d2b8cb25ba92f4ad13c8c9fe23d92f7bff89d6dbe4572 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-30)

Verdict approve at head 4790c3427bf514ecfa3d64fb1103e25ff1600508.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
