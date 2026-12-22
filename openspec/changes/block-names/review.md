---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-22T02:25:14+00:00
head: c7b5ba51b89655d3fa2cf6e652160a157fc33416
round: 6
next_id: 44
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
| R-33 | verify | blocker | in-change | the requirement 'A renamed block keeps its lines' is PARTIAL: The six scenarios hold and have tests. The code breaks "its panes SHALL keep their lines, unfinished line and tabs under the new name". Input: alpha/aria and beta/bryn both use mine, alpha/aria leaves the list, and the user renames main-2 to channels in beta/bryn. When alpha/aria comes back, its pane channels is empty and its lines are under main-2, which no block shows (ver-1). | review > requirement — "A renamed block keeps its lines" | change the code or the test so that the requirement is met, or change the delta spec | new-evidence |  | unmet-requirement |
| R-34 | verify | blocker | in-change | the requirement 'Other clients follow a rename' is PARTIAL: The five scenarios hold and have tests. The code breaks "the client SHALL apply each one that it has not applied, in their order, as for its own rename". Input: two worlds have entries of mine, one goes to theirs, the rename comes while the other shows mine, and the first returns to mine. The held version is already the new one, so no rename applies and its pane channels is empty (ver-2). A world that is off the list when the configuration comes misses the rename too (ver-1). | review > requirement — "Other clients follow a rename" | change the code or the test so that the requirement is met, or change the delta spec | new-evidence |  | unmet-requirement |
| R-41 | verify | blocker | in-change | A rename skips the panes of a world that left the list, because owners() takes only the shown worlds. Two worlds use mine, and alpha/aria leaves the list. After a rename of main-2 to channels in beta/bryn, or a followed rename of another client, alpha/aria comes back with an empty pane channels, and its lines stay under main-2, which no block shows. The same gap hits arrange mode: if the current world leaves the list after a rename in the mode, the old layout comes back, but the panes of that world stay swapped. | crates/mu-model/src/state/renames.rs:144 — "let worlds = self.session.shown();" | Build the owners in owners() from self.session.worlds(), which also gives the worlds that left the list. Add tests in crates/mu-model/tests/rename.rs: list only BRYN, rename main-2, list both again, and assert the line in the pane channels of ARIA; and a rename in arrange mode whose world leaves the list and comes back. |  |  | wrong-behaviour |
| R-42 | verify | blocker | in-change | The client holds one version of a layout for all worlds, so a world that returns to the layout can miss a rename that another world already took. ARIA and BRYN have entries of mine at v1. BRYN goes to theirs, main-2 is renamed to channels in mine while ARIA shows it, and BRYN goes back to mine. The held version is then v2, the path is empty, and BRYN shows an empty pane channels, with its lines under main-2. With one world, the same return works. | crates/mu-model/src/configure.rs:95 — "let known = held.get(name).map(LayoutVersion::as_str);" | Keep for each owner the version of each layout that its panes last followed, and give that version to path in apply_renamed_layouts. Set it for the owners that a save of this client swaps too. Add a test with two world entries, where one world leaves mine, the rename comes, and the world returns. |  | severity? should-fix 0.76 | wrong-behaviour |
| R-43 | verify | blocker | in-change | The new message of an unbound Enter shows the raw key name, so the last row can name the key `plus` as `plus`. With `"plus" = "arrange-save"` and `"ctrl+s" = "none"` in `[keys.arrange]`, Enter in arrange mode shows `press plus to save`, while the usual row shows `+ save`. | crates/mu-tui/src/arrange.rs:817 — "mode.message = save.map(\|key\| format!("press {key} to save"));" | Pass the key name of the message through `shown_key` of `arrange_view.rs`, as `part_of` does, and add a test that binds `plus` to `arrange-save` and presses Enter. |  | severity? should-fix 0.72 | wrong-behaviour |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | dc3407c3d8b4825f8888b236e3d817a46c58298b | 2a5af716c933471c650776e611b51de6de9002b97d5cd0853e544fb57da1810e | 3865a8a46ff7 | changes-requested | 21 | 0 | 0 | 0 |  |
| 2 | plan | check | 8c8049e9cbc0d1b095543decefd86a0f034b0b2f | a55aff35b077d0ba6fb12e32b5fef988ead2e5ccd02b2cd60a04b3e7242cdc6f | 055e13425bdb | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 7e948671fdbcc27351f4e40089e2f1b6b96d38c6 | c15be4bbabf6515cfe3f5137920d6670efd5ee4a7baa8b37f61e52b41892ca33 | c37cd73b236e | changes-requested | 18 | 0 | 1 | 20 |  |
| 4 | implementation | retry | 84a82b6bce7b83586342732572b3ecde203a1376 | 9784590943f773fee0bcca3ec42f6e0e4adc2ba9abbe59b760df2f6424a731e2 | c37cd73b236e | changes-requested | 1 | 0 | 3 | 16 |  |
| 5 | implementation | retry | 6c407903b54ba2bd4f22b488087ccd6765405675 | 9784590943f773fee0bcca3ec42f6e0e4adc2ba9abbe59b760df2f6424a731e2 | c37cd73b236e | approve | 0 | 0 | 0 | 4 |  |
| 6 | implementation | pass | c7b5ba51b89655d3fa2cf6e652160a157fc33416 | d1ef4bb890c9a2ba19c26e5d722a29f57fca0242409e4eb74a8b9213f36f4fe6 | 28d20eb1c823 | changes-requested | 3 | 0 | 0 | 0 |  |

## Judge

