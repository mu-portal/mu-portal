---
verdict: changes-requested
phase: implementation
reviewed_at: 2027-01-01T17:48:48+00:00
head: 6ea8747baed8a925ef3a5dc3a3eb6fb298fed2a4
round: 4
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
| R-28 | verify | blocker | in-change | the requirement 'A tab lasts until the layout on the screen changes' is PARTIAL: The code breaks the sentence `Another change of the layout SHALL keep the tabs.` Input: the current world `alpha/aria` has a layout with no `comms`, `beta/bryn` has a layout of its own with the grouped output `comms`, and a line of `beta/bryn` made its tab `chan-public`. The user goes to `beta/bryn`. The layout on the screen gains `comms`, and loses or changes no output, but the tab `chan-public` is gone. The four scenarios hold and have tests. See ver-1. | review > requirement — "A tab lasts until the layout on the screen changes" | change the code or the test so that the requirement is met, or change the delta spec | regression |  | unmet-requirement |
| R-29 | verify | blocker | in-change | the requirement 'A draft of a conversation goes only to that conversation' is PARTIAL: The row, the refusal and the warning hold, and both scenarios have a test. The code breaks `IF the user pulls such a draft into an editor whose target is not the same, THEN the client SHALL change no editor` and the THEN `that editor holds `secret`` on one input: the target is the same, but the world got another id while the client ran (a Reset to another journal). The list shows the free draft for Bob in that world, and Enter on the tab Bob is refused with the warning that the draft belongs to Bob. The store compares the old world id of the row with the new one. See ver-1. | review > requirement — "A draft of a conversation goes only to that conversation" | change the code or the test so that the requirement is met, or change the delta spec | regression |  | unmet-requirement |
| R-33 | verify | blocker | in-change | A layout change that brings an output to the screen drops the tabs that its pane already has. Example: `alpha/aria` is the current world and its layout has no `comms`. The layout of `beta/bryn` has `comms` with `group = "stream"`. The game of `beta/bryn` sends `[Public] Bob: hi`, which makes the tab `chan-public` in the pane of `beta/bryn`. The switch to `beta/bryn` gives a new layout id, `unchanged` finds no `comms` in the old layout, and `keep_layout` drops the tab. The layout on the screen lost no output and changed no field of one. The tabs that the journal made at the start of the client go the same way at the first visit of such a world, and an editor bound to an output of pages there falls back to the tab `all`. | crates/mu-model/src/state/tabs.rs:122 — "old.holds(BlockKind::Output, was)" | In `keep_layout`, drop the tabs of a pane only if the old layout held its output and the new layout does not hold it with the same table. Keep them if the old layout did not hold the output. Add a test to crates/mu-model/tests/seen.rs: with `alpha/aria` current on a layout with no `comms`, give `beta/bryn` a layout of its own with `comms` and a group, send a line of `chan-public` in `beta/bryn`, focus `beta/bryn`, and assert the tabs `[all]` and `chan-public`. |  |  | wrong-behaviour |
| R-34 | verify | blocker | in-change | The refusal requirement says that pane-tab-send sends nothing when no pane on the screen has a block in front with group = "player", with no exception for a bound editor. The code sends in that case: with `reply` bound to `pages`, `pages` behind `talk` (no group) and the tab `Bob` of `pages` in front, `/pane-tab-send hi` in `reply` sends `page Bob=hi`. The code follows the other requirement, 'writes a page for the tab', and choice C14, so the delta contradicts itself. The guide of layouts repeats the wrong refusal, and no test runs pane-tab-send with a hidden output. | crates/mu-model/src/tab_commands.rs:62 — "persons.then(\|\| output.clone()).into_iter().collect()" | Keep the code. In the requirement, limit both conditions of the panes to an editor that is not bound: `if the editor with the input focus is not bound and no pane, or two panes, on the screen have a block in front with group = "player"`. Make the same change at line 291 of guides/layouts.md. Add a step to `a_hidden_output_keeps_the_target` in crates/mu-model/tests/seen.rs that sends `/pane-tab-send hi` from `reply` and asserts `page Bob=hi`. |  |  | unmet-requirement |
| R-35 | verify | blocker | in-change | The store refuses a pull into the same conversation after the world got another id. `check_target` compares the raw `world_id` of the row with the new id of the world. The client maps the old id to the new one in the list and in the pull, but no step rewrites a free row of the file. Example: the client runs, a Reset to another journal gives alpha/aria a new id, and the file holds the free draft `secret` of `notes` for Bob under the old id. The list shows it in alpha/aria, and the check of the client passes on the tab Bob. The store then answers OtherTarget, so the editor stays empty and the warning says that the draft belongs to Bob. Each later try gives the same. | crates/mu-drafts/src/lib.rs:600 — "Some(theirs) if of != world.to_string() \|\| Some(&theirs) != target => {" | Let the pull carry each id that the moves of the session map to the world of the editor, and let `check_target` accept a row with one of them. Add a test that pulls a draft with the target Bob from a real DraftStore after the world moved to another id. Also test there that a pull with the same target works: each pull test of the store passes no target, and the test double `Rows` does not check the target. |  | scope? beyond-scope 0.70 | wrong-behaviour |
| R-36 | verify | blocker | in-change | A page that comes back after a rename of its bound editor goes to the old name of the editor. Each waiting line keeps the block name from the press (`Place.block`), and a rename swaps panes, tabs and notices but no waiting or returned line. Example: `reply` sends `yes` to Bob while a quote to that world still runs, `/block-rename reply answer` runs, and then the send is refused or lost. The client puts `yes` under the key of `reply`, which no pane shows, and `answer` on the tab `Bob` stays empty. This breaks `the lines of the typed text that did not go SHALL go back to the unsent text of its conversation`. A returned line of an unbound editor does not have this fault, because the client takes its editor from the layout of now. | crates/mu-model/src/state/renames.rs:273 — "self.panes.swap(owner, old, new);" | In `State::swap_block`, also exchange the two names in the `Place` of each origin in `Session::origins`, of each line in `Session::returned`, and of each kept line of the paced sends. Add a test in crates/mu-model/tests/bound.rs that sends `yes` from `reply`, renames `reply` to `answer`, refuses the send, and asserts that the returned place names `answer`. |  |  | unmet-requirement |
| R-38 | verify | blocker | in-change | the requirement 'The entry pane-tab-send refuses with a reason' is PARTIAL: All six scenarios hold and have a test. The code breaks one part of the sentence: `if no pane on the screen has a block in front with group = "player"`, THEN the core SHALL send nothing. Input: `reply` is bound to `pages`, the output `talk` with no group is in front of `pages` in the same stack, the tab `Bob` of `pages` is in front, and the user runs `/pane-tab-send hi` in `reply`. The core sends `page Bob=hi`. The code follows the requirement 'The entry pane-tab-send writes a page for the tab' and choice C14, so the sentence of the spec, and line 291 of the guide of layouts, are what need the fix. See ver-1. | review > requirement — "The entry pane-tab-send refuses with a reason" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-39 | verify | blocker | in-change | the requirement 'A returned page goes back to its conversation' is PARTIAL: The code breaks the sentence `the lines of the typed text that did not go SHALL go back to the unsent text of its conversation`. Input: `reply` sends `yes` to Bob, the editor is renamed to `answer` before the answer of the server, and the send is refused. The text goes to the key of `reply`, which no pane shows, and `answer` on the tab `Bob` stays empty. The three scenarios hold, and each has a test. See ver-1. | review > requirement — "A returned page goes back to its conversation" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-37 | verify | should-fix | in-change | A rename of a bound editor can leave the unsent text for a conversation of another world behind. The text of a conversation has the world of the tab as its owner, but a rename swaps only the owners whose layout has that name. Example: `alpha/aria` has a layout of its own with `worlds = ["*"]` on `pages`, `beta/bryn` uses another layout, `reply` holds `half` for the tab `bryn:Bob`, and the user runs `/block-rename reply answer`. The swap names only the owner `alpha/aria`, so `half` stays under `reply`, and `answer` on `bryn:Bob` is empty. The living requirement of client-layout says that a renamed editor keeps its text for each world. | crates/mu-tui/src/model/editors.rs:113 — ".extract_if(\|key, _\| key.owner == name.owner && key.block == name.block)" | On a swap of an editor of the current world, also move the bound states (those with a tab key) of the other worlds whose tabs the output of that editor holds. Add a test with a shared output and two worlds with different layouts. |  |  | wrong-behaviour |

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
| 4 | implementation | pass | 6ea8747baed8a925ef3a5dc3a3eb6fb298fed2a4 | 0e29e90690a2f4b8de5a2d73ccdc3b3b2d8b49e25cbab692682b0a2a638ba5b7 | fed43bb0fbcd | changes-requested | 7 | 0 | 2 | 13 |  |

## Judge

