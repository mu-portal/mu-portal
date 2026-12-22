---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-22T01:27:35+00:00
head: 7e948671fdbcc27351f4e40089e2f1b6b96d38c6
round: 3
next_id: 40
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
| R-22 | verify | blocker | in-change | A refused save under a new name does not give the lines back. The renames wait under the old layout name, but the refusal looks them up under the new name that save_as put on the screen. So /block-rename main game on the built-in default, with a layout laptop on the server, restores default with an empty main, and the lines stay under the hidden id game. The save-as of arrange mode after a rename has the same fault. | crates/mu-model/src/server.rs:483 — "let renames = ahead.get(self.layout_name_of(&owner))?;" | In on_save_refused, take back the renames of each owner under the name that its save started from, not only under the name now on the screen. Add a test in crates/mu-model/tests/rename.rs that renames main on the built-in default, refuses the save with a conflict, and checks that main has its pane and lines again. |  |  | wrong-behaviour |
| R-23 | verify | blocker | in-change | A rename swaps the panes of every world whose layout has the name, but the changed layout goes only to the choice of the current world. With entries of [world-layouts] that give mine to two worlds, the other world still routes to main-2 during arrange mode while its old pane is under channels. Its new lines go to a second pane, which no block shows after the save or after Esc. After a save under a new name, the other world keeps main-2, and all its old lines are hidden. | crates/mu-model/src/state/renames.rs:188 — ".owners_of(name)" | Swap only the panes of the owners whose layout the change replaces, and swap those of the other worlds when show_saved gives them the renamed layout. Add a test with two world entries of one layout, a line of the other world during the edit, and then a save, a cancel and a save under a new name. |  |  | wrong-behaviour |
| R-24 | verify | blocker | in-change | A client that showed mine, went to another layout and comes back does not follow a rename that another client saved in between. The client still holds the old version of mine, and the steps lead from it to the new one, but the filter drops the held version when the name on the screen changes. The pane of channels is then empty, and the lines stay under main-2. | crates/mu-model/src/configure.rs:96 — "let known = known.filter(\|known\| name == shown \|\| *known == version);" | Keep for each owner the version of each layout that it showed last, and walk the steps from that version when the owner comes back to the layout. Add a test of mine at v1, then theirs, then mine at v2 with a rename. If the owner does not want this case, list it under Not covered in design.md. |  | severity? should-fix 0.63 | unmet-requirement |
| R-25 | verify | blocker | in-change | a_layout_that_the_client_did_not_show_moves_no_pane passes with the check of started_from removed. The step renames main to game, and the test looks only at main-2, which that swap never touches. The pane of main, which would lose its lines, has no assertion. | crates/mu-model/tests/rename.rs:229 — "let steps = vec![step("", "w1", &[("main", "game")])];" | Give main a line before the new configuration, and check after it that main has the same pane and the line. |  | severity? should-fix 0.60 | false-test |
| R-26 | verify | blocker | in-change | ver-2.5: I3 names crates/mu-model/src/layouts.rs as the place that applies each rename of a step one time. That file applies no step of a configuration. The check is in path of crates/mu-model/src/state/renames.rs, which stops at the held version, and crates/mu-model/src/configure.rs calls it.; ver-6.3: I3 names `crates/mu-model/src/layouts.rs` as the place that applies each rename one time. That file only picks the renames that a save sends. The check that skips a step the client already holds is `path` in `state/renames.rs`, which `configure.rs` calls. | design.md > Invariants — "I3: A client applies each rename of a step one time. Enforced: `crates/mu-model/src/layouts.rs`." | ver-2.5: Change the Enforced path of I3 in design.md to crates/mu-model/src/state/renames.rs.; ver-6.3: In I3 of design.md, name `crates/mu-model/src/state/renames.rs` (called from `crates/mu-model/src/configure.rs`) as the enforcing path. |  | severity? should-fix 0.73 | wrong-behaviour |
| R-27 | verify | blocker | in-change | mu layout block-rename with the name that the block has, also in another case, still writes. On the built-in layout `default`, `block-rename default main MAIN` makes a new layout file and sets it as the layout of the device. On a player layout it writes the file again and drops comments. The client saves nothing for the same rename. | crates/mu-server/src/store.rs:2170 — "let changed = layout.apply(change).map_err(\|error\| refused(&error))?;" | In `edit_layout`, when the change is a rename whose result equals the layout, return the name, plan and version as they are, before `put_layout`, `keep_step` and the edit of the device layer. State in `portal.proto` that `version` is empty for an unchanged built-in layout. Add a test in crates/mu-cli/tests/layout.rs that renames `side` to `SIDE` in `mine` and `main` to `MAIN` in `default`, and checks that no file changes. |  | severity? should-fix 0.77 | wrong-behaviour |
| R-28 | verify | blocker | in-change | A save or edit that writes the same bytes keeps a step in the store, but GetClientConfig does not give it. The reload replaces the served client part only when the store hash differs, and the hash does not count the steps. The step shows only after a later write changes a file under clients/. | crates/mu-server/src/store.rs:1680 — "if current.store_hash == part.store_hash {" | In the closure of `send_if_modified` in `reload_from`, always put the new part in place, and return whether the store hash differs, so that no watcher wakes for the same files. Add a test in crates/mu-cli/tests/config_store.rs that saves `mine` two times with one plan and reads two steps. |  | scope? beyond-scope 0.80; severity? should-fix 0.72 | unmet-requirement |
| R-29 | verify | blocker | in-change | The test of the scenario "An empty text" never looks at `show`. It compares `Layout::lines`, which holds only the place lines and no table, so it passes when an empty text is refused or leaves `show = ["pages"]`. | crates/mu-tui/tests/arrange.rs:3346 — "assert_eq!(app.layout().lines(), lines[..3]);" | In `an_empty_text`, assert that the table of `side` has no `show` after Enter, for example `app.layout().table(&block("side")).show` is none, or that `tables_text()` is empty. |  |  | false-test |
| R-30 | verify | blocker | in-change | `enter_does_not_save` passes with the message of an unbound Enter removed. After `a-` no block is picked, so the usual last row already holds the part `ctrl+s save`, and `contains("ctrl+s")` is true without the message. No other test asserts the message. | crates/mu-tui/tests/arrange.rs:2031 — "assert!(row.contains("ctrl+s"), "{row}");" | Assert the text of the message, `press ctrl+s to save`, in `enter_does_not_save`, or press Enter with a block picked, where the usual row does not name the save key. |  | severity? should-fix 0.73 | false-test |
| R-31 | verify | blocker | in-change | With a second block picked, the label holds two whole ids of up to 64 characters and the fit never shortens it. Two ids of 40 characters give a row of 98 columns at 80 columns with the default keys, so `esc drop` is cut off the screen. The delta removed the limit `and a built-in layout` of the main spec, so the sentence now covers this layout. | specs/layout-editing/spec.md > Requirement: The last row of arrange mode fits the screen — "With the default keys, each form of the row SHALL fit a screen of 80 columns." | In `fit`, shorten the ids of the label when no part can go, and add a test of two 40-character ids at 80 columns. Or put `and a built-in layout` back in the sentence of the delta, as the main spec has it. |  | severity? should-fix 0.68 | unmet-requirement |
| R-33 | verify | blocker | in-change | the requirement 'A renamed block keeps its lines' is PARTIAL: The code breaks "WHEN the old layout comes back, after an undo, `arrange-cancel` or a failed save, they SHALL go back too". Input: /block-rename main game on the built-in default while the server has a layout laptop. The save is refused, default comes back, and main is empty (ver-1). It also breaks "its panes SHALL keep their lines" for a second world with an entry of the same layout, whose lines during arrange mode go to a pane that no block shows (ver-2). The six scenarios hold and have tests. | review > requirement — "A renamed block keeps its lines" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-34 | verify | blocker | in-change | the requirement 'Other clients follow a rename' is PARTIAL: The code breaks "the client SHALL apply each one that it has not applied". Input: a client showed mine at v1, uses theirs, another client renames main-2 to channels in mine, and the first client uses mine again. It applies no rename, and channels is empty (ver-3). The test of the scenario "A layout that the client did not show" also passes with the check removed (ver-4). | review > requirement — "Other clients follow a rename" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-35 | verify | blocker | in-change | the requirement 'The server passes the renames of a save' is PARTIAL: The five scenarios hold and have tests. The sentence "The server SHALL keep a step for each of the last 32 saves and edits of each layout in memory, also one with no rename, and `GetClientConfig` SHALL give them with the layout" does not hold for a save of `mine` with the plan that its file holds: GetClientConfig gives no step for that save, because the store hash stays the same (ver-2). | review > requirement — "The server passes the renames of a save" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-36 | verify | blocker | in-change | the requirement 'mu layout block-rename renames a block' is PARTIAL: The two scenarios hold and have tests, and the leftover line goes to stderr. The sentence "The server SHALL apply it with the rules of `/block-rename`" does not hold for the same name: those rules say that it changes nothing, but `mu layout block-rename default main MAIN` writes a new layout file and sets the layout of the device (ver-1). | review > requirement — "mu layout block-rename renames a block" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-37 | verify | blocker | in-change | the requirement 'Arrange mode sets what a pane shows' is PARTIAL: The code holds. The only test of the scenario "An empty text" compares the place lines, which hold no table, so it passes with `show = ["pages"]` still set (ver-1). | review > requirement — "Arrange mode sets what a pane shows" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-38 | verify | blocker | in-change | the requirement 'The save key saves and Esc restores' is PARTIAL: The code holds. The only test of the scenario "Enter does not save" checks the last row for `ctrl+s`, which the usual row with no pick also holds, so it passes with the message of Enter removed (ver-2). | review > requirement — "The save key saves and Esc restores" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-39 | verify | blocker | in-change | the requirement 'The last row of arrange mode fits the screen' is PARTIAL: The sentence `With the default keys, each form of the row SHALL fit a screen of 80 columns.` does not hold for a layout with two outputs whose ids have 40 characters each. With one picked and the other as the second block, the row takes 98 columns and `esc drop` is off the screen. Each scenario holds and has a test. See ver-1. | review > requirement — "The last row of arrange mode fits the screen" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-11 | verify | should-fix | in-change | D2 says that a chain of renames becomes one pair, so a save has at most 48 pairs. The function net joins a chain only when its pairs are next to each other. A session that renames two blocks in turn keeps every pair, so more than 64 such renames make the server refuse the save. | design.md > D2: The save carries the renames, and the server keeps them in memory — "a chain becomes one pair, and a swap keeps its temporary name" | Join a rename with the earlier pair that ends in its old id when no pair between them uses one of the ids, and add a unit test with two chains in turn. | regression |  | drift |
| R-32 | verify | should-fix | in-change | The layouts guide says that a renamed output keeps its streams, right after the example `/block-rename main-2 channels`. The code leaves `show` unset for a name that mu gave, so that pane then shows the stream `channels` and no longer `main-2`. | docs/src/content/docs/guides/layouts.md:437 — "An output keeps the streams that it showed." | In layouts.md line 437, state both cases: an output with no `show` and a name that mu gave, such as `main-2`, shows the streams of its new name, and each other output keeps the streams that it showed. |  |  | wrong-behaviour |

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

