---
verdict: changes-requested
phase: implementation
reviewed_at: 2027-01-01T16:06:41+00:00
head: c629018072bd556109400f0a73afa2a4b92c7352
round: 3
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
| R-18 | verify | blocker | in-change | A command run from a bound editor whose tab is a conversation of another world goes into the history of that world, but the requirement sends each command to the current world. The delta contradicts itself: 'Each conversation has its own history' asks for what the code does. | crates/mu-model/src/commands.rs:423 — "let typed_in = target.map_or(world, \|target\| target.world_or(world));" | Keep the code, which follows D2 and D5. In specs/terminal-client/spec.md, limit the sentence to what holds: a command goes into the part of its editor, in the world of the conversation for a bound editor on a conversation, and in the current world for each other editor. |  |  | unmet-requirement |
| R-19 | verify | blocker | in-change | A layout step that renames an output and also changes something else, such as a size, drops the tabs of that output. Example: in arrange mode rename `comms` to `talk`, resize it, then cancel. The cancel takes back both in one step, so `only_renames` is false and the tabs are not adopted. `keep_layout` then looks for `comms` in the old layout, which holds `talk`, and drops the tabs. A second client that gets a rename and a resize in one configuration loses them too, and an editor bound to the output falls back to the tab `all`. | specs/client-layout/spec.md > Requirement: A tab lasts until the layout on the screen changes — "Another change of the layout SHALL keep the tabs." | In `relayout`, apply the renames to the layout from before the change and record that as the layout of the tabs, so `unchanged` compares each output under its new name. Add a test that renames and resizes `comms` in one edit, ends it with no save, and asserts that the tab is still in front. |  |  | wrong-behaviour |
| R-20 | verify | blocker | in-change | `a_new_layout_gives_new_tab_ids` is the test of the changed `worlds`, and it passes with the drop of the tabs removed. A table with `worlds` gives the pane another owner in `key_of`, so the test reads a new pane with new tab ids, whatever `unchanged` and `keep_layout` do. | crates/mu-model/tests/seen.rs:904 — "another_comms_layout(&rig, \|comms\| comms.worlds = vec!["*".to_owned()]);" | Let this test change `show` or `omit`, which keep the pane key. For `worlds`, set `worlds = ["*"]`, take a snapshot, go back to the first table, and assert that `comms` has only the tab `all`. |  |  | false-test |
| R-21 | verify | blocker | in-change | The refusal of a pull into another target reads only the target in the loaded list, and the store never compares the target in the file. Client A has the list open with the free unbound draft `hello`. Client B pulls it into `reply` on Bob, which writes the target Bob, and quits. Enter in client A then puts the text for Bob into the main editor, with no warning, and the file loses the target. | specs/draft-list/spec.md > Requirement: A draft of a conversation goes only to that conversation — "THEN the client SHALL change no editor and give a warning that names the target." | In DraftStore::pull, read the world and the target of the row in the same transaction. If the row has a target and it or the world differs from that of the editor, give a new TakeError that holds the target, change nothing, and show the warning that names it. Add a store test that changes the target after the list was read. |  |  | wrong-behaviour |
| R-27 | verify | blocker | in-change | the requirement 'The table editor-target sets the label and the mark' is PARTIAL: The code holds, but the scenario `Other words and a mark` has no test that fails without its THEN. Its test `other_words_and_a_mark` only reads the settings back with `mu config show`. No test of mu-model or mu-tui gives a client a configuration with `editor_target`. So `State::editor_target_of` can return the defaults, or `target_label` and `tab_cells` can use a fixed `to <tab>` and `~`, and each test still passes. Fix: add a test in crates/mu-tui/tests/editor_targets.rs that applies a `GetClientConfigResponse` with the `editor_target` label `> {tab}` and the draft mark `✎`, types text on the tab `Bob`, clicks `Joe`, and asserts `> Joe` on the line below the editor and `Bob✎` in the title row. | review > requirement — "The table editor-target sets the label and the mark" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-28 | verify | blocker | in-change | the requirement 'A tab lasts until the layout on the screen changes' is PARTIAL: The code breaks the sentence `Another change of the layout SHALL keep the tabs.` Input: in arrange mode the user renames `comms` to `talk`, resizes it and cancels. The output `comms` is back with the same `group`, `show`, `omit` and `worlds`, but its tabs beside `all` are gone, because the one step holds a rename and a size. The four scenarios themselves hold. See ver-1. | review > requirement — "A tab lasts until the layout on the screen changes" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-29 | verify | blocker | in-change | the requirement 'A draft of a conversation goes only to that conversation' is PARTIAL: Both scenarios hold and have tests that fail without the behavior, and the row shows the target. The sentence `IF the user pulls such a draft into an editor whose target is not the same, THEN the client SHALL change no editor and give a warning that names the target` breaks on one input: a draft that was unbound when client A loaded its list, and that client B then pulled into the conversation with Bob and left free. Enter in client A puts it into the main editor with no warning, because only the loaded list is compared and DraftStore::pull does not compare the target of the row (ver-1). | review > requirement — "A draft of a conversation goes only to that conversation" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-30 | verify | blocker | in-change | the requirement 'A bound editor takes the tab in front as its target' is PARTIAL: The code holds. Two scenarios have no test of their THEN. For A hidden output keeps the target, no test sends from `reply` while another block hides `pages` (ver-1). For No output of the binding, no test draws the line below an editor with no target (ver-2). | review > requirement — "A bound editor takes the tab in front as its target" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-31 | verify | blocker | in-change | the requirement 'A bound editor sends a page to its target' is PARTIAL: The code holds, and seven of the eight scenarios have a test. For A client command in a bound editor, no test checks that the search view opens (ver-3). | review > requirement — "A bound editor sends a page to its target" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-32 | verify | blocker | in-change | the requirement 'Each world keeps an input history' is PARTIAL: The code breaks the sentence 'A command of the client SHALL go to the current world.' Input: the current world is alpha/aria, `reply` is bound to an output with `group = "player"` and `worlds = ["*"]`, the tab `bryn:Bob` is in front, and the user runs `/search-open dragon` in `reply`. The command goes into the history of beta/bryn, not of alpha/aria. The code follows D2, D5 and the requirement 'Each conversation has its own history', so the sentence of the spec is what needs the fix. All seven scenarios hold and have a test. | review > requirement — "Each world keeps an input history" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-22 | verify | should-fix | in-change | An open draft list does not follow a rename of a bound editor. The list now holds the key of the editor with its tab, but a swap names keys with no tab, so the comparison in DraftList::swap fails. If another device renames `reply` while the list is open on Bob, Enter pulls the draft into the old key `reply`, which no pane shows. The list closes and the renamed editor stays empty. | crates/mu-tui/src/draft_list.rs:129 — "if self.target == *from {" | Compare only the owner and the block in DraftList::swap, and keep the tab of the target, as Editors::swap does. Add a test that renames a bound editor while the list is open and then pulls. |  |  | wrong-behaviour |
| R-23 | verify | should-fix | in-change | The test of the scenario A hidden output keeps the target presses no send key. It checks only the target in the snapshot. The bound send also compares the shown tab of the hidden output, and no test sends while another block hides the output, so a build that refuses that send passes. | crates/mu-model/tests/seen.rs:1574 — "assert_eq!(reply_target(&rig), Some(with("Bob")));" | In the test, give the world a page form, send `yes` from `reply` after PaneNext, and assert the one send `page Bob=yes` to `alpha/aria`. |  |  | false-test |
| R-24 | verify | should-fix | in-change | The test of the scenario No output of the binding checks only Target::Missing in the core. No test draws the label of an editor with no target: the label tests draw the tab all and a conversation. A client that draws no label for Target::Missing passes each test. | crates/mu-model/tests/seen.rs:1587 — "assert_eq!(reply_target(&rig), Some(Target::Missing));" | Add a test in crates/mu-tui/tests/editor_targets.rs with the layout of a_command_with_no_target that draws the screen and asserts that the line below `reply` holds ` no target ` and no `name=text`. |  |  | false-test |
| R-25 | verify | should-fix | in-change | The test of the scenario A client command in a bound editor runs /pane-tab-prev and checks only that no text goes and no warning comes. It does not check that the command did anything. No test checks that /search-open opens the search view from a bound editor; a_command_with_no_target runs it and does not look at the view. | crates/mu-model/tests/bound.rs:135 — "assert_eq!(enter(&rig, "/pane-tab-prev pages"), Vec::<String>::new());" | Add a test in crates/mu-tui/tests/editor_targets.rs: with the tab `Bob` in front, run `/search-open dragon` in `reply`, and assert that the search view is open and that no send goes. |  |  | false-test |
| R-26 | verify | should-fix | in-change | The last check of a_refused_page cannot fail. The returned `yes` is in `reply` with the cursor at its start, so the typed command becomes `/editor-set reply to noneyes`. The layout refuses that output, the binding stays, and the submit empties the editor. So the check never reads the editor with no binding, which it is there to prove empty. | crates/mu-tui/tests/editor_targets.rs:316 — "support::run_command(&mut app, "/editor-set reply to none");" | Empty `reply` before the command, or run the command from another editor as the_binding_goes does. Then assert that the layout has no binding of `reply` and that its text is empty. |  |  | false-test |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | a368b1f3ff965bc1ecb90fa78632dd5ff58e352d | 82215eca6b68fde66c87cc26b6aace8887c6275f587132b420d703fc47a85941 | 044ae0dcc612 | changes-requested | 17 | 0 | 0 | 0 |  |
| 2 | plan | check | 44f9d7f6577879bc075235070c8c61817c575159 | c39cbe8f408440c8122af82520b025a4810782b76749ac6bebf4fffe43cf80c9 | d08348906551 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | c629018072bd556109400f0a73afa2a4b92c7352 | 4c00f0f3f163faf8f1974f93f667ec00e9caaebbf9002ac403d3691f23c3aa55 | e9e9d0912eea | changes-requested | 15 | 0 | 0 | 17 |  |

## Judge

