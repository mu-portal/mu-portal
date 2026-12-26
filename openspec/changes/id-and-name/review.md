---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-26T22:46:12+00:00
head: 01f66aa7c5e43568f73ff9c0dca6ad3ceef86bfa
round: 3
next_id: 30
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
| R-23 | verify | blocker | in-change | The page server-and-clients.mdx does not state that a client names a world by its name. Its one changed line says that RenameWorld gives a world a new name. No sentence says how a call or a client identifies a world, and the text of ListWorlds does not list the name. | tasks.md > 3. Documentation — "`docs/src/content/docs/architecture/server-and-clients.mdx`: a reader learns that a client names a world by its name." | Add one sentence to the page, for example at the text of ListWorlds: the call gives each world with its name, such as `alpha/aria`, and a client names a world by that name in each other call. |  | severity? should-fix 0.67 | unmet-requirement |
| R-24 | verify | blocker | in-change | I3 covers the help of `mu world` and of `mu layout`, but its Enforced path is only crates/mu-cli/src/world.rs. The help texts and the value names of `mu layout` are in crates/mu-cli/src/layout_verb.rs. The code and the test hold the invariant, and only the path is incomplete. | design.md > Invariants — "Enforced: `crates/mu-cli/src/world.rs`. Test: `the_help_of_the_world_and_layout_verbs`" | Name crates/mu-cli/src/layout_verb.rs in I3 beside world.rs, or split I3 into one invariant for `mu world` and one for `mu layout`, each with its own path. |  |  | wrong-behaviour |
| R-25 | verify | blocker | beyond-scope | `/block-size main fill` on the block of the first line shows no notice. `Layout::fill` has no check for the first line, so it gives back the same layout, and `change_layout` drops an equal layout with no message. The code is older than this change, but the MODIFIED requirement states the notice. | crates/mu-config/src/layout/change.rs:477 — "steps[index].size = None;"; scope basis: proposal.md > Impact — "No type, no function and no field changes." | Refuse the first line in `Layout::fill` with the error that `Layout::resize` gives, and test `/block-size main fill`. If this change must stay words only, list the input under `## Not covered` of design.md and fix it in its own change. |  | severity? should-fix 0.61 | unmet-requirement |
| R-26 | verify | blocker | deviates-design | The rewritten requirement says that a table with a field other than show, omit and worlds makes the layout bad. mu takes the field group in a table, and another requirement of the same capability asks for that. The base spec has the same stale sentence, and this change writes it again. | specs/client-layout/spec.md > Requirement: The tables of a layout are checked — "if a table holds a field other than `show`, `omit` and `worlds`"; scope basis: design.md > D3: The words of the specs change by one table of rules — "Each MODIFIED block is the requirement of the planning base with these rules applied, and nothing else:" | Leave the code as it is. Write `show`, `omit`, `worlds` and `group` in the sentence of the MODIFIED block, and record this one correction as an exception in D3. |  | scope? in-change 0.78; severity? should-fix 0.73 | unmet-requirement |
| R-27 | verify | blocker | in-change | the requirement 'The guide of the layouts describes the tables' is PARTIAL: The guide holds all that the requirement states: `[outputs.<block>]`, `quiet`, the four lines of `default` and a table that shows `sent`. But the scenario "The tables in the guide" has no test and no post-merge row. The project forbids a test that reads a page, so no code fix raises this grade. The operator can accept the gap, or a change can remove the requirement from the specs. | review > requirement — "The guide of the layouts describes the tables" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-28 | verify | blocker | in-change | the requirement 'The tables of a layout are checked' is PARTIAL: The sentence is: "A layout SHALL be bad [...] if a table holds a field other than `show`, `omit` and `worlds`". The input `[outputs.side]` with `group = "player"` holds another field, and mu takes the layout. Each scenario holds and has a test. The code is right by the requirements about `group`, so the sentence of the spec is what is wrong. See ver-1. | review > requirement — "The tables of a layout are checked" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-29 | verify | blocker | in-change | the requirement 'The block commands hide and resize a block' is PARTIAL: Each of the five scenarios holds and has a test. The sentence "For the block of the first line, it SHALL change nothing, and SHALL show a notice that names the blocks beside it that take a size." also covers the size `fill`, which the sentence before it names. With `/block-size main fill` on the layout `default`, the layout does not change, but no notice shows. No test runs that input. The code is older than this change, which edits only words. | review > requirement — "The block commands hide and resize a block" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-25 | blocker | deferred | The owner decided on 2026-12-26: the defect is older than this change, which edits words only, so its own bug issue holds the fix of /block-size main fill on the block of the first line. | https://github.com/mu-portal/mu-portal/issues/910 |
| R-26 | blocker | deferred | The owner decided on 2026-12-26: the sentence is stale on main too and the code is right, so a later change adds the field group to the sentence of The tables of a layout are checked. | https://github.com/mu-portal/mu-portal/issues/911 |
| R-27 | blocker | accepted | The owner decided on 2026-12-26: the guide holds each text that the requirement states, and the project forbids a test that reads a documentation page, so no test can cover the scenario The tables in the guide. Issue 911 names the scenario for a later change. |  |
| R-28 | blocker | deferred | The owner decided on 2026-12-26: the sentence is stale on main too and the code is right, so a later change adds the field group to the sentence of The tables of a layout are checked. | https://github.com/mu-portal/mu-portal/issues/911 |
| R-29 | blocker | deferred | The owner decided on 2026-12-26: the defect is older than this change, which edits words only, so its own bug issue holds the fix of /block-size main fill on the block of the first line. | https://github.com/mu-portal/mu-portal/issues/910 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | b4f98940a5d97c337363f34f99fae531fbef42d4 | 94c7a96c9389dc5dbdf0b59c54684fba2b7e92ef4029b6ecf9b13372d1a1dfbe | e1c182389909 | changes-requested | 22 | 0 | 0 | 0 |  |
| 2 | plan | check | 26b8661d97298c1e26c486d4d29cb6374bd4e8d3 | 10234c459f99fd2e42e79c66bf7dc852a3a7108bb709c1229935bf7a8d3e8a2d | 8839d29345ed | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 01f66aa7c5e43568f73ff9c0dca6ad3ceef86bfa | 17658fedb82591eaf5a239c0b853fcc445e731926b3a99da2dab313eb0183157 | 8839d29345ed | changes-requested | 7 | 0 | 0 | 22 |  |

## Judge