## Judge

judge: 24 questions, 0.001 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| An arrange keymap with no key to leave the mode is refused | MET | crates/mu-tui/src/config.rs:21 — ".any(\|entry\| !keymap.keys_of(entry).is_empty() \|\| !keymap.wheel_of(entry).is_empty())"; crates/mu-tui/src/config.rs:78 — "self.keys.set_keymap(context, Keymap::arrange());"; crates/mu-tui/src/config.rs:102 — "self.say(Level::Warning, &no_leave_key(), true);"; crates/mu-tui/src/keymap.rs:445 — "keymap.bind(Chord::ctrl('s'), EntryId::of("arrange-save"));"; crates/mu-cli/tests/client.rs:6254 — "wait_notice(&client, LEAVE_ENTRIES).await;"; crates/mu-cli/tests/client.rs:6275 — "client.rows()[0].contains("[alpha/aria]"),"; crates/mu-cli/tests/client.rs:6305 — "row.starts_with(" A tabs ")"; crates/mu-cli/tests/client.rs:6321 — "!warns_of_the_arrange_keys(&client.rows()),"; crates/mu-cli/tests/client.rs:6344 — "!row.contains("alpha/aria]")"; crates/mu-cli/tests/config_store.rs:468 — "output.status.success() && text.find(line).is_some_and(\|at\| at > table)," |  | 3 |
| A renamed block keeps its lines | PARTIAL | crates/mu-model/src/state/renames.rs:168 — "self.panes.swap(owner, old, new);"; crates/mu-tui/src/model.rs:247 — "self.editors.swap(&swap.from, &swap.to, focused);"; crates/mu-model/tests/rename.rs:100 — "assert_eq!(rig.pane("main-2"), pane);"; crates/mu-model/src/server.rs:483 — "let renames = ahead.get(self.layout_name_of(&owner))?;" | The code breaks "WHEN the old layout comes back, after an undo, `arrange-cancel` or a failed save, they SHALL go back too". Input: /block-rename main game on the built-in default while the server has a layout laptop. The save is refused, default comes back, and main is empty (ver-1). It also breaks "its panes SHALL keep their lines" for a second world with an entry of the same layout, whose lines during arrange mode go to a pane that no block shows (ver-2). The six scenarios hold and have tests. | 3 |
| Other clients follow a rename | PARTIAL | crates/mu-model/src/configure.rs:97 — "renames.extend(path(steps, known, version, &shown));"; crates/mu-model/tests/rename.rs:186 — "assert_eq!(rig.pane("channels"), pane);"; crates/mu-model/src/configure.rs:96 — "let known = known.filter(\|known\| name == shown \|\| *known == version);" | The code breaks "the client SHALL apply each one that it has not applied". Input: a client showed mine at v1, uses theirs, another client renames main-2 to channels in mine, and the first client uses mine again. It applies no rename, and channels is empty (ver-3). The test of the scenario "A layout that the client did not show" also passes with the check removed (ver-4). | 3 |
| A tab lasts until the layout on the screen changes | MET | crates/mu-model/src/state/renames.rs:159 — "if only_renames(&before, self.layout(), renames) {"; crates/mu-model/src/state/tabs.rs:202 — "let same = self.layout.replace(layout) == Some(layout);"; crates/mu-model/tests/seen.rs:892 — "assert_eq!(tab_names(&rig, "comms"), ["[all]"]);"; crates/mu-model/tests/rename.rs:172 — "assert_eq!(tabs("comms"), before);"; crates/mu-cli/tests/client.rs:6049 — "title_is(&second, "comms", "[comms] \| [all] chan-public").await;" |  | 3 |
| The server passes the renames of a save | PARTIAL | crates/mu-server/src/store.rs:1680 — "if current.store_hash == part.store_hash {"; crates/mu-server/src/store.rs:133 — "if kept.len() > STEPS_MAX {"; crates/mu-server/src/store.rs:2049 — "if from.renames.len() > RENAMES_MAX {"; crates/mu-server/src/service.rs:342 — "BlockId::new(text)"; crates/mu-cli/tests/config_store.rs:2089 — "assert_eq!(step.renames, vec![rename("main-2", "channels")]);"; crates/mu-cli/tests/config_store.rs:2194 — "assert_eq!(steps[0].version_before, first);" | The five scenarios hold and have tests. The sentence "The server SHALL keep a step for each of the last 32 saves and edits of each layout in memory, also one with no rename, and `GetClientConfig` SHALL give them with the layout" does not hold for a save of `mine` with the plan that its file holds: GetClientConfig gives no step for that save, because the store hash stays the same (ver-2). | 3 |
| mu layout block-rename renames a block | PARTIAL | crates/mu-server/src/store.rs:2203 — "let version = put_layout(root, target.name(), &changed.layout, base.as_ref())?;"; crates/mu-cli/src/layout_verb.rs:511 — "crate::warn(VERB, &leftover_notice(&id, leftover));"; crates/mu-cli/tests/layout.rs:2129 — ""output as comms right of main""; crates/mu-cli/tests/layout.rs:2143 — "assert_eq!(place_of(dir.path(), "mine"), SIDE);" | The two scenarios hold and have tests, and the leftover line goes to stderr. The sentence "The server SHALL apply it with the rules of `/block-rename`" does not hold for the same name: those rules say that it changes nothing, but `mu layout block-rename default main MAIN` writes a new layout file and sets the layout of the device (ver-1). | 3 |
| The keys of an entry come from the keymaps in use | MET | crates/mu-tui/src/entry_view.rs:143 — "} else if id.entry().runs_in(KeyContext::Arrange) {"; crates/mu-tui/src/keymap.rs:445 — "keymap.bind(Chord::ctrl('s'), EntryId::of("arrange-save"));"; crates/mu-tui/src/update.rs:1505 — "model.keys.keymap(KeyContext::Arrange),"; crates/mu-tui/src/entry_view.rs:419 — "Span::styled(self.keys_text(id).to_owned(), styles.key),"; crates/mu-tui/tests/app.rs:5275 — "assert!(row.contains("ctrl+s"), "{row}");"; crates/mu-tui/tests/update.rs:3318 — "send.contains("enter, ctrl+m") && quit.contains("ctrl+c, ctrl+d"),"; crates/mu-tui/tests/app.rs:8042 — "assert!(help_has(&app, "alt+right, alt+down, ctrl+g w n"));"; crates/mu-cli/tests/client.rs:4621 — "["alt+right", "alt+down", "alt+n"]"; crates/mu-cli/tests/client.rs:4643 — "!row.contains("alt+right") && row.contains("alt+down")," |  | 3 |
| The default sequences of the panes | MET | crates/mu-tui/src/keymap.rs:658 — "pub const DEFAULT_SEQUENCES: [(&'static str, &'static str); 17] = ["; crates/mu-tui/src/keymap.rs:670 — "("leader l a", "arrange-start"),"; crates/mu-tui/src/keymap.rs:802 — "for (text, entry) in Self::DEFAULT_SEQUENCES {"; crates/mu-tui/src/keymap.rs:445 — "keymap.bind(Chord::ctrl('s'), EntryId::of("arrange-save"));"; crates/mu-tui/src/arrange_view.rs:468 — "part_of(keymap, &[("arrange-save", ArrangeAct::Save)], "save", true),"; crates/mu-tui/tests/arrange.rs:1023 — "assert!(app.arranges());"; crates/mu-tui/tests/arrange.rs:1741 — "assert_eq!(last_row(&mut app), NO_PICK);"; crates/mu-tui/tests/app.rs:7946 — "assert!(help_has(&app, "leader"));"; crates/mu-tui/tests/app.rs:7978 — "let moved = top(&mut app) == "alpha/aria [beta/bryn]";"; crates/mu-tui/tests/app.rs:7963 — "assert!(top.contains("IC lines"), "{top}");"; crates/mu-tui/tests/app.rs:7970 — "let warning = support::warning("no send runs for alpha/aria");"; crates/mu-tui/tests/app.rs:7781 — "assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");"; crates/mu-tui/tests/app.rs:7789 — "assert!(top.starts_with("[alpha/aria] "), "{top}");"; crates/mu-tui/tests/update.rs:5858 — ""[comms] \| all [chan-public] chan-weather"" |  | 3 |
| The block-rename command renames a block | MET | crates/mu-config/src/layout/change.rs:281 — "pub fn rename(&self, old: &BlockId, new: &BlockId) -> Result<Changed, LayoutError> {"; crates/mu-model/src/layouts.rs:269 — "Ok((id, name)) => self.change_layout(Change::Rename(id, name)),"; crates/mu-model/tests/commands.rs:263 — "assert!(saves(&rig, "/block-rename side comms"));"; crates/mu-config/tests/rename.rs:80 — "assert_eq!(table.omit, ["pages"]);" |  | 3 |
| A rename keeps what a pane shows | MET | crates/mu-config/src/layout/change.rs:298 — "if self.steps[index].kind == BlockKind::Output && table.show.is_none() && !mu_gave(old) {"; crates/mu-config/tests/rename.rs:108 — "assert_eq!(show(&renamed, "pages"), None);"; crates/mu-config/tests/rename.rs:136 — "assert_eq!(show(&renamed, "alerts"), Some(vec!["notices".to_owned()]));"; crates/mu-config/tests/stream.rs:164 — "["comms", "main"].map(\|text\| table.takes(&id_of("comms"), &name(text)))," |  | 3 |
| A rename onto a leftover table says which table stays | MET | crates/mu-config/src/layout/change.rs:305 — "let leftover = if table == OutputTable::default() {"; crates/mu-model/src/layouts.rs:208 — "self.notice(Level::Info, &leftover_notice(&name, leftover));"; crates/mu-config/tests/rename.rs:171 — "assert_eq!(changed.leftover, Some(Leftover::Replaced));"; crates/mu-model/tests/commands.rs:369 — "notices.iter().any(\|text\| text.contains("channels"))," |  | 3 |
| A bad or taken name renames nothing | MET | crates/mu-config/src/layout/change.rs:290 — "if self.index_of(new).is_ok() {"; crates/mu-config/src/layout/change.rs:283 — "if old == new {"; crates/mu-model/tests/commands.rs:322 — "assert!(!saves(&rig, command), "{command}");"; crates/mu-model/tests/commands.rs:359 — "assert_eq!(rig.layout().tables_text(), Vec::<String>::new());" |  | 3 |
| Arrange mode renames the picked block | MET | crates/mu-tui/src/arrange.rs:472 — ".apply(Change::Rename(old.clone(), name.clone()))"; crates/mu-tui/src/arrange.rs:506 — "self.picked = Some(Pick::Shown(new.clone()));"; crates/mu-tui/tests/arrange.rs:3101 — "assert!(shows_text(&mut app, "[channels]"), "{:#?}", rows(&mut app));"; crates/mu-tui/tests/arrange.rs:3112 — "assert!(shows_text(&mut app, "[main-2]"), "{:#?}", rows(&mut app));" |  | 3 |
| Arrange mode sets what a pane shows | PARTIAL | crates/mu-tui/src/arrange.rs:485 — ".apply(Change::Output(id.clone(), change))"; crates/mu-tui/tests/arrange.rs:3324 — "assert_eq!(show, Some(vec!["chan-*".to_owned()]), "{plan:?}");"; crates/mu-tui/tests/arrange.rs:3346 — "assert_eq!(app.layout().lines(), lines[..3]);" | The code holds. The only test of the scenario "An empty text" compares the place lines, which hold no table, so it passes with `show = ["pages"]` still set (ver-1). | 3 |
| The show line lists the streams that the client saw | MET | crates/mu-model/src/state/streams.rs:21 — "for name in streams.iter().filter(\|name\| !name.is_internal()) {"; crates/mu-tui/src/arrange.rs:149 — "let Some((at, _)) = rank_words(part, &streams).into_iter().next() else {"; crates/mu-tui/tests/arrange.rs:3374 — "assert!(row.starts_with(" SHOW main-2  chan-public  "), "{row}");"; crates/mu-model/tests/streams.rs:13 — "assert_eq!(rig.snapshot().streams, ["chan-public", "pages"]);"; crates/mu-model/tests/streams.rs:25 — "assert_eq!(streams.len(), 64);" |  | 3 |
| The text line of arrange mode takes the text keys | MET | crates/mu-tui/src/arrange.rs:819 — "if printable(&key).is_none()"; crates/mu-tui/src/arrange.rs:837 — "Some(action) => edit_line(line.editor.textarea(), &action),"; crates/mu-tui/tests/arrange.rs:3131 — "assert_eq!(last_row(&mut app).trim_end(), " NAME main-2  ab-w");"; crates/mu-tui/tests/arrange.rs:3162 — "assert_eq!(save_key(&mut app), []);"; crates/mu-tui/tests/arrange.rs:3175 — "assert_eq!(last_row(&mut app).trim_end(), " NAME main-2  sq");" |  | 3 |
| A placed new block stays picked | MET | crates/mu-tui/src/arrange.rs:631 — "self.picked = new.map(Pick::Shown);"; crates/mu-tui/src/arrange.rs:440 — "self.message = Some(format!("place the {} first", kind.name()));"; crates/mu-tui/tests/arrange.rs:3204 — "assert!(row.contains(" main-2  "), "{row}");"; crates/mu-tui/tests/arrange.rs:3213 — "assert!(row.contains("place") && !row.contains("NAME"), "{row}");" |  | 3 |
| The last row names the layout | MET | crates/mu-tui/src/arrange_view.rs:471 — "return (format!("ARRANGE {}", scene.name), parts);"; crates/mu-tui/src/arrange_view.rs:589 — ""ARRANGE".clone_into(label);"; crates/mu-tui/tests/arrange.rs:3221 — "assert!(row.starts_with(" ARRANGE default"), "{row}");"; crates/mu-tui/tests/arrange.rs:3236 — "assert!(row.contains("ctrl+s") && row.contains("esc"), "{row}");" |  | 3 |
| Arrange mode saves the layout under a new name | MET | crates/mu-tui/src/arrange.rs:876 — "self.run(Command::LayoutSave(name.as_str().to_owned()));"; crates/mu-tui/src/arrange.rs:489 — "LineKind::SaveAs => match LayoutName::new(text) {"; crates/mu-cli/tests/client.rs:6461 — "place_of(config.path(), "evening"),"; crates/mu-tui/tests/arrange.rs:3385 — "app.arranges() && row.starts_with(" SAVE AS  default  ") && row.contains("built-in")," |  | 3 |
| The save key saves and Esc restores | PARTIAL | crates/mu-tui/src/arrange.rs:807 — "mode.message = save.map(\|key\| format!("press {key} to save"));"; crates/mu-tui/tests/arrange.rs:582 — "assert_eq!(key(&mut app, KeyCode::Char('s'), Modifiers::CONTROL), []);"; crates/mu-tui/tests/arrange.rs:551 — "assert_eq!(app.layout().lines(), DEFAULT[..4]);"; crates/mu-tui/tests/arrange.rs:2031 — "assert!(row.contains("ctrl+s"), "{row}");" | The code holds. The only test of the scenario "Enter does not save" checks the last row for `ctrl+s`, which the usual row with no pick also holds, so it passes with the message of Enter removed (ver-2). | 3 |
| A border can move in arrange mode | MET | crates/mu-tui/src/arrange.rs:1092 — "fn end_border_drag(&mut self) {"; crates/mu-tui/src/arrange.rs:1125 — "return mode.resized(from, layout, refused);"; crates/mu-tui/src/view.rs:77 — "fn active_line(model: &Model, solved: &Solved) -> Option<Area> {"; crates/mu-tui/tests/arrange.rs:2692 — ".any(\|line\| line == "output as notices right of main, 50%"),"; crates/mu-tui/tests/arrange.rs:2734 — "assert_eq!(saved_plan(&effects).len(), 5);" |  | 3 |
| A change keeps the other lines of the plan | MET | crates/mu-config/src/layout/change.rs:335 — "fn settle(&self, wanted: &Node, plans: Vec<Vec<Step>>) -> Result<Changed, LayoutError> {"; crates/mu-tui/src/arrange.rs:788 — "self.say(Level::Info, REWRITTEN, true);"; crates/mu-tui/tests/arrange.rs:675 — "app.notices().iter().any(\|line\| line.contains("plan")),"; crates/mu-config/tests/layout.rs:2204 — "prop_assert_eq!(changed.layout.quiet(), before.quiet());" |  | 3 |
| Arrange mode marks each block | MET | crates/mu-tui/src/arrange.rs:245 — "pub(crate) fn mark_of(order: &[Block], id: &BlockId, keymap: &Keymap) -> Option<String> {"; crates/mu-tui/src/update.rs:460 — "return model.arrange_key(key);"; crates/mu-tui/tests/arrange.rs:274 — "assert_eq!(badges, [" A ", " C ", " D "], "{:#?}", rows_of(&buffer));"; crates/mu-tui/tests/arrange.rs:288 — "assert_eq!(app.input(), "draft");" |  | 3 |
| Each finished change saves the layout | MET | crates/mu-model/src/layouts.rs:156 — "if self.layouts.close_edit(world) {"; crates/mu-model/src/layouts.rs:167 — "match save_target(&self.choice(), &name, Some(&self.device)) {"; crates/mu-tui/tests/app.rs:4389 — "assert_eq!(run_command(&mut app, "/block-place tabs above main"), []);"; crates/mu-cli/tests/client.rs:2522 — "assert!(!config.path().join("clients/devices/laptop.toml").exists());"; crates/mu-tui/tests/arrange.rs:559 — "let effects = key(&mut app, KeyCode::Char('s'), Modifiers::CONTROL);" |  | 3 |
| The default keys of arrange mode | MET | crates/mu-tui/src/keymap.rs:445 — "keymap.bind(Chord::ctrl('s'), EntryId::of("arrange-save"));"; crates/mu-tui/src/keymap.rs:461 — "(KeyCode::Char('w'), "arrange-save-as"),"; crates/mu-tui/tests/arrange.rs:3385 — "app.arranges() && row.starts_with(" SAVE AS  default  ") && row.contains("built-in"),"; crates/mu-tui/tests/arrange.rs:921 — "assert_eq!(rows(&mut app), before, "{kind:?}");" |  | 3 |
| The start of arrange mode ends a drag of a border | MET | crates/mu-tui/src/arrange.rs:762 — "if let Some(Release::Moved(refused)) = self.edits.release(&self.seen.layout.layout) {"; crates/mu-tui/tests/arrange.rs:2777 — "assert!(size.is_some_and(\|size\| size > 30), "{plan:?}");"; crates/mu-tui/tests/arrange.rs:2813 — "assert_eq!(mouse(&mut app, MouseEventKind::Up(left), 51, 9), []);" |  | 3 |
| The default marks skip the movement letters | MET | crates/mu-tui/src/keymap.rs:466 — ".filter(\|letter\| *letter != 'w' && MOVES.iter().all(\|(each, _, _)\| each != letter));"; crates/mu-tui/tests/keymap.rs:153 — "[key_of("arrange-pick-18"), key_of("arrange-pick-19")],"; crates/mu-tui/tests/arrange.rs:1910 — "assert!(row.starts_with(" I editor"), "{row}");" |  | 3 |
| The last row of arrange mode names the state and its keys | MET | crates/mu-tui/src/arrange_view.rs:471 — "return (format!("ARRANGE {}", scene.name), parts);"; crates/mu-tui/src/arrange_view.rs:497 — "let output = scene.layout.holds(BlockKind::Output, id);"; crates/mu-tui/tests/arrange.rs:1741 — "assert_eq!(last_row(&mut app), NO_PICK);"; crates/mu-tui/tests/arrange.rs:1751 — "" C notices  h/j/k/l move · , name · . shows · </> size · - hide · esc drop""; crates/mu-tui/tests/arrange.rs:1762 — "" D editor → B main  h/j/k/l side · = stack · esc drop"" |  | 3 |
| The last row shows the undo, the list of blocks and a refused change | MET | crates/mu-tui/src/arrange_view.rs:459 — "mode.undoes()"; crates/mu-tui/src/arrange_view.rs:446 — "return ("ADD".to_owned(), parts);"; crates/mu-tui/src/arrange_view.rs:495 — "Pick::New(..) => vec![onto, drop],"; crates/mu-tui/src/view.rs:951 — "spans.push(Span::styled(row.text(), model.part(Part::NoticeWarning)));"; crates/mu-tui/tests/arrange.rs:1816 — "ctrl+z undo · w save as · ctrl+s save · esc cancel"; crates/mu-tui/tests/arrange.rs:1839 — "assert_eq!(last_row(&mut app), " F statusline  mark onto · esc drop");"; crates/mu-tui/tests/arrange.rs:1865 — "assert_eq!(cell.fg, YELLOW, "{cell:?}");" |  | 3 |
| The last row of arrange mode fits the screen | PARTIAL | crates/mu-tui/src/arrange_view.rs:594 — "None => break,"; crates/mu-tui/src/arrange_view.rs:584 — "let first = parts.iter().position(\|part\| undo(part) \|\| onto(part));"; crates/mu-tui/tests/arrange.rs:1999 — "" ARRANGE  mark pick · + add · w save as · ctrl+s save · esc cancel""; crates/mu-tui/tests/arrange.rs:2056 — "prop_assume!(kept.width() <= width);" | The sentence `With the default keys, each form of the row SHALL fit a screen of 80 columns.` does not hold for a layout with two outputs whose ids have 40 characters each. With one picked and the other as the second block, the row takes 98 columns and `esc drop` is off the screen. Each scenario holds and has a test. See ver-1. | 3 |
| The marks and the last row show the keys of the arrange keymap | MET | crates/mu-tui/src/arrange.rs:247 — "pick_key(keymap, Slot::at(index)?).map(\|key\| key.to_uppercase())"; crates/mu-tui/src/arrange_view.rs:343 — ""plus" => "+".to_owned(),"; crates/mu-tui/tests/arrange.rs:970 — "" F2 ","; crates/mu-tui/tests/arrange.rs:1000 — "assert!(row.contains("s save") && !row.contains("ctrl+s"), "{row}");"; crates/mu-tui/tests/arrange.rs:1780 — "assert!(row.contains("+ add") && !row.contains("plus"), "{row}");" |  | 3 |
| A wheel step names a mark or a part that has no key | MET | crates/mu-tui/src/arrange.rs:210 — "let step = keymap.wheel_of(entry).into_iter().next()?;"; crates/mu-tui/src/arrange_view.rs:373 — "(!keys.is_empty()).then(\|\| RowPart {"; crates/mu-tui/tests/arrange.rs:1593 — "assert!(rows[0].contains(" WHEEL-UP "), "{rows:#?}");"; crates/mu-tui/tests/arrange.rs:1788 — "assert!(row.contains("wheel-down save"), "{row}");" |  | 3 |
| A new layout with a taken name waits for a confirmation | MET | crates/mu-server/src/store.rs:1824 — "(None, Some(found)) => Some(ConflictKind::Exists(found)),"; crates/mu-model/src/server.rs:466 — "a layout named {name} exists. Do the same again to replace it, or use /layout-save <name>"; crates/mu-model/src/server.rs:488 — "state.layouts.restore();"; crates/mu-cli/tests/client.rs:2718 — "wait_warning(&client, "a layout named laptop exists", 2, true).await;"; crates/mu-cli/tests/client.rs:2772 — "assert_eq!(place_of(config.path(), "evening"), BARE);"; crates/mu-model/tests/layout_writes.rs:509 — "assert_eq!(warnings(&rig), [LAPTOP_EXISTS]);"; crates/mu-model/tests/layout_writes.rs:651 — "assert_eq!(asked(&rig), [save("mine", MINE, "v1")]);" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| No key leaves the mode | crates/mu-cli/tests/client.rs: no_key_leaves_the_mode | covered | pass | 3 |
| One key is enough | crates/mu-cli/tests/client.rs: one_key_is_enough | covered | pass | 3 |
| A wheel step is enough | crates/mu-cli/tests/client.rs: a_wheel_step_is_enough | covered | pass | 3 |
| The layer stays good | crates/mu-cli/tests/config_store.rs: the_layer_stays_good | covered | pass | 3 |
| A new configuration with a good keymap | crates/mu-cli/tests/client.rs: a_new_configuration_with_a_good_keymap | covered | pass | 3 |
| The lines stay | crates/mu-model/tests/rename.rs: the_lines_stay | covered | pass | 3 |
| The text stays | crates/mu-tui/tests/arrange.rs: the_text_stays | covered | pass | 3 |
| A failed save | crates/mu-model/tests/rename.rs: a_failed_save_gives_the_lines_back | covered | pass | 3 |
| Esc in the mode | crates/mu-tui/tests/arrange.rs: esc_in_the_mode | covered | pass | 3 |
| A tab stays | crates/mu-model/tests/rename.rs: a_tab_stays_over_a_rename_and_its_undo | covered | pass | 3 |
| The front of a stack | crates/mu-model/tests/rename.rs: the_front_of_a_stack_stays | covered | pass | 3 |
| A second client | crates/mu-model/tests/rename.rs: a_second_client_follows_a_rename | covered | pass | 3 |
| Two renames in one save | crates/mu-model/tests/rename.rs: a_second_client_follows_two_renames_of_one_save | covered | pass | 3 |
| From the shell | crates/mu-cli/tests/client.rs: a_rename_from_the_shell | covered | pass | 3 |
| A later save with no rename | crates/mu-model/tests/rename.rs: a_later_save_with_no_rename_keeps_the_lines | covered | pass | 3 |
| A layout that the client did not show | crates/mu-model/tests/rename.rs: a_layout_that_the_client_did_not_show_moves_no_pane | partial | pass | 3 |
| A new layout drops the tabs | crates/mu-model/tests/seen.rs: a_new_layout_drops_the_tabs | covered | pass | 3 |
| A new client makes the tabs from the journal | crates/mu-cli/tests/client.rs: a_new_client_makes_the_tabs_from_the_journal | covered | pass | 3 |
| The renames come back | crates/mu-cli/tests/config_store.rs: the_renames_come_back | covered | pass | 3 |
| A bad id | crates/mu-cli/tests/config_store.rs: a_bad_id | covered | pass | 3 |
| A server restart | crates/mu-cli/tests/config_store.rs: a_server_restart | covered | pass | 3 |
| The limit of one save | crates/mu-cli/tests/config_store.rs: the_limit_of_one_save | covered | pass | 3 |
| The oldest step goes | crates/mu-cli/tests/config_store.rs: the_oldest_step_goes | covered | pass | 3 |
| Rename from the shell | crates/mu-cli/tests/layout.rs: rename_from_the_shell | covered | pass | 3 |
| A taken name | crates/mu-cli/tests/layout.rs: a_rename_to_a_taken_name | covered | pass | 3 |
| The keys of an entry | crates/mu-tui/tests/update.rs: the_keys_of_an_entry; crates/mu-tui/tests/app.rs: the_help_lists_a_default_sequence | covered | pass | 3 |
| The keys of an arrange entry | crates/mu-tui/tests/app.rs: the_help_lists_the_keys_of_arrange_mode | covered | pass | 3 |
| The keys of a layer | crates/mu-cli/tests/client.rs: the_keys_of_a_layer | covered | pass | 3 |
| A removed key does not show | crates/mu-cli/tests/client.rs: a_removed_key_does_not_show | covered | pass | 3 |
| The leader opens the help | crates/mu-tui/tests/app.rs: the_leader_opens_the_help | covered | pass | 3 |
| The leader starts arrange mode | crates/mu-tui/tests/arrange.rs: the_leader_starts_arrange_mode, the_row_with_no_pick | covered | pass | 3 |
| Each default key of an entry still works | crates/mu-tui/tests/app.rs: each_default_chord_still_works | covered | pass | 3 |
| The leader opens a quote | crates/mu-tui/tests/app.rs: the_leader_opens_a_quote | covered | pass | 3 |
| The leader stops a send | crates/mu-tui/tests/app.rs: the_leader_stops_a_send | covered | pass | 3 |
| The leader changes the world | crates/mu-tui/tests/app.rs: the_leader_changes_the_world | covered | pass | 3 |
| The old focus letter does nothing | crates/mu-tui/tests/app.rs: the_old_focus_letter_does_nothing | covered | pass | 3 |
| The leader steps a tab | crates/mu-tui/tests/update.rs: the_leader_steps_a_tab | covered | pass | 3 |
| The anchors follow | crates/mu-model/tests/commands.rs: block_rename_moves_the_anchors | covered | pass | 3 |
| The table goes with the name | crates/mu-config/tests/rename.rs: the_table_goes_with_the_name | covered | pass | 3 |
| An editor | crates/mu-model/tests/commands.rs: block_rename_renames_an_editor | covered | pass | 3 |
| A hidden block | crates/mu-model/tests/commands.rs: block_rename_of_a_hidden_block_changes_nothing | covered | pass | 3 |
| A name that mu gave | crates/mu-config/tests/rename.rs: a_name_that_mu_gave | covered | pass | 3 |
| A name that the player chose | crates/mu-config/tests/rename.rs: a_name_that_the_player_chose | covered | pass | 3 |
| The output main | crates/mu-config/tests/rename.rs: the_output_main | covered | pass | 3 |
| A block with no table | crates/mu-config/tests/rename.rs: a_block_with_no_table; crates/mu-model/tests/commands.rs: block_rename_onto_a_leftover_table_says_so | covered | pass | 3 |
| A block with a table | crates/mu-config/tests/rename.rs: a_block_with_a_table | covered | pass | 3 |
| A chosen name onto a leftover | crates/mu-config/tests/rename.rs: a_chosen_name_onto_a_leftover | covered | pass | 3 |
| The output main onto a leftover | crates/mu-config/tests/rename.rs: the_output_main_onto_a_leftover | covered | pass | 3 |
| A taken name | crates/mu-model/tests/commands.rs: a_bad_or_taken_name_renames_nothing | covered | pass | 3 |
| A word of the sentences | crates/mu-model/tests/commands.rs: a_bad_or_taken_name_renames_nothing | covered | pass | 3 |
| A main with worlds | crates/mu-model/tests/commands.rs: a_main_with_worlds_keeps_its_name | covered | pass | 3 |
| The same name | crates/mu-model/tests/commands.rs: the_same_name_saves_nothing | covered | pass | 3 |
| The same name that the player chose | crates/mu-model/tests/commands.rs: the_same_name_saves_nothing | covered | pass | 3 |
| Name a pane | crates/mu-tui/tests/arrange.rs: name_a_pane | covered | pass | 3 |
| Undo | crates/mu-tui/tests/arrange.rs: undo_takes_the_name_back | covered | pass | 3 |
| A taken name keeps the line | crates/mu-tui/tests/arrange.rs: a_taken_name_keeps_the_line | covered | pass | 3 |
| Point a pane at the channels | crates/mu-tui/tests/arrange.rs: point_a_pane_at_the_channels | covered | pass | 3 |
| An empty text | crates/mu-tui/tests/arrange.rs: an_empty_text | partial | pass | 3 |
| An editor | crates/mu-tui/tests/arrange.rs: an_editor_shows_no_streams | covered | pass | 3 |
| Complete a stream | crates/mu-tui/tests/arrange.rs: complete_a_stream | covered | pass | 3 |
| No internal stream | crates/mu-model/tests/streams.rs: the_snapshot_names_each_stream_seen_with_no_internal_one | covered | pass | 3 |
| The oldest goes | crates/mu-model/tests/streams.rs: the_stream_seen_longest_ago_goes | covered | pass | 3 |
| Letters are text | crates/mu-tui/tests/arrange.rs: letters_are_text_in_the_name_line | covered | pass | 3 |
| Esc closes the line | crates/mu-tui/tests/arrange.rs: esc_closes_the_line | covered | pass | 3 |
| Save from the line | crates/mu-tui/tests/arrange.rs: save_from_the_line | covered | pass | 3 |
| A refused text with the save key | crates/mu-tui/tests/arrange.rs: a_refused_text_with_the_save_key | covered | pass | 3 |
| A bound letter is text | crates/mu-tui/tests/arrange.rs: a_bound_letter_is_text | covered | pass | 3 |
| Enter bound to save | crates/mu-tui/tests/arrange.rs: enter_bound_to_save | covered | pass | 3 |
| Add and name | crates/mu-tui/tests/arrange.rs: add_and_name | covered | pass | 3 |
| Name before the place | crates/mu-tui/tests/arrange.rs: name_before_the_place | covered | pass | 3 |
| The built-in layout | crates/mu-tui/tests/arrange.rs: the_built_in_layout | covered | pass | 3 |
| A narrow screen | crates/mu-tui/tests/arrange.rs: a_long_name_on_a_narrow_screen | covered | pass | 3 |
| Save as | crates/mu-cli/tests/client.rs: save_as_from_arrange_mode; crates/mu-tui/tests/arrange.rs: save_as_ends_the_mode | covered | pass | 3 |
| A built-in name | crates/mu-tui/tests/arrange.rs: a_built_in_name | covered | pass | 3 |
| A save with no change | crates/mu-tui/tests/arrange.rs: ctrl_s_with_no_change_saves_nothing | covered | pass | 3 |
| Esc restores | crates/mu-tui/tests/arrange.rs: esc_restores | covered | pass | 3 |
| Enter does not save | crates/mu-tui/tests/arrange.rs: enter_does_not_save | partial | pass | 3 |
| A drag of a divider in the mode | crates/mu-tui/tests/arrange.rs: a_drag_of_a_divider_in_the_mode | covered | pass | 3 |
| A save keeps the new size | crates/mu-tui/tests/arrange.rs: ctrl_s_saves_the_new_size | covered | pass | 3 |
| Undo takes the drag back | crates/mu-tui/tests/arrange.rs: undo_takes_the_drag_back | covered | pass | 3 |
| Esc restores the size | crates/mu-tui/tests/arrange.rs: esc_restores_the_size | covered | pass | 3 |
| The rule under the mouse in the mode | crates/mu-tui/tests/arrange.rs: the_rule_under_the_mouse_in_the_mode | covered | pass | 3 |
| A save during a drag | crates/mu-tui/tests/arrange.rs: ctrl_s_during_a_drag | covered | pass | 3 |
| Esc during a drag | crates/mu-tui/tests/arrange.rs: esc_during_a_drag | covered | pass | 3 |
| Arrange mode writes the plan again | crates/mu-tui/tests/arrange.rs: a_change_that_writes_the_plan_again_gives_a_notice_at_the_save | covered | pass | 3 |
| A resize changes one line | crates/mu-tui/tests/app.rs: a_resize_changes_one_line | covered | pass | 3 |
| A hide of an anchor writes the plan again | crates/mu-tui/tests/app.rs: a_hide_of_an_anchor_shows_a_notice | covered | pass | 3 |
| A rewrite keeps the quiet line | crates/mu-tui/tests/update.rs: a_rewrite_keeps_the_quiet_streams_and_the_tables | covered | pass | 3 |
| A moved block goes before the quiet line | crates/mu-config/tests/layout.rs: a_move_to_a_later_anchor_goes_to_the_end | covered | pass | 3 |
| The letters | crates/mu-tui/tests/arrange.rs: the_letters | covered | pass | 3 |
| Typing in arrange mode | crates/mu-tui/tests/arrange.rs: typing_in_arrange_mode | covered | pass | 3 |
| A command that changes nothing | crates/mu-tui/tests/app.rs: a_command_that_changes_nothing | covered | pass | 3 |
| A drag back to its start | crates/mu-tui/tests/app.rs: a_drag_back_to_its_start | covered | pass | 3 |
| A save from a built-in layout | crates/mu-cli/tests/client.rs: a_save_from_a_built_in_layout | covered | pass | 3 |
| A save to a player layout | crates/mu-cli/tests/client.rs: a_save_to_a_player_layout | covered | pass | 3 |
| A second client gets the change | crates/mu-cli/tests/client.rs: a_second_client_gets_the_change | covered | pass | 3 |
| Ctrl+C quits in arrange mode | crates/mu-tui/tests/arrange.rs: ctrl_c_quits_in_arrange_mode | covered | pass | 3 |
| Ctrl+D quits in arrange mode | crates/mu-tui/tests/arrange.rs: ctrl_d_quits_in_arrange_mode | covered | pass | 3 |
| Another key cancels a quit in arrange mode | crates/mu-tui/tests/arrange.rs: another_key_cancels_a_quit_in_arrange_mode | covered | pass | 3 |
| The wheel does nothing in arrange mode | crates/mu-tui/tests/arrange.rs: the_wheel_does_nothing_in_arrange_mode | covered | pass | 3 |
| The key j places below | crates/mu-tui/tests/arrange.rs: the_key_j_places_below | covered | pass | 3 |
| An arrow key still moves | crates/mu-tui/tests/arrange.rs: an_arrow_key_still_moves | covered | pass | 3 |
| The letter w | crates/mu-tui/tests/arrange.rs: a_built_in_name | covered | pass | 3 |
| The mode starts during a drag | crates/mu-tui/tests/arrange.rs: the_mode_starts_during_a_drag | covered | pass | 3 |
| The old layout does not come back | crates/mu-tui/tests/arrange.rs: the_old_layout_does_not_come_back | covered | pass | 3 |
| A late release saves nothing | crates/mu-tui/tests/arrange.rs: a_late_release_saves_nothing | covered | pass | 3 |
| Esc after such a start | crates/mu-tui/tests/arrange.rs: esc_after_such_a_start | covered | pass | 3 |
| A movement letter is no mark | crates/mu-tui/tests/arrange.rs: a_movement_letter_is_no_mark | covered | pass | 3 |
| The mark of the eighth block | crates/mu-tui/tests/arrange.rs: the_mark_of_the_eighth_block | covered | pass | 3 |
| The two sides of w | crates/mu-tui/tests/keymap.rs: the_default_marks_skip_the_movement_letters | covered | pass | 3 |
| The row with no pick | crates/mu-tui/tests/arrange.rs: the_row_with_no_pick | covered | pass | 3 |
| The row of a pick | crates/mu-tui/tests/arrange.rs: the_row_of_a_pick | covered | pass | 3 |
| The row of a second block | crates/mu-tui/tests/arrange.rs: the_row_of_a_second_block | covered | pass | 3 |
| A removed movement letter | crates/mu-tui/tests/arrange.rs: a_removed_movement_letter | covered | pass | 3 |
| The undo part | crates/mu-tui/tests/arrange.rs: the_undo_part | covered | pass | 3 |
| The list of blocks | crates/mu-tui/tests/arrange.rs: the_list_of_blocks | covered | pass | 3 |
| A new block | crates/mu-tui/tests/arrange.rs: a_new_block | covered | pass | 3 |
| A block of the list with no key | crates/mu-tui/tests/arrange.rs: a_block_of_the_list_with_no_key | covered | pass | 3 |
| The reason of a refused change | crates/mu-tui/tests/arrange.rs: the_reason_of_a_refused_change | covered | pass | 3 |
| A narrow screen with no pick | crates/mu-tui/tests/arrange.rs: a_narrow_screen_with_no_pick | covered | pass | 3 |
| A narrow screen with a pick | crates/mu-tui/tests/arrange.rs: a_narrow_screen_with_a_pick | covered | pass | 3 |
| The row at its own width | crates/mu-tui/tests/arrange.rs: the_row_at_its_own_width | covered | pass | 3 |
| One column under the width of the row | crates/mu-tui/tests/arrange.rs: one_column_under_the_width_of_the_row | covered | pass | 3 |
| The undo part goes first | crates/mu-tui/tests/arrange.rs: the_undo_part_goes_first | covered | pass | 3 |
| A pick at 80 columns | crates/mu-tui/tests/arrange.rs: a_pick_at_80_columns | covered | pass | 3 |
| A rebound pick key moves the mark | crates/mu-tui/tests/arrange.rs: a_rebound_pick_key_moves_the_mark | covered | pass | 3 |
| The last row follows a rebind | crates/mu-tui/tests/arrange.rs: the_last_row_follows_a_rebind | covered | pass | 3 |
| The plus key | crates/mu-tui/tests/arrange.rs: the_plus_key | covered | pass | 3 |
| A pick slot bound to a wheel step | crates/mu-tui/tests/arrange.rs: a_pick_slot_bound_to_a_wheel_step | covered | pass | 3 |
| A part bound to a wheel step | crates/mu-tui/tests/arrange.rs: a_part_bound_to_a_wheel_step | covered | pass | 3 |
| A change of a built-in layout | crates/mu-cli/tests/client.rs: a_taken_name_is_replaced_by_the_same_change | covered | pass | 3 |
| A save under a taken name | crates/mu-cli/tests/client.rs: a_save_under_a_taken_name | covered | pass | 3 |
| A save under the name on the screen | crates/mu-model/tests/layout_writes.rs: a_save_under_the_name_on_the_screen_asks_nothing | covered | pass | 3 |
| The end of arrange mode | crates/mu-model/tests/layout_writes.rs: a_taken_name_ends_arrange_mode_with_a_warning | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-config --locked` (round 3)
- exit 0: `mise run check` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_new_client_makes_the_tabs_from_the_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_new_configuration_with_a_good_keymap)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_removed_key_does_not_show)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_rename_from_the_shell)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_from_a_built_in_layout)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_to_a_player_layout)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_under_a_taken_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_second_client_gets_the_change)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_taken_name_is_replaced_by_the_same_change)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_wheel_step_is_enough)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_key_leaves_the_mode)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=one_key_is_enough)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=save_as_from_arrange_mode)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_keys_of_a_layer)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_bad_id)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_server_restart)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_layer_stays_good)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_limit_of_one_save)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_oldest_step_goes)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_renames_come_back)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_rename_to_a_taken_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=rename_from_the_shell)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_move_to_a_later_anchor_goes_to_the_end)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --test rename --locked -E 'test(=a_block_with_a_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --test rename --locked -E 'test(=a_block_with_no_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --test rename --locked -E 'test(=a_chosen_name_onto_a_leftover)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --test rename --locked -E 'test(=a_name_that_mu_gave)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --test rename --locked -E 'test(=a_name_that_the_player_chose)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --test rename --locked -E 'test(=the_output_main)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --test rename --locked -E 'test(=the_output_main_onto_a_leftover)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --test rename --locked -E 'test(=the_table_goes_with_the_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=a_bad_or_taken_name_renames_nothing)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=a_main_with_worlds_keeps_its_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=block_rename_moves_the_anchors)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=block_rename_of_a_hidden_block_changes_nothing)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=block_rename_onto_a_leftover_table_says_so)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=block_rename_renames_an_editor)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=the_same_name_saves_nothing)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_save_under_the_name_on_the_screen_asks_nothing)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_taken_name_ends_arrange_mode_with_a_warning)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test rename --locked -E 'test(=a_failed_save_gives_the_lines_back)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test rename --locked -E 'test(=a_later_save_with_no_rename_keeps_the_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test rename --locked -E 'test(=a_layout_that_the_client_did_not_show_moves_no_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test rename --locked -E 'test(=a_second_client_follows_a_rename)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test rename --locked -E 'test(=a_second_client_follows_two_renames_of_one_save)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test rename --locked -E 'test(=a_tab_stays_over_a_rename_and_its_undo)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test rename --locked -E 'test(=the_front_of_a_stack_stays)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test rename --locked -E 'test(=the_lines_stay)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_new_layout_drops_the_tabs)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test streams --locked -E 'test(=the_snapshot_names_each_stream_seen_with_no_internal_one)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test streams --locked -E 'test(=the_stream_seen_longest_ago_goes)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_command_that_changes_nothing)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_drag_back_to_its_start)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hide_of_an_anchor_shows_a_notice)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_resize_changes_one_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=each_default_chord_still_works)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_help_lists_a_default_sequence)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_help_lists_the_keys_of_arrange_mode)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_changes_the_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_a_quote)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_the_help)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_stops_a_send)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_old_focus_letter_does_nothing)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_block_of_the_list_with_no_key)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_bound_letter_is_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_built_in_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_change_that_writes_the_plan_again_gives_a_notice_at_the_save)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_drag_of_a_divider_in_the_mode)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_late_release_saves_nothing)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_long_name_on_a_narrow_screen)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_movement_letter_is_no_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_narrow_screen_with_a_pick)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_narrow_screen_with_no_pick)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_new_block)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_part_bound_to_a_wheel_step)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_pick_at_80_columns)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_pick_slot_bound_to_a_wheel_step)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_rebound_pick_key_moves_the_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_refused_text_with_the_save_key)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_removed_movement_letter)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_taken_name_keeps_the_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=add_and_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_arrow_key_still_moves)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_editor_shows_no_streams)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_empty_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=another_key_cancels_a_quit_in_arrange_mode)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=complete_a_stream)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=ctrl_c_quits_in_arrange_mode)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=ctrl_d_quits_in_arrange_mode)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=ctrl_s_during_a_drag)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=ctrl_s_saves_the_new_size)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=ctrl_s_with_no_change_saves_nothing)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=enter_bound_to_save)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=enter_does_not_save)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=esc_after_such_a_start)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=esc_closes_the_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=esc_during_a_drag)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=esc_in_the_mode)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=esc_restores)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=esc_restores_the_size)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=letters_are_text_in_the_name_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=name_a_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=name_before_the_place)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=one_column_under_the_width_of_the_row)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=point_a_pane_at_the_channels)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=save_as_ends_the_mode)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=save_from_the_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_built_in_layout)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_key_j_places_below)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_last_row_follows_a_rebind)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_leader_starts_arrange_mode)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_letters)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_list_of_blocks)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_mark_of_the_eighth_block)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_mode_starts_during_a_drag)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_old_layout_does_not_come_back)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_plus_key)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_reason_of_a_refused_change)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_at_its_own_width)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_of_a_pick)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_of_a_second_block)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_row_with_no_pick)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_rule_under_the_mouse_in_the_mode)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_text_stays)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_undo_part)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_undo_part_goes_first)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_wheel_does_nothing_in_arrange_mode)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=typing_in_arrange_mode)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=undo_takes_the_drag_back)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=undo_takes_the_name_back)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test keymap --locked -E 'test(=the_default_marks_skip_the_movement_letters)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_rewrite_keeps_the_quiet_streams_and_the_tables)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_keys_of_an_entry)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_leader_steps_a_tab)'` (round 3)

## Dropped

None.

## Lens notes

- verify: Both read checks of tasks.md (5.1 on guides/layouts.md, 5.2 on guides/commands.md) hold at head.
- verify: The heading `### Name a block` of guides/layouts.md is in the middle of the section `Change the layout in the client`, so the paragraphs on a layout that changed first, on `pane-next` and on sizes with the mouse now fall under it.
- verify: unlisted-edge: with only a letter bound to leave the mode, such as `s` for `arrange-save` and Ctrl+S, Esc, Ctrl+C and Ctrl+D bound to `none`, no key closes an open text line without an accepted text. A click closes it.
- verify: unlisted-edge: a rename of an editor to the id of a hidden editor that had the input focus last gives the renamed editor the input focus, because Editors::swap leaves the stored id as it is.
- verify: This batch read the changed tests that cover its three requirements. The changed tests of the other requirements belong to the other batches.
- verify: The saves of a_server_restart and the_oldest_step_goes carry no rename, although their scenarios say so. Both tests still fail when the steps outlive the server or pass the limit of 32, because the server keeps a step for each save.
- verify: The step that ver-2 describes has the same version before and after, so the walk of a client by versions still joins up.
- verify: The test the_leader_starts_arrange_mode at crates/mu-tui/tests/arrange.rs:1023 asserts only that the mode is on. The scenario names the text `ctrl+s save`, which the_row_with_no_pick asserts after Alt+L. Both keys run the entry arrange-start, and the row depends only on the state of the mode, so a break of either half fails a test. A check of last_row in the first test would prove the scenario in one place.
- verify: The test the_default_sequences_follow_the_leader at crates/mu-tui/tests/keymap.rs:612 compares the keymap with DEFAULT_SEQUENCES itself, so it does not hold the list of the requirement. The change does not touch it. A read of the 17 pairs at head matches the list of the requirement.
- verify: Batch 5 grades one requirement. The read checks of tasks.md belong to batch 1.
- verify: unlisted-edge: A block that the player named `main-02`, or `main-` and a number too large for the machine, counts as a name that the player chose, so a rename writes `show`. mu never gives such an id, so this fits choice C3 of explore.md, but the sentence of the requirement says only `main-` and a number of 2 or more.
- verify: unlisted-edge: The list of streams after the text of `arrange-show` is one row in the order of the alphabet, cut at the right edge of the screen. With many streams, a player sees only the first names, and Tab still completes the others.
- verify: unlisted-edge: A key that `[keys]` binds to `none` adds no character to a text line, because `line_key` asks `silences` also for a printable key. The standing rule that such a key does nothing agrees with this.
- verify: unlisted-edge: An editor entry that `[keys]` binds only to a key sequence, such as `leader u`, does not run on a text line of arrange mode.
- verify: I3 belongs to a requirement of another batch (Other clients follow a rename), so ver-3 lowers no grade here.
- verify: crates/mu-tui/tests/arrange.rs:3042 no_part_of_the_second_mark_with_no_pick_key is not in the diff, but the new parts name and shows weaken it. With them the row of a picked main is 81 columns with mark onto, so fit drops that part at 80 columns also when a pick key exists. The test no longer guards the check marked in arrange_view.rs:482. A draw at 100 columns makes it fail again without that check. No scenario of this batch rests on it.
- verify: Batch 7 read no read check of tasks.md, because batch 1 owns them. apply.json lists no open task.
- verify: The last row shows the key `period` as `.`. The sentence of the requirement on the arrange keymap names only `plus` as an exception, but the main spec says that `.` and `period` are one key, and the scenario "A pick at 80 columns" asks for `. shows`.
- verify: A refused text of a text line keeps its label and text beside the reason. The scenario "A taken name keeps the line" asks for that, so it is no break of the rule that the row shows only the reason.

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
| R-11 | 1 | 3 | should-fix | in-change | drift | ["artifact",["specs/config-store/spec.md","Requirement: The server passes the renames of a save"],"`SaveLayout` SHALL take an optional list of renames, each an old and a new block id, at most 64."] | fixed | c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  |  | No scenario, decision or task handles the limits of the list of renames. A session of arrange mode has no limit of steps, so its save can carry 65 renames, and nothing says if the client joins them or the server refuses the save and the player loses the session. The 33rd save has no test either. |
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
| R-22 | 3 | 3 | blocker | in-change | wrong-behaviour | ["path","crates/mu-model/src/server.rs",483] | fixed | c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  |  | A refused save under a new name does not give the lines back. The renames wait under the old layout name, but the refusal looks them up under the new name that save_as put on the screen. So /block-rename main game on the built-in default, with a layout laptop on the server, restores default with an empty main, and the lines stay under the hidden id game. The save-as of arrange mode after a rename has the same fault. |
| R-23 | 3 | 3 | blocker | in-change | wrong-behaviour | ["path","crates/mu-model/src/state/renames.rs",188] | fixed | c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  |  | A rename swaps the panes of every world whose layout has the name, but the changed layout goes only to the choice of the current world. With entries of [world-layouts] that give mine to two worlds, the other world still routes to main-2 during arrange mode while its old pane is under channels. Its new lines go to a second pane, which no block shows after the save or after Esc. After a save under a new name, the other world keeps main-2, and all its old lines are hidden. |
| R-24 | 3 | 3 | blocker | in-change | unmet-requirement | ["path","crates/mu-model/src/configure.rs",96] | fixed | c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  | severity? should-fix 0.63 | A client that showed mine, went to another layout and comes back does not follow a rename that another client saved in between. The client still holds the old version of mine, and the steps lead from it to the new one, but the filter drops the held version when the name on the screen changes. The pane of channels is then empty, and the lines stay under main-2. |
| R-25 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-model/tests/rename.rs",229] | fixed | c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  | severity? should-fix 0.60 | a_layout_that_the_client_did_not_show_moves_no_pane passes with the check of started_from removed. The step renames main to game, and the test looks only at main-2, which that swap never touches. The pane of main, which would lose its lines, has no assertion. |
| R-26 | 3 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I3: A client applies each rename of a step one time. Enforced: `crates/mu-model/src/layouts.rs`."] | fixed | c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  | severity? should-fix 0.73 | ver-2.5: I3 names crates/mu-model/src/layouts.rs as the place that applies each rename of a step one time. That file applies no step of a configuration. The check is in path of crates/mu-model/src/state/renames.rs, which stops at the held version, and crates/mu-model/src/configure.rs calls it.; ver-6.3: I3 names `crates/mu-model/src/layouts.rs` as the place that applies each rename one time. That file only picks the renames that a save sends. The check that skips a step the client already holds is `path` in `state/renames.rs`, which `configure.rs` calls. |
| R-27 | 3 | 3 | blocker | in-change | wrong-behaviour | ["path","crates/mu-server/src/store.rs",2170] | fixed | c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  | severity? should-fix 0.77 | mu layout block-rename with the name that the block has, also in another case, still writes. On the built-in layout `default`, `block-rename default main MAIN` makes a new layout file and sets it as the layout of the device. On a player layout it writes the file again and drops comments. The client saves nothing for the same rename. |
| R-28 | 3 | 3 | blocker | in-change | unmet-requirement | ["path","crates/mu-server/src/store.rs",1680] | fixed | c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  | scope? beyond-scope 0.80; severity? should-fix 0.72 | A save or edit that writes the same bytes keeps a step in the store, but GetClientConfig does not give it. The reload replaces the served client part only when the store hash differs, and the hash does not count the steps. The step shows only after a later write changes a file under clients/. |
| R-29 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/arrange.rs",3346] | fixed | c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  |  | The test of the scenario "An empty text" never looks at `show`. It compares `Layout::lines`, which holds only the place lines and no table, so it passes when an empty text is refused or leaves `show = ["pages"]`. |
| R-30 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/arrange.rs",2031] | fixed | c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  | severity? should-fix 0.73 | `enter_does_not_save` passes with the message of an unbound Enter removed. After `a-` no block is picked, so the usual last row already holds the part `ctrl+s save`, and `contains("ctrl+s")` is true without the message. No other test asserts the message. |
| R-31 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: The last row of arrange mode fits the screen"],"With the default keys, each form of the row SHALL fit a screen of 80 columns."] | fixed | c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  | severity? should-fix 0.68 | With a second block picked, the label holds two whole ids of up to 64 characters and the fit never shortens it. Two ids of 40 characters give a row of 98 columns at 80 columns with the default keys, so `esc drop` is cut off the screen. The delta removed the limit `and a built-in layout` of the main spec, so the sentence now covers this layout. |
| R-32 | 3 | 3 | should-fix | in-change | wrong-behaviour | ["path","docs/src/content/docs/guides/layouts.md",437] | fixed | c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  |  | The layouts guide says that a renamed output keeps its streams, right after the example `/block-rename main-2 channels`. The code leaves `show` unset for a name that mu gave, so that pane then shows the stream `channels` and no longer `main-2`. |
| R-33 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A renamed block keeps its lines"] | fixed | c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  |  | the requirement 'A renamed block keeps its lines' is PARTIAL: The code breaks "WHEN the old layout comes back, after an undo, `arrange-cancel` or a failed save, they SHALL go back too". Input: /block-rename main game on the built-in default while the server has a layout laptop. The save is refused, default comes back, and main is empty (ver-1). It also breaks "its panes SHALL keep their lines" for a second world with an entry of the same layout, whose lines during arrange mode go to a pane that no block shows (ver-2). The six scenarios hold and have tests. |
| R-34 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Other clients follow a rename"] | fixed | c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  |  | the requirement 'Other clients follow a rename' is PARTIAL: The code breaks "the client SHALL apply each one that it has not applied". Input: a client showed mine at v1, uses theirs, another client renames main-2 to channels in mine, and the first client uses mine again. It applies no rename, and channels is empty (ver-3). The test of the scenario "A layout that the client did not show" also passes with the check removed (ver-4). |
| R-35 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The server passes the renames of a save"] | fixed | c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  |  | the requirement 'The server passes the renames of a save' is PARTIAL: The five scenarios hold and have tests. The sentence "The server SHALL keep a step for each of the last 32 saves and edits of each layout in memory, also one with no rename, and `GetClientConfig` SHALL give them with the layout" does not hold for a save of `mine` with the plan that its file holds: GetClientConfig gives no step for that save, because the store hash stays the same (ver-2). |
| R-36 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"mu layout block-rename renames a block"] | fixed | c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  |  | the requirement 'mu layout block-rename renames a block' is PARTIAL: The two scenarios hold and have tests, and the leftover line goes to stderr. The sentence "The server SHALL apply it with the rules of `/block-rename`" does not hold for the same name: those rules say that it changes nothing, but `mu layout block-rename default main MAIN` writes a new layout file and sets the layout of the device (ver-1). |
| R-37 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Arrange mode sets what a pane shows"] | fixed | c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  |  | the requirement 'Arrange mode sets what a pane shows' is PARTIAL: The code holds. The only test of the scenario "An empty text" compares the place lines, which hold no table, so it passes with `show = ["pages"]` still set (ver-1). |
| R-38 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The save key saves and Esc restores"] | fixed | c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  |  | the requirement 'The save key saves and Esc restores' is PARTIAL: The code holds. The only test of the scenario "Enter does not save" checks the last row for `ctrl+s`, which the usual row with no pick also holds, so it passes with the message of Enter removed (ver-2). |
| R-39 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The last row of arrange mode fits the screen"] | fixed | c1aa23ddcd2f55bd2bf6fd4ab8171cac595eda44 | 3 |  |  | the requirement 'The last row of arrange mode fits the screen' is PARTIAL: The sentence `With the default keys, each form of the row SHALL fit a screen of 80 columns.` does not hold for a layout with two outputs whose ids have 40 characters each. With one picked and the other as the second block, the row takes 98 columns and `esc drop` is off the screen. Each scenario holds and has a test. See ver-1. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261221-201536.288.yaml | 1d699616b6943c4dcec3d783a8b9ef255b5d740d | sha256:aadc3491d21a204d898d4cb005b5f2fe3f64a0d9a30733bbdad74ba3884aefba |
| .changes/unreleased/Changed-20261221-121306.852.yaml | 2a25d608f02e8f4da3c65eda691fcdc7f2abcfd5 | sha256:4b870c1cae8550eedc6b9ef0dc43804d42b5a049283d63538adc26ef4ad56c8c |
| .changes/unreleased/Changed-20261221-201535.243.yaml | 5ed7b9ef1d4b2f0ef0649a69dcb0adc7ce6469c4 | sha256:d1298861cae9ea335054e416b78bf7f7d6033b022991084d58973627afb595f4 |
| crates/mu-cli/src/layout_verb.rs | 74645225e2544a70614100925ec76d3d930eb3b5 | sha256:988e4b76d192de46bae864b2ceb1d4a4c8ad9a03892be722f03c47147ca4211b |
| crates/mu-cli/tests/client.rs | 390b56ec4bbdf909f20e504ce9e02f1bc9c1e540 | sha256:1d706126637247e95b5e72981b46328e2edd80121c4a35e63f1ccb4d157d521d |
| crates/mu-cli/tests/client_library.rs | 891268af9757ce75e1b077929c0e23111b0d5894 | sha256:2b55785a1593fb2f687536e743f4dd0e04c4aaa48a1378caba2608b9e917eef0 |
| crates/mu-cli/tests/config_store.rs | a98771a0b486b3f7b2462ade3a83f7ac0a467106 | sha256:91a2e0d926a72f2e9747c58d6ecdaef1a5832e271b90cbd02f1e036063dd7388 |
| crates/mu-cli/tests/layout.rs | 8af1df78da31f90b6c5bbe8c406f3aec3056cee2 | sha256:87fc649b50d331a16127822f3f6c0d59c8b64ea5ebf4695558129ee5ef7eec63 |
| crates/mu-client/src/client.rs | 76de28acc6d08cbefe270b73894be27c49b12f06 | sha256:fbd807fcfdbdcc5c54790f2027c45461b035503fc1015c8deb80c0cd02bbeacb |
| crates/mu-client/src/lib.rs | bc1114a948eb769d4ae1f8f9362fc960739aaba3 | sha256:ff6d87ad7a40e34a6b33913fbd7d0073bbd9b85bbcdef1a0dd82b2730317a0a1 |
| crates/mu-config/src/entries.rs | 36802630ae49ff989d09053997858ed5c6433f07 | sha256:3230bc4b19ed290197e40d73ed595c97106714785f7195e1f383432f750444f4 |
| crates/mu-config/src/layout/change.rs | 862bb7afda2c91c31fc53d4b8237503d49d7f227 | sha256:225baabeeec1a1e9c0f740a0e26085e35e26f553f45879ab343b0f674ee8867c |
| crates/mu-config/src/layout/mod.rs | f217bd31d8cc35dcdf892d853eb4b908efcd569b | sha256:58eeb82275d7b889d80101e664c954b0e573bc2d7e5f0b7f9d55731719f17a00 |
| crates/mu-config/src/layout/table.rs | 51b705d6f291707a0a7b26beacb5f94057cb66d1 | sha256:cfe19562cc902c73da6b093561081f3ee2f1739ad241fe2c94835ed67a6939cb |
| crates/mu-config/tests/rename.rs | d62c9e8ecef466d39ecf82f2654ac30de2d9b020 | sha256:d15394ebb6cd0bc3aad9b24242329eede6ec6e39924f82747b99cd4ccb5b9f44 |
| crates/mu-model/src/calls.rs | 7f14b9c7cb4ea15b9ff769ab71a747ecd0e59bac | sha256:354330935c0286bfa115a18b6ffaf40f5c4657129ab993976d3c79feeebdebf0 |
| crates/mu-model/src/commands.rs | c3a5a54bc7b5e90207569cbfbcc4863d159ba9ad | sha256:fe4b1236c7f1e462373f5df6cfc863365cc5903c21963cedee1f4c616d0dd2fd |
| crates/mu-model/src/configure.rs | 927efa47e3c5e03824bfe4ffac0785b405514a7c | sha256:4fd3be2ce6e4e1b3735a2882aae122388fae6823171e832a69a2edf91a430540 |
| crates/mu-model/src/core.rs | 1e18ec8f1f400579d60ef8e519ed6d81f0daf154 | sha256:db0391f74e292c379ec0c6c42ac0c13f1cd10a7ab4f5713e62650314be5323a1 |
| crates/mu-model/src/edge.rs | e0dcee371ec3887526ffc88d5de6355b72b9b0a7 | sha256:3706c0745513d207e852b67d0a78d38fae332082b0e61b0d295593775a7c6695 |
| crates/mu-model/src/input.rs | 3a59687b76cf488923d43fab1742f3807ee7443b | sha256:255ff7b87d874e38fdfc72248ca5cf3a46f76f6413a3b5a51de47d5103b990c9 |
| crates/mu-model/src/layouts.rs | d88713e7b91686b8783445c1608a361976daeacf | sha256:413789e07836f26e541ad3aae806a2be185ccd16875ddaeb88b8c082e628327c |
| crates/mu-model/src/lib.rs | 0a6e8665e8d62b230a248bd6d031d42df69a084d | sha256:55ec6b7989d433dca83e6cb674288ecb1926d5b47fd4be0569b1226e62b6f100 |
| crates/mu-model/src/server.rs | a0952dd976d7185c462d6c7cfd6304149b650f65 | sha256:5d2d4ff39241c89d1190c03fdfcc58842fcd967b2ad4e3ed68b09d0919098106 |
| crates/mu-model/src/state.rs | 2330f9042a2a25c00aa2d6fcb89d7b461c2415ce | sha256:2e128e8e07a2dc3750d834322eb540ab4464bcce3dbba54c2aebe4dd4a7fc04d |
| crates/mu-model/src/state/layout_set.rs | 26597f47f704ed839e2f95f7730bc7a828be8021 | sha256:03b76c0b62574c996cb96fb3a751a663f44b3b934b592c5b3dcf2af221f9538c |
| crates/mu-model/src/state/layout_writes.rs | 8fb38eddf6cd799cf7c8c5cc671aa20e733af1b8 | sha256:62656288427115a5fbe017fcc60de84b70dff7271fafd6e82613a6842cd2c8de |
| crates/mu-model/src/state/lines.rs | 2c1da78846fd4facbdec6d4cbce6e0059951ca38 | sha256:a8a5b2cd3db537ceb035db48e042bb4d43ca5805e4eab8ca92ad3d06f52608ca |
| crates/mu-model/src/state/notices.rs | bd1296ed9cd257fa7b3292457234e259291705b3 | sha256:39fdb96198a5acd8560e026932e673fdd30cfd5c51cd9a101c907bb77781845a |
| crates/mu-model/src/state/renames.rs | d6cd6b3196ec979cf70d3ac315981ae0d330a2a4 | sha256:ba2b62216fe9a3d468579b9db0af3172d47c54f603796b47a45547111885649c |
| crates/mu-model/src/state/streams.rs | ee245c94b90fe87a1adf8f089b46bc8f574eac65 | sha256:d374424eefd7ccc63b20e4275bbab3294659982fcfb1ce446d76a2e26f654624 |
| crates/mu-model/src/state/tabs.rs | 8ed776c449f7ced5d98c5c59022f8ff5996b0174 | sha256:3e7442b5e59c0c8c95aaf6756c76868f456acda0dab0cb075d7f80de09fa17a1 |
| crates/mu-model/tests/changes.rs | 8991b6345de351e0b77eefdee76879d70479e374 | sha256:ec7208a9aba126731b5d6798fcc59c404e4fc3db06e2150edb7527ee5bc9b593 |
| crates/mu-model/tests/commands.rs | 0853b4e3aa54265abfef58e2ba5ab77e813703ea | sha256:a9460a3146fe4fe939ef79d6224cff5715f7ebbf195d5e17ff74474743153604 |
| crates/mu-model/tests/layout_edit.rs | f88016e76468d4a8a3c709004c5357c7ea870f5a | sha256:9a9e25a1763d1bc7f62c2a624188731814069362d6e6322371b762970cc07c4d |
| crates/mu-model/tests/layout_writes.rs | 412068d08502ccd786d69498fad463cadec59373 | sha256:a92e689362a5111f8a3ca859f88ab28ed1ec97233ac05775920336e16ca17882 |
| crates/mu-model/tests/rename.rs | 4ecee1fa49a483d0e03657aa9fd158fd642147aa | sha256:97d355599bde08847ead10953144b5269482e2cae0d1ffa5f2b239ebbdeaf138 |
| crates/mu-model/tests/streams.rs | f8534ed07a1b66c288f25caf002ce0a172074864 | sha256:7cecf8a0762b67a05ffb06b09bee55d42dab875d80cff9e2dfd0cc4c3a29dbcc |
| crates/mu-proto/proto/mu/v1/portal.proto | 7fe0e2bdba60ab2b72df8040193a67d67ed921c6 | sha256:229e61c02a3b54f1fb13c715d5274d51528361ddb3b987a2108ae02f4d4ed1a4 |
| crates/mu-server/src/lib.rs | b7259e23da78cb1c779bcdbdfa00c27f351a3e84 | sha256:d6f3b95396b646026fc375762f3b6d8905c3dcc28125b0d21073e2bb479faed7 |
| crates/mu-server/src/service.rs | 5d6b237a04fe5fcec613424d543fd5dfbd6ae512 | sha256:f2876f3e8229ea777c72bbab213bb090aee8c59adf2ddf65bad1a92be812bc74 |
| crates/mu-server/src/store.rs | 4333daa25d674c29e04f11af73bf3ee84bc4f22e | sha256:023653d202bae2960d7df6edebfc8e06e3a01f303c00150a1b3352ec4b9fdaae |
| crates/mu-server/tests/store.rs | ef9005418fd7f9d75e790d4f2fca388ecd3ef221 | sha256:8809f86fab71a2f642f15eb19824523e3ec793355437f52f8d6fc0ba35b1f795 |
| crates/mu-tui/src/arrange.rs | 13c7c025373ce214a09cb034a6d4161aad19f758 | sha256:8e47e6e2eab93f6b7e544db81143e55b83c93b11606c045ab45a73aeba57fba4 |
| crates/mu-tui/src/arrange_view.rs | 2f355d9e06a31d6be49f7832ef6267c7c2c6c17b | sha256:4ae35cc9095c08db7cc8f446d79d2c8c3293aa7ba884627a493dffa9dd548a94 |
| crates/mu-tui/src/dictionary.rs | 33a9e4f1ba0c6666f9191205adb39bb1426bd66d | sha256:7528451997da7a54bb8a52519cc917f03184eebe429a04bad2811c6887f9c22f |
| crates/mu-tui/src/editor.rs | 3b36b874f7fd8510200d6550b468d41413ab9866 | sha256:516d97087bb65308dfc5977ba42a7d390a80f42679692aa98aca061db0790818 |
| crates/mu-tui/src/keymap.rs | d3fba5647114f7edb7eed7adb27f5fabfe4dc396 | sha256:f6184780b67feacd195c911178071bd52c771a9a4382c7424f84da0e77ee1fb0 |
| crates/mu-tui/src/model.rs | 4a84380d1756d3db8634ef4553877daad6b8ef28 | sha256:42c4b1c671c2290d96037a1e316898f811226ff4e923a0eb2c1a837b64d41aa8 |
| crates/mu-tui/src/model/editors.rs | e88b20cd489dfe1ada6eae98fb46d9419ad4aecb | sha256:f4118df2b86a64b332f47c4ccabfc65cd5177efb41aa49d88b62ca259a6403ae |
| crates/mu-tui/src/registry.rs | 43c505ea60a4e5ae77208f1b23e792cd7db0094a | sha256:23161cc9436d8487226d4cd33c034cbdf1a23d60bfb9bb5ad327357044b6ccd4 |
| crates/mu-tui/src/update.rs | 163f0293460797e3f2deade1469446e4b196ad5c | sha256:1c3858be3cf671f2e30ab12f3fdc33ece42d4ae5516d38e37fb2a2b95b9d2fe6 |
| crates/mu-tui/src/view.rs | a4a36f46f6a630ef07ef1448e1226b972ed74e28 | sha256:6dfa68299ec5701ca94c58fffacd26809734fe5e5302390e7780d9af3cfe5e4b |
| crates/mu-tui/tests/app.rs | a200b46d4908f5265043a7be6c7604547cc37955 | sha256:399fc00d6aa34efb1b5da0d3c43a2794c68b60d912db0e1efcba636a73de7aa9 |
| crates/mu-tui/tests/arrange.rs | 16b1e56a78d94eb75ea9c7c3dd658208fa11c8bb | sha256:ecc3e3be8255396831daeaea92021be983484375c78f083fba5ef8dae64ceb0a |
| crates/mu-tui/tests/keymap.rs | b93ab940a45734f74b850c7b808aff040b1124eb | sha256:b90619b5868f17c0923ad332b0c97fe77dbd7a4aa985b65b9c463e0d070972f3 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | e8698e9b4258c5c5392ec2f92a3b7dfc5224fde3 | sha256:73b7538b9f6d761ca83e72dc8ee2cdc1f037b5439b609ca3696365be5e674946 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | 782c1b9edd9ae56b0f55d2e17953d79d63c0d918 | sha256:945189186e8979d91b2c9a92d774c75f620d6ca37ffd3071faf51ba8675eee35 |
| crates/mu-tui/tests/snapshots/arrange__the_look_of_a_pick.snap | 3bf5de08051a3e6f471a9d8c4e52c448f7d6404a | sha256:1ac76dfc8056b6df2562150017045e1a762ce3d9a39fe7d085c87341b66373c1 |
| crates/mu-tui/tests/snapshots/arrange__the_look_of_a_stack_in_arrange_mode.snap | 4358be3a9ad48d75cb47787f6b3bbd545a8260a6 | sha256:c78e39fb4436f0a10481f3e23907d6dcfe73af83f080bffce07a8d7ec5db3324 |
| crates/mu-tui/tests/snapshots/arrange__the_look_of_arrange_mode.snap | 7891353eb492fb6194a68f332d7d94f647e0cbdb | sha256:be8cad992bbdaa7708a11b1c99be8bd9569677882d1de336ae4954caee2bafbe |
| crates/mu-tui/tests/support/client.rs | 78eafdc044283c1f3551732fcbe8a8457c77bc67 | sha256:7774bd931ed443c1975c95400c912c27a099217e758759112f38038ae3dbb2e7 |
| docs/src/content/docs/decisions/command-names.md | 2d2ab5d6a0da293b81ca7d3c60de7cd28070bc75 | sha256:4906ef7cf0a1817a04c2303c2ab527a02e7ac8f42b56bcfec123fc89349d93e4 |
| docs/src/content/docs/glossary.md | 9918ef8f746d69080c4022958ebaac203cad0f54 | sha256:127a5518802494fe342874b99fe48e77e962e6c68fe7ac2905d608a3ba52c0b8 |
| docs/src/content/docs/guides/client.md | 81529d54fa2394b308e9310a2e5508a051887d93 | sha256:5dad4de037fbca4f49062bf3bbe39212c617a731927c574a6b45620cea9f7829 |
| docs/src/content/docs/guides/commands.md | f230423e2e3dd545d6fd15858025208323e0b18a | sha256:5a464d2cb91e633aba7b43f709a6d9fefdb053b166e84036bcffc16dc2da131d |
| docs/src/content/docs/guides/layouts.md | 8f89456cc572e659fa847b92981b2a4508184100 | sha256:c83ef0ff8085467e249d6972989346957365e09bb78e3cb052a13dbe3bf4c091 |
| openspec/changes/block-names/.openspec.yaml | ffd4c78e827c352d24c3ed530e2a32055ef1798f |  |
| openspec/changes/block-names/clarify.md | 118c0d2ebd7c92d2859c7e532e8bf7224f820780 |  |
| openspec/changes/block-names/design.md | 886b2334200cd92aa9385445d0d292d9f413c033 |  |
| openspec/changes/block-names/explore.md | 5d0180cf23a360ce311389b03023c4be6464cbcc |  |
| openspec/changes/block-names/proposal.md | d3055a5654f8a31529faaba58f380abaa98156f7 |  |
| openspec/changes/block-names/specs/client-config/spec.md | 4886a693ceb45680b73422a415c1680e256d9ac5 |  |
| openspec/changes/block-names/specs/client-layout/spec.md | e847b6a851943beb78e0a0a9127942496c791bbb |  |
| openspec/changes/block-names/specs/config-store/spec.md | 4381fdd140fe42545bd206bf8c308993ef67d6b3 |  |
| openspec/changes/block-names/specs/entry-view/spec.md | ebe7082cf96a07cc73b2ea5bbdf4fd40077bf13d |  |
| openspec/changes/block-names/specs/key-sequences/spec.md | 5be52a8862d09040b1f48c1db2f5f421333fd54f |  |
| openspec/changes/block-names/specs/layout-editing/spec.md | d90ec22792ca6a30d0b6e34da801e7af404afc7b |  |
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