judge: 6 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| An arrange keymap with no key to leave the mode is refused | MET | crates/mu-tui/src/config.rs:14 — "const LEAVES: [&str; 3] = ["arrange-save", "arrange-cancel", "client-quit"];"; crates/mu-tui/src/config.rs:21 — ".any(\|entry\| !keymap.keys_of(entry).is_empty() \|\| !keymap.wheel_of(entry).is_empty())"; crates/mu-tui/src/config.rs:78 — "self.keys.set_keymap(context, Keymap::arrange());"; crates/mu-tui/src/config.rs:102 — "self.say(Level::Warning, &no_leave_key(), true);"; crates/mu-tui/src/keymap.rs:445 — "keymap.bind(Chord::ctrl('s'), EntryId::of("arrange-save"));"; crates/mu-cli/tests/client.rs:6254 — "wait_notice(&client, LEAVE_ENTRIES).await;"; crates/mu-cli/tests/client.rs:6275 — "client.rows()[0].contains("[alpha/aria]"),"; crates/mu-cli/tests/client.rs:6296 — "!warns_of_the_arrange_keys(&client.rows()),"; crates/mu-cli/tests/client.rs:6315 — "client.send(&mouse("wheel-down", 10, 10));"; crates/mu-cli/tests/client.rs:6342 — "client.send(b"ax");"; crates/mu-cli/tests/config_store.rs:472 — "assert!(!stderr.contains("clients/global.toml"), "{stderr}");" |  | 6 |
| A renamed block keeps its lines | PARTIAL | crates/mu-model/src/state/renames.rs:144 — "let worlds = self.session.shown();"; crates/mu-model/src/state/renames.rs:210 — "self.panes.swap(owner, old, new);"; crates/mu-model/tests/rename.rs:90 — "assert_eq!(texts(&rig, pane), ["[Public] Bob: hi"]);"; crates/mu-tui/tests/arrange.rs:3358 — "assert_eq!(text.as_deref(), Some("draft!"));" | The six scenarios hold and have tests. The code breaks "its panes SHALL keep their lines, unfinished line and tabs under the new name". Input: alpha/aria and beta/bryn both use mine, alpha/aria leaves the list, and the user renames main-2 to channels in beta/bryn. When alpha/aria comes back, its pane channels is empty and its lines are under main-2, which no block shows (ver-1). | 6 |
| Other clients follow a rename | PARTIAL | crates/mu-model/src/configure.rs:95 — "let known = held.get(name).map(LayoutVersion::as_str);"; crates/mu-model/src/configure.rs:96 — "renames.extend(path(steps, known, version, name, &shown));"; crates/mu-model/tests/rename.rs:186 — "assert_eq!(rig.pane("channels"), pane);"; crates/mu-cli/tests/client.rs:6499 — "right.contains("[channels]") && right.contains("Yousay,\\"hi\\"")" | The five scenarios hold and have tests. The code breaks "the client SHALL apply each one that it has not applied, in their order, as for its own rename". Input: two worlds have entries of mine, one goes to theirs, the rename comes while the other shows mine, and the first returns to mine. The held version is already the new one, so no rename applies and its pane channels is empty (ver-2). A world that is off the list when the configuration comes misses the rename too (ver-1). | 6 |
| A tab lasts until the layout on the screen changes | MET | crates/mu-model/src/state/tabs.rs:202 — "let same = self.layout.replace(layout) == Some(layout);"; crates/mu-model/src/state/renames.rs:201 — "if only_renames(&before, self.layout(), renames) {"; crates/mu-model/tests/seen.rs:893 — "assert_eq!(tab_names(&rig, "comms"), ["[all]"]);"; crates/mu-cli/tests/client.rs:6049 — "title_is(&second, "comms", "[comms] \| [all] chan-public").await;" |  | 6 |
| The server passes the renames of a save | MET | crates/mu-server/src/store.rs:2050 — "if from.renames.len() > RENAMES_MAX {"; crates/mu-server/src/store.rs:2087 — "keep_step(&steps, name.as_str(), step);"; crates/mu-server/src/store.rs:2223 — "keep_step(&steps, target.name().as_str(), step);"; crates/mu-server/src/store.rs:134 — "if kept.len() > STEPS_MAX {"; crates/mu-server/src/store.rs:1684 — "*current = Arc::new(part);"; crates/mu-server/src/service.rs:303 — "layout_steps: config.layout_steps.into_iter().map(layout_step).collect(),"; crates/mu-server/src/service.rs:1362 — ".map(rename_of)"; crates/mu-cli/tests/config_store.rs:2089 — "assert_eq!(step.renames, vec![rename("main-2", "channels")]);"; crates/mu-cli/tests/config_store.rs:2117 — "assert_eq!(after, before);"; crates/mu-cli/tests/config_store.rs:2138 — "assert_eq!(steps_of_mine(&server).await.len(), before + 2);"; crates/mu-cli/tests/config_store.rs:2146 — "assert_eq!(steps_of_mine(&server).await, Vec::new());"; crates/mu-cli/tests/config_store.rs:2183 — ".expect_err("65 renames");"; crates/mu-cli/tests/config_store.rs:2215 — "assert_eq!(steps[0].version_before, first);" |  | 6 |
| mu layout block-rename renames a block | MET | crates/mu-cli/src/layout_verb.rs:328 — "} => change(layout, edit, rename_change(id, name)),"; crates/mu-cli/src/layout_verb.rs:511 — "crate::warn(VERB, &leftover_notice(&id, leftover));"; crates/mu-server/src/service.rs:843 — "rename_of(&rename).map(\|(from, to)\| Change::Rename(from, to))"; crates/mu-server/src/store.rs:2174 — "let changed = layout.apply(change).map_err(\|error\| refused(&error))?;"; crates/mu-server/src/store.rs:2159 — "let same = matches!(&change, Change::Rename(old, new) if old == new);"; crates/mu-config/src/layout/change.rs:281 — "pub fn rename(&self, old: &BlockId, new: &BlockId) -> Result<Changed, LayoutError> {"; crates/mu-cli/tests/layout.rs:2129 — ""output as comms right of main""; crates/mu-cli/tests/layout.rs:2146 — "assert_eq!(std::fs::read_to_string(&file).unwrap(), commented);"; crates/mu-cli/tests/layout.rs:2156 — "output.status.code() == Some(1) && stderr(&output).contains("main"),"; crates/mu-cli/tests/layout.rs:2160 — "assert_eq!(place_of(dir.path(), "mine"), SIDE);"; crates/mu-cli/tests/layout.rs:2177 — "assert!(stderr(&output).contains("channels"), "{}", stderr(&output));" |  | 6 |
| The keys of an entry come from the keymaps in use | MET | crates/mu-tui/src/keymap.rs:445 — "keymap.bind(Chord::ctrl('s'), EntryId::of("arrange-save"));"; crates/mu-tui/src/entry_view.rs:143 — "} else if id.entry().runs_in(KeyContext::Arrange) {"; crates/mu-tui/src/update.rs:1505 — "model.keys.keymap(KeyContext::Arrange),"; crates/mu-tui/src/config.rs:76 — "let keymap = Keymap::with_bindings(context, shadowed, &bindings);"; crates/mu-tui/src/view.rs:247 — "key: model.part(Part::ModalKey),"; crates/mu-tui/tests/app.rs:5275 — "assert!(row.contains("ctrl+s"), "{row}");"; crates/mu-tui/tests/update.rs:3318 — "send.contains("enter, ctrl+m") && quit.contains("ctrl+c, ctrl+d"),"; crates/mu-tui/tests/app.rs:8042 — "assert!(help_has(&app, "alt+right, alt+down, ctrl+g w n"));"; crates/mu-cli/tests/client.rs:4621 — "["alt+right", "alt+down", "alt+n"]"; crates/mu-cli/tests/client.rs:4643 — "!row.contains("alt+right") && row.contains("alt+down")," |  | 6 |
| The default sequences of the panes | MET | crates/mu-tui/src/keymap.rs:658 — "pub const DEFAULT_SEQUENCES: [(&'static str, &'static str); 17] = ["; crates/mu-tui/src/keymap.rs:670 — "("leader l a", "arrange-start"),"; crates/mu-tui/src/keymap.rs:802 — "for (text, entry) in Self::DEFAULT_SEQUENCES {"; crates/mu-tui/src/keymap.rs:445 — "keymap.bind(Chord::ctrl('s'), EntryId::of("arrange-save"));"; crates/mu-tui/src/arrange_view.rs:468 — "part_of(keymap, &[("arrange-save", ArrangeAct::Save)], "save", true),"; crates/mu-tui/tests/keymap.rs:507 — "assert!(same_pairs(table, &pairs_of(keymap)), "{table:?}");"; crates/mu-tui/tests/arrange.rs:1023 — "assert!(app.arranges());"; crates/mu-tui/tests/arrange.rs:1741 — "assert_eq!(last_row(&mut app), NO_PICK);"; crates/mu-tui/tests/app.rs:7946 — "assert!(help_has(&app, "leader"));"; crates/mu-tui/tests/app.rs:7978 — "let moved = top(&mut app) == "alpha/aria [beta/bryn]";"; crates/mu-tui/tests/app.rs:7963 — "assert!(top.contains("IC lines"), "{top}");"; crates/mu-tui/tests/app.rs:7970 — "let warning = support::warning("no send runs for alpha/aria");"; crates/mu-tui/tests/app.rs:7781 — "assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");"; crates/mu-tui/tests/app.rs:7789 — "assert!(top.starts_with("[alpha/aria] "), "{top}");"; crates/mu-tui/tests/update.rs:5858 — ""[comms] \| all [chan-public] chan-weather"" |  | 6 |
| The block-rename command renames a block | MET | crates/mu-config/src/layout/change.rs:321 — "Place::Beside { anchors, .. } => anchors.iter_mut().for_each(renamed),"; crates/mu-model/src/layouts.rs:275 — "Ok((id, name)) => self.change_layout(Change::Rename(id, name)),"; crates/mu-model/tests/commands.rs:263 — "assert!(saves(&rig, "/block-rename side comms"));"; crates/mu-config/tests/rename.rs:81 — "assert!(!renamed.outputs().contains_key(&id_of("main-2")));" |  | 6 |
| A rename keeps what a pane shows | MET | crates/mu-config/src/layout/change.rs:298 — "if self.steps[index].kind == BlockKind::Output && table.show.is_none() && !mu_gave(old) {"; crates/mu-config/src/layout/table.rs:197 — "pub(super) fn default_streams(id: &BlockId) -> Vec<&str> {"; crates/mu-config/tests/rename.rs:108 — "assert_eq!(show(&renamed, "pages"), None);"; crates/mu-config/tests/rename.rs:136 — "assert_eq!(show(&renamed, "alerts"), Some(vec!["notices".to_owned()]));"; crates/mu-config/tests/rename.rs:143 — "assert_eq!(renamed.lines(), ["output as game", "editor below game"]);" |  | 6 |
| A rename onto a leftover table says which table stays | MET | crates/mu-config/src/layout/change.rs:306 — "outputs.contains_key(new).then_some(Leftover::Taken)"; crates/mu-model/src/layouts.rs:214 — "self.notice(Level::Info, &leftover_notice(&name, leftover));"; crates/mu-config/tests/rename.rs:171 — "assert_eq!(changed.leftover, Some(Leftover::Replaced));"; crates/mu-model/tests/commands.rs:369 — "notices.iter().any(\|text\| text.contains("channels"))," |  | 6 |
| A bad or taken name renames nothing | MET | crates/mu-config/src/layout/change.rs:290 — "if self.index_of(new).is_ok() {"; crates/mu-model/src/layouts.rs:202 — "Ok(changed) if &changed.layout == self.layout() => {}"; crates/mu-model/tests/commands.rs:322 — "assert!(!saves(&rig, command), "{command}");"; crates/mu-model/tests/commands.rs:341 — "assert!(alert.text.contains("worlds"), "{}", alert.text);"; crates/mu-model/tests/commands.rs:357 — "assert!(!saves(&rig, "/block-rename notices NOTICES"));" |  | 6 |
| Arrange mode renames the picked block | MET | crates/mu-tui/src/arrange.rs:474 — ".apply(Change::Rename(old.clone(), name.clone()))"; crates/mu-tui/src/arrange.rs:516 — "self.picked = Some(Pick::Shown(new.clone()));"; crates/mu-tui/tests/arrange.rs:3103 — "assert!(app.arranges() && row.contains(" channels  "), "{row}");"; crates/mu-tui/tests/arrange.rs:3112 — "assert!(shows_text(&mut app, "[main-2]"), "{:#?}", rows(&mut app));"; crates/mu-tui/tests/arrange.rs:3122 — "row.starts_with(" NAME main-2  main  ") && row.contains("another block")," |  | 6 |
| Arrange mode sets what a pane shows | MET | crates/mu-tui/src/arrange.rs:487 — ".apply(Change::Output(id.clone(), change))"; crates/mu-tui/src/arrange.rs:923 — "mode.message = Some(format!("{id} shows no streams"));"; crates/mu-tui/tests/arrange.rs:3376 — "assert_eq!(show, Some(vec!["chan-*".to_owned()]), "{plan:?}");"; crates/mu-tui/tests/arrange.rs:3400 — "app.layout().tables_text().is_empty(),"; crates/mu-tui/tests/arrange.rs:3414 — "row.contains("shows no streams") && !row.contains("SHOW")," |  | 6 |
| The show line lists the streams that the client saw | MET | crates/mu-model/src/state/streams.rs:21 — "for name in streams.iter().filter(\|name\| !name.is_internal()) {"; crates/mu-tui/src/arrange.rs:150 — "let Some((at, _)) = rank_words(part, &streams).into_iter().next() else {"; crates/mu-model/tests/streams.rs:13 — "assert_eq!(rig.snapshot().streams, ["chan-public", "pages"]);"; crates/mu-model/tests/streams.rs:27 — "assert_eq!((held("s0"), held("s1"), held("new")), (true, false, true));"; crates/mu-tui/tests/arrange.rs:3431 — "assert!(row.starts_with(" SHOW main-2  chan-public  "), "{row}");" |  | 6 |
| The text line of arrange mode takes the text keys | MET | crates/mu-tui/src/arrange.rs:830 — "if printable(&key).is_none()"; crates/mu-tui/src/arrange.rs:848 — "Some(action) => edit_line(line.editor.textarea(), &action),"; crates/mu-tui/tests/arrange.rs:3131 — "assert_eq!(last_row(&mut app).trim_end(), " NAME main-2  ab-w");"; crates/mu-tui/tests/arrange.rs:3162 — "assert_eq!(save_key(&mut app), []);"; crates/mu-tui/tests/arrange.rs:3175 — "assert_eq!(last_row(&mut app).trim_end(), " NAME main-2  sq");"; crates/mu-tui/tests/arrange.rs:3186 — "lines.iter().any(\|line\| line.contains("as side "))," |  | 6 |
| A placed new block stays picked | MET | crates/mu-tui/src/arrange.rs:641 — "self.picked = new.map(Pick::Shown);"; crates/mu-tui/src/arrange.rs:441 — "self.message = Some(format!("place the {} first", kind.name()));"; crates/mu-tui/tests/arrange.rs:3204 — "assert!(row.contains(" main-2  "), "{row}");"; crates/mu-tui/tests/arrange.rs:3213 — "assert!(row.contains("place") && !row.contains("NAME"), "{row}");" |  | 6 |
| The last row names the layout | MET | crates/mu-tui/src/arrange_view.rs:471 — "return (format!("ARRANGE {}", scene.name), parts);"; crates/mu-tui/src/arrange_view.rs:596 — ""ARRANGE".clone_into(label);"; crates/mu-tui/tests/arrange.rs:3221 — "assert!(row.starts_with(" ARRANGE default"), "{row}");"; crates/mu-tui/tests/arrange.rs:3236 — "assert!(row.contains("ctrl+s") && row.contains("esc"), "{row}");" |  | 6 |
| Arrange mode saves the layout under a new name | MET | crates/mu-tui/src/arrange.rs:494 — "&& seen.names.iter().any(\|each\| each == name.as_str());"; crates/mu-tui/src/arrange.rs:886 — "self.run(Command::LayoutSave(name.as_str().to_owned()));"; crates/mu-cli/tests/client.rs:6461 — "place_of(config.path(), "evening"),"; crates/mu-tui/tests/arrange.rs:3255 — "assert!(app.arranges() && row.contains("exists"), "{row}");"; crates/mu-tui/tests/arrange.rs:3443 — "app.arranges() && row.starts_with(" SAVE AS  default  ") && row.contains("built-in")," |  | 6 |
| The save key saves and Esc restores | MET | crates/mu-tui/src/keymap.rs:445 — "keymap.bind(Chord::ctrl('s'), EntryId::of("arrange-save"));"; crates/mu-tui/src/arrange.rs:817 — "mode.message = save.map(\|key\| format!("press {key} to save"));"; crates/mu-tui/src/arrange.rs:1016 — "return self.end_edit(false);"; crates/mu-model/src/layouts.rs:162 — "if self.layouts.close_edit(world) {"; crates/mu-tui/tests/arrange.rs:2031 — "assert!(row.contains("press ctrl+s to save"), "{row}");"; crates/mu-tui/tests/arrange.rs:582 — "assert_eq!(key(&mut app, KeyCode::Char('s'), Modifiers::CONTROL), []);"; crates/mu-tui/tests/arrange.rs:551 — "assert_eq!(app.layout().lines(), DEFAULT[..4]);" |  | 6 |
| A border can move in arrange mode | MET | crates/mu-tui/src/arrange.rs:1087 — "if let Some(layout) = drag.move_to(column, row) {"; crates/mu-tui/src/arrange.rs:1140 — "return mode.resized(from, layout, refused);"; crates/mu-tui/src/arrange.rs:1107 — "fn end_border_drag(&mut self) {"; crates/mu-tui/tests/arrange.rs:2681 — "assert_eq!(divider(&app), 39);"; crates/mu-tui/tests/arrange.rs:2692 — ".any(\|line\| line == "output as notices right of main, 50%"),"; crates/mu-tui/tests/arrange.rs:2738 — "assert_eq!(mouse(&mut app, MouseEventKind::Up(left), 29, 9), []);" |  | 6 |
| A change keeps the other lines of the plan | MET | crates/mu-config/src/layout/change.rs:335 — "fn settle(&self, wanted: &Node, plans: Vec<Vec<Step>>) -> Result<Changed, LayoutError> {"; crates/mu-tui/src/arrange.rs:797 — "if mode.rewritten && &mode.before != self.layout() {"; crates/mu-tui/tests/arrange.rs:675 — "app.notices().iter().any(\|line\| line.contains("plan")),"; crates/mu-tui/tests/app.rs:3998 — "assert_eq!(lines[..4], sidebar_lines()[..4]);"; crates/mu-config/tests/layout.rs:2204 — "prop_assert_eq!(changed.layout.quiet(), before.quiet());" |  | 6 |
| Arrange mode marks each block | MET | crates/mu-tui/src/arrange.rs:246 — "pub(crate) fn mark_of(order: &[Block], id: &BlockId, keymap: &Keymap) -> Option<String> {"; crates/mu-tui/src/update.rs:460 — "return model.arrange_key(key);"; crates/mu-tui/tests/arrange.rs:274 — "assert_eq!(badges, [" A ", " C ", " D "], "{:#?}", rows_of(&buffer));"; crates/mu-tui/tests/arrange.rs:277 — "assert!(last.contains("ctrl+s") && last.contains("esc"), "{last}");"; crates/mu-tui/tests/arrange.rs:288 — "assert_eq!(app.input(), "draft");" |  | 6 |
| Each finished change saves the layout | MET | crates/mu-model/src/layouts.rs:173 — "match save_target(&self.choice(), &name, Some(&self.device)) {"; crates/mu-model/src/layouts.rs:202 — "Ok(changed) if &changed.layout == self.layout() => {}"; crates/mu-tui/tests/app.rs:4389 — "assert_eq!(run_command(&mut app, "/block-place tabs above main"), []);"; crates/mu-cli/tests/client.rs:2502 — "["output", "editor below main", "statusline below editor"]"; crates/mu-cli/tests/client.rs:2522 — "assert!(!config.path().join("clients/devices/laptop.toml").exists());"; crates/mu-cli/tests/client.rs:3057 — "b"\\x13"," |  | 6 |
| The default keys of arrange mode | MET | crates/mu-tui/src/keymap.rs:461 — "(KeyCode::Char('w'), "arrange-save-as"),"; crates/mu-tui/src/keymap.rs:473 — "keymap.bind(Chord::ctrl('z'), EntryId::of("editor-undo"));"; crates/mu-tui/tests/arrange.rs:3443 — "app.arranges() && row.starts_with(" SAVE AS  default  ") && row.contains("built-in"),"; crates/mu-tui/tests/arrange.rs:878 — "[Effect::Quit]"; crates/mu-tui/tests/arrange.rs:907 — "assert!(!effects.contains(&Effect::Quit), "{effects:?}");"; crates/mu-tui/tests/arrange.rs:921 — "assert_eq!(rows(&mut app), before, "{kind:?}");" |  | 6 |
| The start of arrange mode ends a drag of a border | MET | crates/mu-tui/src/arrange.rs:772 — "if let Some(Release::Moved(refused)) = self.edits.release(&self.seen.layout.layout) {"; crates/mu-tui/src/arrange.rs:773 — "self.end_edit(true);"; crates/mu-tui/tests/arrange.rs:2777 — "assert!(size.is_some_and(\|size\| size > 30), "{plan:?}");"; crates/mu-tui/tests/arrange.rs:2796 — "assert_eq!(divider(&app), 50);"; crates/mu-tui/tests/arrange.rs:2813 — "assert_eq!(mouse(&mut app, MouseEventKind::Up(left), 51, 9), []);" |  | 6 |
| The default marks skip the movement letters | MET | crates/mu-tui/src/keymap.rs:466 — ".filter(\|letter\| *letter != 'w' && MOVES.iter().all(\|(each, _, _)\| each != letter));"; crates/mu-tui/tests/keymap.rs:153 — "[key_of("arrange-pick-18"), key_of("arrange-pick-19")],"; crates/mu-tui/tests/keymap.rs:114 — ""arrange-pick-22","; crates/mu-tui/tests/arrange.rs:1910 — "assert!(row.starts_with(" I editor"), "{row}");"; crates/mu-tui/tests/arrange.rs:1885 — "assert!(row.starts_with(" ARRANGE"), "{row}");" |  | 6 |
| The last row of arrange mode names the state and its keys | MET | crates/mu-tui/src/arrange_view.rs:471 — "return (format!("ARRANGE {}", scene.name), parts);"; crates/mu-tui/src/arrange_view.rs:497 — "let output = scene.layout.holds(BlockKind::Output, id);"; crates/mu-tui/tests/arrange.rs:1741 — "assert_eq!(last_row(&mut app), NO_PICK);"; crates/mu-tui/tests/arrange.rs:1751 — "" C notices  h/j/k/l move · , name · . shows · </> size · - hide · esc drop""; crates/mu-tui/tests/arrange.rs:1762 — "" D editor → B main  h/j/k/l side · = stack · esc drop""; crates/mu-tui/tests/arrange.rs:1772 — "assert!(row.contains("left/j/k/l move"), "{row}");" |  | 6 |
| The last row shows the undo, the list of blocks and a refused change | MET | crates/mu-tui/src/arrange_view.rs:459 — "mode.undoes()"; crates/mu-tui/src/arrange_view.rs:446 — "return ("ADD".to_owned(), parts);"; crates/mu-tui/src/arrange_view.rs:495 — "Pick::New(..) => vec![onto, drop],"; crates/mu-tui/src/view.rs:961 — "spans.push(Span::styled(row.text(), model.part(Part::NoticeWarning)));"; crates/mu-tui/tests/arrange.rs:1816 — "+ add · ctrl+z undo · w save as · ctrl+s save · esc cancel"; crates/mu-tui/tests/arrange.rs:1830 — "" ADD  C tabs · D output · E editor · F statusline · esc cancel""; crates/mu-tui/tests/arrange.rs:1839 — "assert_eq!(last_row(&mut app), " F statusline  mark onto · esc drop");"; crates/mu-tui/tests/arrange.rs:1865 — "assert_eq!(cell.fg, YELLOW, "{cell:?}");" |  | 6 |
| The last row of arrange mode fits the screen | MET | crates/mu-tui/src/arrange_view.rs:591 — "let first = parts.iter().position(\|part\| undo(part) \|\| onto(part));"; crates/mu-tui/src/arrange_view.rs:599 — "None => match parts.iter().rposition(\|part\| !part.keep) {"; crates/mu-tui/tests/arrange.rs:1971 — "" ARRANGE  ctrl+s save · esc cancel""; crates/mu-tui/tests/arrange.rs:1999 — "" ARRANGE  mark pick · + add · w save as · ctrl+s save · esc cancel""; crates/mu-tui/tests/arrange.rs:2008 — "assert_eq!(last_row_at(&mut app, 80), NO_PICK);"; crates/mu-tui/tests/arrange.rs:3476 — "row.contains("aaaa…") && row.contains("bbbb…") && row.trim_end().ends_with("esc drop")," |  | 6 |
| The marks and the last row show the keys of the arrange keymap | MET | crates/mu-tui/src/arrange.rs:248 — "pick_key(keymap, Slot::at(index)?).map(\|key\| key.to_uppercase())"; crates/mu-tui/src/arrange_view.rs:343 — ""plus" => "+".to_owned(),"; crates/mu-tui/tests/arrange.rs:970 — "" F2 ","; crates/mu-tui/tests/arrange.rs:1000 — "assert!(row.contains("s save") && !row.contains("ctrl+s"), "{row}");"; crates/mu-tui/tests/arrange.rs:1780 — "assert!(row.contains("+ add") && !row.contains("plus"), "{row}");" |  | 6 |
| A wheel step names a mark or a part that has no key | MET | crates/mu-tui/src/arrange.rs:211 — "let step = keymap.wheel_of(entry).into_iter().next()?;"; crates/mu-tui/src/arrange_view.rs:373 — "(!keys.is_empty()).then(\|\| RowPart {"; crates/mu-tui/tests/arrange.rs:1593 — "assert!(rows[0].contains(" WHEEL-UP "), "{rows:#?}");"; crates/mu-tui/tests/arrange.rs:1788 — "assert!(row.contains("wheel-down save"), "{row}");" |  | 6 |
| A new layout with a taken name waits for a confirmation | MET | crates/mu-server/src/store.rs:1825 — "(None, Some(found)) => Some(ConflictKind::Exists(found)),"; crates/mu-model/src/server.rs:467 — ""a layout named {name} exists. Do the same again to replace it, or use /layout-save <name>""; crates/mu-model/src/server.rs:485 — "state.layouts.restore();"; crates/mu-cli/tests/client.rs:2737 — "assert_eq!(place_of(config.path(), "laptop"), BARE);"; crates/mu-cli/tests/client.rs:2772 — "assert_eq!(place_of(config.path(), "evening"), BARE);"; crates/mu-model/tests/layout_writes.rs:508 — "assert_eq!((snapshot.edit, snapshot.layout.layout), (None, before));"; crates/mu-model/tests/layout_writes.rs:548 — "assert_eq!(rig.snapshot().layout.name, "default");"; crates/mu-model/tests/layout_writes.rs:653 — "assert_eq!(warnings(&rig), [""; 0]);"; crates/mu-server/tests/store.rs:1248 — "assert!(!dir.path().join("clients/devices/laptop.toml").exists());" |  | 6 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| No key leaves the mode | crates/mu-cli/tests/client.rs: no_key_leaves_the_mode | covered | pass | 6 |
| One key is enough | crates/mu-cli/tests/client.rs: one_key_is_enough | covered | pass | 6 |
| A wheel step is enough | crates/mu-cli/tests/client.rs: a_wheel_step_is_enough | covered | pass | 6 |
| The layer stays good | crates/mu-cli/tests/config_store.rs: the_layer_stays_good | covered | pass | 6 |
| A new configuration with a good keymap | crates/mu-cli/tests/client.rs: a_new_configuration_with_a_good_keymap | covered | pass | 6 |
| The lines stay | crates/mu-model/tests/rename.rs: the_lines_stay; crates/mu-tui/tests/arrange.rs: the_lines_stay | covered | pass | 6 |
| The text stays | crates/mu-tui/tests/arrange.rs: the_text_stays | covered | pass | 6 |
| A failed save | crates/mu-model/tests/rename.rs: a_failed_save_gives_the_lines_back | covered | pass | 6 |
| Esc in the mode | crates/mu-tui/tests/arrange.rs: esc_in_the_mode | covered | pass | 6 |
| A tab stays | crates/mu-model/tests/rename.rs: a_tab_stays_over_a_rename_and_its_undo | covered | pass | 6 |
| The front of a stack | crates/mu-model/tests/rename.rs: the_front_of_a_stack_stays | covered | pass | 6 |
| A second client | crates/mu-model/tests/rename.rs: a_second_client_follows_a_rename | covered | pass | 6 |
| Two renames in one save | crates/mu-model/tests/rename.rs: a_second_client_follows_two_renames_of_one_save | covered | pass | 6 |
| From the shell | crates/mu-cli/tests/client.rs: a_rename_from_the_shell | covered | pass | 6 |
| A later save with no rename | crates/mu-model/tests/rename.rs: a_later_save_with_no_rename_keeps_the_lines | covered | pass | 6 |
| A layout that the client did not show | crates/mu-model/tests/rename.rs: a_layout_that_the_client_did_not_show_moves_no_pane | covered | pass | 6 |
| A new layout drops the tabs | crates/mu-model/tests/seen.rs: a_new_layout_drops_the_tabs | covered | pass | 6 |
| A new client makes the tabs from the journal | crates/mu-cli/tests/client.rs: a_new_client_makes_the_tabs_from_the_journal | covered | pass | 6 |
| The renames come back | crates/mu-cli/tests/config_store.rs: the_renames_come_back | covered | pass | 6 |
| A bad id | crates/mu-cli/tests/config_store.rs: a_bad_id | covered | pass | 6 |
| A server restart | crates/mu-cli/tests/config_store.rs: a_server_restart | covered | pass | 6 |
| The limit of one save | crates/mu-cli/tests/config_store.rs: the_limit_of_one_save | covered | pass | 6 |
| The oldest step goes | crates/mu-cli/tests/config_store.rs: the_oldest_step_goes | covered | pass | 6 |
| Rename from the shell | crates/mu-cli/tests/layout.rs: rename_from_the_shell | covered | pass | 6 |
| A taken name | crates/mu-cli/tests/layout.rs: a_rename_to_a_taken_name | covered | pass | 6 |
| The keys of an entry | crates/mu-tui/tests/update.rs: the_keys_of_an_entry; crates/mu-tui/tests/app.rs: the_help_lists_a_default_sequence | covered | pass | 6 |
| The keys of an arrange entry | crates/mu-tui/tests/app.rs: the_help_lists_the_keys_of_arrange_mode | covered | pass | 6 |
| The keys of a layer | crates/mu-cli/tests/client.rs: the_keys_of_a_layer | covered | pass | 6 |
| A removed key does not show | crates/mu-cli/tests/client.rs: a_removed_key_does_not_show | covered | pass | 6 |
| The leader opens the help | crates/mu-tui/tests/app.rs: the_leader_opens_the_help | covered | pass | 6 |
| The leader starts arrange mode | crates/mu-tui/tests/arrange.rs: the_leader_starts_arrange_mode | covered | pass | 6 |
| Each default key of an entry still works | crates/mu-tui/tests/app.rs: each_default_chord_still_works | covered | pass | 6 |
| The leader opens a quote | crates/mu-tui/tests/app.rs: the_leader_opens_a_quote | covered | pass | 6 |
| The leader stops a send | crates/mu-tui/tests/app.rs: the_leader_stops_a_send | covered | pass | 6 |
| The leader changes the world | crates/mu-tui/tests/app.rs: the_leader_changes_the_world | covered | pass | 6 |
| The old focus letter does nothing | crates/mu-tui/tests/app.rs: the_old_focus_letter_does_nothing | covered | pass | 6 |
| The leader steps a tab | crates/mu-tui/tests/update.rs: the_leader_steps_a_tab | covered | pass | 6 |
| The anchors follow | crates/mu-model/tests/commands.rs: block_rename_moves_the_anchors | covered | pass | 6 |
| The table goes with the name | crates/mu-config/tests/rename.rs: the_table_goes_with_the_name; crates/mu-model/tests/commands.rs: block_rename_moves_the_table | covered | pass | 6 |
| An editor | crates/mu-model/tests/commands.rs: block_rename_renames_an_editor | covered | pass | 6 |
| A hidden block | crates/mu-model/tests/commands.rs: block_rename_of_a_hidden_block_changes_nothing | covered | pass | 6 |
| A name that mu gave | crates/mu-config/tests/rename.rs: a_name_that_mu_gave; crates/mu-config/tests/stream.rs: the_default_is_the_id | covered | pass | 6 |
| A name that the player chose | crates/mu-config/tests/rename.rs: a_name_that_the_player_chose | covered | pass | 6 |
| The output main | crates/mu-config/tests/rename.rs: the_output_main | covered | pass | 6 |
| A block with no table | crates/mu-config/tests/rename.rs: a_block_with_no_table; crates/mu-model/tests/commands.rs: block_rename_onto_a_leftover_table_says_so | covered | pass | 6 |
| A block with a table | crates/mu-config/tests/rename.rs: a_block_with_a_table; crates/mu-model/tests/commands.rs: block_rename_onto_a_leftover_table_says_so | covered | pass | 6 |
| A chosen name onto a leftover | crates/mu-config/tests/rename.rs: a_chosen_name_onto_a_leftover; crates/mu-model/tests/commands.rs: block_rename_onto_a_leftover_table_says_so | covered | pass | 6 |
| The output main onto a leftover | crates/mu-config/tests/rename.rs: the_output_main_onto_a_leftover | covered | pass | 6 |
| A taken name | crates/mu-model/tests/commands.rs: a_bad_or_taken_name_renames_nothing | covered | pass | 6 |
| A word of the sentences | crates/mu-model/tests/commands.rs: a_bad_or_taken_name_renames_nothing | covered | pass | 6 |
| A main with worlds | crates/mu-model/tests/commands.rs: a_main_with_worlds_keeps_its_name | covered | pass | 6 |
| The same name | crates/mu-model/tests/commands.rs: the_same_name_saves_nothing | covered | pass | 6 |
| The same name that the player chose | crates/mu-model/tests/commands.rs: the_same_name_saves_nothing | covered | pass | 6 |
| Name a pane | crates/mu-tui/tests/arrange.rs: name_a_pane | covered | pass | 6 |
| Undo | crates/mu-tui/tests/arrange.rs: undo_takes_the_name_back | covered | pass | 6 |
| A taken name keeps the line | crates/mu-tui/tests/arrange.rs: a_taken_name_keeps_the_line | covered | pass | 6 |
| Point a pane at the channels | crates/mu-tui/tests/arrange.rs: point_a_pane_at_the_channels | covered | pass | 6 |
| An empty text | crates/mu-tui/tests/arrange.rs: an_empty_text | covered | pass | 6 |
| An editor | crates/mu-tui/tests/arrange.rs: an_editor_shows_no_streams | covered | pass | 6 |
| Complete a stream | crates/mu-tui/tests/arrange.rs: complete_a_stream | covered | pass | 6 |
| No internal stream | crates/mu-model/tests/streams.rs: the_snapshot_names_each_stream_seen_with_no_internal_one | covered | pass | 6 |
| The oldest goes | crates/mu-model/tests/streams.rs: the_stream_seen_longest_ago_goes | covered | pass | 6 |
| Letters are text | crates/mu-tui/tests/arrange.rs: letters_are_text_in_the_name_line | covered | pass | 6 |
| Esc closes the line | crates/mu-tui/tests/arrange.rs: esc_closes_the_line | covered | pass | 6 |
| Save from the line | crates/mu-tui/tests/arrange.rs: save_from_the_line | covered | pass | 6 |
| A refused text with the save key | crates/mu-tui/tests/arrange.rs: a_refused_text_with_the_save_key | covered | pass | 6 |
| A bound letter is text | crates/mu-tui/tests/arrange.rs: a_bound_letter_is_text | covered | pass | 6 |
| Enter bound to save | crates/mu-tui/tests/arrange.rs: enter_bound_to_save | covered | pass | 6 |
| Add and name | crates/mu-tui/tests/arrange.rs: add_and_name | covered | pass | 6 |
| Name before the place | crates/mu-tui/tests/arrange.rs: name_before_the_place | covered | pass | 6 |
| The built-in layout | crates/mu-tui/tests/arrange.rs: the_built_in_layout | covered | pass | 6 |
| A narrow screen | crates/mu-tui/tests/arrange.rs: a_long_name_on_a_narrow_screen | covered | pass | 6 |
| Save as | crates/mu-cli/tests/client.rs: save_as_from_arrange_mode; crates/mu-tui/tests/arrange.rs: save_as_ends_the_mode | covered | pass | 6 |
| A built-in name | crates/mu-tui/tests/arrange.rs: a_built_in_name | covered | pass | 6 |
| A taken name | crates/mu-tui/tests/arrange.rs: a_taken_layout_name_keeps_the_line | covered | pass | 6 |
| A save with no change | crates/mu-tui/tests/arrange.rs: ctrl_s_with_no_change_saves_nothing | covered | pass | 6 |
| Esc restores | crates/mu-tui/tests/arrange.rs: esc_restores | covered | pass | 6 |
| Enter does not save | crates/mu-tui/tests/arrange.rs: enter_does_not_save | covered | pass | 6 |
| A drag of a divider in the mode | crates/mu-tui/tests/arrange.rs: a_drag_of_a_divider_in_the_mode | covered | pass | 6 |
| A save keeps the new size | crates/mu-tui/tests/arrange.rs: ctrl_s_saves_the_new_size | covered | pass | 6 |
| Undo takes the drag back | crates/mu-tui/tests/arrange.rs: undo_takes_the_drag_back | covered | pass | 6 |
| Esc restores the size | crates/mu-tui/tests/arrange.rs: esc_restores_the_size | covered | pass | 6 |
| The rule under the mouse in the mode | crates/mu-tui/tests/arrange.rs: the_rule_under_the_mouse_in_the_mode | covered | pass | 6 |
| A save during a drag | crates/mu-tui/tests/arrange.rs: ctrl_s_during_a_drag | covered | pass | 6 |
| Esc during a drag | crates/mu-tui/tests/arrange.rs: esc_during_a_drag | covered | pass | 6 |
| Arrange mode writes the plan again | crates/mu-tui/tests/arrange.rs: a_change_that_writes_the_plan_again_gives_a_notice_at_the_save | covered | pass | 6 |
| A resize changes one line | crates/mu-tui/tests/app.rs: a_resize_changes_one_line | covered | pass | 6 |
| A hide of an anchor writes the plan again | crates/mu-tui/tests/app.rs: a_hide_of_an_anchor_shows_a_notice | covered | pass | 6 |
| A rewrite keeps the quiet line | crates/mu-tui/tests/update.rs: a_rewrite_keeps_the_quiet_streams_and_the_tables | covered | pass | 6 |
| A moved block goes before the quiet line | crates/mu-config/tests/layout.rs: a_move_to_a_later_anchor_goes_to_the_end | covered | pass | 6 |
| The letters | crates/mu-tui/tests/arrange.rs: the_letters | covered | pass | 6 |
| Typing in arrange mode | crates/mu-tui/tests/arrange.rs: typing_in_arrange_mode | covered | pass | 6 |
| A command that changes nothing | crates/mu-tui/tests/app.rs: a_command_that_changes_nothing | covered | pass | 6 |
| A drag back to its start | crates/mu-tui/tests/app.rs: a_drag_back_to_its_start | covered | pass | 6 |
| A save from a built-in layout | crates/mu-cli/tests/client.rs: a_save_from_a_built_in_layout | covered | pass | 6 |
| A save to a player layout | crates/mu-cli/tests/client.rs: a_save_to_a_player_layout | covered | pass | 6 |
| A second client gets the change | crates/mu-cli/tests/client.rs: a_second_client_gets_the_change | covered | pass | 6 |
| Ctrl+C quits in arrange mode | crates/mu-tui/tests/arrange.rs: ctrl_c_quits_in_arrange_mode | covered | pass | 6 |
| Ctrl+D quits in arrange mode | crates/mu-tui/tests/arrange.rs: ctrl_d_quits_in_arrange_mode | covered | pass | 6 |
| Another key cancels a quit in arrange mode | crates/mu-tui/tests/arrange.rs: another_key_cancels_a_quit_in_arrange_mode | covered | pass | 6 |
| The wheel does nothing in arrange mode | crates/mu-tui/tests/arrange.rs: the_wheel_does_nothing_in_arrange_mode | covered | pass | 6 |
| The key j places below | crates/mu-tui/tests/arrange.rs: the_key_j_places_below | covered | pass | 6 |
| An arrow key still moves | crates/mu-tui/tests/arrange.rs: an_arrow_key_still_moves | covered | pass | 6 |
| The letter w | crates/mu-tui/tests/arrange.rs: a_built_in_name | covered | pass | 6 |
| The mode starts during a drag | crates/mu-tui/tests/arrange.rs: the_mode_starts_during_a_drag | covered | pass | 6 |
| The old layout does not come back | crates/mu-tui/tests/arrange.rs: the_old_layout_does_not_come_back | covered | pass | 6 |
| A late release saves nothing | crates/mu-tui/tests/arrange.rs: a_late_release_saves_nothing | covered | pass | 6 |
| Esc after such a start | crates/mu-tui/tests/arrange.rs: esc_after_such_a_start | covered | pass | 6 |
| A movement letter is no mark | crates/mu-tui/tests/arrange.rs: a_movement_letter_is_no_mark | covered | pass | 6 |
| The mark of the eighth block | crates/mu-tui/tests/arrange.rs: the_mark_of_the_eighth_block | covered | pass | 6 |
| The two sides of w | crates/mu-tui/tests/keymap.rs: the_default_marks_skip_the_movement_letters | covered | pass | 6 |
| The row with no pick | crates/mu-tui/tests/arrange.rs: the_row_with_no_pick | covered | pass | 6 |
| The row of a pick | crates/mu-tui/tests/arrange.rs: the_row_of_a_pick | covered | pass | 6 |
| The row of a second block | crates/mu-tui/tests/arrange.rs: the_row_of_a_second_block | covered | pass | 6 |
| A removed movement letter | crates/mu-tui/tests/arrange.rs: a_removed_movement_letter | covered | pass | 6 |
| The undo part | crates/mu-tui/tests/arrange.rs: the_undo_part | covered | pass | 6 |
| The list of blocks | crates/mu-tui/tests/arrange.rs: the_list_of_blocks | covered | pass | 6 |
| A new block | crates/mu-tui/tests/arrange.rs: a_new_block | covered | pass | 6 |
| A block of the list with no key | crates/mu-tui/tests/arrange.rs: a_block_of_the_list_with_no_key | covered | pass | 6 |
| The reason of a refused change | crates/mu-tui/tests/arrange.rs: the_reason_of_a_refused_change | covered | pass | 6 |
| A narrow screen with no pick | crates/mu-tui/tests/arrange.rs: a_narrow_screen_with_no_pick | covered | pass | 6 |
| A narrow screen with a pick | crates/mu-tui/tests/arrange.rs: a_narrow_screen_with_a_pick | covered | pass | 6 |
| The row at its own width | crates/mu-tui/tests/arrange.rs: the_row_at_its_own_width | covered | pass | 6 |
| One column under the width of the row | crates/mu-tui/tests/arrange.rs: one_column_under_the_width_of_the_row | covered | pass | 6 |
| The undo part goes first | crates/mu-tui/tests/arrange.rs: the_undo_part_goes_first | covered | pass | 6 |
| A pick at 80 columns | crates/mu-tui/tests/arrange.rs: a_pick_at_80_columns | covered | pass | 6 |
| A rebound pick key moves the mark | crates/mu-tui/tests/arrange.rs: a_rebound_pick_key_moves_the_mark | covered | pass | 6 |
| The last row follows a rebind | crates/mu-tui/tests/arrange.rs: the_last_row_follows_a_rebind | covered | pass | 6 |
| The plus key | crates/mu-tui/tests/arrange.rs: the_plus_key | covered | pass | 6 |
| A pick slot bound to a wheel step | crates/mu-tui/tests/arrange.rs: a_pick_slot_bound_to_a_wheel_step | covered | pass | 6 |
| A part bound to a wheel step | crates/mu-tui/tests/arrange.rs: a_part_bound_to_a_wheel_step | covered | pass | 6 |
| A change of a built-in layout | crates/mu-cli/tests/client.rs: a_taken_name_is_replaced_by_the_same_change | covered | pass | 6 |
| A save under a taken name | crates/mu-cli/tests/client.rs: a_save_under_a_taken_name | covered | pass | 6 |
| A save under the name on the screen | crates/mu-model/tests/layout_writes.rs: a_save_under_the_name_on_the_screen_asks_nothing | covered | pass | 6 |
| The end of arrange mode | crates/mu-model/tests/layout_writes.rs: a_taken_name_ends_arrange_mode_with_a_warning | covered | pass | 6 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-config --locked` (round 6)
- exit 0: `mise run check` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_new_client_makes_the_tabs_from_the_journal)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_new_configuration_with_a_good_keymap)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_removed_key_does_not_show)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_rename_from_the_shell)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_from_a_built_in_layout)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_to_a_player_layout)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_under_a_taken_name)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_second_client_gets_the_change)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_taken_name_is_replaced_by_the_same_change)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_wheel_step_is_enough)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_key_leaves_the_mode)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=one_key_is_enough)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=save_as_from_arrange_mode)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_keys_of_a_layer)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_bad_id)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_server_restart)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_layer_stays_good)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_limit_of_one_save)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_oldest_step_goes)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_renames_come_back)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_rename_to_a_taken_name)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=rename_from_the_shell)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_move_to_a_later_anchor_goes_to_the_end)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --test rename --locked -E 'test(=a_block_with_a_table)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --test rename --locked -E 'test(=a_block_with_no_table)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --test rename --locked -E 'test(=a_chosen_name_onto_a_leftover)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --test rename --locked -E 'test(=a_name_that_mu_gave)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --test rename --locked -E 'test(=a_name_that_the_player_chose)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --test rename --locked -E 'test(=the_output_main)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --test rename --locked -E 'test(=the_output_main_onto_a_leftover)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --test rename --locked -E 'test(=the_table_goes_with_the_name)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --test stream --locked -E 'test(=the_default_is_the_id)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=a_bad_or_taken_name_renames_nothing)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=a_main_with_worlds_keeps_its_name)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=block_rename_moves_the_anchors)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=block_rename_moves_the_table)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=block_rename_of_a_hidden_block_changes_nothing)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=block_rename_onto_a_leftover_table_says_so)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=block_rename_renames_an_editor)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=the_same_name_saves_nothing)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_save_under_the_name_on_the_screen_asks_nothing)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_taken_name_ends_arrange_mode_with_a_warning)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test rename --locked -E 'test(=a_failed_save_gives_the_lines_back)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test rename --locked -E 'test(=a_later_save_with_no_rename_keeps_the_lines)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test rename --locked -E 'test(=a_layout_that_the_client_did_not_show_moves_no_pane)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test rename --locked -E 'test(=a_second_client_follows_a_rename)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test rename --locked -E 'test(=a_second_client_follows_two_renames_of_one_save)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test rename --locked -E 'test(=a_tab_stays_over_a_rename_and_its_undo)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test rename --locked -E 'test(=the_front_of_a_stack_stays)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test rename --locked -E 'test(=the_lines_stay)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_new_layout_drops_the_tabs)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test streams --locked -E 'test(=the_snapshot_names_each_stream_seen_with_no_internal_one)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test streams --locked -E 'test(=the_stream_seen_longest_ago_goes)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_command_that_changes_nothing)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_drag_back_to_its_start)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hide_of_an_anchor_shows_a_notice)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_resize_changes_one_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=each_default_chord_still_works)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_help_lists_a_default_sequence)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_help_lists_the_keys_of_arrange_mode)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_changes_the_world)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_a_quote)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_the_help)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_stops_a_send)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_old_focus_letter_does_nothing)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_block_of_the_list_with_no_key)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_bound_letter_is_text)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_built_in_name)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_change_that_writes_the_plan_again_gives_a_notice_at_the_save)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_drag_of_a_divider_in_the_mode)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_late_release_saves_nothing)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_long_name_on_a_narrow_screen)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_movement_letter_is_no_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_narrow_screen_with_a_pick)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_narrow_screen_with_no_pick)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_new_block)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_part_bound_to_a_wheel_step)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_pick_at_80_columns)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_pick_slot_bound_to_a_wheel_step)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_rebound_pick_key_moves_the_mark)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_refused_text_with_the_save_key)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_removed_movement_letter)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_taken_layout_name_keeps_the_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_taken_name_keeps_the_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=add_and_name)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_arrow_key_still_moves)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_editor_shows_no_streams)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_empty_text)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=another_key_cancels_a_quit_in_arrange_mode)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=complete_a_stream)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=ctrl_c_quits_in_arrange_mode)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=ctrl_d_quits_in_arrange_mode)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=ctrl_s_during_a_drag)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=ctrl_s_saves_the_new_size)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=ctrl_s_with_no_change_saves_nothing)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=enter_bound_to_save)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=enter_does_not_save)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=esc_after_such_a_start)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=esc_closes_the_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=esc_during_a_drag)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=esc_in_the_mode)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=esc_restores)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=esc_restores_the_size)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=letters_are_text_in_the_name_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=name_a_pane)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=name_before_the_place)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=one_column_under_the_width_of_the_row)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=point_a_pane_at_the_channels)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=save_as_ends_the_mode)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=save_from_the_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_built_in_layout)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_key_j_places_below)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_last_row_follows_a_rebind)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_leader_starts_arrange_mode)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_letters)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_lines_stay)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_list_of_blocks)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_mark_of_the_eighth_block)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_mode_starts_during_a_drag)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_old_layout_does_not_come_back)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_plus_key)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_reason_of_a_refused_change)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_at_its_own_width)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_of_a_pick)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_of_a_second_block)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_with_no_pick)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_rule_under_the_mouse_in_the_mode)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_text_stays)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_undo_part)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_undo_part_goes_first)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_wheel_does_nothing_in_arrange_mode)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=typing_in_arrange_mode)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=undo_takes_the_drag_back)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=undo_takes_the_name_back)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test keymap --locked -E 'test(=the_default_marks_skip_the_movement_letters)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_rewrite_keeps_the_quiet_streams_and_the_tables)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_keys_of_an_entry)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_leader_steps_a_tab)'` (round 6)

## Dropped

None.

## Lens notes

- verify: The read check of task 5.1 holds: guides/layouts.md says how to name a pane, how to say what it shows, that Ctrl+S saves, and how to save under a new name with w.
- verify: The read check of task 5.2 holds: guides/commands.md lists block-rename with its argument, and arrange-rename, arrange-show and arrange-save-as with their keys. It names the key of arrange-show period, the canonical key name.
- verify: The doc comment of line_key in crates/mu-tui/src/arrange.rs names the entry editor-complete. The entry is completion-accept.
- verify: unlisted-edge: the input focus and the front of a stack follow a rename only for the current world. If a rename or its put-back comes for a layout of another world, that world shows its first editor or the first block of the stack after a switch back. The text and the lines are kept.
- verify: unlisted-edge: the core keeps the last 256 swaps for the surface. One call that swaps more, such as Esc after very many renames with many worlds, would leave an editor text under another id.
- verify: If a client goes from mine to a layout that another client saved from mine with a rename, the tabs stay, although the name of the layout changed too. This follows D3, which tells a rename apart by the renames that come with it, so it lowers no grade.
- verify: I2 and I3 are enforced at the paths that design.md names, and their tests exist. The wait of a_rename_from_the_shell reads the rows of the client itself.
- verify: Read checks and the other requirements belong to the other batches. No fixed row is named for this pass, and no resolved row of prior.json was found again at its own place.
- verify: The saves of the_oldest_step_goes carry no rename, while the scenario says that each has one. keep_step limits the list without a look at the renames, so the assertion still proves the limit.
- verify: a_rename_to_a_taken_name compares the place lines of the file and not its whole text. mine.toml of this test holds no table, and the refusal returns before put_layout.
- verify: The earlier defects of rows R-27 and R-28 are gone at head: a rename to the same name returns before the write, and reload_from puts the new client part in place also with the same hash.
- verify: This batch read decisions D1 and D2 against the code of the two requirements and found no drift. It did not grade D3 to D6, which belong to the requirements of the other batches, and it left the read checks to batch 1.
- verify: the_leader_starts_arrange_mode (crates/mu-tui/tests/arrange.rs:1013), which this change did not edit, asserts only that the mode is on. The text `ctrl+s save` after Ctrl+G, L, A is proved together with the_row_with_no_pick, which starts the mode with Alt+L. One assertion on last_row in the leader test would prove the scenario alone.
- verify: The word `only` of the requirement is proved by the_guide_lists_every_default_key, which compares the whole keymap with the tables of guides/client.md. the_default_sequences_follow_the_leader compares the keymap with the constant that builds it, so it is no proof of the list.
- verify: The delta has two scenarios named `An editor` and two named `A taken name`, in different requirements, so the matrix has two rows for each of these names, in the order of the spec.
- verify: unlisted-edge: a second block that is the picked block itself (its mark pressed two times) keeps the old id after a rename from the text line, so the label names the old id until Esc or the next good change.
- verify: unlisted-edge: a character key that `[keys]` binds to `none` adds nothing to the text line of arrange mode. It reaches no other editor either.
- verify: ver-1 quotes the requirement The marks and the last row show the keys of the arrange keymap, which another batch grades. The requirement of this batch, The save key saves and Esc restores, asks only that the row names the key, and `plus` is its key name, so that grade stays MET.
- verify: Invariant I4 holds: arrange_act returns for each step but Save and Cancel while a line is open, and letters_are_text_in_the_name_line exists in crates/mu-tui/tests/arrange.rs.
- verify: The fit requirement says that each form of the row fits 80 columns. The grade reads a form as a label with its parts of keys, as the comment and the prop_assume of the_last_row_fits_each_width do. The reason of a refused change has no parts to drop and is not counted as a form.
- verify: unlisted-edge: a reason wider than the screen is cut at its right edge. A hide of the only output that shows notices, such as `c` and `-` in the sidebar layout of the scenarios, gives a reason of more than 130 columns.
- verify: unlisted-edge: at 80 columns, the line of `w` with a taken layout name of more than 40 characters cuts the reason before the word `exists`.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["design.md","D2: The save carries the renames, and the server keeps them in memory"],"For each save with renames the server keeps a step: the version before (empty for a built-in layout), the version after and the renames."] | resolved | resolved in round 3 from fixed 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  | severity? should-fix 0.63 | D2 keeps a step only for a save with renames, so one plain save after a rename breaks the walk by version. A client that takes both saves in one configuration then applies no rename. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: A rename keeps what a pane shows"],"Otherwise it SHALL write `show` with the old name, and for the old name `main` with `main` and `notices`."] | resolved | resolved in round 3 from fixed 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | pap-2: Two requirements give different results for an output with no table and a name that the player chose, when the new name has a leftover table: one writes show with the old name, the other takes the leftover. D1 names both rules and no order.; ped-2: For an output with a name that the player chose, or main, with no table, a rename onto a leftover table falls under two requirements that cannot both hold: write show with the old name, and take the leftover. The scenarios use only main-2, where the first rule does not apply. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The last row of arrange mode shows the name of the layout."] | resolved | resolved in round 3 from fixed 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | The delta leaves three standing requirements that fix the exact text of the last row, with no layout name and with enter save. The new requirement The last row names the layout cannot hold together with them. |
| R-4 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"`w` no longer picks a pane, so 21 letters pick panes, and the marks after `v` move by one letter."] | resolved | resolved in round 3 from fixed 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | The standing requirement The default marks skip the movement letters still binds 22 letters, w among them, to pick entries. The change takes w away and does not modify it. |
| R-5 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The default key of `arrange-save` is Ctrl+S, no longer Enter."] | resolved | resolved in round 3 from fixed 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  | severity? should-fix 0.61 | Three more standing scenarios need Enter as the default key of arrange-save, one of them in the capability entry-view that the proposal does not list. They fail when Ctrl+S is the default. |
| R-6 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: A placed new block stays picked"],"WHEN arrange mode places a block that was not on the screen, that block SHALL stay picked."] | resolved | resolved in round 3 from fixed 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | The map gives D4 to A placed new block stays picked and The last row names the layout, but D4 decides only the text line. Today each good change ends the pick, so the first requirement needs a decision that is not there. |
| R-7 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Requirement: Other clients follow a rename"],"the client SHALL apply each one that it has not applied, in their order, as for its own rename"] | resolved | resolved in round 3 from fixed 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | A save with no rename after a save with one breaks the path of versions, so a client that gets only the newest configuration applies no rename and shows an empty pane. D2 keeps a step only for a save with renames, and the watch gives only the latest state. |
| R-8 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: The default keys of arrange mode"],"`,` `rename`, `.` `show`, `w` `save-as`, `=` `stack`"] | resolved | resolved in round 3 from fixed 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | The change takes `w` from the pick entries, but the requirement "The default marks skip the movement letters" is not in the delta. It still binds 22 letters to arrange-pick-1 to arrange-pick-22, and an existing test holds z on slot 22. |
| R-9 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: The last row names the layout"],"The last row of arrange mode SHALL show the name of the layout on the screen after `ARRANGE`."] | resolved | resolved in round 3 from fixed 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | The requirements that fix the text of the last row stay unchanged and contradict the new label and save key. Their scenarios ask for ` ARRANGE  mark pick` and `enter save`, and two rebind scenarios unbind only Enter, so Ctrl+S would still be the first key of save. |
| R-10 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: A text line of arrange mode is one editor of one row"],"an `EditorState`, as the search view does"] | resolved | resolved in round 3 from fixed 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | D4 and Reuse say that the search view holds an EditorState. It holds a plain String that takes text only at its end, so a text line built after it gives the editor entries nothing to edit. |
| R-11 | 1 | 5 | should-fix | in-change | drift | ["artifact",["specs/config-store/spec.md","Requirement: The server passes the renames of a save"],"`SaveLayout` SHALL take an optional list of renames, each an old and a new block id, at most 64."] | resolved | resolved in round 5 from fixed 061d5788a66d3df1cebab1e64c3f7901073cf197 | 4 |  |  | No scenario, decision or task handles the limits of the list of renames. A session of arrange mode has no limit of steps, so its save can carry 65 renames, and nothing says if the client joins them or the server refuses the save and the player loses the session. The 33rd save has no test either. |
| R-12 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/layout-editing/spec.md","Requirement: The text line of arrange mode takes the text keys"],"each key that types a character SHALL add it to the line"] | resolved | resolved in round 3 from fixed 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | A letter that the player bound to arrange-save or arrange-cancel is a step and a character at the same time. By D4 it saves or closes the line, so the player cannot type it in a name. The spec and a test already use `s` as the save key, and the test of I4 uses only the default keys. |
| R-13 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Requirement: A renamed block keeps its lines"],"its panes SHALL keep their lines, unfinished line and tabs under the new name"] | resolved | resolved in round 3 from fixed 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | Nothing keeps the tabs of a renamed pane. The core drops each tab with its lines when the layout gets a new id, and a rename gives a new id, so a swap of keys does not save them. The main spec still asks for that drop, and no scenario of the change tests a tab or an unfinished line. |
| R-14 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I1: A rename keeps the shape of the screen."] | resolved | resolved in round 3 from fixed 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | The block in front of a stack is stored by block id, and no decision moves it. After a rename of the front block or of the first block of a stack, the stack shows its first block again, so the renamed pane goes out of sight. The test of I1 compares solved panes, which hold no front, so it passes. |
| R-15 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The save carries the renames, and the server keeps them in memory"],"the version before (empty for a built-in layout), the version after and the renames"] | resolved | resolved in round 3 from fixed 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | The empty version is the null case of the path, and no test holds it. A new layout has the empty version before it, and a client that never held that layout has no version for it either. So a client that goes from `mine` to it for the first time applies its old renames and moves the lines of the `main-2` of `mine` away. |
| R-16 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Requirement: A bad or taken name renames nothing"],"A new name that is the old name, also in another case, SHALL change nothing with no notice."] | resolved | resolved in round 3 from fixed 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  | severity? suggestion 0.61 | The scenario "The same name" uses `main-2`, the one kind of name for which a rename writes no `show`. The input that can fail is a name that the player chose, or `main`, with no `show`: `/block-rename notices NOTICES` writes `show = ["notices"]` and saves, and the planned test still passes. |
| R-17 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D4: A text line of arrange mode is one editor of one row"],"The state of arrange mode gets an optional text line with its kind (name, show, layout name) and an `EditorState`, as the search view does."] | resolved | resolved in round 3 from fixed 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | D4 and Reuse name the search view as the pattern for an EditorState text line, but it holds a String. The editor entries act only on model.pose(), and no task reuses that dispatch for the line. |
| R-18 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D1: The rename is one change of the layout"],"An id is a name that mu gave if the block is an output and the id is `main-` and a number from 2."] | resolved | resolved in round 3 from fixed 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | D1 in mu-config states the form of a name that mu gave (main-<n> from 2) a second time. addable in mu-tui builds that form, and the plan does not share the two. |
| R-19 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D1: The rename is one change of the layout"],"It writes `show` for a name that the player chose (`main` gets `main` and `notices`)"] | resolved | resolved in round 3 from fixed 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | D1 writes `main` and `notices` as the show of a renamed main, a second copy of the default-show rule that OutputTable::takes holds. |
| R-20 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D1: The rename is one change of the layout"],"`Changed` says whether a leftover table was taken or replaced, and the caller turns that into the notice."] | resolved | resolved in round 3 from fixed 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  | severity? suggestion 0.65 | D1 leaves the leftover-table notice to each caller (client command, arrange mode, mu layout verb), so its text gets several copies. The rewrite notice uses one shared constant. |
| R-21 | 1 | 3 | should-fix | in-change | drift | ["artifact",["tasks.md","4. Arrange mode"],"Add the `show` line with its list and Tab, and the save-as line."] | resolved | resolved in round 3 from fixed 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | The Tab completion of the `.` line names no matcher, in Reuse, D4, D5 or task 4.3. mu has one rank for completion, palette and history search, which the line should use. |
| R-22 | 3 | 4 | blocker | in-change | wrong-behaviour | ["path","crates/mu-model/src/server.rs",483] | resolved | resolved in round 4 from fixed c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  |  | A refused save under a new name does not give the lines back. The renames wait under the old layout name, but the refusal looks them up under the new name that save_as put on the screen. So /block-rename main game on the built-in default, with a layout laptop on the server, restores default with an empty main, and the lines stay under the hidden id game. The save-as of arrange mode after a rename has the same fault. |
| R-23 | 3 | 5 | blocker | in-change | wrong-behaviour | ["path","crates/mu-model/src/state/renames.rs",188] | resolved | resolved in round 5 from fixed 061d5788a66d3df1cebab1e64c3f7901073cf197 | 4 |  | severity? should-fix 0.69 | A rename swaps the panes of every world whose layout has the name, but the changed layout goes only to the choice of the current world. With entries of [world-layouts] that give mine to two worlds, the other world still routes to main-2 during arrange mode while its old pane is under channels. Its new lines go to a second pane, which no block shows after the save or after Esc. After a save under a new name, the other world keeps main-2, and all its old lines are hidden. |
| R-24 | 3 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-model/src/configure.rs",96] | resolved | resolved in round 4 from fixed c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  | severity? should-fix 0.63 | A client that showed mine, went to another layout and comes back does not follow a rename that another client saved in between. The client still holds the old version of mine, and the steps lead from it to the new one, but the filter drops the held version when the name on the screen changes. The pane of channels is then empty, and the lines stay under main-2. |
| R-25 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-model/tests/rename.rs",229] | resolved | resolved in round 4 from fixed c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  | severity? should-fix 0.60 | a_layout_that_the_client_did_not_show_moves_no_pane passes with the check of started_from removed. The step renames main to game, and the test looks only at main-2, which that swap never touches. The pane of main, which would lose its lines, has no assertion. |
| R-26 | 3 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I3: A client applies each rename of a step one time. Enforced: `crates/mu-model/src/layouts.rs`."] | resolved | resolved in round 4 from fixed c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  | severity? should-fix 0.73 | ver-2.5: I3 names crates/mu-model/src/layouts.rs as the place that applies each rename of a step one time. That file applies no step of a configuration. The check is in path of crates/mu-model/src/state/renames.rs, which stops at the held version, and crates/mu-model/src/configure.rs calls it.; ver-6.3: I3 names `crates/mu-model/src/layouts.rs` as the place that applies each rename one time. That file only picks the renames that a save sends. The check that skips a step the client already holds is `path` in `state/renames.rs`, which `configure.rs` calls. |
| R-27 | 3 | 4 | blocker | in-change | wrong-behaviour | ["path","crates/mu-server/src/store.rs",2170] | resolved | resolved in round 4 from fixed c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  | severity? should-fix 0.77 | mu layout block-rename with the name that the block has, also in another case, still writes. On the built-in layout `default`, `block-rename default main MAIN` makes a new layout file and sets it as the layout of the device. On a player layout it writes the file again and drops comments. The client saves nothing for the same rename. |
| R-28 | 3 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-server/src/store.rs",1680] | resolved | resolved in round 4 from fixed c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  | scope? beyond-scope 0.80; severity? should-fix 0.72 | A save or edit that writes the same bytes keeps a step in the store, but GetClientConfig does not give it. The reload replaces the served client part only when the store hash differs, and the hash does not count the steps. The step shows only after a later write changes a file under clients/. |
| R-29 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/arrange.rs",3346] | resolved | resolved in round 4 from fixed c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  |  | The test of the scenario "An empty text" never looks at `show`. It compares `Layout::lines`, which holds only the place lines and no table, so it passes when an empty text is refused or leaves `show = ["pages"]`. |
| R-30 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/arrange.rs",2031] | resolved | resolved in round 4 from fixed c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  | severity? should-fix 0.73 | `enter_does_not_save` passes with the message of an unbound Enter removed. After `a-` no block is picked, so the usual last row already holds the part `ctrl+s save`, and `contains("ctrl+s")` is true without the message. No other test asserts the message. |
| R-31 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: The last row of arrange mode fits the screen"],"With the default keys, each form of the row SHALL fit a screen of 80 columns."] | resolved | resolved in round 4 from fixed c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  | severity? should-fix 0.68 | With a second block picked, the label holds two whole ids of up to 64 characters and the fit never shortens it. Two ids of 40 characters give a row of 98 columns at 80 columns with the default keys, so `esc drop` is cut off the screen. The delta removed the limit `and a built-in layout` of the main spec, so the sentence now covers this layout. |
| R-32 | 3 | 4 | should-fix | in-change | wrong-behaviour | ["path","docs/src/content/docs/guides/layouts.md",437] | resolved | resolved in round 4 from fixed c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  |  | The layouts guide says that a renamed output keeps its streams, right after the example `/block-rename main-2 channels`. The code leaves `show` unset for a name that mu gave, so that pane then shows the stream `channels` and no longer `main-2`. |
| R-33 | 3 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A renamed block keeps its lines"] | fixed | 565e3bea896b34d7cd51b8fd023c4efa99c10d01 | 6 |  |  | the requirement 'A renamed block keeps its lines' is PARTIAL: The code breaks "WHEN the old layout comes back, after an undo, `arrange-cancel` or a failed save, they SHALL go back too". Input: /block-rename main game on the built-in default while the server has a layout laptop. The save is refused, default comes back, and main is empty (ver-1). It also breaks "its panes SHALL keep their lines" for a second world with an entry of the same layout, whose lines during arrange mode go to a pane that no block shows (ver-2). The six scenarios hold and have tests. |
| R-34 | 3 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Other clients follow a rename"] | fixed | 565e3bea896b34d7cd51b8fd023c4efa99c10d01 | 6 |  |  | the requirement 'Other clients follow a rename' is PARTIAL: The code breaks "the client SHALL apply each one that it has not applied". Input: a client showed mine at v1, uses theirs, another client renames main-2 to channels in mine, and the first client uses mine again. It applies no rename, and channels is empty (ver-3). The test of the scenario "A layout that the client did not show" also passes with the check removed (ver-4). |
| R-35 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The server passes the renames of a save"] | resolved | resolved in round 4 from fixed c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  |  | the requirement 'The server passes the renames of a save' is PARTIAL: The five scenarios hold and have tests. The sentence "The server SHALL keep a step for each of the last 32 saves and edits of each layout in memory, also one with no rename, and `GetClientConfig` SHALL give them with the layout" does not hold for a save of `mine` with the plan that its file holds: GetClientConfig gives no step for that save, because the store hash stays the same (ver-2). |
| R-36 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"mu layout block-rename renames a block"] | resolved | resolved in round 4 from fixed c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  |  | the requirement 'mu layout block-rename renames a block' is PARTIAL: The two scenarios hold and have tests, and the leftover line goes to stderr. The sentence "The server SHALL apply it with the rules of `/block-rename`" does not hold for the same name: those rules say that it changes nothing, but `mu layout block-rename default main MAIN` writes a new layout file and sets the layout of the device (ver-1). |
| R-37 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Arrange mode sets what a pane shows"] | resolved | resolved in round 4 from fixed c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  |  | the requirement 'Arrange mode sets what a pane shows' is PARTIAL: The code holds. The only test of the scenario "An empty text" compares the place lines, which hold no table, so it passes with `show = ["pages"]` still set (ver-1). |
| R-38 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The save key saves and Esc restores"] | resolved | resolved in round 4 from fixed c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  |  | the requirement 'The save key saves and Esc restores' is PARTIAL: The code holds. The only test of the scenario "Enter does not save" checks the last row for `ctrl+s`, which the usual row with no pick also holds, so it passes with the message of Enter removed (ver-2). |
| R-39 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The last row of arrange mode fits the screen"] | resolved | resolved in round 4 from fixed c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  |  | the requirement 'The last row of arrange mode fits the screen' is PARTIAL: The sentence `With the default keys, each form of the row SHALL fit a screen of 80 columns.` does not hold for a layout with two outputs whose ids have 40 characters each. With one picked and the other as the second block, the row takes 98 columns and `esc drop` is off the screen. Each scenario holds and has a test. See ver-1. |
| R-40 | 4 | 5 | blocker | in-change | wrong-behaviour | ["path","crates/mu-model/src/state/layout_set.rs",403] | resolved | resolved in round 5 from fixed 061d5788a66d3df1cebab1e64c3f7901073cf197 | 4 |  |  | took_renames drops the first count renames of each owner, but the owners can hold lists of different lengths. Two worlds have entries of mine. In the first, the user renames main-2 to channels in arrange mode and leaves with Esc. In the second, the user runs /block-rename main-2 x. The save carries 3 renames, and the first world then holds 5 records, so 2 stay after the server took the save. The next configuration takes those 2 back, moves the pane of the first world from x to channels, and hides its lines. |
| R-41 | 6 | 6 | blocker | in-change | wrong-behaviour | ["path","crates/mu-model/src/state/renames.rs",144] | fixed | 565e3bea896b34d7cd51b8fd023c4efa99c10d01 | 6 |  |  | A rename skips the panes of a world that left the list, because owners() takes only the shown worlds. Two worlds use mine, and alpha/aria leaves the list. After a rename of main-2 to channels in beta/bryn, or a followed rename of another client, alpha/aria comes back with an empty pane channels, and its lines stay under main-2, which no block shows. The same gap hits arrange mode: if the current world leaves the list after a rename in the mode, the old layout comes back, but the panes of that world stay swapped. |
| R-42 | 6 | 6 | blocker | in-change | wrong-behaviour | ["path","crates/mu-model/src/configure.rs",95] | fixed | 565e3bea896b34d7cd51b8fd023c4efa99c10d01 | 6 |  | severity? should-fix 0.76 | The client holds one version of a layout for all worlds, so a world that returns to the layout can miss a rename that another world already took. ARIA and BRYN have entries of mine at v1. BRYN goes to theirs, main-2 is renamed to channels in mine while ARIA shows it, and BRYN goes back to mine. The held version is then v2, the path is empty, and BRYN shows an empty pane channels, with its lines under main-2. With one world, the same return works. |
| R-43 | 6 | 6 | blocker | in-change | wrong-behaviour | ["path","crates/mu-tui/src/arrange.rs",817] | fixed | 565e3bea896b34d7cd51b8fd023c4efa99c10d01 | 6 |  | severity? should-fix 0.72 | The new message of an unbound Enter shows the raw key name, so the last row can name the key `plus` as `plus`. With `"plus" = "arrange-save"` and `"ctrl+s" = "none"` in `[keys.arrange]`, Enter in arrange mode shows `press plus to save`, while the usual row shows `+ save`. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261221-201536.288.yaml | 1d699616b6943c4dcec3d783a8b9ef255b5d740d | sha256:aadc3491d21a204d898d4cb005b5f2fe3f64a0d9a30733bbdad74ba3884aefba |
| .changes/unreleased/Changed-20261221-121306.852.yaml | 2a25d608f02e8f4da3c65eda691fcdc7f2abcfd5 | sha256:4b870c1cae8550eedc6b9ef0dc43804d42b5a049283d63538adc26ef4ad56c8c |
| .changes/unreleased/Changed-20261221-201535.243.yaml | 5ed7b9ef1d4b2f0ef0649a69dcb0adc7ce6469c4 | sha256:d1298861cae9ea335054e416b78bf7f7d6033b022991084d58973627afb595f4 |
| architecture/views.c4 | 2cd23af45982f4f893e56f8240c7425e647fc41b | sha256:46f098a7e80a462280a2a8c459e1117cf6ee8cde885071f184ee1bc1ada5e6ec |
| crates/mu-cli/src/layout_verb.rs | 74645225e2544a70614100925ec76d3d930eb3b5 | sha256:988e4b76d192de46bae864b2ceb1d4a4c8ad9a03892be722f03c47147ca4211b |
| crates/mu-cli/tests/client.rs | 390b56ec4bbdf909f20e504ce9e02f1bc9c1e540 | sha256:1d706126637247e95b5e72981b46328e2edd80121c4a35e63f1ccb4d157d521d |
| crates/mu-cli/tests/client_library.rs | 891268af9757ce75e1b077929c0e23111b0d5894 | sha256:2b55785a1593fb2f687536e743f4dd0e04c4aaa48a1378caba2608b9e917eef0 |
| crates/mu-cli/tests/config_store.rs | 6d57a741167a7c7d45320bce6f62be8a18d860c9 | sha256:5c6fa21c809bf1900b783ae60879dbf0d99e5fd3e8270caa49138ed6940e5b96 |
| crates/mu-cli/tests/layout.rs | 9af6c72bd96507dfe958494f3d7d749f4dfb1c61 | sha256:d321eefca3a96328c26057035c26ab65b1235711809d9f2bd93669712aa85dd4 |
| crates/mu-client/src/client.rs | 76de28acc6d08cbefe270b73894be27c49b12f06 | sha256:fbd807fcfdbdcc5c54790f2027c45461b035503fc1015c8deb80c0cd02bbeacb |
| crates/mu-client/src/lib.rs | bc1114a948eb769d4ae1f8f9362fc960739aaba3 | sha256:ff6d87ad7a40e34a6b33913fbd7d0073bbd9b85bbcdef1a0dd82b2730317a0a1 |
| crates/mu-config/src/entries.rs | 36802630ae49ff989d09053997858ed5c6433f07 | sha256:3230bc4b19ed290197e40d73ed595c97106714785f7195e1f383432f750444f4 |
| crates/mu-config/src/layout/change.rs | a31edb7a1d36c5d7a8905f675e9f3e3de4f770e6 | sha256:a18fcf8bd75d7e57053f78af3a948a2fb96315a1cfe2be673e8d0f91802f94e1 |
| crates/mu-config/src/layout/mod.rs | f217bd31d8cc35dcdf892d853eb4b908efcd569b | sha256:58eeb82275d7b889d80101e664c954b0e573bc2d7e5f0b7f9d55731719f17a00 |
| crates/mu-config/src/layout/table.rs | 51b705d6f291707a0a7b26beacb5f94057cb66d1 | sha256:cfe19562cc902c73da6b093561081f3ee2f1739ad241fe2c94835ed67a6939cb |
| crates/mu-config/tests/rename.rs | 3d14dac7e8a7887c4b28a2c7366473cab4ba7d95 | sha256:7bf4b2fca9744a89dfcf227e907c904474cf2a88e499f91c86129fdaa3093431 |
| crates/mu-model/src/calls.rs | 301f104f8f4448ea12857a41e1b720d97a578814 | sha256:b3a21210b76eb94b2177b9c6960067d5a002775d102a86197baabd38e5e8f512 |
| crates/mu-model/src/commands.rs | c3a5a54bc7b5e90207569cbfbcc4863d159ba9ad | sha256:fe4b1236c7f1e462373f5df6cfc863365cc5903c21963cedee1f4c616d0dd2fd |
| crates/mu-model/src/configure.rs | cd6ba68f737fc379221111820a7a7af03d985a25 | sha256:abf7a04fa222b206c2a753436f095201dbc2e0b79b07b07b6f41d80b1d32bc36 |
| crates/mu-model/src/core.rs | d0640b59c732b26e90ff2be47861ab00a7b47ab9 | sha256:19142728d65db0836bc18b7748740755023d01140d27b6344864470bbfba95b8 |
| crates/mu-model/src/edge.rs | e0dcee371ec3887526ffc88d5de6355b72b9b0a7 | sha256:3706c0745513d207e852b67d0a78d38fae332082b0e61b0d295593775a7c6695 |
| crates/mu-model/src/input.rs | a38526dcba4b929222427269ebb5242aa96c60c4 | sha256:2b2fe9c5a44fb728e7a08be0cce405a5e5767011fd2a36cdb5461bef1ecc68b7 |
| crates/mu-model/src/layouts.rs | 1ca0e11a07382f1f6acbc8b49843024d80c69c4c | sha256:642bf941bf1bde2b4a326c918634b925bb98c2f5a16844a18417c48063f9e6ff |
| crates/mu-model/src/lib.rs | 0a6e8665e8d62b230a248bd6d031d42df69a084d | sha256:55ec6b7989d433dca83e6cb674288ecb1926d5b47fd4be0569b1226e62b6f100 |
| crates/mu-model/src/server.rs | 911a3cd9401712ee1be6a354686321d0f568166f | sha256:b1af6f75b00d744f24aff44ecc17a51bc0d97757f792518a0ce04ed78bca76e4 |
| crates/mu-model/src/state.rs | be94b86572741d61c122cb693cb29df269115a57 | sha256:9c3548335d532226c935a991d5943e5a57220a9b70920e5417c5e890ebc4bf31 |
| crates/mu-model/src/state/layout_set.rs | 15686e0771d71188e212a153084a254ffacef569 | sha256:1ff7ee0dabc2dc48d8479004692fca4f6addd020e664758f7264b6a8b3658032 |
| crates/mu-model/src/state/layout_writes.rs | 8fb38eddf6cd799cf7c8c5cc671aa20e733af1b8 | sha256:62656288427115a5fbe017fcc60de84b70dff7271fafd6e82613a6842cd2c8de |
| crates/mu-model/src/state/lines.rs | 2c1da78846fd4facbdec6d4cbce6e0059951ca38 | sha256:a8a5b2cd3db537ceb035db48e042bb4d43ca5805e4eab8ca92ad3d06f52608ca |
| crates/mu-model/src/state/notices.rs | bd1296ed9cd257fa7b3292457234e259291705b3 | sha256:39fdb96198a5acd8560e026932e673fdd30cfd5c51cd9a101c907bb77781845a |
| crates/mu-model/src/state/renames.rs | 2e05a6eb53b124b90ed7f3cac5e7809f35c8358c | sha256:c4009c792268ee79dfbd7fa1f1adc94b66d259b895c6c4d57aa598d306bbf697 |
| crates/mu-model/src/state/streams.rs | ee245c94b90fe87a1adf8f089b46bc8f574eac65 | sha256:d374424eefd7ccc63b20e4275bbab3294659982fcfb1ce446d76a2e26f654624 |
| crates/mu-model/src/state/tabs.rs | 8ed776c449f7ced5d98c5c59022f8ff5996b0174 | sha256:3e7442b5e59c0c8c95aaf6756c76868f456acda0dab0cb075d7f80de09fa17a1 |
| crates/mu-model/tests/changes.rs | 8991b6345de351e0b77eefdee76879d70479e374 | sha256:ec7208a9aba126731b5d6798fcc59c404e4fc3db06e2150edb7527ee5bc9b593 |
| crates/mu-model/tests/commands.rs | 0853b4e3aa54265abfef58e2ba5ab77e813703ea | sha256:a9460a3146fe4fe939ef79d6224cff5715f7ebbf195d5e17ff74474743153604 |
| crates/mu-model/tests/layout_edit.rs | f88016e76468d4a8a3c709004c5357c7ea870f5a | sha256:9a9e25a1763d1bc7f62c2a624188731814069362d6e6322371b762970cc07c4d |
| crates/mu-model/tests/layout_writes.rs | 412068d08502ccd786d69498fad463cadec59373 | sha256:a92e689362a5111f8a3ca859f88ab28ed1ec97233ac05775920336e16ca17882 |
| crates/mu-model/tests/rename.rs | acbf4aab27f6341d4905d6ef91b14e1dd92b965f | sha256:7863532914e3b63465f0e07f9e8ef8cd9c5b40cf6b6c9060950330c78d75b051 |
| crates/mu-model/tests/seen.rs | 25f8356d045ddb90bdb315657ce5fc1349084556 | sha256:2f241b580b759764609db1a0baa821229c5a953b96f6a839fd9a8158153e5962 |
| crates/mu-model/tests/streams.rs | f8534ed07a1b66c288f25caf002ce0a172074864 | sha256:7cecf8a0762b67a05ffb06b09bee55d42dab875d80cff9e2dfd0cc4c3a29dbcc |
| crates/mu-proto/proto/mu/v1/portal.proto | 6c98505e574cdb4152b9575148851f0c830631c6 | sha256:38dbba72dd66a489772f66c2ca59a0f0c951a0a9d901d114b4ccbe1db9d1b3e4 |
| crates/mu-server/src/lib.rs | b7259e23da78cb1c779bcdbdfa00c27f351a3e84 | sha256:d6f3b95396b646026fc375762f3b6d8905c3dcc28125b0d21073e2bb479faed7 |
| crates/mu-server/src/service.rs | 46827d127dd718ef4043526962c42645090e86ba | sha256:6d937d353928067f96d311ed392bc4bbd2324fc24d5816d87092aba0815f739f |
| crates/mu-server/src/store.rs | 4155c834c1aa605e8be90304701d22c927ccb55d | sha256:eb8726229cfd35e08a0de2810a6db6a2f2c44e46d36fb4efc2142ff5db234e82 |
| crates/mu-server/tests/store.rs | ef9005418fd7f9d75e790d4f2fca388ecd3ef221 | sha256:8809f86fab71a2f642f15eb19824523e3ec793355437f52f8d6fc0ba35b1f795 |
| crates/mu-tui/src/arrange.rs | a71cfdf8ca91133e34bbc48bd0237f8a764f8f85 | sha256:519621e9104b03306b3f849fc454beacd029632324d9d6432aa5ea885e2a3fc1 |
| crates/mu-tui/src/arrange_view.rs | 2f3e2557fbf2951c7e004a0f9dd661af96abc56d | sha256:a7c657f0ca779fb91d9c24a45c4de14d4713f2e3b3c48c9c652b310dd0ef5ef1 |
| crates/mu-tui/src/dictionary.rs | 33a9e4f1ba0c6666f9191205adb39bb1426bd66d | sha256:7528451997da7a54bb8a52519cc917f03184eebe429a04bad2811c6887f9c22f |
| crates/mu-tui/src/editor.rs | 3b36b874f7fd8510200d6550b468d41413ab9866 | sha256:516d97087bb65308dfc5977ba42a7d390a80f42679692aa98aca061db0790818 |
| crates/mu-tui/src/keymap.rs | d3fba5647114f7edb7eed7adb27f5fabfe4dc396 | sha256:f6184780b67feacd195c911178071bd52c771a9a4382c7424f84da0e77ee1fb0 |
| crates/mu-tui/src/model.rs | 4a84380d1756d3db8634ef4553877daad6b8ef28 | sha256:42c4b1c671c2290d96037a1e316898f811226ff4e923a0eb2c1a837b64d41aa8 |
| crates/mu-tui/src/model/editors.rs | 4fa3849ea6409b329a0362e71adec390286a9bae | sha256:4dc5a9cd91eb053af0a9e4055d604781f265bbfc0748c5c8a95c9a4d03e67082 |
| crates/mu-tui/src/registry.rs | 43c505ea60a4e5ae77208f1b23e792cd7db0094a | sha256:23161cc9436d8487226d4cd33c034cbdf1a23d60bfb9bb5ad327357044b6ccd4 |
| crates/mu-tui/src/update.rs | 163f0293460797e3f2deade1469446e4b196ad5c | sha256:1c3858be3cf671f2e30ab12f3fdc33ece42d4ae5516d38e37fb2a2b95b9d2fe6 |
| crates/mu-tui/src/view.rs | bfbed10456ebe23396eae430550c0db554df47aa | sha256:e21b0def2f69f6c504e3d893307c8cc8d05d47005beb5d2bb9ca649549f6dab4 |
| crates/mu-tui/tests/app.rs | a200b46d4908f5265043a7be6c7604547cc37955 | sha256:399fc00d6aa34efb1b5da0d3c43a2794c68b60d912db0e1efcba636a73de7aa9 |
| crates/mu-tui/tests/arrange.rs | 4d949436a38d6a22060d347543970576787cc374 | sha256:ac9ab7578adddbefe65e7581144d722e280d5b8a82fcb3e7057ac3c53f906bb3 |
| crates/mu-tui/tests/keymap.rs | b93ab940a45734f74b850c7b808aff040b1124eb | sha256:b90619b5868f17c0923ad332b0c97fe77dbd7a4aa985b65b9c463e0d070972f3 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | e8698e9b4258c5c5392ec2f92a3b7dfc5224fde3 | sha256:73b7538b9f6d761ca83e72dc8ee2cdc1f037b5439b609ca3696365be5e674946 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | 782c1b9edd9ae56b0f55d2e17953d79d63c0d918 | sha256:945189186e8979d91b2c9a92d774c75f620d6ca37ffd3071faf51ba8675eee35 |
| crates/mu-tui/tests/snapshots/arrange__the_look_of_a_pick.snap | 3bf5de08051a3e6f471a9d8c4e52c448f7d6404a | sha256:1ac76dfc8056b6df2562150017045e1a762ce3d9a39fe7d085c87341b66373c1 |
| crates/mu-tui/tests/snapshots/arrange__the_look_of_a_stack_in_arrange_mode.snap | 4358be3a9ad48d75cb47787f6b3bbd545a8260a6 | sha256:c78e39fb4436f0a10481f3e23907d6dcfe73af83f080bffce07a8d7ec5db3324 |
| crates/mu-tui/tests/snapshots/arrange__the_look_of_arrange_mode.snap | 7891353eb492fb6194a68f332d7d94f647e0cbdb | sha256:be8cad992bbdaa7708a11b1c99be8bd9569677882d1de336ae4954caee2bafbe |
| crates/mu-tui/tests/support/client.rs | 63ec96e64b6fc62d9785cca6b4684f299e60ed27 | sha256:e062606daea95a0b397d854d21fe72cfb5d6b0e3ba80fe0c8966290ec39b1fa8 |
| docs/src/content/docs/architecture/terminal-client.mdx | 7a62ca661601d832371b4fc48db46dff5f6b3057 | sha256:dc61341d5770c5fad6604f6e40aaa44e4041ae7cbd834df69b0e3043d29aa003 |
| docs/src/content/docs/decisions/command-names.md | 2d2ab5d6a0da293b81ca7d3c60de7cd28070bc75 | sha256:4906ef7cf0a1817a04c2303c2ab527a02e7ac8f42b56bcfec123fc89349d93e4 |
| docs/src/content/docs/glossary.md | 9918ef8f746d69080c4022958ebaac203cad0f54 | sha256:127a5518802494fe342874b99fe48e77e962e6c68fe7ac2905d608a3ba52c0b8 |
| docs/src/content/docs/guides/client.md | 12e94c4ecd38c55e07f5d269ef7053db006bda9b | sha256:21e2475298ac67c3af159e58dab91088c87a8882e0d151edf180a136356cfce7 |
| docs/src/content/docs/guides/commands.md | f230423e2e3dd545d6fd15858025208323e0b18a | sha256:5a464d2cb91e633aba7b43f709a6d9fefdb053b166e84036bcffc16dc2da131d |
| docs/src/content/docs/guides/layouts.md | 7eae583ee1fee7f591e2e51e6840b4406bf50118 | sha256:6291e4eada31ad505ecbdd5d30d8360f2bec0dcc0e6eb39d47ebc286b2beab1c |
| openspec/changes/block-names/.openspec.yaml | ffd4c78e827c352d24c3ed530e2a32055ef1798f |  |
| openspec/changes/block-names/clarify.md | 118c0d2ebd7c92d2859c7e532e8bf7224f820780 |  |
| openspec/changes/block-names/design.md | 228c60e535cc3e680b6f984f8a472b5cb84aec01 |  |
| openspec/changes/block-names/explore.md | 5d0180cf23a360ce311389b03023c4be6464cbcc |  |
| openspec/changes/block-names/proposal.md | d3055a5654f8a31529faaba58f380abaa98156f7 |  |
| openspec/changes/block-names/specs/client-config/spec.md | 4886a693ceb45680b73422a415c1680e256d9ac5 |  |
| openspec/changes/block-names/specs/client-layout/spec.md | e847b6a851943beb78e0a0a9127942496c791bbb |  |
| openspec/changes/block-names/specs/config-store/spec.md | 4381fdd140fe42545bd206bf8c308993ef67d6b3 |  |
| openspec/changes/block-names/specs/entry-view/spec.md | ebe7082cf96a07cc73b2ea5bbdf4fd40077bf13d |  |
| openspec/changes/block-names/specs/key-sequences/spec.md | 5be52a8862d09040b1f48c1db2f5f421333fd54f |  |
| openspec/changes/block-names/specs/layout-editing/spec.md | 0771c9c1402ca8152685583071d37ab0fe9cdf9f |  |
| openspec/changes/block-names/tasks.md | sha256:df80fb8c35a590a2bef3b3b25da42c46fb0ab7475a75ce80e1825fa955a355d1 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-22)

Verdict approve at head 8c8049e9cbc0d1b095543decefd86a0f034b0b2f.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