judge: 8 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| One registry names each entry | MET | crates/mu-tui/src/registry.rs:276 — "pub static ENTRIES: &[Entry] = &["; crates/mu-tui/src/registry.rs:756 — "ArgKind::Block => model"; crates/mu-model/src/commands.rs:130 — "ArgKind::Block,"; crates/mu-model/src/key.rs:229 — "Self::Block => "block name","; crates/mu-tui/tests/app.rs:2227 — "assert_eq!(run_command(&mut app, "/help-toggle"), []);"; crates/mu-tui/tests/app.rs:2230 — "help_has(&app, "world-connect"),"; crates/mu-tui/tests/update.rs:1242 — "["main", "editor", "scratch"]"; crates/mu-tui/tests/app.rs:6325 — "assert_eq!(app.input(), "/block-hide scratch");"; crates/mu-tui/tests/keymap.rs:227 — "assert_eq!((bad, names.len()), (Vec::<&str>::new(), ENTRIES.len()));" |  | 3 |
| The blocks of the screen | MET | crates/mu-config/src/layout/mod.rs:161 — "if held >= row.max {"; crates/mu-config/src/layout/mod.rs:185 — "if held < row.min {"; crates/mu-cli/tests/client.rs:1934 — "("beta/bryn", "hi")"; crates/mu-cli/tests/layout.rs:355 — "bad_layout(&["editor"], &[FILE, "notices"]).await;"; crates/mu-cli/tests/layout.rs:336 — "bad_layout(&lines, &[FILE, "output"]).await;" |  | 3 |
| An output shows the lines of its name | MET | crates/mu-config/src/layout/table.rs:149 — "None => default_streams(id).contains(&name.as_str()),"; crates/mu-config/src/layout/table.rs:199 — "vec![MAIN, NOTICES]"; crates/mu-cli/tests/client.rs:3307 — "(true, 0, 1),"; crates/mu-cli/tests/client.rs:3330 — "assert_eq!(shown, ["[channels]"], "{}", client.contents());"; crates/mu-tui/tests/app.rs:3072 — "assert!(!main.iter().any(\|row\| row.starts_with("> ")), "{main:?}");"; crates/mu-config/tests/stream.rs:164 — "["comms", "main"].map(\|text\| table.takes(&id_of("comms"), &name(text)))," |  | 3 |
| At most one output is the main output | MET | crates/mu-config/src/layout/tree.rs:246 — "if tree.blocks().any(\|each\| each.id == step.id) {"; crates/mu-config/src/layout/table.rs:328 — ""outputs.main.worlds: the output `main` shows the current world","; crates/mu-cli/tests/layout.rs:385 — "&["line 3", "main"],"; crates/mu-cli/tests/layout.rs:366 — "for line in ["1. output as side", "2. editor below side"] {"; crates/mu-cli/tests/layout.rs:374 — "bad_file(&with_tail(NO_MAIN, tail), &[FILE, "notices"]).await;"; crates/mu-cli/tests/client.rs:5798 — "!shows_greeting(&rows) && warning_rows(&rows) == 0," |  | 3 |
| A layout can hold several editors | MET | crates/mu-tui/src/view.rs:1215 — "let state = model.editor_of(world.as_deref(), &id);"; crates/mu-config/src/layout/block.rs:76 — "max: 4,"; crates/mu-tui/tests/app.rs:3645 — "[("alpha/aria", "two")]"; crates/mu-tui/tests/app.rs:3659 — "assert_eq!(app.input(), "two");"; crates/mu-tui/tests/app.rs:3739 — "assert_eq!(text_of(&app, "alpha/aria", "scratch"), "one");"; crates/mu-cli/tests/layout.rs:341 — "bad_layout(&["editor", "editor above editor"], &["line 2", "editor"]).await;" |  | 3 |
| Each block has a stable name | MET | crates/mu-config/src/layout/step.rs:57 — "if id.len() > ID_MAX {"; crates/mu-config/src/layout/step.rs:61 — "return Err("a name is not a word of the sentences");"; crates/mu-config/src/layout/tree.rs:250 — ""an earlier line places a block with this name, so give this block its own name with `as`","; crates/mu-cli/tests/layout.rs:274 — "&["line 3", "main", "give this block its own name"],"; crates/mu-cli/tests/layout.rs:310 — "bad_layout(&lines(65), &["line 3", "64"]).await;"; crates/mu-cli/tests/client.rs:2048 — "assert_eq!(column_of(&client, 1, "[alpha/aria]"), Some(42));" |  | 3 |
| A bad sentence makes its layout bad | MET | crates/mu-config/src/layout/mod.rs:416 — "format!("a layout has at most {LINES_MAX} lines"),"; crates/mu-config/src/layout/tree.rs:229 — ""no earlier line places this anchor""; crates/mu-config/src/layout/tree.rs:297 — "if tree.levels() > LEVELS_MAX {"; crates/mu-cli/tests/layout.rs:218 — "&[FILE, "line 2", "spawns"],"; crates/mu-cli/tests/layout.rs:227 — "&["line 3", "main", "`as`"],"; crates/mu-cli/tests/layout.rs:249 — "bad_layout(&vec!["editor"; 33], &[FILE, "32"]).await;"; crates/mu-config/tests/layout.rs:615 — "assert!(text.contains("line 10") && text.contains('8'), "{text}");" |  | 3 |
| A plan that mu writes again gives the same screen | MET | crates/mu-config/src/layout/mod.rs:354 — "self.with_steps(write::plan(&self.tree))"; crates/mu-config/src/layout/mod.rs:359 — "Self::from_parts(steps, self.quiet.clone(), self.outputs.clone())"; crates/mu-config/tests/layout.rs:230 — "prop_assert_eq!(written.quiet(), layout.quiet());"; crates/mu-config/tests/layout.rs:234 — "prop_assert_eq!(Layout::from_file(&file), Ok(written), "{}", text);" |  | 3 |
| The client draws dividers and title rows | MET | crates/mu-config/src/layout/solve.rs:332 — "let title = is_text(node) && (blocks.len() > 1 \|\| self.titles \|\| grouped);"; crates/mu-tui/src/view.rs:1120 — "let names = Paragraph::new(pane_tab_row(model, pane)).style(model.part(Part::PaneTabRow));"; crates/mu-tui/tests/app.rs:3428 — "assert_eq!(block_rows(&mut app, "main")[0], "[main]");"; crates/mu-tui/tests/app.rs:3421 — "assert_eq!(block_rows(&mut app, "main"), ["Welcome, aria."]);"; crates/mu-cli/tests/client.rs:2019 — "row.trim() == "[main] notices""; crates/mu-cli/tests/client.rs:2209 — "rows[2..20].iter().all(\|row\| char_at(row, 56) == Some('│'))," |  | 3 |
| The tab label | MET | crates/mu-config/src/label.rs:83 — "if !(1..=LABEL_MAX).contains(&count) {"; crates/mu-tui/src/view.rs:1298 — "\|id\| clean(&model.seen.configuration.label.render(&id, place)),"; crates/mu-cli/tests/client.rs:2252 — ".wait_top("the labels", \|top\| top.starts_with("[1:aria] 2:bryn"))"; crates/mu-tui/tests/app.rs:3779 — "assert_eq!(top(&mut app), "[aria] bryn*");"; crates/mu-config/tests/layer.rs:67 — "assert_eq!(Label::default().render(&aria(), 1), "alpha/aria");" |  | 3 |
| The fields of a tab label | MET | crates/mu-config/src/label.rs:138 — "Piece::Field(LabelField::World) => text.push_str(world),"; crates/mu-config/src/label.rs:94 — "if let Some(after) = tail.strip_prefix("{{") {"; crates/mu-cli/tests/client.rs:2261 — ".wait_top("the label", \|top\| top.trim() == "[aria@alpha]")"; crates/mu-cli/tests/client.rs:2270 — ".wait_top("the label", \|top\| top.trim() == "[{aria}]")" |  | 3 |
| The client draws the layout of the current world | MET | crates/mu-config/src/world_id.rs:392 — "if entries.contains_key(world.as_str()) {"; crates/mu-model/src/state/layout_set.rs:130 — "entry.map_or((&self.name, &self.layout), \|(name, layout)\| (name, layout))"; crates/mu-cli/tests/client.rs:2349 — "wait_row(&client, 24, "the editor", \|row\| row.trim() == "x").await;"; crates/mu-cli/tests/client.rs:2388 — ".wait_top("the tabs", \|top\| top.starts_with("[alpha/aria]"))" |  | 3 |
| An output can show the streams of a set of worlds | MET | crates/mu-config/src/layout/table.rs:139 — "(Some(worlds), Some(world)) => worlds.matches(world),"; crates/mu-config/src/layout/table.rs:328 — "outputs.main.worlds: the output `main` shows the current world"; crates/mu-cli/tests/client.rs:3811 — ""alpha/aria: You say, \\"[Public] one\\"","; crates/mu-tui/tests/update.rs:1938 — ".strip_prefix("alpha/aria: ")" |  | 3 |
| A line in an output of a set of worlds names its owner | MET | crates/mu-model/src/state/lines.rs:412 — ".then(\|\| owner.world().unwrap_or(crate::edge::CLIENT_OWNER));"; crates/mu-tui/src/window.rs:202 — "let prefix = format!("{}: ", clean(owner));"; crates/mu-cli/tests/client.rs:3845 — ".any(\|row\| row.trim() == "alpha/aria: You say, \\"[Public] one\\"")"; crates/mu-cli/tests/client.rs:3875 — ".strip_prefix("client: ")" |  | 3 |
| A world sends a line by its own layout | MET | crates/mu-model/src/state.rs:950 — "let layout = layouts.of(world);"; crates/mu-model/src/key.rs:94 — "PaneKey::new(Owner::of_output(table.worlds.as_ref(), world), id.clone())"; crates/mu-cli/tests/client.rs:3783 — "!packed(&sides(&client.rows()).1).contains("beta/bryn:"),"; crates/mu-cli/tests/client.rs:3919 — "!packed(&sides(&client.rows()).1).contains("beta/bryn:")," |  | 3 |
| Block names and stream names are lower case | MET | crates/mu-config/src/layout/step.rs:49 — "let id = id.to_ascii_lowercase();"; crates/mu-config/src/stream.rs:232 — "let glob = text.to_ascii_lowercase();"; crates/mu-config/src/world_id.rs:221 — "let glob = text.to_ascii_lowercase();"; crates/mu-cli/tests/layout.rs:644 — ""3. output as comms right of main","; crates/mu-cli/tests/layout.rs:655 — "bad_file(&with_tail(TWO_LINES, tail), &[FILE, "comms"]).await;" |  | 3 |
| A place changes no table | MET | crates/mu-config/src/layout/mod.rs:359 — "Self::from_parts(steps, self.quiet.clone(), self.outputs.clone())"; crates/mu-tui/tests/arrange.rs:808 — "assert_eq!(app.layout().outputs(), &table);"; crates/mu-tui/tests/update.rs:5128 — "assert_eq!(model.layout().outputs(), &table);"; crates/mu-cli/tests/layout.rs:512 — "shows(&with_tail(TWO_LINES, tail), &["[outputs.gone]"]).await;" |  | 3 |
| An output shows the streams of its table | MET | crates/mu-config/src/layout/table.rs:148 — "Some(show) => show.matches(name),"; crates/mu-config/src/layout/table.rs:149 — "None => default_streams(id).contains(&name.as_str()),"; crates/mu-cli/tests/client.rs:3514 — "(true, true, false, false)," |  | 3 |
| The guide of the layouts describes the tables | PARTIAL | docs/src/content/docs/guides/layouts.md:146 — "A layout file says what an output shows in a table `[outputs.<block>]`, where `<block>` is the name of the output."; docs/src/content/docs/guides/layouts.md:68 — "quiet = ["sent"]"; docs/src/content/docs/guides/layouts.md:379 — "show = ["sent"]" | The guide holds all that the requirement states: `[outputs.<block>]`, `quiet`, the four lines of `default` and a table that shows `sent`. But the scenario "The tables in the guide" has no test and no post-merge row. The project forbids a test that reads a page, so no code fix raises this grade. The operator can accept the gap, or a change can remove the requirement from the specs. | 3 |
| The tables of a layout are checked | PARTIAL | crates/mu-config/src/layout/table.rs:81 — "#[serde(deny_unknown_fields)]"; crates/mu-config/src/layout/table.rs:94 — "pub group: Option<String>,"; crates/mu-config/src/layout/table.rs:295 — "format!("outputs.{id}: this block is no `output`"),"; crates/mu-cli/tests/layout.rs:500 — "bad_file(&with_tail(TWO_LINES, tail), &[FILE, "shows"]).await;"; crates/mu-config/tests/layout.rs:1810 — "assert!(text.contains("32"), "{text}");" | The sentence is: "A layout SHALL be bad [...] if a table holds a field other than `show`, `omit` and `worlds`". The input `[outputs.side]` with `group = "player"` holds another field, and mu takes the layout. Each scenario holds and has a test. The code is right by the requirements about `group`, so the sentence of the spec is what is wrong. See ver-1. | 3 |
| A bad list of worlds is refused | MET | crates/mu-config/src/world_id.rs:221 — "let glob = text.to_ascii_lowercase();"; crates/mu-config/src/world_id.rs:235 — "a world pattern with no * and no ? is a world name of the form <game>/<character>"; crates/mu-config/src/world_id.rs:279 — "if texts.len() > PATTERNS_MAX {"; crates/mu-config/src/layout/table.rs:263 — "LayoutError::whole(word, format!("outputs.{id}.worlds: {reason}"))"; crates/mu-cli/tests/layout.rs:582 — "bad_file(&with_tail(SIDE, tail), &["outputs.side.worlds"]).await;"; crates/mu-cli/tests/layout.rs:598 — "shows(&with_tail(SIDE, tail), &["worlds = [\\"alpha/*\\"]"]).await;"; crates/mu-config/tests/layout.rs:1985 — "text.contains("outputs.side.worlds") && text.contains("32"),"; crates/mu-config/tests/layout.rs:1994 — "text.contains("outputs.side.worlds") && text.contains("129")," |  | 3 |
| A pane with a group shows its tabs in the title row | MET | crates/mu-config/src/layout/solve.rs:332 — "let title = is_text(node) && (blocks.len() > 1 \|\| self.titles \|\| grouped);"; crates/mu-tui/src/geometry.rs:175 — "pub(crate) const TAB_DIVIDER: &str = " \| ";"; crates/mu-tui/src/view.rs:1100 — "for (at, tab) in tab_cells(model, pane).into_iter().enumerate() {"; crates/mu-tui/tests/update.rs:5661 — "assert_eq!(title_row(&mut model, "main"), "[main] \| [all]");"; crates/mu-tui/tests/update.rs:5766 — ""[main] notices \| all [chan-public]"" |  | 3 |
| A tab of an output with worlds belongs to one world | MET | crates/mu-model/src/state.rs:745 — ".map_or(world, \|(_, character)\| character)"; crates/mu-model/src/state.rs:750 — "let tab_world = shared.then(\|\| world.to_owned());"; crates/mu-model/tests/seen.rs:952 — "assert_eq!(tab_names(&rig, "comms"), ["[all]", "aria:Bob", "bryn:Bob"]);"; crates/mu-model/tests/seen.rs:924 — "assert_eq!(tab_names(&rig, "comms"), ["[all]"]);"; crates/mu-cli/tests/client.rs:6137 — "title.starts_with("[pages] \| [all] ")" |  | 3 |
| A renamed block joins a shared pane | MET | crates/mu-model/src/state/renames.rs:255 — "let swaps = layout.is_none_or(\|layout\| !self.joins(owner, layout, old, new));"; crates/mu-model/src/state/renames.rs:273 — "if let Some(swapped) = self.layouts.swapped_back(owner, layout, old, new) {"; crates/mu-model/src/server.rs:536 — "let ahead = self.layouts.drop_ahead();"; crates/mu-model/tests/rename.rs:614 — "assert_eq!(texts(&rig, rig.pane("channels")), ["[Public] Ann: yo"]);"; crates/mu-model/tests/rename.rs:630 — "assert_eq!(texts(&rig, rig.pane("channels")), ["[Public] Ann: yo"]);"; crates/mu-model/tests/rename.rs:642 — "assert_eq!(texts(&rig, rig.pane("main-2")), ["[Public] Ann: yo"]);" |  | 3 |
| A snapshot names the pane of a world | MET | crates/mu-model/src/key.rs:119 — "if outputs.clone().any(\|id\| *id == main) {"; crates/mu-model/src/state.rs:296 — "self.make_world_pane();"; crates/mu-model/src/state.rs:390 — "world_block: self.world_block(focused),"; crates/mu-model/tests/snapshot.rs:125 — "pane.expect("the pane of the world is in the list").key"; crates/mu-model/tests/snapshot.rs:147 — "assert_eq!(world_pane(&rig), PaneKey::main(Some(ARIA)));"; crates/mu-model/tests/snapshot.rs:153 — "assert_eq!(world_pane(&rig), key(Some(ARIA), "side"));"; crates/mu-model/tests/snapshot.rs:165 — "assert_eq!(world_pane(&rig), key(None, "side"));"; crates/mu-model/tests/snapshot.rs:179 — "assert_eq!(world_pane(&rig), key(Some(ARIA), "notices"));"; crates/mu-model/tests/snapshot.rs:193 — "assert_eq!(world_pane(&rig), key(Some(BRYN), "side"));"; crates/mu-model/tests/snapshot.rs:206 — "assert_eq!(world_pane(&rig), key(Some(ARIA), "chat"));" |  | 3 |
| A change of the layout needs the shown layout | MET | crates/mu-model/src/commands.rs:494 — "let layout = focused == seen.focus.as_deref() && self.layouts.has_id(focused, seen.layout);"; crates/mu-model/src/commands.rs:503 — ""the layout on the screen changed first, so this command changed nothing","; crates/mu-model/src/commands.rs:332 — "\| Command::LayoutNext => Self::LayoutOrWarning,"; crates/mu-model/tests/seen.rs:433 — "(effects, after, rig.alert()) == (vec![], before, Some(warning(STOPPED)))"; crates/mu-model/tests/seen.rs:444 — "assert!(stops(&rig, &seen, command.clone()), "{command:?}");"; crates/mu-model/tests/seen.rs:457 — "assert!(stops(&rig, &seen, command.clone()), "{command:?}");"; crates/mu-model/tests/seen.rs:479 — "assert_eq!(rig.send_seen(&seen, "/plan-delete 3"), Sent::Refused);"; crates/mu-model/tests/seen.rs:503 — "assert_eq!(rig.take().0, [use_of("mine", Choice::Default)]);"; crates/mu-model/tests/seen.rs:529 — "assert!(holds_side(&rig));"; crates/mu-model/tests/seen.rs:548 — "assert!(!holds_side(&rig));"; crates/mu-model/tests/seen.rs:584 — "assert_eq!(rig.notices(ARIA, Level::Info)[before..], *answer);" |  | 3 |
| The completion menu sits on the editor | MET | crates/mu-tui/src/modal.rs:464 — "let width = wanted.0.min(screen.width);"; crates/mu-tui/src/modal.rs:465 — "let x = anchor.x.min(screen.right() - width).max(screen.x);"; crates/mu-tui/src/modal.rs:469 — "return Some(Rect::new(x, above - height, width, height));"; crates/mu-tui/src/geometry.rs:263 — ".filter(\|&row\| rule_at(row))"; crates/mu-tui/src/view.rs:406 — "Line::styled(format!("{}-{last}/{count}", offset + 1), border).right_aligned(),"; crates/mu-tui/tests/app.rs:6864 — "(0, editor.y - 1, "─", "/disc".to_owned())"; crates/mu-tui/tests/app.rs:6880 — "(0, editor.y - 1, "/la", true),"; crates/mu-tui/tests/app.rs:6893 — "assert_eq!((area.x, area.right()), (0, 40));" |  | 3 |
| The statusline shows two lists of segments | MET | crates/mu-tui/src/statusline.rs:12 — "const BETWEEN: &str = " \| ";"; crates/mu-tui/src/statusline.rs:55 — ".filter_map(\|segment\| value(model, *segment).map(\|value\| (*segment, value)))"; crates/mu-tui/src/statusline.rs:115 — "let (left_cut, left_width) = profile.cut(&left, (width - right_width).saturating_sub(1), false);"; crates/mu-cli/tests/client.rs:2284 — "row.starts_with("alpha/aria \| connected")"; crates/mu-tui/tests/app.rs:3833 — "assert_eq!(row, format!("alpha/{} connected", "x".repeat(24)));" |  | 3 |
| The segments of the statusline | MET | crates/mu-config/src/label.rs:182 — "pub const LEFT_DEFAULT: [Self; 3] = [Self::World, Self::State, Self::Notice];"; crates/mu-config/src/label.rs:184 — "pub const RIGHT_DEFAULT: [Self; 1] = [Self::Idle];"; crates/mu-tui/src/statusline.rs:40 — "Segment::World => Some(clean(&world.id)),"; crates/mu-tui/src/statusline.rs:44 — "Segment::Typed => Some(model.input().chars().count().to_string()),"; crates/mu-model/src/state/session.rs:206 — "self.connected_ms = None;"; crates/mu-model/src/state/session.rs:210 — "if event.source.as_known() == Some(Source::SOURCE_PLAYER) {"; crates/mu-tui/tests/app.rs:3819 — "assert_eq!(bottom_row(&mut app), "5");"; crates/mu-cli/tests/client.rs:2298 — "row.starts_with("alpha/aria \| disconnected")"; crates/mu-cli/tests/client.rs:2312 — "row.split_whitespace().last().is_some_and(is_a_young_time)"; crates/mu-cli/tests/client.rs:2325 — "is_a_young_time(row.trim())"; crates/mu-tui/tests/app.rs:3848 — "assert_eq!(bottom_row(&mut app), "alpha/aria");" |  | 3 |
| Completion offers names and then values | MET | crates/mu-model/src/matches.rs:61 — "WordKind::Name => entries.iter().map(\|(name, _)\| (*name).to_owned()).collect(),"; crates/mu-model/src/matches.rs:72 — "rank_words(word.text, &refs)"; crates/mu-model/src/commands.rs:471 — "steps.iter().map(\|step\| step.id.to_string()).collect()"; crates/mu-tui/tests/app.rs:6325 — "assert_eq!(app.input(), "/block-hide scratch");"; crates/mu-tui/tests/app.rs:6557 — "assert_eq!(editor_row(&mut app), "/world-switch beta/bryn");"; crates/mu-tui/tests/app.rs:6628 — ""/world-switch beta/bryn".to_owned()"; crates/mu-tui/tests/app.rs:6792 — "(Some("search-open"), true),"; crates/mu-tui/tests/app.rs:6840 — "assert_eq!((menu_rows(&app), shown), (Some(Vec::new()), true));"; crates/mu-tui/tests/app.rs:6850 — "assert_eq!((menu_rows(&app), shown), (Some(Vec::new()), true));"; crates/mu-tui/tests/app.rs:7287 — "assert_eq!(app.input(), "/world-switch ");" |  | 3 |
| The layout files | MET | crates/mu-server/src/store.rs:392 — "if let Err(error) = LayoutName::new(name) {"; crates/mu-config/src/names.rs:239 — "return Err(bad("the name of a built-in layout".to_owned()));"; crates/mu-config/src/layout/builtin.rs:12 — "#[serde(deny_unknown_fields)]"; crates/mu-cli/tests/config_store.rs:1467 — "has_line(&output, "layout = \\"mine\\" # clients/global.toml") && stderr(&output).is_empty(),"; crates/mu-cli/tests/config_store.rs:1477 — "one_notice(dir.path(), &["clients/layouts/mine.toml", "editor"]).await;"; crates/mu-cli/tests/config_store.rs:1483 — "one_notice(dir.path(), &["clients/layouts/default.toml", "built-in"]).await;"; crates/mu-cli/tests/config_store.rs:1492 — "one_notice(dir.path(), &["clients/layouts/mine.toml", "colour"]).await;" |  | 3 |
| SaveLayout with a key sets the entry of a world | MET | crates/mu-server/src/store.rs:2095 — "if device.is_none() && choice != Choice::Default {"; crates/mu-server/src/store.rs:1930 — "Choice::Entry(key) => write::edit_field(&text, &[WORLD_LAYOUTS_TABLE, key.as_str()], &edit),"; crates/mu-cli/tests/layout.rs:1622 — "assert_eq!(device["world-layouts"]["alpha/aria"].as_str(), Some("mine"));"; crates/mu-cli/tests/layout.rs:1643 — "assert!(error.contains("device"), "{error}");" |  | 3 |
| The world layouts table names a layout for a world | MET | crates/mu-server/src/store.rs:776 — "if let Some((plan, version)) = self.layout_named(&entry) {"; crates/mu-server/src/store.rs:856 — ".chain(layout_files.iter().map(String::as_str))"; crates/mu-cli/tests/config_store.rs:1728 — ""world-layouts.\\"alpha/aria\\" = \\"default\\" # clients/devices/laptop.toml","; crates/mu-cli/tests/config_store.rs:1750 — ") && !stdout(&output).contains("world-layouts.alpha = \\"bare\\""),"; crates/mu-cli/tests/config_store.rs:1765 — "assert!(stderr(&output).is_empty(), "{}", stderr(&output));"; crates/mu-cli/tests/config_store.rs:1785 — "assert_ne!(first_line(&before), first_line(&after));" |  | 3 |
| A bad world layouts entry | MET | crates/mu-config/src/layer.rs:494 — "key.parse::<WorldKey>().map_err(\|error\| {"; crates/mu-server/src/store.rs:790 — ""{path}: no good layout is named {entry}, so the entry does not apply""; crates/mu-cli/tests/config_store.rs:1797 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "a/b/c"]);"; crates/mu-cli/tests/config_store.rs:1804 — "one_line_with(&output, &["clients/global.toml", "alpha", "gone"]);" |  | 3 |
| EditLayout of a built-in layout can name a world | MET | crates/mu-server/src/store.rs:2224 — "let choice = layout_for(world.as_ref(), &entries);"; crates/mu-config/src/world_id.rs:443 — "Choice::Entry(key) => format!("{}.{}", device, key.as_str().replace('/', ".")),"; crates/mu-cli/tests/layout.rs:1106 — "assert_eq!(place_of(dir.path(), "laptop.alpha.aria").len(), 4);"; crates/mu-cli/tests/layout.rs:1109 — ""world-layouts.\\"alpha/aria\\" = \\"laptop.alpha.aria\\" # clients/devices/laptop.toml"," |  | 3 |
| UseLayout can set the layout of one world | MET | crates/mu-server/src/store.rs:2155 — "choice_edit(root, part, &device, &choice, name.as_deref())?.write(root)"; crates/mu-server/src/store.rs:1938 — ""{path} holds no entry {:?} of [{WORLD_LAYOUTS_TABLE}]","; crates/mu-cli/src/layout_verb.rs:316 — "Some(key) => choose(bootstrap, "", Some(key)),"; crates/mu-cli/tests/layout.rs:958 — ""\\"alpha/aria\\" = \\"bare\\"","; crates/mu-cli/tests/layout.rs:976 — ""world-layouts.alpha = \\"bare\\" # clients/devices/laptop.toml","; crates/mu-cli/tests/layout.rs:1000 — "text.lines().any(\|line\| line == "alpha = \\"default\\"") && !text.contains("alpha/aria"),"; crates/mu-cli/tests/layout.rs:1015 — "output.status.code() == Some(1) && stderr(&output).contains("a/b/c"),"; crates/mu-cli/tests/layout.rs:1685 — "assert!(stderr(&output).contains("alpha/ari"), "{}", stderr(&output));"; crates/mu-server/tests/store.rs:1059 — "assert_eq!(after, text);" |  | 3 |
| A reload prints each change of a world | MET | crates/mu-cli/src/config_verb.rs:143 — "format!("changed, {applied}{fields} {verb} at the next connect")"; crates/mu-server/src/store.rs:1201 — "(changes != Changes::default()).then(\|\| Self::Change(new.clone(), changes))"; crates/mu-cli/tests/world_reload.rs:369 — ""alpha/amy: added".to_owned(),"; crates/mu-cli/tests/world_reload.rs:423 — "["alpha/aria: changed, host and port apply at the next connect"]"; crates/mu-cli/tests/world_reload.rs:453 — ""alpha/aria: changed, host, port, tls and login apply at the next connect""; crates/mu-cli/tests/world_reload.rs:510 — ""alpha/aria: removed, stays until it disconnects","; crates/mu-cli/tests/world_reload.rs:853 — "assert_eq!(reload_lines(server.socket()).await, [SCRIPTS_APPLIED]);" |  | 3 |
| The server passes the renames of a save | MET | crates/mu-server/src/store.rs:2081 — "if from.renames.len() > RENAMES_MAX {"; crates/mu-server/src/store.rs:134 — "if kept.len() > STEPS_MAX {"; crates/mu-server/src/service.rs:1584 — ".map(rename_of)"; crates/mu-cli/tests/config_store.rs:2314 — "assert_eq!(step.renames, vec![rename("main-2", "channels")]);"; crates/mu-cli/tests/config_store.rs:2340 — "assert!(error.contains("with"), "{error}");"; crates/mu-cli/tests/config_store.rs:2371 — "assert_eq!(steps_of_mine(&server).await, Vec::new());"; crates/mu-cli/tests/config_store.rs:2408 — ".expect_err("65 renames");"; crates/mu-cli/tests/config_store.rs:2438 — "assert_eq!(steps.len(), 32);" |  | 3 |
| mu layout block-rename renames a block | MET | crates/mu-cli/src/layout_verb.rs:332 — "} => change(layout, edit, rename_change(id, name)),"; crates/mu-cli/src/layout_verb.rs:515 — "crate::warn(VERB, &leftover_notice(&id, leftover));"; crates/mu-server/src/store.rs:2254 — "keep_step(&steps, target.name().as_str(), step);"; crates/mu-cli/tests/layout.rs:2140 — ""output as comms right of main""; crates/mu-cli/tests/layout.rs:2171 — "assert_eq!(place_of(dir.path(), "mine"), SIDE);"; crates/mu-cli/tests/layout.rs:2188 — "assert!(stderr(&output).contains("channels"), "{}", stderr(&output));" |  | 3 |
| DescribeLayout gives the panes of a layout | MET | crates/mu-server/src/service.rs:1423 — "let blocks = describe(&layout, width, height)"; crates/mu-config/src/layout/solve.rs:664 — "name: step.kind.name(),"; crates/mu-cli/tests/layout.rs:1460 — "assert_eq!(ids, ["main", "tabs", "editor", "statusline", "notices"]);"; crates/mu-cli/tests/layout.rs:1467 — "assert_eq!(of("notices")["width"], 24);"; crates/mu-cli/tests/layout.rs:1492 — "assert!(main.contains("without") && main.contains("pages"), "{main}");"; crates/mu-cli/tests/layout.rs:1501 — "output.status.code() == Some(1) && stderr(&output).contains("gone")," |  | 3 |
| A renamed world keeps its positions | MET | crates/mu-server/src/service.rs:1753 — "presence.rename(&moved.0, &moved.1);"; crates/mu-server/src/store/rename.rs:197 — "renamed();"; crates/mu-server/src/presence.rs:614 — "positions.insert(new.clone(), moved);"; crates/mu-server/src/presence.rs:623 — "client.current_world = Some(new.clone());"; crates/mu-server/src/presence.rs:629 — "record.current_world = Some(new.clone());"; crates/mu-server/tests/presence.rs:707 — "assert_eq!(state.positions(), ["alpha/aria main 10"]);"; crates/mu-server/tests/presence.rs:714 — "assert_eq!(message.positions, [position(ANN, "main", 10)]);"; crates/mu-server/tests/presence.rs:733 — "assert_eq!(worlds, [("attic", Some(ANN)), ("desk", Some(ANN))]);"; crates/mu-server/src/presence/tests.rs:288 — "assert_eq!(rig.position(&owner, ARIA, "main"), None);" |  | 3 |
| The argument step asks for the argument | MET | crates/mu-tui/src/entry_view.rs:202 — "(Some(step), _) => step.entry.entry().name,"; crates/mu-tui/src/entry_view.rs:211 — "self.step.as_ref().map_or(&self.filter, \|step\| &step.input)"; crates/mu-tui/src/entry_view.rs:287 — "self.page.take().is_some() \|\| self.step.take().is_some()"; crates/mu-tui/src/entry_view.rs:550 — "let ranked = rank_words(&self.input, &values);"; crates/mu-tui/src/registry.rs:754 — "ArgKind::World => model.world_ids().into_iter().map(str::to_owned).collect(),"; crates/mu-tui/src/registry.rs:760 — ".map(\|step\| step.id.to_string())"; crates/mu-tui/src/update.rs:1247 — "open.view_mut().is_some_and(EntryView::leave)"; crates/mu-tui/tests/update.rs:3654 — "vec!["alpha/aria".to_owned(), "beta/bryn".to_owned()]"; crates/mu-tui/tests/update.rs:3668 — "&& filter_row(&mut model) == "> conn""; crates/mu-tui/tests/update.rs:1242 — "["main", "editor", "scratch"]"; crates/mu-tui/tests/update.rs:3709 — "values.is_empty() && model.modal().is_none() && saved," |  | 3 |
| One sequence for all worlds | MET | crates/mu-core/src/journal/file.rs:1333 — "seq: inner.last.next(),"; crates/mu-core/src/journal.rs:667 — "seq: inner.last().next(),"; crates/mu-cli/tests/journal.rs:83 — "assert_eq!(seqs, want);"; crates/mu-cli/tests/journal.rs:88 — ".all(\|event\| event.world == "alpha/aria" \|\| event.world == "beta/bryn")"; crates/mu-core/src/journal/contract.rs:153 — "assert_eq!(numbers, (1..=10).collect::<Vec<_>>());" |  | 3 |
| Each event of the file is chained by a hash | MET | crates/mu-core/src/journal/file.rs:274 — "hasher.update(key.to_bytes());"; crates/mu-core/src/journal/file.rs:292 — "hasher.update(previous);"; crates/mu-core/src/journal/file.rs:40 — "pub const GENESIS_TAG: &[u8] = b"mu-journal-v2";"; docs/src/content/docs/decisions/journal-storage.md:159 — "hash(n) = SHA3-512(hash(n - 1) \|\| encode(event n))"; crates/mu-cli/tests/journal.rs:927 — "assert_eq!(stored, computed, "event {count}");" |  | 3 |
| Each world of the file has a world key | MET | crates/mu-core/src/journal/file.rs:1349 — "let key = known.unwrap_or_else(Ulid::generate);"; crates/mu-core/src/journal/migrate.rs:54 — "name TEXT NOT NULL UNIQUE"; crates/mu-cli/tests/journal.rs:979 — "assert_eq!((keys[0].0.len(), keys[1].0.len()), (16, 16));"; crates/mu-cli/tests/journal.rs:984 — "&key_of_event(&path, i64::try_from(event.seq).unwrap()),"; crates/mu-cli/tests/journal.rs:1006 — "key_of_event(&path, i64::try_from(again.seq).unwrap())," |  | 3 |
| The journal gives the history of a world a new name | MET | crates/mu-core/src/journal/file.rs:1447 — ""UPDATE worlds SET name = ?1 WHERE key = ?2","; crates/mu-core/src/journal/file.rs:1437 — "if inner.worlds.contains_key(new) {"; crates/mu-core/src/journal.rs:726 — "if inner.events.iter().any(\|event\| event.world == *new) {"; crates/mu-core/src/journal/contract.rs:263 — "assert_eq!(texts(&renamed), [("gamma/gil".to_owned(), "a1")]);"; crates/mu-core/src/journal/file.rs:1975 — "crate::journal_contract!(make);"; crates/mu-core/src/journal.rs:816 — "crate::journal_contract!(make);"; crates/mu-core/src/journal/file.rs:2235 — "assert_eq!(journal.head().unwrap().last_hash, hash);"; crates/mu-cli/tests/world_rename.rs:948 — "assert_eq!(after[..before.len()], before[..]);" |  | 3 |
| mu says name for a name that a person chose | MET | crates/mu-config/src/world_id.rs:34 — "is not a world name of the form <game>/<character>: each part {PART_RULE}"; crates/mu-cli/src/world.rs:407 — "{id}: no configured world has this name"; crates/mu-config/src/layout/step.rs:52 — "a name starts with a letter from a to z"; crates/mu-config/src/layout/tree.rs:250 — "so give this block its own name with `as`"; crates/mu-core/src/world/resolve.rs:445 — "no built-in type has an entry of this kind with the name {id}"; crates/mu-server/src/store/rename.rs:309 — "the journal holds the history of an earlier world with this name, so"; crates/mu-cli/src/world.rs:107 — "/// The new name of the world, `<game>/<character>`"; crates/mu-cli/src/layout_verb.rs:71 — "#[arg(value_name = "BLOCK")]"; crates/mu-model/src/key.rs:229 — "Self::Block => "block name","; crates/mu-model/src/layouts.rs:274 — "/block-rename needs the name of a block and a new name"; crates/mu-cli/tests/world_rename.rs:247 — "is not a world name of the form <game>/<character>"; crates/mu-cli/tests/world_config.rs:1828 — "alpha/zed: no configured world has this name"; crates/mu-cli/tests/layout.rs:283 — "&["line 3", "a name starts with a letter from a to z"],"; crates/mu-cli/tests/layout.rs:274 — "&["line 3", "main", "give this block its own name"],"; crates/mu-cli/tests/world_config.rs:1840 — "no built-in type has an entry of this kind with the name mux-whisper"; crates/mu-cli/tests/world_rename.rs:904 — "the journal holds the history of an earlier world with this name, so no world can"; crates/mu-cli/tests/world_rename.rs:255 — "assert!(stdout(&output).contains("The new name of the world"));"; crates/mu-cli/tests/cli.rs:82 — "assert!(!says_id, "{path:?}: {help}");"; crates/mu-tui/tests/keymap.rs:214 — "assert_eq!(bad, Vec::<&str>::new());"; crates/mu-model/tests/commands.rs:322 — "/block-rename needs the name of a block and a new name" |  | 3 |
| An event line holds each field of the event | MET | crates/mu-cli/src/backup_format.rs:60 — "#[serde(serialize_with = "decimal", deserialize_with = "from_decimal")]"; crates/mu-server/src/backup.rs:46 — ".and_then(\|key\| worlds.get(&key))"; crates/mu-cli/src/backup_format.rs:307 — "assert_eq!(value["time_ns"], "1765000000123456789");"; crates/mu-server/src/backup.rs:366 — "assert_eq!(worlds, ["alpha/aria"; 4]);"; crates/mu-cli/tests/journal_backup.rs:960 — "(&serde_json::json!("beta/bryn"), &events[0]["world_key"])"; crates/mu-cli/tests/journal_backup.rs:306 — "assert_eq!(errors, Vec::<String>::new());" |  | 3 |
| A restore refuses a backup that does not check | MET | crates/mu-core/src/journal/file.rs:1777 — "if computed != stored.hash {"; crates/mu-core/src/journal/file.rs:1782 — "return Err(bad(format!("the world {} has two keys", event.world)));"; crates/mu-core/src/journal/file.rs:1786 — ""the key {key} names the worlds {other} and {}","; crates/mu-core/src/journal/file.rs:1808 — "return Err(RestoreError::EndsEarly(self.head.last_seq));"; crates/mu-cli/src/backup_format.rs:189 — ""the version is {other}, and this mu reads the versions {OLDEST_VERSION} and {VERSION}""; crates/mu-cli/tests/journal_backup.rs:668 — "fails_with(&output, "line 4");"; crates/mu-cli/tests/journal_backup.rs:687 — "fails_with(&output, "line 4");"; crates/mu-cli/tests/journal_backup.rs:696 — "fails_with(&output, "the backup ends before event 5");"; crates/mu-cli/tests/journal_backup.rs:197 — "assert_eq!(hello(server).await.last_seq, 0);" |  | 3 |
| A restore reads a backup of the version 1 | MET | crates/mu-server/src/backup.rs:81 — "0 \| 1 => Ok(Chain::V1),"; crates/mu-core/src/journal/migrate.rs:614 — "let old = link_v1(&self.old, event, origin);"; crates/mu-core/src/journal/migrate.rs:619 — "let key = known.unwrap_or_else(Ulid::generate);"; crates/mu-cli/tests/journal_backup.rs:571 — "assert_eq!(hello(&server).await.last_seq, 5);"; crates/mu-cli/tests/journal_backup.rs:595 — "assert_eq!(alpha[0], alpha[1]);"; crates/mu-cli/tests/journal_backup.rs:614 — "fails_with(&output, "line 4");" |  | 3 |
| The server moves an older journal file to the current format | MET | crates/mu-core/src/journal/file.rs:37 — "pub const FORMAT: i64 = 4;"; crates/mu-core/src/journal/file.rs:764 — "migrate::run(path, &lock)?;"; crates/mu-core/src/journal/migrate.rs:454 — "file::insert_event(&mut insert, &event, rekeyed.key, origin, &rekeyed.hash)?;"; crates/mu-core/src/journal/migrate.rs:496 — "if !holds(conn, gone)? {"; crates/mu-cli/tests/journal_migration.rs:245 — "assert_eq!(hello(&server).await.journal_id, id);"; crates/mu-cli/tests/journal_migration.rs:299 — "held_by(&server, &old).await;"; crates/mu-cli/tests/journal_migration.rs:312 — "held_by(&server, &old).await;"; crates/mu-cli/tests/journal_migration.rs:403 — "assert_eq!((sixth.seq, sixth.world.as_str()), (6, WORLD));"; crates/mu-cli/tests/journal_migration.rs:418 — "assert_eq!((hello.journal_id, hello.last_seq), (id, 0));" |  | 3 |
| A move that loses another event fails | MET | crates/mu-core/src/journal/migrate.rs:346 — "let dropped_prompts = file::compare(&before, &after, new)?;"; crates/mu-core/src/journal/file.rs:1274 — "} else if after.kept != before.kept {"; crates/mu-core/src/journal/file.rs:1279 — "} else if after.digest != before.digest {"; crates/mu-core/src/journal/migrate.rs:985 — "assert!(matches!(error, OpenError::Migrated { .. }), "{error}");"; crates/mu-core/src/journal/migrate.rs:987 — "error.to_string().contains(&path.display().to_string()),"; crates/mu-core/src/journal/migrate.rs:1017 — "assert_ne!(digest_after(sql), old.digest, "{sql}");"; crates/mu-core/src/journal/migrate.rs:1085 — "assert_eq!(fs::read(&path).unwrap(), before);" |  | 3 |
| The block commands hide and resize a block | PARTIAL | crates/mu-config/src/layout/change.rs:402 — "if held <= kind.row().min {"; crates/mu-config/src/layout/change.rs:477 — "steps[index].size = None;"; crates/mu-tui/tests/app.rs:4064 — "assert_eq!(run_command(&mut app, "/block-size main 60%"), []);" | Each of the five scenarios holds and has a test. The sentence "For the block of the first line, it SHALL change nothing, and SHALL show a notice that names the blocks beside it that take a size." also covers the size `fill`, which the sentence before it names. With `/block-size main fill` on the layout `default`, the layout does not change, but no notice shows. No test runs that input. The code is older than this change, which edits only words. | 3 |
| The plan commands show and edit the lines | MET | crates/mu-model/src/layouts.rs:313 — ".numbered()"; crates/mu-config/src/layout/change.rs:265 — "format!("line {} names this block as an anchor", listed(&users)),"; crates/mu-tui/tests/app.rs:4139 — "places.iter().all(Option::is_some) && places.is_sorted(),"; crates/mu-tui/tests/app.rs:4173 — "assert!(notice_with(&mut app, &["line 2", "main"]));" |  | 3 |
| A key or a click picks the block of a stack | MET | crates/mu-model/src/layouts.rs:304 — "let next = stack[(place + 1) % stack.len()].id.clone();"; crates/mu-tui/tests/app.rs:4354 — "assert_eq!(screen(&mut app)[0], "main [notices]");"; crates/mu-tui/tests/update.rs:5711 — ""[comms] \| all chan-public [chan-weather]""; crates/mu-tui/tests/update.rs:5766 — ""[main] notices \| all [chan-public]"" |  | 3 |
| The output-set command changes the table of an output | MET | crates/mu-config/src/layout/mod.rs:378 — "if !self.holds(BlockKind::Output, id) && !self.outputs.contains_key(id) {"; crates/mu-model/src/layouts.rs:351 — "Ok(change) => self.change_layout(Change::Output(id, change)),"; crates/mu-tui/tests/update.rs:5083 — "assert!(screen.contains(r#"show = ["chan-*", "pages"]"#), "{screen}");"; crates/mu-tui/tests/update.rs:5092 — "assert!(model.layout().outputs().is_empty());"; crates/mu-cli/tests/layout.rs:1361 — "assert_eq!(code, Some(1));" |  | 3 |
| The output-set command takes a list of worlds | MET | crates/mu-config/src/world_id.rs:370 — "WORLDS_ALL => Ok(Some(WorldPatterns::every())),"; crates/mu-tui/tests/update.rs:5156 — "screen.contains(r#"worlds = ["alpha/*", "beta/bryn"]"#),"; crates/mu-tui/tests/update.rs:5211 — "refused_on(COMMS_BESIDE, "/output-set comms worlds", "worlds");" |  | 3 |
| The output-set command sets the group | MET | crates/mu-config/src/layout/table.rs:69 — "GROUP_NONE => Ok(None),"; crates/mu-tui/tests/update.rs:5837 — "assert!(!model.layout().outputs().contains_key(&block("main")));"; crates/mu-tui/tests/update.rs:5848 — ".any(\|row\| support::is_warning(row) && row.contains("group"));" |  | 3 |
| The last row of arrange mode names the state and its keys | MET | crates/mu-tui/src/arrange_view.rs:474 — "return (format!("ARRANGE {}", scene.name), parts);"; crates/mu-tui/src/arrange_view.rs:477 — "Pick::Shown(id) => named(mark(id), id.as_str()),"; crates/mu-tui/tests/arrange.rs:1748 — "" C notices  h/j/k/l move · , name · . shows · </> size · - hide · esc drop""; crates/mu-tui/tests/arrange.rs:1759 — "" D editor → B main  h/j/k/l side · = stack · esc drop"" |  | 3 |
| The block-rename command renames a block | MET | crates/mu-config/src/layout/change.rs:321 — "Place::Beside { anchors, .. } => anchors.iter_mut().for_each(renamed),"; crates/mu-model/tests/commands.rs:263 — "assert!(saves(&rig, "/block-rename side comms"));"; crates/mu-config/tests/rename.rs:80 — "assert_eq!(table.omit, ["pages"]);"; crates/mu-model/tests/commands.rs:309 — "assert!(!saves(&rig, "/block-rename side comms"));" |  | 3 |
| A bad or taken name renames nothing | MET | crates/mu-config/src/layout/change.rs:293 — ""another block of the layout has this name","; crates/mu-config/src/layout/change.rs:283 — "if old == new {"; crates/mu-model/tests/commands.rs:342 — "assert_eq!(rig.layout().lines(), lines);"; crates/mu-model/tests/commands.rs:374 — "assert_eq!(rig.notices(ARIA, Level::Warning), Vec::<String>::new());" |  | 3 |
| Arrange mode sets what a pane shows | MET | crates/mu-config/src/default-keys.toml:127 — "period = "arrange-show""; crates/mu-tui/src/arrange.rs:924 — "mode.message = Some(format!("{id} shows no streams"));"; crates/mu-tui/src/arrange.rs:928 — "let text = show.map(\|show\| show.to_texts().join(" "));"; crates/mu-tui/src/arrange.rs:487 — ".apply(Change::Output(id.clone(), change))"; crates/mu-tui/src/arrange.rs:510 — "self.keep(layout.clone());"; crates/mu-model/src/layouts.rs:351 — "Ok(change) => self.change_layout(Change::Output(id, change)),"; crates/mu-config/src/layout/table.rs:156 — "Some(show) => (!show.is_empty()).then_some(show),"; crates/mu-tui/tests/arrange.rs:3373 — "assert_eq!(show, Some(vec!["chan-*".to_owned()]), "{plan:?}");"; crates/mu-tui/tests/arrange.rs:3397 — "app.layout().tables_text().is_empty(),"; crates/mu-tui/tests/arrange.rs:3411 — "row.contains("shows no streams") && !row.contains("SHOW")," |  | 3 |
| A rule is a match part and actions | MET | crates/mu-core/src/rules.rs:207 — "if let Some(key) = table.keys().find(\|key\| !FIELDS.contains(&key.as_str())) {"; crates/mu-core/src/rules.rs:212 — ".ok_or_else(\|\| field_error(id, "pattern", "a rule with an action must have it"))?;"; crates/mu-cli/tests/world_config.rs:2185 — "assert_eq!(ids(&text, "rules"), ["chan"]);"; crates/mu-cli/tests/world_config.rs:2191 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "colour"]);"; crates/mu-cli/tests/world_config.rs:2211 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "pattern"]);"; crates/mu-cli/tests/world_config.rs:2424 — ""main\\tBob pages: hi\\n""; crates/mu-cli/tests/world_config.rs:1742 — "fails_naming(&config.list(), &["games/alpha.toml", "rules.chan.id"]);" |  | 3 |
| The fields of a rule are checked at the load | MET | crates/mu-core/src/rules.rs:109 — ".filter(\|count\| (1..=LINES_MAX).contains(count))"; crates/mu-core/src/rules.rs:179 — "if texts.is_empty() \|\| texts.len() > STREAMS_MAX {"; crates/mu-core/src/rules.rs:143 — "return Err("only the client writes that stream");"; crates/mu-core/src/world/check.rs:512 — "crate::rules::Rule::compile(id, table)?;"; crates/mu-cli/tests/world_config.rs:2222 — "&["characters/alpha/aria.toml", "chan", "pattern"],"; crates/mu-cli/tests/world_config.rs:2229 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "1chat"]);"; crates/mu-cli/tests/world_config.rs:2254 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "lines"]);"; crates/mu-cli/tests/world_config.rs:2278 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "NOTICES"]);"; crates/mu-cli/tests/world_config.rs:2745 — ""chat\\t[Public] hi\\n"" |  | 3 |
| A stream name follows the rule of a block name | MET | crates/mu-config/src/stream.rs:38 — "BlockId::new(name).map(Self)"; crates/mu-config/src/layout/step.rs:49 — "let id = id.to_ascii_lowercase();"; crates/mu-config/src/layout/step.rs:60 — "if WORDS.contains(&id.as_str()) {"; crates/mu-cli/tests/world_config.rs:2299 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "with"]);"; crates/mu-cli/tests/world_config.rs:2307 — "assert_eq!(first_fields(&out), [fits.as_str(), "main"]);"; crates/mu-config/tests/stream.rs:247 — "assert!(StreamName::new(word).is_ok(), "{word}");"; crates/mu-config/tests/stream.rs:25 — "assert_eq!(name("Chan-Public").as_str(), "chan-public");" |  | 3 |
| A name with a dot needs quotes | MET | crates/mu-core/src/rules.rs:131 — "inner_rule(inner).map(\|path\| format!("{key}.{path}"))"; crates/mu-core/src/rules.rs:202 — ""is a rule inside a rule. Put a name with a dot in quotes","; crates/mu-cli/tests/world_config.rs:2199 — "&["global.toml", "rules.chan.public"],"; crates/mu-cli/tests/world_config.rs:2201 — "fails_naming(&config("a.b.c").list(), &["global.toml", "rules.a.b.c"]);"; crates/mu-cli/tests/world_config.rs:2204 — ""chat\\thi\\n"" |  | 3 |
| The rules run from the character to the built-in type | MET | crates/mu-core/src/world/resolve.rs:473 — "(is_built_in(layer), Reverse(place))"; crates/mu-core/src/world/resolve.rs:515 — "rules.sort_by_key(\|(check_place, _)\| *check_place);"; crates/mu-cli/tests/world_config.rs:2527 — ""aria,alpha,one,two,global\\thi\\n""; crates/mu-cli/tests/world_config.rs:2541 — "assert_eq!(match_lines(&config, &["hi"]), "zed,bob,mid\\thi\\n");"; crates/mu-cli/tests/world_config.rs:2560 — "assert_eq!(match_lines(&config, &["hi"]), "ooc,new,chan\\thi\\n");"; crates/mu-core/src/world/resolve.rs:1092 — "assert_eq!(ids, ["c", "g", "t"]);" |  | 3 |
| A rule with stop ends the check | MET | crates/mu-core/src/rules.rs:629 — "if rule.stop {"; crates/mu-core/src/rules.rs:233 — ".ok_or_else(\|\| field_error(id, "stop", "must be true or false"))"; crates/mu-cli/tests/world_config.rs:2621 — "assert_eq!(first_fields(&text), ["bob", "pages"]);"; crates/mu-cli/tests/world_config.rs:2634 — "assert_eq!(match_lines(&config, &["hi"]), "a,b\\thi\\n");"; crates/mu-cli/tests/world_config.rs:2648 — "assert_eq!(first_fields(&text), ["main", "chat"]);"; crates/mu-cli/tests/world_config.rs:2660 — "assert_eq!(match_lines(&config, &["hi"]), "a,b\\thi\\n");"; crates/mu-cli/tests/world_config.rs:2675 — ""main\\t[Role.Play] hi\\n""; crates/mu-cli/tests/world_config.rs:2688 — "fails_naming(&config.list(), &["games/alpha.toml", "rules.bob.stop"]);" |  | 3 |
| A search reads one world or each world | MET | crates/mu-server/src/service.rs:1012 — "let world = if request.world.is_empty() {"; crates/mu-server/src/service.rs:1017 — ".state(&world)"; crates/mu-server/src/service.rs:969 — ".map_err(\|_\| ConnectError::not_found(format!("unknown world {text:?}")))"; crates/mu-server/src/convert.rs:18 — "PortalError::UnknownWorld(_) => ConnectError::not_found(message),"; crates/mu-core/src/journal.rs:169 — ".is_none_or(\|world\| *world == event.world)"; crates/mu-cli/tests/search.rs:466 — "assert_eq!(texts(&reply), ["a dragon"]);"; crates/mu-cli/tests/search.rs:478 — "assert_eq!(lines, [("two dragons", BRYN), ("a dragon", ARIA)]);"; crates/mu-cli/tests/search.rs:485 — "assert_eq!(refusal, Refusal::NotFound);" |  | 3 |
| The scripts run from the character to the built-in type | MET | crates/mu-core/src/world/resolve.rs:386 — "LayerKey::Character(_) => 0,"; crates/mu-core/src/world/resolve.rs:555 — "let name = \|script: &Script\| format!("{}.lua", script.id).into_bytes();"; crates/mu-core/src/lua.rs:453 — "let text = changed.as_deref().unwrap_or(call.text());"; crates/mu-core/src/lua.rs:476 — "Outcome::Drop => Some(HookAction::Gag),"; crates/mu-cli/tests/world_input.rs:162 — "assert_eq!(clean(&input(&config, &["x"])), "x c g o t\\n");"; crates/mu-cli/tests/world_input.rs:168 — "assert_eq!(clean(&input(&config, &["x"])), "x 10-a 9-b\\n");"; crates/mu-cli/tests/world_input.rs:177 — "assert_eq!(clean(&input(&config, &["x"])), "x global mine\\n");"; crates/mu-cli/tests/world_input.rs:188 — "assert_eq!(clean(&input(&config, &["x"])), "");"; crates/mu-cli/tests/world_input.rs:194 — "assert_eq!(clean(&input(&config, &["x"])), "x a-x a\\n");" |  | 3 |
| A call has a step limit | MET | crates/mu-core/src/lua.rs:233 — "if count >= STEP_LIMIT {"; crates/mu-core/src/lua.rs:546 — "Err(_) if self.shared.over() => limit(&over_steps()),"; crates/mu-core/src/lua.rs:618 — "return format!(" the load {}", over_steps());"; crates/mu-cli/tests/world_input.rs:306 — "assert_eq!(text, "two!\\n");"; crates/mu-cli/tests/world_input.rs:315 — "each_holds(&errors, 1, &["script a:", LIMIT]);"; crates/mu-cli/tests/world_input.rs:321 — "assert_eq!(clean(&input(&config, &["one", "two"])), "one!\\ntwo!\\n");"; crates/mu-cli/tests/world_input.rs:328 — "each_holds(&errors, 1, &["scripts/global/a.lua", LIMIT]);"; crates/mu-cli/tests/world_input.rs:336 — "assert_eq!(text, "low\\n");"; crates/mu-cli/tests/world_input.rs:344 — "assert_eq!(clean(&input(&config, &["x"])), "xab\\n");"; crates/mu-cli/tests/world_input.rs:352 — "assert_eq!(text, "two!\\n");" |  | 3 |
| A script writes to the log through mu.log | MET | crates/mu-core/src/lua.rs:255 — "text: cut(text, LOG_TEXT_MAX),"; crates/mu-core/src/lua.rs:790 — "shared.log(&id, LogLevel::Info, &text);"; crates/mu-core/src/session.rs:1216 — "let text = format!("script {script}: {text}");"; crates/mu-core/tests/scripts.rs:929 — "assert_eq!(error.text, "script a: careful");"; crates/mu-core/tests/scripts.rs:936 — "assert_eq!(input_kinds(&portal), [EventKind::Input]);"; crates/mu-cli/tests/world_input.rs:379 — "assert_eq!(errors, expected);"; crates/mu-cli/tests/world_input.rs:387 — "assert_eq!(errors[0].matches('x').count(), 1024);" |  | 3 |
| Each built-in type holds its command scripts | MET | crates/mu-core/src/world/builtin.rs:28 — "scripts: &[("mux-page", include_str!("types/aresmush/mux-page.lua"))],"; crates/mu-core/src/world/builtin.rs:35 — "("mux-pose", include_str!("types/evennia/mux-pose.lua")),"; crates/mu-core/src/world/builtin.rs:42 — "scripts: &[],"; crates/mu-core/src/world/builtin.rs:48 — "("mux-emit", include_str!("types/rhostmush/mux-emit.lua")),"; crates/mu-core/src/world/builtin.rs:58 — "("mux-whisper", include_str!("types/tinymux/mux-whisper.lua")),"; crates/mu-core/src/world/types/pennmush.toml:1 — "extends = "tinymux""; crates/mu-cli/tests/world_config.rs:2037 — "script_ids_of_type("pennmush"),"; crates/mu-cli/tests/world_config.rs:2038 — "["mux-emit", "mux-page", "mux-whisper"]"; crates/mu-cli/tests/world_config.rs:2045 — "script_ids_of_type("rhostmush"),"; crates/mu-cli/tests/world_config.rs:2046 — "["mux-emit", "mux-page", "mux-whisper"]" |  | 3 |
| A layer turns a command script off or replaces it | MET | crates/mu-core/src/world/resolve.rs:532 — "&fields.disable.scripts,"; crates/mu-core/src/world/resolve.rs:537 — "if is_built_in(layer) && off.contains(&file.id) {"; crates/mu-core/src/world/resolve.rs:549 — "Some((_, old)) => *old = script,"; crates/mu-cli/tests/world_input.rs:1012 — "["p Bob=hi", "whisper Bob = hi"]"; crates/mu-cli/tests/world_input.rs:1048 — "[r"\\\\ hi", r"\\\\ hi", "emit hi"]"; crates/mu-cli/tests/world_input.rs:1058 — "assert_eq!(lines_of(&config, &["emit hi"]), ["emit hi"]);" |  | 3 |
| A reconnect names its world in a pane of many worlds | MET | crates/mu-tui/src/time_divider.rs:105 — "let world = owner.map(\|owner\| format!("{} ", clean(owner)));"; crates/mu-tui/src/time_divider.rs:106 — "Some(format!("{}reconnected {time}", world.unwrap_or_default()))"; crates/mu-tui/src/window.rs:137 — ".and_then(\|divider\| TimeDivider::new(&divider, owner, self.dividers, &self.zone));"; crates/mu-model/src/state/lines.rs:412 — ".then(\|\| owner.world().unwrap_or(crate::edge::CLIENT_OWNER));"; crates/mu-tui/tests/time_divider.rs:148 — ""── alpha/aria reconnected 09:41, away 13 h ────""; crates/mu-tui/tests/app.rs:10385 — "row.starts_with("── alpha/aria reconnected 09:41")," |  | 3 |
| The own character gives no name | MET | crates/mu-core/src/player_names.rs:238 — "Some(&key) != login.as_ref() && key != character"; crates/mu-core/src/player_names.rs:240 — "found.names.retain(other);"; crates/mu-core/src/world/mod.rs:746 — "mu_config::PlayerName::new(login.name().trim().trim_matches('"'))"; crates/mu-cli/src/world.rs:549 — "let found = finder.line(&world.id, &world.names, world.match_kib, &line);"; crates/mu-cli/tests/worlds.rs:736 — "(vec![], vec!["Bob".to_owned()]),"; crates/mu-cli/tests/client.rs:5241 — "menu_holds(&mut client, &["no match"]).await;" |  | 3 |
| The top row of the frame names the world, the kinds and the time | MET | crates/mu-tui/src/search_view.rs:956 — "let mut text = format!(": {}, {kinds}", self.world);"; crates/mu-tui/src/search_view.rs:56 — "const MINUTE: &str = "%Y-%m-%d %H:%M";"; crates/mu-cli/src/client.rs:177 — "let zone = TimeZone::try_system().unwrap_or(TimeZone::UTC);"; crates/mu-tui/tests/search_view.rs:955 — "assert!(top.contains("Search: alpha/aria, all lines"), "{top}");"; crates/mu-tui/tests/search_view.rs:966 — "assert!(top.contains("2026-11-29 21:14"), "{top}");"; crates/mu-tui/tests/search_view.rs:981 — "assert!(second.contains("2026-11-28 09:30"), "{second}");"; crates/mu-tui/tests/search_view.rs:988 — "assert!(top.contains("all lines─"), "{top}");" |  | 3 |
| The review step names what goes to the game | MET | crates/mu-tui/src/search_view.rs:944 — "": {}, {}, {}, wait {wait_ms} ms","; crates/mu-model/src/texts.rs:179 — "let (lines, texts) = quote(world, lines, values, line_break, prefix, ends)"; crates/mu-tui/tests/search_view.rs:2028 — "for part in ["Quote", "alpha/aria", "3 lines", "2 sends", "wait 500 ms"] {"; crates/mu-tui/tests/search_view.rs:2040 — "for part in ["1 line,", "1 send,", "wait 1000 ms"] {"; crates/mu-tui/tests/search_view.rs:2350 — "assert_top(&mut app, &["4 lines", "4 sends"]);" |  | 3 |
| The top row is the tabs block | MET | crates/mu-config/src/layout/builtin.rs:43 — ""tabs above main","; crates/mu-config/src/label.rs:150 — "Self(vec![Piece::Field(LabelField::World)])"; crates/mu-tui/src/view.rs:1298 — "\|id\| clean(&model.seen.configuration.label.render(&id, place)),"; crates/mu-cli/tests/client.rs:2240 — "client.rows()[0].starts_with("[alpha/aria]")," |  | 3 |
| The tab of a world marks unseen news | MET | crates/mu-tui/src/view.rs:1294 — "let mark = if world.unseen { "*" } else { "" };"; crates/mu-model/src/state.rs:443 — "self.focused() != Some(world) && self.sight.has_news(world)"; crates/mu-model/src/server.rs:740 — "Some(EventKind::EVENT_KIND_LINE) => is_game(event),"; crates/mu-tui/tests/app.rs:506 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn*");"; crates/mu-tui/tests/app.rs:3018 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn");"; crates/mu-tui/tests/app.rs:3036 — "assert_eq!(sent_rows(&mut app), ["beta/bryn: > @@"]);"; crates/mu-tui/tests/app.rs:3045 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn*");"; crates/mu-tui/tests/app.rs:3053 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn*");"; crates/mu-tui/tests/app.rs:2911 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn");"; crates/mu-cli/tests/presence.rs:103 — "wait_tabs(&desk, "[alpha/aria] beta/bryn").await;"; crates/mu-cli/tests/presence.rs:126 — "wait_tabs(&client, "[alpha/aria] beta/bryn").await;" |  | 3 |
| The choice of a pane for the scroll keys ends | MET | crates/mu-tui/src/update.rs:1569 — "model.scroll_block = if Some(next) == geometry::default_place(model, &solved) {"; crates/mu-tui/src/model.rs:268 — "self.scroll_block = None;"; crates/mu-tui/tests/app.rs:9432 — "assert_eq!(reversed_titles(&mut app), [""; 0]);"; crates/mu-tui/tests/app.rs:9397 — "assert_eq!(newest(&mut app, "chat"), "40");"; crates/mu-tui/tests/app.rs:9398 — "assert_ne!(newest(&mut app, "main"), "40");" |  | 3 |
| Each character file makes one world | MET | crates/mu-core/src/world/dir.rs:187 — "Err(ConfigError::new(path, format!("the name {PART_RULE}")))"; crates/mu-core/src/world/dir.rs:203 — ""not a file of the configuration: global.toml, types/<name>.toml, \\"; crates/mu-core/src/world/resolve.rs:245 — "format!("the game has no file games/{}.toml", id.game()),"; crates/mu-cli/tests/world_config.rs:242 — ""alpha/ann\\nalpha/aria\\nbeta/bryn\\n""; crates/mu-cli/tests/world_config.rs:251 — "&["characters/gamma/gil.toml", "games/gamma.toml"],"; crates/mu-cli/tests/world_config.rs:421 — "fails_naming(&config.list(), &["games/beta"]);" |  | 3 |
| Rules and scripts accumulate | MET | crates/mu-core/src/world/resolve.rs:507 — "if rules[old].0 < check_place {"; crates/mu-core/src/world/resolve.rs:549 — "Some((_, old)) => *old = script,"; crates/mu-cli/tests/world_config.rs:1665 — "assert_eq!(ids(&text, "rules"), ["hl-aria", "hl-ooc", "hl-page"]);"; crates/mu-cli/tests/world_input.rs:444 — "assert_eq!(clean(&input(&config, &["hi"])), "hi?\\n");"; crates/mu-core/src/world/resolve.rs:1101 — "[("page".to_owned(), "global.toml".to_owned())]" |  | 3 |
| Show names the source of each value | MET | crates/mu-cli/src/world.rs:582 — "let _ = writeln!(text, "{key} = {value} # {source}");"; crates/mu-cli/src/world.rs:407 — ".ok_or_else(\|\| fail(&format!("{id}: no configured world has this name")))"; crates/mu-cli/tests/world_config.rs:1572 — "assert!(line.ends_with(source), "{line}");"; crates/mu-cli/tests/world_config.rs:1652 — "fails_naming(&Config::base().show(id), &[id]);" |  | 3 |
| The server holds the configured worlds | MET | crates/mu-server/src/host.rs:291 — "return Err(HostError::FakeIsConfigured(id.clone()));"; crates/mu-server/src/host.rs:328 — "#[error("{0}: the name is both a fake world and a configured world")]"; crates/mu-cli/tests/worlds.rs:286 — "assert!(stderr(&output).contains("games/alpha.toml"));"; crates/mu-cli/tests/worlds.rs:300 — "assert!(stderr(&output).contains("alpha/aria"));"; crates/mu-cli/tests/server.rs:301 — "err.contains("alpha/aria: the name is both a fake world and a configured world")," |  | 3 |
| A script is a file in the directory of its layer | MET | crates/mu-core/src/world/dir.rs:244 — "(1..=SCRIPT_ID_MAX).contains(&stem.len())"; crates/mu-core/src/world/snapshot.rs:24 — "!name.starts_with('.') && name.to_ascii_lowercase().ends_with(".lua")"; crates/mu-cli/tests/world_config.rs:1929 — "["c", "g", "mux-emit", "mux-page", "mux-whisper", "o", "t"]"; crates/mu-cli/tests/world_config.rs:1965 — "succeeds(&config.list());"; crates/mu-cli/tests/world_input.rs:451 — "assert_eq!(clean(&input(&config, &["hi"])), "hi!\\n");" |  | 3 |
| A Lua file with no layer is an error | MET | crates/mu-core/src/world/dir.rs:226 — ""not a script of a layer: scripts/global/<script>.lua, \\"; crates/mu-core/src/world/dir.rs:104 — "format!("the layer of the script has no file {}", file_of(&key)),"; crates/mu-core/src/world/dir.rs:98 — "format!("{name} is a built-in type, which takes no script file"),"; crates/mu-cli/tests/world_config.rs:1974 — "fails_naming(&Config::base().file(&path, "").list(), &[&path]);"; crates/mu-cli/tests/world_config.rs:1985 — "fails_naming(&Config::base().file(path, "").list(), &[path]);"; crates/mu-cli/tests/world_config.rs:1995 — "fails_naming(&Config::base().file(path, "").list(), &[path]);" |  | 3 |
| Show lists the scripts of a world in their run order | MET | crates/mu-cli/src/world.rs:689 — "let entry = toml::Table::from_iter([("id".to_owned(), script.id.clone().into())]);"; crates/mu-core/src/world/resolve.rs:557 — ".sort_by(\|(a_rank, a), (b_rank, b)\| a_rank.cmp(b_rank).then_with(\|\| name(a).cmp(&name(b))));"; crates/mu-cli/tests/world_config.rs:1938 — "["c", "g", "o", "t", "mux-emit", "mux-page", "mux-whisper"]"; crates/mu-cli/tests/world_config.rs:1944 — "assert!(entry.contains("# scripts/games/alpha/g.lua"), "{entry}");" |  | 3 |
| A built-in type holds scripts | MET | crates/mu-core/src/world/builtin.rs:48 — "("mux-emit", include_str!("types/rhostmush/mux-emit.lua")),"; crates/mu-core/src/world/resolve.rs:544 — "origin => origin.clone(),"; crates/mu-core/src/world/resolve.rs:1018 — "assert_eq!(world.scripts[0].origin.to_string(), "built-in tinymux");"; crates/mu-core/src/world/resolve.rs:1030 — "assert_eq!(script_ids(&world), Vec::<&str>::new());"; crates/mu-cli/tests/world_config.rs:2063 — "("mux-whisper".to_owned(), "built-in tinymux".to_owned())," |  | 3 |
| Rules and scripts have separate names | MET | crates/mu-core/src/world/resolve.rs:367 — "let rules = accumulate_rules(chain)?;"; crates/mu-core/src/world/resolve.rs:368 — "let scripts = accumulate_scripts(chain)?;"; crates/mu-cli/tests/world_config.rs:1886 — "("hi!\\n".to_owned(), "chat\\thi\\n".to_owned())"; crates/mu-cli/tests/world_config.rs:1865 — "fails_naming(&config.list(), &["games/alpha.toml:5:"]);" |  | 3 |
| Disable names rules and scripts apart | MET | crates/mu-core/src/world/resolve.rs:421 — "format!("{id} names no inherited entry of this kind{reason}"),"; crates/mu-core/src/world/resolve.rs:531 — "DISABLE_SCRIPTS,"; crates/mu-cli/tests/world_config.rs:1770 — "assert_eq!(ids(&text, "rules"), [] as [&str; 0]);"; crates/mu-cli/tests/world_config.rs:1783 — "fails_naming(&config.list(), &[aria, "disable.scripts", "page"]);" |  | 3 |
| The global layer disables what a built-in type holds | MET | crates/mu-core/src/world/resolve.rs:445 — "format!("no built-in type has an entry of this kind with the name {id}"),"; crates/mu-core/src/world/resolve.rs:495 — "if is_built_in(layer) && off.contains(id) {"; crates/mu-core/src/world/resolve.rs:537 — "if is_built_in(layer) && off.contains(&file.id) {"; crates/mu-cli/tests/world_config.rs:1840 — ""no built-in type has an entry of this kind with the name mux-whisper","; crates/mu-cli/tests/world_config.rs:1820 — "&["global.toml", "disable.scripts", "mux-pgae"],"; crates/mu-cli/tests/world_config.rs:1812 — "assert!(succeeds(&config.list()).contains("alpha/aria"));"; crates/mu-cli/tests/world_config.rs:1849 — "&global_on(off, "evennia", off).list(),"; crates/mu-cli/tests/world_input.rs:1023 — "assert_eq!(lines_of(&no_page_script(), &["p Bob=hi"]), ["p Bob=hi"]);"; crates/mu-cli/tests/world_input.rs:1029 — "assert_eq!(lines_of(&config, &["p Bob=hi"]), ["p Bob=hi!"]);"; crates/mu-core/src/world/resolve.rs:1078 — "assert_eq!(rule_sources(&world.rules), []);"; crates/mu-core/src/world/resolve.rs:1131 — "(page.to_vec(), page.to_vec())" |  | 3 |
| Show lists the rules of a world in the order of the check | MET | crates/mu-cli/src/world.rs:584 — "for entry in world.rules.entries() {"; crates/mu-cli/src/world.rs:702 — "Ok(format!("\\n# {origin}\\n{body}"))"; crates/mu-core/src/world/resolve.rs:515 — "rules.sort_by_key(\|(check_place, _)\| *check_place);"; crates/mu-cli/tests/world_config.rs:1678 — "assert_eq!(ids(&text, "rules"), ["aria", "ooc", "zed", "bob"]);"; crates/mu-cli/tests/world_config.rs:1687 — "lines.windows(2).any(\|pair\| pair == [source, rule])," |  | 3 |
| The line rules of the built-in types | MET | crates/mu-core/src/world/types/tinymux.toml:43 — "stream = ["chan-$1", "main"]"; crates/mu-core/src/world/types/rhostmush.toml:1 — "extends = "tinymux""; crates/mu-core/src/world/resolve.rs:506 — "if let Some(old) = rules.iter().position(\|(_, old)\| old.id == entry.id) {"; crates/mu-cli/tests/world_config.rs:3221 — "assert_eq!(listed, ["mux-channel", "mux-page"], "{text}");"; crates/mu-cli/tests/world_config.rs:3246 — "assert_eq!(first_fields(&out), ["main", "chan-public,main"]);"; crates/mu-cli/tests/world_config.rs:3263 — ""chan-public\\t[Public] hi\\n""; crates/mu-cli/tests/world_config.rs:3281 — ""public\\t[Public] hi\\n""; crates/mu-core/tests/world_config.rs:471 — "streams.contains(&"main") && rule.get("stop").is_none()," |  | 3 |
| mu world add writes a new world | MET | crates/mu-server/src/store/worlds.rs:867 — "write::write_new(&root.join(&game.path), &game.path, &game.text)"; crates/mu-cli/src/world.rs:345 — "lines.push_str(&world_lines("; crates/mu-cli/tests/world_edit.rs:131 — ""games/alpha.toml\\ncharacters/alpha/aria.toml\\nalpha/aria: added\\n""; crates/mu-cli/tests/world_edit.rs:151 — "assert!(!show(dir.path(), "alpha/aria").contains("[login]"));"; crates/mu-cli/tests/world_edit.rs:162 — "read(dir.path(), "games/alpha.toml").contains("[tls]\\nenabled = false"),"; crates/mu-cli/tests/world_edit.rs:212 — ""beta/bryn".to_owned()," |  | 3 |
| mu world remove deletes the character file | MET | crates/mu-server/src/store/worlds.rs:522 — "fs::remove_file(&target)"; crates/mu-server/src/store/worlds.rs:306 — "let (reloaded, snapshot) = store.reload_locked(WorldNotices::KeepBut(&path)).await;"; crates/mu-cli/tests/world_edit.rs:497 — ""alpha/aria: removed\\n".to_owned(),"; crates/mu-cli/tests/world_edit.rs:518 — ""alpha/aria: removed, stays until it disconnects\\n""; crates/mu-cli/tests/world_edit.rs:543 — "assert_eq!(read(dir.path(), "games/alpha.toml"), support::BASE_GAME);"; crates/mu-cli/tests/world_edit.rs:562 — "(false, "columns = 72\\n".to_owned())"; crates/mu-server/tests/store.rs:1683 — "assert_eq!(paths(&store), ["characters/alpha/odd.toml"]);" |  | 3 |
| An add checks the world before it writes | MET | crates/mu-server/src/store/worlds.rs:676 — "let world = resolved(&full, id, &paths)?;"; crates/mu-server/src/store/worlds.rs:652 — ""{game}: a new game needs --type: a built-in type ({}) or a user type","; crates/mu-cli/tests/world_edit.rs:293 — "assert!(!exists(dir.path(), "games") && !exists(dir.path(), "characters"));"; crates/mu-cli/tests/world_edit.rs:302 — "exits_naming(&output, 1, &["--type", "tinymux"]);"; crates/mu-cli/tests/world_edit.rs:321 — "assert!(!conf.exists());"; crates/mu-cli/tests/world_edit.rs:331 — "exits_naming(&output, 1, &["characters/alpha/aria.toml", "login.name"]);"; crates/mu-cli/tests/world_edit.rs:341 — "exits_naming(&output, 1, &["alpha/aria", "host"]);"; crates/mu-cli/tests/world_edit.rs:358 — "exits_naming(&output, 1, &["nope"]);"; crates/mu-cli/tests/world_edit.rs:368 — "exits_naming(&output, 1, &["global.toml", "columns"]);"; crates/mu-cli/tests/world_edit.rs:378 — "exits_naming(&output, 2, &[id]);"; crates/mu-cli/tests/world_edit.rs:820 — "exits_naming(&output, 1, &["characters/alpha"]);" |  | 3 |
| An add refuses a world that exists | MET | crates/mu-server/src/store/worlds.rs:631 — ""{id}: the world exists: {character} is there""; crates/mu-server/src/store/worlds.rs:384 — ""{id}: a fake world has this name, so the server does not write it""; crates/mu-cli/tests/world_edit.rs:388 — "exits_naming(&output, 1, &["alpha/aria"]);"; crates/mu-cli/tests/world_edit.rs:407 — "exits_naming(&output, 1, &["characters/alpha/aria.toml"]);"; crates/mu-cli/tests/world_edit.rs:423 — "assert!(!exists(dir.path(), "games/alpha.toml"));" |  | 3 |
| A remove refuses a world that it cannot remove | MET | crates/mu-server/src/store/worlds.rs:514 — ""{id}: no configured world has this name: {deleted} does not exist""; crates/mu-server/src/store/worlds.rs:504 — ""{id}: {deleted} is a directory, not a character file""; crates/mu-server/src/service.rs:1707 — "ConnectError::invalid_argument(format!("{}: {error}", shown(request.world)))"; crates/mu-cli/tests/world_edit.rs:619 — "exits_naming(&output, 1, &["alpha/nobody"]);"; crates/mu-cli/tests/world_edit.rs:631 — "assert_eq!(ids(&server).await, ["alpha/aria"]);"; crates/mu-cli/tests/world_edit.rs:947 — "&["characters/alpha/aria.toml is a directory, not a character file"],"; crates/mu-cli/tests/world_edit.rs:959 — "assert!(error.message().starts_with("\\"Alpha/Aria\\": "), "{error}");" |  | 3 |
| An add or a remove of a world that the engine still has | MET | crates/mu-server/src/store/worlds.rs:466 — "if connected && differs {"; crates/mu-server/src/store/worlds.rs:511 — "Err(_) if applied_has => false,"; crates/mu-cli/tests/world_edit.rs:182 — ""characters/alpha/aria.toml\\nalpha/aria: added\\n""; crates/mu-cli/tests/world_edit.rs:838 — ""characters/alpha/aria.toml\\nalpha/aria: changed, applied\\n""; crates/mu-cli/tests/world_edit.rs:878 — "("alpha/aria: removed\\n".to_owned(), Vec::<String>::new())"; crates/mu-cli/tests/world_edit.rs:915 — ""characters/alpha/aria.toml\\nalpha/aria: changed, applied\\n""; crates/mu-cli/tests/world_edit.rs:988 — ""characters/alpha/aria.toml\\nalpha/aria: added\\n""; crates/mu-cli/tests/world_edit.rs:1008 — ""characters/alpha/aria.toml\\nalpha/aria: added\\n"" |  | 3 |
| A remove of a world that waits for its disconnect | MET | crates/mu-server/src/store/worlds.rs:355 — "Some(RemoveChange::RemovedAfterDisconnect)"; crates/mu-cli/tests/world_edit.rs:1030 — ""alpha/aria: removed, stays until it disconnects\\n"" |  | 3 |
| mu world password-set stores a new password | MET | crates/mu-cli/src/world.rs:314 — "Ok(_) => crate::print("world", &format!("{world}: password changed\\n")),"; crates/mu-cli/src/world.rs:306 — "if store.store.is_none() {"; crates/mu-server/src/service.rs:181 — "ConnectError::failed_precondition(format!("{id}: the world has no login"))"; crates/mu-cli/tests/world_edit.rs:1352 — "assert_eq!(stdout(&output), "alpha/aria: password changed\\n");"; crates/mu-cli/tests/world_edit.rs:1353 — "reads(&mut session, "reader", "keychain:mu/alpha/aria", "new-pw").await;"; crates/mu-cli/tests/world_edit.rs:1367 — "exits_naming(&output, 1, &["env:ARIA_PW"]);"; crates/mu-cli/tests/world_edit.rs:1373 — "exits_naming(&output, 1, &["alpha/aria", "no login"]);" |  | 3 |
| The server knows the items that it made | MET | crates/mu-server/src/secrets.rs:481 — "Ok(service == WORLD_SERVICE && account == world.as_str())"; crates/mu-server/src/secrets.rs:350 — "tagged && field"; crates/mu-cli/tests/world_edit.rs:1380 — "exits_naming(&output, 1, &["keychain:mu/alpha/ann"]);"; crates/mu-server/src/secrets.rs:1049 — "assert_eq!(router.owns(&reference, &bea).await, Ok(false));"; crates/mu-server/src/secrets.rs:1180 — "assert_eq!(router.owns(&user, &aria().world).await, Ok(false));" |  | 3 |
| The import makes one world for each character | MET | crates/mu-core/src/import/beipmu.rs:364 — "let game = part(name, "game", "g-", games);"; crates/mu-core/src/import/beipmu.rs:367 — "let character_part = part(character_name, "character", "c-", &mut taken);"; crates/mu-cli/src/world_import.rs:245 — "lines = format!("{id}: added\\n");"; crates/mu-cli/tests/world_import.rs:240 — "holds(&stdout(&output), &[&format!("{id}: added")]);"; crates/mu-core/src/import/beipmu/tests.rs:571 — "assert_eq!(ids(&plan), ["alpha-mush/aria", "alpha-mush/aria-2"]);"; crates/mu-core/src/import/beipmu/tests.rs:403 — "assert_eq!(id(&long), "a".repeat(64));" |  | 3 |
| The import changes no world that exists | MET | crates/mu-cli/src/world_import.rs:206 — "listed.contains(world.id.as_str()) \|\| there(&character_path(&world.id))"; crates/mu-cli/src/world_import.rs:211 — "let _ = writeln!(text, "{id}: exists, not changed");"; crates/mu-cli/tests/world_import.rs:295 — "assert_eq!(stdout(&output), "alpha-mush/aria: exists, not changed\\n");"; crates/mu-cli/tests/world_import.rs:330 — "assert_eq!(read(dir.path(), "games/alpha-mush.toml"), game);"; crates/mu-cli/tests/world_import.rs:343 — "holds(&stderr(&output), &["games/alpha-mush.toml", "host"]);" |  | 3 |
| A filter chooses the worlds by their name | MET | crates/mu-core/src/import/mod.rs:137 — "included && !excluded"; crates/mu-core/src/import/mod.rs:75 — "compile_folded(text)"; crates/mu-cli/src/world_import.rs:52 — "/// Import only the worlds whose name, such as `alpha-mush/aria`, matches this regex, with no"; crates/mu-cli/tests/world_import.rs:582 — ""alpha-mush/aria: added\\nalpha-mush/bryn: added\\n""; crates/mu-core/src/import/beipmu/tests.rs:624 — "assert_eq!(ids(&plan), ["alpha-mush-2/aria"]);"; crates/mu-cli/tests/world_import.rs:649 — "assert_eq!(warned(&output, "--exclude \\"nobody\\" matches no world"), 1);" |  | 3 |
| A match that fails takes no world | MET | crates/mu-core/src/import/mod.rs:129 — "*side == Side::Exclude"; crates/mu-cli/src/world_import.rs:143 — ""--{side} {pattern:?}: a match failed ({error}), so it counts as {counts}""; crates/mu-cli/tests/world_import.rs:702 — "assert!(!errors.contains("matches no world"), "{errors}");"; crates/mu-core/src/import/beipmu/tests.rs:695 — "assert_eq!(ids(&plan), [format!("{long}/aria")]);" |  | 3 |
| mu world rename gives a world a new name | MET | crates/mu-cli/src/world.rs:384 — "let _ = writeln!(lines, "{old}: renamed to {}", filter(&change.world, &STORE));"; crates/mu-server/src/store/rename.rs:429 — "write::write_new(&target, &path, &text)"; crates/mu-server/src/store/rename.rs:591 — "if let Err(reason) = undone(move \|\| fs::remove_file(target), path).await {"; crates/mu-cli/tests/world_rename.rs:173 — "assert_eq!(stdout(&output), "alpha/aria: renamed to alpha/bryn\\n");"; crates/mu-cli/tests/world_rename.rs:194 — "server.up("alpha/bryn").await;" |  | 3 |
| A rename keeps the history of the world | MET | crates/mu-core/src/journal/file.rs:1447 — ""UPDATE worlds SET name = ?1 WHERE key = ?2","; crates/mu-core/src/journal.rs:729 — "for event in inner.events.iter_mut().filter(\|event\| event.world == *old) {"; crates/mu-cli/tests/world_rename.rs:846 — "assert_eq!(moved, [("beta/bryn", before.seq, before.id.as_str())]);"; crates/mu-cli/tests/world_rename.rs:862 — "assert_eq!(inputs(&events(&server).await, "beta/bryn"), ["before"]);"; crates/mu-cli/tests/world_rename.rs:874 — "(vec!["after"], vec!["before"])"; crates/mu-cli/tests/world_rename.rs:887 — "(vec!["before"], Vec::new())" |  | 3 |
| A rename refuses a world that it cannot move | MET | crates/mu-server/src/store/rename.rs:270 — ""{old}: a fake world has this name, so the server does not rename it""; crates/mu-server/src/store/rename.rs:274 — "WriteError::Refused(format!("{old}: no configured world has this name"))"; crates/mu-server/src/store/rename.rs:684 — ""{path} is a symbolic link, so the server does not move it""; crates/mu-cli/tests/world_rename.rs:316 — "exits_naming(&output, 1, &["alpha/nobody"]);"; crates/mu-cli/tests/world_rename.rs:327 — "assert_eq!(ids(&server).await, ["alpha/aria"]);"; crates/mu-cli/tests/world_rename.rs:360 — "exits_naming(&output, 1, &["characters/alpha/aria.toml", "symbolic link"]);"; crates/mu-cli/tests/world_rename.rs:382 — "exits_naming(&output, 1, &["scripts/characters/alpha/aria"]);"; crates/mu-cli/tests/world_rename.rs:398 — "exits_naming(&output, 1, &["games/alpha.toml", "symbolic link"]);"; crates/mu-cli/tests/world_rename.rs:408 — "exits_naming(&output, 1, &["scripts/games/alpha", "symbolic link"]);" |  | 3 |
| A rename refuses a name that it cannot take | MET | crates/mu-server/src/store/rename.rs:278 — ""{new}: the world has this name already""; crates/mu-server/src/store/rename.rs:285 — "return Err(WriteError::Refused(format!("{new}: the world exists")));"; crates/mu-server/src/store/rename.rs:698 — ""{path}: something is at the path""; crates/mu-server/src/service.rs:1736 — "ConnectError::invalid_argument(format!("{}: {error}", shown(text)))"; crates/mu-cli/tests/world_rename.rs:417 — "exits_naming(&output, 1, &["alpha/aria"]);"; crates/mu-cli/tests/world_rename.rs:427 — "exits_naming(&output, 1, &["alpha/ann"]);"; crates/mu-cli/tests/world_rename.rs:443 — "exits_naming(&output, 1, &["characters/alpha/bryn.toml"]);"; crates/mu-cli/tests/world_rename.rs:456 — "exits_naming(&output, 1, &["scripts/characters/alpha/bryn"]);"; crates/mu-cli/tests/world_rename.rs:268 — "assert!(error.message().starts_with("\\"Alpha/Bryn\\": "), "{error}");"; crates/mu-server/tests/store.rs:1774 — "names: "has this name already"," |  | 3 |
| A rename refuses a name that the journal knows | MET | crates/mu-server/src/store/rename.rs:309 — ""{new}: the journal holds the history of an earlier world with this name, so \\"; crates/mu-cli/tests/world_rename.rs:904 — ""the journal holds the history of an earlier world with this name, so no world can \\"; crates/mu-cli/tests/world_rename.rs:908 — "assert!(exists(dir.path(), "characters/alpha/aria.toml"));"; crates/mu-cli/tests/world_rename.rs:911 — "["earlier"]" |  | 3 |
| A rename that the server cannot finish exits with status 1 | MET | crates/mu-server/src/store/rename.rs:607 — "&& let Err(error) = self.secrets.delete(&reference, old).await"; crates/mu-cli/src/world.rs:386 — "finished(crate::print("world", &lines), &reply.failures)"; crates/mu-cli/tests/world_rename.rs:1060 — "exits_naming(&output, 1, &["op://MUSH/abc123/password"]);"; crates/mu-cli/tests/world_rename.rs:1061 — "assert_eq!(stdout(&output), "alpha/aria: renamed to alpha/bryn\\n");"; crates/mu-cli/tests/world_rename.rs:1062 — "assert_eq!(ids(&server).await, ["alpha/bryn"]);" |  | 3 |
| The rename verb follows the rules of the world verbs | MET | crates/mu-identity/src/private_file.rs:111 — "if mode & 0o077 != 0 {"; crates/mu-cli/src/world.rs:373 — "let reply = store_reached(bootstrap, async \|client\| {"; crates/mu-config/src/world_id.rs:34 — ""{:?} is not a world name of the form <game>/<character>: each part {PART_RULE}","; crates/mu-cli/tests/world_rename.rs:206 — "exits_naming(&output, 1, &[socket_dir.to_str().unwrap(), "755"]);"; crates/mu-cli/tests/world_rename.rs:238 — "assert_eq!(listed, ["alpha/bryn"]);"; crates/mu-cli/tests/world_rename.rs:247 — "&["\\"Alpha/Bryn\\" is not a world name of the form <game>/<character>"]," |  | 3 |
| The name of a world names one character on one game | MET | crates/mu-config/src/world_id.rs:74 — "part.len() <= PART_MAX"; crates/mu-config/src/world_id.rs:87 — "if !is_part(game) \|\| !is_part(character) {"; crates/mu-config/src/world_id.rs:466 — "assert!(text.parse::<WorldId>().is_err(), "{text:?} is refused");"; crates/mu-config/src/world_id.rs:474 — "assert_eq!(id.to_string(), text);"; crates/mu-config/tests/names.rs:176 — "assert!(long.parse::<WorldId>().is_err());"; crates/mu-config/tests/names.rs:157 — "assert!(key.parse::<WorldKey>().is_ok());"; crates/mu-cli/tests/worlds.rs:38 — "assert!(stderr(&output).contains("Alpha_1"));" |  | 3 |
| The fake world stands in for a game | MET | crates/mu-cli/src/server.rs:66 — "#[arg(long = "fake-world", hide = true, value_name = "WORLD=env:NAME", value_parser = parse_fake_world)]"; crates/mu-cli/src/server.rs:480 — "reconnect: Reconnect::Off,"; crates/mu-cli/src/server.rs:481 — "line_break: Some(line_break.clone()),"; crates/mu-core/src/portal.rs:58 — "login_moment: Arc::new(Immediate),"; crates/mu-core/src/world/mod.rs:770 — "keepalive: None,"; crates/mu-cli/tests/worlds.rs:64 — "session.line("alpha/aria", "You say, \\"one%rtwo\\"").await;"; crates/mu-cli/tests/worlds.rs:71 — "assert!(!stdout(&output).contains("fake-world"));"; crates/mu-cli/tests/worlds.rs:83 — "assert!(stderr(&output).contains("ALPHA_PW"));"; crates/mu-cli/tests/worlds.rs:414 — "session.no_connect_after("alpha/aria", gone.seq).await;" |  | 3 |
| ListWorlds gives the state of each world | MET | crates/mu-server/src/convert.rs:64 — "WorldState::Reconnecting => proto::WorldState::WORLD_STATE_RECONNECTING,"; crates/mu-server/src/convert.rs:89 — "next_attempt_ms: status.next_attempt.map(time_ms),"; crates/mu-server/src/convert.rs:90 — "line_break: line_break.map(\|line_break\| line_break.as_str().to_owned()),"; crates/mu-server/src/convert.rs:91 — "name_commands: name_commands.to_vec(),"; crates/mu-cli/tests/worlds.rs:444 — "assert!(next > called, "{next} is not after {called}");"; crates/mu-cli/tests/worlds.rs:470 — "[("alpha/aria", None), ("beta/bryn", Some("%r"))]"; crates/mu-cli/tests/worlds.rs:502 — "("beta/bryn", vec!["p", "page", "w", "whisper"])" |  | 3 |
| A reload leaves a fake world alone | MET | crates/mu-server/src/store.rs:1625 — "if self.fake_worlds.contains(&world.id) {"; crates/mu-server/src/store.rs:1630 — "&format!("a fake world has the name {id}, so the server ignores this world"),"; crates/mu-cli/src/config_verb.rs:98 — "Ok(ExitCode::from(1))"; crates/mu-cli/tests/world_reload.rs:180 — "(names(&first), names(&second), worlds)," |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Help lists the entries | crates/mu-tui/tests/app.rs: help_lists_the_entries | covered | pass | 3 |
| An entry takes the id of a block | crates/mu-tui/tests/update.rs: a_block_argument_lists_the_ids_of_the_plan | covered | pass | 3 |
| No tabs | crates/mu-cli/tests/client.rs: no_tabs | covered | pass | 3 |
| The editor alone | crates/mu-cli/tests/layout.rs: the_editor_alone | covered | pass | 3 |
| Nine outputs | crates/mu-cli/tests/layout.rs: nine_outputs | covered | pass | 3 |
| One output shows the notices too | crates/mu-cli/tests/client.rs: one_output_shows_the_notices_too | covered | pass | 3 |
| An output for the notices | crates/mu-cli/tests/client.rs: an_output_for_the_notices | covered | pass | 3 |
| An output with no stream yet | crates/mu-cli/tests/client.rs: an_output_with_no_stream_yet | covered | pass | 3 |
| The main output shows no echo | crates/mu-tui/tests/app.rs: the_main_output_shows_no_echo | covered | pass | 3 |
| The main output is not the first output line | crates/mu-cli/tests/client.rs: the_main_output_is_not_the_first_output_line | covered | pass | 3 |
| No main output | crates/mu-cli/tests/layout.rs: no_main_output | covered | pass | 3 |
| No main output and no output of the notices | crates/mu-cli/tests/layout.rs: no_main_output_and_no_output_of_the_notices | covered | pass | 3 |
| A second main output | crates/mu-cli/tests/layout.rs: a_second_main_output | covered | pass | 3 |
| A second screen with no main | crates/mu-cli/tests/client.rs: a_second_screen_with_no_main | covered | pass | 3 |
| The default layout keeps main | crates/mu-cli/tests/layout.rs: the_default_layout_keeps_main | covered | pass | 3 |
| The table of main with all worlds in a layout with no main | crates/mu-cli/tests/layout.rs: the_table_of_main_with_all_worlds_in_a_layout_with_no_main | covered | pass | 3 |
| Two editors keep two texts | crates/mu-tui/tests/app.rs: two_editors_keep_two_texts | covered | pass | 3 |
| Enter sends the editor with the input focus | crates/mu-tui/tests/app.rs: enter_sends_the_editor_with_the_input_focus | covered | pass | 3 |
| One text for each world | crates/mu-tui/tests/app.rs: one_text_for_each_world | covered | pass | 3 |
| A second editor with no id | crates/mu-cli/tests/layout.rs: a_second_editor_with_no_id | covered | pass | 3 |
| Five editors | crates/mu-cli/tests/layout.rs: five_editors | covered | pass | 3 |
| An id in a later line | crates/mu-cli/tests/client.rs: an_id_in_a_later_line | covered | pass | 3 |
| An id twice | crates/mu-cli/tests/layout.rs: an_id_twice | covered | pass | 3 |
| An id that is a word of the sentences | crates/mu-cli/tests/layout.rs: an_id_that_is_a_word_of_the_sentences | covered | pass | 3 |
| The length of an id | crates/mu-cli/tests/layout.rs: the_length_of_an_id | covered | pass | 3 |
| An unknown block | crates/mu-cli/tests/layout.rs: an_unknown_block | covered | pass | 3 |
| A block twice | crates/mu-cli/tests/layout.rs: a_block_twice | covered | pass | 3 |
| A block that is not placed yet | crates/mu-cli/tests/layout.rs: a_block_that_is_not_placed_yet | covered | pass | 3 |
| No editor | crates/mu-cli/tests/layout.rs: no_editor | covered | pass | 3 |
| No output for the notices | crates/mu-cli/tests/layout.rs: no_output_for_the_notices | covered | pass | 3 |
| A percent out of range | crates/mu-cli/tests/layout.rs: a_percent_out_of_range | covered | pass | 3 |
| Too many lines | crates/mu-cli/tests/layout.rs: too_many_lines | covered | pass | 3 |
| Any layout reads back | crates/mu-config/tests/layout.rs: any_layout_reads_back | covered | pass | 3 |
| Two text panes | crates/mu-tui/tests/app.rs: two_text_panes | covered | pass | 3 |
| One text pane has no title row | crates/mu-tui/tests/app.rs: one_text_pane_has_no_title_row | covered | pass | 3 |
| A label with the number | crates/mu-cli/tests/client.rs: a_label_with_the_number | covered | pass | 3 |
| A label keeps the unseen mark | crates/mu-tui/tests/app.rs: a_label_keeps_the_unseen_mark | covered | pass | 3 |
| The game and the character | crates/mu-cli/tests/client.rs: the_game_and_the_character | covered | pass | 3 |
| Braces | crates/mu-cli/tests/client.rs: braces | covered | pass | 3 |
| A world with its own layout | crates/mu-cli/tests/client.rs: a_world_with_its_own_layout | covered | pass | 3 |
| The focus moves to a world with no entry | crates/mu-cli/tests/client.rs: the_focus_moves_to_a_world_with_no_entry | covered | pass | 3 |
| A layout for a game | crates/mu-cli/tests/client.rs: a_layout_for_a_game | covered | pass | 3 |
| The world entry comes before the game entry | crates/mu-cli/tests/client.rs: the_world_entry_comes_before_the_game_entry | covered | pass | 3 |
| No world in focus | crates/mu-cli/tests/client.rs: no_world_in_focus_takes_the_default_layout | covered | pass | 3 |
| A world keeps its text across a change of layout | crates/mu-cli/tests/client.rs: a_world_keeps_its_text_across_a_change_of_layout | covered | pass | 3 |
| A world entry of the global layer beats the layout of a device | crates/mu-cli/tests/client.rs: a_world_entry_of_the_global_layer_beats_the_layout_of_a_device | covered | pass | 3 |
| A page from another world | crates/mu-cli/tests/client.rs: a_page_from_another_world | covered | pass | 3 |
| Two worlds of three | crates/mu-cli/tests/client.rs: two_worlds_of_three | covered | pass | 3 |
| A list that leaves out the current world | crates/mu-cli/tests/client.rs: a_list_that_leaves_out_the_current_world | covered | pass | 3 |
| A pattern that matches no world | crates/mu-cli/tests/layout.rs: a_pattern_that_matches_no_world | covered | pass | 3 |
| Patterns of all worlds | crates/mu-cli/tests/layout.rs: patterns_of_all_worlds | covered | pass | 3 |
| The main output of all worlds | crates/mu-cli/tests/layout.rs: the_main_output_of_all_worlds | covered | pass | 3 |
| The id all | crates/mu-cli/tests/layout.rs: the_id_all | covered | pass | 3 |
| The scope after the place | crates/mu-cli/tests/layout.rs: the_scope_after_the_place | covered | pass | 3 |
| A place command with the scope | crates/mu-tui/tests/update.rs: a_place_command_with_the_scope | covered | pass | 3 |
| Two worlds in one pane | crates/mu-cli/tests/client.rs: two_worlds_in_one_pane | covered | pass | 3 |
| One world in the list | crates/mu-cli/tests/client.rs: one_world_in_the_list | covered | pass | 3 |
| A notice in an output of all worlds | crates/mu-cli/tests/client.rs: a_notice_in_an_output_of_all_the_worlds | covered | pass | 3 |
| A notice of no world in a list of one game | crates/mu-cli/tests/client.rs: a_notice_of_no_world_in_a_list_of_one_game | covered | pass | 3 |
| A world with another layout | crates/mu-cli/tests/client.rs: a_world_with_another_layout | covered | pass | 3 |
| Two lists for one id | crates/mu-cli/tests/client.rs: two_lists_for_one_id | covered | pass | 3 |
| An id in upper case | crates/mu-cli/tests/layout.rs: an_id_in_upper_case | covered | pass | 3 |
| Two keys for one id | crates/mu-cli/tests/layout.rs: two_keys_for_one_id | covered | pass | 3 |
| A move keeps the table | crates/mu-tui/tests/arrange.rs: a_place_command_keeps_the_table | covered | pass | 3 |
| A hidden output keeps its table | crates/mu-tui/tests/update.rs: a_hidden_output_keeps_its_table | covered | pass | 3 |
| A table of no line | crates/mu-cli/tests/layout.rs: a_table_of_no_line | covered | pass | 3 |
| One output for all channels | crates/mu-cli/tests/client.rs: one_output_for_all_channels | covered | pass | 3 |
| The tables in the guide | none | missing | not-run | 3 |
| A table of the editor | crates/mu-cli/tests/layout.rs: a_table_of_the_editor | covered | pass | 3 |
| An unknown field of a table | crates/mu-cli/tests/layout.rs: an_unknown_field_of_a_table | covered | pass | 3 |
| The old field all_worlds | crates/mu-cli/tests/layout.rs: the_old_field_all_worlds | covered | pass | 3 |
| A table of no line has no part in a check | crates/mu-cli/tests/layout.rs: a_table_of_no_line_has_no_part_in_a_check | covered | pass | 3 |
| A table of no line takes no line | crates/mu-tui/tests/update.rs: a_table_of_no_line_takes_no_line | covered | pass | 3 |
| Thirty-two tables | crates/mu-config/tests/layout.rs: thirty_two_tables_are_not_too_many | covered | pass | 3 |
| Too many tables | crates/mu-config/tests/layout.rs: too_many_tables | covered | pass | 3 |
| An empty list of worlds | crates/mu-cli/tests/layout.rs: an_empty_list_of_worlds | covered | pass | 3 |
| A game name with no wildcard | crates/mu-config/tests/layout.rs: a_game_name_with_no_wildcard | covered | pass | 3 |
| An empty pattern | crates/mu-config/tests/layout.rs: an_empty_pattern | covered | pass | 3 |
| A character that no world id holds | crates/mu-cli/tests/layout.rs: a_character_that_no_world_id_holds | covered | pass | 3 |
| A list of worlds at both limits | crates/mu-config/tests/layout.rs: a_list_of_worlds_at_both_limits | covered | pass | 3 |
| A list of 33 worlds | crates/mu-config/tests/layout.rs: a_list_of_33_worlds | covered | pass | 3 |
| A pattern of 130 characters | crates/mu-config/tests/layout.rs: a_pattern_of_130_characters | covered | pass | 3 |
| A pattern in upper case | crates/mu-cli/tests/layout.rs: a_pattern_in_upper_case | covered | pass | 3 |
| One text pane with a group | crates/mu-tui/tests/update.rs: one_text_pane_with_a_group | covered | pass | 3 |
| A notice of the client | crates/mu-model/tests/seen.rs: a_notice_keys_no_tab | covered | pass | 3 |
| One person in two worlds | crates/mu-model/tests/seen.rs: a_tab_of_an_output_with_worlds_names_its_world | covered | pass | 3 |
| The same rename in two layouts | crates/mu-model/tests/rename.rs: the_same_rename_in_a_second_layout_joins_the_shared_pane | covered | pass | 3 |
| Esc after the block joined | crates/mu-model/tests/rename.rs: an_edit_with_no_save_leaves_the_shared_pane_that_it_joined | covered | pass | 3 |
| A layout with main | crates/mu-model/tests/snapshot.rs: a_layout_with_main | covered | pass | 3 |
| A layout with no main | crates/mu-model/tests/snapshot.rs: a_layout_with_no_main | covered | pass | 3 |
| No world and a layout with no main | crates/mu-model/tests/snapshot.rs: no_world_and_a_layout_with_no_main | covered | pass | 3 |
| A hide of main moves the pane of the world | crates/mu-model/tests/snapshot.rs: a_hide_of_main_moves_the_pane_of_the_world | covered | pass | 3 |
| A move of the focus to a world with no main | crates/mu-model/tests/snapshot.rs: a_move_of_the_focus_to_a_world_with_no_main | covered | pass | 3 |
| A new block in front of the stack | crates/mu-model/tests/snapshot.rs: a_new_block_in_front_of_the_stack | covered | pass | 3 |
| Each command after a change of the layout | crates/mu-model/tests/seen.rs: each_layout_command_stops_after_a_change_of_the_layout | covered | pass | 3 |
| Each command after a move of the focus | crates/mu-model/tests/seen.rs: each_layout_command_stops_after_a_move_of_the_focus | covered | pass | 3 |
| A typed command after a change of the layout | crates/mu-model/tests/seen.rs: a_typed_layout_command_stays_in_the_editor | covered | pass | 3 |
| A bad argument after a change of the layout | crates/mu-model/tests/seen.rs: each_layout_command_stops_after_a_change_of_the_layout | covered | pass | 3 |
| A layout of the device after a change of the layout | crates/mu-model/tests/seen.rs: a_layout_of_the_device_needs_no_shown_layout | covered | pass | 3 |
| The layout is the shown one | crates/mu-model/tests/seen.rs: a_line_and_an_unseen_mark_stop_no_layout_command | covered | pass | 3 |
| The shown layout came back | crates/mu-model/tests/seen.rs: a_layout_that_came_back_stops_no_command | covered | pass | 3 |
| A command that only prints | crates/mu-model/tests/seen.rs: a_command_that_prints_needs_no_shown_layout | covered | pass | 3 |
| Above the editor | crates/mu-tui/tests/app.rs: the_menu_sits_above_the_editor | covered | pass | 3 |
| A short screen | crates/mu-tui/tests/app.rs: the_menu_on_a_short_screen | covered | pass | 3 |
| A narrow screen | crates/mu-tui/tests/app.rs: the_menu_on_a_narrow_screen | covered | pass | 3 |
| The default segments | crates/mu-cli/tests/client.rs: the_default_segments | covered | pass | 3 |
| A narrow terminal | crates/mu-tui/tests/app.rs: a_narrow_statusline | covered | pass | 3 |
| The typed count | crates/mu-tui/tests/app.rs: the_typed_count | covered | pass | 3 |
| The state after a disconnect | crates/mu-cli/tests/client.rs: the_state_after_a_disconnect | covered | pass | 3 |
| The idle time after a send | crates/mu-cli/tests/client.rs: the_idle_time_after_a_send | covered | pass | 3 |
| The connected time | crates/mu-cli/tests/client.rs: the_connected_time | covered | pass | 3 |
| No connected time while disconnected | crates/mu-tui/tests/app.rs: no_connected_time_while_disconnected | covered | pass | 3 |
| Names that run as a command | crates/mu-tui/tests/app.rs: undo_is_no_completion | covered | pass | 3 |
| The values of a world argument | crates/mu-tui/tests/app.rs: shift_tab_shows_the_next_match | covered | pass | 3 |
| The values of a block argument | crates/mu-tui/tests/app.rs: tab_completes_a_block_id | covered | pass | 3 |
| A whole name ranks first | crates/mu-tui/tests/app.rs: tab_takes_a_whole_name_first | covered | pass | 3 |
| A prefix ranks first | crates/mu-tui/tests/app.rs: a_prefix_ranks_first_in_the_menu | covered | pass | 3 |
| No loose match of a name | crates/mu-tui/tests/app.rs: no_loose_match_of_a_name | covered | pass | 3 |
| A layout file in use | crates/mu-cli/tests/config_store.rs: a_layout_file_in_use | covered | pass | 3 |
| A bad layout file at start | crates/mu-cli/tests/config_store.rs: a_bad_layout_file_at_start | covered | pass | 3 |
| A file with a built-in name | crates/mu-cli/tests/config_store.rs: a_file_with_a_built_in_name | covered | pass | 3 |
| An unknown field of a layout file | crates/mu-cli/tests/config_store.rs: an_unknown_field_of_a_layout_file | covered | pass | 3 |
| A save with a key | crates/mu-cli/tests/layout.rs: a_save_with_a_key_sets_the_entry_in_one_call | covered | pass | 3 |
| A save with a key and no device | crates/mu-cli/tests/layout.rs: a_save_with_a_key_and_no_device_is_refused | covered | pass | 3 |
| A device adds an entry | crates/mu-cli/tests/config_store.rs: a_device_adds_an_entry | covered | pass | 3 |
| A device replaces an entry | crates/mu-cli/tests/config_store.rs: a_device_replaces_an_entry | covered | pass | 3 |
| An entry for a world that the server does not have | crates/mu-cli/tests/config_store.rs: an_entry_for_a_world_that_the_server_does_not_have | covered | pass | 3 |
| A change to the layout file of an entry changes the revision | crates/mu-cli/tests/config_store.rs: a_change_to_the_layout_file_of_an_entry_changes_the_revision | covered | pass | 3 |
| A key with two slashes | crates/mu-cli/tests/config_store.rs: a_key_with_two_slashes | covered | pass | 3 |
| An entry with a layout that does not exist | crates/mu-cli/tests/config_store.rs: an_entry_with_a_layout_that_does_not_exist | covered | pass | 3 |
| An edit of the built-in layout of one world | crates/mu-cli/tests/layout.rs: an_edit_of_the_built_in_layout_of_one_world | covered | pass | 3 |
| A use for one world | crates/mu-cli/tests/layout.rs: a_use_for_one_world | covered | pass | 3 |
| A use for a game | crates/mu-cli/tests/layout.rs: a_use_for_a_game | covered | pass | 3 |
| Forget the layout of a world | crates/mu-cli/tests/layout.rs: forget_the_layout_of_a_world | covered | pass | 3 |
| Forget an entry that is not there | crates/mu-cli/tests/layout.rs: forget_of_an_entry_that_is_not_there_fails | covered | pass | 3 |
| Forget an entry that is not there, in each form of the file | crates/mu-server/tests/store.rs: a_removal_of_a_missing_entry_is_refused_for_each_form_of_the_file | covered | pass | 3 |
| A use with a bad world id | crates/mu-cli/tests/layout.rs: a_use_with_a_bad_world_id | covered | pass | 3 |
| Each kind of change | crates/mu-cli/tests/world_reload.rs: each_kind_of_change_prints_once | covered | pass | 3 |
| A change is listed once | crates/mu-cli/tests/world_reload.rs: each_kind_of_change_prints_once | covered | pass | 3 |
| A comment is no change | crates/mu-cli/tests/world_reload.rs: a_comment_is_no_change | covered | pass | 3 |
| A changed script | crates/mu-cli/tests/world_reload.rs: a_changed_script | covered | pass | 3 |
| A script and a field | crates/mu-cli/tests/world_reload.rs: a_script_and_a_field | covered | pass | 3 |
| A connected world with a new host and port | crates/mu-cli/tests/world_reload.rs: a_connected_world_with_a_new_host_and_port | covered | pass | 3 |
| A connected world with a new port and a new line break | crates/mu-cli/tests/world_reload.rs: a_connected_world_with_a_new_port_and_a_new_line_break | covered | pass | 3 |
| A disconnected world with a new port | crates/mu-cli/tests/world_reload.rs: a_disconnected_world_with_a_new_port | covered | pass | 3 |
| Every field that can wait | crates/mu-cli/tests/world_reload.rs: each_field_that_can_wait | covered | pass | 3 |
| A world that waits to reconnect | crates/mu-cli/tests/world_reload.rs: a_world_that_waits_to_reconnect_with_a_new_port | covered | pass | 3 |
| A world that is connecting | crates/mu-cli/tests/world_reload.rs: a_connecting_world_with_a_new_port | covered | pass | 3 |
| The renames come back | crates/mu-cli/tests/config_store.rs: the_renames_come_back | covered | pass | 3 |
| A bad id | crates/mu-cli/tests/config_store.rs: a_bad_id | covered | pass | 3 |
| A server restart | crates/mu-cli/tests/config_store.rs: a_server_restart | covered | pass | 3 |
| The limit of one save | crates/mu-cli/tests/config_store.rs: the_limit_of_one_save | covered | pass | 3 |
| The oldest step goes | crates/mu-cli/tests/config_store.rs: the_oldest_step_goes | covered | pass | 3 |
| Rename from the shell | crates/mu-cli/tests/layout.rs: rename_from_the_shell | covered | pass | 3 |
| A taken name | crates/mu-cli/tests/layout.rs: a_rename_to_a_taken_name | covered | pass | 3 |
| Describe gives each block | crates/mu-cli/tests/layout.rs: describe_gives_each_block | covered | pass | 3 |
| Describe of an unknown layout | crates/mu-cli/tests/layout.rs: describe_of_an_unknown_layout | covered | pass | 3 |
| The data source of a table | crates/mu-cli/tests/layout.rs: the_data_source_of_a_table | covered | pass | 3 |
| A rename | crates/mu-server/tests/presence.rs: a_renamed_world_keeps_its_positions | covered | pass | 3 |
| The current world of two devices | crates/mu-server/tests/presence.rs: a_renamed_world_is_still_the_current_one | covered | pass | 3 |
| The title of the step | crates/mu-tui/tests/update.rs: the_title_of_the_step | covered | pass | 3 |
| Esc returns to the list | crates/mu-tui/tests/update.rs: esc_returns_to_the_list | covered | pass | 3 |
| Events of two worlds share one sequence | crates/mu-cli/tests/journal.rs: events_of_two_worlds_share_one_sequence | covered | pass | 3 |
| A test recomputes the chain | crates/mu-cli/tests/journal.rs: a_test_recomputes_the_chain | covered | pass | 3 |
| The keys of two worlds | crates/mu-cli/tests/journal.rs: the_keys_of_two_worlds | covered | pass | 3 |
| A key outlives a restart | crates/mu-cli/tests/journal.rs: a_key_outlives_a_restart | covered | pass | 3 |
| A read under the new id | crates/mu-core/src/journal/contract.rs: a_read_under_the_new_id | covered | pass | 3 |
| The old id starts again | crates/mu-core/src/journal/contract.rs: the_old_id_starts_again | covered | pass | 3 |
| An id with events is refused | crates/mu-core/src/journal/contract.rs: an_id_with_events_is_refused | covered | pass | 3 |
| An id with events is refused for a world with no event | crates/mu-core/src/journal/contract.rs: a_world_with_no_event_into_an_id_with_events_is_refused | covered | pass | 3 |
| An append under the new id | crates/mu-core/src/journal/contract.rs: an_append_under_the_new_id_after_a_rename | covered | pass | 3 |
| A world with no event | crates/mu-core/src/journal/contract.rs: a_world_with_no_event_renames | covered | pass | 3 |
| A rename outlives a reopen | crates/mu-core/src/journal/file.rs: a_rename_outlives_a_reopen | covered | pass | 3 |
| A rename changes no hash | crates/mu-cli/tests/world_rename.rs: a_rename_changes_no_hash | covered | pass | 3 |
| A text that is no name of a world | crates/mu-cli/tests/world_rename.rs: a_bad_id_is_a_usage_error | covered | pass | 3 |
| A world that the configuration does not hold | crates/mu-cli/tests/world_config.rs: a_world_that_the_configuration_does_not_hold | covered | pass | 3 |
| A block name that starts with a digit | crates/mu-cli/tests/layout.rs: a_block_name_that_starts_with_a_digit | covered | pass | 3 |
| A block name that an earlier line has | crates/mu-cli/tests/layout.rs: an_id_twice | covered | pass | 3 |
| A disabled rule that no built-in type holds | crates/mu-cli/tests/world_config.rs: a_global_disable_of_the_other_kind | covered | pass | 3 |
| A rename to a name that the journal knows | crates/mu-cli/tests/world_rename.rs: the_history_of_a_removed_world_is_refused | covered | pass | 3 |
| The help of the rename of a world | crates/mu-cli/tests/world_rename.rs: the_help_of_the_rename_of_a_world | covered | pass | 3 |
| The help of the verbs for a world and for a layout | crates/mu-cli/tests/cli.rs: the_help_of_the_world_and_layout_verbs | covered | pass | 3 |
| The help texts of the registry | crates/mu-tui/tests/keymap.rs: the_help_texts_of_the_registry | covered | pass | 3 |
| A block-rename with no new name | crates/mu-model/tests/commands.rs: a_block_rename_with_no_new_name | covered | pass | 3 |
| The time of an event | crates/mu-cli/src/backup_format.rs: the_time_is_a_string | covered | pass | 3 |
| A rename during a backup | crates/mu-server/src/backup.rs: a_rename_between_two_pages_keeps_the_first_name | covered | pass | 3 |
| The world of an event after a rename | crates/mu-cli/tests/journal_backup.rs: the_world_of_an_event_after_a_rename | covered | pass | 3 |
| A changed text | crates/mu-cli/tests/journal_backup.rs: a_changed_text_names_its_line | covered | pass | 3 |
| A backup that ends early | crates/mu-cli/tests/journal_backup.rs: a_backup_that_ends_early_fails | covered | pass | 3 |
| A later version | crates/mu-cli/tests/journal_backup.rs: a_later_version_names_line_1 | covered | pass | 3 |
| A line that is not JSON | crates/mu-cli/tests/journal_backup.rs: a_line_that_is_not_json_names_its_line | covered | pass | 3 |
| A version 2 line with no world key | crates/mu-cli/tests/journal_backup.rs: a_version_2_line_without_a_world_key_is_refused | covered | pass | 3 |
| A version 1 line with a world key | crates/mu-cli/tests/journal_backup.rs: a_version_1_line_with_a_world_key_is_refused | covered | pass | 3 |
| A key with two world ids | crates/mu-cli/tests/journal_backup.rs: a_key_with_two_world_ids_is_refused | covered | pass | 3 |
| A restore of a version 1 backup | crates/mu-cli/tests/journal_backup.rs: a_restore_of_a_version_1_backup | covered | pass | 3 |
| A backup of the restored journal has the version 2 | crates/mu-cli/tests/journal_backup.rs: a_backup_of_the_restored_journal_has_the_version_2 | covered | pass | 3 |
| A changed text in a version 1 backup | crates/mu-cli/tests/journal_backup.rs: a_changed_text_in_a_version_1_backup | covered | pass | 3 |
| A journal of the format 1 | crates/mu-cli/tests/journal_migration.rs: a_journal_of_the_format_1_opens | covered | pass | 3 |
| A journal of the format 2 | crates/mu-cli/tests/journal_migration.rs: a_journal_of_the_format_2 | covered | pass | 3 |
| The journal goes on after a migration | crates/mu-cli/tests/journal_migration.rs: the_journal_goes_on_after_a_migration | covered | pass | 3 |
| An empty journal of the format 1 | crates/mu-cli/tests/journal_migration.rs: an_empty_journal_of_the_format_1_opens | covered | pass | 3 |
| A journal of the format 3 | crates/mu-cli/tests/journal_migration.rs: a_journal_of_the_format_3 | covered | pass | 3 |
| A new file that lacks a line | crates/mu-core/src/journal/migrate.rs: a_new_file_that_lacks_a_line_fails_the_comparison | covered | pass | 3 |
| Hide the tabs | crates/mu-tui/tests/app.rs: hide_the_tabs | covered | pass | 3 |
| The editor stays | crates/mu-tui/tests/app.rs: the_editor_stays | covered | pass | 3 |
| Hide a second editor | crates/mu-tui/tests/app.rs: hide_a_second_editor | covered | pass | 3 |
| Resize the notices | crates/mu-tui/tests/app.rs: resize_the_notices | covered | pass | 3 |
| A size of the first block | crates/mu-tui/tests/app.rs: a_size_of_the_first_block | covered | pass | 3 |
| List the plan | crates/mu-tui/tests/app.rs: list_the_plan | covered | pass | 3 |
| The plan shows the quiet streams and the tables | crates/mu-tui/tests/update.rs: the_plan_shows_the_quiet_streams_and_the_tables | covered | pass | 3 |
| Insert in the middle | crates/mu-tui/tests/app.rs: insert_in_the_middle | covered | pass | 3 |
| Edit a line by its id | crates/mu-tui/tests/app.rs: edit_a_line_by_its_id | covered | pass | 3 |
| Delete a line that others need | crates/mu-tui/tests/app.rs: delete_a_line_that_others_need | covered | pass | 3 |
| A click on a title | crates/mu-tui/tests/app.rs: a_click_on_a_title | covered | pass | 3 |
| A click on a tab | crates/mu-tui/tests/update.rs: a_click_on_a_tab | covered | pass | 3 |
| pane-next leaves the tab | crates/mu-tui/tests/update.rs: pane_next_leaves_the_tab | covered | pass | 3 |
| Name the streams of a new pane | crates/mu-tui/tests/update.rs: name_the_streams_of_a_new_pane | covered | pass | 3 |
| Back to the default | crates/mu-tui/tests/update.rs: back_to_the_default_drops_the_table | covered | pass | 3 |
| An id with no output | crates/mu-tui/tests/update.rs: a_table_change_that_is_refused_changes_nothing | covered | pass | 3 |
| A mistyped id from the command line | crates/mu-cli/tests/layout.rs: a_mistyped_id_from_the_command_line | covered | pass | 3 |
| A refused change | crates/mu-tui/tests/update.rs: a_table_change_that_is_refused_changes_nothing | covered | pass | 3 |
| A bad pattern | crates/mu-tui/tests/update.rs: a_table_change_that_is_refused_changes_nothing | covered | pass | 3 |
| A list of worlds for main | crates/mu-tui/tests/update.rs: a_list_of_worlds_for_main | covered | pass | 3 |
| A bad world pattern | crates/mu-tui/tests/update.rs: a_bad_world_pattern | covered | pass | 3 |
| A list of worlds | crates/mu-tui/tests/update.rs: a_list_of_worlds | covered | pass | 3 |
| Every world by a word | crates/mu-tui/tests/update.rs: every_world_by_a_word | covered | pass | 3 |
| Back to the current world | crates/mu-tui/tests/update.rs: back_to_the_current_world | covered | pass | 3 |
| Worlds with no value | crates/mu-tui/tests/update.rs: worlds_with_no_value | covered | pass | 3 |
| Set and remove a group | crates/mu-tui/tests/update.rs: set_and_remove_a_group | covered | pass | 3 |
| A bad group | crates/mu-tui/tests/update.rs: a_bad_group | covered | pass | 3 |
| The row with no pick | crates/mu-tui/tests/arrange.rs: the_row_with_no_pick | covered | pass | 3 |
| The row of a pick | crates/mu-tui/tests/arrange.rs: the_row_of_a_pick | covered | pass | 3 |
| The row of a second block | crates/mu-tui/tests/arrange.rs: the_row_of_a_second_block | covered | pass | 3 |
| A removed movement letter | crates/mu-tui/tests/arrange.rs: a_removed_movement_letter | covered | pass | 3 |
| The anchors follow | crates/mu-model/tests/commands.rs: block_rename_moves_the_anchors | covered | pass | 3 |
| The table goes with the name | crates/mu-config/tests/rename.rs: the_table_goes_with_the_name | covered | pass | 3 |
| An editor | crates/mu-model/tests/commands.rs: block_rename_renames_an_editor | covered | pass | 3 |
| A hidden block | crates/mu-model/tests/commands.rs: block_rename_of_a_hidden_block_changes_nothing | covered | pass | 3 |
| A taken name | crates/mu-model/tests/commands.rs: a_bad_or_taken_name_renames_nothing | covered | pass | 3 |
| A word of the sentences | crates/mu-model/tests/commands.rs: a_bad_or_taken_name_renames_nothing | covered | pass | 3 |
| A main with worlds | crates/mu-model/tests/commands.rs: a_main_with_worlds_keeps_its_name | covered | pass | 3 |
| The same name | crates/mu-model/tests/commands.rs: the_same_name_saves_nothing | covered | pass | 3 |
| The same name that the player chose | crates/mu-model/tests/commands.rs: the_same_name_saves_nothing | covered | pass | 3 |
| Point a pane at the channels | crates/mu-tui/tests/arrange.rs: point_a_pane_at_the_channels | covered | pass | 3 |
| An empty text | crates/mu-tui/tests/arrange.rs: an_empty_text | covered | pass | 3 |
| An editor | crates/mu-tui/tests/arrange.rs: an_editor_shows_no_streams | covered | pass | 3 |
| A rule with a stream loads | crates/mu-cli/tests/world_config.rs: a_rule_with_a_stream_loads | covered | pass | 3 |
| An unknown field | crates/mu-cli/tests/world_config.rs: a_rule_with_an_unknown_field | covered | pass | 3 |
| A rule with no action | crates/mu-cli/tests/world_config.rs: a_rule_with_no_action | covered | pass | 3 |
| An action with no pattern | crates/mu-cli/tests/world_config.rs: an_action_with_no_pattern | covered | pass | 3 |
| A field id in a rule | crates/mu-cli/tests/world_config.rs: a_field_id_in_a_rule | covered | pass | 3 |
| A pattern that does not compile | crates/mu-cli/tests/world_config.rs: a_pattern_that_does_not_compile | covered | pass | 3 |
| A fixed stream that is not a name | crates/mu-cli/tests/world_config.rs: a_fixed_stream_that_is_not_a_name | covered | pass | 3 |
| A fixed stream in upper case | crates/mu-cli/tests/world_config.rs: a_fixed_stream_in_upper_case | covered | pass | 3 |
| An empty list of streams | crates/mu-cli/tests/world_config.rs: an_empty_list_of_streams | covered | pass | 3 |
| Too many streams | crates/mu-cli/tests/world_config.rs: too_many_streams | covered | pass | 3 |
| Lines out of range | crates/mu-cli/tests/world_config.rs: lines_out_of_range | covered | pass | 3 |
| Lines of zero | crates/mu-cli/tests/world_config.rs: lines_of_zero | covered | pass | 3 |
| Lines without until | crates/mu-cli/tests/world_config.rs: lines_without_until | covered | pass | 3 |
| A fixed stream names the notices | crates/mu-cli/tests/world_config.rs: a_list_of_streams_names_the_notices | covered | pass | 3 |
| A fixed stream names sent | crates/mu-cli/tests/world_config.rs: a_fixed_stream_names_sent | covered | pass | 3 |
| A fixed stream that starts with sent | crates/mu-cli/tests/world_config.rs: a_fixed_stream_that_starts_with_sent | covered | pass | 3 |
| A name that is a word of the sentences | crates/mu-cli/tests/world_config.rs: a_stream_name_that_is_a_word | covered | pass | 3 |
| The length of a name | crates/mu-cli/tests/world_config.rs: the_length_of_a_name | covered | pass | 3 |
| A word that the sentences no longer use | crates/mu-config/tests/stream.rs: the_words_of_the_old_sentences_are_names | covered | pass | 3 |
| An id with a dot and no quotes | crates/mu-cli/tests/world_config.rs: an_id_with_a_dot | covered | pass | 3 |
| An id with a dot in quotes | crates/mu-cli/tests/world_config.rs: an_id_with_a_dot | covered | pass | 3 |
| A rule in each layer | crates/mu-cli/tests/world_config.rs: a_rule_in_each_layer | covered | pass | 3 |
| The order of a file | crates/mu-cli/tests/world_config.rs: the_order_of_a_file | covered | pass | 3 |
| A rule that replaces an inherited rule | crates/mu-cli/tests/world_config.rs: a_rule_that_replaces_an_inherited_rule | covered | pass | 3 |
| A rule of a built-in type | crates/mu-core/src/world/resolve.rs: a_rule_of_a_built_in_type_is_last | covered | pass | 3 |
| A stop of a character rule | crates/mu-cli/tests/world_config.rs: a_stop_of_a_character_rule | covered | pass | 3 |
| The rules before a stop | crates/mu-cli/tests/world_config.rs: the_rules_before_a_stop | covered | pass | 3 |
| A stop with no stream | crates/mu-cli/tests/world_config.rs: a_stop_with_no_stream | covered | pass | 3 |
| A stop of false | crates/mu-cli/tests/world_config.rs: a_stop_of_false | covered | pass | 3 |
| A stop after a bad name | crates/mu-cli/tests/world_config.rs: a_stop_after_a_bad_name | covered | pass | 3 |
| A stop that is not a boolean | crates/mu-cli/tests/world_config.rs: a_stop_that_is_not_a_boolean | covered | pass | 3 |
| One world | crates/mu-cli/tests/search.rs: one_world | covered | pass | 3 |
| Each world | crates/mu-cli/tests/search.rs: each_world | covered | pass | 3 |
| An unknown world | crates/mu-cli/tests/search.rs: an_unknown_world | covered | pass | 3 |
| One script in each layer | crates/mu-cli/tests/world_input.rs: one_script_in_each_layer | covered | pass | 3 |
| Two scripts in one layer | crates/mu-cli/tests/world_input.rs: two_scripts_in_one_layer | covered | pass | 3 |
| A script that replaces the script of a type runs in its place | crates/mu-cli/tests/world_input.rs: a_script_that_replaces_the_script_of_a_type_runs_in_its_place | covered | pass | 3 |
| A drop ends the run | crates/mu-cli/tests/world_input.rs: a_drop_ends_the_run | covered | pass | 3 |
| A name that is the start of another name | crates/mu-cli/tests/world_input.rs: a_name_that_is_the_start_of_another_name | covered | pass | 3 |
| An endless loop in a call | crates/mu-cli/tests/world_input.rs: an_endless_loop_in_a_call | covered | pass | 3 |
| An endless loop inside pcall | crates/mu-cli/tests/world_input.rs: an_endless_loop_inside_pcall | covered | pass | 3 |
| A call under the limit | crates/mu-cli/tests/world_input.rs: a_call_under_the_limit | covered | pass | 3 |
| An endless loop at the load | crates/mu-cli/tests/world_input.rs: an_endless_loop_at_the_load | covered | pass | 3 |
| A loop on each side of the limit | crates/mu-cli/tests/world_input.rs: a_loop_on_each_side_of_the_limit | covered | pass | 3 |
| Two scripts on one line each have the whole limit | crates/mu-cli/tests/world_input.rs: two_scripts_on_one_line_each_have_the_whole_limit | covered | pass | 3 |
| A slow pattern | crates/mu-cli/tests/world_input.rs: a_slow_pattern | covered | pass | 3 |
| A warning is a script error | crates/mu-core/tests/scripts.rs: a_warning_is_a_script_error | covered | pass | 3 |
| An info line makes no event | crates/mu-core/tests/scripts.rs: an_info_line_makes_no_event | covered | pass | 3 |
| Each level in the dry run | crates/mu-cli/tests/world_input.rs: each_level_in_the_dry_run | covered | pass | 3 |
| A long text | crates/mu-cli/tests/world_input.rs: a_long_text | covered | pass | 3 |
| The scripts of a PennMUSH world | crates/mu-cli/tests/world_config.rs: the_scripts_of_a_pennmush_world | covered | pass | 3 |
| The scripts of a RhostMUSH world | crates/mu-cli/tests/world_config.rs: the_scripts_of_a_rhostmush_world | covered | pass | 3 |
| A game turns the page script off | crates/mu-cli/tests/world_input.rs: a_game_turns_the_page_script_off | covered | pass | 3 |
| A game replaces the emit script | crates/mu-cli/tests/world_input.rs: a_game_replaces_the_emit_script | covered | pass | 3 |
| A PennMUSH game replaces the emit script of TinyMUX | crates/mu-cli/tests/world_input.rs: a_pennmush_game_replaces_the_emit_script_of_tinymux | covered | pass | 3 |
| A row that names its world | crates/mu-tui/tests/time_divider.rs: a_row_that_names_its_world | covered | pass | 3 |
| A login name with a space | crates/mu-cli/tests/worlds.rs: the_login_name_is_no_name | covered | pass | 3 |
| The character part of the id | crates/mu-cli/tests/client.rs: the_own_character_is_no_match | covered | pass | 3 |
| The world and the kinds | crates/mu-tui/tests/search_view.rs: the_world_and_the_kinds | covered | pass | 3 |
| The time of a line | crates/mu-tui/tests/search_view.rs: the_time_of_a_line | covered | pass | 3 |
| The date follows the selection | crates/mu-tui/tests/search_view.rs: the_date_follows_the_selection | covered | pass | 3 |
| Two groups | crates/mu-tui/tests/search_view.rs: two_groups | covered | pass | 3 |
| One line | crates/mu-tui/tests/search_view.rs: one_line | covered | pass | 3 |
| The counts with a header and a footer | crates/mu-tui/tests/search_view.rs: a_header_and_a_footer | covered | pass | 3 |
| The default layout puts the tabs first | crates/mu-cli/tests/client.rs: the_default_layout_puts_the_tabs_first | covered | pass | 3 |
| Activity mark | crates/mu-tui/tests/app.rs: activity_mark | covered | pass | 3 |
| An anti-idle line gives no mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_gives_no_mark | covered | pass | 3 |
| An anti-idle line in an output of all worlds gives no mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_in_a_pane_of_all_the_worlds_gives_no_mark | covered | pass | 3 |
| The reply to an anti-idle line gives a mark | crates/mu-tui/tests/app.rs: the_reply_to_an_anti_idle_line_gives_a_mark | covered | pass | 3 |
| An anti-idle line keeps a mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_keeps_a_mark | covered | pass | 3 |
| A hidden echo gives no mark | crates/mu-tui/tests/app.rs: a_hidden_echo_gives_no_mark | covered | pass | 3 |
| A second screen | crates/mu-cli/tests/presence.rs: a_second_screen_loses_the_mark | covered | pass | 3 |
| A client that starts again | crates/mu-cli/tests/presence.rs: a_client_that_starts_again | covered | pass | 3 |
| Another block takes the name | crates/mu-tui/tests/app.rs: another_block_takes_the_name | covered | pass | 3 |
| The choice of the default pane | crates/mu-tui/tests/app.rs: the_choice_of_the_default_pane | covered | pass | 3 |
| Worlds from character files | crates/mu-cli/tests/world_config.rs: worlds_from_character_files | covered | pass | 3 |
| A character with no game | crates/mu-cli/tests/world_config.rs: character_with_no_game | covered | pass | 3 |
| A file name outside the id rule | crates/mu-cli/tests/world_config.rs: file_name_outside_the_id_rule | covered | pass | 3 |
| A stray file | crates/mu-cli/tests/world_config.rs: stray_file | covered | pass | 3 |
| A stray character file | crates/mu-cli/tests/world_config.rs: a_stray_character_file | covered | pass | 3 |
| A stray game file | crates/mu-cli/tests/world_config.rs: a_stray_game_file | covered | pass | 3 |
| A stray file under a character | crates/mu-cli/tests/world_config.rs: a_stray_file_under_a_character | covered | pass | 3 |
| A link to nothing | crates/mu-cli/tests/world_config.rs: link_to_nothing_is_an_error | covered | pass | 3 |
| Entries from each layer | crates/mu-cli/tests/world_config.rs: entries_from_each_layer | covered | pass | 3 |
| A layer disables an inherited rule | crates/mu-cli/tests/world_config.rs: layer_disables_an_inherited_rule | covered | pass | 3 |
| A layer replaces an inherited rule | crates/mu-cli/tests/world_config.rs: layer_replaces_an_inherited_rule | covered | pass | 3 |
| An entry with no id | crates/mu-cli/tests/world_config.rs: entry_with_no_id | covered | pass | 3 |
| A disable with no target | crates/mu-cli/tests/world_config.rs: disable_with_no_target | covered | pass | 3 |
| A layer disables an inherited script | crates/mu-cli/tests/world_input.rs: a_layer_disables_an_inherited_script | covered | pass | 3 |
| A layer replaces an inherited script | crates/mu-cli/tests/world_input.rs: a_layer_replaces_an_inherited_script | covered | pass | 3 |
| A rule of global.toml with the id of a built-in rule | crates/mu-core/src/world/resolve.rs: a_global_rule_replaces_a_built_in_rule | covered | pass | 3 |
| A game disables a rule that two layers hold | crates/mu-core/src/world/resolve.rs: a_game_disables_a_rule_of_two_layers | covered | pass | 3 |
| Sources of fields | crates/mu-cli/tests/world_config.rs: sources_of_fields | covered | pass | 3 |
| An unknown world | crates/mu-cli/tests/world_config.rs: unknown_world | covered | pass | 3 |
| A bad configuration stops the start | crates/mu-cli/tests/worlds.rs: bad_configuration_stops_the_start | covered | pass | 3 |
| A fake world with a configured id | crates/mu-cli/tests/worlds.rs: fake_world_with_a_configured_id | covered | pass | 3 |
| A script of each layer | crates/mu-cli/tests/world_config.rs: a_script_of_each_layer | covered | pass | 3 |
| A global script with no global file | crates/mu-cli/tests/world_input.rs: a_global_script_with_no_global_file | covered | pass | 3 |
| Files that are not Lua files | crates/mu-cli/tests/world_config.rs: files_that_are_not_lua_files | covered | pass | 3 |
| The edges of an id | crates/mu-cli/tests/world_config.rs: the_edges_of_an_id | covered | pass | 3 |
| A name that is not an id | crates/mu-cli/tests/world_config.rs: a_name_that_is_not_an_id | covered | pass | 3 |
| A Lua file in no layer directory | crates/mu-cli/tests/world_config.rs: a_lua_file_in_no_layer_directory | covered | pass | 3 |
| A Lua file of a layer that does not exist | crates/mu-cli/tests/world_config.rs: a_lua_file_of_a_layer_that_does_not_exist | covered | pass | 3 |
| A Lua file for a built-in type | crates/mu-cli/tests/world_config.rs: a_lua_file_for_a_built_in_type | covered | pass | 3 |
| The run order and the sources | crates/mu-cli/tests/world_config.rs: the_run_order_and_the_sources | covered | pass | 3 |
| A script of a built-in type | crates/mu-core/src/world/resolve.rs: a_script_of_a_built_in_type | covered | pass | 3 |
| A character disables the script of a built-in type | crates/mu-core/src/world/resolve.rs: a_character_disables_the_script_of_a_built_in_type | covered | pass | 3 |
| The shipped scripts of a built-in type | crates/mu-cli/tests/world_config.rs: the_shipped_scripts_of_a_built_in_type | covered | pass | 3 |
| A rule and a script with the same id | crates/mu-cli/tests/world_config.rs: a_rule_and_a_script_with_the_same_id | covered | pass | 3 |
| A rule id twice in one file | crates/mu-cli/tests/world_config.rs: id_twice_in_one_layer | covered | pass | 3 |
| A disable of the rule keeps the script | crates/mu-cli/tests/world_config.rs: a_disable_of_the_rule_keeps_the_script | covered | pass | 3 |
| An id of the other kind | crates/mu-cli/tests/world_config.rs: an_id_of_the_other_kind | covered | pass | 3 |
| A built-in script off for each world | crates/mu-cli/tests/world_input.rs: a_built_in_script_off_for_each_world | covered | pass | 3 |
| A world without the disabled script | crates/mu-cli/tests/world_config.rs: a_world_without_the_disabled_script | covered | pass | 3 |
| A script of the game with the disabled id | crates/mu-cli/tests/world_input.rs: a_game_script_with_the_disabled_id | covered | pass | 3 |
| A built-in rule off for each world | crates/mu-core/src/world/resolve.rs: the_global_layer_disables_a_built_in_rule | covered | pass | 3 |
| A rule of global.toml with the id that it disables | crates/mu-core/src/world/resolve.rs: a_global_disable_keeps_the_global_entry | covered | pass | 3 |
| A game disables the script again | crates/mu-cli/tests/world_config.rs: a_second_disable_of_a_built_in_script | covered | pass | 3 |
| An id of the other kind in global.toml | crates/mu-cli/tests/world_config.rs: a_global_disable_of_the_other_kind | covered | pass | 3 |
| An id that no built-in type holds | crates/mu-cli/tests/world_config.rs: a_global_disable_that_no_built_in_type_holds | covered | pass | 3 |
| The rules of three layers | crates/mu-cli/tests/world_config.rs: show_lists_the_rules_in_the_order_of_the_check | covered | pass | 3 |
| The rules of each type | crates/mu-cli/tests/world_config.rs: the_rules_of_each_type | covered | pass | 3 |
| A rule off for each world | crates/mu-cli/tests/world_config.rs: a_rule_off_for_each_world | covered | pass | 3 |
| A rule of the user with the id of a default | crates/mu-cli/tests/world_config.rs: a_rule_of_the_user_with_the_id_of_a_default | covered | pass | 3 |
| A rule of the user with stop | crates/mu-cli/tests/world_config.rs: a_rule_of_the_user_with_stop | covered | pass | 3 |
| A world on a new game | crates/mu-cli/tests/world_edit.rs: a_world_on_a_new_game | covered | pass | 3 |
| A world with no login | crates/mu-cli/tests/world_edit.rs: a_world_with_no_login | covered | pass | 3 |
| The new world joins the list | crates/mu-cli/tests/world_edit.rs: the_new_world_joins_the_list | covered | pass | 3 |
| A new game with TLS off | crates/mu-cli/tests/world_edit.rs: a_new_game_with_tls_off | covered | pass | 3 |
| Remove a disconnected world | crates/mu-cli/tests/world_edit.rs: remove_a_disconnected_world | covered | pass | 3 |
| Remove a connected world | crates/mu-cli/tests/world_edit.rs: remove_a_connected_world | covered | pass | 3 |
| Remove the last character of a game | crates/mu-cli/tests/world_edit.rs: remove_the_last_character_of_a_game | covered | pass | 3 |
| Remove a linked character file | crates/mu-cli/tests/world_edit.rs: remove_a_linked_character_file | covered | pass | 3 |
| A remove drops the notice of its file | crates/mu-server/tests/store.rs: a_remove_drops_the_notice_of_its_file | covered | pass | 3 |
| A bad port | crates/mu-cli/tests/world_edit.rs: a_bad_port_writes_nothing | covered | pass | 3 |
| A line break in the login name | crates/mu-cli/tests/world_edit.rs: a_line_break_in_the_login_name | covered | pass | 3 |
| A new game with no type | crates/mu-cli/tests/world_edit.rs: a_new_game_with_no_type_writes_nothing | covered | pass | 3 |
| A refused add makes no directory | crates/mu-cli/tests/world_edit.rs: a_refused_add_makes_no_directory | covered | pass | 3 |
| A file where a directory goes | crates/mu-cli/tests/world_edit.rs: a_file_where_a_directory_goes | covered | pass | 3 |
| A new game with no host | crates/mu-cli/tests/world_edit.rs: a_new_game_with_no_host_writes_nothing | covered | pass | 3 |
| An unknown type | crates/mu-cli/tests/world_edit.rs: an_unknown_type_writes_nothing | covered | pass | 3 |
| A bad global file | crates/mu-cli/tests/world_edit.rs: a_bad_global_file_writes_nothing | covered | pass | 3 |
| A bad id | crates/mu-cli/tests/world_edit.rs: a_bad_id_is_a_usage_error | covered | pass | 3 |
| A character file that exists | crates/mu-cli/tests/world_edit.rs: a_character_file_that_exists_is_refused | covered | pass | 3 |
| A character file in another case | crates/mu-cli/tests/world_edit.rs: a_character_file_in_another_case_is_refused | covered | pass | 3 |
| A fake world with the id | crates/mu-cli/tests/world_edit.rs: an_add_of_a_fake_world_is_refused | covered | pass | 3 |
| An unknown world | crates/mu-cli/tests/world_edit.rs: remove_an_unknown_world | covered | pass | 3 |
| A fake world | crates/mu-cli/tests/world_edit.rs: remove_a_fake_world | covered | pass | 3 |
| A directory at the character path | crates/mu-cli/tests/world_edit.rs: remove_a_directory_at_the_character_path | covered | pass | 3 |
| The API refuses a bad id | crates/mu-cli/tests/world_edit.rs: the_api_refuses_a_remove_of_a_bad_id | covered | pass | 3 |
| An add after a hand delete | crates/mu-cli/tests/world_edit.rs: an_add_after_a_hand_delete | covered | pass | 3 |
| An add over a connected world after a hand delete | crates/mu-cli/tests/world_edit.rs: an_add_over_a_connected_world_after_a_hand_delete | covered | pass | 3 |
| A remove after a hand delete | crates/mu-cli/tests/world_edit.rs: remove_a_world_after_a_hand_delete | covered | pass | 3 |
| An add after a remove of a connected world | crates/mu-cli/tests/world_edit.rs: an_add_after_a_remove_of_a_connected_world | covered | pass | 3 |
| An add with the same values after a remove of a connected world | crates/mu-cli/tests/world_edit.rs: an_add_with_the_same_values_after_a_remove_of_a_connected_world | covered | pass | 3 |
| An add with the same values after a reload of a connected world | crates/mu-cli/tests/world_edit.rs: an_add_with_the_same_values_after_a_reload_of_a_connected_world | covered | pass | 3 |
| A remove after a hand recreate of a world that waits for its disconnect | crates/mu-cli/tests/world_edit.rs: a_remove_after_a_hand_recreate_of_a_leaving_world | covered | pass | 3 |
| A new password | crates/mu-cli/tests/world_edit.rs: a_new_password | covered | pass | 3 |
| A password in a variable | crates/mu-cli/tests/world_edit.rs: a_password_in_a_variable | covered | pass | 3 |
| A world with no login | crates/mu-cli/tests/world_edit.rs: a_world_with_no_login_gets_no_password | covered | pass | 3 |
| A Keychain item of another world | crates/mu-cli/tests/world_edit.rs: a_keychain_item_of_another_world | covered | pass | 3 |
| The base file | crates/mu-cli/tests/world_import.rs: no_output_and_no_file_holds_a_password | covered | pass | 3 |
| Two characters of one server | crates/mu-cli/tests/world_import.rs: a_yes_pins_the_certificate_and_the_world_connects, no_output_and_no_file_holds_a_password | covered | pass | 3 |
| Another type | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 3 |
| Names that are no ids | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 3 |
| A long name and a name with no letter | crates/mu-core/src/import/beipmu/tests.rs: ids_at_the_limits | covered | pass | 3 |
| A server with no character | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 3 |
| A host that the import cannot use | crates/mu-core/src/import/beipmu/tests.rs: the_host_and_port_at_the_limits; crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 3 |
| Equal names of one server | crates/mu-core/src/import/beipmu/tests.rs: equal_names_of_one_server | covered | pass | 3 |
| A second import | crates/mu-cli/tests/world_import.rs: a_second_import_changes_nothing | covered | pass | 3 |
| A game that exists with its own settings | crates/mu-cli/tests/world_import.rs: a_game_that_exists_keeps_its_settings, a_tls_game_that_exists_asks_no_pin | covered | pass | 3 |
| A game that exists with another address | crates/mu-cli/tests/world_import.rs: a_game_that_exists_with_another_address_takes_no_world | covered | pass | 3 |
| Exclude | crates/mu-cli/tests/world_import.rs: an_excluded_world_is_not_added | covered | pass | 3 |
| Include and exclude | crates/mu-cli/tests/world_import.rs: include_and_exclude_choose_the_worlds | covered | pass | 3 |
| The case of a pattern | crates/mu-core/src/import/beipmu/tests.rs: the_filter_ignores_case | covered | pass | 3 |
| The ids stay | crates/mu-core/src/import/beipmu/tests.rs: the_filter_changes_no_id | covered | pass | 3 |
| A world that is left out | crates/mu-cli/tests/world_import.rs: a_world_that_is_left_out_is_not_named | covered | pass | 3 |
| A bad pattern | crates/mu-cli/tests/world_import.rs: a_bad_pattern_stops_before_the_file | covered | pass | 3 |
| A pattern that matches no world | crates/mu-cli/tests/world_import.rs: a_pattern_that_matches_nothing_warns | covered | pass | 3 |
| Every world left out | crates/mu-cli/tests/world_import.rs: a_filter_that_leaves_out_every_world_reaches_no_server | covered | pass | 3 |
| A dry run | crates/mu-cli/tests/world_import.rs: a_dry_run_shows_only_the_filtered_worlds | covered | pass | 3 |
| A match that fails | crates/mu-cli/tests/world_import.rs: a_failed_match_warns_once | covered | pass | 3 |
| A failed include | crates/mu-core/src/import/beipmu/tests.rs: a_match_past_the_limit_leaves_the_world_out | covered | pass | 3 |
| Rename the character part | crates/mu-cli/tests/world_rename.rs: rename_the_character_part | covered | pass | 3 |
| A renamed world with autoconnect connects | crates/mu-cli/tests/world_rename.rs: a_renamed_world_with_autoconnect_connects | covered | pass | 3 |
| The history follows the new id | crates/mu-cli/tests/world_rename.rs: the_history_follows_the_new_id | covered | pass | 3 |
| The history outlives a restart | crates/mu-cli/tests/world_rename.rs: the_history_outlives_a_restart | covered | pass | 3 |
| A new world with the old id starts with no history | crates/mu-cli/tests/world_rename.rs: a_new_world_with_the_old_id_has_no_history | covered | pass | 3 |
| A memory journal keeps the history | crates/mu-cli/tests/world_rename.rs: a_memory_journal_keeps_the_history | covered | pass | 3 |
| An unknown world | crates/mu-cli/tests/world_rename.rs: an_unknown_world_is_refused | covered | pass | 3 |
| A fake world | crates/mu-cli/tests/world_rename.rs: a_fake_world_is_refused | covered | pass | 3 |
| A linked character file | crates/mu-cli/tests/world_rename.rs: a_linked_character_file_is_refused | covered | pass | 3 |
| A linked game file | crates/mu-cli/tests/world_rename.rs: a_linked_game_file_is_refused | covered | pass | 3 |
| A linked scripts directory of the game | crates/mu-cli/tests/world_rename.rs: a_linked_game_scripts_directory_is_refused | covered | pass | 3 |
| A linked scripts directory | crates/mu-cli/tests/world_rename.rs: a_linked_scripts_directory_is_refused | covered | pass | 3 |
| The same id | crates/mu-cli/tests/world_rename.rs: the_same_id_is_refused | covered | pass | 3 |
| A world that exists | crates/mu-cli/tests/world_rename.rs: a_world_that_exists_is_refused | covered | pass | 3 |
| A file that waits for a reload | crates/mu-cli/tests/world_rename.rs: a_file_that_waits_for_a_reload_is_refused | covered | pass | 3 |
| Scripts at the new path | crates/mu-cli/tests/world_rename.rs: scripts_at_the_new_path_are_refused | covered | pass | 3 |
| The API refuses a bad id | crates/mu-cli/tests/world_rename.rs: the_api_refuses_a_bad_id | covered | pass | 3 |
| The history of a removed world | crates/mu-cli/tests/world_rename.rs: the_history_of_a_removed_world_is_refused | covered | pass | 3 |
| An old item that the server cannot delete | crates/mu-cli/tests/world_rename.rs: an_old_item_that_stays_is_a_notice | covered | pass | 3 |
| An open socket directory | crates/mu-cli/tests/world_rename.rs: an_open_socket_directory_is_refused | covered | pass | 3 |
| No server listens | crates/mu-cli/tests/world_rename.rs: no_server_listens | covered | pass | 3 |
| A bad id on the command line | crates/mu-cli/tests/world_rename.rs: a_bad_id_is_a_usage_error | covered | pass | 3 |
| A bad world id is refused | crates/mu-cli/tests/worlds.rs: bad_world_id_is_refused | covered | pass | 3 |
| Ids outside the rule | crates/mu-config/src/world_id.rs: ids_outside_the_rule | covered | pass | 3 |
| Ids inside the rule | crates/mu-config/src/world_id.rs: ids_inside_the_rule | covered | pass | 3 |
| A part of 65 characters | crates/mu-config/tests/names.rs: a_part_has_at_most_64_characters | covered | pass | 3 |
| The flag is hidden | crates/mu-cli/tests/worlds.rs: fake_world_flag_is_hidden | covered | pass | 3 |
| A missing password variable | crates/mu-cli/tests/worlds.rs: missing_password_variable | covered | pass | 3 |
| A fake world does not reconnect | crates/mu-cli/tests/worlds.rs: fake_world_does_not_reconnect | covered | pass | 3 |
| The fake world gets a joined line | crates/mu-cli/tests/worlds.rs: fake_world_gets_a_joined_line | covered | pass | 3 |
| A world that waits to reconnect | crates/mu-cli/tests/worlds.rs: list_worlds_shows_reconnecting | covered | pass | 3 |
| The line break of a world | crates/mu-cli/tests/worlds.rs: list_worlds_shows_the_line_break | covered | pass | 3 |
| The name commands of a world | crates/mu-cli/tests/worlds.rs: list_worlds_shows_the_name_commands | covered | pass | 3 |
| A configured world with a fake id | crates/mu-cli/tests/world_reload.rs: a_fake_world_stays | covered | pass | 3 |

