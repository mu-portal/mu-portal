---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-21T03:06:31+00:00
head: 1a6eea9bfb311b0aa5a83efcb87e4657b1ac942a
round: 3
next_id: 22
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
| R-15 | verify | blocker | in-change | The read check of task 7.1 on glossary.md does not hold: the entry tab defines a tab only as a name on the title row of a pane, so a reader does not learn that each world of the tabs block on the top row is a tab, which clarify Q2 names as one of the rows where a tab shows. | tasks.md > 7. Docs — "Verify by a read of `docs/src/content/docs/glossary.md`: a reader learns what a tab is in each row where it shows." | In the entry tab of glossary.md, say that a tab is a clickable name of a row: each world of the block `tabs` on the top row, each block of a stack and each tab of an output with a group, and keep the sentences on the title row for the last two. |  | severity? should-fix 0.80 | unmet-requirement |
| R-16 | verify | blocker | in-change | the_two_sides_of_a_talk waits only for the tab Bob in the title row. The first line alone makes that tab, because the second line has the same key and does not change the title. The test then asserts that the tab holds the second line too, with no wait for it. ScriptedGame sends each line as its own write, and server.rs pushes each event to its tab when it arrives. So this order fails with correct code: the server sends event 1, the client draws the tab Bob, the test types /tab-next, the client draws 'all [Bob]' with line 1 only, and the test reads the rows before event 2 reaches the client. | crates/mu-cli/tests/client.rs:5957 — "title_is(&client, "pages", "[pages] \| [all] Bob").await;" | Before /tab-next, wait in the client until the pane of pages shows 'You paged Bob with' (as a_line_with_no_other_person waits for its last line). Or wait with wait_rows until the tab Bob shows both lines, and then assert. |  | severity? should-fix 0.68 | false-test |
| R-17 | verify | blocker | in-change | a_page_to_several_characters waits only for the tab Carol+Bob in the title row, which the first line alone makes. It then counts two rows with hi or yes in that tab, with no wait for the second line. This order fails with correct code: the server sends event 1, the client draws Carol+Bob, the test types /tab-next and sees 'all [Carol+Bob]', and it reads the rows before the event of 'You paged (carol, bob)' reaches the client, so the count is 1. | crates/mu-cli/tests/client.rs:5975 — "title_is(&client, "pages", "[pages] \| [all] Carol+Bob").await;" | Before /tab-next, wait in the client until the pane of pages shows the line 'You paged (carol, bob) with', then step the tab and count the rows. |  |  | false-test |
| R-18 | verify | blocker | in-change | A configuration that gives another layout does not stamp the layout id, so the first tab-next or tab-front with the old Seen stamps it inside has_its_layout, drops the tabs and marks each pane all. The command step then gives the listener a change, against the scenario The layout changed before a step. The test the_layout_changed_before_a_tab_step hides this, because it sends a game line after the new configuration, and that line stamps the layout before the command runs. | specs/client-model/spec.md > Scenario: The layout changed before a step — "**THEN** no tab changes, and the listener gets no change from the command" | Stamp the layout where it changes: call self.layout_id() at the end of State::apply and after each other change of the layout, so the tabs drop with the configuration and not in the check of a command. Then remove the line at crates/mu-model/tests/seen.rs:996, so the test runs the GIVEN of the scenario with no line after the configuration. |  | severity? should-fix 0.74 | unmet-requirement |
| R-19 | verify | blocker | in-change | tab_cells measures each tab name in bytes (text.len()), but ratatui draws the title row by display width. So a tab name with a character outside ASCII, which PlayerName allows (such as José), moves the click ranges of each later tab away from where the name is drawn. A click on the drawn name of a later tab then shows no tab, or the wrong one. | crates/mu-tui/src/geometry.rs:92 — "let width = \|text: &str\| u16::try_from(text.len()).unwrap_or(u16::MAX);" | Measure each cell with unicode_width::UnicodeWidthStr::width, as completion.rs and entry_view.rs of mu-tui already do: in the width closure of tab_cells, and for TAB_DIVIDER and TITLE_GAP. Add a test in crates/mu-tui/tests/update.rs with the page tabs José and Bob that clicks the first column of the drawn Bob and asserts [Bob] in the title row. |  | severity? should-fix 0.65 | wrong-behaviour |
| R-20 | verify | blocker | in-change | the requirement 'A step of a tab needs the shown tab' is PARTIAL: The sentence states that tab-next and the command that shows a named tab "SHALL change nothing, with no notice" when the layout on the screen has another id. Input: a configuration gives another layout, no line and no snapshot follow, and the client runs tab-next with its old Seen. The check stamps the new id, drops the tabs and marks each pane all, so the command gives the listener a change (ver-1). The test of the scenario adds a line that stamps the layout first, so it does not run this input. | review > requirement — "A step of a tab needs the shown tab" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-21 | verify | blocker | in-change | the requirement 'A key or a click picks the block of a stack' is PARTIAL: The sentence 'A click on the name of a tab in a title row SHALL show that tab.' breaks for a tab name with a character outside ASCII. With the page tabs José and Bob, tab_cells puts the range of Bob one column right of where Bob is drawn, so a click on its first drawn column hits the gap and shows no tab (ver-1). pane-next and a click on a block id hold, and each scenario has a test that fails without its behavior. | review > requirement — "A key or a click picks the block of a stack" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 217c0f82fd568dd1cc858ac50d77bd97d185a255 | 0ed2da0b871ed64ba1d28dbaf34f7f728ecfa5d2aac551f7496929d7790b7bdd | 534d21d17aa8 | changes-requested | 14 | 0 | 0 | 0 |  |
| 2 | plan | check | ed603adf2a52b234ae5dcd61aad39104f6de7801 | 3105ba5b4223565549730c96de1d32e6a4d488c6a7b6f993a055c3203cbf59df | 9cb7efd1359e | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 1a6eea9bfb311b0aa5a83efcb87e4657b1ac942a | c9b23a4bda45bc3e3c23cbf930cfd2b22e3c80cd20f5f35ff3b2cb54666564e3 | bba2a0653cd3 | changes-requested | 7 | 0 | 0 | 14 |  |

## Judge