judge: 18 questions, 0.001 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The table editor-target sets the label and the mark | PARTIAL | crates/mu-config/src/layer.rs:559 — "pub fn target(&self) -> Result<EditorTarget, (&'static str, FieldError)> {"; crates/mu-model/src/configure.rs:251 — "table.target().unwrap_or_else(\|(path, error)\| {"; crates/mu-tui/src/view.rs:96 — "let mut text = settings.label.render(&conversation.tab);"; crates/mu-tui/src/geometry.rs:216 — "let draft_mark = &model.seen.configuration.target.draft_mark;"; crates/mu-cli/tests/config_store.rs:3041 — "let output = show_dir(&dir).await;"; crates/mu-cli/tests/config_store.rs:3065 — "&["clients/global.toml", "editor-target.label"],"; crates/mu-config/tests/layer.rs:259 — "assert_eq!(target_fault(&text(64)), None, "{field}");" | The code holds, but the scenario `Other words and a mark` has no test that fails without its THEN. Its test `other_words_and_a_mark` only reads the settings back with `mu config show`. No test of mu-model or mu-tui gives a client a configuration with `editor_target`. So `State::editor_target_of` can return the defaults, or `target_label` and `tab_cells` can use a fixed `to <tab>` and `~`, and each test still passes. Fix: add a test in crates/mu-tui/tests/editor_targets.rs that applies a `GetClientConfigResponse` with the `editor_target` label `> {tab}` and the draft mark `✎`, types text on the tab `Bob`, clicks `Joe`, and asserts `> Joe` on the line below the editor and `Bob✎` in the title row. | 3 |
| The fields of a client layer | MET | crates/mu-config/src/layer.rs:116 — "#[serde(deny_unknown_fields)]"; crates/mu-config/src/layer.rs:160 — "pub editor_target: Option<EditorTargetTable>,"; crates/mu-cli/tests/config_store.rs:1118 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "server"]);"; crates/mu-cli/tests/config_store.rs:1124 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "colour"]);"; crates/mu-cli/tests/config_store.rs:1276 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml:1:"]);"; crates/mu-cli/tests/config_store.rs:1292 — "one_line_with(&output, &["clients/global.toml"]);"; crates/mu-cli/tests/config_store.rs:1810 — "assert!(stderr(&output).is_empty(), "{}", stderr(&output));"; crates/mu-cli/tests/config_store.rs:1828 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "layout"]);"; crates/mu-cli/tests/config_store.rs:1834 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "colour"]);"; crates/mu-cli/tests/config_store.rs:1926 — ""world-layouts.\\"alpha/aria\\" = \\"bare\\" # clients/global.toml"" |  | 3 |
| A layout can set the target of an editor | MET | crates/mu-config/src/layout/table.rs:344 — "format!("editors.{block}: this block is no `editor`"),"; crates/mu-config/src/layout/table.rs:99 — "#[serde(deny_unknown_fields)]"; crates/mu-config/src/layout/table.rs:316 — "LayoutError::whole(&file.to, format!("editors.{editor}.to: {reason}"))"; crates/mu-cli/tests/layout.rs:2271 — "shown.contains("[editors.editor]\\nto = \\"pages\\"\\n"),"; crates/mu-config/tests/layout.rs:2842 — "assert!(text.contains("editors.main"), "{text}");"; crates/mu-config/tests/layout.rs:2848 — "assert!(text.contains("from"), "{text}");" |  | 3 |
| A layout can hold several editors | MET | crates/mu-tui/src/model.rs:740 — "return PaneKey::new(Owner::of(world), block.clone());"; crates/mu-tui/src/update.rs:1845 — "model.pose().set_text("");"; crates/mu-model/src/texts.rs:201 — "self.enter_history(Some(id), None, text);"; crates/mu-tui/tests/app.rs:3719 — "[("alpha/aria", "two")]"; crates/mu-tui/tests/app.rs:3733 — "assert_eq!(app.input(), "two");"; crates/mu-tui/tests/app.rs:3813 — "assert_eq!(text_of(&app, "alpha/aria", "scratch"), "one");"; crates/mu-cli/tests/layout.rs:356 — "bad_layout(&lines, &[FILE, "editor"]).await;" |  | 3 |
| A rule lies between each two panes | MET | crates/mu-config/src/layout/solve.rs:351 — "if lined { self.row_gap } else { 0 }"; crates/mu-config/src/layout/solve.rs:370 — "self.solved.dividers.push(Area {"; crates/mu-tui/tests/editor_targets.rs:239 — "row(&buffer, 23).contains("─ to Bob ─"),"; crates/mu-tui/tests/editor_targets.rs:244 — "assert_eq!(last_row, 23);"; crates/mu-cli/tests/client.rs:2386 — "assert_eq!(char_at(&rows[20], 56), Some('┴'), "{}", client.contents());"; crates/mu-tui/tests/editor_counts.rs:371 — "assert!(!found.contains('┴'), "{found}");" |  | 3 |
| A tab lasts until the layout on the screen changes | PARTIAL | crates/mu-model/src/state/tabs.rs:255 — ".extract_if(\|key, _\| !before.is_some_and(\|old\| unchanged(old, layout, &key.block)));"; crates/mu-model/src/state/renames.rs:252 — "if only_renames(&before, self.layout(), &renames) {"; crates/mu-model/tests/seen.rs:895 — "assert_eq!(tab_names(&rig, "comms"), ["[all]"]);"; crates/mu-model/tests/seen.rs:928 — "assert_eq!(tab_names(&rig, "comms"), ["all", "[chan-public]"]);" | The code breaks the sentence `Another change of the layout SHALL keep the tabs.` Input: in arrange mode the user renames `comms` to `talk`, resizes it and cancels. The output `comms` is back with the same `group`, `show`, `omit` and `worlds`, but its tabs beside `all` are gone, because the one step holds a rename and a size. The four scenarios themselves hold. See ver-1. | 3 |
| The entry pane-tab-send writes a page for the tab | MET | crates/mu-model/src/tab_commands.rs:51 — "let Some(output) = self.bound_output(seen) else {"; crates/mu-model/src/tab_commands.rs:200 — "let line = self.page_line(world, persons, text, "/pane-tab-send")?;"; crates/mu-model/src/tab_commands.rs:241 — "self.send_typed(Some(world), &line, SendMode::Whole, origin.as_ref())"; crates/mu-tui/src/model.rs:499 — "editor: Some(self.input_block()),"; crates/mu-model/tests/bound.rs:307 — "assert_eq!(enter(&rig, "/pane-tab-send hi"), ["page Bob=hi"]);"; crates/mu-cli/tests/client.rs:6467 — "("alpha/aria", "page Bob=see you")"; crates/mu-cli/tests/client.rs:6608 — "assert_eq!(event.text, "page \\"Jo Ann\\" Bob=:waves");"; crates/mu-cli/tests/client.rs:6639 — "("beta/bryn", "page Bob=hi")" |  | 3 |
| The entry pane-tab-send refuses with a reason | MET | crates/mu-model/src/tab_commands.rs:178 — "if text.trim().is_empty() {"; crates/mu-model/src/tab_commands.rs:183 — "return Err(persons_panes(&panes));"; crates/mu-model/src/tab_commands.rs:190 — "return Err(all_in_front());"; crates/mu-model/src/commands.rs:417 — "&& let Err(reason) = self.reply_check(seen, text)"; crates/mu-model/tests/seen.rs:1523 — "assert!(alert.contains(word), "{word}: {alert}");"; crates/mu-model/tests/seen.rs:1414 — ""no world is named beta/bryn, so /pane-tab-send sent nothing""; crates/mu-cli/tests/client.rs:6658 — "first_input_is_the_marker(session, client).await;" |  | 3 |
| The label of a bound editor has a style | MET | crates/mu-config/src/theme.rs:221 — "Self::EditorTarget => "editor-target","; crates/mu-config/src/theme.rs:222 — "Self::EditorTargetOpen => "editor-target-open","; crates/mu-tui/src/view.rs:92 — "info.patch(model.added(Part::EditorTargetOpen))"; crates/mu-tui/src/view.rs:100 — "(text, model.added(Part::EditorTarget))"; crates/mu-tui/tests/editor_targets.rs:348 — "assert!(before.iter().all(\|cell\| cell.style() == line.style()));"; crates/mu-tui/tests/editor_targets.rs:354 — "label.iter().all(\|cell\| cell.fg == Color::Indexed(75)),"; crates/mu-tui/tests/editor_targets.rs:365 — "assert!(label.iter().all(\|cell\| cell.fg == Color::Green));"; crates/mu-config/tests/theme.rs:254 — "assert_eq!(theme.style(part), &style, "{}", part.name());" |  | 3 |
| The draft mark has a style | MET | crates/mu-config/src/theme.rs:223 — "Self::TabDraft => "tab-draft","; crates/mu-tui/src/view.rs:1500 — "let mark = style.patch(model.added(Part::TabDraft));"; crates/mu-tui/tests/editor_targets.rs:469 — "assert_eq!(marked[3].fg, Color::Magenta);"; crates/mu-tui/tests/editor_targets.rs:470 — "assert!(marked[..3].iter().all(\|cell\| cell.fg != Color::Magenta));"; crates/mu-config/tests/theme.rs:150 — "Part::TabDraft," |  | 3 |
| A draft of a conversation goes only to that conversation | PARTIAL | crates/mu-tui/src/drafts.rs:509 — "&& (of != world \|\| own.as_ref() != Some(&theirs))"; crates/mu-tui/src/draft_list.rs:222 — "target.map_or_default(\|target\| one_line(&target_words(words, target)))"; crates/mu-drafts/src/lib.rs:404 — "SET world_id = ?2, editor = ?3, target = ?7, holder = ?4,"; crates/mu-tui/tests/editor_targets.rs:411 — "assert!(alert.contains("Bob"), "{alert}");"; crates/mu-tui/tests/editor_targets.rs:424 — "assert_eq!(app.input(), "secret");" | Both scenarios hold and have tests that fail without the behavior, and the row shows the target. The sentence `IF the user pulls such a draft into an editor whose target is not the same, THEN the client SHALL change no editor and give a warning that names the target` breaks on one input: a draft that was unbound when client A loaded its list, and that client B then pulled into the conversation with Bob and left free. Enter in client A puts it into the main editor with no warning, because only the loaded list is compared and DraftStore::pull does not compare the target of the row (ver-1). | 3 |
| An editor gets its draft back | MET | crates/mu-tui/src/drafts.rs:394 — "ask: core.ask_draft(world, key.block.clone(), state.draft.target_of(key)),"; crates/mu-tui/src/drafts.rs:170 — "self.set_text(&draft.text);"; crates/mu-tui/src/drafts.rs:688 — "let id = core.save_draft(id, world, key.block.clone(), target, text.clone());"; crates/mu-drafts/src/lib.rs:545 — "if target.as_ref() == wanted && locks.holder(holder.as_deref())? == DraftHolder::Nobody {"; crates/mu-tui/tests/editor_targets.rs:389 — "assert_eq!(app.input(), "yes, one mom");"; crates/mu-tui/tests/editor_targets.rs:391 — "assert_eq!(app.input(), "");"; crates/mu-drafts/tests/store.rs:217 — "assert_eq!(take(Some(&persons("bo AL"))).as_deref(), Some("two"));"; crates/mu-cli/tests/drafts.rs:108 — "editor_shows(&client, &["one", "twox"]).await;"; crates/mu-cli/tests/drafts.rs:136 — "editor_shows(&client, &["one"]).await;"; crates/mu-cli/tests/drafts.rs:184 — "editor_shows(&client, &["one"]).await;"; crates/mu-tui/tests/drafts.rs:127 — "assert_eq!(texts, ["one", "two"]);"; crates/mu-tui/tests/drafts.rs:138 — "assert_eq!(text(&app, "editor"), "two");"; crates/mu-tui/tests/drafts.rs:150 — "assert_eq!(text(&app, "notes"), "two");" |  | 3 |
| A bound editor takes the tab in front as its target | PARTIAL | crates/mu-model/src/target.rs:321 — "let placed = layout.holds(BlockKind::Output, output)"; crates/mu-model/tests/seen.rs:1565 — "assert_eq!(reply_target(&rig), Some(with("Joe")));"; crates/mu-model/tests/seen.rs:1574 — "assert_eq!(reply_target(&rig), Some(with("Bob")));"; crates/mu-model/tests/seen.rs:1587 — "assert_eq!(reply_target(&rig), Some(Target::Missing));" | The code holds. Two scenarios have no test of their THEN. For A hidden output keeps the target, no test sends from `reply` while another block hides `pages` (ver-1). For No output of the binding, no test draws the line below an editor with no target (ver-2). | 3 |
| A bound editor sends a page to its target | PARTIAL | crates/mu-model/src/target.rs:274 — "(self.page_line(world, &names, text, "the editor")?, text)"; crates/mu-model/tests/bound.rs:112 — "["page Bob=yes, one moment"]"; crates/mu-cli/tests/client.rs:6576 — "assert_eq!(next_input(&mut session).await, "page Bob = :'s hand raises");"; crates/mu-model/tests/bound.rs:135 — "assert_eq!(enter(&rig, "/pane-tab-prev pages"), Vec::<String>::new());" | The code holds, and seven of the eight scenarios have a test. For A client command in a bound editor, no test checks that the search view opens (ver-3). | 3 |
| A page command goes as typed | MET | crates/mu-model/src/target.rs:77 — "SendMode::Whole => vec![BoundLine::Typed(text)],"; crates/mu-model/tests/bound.rs:153 — "assert_eq!(enter(&on("Joe"), "p bob=hi"), ["p bob=hi"]);"; crates/mu-model/tests/bound.rs:160 — "["page Bob=page 3 is good\\nx=1"]"; crates/mu-model/tests/bound.rs:166 — "assert_eq!(enter(&bound(), "page bob=hi"), ["page bob=hi"]);" |  | 3 |
| The send keys keep their line breaks | MET | crates/mu-model/src/target.rs:107 — "SendMode::EachLine => lines(text).map(page).collect(),"; crates/mu-cli/tests/client.rs:6594 — "assert_eq!(next_input(&mut session).await, "page Bob=one%r%rtwo");"; crates/mu-model/tests/bound.rs:179 — "assert_eq!(enter(&on("Bob"), " \\n\\n"), Vec::<String>::new());"; crates/mu-model/tests/bound.rs:202 — "["p bob=one", "page bob=two"]" |  | 3 |
| A returned page goes back to its conversation | MET | crates/mu-model/src/texts.rs:148 — "let text = format!("{slash}{}{}", origin.names, origin.page);"; crates/mu-tui/src/model.rs:464 — "let key = returned_key(back.world, block, back.bound.as_ref());"; crates/mu-tui/tests/editor_targets.rs:315 — "assert_eq!(app.input(), "yes");"; crates/mu-model/tests/bound.rs:357 — "assert_eq!(returned(&rig), ["Jo=two"]);"; crates/mu-model/tests/bound.rs:376 — "assert_eq!(returned(&rig), ["one"]);" |  | 3 |
| A bound send needs the shown tab | MET | crates/mu-model/src/target.rs:249 — "if !shown \|\| !self.layouts.has_id(self.focused_name(), seen.layout) {"; crates/mu-tui/src/update.rs:1844 — "if sent != Sent::Refused {"; crates/mu-model/tests/bound.rs:218 — "["the tab on the screen changed first, so this command sent nothing"]" |  | 3 |
| The tab all starts a new page | MET | crates/mu-model/src/target.rs:42 — "(!names.is_empty() && !pose && !rest.trim().is_empty()).then_some((names, rest))"; crates/mu-model/tests/bound.rs:230 — "assert_eq!(front, Some(mu_model::Target::All));"; crates/mu-model/tests/bound.rs:257 — "refuses(&bound(), ":smiles =)", "name=text");"; crates/mu-model/tests/bound.rs:262 — "refuses(&bound(), "Jo\\nx=1", "name=text");" |  | 3 |
| A bound editor with no target sends nothing | MET | crates/mu-model/src/target.rs:73 — "return Err(NO_TARGET.to_owned());"; crates/mu-model/tests/bound.rs:275 — "refuses(&rig, "secret", "no target");" |  | 3 |
| The label names the target | MET | crates/mu-tui/src/view.rs:128 — ".set_stringn(pane.x + 1, row, &label, width, style);"; crates/mu-tui/tests/editor_targets.rs:197 — "assert!(line.starts_with("─ to Bob ─"), "{line}");"; crates/mu-tui/tests/editor_targets.rs:213 — "line.contains(" no target · name=text starts a page ")," |  | 3 |
| A long label still counts the persons | MET | crates/mu-tui/src/view.rs:98 — "text = settings.label.render(&conversation.short_tab());"; crates/mu-tui/src/view.rs:113 — "Some((format!(" {kept}{ELLIPSIS} "), style))"; crates/mu-tui/tests/editor_targets.rs:230 — "assert!(line.contains(" to Bartholomew+2 "), "{line}");" |  | 3 |
| Each conversation has its own unsent text | MET | crates/mu-tui/src/model.rs:747 — "tab: Some(target.tab_key()),"; crates/mu-tui/tests/editor_targets.rs:296 — "assert_eq!(app.input(), "yes, one mom");"; crates/mu-tui/tests/editor_targets.rs:338 — "assert_eq!(held(&app).as_deref(), Some("secret"));" |  | 3 |
| A tab with unsent text shows a mark | MET | crates/mu-tui/src/geometry.rs:223 — "let mark = if holds { draft_mark.as_str() } else { "" };"; crates/mu-tui/tests/editor_targets.rs:435 — "assert!(tabs.contains("Bob~"), "{tabs}");"; crates/mu-tui/tests/editor_targets.rs:444 — "assert!(tabs.contains("Bob~"), "{tabs}");"; crates/mu-tui/tests/editor_targets.rs:458 — "assert!(tabs.contains("Bob") && !tabs.contains('~'), "{tabs}");" |  | 3 |
| Each conversation has its own history | MET | crates/mu-model/src/target.rs:287 — "self.enter_history(Some(world), Some(target), text);"; crates/mu-model/src/commands.rs:424 — "self.enter_history(typed_in, target, text);"; crates/mu-model/src/texts.rs:523 — "Some(Target::Missing) => return,"; crates/mu-model/src/texts.rs:200 — "if origin.is_none() {"; crates/mu-model/src/history.rs:140 — "entries.filter(move \|entry\| entry.tab.as_ref() == tab)"; crates/mu-tui/src/update.rs:1541 — "Owner::World(world) => Some((world, key.tab)),"; crates/mu-tui/tests/editor_targets.rs:516 — "assert_eq!(up(&mut app), "yes");"; crates/mu-tui/tests/editor_targets.rs:528 — "assert_eq!(up(&mut app), "yes");"; crates/mu-tui/tests/editor_targets.rs:540 — "assert_eq!(app.input(), "");"; crates/mu-tui/tests/editor_targets.rs:560 — "assert_eq!(up(&mut app), "");"; crates/mu-tui/tests/editor_targets.rs:572 — "assert_eq!(up(&mut app), "look");"; crates/mu-tui/tests/editor_targets.rs:582 — "assert_eq!(app.history("alpha/aria"), Some(vec![]));" |  | 3 |
| The pane tab keys step the output of a bound editor | MET | crates/mu-model/src/tab_commands.rs:82 — "let bound = self.bound_output(seen).filter(\|block\| has_tabs(block));"; crates/mu-tui/src/model.rs:499 — "editor: Some(self.input_block()),"; crates/mu-tui/tests/editor_targets.rs:276 — "row(&buffer, reply_line).contains(" to Bob "),"; crates/mu-tui/tests/editor_targets.rs:281 — "row(&buffer, answer_line).contains(" to Bob ")," |  | 3 |
| A typed record keeps the destination | MET | crates/mu-model/src/texts.rs:525 — "Some(Target::Conversation(conversation)) => Some(conversation.persons.clone()),"; crates/mu-server/src/service.rs:1702 — "let metadata = typed_metadata(request.to.as_option())?;"; crates/mu-core/src/session.rs:2424 — "let event = self.record_typed(origin, &text, metadata, depth).await?;"; crates/mu-server/src/convert.rs:180 — ".destination()"; crates/mu-model/src/state/fill.rs:144 — "let to = event.typed_to.as_option()?;"; crates/mu-model/tests/bound.rs:390 — "assert_eq!((text.as_str(), to), ("yes", &Some(vec!["Bob".to_owned()])));"; crates/mu-cli/tests/typed.rs:177 — "assert_eq!(kept, to);"; crates/mu-model/tests/fill.rs:191 — "assert_eq!(history(&rig, ARIA), ["look"]);" |  | 3 |
| The fill keeps the rules of the history | MET | crates/mu-model/src/state/fill.rs:426 — "if text.is_empty() \|\| last == Some(&text) {"; crates/mu-model/src/state/fill.rs:431 — "if running.kept.len() == HISTORY_LIMIT {"; crates/mu-model/src/state/fill.rs:435 — "if running.kept.len() < HISTORY_LIMIT && answer.next != 0 {"; crates/mu-model/tests/fill.rs:439 — "assert_eq!(history(&rig, ARIA), wanted);"; crates/mu-model/tests/fill.rs:449 — "assert_eq!(history(&filled(&journal), ARIA), ["a", "b"]);"; crates/mu-model/tests/fill.rs:199 — "assert_eq!(history_for(&rig, "Joe"), ["yes"]);" |  | 3 |
| The editor-set command sets the target of an editor | MET | crates/mu-model/src/layouts.rs:307 — "Ok((editor, output)) => self.change_layout(Change::Editor(editor, output)),"; crates/mu-config/src/layout/mod.rs:264 — "if !self.holds(BlockKind::Editor, editor) {"; crates/mu-config/src/layout/mod.rs:274 — "\|\| self.table(&output).group != Some(Group::Player)"; crates/mu-model/tests/commands.rs:544 — "assert_eq!(bindings(&rig), [("reply".to_owned(), "pages".to_owned())]);"; crates/mu-model/tests/commands.rs:563 — "assert!(!saves(&rig, "/editor-set editor to main"));" |  | 3 |
| A rename keeps a binding | MET | crates/mu-config/src/layout/change.rs:339 — "match editors.remove(old) {"; crates/mu-config/src/layout/change.rs:357 — ".for_each(\|output\| output.clone_from(new));"; crates/mu-config/tests/rename.rs:51 — "assert_eq!(bindings(&renamed), [("reply", "talk")]);"; crates/mu-config/tests/rename.rs:58 — "assert_eq!(bindings(&renamed), [("answer", "pages")]);" |  | 3 |
| Each world keeps an input history | PARTIAL | crates/mu-model/src/history.rs:35 — "if text.is_empty() \|\| newest.is_some_and(\|entry\| entry.text == text) {"; crates/mu-model/src/history.rs:39 — "if self.entries.len() == HISTORY_LIMIT {"; crates/mu-model/src/texts.rs:523 — "Some(Target::Missing) => return,"; crates/mu-model/src/commands.rs:423 — "let typed_in = target.map_or(world, \|target\| target.world_or(world));"; crates/mu-tui/tests/app.rs:2497 — "assert_eq!(app.history("alpha/aria"), Some(vec!["one", "two"]));"; crates/mu-model/tests/history.rs:21 — "assert_eq!((past.len(), past.get(None, 0)), (1000, Some("1")));" | The code breaks the sentence 'A command of the client SHALL go to the current world.' Input: the current world is alpha/aria, `reply` is bound to an output with `group = "player"` and `worlds = ["*"]`, the tab `bryn:Bob` is in front, and the user runs `/search-open dragon` in `reply`. The command goes into the history of beta/bryn, not of alpha/aria. The code follows D2, D5 and the requirement 'Each conversation has its own history', so the sentence of the spec is what needs the fix. All seven scenarios hold and have a test. | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Other words and a mark | [{"file":"crates/mu-cli/tests/config_store.rs","test":"other_words_and_a_mark"}] | partial | pass | 3 |
| A label with no tab name | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_label_with_no_tab_name"}] | covered | pass | 3 |
| A server table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_server_table"}] | covered | pass | 3 |
| An unknown field | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_unknown_field"}] | covered | pass | 3 |
| Not TOML | [{"file":"crates/mu-cli/tests/config_store.rs","test":"not_toml"}] | covered | pass | 3 |
| A file that cannot be read | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_file_that_cannot_be_read"}] | covered | pass | 3 |
| The three new fields | [{"file":"crates/mu-cli/tests/config_store.rs","test":"the_three_new_fields"}] | covered | pass | 3 |
| A layout table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_layout_table"}] | covered | pass | 3 |
| An unknown field of tabs | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_unknown_field_of_tabs"}] | covered | pass | 3 |
| A world layouts table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_world_layouts_table"}] | covered | pass | 3 |
| A table of an editor | [{"file":"crates/mu-cli/tests/layout.rs","test":"plan_show_holds_a_binding"},{"file":"crates/mu-config/tests/layout.rs","test":"a_table_of_an_editor"}] | covered | pass | 3 |
| A table of an output | [{"file":"crates/mu-config/tests/layout.rs","test":"a_table_of_an_output"},{"file":"crates/mu-cli/tests/layout.rs","test":"a_table_of_the_editor"}] | partial | pass | 3 |
| Another field | [{"file":"crates/mu-config/tests/layout.rs","test":"another_field"},{"file":"crates/mu-cli/tests/layout.rs","test":"an_unknown_field_of_a_table"}] | partial | pass | 3 |
| Two editors keep two texts | [{"file":"crates/mu-tui/tests/app.rs","test":"two_editors_keep_two_texts"}] | covered | pass | 3 |
| Enter sends the editor with the input focus | [{"file":"crates/mu-tui/tests/app.rs","test":"enter_sends_the_editor_with_the_input_focus"}] | covered | pass | 3 |
| One text for each world | [{"file":"crates/mu-tui/tests/app.rs","test":"one_text_for_each_world"}] | covered | pass | 3 |
| A second editor with no id | [{"file":"crates/mu-cli/tests/layout.rs","test":"a_second_editor_with_no_id"}] | covered | pass | 3 |
| Five editors | [{"file":"crates/mu-cli/tests/layout.rs","test":"five_editors"}] | covered | pass | 3 |
| The joins of a rule | [{"file":"crates/mu-cli/tests/client.rs","test":"the_joins_of_a_rule"}] | covered | pass | 3 |
| No rule on the outer edge | [{"file":"crates/mu-cli/tests/client.rs","test":"no_rule_on_the_outer_edge"}] | covered | pass | 3 |
| A readout covers a join | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_readout_covers_a_join"}] | covered | pass | 3 |
| A bound editor at the bottom edge | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_bound_editor_at_the_bottom_edge"}] | covered | pass | 3 |
| A new layout drops the tabs | [{"file":"crates/mu-model/tests/seen.rs","test":"a_new_layout_drops_the_tabs"}] | covered | pass | 3 |
| A new client makes the tabs from the journal | [{"file":"crates/mu-cli/tests/client.rs","test":"a_new_client_makes_the_tabs_from_the_journal"}] | covered | pass | 3 |
| A resize keeps the tabs | [{"file":"crates/mu-model/tests/seen.rs","test":"a_resize_keeps_the_tabs"}] | covered | pass | 3 |
| A binding keeps the tabs | [{"file":"crates/mu-model/tests/seen.rs","test":"a_binding_keeps_the_tabs"},{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_binding_goes"}] | partial | pass | 3 |
| A reply to one person | [{"file":"crates/mu-cli/tests/client.rs","test":"a_reply_to_one_person"},{"file":"crates/mu-model/tests/seen.rs","test":"a_reply_acts_only_on_the_shown_tab"}] | covered | pass | 3 |
| A reply to two persons | [{"file":"crates/mu-cli/tests/client.rs","test":"a_reply_to_two_persons"},{"file":"crates/mu-model/tests/seen.rs","test":"a_reply_to_two_persons"}] | covered | pass | 3 |
| A reply goes to the world of the tab | [{"file":"crates/mu-cli/tests/client.rs","test":"a_reply_goes_to_the_world_of_the_tab"},{"file":"crates/mu-model/tests/seen.rs","test":"a_reply_goes_to_the_world_of_the_tab"}] | covered | pass | 3 |
| A bound editor picks the pane | [{"file":"crates/mu-model/tests/bound.rs","test":"a_bound_editor_picks_the_pane"}] | covered | pass | 3 |
| The tab all | [{"file":"crates/mu-cli/tests/client.rs","test":"a_reply_in_the_tab_all"},{"file":"crates/mu-model/tests/seen.rs","test":"each_refusal_of_a_reply_keeps_the_text"}] | covered | pass | 3 |
| No pane of persons | [{"file":"crates/mu-cli/tests/client.rs","test":"a_reply_with_no_pane_of_persons"},{"file":"crates/mu-model/tests/seen.rs","test":"each_refusal_of_a_reply_keeps_the_text"}] | covered | pass | 3 |
| Two panes of persons | [{"file":"crates/mu-cli/tests/client.rs","test":"a_reply_with_two_panes_of_persons"},{"file":"crates/mu-model/tests/seen.rs","test":"each_refusal_of_a_reply_keeps_the_text"}] | covered | pass | 3 |
| A world with no page form | [{"file":"crates/mu-cli/tests/client.rs","test":"a_reply_on_a_world_with_no_page_form"},{"file":"crates/mu-model/tests/seen.rs","test":"each_refusal_of_a_reply_keeps_the_text"}] | covered | pass | 3 |
| No text | [{"file":"crates/mu-cli/tests/client.rs","test":"a_reply_with_no_text"},{"file":"crates/mu-model/tests/seen.rs","test":"each_refusal_of_a_reply_keeps_the_text"}] | covered | pass | 3 |
| The world of the tab left the list | [{"file":"crates/mu-model/tests/seen.rs","test":"the_world_of_the_tab_left_the_list"}] | covered | pass | 3 |
| The label of no target stands out | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_label_of_no_target_stands_out"}] | covered | pass | 3 |
| A color for a conversation | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_color_for_a_conversation"}] | covered | pass | 3 |
| A color for the mark | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_color_for_the_mark"}] | covered | pass | 3 |
| Pull a page into an ordinary editor | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"pull_a_page_into_an_ordinary_editor"}] | covered | pass | 3 |
| Pull a page into its conversation | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"pull_a_page_into_its_conversation"}] | covered | pass | 3 |
| A quit and a restart | [{"file":"crates/mu-cli/tests/drafts.rs","test":"a_draft_of_two_lines_survives_a_quit"}] | covered | pass | 3 |
| A kill | [{"file":"crates/mu-cli/tests/drafts.rs","test":"a_draft_survives_a_kill"}] | covered | pass | 3 |
| Two editors | [{"file":"crates/mu-tui/tests/drafts.rs","test":"each_editor_gets_its_draft_one_time"}] | covered | pass | 3 |
| Two worlds | [{"file":"crates/mu-tui/tests/drafts.rs","test":"each_world_has_its_draft"}] | covered | pass | 3 |
| A rename of the world | [{"file":"crates/mu-cli/tests/drafts.rs","test":"a_draft_follows_a_renamed_world"}] | covered | pass | 3 |
| A layout that comes later | [{"file":"crates/mu-tui/tests/drafts.rs","test":"a_layout_that_brings_an_editor"}] | covered | pass | 3 |
| A draft of a conversation after a restart | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_draft_of_a_conversation_after_a_restart"},{"file":"crates/mu-drafts/tests/store.rs","test":"a_draft_goes_only_to_its_target"}] | covered | pass | 3 |
| The target follows a click | [{"file":"crates/mu-model/tests/seen.rs","test":"the_target_follows_a_click"},{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_line_of_the_tab_all"}] | covered | pass | 3 |
| A hidden output keeps the target | [{"file":"crates/mu-model/tests/seen.rs","test":"a_hidden_output_keeps_the_target"}] | partial | pass | 3 |
| No output of the binding | [{"file":"crates/mu-model/tests/seen.rs","test":"no_output_of_the_binding"}] | partial | pass | 3 |
| A reply to one person | [{"file":"crates/mu-model/tests/bound.rs","test":"a_reply_to_one_person"},{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_refused_page"}] | covered | pass | 3 |
| A pose | [{"file":"crates/mu-model/tests/bound.rs","test":"a_pose"}] | covered | pass | 3 |
| A semipose | [{"file":"crates/mu-model/tests/bound.rs","test":"a_semipose"}] | covered | pass | 3 |
| A semipose on an Evennia game | [{"file":"crates/mu-cli/tests/client.rs","test":"a_semipose_on_evennia"}] | covered | pass | 3 |
| A reply to two persons | [{"file":"crates/mu-cli/tests/client.rs","test":"a_bound_reply_to_two_persons"}] | covered | pass | 3 |
| A client command in a bound editor | [{"file":"crates/mu-model/tests/bound.rs","test":"a_client_command"}] | partial | pass | 3 |
| A text with two slashes | [{"file":"crates/mu-model/tests/bound.rs","test":"two_slashes"}] | covered | pass | 3 |
| A world with no page form | [{"file":"crates/mu-model/tests/bound.rs","test":"no_page_form"},{"file":"crates/mu-tui/tests/app.rs","test":"an_unknown_command"}] | covered | pass | 3 |
| A page for another person | [{"file":"crates/mu-model/tests/bound.rs","test":"a_page_for_another_person"}] | covered | pass | 3 |
| An equals sign on the second line | [{"file":"crates/mu-model/tests/bound.rs","test":"an_equals_sign_on_the_second_line"},{"file":"crates/mu-cli/tests/client.rs","test":"one_page_with_breaks"}] | covered | pass | 3 |
| A page command on the tab all | [{"file":"crates/mu-model/tests/bound.rs","test":"a_page_command_on_all"}] | covered | pass | 3 |
| One page with breaks | [{"file":"crates/mu-cli/tests/client.rs","test":"one_page_with_breaks"}] | covered | pass | 3 |
| A page for each line | [{"file":"crates/mu-model/tests/bound.rs","test":"a_page_for_each_line"}] | covered | pass | 3 |
| A blank text | [{"file":"crates/mu-model/tests/bound.rs","test":"a_blank_text"}] | covered | pass | 3 |
| A blank line between two pages | [{"file":"crates/mu-model/tests/bound.rs","test":"a_blank_line_between_two_pages"}] | covered | pass | 3 |
| A page for each line of a new page | [{"file":"crates/mu-model/tests/bound.rs","test":"a_page_for_each_line_of_a_new_page"}] | covered | pass | 3 |
| A page command of two lines | [{"file":"crates/mu-model/tests/bound.rs","test":"a_page_command_of_two_lines"}] | covered | pass | 3 |
| A refused page | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_refused_page"},{"file":"crates/mu-model/tests/bound.rs","test":"two_returned_pages_stay_apart"}] | covered | pass | 3 |
| A new page lost halfway | [{"file":"crates/mu-model/tests/bound.rs","test":"a_new_page_lost_halfway"}] | covered | pass | 3 |
| Another tab came to the front | [{"file":"crates/mu-model/tests/bound.rs","test":"a_bound_send_needs_the_shown_tab"},{"file":"crates/mu-tui/tests/app.rs","test":"an_unknown_command"}] | covered | pass | 3 |
| A new page | [{"file":"crates/mu-model/tests/bound.rs","test":"a_new_page"}] | covered | pass | 3 |
| A new page to two persons | [{"file":"crates/mu-model/tests/bound.rs","test":"a_new_page_to_two_persons"},{"file":"crates/mu-cli/tests/client.rs","test":"a_bound_reply_to_two_persons"}] | covered | pass | 3 |
| A new page with a pose | [{"file":"crates/mu-model/tests/bound.rs","test":"a_new_page_with_a_pose"}] | covered | pass | 3 |
| A pose with no name | [{"file":"crates/mu-model/tests/bound.rs","test":"a_pose_with_no_name"},{"file":"crates/mu-tui/tests/app.rs","test":"an_unknown_command"}] | covered | pass | 3 |
| An equals sign after the first line | [{"file":"crates/mu-model/tests/bound.rs","test":"an_equals_sign_after_the_first_line"},{"file":"crates/mu-tui/tests/app.rs","test":"an_unknown_command"}] | covered | pass | 3 |
| No name | [{"file":"crates/mu-model/tests/bound.rs","test":"no_name"},{"file":"crates/mu-tui/tests/app.rs","test":"an_unknown_command"}] | covered | pass | 3 |
| Enter with no target | [{"file":"crates/mu-model/tests/bound.rs","test":"enter_with_no_target"},{"file":"crates/mu-tui/tests/app.rs","test":"an_unknown_command"}] | covered | pass | 3 |
| The line of a bound editor | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_line_of_a_bound_editor"}] | covered | pass | 3 |
| The tab all | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_line_of_the_tab_all"}] | covered | pass | 3 |
| A long group of names | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_long_group_of_names"}] | covered | pass | 3 |
| A step to another tab and back | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_step_to_another_tab_and_back"}] | covered | pass | 3 |
| The binding goes | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_binding_goes"}] | covered | pass | 3 |
| A waiting reply | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_waiting_reply"}] | covered | pass | 3 |
| The mark after a restart | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_mark_after_a_restart"}] | covered | pass | 3 |
| The mark goes with the text | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_mark_goes_with_the_text"}] | covered | pass | 3 |
| Up in the conversation | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"up_in_the_conversation"}] | covered | pass | 3 |
| The same text to two persons | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_same_text_to_two_persons"}] | covered | pass | 3 |
| A walk stays with its conversation | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_walk_stays_with_its_conversation"}] | covered | pass | 3 |
| A command with no target | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_command_with_no_target"}] | covered | pass | 3 |
| Up in an editor with no binding | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"up_in_an_editor_with_no_binding"}] | covered | pass | 3 |
| Two outputs of pages | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"two_outputs_of_pages"}] | covered | pass | 3 |
| A reply leaves two records | [{"file":"crates/mu-model/tests/bound.rs","test":"a_reply_leaves_two_records"},{"file":"crates/mu-cli/tests/typed.rs","test":"a_record_keeps_its_destination"},{"file":"crates/mu-cli/tests/client.rs","test":"a_bound_reply_to_two_persons"}] | covered | pass | 3 |
| The history after a restart | [{"file":"crates/mu-model/tests/fill.rs","test":"the_history_after_a_restart"},{"file":"crates/mu-tui/tests/editor_targets.rs","test":"up_in_an_editor_with_no_binding"}] | covered | pass | 3 |
| More than 1000 texts | [{"file":"crates/mu-model/tests/fill.rs","test":"more_than_1000_texts"}] | covered | pass | 3 |
| A repeated text | [{"file":"crates/mu-model/tests/fill.rs","test":"a_repeated_text"}] | covered | pass | 3 |
| The same text to two persons | [{"file":"crates/mu-model/tests/fill.rs","test":"the_same_text_to_two_persons_after_a_restart"},{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_same_text_to_two_persons"}] | covered | pass | 3 |
| Bind an editor | [{"file":"crates/mu-model/tests/commands.rs","test":"bind_an_editor"},{"file":"crates/mu-cli/tests/layout.rs","test":"plan_show_holds_a_binding"}] | covered | pass | 3 |
| An output with no group of pages | [{"file":"crates/mu-model/tests/commands.rs","test":"an_output_with_no_group_of_pages"}] | covered | pass | 3 |
| Rename the output of a binding | [{"file":"crates/mu-config/tests/rename.rs","test":"rename_the_output_of_a_binding"},{"file":"crates/mu-model/tests/commands.rs","test":"block_rename_moves_the_table"}] | covered | pass | 3 |
| Rename a bound editor | [{"file":"crates/mu-config/tests/rename.rs","test":"rename_a_bound_editor"},{"file":"crates/mu-model/tests/commands.rs","test":"block_rename_renames_an_editor"}] | covered | pass | 3 |
| A send enters the history | [{"file":"crates/mu-tui/tests/app.rs","test":"a_send_enters_the_history"}] | covered | pass | 3 |
| A pose is one entry | [{"file":"crates/mu-tui/tests/app.rs","test":"a_pose_is_one_entry"}] | covered | pass | 3 |
| No empty entry | [{"file":"crates/mu-tui/tests/app.rs","test":"no_empty_entry"}] | covered | pass | 3 |
| Each world has its own history | [{"file":"crates/mu-tui/tests/app.rs","test":"each_world_has_its_own_history"}] | covered | pass | 3 |
| No repeat | [{"file":"crates/mu-tui/tests/app.rs","test":"no_repeat"}] | covered | pass | 3 |
| An escaped slash in the history | [{"file":"crates/mu-tui/tests/app.rs","test":"an_escaped_slash_in_the_history"}] | covered | pass | 3 |
| Down with no walk | [{"file":"crates/mu-tui/tests/app.rs","test":"down_with_no_walk"}] | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-config` (round 3)
- exit 0: `cargo nextest run -p mu-config -p mu-cli` (round 3)
- exit 0: `cargo nextest run -p mu-config -p mu-tui` (round 3)
- exit 0: `cargo nextest run -p mu-convert -p mu-cli` (round 3)
- exit 0: `cargo nextest run -p mu-core -p mu-server -p mu-model -p mu-cli` (round 3)
- exit 0: `cargo nextest run -p mu-drafts` (round 3)
- exit 0: `cargo nextest run -p mu-model -p mu-cli` (round 3)
- exit 0: `cargo nextest run -p mu-model -p mu-tui` (round 3)
- exit 0: `cargo nextest run -p mu-tui` (round 3)
- exit 0: `cargo nextest run -p mu-tui -p mu-cli` (round 3)
- exit 0: `mise run check` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_bound_reply_to_two_persons)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_new_client_makes_the_tabs_from_the_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_goes_to_the_world_of_the_tab)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_in_the_tab_all)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_on_a_world_with_no_page_form)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_to_one_person)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_to_two_persons)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_with_no_pane_of_persons)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_with_no_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_with_two_panes_of_persons)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_semipose_on_evennia)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_rule_on_the_outer_edge)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=one_page_with_breaks)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_joins_of_a_rule)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_file_that_cannot_be_read)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_label_with_no_tab_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_layout_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_server_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_world_layouts_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_tabs)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=not_toml)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=other_words_and_a_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_three_new_fields)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_draft_follows_a_renamed_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_draft_of_two_lines_survives_a_quit)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_draft_survives_a_kill)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_second_editor_with_no_id)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_table_of_the_editor)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_unknown_field_of_a_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=five_editors)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=plan_show_holds_a_binding)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test typed --locked -E 'test(=a_record_keeps_its_destination)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_table_of_an_editor)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_table_of_an_output)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=another_field)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --test rename --locked -E 'test(=rename_a_bound_editor)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --test rename --locked -E 'test(=rename_the_output_of_a_binding)'` (round 3)
- exit 0: `cargo nextest run -p mu-drafts --test store --locked -E 'test(=a_draft_goes_only_to_its_target)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_blank_line_between_two_pages)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_blank_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_bound_editor_picks_the_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_bound_send_needs_the_shown_tab)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_client_command)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_new_page)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_new_page_lost_halfway)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_new_page_to_two_persons)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_new_page_with_a_pose)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_page_command_of_two_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_page_command_on_all)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_page_for_another_person)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_page_for_each_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_page_for_each_line_of_a_new_page)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_pose)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_pose_with_no_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_reply_leaves_two_records)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_reply_to_one_person)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_semipose)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=an_equals_sign_after_the_first_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=an_equals_sign_on_the_second_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=enter_with_no_target)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=no_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=no_page_form)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=two_returned_pages_stay_apart)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=two_slashes)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=an_output_with_no_group_of_pages)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=bind_an_editor)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=block_rename_moves_the_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=block_rename_renames_an_editor)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test fill --locked -E 'test(=a_repeated_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test fill --locked -E 'test(=more_than_1000_texts)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test fill --locked -E 'test(=the_history_after_a_restart)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test fill --locked -E 'test(=the_same_text_to_two_persons_after_a_restart)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_binding_keeps_the_tabs)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_hidden_output_keeps_the_target)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_new_layout_drops_the_tabs)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_reply_acts_only_on_the_shown_tab)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_reply_goes_to_the_world_of_the_tab)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_reply_to_two_persons)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_resize_keeps_the_tabs)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=each_refusal_of_a_reply_keeps_the_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=no_output_of_the_binding)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_target_follows_a_click)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_world_of_the_tab_left_the_list)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_pose_is_one_entry)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_send_enters_the_history)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_escaped_slash_in_the_history)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_unknown_command)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=down_with_no_walk)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=each_world_has_its_own_history)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_sends_the_editor_with_the_input_focus)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_empty_entry)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_repeat)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_text_for_each_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_editors_keep_two_texts)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_layout_that_brings_an_editor)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=each_editor_gets_its_draft_one_time)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=each_world_has_its_draft)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=a_readout_covers_a_join)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=a_bound_editor_at_the_bottom_edge)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=a_color_for_a_conversation)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=a_color_for_the_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=a_command_with_no_target)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=a_draft_of_a_conversation_after_a_restart)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=a_long_group_of_names)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=a_refused_page)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=a_step_to_another_tab_and_back)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=a_waiting_reply)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=a_walk_stays_with_its_conversation)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=pull_a_page_into_an_ordinary_editor)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=pull_a_page_into_its_conversation)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=the_binding_goes)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=the_label_of_no_target_stands_out)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=the_line_of_a_bound_editor)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=the_line_of_the_tab_all)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=the_mark_after_a_restart)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=the_mark_goes_with_the_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=the_same_text_to_two_persons)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=two_outputs_of_pages)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=up_in_an_editor_with_no_binding)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=up_in_the_conversation)'` (round 3)

## Dropped

None.

## Lens notes

- verify: The read checks of tasks 2.4, 8.1 and 8.2 hold: commands.md, the change note and surfaces.md each make the statement.
- verify: Each task of apply.json is done.
- verify: D10 holds: the label goes through the template parser of label.rs with its set of fields as a parameter, and the table takes the merge and the reply path of [editor-counts].
- verify: No test gives [editor-target] an unknown field or a value of the wrong type. The code refuses both through deny_unknown_fields and the types, and no scenario names them.
- verify: The empty draft mark is tested as a setting only, in an_empty_draft_mark. By a read of geometry.rs, an empty mark draws nothing.
- verify: unlisted-edge: `mu layout describe` says of each editor `the text that the player types for the current world` (crates/mu-config/src/layout/solve.rs:724), also of an editor with a binding. No requirement states this text.
- verify: The rows `A table of an output` and `Another field` are partial, and their requirement is MET: a removal of either check fails its test in mu-config, and the path of the file comes from `layout_state`, which the tests of the tables of outputs in mu-cli assert.
- verify: unlisted-edge: the focused editor is bound to an output that the layout does not place, and another pane of persons is on the screen. `/pane-tab-send hi` then sends nothing, and the warning says that no pane on the screen has group = "player", which is not true. The cause is `reply_panes` in crates/mu-model/src/tab_commands.rs:60-62, which gives an empty list that `persons_panes` reads as no pane. The warning `no target` would name the true reason. No scenario states the result.
- verify: unlisted-edge: on the tab Bob, `/pane-tab-send p al=hi` that the server refuses comes back to the editor as `p al=hi`, because `tab_send` keeps only the page text. A second Enter reads it as a page command and pages al, not Bob. The same holds for a later line `p al=hi` of an Alt+Enter send. No scenario states the result.
- verify: The refusal requirement says that the core refuses if no pane on the screen has a block in front with `group = "player"`. For a focused bound editor whose output is behind another block, the code sends to that output. I graded this as correct, because the first requirement takes the output of a focused bound editor before the pane on the screen. The refusal sentence could name that exception, as it does for two panes.
- verify: docs/src/content/docs/guides/layouts.md lines 286 and 291 still say that `pane-tab-send` takes the one pane on the screen with `group = "player"`, and that it refuses when two such panes are on the screen. They do not name the exception for a focused bound editor. No requirement or read check of this batch covers the page.
- verify: This batch read the tests of `pane-tab-send` and the rest of crates/mu-model/tests/bound.rs and crates/mu-tui/tests/editor_targets.rs, and graded only its two requirements. The test of the bound pane runs in the core with no wait.
- verify: The open label adds the set fields of notice-info to the cells of the line (view.rs:91), so a field that notice-info leaves unset, such as a bg of [theme.rule] or the bold of rule-active under the mouse, still shows. The info notice of the statusline (view.rs:1655) and the counts over the limit (view.rs:157) read 'the style of' a notice part the same way, so the grade takes that reading.
- verify: No test asserts the style of the label for a missing target. It takes the same closure as the tab all (view.rs:102-103), and no scenario asks for it.
- verify: The row of a draft of several persons shows the names joined with `+` and cuts them with an ellipsis at a quarter of the width. The label reads `to <first name>+<n>` when it does not fit. The delta says `as the label shows it` and does not say whether the short form holds for the row, so this is no finding.
- verify: This batch read the code of the draft list, of the store and of the pull, and the tests of its two scenarios and of the format 2 in crates/mu-drafts/tests/store.rs up to line 620. It did not read the tests of the other batches as their grader does.
- verify: The tests of the two scenarios run the client and the stand-in file step by step with no wait, so no wait needs a proof.
- verify: No test runs a bound editor against the real drafts file through the writer thread: Writer::run in crates/mu-model/src/drafts.rs only hands the target to DraftStore, and the client side and the store side each have their own test.
- verify: unlisted-edge: two sends of one conversation that are both refused do not both come back to the editor. The first text goes into the editor and the second one into the history of the conversation, as two_returned_pages_stay_apart asserts and as D8 says for the text that was there.
- verify: unlisted-edge: with Alt+Enter, a later line that reads `p bob=x` goes as page text to the tab in front. If only that line comes back, it stands alone in the editor, and the next Enter sends it as a page command.
- verify: unlisted-edge: a refused `/pane-tab-send hi` from a bound editor comes back as `hi`, without the command. Enter then sends the same page.
- verify: The four findings are about tests only. The code at head does what each of the twelve requirements states.
- verify: The read checks of tasks.md belong to batch 1, so this batch did not read those documents.
- verify: The history search of a bound editor reads the history of the target (crates/mu-tui/src/update.rs:778 through history_of_input), but no test opens the search in a bound editor. No scenario asks for it, so the grade does not change.
- verify: a_command_with_no_target asserts the main editor only, as its scenario does. No test presses Up in the bound editor with no target, so a record under the key of the missing target would pass. The code at crates/mu-model/src/texts.rs:523 returns before any record.
- verify: Only pane-tab-next has a test with a bound editor. pane-tab-prev takes its block from the same function step_block.
- verify: The scenarios of a restart have no single test that fills the history and then presses Up in the drawn client. The fill and the Up key read the same History, and each part has a test.
- verify: unlisted-edge: an output can have the name `none`, and `/editor-set reply to none` then removes the binding, so no command binds an editor to that output. The requirement gives `to none` this meaning.
- verify: unlisted-edge: a rename of an output to a name that a leftover table `[editors.<name>]` has is refused, because the table then names a block that is no editor.
- verify: Each scenario of the requirement holds and has a test that fails without its behavior. Only the sentence about a command of the client lowers the grade.
- verify: No test fills two parts of one history to the limit. The tests of the 1000 entries in crates/mu-model/tests/history.rs use only the part with no binding, so a limit for each part would pass them. The code shares the limit, as the requirement says.
- verify: The doc comment of History::arrive says that a walk whose entry the limit drops moves to the new oldest entry of its part. When the part has no other entry, drop_oldest leaves the walk on the dropped number. Down still gives the draft back, so no text is lost.
- verify: No test runs a command from an editor bound to a shared pane with the tab of another world in front, so no test pins which history takes it.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["specs/editor-targets/spec.md","Requirement: Each conversation has its own unsent text"],"the editor SHALL keep the text for the old target and show the text for the new one"] | resolved | resolved in round 3 from fixed 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | No decision gives the open history walk a target. A world has one walk with one kept draft, so Up on Bob, a click on Joe and then Down put Bob's unsent text into the editor on Joe, and a send to Joe records it. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/editor-targets/spec.md","Requirement: Each conversation has its own history"],"The text that a bound editor sends or runs SHALL go into the history of its target, as the editor held it."] | resolved | resolved in round 3 from fixed 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | pap-2: D5 keeps one list for each world and does not change its rule for equal texts. That rule drops `yes` to Joe directly after `yes` to Bob, so Joe's history lacks it and no typed event is recorded for it.; ped-2: No test sends the same text to two targets in a row. `History::push` and `arrive` drop a text equal to the newest entry of the world, so `yes` to Bob and then `yes` to Joe leaves no `yes` in the history of Joe, and no typed event for it. |
| R-3 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/draft-list/spec.md","Scenario: Pull a page into an ordinary editor"],"the main editor is empty, the list is still open, and a warning line holds `Bob`"] | resolved | resolved in round 3 from fixed 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | D2 makes the lower-case sorted key the persons of a target, but the draft list must show `Bob` for a draft whose tab may not exist. No decision says which spelling D6 and D7 store, or how a stored spelling matches a tab. |
| R-4 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["explore.md","Not yet specified"],"The core sends to the tab that the client showed."] | resolved | resolved in round 3 from fixed 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | The exploration says that the core sends to the tab that the client showed. D3 passes only the editor. Ordinary text has no check of the shown layout or tab today, so a layout change from another device can send a page to a conversation that the label did not name. |
| R-5 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Invariants"],"I2: A text of one target shows in no editor with another target. Enforced: `crates/mu-tui/src/model/editors.rs`."] | resolved | resolved in round 3 from fixed 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | I2 is not held by editors.rs alone: an open history walk keeps one unsent text for each world in History, with no target. Up in `reply` on Bob and then Down in another editor or on another tab gives that place the unsent text of Bob. A send and `end_walk` also put that text into the history with no target. |
| R-6 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-config/spec.md","Requirement: The table editor-target sets the label and the mark"],"Each SHALL have at most 64 characters and no control character, and `label` SHALL hold `{tab}` one time."] | resolved | resolved in round 3 from fixed 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | The limits of `[editor-target]` have no test. Task 4.2 tests a label with no `{tab}` only. The texts of 64 and 65 characters, a control character, two times `{tab}` and the empty `draft-mark` are not in a task. The repository tests these edges for the label of the tabs. |
| R-7 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/input-history/spec.md","Requirement: A typed record keeps the destination"],"The server SHALL keep it with the `typed` event and give it back with that event."] | resolved | resolved in round 3 from fixed 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | The fill from the journal also drops a text equal to the one it kept last, with no look at the target, and the living requirement "The fill keeps the rules of the history" says so. The delta does not modify it, and `the_history_after_a_restart` uses two different texts. After a restart, one of two equal texts to Bob and Joe is gone. |
| R-8 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Invariants"],"I3: The page line of a bound editor is in no history."] | resolved | resolved in round 3 from fixed 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | I3 is not tested for `/pane-tab-send` in a bound editor. `tab_send` gives the page line to `send_text`, which records it in the history of the world, so Up in the main editor offers `page Bob=hi`. The test `a_bound_editor_picks_the_pane` asserts the player event only. |
| R-9 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/editor-targets/spec.md","Requirement: A bound editor sends a page to its target"],"the core SHALL write the page form of the world of that tab, with the names of the tab and the text, and send it to that world."] | resolved | resolved in round 3 from fixed 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | The empty text is not planned for a conversation. Only the tab `all` refuses a page with no text. Enter in an empty bound editor, and each blank line of Alt+Enter, writes `page Bob=` by the text of the requirements, while `/pane-tab-send` refuses an empty text today. |
| R-10 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D3: One function writes what a bound editor sends"],"A page command is `p` or `page` in any case, spaces,"] | resolved | resolved in round 3 from fixed 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | No test puts the first `=` after a line break. D3 reads a page command as `p` or `page`, a text with no `=`, and `=`, so on the tab of Bob the text `page 3 is good`, a line break and `x=1` counts as a page command and goes to the game as typed, not to Bob. On the tab `all`, the line break becomes a part of a name. |
| R-11 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D7: The drafts file gets a column of the target"],"`\\"none\\"`, `[]` for the tab `all`, or the names."] | resolved | resolved in round 3 from fixed 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | The saved target is "the names", but the key of a conversation is lower case and sorted, and a tab takes the first spelling that it sees. The plan does not say which form the draft and `mu.typed_to` hold, and no test restarts with another spelling or order. A draft saved for `Carol+Bob` is lost to a tab that comes back as `bob+carol` if the display names are compared. |
| R-12 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/client-layout/spec.md","Requirement: A tab lasts until the layout on the screen changes"],"Another change of the layout SHALL keep the tabs."] | resolved | resolved in round 3 from fixed 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | Four existing tests assert that a layout change with the same table of the output drops its tabs, and the modified requirement now keeps them. Task 3.1 names `a_new_layout_drops_the_tabs` as if it were new, and says nothing of the others: `a_new_layout_gives_new_tab_ids`, `a_line_after_a_layout_change_keeps_its_tab` and `a_new_layout_drops_the_state_of_each_tab`. |
| R-13 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: A rename keeps a binding"],"WHEN an editor is renamed, the client SHALL move its table to the new name."] | resolved | resolved in round 3 from fixed 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | The rename of an editor has no scenario and no named test. Task 2.1 plans the moves on a rename, and its one rename test renames the output. A build that leaves `[editors.reply]` behind on `/block-rename reply answer` passes, and the editor then sends its text to the world as typed. |
| R-14 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D3: One function writes what a bound editor sends"],"Each other text is page text, written with the page"] | resolved | resolved in round 3 from fixed 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | D3 writes a page line for a tab (world found, page form checked, form written) in the new target module, while reply_check of pane-tab-send keeps its own copy of the same chain. D3 shares only the choice of the pane, and Reuse says the module follows tab_commands.rs, not that both call one function. |
| R-15 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D10: The words and the styles are settings"],"`[editor-target]` follows `[editor-counts]`: the same layer merge"] | resolved | resolved in round 3 from fixed 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | editor-target.label is a new brace template with {tab}, but D10 follows [editor-counts], which has no template. The existing checked template of [tabs] label (Label, 64 characters, {{ and }} escapes, unknown field refused) is not named, so a second template rule would be written. |
| R-16 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D8: A sent page remembers where it came from"],"The client keeps, for each line that waits for the server, the target and the typed text of a bound"] | resolved | resolved in round 3 from fixed 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | D8 has the client keep target and typed text for each waiting line, but names neither the existing return path (Sends, Returns, take_returned, put_back) nor a reason to stand beside it. That path gives a refused line back by world, so a separate store can leave the page line in another editor or history. |
| R-17 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D9: The label and the row under a bound editor"],"starts on the rule below, and the counts get the columns that the label leaves."] | resolved | resolved in round 3 from fixed 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | The long label must end with an ellipsis, but D9 and Reuse name only the counts, which cut no text. The repository already has Profile::cut and text_row::ELLIPSIS for a cut by terminal cells. |
| R-18 | 3 | 3 | blocker | in-change | unmet-requirement | ["path","crates/mu-model/src/commands.rs",423] | fixed | 7fbca2ec21c31b28e185419b23dd0b99ba6631a9 | 3 |  |  | A command run from a bound editor whose tab is a conversation of another world goes into the history of that world, but the requirement sends each command to the current world. The delta contradicts itself: 'Each conversation has its own history' asks for what the code does. |
| R-19 | 3 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["specs/client-layout/spec.md","Requirement: A tab lasts until the layout on the screen changes"],"Another change of the layout SHALL keep the tabs."] | fixed | f666a7b9800b51d3f14a8923549abdce000c343e | 3 |  |  | A layout step that renames an output and also changes something else, such as a size, drops the tabs of that output. Example: in arrange mode rename `comms` to `talk`, resize it, then cancel. The cancel takes back both in one step, so `only_renames` is false and the tabs are not adopted. `keep_layout` then looks for `comms` in the old layout, which holds `talk`, and drops the tabs. A second client that gets a rename and a resize in one configuration loses them too, and an editor bound to the output falls back to the tab `all`. |
| R-20 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-model/tests/seen.rs",904] | fixed | 1b73e99dcdece9137169124cd50f4e782c36bee7 | 3 |  |  | `a_new_layout_gives_new_tab_ids` is the test of the changed `worlds`, and it passes with the drop of the tabs removed. A table with `worlds` gives the pane another owner in `key_of`, so the test reads a new pane with new tab ids, whatever `unchanged` and `keep_layout` do. |
| R-21 | 3 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["specs/draft-list/spec.md","Requirement: A draft of a conversation goes only to that conversation"],"THEN the client SHALL change no editor and give a warning that names the target."] | fixed | bde4631561d6d2766060f10bf54e01c23d067e0e | 3 |  |  | The refusal of a pull into another target reads only the target in the loaded list, and the store never compares the target in the file. Client A has the list open with the free unbound draft `hello`. Client B pulls it into `reply` on Bob, which writes the target Bob, and quits. Enter in client A then puts the text for Bob into the main editor, with no warning, and the file loses the target. |
| R-22 | 3 | 3 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-tui/src/draft_list.rs",129] | fixed | ab2bb339c62380d03532cd72ffd9cdd0c00b147a | 3 |  |  | An open draft list does not follow a rename of a bound editor. The list now holds the key of the editor with its tab, but a swap names keys with no tab, so the comparison in DraftList::swap fails. If another device renames `reply` while the list is open on Bob, Enter pulls the draft into the old key `reply`, which no pane shows. The list closes and the renamed editor stays empty. |
| R-23 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-model/tests/seen.rs",1574] | fixed | 1b73e99dcdece9137169124cd50f4e782c36bee7 | 3 |  |  | The test of the scenario A hidden output keeps the target presses no send key. It checks only the target in the snapshot. The bound send also compares the shown tab of the hidden output, and no test sends while another block hides the output, so a build that refuses that send passes. |
| R-24 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-model/tests/seen.rs",1587] | fixed | ab2bb339c62380d03532cd72ffd9cdd0c00b147a | 3 |  |  | The test of the scenario No output of the binding checks only Target::Missing in the core. No test draws the label of an editor with no target: the label tests draw the tab all and a conversation. A client that draws no label for Target::Missing passes each test. |
| R-25 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-model/tests/bound.rs",135] | fixed | ab2bb339c62380d03532cd72ffd9cdd0c00b147a | 3 |  |  | The test of the scenario A client command in a bound editor runs /pane-tab-prev and checks only that no text goes and no warning comes. It does not check that the command did anything. No test checks that /search-open opens the search view from a bound editor; a_command_with_no_target runs it and does not look at the view. |
| R-26 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/editor_targets.rs",316] | fixed | ab2bb339c62380d03532cd72ffd9cdd0c00b147a | 3 |  |  | The last check of a_refused_page cannot fail. The returned `yes` is in `reply` with the cursor at its start, so the typed command becomes `/editor-set reply to noneyes`. The layout refuses that output, the binding stays, and the submit empties the editor. So the check never reads the editor with no binding, which it is there to prove empty. |
| R-27 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The table editor-target sets the label and the mark"] | fixed | ab2bb339c62380d03532cd72ffd9cdd0c00b147a | 3 |  |  | the requirement 'The table editor-target sets the label and the mark' is PARTIAL: The code holds, but the scenario `Other words and a mark` has no test that fails without its THEN. Its test `other_words_and_a_mark` only reads the settings back with `mu config show`. No test of mu-model or mu-tui gives a client a configuration with `editor_target`. So `State::editor_target_of` can return the defaults, or `target_label` and `tab_cells` can use a fixed `to <tab>` and `~`, and each test still passes. Fix: add a test in crates/mu-tui/tests/editor_targets.rs that applies a `GetClientConfigResponse` with the `editor_target` label `> {tab}` and the draft mark `✎`, types text on the tab `Bob`, clicks `Joe`, and asserts `> Joe` on the line below the editor and `Bob✎` in the title row. |
| R-28 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A tab lasts until the layout on the screen changes"] | fixed | f666a7b9800b51d3f14a8923549abdce000c343e | 3 |  |  | the requirement 'A tab lasts until the layout on the screen changes' is PARTIAL: The code breaks the sentence `Another change of the layout SHALL keep the tabs.` Input: in arrange mode the user renames `comms` to `talk`, resizes it and cancels. The output `comms` is back with the same `group`, `show`, `omit` and `worlds`, but its tabs beside `all` are gone, because the one step holds a rename and a size. The four scenarios themselves hold. See ver-1. |
| R-29 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A draft of a conversation goes only to that conversation"] | fixed | bde4631561d6d2766060f10bf54e01c23d067e0e | 3 |  |  | the requirement 'A draft of a conversation goes only to that conversation' is PARTIAL: Both scenarios hold and have tests that fail without the behavior, and the row shows the target. The sentence `IF the user pulls such a draft into an editor whose target is not the same, THEN the client SHALL change no editor and give a warning that names the target` breaks on one input: a draft that was unbound when client A loaded its list, and that client B then pulled into the conversation with Bob and left free. Enter in client A puts it into the main editor with no warning, because only the loaded list is compared and DraftStore::pull does not compare the target of the row (ver-1). |
| R-30 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A bound editor takes the tab in front as its target"] | fixed | 1b73e99dcdece9137169124cd50f4e782c36bee7 | 3 |  |  | the requirement 'A bound editor takes the tab in front as its target' is PARTIAL: The code holds. Two scenarios have no test of their THEN. For A hidden output keeps the target, no test sends from `reply` while another block hides `pages` (ver-1). For No output of the binding, no test draws the line below an editor with no target (ver-2). |
| R-31 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A bound editor sends a page to its target"] | fixed | ab2bb339c62380d03532cd72ffd9cdd0c00b147a | 3 |  |  | the requirement 'A bound editor sends a page to its target' is PARTIAL: The code holds, and seven of the eight scenarios have a test. For A client command in a bound editor, no test checks that the search view opens (ver-3). |
| R-32 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Each world keeps an input history"] | fixed | 7fbca2ec21c31b28e185419b23dd0b99ba6631a9 | 3 |  |  | the requirement 'Each world keeps an input history' is PARTIAL: The code breaks the sentence 'A command of the client SHALL go to the current world.' Input: the current world is alpha/aria, `reply` is bound to an output with `group = "player"` and `worlds = ["*"]`, the tab `bryn:Bob` is in front, and the user runs `/search-open dragon` in `reply`. The command goes into the history of beta/bryn, not of alpha/aria. The code follows D2, D5 and the requirement 'Each conversation has its own history', so the sentence of the spec is what needs the fix. All seven scenarios hold and have a test. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20270101-105010.420.yaml | f43e1caea6cb56336e1f699881027af863a2e9c8 | sha256:69c5eb81e79a32f6f59ba3b1e863ef30aa157c0e0c59b0c6b2ecff8e11b77399 |
| Cargo.lock | 570b93be0b589ab741a96335c22f1b3abd04f036 | sha256:1b3df87db30bd7398bb9692a5236a341d491d8039be22bff359c512a20faff5f |
| crates/mu-cli/src/config_verb.rs | 6a0bd09fcc53e82b719bad99c027de5c525101d2 | sha256:3a7b1eb31f38a36beb7b268b7c89aa446d7357041aa75191939dcef9658faf25 |
| crates/mu-cli/src/layout_verb.rs | 30c3809458cf3fa205ee12739d40a73059e931cf | sha256:45d4c85137f1a805e8b6bd55c5f8163e4325e31d671ba9d5adcc1e5580c4f02b |
| crates/mu-cli/tests/client.rs | 506adf1ad2d1813a57ba7a90da369d47108d1334 | sha256:f17e67bd57901d3c1d8cc371b40397e58af11f6bc44f5a9cfbbf19307d775b56 |
| crates/mu-cli/tests/config_store.rs | 1bedb9210af3ccf0e1bc246ad8e3ed4c4ebbad32 | sha256:b8481c4c8fa7fb336834f63e025a11c0f0029f9483904c6b5efb26d319324f93 |
| crates/mu-cli/tests/layout.rs | cf4dd1504c19fb74147afff20dcf5d3fc571f370 | sha256:ed0f309f3e5551207fb36c7bb8f34af3af8d94dbfb1af187b27008c441482de6 |
| crates/mu-cli/tests/search.rs | 51ad0edc4017f3829125cc885d8b13e796566d7f | sha256:d1aa98c8b320db1bc4618f4b6b10d45adebe5dff5f5153bc985c54c7a52c3353 |
| crates/mu-cli/tests/support/mod.rs | ed20ed37d00d60f32326db7274224933f7f52b59 | sha256:5a25a795abc6c37bbe5a3f34aa954ec62a2b0ce54056f4a281f2c8e56e4c1f1d |
| crates/mu-cli/tests/typed.rs | b37706b04b75faf99aacdc6ae3d3a94035e11a7e | sha256:0555fd9db7a447fe9ef8cc3b373e955882dfa772f60d568a16166e15255c2d5d |
| crates/mu-cli/tests/workspace_boundary.rs | 67aafb65d17249943e5dff47f3a6a96ed0d1b5d8 | sha256:b457265ee044b2c4e5c4a91a654687a0bf347d201210caecee45ce7bf2e5f7f5 |
| crates/mu-cli/tests/worlds.rs | d1a7cf2c4f94d6cc200ede654294f16b38879548 | sha256:a7dff99f970efb6e8b63d0d4b70934e7774cf363b82aae53434a1f4cf78bd85d |
| crates/mu-client/src/client.rs | 6357575b4ba3433614a90fd95432cfeacfc29a23 | sha256:0908199a49f87d0de53a6302248225a07b2ef0fc9d35045101791b6cdbbb967e |
| crates/mu-client/src/sends.rs | f88f1c0b643dec213fe0a7d5a2c26d138c6779d2 | sha256:b5b448af46046de8efda454cc5e723da0f8832eb3f39d0b2bab6912b92440d56 |
| crates/mu-config/src/entries.rs | 4e53751415eb85e55f845d4a9219226d284d7d7f | sha256:89935269a6f6adf8c13d718dead3dad75ab166922f149c54d80ebf09733f8d0d |
| crates/mu-config/src/label.rs | 936945768f29e4a4b7fbad4772ebe179b7c51b3f | sha256:089fc90b347404be83c1e932a8e53bbc06b9b4f58fae00c4980ad8369d8ca679 |
| crates/mu-config/src/layer.rs | 59b50314f00a37bf3ee7ccec83a1311e1fc0e788 | sha256:19494701bca62b3f5c22f935f8b56e406733b8fe1adbd584271f97dd68541ea0 |
| crates/mu-config/src/layout/builtin.rs | c22f99e98c108afa875ff63b680a311c208f47e8 | sha256:a51dc72fd9a989bc843b5ec6345074f3318e0471d9125ae17be9c2ed229f3f22 |
| crates/mu-config/src/layout/change.rs | a35d2b2964073d32b99d7d158aa44c9754cb0b33 | sha256:f35f2cc45e1da8b9440035e41ae63261bc49e9ce2b38b6b6a7b2917f8fdd7e96 |
| crates/mu-config/src/layout/mod.rs | b9bab255bfb7274706410fd3444d276a4f463695 | sha256:7df7a6a73ccc1eccb4bd3dad518b233ce0baebeaa4f6a80ff870ee4e2d5013ac |
| crates/mu-config/src/layout/solve.rs | 564315e6caecce49e3d16dea92ae46ba3b2d1bfe | sha256:f1052488f63665290774d95c71fb70d7be32a1a04d01be438e95ea61f0f2e12f |
| crates/mu-config/src/layout/table.rs | 008ad46fd97d0d5f437102848aa47abe8f9da5b0 | sha256:81746a04be216f1b672f2746eaced82e75d1868fdb6634df5754fbc962edfe01 |
| crates/mu-config/src/lib.rs | 35c82f80952f7cb39c5dba0e050a1fb0935511fa | sha256:0dab522872e88c939c0475cdd3ae05258dd67f0c82b40af336f4d1e3d3f813d5 |
| crates/mu-config/src/theme.rs | a88c8f8d0487cc4edb04ab53a4903351f859e70f | sha256:edccd205812f229f3f80aa58ae23d859b0161e09fd3ceb107bab2d86f087927e |
| crates/mu-config/tests/layer.rs | 03fff7bb82fcfa4d74c35d1fc2d29e8d6f9b4827 | sha256:290028216a14030df7eecfe53e78791e277a7673ea71a716d240fe1db6bb000d |
| crates/mu-config/tests/layout.rs | 710d4edb8b17bd36b928b5e9a2afb65859afa292 | sha256:e53226cc7391e9d3fc6b118f59ea29bb3746c071c0d96e8a0c62ce4840afd1bb |
| crates/mu-config/tests/rename.rs | b6075ecc6dcf6d4836fa1a4cb9d7999fcf70628f | sha256:de64d7b0c0f0d324a4f6f17d70d5105aab69aca4d6d0077b7792849af4f56608 |
| crates/mu-config/tests/theme.rs | 04240e82b7bbf2e816899eed5fb12cfba1ea7992 | sha256:998640f7766f25bb1696e86cd00b3f5902f3dac83d97b932120af12712a03b29 |
| crates/mu-convert/src/lib.rs | c91b46c855456aec40fe7065d9cea77b1e162331 | sha256:3d7e3fd56ab134947bcb9c5530ff3d8e637319351b3c9e4071d1b16c527d2a58 |
| crates/mu-core/src/command.rs | 248059c5a02fb51a7ffeb969544e96207f6119e2 | sha256:b5f2b1fe854c85d59da4277b25289c2721cbd73e5f1ce9626189937f16eee54f |
| crates/mu-core/src/metadata.rs | b563b8299dcbb551f571517a4247ff4861b38a7a | sha256:567b4a49c1816a260f6abcc26df2beadf8a7335038064fd0657f32097493796d |
| crates/mu-core/src/portal.rs | 5e3e8d9a78f32c7474a7e1a607825abfa7d6e298 | sha256:33bd64e2af4e58198bac46917debf8bda2b9ec47c9491f7a8215d5f4434ab1a6 |
| crates/mu-core/src/session.rs | d4d5d098d5498fa40f2286c02f17af8fa4644f6c | sha256:2240baefc1de8334459e57fbb175def4b9eb62e4959f63ac1a1b1bc8358b688f |
| crates/mu-drafts/Cargo.toml | 852e67b8526edc1c85a5da735553f57f074375d8 | sha256:6d74013cec5dc26c752ecb35f297f6b08593ff782ad78764a8ab4f38e81216b9 |
| crates/mu-drafts/src/lib.rs | b18b43c965bdc6ea05329d0b16916d8aa7082260 | sha256:820b862f046de9985e3b6fb4addbd2236c3236184dd5df0aad0bf58c6b452034 |
| crates/mu-drafts/tests/store.rs | 3ac8687be179a1a7e828623171418bd47939865a | sha256:ec4b1cae11762567bb4987978397c91f1c51b5a5c1211c6bf5ae389389e7c90c |
| crates/mu-model/src/calls.rs | 803e4d4aed26cb7e5f5ec5b7c9edcc6df1212026 | sha256:6ef64f75e24ab6b4dce3a36b2f03f3d80b75d49a74876a0ba09f4ecd7834246f |
| crates/mu-model/src/commands.rs | 4ad5502bb74009bb4cd217054d50a7feeb4d2b72 | sha256:2c9bb463511b90f582cc070587131c8e1193a1aa0c5f34b5220cbe182817b239 |
| crates/mu-model/src/configure.rs | ffeebe2900e9d069776f83a37494a83d09fe5fa7 | sha256:f69e628e963a8374a83e8b0d995ddcd8d41aeb51bf56cde6be2b562706ad879a |
| crates/mu-model/src/core.rs | e82329b4a6ba089008988f5aefbd180940382e8f | sha256:ae688ea894606a915fe986c0526efc7c0645ee1e792c38485ba03e4940eeb427 |
| crates/mu-model/src/drafts.rs | 096c6483859b8c3946fc4ae7f96acc0ca137cbf0 | sha256:32a6959e0f1ac1968a5a8f1feff7b49e5331c528b1058267a6beb30dffa77c6d |
| crates/mu-model/src/edge.rs | 81b378587d9f0cfc2e3da0e93dbec7c00889bc7f | sha256:634fa5a81c2943fa4fdcb55f906083658d8407bd2f83364022d6fbf45fa8934c |
| crates/mu-model/src/history.rs | 02c20522493c01cdc2643ce764285f62e3ce9336 | sha256:957f419ec47c575341ca0124f6fa50f95938cf6ea56dd62b7ad7dfce789fe4d3 |
| crates/mu-model/src/input.rs | 111aa2d2607af1e45673d3c7caaa2bec8e2ed918 | sha256:cc389d30056586a55dfb68964d60fe2c9d3c9fd7b6aff3cabe581b4ca6f535dd |
| crates/mu-model/src/key.rs | 9c0c926161fc0ecb40f839f87e9f90e848204e2f | sha256:ca18e83a4ab8e61dbdc20af70c5d9bb7bf6421181b9b96fb9317902c813a88a0 |
| crates/mu-model/src/layouts.rs | b852ae5feec7d4930497eb7bfffbbef833c95cee | sha256:ceda8281af201c1b19239755692385b71f8c146cfb82e575263b482ceb25f0a8 |
| crates/mu-model/src/lib.rs | 20fda4f879c63e70d80a89f33d12cbe506ca2a68 | sha256:d0e26054a7959b2ffe1adfd4cb33ea87660c19460c94a77956113c6b03639a65 |
| crates/mu-model/src/server.rs | 4fb969bb85d9443b0172859d51df670e60169139 | sha256:6ba8afbc078e6b70ee30fa1aad33358b0b068d74aa040f01edf6b231efad1e9d |
| crates/mu-model/src/state.rs | 3082e08deb5dde623b0155ef80c7a36c870ee5f3 | sha256:f2eafb3992975d6ba23994c77e049f33fa0c7ef6ebf9fdf7c96517d7c092cfc9 |
| crates/mu-model/src/state/drafts.rs | 822c9cf2c0a8d8f6dd0a2b38b5e29c597344a618 | sha256:9deb6dea53a461a2ecad6309bb0468e5e58378c0fc77182612ac1a98319ee12a |
| crates/mu-model/src/state/fill.rs | 52623134f42a62d0d444c9c51b80cab9a698abbc | sha256:55c8e0e001540184e0c51a19a473c1950939844f92efbb8b71b4d4cb2c430c5e |
| crates/mu-model/src/state/paced.rs | 0c98c3dab84bbe5c90defb5123d2a59a4736c4ad | sha256:321e075187e1a87f70b10a3dfbd3958736206727d833df9b5f2eec336feed4a8 |
| crates/mu-model/src/state/renames.rs | 8012611a9ae630087739d1a01fad13f333eb0b31 | sha256:23c6f3514b76492bd125eeab07a596fa18cb8f7e01c4b88661d8e536bdba066e |
| crates/mu-model/src/state/session.rs | b2b15c5437af80c9e739f41144542eedebdedbbc | sha256:4a283af8f37814305137db0e11aaf8a8a63d79ececc85b28967d448e19032917 |
| crates/mu-model/src/state/tabs.rs | 1d3bc344154c4d3ff3fe2497675282feea9edcd8 | sha256:3e0d6b17b29988b28dd6c24ef34b4dd5e29ee6f09dbb8f1458df422103436c35 |
| crates/mu-model/src/tab_commands.rs | aab6cf4c1841eba36ca8e054c28901d4e5932187 | sha256:2478e207fbcc24ebb9a206e91af607767f8da7c6b495ab3a1d2a5ed7d8403df8 |
| crates/mu-model/src/target.rs | fe66142326069e942ebe22d783581511b73e5cb6 | sha256:103b2d9eb9ef18d6572d13344b791f6f8ed6ab74d395fc5d8e16fd13739e4af4 |
| crates/mu-model/src/texts.rs | 9213c875ad18032515eb8539779fcb22ae4cfeaf | sha256:5b5f4e48f2ae397ca4bcefcdd3e2c132cbf3327f6e250e8c27fa58713c54d105 |
| crates/mu-model/tests/bound.rs | 86873ea6abe17806ed91ea4084492e6d6fbfa772 | sha256:df32f9b094d6a80dc5a8b67ca578a9627d553ed20ca978f398759b6e93a44b2e |
| crates/mu-model/tests/commands.rs | a54c05aba9425312ee426e4b3414522cb7795d0a | sha256:712e3e480e37e14f73f1fc48a6a62e771780596270fee4873c1564954ddda316 |
| crates/mu-model/tests/drafts.rs | 5dd95229043c7f54fb3500fd9cb03eddc7a4ecd7 | sha256:2d3a0d88d86f985d1bee28c5006b3fa4f887ebac696cf8bdaab336df764470e9 |
| crates/mu-model/tests/fill.rs | 336dd7cfe288c38014df18c2238b137db630391f | sha256:b96ddf6b90cb486746f695cdfa4f5d111cb3168d37162766178059314114fe12 |
| crates/mu-model/tests/history.rs | a5af63ad4271e2454857e87666a89437f734565c | sha256:f379731eb0e308001a30981153a3d37282dd8817f6ccf105075a4b35fac69b24 |
| crates/mu-model/tests/paced.rs | f1886d82031eac7dbc12351864de1a80594679a2 | sha256:2098d247b663cfefdefb1283b83fe1b20d53efe21ce08902a614c14644f1845b |
| crates/mu-model/tests/seen.rs | bc0e372e1c04a72e5d45e8098aecb37c08646a37 | sha256:1d99eedd04a2d77645d2d7423fd03e32a6e5c12471ac96cdf6fbb8070f501592 |
| crates/mu-model/tests/support/mod.rs | acb09cfcbbcf6175725cee678c44f2077168a7a3 | sha256:54ccc7a4b83f4a1c5af3ed145ba1b1732968cc3b3684a926a336c2c723714724 |
| crates/mu-model/tests/texts.rs | 27265170c3ca1929c400ab84aaafb6dd80614c14 | sha256:4805da3538f59f95f92993fcdcdbc3ca81785077e8d3fbf6ada03fd3a8b913f0 |
| crates/mu-model/tests/world_ids.rs | bdc930e3e1e4986551413eb006880594cc24d102 | sha256:fdd76547c5ebf09073885fea7180e938a524c1ff1d521b355acfba0af2e5ef6b |
| crates/mu-proto/proto/mu/v1/portal.proto | 83525d136f6ca9d9bc80889a3e0ad3f911e30c47 | sha256:3c9c2886ca55a13c931359486ac4d778246b8ff5c7aa326a306f18aebef5af07 |
| crates/mu-server/src/convert.rs | c088892c6bad02bf47598bd79d977147075eb204 | sha256:70c2f33523f160a5d374473e1be33cf158a9fd6b4e53f96229fb27dbc5520f10 |
| crates/mu-server/src/service.rs | 7b459c2fc07db413996a4449b89a86adca6860e1 | sha256:4186c15d475014130766be8b839d5f8181b747a9a4352f98cd36ec409f87d463 |
| crates/mu-server/src/store.rs | 570901b0c3e62d080010c67cf94cdea56c77c3ec | sha256:19afd7a89fff888bb5b57a13a1149769e2fdade1bc05d586c1aeac8f450afcb7 |
| crates/mu-tui/src/arrange.rs | 3d9bb6a27cbdecf97c9c0528f8070af40987ba3b | sha256:5953e9d6ad2afc0e2cb7a2b87f671daca8d085ea5c62bb1bc1f41972a10cefc3 |
| crates/mu-tui/src/draft_list.rs | 7b3fddf2f665c929096177dd3e822d85943e5247 | sha256:23d36aefdc6d3a666e548faeee81c1a31ab4ca36de4a66b1df2e6fecaeed93cc |
| crates/mu-tui/src/drafts.rs | d10f3a6aae40533c3ba57a5dfba62f87994305ec | sha256:41070d8247eb1efee9511b9ee6ddc0059383d471770ea183d4663aee9082c10f |
| crates/mu-tui/src/geometry.rs | cebe0af3cc00156e7342b60cee77c2bef3f30c71 | sha256:a08e19ea6b8ea6fcafcf6f2d64c05d1668fbddeaa244012e864b575937df04a1 |
| crates/mu-tui/src/model.rs | c92d09110e574aef334050fbaac219b52e97a029 | sha256:7298c780871ff453b60756ecae7a402a8c08d193b2ea1243e1494bd9fbf54de6 |
| crates/mu-tui/src/model/editors.rs | a142c0a918a007489b507f3bc3a58a0ca273c8bd | sha256:a134c4d5ee3d170868a26ca422d24c6fd60ff0eb0a2d733707be83924f691f09 |
| crates/mu-tui/src/registry.rs | 84bf36c483262d3126327887ed14847a0ac5fa16 | sha256:76e8b3bec8d050113823599116dc1074948c1726810e68275dfb3aa7d3d08850 |
| crates/mu-tui/src/update.rs | af2008fd409c56e63ef158a097287f875f304fbe | sha256:23ff53bea7a720f03ff2c3ad68d7bb09ac87e9335dcdb5fef3e732e626d92094 |
| crates/mu-tui/src/view.rs | 3d39619595d7fedc0688e115dba59c3888b93766 | sha256:de6b5ac428ff8d7d32027ef6647d7b5cf7a9f3c50225f3a2ee61899a492c9495 |
| crates/mu-tui/tests/editor_targets.rs | 3ad2536d8255370961229d5c40cdfa99ee97a199 | sha256:eedbab30b9b014b3e1313301e9b5921babfac94999e46e4f497f28e54aa07356 |
| crates/mu-tui/tests/history_search.rs | 47c5f681aaacdfc40cbc550232728308e4dd69bd | sha256:50a29e5e2e9e5aa10df4dd09f24de60d37c013dc28fc0c16e9dc10dcff45aad0 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | 349abab3b0a4d43848e0346ef05727f88102a795 | sha256:5bfefd8c11b1b141134cbf52d078eda89b7a37d01e041bda205502e7890fa2d9 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | 9ec9babfee26c18e46e76022b2ccdf17ee0bc92a | sha256:a0a4c0433ee81dd0ba2de52cd65e909795d58529dabb0a2c98ff9784a9ba7c8f |
| crates/mu-tui/tests/support/client.rs | 0b34aab8f23786759a0e9018040cfefdb96496bb | sha256:5bdeb5af5c4daade489fa2fe12dcdbe17466227b87a70ab78a9d319e9bf0217d |
| crates/mu-tui/tests/support/mod.rs | e252ee3d5dd6ec13f3e795596b0611016245ecdb | sha256:6cc86687764dea5d28ca5bcd53458aa8007930e0546add8fe7ab9c96522db5f1 |
| crates/mu-tui/tests/support/rows.rs | 0ec4cacebeaa733519e4364cea1f8b2333898485 | sha256:56b586f79306d8f1f6ea781b04438cdbc09b4a93a928c560095678cefadb8bf9 |
| crates/mu-tui/tests/update.rs | 21bc1558a2170518d624fd221ec0f46a91616f55 | sha256:7fd16247b597db21e8faed6ca6bde094c63ea82c6a704277c535d03b9a32d2b0 |
| docs/src/content/docs/architecture/server-and-clients.mdx | 81026ad630d3149c1c70fe0a4212eb20b6421296 | sha256:b4dcf145455f02b7005790dc9a2f161418bb48eb2740553a5cd4bfeb18ec826d |
| docs/src/content/docs/architecture/terminal-client.mdx | 037e78c79d2d84ac0122e332568e189e37fd4a60 | sha256:0e69ce103e7f3c3c9cece6c5669b5a9c1190ffa6842834c92400eb8ffb9aa739 |
| docs/src/content/docs/decisions/command-names.md | 2ca3de574e341a20986441f7341f5fccd4221a19 | sha256:85577fe4009ea72d785a47cec31045a6a5efe6e7c351d107fab9f4410f354777 |
| docs/src/content/docs/decisions/journal-storage.md | 4902672ab92d3cc890ac1ee4ed141b9ab18e754a | sha256:2a3dc2b0256586bd1086f0c1b1ee7f432af8a24985bcd14b7604902bcfde6b67 |
| docs/src/content/docs/decisions/surfaces.md | 72ceabfbec62770da433709992b698de6a67b819 | sha256:0aba8b197024918986b3161caae9223fb891291aa63c5dc7ae05f0c44a7f192d |
| docs/src/content/docs/glossary.md | 0f42f832a53aae6db8d041cd3b68798f93615af7 | sha256:074db66c3615a461c864fe9771c47982b94d155e7b86621e86c02123d151a7d4 |
| docs/src/content/docs/guides/client.md | b0c652dffd5cd7201f08f4f735305b9fe38f7125 | sha256:8e911308eeb7d0c63e5562891c6c49be730b8973abeab5d7cbac6b8eba80d050 |
| docs/src/content/docs/guides/commands.md | 27f424efd383be2ade098756f84add7a1599add3 | sha256:08d3c29d6fd7cb708e32760e686dfadab1ce9c6d63e2ce3006f8cf1bc1ff3602 |
| docs/src/content/docs/guides/layouts.md | d7fe8916cffe4e0f7461cccbc0df70fdef72389f | sha256:562bab2c3733e4e28799ba335750590b7bdcab6d11e91fc1b9904b913ea4d845 |
| openspec/changes/bound-editor/.openspec.yaml | 5c8534c22180c2ea1d6e9f4f49262462ebc0a4f8 |  |
| openspec/changes/bound-editor/clarify.md | 2da53c7c5e8387b2044f6c6c567b8bbbb7a2c4bc |  |
| openspec/changes/bound-editor/design.md | 2f7f8bfe3c5e42ef6a187cb90dc270e897a199f0 |  |
| openspec/changes/bound-editor/explore.md | 5dc0608b59de645bfe0e60078dd35fbe57479828 |  |
| openspec/changes/bound-editor/proposal.md | 3dc017eac2db2366796cef501ef3e781b42e12ad |  |
| openspec/changes/bound-editor/specs/client-config/spec.md | 0b9d532cd762ad27fe96a39283ad39272ebcbd02 |  |
| openspec/changes/bound-editor/specs/client-layout/spec.md | 17fe2117595bdca16138976295e6b8d6cf994d9c |  |
| openspec/changes/bound-editor/specs/client-model/spec.md | b62b060167a11b44d34d1c3592831d816243d3e6 |  |
| openspec/changes/bound-editor/specs/client-theme/spec.md | 758b1a0945c5c0ec751f37303ab22f48d646722c |  |
| openspec/changes/bound-editor/specs/draft-list/spec.md | 812d4b21cfaa761f4d7523449260a39836b7877b |  |
| openspec/changes/bound-editor/specs/editor-drafts/spec.md | 344da383de621363bce92e9154a7d77d877250b9 |  |
| openspec/changes/bound-editor/specs/editor-targets/spec.md | bf131e894ae79ce0adbb49a74ba83c649fd156a5 |  |
| openspec/changes/bound-editor/specs/input-history/spec.md | 6a5fa92d20f62fe5ec9489eab5cd554645165fe0 |  |
| openspec/changes/bound-editor/specs/layout-editing/spec.md | 97a2bc65b507144165d3c2026e3f3815b1092b3c |  |
| openspec/changes/bound-editor/specs/terminal-client/spec.md | c31141e29ec010b4bec03953881cb148a0a26bc7 |  |
| openspec/changes/bound-editor/tasks.md | sha256:a5abd9b88c0b42836d3039c99b4cd29c41a582810fb4e3e04e2cf2a38f89b0f1 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-31)

Verdict approve at head 44f9d7f6577879bc075235070c8c61817c575159.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