### Not run

- The tables in the guide: No test reads the guide. The page holds the text, but a read of a document is no test of a scenario.

## Verification runs

- exit 0: `openspec validate id-and-name --strict` (round 3)
- exit 0: `cargo nextest run -p mu-config --locked` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked` (round 3)
- exit 0: `cargo nextest run -p mu-server --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked` (round 3)
- exit 0: `mise run test` (round 3)
- exit 0: `mise run lint:changes` (round 3)
- exit 0: `mise run check && mise run docs:check` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)help_lists_the_entries$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)a_block_argument_lists_the_ids_of_the_plan$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --locked --test presence -E 'test(/(^|::)a_renamed_world_keeps_its_positions$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --locked --test presence -E 'test(/(^|::)a_renamed_world_is_still_the_current_one$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)the_title_of_the_step$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)esc_returns_to_the_list$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal -E 'test(/(^|::)events_of_two_worlds_share_one_sequence$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal -E 'test(/(^|::)a_test_recomputes_the_chain$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal -E 'test(/(^|::)the_keys_of_two_worlds$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal -E 'test(/(^|::)a_key_outlives_a_restart$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)a_read_under_the_new_id$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)the_old_id_starts_again$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)an_id_with_events_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)a_world_with_no_event_into_an_id_with_events_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)an_append_under_the_new_id_after_a_rename$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)a_world_with_no_event_renames$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)a_rename_outlives_a_reopen$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)a_rename_changes_no_hash$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)a_bad_id_is_a_usage_error$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_world_that_the_configuration_does_not_hold$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)a_block_name_that_starts_with_a_digit$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)an_id_twice$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_global_disable_of_the_other_kind$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)the_history_of_a_removed_world_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)the_help_of_the_rename_of_a_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test cli -E 'test(/(^|::)the_help_of_the_world_and_layout_verbs$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test keymap -E 'test(/(^|::)the_help_texts_of_the_registry$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test commands -E 'test(/(^|::)a_block_rename_with_no_new_name$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)the_time_is_a_string$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)a_rename_between_two_pages_keeps_the_first_name$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_backup -E 'test(/(^|::)the_world_of_an_event_after_a_rename$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_backup -E 'test(/(^|::)a_changed_text_names_its_line$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_backup -E 'test(/(^|::)a_backup_that_ends_early_fails$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_backup -E 'test(/(^|::)a_later_version_names_line_1$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_backup -E 'test(/(^|::)a_line_that_is_not_json_names_its_line$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_backup -E 'test(/(^|::)a_version_2_line_without_a_world_key_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_backup -E 'test(/(^|::)a_version_1_line_with_a_world_key_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_backup -E 'test(/(^|::)a_key_with_two_world_ids_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_backup -E 'test(/(^|::)a_restore_of_a_version_1_backup$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_backup -E 'test(/(^|::)a_backup_of_the_restored_journal_has_the_version_2$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_backup -E 'test(/(^|::)a_changed_text_in_a_version_1_backup$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(/(^|::)a_journal_of_the_format_1_opens$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(/(^|::)a_journal_of_the_format_2$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(/(^|::)the_journal_goes_on_after_a_migration$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(/(^|::)an_empty_journal_of_the_format_1_opens$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_migration -E 'test(/(^|::)a_journal_of_the_format_3$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)a_new_file_that_lacks_a_line_fails_the_comparison$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)hide_the_tabs$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)the_editor_stays$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)hide_a_second_editor$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)resize_the_notices$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)a_size_of_the_first_block$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)list_the_plan$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)the_plan_shows_the_quiet_streams_and_the_tables$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)insert_in_the_middle$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)edit_a_line_by_its_id$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)delete_a_line_that_others_need$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)a_click_on_a_title$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)a_click_on_a_tab$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)pane_next_leaves_the_tab$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)name_the_streams_of_a_new_pane$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)back_to_the_default_drops_the_table$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)a_table_change_that_is_refused_changes_nothing$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)a_mistyped_id_from_the_command_line$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)a_list_of_worlds_for_main$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)a_bad_world_pattern$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)a_list_of_worlds$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)every_world_by_a_word$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)back_to_the_current_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)worlds_with_no_value$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)set_and_remove_a_group$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)a_bad_group$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test arrange -E 'test(/(^|::)the_row_with_no_pick$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test arrange -E 'test(/(^|::)the_row_of_a_pick$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test arrange -E 'test(/(^|::)the_row_of_a_second_block$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test arrange -E 'test(/(^|::)a_removed_movement_letter$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test commands -E 'test(/(^|::)block_rename_moves_the_anchors$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --locked --test rename -E 'test(/(^|::)the_table_goes_with_the_name$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test commands -E 'test(/(^|::)block_rename_renames_an_editor$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test commands -E 'test(/(^|::)block_rename_of_a_hidden_block_changes_nothing$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test commands -E 'test(/(^|::)a_bad_or_taken_name_renames_nothing$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test commands -E 'test(/(^|::)a_main_with_worlds_keeps_its_name$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test commands -E 'test(/(^|::)the_same_name_saves_nothing$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test arrange -E 'test(/(^|::)point_a_pane_at_the_channels$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test arrange -E 'test(/(^|::)an_empty_text$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test arrange -E 'test(/(^|::)an_editor_shows_no_streams$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_rule_with_a_stream_loads$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_rule_with_an_unknown_field$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_rule_with_no_action$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)an_action_with_no_pattern$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_field_id_in_a_rule$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_pattern_that_does_not_compile$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_fixed_stream_that_is_not_a_name$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_fixed_stream_in_upper_case$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)an_empty_list_of_streams$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)too_many_streams$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)lines_out_of_range$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)lines_of_zero$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)lines_without_until$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_list_of_streams_names_the_notices$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_fixed_stream_names_sent$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_fixed_stream_that_starts_with_sent$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_stream_name_that_is_a_word$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)the_length_of_a_name$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --locked --test stream -E 'test(/(^|::)the_words_of_the_old_sentences_are_names$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)an_id_with_a_dot$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_rule_in_each_layer$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)the_order_of_a_file$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_rule_that_replaces_an_inherited_rule$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)a_rule_of_a_built_in_type_is_last$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_stop_of_a_character_rule$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)the_rules_before_a_stop$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_stop_with_no_stream$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_stop_of_false$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_stop_after_a_bad_name$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_stop_that_is_not_a_boolean$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test search -E 'test(/(^|::)one_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test search -E 'test(/(^|::)each_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test search -E 'test(/(^|::)an_unknown_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)no_tabs$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)the_editor_alone$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)nine_outputs$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)one_output_shows_the_notices_too$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)an_output_for_the_notices$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)an_output_with_no_stream_yet$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)the_main_output_shows_no_echo$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)the_main_output_is_not_the_first_output_line$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)no_main_output$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)no_main_output_and_no_output_of_the_notices$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)a_second_main_output$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)a_second_screen_with_no_main$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)the_default_layout_keeps_main$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)the_table_of_main_with_all_worlds_in_a_layout_with_no_main$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)two_editors_keep_two_texts$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)enter_sends_the_editor_with_the_input_focus$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)one_text_for_each_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)a_second_editor_with_no_id$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)five_editors$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)an_id_in_a_later_line$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)an_id_that_is_a_word_of_the_sentences$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)the_length_of_an_id$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)an_unknown_block$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)a_block_twice$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)a_block_that_is_not_placed_yet$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)no_editor$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)no_output_for_the_notices$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)a_percent_out_of_range$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)too_many_lines$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --locked --test layout -E 'test(/(^|::)any_layout_reads_back$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)two_text_panes$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)one_text_pane_has_no_title_row$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)a_label_with_the_number$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)a_label_keeps_the_unseen_mark$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)the_game_and_the_character$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)braces$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)one_script_in_each_layer$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)two_scripts_in_one_layer$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)a_script_that_replaces_the_script_of_a_type_runs_in_its_place$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)a_drop_ends_the_run$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)a_name_that_is_the_start_of_another_name$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)an_endless_loop_in_a_call$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)an_endless_loop_inside_pcall$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)a_call_under_the_limit$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)an_endless_loop_at_the_load$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)a_loop_on_each_side_of_the_limit$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)two_scripts_on_one_line_each_have_the_whole_limit$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)a_slow_pattern$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked --test scripts -E 'test(/(^|::)a_warning_is_a_script_error$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked --test scripts -E 'test(/(^|::)an_info_line_makes_no_event$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)each_level_in_the_dry_run$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)a_long_text$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)the_scripts_of_a_pennmush_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)the_scripts_of_a_rhostmush_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)a_game_turns_the_page_script_off$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)a_game_replaces_the_emit_script$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)a_pennmush_game_replaces_the_emit_script_of_tinymux$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test time_divider -E 'test(/(^|::)a_row_that_names_its_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test worlds -E 'test(/(^|::)the_login_name_is_no_name$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)the_own_character_is_no_match$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test search_view -E 'test(/(^|::)the_world_and_the_kinds$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test search_view -E 'test(/(^|::)the_time_of_a_line$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test search_view -E 'test(/(^|::)the_date_follows_the_selection$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test search_view -E 'test(/(^|::)two_groups$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test search_view -E 'test(/(^|::)one_line$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test search_view -E 'test(/(^|::)a_header_and_a_footer$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)the_default_layout_puts_the_tabs_first$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)activity_mark$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)an_anti_idle_line_gives_no_mark$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)an_anti_idle_line_in_a_pane_of_all_the_worlds_gives_no_mark$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)the_reply_to_an_anti_idle_line_gives_a_mark$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)an_anti_idle_line_keeps_a_mark$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)a_hidden_echo_gives_no_mark$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test presence -E 'test(/(^|::)a_second_screen_loses_the_mark$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test presence -E 'test(/(^|::)a_client_that_starts_again$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)another_block_takes_the_name$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)the_choice_of_the_default_pane$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)worlds_from_character_files$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)character_with_no_game$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)file_name_outside_the_id_rule$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)stray_file$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_stray_character_file$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_stray_game_file$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_stray_file_under_a_character$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)link_to_nothing_is_an_error$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)entries_from_each_layer$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)layer_disables_an_inherited_rule$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)layer_replaces_an_inherited_rule$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)entry_with_no_id$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)disable_with_no_target$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)a_layer_disables_an_inherited_script$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)a_layer_replaces_an_inherited_script$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)a_global_rule_replaces_a_built_in_rule$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)a_game_disables_a_rule_of_two_layers$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)sources_of_fields$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)unknown_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test worlds -E 'test(/(^|::)bad_configuration_stops_the_start$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test worlds -E 'test(/(^|::)fake_world_with_a_configured_id$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_script_of_each_layer$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)a_global_script_with_no_global_file$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)files_that_are_not_lua_files$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)the_edges_of_an_id$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_name_that_is_not_an_id$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_lua_file_in_no_layer_directory$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_lua_file_of_a_layer_that_does_not_exist$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_lua_file_for_a_built_in_type$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)the_run_order_and_the_sources$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)a_script_of_a_built_in_type$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)a_character_disables_the_script_of_a_built_in_type$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)the_shipped_scripts_of_a_built_in_type$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_rule_and_a_script_with_the_same_id$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)id_twice_in_one_layer$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_disable_of_the_rule_keeps_the_script$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)an_id_of_the_other_kind$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)a_built_in_script_off_for_each_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_world_without_the_disabled_script$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)a_game_script_with_the_disabled_id$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)the_global_layer_disables_a_built_in_rule$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)a_global_disable_keeps_the_global_entry$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_second_disable_of_a_built_in_script$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_global_disable_that_no_built_in_type_holds$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)show_lists_the_rules_in_the_order_of_the_check$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)the_rules_of_each_type$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_rule_off_for_each_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_rule_of_the_user_with_the_id_of_a_default$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_rule_of_the_user_with_stop$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)a_world_on_a_new_game$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)a_world_with_no_login$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)the_new_world_joins_the_list$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)a_new_game_with_tls_off$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)remove_a_disconnected_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)remove_a_connected_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)remove_the_last_character_of_a_game$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)remove_a_linked_character_file$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --locked --test store -E 'test(/(^|::)a_remove_drops_the_notice_of_its_file$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)a_bad_port_writes_nothing$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)a_line_break_in_the_login_name$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)a_new_game_with_no_type_writes_nothing$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)a_refused_add_makes_no_directory$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)a_file_where_a_directory_goes$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)a_new_game_with_no_host_writes_nothing$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)an_unknown_type_writes_nothing$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)a_bad_global_file_writes_nothing$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)a_bad_id_is_a_usage_error$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)a_character_file_that_exists_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)a_character_file_in_another_case_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)an_add_of_a_fake_world_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)remove_an_unknown_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)remove_a_fake_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)remove_a_directory_at_the_character_path$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)the_api_refuses_a_remove_of_a_bad_id$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)an_add_after_a_hand_delete$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)an_add_over_a_connected_world_after_a_hand_delete$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)remove_a_world_after_a_hand_delete$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)an_add_after_a_remove_of_a_connected_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)an_add_with_the_same_values_after_a_remove_of_a_connected_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)an_add_with_the_same_values_after_a_reload_of_a_connected_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)a_remove_after_a_hand_recreate_of_a_leaving_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)a_new_password$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)a_password_in_a_variable$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)a_world_with_no_login_gets_no_password$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_edit -E 'test(/(^|::)a_keychain_item_of_another_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_import -E 'test(/(^|::)no_output_and_no_file_holds_a_password$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_import -E 'test(/(^|::)a_yes_pins_the_certificate_and_the_world_connects$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_import -E 'test(/(^|::)each_setting_of_a_server_and_a_character$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)ids_at_the_limits$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)the_host_and_port_at_the_limits$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)equal_names_of_one_server$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_import -E 'test(/(^|::)a_second_import_changes_nothing$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_import -E 'test(/(^|::)a_game_that_exists_keeps_its_settings$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_import -E 'test(/(^|::)a_tls_game_that_exists_asks_no_pin$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_import -E 'test(/(^|::)a_game_that_exists_with_another_address_takes_no_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_import -E 'test(/(^|::)an_excluded_world_is_not_added$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_import -E 'test(/(^|::)include_and_exclude_choose_the_worlds$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)the_filter_ignores_case$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)the_filter_changes_no_id$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_import -E 'test(/(^|::)a_world_that_is_left_out_is_not_named$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_import -E 'test(/(^|::)a_bad_pattern_stops_before_the_file$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_import -E 'test(/(^|::)a_pattern_that_matches_nothing_warns$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_import -E 'test(/(^|::)a_filter_that_leaves_out_every_world_reaches_no_server$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_import -E 'test(/(^|::)a_dry_run_shows_only_the_filtered_worlds$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_import -E 'test(/(^|::)a_failed_match_warns_once$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)a_match_past_the_limit_leaves_the_world_out$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)a_world_with_its_own_layout$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)the_focus_moves_to_a_world_with_no_entry$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)a_layout_for_a_game$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)the_world_entry_comes_before_the_game_entry$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)no_world_in_focus_takes_the_default_layout$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)a_world_keeps_its_text_across_a_change_of_layout$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)a_world_entry_of_the_global_layer_beats_the_layout_of_a_device$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)a_page_from_another_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)two_worlds_of_three$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)a_list_that_leaves_out_the_current_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)a_pattern_that_matches_no_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)patterns_of_all_worlds$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)the_main_output_of_all_worlds$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)the_id_all$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)the_scope_after_the_place$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)a_place_command_with_the_scope$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)two_worlds_in_one_pane$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)one_world_in_the_list$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)a_notice_in_an_output_of_all_the_worlds$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)a_notice_of_no_world_in_a_list_of_one_game$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)a_world_with_another_layout$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)two_lists_for_one_id$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)an_id_in_upper_case$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)two_keys_for_one_id$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test arrange -E 'test(/(^|::)a_place_command_keeps_the_table$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)a_hidden_output_keeps_its_table$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)a_table_of_no_line$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)one_output_for_all_channels$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)a_table_of_the_editor$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)an_unknown_field_of_a_table$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)the_old_field_all_worlds$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)a_table_of_no_line_has_no_part_in_a_check$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)a_table_of_no_line_takes_no_line$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --locked --test layout -E 'test(/(^|::)thirty_two_tables_are_not_too_many$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --locked --test layout -E 'test(/(^|::)too_many_tables$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)rename_the_character_part$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)a_renamed_world_with_autoconnect_connects$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)the_history_follows_the_new_id$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)the_history_outlives_a_restart$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)a_new_world_with_the_old_id_has_no_history$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)a_memory_journal_keeps_the_history$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)an_unknown_world_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)a_fake_world_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)a_linked_character_file_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)a_linked_game_file_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)a_linked_game_scripts_directory_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)a_linked_scripts_directory_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)the_same_id_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)a_world_that_exists_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)a_file_that_waits_for_a_reload_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)scripts_at_the_new_path_are_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)the_api_refuses_a_bad_id$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)an_old_item_that_stays_is_a_notice$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)an_open_socket_directory_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_rename -E 'test(/(^|::)no_server_listens$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test worlds -E 'test(/(^|::)bad_world_id_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)ids_outside_the_rule$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --locked -E '(kind(lib) | kind(bin)) & test(/(^|::)ids_inside_the_rule$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --locked --test names -E 'test(/(^|::)a_part_has_at_most_64_characters$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test worlds -E 'test(/(^|::)fake_world_flag_is_hidden$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test worlds -E 'test(/(^|::)missing_password_variable$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test worlds -E 'test(/(^|::)fake_world_does_not_reconnect$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test worlds -E 'test(/(^|::)fake_world_gets_a_joined_line$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test worlds -E 'test(/(^|::)list_worlds_shows_reconnecting$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test worlds -E 'test(/(^|::)list_worlds_shows_the_line_break$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test worlds -E 'test(/(^|::)list_worlds_shows_the_name_commands$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_reload -E 'test(/(^|::)a_fake_world_stays$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)an_empty_list_of_worlds$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --locked --test layout -E 'test(/(^|::)a_game_name_with_no_wildcard$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --locked --test layout -E 'test(/(^|::)an_empty_pattern$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)a_character_that_no_world_id_holds$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --locked --test layout -E 'test(/(^|::)a_list_of_worlds_at_both_limits$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --locked --test layout -E 'test(/(^|::)a_list_of_33_worlds$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --locked --test layout -E 'test(/(^|::)a_pattern_of_130_characters$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)a_pattern_in_upper_case$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)one_text_pane_with_a_group$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test seen -E 'test(/(^|::)a_notice_keys_no_tab$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test seen -E 'test(/(^|::)a_tab_of_an_output_with_worlds_names_its_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test rename -E 'test(/(^|::)the_same_rename_in_a_second_layout_joins_the_shared_pane$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test rename -E 'test(/(^|::)an_edit_with_no_save_leaves_the_shared_pane_that_it_joined$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test snapshot -E 'test(/(^|::)a_layout_with_main$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test snapshot -E 'test(/(^|::)a_layout_with_no_main$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test snapshot -E 'test(/(^|::)no_world_and_a_layout_with_no_main$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test snapshot -E 'test(/(^|::)a_hide_of_main_moves_the_pane_of_the_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test snapshot -E 'test(/(^|::)a_move_of_the_focus_to_a_world_with_no_main$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test snapshot -E 'test(/(^|::)a_new_block_in_front_of_the_stack$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test seen -E 'test(/(^|::)each_layout_command_stops_after_a_change_of_the_layout$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test seen -E 'test(/(^|::)each_layout_command_stops_after_a_move_of_the_focus$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test seen -E 'test(/(^|::)a_typed_layout_command_stays_in_the_editor$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test seen -E 'test(/(^|::)a_layout_of_the_device_needs_no_shown_layout$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test seen -E 'test(/(^|::)a_line_and_an_unseen_mark_stop_no_layout_command$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test seen -E 'test(/(^|::)a_layout_that_came_back_stops_no_command$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked --test seen -E 'test(/(^|::)a_command_that_prints_needs_no_shown_layout$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)the_menu_sits_above_the_editor$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)the_menu_on_a_short_screen$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)the_menu_on_a_narrow_screen$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)the_default_segments$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)a_narrow_statusline$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)the_typed_count$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)the_state_after_a_disconnect$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)the_idle_time_after_a_send$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)the_connected_time$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)no_connected_time_while_disconnected$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)undo_is_no_completion$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)shift_tab_shows_the_next_match$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)tab_completes_a_block_id$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)tab_takes_a_whole_name_first$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)a_prefix_ranks_first_in_the_menu$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked --test app -E 'test(/(^|::)no_loose_match_of_a_name$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test config_store -E 'test(/(^|::)a_layout_file_in_use$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test config_store -E 'test(/(^|::)a_bad_layout_file_at_start$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test config_store -E 'test(/(^|::)a_file_with_a_built_in_name$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test config_store -E 'test(/(^|::)an_unknown_field_of_a_layout_file$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)a_save_with_a_key_sets_the_entry_in_one_call$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)a_save_with_a_key_and_no_device_is_refused$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test config_store -E 'test(/(^|::)a_device_adds_an_entry$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test config_store -E 'test(/(^|::)a_device_replaces_an_entry$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test config_store -E 'test(/(^|::)an_entry_for_a_world_that_the_server_does_not_have$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test config_store -E 'test(/(^|::)a_change_to_the_layout_file_of_an_entry_changes_the_revision$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test config_store -E 'test(/(^|::)a_key_with_two_slashes$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test config_store -E 'test(/(^|::)an_entry_with_a_layout_that_does_not_exist$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)an_edit_of_the_built_in_layout_of_one_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)a_use_for_one_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)a_use_for_a_game$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)forget_the_layout_of_a_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)forget_of_an_entry_that_is_not_there_fails$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --locked --test store -E 'test(/(^|::)a_removal_of_a_missing_entry_is_refused_for_each_form_of_the_file$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)a_use_with_a_bad_world_id$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_reload -E 'test(/(^|::)each_kind_of_change_prints_once$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_reload -E 'test(/(^|::)a_comment_is_no_change$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_reload -E 'test(/(^|::)a_changed_script$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_reload -E 'test(/(^|::)a_script_and_a_field$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_reload -E 'test(/(^|::)a_connected_world_with_a_new_host_and_port$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_reload -E 'test(/(^|::)a_connected_world_with_a_new_port_and_a_new_line_break$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_reload -E 'test(/(^|::)a_disconnected_world_with_a_new_port$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_reload -E 'test(/(^|::)each_field_that_can_wait$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_reload -E 'test(/(^|::)a_world_that_waits_to_reconnect_with_a_new_port$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test world_reload -E 'test(/(^|::)a_connecting_world_with_a_new_port$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test config_store -E 'test(/(^|::)the_renames_come_back$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test config_store -E 'test(/(^|::)a_bad_id$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test config_store -E 'test(/(^|::)a_server_restart$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test config_store -E 'test(/(^|::)the_limit_of_one_save$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test config_store -E 'test(/(^|::)the_oldest_step_goes$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)rename_from_the_shell$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)a_rename_to_a_taken_name$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)describe_gives_each_block$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)describe_of_an_unknown_layout$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)the_data_source_of_a_table$/)'` (round 3)