judge: 10 questions, 0.001 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The entries of a tab are in the group Blocks | MET | crates/mu-tui/src/dictionary.rs:15 — "(Group::Blocks, &["block", "pane", "output", "tab"]),"; crates/mu-tui/src/registry.rs:491 — "shared(Group::Blocks, "tab-next"),"; crates/mu-tui/src/registry.rs:492 — "shared(Group::Blocks, "tab-send"),"; crates/mu-model/src/commands.rs:163 — "with_arg("; crates/mu-config/src/entries.rs:208 — "plain("tab-send"),"; crates/mu-tui/src/keymap.rs:649 — "("leader t n", "tab-next"),"; crates/mu-tui/tests/app.rs:8905 — "help_on(&mut app, 120, 200);"; crates/mu-tui/tests/app.rs:8917 — "for name in ["tab-next ", "tab-send "] {"; crates/mu-tui/tests/keymap.rs:743 — "[("tab-next", Group::Blocks), ("tab-send", Group::Blocks)]"; crates/mu-tui/tests/keymap.rs:750 — "assert_eq!(nouns, [Group::Blocks]);"; crates/mu-tui/tests/keymap.rs:752 — "assert_eq!(dictionary::check(&rows), [""; 0]);" |  | 3 |
| A pane with a group shows its tabs in the title row | MET | crates/mu-config/src/layout/solve.rs:332 — "let title = is_text(node) && (blocks.len() > 1 \|\| self.titles \|\| grouped);"; crates/mu-tui/src/view.rs:771 — "spans.push(Span::raw(if at == 0 { TAB_DIVIDER } else { TITLE_GAP }));"; crates/mu-tui/src/geometry.rs:107 — "format!("[{name}]")"; crates/mu-tui/tests/update.rs:5657 — "assert_eq!(title_row(&mut model, "main"), "[main] \| [all]");"; crates/mu-config/tests/layout.rs:2377 — "assert_eq!((title(&grouped), title(&plain)), (true, false));" |  | 3 |
| An output can group its lines in tabs | MET | crates/mu-model/src/server.rs:246 — "for pane in std::iter::once(all).chain(tabs) {"; crates/mu-model/src/state.rs:652 — "let Some(group) = table.group else {"; crates/mu-tui/tests/update.rs:5665 — ""[comms] \| [all] chan-public chan-weather""; crates/mu-tui/tests/update.rs:5681 — "assert_eq!(title_row(&mut model, "comms"), "[comms]");"; crates/mu-model/tests/seen.rs:768 — "["[Public] Bob: hi", "[Public] Ann: yo"]" |  | 3 |
| A group by stream gives a tab for each stream | MET | crates/mu-model/src/state.rs:670 — ".shown_streams(&key.id, streams)"; crates/mu-config/src/layout/table.rs:127 — "if !self.shows(id, streams) {"; crates/mu-model/src/state.rs:708 — "if !found.contains(&pane) {"; crates/mu-model/tests/seen.rs:910 — "["[Public] Bob: hi"],"; crates/mu-config/tests/layout.rs:2361 — "(vec![&shown[0], &shown[2]], Vec::<&StreamName>::new())"; crates/mu-model/tests/changes.rs:1277 — "prop_assert_eq!(&tabbed, &keyed, "the tabs of {}", id);" |  | 3 |
| A group by player gives a tab for each set of other persons | MET | crates/mu-model/src/state.rs:849 — "let key = name.to_lowercase();"; crates/mu-model/src/state.rs:858 — "keys.sort();"; crates/mu-model/src/state.rs:701 — "\|\| (format!("{lead}{}", names.join("+")), persons),"; crates/mu-model/tests/seen.rs:941 — "assert_eq!(tab_names(&rig, "comms"), ["[all]", "Carol+Bob"]);"; crates/mu-cli/tests/client.rs:5977 — "let pane = title_is(&client, "pages", "[pages] \| all [Carol+Bob]").await;"; crates/mu-cli/tests/client.rs:5995 — "title_is(&client, "pages", "[pages] \| [all]").await;" |  | 3 |
| A tab of an output with worlds belongs to one world | MET | crates/mu-model/src/state.rs:666 — "let tab_world = shared.then(\|\| world.to_owned());"; crates/mu-model/src/state.rs:661 — ".map_or(world, \|(_, character)\| character)"; crates/mu-model/src/state.rs:765 — "self.push_to(key, owner, LineKind::Notice(level), &text.into());"; crates/mu-model/tests/seen.rs:893 — "assert_eq!(tab_names(&rig, "comms"), ["[all]"]);"; crates/mu-model/tests/seen.rs:921 — "assert_eq!(tab_names(&rig, "comms"), ["[all]", "aria:Bob", "bryn:Bob"]);"; crates/mu-cli/tests/client.rs:6016 — "&& title.contains("bryn:Bob")" |  | 3 |
| A pane keeps at most 32 tabs | MET | crates/mu-model/src/state/tabs.rs:158 — "if self.of(key, all).tabs.len() > TABS_MAX {"; crates/mu-model/src/state/tabs.rs:155 — "if let Some(pane) = self.of(key, all).pane_of(tab) {"; crates/mu-model/tests/seen.rs:825 — "assert!(!names.contains(&"chan-c33".to_owned()));"; crates/mu-model/tests/seen.rs:837 — "assert_eq!(tab_texts(&rig, "comms", "chan-c1"), ["[C1] hi", "both"]);" |  | 3 |
| A tab lasts until the layout on the screen changes | MET | crates/mu-model/src/state.rs:327 — "let (dropped, alls) = self.tabs.keep_layout(id);"; crates/mu-model/src/server.rs:212 — "self.layout_id();"; crates/mu-model/tests/seen.rs:862 — "assert_eq!(tab_names(&rig, "comms"), ["[all]"]);"; crates/mu-model/tests/seen.rs:885 — "assert_eq!(tab_names(&rig, "comms"), ["[all]", "chan-weather"]);"; crates/mu-cli/tests/client.rs:6035 — "title_is(&second, "comms", "[comms] \| [all] chan-public").await;" |  | 3 |
| A bad group makes its layout bad | MET | crates/mu-config/src/layout/table.rs:262 — "format!("outputs.{id}.group: the value is `stream` or `player`"),"; crates/mu-config/src/layout/table.rs:190 — "lines.push(format!("group = \\"{}\\"", group.as_str()));"; crates/mu-cli/tests/layout.rs:2040 — "bad_layout(&lines, &[FILE, "outputs.main.group", "world"]).await;"; crates/mu-cli/tests/layout.rs:2050 — "&& text.lines().any(\|line\| line == "group = \\"stream\\"")" |  | 3 |
| A command says which tab the client showed | MET | crates/mu-model/src/key.rs:131 — "tabs: self"; crates/mu-tui/src/update.rs:1517 — "let sent = model.core().send(model.seen.seen(), text, mode);"; crates/mu-model/tests/seen.rs:816 — "assert_eq!(rig.seen().tabs, [shown]);" |  | 3 |
| A snapshot gives the tabs of a pane | MET | crates/mu-model/src/state.rs:312 — "tabs: self"; crates/mu-model/src/state/tabs.rs:81 — ".map(\|(index, tab)\| TabInfo {"; crates/mu-model/tests/seen.rs:762 — "assert_eq!("; crates/mu-model/tests/seen.rs:790 — "assert!(rig.changed().contains(&parts(&[StatePart::Pane(comms)])));"; crates/mu-model/tests/seen.rs:922 — "assert_eq!(tab(&rig, "comms", "bryn:Bob").world.as_deref(), Some(BRYN));" |  | 3 |
| A step of a tab needs the shown tab | PARTIAL | crates/mu-model/src/commands.rs:483 — "let layout = self.focused() == seen.focus.as_deref() && self.layout_id() == seen.layout;"; crates/mu-model/src/tab_commands.rs:55 — "pub(crate) fn has_its_tabs(&self, seen: &Seen, command: &Command) -> bool {"; crates/mu-model/tests/seen.rs:996 — "rig.line_in(ARIA, "[Public] Ann: yo", &["chan-public"]);" | The sentence states that tab-next and the command that shows a named tab "SHALL change nothing, with no notice" when the layout on the screen has another id. Input: a configuration gives another layout, no line and no snapshot follow, and the client runs tab-next with its old Seen. The check stamps the new id, drops the tabs and marks each pane all, so the command gives the listener a change (ver-1). The test of the scenario adds a line that stamps the layout first, so it does not run this input. | 3 |
| The entry tab-send writes a page for the tab | MET | crates/mu-model/src/tab_commands.rs:137 — ".and_then(\|index\| self.session.at(index).reply().write(persons, text))"; crates/mu-model/src/tab_commands.rs:147 — ".and_then(\|(world, line)\| self.send_text(Some(&world), &line, SendMode::Whole));"; crates/mu-config/src/reply_form.rs:81 — "joined.join(", "),"; crates/mu-cli/tests/client.rs:6074 — "("alpha/aria", "page Bob=see you")"; crates/mu-cli/tests/client.rs:6090 — "assert_eq!(event.text, "page \\"Jo Ann\\" Bob=:waves");"; crates/mu-model/tests/seen.rs:1108 — "assert_eq!(sends(&rig), [(BRYN.to_owned(), "page Bob=hi".to_owned())]);" |  | 3 |
| The entry tab-send refuses with a reason | MET | crates/mu-model/src/commands.rs:374 — "&& let Err(reason) = self.reply_check(text)"; crates/mu-model/src/tab_commands.rs:105 — "pub(crate) fn reply_check(&self, text: &str) -> Result<(String, String), String> {"; crates/mu-model/tests/seen.rs:1171 — "assert_eq!(sent, Sent::Refused, "{word}");"; crates/mu-cli/tests/client.rs:6132 — "editor_rows(rows, 1)[0].starts_with(text)" |  | 3 |
| The entry tab-send needs the shown tab | MET | crates/mu-model/src/commands.rs:327 — "Command::TabSend(_) => Self::TabOrWarning,"; crates/mu-model/src/texts.rs:29 — ""the tab on the screen changed first, so this command sent nothing";"; crates/mu-model/tests/seen.rs:1056 — "assert_eq!(rig.send_seen(&seen, "/tab-send hi"), Sent::Refused);" |  | 3 |
| The table of an output in the API carries its group | MET | crates/mu-proto/proto/mu/v1/portal.proto:356 — "OutputGroup group = 5;"; crates/mu-server/src/service.rs:347 — "group: output_group(table.group.as_deref()).into(),"; crates/mu-server/src/service.rs:407 — "match change.group.as_known() {"; crates/mu-server/src/service.rs:409 — "None => Err(ConnectError::invalid_argument(format!("; crates/mu-server/src/service.rs:793 — "group: output"; crates/mu-model/src/plan.rs:21 — "group: group_text(table.group.as_known()),"; crates/mu-cli/tests/client_library.rs:794 — "mine.plan.outputs["pages"].group,"; crates/mu-cli/tests/client_library.rs:849 — "text.contains("show = [\\"pages\\"]") && text.contains("group = \\"stream\\""),"; crates/mu-cli/tests/client_library.rs:859 — "text.contains("show = [\\"chan-*\\"]") && !text.contains("group"),"; crates/mu-cli/tests/client_library.rs:877 — "assert_eq!(after, before);" |  | 3 |
| The flag group of mu layout output-set takes the value of the command | MET | crates/mu-cli/src/layout_verb.rs:195 — "let group = group_value(text)"; crates/mu-cli/src/layout_verb.rs:196 — ".map_err(\|(word, reason)\| format!("--group: {}: {reason}", filter(&word, &STORE)))?;"; crates/mu-model/src/layouts.rs:41 — "group: Some(group_value(value).map_err(\|(word, reason)\| {"; crates/mu-config/src/layout/table.rs:69 — "GROUP_NONE => Ok(None),"; crates/mu-cli/tests/layout.rs:2065 — "shown.iter().any(\|line\| line == "group = \\"player\\""),"; crates/mu-cli/tests/layout.rs:2075 — ""--group: players","; crates/mu-cli/tests/layout.rs:1231 — "assert_eq!(fs::read_to_string(dir.path().join(FILE)).unwrap(), content);" |  | 3 |
| ListWorlds gives the page form of a world | MET | crates/mu-proto/proto/mu/v1/portal.proto:228 — "string reply_form = 7;"; crates/mu-server/src/service.rs:1122 — ".map_or("", \|names\| names.names.reply().as_str()),"; crates/mu-server/src/convert.rs:92 — "reply_form: reply_form.to_owned(),"; crates/mu-cli/tests/client_library.rs:904 — "assert_eq!(reply_form_of("").await, "page {names}={text}");"; crates/mu-cli/tests/client_library.rs:909 — "assert_eq!(reply_form_of("[names]\\nreply = \\"\\"\\n").await, "");" |  | 3 |
| The default sequences of the panes | MET | crates/mu-tui/src/keymap.rs:649 — "("leader t n", "tab-next"),"; crates/mu-tui/src/keymap.rs:785 — "for (text, entry) in Self::DEFAULT_SEQUENCES {"; crates/mu-tui/tests/update.rs:5851 — "fn the_leader_steps_a_tab() {"; crates/mu-tui/tests/update.rs:5858 — ""[comms] \| all [chan-public] chan-weather""; crates/mu-tui/tests/app.rs:7781 — "assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");"; crates/mu-tui/tests/arrange.rs:781 — "assert!(app.arranges());" |  | 3 |
| A key or a click picks the block of a stack | PARTIAL | crates/mu-tui/src/update.rs:1062 — "let tab = crate::geometry::tab_cells(model, pane)"; crates/mu-tui/src/geometry.rs:92 — "let width = \|text: &str\| u16::try_from(text.len()).unwrap_or(u16::MAX);"; crates/mu-tui/tests/update.rs:5685 — "fn a_click_on_a_tab() {"; crates/mu-tui/tests/update.rs:5736 — "fn pane_next_leaves_the_tab() {"; crates/mu-tui/tests/app.rs:4270 — "fn a_click_on_a_title() {" | The sentence 'A click on the name of a tab in a title row SHALL show that tab.' breaks for a tab name with a character outside ASCII. With the page tabs José and Bob, tab_cells puts the range of Bob one column right of where Bob is drawn, so a click on its first drawn column hits the gap and shows no tab (ver-1). pane-next and a click on a block id hold, and each scenario has a test that fails without its behavior. | 3 |
| The output-set command sets the group | MET | crates/mu-model/src/layouts.rs:40 — "("group", _) => Ok(TableChange {"; crates/mu-config/src/layout/table.rs:67 — "pub fn group_value(text: &str) -> Result<Option<Group>, (String, &'static str)> {"; crates/mu-config/src/layout/table.rs:161 — "group: change.group.unwrap_or(self.group),"; crates/mu-model/src/layouts.rs:289 — "Ok(change) => self.change_layout(Change::Output(id, change)),"; crates/mu-tui/tests/update.rs:5826 — "fn set_and_remove_a_group() {"; crates/mu-tui/tests/update.rs:5837 — "fn a_bad_group() {" |  | 3 |
| The entry tab-next shows the next tab | MET | crates/mu-model/src/tab_commands.rs:30 — ".filter(\|step\| step.kind == BlockKind::Output && !behind(&step.id))"; crates/mu-model/src/tab_commands.rs:77 — "let Some((id, _)) = self.grouped_blocks().into_iter().next() else {"; crates/mu-model/src/state/tabs.rs:62 — "self.front = (self.front + 1) % self.tabs.len();"; crates/mu-tui/tests/update.rs:5767 — "fn step_through_the_tabs() {"; crates/mu-tui/tests/update.rs:5785 — "fn two_panes_with_a_group() {"; crates/mu-model/tests/seen.rs:1030 — "fn a_tab_step_with_no_tabs() {" |  | 3 |
| An event of a page names its other persons | MET | crates/mu-core/src/player_names.rs:100 — "for (index, pattern) in self.names.pages().iter().enumerate() {"; crates/mu-core/src/player_names.rs:291 — "let pages = patterns.pages(matches, &mut errors, text);"; crates/mu-core/src/player_names.rs:299 — "pages: other_names(pages, &world.character().to_lowercase()),"; crates/mu-server/src/convert.rs:130 — "page_names: texts(&found.pages),"; crates/mu-cli/tests/worlds.rs:777 — "(vec!["Bob".to_owned()], vec!["Bob".to_owned()], vec![])"; crates/mu-cli/tests/worlds.rs:784 — "assert_eq!(events[0].page_names, ["Jo Ann", "Bob"]);"; crates/mu-cli/tests/worlds.rs:794 — "assert_eq!(names, [&[] as &[String], &[]]);"; crates/mu-cli/tests/worlds.rs:812 — "(vec!["Bob".to_owned()], vec![])"; crates/mu-core/src/player_names.rs:518 — "assert_eq!(pages(&found), ["Bob"]);" |  | 3 |
| Page names are not stored and change no other name | MET | crates/mu-server/src/service.rs:217 — "names(&event.world).map_or_else(Found::default, \|names\| finder.event(&event, &names));"; crates/mu-server/src/convert.rs:130 — "page_names: texts(&found.pages),"; crates/mu-cli/tests/worlds.rs:842 — "(line.to_owned(), vec!["Bob".to_owned()], vec![])"; crates/mu-cli/tests/worlds.rs:864 — "assert_eq!(first.page_names, ["Bob"]);" |  | 3 |
| The names of a page come from each group of the match | MET | crates/mu-core/src/player_names.rs:108 — ".flatten()"; crates/mu-core/src/player_names.rs:121 — "text.split(',')"; crates/mu-core/src/player_names.rs:126 — "PlayerName::new(without_mark(part))"; crates/mu-core/src/player_names.rs:149 — "if key == own \|\| seen.contains(&key) {"; crates/mu-cli/tests/world_config.rs:4058 — "format!("Carol+Jo Ann+Bob\\t{line}\\n")"; crates/mu-core/src/player_names.rs:499 — "assert_eq!(pages(&found), ["Carol", "Jo Ann", "Dan", "Bob"]);" |  | 3 |
| mu world match --pages shows the other persons of each line | MET | crates/mu-cli/src/world.rs:60 — "#[arg(long, conflicts_with = "names")]"; crates/mu-cli/src/world.rs:183 — "names.join("+")"; crates/mu-cli/src/world.rs:538 — "let _ = writeln!(text, "{}\\t{line}", field(&found));"; crates/mu-cli/src/world.rs:536 — "crate::warn("world", error);"; crates/mu-cli/tests/world_config.rs:4048 — ""Bob\\tBob pages: hi\\nBob+Carol\\tYou paged (Bob, Carol) with 'hi'\\n\\thello\\n""; crates/mu-cli/tests/world_config.rs:4077 — "assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));" |  | 3 |
| The keys reply and pages of the table names | MET | crates/mu-config/src/reply_form.rs:31 — "if form.chars().count() > REPLY_MAX {"; crates/mu-config/src/reply_form.rs:44 — "if names_at > text_at \|\| braces != 4 {"; crates/mu-core/src/world/check.rs:272 — "check_name_items("names.pages", patterns)?;"; crates/mu-core/src/world/check.rs:476 — "mu_config::ReplyForm::new(names.reply.as_deref().unwrap_or_default())"; crates/mu-cli/tests/world_config.rs:3830 — "fn the_edges_of_a_page_form() {"; crates/mu-cli/tests/world_config.rs:3861 — "for items in [&[good; 33][..], &["^("], &["^You paged"]] {" |  | 3 |
| A bad page form or page pattern is an error | MET | crates/mu-core/src/world/check.rs:477 — ".map_err(\|reason\| FieldError::new("names.reply", reason))?;"; crates/mu-core/src/world/resolve.rs:320 — "reply: Some(String::new()),"; crates/mu-core/src/world/resolve.rs:321 — "pages: Some(Vec::new()),"; crates/mu-core/src/world/resolve.rs:972 — "fn no_layer_sets_the_page_keys() {"; crates/mu-core/src/world/resolve.rs:979 — "(world.names.reply().is_empty(), world.names.pages().len())," |  | 3 |
| A later layer replaces the page form and the page patterns | MET | crates/mu-core/src/world/resolve.rs:59 — ""names.reply","; crates/mu-core/src/world/merge.rs:25 — "figment = figment.merge(Named::new(place.to_string(), Serialized::defaults(layer)));"; crates/mu-cli/src/world.rs:626 — ""names.reply" => world.names.reply().as_str().into(),"; crates/mu-cli/tests/world_config.rs:3871 — "names.contains(&"reply = \\"+page {names}={text}\\" # games/alpha.toml"),"; crates/mu-cli/tests/world_config.rs:3877 — ".any(\|line\| line.starts_with("pages = [") && line.ends_with("] # built-in tinymux"))," |  | 3 |
| Each built-in type sets its page form | MET | crates/mu-core/src/world/types/tinymux.toml:17 — "reply = "page {names}={text}""; crates/mu-core/src/world/types/evennia.toml:17 — "reply = "page {names}={text}""; crates/mu-core/src/world/types/aresmush.toml:14 — "reply = "page {names}={text}""; crates/mu-core/src/world/types/pennmush.toml:1 — "extends = "tinymux""; crates/mu-cli/tests/world_config.rs:4032 — "let line = format!("reply = \\"page {{names}}={{text}}\\" # built-in {source}");" |  | 3 |
| The page patterns of the built-in types find both sides of a page | MET | crates/mu-core/src/world/types/tinymux.toml:20 — "pages = ["; crates/mu-core/src/world/types/pennmush.toml:10 — "pages = ["; crates/mu-core/src/world/types/rhostmush.toml:10 — "pages = ["; crates/mu-core/src/world/types/evennia.toml:18 — "pages = ["; crates/mu-core/src/world/types/aresmush.toml:15 — "pages = ["; crates/mu-cli/src/world.rs:182 — "let names: Vec<&str> = found.pages.iter().map(PlayerName::as_str).collect();"; crates/mu-cli/tests/world_config.rs:3915 — "fn pages_of_tinymux_name_both_sides() {"; crates/mu-cli/tests/world_config.rs:4011 — "pages_of("aresmush", &lines)," |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The help lists the entries of a tab | crates/mu-tui/tests/app.rs: the_help_lists_the_entries_of_a_tab | covered | pass | 3 |
| The dictionary holds the noun | crates/mu-tui/tests/keymap.rs: the_entries_of_a_tab_are_in_blocks | covered | pass | 3 |
| One text pane with a group | crates/mu-tui/tests/update.rs: one_text_pane_with_a_group | covered | pass | 3 |
| All lines in the tab all | crates/mu-tui/tests/update.rs: all_lines_in_the_tab_all | covered | pass | 3 |
| An output with no group | crates/mu-tui/tests/update.rs: an_output_with_no_group_has_no_tabs | covered | pass | 3 |
| A line of two shown streams | crates/mu-model/tests/seen.rs: a_line_of_two_shown_streams | covered | pass | 3 |
| A stream that the output omits | crates/mu-config/tests/layout.rs: the_streams_that_a_table_shows | covered | pass | 3 |
| The two sides of a talk | crates/mu-cli/tests/client.rs: the_two_sides_of_a_talk | covered | pass | 3 |
| A page to several characters | crates/mu-cli/tests/client.rs: a_page_to_several_characters | covered | pass | 3 |
| A line with no other person | crates/mu-cli/tests/client.rs: a_line_with_no_other_person | covered | pass | 3 |
| A notice of the client | crates/mu-model/tests/seen.rs: a_notice_keys_no_tab | covered | pass | 3 |
| One person in two worlds | crates/mu-cli/tests/client.rs: one_person_in_two_worlds | covered | pass | 3 |
| The 33rd channel | crates/mu-model/tests/seen.rs: the_33rd_channel_shows_only_in_all | covered | pass | 3 |
| A new layout drops the tabs | crates/mu-model/tests/seen.rs: a_new_layout_drops_the_tabs | covered | pass | 3 |
| A new client makes the tabs from the journal | crates/mu-cli/tests/client.rs: a_new_client_makes_the_tabs_from_the_journal | covered | pass | 3 |
| An unknown group | crates/mu-cli/tests/layout.rs: an_unknown_group_in_a_file | covered | pass | 3 |
| The two values | crates/mu-cli/tests/layout.rs: the_two_groups_in_a_file | covered | pass | 3 |
| The shown tabs in a snapshot | crates/mu-model/tests/seen.rs: the_shown_tabs_in_a_snapshot | covered | pass | 3 |
| The tabs of a pane | crates/mu-model/tests/seen.rs: the_tabs_of_a_pane | covered | pass | 3 |
| A new tab gives a change | crates/mu-model/tests/seen.rs: a_new_tab_gives_a_change | covered | pass | 3 |
| The layout changed before a step | crates/mu-model/tests/seen.rs: the_layout_changed_before_a_tab_step | partial | pass | 3 |
| Two steps from one snapshot | crates/mu-model/tests/seen.rs: two_tab_steps_from_one_snapshot | covered | pass | 3 |
| A reply to one person | crates/mu-cli/tests/client.rs: a_reply_to_one_person | covered | pass | 3 |
| A reply to two persons | crates/mu-cli/tests/client.rs: a_reply_to_two_persons | covered | pass | 3 |
| A reply goes to the world of the tab | crates/mu-model/tests/seen.rs: a_reply_goes_to_the_world_of_the_tab | covered | pass | 3 |
| The tab all | crates/mu-cli/tests/client.rs: a_reply_in_the_tab_all | covered | pass | 3 |
| No pane of persons | crates/mu-cli/tests/client.rs: a_reply_with_no_pane_of_persons | covered | pass | 3 |
| Two panes of persons | crates/mu-cli/tests/client.rs: a_reply_with_two_panes_of_persons | covered | pass | 3 |
| A world with no page form | crates/mu-cli/tests/client.rs: a_reply_on_a_world_with_no_page_form | covered | pass | 3 |
| No text | crates/mu-cli/tests/client.rs: a_reply_with_no_text | covered | pass | 3 |
| Another tab in front | crates/mu-model/tests/seen.rs: another_tab_in_front_before_a_reply | covered | pass | 3 |
| The group in a list of layouts | crates/mu-cli/tests/client_library.rs: the_group_in_a_list_of_layouts | covered | pass | 3 |
| An absent group in a change | crates/mu-cli/tests/client_library.rs: an_absent_group_in_a_change | covered | pass | 3 |
| A group of none in a change | crates/mu-cli/tests/client_library.rs: a_group_of_none_in_a_change | covered | pass | 3 |
| An unknown group number in a change | crates/mu-cli/tests/client_library.rs: an_unknown_group_number_in_a_change | covered | pass | 3 |
| A group from the command line | crates/mu-cli/tests/layout.rs: a_group_from_the_command_line | covered | pass | 3 |
| A bad group from the command line | crates/mu-cli/tests/layout.rs: a_bad_group_from_the_command_line | covered | pass | 3 |
| The page form of a configured world | crates/mu-cli/tests/client_library.rs: the_page_form_of_a_configured_world | covered | pass | 3 |
| A game with no page form | crates/mu-cli/tests/client_library.rs: a_game_with_no_page_form | covered | pass | 3 |
| The leader opens the help | crates/mu-tui/tests/app.rs: the_leader_opens_the_help | covered | pass | 3 |
| The leader starts arrange mode | crates/mu-tui/tests/arrange.rs: the_leader_starts_arrange_mode; crates/mu-tui/tests/arrange.rs: the_letters | covered | pass | 3 |
| Each default key of an entry still works | crates/mu-tui/tests/app.rs: each_default_chord_still_works | covered | pass | 3 |
| The leader opens a quote | crates/mu-tui/tests/app.rs: the_leader_opens_a_quote | covered | pass | 3 |
| The leader stops a send | crates/mu-tui/tests/app.rs: the_leader_stops_a_send | covered | pass | 3 |
| The leader changes the world | crates/mu-tui/tests/app.rs: the_leader_changes_the_world | covered | pass | 3 |
| The old focus letter does nothing | crates/mu-tui/tests/app.rs: the_old_focus_letter_does_nothing | covered | pass | 3 |
| The leader steps a tab | crates/mu-tui/tests/update.rs: the_leader_steps_a_tab | covered | pass | 3 |
| A click on a title | crates/mu-tui/tests/app.rs: a_click_on_a_title | covered | pass | 3 |
| A click on a tab | crates/mu-tui/tests/update.rs: a_click_on_a_tab | covered | pass | 3 |
| pane-next leaves the tab | crates/mu-tui/tests/update.rs: pane_next_leaves_the_tab | covered | pass | 3 |
| Set and remove a group | crates/mu-tui/tests/update.rs: set_and_remove_a_group | covered | pass | 3 |
| A bad group | crates/mu-tui/tests/update.rs: a_bad_group | covered | pass | 3 |
| Step through the tabs | crates/mu-tui/tests/update.rs: step_through_the_tabs | covered | pass | 3 |
| Two panes with a group | crates/mu-tui/tests/update.rs: two_panes_with_a_group | covered | pass | 3 |
| No pane with a group | crates/mu-model/tests/seen.rs: a_tab_step_with_no_tabs; crates/mu-tui/tests/update.rs: no_pane_with_a_group | covered | pass | 3 |
| A page that the player gets and one that the player sends | crates/mu-cli/tests/worlds.rs: page_names_in_both_directions | covered | pass | 3 |
| A page to several characters | crates/mu-cli/tests/worlds.rs: page_names_of_a_page_to_several | covered | pass | 3 |
| A line that is no page | crates/mu-cli/tests/worlds.rs: a_line_that_is_no_page_has_no_page_names | covered | pass | 3 |
| A typed page | crates/mu-cli/tests/worlds.rs: a_typed_page_has_no_page_names | covered | pass | 3 |
| Page names after a restart of the server | crates/mu-cli/tests/worlds.rs: page_names_after_a_restart | covered | pass | 3 |
| Aliases and marks | crates/mu-cli/tests/world_config.rs: aliases_and_marks | covered | pass | 3 |
| Pages in both directions | crates/mu-cli/tests/world_config.rs: pages_in_both_directions | covered | pass | 3 |
| Two flags | crates/mu-cli/tests/world_config.rs: two_name_flags | covered | pass | 3 |
| The edges of a page form | crates/mu-cli/tests/world_config.rs: the_edges_of_a_page_form | covered | pass | 3 |
| The edges of the page patterns | crates/mu-cli/tests/world_config.rs: the_edges_of_the_page_patterns | covered | pass | 3 |
| No layer sets the keys | crates/mu-core/src/world/resolve.rs: no_layer_sets_the_page_keys | covered | pass | 3 |
| A game with its own page form | crates/mu-cli/tests/world_config.rs: a_game_with_its_own_page_form | covered | pass | 3 |
| The page form of each type | crates/mu-cli/tests/world_config.rs: the_page_form_of_each_type | covered | pass | 3 |
| Pages of TinyMUX | crates/mu-cli/tests/world_config.rs: pages_of_tinymux_name_both_sides | covered | pass | 3 |
| Pages of PennMUSH | crates/mu-cli/tests/world_config.rs: pages_of_pennmush_name_both_sides | covered | pass | 3 |
| Pages of RhostMUSH | crates/mu-cli/tests/world_config.rs: pages_of_rhostmush_name_both_sides | covered | pass | 3 |
| Pages of Evennia | crates/mu-cli/tests/world_config.rs: pages_of_evennia_name_both_sides | covered | pass | 3 |
| Pages of AresMUSH | crates/mu-cli/tests/world_config.rs: pages_of_aresmush_name_both_sides | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate output-groups --strict` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_sender_of_a_page)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(groups_in_a_file) + test(unknown_group_in_a_file)'` (round 3)
- exit 0: `cargo nextest run -p mu-core -p mu-cli --locked -E 'test(page_form) + test(page_patterns) + test(page_keys) + test(written_reply)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(page_pattern) + test(group_gives_names) + test(once_in_any_case) + test(own_character)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(both_sides) + test(page_form_of_each_type) + test(pages_in_both_directions) + test(aliases_and_marks) + test(two_name_flags)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --test client_library --locked -E 'test(page_names) + test(page_form) + test(group_in_a) + test(group_of_none) + test(group_number) + test(reads_old_events)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(group_from_the_command_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-model -p mu-cli --locked -E 'package(mu-model) + test(=the_interface_of_mu_model_holds_owned_values)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked` (round 3)
- exit 0: `cargo nextest run -p mu-tui -p mu-config --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(talk) + test(to_several_characters) + test(no_other_person) + test(two_worlds) + test(tabs_from_the_journal) + test(older_build_keeps_one_log) + test(reply)'` (round 3)
- exit 0: `mise run lint:changes` (round 3)
- exit 0: `mise run check` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_help_lists_the_entries_of_a_tab)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test keymap --locked -E 'test(=the_entries_of_a_tab_are_in_blocks)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=one_text_pane_with_a_group)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=all_lines_in_the_tab_all)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=an_output_with_no_group_has_no_tabs)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_line_of_two_shown_streams)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=the_streams_that_a_table_shows)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_two_sides_of_a_talk)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_page_to_several_characters)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_line_with_no_other_person)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_notice_keys_no_tab)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=one_person_in_two_worlds)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_33rd_channel_shows_only_in_all)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_new_layout_drops_the_tabs)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_new_client_makes_the_tabs_from_the_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_unknown_group_in_a_file)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_two_groups_in_a_file)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_shown_tabs_in_a_snapshot)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_tabs_of_a_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_new_tab_gives_a_change)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_layout_changed_before_a_tab_step)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=two_tab_steps_from_one_snapshot)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_to_one_person)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_to_two_persons)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_reply_goes_to_the_world_of_the_tab)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_in_the_tab_all)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_with_no_pane_of_persons)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_with_two_panes_of_persons)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_on_a_world_with_no_page_form)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_with_no_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=another_tab_in_front_before_a_reply)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=the_group_in_a_list_of_layouts)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=an_absent_group_in_a_change)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_group_of_none_in_a_change)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=an_unknown_group_number_in_a_change)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_group_from_the_command_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_bad_group_from_the_command_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=the_page_form_of_a_configured_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_game_with_no_page_form)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_the_help)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=each_default_chord_still_works)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_a_quote)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_stops_a_send)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_changes_the_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_old_focus_letter_does_nothing)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_leader_steps_a_tab)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_click_on_a_title)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_click_on_a_tab)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=pane_next_leaves_the_tab)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=set_and_remove_a_group)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_bad_group)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=step_through_the_tabs)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=two_panes_with_a_group)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=page_names_in_both_directions)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=page_names_of_a_page_to_several)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_line_that_is_no_page_has_no_page_names)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_typed_page_has_no_page_names)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=page_names_after_a_restart)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=aliases_and_marks)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pages_in_both_directions)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=two_name_flags)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_a_page_form)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_page_patterns)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/no_layer_sets_the_page_keys$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_game_with_its_own_page_form)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_page_form_of_each_type)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pages_of_tinymux_name_both_sides)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pages_of_pennmush_name_both_sides)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pages_of_rhostmush_name_both_sides)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pages_of_evennia_name_both_sides)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pages_of_aresmush_name_both_sides)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_leader_starts_arrange_mode)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_letters)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_tab_step_with_no_tabs)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=no_pane_with_a_group)'` (round 3)

## Dropped

None.

## Lens notes

- verify: Batch 1 grades only The entries of a tab are in the group Blocks; coherence was checked for the parts of D8 that this requirement maps to (dictionary, registry, keymap), and no drift was found there.
- verify: apply.json lists all 19 tasks as done, so there is no open-task finding.
- verify: The read checks of commands.md (tasks 7.1 and 7.2), command-names.md (7.1), layouts.md, configuration.md and layout-model.md (7.3) hold: each document makes its statement, and the rows of tab-next and tab-send agree with SHARED_ENTRIES, the registry, entries.rs and DEFAULT_SEQUENCES.
- verify: tab-send runs from a command and from the entry view: shared() sets edits false and entries.rs gives it Contexts::PANES, so no_command is None and the palette lists it; DEFAULT_SEQUENCES and the rest of keymap.rs bind no key to it.
- verify: unlisted-edge: after a Reset, Panes::clear_where empties the panes of the tabs, but Tabs keeps each tab. A tab whose lines the replayed journal no longer holds stays as an empty tab. The requirement keeps a tab until the client stops or the layout gets a new id, so no result is wrong.
- verify: unlisted-edge: in a pane of an output with worlds, tab_panes reads the group from the layout of the world of the line (state.rs:651), but State::group_of reads the layout of the current world for a shared pane (state.rs:340). Two worlds whose layouts give that output different groups can give tabs that the snapshot does not list. No scenario covers it, and Not covered does not list it.
- verify: solve.rs:329 gives a title row when any block of the pane has a group. D8 says the block in front. A pane with more than one block already has a title row, so the result is the same, and this is no drift.
- verify: The SHALL sentence of 'A pane keeps at most 32 tabs' says the core makes no notice for a line past the limit. No test asserts that no notice comes, but no code makes one: Tabs::tab returns None at tabs.rs:158 and tab_panes skips it.
- verify: A tab-send that goes records two typed texts: send records /tab-send <text> in the history of the current world (crates/mu-model/src/commands.rs:379), and send_text records the written page line in the history of the world of the tab (crates/mu-model/src/texts.rs:87). No requirement states the history of a reply, so no finding.
- verify: The rows R-2, R-6 and R-7 of prior.json are gone at head: reply_check runs in State::send before the record and before perform, and has_its_tabs treats a pane with tabs that Seen does not name as a mismatch.
- verify: The waits of the reply tests in crates/mu-cli/tests/client.rs hold: title_is waits for the tab in front on the screen of the client, which draws its own core state, and the focus that the title row needs comes only after the first list of the worlds, which carries reply_form.
- verify: The sentence part 'A group number that the server does not know SHALL read as no group in a table' holds in group_text of crates/mu-model/src/plan.rs:55 and crates/mu-server/src/service.rs:388 (as_known gives None, which gives no group), but no scenario and no test covers it; the grade rests on the scenarios.
- verify: The sentence part 'A reply from a server that does not know the field SHALL read as an empty reply_form' rests on the proto3 default of the string field World.reply_form = 7; no code of the change is needed for it.
- verify: group_text and output_group are written twice, in crates/mu-server/src/service.rs:388-403 and crates/mu-model/src/plan.rs:55-71, as D4 asks for the mapping in both places; the two copies are identical at head.
- verify: The value none of mu layout output-set --group has no test of its own; group_value gives Ok(None), output_group gives OUTPUT_GROUP_UNSPECIFIED, and the server removes the field, which a_group_of_none_in_a_change covers at the API.
- verify: Batch 5 grades only The default sequences of the panes. All 19 tasks of apply.json are done, so no open-task finding; read checks belong to batch 1.
- verify: DEFAULT_SEQUENCES in crates/mu-tui/src/keymap.rs holds exactly the 17 sequences of the requirement, and Keymap::default binds no other sequence; no second copy of the default sequences exists in the crates.
- verify: crates/mu-tui/tests/app.rs the_hint_after_the_leader was changed to show t Blocks after Ctrl+G; it agrees with the new binding.
- verify: The click scenarios pass, but each tab name in the tests is ASCII, so no test catches the byte width of tab_cells (ver-1).
- verify: no_pane_with_a_group in crates/mu-tui/tests/update.rs checks only that a row of main contains `no tabs`, not that the row is a warning. a_tab_step_with_no_tabs in crates/mu-model/tests/seen.rs checks the alert, which only a warning or an error gives, so the scenario is covered.
- verify: a_typed_page_has_no_page_names (crates/mu-cli/tests/worlds.rs:798) uses the input of its scenario, page Bob=hi, which no page pattern of tinymux matches, so it would also pass if page patterns ran on Input events; it does fail if the names of the typed list were copied into page_names. The scenario fixes the input, so no finding.
- verify: a_new_page_pattern_reads_old_events relies on mu config reload returning after the new names apply; reload_config awaits store.apply before it answers (crates/mu-server/src/service.rs:1380), and each new stream builds its own NameFinder, so no unproven wait was found.
- verify: Only EventKind::Line reaches line_with in NameFinder::event (crates/mu-core/src/player_names.rs:217); Found.pages is read only by convert::event (crates/mu-server/src/convert.rs:130), so page names change no player_names, streams or world name list.
- verify: I5 names crates/mu-core/src/world/names.rs as its Enforced path. The rule itself lives in ReplyForm::new and ReplyForm::write of crates/mu-config/src/reply_form.rs; names.rs (Names::with_pages, line 143) and check.rs (line 476) only call it. ReplyForm has private fields and one constructor, so names.rs still guarantees that a Names never holds a bad form. Not raised as invariant-elsewhere, but design.md I5 could name reply_form.rs.
- verify: The replacement of names.pages by a later layer relies on the figment merge of crates/mu-core/src/world/merge.rs, as names.patterns does. No scenario sets names.pages in a game over a type that sets it, so no test tells replacement from appending. The requirement's scenario tests only the replacement of names.reply and the source of pages.
- verify: Read checks of tasks.md are left to batch 1.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: One text pane with a group"],"**THEN** the first row of the pane shows `[main] \| [all]`"] | resolved | resolved in round 3 from fixed ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  | severity? should-fix 0.71 | D8 changes only the cells of the title row, but whether a pane has a title row is decided in solve of mu-config, which gives none to a lone output, so the scenario One text pane with a group gets no title row. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Scenario: The tab all"],"**THEN** a warning line contains `all`, the server records no player event, and the editor holds `/tab-send hi`"] | resolved | resolved in round 3 from fixed ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  |  | D7 gives the refusals of tab-send only as warnings of the run of the command, but State::send answers Sent::Taken after perform, so the editor is cleared and the scenarios that keep /tab-send hi in the editor fail. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Requirement: A tab of an output with worlds belongs to one world"],"A notice of the client SHALL key no tab."] | resolved | resolved in round 3 from fixed ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  |  | pap-3: No decision produces the rule that a notice of the client keys no tab: notices go through the same route as game lines, and D5 keys a stream tab from each shown stream of a line with no exception.; ped-5: The rule that a notice of the client keys no tab has no enforcement point in D5, and no task tests it, although add_line sends each notice through the same route that D5 extends with the keys of the tabs. |
| R-4 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D3: The server finds the other persons of a page"],"`mu world match --pages` uses the same `NameFinder::line`"] | resolved | resolved in round 3 from fixed ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  |  | D3 has mu world match --pages use NameFinder::line, but the own-name filter is in NameFinder::event, and line prints the own character, so --pages would print Aria in the scenario Aliases and marks. |
| R-5 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The tabs in the core"],"When `LayoutSet::stamp` gives a new layout id, the core drops each `Tabs` and its panes."] | resolved | resolved in round 3 from fixed ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  |  | D5 drops the tabs when LayoutSet::stamp gives a new id, but stamp runs only at a snapshot or a command check, so lines that arrive between a layout change and the next snapshot make tabs that the snapshot then drops, such as journal lines at the start of a client. |
| R-6 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Requirement: The entry tab-send refuses with a reason"],"THEN the core SHALL send nothing and give a warning that names the reason, and the text SHALL stay in the editor."] | resolved | resolved in round 3 from fixed ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  | severity? blocker 0.64 | The refusals of tab-send for the tab all, no pane, two panes and no page form run inside perform, which returns nothing, so State::send answers Sent::Taken and the editor is cleared; the design names Sent::Refused only for the shown-tab mismatch. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The shown tab in Seen"],"and then the same tab in front of each pane that `Seen` names."] | resolved | resolved in round 3 from fixed ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  |  | I3 checks the tab only for each pane that Seen names, so a Seen taken before the group pane had a line (panes are made lazily) names no tab of it and passes; tab-next and tab-send then act on a tab the client never drew. |
| R-8 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I6: Page names are never in the journal. Enforced: `crates/mu-core/src/player_names.rs`. Test: `page_names_after_a_restart` in `crates/mu-cli/tests/worlds.rs`."] | resolved | resolved in round 3 from fixed ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  | severity? suggestion 0.62 | The test named for I6 (page names never in the journal) checks that page names come back after a restart, which also holds if the server stored them; no planned test changes names.pages between the write and the read. |
| R-9 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Requirement: A pane keeps at most 32 tabs"],"THEN the line SHALL show only in the tab `all` and in the tabs of its other keys that exist."] | resolved | resolved in round 3 from fixed ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  |  | The 32-tab limit is tested only with a line of one new key; no test sends a line with one existing tab and one new key at the limit, the case that the requirement names. |
| R-10 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/client-commands/spec.md","Scenario: The help lists the entries of a tab"],"**THEN** `tab-next` and `tab-send` show under the heading `Blocks`"] | resolved | resolved in round 3 from fixed ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  | severity? suggestion 0.66 | The scenario of the help (F1 on 120 by 200) is covered by a test in crates/mu-tui/tests/keymap.rs, which reads the registry and cannot press F1 or draw; the help drawing tests are in crates/mu-tui/tests/app.rs. |
| R-11 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/client-layout/spec.md","Scenario: A line of two shown streams"],"**THEN** the tab `main` and the tab `chan-public` each hold the line one time, and the tab `all` holds it one time"] | resolved | resolved in round 3 from fixed ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  |  | No planned test asserts the count in the scenario A line of two shown streams: I1 and its property test state membership only, so a line pushed twice to all or to a tab passes. |
| R-12 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/player-names/spec.md","Requirement: An event of a page names its other persons"],"the server SHALL try the `names.pages` of its world in order, on the same text as `names.patterns`, and the first pattern that matches SHALL decide."] | resolved | resolved in round 3 from fixed ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  |  | The ordering rule that the first page pattern that matches decides has no test with two patterns that both match one line; the planned unit tests cover the guard, the groups and the case. |
| R-13 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","3. The page form and the page names in mu-core"],"for 1 to 8 good names, with and without a space, the text of `write` after the page command gives the same names to `NameList::parse`"] | resolved | resolved in round 3 from fixed ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  |  | The property test of I5 checks only the names that NameList::parse reads back, so a write that substitutes {names} inside the text, or drops part of the text, still passes. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D4: The API"],"An absent message keeps the field, unspecified removes it, and any other value sets it, as `PatternList` does for `show`."] | resolved | resolved in round 3 from fixed ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  | severity? should-fix 0.72 | An OutputGroup number that this build does not know (a value of a newer side) in OutputTable.group or GroupChange has no stated mapping; D4 says any non-unspecified value sets the field, and Not covered does not list it. |
| R-15 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Docs"],"Verify by a read of `docs/src/content/docs/glossary.md`: a reader learns what a tab is in each row where it shows."] | fixed | d0294a2b3ac1c4252777650cf26101cf9977b0fa | 3 |  | severity? should-fix 0.80 | The read check of task 7.1 on glossary.md does not hold: the entry tab defines a tab only as a name on the title row of a pane, so a reader does not learn that each world of the tabs block on the top row is a tab, which clarify Q2 names as one of the rows where a tab shows. |
| R-16 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",5957] | fixed | 3b913663a34d4c99317e9c3609c98aa5db708fb1 | 3 |  | severity? should-fix 0.68 | the_two_sides_of_a_talk waits only for the tab Bob in the title row. The first line alone makes that tab, because the second line has the same key and does not change the title. The test then asserts that the tab holds the second line too, with no wait for it. ScriptedGame sends each line as its own write, and server.rs pushes each event to its tab when it arrives. So this order fails with correct code: the server sends event 1, the client draws the tab Bob, the test types /tab-next, the client draws 'all [Bob]' with line 1 only, and the test reads the rows before event 2 reaches the client. |
| R-17 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",5975] | fixed | 3b913663a34d4c99317e9c3609c98aa5db708fb1 | 3 |  |  | a_page_to_several_characters waits only for the tab Carol+Bob in the title row, which the first line alone makes. It then counts two rows with hi or yes in that tab, with no wait for the second line. This order fails with correct code: the server sends event 1, the client draws Carol+Bob, the test types /tab-next and sees 'all [Carol+Bob]', and it reads the rows before the event of 'You paged (carol, bob)' reaches the client, so the count is 1. |
| R-18 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Scenario: The layout changed before a step"],"**THEN** no tab changes, and the listener gets no change from the command"] | fixed | 17b7dfc3e4714a906bfc7c672b28bd3430882667 | 3 |  | severity? should-fix 0.74 | A configuration that gives another layout does not stamp the layout id, so the first tab-next or tab-front with the old Seen stamps it inside has_its_layout, drops the tabs and marks each pane all. The command step then gives the listener a change, against the scenario The layout changed before a step. The test the_layout_changed_before_a_tab_step hides this, because it sends a game line after the new configuration, and that line stamps the layout before the command runs. |
| R-19 | 3 | 3 | blocker | in-change | wrong-behaviour | ["path","crates/mu-tui/src/geometry.rs",92] | fixed | 830bf4a6f36a8a4805510693506ebe2a266852ac | 3 |  | severity? should-fix 0.65 | tab_cells measures each tab name in bytes (text.len()), but ratatui draws the title row by display width. So a tab name with a character outside ASCII, which PlayerName allows (such as José), moves the click ranges of each later tab away from where the name is drawn. A click on the drawn name of a later tab then shows no tab, or the wrong one. |
| R-20 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A step of a tab needs the shown tab"] | fixed | 17b7dfc3e4714a906bfc7c672b28bd3430882667 | 3 |  |  | the requirement 'A step of a tab needs the shown tab' is PARTIAL: The sentence states that tab-next and the command that shows a named tab "SHALL change nothing, with no notice" when the layout on the screen has another id. Input: a configuration gives another layout, no line and no snapshot follow, and the client runs tab-next with its old Seen. The check stamps the new id, drops the tabs and marks each pane all, so the command gives the listener a change (ver-1). The test of the scenario adds a line that stamps the layout first, so it does not run this input. |
| R-21 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A key or a click picks the block of a stack"] | fixed | 830bf4a6f36a8a4805510693506ebe2a266852ac | 3 |  |  | the requirement 'A key or a click picks the block of a stack' is PARTIAL: The sentence 'A click on the name of a tab in a title row SHALL show that tab.' breaks for a tab name with a character outside ASCII. With the page tabs José and Bob, tab_cells puts the range of Bob one column right of where Bob is drawn, so a click on its first drawn column hits the gap and shows no tab (ver-1). pane-next and a click on a block id hold, and each scenario has a test that fails without its behavior. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261220-215535.250.yaml | 3a3280f9f71b235ea7724a36d967119db120bbd6 | sha256:2090ee3b36fca206386a3a25a6d556d67a9b2f1ca4516382b2e7f3f39f52fe41 |
| crates/mu-cli/src/layout_verb.rs | 48a54972cbe9f58bf3d02579199ade7558bb786f | sha256:08b2424f15d6b96686d8903838e9fdc25865a4638d62b8813f7372192102928c |
| crates/mu-cli/src/world.rs | 48d6cfe1f4486d12496ec6b73dbc403d345a9cde | sha256:d8187ececcff1a453ca91aafc3f8da8f1cc7eb794b8744bb096d41f897ab1dbb |
| crates/mu-cli/tests/client.rs | 782abadb91bf032a2f81aa2ce2162f1ca35c1c5d | sha256:50af525c986dae70e5177514f233b313b46d5d05878317929baa30b00bf56b13 |
| crates/mu-cli/tests/client_library.rs | 54414720c5616e16dcc98a7b909fb2f306fa8e6a | sha256:c56ec4ebaccba2b70f632aed8499848adf9f9a400fcfa93efb31aa697c0a12ef |
| crates/mu-cli/tests/layout.rs | e86ccda8634e39cc0ad5ffbd58fbd9dea8599cf2 | sha256:9a865b0eb42e4b7561f190f40c25d084f90f1dcf442af52694b6d9f71896bea3 |
| crates/mu-cli/tests/world_config.rs | db8b7d19bff96525aae4de76a268c31470e1c381 | sha256:dd0e1412de2accef0ce7300899a36f9a146b7b12afe3d07f6acc4ebc18ea2dea |
| crates/mu-cli/tests/worlds.rs | 4ead0107a301900af0e5bea723aed2b8817e1b80 | sha256:9dab874b4ea4d9a327463196c6b1a4d983600ebe8bcceb846849ad81891006da |
| crates/mu-client/src/events.rs | 2c2a508c16cafe92826aeaa7f39203923c46d161 | sha256:395178d65dcdcfb3f6939e7a18767edcb62663916d20be8d462e24889c827e9b |
| crates/mu-config/src/entries.rs | 0503e9cd9f93b6a5db5bdefab0eff17911058728 | sha256:d6ba5f9adac43960d0311b5d523e0d3c950d27396c85a5c763e83c081bcbd16e |
| crates/mu-config/src/layout/mod.rs | 31b29386c469c14628f8dc3bad934f8203e58805 | sha256:71f551692508d3aba3aca395f06338aa4bb99bef03ae154af4900d5b0c7f8ead |
| crates/mu-config/src/layout/solve.rs | 183e98493de828bcf13825de26c685d55dde7c08 | sha256:587aaa03c3a486b9a0aa83a383969122b8c620a98ccf045b7a31d064f386b0ba |
| crates/mu-config/src/layout/table.rs | 34c301dd1e37ad3a71b070eb07c5d0b41ad58ebc | sha256:09555dbd4cbfc0ddb31291fad7d0f14d6952f01ff25cc093cd1559eb3ba5d0a8 |
| crates/mu-config/src/lib.rs | 0a0d3f8077816c33fe9b746130a1eb28aef9b5cd | sha256:9939b8332bb6b1bfebae1f054bcd1e2350460e0d7e83223d10a9713cc05c1680 |
| crates/mu-config/src/reply_form.rs | 09a30987f9edc8797184f576c179f686439795c7 | sha256:3b3217f7a008c9059e6599eebb51d5c2f1b8ea6e29524d88bdcd2aa6106be319 |
| crates/mu-config/tests/layout.rs | 40afe63c0e2bb13d4669d90a5c7cf6f92dd34786 | sha256:fa8c22085e1537fd7e3e8b759f23e725cb21c23c52491c4d009c6d171f26f728 |
| crates/mu-core/src/player_names.rs | 4ff91542c8063d2cf4497fbc8c95df623859be7b | sha256:fa84ced1c6a424beebd2243d520ddbf955a52d210ac3747f53b6ec29c0c7620c |
| crates/mu-core/src/world/builtin.rs | 0def99949f5d227e55d98c8e8f3f1be275049ef6 | sha256:9f72100db89c600ff03d13955470590c0c536e973c0194b7363d56c33c393df1 |
| crates/mu-core/src/world/check.rs | a86506fce006a5ee9572d48de53f06ba49f669f7 | sha256:61752f4be1dd577b3fb6e49c720517e790bfc37dcafca99667e7e668017a65e5 |
| crates/mu-core/src/world/layer.rs | b48f171a0e9f6a4a8ad475856969ef1b9c344c5f | sha256:420a26ab04fe2f17ec9e0a7e3fd584369e26081b486699d2f2afc80665dd6486 |
| crates/mu-core/src/world/names.rs | 03f622223bfcf64eec4041a5a237323726f4fc75 | sha256:38cb588a4906e0d7ffb167f6b491736d20e06861fcbbe96f8e5214fc10909961 |
| crates/mu-core/src/world/resolve.rs | 47a8cca49f4bcfd3f16f592b4a25dd1ffbc92eb6 | sha256:7dec002355cad393c422445c5c06849fc38db88447ae14624cedc124c4c0537d |
| crates/mu-core/src/world/types/aresmush.toml | 5dd890f754fe8c266012d29af2e0cd0ae40b02d2 | sha256:97cb56fad298d94ccdaa6b9ec8b34f8bcabda592b9407bbe9b45849099673751 |
| crates/mu-core/src/world/types/evennia.toml | 6d69a06427e96b0157487129776a73ddcc68a203 | sha256:049a4922f7c81d0ea6aa54cc0ee6331d2e86195d9ce9cfcf993f20a034352548 |
| crates/mu-core/src/world/types/pennmush.toml | 2575c78c8665ee96edd3950a29c469b43ad20311 | sha256:c3b25c9a21bf9d190312bbac6f13b9d0606f35614d2055efc374a86f115535ff |
| crates/mu-core/src/world/types/rhostmush.toml | d814393d38db35bfa38fb3bbe79f69555afc0a57 | sha256:8f0a0589ed466444ee313b4fe74b4c0b579d879cd978028e6bbffaf8430d2efc |
| crates/mu-core/src/world/types/tinymux.toml | 5f5c490c3b92b36ea635853eb47060622517109d | sha256:e1120c7c6c5a7c54024ebf7352043e21e2fb68f231bbe191e0db24ee841bd1dc |
| crates/mu-model/src/commands.rs | e7655a066dc96031b8b2266e98273a592316e16c | sha256:10f5ad2efe42801bd6fdda8bc39e32a55b1182fb3d7c6753301fc1f47c6c3ef0 |
| crates/mu-model/src/edge.rs | f7270f89e14d435bfef2e9b4a02084b63e626739 | sha256:3a3a3c468088cade1437070284d9d956276d746a7beeeed2814f391413e57319 |
| crates/mu-model/src/key.rs | 6048b3f2efc2f71732430ab45bc08beeaadc520a | sha256:fd44f74e560c30e462973338fe16ae8bf561bc886a9f07e17653f34b335e06f8 |
| crates/mu-model/src/layouts.rs | 67806cc279c8cf61f4ac1894d9050e4f16d7e740 | sha256:b3ffc6b3fe613355e84f53c7ac99783b4e6ffca0799b377ab6be9f78f622db51 |
| crates/mu-model/src/lib.rs | 5e93194e9cc99f7a136572985125e9cbfa80ef80 | sha256:22cd295d07e12ab75fd4ebae728fc5fa9ccd47b93548af719ac45b22690b0346 |
| crates/mu-model/src/plan.rs | 7d215bcac962006e16ef228592ace5e433177d1d | sha256:6ae41bf44410968e95f46358da174bb092ed4fb97126ed2693409cf8ced3cd06 |
| crates/mu-model/src/server.rs | e350fa5b31d5b34b9ecf9cfa4c714f5a748464fc | sha256:44af3d09936a78d1806e4e8f303a9546e962b8efb1e1dbb7ef0171bbc24e3579 |
| crates/mu-model/src/state.rs | 5f7f4d8bd30c558fc61cd1fce1992d14b41769cb | sha256:f978122fc55182debc20ed54a406a2deebd6fe4e77437b27ac58556055931f18 |
| crates/mu-model/src/state/lines.rs | e5d1905d5aa01c311dddb715a7f0ae4d49d9204c | sha256:aa5e187f50e7b82e5510654519d4a59f9401249fe841f2fbd914ae8c697d4266 |
| crates/mu-model/src/state/session.rs | 9f393d9cbec73a5a227d8a33a2e0c5911c3fee4d | sha256:38cd6b0fc97fdc9532a07af3afbe39d2353b61282de039cb003955fb59234239 |
| crates/mu-model/src/state/tabs.rs | 136e1c26520b7db7426a6197581bd14c360fc846 | sha256:9de6bff227a45d3f97b30882dd1690239b5164d001a3dd9f591947d3d4adc190 |
| crates/mu-model/src/state/tests.rs | 18b7d11ab57377cd8132f5e090696c0afc86513a | sha256:9da543152702b93ba70fe6e71610df42c97a951f148bdd7b6d78ad25281e9ad7 |
| crates/mu-model/src/tab_commands.rs | 9418a9914cf8b490480e3576daabecf36f608b22 | sha256:c5b42531988fdad26ea0bc035e47db06d53682718a06c16cdd3f4ee70dbf3e3b |
| crates/mu-model/src/texts.rs | e16c0a5e7b7156eba1a6101fe3d4fd56aa609fc8 | sha256:97fd05696d95e81f4bab4e743e3945b14901b682405c9d2fcf744c22a414ea5b |
| crates/mu-model/tests/changes.rs | 263333b40e40159e3de8cf0ecb3b181b9c8e6d41 | sha256:f76b2968aa4062274df88c6dfe0b19a3e4ea85446783a2ccb83fb9200551a2cb |
| crates/mu-model/tests/seen.rs | 0502983a11af05bc364c6bf31bcaef9cf67e97ed | sha256:b4cd64fe65bfa1fe9d11777f6be00127fe76db5c9ee87b02dfa3dc9b20d439d8 |
| crates/mu-model/tests/support/mod.rs | 8c64deafd915ae9ebe607d726b9846070eb9e8fc | sha256:02fa5a7346fb91f4064cdde2f2fe4d0071995cc13ca8eb929ada4ddba512d2d1 |
| crates/mu-proto/proto/mu/v1/portal.proto | fc37a9053318e346befc1a48343586060f569e51 | sha256:c84ba0032abe73794b1e0606b592d71b0aace14c166818071b2a725b99a6c5f1 |
| crates/mu-server/src/convert.rs | c0a2f87208d5b1da3c200ef8c5950760b801235c | sha256:9aed7cfc21a6a0cb7146be7e2d2b63ebc2a2016b9ce114c14f5bb862edf75f52 |
| crates/mu-server/src/service.rs | 7d712fed26f977734ecd32f530d1f3cfe6579e27 | sha256:7c1aba85cb40c91092cd3826399ff2135fca7171b3fcfad2b549d1d9878397ed |
| crates/mu-tui/src/dictionary.rs | c6f841a567b83dae8a1a7021b37aa73d85e79e86 | sha256:834a1edc98872e8df45237d7ac78a24f8cf0334834fd754772730d8d9eede73b |
| crates/mu-tui/src/geometry.rs | 9d58cebbac5a1823a7fa1ca5cb95d99eaa211606 | sha256:269b82358e53021688cae792508eddb9eb9433879ae2fc3b2e0f597c37285daf |
| crates/mu-tui/src/keymap.rs | 41c24c8e935d6474b37e519b62be2b49133846cd | sha256:7b9bb4ba0702173dc43055cf04207d9fb01cca9df9a831b022a46e9e80fae4b9 |
| crates/mu-tui/src/model.rs | be19956b3ef1603ac90f02bddd4999a1fabe451a | sha256:6b621f3134e64614a21746e38961cd984af9aeb3dd0f5381c8debb461f8e5265 |
| crates/mu-tui/src/registry.rs | d74c5d2c6d5cc2c026c64113a23067ed5b830bd0 | sha256:a300c650ae3e797755976f49028964e4e6e1ef962697c6bc6843f52e15d1934f |
| crates/mu-tui/src/update.rs | 52800c0bbb1beeef19c44d1aa75c018c6765cc37 | sha256:d85c976082f23cc50ce0cee556d87fd642d2cc347a32e75f0fcba91b951f7484 |
| crates/mu-tui/src/view.rs | 951b947dbb3fcb90a6d2045740c8905bed37411a | sha256:7b463de4f9d68318446efe6ee37d7f636a2bf4e5ac1f9077e76bb81a7ce125d7 |
| crates/mu-tui/tests/app.rs | 1ff3e29fc1c19acc65c60adeb8a9e752ecbe33a3 | sha256:2e3aa96ca1fc9c8d126bb4efcf133ef9453ea1ef2f6aff521b0ccb23d67142da |
| crates/mu-tui/tests/keymap.rs | c6323fbda3f7dc9d0cf1bda53985fcdcc999ee99 | sha256:e3f542c46d5326fc82b4f1d8a4d789b95e0868d93674044a47b704f533d7ed40 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | 1b956fa0eeb70247c4342292f13f7209eda403ee | sha256:66ac328d8af9b8f7c852aaaaf09b84a80cf88c4df77c1c194a85068503102b84 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | 70972a065b6f44d4fc4777e0866df033e98901ba | sha256:580b4fd44e67ff127514511d880831d2f88f3983c1cf94ebcb0296db3c6eedf1 |
| crates/mu-tui/tests/support/mod.rs | 1b102674a48660f4483307a5e752f3a1c17b5d38 | sha256:0dde75fdecd14b759a9254120f21209905f9b326b7812027b1334430497bc15c |
| crates/mu-tui/tests/update.rs | c47b25bd4b45cd4ae1cf1fd3f8476d921c8b0707 | sha256:7a08fc9fc4ec57ecf4450d903e085ee484609e28d9ca49e5e4486a3b659acb97 |
| docs/src/content/docs/decisions/command-names.md | c1ed04af833475f74106f349e18c7d28866d32c4 | sha256:19a2e48910cb572b7cc27077749b6529cf362bb2a2f30e109b974bd22a97e523 |
| docs/src/content/docs/decisions/layout-model.md | 70313123d8f6f661078a28b236a139151332dfe5 | sha256:06d239b98a3f9f59f1358d3ca7c160fee115a8687a60ea9f345e98845d65f829 |
| docs/src/content/docs/glossary.md | 528e4bb0b628355dc4a84436d99862fa6f8f6615 | sha256:ec518a40ad80a4ae123334fd1159274f7fc3b36dd12cd4b0ace35de41ed3b459 |
| docs/src/content/docs/guides/client.md | 0366bc67b5258f15ac1fb39660c9af324a7faaa1 | sha256:f5a7cf603d989c4200f17a102e57c108dcff23cb8c6c6979ff97dcf39adda639 |
| docs/src/content/docs/guides/commands.md | 326310b47ed252a5fff263d6d1ffc33214a4722e | sha256:3a849c264eebeab2cad4185ca93983911976ff44745cc57a37f8ccd3086e911c |
| docs/src/content/docs/guides/configuration.md | c01aee37be76cb54147a72ffb93097d83ba605b3 | sha256:099b62f59ed8346dcfec16f597be32ed2b3ac96ae057100bd662f667502c70d4 |
| docs/src/content/docs/guides/layouts.md | d8b8929702cd78dd71db5b240b8eefd0555ccf30 | sha256:d5529275b1a8493a73d38a296286dd619302dd22695134d932a98fb6f9d90dcd |
| openspec/changes/output-groups/.openspec.yaml | 483945e4f207ee1a301614977317894baf365807 |  |
| openspec/changes/output-groups/clarify.md | aceacfbd0c371015c803fa5dbca8f3aab193ea1d |  |
| openspec/changes/output-groups/design.md | afa7d4ab51a52f65a2c7a4c36b9e75d0529b5f21 |  |
| openspec/changes/output-groups/explore.md | cafdf1ffe1e04901fca4a94c8e6f072c7368a112 |  |
| openspec/changes/output-groups/proposal.md | d391b70a65b8c83e4b01f207495a4b71703751d9 |  |
| openspec/changes/output-groups/specs/client-commands/spec.md | 209601548e5d5eb0f35e7ff55849c5856985becb |  |
| openspec/changes/output-groups/specs/client-layout/spec.md | 97ebb3b1710f1c4c5a9d3d93044723bf8118ecf0 |  |
| openspec/changes/output-groups/specs/client-model/spec.md | 7676786145ce5e588e6829300572af6f3f370b24 |  |
| openspec/changes/output-groups/specs/config-store/spec.md | 159d39f3041069fe4527060ac79f92fcc7dcffaa |  |
| openspec/changes/output-groups/specs/key-sequences/spec.md | 7ebaaf95fe9e98b65f8858a05b16bfca980f6c36 |  |
| openspec/changes/output-groups/specs/layout-editing/spec.md | 34f1b6dce1d23d9d4b8efa88a5c22ee0675f881a |  |
| openspec/changes/output-groups/specs/player-names/spec.md | b22a1cae0d303ff7116b7efc86295a236d86d9d5 |  |
| openspec/changes/output-groups/specs/world-config/spec.md | 07c7bfac1ed222241e00cc4502024a44568e5ad3 |  |
| openspec/changes/output-groups/tasks.md | sha256:f4d2d63e35ace5d03535db80d2a1000574cb0e904a1ba2d1840755ecf65d5adf |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-21)

Verdict approve at head ed603adf2a52b234ae5dcd61aad39104f6de7801.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