judge: 10 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The table editor-target sets the label and the mark | MET | crates/mu-config/src/layer.rs:559 — "pub fn target(&self) -> Result<EditorTarget, (&'static str, FieldError)> {"; crates/mu-config/src/label.rs:188 — "if fields != 1 {"; crates/mu-server/src/store.rs:923 — "editor_target: merged"; crates/mu-model/src/configure.rs:241 — "fn editor_target_of(&mut self, reply: &GetClientConfigResponse) -> EditorTarget {"; crates/mu-tui/src/view.rs:96 — "let mut text = settings.label.render(&conversation.tab);"; crates/mu-tui/src/geometry.rs:223 — "let mark = if holds { draft_mark.as_str() } else { "" };"; crates/mu-tui/tests/editor_targets.rs:408 — "assert!(line.contains(" > Joe "), "{line}");"; crates/mu-tui/tests/editor_targets.rs:410 — "assert!(tabs.contains("Bob✎"), "{tabs}");"; crates/mu-cli/tests/config_store.rs:3065 — "&["clients/global.toml", "editor-target.label"],"; crates/mu-config/tests/layer.rs:259 — "assert_eq!(target_fault(&text(64)), None, "{field}");" |  | 4 |
| The fields of a client layer | MET | crates/mu-config/src/layer.rs:116 — "#[serde(deny_unknown_fields)]"; crates/mu-config/src/layer.rs:160 — "pub editor_target: Option<EditorTargetTable>,"; crates/mu-config/src/layer.rs:726 — "if let Some(target) = &layer.editor_target {"; crates/mu-cli/tests/config_store.rs:1118 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "server"]);"; crates/mu-cli/tests/config_store.rs:1276 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml:1:"]);"; crates/mu-cli/tests/config_store.rs:1810 — "assert!(stderr(&output).is_empty(), "{}", stderr(&output));" |  | 4 |
| A layout can set the target of an editor | MET | crates/mu-config/src/layout/table.rs:99 — "#[serde(deny_unknown_fields)]"; crates/mu-config/src/layout/table.rs:344 — "format!("editors.{block}: this block is no `editor`"),"; crates/mu-config/src/layout/table.rs:316 — "LayoutError::whole(&file.to, format!("editors.{editor}.to: {reason}"))"; crates/mu-config/tests/layout.rs:2842 — "assert!(text.contains("editors.main"), "{text}");"; crates/mu-cli/tests/layout.rs:2271 — "shown.contains("[editors.editor]\\nto = \\"pages\\"\\n")," |  | 4 |
| A layout can hold several editors | MET | crates/mu-model/src/commands.rs:405 — "None => self.send_text(world, text, mode),"; crates/mu-tui/src/model/editors.rs:76 — "pub(crate) fn at(&mut self, key: PaneKey, caps: &Arc<Caps>) -> &mut EditorState {"; crates/mu-tui/tests/app.rs:3719 — "[("alpha/aria", "two")]"; crates/mu-tui/tests/app.rs:3733 — "assert_eq!(app.input(), "two");" |  | 4 |
| A rule lies between each two panes | MET | crates/mu-config/src/layout/solve.rs:369 — "area.height -= line;"; crates/mu-config/src/layout/solve.rs:473 — "block.kind == BlockKind::Editor && layout.editors().contains_key(&block.name)"; crates/mu-tui/tests/editor_targets.rs:245 — "row(&buffer, 23).contains("─ to Bob ─"),"; crates/mu-tui/tests/editor_targets.rs:250 — "assert_eq!(last_row, 23);" |  | 4 |
| A tab lasts until the layout on the screen changes | PARTIAL | crates/mu-model/src/state/tabs.rs:122 — "old.holds(BlockKind::Output, was)"; crates/mu-model/tests/seen.rs:934 — "assert_eq!(tab_names(&rig, "comms"), ["all", "[chan-public]"]);" | The code breaks the sentence `Another change of the layout SHALL keep the tabs.` Input: the current world `alpha/aria` has a layout with no `comms`, `beta/bryn` has a layout of its own with the grouped output `comms`, and a line of `beta/bryn` made its tab `chan-public`. The user goes to `beta/bryn`. The layout on the screen gains `comms`, and loses or changes no output, but the tab `chan-public` is gone. The four scenarios hold and have tests. See ver-1. | 4 |
| The entry pane-tab-send writes a page for the tab | MET | crates/mu-model/src/tab_commands.rs:51 — "let Some(output) = self.bound_output(seen) else {"; crates/mu-model/src/tab_commands.rs:200 — "let line = self.page_line(world, persons, text, "/pane-tab-send")?;"; crates/mu-config/src/reply_form.rs:81 — "joined.join(", "),"; crates/mu-model/tests/bound.rs:307 — "assert_eq!(enter(&rig, "/pane-tab-send hi"), ["page Bob=hi"]);"; crates/mu-cli/tests/client.rs:6467 — "("alpha/aria", "page Bob=see you")"; crates/mu-cli/tests/client.rs:6608 — "assert_eq!(event.text, "page \\"Jo Ann\\" Bob=:waves");"; crates/mu-model/tests/seen.rs:1461 — "assert_eq!(sends(&rig), [(BRYN.to_owned(), "page Bob=hi".to_owned())]);" |  | 4 |
| The entry pane-tab-send refuses with a reason | PARTIAL | crates/mu-model/src/tab_commands.rs:62 — "persons.then(\|\| output.clone()).into_iter().collect()"; crates/mu-model/src/tab_commands.rs:183 — "return Err(persons_panes(&panes));"; crates/mu-model/src/commands.rs:417 — "&& let Err(reason) = self.reply_check(seen, text)"; crates/mu-model/tests/seen.rs:1527 — "assert_eq!(sent, Sent::Refused, "{word}");"; crates/mu-model/tests/seen.rs:1420 — ""no world is named beta/bryn, so /pane-tab-send sent nothing"" | All six scenarios hold and have a test. The code breaks one part of the sentence: `if no pane on the screen has a block in front with group = "player"`, THEN the core SHALL send nothing. Input: `reply` is bound to `pages`, the output `talk` with no group is in front of `pages` in the same stack, the tab `Bob` of `pages` is in front, and the user runs `/pane-tab-send hi` in `reply`. The core sends `page Bob=hi`. The code follows the requirement 'The entry pane-tab-send writes a page for the tab' and choice C14, so the sentence of the spec, and line 291 of the guide of layouts, are what need the fix. See ver-1. | 4 |
| The label of a bound editor has a style | MET | crates/mu-config/src/theme.rs:221 — "Self::EditorTarget => "editor-target","; crates/mu-config/src/theme.rs:222 — "Self::EditorTargetOpen => "editor-target-open","; crates/mu-tui/src/view.rs:92 — "info.patch(model.added(Part::EditorTargetOpen))"; crates/mu-tui/src/view.rs:100 — "(text, model.added(Part::EditorTarget))"; crates/mu-tui/tests/editor_targets.rs:366 — "assert!(before.iter().all(\|cell\| cell.style() == line.style()));"; crates/mu-tui/tests/editor_targets.rs:372 — "label.iter().all(\|cell\| cell.fg == Color::Indexed(75)),"; crates/mu-tui/tests/editor_targets.rs:418 — "assert!(label.iter().all(\|cell\| cell.fg == Color::Green));"; crates/mu-config/tests/theme.rs:148 — "Part::EditorTarget," |  | 4 |
| The draft mark has a style | MET | crates/mu-config/src/theme.rs:223 — "Self::TabDraft => "tab-draft","; crates/mu-tui/src/view.rs:1500 — "let mark = style.patch(model.added(Part::TabDraft));"; crates/mu-tui/tests/editor_targets.rs:538 — "assert_eq!(marked[3].fg, Color::Magenta);"; crates/mu-tui/tests/editor_targets.rs:539 — "assert!(marked[..3].iter().all(\|cell\| cell.fg != Color::Magenta));"; crates/mu-config/tests/theme.rs:150 — "Part::TabDraft," |  | 4 |
| A draft of a conversation goes only to that conversation | PARTIAL | crates/mu-tui/src/drafts.rs:499 — "&& (of != world \|\| own.as_ref() != Some(&theirs))"; crates/mu-tui/src/draft_list.rs:232 — "target.map_or_default(\|target\| one_line(&target_words(words, target)))"; crates/mu-drafts/src/lib.rs:600 — "Some(theirs) if of != world.to_string() \|\| Some(&theirs) != target => {"; crates/mu-tui/tests/editor_targets.rs:464 — "assert!(alert.contains("Bob"), "{alert}");"; crates/mu-tui/tests/editor_targets.rs:477 — "assert_eq!(app.input(), "secret");"; crates/mu-drafts/tests/store.rs:809 — "assert!(matches!(&refusal, TakeError::OtherTarget(target) if *target == bob));" | The row, the refusal and the warning hold, and both scenarios have a test. The code breaks `IF the user pulls such a draft into an editor whose target is not the same, THEN the client SHALL change no editor` and the THEN `that editor holds `secret`` on one input: the target is the same, but the world got another id while the client ran (a Reset to another journal). The list shows the free draft for Bob in that world, and Enter on the tab Bob is refused with the warning that the draft belongs to Bob. The store compares the old world id of the row with the new one. See ver-1. | 4 |
| An editor gets its draft back | MET | crates/mu-tui/src/drafts.rs:384 — "ask: core.ask_draft(world, key.block.clone(), state.draft.target_of(key)),"; crates/mu-tui/src/drafts.rs:170 — "self.set_text(&draft.text);"; crates/mu-tui/src/drafts.rs:678 — "let id = core.save_draft(id, world, key.block.clone(), target, text.clone());"; crates/mu-drafts/src/lib.rs:551 — "if target.as_ref() == wanted && locks.holder(holder.as_deref())? == DraftHolder::Nobody {"; crates/mu-tui/tests/editor_targets.rs:442 — "assert_eq!(app.input(), "yes, one mom");"; crates/mu-drafts/tests/store.rs:217 — "assert_eq!(take(Some(&persons("bo AL"))).as_deref(), Some("two"));"; crates/mu-tui/tests/drafts.rs:127 — "assert_eq!(texts, ["one", "two"]);"; crates/mu-cli/tests/drafts.rs:108 — "editor_shows(&client, &["one", "twox"]).await;" |  | 4 |
| A bound editor takes the tab in front as its target | MET | crates/mu-model/src/target.rs:319 — "fn target_of(&self, output: &BlockName) -> Target {"; crates/mu-model/tests/seen.rs:1590 — "assert_eq!(sends(&rig), [(ARIA.to_owned(), "page Bob=yes".to_owned())]);"; crates/mu-tui/tests/editor_targets.rs:650 — "assert!(line.contains(" no target "), "{line}");" |  | 4 |
| A bound editor sends a page to its target | MET | crates/mu-model/src/target.rs:274 — "(self.page_line(world, &names, text, "the editor")?, text)"; crates/mu-model/tests/bound.rs:112 — "["page Bob=yes, one moment"]"; crates/mu-cli/tests/client.rs:6585 — "assert_eq!(next_input(&mut session).await, "page \\"Jo Ann\\" Bob=:waves");"; crates/mu-tui/tests/editor_targets.rs:661 — "assert!(support::sends_of(&effects).is_empty(), "{effects:?}");" |  | 4 |
| A page command goes as typed | MET | crates/mu-model/src/target.rs:75 — "if let Some(names) = page_command(text) {"; crates/mu-model/tests/bound.rs:153 — "assert_eq!(enter(&on("Joe"), "p bob=hi"), ["p bob=hi"]);"; crates/mu-model/tests/bound.rs:160 — "["page Bob=page 3 is good\\nx=1"]" |  | 4 |
| The send keys keep their line breaks | MET | crates/mu-model/src/target.rs:107 — "SendMode::EachLine => lines(text).map(page).collect(),"; crates/mu-cli/tests/client.rs:6594 — "assert_eq!(next_input(&mut session).await, "page Bob=one%r%rtwo");"; crates/mu-model/tests/bound.rs:202 — "["p bob=one", "page bob=two"]" |  | 4 |
| A returned page goes back to its conversation | PARTIAL | crates/mu-model/src/target.rs:297 — "block: editor.clone(),"; crates/mu-model/src/texts.rs:153 — "let text = format!("{lead}{}{}", origin.names, origin.page);"; crates/mu-model/tests/bound.rs:357 — "assert_eq!(returned(&rig), ["Jo=two"]);"; crates/mu-tui/tests/editor_targets.rs:321 — "assert_eq!(app.input(), "yes");" | The code breaks the sentence `the lines of the typed text that did not go SHALL go back to the unsent text of its conversation`. Input: `reply` sends `yes` to Bob, the editor is renamed to `answer` before the answer of the server, and the send is refused. The text goes to the key of `reply`, which no pane shows, and `answer` on the tab `Bob` stays empty. The three scenarios hold, and each has a test. See ver-1. | 4 |
| A bound send needs the shown tab | MET | crates/mu-model/src/target.rs:249 — "if !shown \|\| !self.layouts.has_id(self.focused_name(), seen.layout) {"; crates/mu-model/tests/bound.rs:218 — "["the tab on the screen changed first, so this command sent nothing"]" |  | 4 |
| The tab all starts a new page | MET | crates/mu-model/src/target.rs:42 — "(!names.is_empty() && !pose && !rest.trim().is_empty()).then_some((names, rest))"; crates/mu-model/tests/bound.rs:230 — "assert_eq!(front, Some(mu_model::Target::All));"; crates/mu-model/tests/bound.rs:257 — "refuses(&bound(), ":smiles =)", "name=text");" |  | 4 |
| A bound editor with no target sends nothing | MET | crates/mu-model/src/target.rs:73 — "return Err(NO_TARGET.to_owned());"; crates/mu-model/tests/bound.rs:275 — "refuses(&rig, "secret", "no target");" |  | 4 |
| The label names the target | MET | crates/mu-tui/src/view.rs:128 — ".set_stringn(pane.x + 1, row, &label, width, style);"; crates/mu-tui/tests/editor_targets.rs:203 — "assert!(line.starts_with("─ to Bob ─"), "{line}");"; crates/mu-tui/tests/editor_targets.rs:219 — "line.contains(" no target · name=text starts a page ")," |  | 4 |
| A long label still counts the persons | MET | crates/mu-tui/src/view.rs:98 — "text = settings.label.render(&conversation.short_tab());"; crates/mu-tui/tests/editor_targets.rs:236 — "assert!(line.contains(" to Bartholomew+2 "), "{line}");" |  | 4 |
| Each conversation has its own unsent text | MET | crates/mu-tui/src/model.rs:747 — "tab: Some(target.tab_key()),"; crates/mu-tui/tests/editor_targets.rs:302 — "assert_eq!(app.input(), "yes, one mom");"; crates/mu-tui/tests/editor_targets.rs:356 — "assert_eq!(held(&app).as_deref(), Some("secret"));" |  | 4 |
| A tab with unsent text shows a mark | MET | crates/mu-tui/src/model.rs:812 — "pub(crate) fn holds_text_for(&self, block: &BlockName, tab: &TabInfo) -> bool {"; crates/mu-tui/tests/editor_targets.rs:504 — "assert!(tabs.contains("Bob~"), "{tabs}");"; crates/mu-tui/tests/editor_targets.rs:527 — "assert!(tabs.contains("Bob") && !tabs.contains('~'), "{tabs}");" |  | 4 |
| Each conversation has its own history | MET | crates/mu-model/src/history.rs:140 — "entries.filter(move \|entry\| entry.tab.as_ref() == tab)"; crates/mu-model/src/history.rs:127 — "let at = self.walks.iter().position(\|(of, _)\| of.as_ref() == tab)?;"; crates/mu-model/src/target.rs:287 — "self.enter_history(Some(world), Some(target), text);"; crates/mu-model/src/texts.rs:528 — "Some(Target::Missing) => return,"; crates/mu-model/src/texts.rs:205 — "if origin.is_none() {"; crates/mu-tui/src/update.rs:1541 — "Owner::World(world) => Some((world, key.tab)),"; crates/mu-tui/src/update.rs:778 — "let search = Search::new(&model.core().history(world, tab), &filter, anchor);"; crates/mu-tui/tests/editor_targets.rs:585 — "assert_eq!(up(&mut app), "yes");"; crates/mu-tui/tests/editor_targets.rs:595 — "assert_eq!(up(&mut app), "yes");"; crates/mu-tui/tests/editor_targets.rs:609 — "assert_eq!(app.input(), "");"; crates/mu-tui/tests/editor_targets.rs:629 — "assert_eq!(up(&mut app), "");"; crates/mu-tui/tests/editor_targets.rs:702 — "assert_eq!(up(&mut app), "look");"; crates/mu-tui/tests/editor_targets.rs:713 — "assert_eq!(up(&mut app), "/pane-tab-send hi");" |  | 4 |
| The pane tab keys step the output of a bound editor | MET | crates/mu-model/src/tab_commands.rs:82 — "let bound = self.bound_output(seen).filter(\|block\| has_tabs(block));"; crates/mu-tui/src/model.rs:499 — "editor: Some(self.input_block()),"; crates/mu-tui/tests/editor_targets.rs:277 — "press(&mut app, KeyCode::Char('.'), Modifiers::ALT);"; crates/mu-tui/tests/editor_targets.rs:282 — "row(&buffer, reply_line).contains(" to Bob "),"; crates/mu-tui/tests/editor_targets.rs:287 — "row(&buffer, answer_line).contains(" to Bob ")," |  | 4 |
| A typed record keeps the destination | MET | crates/mu-model/src/texts.rs:530 — "Some(Target::Conversation(conversation)) => Some(conversation.persons.clone()),"; crates/mu-model/src/calls.rs:272 — "let result = client.record_typed(&world, &text, to).await;"; crates/mu-server/src/service.rs:1702 — "let metadata = typed_metadata(request.to.as_option())?;"; crates/mu-server/src/convert.rs:180 — ".destination()"; crates/mu-model/src/state/fill.rs:144 — "let to = event.typed_to.as_option()?;"; crates/mu-model/tests/bound.rs:401 — "assert_eq!((text.as_str(), to), ("yes", &Some(vec!["Bob".to_owned()])));"; crates/mu-cli/tests/typed.rs:177 — "assert_eq!(kept, to);"; crates/mu-model/tests/fill.rs:191 — "assert_eq!(history(&rig, ARIA), ["look"]);" |  | 4 |
| The fill keeps the rules of the history | MET | crates/mu-model/src/state/fill.rs:426 — "if text.is_empty() \|\| last == Some(&text) {"; crates/mu-model/src/state/fill.rs:431 — "if running.kept.len() == HISTORY_LIMIT {"; crates/mu-model/tests/fill.rs:439 — "assert_eq!(history(&rig, ARIA), wanted);"; crates/mu-model/tests/fill.rs:449 — "assert_eq!(history(&filled(&journal), ARIA), ["a", "b"]);"; crates/mu-model/tests/fill.rs:199 — "assert_eq!(history_for(&rig, "Joe"), ["yes"]);" |  | 4 |
| The editor-set command sets the target of an editor | MET | crates/mu-model/src/layouts.rs:307 — "Ok((editor, output)) => self.change_layout(Change::Editor(editor, output)),"; crates/mu-model/src/layouts.rs:224 — "self.save_shown();"; crates/mu-config/src/layout/mod.rs:264 — "if !self.holds(BlockKind::Editor, editor) {"; crates/mu-config/src/layout/mod.rs:274 — "\|\| self.table(&output).group != Some(Group::Player)"; crates/mu-model/tests/commands.rs:544 — "assert_eq!(bindings(&rig), [("reply".to_owned(), "pages".to_owned())]);"; crates/mu-model/tests/commands.rs:557 — "assert_eq!(bindings(&rig), []);"; crates/mu-model/tests/commands.rs:563 — "assert!(!saves(&rig, "/editor-set editor to main"));" |  | 4 |
| A rename keeps a binding | MET | crates/mu-config/src/layout/change.rs:339 — "match editors.remove(old) {"; crates/mu-config/src/layout/change.rs:357 — ".for_each(\|output\| output.clone_from(new));"; crates/mu-config/tests/rename.rs:51 — "assert_eq!(bindings(&renamed), [("reply", "talk")]);"; crates/mu-config/tests/rename.rs:58 — "assert_eq!(bindings(&renamed), [("answer", "pages")]);"; crates/mu-model/tests/commands.rs:426 — "assert!(saves(&rig, "/block-rename scratch notes"));" |  | 4 |
| Each world keeps an input history | MET | crates/mu-model/src/history.rs:8 — "pub const HISTORY_LIMIT: usize = 1000;"; crates/mu-model/src/history.rs:35 — "if text.is_empty() \|\| newest.is_some_and(\|entry\| entry.text == text) {"; crates/mu-model/src/history.rs:140 — "entries.filter(move \|entry\| entry.tab.as_ref() == tab)"; crates/mu-model/src/texts.rs:206 — "self.enter_history(Some(id), None, text);"; crates/mu-model/src/target.rs:287 — "self.enter_history(Some(world), Some(target), text);"; crates/mu-model/src/commands.rs:423 — "let typed_in = target.map_or(world, \|target\| target.world_or(world));"; crates/mu-tui/tests/editor_targets.rs:690 — "assert_eq!(up(&mut app), "/search-open dragon");"; crates/mu-tui/tests/app.rs:2458 — "assert_eq!(app.input(), "one");"; crates/mu-tui/tests/app.rs:2470 — "assert_eq!(app.input(), "a\\nb");"; crates/mu-tui/tests/app.rs:2488 — "assert_eq!(app.input(), "");"; crates/mu-tui/tests/app.rs:2497 — "assert_eq!(app.history("alpha/aria"), Some(vec!["one", "two"]));"; crates/mu-tui/tests/app.rs:2512 — "[("alpha/aria", "/me waves")]"; crates/mu-tui/tests/app.rs:2522 — "assert_eq!(app.input(), "draft");"; crates/mu-tui/tests/app.rs:2924 — "(vec!["/world-switch beta/bryn"], vec![])"; crates/mu-model/tests/history.rs:21 — "assert_eq!((past.len(), past.get(None, 0)), (1000, Some("1")));" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Other words and a mark | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_words_of_the_table_editor_target"},{"file":"crates/mu-cli/tests/config_store.rs","test":"other_words_and_a_mark"}] | covered | pass | 4 |
| A label with no tab name | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_label_with_no_tab_name"}] | covered | pass | 4 |
| A server table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_server_table"}] | covered | pass | 4 |
| An unknown field | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_unknown_field"}] | covered | pass | 4 |
| Not TOML | [{"file":"crates/mu-cli/tests/config_store.rs","test":"not_toml"}] | covered | pass | 4 |
| A file that cannot be read | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_file_that_cannot_be_read"}] | covered | pass | 4 |
| The three new fields | [{"file":"crates/mu-cli/tests/config_store.rs","test":"the_three_new_fields"}] | covered | pass | 4 |
| A layout table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_layout_table"}] | covered | pass | 4 |
| An unknown field of tabs | [{"file":"crates/mu-cli/tests/config_store.rs","test":"an_unknown_field_of_tabs"}] | covered | pass | 4 |
| A world layouts table | [{"file":"crates/mu-cli/tests/config_store.rs","test":"a_world_layouts_table"}] | covered | pass | 4 |
| A table of an editor | [{"file":"crates/mu-cli/tests/layout.rs","test":"plan_show_holds_a_binding"},{"file":"crates/mu-config/tests/layout.rs","test":"a_table_of_an_editor"}] | covered | pass | 4 |
| A table of an output | [{"file":"crates/mu-config/tests/layout.rs","test":"a_table_of_an_output"},{"file":"crates/mu-cli/tests/layout.rs","test":"a_table_of_the_editor"}] | covered | pass | 4 |
| Another field | [{"file":"crates/mu-config/tests/layout.rs","test":"another_field"},{"file":"crates/mu-cli/tests/layout.rs","test":"an_unknown_field_of_a_table"}] | covered | pass | 4 |
| Two editors keep two texts | [{"file":"crates/mu-tui/tests/app.rs","test":"two_editors_keep_two_texts"}] | covered | pass | 4 |
| Enter sends the editor with the input focus | [{"file":"crates/mu-tui/tests/app.rs","test":"enter_sends_the_editor_with_the_input_focus"}] | covered | pass | 4 |
| One text for each world | [{"file":"crates/mu-tui/tests/app.rs","test":"one_text_for_each_world"}] | covered | pass | 4 |
| A second editor with no id | [{"file":"crates/mu-cli/tests/layout.rs","test":"a_second_editor_with_no_id"}] | covered | pass | 4 |
| Five editors | [{"file":"crates/mu-cli/tests/layout.rs","test":"five_editors"}] | covered | pass | 4 |
| The joins of a rule | [{"file":"crates/mu-cli/tests/client.rs","test":"the_joins_of_a_rule"}] | covered | pass | 4 |
| No rule on the outer edge | [{"file":"crates/mu-cli/tests/client.rs","test":"no_rule_on_the_outer_edge"}] | covered | pass | 4 |
| A readout covers a join | [{"file":"crates/mu-tui/tests/editor_counts.rs","test":"a_readout_covers_a_join"}] | covered | pass | 4 |
| A bound editor at the bottom edge | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_bound_editor_at_the_bottom_edge"}] | covered | pass | 4 |
| A new layout drops the tabs | [{"file":"crates/mu-model/tests/seen.rs","test":"a_new_layout_drops_the_tabs"}] | covered | pass | 4 |
| A new client makes the tabs from the journal | [{"file":"crates/mu-cli/tests/client.rs","test":"a_new_client_makes_the_tabs_from_the_journal"}] | covered | pass | 4 |
| A resize keeps the tabs | [{"file":"crates/mu-model/tests/seen.rs","test":"a_resize_keeps_the_tabs"}] | covered | pass | 4 |
| A binding keeps the tabs | [{"file":"crates/mu-model/tests/seen.rs","test":"a_binding_keeps_the_tabs"},{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_binding_goes"},{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_line_of_a_bound_editor"}] | covered | pass | 4 |
| A reply to one person | [{"file":"crates/mu-cli/tests/client.rs","test":"a_reply_to_one_person"},{"file":"crates/mu-model/tests/seen.rs","test":"a_reply_acts_only_on_the_shown_tab"}] | covered | pass | 4 |
| A reply to two persons | [{"file":"crates/mu-cli/tests/client.rs","test":"a_reply_to_two_persons"},{"file":"crates/mu-model/tests/seen.rs","test":"a_reply_to_two_persons"}] | covered | pass | 4 |
| A reply goes to the world of the tab | [{"file":"crates/mu-cli/tests/client.rs","test":"a_reply_goes_to_the_world_of_the_tab"},{"file":"crates/mu-model/tests/seen.rs","test":"a_reply_goes_to_the_world_of_the_tab"}] | covered | pass | 4 |
| A bound editor picks the pane | [{"file":"crates/mu-model/tests/bound.rs","test":"a_bound_editor_picks_the_pane"}] | covered | pass | 4 |
| The tab all | [{"file":"crates/mu-cli/tests/client.rs","test":"a_reply_in_the_tab_all"},{"file":"crates/mu-model/tests/seen.rs","test":"each_refusal_of_a_reply_keeps_the_text"}] | covered | pass | 4 |
| No pane of persons | [{"file":"crates/mu-cli/tests/client.rs","test":"a_reply_with_no_pane_of_persons"},{"file":"crates/mu-model/tests/seen.rs","test":"each_refusal_of_a_reply_keeps_the_text"}] | covered | pass | 4 |
| Two panes of persons | [{"file":"crates/mu-cli/tests/client.rs","test":"a_reply_with_two_panes_of_persons"},{"file":"crates/mu-model/tests/seen.rs","test":"each_refusal_of_a_reply_keeps_the_text"}] | covered | pass | 4 |
| A world with no page form | [{"file":"crates/mu-cli/tests/client.rs","test":"a_reply_on_a_world_with_no_page_form"},{"file":"crates/mu-model/tests/seen.rs","test":"each_refusal_of_a_reply_keeps_the_text"}] | covered | pass | 4 |
| No text | [{"file":"crates/mu-cli/tests/client.rs","test":"a_reply_with_no_text"},{"file":"crates/mu-model/tests/seen.rs","test":"each_refusal_of_a_reply_keeps_the_text"}] | covered | pass | 4 |
| The world of the tab left the list | [{"file":"crates/mu-model/tests/seen.rs","test":"the_world_of_the_tab_left_the_list"}] | covered | pass | 4 |
| The label of no target stands out | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_label_of_no_target_stands_out"}] | covered | pass | 4 |
| A color for a conversation | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_color_for_a_conversation"}] | covered | pass | 4 |
| A color for the mark | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_color_for_the_mark"}] | covered | pass | 4 |
| Pull a page into an ordinary editor | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"pull_a_page_into_an_ordinary_editor"}] | covered | pass | 4 |
| Pull a page into its conversation | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"pull_a_page_into_its_conversation"}] | covered | pass | 4 |
| A quit and a restart | [{"file":"crates/mu-cli/tests/drafts.rs","test":"a_draft_of_two_lines_survives_a_quit"}] | covered | pass | 4 |
| A kill | [{"file":"crates/mu-cli/tests/drafts.rs","test":"a_draft_survives_a_kill"}] | covered | pass | 4 |
| Two editors | [{"file":"crates/mu-tui/tests/drafts.rs","test":"each_editor_gets_its_draft_one_time"}] | covered | pass | 4 |
| Two worlds | [{"file":"crates/mu-tui/tests/drafts.rs","test":"each_world_has_its_draft"}] | covered | pass | 4 |
| A rename of the world | [{"file":"crates/mu-cli/tests/drafts.rs","test":"a_draft_follows_a_renamed_world"}] | covered | pass | 4 |
| A layout that comes later | [{"file":"crates/mu-tui/tests/drafts.rs","test":"a_layout_that_brings_an_editor"}] | covered | pass | 4 |
| A draft of a conversation after a restart | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_draft_of_a_conversation_after_a_restart"},{"file":"crates/mu-drafts/tests/store.rs","test":"a_draft_goes_only_to_its_target"}] | covered | pass | 4 |
| The target follows a click | [{"file":"crates/mu-model/tests/seen.rs","test":"the_target_follows_a_click"},{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_words_of_the_table_editor_target"},{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_line_of_a_bound_editor"}] | covered | pass | 4 |
| A hidden output keeps the target | [{"file":"crates/mu-model/tests/seen.rs","test":"a_hidden_output_keeps_the_target"}] | covered | pass | 4 |
| No output of the binding | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"no_target_with_no_page_form"},{"file":"crates/mu-model/tests/seen.rs","test":"no_output_of_the_binding"}] | covered | pass | 4 |
| A reply to one person | [{"file":"crates/mu-model/tests/bound.rs","test":"a_reply_to_one_person"},{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_refused_page"}] | covered | pass | 4 |
| A pose | [{"file":"crates/mu-model/tests/bound.rs","test":"a_pose"}] | covered | pass | 4 |
| A semipose | [{"file":"crates/mu-model/tests/bound.rs","test":"a_semipose"}] | covered | pass | 4 |
| A semipose on an Evennia game | [{"file":"crates/mu-cli/tests/client.rs","test":"a_semipose_on_evennia"}] | covered | pass | 4 |
| A reply to two persons | [{"file":"crates/mu-cli/tests/client.rs","test":"a_bound_reply_to_two_persons"}] | covered | pass | 4 |
| A client command in a bound editor | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_command_from_a_bound_editor_is_not_paged"},{"file":"crates/mu-model/tests/bound.rs","test":"a_client_command"}] | covered | pass | 4 |
| A text with two slashes | [{"file":"crates/mu-model/tests/bound.rs","test":"two_slashes"}] | covered | pass | 4 |
| A world with no page form | [{"file":"crates/mu-model/tests/bound.rs","test":"no_page_form"}] | covered | pass | 4 |
| A page for another person | [{"file":"crates/mu-model/tests/bound.rs","test":"a_page_for_another_person"}] | covered | pass | 4 |
| An equals sign on the second line | [{"file":"crates/mu-model/tests/bound.rs","test":"an_equals_sign_on_the_second_line"},{"file":"crates/mu-cli/tests/client.rs","test":"one_page_with_breaks"}] | covered | pass | 4 |
| A page command on the tab all | [{"file":"crates/mu-model/tests/bound.rs","test":"a_page_command_on_all"}] | covered | pass | 4 |
| One page with breaks | [{"file":"crates/mu-cli/tests/client.rs","test":"one_page_with_breaks"}] | covered | pass | 4 |
| A page for each line | [{"file":"crates/mu-model/tests/bound.rs","test":"a_page_for_each_line"}] | covered | pass | 4 |
| A blank text | [{"file":"crates/mu-model/tests/bound.rs","test":"a_blank_text"}] | covered | pass | 4 |
| A blank line between two pages | [{"file":"crates/mu-model/tests/bound.rs","test":"a_blank_line_between_two_pages"}] | covered | pass | 4 |
| A page for each line of a new page | [{"file":"crates/mu-model/tests/bound.rs","test":"a_page_for_each_line_of_a_new_page"}] | covered | pass | 4 |
| A page command of two lines | [{"file":"crates/mu-model/tests/bound.rs","test":"a_page_command_of_two_lines"}] | covered | pass | 4 |
| A refused page | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_refused_page"}] | covered | pass | 4 |
| A new page lost halfway | [{"file":"crates/mu-model/tests/bound.rs","test":"a_new_page_lost_halfway"}] | covered | pass | 4 |
| A refused page command | [{"file":"crates/mu-model/tests/bound.rs","test":"a_refused_page_command"}] | covered | pass | 4 |
| Another tab came to the front | [{"file":"crates/mu-model/tests/bound.rs","test":"a_bound_send_needs_the_shown_tab"}] | covered | pass | 4 |
| A new page | [{"file":"crates/mu-model/tests/bound.rs","test":"a_new_page"}] | covered | pass | 4 |
| A new page to two persons | [{"file":"crates/mu-model/tests/bound.rs","test":"a_new_page_to_two_persons"},{"file":"crates/mu-cli/tests/client.rs","test":"a_bound_reply_to_two_persons"}] | covered | pass | 4 |
| A new page with a pose | [{"file":"crates/mu-model/tests/bound.rs","test":"a_new_page_with_a_pose"}] | covered | pass | 4 |
| A pose with no name | [{"file":"crates/mu-model/tests/bound.rs","test":"a_pose_with_no_name"}] | covered | pass | 4 |
| An equals sign after the first line | [{"file":"crates/mu-model/tests/bound.rs","test":"an_equals_sign_after_the_first_line"}] | covered | pass | 4 |
| No name | [{"file":"crates/mu-model/tests/bound.rs","test":"no_name"}] | covered | pass | 4 |
| Enter with no target | [{"file":"crates/mu-model/tests/bound.rs","test":"enter_with_no_target"}] | covered | pass | 4 |
| The line of a bound editor | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_line_of_a_bound_editor"}] | covered | pass | 4 |
| The tab all | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_line_of_the_tab_all"}] | covered | pass | 4 |
| A long group of names | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_long_group_of_names"}] | covered | pass | 4 |
| A step to another tab and back | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_step_to_another_tab_and_back"}] | covered | pass | 4 |
| The binding goes | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_binding_goes"}] | covered | pass | 4 |
| A waiting reply | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_waiting_reply"}] | covered | pass | 4 |
| The mark after a restart | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_mark_after_a_restart"}] | covered | pass | 4 |
| The mark goes with the text | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_mark_goes_with_the_text"}] | covered | pass | 4 |
| Up in the conversation | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"up_in_the_conversation"}] | covered | pass | 4 |
| The same text to two persons | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_same_text_to_two_persons"}] | covered | pass | 4 |
| A walk stays with its conversation | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_walk_stays_with_its_conversation"}] | covered | pass | 4 |
| A command with no target | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_command_with_no_target"}] | covered | pass | 4 |
| Up in an editor with no binding | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"up_in_an_editor_with_no_binding"}] | covered | pass | 4 |
| Two outputs of pages | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"two_outputs_of_pages"}] | covered | pass | 4 |
| A reply leaves two records | [{"file":"crates/mu-model/tests/bound.rs","test":"a_reply_leaves_two_records"},{"file":"crates/mu-cli/tests/typed.rs","test":"a_record_keeps_its_destination"},{"file":"crates/mu-cli/tests/client.rs","test":"one_page_with_breaks"}] | covered | pass | 4 |
| The history after a restart | [{"file":"crates/mu-model/tests/fill.rs","test":"the_history_after_a_restart"}] | covered | pass | 4 |
| More than 1000 texts | [{"file":"crates/mu-model/tests/fill.rs","test":"more_than_1000_texts"}] | covered | pass | 4 |
| A repeated text | [{"file":"crates/mu-model/tests/fill.rs","test":"a_repeated_text"}] | covered | pass | 4 |
| The same text to two persons | [{"file":"crates/mu-model/tests/fill.rs","test":"the_same_text_to_two_persons_after_a_restart"},{"file":"crates/mu-tui/tests/editor_targets.rs","test":"the_same_text_to_two_persons"}] | covered | pass | 4 |
| Bind an editor | [{"file":"crates/mu-model/tests/commands.rs","test":"bind_an_editor"},{"file":"crates/mu-cli/tests/layout.rs","test":"plan_show_holds_a_binding"},{"file":"crates/mu-config/tests/layout.rs","test":"a_table_of_an_editor"}] | covered | pass | 4 |
| An output with no group of pages | [{"file":"crates/mu-model/tests/commands.rs","test":"an_output_with_no_group_of_pages"}] | covered | pass | 4 |
| Rename the output of a binding | [{"file":"crates/mu-config/tests/rename.rs","test":"rename_the_output_of_a_binding"},{"file":"crates/mu-model/tests/commands.rs","test":"block_rename_moves_the_table"}] | covered | pass | 4 |
| Rename a bound editor | [{"file":"crates/mu-config/tests/rename.rs","test":"rename_a_bound_editor"},{"file":"crates/mu-model/tests/commands.rs","test":"block_rename_renames_an_editor"}] | covered | pass | 4 |
| A send enters the history | [{"file":"crates/mu-tui/tests/app.rs","test":"a_send_enters_the_history"}] | covered | pass | 4 |
| A pose is one entry | [{"file":"crates/mu-tui/tests/app.rs","test":"a_pose_is_one_entry"}] | covered | pass | 4 |
| No empty entry | [{"file":"crates/mu-tui/tests/app.rs","test":"no_empty_entry"}] | covered | pass | 4 |
| Each world has its own history | [{"file":"crates/mu-tui/tests/app.rs","test":"each_world_has_its_own_history"}] | covered | pass | 4 |
| No repeat | [{"file":"crates/mu-tui/tests/app.rs","test":"no_repeat"}] | covered | pass | 4 |
| An escaped slash in the history | [{"file":"crates/mu-tui/tests/app.rs","test":"an_escaped_slash_in_the_history"}] | covered | pass | 4 |
| Down with no walk | [{"file":"crates/mu-tui/tests/app.rs","test":"down_with_no_walk"}] | covered | pass | 4 |
| A command for a conversation of another world | [{"file":"crates/mu-tui/tests/editor_targets.rs","test":"a_command_for_a_conversation_of_another_world"}] | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-config` (round 4)
- exit 0: `cargo nextest run -p mu-config -p mu-cli` (round 4)
- exit 0: `cargo nextest run -p mu-config -p mu-tui` (round 4)
- exit 0: `cargo nextest run -p mu-convert -p mu-cli` (round 4)
- exit 0: `cargo nextest run -p mu-core -p mu-server -p mu-model -p mu-cli` (round 4)
- exit 0: `cargo nextest run -p mu-drafts` (round 4)
- exit 0: `cargo nextest run -p mu-model -p mu-cli` (round 4)
- exit 0: `cargo nextest run -p mu-model -p mu-tui` (round 4)
- exit 0: `cargo nextest run -p mu-tui` (round 4)
- exit 0: `cargo nextest run -p mu-tui -p mu-cli` (round 4)
- exit 0: `mise run check` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_bound_reply_to_two_persons)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_new_client_makes_the_tabs_from_the_journal)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_goes_to_the_world_of_the_tab)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_in_the_tab_all)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_on_a_world_with_no_page_form)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_to_one_person)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_to_two_persons)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_with_no_pane_of_persons)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_with_no_text)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_with_two_panes_of_persons)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_semipose_on_evennia)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_rule_on_the_outer_edge)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=one_page_with_breaks)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_joins_of_a_rule)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_file_that_cannot_be_read)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_label_with_no_tab_name)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_layout_table)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_server_table)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_world_layouts_table)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_tabs)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=not_toml)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=other_words_and_a_mark)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_three_new_fields)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_draft_follows_a_renamed_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_draft_of_two_lines_survives_a_quit)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test drafts --locked -E 'test(=a_draft_survives_a_kill)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_second_editor_with_no_id)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_table_of_the_editor)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_unknown_field_of_a_table)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=five_editors)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=plan_show_holds_a_binding)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test typed --locked -E 'test(=a_record_keeps_its_destination)'` (round 4)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_table_of_an_editor)'` (round 4)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_table_of_an_output)'` (round 4)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=another_field)'` (round 4)
- exit 0: `cargo nextest run -p mu-config --test rename --locked -E 'test(=rename_a_bound_editor)'` (round 4)
- exit 0: `cargo nextest run -p mu-config --test rename --locked -E 'test(=rename_the_output_of_a_binding)'` (round 4)
- exit 0: `cargo nextest run -p mu-drafts --test store --locked -E 'test(=a_draft_goes_only_to_its_target)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_blank_line_between_two_pages)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_blank_text)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_bound_editor_picks_the_pane)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_bound_send_needs_the_shown_tab)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_client_command)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_new_page)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_new_page_lost_halfway)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_new_page_to_two_persons)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_new_page_with_a_pose)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_page_command_of_two_lines)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_page_command_on_all)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_page_for_another_person)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_page_for_each_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_page_for_each_line_of_a_new_page)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_pose)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_pose_with_no_name)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_reply_leaves_two_records)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_reply_to_one_person)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_semipose)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=an_equals_sign_after_the_first_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=an_equals_sign_on_the_second_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=enter_with_no_target)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=no_name)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=no_page_form)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=two_returned_pages_stay_apart)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=two_slashes)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=an_output_with_no_group_of_pages)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=bind_an_editor)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=block_rename_moves_the_table)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=block_rename_renames_an_editor)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test fill --locked -E 'test(=a_repeated_text)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test fill --locked -E 'test(=more_than_1000_texts)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test fill --locked -E 'test(=the_history_after_a_restart)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test fill --locked -E 'test(=the_same_text_to_two_persons_after_a_restart)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_binding_keeps_the_tabs)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_hidden_output_keeps_the_target)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_new_layout_drops_the_tabs)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_reply_acts_only_on_the_shown_tab)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_reply_goes_to_the_world_of_the_tab)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_reply_to_two_persons)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_resize_keeps_the_tabs)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=each_refusal_of_a_reply_keeps_the_text)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=no_output_of_the_binding)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_target_follows_a_click)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_world_of_the_tab_left_the_list)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_pose_is_one_entry)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_send_enters_the_history)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_escaped_slash_in_the_history)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_unknown_command)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=down_with_no_walk)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=each_world_has_its_own_history)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_sends_the_editor_with_the_input_focus)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_empty_entry)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_repeat)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_text_for_each_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_editors_keep_two_texts)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=a_layout_that_brings_an_editor)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=each_editor_gets_its_draft_one_time)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test drafts --locked -E 'test(=each_world_has_its_draft)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_counts --locked -E 'test(=a_readout_covers_a_join)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=a_bound_editor_at_the_bottom_edge)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=a_color_for_a_conversation)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=a_color_for_the_mark)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=a_command_with_no_target)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=a_draft_of_a_conversation_after_a_restart)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=a_long_group_of_names)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=a_refused_page)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=a_step_to_another_tab_and_back)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=a_waiting_reply)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=a_walk_stays_with_its_conversation)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=pull_a_page_into_an_ordinary_editor)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=pull_a_page_into_its_conversation)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=the_binding_goes)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=the_label_of_no_target_stands_out)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=the_line_of_a_bound_editor)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=the_line_of_the_tab_all)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=the_mark_after_a_restart)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=the_mark_goes_with_the_text)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=the_same_text_to_two_persons)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=two_outputs_of_pages)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=up_in_an_editor_with_no_binding)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=up_in_the_conversation)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test bound --locked -E 'test(=a_refused_page_command)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=a_command_for_a_conversation_of_another_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=a_command_from_a_bound_editor_is_not_paged)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=no_target_with_no_page_form)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test editor_targets --locked -E 'test(=the_words_of_the_table_editor_target)'` (round 4)