## Dropped

None.

## Lens notes

- verify: Each other read check of tasks 3.1 to 3.6 holds.
- verify: The read check of guides/commands.md says that each block command takes the name of a block. The page shows it for block-hide, block-rename and block-size. The entry block-place takes a sentence that holds the block, as the registry does, so the check counts as held.
- verify: The read check of other-clients/atlantis.md speaks of an imported world, but mu has no import from Atlantis. The page gives the form of the name and the command mu world add with a name, so the check counts as held.
- verify: The ten MODIFIED blocks of this batch were compared with openspec/specs/client-layout/spec.md. Each one differs only by the rules of D3, and the code of these requirements changed only in error texts of D5.
- verify: The sentence of `A bad sentence makes its layout bad` asks for a line number in each notice. An error about the whole plan (no editor, no output of the notices, more than 32 lines) names none, and the scenarios of the same requirement ask for none in those cases. The sentence is the same on main, so this is not a defect of the change.
- verify: No test was found for the part `one more text while there is no current world` of `A layout can hold several editors`. No scenario names it, and crates/mu-tui/src/model/editors.rs holds the code. The text is the same on main.
- verify: The guide requirement cannot reach MET under the rules of this review: the project forbids a test that reads a page, and a read check is no test of a scenario. The base spec has the same requirement, and the archived review of output-tables also has its matrix row as missing.
- verify: The requirement "A place changes no table" says that a table of a name that no line places has no effect. A table of an unplaced `main` with `worlds` still makes the layout bad, as the scenario "The table of main with all worlds in a layout with no main" of the same delta asks. I read "no effect" as no effect on the lines, so the grade stays.
- verify: The dim prefix of a shared pane is in the code at crates/mu-tui/src/window.rs line 204. No scenario asks for a test of it, and I found none that checks the style of the prefix.
- verify: The read checks of tasks.md belong to batch 1, so this batch did not grade them.
- verify: The scenario "A notice of the client" gives the output main a list of worlds, and crates/mu-config/src/layout/table.rs refuses that. The same GIVEN is in openspec/specs/client-layout/spec.md, so this change did not make the conflict.
- verify: The four MODIFIED blocks of this batch differ from openspec/specs/client-layout/spec.md only by the word rules of D3.
- verify: The deltas of both requirements differ from openspec/specs/client-model/spec.md by one word each (id to name), and the id of the layout stays, as rule 2 of D3 says.
- verify: This batch read the code and the tests of its two requirements in crates/mu-model, and the new or changed assertions in mu-cli tests cli.rs, layout.rs, world_config.rs, world_rename.rs, in mu-model tests commands.rs and in mu-tui tests keymap.rs. It did not read the changed tests of crates/mu-server or crates/mu-cli/tests/server.rs. The read checks of tasks.md belong to batch 1.
- verify: The MODIFIED block of this requirement differs from openspec/specs/client-overlay/spec.md in one word: `whose id is 50 characters long` is now `whose name is 50 characters long`. The diff touches no file under crates/mu-tui/src, so the behavior is the one of main.
- verify: The Enforced path of I3 names only crates/mu-cli/src/world.rs, but the value names for the verbs under `mu layout` are in crates/mu-cli/src/layout_verb.rs. The invariant holds in both files, and its test reads the help of both groups of verbs, so this is no finding.
- verify: This batch did not judge the read checks of tasks.md, which belong to batch 1, and did not compare every row of D5 with the code.
- verify: The change edits no code and no test of the statusline. The delta changes two words, the world name in each requirement, and the rest equals the spec on main.
- verify: No test asserts the default of statusline.right on its own. No scenario names it, and RIGHT_DEFAULT in crates/mu-config/src/label.rs holds it.
- verify: The test no_connected_time_while_disconnected starts from a world with no connect event. The test a_disconnect_event_clears_the_connect_time in crates/mu-tui/tests/update.rs covers the clear after a connect.
- verify: The changed tests of the whole diff were read for false tests, and the search for an old id text in the sources found only real ids, identifiers, comments and test strings. The grades of the other requirements belong to the other batches.
- verify: No single test types `/world-switch be` and then presses Tab. Three tests together hold the scenario: the match of `be`, the Tab on a world value, and the Tab on a part of an argument.
- verify: The delta of this requirement differs from the requirement of openspec/specs only in `block ids`, which becomes `block names`, as D3 states.
- verify: This batch read the tests that the diff changes and searched the strings under crates/*/src for the word id. It did not compare each row of the table of D5 with the code. Batch 1 owns the read checks of the docs pages.
- verify: The first sentence of each of the ten requirements was compared with openspec/specs/config-store/spec.md at the head. Each differs only by the rules of D3.
- verify: The tests of a changed script rely on MU_SCRIPT_WATCH=off, which crates/mu-cli/tests/support/mod.rs sets for each test process, in place of the flag --script-watch off of the scenario.
- verify: No test holds the sentence that a removed world keeps its positions, and no scenario names it. By a read, no code of a world removal reaches the presence, so the sentence holds.
- verify: unlisted-edge: a client reports the old name while the rename has the world out of the engine. The record then holds no current world until the next report, as the requirement for an unknown current world states. The change does not touch this code.
- verify: The read checks of tasks.md belong to batch 1, so this batch did not judge them.
- verify: The MODIFIED block differs from the requirement in openspec/specs/entry-view/spec.md by one word only, `block ids` to `block names`, as rule 1 of D3 states. The code and the tests of the argument step did not change.
- verify: The four MODIFIED blocks of event-journal differ from openspec/specs/event-journal/spec.md only by the rules of D3. The one line of the journal code that the change touches, crates/mu-core/src/journal/file.rs:1320, holds the text of D5.
- verify: Batch 12 read only the tests of its four requirements, and the changed assertion in the_history_of_a_removed_world_is_refused. The other tests that the diff adds or changes prove the requirement of ids-and-names, which another batch grades. Batch 12 read no read check of tasks.md.
- verify: I3 names only crates/mu-cli/src/world.rs as its Enforced path. The words of the layout verbs are in crates/mu-cli/src/layout_verb.rs and those of the import in crates/mu-cli/src/world_import.rs. The test of I3 reads the help of all of them, so nothing is unguarded.
- verify: A search of the strings and of the help comments under crates/*/src at head found no text that says id for the name of a world, a block, a line rule or a script. The hits that remain are real ids, machine keys, identifiers and code comments.
- verify: This batch did not judge the read checks of tasks.md, which belong to batch 1.
- verify: The three MODIFIED blocks of this batch differ from openspec/specs/journal-backup/spec.md only by the rules of D3: `id` becomes `name` for a world, and the event id keeps its word.
- verify: The tests that hold these scenarios are in files that the diff does not change. The only code of the change for this batch is the description of `world` in the two JSON schemas and one error text of crates/mu-core/src/journal/file.rs.
- verify: The refusal of one world name with two keys is in crates/mu-core/src/journal/file.rs:1782. No scenario names it, and a search of the tests found none that reaches it. The change does not touch that code.
- verify: The delta blocks of both requirements differ from openspec/specs/journal-migration/spec.md only by 'world id' to 'world name', as D3 and word-changes.txt state.
- verify: The only changed line of the journal code is the error text at crates/mu-core/src/journal/file.rs:1320, which matches its row of D5. The code of the move and its tests are not in the diff.
- verify: The creation time in the sentence of 'The server moves an older journal file to the current format' has no test of its own, and no scenario names it. The code keeps it: no migration writes the meta row created_ms.
- verify: unlisted-edge: with `editor` on the first line, `/block-size editor max 5` changes that line and shows no notice, because `Layout::resize` lets `max` pass (crates/mu-config/src/layout/change.rs:431). The requirement can also be read as a rule for a size of the split alone. The code is older than this change.
- verify: unlisted-edge: `/plan-edit editor spawns below main` shows the column and the word of the bad sentence, but not the number of the line, when the player names the line by its block. The sentence does not parse, so no new plan exists for the rule about the bad line. The code is older than this change.
- verify: In the files that this batch read, the diff changes only texts. The texts of crates/mu-model/src/layouts.rs, crates/mu-model/src/commands.rs and crates/mu-config/src/layout/ agree with the table of D5.
- verify: This is batch 16, so it did not read the documents of the read checks. Batch 1 reads them.
- verify: The delta of this requirement changes one placeholder, `/output-set <id> show` to `/output-set <block> show`, by rule 3 of D3. crates/mu-tui/src/arrange.rs and its test file are not in the diff.
- verify: No test undoes an accepted text of arrange-show. The code puts one entry on the undo list for each accepted text, and no scenario of this requirement asks for the undo.
- verify: The six MODIFIED blocks of line-rules were compared with openspec/specs/line-rules/spec.md: they differ only by the word rules of D3.
- verify: The texts of D5 that these requirements produce, in rules.rs, stream.rs, step.rs, resolve.rs and check.rs, match the table.
- verify: The MODIFIED block of line-search differs from the requirement of openspec/specs only in one word, `id` to `name`, as D3 says. The diff touches neither the code nor the tests of this requirement.
- verify: This batch graded one requirement. It also read the changed tests of the diff and found no false test in them. The read checks of tasks.md belong to batch 1.
- verify: The three MODIFIED blocks differ from openspec/specs/lua-scripts/spec.md only by 'id' to 'name', as D3 states. The code that produces their behaviour did not change in this diff.
- verify: Batch 20 read no read check of tasks.md and graded no other requirement, because the other batches do that.
- verify: The change edits no code and no test of this requirement. The delta changes one word of the requirement, id to name, as D3 states.
- verify: The read checks of tasks.md belong to batch 1, so this batch did not read the documents.
- verify: The sentence that `mu world match --names` still prints the own name holds in the code: `NameFinder::line` does not filter `names`, only `NameFinder::event` does. No scenario states it, and a search of crates/mu-cli/tests found no test that gives the own name as the sender to `--names`.
- verify: The change edits no code and no test of this requirement. Its delta differs from openspec/specs/player-names/spec.md only by `id` to `name` in the SHALL sentence, as D3 states.
- verify: Both requirement blocks differ from openspec/specs/search-view/spec.md only by `the id of the world` to `the name of the world`, as rule 1 of D3 states. The change touches no file of the search view.
- verify: The read checks of tasks.md are left to batch 1.
- verify: Each of the three MODIFIED blocks differs from its requirement in openspec/specs/terminal-client/spec.md by one word, id to name, as D3 states. The scenarios are the same.
- verify: The change touches no source file and no test that these three requirements rest on. The tests that the diff adds or changes belong to the requirement of ids-and-names, which another batch grades, so this batch did not review them.
- verify: The read checks of tasks.md belong to batch 1, so this batch did not read them.
- verify: This is batch 26: the read checks of tasks.md and the requirement of ids-and-names belong to other batches.
- verify: I3 names crates/mu-cli/src/world.rs alone as its enforced path. The help texts of the layout verbs are in crates/mu-cli/src/layout_verb.rs and those of the import in crates/mu-cli/src/world_import.rs. Its test reads the help of all of them.
- verify: The three MODIFIED blocks differ from openspec/specs/world-config/spec.md only by the word rules of D3, and the resolver logic behind them is outside the changed lines, except the error text at resolve.rs line 445.
- verify: This batch checked the code against the D5 rows for resolve.rs and for the parts of world.rs that it read. The other rows of D5 belong to the requirement of ids-and-names in another batch.
- verify: unlisted-edge: a remove of a connected world after a hand delete of its character file and then `mu config reload` is refused with `no configured world has this name`, although the engine keeps the session. The spec sentence names a remove only after a hand delete, and the archived design of world-add limits it to a world of the applied set. This change does not touch that behavior.
- verify: The test remove_a_fake_world also passes without the check for a fake world, because delete_character refuses a world with no character file. The scenario still holds then, and the change does not touch the test.
- verify: The nine blocks differ from openspec/specs/world-editing/spec.md only in the words that D3 allows, as word-changes.txt lists.
- verify: The read checks of tasks.md belong to batch 1, so this batch did not read the documents.
- verify: The four MODIFIED blocks differ from openspec/specs/world-import/spec.md only by the word rules of D3, and the change edits no test of the import.
- verify: The two help texts of crates/mu-cli/src/world_import.rs, lines 52 and 56, hold the new words of the D5 table.
- verify: The seven MODIFIED blocks of this batch differ from openspec/specs/world-rename/spec.md only by the word rules of D3.
- verify: Batch 30 did not read the read checks of tasks.md, which belong to batch 1.
- verify: Scope: this batch compared the code with D3 and D5 for its own four requirements. It read the tests that the diff changes, and left the other rows of D5 and the read checks to the other batches.
- verify: crates/mu-cli/src/server.rs:466 turns `names.who.auto` off for a fake world. The type `tinymux` sets no `auto`, so each value of its `names` still reaches the fake world and the sentence holds. The change did not touch this code.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/ids-and-names/spec.md","Scenario: A block command with no argument"],"a notice holds `/block-rename needs the name of a block and a new name`"] | resolved | resolved in round 3 from fixed 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  | severity? should-fix 0.82 | The scenario runs /block-rename with no argument, but the arity check then answers `/block-rename needs a block name`. The text of the THEN shows only for one argument with no second word. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/ids-and-names/spec.md","Requirement: mu says name for a name that a person chose"],"Such a text SHALL NOT say `id` for one of these names."] | resolved | resolved in round 3 from fixed 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  | severity? should-fix 0.73 | pap-2: The help of ten verbs still prints `<ID>` for the name of a world or a block. clap makes the value name from the field `id`, and D5 changes only the doc comments. The search of task 4.1 does not find it.; ped-1: The error for a Lua file in no layer directory prints `<id>` four times for the name of a script. The table of D5 does not list it, and the pattern of task 4.1 does not find it. |
| R-3 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D5: Each text of mu that says \\"id\\" for a name gets new words"],"{new}: the journal holds the history of an earlier world with this name, so no \\u2026"] | resolved | resolved in round 3 from fixed 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | The D5 row for the refusal of a used name cuts the text before its second `id`. The rest of the error is `world can take the id`, and the search of task 4.1 does not match that line. |
| R-4 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-config/spec.md","Requirement: A script is a file in the directory of its layer"],"SHALL be the files `scripts/types/<name>/<name>.lua`, `scripts/games/<game>/<name>.lua`"] | resolved | resolved in round 3 from fixed 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | The new text gives the script path of a user type as `<name>/<name>.lua`. One placeholder now stands for the type and for the script, so the requirement says that the two names are equal. Its own scenario has `scripts/types/rp/t.lua`. |
| R-5 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Requirement: The layout files"],"A layout file SHALL be `clients/layouts/<name>.toml`, where the name follows the rule of a device name."] | resolved | resolved in round 3 from fixed 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | The requirement of the layout files uses `<name>` for the layout and for the block of a table. It then says that `mine.toml` can hold only the table `[outputs.mine]`. |
| R-6 | 1 | 3 | should-fix | in-change | next-change | ["artifact",["clarify.md","Q3: Does a person see an id?"],"A thing with no name, such as a surface, shows the short form."] | resolved | resolved in round 3 from fixed 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | D7 says that mu shows a name in each place and an id only on request. The owner also decided that a thing with no name shows the short form. D7 leaves that out with no reason, and the decision page takes its text from D7. |
| R-7 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D5: Each text of mu that says \\"id\\" for a name gets new words"],"the journal holds the history of an earlier world with this name, so no \\u2026"] | resolved | resolved in round 3 from fixed 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | The row of D5 for the refused rename stops at "so no …", but the cut tail is "world can take the id". An implementer who copies the row leaves an `id` in the error, and the pattern of task 4.1 does not match that line. |
| R-8 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["tasks.md","4. The whole change"],"rg -n -i 'world ids?\\\\b\|block ids?\\\\b\|this id\\\\b\|an id\\\\b\|the id of (a\|the\|its) (world\|block\|rule\|script\|output)'"] | resolved | resolved in round 3 from fixed 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | The design relies on the search of task 4.1 as the net for texts outside D5, but its pattern misses most forms that D5 itself holds: `its id`, `the new id`, `with the id`, `has the id`, `whose id`, `take the id`, `the id {}` and `<id>`. |
| R-9 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/ids-and-names/spec.md","Scenario: The help texts of the registry"],"no help text holds the word `id`"] | resolved | resolved in round 3 from fixed 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | The planned test of I1 reads only the help text field of an entry. The help and the notices also print the word of the argument kind, which is "block id" today, so the test passes with ` <block id>` still beside `block-hide` and `block-rename`. |
| R-10 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/ids-and-names/spec.md","Requirement: mu says name for a name that a person chose"],"In each help text, each notice and each error that mu prints, mu SHALL say `name`"] | resolved | resolved in round 3 from fixed 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | The requirement covers each help text, but only `mu world rename --help` has a test. The other help of `mu world`, `mu layout` and `mu world import` holds 18 lines with the old word. D5 counts 6 places of "The id of the world" in `world.rs`, and the file has 7. |
| R-11 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","Tasks"],"it runs the tests that hold the requirement today"] | resolved | resolved in round 3 from fixed 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | The tasks 2.1 to 2.4 cover scenarios whose tests are in another crate than the one that the task runs. For example, task 2.4 covers the verbs `mu world add` and `mu layout block-rename` and runs only `mu-server`, so its check proves none of these scenarios. |
| R-12 | 1 | 3 | should-fix | in-change | next-change | ["artifact",["design.md","D9: The order with other work"],"A MODIFIED block replaces the whole requirement, so the change that lands second must copy the requirement from the new `main`"] | resolved | resolved in round 3 from fixed 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  | severity? blocker 0.72 | Only task 1.1 compares the deltas with `main`, at the start of the work. A change that merges after that task and before the archive makes a MODIFIED block stale, and the archive then replaces the newer requirement. `openspec validate` does not compare the text. |
| R-13 | 1 | 3 | should-fix | in-change | next-change | ["artifact",["proposal.md","What Changes"],"The specs say \\"name\\" for these four names."] | resolved | resolved in round 3 from fixed 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | The requirement "DescribeLayout gives the panes of a layout" still says "its id" for the chosen name of a block, and its "its name" is the kind of the block. The change gives it no delta, and neither D3 nor D4 lists it as kept. |
| R-14 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D3: The words of the specs change by one table of rules"],"No requirement changes what mu does."] | resolved | resolved in round 3 from fixed 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | D3 states that no requirement changes what mu does. The new path `scripts/types/<name>/<name>.lua` uses one placeholder for the type and for the script, so it reads as a script that has the name of its type. The scenario below it uses `scripts/types/rp/t.lua`. |
| R-15 | 1 | 3 | should-fix | in-change | drift | ["artifact",["tasks.md","2. The texts of mu"],"Test the scenarios \\"A text that is no name of a world\\" and \\"The help of the rename of a world\\" in `crates/mu-cli/tests/world_rename.rs`"] | resolved | resolved in round 3 from fixed 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | Task 2.5 adds a CLI test for `world rename alpha/aria Alpha/Bryn`, but `a_bad_id_is_a_usage_error` already runs that exact command and checks exit status 2. |
| R-16 | 1 | 3 | should-fix | in-change | drift | ["artifact",["specs/ids-and-names/spec.md","Scenario: A block name that an earlier line has"],"holds the lines `editor`, `output as main above editor` and `output as main at right`"] | resolved | resolved in round 3 from fixed 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | The new test of "A block name that an earlier line has" repeats `an_id_twice`: the same three layout lines, the same `plan-show` run and `line 3`. Reuse names only the `bad_layout` helper. |
| R-17 | 1 | 3 | should-fix | in-change | drift | ["artifact",["tasks.md","2. The texts of mu"],"\\"A world that the configuration does not hold\\" and \\"A disabled rule that no built-in type holds\\" in `crates/mu-cli/tests/world_config.rs`"] | resolved | resolved in round 3 from fixed 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | The new test of "A disabled rule that no built-in type holds" repeats `a_global_disable_of_the_other_kind`, which already disables in `disable.rules` a name that no built-in rule has. |
| R-18 | 1 | 3 | should-fix | deviates-design | drift | ["path","docs/src/content/docs/decisions/surfaces.md",45] | resolved | resolved in round 3 from fixed 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  | scope? in-change 0.81; severity? suggestion 0.70 | The new page "Ids and names" states again who gives a surface its id and how device and surface id combine, which `decisions/surfaces.md` already holds. |
| R-19 | 1 | 3 | suggestion | in-change |  | ["path","openspec/specs/config-store/spec.md",614] | resolved | resolved in round 3 from fixed 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  | severity? should-fix 0.64 | The requirement of DescribeLayout still says `its id` for the name of a block. No delta changes it, and D3 and D4 do not list it as a text that stays. |
| R-20 | 1 | 3 | suggestion | in-change |  | ["artifact",["proposal.md","Choices that the owner notices"],"The command reference and the guides show `<world>`, `<block>` and `<name>` in place of `<id>`."] | resolved | resolved in round 3 from fixed 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  | severity? should-fix 0.85 | The proposal says that the command reference shows `<block>`. D5 makes the word of the argument `block name`, so the entry view shows `<block name>`, and the reference must agree with the registry. |
| R-21 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D5: Each text of mu that says \\"id\\" for a name gets new words"],"The id of the world, `<game>/<character>` (6 places)"] | resolved | resolved in round 3 from fixed 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  | severity? should-fix 0.67 | D5 counts six places of the help `The id of the world` in world.rs. The file has seven: lines 45, 52, 68, 84, 92, 100 and 112. |
| R-22 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D7: The form of an id, for the later changes"],"A name holds no upper-case letter, so a text is never both a name and an id."] | resolved | resolved in round 3 from fixed 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | D7 bases "a text is never both a name and an id" on "a name holds no upper-case letter". The name of a line rule is one of the four names of D2, and the loader checks no character of it, so `[rules.Chan]` loads. |
| R-23 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","3. Documentation"],"`docs/src/content/docs/architecture/server-and-clients.mdx`: a reader learns that a client names a world by its name."] | fixed | e6b4f38b724de64899297888d91017a74dd4f611 | 3 |  | severity? should-fix 0.67 | The page server-and-clients.mdx does not state that a client names a world by its name. Its one changed line says that RenameWorld gives a world a new name. No sentence says how a call or a client identifies a world, and the text of ListWorlds does not list the name. |
| R-24 | 3 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"Enforced: `crates/mu-cli/src/world.rs`. Test: `the_help_of_the_world_and_layout_verbs`"] | fixed | e6b4f38b724de64899297888d91017a74dd4f611 | 3 |  |  | I3 covers the help of `mu world` and of `mu layout`, but its Enforced path is only crates/mu-cli/src/world.rs. The help texts and the value names of `mu layout` are in crates/mu-cli/src/layout_verb.rs. The code and the test hold the invariant, and only the path is incomplete. |
| R-25 | 3 | 3 | blocker | beyond-scope | unmet-requirement | ["path","crates/mu-config/src/layout/change.rs",477] | deferred | ticket: https://github.com/mu-portal/mu-portal/issues/910; reason: The owner decided on 2026-12-26: the defect is older than this change, which edits words only, so its own bug issue holds the fix of /block-size main fill on the block of the first line. |  | operator override | severity? should-fix 0.61 | `/block-size main fill` on the block of the first line shows no notice. `Layout::fill` has no check for the first line, so it gives back the same layout, and `change_layout` drops an equal layout with no message. The code is older than this change, but the MODIFIED requirement states the notice. |
| R-26 | 3 | 3 | blocker | deviates-design | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Requirement: The tables of a layout are checked"],"if a table holds a field other than `show`, `omit` and `worlds`"] | deferred | ticket: https://github.com/mu-portal/mu-portal/issues/911; reason: The owner decided on 2026-12-26: the sentence is stale on main too and the code is right, so a later change adds the field group to the sentence of The tables of a layout are checked. |  | operator override | scope? in-change 0.78; severity? should-fix 0.73 | The rewritten requirement says that a table with a field other than show, omit and worlds makes the layout bad. mu takes the field group in a table, and another requirement of the same capability asks for that. The base spec has the same stale sentence, and this change writes it again. |
| R-27 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The guide of the layouts describes the tables"] | accepted | ticket: none; reason: The owner decided on 2026-12-26: the guide holds each text that the requirement states, and the project forbids a test that reads a documentation page, so no test can cover the scenario The tables in the guide. Issue 911 names the scenario for a later change. |  | operator override |  | the requirement 'The guide of the layouts describes the tables' is PARTIAL: The guide holds all that the requirement states: `[outputs.<block>]`, `quiet`, the four lines of `default` and a table that shows `sent`. But the scenario "The tables in the guide" has no test and no post-merge row. The project forbids a test that reads a page, so no code fix raises this grade. The operator can accept the gap, or a change can remove the requirement from the specs. |
| R-28 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The tables of a layout are checked"] | deferred | ticket: https://github.com/mu-portal/mu-portal/issues/911; reason: The owner decided on 2026-12-26: the sentence is stale on main too and the code is right, so a later change adds the field group to the sentence of The tables of a layout are checked. |  | operator override |  | the requirement 'The tables of a layout are checked' is PARTIAL: The sentence is: "A layout SHALL be bad [...] if a table holds a field other than `show`, `omit` and `worlds`". The input `[outputs.side]` with `group = "player"` holds another field, and mu takes the layout. Each scenario holds and has a test. The code is right by the requirements about `group`, so the sentence of the spec is what is wrong. See ver-1. |
| R-29 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The block commands hide and resize a block"] | deferred | ticket: https://github.com/mu-portal/mu-portal/issues/910; reason: The owner decided on 2026-12-26: the defect is older than this change, which edits words only, so its own bug issue holds the fix of /block-size main fill on the block of the first line. |  | operator override |  | the requirement 'The block commands hide and resize a block' is PARTIAL: Each of the five scenarios holds and has a test. The sentence "For the block of the first line, it SHALL change nothing, and SHALL show a notice that names the blocks beside it that take a size." also covers the size `fill`, which the sentence before it names. With `/block-size main fill` on the layout `default`, the layout does not change, but no notice shows. No test runs that input. The code is older than this change, which edits only words. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Changed-20261226-165645.760.yaml | 9f69a5493f91400d15b368b11a76bfaddd6f88ca | sha256:ac4ea3604a0c95624b3d5c3de71dec73a2bd9628427e10365d6d71f04a813a37 |
| crates/mu-cli/schemas/journal-backup-v1.schema.json | 4a18e012f76fa0b8ee8a0d090e4e0a8121de119f | sha256:6de797867c6077d46764e1cf1396b668ce448a616676ae70c78c9bac2ae6f13d |
| crates/mu-cli/schemas/journal-backup-v2.schema.json | 8df6ef16b22659398c54113d8c2f5c427e831eef | sha256:547be7377349d549a2f27353ef640cc14acce1dae23323ed835f2553c2b53cef |
| crates/mu-cli/src/layout_verb.rs | 6df7b340c516c1c81691e84971ea77518a99be3a | sha256:85fa7d94a128fdb0e5ebf4d86b4ea753dc4f902189ba1ba4a18f6fdfbf8d2153 |
| crates/mu-cli/src/restart.rs | 6b8e284e5581557c407f15c583c9928b1d000ce4 | sha256:c006024f944cb4b846fd5bc3910c5354321daf55f1ea1e66dcbc9d1d07a33ace |
| crates/mu-cli/src/server.rs | 69ad4f155b1acd5d2f5ff5ecac877b54fe1a42c3 | sha256:6d255e5baf4768555a912f0920ffdf4b8e57b79e622cfa17b0ed0257535beea5 |
| crates/mu-cli/src/world.rs | ee0a7f8ed9ec81c9199f4bff7d5b6afd49c1b544 | sha256:22f23974ff18b7340f091093381a73650529b66ee96371635f9d0d66182d04e5 |
| crates/mu-cli/src/world_import.rs | 3f3e9382ea13826caa499f45380405a97a147fa5 | sha256:2706d66f824ac322e503419f52df1b3d97e4497d5068af5438946a4c5d1c006a |
| crates/mu-cli/tests/cli.rs | 4822f5a0887726eb87faf8423b9f94460d5e5d77 | sha256:a8337fbc886efdd945907f0bb8dd5bf8344e3d3065121f928d3348557a12c3eb |
| crates/mu-cli/tests/layout.rs | c4d4f326680132e0e6fe6c48d28494455f85980a | sha256:933e52e1612fe0a6df423bb1ff61062a1339eb257bacae27c2a459cae9be1469 |
| crates/mu-cli/tests/server.rs | 1d66e422d09d9c7582367b8a74e3186815c2a99e | sha256:318d0adeb2037e5064b6a917c1eea8b88e89e0ef62a2d215acb95ac6c8f3569d |
| crates/mu-cli/tests/world_config.rs | 0d1b5af90e4baa5d846617a3d3ef220ca3445349 | sha256:ed4e4688c16fa9b73e1c2d3cbd695a7fc8a6f0957ecb079075c5d294374911e0 |
| crates/mu-cli/tests/world_rename.rs | 72febaff0ea8ff8463d89523bbf49a375cee35a3 | sha256:bc7646d72cc09061d057e3b04fe0707cd1f8595861b08678a804e93b359c8ced |
| crates/mu-config/src/layout/change.rs | a9d3e784532a7c975e706be884445d07f5c80fdd | sha256:5149ff362867967ca7c2f7a2e733891ea2d7305d979c010d3b1ee3b0326e39d7 |
| crates/mu-config/src/layout/mod.rs | ccb7ad5b5299933b316dfe538c6144b26b471c39 | sha256:3870afd06815a530adb347c5d4c4f7c1a14ce66f7c6bcf18b655ccbd1185aa2d |
| crates/mu-config/src/layout/step.rs | 2173888f628f336b1be94feddacadb7c26382c9e | sha256:986abfa34d6da6326b695dc0fc357a329ee0d31ec6b60f6bc23ad2f3d7d91f2a |
| crates/mu-config/src/layout/table.rs | adf9034aab354e3db5771dcaf8d78bce72c89d57 | sha256:4347682288196df9b82b14d06a1d9fb495de16abff24f08b07b8f1d084081ba0 |
| crates/mu-config/src/layout/tree.rs | 733a9e0301284836dafcbdfd1bb53fceb3e25f20 | sha256:f51201866fedcba11f4f5bcb0cfed0a056133209595f838d2ec9fbb871cdc2d2 |
| crates/mu-config/src/stream.rs | fab8f29026d615ca9a400bee410b668ef242373c | sha256:71f1e3093800f92e225b5072ad9f75b9699fad2facdd5ea00bd2075d76ce6098 |
| crates/mu-config/src/world_id.rs | 9b8408f4cf2052ad8765231f5b5019ab4e59147e | sha256:f05f3bbbee945b92d4ae07c05f692325a9a1b9455d2d827c5cc41cddbf5e8c6a |
| crates/mu-core/src/journal/file.rs | a4ed3534caef2d0d58f90f2b0fa57e536e6ed601 | sha256:43daf2437d7ddd6ea3c87b66d6c00e409ae2aa737bc29073e29cbff1dfecfa7f |
| crates/mu-core/src/rules.rs | 714a9e561b32cd1e4eb98c2614366920a7be49b3 | sha256:054e2ddff59d2faee6a829eed750767f96fc123706f76dc918a86146a1af4881 |
| crates/mu-core/src/world/check.rs | 32b4f1ea6c16fbae9a5e384f4585633f3fdafa88 | sha256:f06dc59de2a45581d6e2b7f185c4f34faa1cd677e5b2e0d73436a121ef1d4e80 |
| crates/mu-core/src/world/dir.rs | d9fdc434f506a23ac24c37fd58a1bf5a141083b6 | sha256:dac23ad7c43a283c083d6b560346a57f8bc02e2357fbabb5fd375f3ec383af62 |
| crates/mu-core/src/world/resolve.rs | b1ecff6a5129b0071b7c5f44fc1aa4307ac2238f | sha256:ba1904f829323ca35f2ce1c3ee0c91e311528ddf66329351daabf5bd5ccc9d57 |
| crates/mu-model/src/commands.rs | 51c2902a645abed545d4cbf3c3ac6ca4b98393cf | sha256:451f1aa25cc9e9e0fa235c22b2bc3c0f6cb2b5f55e47d516f8c818fc02676519 |
| crates/mu-model/src/key.rs | 5b8d96389006613b8ebcffad8fd3dce632e0d379 | sha256:b088ac13a59fa7a2f0104f459396e7728cb9e1a2247625265e333f1b0b3b4429 |
| crates/mu-model/src/layouts.rs | 547da077e67eca8cd8047f826a07313654baaebb | sha256:6d78d907f03892900ebd9187206218776f58aa468898d53658866332a5404fed |
| crates/mu-model/tests/commands.rs | 9ecc2af4fd176801d48e8bd0d1abce17634c1f51 | sha256:146a0a50cab3d2837ae07784f151360de5ab6c9974e7c90addc7e5095e89642f |
| crates/mu-server/src/host.rs | eeddfb2648e7e7dfc8af9d0fee2f460826d7dc16 | sha256:b516563be40cb2368bf8123bd515cd5319faae47e611ecfad1b32c4224e2ea04 |
| crates/mu-server/src/store.rs | 605055e4f77ae05c882180a948686499580b6489 | sha256:e72f7fe7f46007d49af70dc5643864ed8bd8095a2f41aa0c5376e133f723bbdc |
| crates/mu-server/src/store/rename.rs | 2b5fe5537199d58508d57527aed0c1e15559dd39 | sha256:deb7059453645a60755d257fa0fe26c1bc33ca2b902f978b4e4d72ad23726de2 |
| crates/mu-server/src/store/worlds.rs | 14f69a95911722b0df84b7d7be7efd73db1bd028 | sha256:ab296b559c4d79ba2ef766ac97461eff0b1d68aa9b872c46bfa11465be8e2d82 |
| crates/mu-server/tests/host.rs | 22b55ca5710b1b7d547c54946fe913e51a0f6857 | sha256:08d14674228a6fcfee94e2752474dd0a7d2eacb2020e9af4945f18fded99e782 |
| crates/mu-server/tests/store.rs | 4960066d5de94265916e5103830062ddc39e387e | sha256:f73eb7a798183340e5b204fa6915819a8af4ea58ac5d753f913dc65494e9cdaf |
| crates/mu-tui/tests/keymap.rs | 280c073d26ee36ade3d71772d535e816dabe12ff | sha256:dfc57c2d2544662d3d5fd52ef084a429b9cdec7a7d7dd210b3873d33380db5c3 |
| docs/src/content/docs/architecture/server-and-clients.mdx | 85270a129f9597cf146286ab274de68ab74f2db7 | sha256:f814cc062e88963d0040ea4f5c083032fdac3fb4cff3c1fc1e418a438500e26f |
| docs/src/content/docs/decisions/command-names.md | 35f4761648552727f8d3f2d5711f8842d43f23df | sha256:e20e3d436e95e47dc08b0c607b159889767b3c6926a4dcd1c552cc2d21b13775 |
| docs/src/content/docs/decisions/concurrent-worlds.md | 8745475b30f509fd169f5f366d66b059bc61c8d1 | sha256:1fccb74fc727345470a65e0d0aa804fb59c0b0719d53a2d987aea4d478e39f5b |
| docs/src/content/docs/decisions/configuration-ownership.md | aa31a4eed9bcb3c6670445a392b1c759d3af1fc1 | sha256:4058e80515253cdef84b4eb4308c1c3158bac806dfbaddb5c2b2f659c2d110ab |
| docs/src/content/docs/decisions/ids-and-names.md | 06eeab69891b3be65abb5a0970e82872d491b45f | sha256:1746837fab564e1440b6da022caf02c98745cf6950153e779cf62bbf210c3514 |
| docs/src/content/docs/decisions/journal-storage.md | f2a06ae1cca78d65dc04dde4f82353f40bf5bb48 | sha256:587bca1ccc7129e9582fd5f8a6ca847f0a6b7926785922af6e0fc6385679e5a2 |
| docs/src/content/docs/decisions/layout-model.md | 562d16cb26549db2ec0c408aa82fc89e131c8beb | sha256:a0add49620a206a5637ca01194fed4f5def315f6c2ac641566fa28fbeb082978 |
| docs/src/content/docs/decisions/world-type-profiles.md | 8a2901b7ad792139fd2e46a575ad973dd5aa0eeb | sha256:89cc3eff7a74da33c48dfc0e0d568943b8a72ca306bc72f13e23ce8e5596d1e0 |
| docs/src/content/docs/glossary.md | bc88fdf900e2344623ce910b347730502733153f | sha256:2c7d405043a851c63f1f0e6accca2ac79401cf0ca2ffae5878d15625eb635411 |
| docs/src/content/docs/guides/client.md | 7101cb731d92ce71555d00df6c1c4840ac354268 | sha256:2c3858e51cd8cc4ee875ee65e502d748972fabe5b059f8178a38d42e71a152fd |
| docs/src/content/docs/guides/commands.md | 9684cc7a23dfec5a873f2db147f155c218d6a65f | sha256:f877d6f12f334a25c6265a6ca9aa36d6298b6a6275d9b2c1d96389c7e4f22fe9 |
| docs/src/content/docs/guides/configuration.md | 8506fc8a27f0016d0500e15b7695bf69db9aebca | sha256:9211603bc9be58b9cc9b1b36a1912058fb8e6e6f86158cb3635240478020cafb |
| docs/src/content/docs/guides/journal-backup.md | 5ca86e7ffde58546a729f96e73b09d419af51001 | sha256:5681a6b5e0ed6bfe55f8303e148af2d55234924dc9e6f2031cc821edcec52502 |
| docs/src/content/docs/guides/layouts.md | a358f285a13afaaf4012af88f71967f2d65dd077 | sha256:bf83bbef5a3fc80462ec5401a65d68df9ec025108c7a87a2382d36a5804f2501 |
| docs/src/content/docs/guides/secrets.md | e44cc268d53ca3b6d95c8448f78cf7593ce54a8f | sha256:e536a27f39ece7f50ef20b044f49f8d3883f76608dcf9c757a231a66b57242e9 |
| docs/src/content/docs/other-clients/atlantis.md | 62bb0ca89f26388fab9a08e6f1e8470379ce809c | sha256:e498897ccee24e9f602f9f131270b1210377da54e3284b71e8c013274dbace54 |
| docs/src/content/docs/other-clients/tinyfugue.md | c610b9680d6f9243697e54276c97d9417c2c38f7 | sha256:7738347494d414a8acdf3e90d8568759e12fc7adb2a1c6d3e3f25f84e1b00916 |
| docs/src/content/docs/start/client.md | 666f404b582e8879985fbe3e8cb9c97422419fe2 | sha256:600b5790618ec793ee966b76dc60b42319dbdcdafaf3c024a293adb3d8755bdf |
| docs/src/content/docs/start/first-run.md | 227906d11032e51d87956fb1496b45081cbf2ff7 | sha256:9118a458c035484287b3cc411534690465d26e6cf4f26cb38b31de091b30bcf8 |
| docs/src/content/docs/start/first-world.md | d47e8938b1d4bb2b8c48349b0877420e8ece2592 | sha256:26e2cc18c02582896b97b3b5e455853327176c6cf1892936f7b5ffe1374ec879 |
| openspec/changes/id-and-name/.openspec.yaml | d995c08398f24d1dc11ad92011ddd58c2bb76d9b |  |
| openspec/changes/id-and-name/clarify.md | 1c7b2155a49dbe44893c9d77ee17b30b4ed5ead1 |  |
| openspec/changes/id-and-name/design.md | 7cfcbd523a1144399b2a738391cebbc9a5d7f00a |  |
| openspec/changes/id-and-name/explore.md | b9d79f8ba51c1a1b6aad33ff6e64199f7ceca1cd |  |
| openspec/changes/id-and-name/proposal.md | 191d81b4b7577a1a030d921b58d2be7ccfe6b7f9 |  |
| openspec/changes/id-and-name/specs/client-commands/spec.md | ecc811987e882cc317ad65dd4d946c748934d89c |  |
| openspec/changes/id-and-name/specs/client-layout/spec.md | 479041eb1b9c676b03d854e01ecfa7d202c9187d |  |
| openspec/changes/id-and-name/specs/client-model/spec.md | b5680bced2bdf163e60a993d5e3c477ebb7164da |  |
| openspec/changes/id-and-name/specs/client-overlay/spec.md | 96e2a5c1ed4ddbc628c0724fdc8b06141ae815e6 |  |
| openspec/changes/id-and-name/specs/client-statusline/spec.md | eb33e407a54e522dc703e8e27c218ce63c5b6569 |  |
| openspec/changes/id-and-name/specs/command-completion/spec.md | 9ce08f0faf1cb60ef4246c7d5575a79c1dfda581 |  |
| openspec/changes/id-and-name/specs/config-store/spec.md | 1de37350ae0cf9593f8a3515141df0a26b2adc15 |  |
| openspec/changes/id-and-name/specs/device-presence/spec.md | 47041a17bf73f857841beeee9822eb81d02fdfb9 |  |
| openspec/changes/id-and-name/specs/entry-view/spec.md | ae9435aca98dd1fcec3db15cee0190c1e95bcdbc |  |
| openspec/changes/id-and-name/specs/event-journal/spec.md | 943f305edc9a774d715e7044e3a5def0839e9cb8 |  |
| openspec/changes/id-and-name/specs/ids-and-names/spec.md | 9923202978c4635988a8b3ab843450c01fbe9863 |  |
| openspec/changes/id-and-name/specs/journal-backup/spec.md | 0b4bc91767fbc52c113c5db010f1d49347761246 |  |
| openspec/changes/id-and-name/specs/journal-migration/spec.md | 5f900183021b9a8dd5c0959aa18022d63cb08496 |  |
| openspec/changes/id-and-name/specs/layout-editing/spec.md | de041cb06e0d1217aa534318b036d34811a5c234 |  |
| openspec/changes/id-and-name/specs/line-rules/spec.md | 0f8583127fac90643584c695628c0b951cddc99d |  |
| openspec/changes/id-and-name/specs/line-search/spec.md | 9db4ec8986be19ce4d3da863a75e26a6b4359228 |  |
| openspec/changes/id-and-name/specs/lua-scripts/spec.md | 16734973914049fd5359abfb6d30f860703f779c |  |
| openspec/changes/id-and-name/specs/mux-commands/spec.md | 287902581fca84faf5be02db8b27d7d0975cf1bc |  |
| openspec/changes/id-and-name/specs/output-pane/spec.md | 280a9f3d76c72436693673dd40e00590ad0fae00 |  |
| openspec/changes/id-and-name/specs/player-names/spec.md | 2da2eae297524ef873b0cb15c67aeff3649e1908 |  |
| openspec/changes/id-and-name/specs/search-view/spec.md | 7f764d0f09077b18bcda0a8f951286a35e7f35f7 |  |
| openspec/changes/id-and-name/specs/terminal-client/spec.md | 96567796017a0efe3d8e51ae805db50d319418dc |  |
| openspec/changes/id-and-name/specs/world-config/spec.md | 5c8de7b53c799b4af48a635182c859998fcd8dd9 |  |
| openspec/changes/id-and-name/specs/world-editing/spec.md | 561de7900c7fee64bdb0d126b2c55eacb89cb9bc |  |
| openspec/changes/id-and-name/specs/world-import/spec.md | 953f82c4a25368cb39f1e5ba08c8c40961cdf2b5 |  |
| openspec/changes/id-and-name/specs/world-rename/spec.md | a81da4d6d26129c7ad98f2aabb04a8699b75e3c0 |  |
| openspec/changes/id-and-name/specs/world-sessions/spec.md | 664868d769a4f5b5edcdc7d06f8bf6becad0f8cd |  |
| openspec/changes/id-and-name/tasks.md | sha256:8133bab0d76260197137d7a3c0080056ac30fec87f5f62bc8ce21c461d4fd35a |  |
| openspec/changes/id-and-name/word-changes.txt | 95088d4fa4a5af073a79f1ef8356beebe31928af |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-26)

Verdict approve at head 26b8661d97298c1e26c486d4d29cb6374bd4e8d3.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