## Dropped

None.

## Lens notes

- verify: The read checks of tasks 2.4, 8.1 and 8.2 hold at head.
- verify: Row R-27 of prior.json is fixed: the_words_of_the_table_editor_target gives a client the table and asserts the drawn label and mark.
- verify: No test gives [editor-target] an unknown field. The attribute deny_unknown_fields of EditorTargetTable refuses it, and no scenario asks for it.
- verify: unlisted-edge: an empty `new-page` or `no-target` passes the check, and the client then draws no label for that target.
- verify: The defects of R-19 and R-20 are gone: `name_before` carries the renames through a rename with a resize, with the test `a_rename_and_a_resize_taken_back_keep_the_tabs`, and `a_new_layout_gives_new_tab_ids` now reads the pane after the way back.
- verify: ver-1 is another input of the requirement than the one of R-28: the output comes to the screen, and no rename is part of it.
- verify: unlisted-edge: the editor `reply` is bound to `pages`, which no line of the plan places, and another output `friends` with group = "player" is on the screen. `/pane-tab-send hi` in `reply` sends nothing, which is safe, but the warning says that no pane on the screen has group = "player", which is not true. A warning that names the missing output of the binding would be correct (crates/mu-model/src/tab_commands.rs:62, crates/mu-model/src/texts.rs:81).
- verify: D3 says that pane-tab-send and the tab steps ask the module of the target for the pane of a bound editor. The code asks `bound_output` in crates/mu-model/src/tab_commands.rs, and `reply_panes` repeats the check of `target_of` that the output is placed and has group = "player". Both checks give the same result today.
- verify: No test sets a field of `editor-target-open`. The code at crates/mu-tui/src/view.rs:92 adds the fields, and no scenario names them, so the grade does not change.
- verify: The label of the tab `all` adds the fields of `notice-info` to the line under it, so a `bg` of `[theme.rule]` or the bold of `rule-active` under the mouse stays in the label. The notice segment of the statusline and `editor-count-over` read the style of a notice in the same way, so this is not graded as a break of the sentence.
- verify: The stale list of R-21 is fixed: DraftStore::pull compares the target of the row, and a_pull_refuses_a_draft_of_another_target proves it. No test of mu-model reads the warning of that path.
- verify: The rename with an open list of R-22 is fixed: DraftList::swap compares the owner and the block, and pull_after_a_rename_with_the_list_open covers it.
- verify: In a pane of several worlds the label of an editor has the character of the world before the name, and the row of the list shows only the names. D7 says that the list shows those names, so this is no finding.
- verify: unlisted-edge: a client that starts after a world got another id lists the older drafts of a conversation under an unknown world, and it refuses each pull of them, so the person can only read or delete them.
- verify: The client test of a conversation draft uses the stand-in file Rows, and the store test uses the real file. No test that I read gives a draft with a target through the thread of crates/mu-model/src/drafts.rs, which passes the target on by a read of the code.
- verify: The tests of the scenarios Two editors and Two worlds start from free drafts in the file and do not run the quit first. The quit itself is covered by the tests of the built binary.
- verify: unlisted-edge: Alt+Enter on the tab `Bob` with the lines `hi`, `p al=x` and `two`, where only `hi` goes, gives back `/pane-tab-send p al=x`, a line break and `two`. A text with a line break is no command, so the next send pages Bob the words `/pane-tab-send p al=x`. The returned text is the one that the requirement asks for.
- verify: unlisted-edge: a page command that is not the first returned line, such as `one` and then `p al=x`, goes back without `/pane-tab-send`. The requirement `A page command goes as typed` reads only the first line of a text, so the code sends that line as a page to Bob again.
- verify: unlisted-edge: a refused `/pane-tab-send hi` from a bound editor goes back as `hi`. The next Enter sends the same page.
- verify: ver-2 breaks a living requirement of client-layout, not a requirement of this batch. It lowers no grade here.
- verify: No test draws a label that is cut with an ellipsis. No scenario asks for one.
- verify: `each_bound_send_is_a_page` uses `page_command` as its check for a typed line. The tests `a_reply_to_one_person` and `an_equals_sign_on_the_second_line` fail if that function takes too much, so the test is no tautology finding.
- verify: unlisted-edge: a client command that needs no layout, such as /search-open, goes into the history of the target that the core has at the send, not of the one that the client showed, if a configuration changed the tab between the two.
- verify: No test opens the history search in a bound editor. No scenario asks for it, and the code reads the history of the same tab key as Up does (crates/mu-tui/src/update.rs:778).
- verify: No single test runs the client binary from a bound send to the typed event in the journal. The core test ends at the effect RecordTyped, and the server test starts at the call of the client crate. The step between them is the one call in crates/mu-model/src/calls.rs:272, which passes `to` on.
- verify: The helper `saves` of crates/mu-model/tests/commands.rs checks only that a SaveLayout effect exists, not its plan. The plan is the layout on the screen, and other tests cover each step from there to the file, so this is no gap.
- verify: unlisted-edge: an output can have the block name `none`, and /editor-set <editor> to none then removes the binding, as the requirement says, so the command cannot bind an editor to that output.
- verify: The defect of R-18 and R-32 is gone: the requirement now names the world of a bound editor's target, the code does the same, and a scenario with its own test covers it.
- verify: A command from a bound editor with no target goes into no history. The sentence about commands does not repeat that case. The requirement 'Each conversation has its own history' states it, and D5 too, so it lowers no grade.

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
| R-18 | 3 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-model/src/commands.rs",423] | resolved | resolved in round 4 from fixed 7fbca2ec21c31b28e185419b23dd0b99ba6631a9 | 3 |  |  | A command run from a bound editor whose tab is a conversation of another world goes into the history of that world, but the requirement sends each command to the current world. The delta contradicts itself: 'Each conversation has its own history' asks for what the code does. |
| R-19 | 3 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["specs/client-layout/spec.md","Requirement: A tab lasts until the layout on the screen changes"],"Another change of the layout SHALL keep the tabs."] | resolved | resolved in round 4 from fixed f666a7b9800b51d3f14a8923549abdce000c343e | 3 |  |  | A layout step that renames an output and also changes something else, such as a size, drops the tabs of that output. Example: in arrange mode rename `comms` to `talk`, resize it, then cancel. The cancel takes back both in one step, so `only_renames` is false and the tabs are not adopted. `keep_layout` then looks for `comms` in the old layout, which holds `talk`, and drops the tabs. A second client that gets a rename and a resize in one configuration loses them too, and an editor bound to the output falls back to the tab `all`. |
| R-20 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-model/tests/seen.rs",904] | resolved | resolved in round 4 from fixed 1b73e99dcdece9137169124cd50f4e782c36bee7 | 3 |  |  | `a_new_layout_gives_new_tab_ids` is the test of the changed `worlds`, and it passes with the drop of the tabs removed. A table with `worlds` gives the pane another owner in `key_of`, so the test reads a new pane with new tab ids, whatever `unchanged` and `keep_layout` do. |
| R-21 | 3 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["specs/draft-list/spec.md","Requirement: A draft of a conversation goes only to that conversation"],"THEN the client SHALL change no editor and give a warning that names the target."] | resolved | resolved in round 4 from fixed bde4631561d6d2766060f10bf54e01c23d067e0e | 3 |  |  | The refusal of a pull into another target reads only the target in the loaded list, and the store never compares the target in the file. Client A has the list open with the free unbound draft `hello`. Client B pulls it into `reply` on Bob, which writes the target Bob, and quits. Enter in client A then puts the text for Bob into the main editor, with no warning, and the file loses the target. |
| R-22 | 3 | 4 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-tui/src/draft_list.rs",129] | resolved | resolved in round 4 from fixed ab2bb339c62380d03532cd72ffd9cdd0c00b147a | 3 |  |  | An open draft list does not follow a rename of a bound editor. The list now holds the key of the editor with its tab, but a swap names keys with no tab, so the comparison in DraftList::swap fails. If another device renames `reply` while the list is open on Bob, Enter pulls the draft into the old key `reply`, which no pane shows. The list closes and the renamed editor stays empty. |
| R-23 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-model/tests/seen.rs",1574] | resolved | resolved in round 4 from fixed 1b73e99dcdece9137169124cd50f4e782c36bee7 | 3 |  |  | The test of the scenario A hidden output keeps the target presses no send key. It checks only the target in the snapshot. The bound send also compares the shown tab of the hidden output, and no test sends while another block hides the output, so a build that refuses that send passes. |
| R-24 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-model/tests/seen.rs",1587] | resolved | resolved in round 4 from fixed ab2bb339c62380d03532cd72ffd9cdd0c00b147a | 3 |  |  | The test of the scenario No output of the binding checks only Target::Missing in the core. No test draws the label of an editor with no target: the label tests draw the tab all and a conversation. A client that draws no label for Target::Missing passes each test. |
| R-25 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-model/tests/bound.rs",135] | resolved | resolved in round 4 from fixed ab2bb339c62380d03532cd72ffd9cdd0c00b147a | 3 |  |  | The test of the scenario A client command in a bound editor runs /pane-tab-prev and checks only that no text goes and no warning comes. It does not check that the command did anything. No test checks that /search-open opens the search view from a bound editor; a_command_with_no_target runs it and does not look at the view. |
| R-26 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/editor_targets.rs",316] | resolved | resolved in round 4 from fixed ab2bb339c62380d03532cd72ffd9cdd0c00b147a | 3 |  |  | The last check of a_refused_page cannot fail. The returned `yes` is in `reply` with the cursor at its start, so the typed command becomes `/editor-set reply to noneyes`. The layout refuses that output, the binding stays, and the submit empties the editor. So the check never reads the editor with no binding, which it is there to prove empty. |
| R-27 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The table editor-target sets the label and the mark"] | resolved | resolved in round 4 from fixed ab2bb339c62380d03532cd72ffd9cdd0c00b147a | 3 |  |  | the requirement 'The table editor-target sets the label and the mark' is PARTIAL: The code holds, but the scenario `Other words and a mark` has no test that fails without its THEN. Its test `other_words_and_a_mark` only reads the settings back with `mu config show`. No test of mu-model or mu-tui gives a client a configuration with `editor_target`. So `State::editor_target_of` can return the defaults, or `target_label` and `tab_cells` can use a fixed `to <tab>` and `~`, and each test still passes. Fix: add a test in crates/mu-tui/tests/editor_targets.rs that applies a `GetClientConfigResponse` with the `editor_target` label `> {tab}` and the draft mark `✎`, types text on the tab `Bob`, clicks `Joe`, and asserts `> Joe` on the line below the editor and `Bob✎` in the title row. |
| R-28 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A tab lasts until the layout on the screen changes"] |  | regressed from fixed f666a7b9800b51d3f14a8923549abdce000c343e | 3 |  |  | the requirement 'A tab lasts until the layout on the screen changes' is PARTIAL: The code breaks the sentence `Another change of the layout SHALL keep the tabs.` Input: in arrange mode the user renames `comms` to `talk`, resizes it and cancels. The output `comms` is back with the same `group`, `show`, `omit` and `worlds`, but its tabs beside `all` are gone, because the one step holds a rename and a size. The four scenarios themselves hold. See ver-1. |
| R-29 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A draft of a conversation goes only to that conversation"] |  | regressed from fixed bde4631561d6d2766060f10bf54e01c23d067e0e | 3 |  |  | the requirement 'A draft of a conversation goes only to that conversation' is PARTIAL: Both scenarios hold and have tests that fail without the behavior, and the row shows the target. The sentence `IF the user pulls such a draft into an editor whose target is not the same, THEN the client SHALL change no editor and give a warning that names the target` breaks on one input: a draft that was unbound when client A loaded its list, and that client B then pulled into the conversation with Bob and left free. Enter in client A puts it into the main editor with no warning, because only the loaded list is compared and DraftStore::pull does not compare the target of the row (ver-1). |
| R-30 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A bound editor takes the tab in front as its target"] | resolved | resolved in round 4 from fixed 1b73e99dcdece9137169124cd50f4e782c36bee7 | 3 |  |  | the requirement 'A bound editor takes the tab in front as its target' is PARTIAL: The code holds. Two scenarios have no test of their THEN. For A hidden output keeps the target, no test sends from `reply` while another block hides `pages` (ver-1). For No output of the binding, no test draws the line below an editor with no target (ver-2). |
| R-31 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A bound editor sends a page to its target"] | resolved | resolved in round 4 from fixed ab2bb339c62380d03532cd72ffd9cdd0c00b147a | 3 |  |  | the requirement 'A bound editor sends a page to its target' is PARTIAL: The code holds, and seven of the eight scenarios have a test. For A client command in a bound editor, no test checks that the search view opens (ver-3). |
| R-32 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Each world keeps an input history"] | resolved | resolved in round 4 from fixed 7fbca2ec21c31b28e185419b23dd0b99ba6631a9 | 3 |  |  | the requirement 'Each world keeps an input history' is PARTIAL: The code breaks the sentence 'A command of the client SHALL go to the current world.' Input: the current world is alpha/aria, `reply` is bound to an output with `group = "player"` and `worlds = ["*"]`, the tab `bryn:Bob` is in front, and the user runs `/search-open dragon` in `reply`. The command goes into the history of beta/bryn, not of alpha/aria. The code follows D2, D5 and the requirement 'Each conversation has its own history', so the sentence of the spec is what needs the fix. All seven scenarios hold and have a test. |
| R-33 | 4 | 4 | blocker | in-change | wrong-behaviour | ["path","crates/mu-model/src/state/tabs.rs",122] |  |  |  |  |  | A layout change that brings an output to the screen drops the tabs that its pane already has. Example: `alpha/aria` is the current world and its layout has no `comms`. The layout of `beta/bryn` has `comms` with `group = "stream"`. The game of `beta/bryn` sends `[Public] Bob: hi`, which makes the tab `chan-public` in the pane of `beta/bryn`. The switch to `beta/bryn` gives a new layout id, `unchanged` finds no `comms` in the old layout, and `keep_layout` drops the tab. The layout on the screen lost no output and changed no field of one. The tabs that the journal made at the start of the client go the same way at the first visit of such a world, and an editor bound to an output of pages there falls back to the tab `all`. |
| R-34 | 4 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-model/src/tab_commands.rs",62] |  |  |  |  |  | The refusal requirement says that pane-tab-send sends nothing when no pane on the screen has a block in front with group = "player", with no exception for a bound editor. The code sends in that case: with `reply` bound to `pages`, `pages` behind `talk` (no group) and the tab `Bob` of `pages` in front, `/pane-tab-send hi` in `reply` sends `page Bob=hi`. The code follows the other requirement, 'writes a page for the tab', and choice C14, so the delta contradicts itself. The guide of layouts repeats the wrong refusal, and no test runs pane-tab-send with a hidden output. |
| R-35 | 4 | 4 | blocker | in-change | wrong-behaviour | ["path","crates/mu-drafts/src/lib.rs",600] |  |  |  |  | scope? beyond-scope 0.70 | The store refuses a pull into the same conversation after the world got another id. `check_target` compares the raw `world_id` of the row with the new id of the world. The client maps the old id to the new one in the list and in the pull, but no step rewrites a free row of the file. Example: the client runs, a Reset to another journal gives alpha/aria a new id, and the file holds the free draft `secret` of `notes` for Bob under the old id. The list shows it in alpha/aria, and the check of the client passes on the tab Bob. The store then answers OtherTarget, so the editor stays empty and the warning says that the draft belongs to Bob. Each later try gives the same. |
| R-36 | 4 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-model/src/state/renames.rs",273] |  |  |  |  |  | A page that comes back after a rename of its bound editor goes to the old name of the editor. Each waiting line keeps the block name from the press (`Place.block`), and a rename swaps panes, tabs and notices but no waiting or returned line. Example: `reply` sends `yes` to Bob while a quote to that world still runs, `/block-rename reply answer` runs, and then the send is refused or lost. The client puts `yes` under the key of `reply`, which no pane shows, and `answer` on the tab `Bob` stays empty. This breaks `the lines of the typed text that did not go SHALL go back to the unsent text of its conversation`. A returned line of an unbound editor does not have this fault, because the client takes its editor from the layout of now. |
| R-37 | 4 | 4 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-tui/src/model/editors.rs",113] |  |  |  |  |  | A rename of a bound editor can leave the unsent text for a conversation of another world behind. The text of a conversation has the world of the tab as its owner, but a rename swaps only the owners whose layout has that name. Example: `alpha/aria` has a layout of its own with `worlds = ["*"]` on `pages`, `beta/bryn` uses another layout, `reply` holds `half` for the tab `bryn:Bob`, and the user runs `/block-rename reply answer`. The swap names only the owner `alpha/aria`, so `half` stays under `reply`, and `answer` on `bryn:Bob` is empty. The living requirement of client-layout says that a renamed editor keeps its text for each world. |
| R-38 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The entry pane-tab-send refuses with a reason"] |  |  |  |  |  | the requirement 'The entry pane-tab-send refuses with a reason' is PARTIAL: All six scenarios hold and have a test. The code breaks one part of the sentence: `if no pane on the screen has a block in front with group = "player"`, THEN the core SHALL send nothing. Input: `reply` is bound to `pages`, the output `talk` with no group is in front of `pages` in the same stack, the tab `Bob` of `pages` is in front, and the user runs `/pane-tab-send hi` in `reply`. The core sends `page Bob=hi`. The code follows the requirement 'The entry pane-tab-send writes a page for the tab' and choice C14, so the sentence of the spec, and line 291 of the guide of layouts, are what need the fix. See ver-1. |
| R-39 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A returned page goes back to its conversation"] |  |  |  |  |  | the requirement 'A returned page goes back to its conversation' is PARTIAL: The code breaks the sentence `the lines of the typed text that did not go SHALL go back to the unsent text of its conversation`. Input: `reply` sends `yes` to Bob, the editor is renamed to `answer` before the answer of the server, and the send is refused. The text goes to the key of `reply`, which no pane shows, and `answer` on the tab `Bob` stays empty. The three scenarios hold, and each has a test. See ver-1. |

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
| crates/mu-drafts/src/lib.rs | ed6208aa4bd080e09831d54e9b58d4ab9f8be471 | sha256:0a2ce0b2dc0149fcbdd8316acdad8522db2c1eb99783fc33cb92023d7ba6b231 |
| crates/mu-drafts/tests/store.rs | 4d254e4bd84a1e12c04c438798eed4d4985a4cea | sha256:94ab010cdf36743b7fe035e4c9d7da9495351c49f892b50eb4de0a0bdb582a57 |
| crates/mu-model/src/calls.rs | 803e4d4aed26cb7e5f5ec5b7c9edcc6df1212026 | sha256:6ef64f75e24ab6b4dce3a36b2f03f3d80b75d49a74876a0ba09f4ecd7834246f |
| crates/mu-model/src/commands.rs | 4ad5502bb74009bb4cd217054d50a7feeb4d2b72 | sha256:2c9bb463511b90f582cc070587131c8e1193a1aa0c5f34b5220cbe182817b239 |
| crates/mu-model/src/configure.rs | ffeebe2900e9d069776f83a37494a83d09fe5fa7 | sha256:f69e628e963a8374a83e8b0d995ddcd8d41aeb51bf56cde6be2b562706ad879a |
| crates/mu-model/src/core.rs | e82329b4a6ba089008988f5aefbd180940382e8f | sha256:ae688ea894606a915fe986c0526efc7c0645ee1e792c38485ba03e4940eeb427 |
| crates/mu-model/src/drafts.rs | 4eb660d04fce315e54c7b42c47225c3a1369b255 | sha256:d9e1ef8ff115f41857941c8bd50c45b3964ac34eacf100ff82a749e9653dbe1b |
| crates/mu-model/src/edge.rs | c1e89075d47962814505d53af57a8fdf1044a82b | sha256:bf9c2d1f0b5b133d327a14f449c9d5b3a1e54c8dcb9d3a6e21d377deb7df033b |
| crates/mu-model/src/history.rs | 02c20522493c01cdc2643ce764285f62e3ce9336 | sha256:957f419ec47c575341ca0124f6fa50f95938cf6ea56dd62b7ad7dfce789fe4d3 |
| crates/mu-model/src/input.rs | 111aa2d2607af1e45673d3c7caaa2bec8e2ed918 | sha256:cc389d30056586a55dfb68964d60fe2c9d3c9fd7b6aff3cabe581b4ca6f535dd |
| crates/mu-model/src/key.rs | 9c0c926161fc0ecb40f839f87e9f90e848204e2f | sha256:ca18e83a4ab8e61dbdc20af70c5d9bb7bf6421181b9b96fb9317902c813a88a0 |
| crates/mu-model/src/layouts.rs | b852ae5feec7d4930497eb7bfffbbef833c95cee | sha256:ceda8281af201c1b19239755692385b71f8c146cfb82e575263b482ceb25f0a8 |
| crates/mu-model/src/lib.rs | 0e58275700e384253cc7053eb44ee1eebcc9a90f | sha256:f094344fb69c6894377d5d04905c7ce433120a5611be662882b0547b8e6d5b52 |
| crates/mu-model/src/server.rs | 4fb969bb85d9443b0172859d51df670e60169139 | sha256:6ba8afbc078e6b70ee30fa1aad33358b0b068d74aa040f01edf6b231efad1e9d |
| crates/mu-model/src/state.rs | ecbf457600a34d54a92c59d636be8ae98453e561 | sha256:dbd6cfc6590191727fc401cb366eeb73e1cf0c3c8fe269ab306e91a137b8ccb9 |
| crates/mu-model/src/state/drafts.rs | a0aa71001875fc38536271cdd14fc64d0703b2ee | sha256:1d005210a4b0301419c8694a062addc6d99c2d0b153e2f8866c97400885a8233 |
| crates/mu-model/src/state/fill.rs | 52623134f42a62d0d444c9c51b80cab9a698abbc | sha256:55c8e0e001540184e0c51a19a473c1950939844f92efbb8b71b4d4cb2c430c5e |
| crates/mu-model/src/state/paced.rs | 0c98c3dab84bbe5c90defb5123d2a59a4736c4ad | sha256:321e075187e1a87f70b10a3dfbd3958736206727d833df9b5f2eec336feed4a8 |
| crates/mu-model/src/state/renames.rs | 92833d4da6a62d40a85b5e2fbf7ac499fe394cc8 | sha256:e112349fbe0113a73f6c9f9dda82d4979bddb39ba1d38b48e0df7be2792a23fb |
| crates/mu-model/src/state/session.rs | b2b15c5437af80c9e739f41144542eedebdedbbc | sha256:4a283af8f37814305137db0e11aaf8a8a63d79ececc85b28967d448e19032917 |
| crates/mu-model/src/state/tabs.rs | e300c0f9c952545c8da98969dc92a1b48f829004 | sha256:e1df1692f6e38edc3aa91dac03d91166ab1a57a1ccdca928fe05977c70639066 |
| crates/mu-model/src/tab_commands.rs | aab6cf4c1841eba36ca8e054c28901d4e5932187 | sha256:2478e207fbcc24ebb9a206e91af607767f8da7c6b495ab3a1d2a5ed7d8403df8 |
| crates/mu-model/src/target.rs | 529021317141ff118f9d5fcd134b6bc7821d96af | sha256:915ed44dddbbbf4a54573379323b6c45a8a9a1ab469eb9c3b23e940565b561ea |
| crates/mu-model/src/texts.rs | bba250dd3666266a0a044094c8eed584439497dc | sha256:3068fcf6c3d3313922bf3467525ed1f3709c471d249da1c9cedfd2fd93922b32 |
| crates/mu-model/tests/bound.rs | 067cfd6ac784074658bc5a435d448a1b6e1eba21 | sha256:9cea344a67929fa498a07e50ea8386ae32415f260ee2d1f99126cf5c6b313782 |
| crates/mu-model/tests/commands.rs | a54c05aba9425312ee426e4b3414522cb7795d0a | sha256:712e3e480e37e14f73f1fc48a6a62e771780596270fee4873c1564954ddda316 |
| crates/mu-model/tests/drafts.rs | 5dd95229043c7f54fb3500fd9cb03eddc7a4ecd7 | sha256:2d3a0d88d86f985d1bee28c5006b3fa4f887ebac696cf8bdaab336df764470e9 |
| crates/mu-model/tests/fill.rs | 336dd7cfe288c38014df18c2238b137db630391f | sha256:b96ddf6b90cb486746f695cdfa4f5d111cb3168d37162766178059314114fe12 |
| crates/mu-model/tests/history.rs | a5af63ad4271e2454857e87666a89437f734565c | sha256:f379731eb0e308001a30981153a3d37282dd8817f6ccf105075a4b35fac69b24 |
| crates/mu-model/tests/paced.rs | f1886d82031eac7dbc12351864de1a80594679a2 | sha256:2098d247b663cfefdefb1283b83fe1b20d53efe21ce08902a614c14644f1845b |
| crates/mu-model/tests/rename.rs | 0318495563abdd3b3e3a433e514bf52444b28cd1 | sha256:5ff0da7fc9928f3644c526af0a788c88945c15b640d18d4fc83d8ff308cfc1ad |
| crates/mu-model/tests/seen.rs | c8c605106e2d2dc822d4555a4551b8fe72619f0f | sha256:7db7e0a5c80bc587264ec27cdb28b0abbc7cec85d2653b1db4e6b398f7e5399d |
| crates/mu-model/tests/support/mod.rs | acb09cfcbbcf6175725cee678c44f2077168a7a3 | sha256:54ccc7a4b83f4a1c5af3ed145ba1b1732968cc3b3684a926a336c2c723714724 |
| crates/mu-model/tests/texts.rs | 27265170c3ca1929c400ab84aaafb6dd80614c14 | sha256:4805da3538f59f95f92993fcdcdbc3ca81785077e8d3fbf6ada03fd3a8b913f0 |
| crates/mu-model/tests/world_ids.rs | bdc930e3e1e4986551413eb006880594cc24d102 | sha256:fdd76547c5ebf09073885fea7180e938a524c1ff1d521b355acfba0af2e5ef6b |
| crates/mu-proto/proto/mu/v1/portal.proto | 83525d136f6ca9d9bc80889a3e0ad3f911e30c47 | sha256:3c9c2886ca55a13c931359486ac4d778246b8ff5c7aa326a306f18aebef5af07 |
| crates/mu-server/src/convert.rs | c088892c6bad02bf47598bd79d977147075eb204 | sha256:70c2f33523f160a5d374473e1be33cf158a9fd6b4e53f96229fb27dbc5520f10 |
| crates/mu-server/src/service.rs | 7b459c2fc07db413996a4449b89a86adca6860e1 | sha256:4186c15d475014130766be8b839d5f8181b747a9a4352f98cd36ec409f87d463 |
| crates/mu-server/src/store.rs | 570901b0c3e62d080010c67cf94cdea56c77c3ec | sha256:19afd7a89fff888bb5b57a13a1149769e2fdade1bc05d586c1aeac8f450afcb7 |
| crates/mu-tui/src/arrange.rs | 3d9bb6a27cbdecf97c9c0528f8070af40987ba3b | sha256:5953e9d6ad2afc0e2cb7a2b87f671daca8d085ea5c62bb1bc1f41972a10cefc3 |
| crates/mu-tui/src/draft_list.rs | 8f043dbd0ed7f931c810b0589a0a996a3b9e74a3 | sha256:3265f7744a4270bbd0513438202c1ea5dfdf02ce485dec402a0f344ac0ba99bd |
| crates/mu-tui/src/drafts.rs | 3c0a6007bb4d0da6fa0109afc63686e58229bde4 | sha256:3d9b7028ac8cd425824b6c9592f6b56fad2372975d2ef8ff534d11dd06237d05 |
| crates/mu-tui/src/geometry.rs | cebe0af3cc00156e7342b60cee77c2bef3f30c71 | sha256:a08e19ea6b8ea6fcafcf6f2d64c05d1668fbddeaa244012e864b575937df04a1 |
| crates/mu-tui/src/model.rs | c92d09110e574aef334050fbaac219b52e97a029 | sha256:7298c780871ff453b60756ecae7a402a8c08d193b2ea1243e1494bd9fbf54de6 |
| crates/mu-tui/src/model/editors.rs | a142c0a918a007489b507f3bc3a58a0ca273c8bd | sha256:a134c4d5ee3d170868a26ca422d24c6fd60ff0eb0a2d733707be83924f691f09 |
| crates/mu-tui/src/registry.rs | 84bf36c483262d3126327887ed14847a0ac5fa16 | sha256:76e8b3bec8d050113823599116dc1074948c1726810e68275dfb3aa7d3d08850 |
| crates/mu-tui/src/update.rs | af2008fd409c56e63ef158a097287f875f304fbe | sha256:23ff53bea7a720f03ff2c3ad68d7bb09ac87e9335dcdb5fef3e732e626d92094 |
| crates/mu-tui/src/view.rs | 3d39619595d7fedc0688e115dba59c3888b93766 | sha256:de6b5ac428ff8d7d32027ef6647d7b5cf7a9f3c50225f3a2ee61899a492c9495 |
| crates/mu-tui/tests/editor_targets.rs | 8099cc5d2ac74b35881547d453cd7c3e9cf07fc4 | sha256:c6747b3173663c04f389676f68474f7c1850e61a5540542c16ca471416b9ef9a |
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
| docs/src/content/docs/guides/layouts.md | 596e5eaf11bd74312ec1fc7289770e5ccbf1333c | sha256:2d52513e96654c50b8f04113c717fca29a7512f79824cec6fb58bf4b46b1d4c8 |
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
| openspec/changes/bound-editor/specs/editor-targets/spec.md | 0a40d1607e5e0aabe7bc575658eb49f5d8444fe5 |  |
| openspec/changes/bound-editor/specs/input-history/spec.md | 6a5fa92d20f62fe5ec9489eab5cd554645165fe0 |  |
| openspec/changes/bound-editor/specs/layout-editing/spec.md | 97a2bc65b507144165d3c2026e3f3815b1092b3c |  |
| openspec/changes/bound-editor/specs/terminal-client/spec.md | 289c82b604b867b3b2f17909c0e951e568d50b31 |  |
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
