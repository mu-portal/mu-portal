---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-21T12:41:35+00:00
head: 167ca262fc9046320971563c57991790b1320316
round: 5
next_id: 32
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
| R-22 | verify | blocker | in-change | tab_panes takes the group from the layout of the world of the line, but the snapshot gives the tabs of a pane key with no check of the group of the layout on the screen. Two world layouts with the output comms and worlds = ["*"] share one pane key (Owner::Worlds of the same patterns). If the layout of the current world alpha/aria sets no group on comms and the layout of beta/bryn sets group = "stream", a line [Weather] Rain of bryn in chan-weather makes the tab bryn:chan-weather, and the snapshot of the screen of aria gives the pane of comms the tabs all and bryn:chan-weather, for an output with no group. | crates/mu-model/src/state.rs:651 — "let table = self.layouts.of(Some(world)).table(&key.id);" | In snapshot, give tabs only for a pane key whose group_of(key) is some, as the loop of grouped above it does. Better, in tab_panes take the group of a shared key from group_of(key), the layout on the screen, so a line of another world keys the tabs that the screen shows. Add a test in crates/mu-model/tests/seen.rs with the two world layouts above. |  | severity? should-fix 0.70 | wrong-behaviour |
| R-23 | verify | blocker | in-change | The requirement says that a group number the server does not know reads as no group in a table, and D4 says the same for OutputTable. But layout_file of the server refuses such a number in the table of a SaveLayout plan with InvalidArgument. The test an_unknown_group_number_in_a_saved_layout asserts that refusal. No deviation is recorded in D4, and the sentence of the spec was not changed. | specs/config-store/spec.md > Requirement: The table of an output in the API carries its group — "A group number that the server does not know SHALL read as no group in a table, and SHALL make the server refuse a chang" | Choose one rule and make the code, the spec and D4 agree. To keep the refusal, which loses no group without notice, change the requirement sentence and D4 to say that SaveLayout and EditLayout both refuse an unknown number, and add a scenario for the save that cites the existing test. To follow the current text, make service.rs:372 read an unknown number as no group, and change the test to assert that the save succeeds with no group. |  | severity? should-fix 0.73 | unmet-requirement |
| R-24 | verify | blocker | in-change | a_typed_page_has_no_page_names still passes when the page patterns run on every event and not only on a game line. The typed text `page Bob=hi` matches no page pattern of tinymux, because each one is anchored to a received or an echoed form, so the empty page_names comes from the patterns and not from the rule that only a game line gets page names. It is the only test of the clause 'each event that is not a game line SHALL carry no page_names'. | crates/mu-cli/tests/worlds.rs:802 — ".send_text("alpha/aria", "page Bob=hi")" | In the same test, also send a typed text that a page pattern of tinymux matches, such as `You paged Bob with 'hi'` or `Bob pages: hi`, wait for its player event, and assert that it has no page_names. Then the test fails if the page patterns run on an event that is not a game line. |  |  | false-test |
| R-25 | verify | blocker | deviates-design | mu world match --pages leaves out only the character part of the world id, but the server also leaves out the login name, so the verb does not leave out the own character as the server does. D3 says the verb has no login, but the resolved world that the verb reads holds `login`, which the server reads for the same filter. For the world alpha/jo-ann with the login name Jo Ann and the line `To (Jo Ann, Carol), Bob pages: hi`, the server gives the page names Carol and Bob, and the verb prints `Jo Ann+Carol+Bob`. | specs/player-names/spec.md > Requirement: mu world match --pages shows the other persons of each line — "It SHALL leave out the own character as the server does."; scope basis: design.md > D3: The server finds the other persons of a page — "`mu world match --pages` has no login, so it leaves out only the character part." | In the --pages branch of run_match_names (crates/mu-cli/src/world.rs), also drop each page name whose key equals the login name of `world.login`, trimmed of double quotes as crates/mu-core/src/portal.rs does, for example through one shared helper with NameFinder::event. Correct D3, and add a case with a login name that differs from the character part to the tests of --pages. If only the character part is meant, change the requirement sentence instead, and remove the wrong premise from D3. |  | scope? in-change 0.87; severity? should-fix 0.70 | unmet-requirement |
| R-28 | verify | blocker | in-change | the requirement 'A snapshot gives the tabs of a pane' is PARTIAL: The sentence 'A pane of an output with no `group` SHALL give no tabs.' breaks for a shared pane. Input: the current world alpha/aria has comms with worlds = ["*"] and no group, the layout of beta/bryn has comms with worlds = ["*"] and group = "stream", and bryn sends [Weather] Rain in chan-weather. The snapshot gives the pane of comms on the screen the tabs all and bryn:chan-weather (ver-1). Both scenarios hold and have tests that fail without their behavior. | review > requirement — "A snapshot gives the tabs of a pane" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-29 | verify | blocker | in-change | the requirement 'The table of an output in the API carries its group' is PARTIAL: The sentence 'A group number that the server does not know SHALL read as no group in a table' breaks for this input: a SaveLayout whose plan holds an OutputTable with group number 9. The server answers InvalidArgument and does not save the layout with no group (ver-1). ListLayouts, an absent group, none and an unknown number in an EditLayout change hold, and each scenario has a test that fails without its behavior. | review > requirement — "The table of an output in the API carries its group" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-30 | verify | blocker | in-change | the requirement 'An event of a page names its other persons' is PARTIAL: The code holds: the page patterns run in order on the same text as names.patterns, the first match decides, each name comes one time in any case, and only a game line gets page names. The scenario A typed page has one test, and it has the masked-check finding ver-1: `page Bob=hi` matches no page pattern of tinymux, so the test passes when the page patterns run on every event. | review > requirement — "An event of a page names its other persons" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-31 | verify | blocker | in-change | the requirement 'mu world match --pages shows the other persons of each line' is PARTIAL: The sentence 'It SHALL leave out the own character as the server does.' breaks for a world whose login name differs from the character part of its id. For alpha/jo-ann with the login name Jo Ann and the line `To (Jo Ann, Carol), Bob pages: hi`, the server gives Carol and Bob, and the verb prints `Jo Ann+Carol+Bob`, because NameFinder::line leaves out only the character part (ver-2). The rest holds: stdin, the + join, no line rule, errors on stderr with exit 0, and exit 2 for both flags, and both scenarios have tests that fail without their behavior. | review > requirement — "mu world match --pages shows the other persons of each line" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-26 | verify | should-fix | in-change | covered row 'A line with no other person' has no verification run | review > not-run — "A line with no other person" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-27 | verify | should-fix | in-change | covered row 'One person in two worlds' has no verification run | review > not-run — "One person in two worlds" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-26 | should-fix | accepted | The runs file of round 6 holds a passing run of a_tab_of_persons_takes_the_first_spelling and a_tab_of_an_output_with_worlds_names_its_world, the two tests that had no run. |  |
| R-27 | should-fix | accepted | The runs file of round 6 holds a passing run of a_tab_of_persons_takes_the_first_spelling and a_tab_of_an_output_with_worlds_names_its_world, the two tests that had no run. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 217c0f82fd568dd1cc858ac50d77bd97d185a255 | 0ed2da0b871ed64ba1d28dbaf34f7f728ecfa5d2aac551f7496929d7790b7bdd | 534d21d17aa8 | changes-requested | 14 | 0 | 0 | 0 |  |
| 2 | plan | check | ed603adf2a52b234ae5dcd61aad39104f6de7801 | 3105ba5b4223565549730c96de1d32e6a4d488c6a7b6f993a055c3203cbf59df | 9cb7efd1359e | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 1a6eea9bfb311b0aa5a83efcb87e4657b1ac942a | c9b23a4bda45bc3e3c23cbf930cfd2b22e3c80cd20f5f35ff3b2cb54666564e3 | bba2a0653cd3 | changes-requested | 7 | 0 | 0 | 14 |  |
| 4 | implementation | retry | 02889a307c6f740d78e523ea91d4fb96f88e89f2 | c9b23a4bda45bc3e3c23cbf930cfd2b22e3c80cd20f5f35ff3b2cb54666564e3 | bba2a0653cd3 | approve | 0 | 0 | 0 | 7 |  |
| 5 | implementation | pass | 167ca262fc9046320971563c57991790b1320316 | c9b23a4bda45bc3e3c23cbf930cfd2b22e3c80cd20f5f35ff3b2cb54666564e3 | bba2a0653cd3 | changes-requested | 10 | 0 | 0 | 0 |  |

## Judge

judge: 8 questions, 0.001 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The entries of a tab are in the group Blocks | MET | crates/mu-tui/src/dictionary.rs:15 — "(Group::Blocks, &["block", "pane", "output", "tab"]),"; crates/mu-tui/src/registry.rs:491 — "shared(Group::Blocks, "tab-next"),"; crates/mu-tui/src/registry.rs:492 — "shared(Group::Blocks, "tab-send"),"; crates/mu-model/src/commands.rs:166 — "ArgKind::Text,"; crates/mu-tui/src/keymap.rs:649 — "("leader t n", "tab-next"),"; crates/mu-tui/tests/app.rs:8917 — "for name in ["tab-next ", "tab-send "] {"; crates/mu-tui/tests/keymap.rs:750 — "assert_eq!(nouns, [Group::Blocks]);"; crates/mu-tui/tests/keymap.rs:752 — "assert_eq!(dictionary::check(&rows), [""; 0]);" |  | 5 |
| A pane with a group shows its tabs in the title row | MET | crates/mu-config/src/layout/solve.rs:332 — "let title = is_text(node) && (blocks.len() > 1 \|\| self.titles \|\| grouped);"; crates/mu-tui/src/view.rs:771 — "spans.push(Span::raw(if at == 0 { TAB_DIVIDER } else { TITLE_GAP }));"; crates/mu-tui/src/geometry.rs:110 — "format!("[{name}]")"; crates/mu-tui/tests/update.rs:5657 — "assert_eq!(title_row(&mut model, "main"), "[main] \| [all]");"; crates/mu-config/tests/layout.rs:2377 — "assert_eq!((title(&grouped), title(&plain)), (true, false));" |  | 5 |
| An output can group its lines in tabs | MET | crates/mu-model/src/server.rs:246 — "for pane in std::iter::once(all).chain(tabs) {"; crates/mu-model/src/state.rs:652 — "let Some(group) = table.group else {"; crates/mu-model/src/state/tabs.rs:127 — "front: 0,"; crates/mu-tui/tests/update.rs:5665 — ""[comms] \| [all] chan-public chan-weather""; crates/mu-tui/tests/update.rs:5681 — "assert_eq!(title_row(&mut model, "comms"), "[comms]");"; crates/mu-model/tests/seen.rs:772 — "["[Public] Bob: hi", "[Weather] Rain", "[Public] Ann: yo"]" |  | 5 |
| A group by stream gives a tab for each stream | MET | crates/mu-model/src/state.rs:670 — ".shown_streams(&key.id, streams)"; crates/mu-model/src/state.rs:708 — "if !found.contains(&pane) {"; crates/mu-config/src/layout/table.rs:127 — "if !self.shows(id, streams) {"; crates/mu-model/tests/seen.rs:926 — "["[Public] Bob: hi"],"; crates/mu-config/tests/layout.rs:2361 — "(vec![&shown[0], &shown[2]], Vec::<&StreamName>::new())" |  | 5 |
| A group by player gives a tab for each set of other persons | MET | crates/mu-model/src/state.rs:849 — "let key = name.to_lowercase();"; crates/mu-model/src/state.rs:858 — "keys.sort();"; crates/mu-model/src/state.rs:701 — "\|\| (format!("{lead}{}", names.join("+")), persons),"; crates/mu-cli/tests/client.rs:5989 — "let pane = title_is(&client, "pages", "[pages] \| all [Carol+Bob]").await;"; crates/mu-cli/tests/client.rs:5993 — "assert_eq!(held.count(), 2, "{pane:?}");"; crates/mu-model/tests/seen.rs:957 — "assert_eq!(tab_names(&rig, "comms"), ["[all]", "Carol+Bob"]);" |  | 5 |
| A tab of an output with worlds belongs to one world | MET | crates/mu-model/src/state.rs:666 — "let tab_world = shared.then(\|\| world.to_owned());"; crates/mu-model/src/server.rs:245 — "let tabs = self.tab_panes(key, &id, streams.names(), &event.page_names);"; crates/mu-model/tests/seen.rs:937 — "assert_eq!(tab_names(&rig, "comms"), ["[all]", "aria:Bob", "bryn:Bob"]);"; crates/mu-model/tests/seen.rs:909 — "assert_eq!(tab_names(&rig, "comms"), ["[all]"]);" |  | 5 |
| A pane keeps at most 32 tabs | MET | crates/mu-model/src/state/tabs.rs:159 — "if self.of(key, all).tabs.len() > TABS_MAX {"; crates/mu-model/tests/seen.rs:840 — "assert_eq!(names.len(), 33);"; crates/mu-model/tests/seen.rs:853 — "assert_eq!(tab_texts(&rig, "comms", "chan-c1"), ["[C1] hi", "both"]);" |  | 5 |
| A tab lasts until the layout on the screen changes | MET | crates/mu-model/src/state.rs:327 — "let (dropped, alls) = self.tabs.keep_layout(id);"; crates/mu-model/src/server.rs:212 — "self.layout_id();"; crates/mu-model/src/state/layout_set.rs:170 — "pub(crate) fn has_id(&self, world: Option<&str>, id: LayoutId) -> bool {"; crates/mu-model/tests/seen.rs:878 — "assert_eq!(tab_names(&rig, "comms"), ["[all]"]);"; crates/mu-cli/tests/client.rs:6047 — "title_is(&second, "comms", "[comms] \| [all] chan-public").await;" |  | 5 |
| A bad group makes its layout bad | MET | crates/mu-config/src/layout/table.rs:262 — "format!("outputs.{id}.group: the value is `stream` or `player`"),"; crates/mu-cli/tests/layout.rs:2040 — "bad_layout(&lines, &[FILE, "outputs.main.group", "world"]).await;"; crates/mu-cli/tests/layout.rs:47 — "matching.len() == 1 && output.status.code() == Some(1) && stdout(&output).is_empty(),"; crates/mu-cli/tests/layout.rs:2050 — "&& text.lines().any(\|line\| line == "group = \\"stream\\"")" |  | 5 |
| A command says which tab the client showed | MET | crates/mu-model/src/key.rs:138 — "Some(ShownTab {"; crates/mu-tui/src/update.rs:1517 — "let sent = model.core().send(model.seen.seen(), text, mode);"; crates/mu-tui/src/model.rs:369 — "self.core.run(self.seen.seen(), command);"; crates/mu-model/tests/seen.rs:816 — "assert_eq!(rig.seen().tabs, [shown]);" |  | 5 |
| A snapshot gives the tabs of a pane | PARTIAL | crates/mu-model/src/state.rs:316 — ".map_or_else(Vec::new, tabs::PaneTabs::infos),"; crates/mu-model/src/state.rs:651 — "let table = self.layouts.of(Some(world)).table(&key.id);"; crates/mu-model/tests/seen.rs:767 — "tab_texts(&rig, "comms", "chan-public")," | The sentence 'A pane of an output with no `group` SHALL give no tabs.' breaks for a shared pane. Input: the current world alpha/aria has comms with worlds = ["*"] and no group, the layout of beta/bryn has comms with worlds = ["*"] and group = "stream", and bryn sends [Weather] Rain in chan-weather. The snapshot gives the pane of comms on the screen the tabs all and bryn:chan-weather (ver-1). Both scenarios hold and have tests that fail without their behavior. | 5 |
| A step of a tab needs the shown tab | MET | crates/mu-model/src/commands.rs:486 — "let layout = focused == seen.focus.as_deref() && self.layouts.has_id(focused, seen.layout);"; crates/mu-model/src/state/layout_set.rs:171 — "id == self.last_id && self.is_stamped(world)"; crates/mu-model/src/tab_commands.rs:71 — "self.front_tab(id) == shown.map(\|shown\| shown.tab)"; crates/mu-model/tests/seen.rs:1016 — "assert_eq!(rig.changed(), [], "{command:?}");"; crates/mu-model/tests/seen.rs:1030 — "["all", "[chan-public]", "chan-weather"]" |  | 5 |
| The entry tab-send writes a page for the tab | MET | crates/mu-model/src/tab_commands.rs:117 — "let [id] = panes.as_slice() else {"; crates/mu-model/src/tab_commands.rs:156 — ".and_then(\|(world, line)\| self.send_text(Some(&world), &line, SendMode::Whole));"; crates/mu-config/src/reply_form.rs:81 — "joined.join(", "),"; crates/mu-cli/tests/client.rs:6086 — "("alpha/aria", "page Bob=see you")"; crates/mu-cli/tests/client.rs:6102 — "assert_eq!(event.text, "page \\"Jo Ann\\" Bob=:waves");"; crates/mu-model/tests/seen.rs:1122 — "assert_eq!(sends(&rig), [(BRYN.to_owned(), "page Bob=hi".to_owned())]);" |  | 5 |
| The entry tab-send refuses with a reason | MET | crates/mu-model/src/commands.rs:374 — "&& let Err(reason) = self.reply_check(text)"; crates/mu-model/src/tab_commands.rs:125 — "return Err(all_in_front());"; crates/mu-model/src/tab_commands.rs:147 — ".ok_or_else(\|\| no_page_form(&world))?;"; crates/mu-model/tests/seen.rs:1189 — "assert_eq!(sent, Sent::Refused, "{word}");"; crates/mu-cli/tests/client.rs:6144 — "editor_rows(rows, 1)[0].starts_with(text)"; crates/mu-cli/tests/client.rs:6194 — "refused(&mut session, &mut client, "/tab-send hi", "pages and talk").await;" |  | 5 |
| The entry tab-send needs the shown tab | MET | crates/mu-model/src/commands.rs:370 — "return Sent::Refused;"; crates/mu-model/src/commands.rs:497 — "Needs::TabOrWarning => self.hint(Level::Warning, TAB_CHANGED),"; crates/mu-model/tests/seen.rs:1070 — "assert_eq!(rig.send_seen(&seen, "/tab-send hi"), Sent::Refused);"; crates/mu-model/tests/seen.rs:1075 — ""the tab on the screen changed first, so this command sent nothing"" |  | 5 |
| The table of an output in the API carries its group | PARTIAL | crates/mu-server/src/service.rs:347 — "group: output_group(table.group.as_deref()).into(),"; crates/mu-server/src/service.rs:423 — "let group = known_group(change.group)?;"; crates/mu-server/src/service.rs:372 — "group: known_group(table.group).map(group_text)?,"; crates/mu-cli/tests/client_library.rs:866 — "let (answer, before, after) = changed_group(false, Some(9)).await;" | The sentence 'A group number that the server does not know SHALL read as no group in a table' breaks for this input: a SaveLayout whose plan holds an OutputTable with group number 9. The server answers InvalidArgument and does not save the layout with no group (ver-1). ListLayouts, an absent group, none and an unknown number in an EditLayout change hold, and each scenario has a test that fails without its behavior. | 5 |
| The flag group of mu layout output-set takes the value of the command | MET | crates/mu-cli/src/layout_verb.rs:195 — "let group = group_value(text)"; crates/mu-config/src/layout/table.rs:67 — "pub fn group_value(text: &str) -> Result<Option<Group>, (String, &'static str)> {"; crates/mu-cli/tests/layout.rs:2065 — "shown.iter().any(\|line\| line == "group = \\"player\\""),"; crates/mu-cli/tests/layout.rs:1227 — "output.status.code() == Some(1) && stderr(&output).contains(word)," |  | 5 |
| ListWorlds gives the page form of a world | MET | crates/mu-server/src/service.rs:1133 — ".map_or("", \|names\| names.names.reply().as_str()),"; crates/mu-server/src/convert.rs:92 — "reply_form: reply_form.to_owned(),"; crates/mu-cli/tests/client_library.rs:935 — "assert_eq!(reply_form_of("").await, "page {names}={text}");"; crates/mu-cli/tests/client_library.rs:940 — "assert_eq!(reply_form_of("[names]\\nreply = \\"\\"\\n").await, "");" |  | 5 |
| The default sequences of the panes | MET | crates/mu-tui/src/keymap.rs:649 — "("leader t n", "tab-next"),"; crates/mu-tui/src/keymap.rs:785 — "for (text, entry) in Self::DEFAULT_SEQUENCES {"; crates/mu-tui/tests/update.rs:5856 — "title_row(&mut model, "comms"),"; crates/mu-tui/tests/update.rs:5858 — ""[comms] \| all [chan-public] chan-weather""; crates/mu-tui/tests/keymap.rs:551 — "assert_eq!("; crates/mu-tui/tests/app.rs:7789 — "assert!(top.starts_with("[alpha/aria] "), "{top}");" |  | 5 |
| A key or a click picks the block of a stack | MET | crates/mu-tui/src/update.rs:1062 — "let tab = crate::geometry::tab_cells(model, pane)"; crates/mu-tui/src/geometry.rs:95 — "let width = \|text: &str\| u16::try_from(text.width()).unwrap_or(u16::MAX);"; crates/mu-model/src/state/tabs.rs:66 — "pub(crate) fn show(&mut self, id: TabId) -> bool {"; crates/mu-tui/tests/update.rs:5919 — "assert_eq!(title_row(&mut model, "pages"), "[pages] \| all José [Bob]");"; crates/mu-tui/tests/update.rs:5762 — ""[main] notices \| all [chan-public]""; crates/mu-tui/tests/app.rs:4277 — "assert_eq!(screen(&mut app)[0], "main [notices]");" |  | 5 |
| The output-set command sets the group | MET | crates/mu-model/src/layouts.rs:40 — "("group", _) => Ok(TableChange {"; crates/mu-config/src/layout/table.rs:69 — "GROUP_NONE => Ok(None),"; crates/mu-model/src/layouts.rs:177 — "self.save_shown();"; crates/mu-tui/tests/update.rs:5831 — "assert_eq!(title_row(&mut model, "main"), "[main] \| [all]");"; crates/mu-tui/tests/update.rs:5833 — "assert!(!model.layout().outputs().contains_key(&block("main")));"; crates/mu-tui/tests/update.rs:5846 — "assert_eq!(model.layout(), &before, "{text}");" |  | 5 |
| The entry tab-next shows the next tab | MET | crates/mu-model/src/tab_commands.rs:78 — "let Some((id, _)) = self.grouped_blocks().into_iter().next() else {"; crates/mu-model/src/state/tabs.rs:62 — "self.front = (self.front + 1) % self.tabs.len();"; crates/mu-model/src/texts.rs:33 — ""the screen shows no tabs, so /tab-next changed nothing".to_owned()"; crates/mu-tui/tests/update.rs:5779 — ""[comms] \| [all] chan-public chan-weather","; crates/mu-tui/tests/update.rs:5815 — "assert_eq!(title_row(&mut model, "pages"), "[pages] \| [all] Bob");"; crates/mu-model/tests/seen.rs:1048 — "assert!(alert.text.contains("no tabs"), "{}", alert.text);" |  | 5 |
| An event of a page names its other persons | PARTIAL | crates/mu-core/src/player_names.rs:291 — "let pages = patterns.pages(matches, &mut errors, text);"; crates/mu-core/src/player_names.rs:105 — "return captures"; crates/mu-server/src/convert.rs:130 — "page_names: texts(&found.pages),"; crates/mu-cli/tests/worlds.rs:777 — "(vec!["Bob".to_owned()], vec!["Bob".to_owned()], vec![])"; crates/mu-cli/tests/worlds.rs:784 — "assert_eq!(events[0].page_names, ["Jo Ann", "Bob"]);"; crates/mu-core/src/player_names.rs:518 — "assert_eq!(pages(&found), ["Bob"]);" | The code holds: the page patterns run in order on the same text as names.patterns, the first match decides, each name comes one time in any case, and only a game line gets page names. The scenario A typed page has one test, and it has the masked-check finding ver-1: `page Bob=hi` matches no page pattern of tinymux, so the test passes when the page patterns run on every event. | 5 |
| Page names are not stored and change no other name | MET | crates/mu-server/src/service.rs:217 — "names(&event.world).map_or_else(Found::default, \|names\| finder.event(&event, &names));"; crates/mu-server/src/convert.rs:128 — "player_names: texts(&found.names),"; crates/mu-cli/tests/worlds.rs:842 — "(line.to_owned(), vec!["Bob".to_owned()], vec![])"; crates/mu-cli/tests/worlds.rs:870 — "assert_eq!(first.page_names, ["Bob"]);" |  | 5 |
| The names of a page come from each group of the match | MET | crates/mu-core/src/player_names.rs:120 — "fn page_list(text: &str) -> impl Iterator<Item = PlayerName> + '_ {"; crates/mu-core/src/player_names.rs:131 — "fn without_mark(name: &str) -> &str {"; crates/mu-core/src/player_names.rs:242 — "found.pages.retain(other);"; crates/mu-core/src/player_names.rs:499 — "assert_eq!(pages(&found), ["Carol", "Jo Ann", "Dan", "Bob"]);"; crates/mu-cli/tests/world_config.rs:4058 — "format!("Carol+Jo Ann+Bob\\t{line}\\n")" |  | 5 |
| mu world match --pages shows the other persons of each line | PARTIAL | crates/mu-cli/src/world.rs:60 — "#[arg(long, conflicts_with = "names")]"; crates/mu-cli/src/world.rs:534 — "let found = finder.line(&world.id, &world.names, world.match_kib, &line);"; crates/mu-cli/tests/world_config.rs:4048 — ""Bob\\tBob pages: hi\\nBob+Carol\\tYou paged (Bob, Carol) with 'hi'\\n\\thello\\n""; crates/mu-cli/tests/world_config.rs:4077 — "assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));" | The sentence 'It SHALL leave out the own character as the server does.' breaks for a world whose login name differs from the character part of its id. For alpha/jo-ann with the login name Jo Ann and the line `To (Jo Ann, Carol), Bob pages: hi`, the server gives Carol and Bob, and the verb prints `Jo Ann+Carol+Bob`, because NameFinder::line leaves out only the character part (ver-2). The rest holds: stdin, the + join, no line rule, errors on stderr with exit 0, and exit 2 for both flags, and both scenarios have tests that fail without their behavior. | 5 |
| The keys reply and pages of the table names | MET | crates/mu-config/src/reply_form.rs:31 — "if form.chars().count() > REPLY_MAX {"; crates/mu-config/src/reply_form.rs:44 — "if names_at > text_at \|\| braces != 4 {"; crates/mu-core/src/world/check.rs:272 — "check_name_items("names.pages", patterns)?;"; crates/mu-core/src/world/check.rs:235 — "if named && regex.captures_len() < 2 {"; crates/mu-cli/tests/world_config.rs:3849 — "fails_naming(&form(text), &["games/alpha.toml", "names.reply"]);"; crates/mu-cli/tests/world_config.rs:3862 — "fails_naming(&list(items), &["games/alpha.toml", "names.pages"]);" |  | 5 |
| A bad page form or page pattern is an error | MET | crates/mu-core/src/world/check.rs:476 — "mu_config::ReplyForm::new(names.reply.as_deref().unwrap_or_default())"; crates/mu-core/src/world/resolve.rs:320 — "reply: Some(String::new()),"; crates/mu-core/src/world/resolve.rs:619 — "names.reply.as_deref().unwrap_or_default(),"; crates/mu-core/src/world/resolve.rs:979 — "(world.names.reply().is_empty(), world.names.pages().len())," |  | 5 |
| A later layer replaces the page form and the page patterns | MET | crates/mu-core/src/world/merge.rs:25 — "figment = figment.merge(Named::new(place.to_string(), Serialized::defaults(layer)));"; crates/mu-core/src/world/resolve.rs:59 — ""names.reply","; crates/mu-cli/src/world.rs:626 — ""names.reply" => world.names.reply().as_str().into(),"; crates/mu-cli/tests/world_config.rs:3871 — "names.contains(&"reply = \\"+page {names}={text}\\" # games/alpha.toml"),"; crates/mu-cli/tests/world_config.rs:3877 — ".any(\|line\| line.starts_with("pages = [") && line.ends_with("] # built-in tinymux"))," |  | 5 |
| Each built-in type sets its page form | MET | crates/mu-core/src/world/types/tinymux.toml:17 — "reply = "page {names}={text}""; crates/mu-core/src/world/types/pennmush.toml:1 — "extends = "tinymux""; crates/mu-core/src/world/types/rhostmush.toml:1 — "extends = "tinymux""; crates/mu-core/src/world/types/evennia.toml:17 — "reply = "page {names}={text}""; crates/mu-core/src/world/types/aresmush.toml:14 — "reply = "page {names}={text}""; crates/mu-cli/tests/world_config.rs:4032 — "let line = format!("reply = \\"page {{names}}={{text}}\\" # built-in {source}");" |  | 5 |
| The page patterns of the built-in types find both sides of a page | MET | crates/mu-core/src/world/types/tinymux.toml:21 — "'''^(?:To \\(([^)]*)\\), )?([^,:="()\\[\\]“”]+?) pages: ''',"; crates/mu-core/src/world/types/pennmush.toml:11 — "'''^([^,:="()\\[\\]“”]+?)(?: \\([^)]*\\))? pages(?: ([^:]+))?: ''',"; crates/mu-core/src/world/types/rhostmush.toml:13 — "'''^You paged (.+?) with '''',"; crates/mu-core/src/world/types/evennia.toml:20 — "'''^You paged (.+?) with: '''',"; crates/mu-core/src/world/types/aresmush.toml:16 — "'''^<PM> \\(to ([^)]*)\\) ([^\\s,:="()\\[\\]“”<>]+?)(?:'s)?(?=[\\s,.!?;:]\|$)''',"; crates/mu-core/src/player_names.rs:120 — "fn page_list(text: &str) -> impl Iterator<Item = PlayerName> + '_ {"; crates/mu-cli/tests/world_config.rs:3910 — "assert_eq!(fields.len(), lines.len(), "{text}");"; crates/mu-cli/tests/world_config.rs:3928 — "pages_of("tinymux", &lines),"; crates/mu-cli/tests/world_config.rs:4011 — "pages_of("aresmush", &lines)," |  | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The help lists the entries of a tab | crates/mu-tui/tests/app.rs: the_help_lists_the_entries_of_a_tab | covered | pass | 5 |
| The dictionary holds the noun | crates/mu-tui/tests/keymap.rs: the_entries_of_a_tab_are_in_blocks | covered | pass | 5 |
| One text pane with a group | crates/mu-tui/tests/update.rs: one_text_pane_with_a_group | covered | pass | 5 |
| All lines in the tab all | crates/mu-tui/tests/update.rs: all_lines_in_the_tab_all | covered | pass | 5 |
| An output with no group | crates/mu-tui/tests/update.rs: an_output_with_no_group_has_no_tabs | covered | pass | 5 |
| A line of two shown streams | crates/mu-model/tests/seen.rs: a_line_of_two_shown_streams | covered | pass | 5 |
| A stream that the output omits | crates/mu-config/tests/layout.rs: the_streams_that_a_table_shows | covered | pass | 5 |
| The two sides of a talk | crates/mu-cli/tests/client.rs: the_two_sides_of_a_talk | covered | pass | 5 |
| A page to several characters | crates/mu-cli/tests/client.rs: a_page_to_several_characters | covered | pass | 5 |
| A line with no other person | crates/mu-cli/tests/client.rs: a_line_with_no_other_person; crates/mu-model/tests/seen.rs: a_tab_of_persons_takes_the_first_spelling | covered | not-run | 5 |
| A notice of the client | crates/mu-model/tests/seen.rs: a_notice_keys_no_tab | covered | pass | 5 |
| One person in two worlds | crates/mu-cli/tests/client.rs: one_person_in_two_worlds; crates/mu-model/tests/seen.rs: a_tab_of_an_output_with_worlds_names_its_world | covered | not-run | 5 |
| The 33rd channel | crates/mu-model/tests/seen.rs: the_33rd_channel_shows_only_in_all | covered | pass | 5 |
| A new layout drops the tabs | crates/mu-model/tests/seen.rs: a_new_layout_drops_the_tabs | covered | pass | 5 |
| A new client makes the tabs from the journal | crates/mu-cli/tests/client.rs: a_new_client_makes_the_tabs_from_the_journal | covered | pass | 5 |
| An unknown group | crates/mu-cli/tests/layout.rs: an_unknown_group_in_a_file | covered | pass | 5 |
| The two values | crates/mu-cli/tests/layout.rs: the_two_groups_in_a_file | covered | pass | 5 |
| The shown tabs in a snapshot | crates/mu-model/tests/seen.rs: the_shown_tabs_in_a_snapshot | covered | pass | 5 |
| The tabs of a pane | crates/mu-model/tests/seen.rs: the_tabs_of_a_pane | covered | pass | 5 |
| A new tab gives a change | crates/mu-model/tests/seen.rs: a_new_tab_gives_a_change | covered | pass | 5 |
| The layout changed before a step | crates/mu-model/tests/seen.rs: the_layout_changed_before_a_tab_step | covered | pass | 5 |
| Two steps from one snapshot | crates/mu-model/tests/seen.rs: two_tab_steps_from_one_snapshot | covered | pass | 5 |
| A reply to one person | crates/mu-cli/tests/client.rs: a_reply_to_one_person | covered | pass | 5 |
| A reply to two persons | crates/mu-cli/tests/client.rs: a_reply_to_two_persons | covered | pass | 5 |
| A reply goes to the world of the tab | crates/mu-cli/tests/client.rs: a_reply_goes_to_the_world_of_the_tab; crates/mu-model/tests/seen.rs: a_reply_goes_to_the_world_of_the_tab | covered | pass | 5 |
| The tab all | crates/mu-cli/tests/client.rs: a_reply_in_the_tab_all | covered | pass | 5 |
| No pane of persons | crates/mu-cli/tests/client.rs: a_reply_with_no_pane_of_persons | covered | pass | 5 |
| Two panes of persons | crates/mu-cli/tests/client.rs: a_reply_with_two_panes_of_persons | covered | pass | 5 |
| A world with no page form | crates/mu-cli/tests/client.rs: a_reply_on_a_world_with_no_page_form | covered | pass | 5 |
| No text | crates/mu-cli/tests/client.rs: a_reply_with_no_text | covered | pass | 5 |
| Another tab in front | crates/mu-model/tests/seen.rs: another_tab_in_front_before_a_reply | covered | pass | 5 |
| The group in a list of layouts | crates/mu-cli/tests/client_library.rs: the_group_in_a_list_of_layouts | covered | pass | 5 |
| An absent group in a change | crates/mu-cli/tests/client_library.rs: an_absent_group_in_a_change | covered | pass | 5 |
| A group of none in a change | crates/mu-cli/tests/client_library.rs: a_group_of_none_in_a_change | covered | pass | 5 |
| An unknown group number in a change | crates/mu-cli/tests/client_library.rs: an_unknown_group_number_in_a_change | covered | pass | 5 |
| A group from the command line | crates/mu-cli/tests/layout.rs: a_group_from_the_command_line | covered | pass | 5 |
| A bad group from the command line | crates/mu-cli/tests/layout.rs: a_bad_group_from_the_command_line | covered | pass | 5 |
| The page form of a configured world | crates/mu-cli/tests/client_library.rs: the_page_form_of_a_configured_world | covered | pass | 5 |
| A game with no page form | crates/mu-cli/tests/client_library.rs: a_game_with_no_page_form | covered | pass | 5 |
| The leader opens the help | crates/mu-tui/tests/app.rs: the_leader_opens_the_help | covered | pass | 5 |
| The leader starts arrange mode | crates/mu-tui/tests/arrange.rs: the_leader_starts_arrange_mode; crates/mu-tui/tests/arrange.rs: the_letters | covered | pass | 5 |
| Each default key of an entry still works | crates/mu-tui/tests/app.rs: each_default_chord_still_works | covered | pass | 5 |
| The leader opens a quote | crates/mu-tui/tests/app.rs: the_leader_opens_a_quote | covered | pass | 5 |
| The leader stops a send | crates/mu-tui/tests/app.rs: the_leader_stops_a_send | covered | pass | 5 |
| The leader changes the world | crates/mu-tui/tests/app.rs: the_leader_changes_the_world | covered | pass | 5 |
| The old focus letter does nothing | crates/mu-tui/tests/app.rs: the_old_focus_letter_does_nothing | covered | pass | 5 |
| The leader steps a tab | crates/mu-tui/tests/update.rs: the_leader_steps_a_tab | covered | pass | 5 |
| A click on a title | crates/mu-tui/tests/app.rs: a_click_on_a_title | covered | pass | 5 |
| A click on a tab | crates/mu-tui/tests/update.rs: a_click_on_a_tab; a_click_on_a_tab_after_a_wide_name | covered | pass | 5 |
| pane-next leaves the tab | crates/mu-tui/tests/update.rs: pane_next_leaves_the_tab | covered | pass | 5 |
| Set and remove a group | crates/mu-tui/tests/update.rs: set_and_remove_a_group | covered | pass | 5 |
| A bad group | crates/mu-tui/tests/update.rs: a_bad_group | covered | pass | 5 |
| Step through the tabs | crates/mu-tui/tests/update.rs: step_through_the_tabs | covered | pass | 5 |
| Two panes with a group | crates/mu-tui/tests/update.rs: two_panes_with_a_group | covered | pass | 5 |
| No pane with a group | crates/mu-tui/tests/update.rs: no_pane_with_a_group; crates/mu-model/tests/seen.rs: a_tab_step_with_no_tabs | covered | pass | 5 |
| A page that the player gets and one that the player sends | crates/mu-cli/tests/worlds.rs: page_names_in_both_directions | covered | pass | 5 |
| A page to several characters | crates/mu-cli/tests/worlds.rs: page_names_of_a_page_to_several | covered | pass | 5 |
| A line that is no page | crates/mu-cli/tests/worlds.rs: a_line_that_is_no_page_has_no_page_names | covered | pass | 5 |
| A typed page | crates/mu-cli/tests/worlds.rs: a_typed_page_has_no_page_names | partial | pass | 5 |
| Page names after a restart of the server | crates/mu-cli/tests/worlds.rs: page_names_after_a_restart | covered | pass | 5 |
| Aliases and marks | crates/mu-cli/tests/world_config.rs: aliases_and_marks | covered | pass | 5 |
| Pages in both directions | crates/mu-cli/tests/world_config.rs: pages_in_both_directions | covered | pass | 5 |
| Two flags | crates/mu-cli/tests/world_config.rs: two_name_flags | covered | pass | 5 |
| The edges of a page form | crates/mu-cli/tests/world_config.rs: the_edges_of_a_page_form | covered | pass | 5 |
| The edges of the page patterns | crates/mu-cli/tests/world_config.rs: the_edges_of_the_page_patterns | covered | pass | 5 |
| No layer sets the keys | crates/mu-core/src/world/resolve.rs: no_layer_sets_the_page_keys | covered | pass | 5 |
| A game with its own page form | crates/mu-cli/tests/world_config.rs: a_game_with_its_own_page_form | covered | pass | 5 |
| The page form of each type | crates/mu-cli/tests/world_config.rs: the_page_form_of_each_type | covered | pass | 5 |
| Pages of TinyMUX | crates/mu-cli/tests/world_config.rs: pages_of_tinymux_name_both_sides | covered | pass | 5 |
| Pages of PennMUSH | crates/mu-cli/tests/world_config.rs: pages_of_pennmush_name_both_sides | covered | pass | 5 |
| Pages of RhostMUSH | crates/mu-cli/tests/world_config.rs: pages_of_rhostmush_name_both_sides | covered | pass | 5 |
| Pages of Evennia | crates/mu-cli/tests/world_config.rs: pages_of_evennia_name_both_sides | covered | pass | 5 |
| Pages of AresMUSH | crates/mu-cli/tests/world_config.rs: pages_of_aresmush_name_both_sides | covered | pass | 5 |

### Not run

- A line with no other person: no verification run names a_tab_of_persons_takes_the_first_spelling
- One person in two worlds: no verification run names a_tab_of_an_output_with_worlds_names_its_world

## Verification runs

- exit 0: `openspec validate output-groups --strict` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_sender_of_a_page)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --locked` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(groups_in_a_file) + test(unknown_group_in_a_file)'` (round 5)
- exit 0: `cargo nextest run -p mu-core -p mu-cli --locked -E 'test(page_form) + test(page_patterns) + test(page_keys) + test(written_reply)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(page_pattern) + test(group_gives_names) + test(once_in_any_case) + test(own_character)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(both_sides) + test(page_form_of_each_type) + test(pages_in_both_directions) + test(aliases_and_marks) + test(two_name_flags)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test worlds --test client_library --locked -E 'test(page_names) + test(page_form) + test(group_in_a) + test(group_of_none) + test(group_number) + test(reads_old_events)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(group_from_the_command_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-model -p mu-cli --locked -E 'package(mu-model) + test(=the_interface_of_mu_model_holds_owned_values)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --locked` (round 5)
- exit 0: `cargo nextest run -p mu-tui -p mu-config --locked` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(talk) + test(to_several_characters) + test(no_other_person) + test(two_worlds) + test(tabs_from_the_journal) + test(older_build_keeps_one_log) + test(reply)'` (round 5)
- exit 0: `mise run lint:changes` (round 5)
- exit 0: `mise run check` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_help_lists_the_entries_of_a_tab)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test keymap --locked -E 'test(=the_entries_of_a_tab_are_in_blocks)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=one_text_pane_with_a_group)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=all_lines_in_the_tab_all)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=an_output_with_no_group_has_no_tabs)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_line_of_two_shown_streams)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=the_streams_that_a_table_shows)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_two_sides_of_a_talk)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_page_to_several_characters)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_line_with_no_other_person)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_notice_keys_no_tab)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=one_person_in_two_worlds)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_33rd_channel_shows_only_in_all)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_new_layout_drops_the_tabs)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_new_client_makes_the_tabs_from_the_journal)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_unknown_group_in_a_file)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_two_groups_in_a_file)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_shown_tabs_in_a_snapshot)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_tabs_of_a_pane)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_new_tab_gives_a_change)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_layout_changed_before_a_tab_step)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=two_tab_steps_from_one_snapshot)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_to_one_person)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_to_two_persons)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_reply_goes_to_the_world_of_the_tab)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_in_the_tab_all)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_with_no_pane_of_persons)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_with_two_panes_of_persons)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_on_a_world_with_no_page_form)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_with_no_text)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=another_tab_in_front_before_a_reply)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=the_group_in_a_list_of_layouts)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=an_absent_group_in_a_change)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_group_of_none_in_a_change)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=an_unknown_group_number_in_a_change)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_group_from_the_command_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_bad_group_from_the_command_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=the_page_form_of_a_configured_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_game_with_no_page_form)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_the_help)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=each_default_chord_still_works)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_a_quote)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_stops_a_send)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_changes_the_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_old_focus_letter_does_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_leader_steps_a_tab)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_click_on_a_title)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_click_on_a_tab)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=pane_next_leaves_the_tab)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=set_and_remove_a_group)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_bad_group)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=step_through_the_tabs)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=two_panes_with_a_group)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=page_names_in_both_directions)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=page_names_of_a_page_to_several)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_line_that_is_no_page_has_no_page_names)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_typed_page_has_no_page_names)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=page_names_after_a_restart)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=aliases_and_marks)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pages_in_both_directions)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=two_name_flags)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_a_page_form)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_page_patterns)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/no_layer_sets_the_page_keys$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_game_with_its_own_page_form)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_page_form_of_each_type)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pages_of_tinymux_name_both_sides)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pages_of_pennmush_name_both_sides)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pages_of_rhostmush_name_both_sides)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pages_of_evennia_name_both_sides)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pages_of_aresmush_name_both_sides)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_leader_starts_arrange_mode)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_letters)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_tab_step_with_no_tabs)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=no_pane_with_a_group)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_click_on_a_tab_after_a_wide_name)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_shared_pane_of_another_layout_is_not_on_the_screen)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_new_layout_drops_the_state_of_each_tab)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=an_unknown_group_number_in_a_saved_layout)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_new_page_pattern_reads_old_events)'` (round 5)

## Dropped

None.

## Lens notes

- verify: All 19 tasks of apply.json are done, so no open-task finding.
- verify: The read checks of tasks 7.1, 7.2 and 7.3 hold at head: commands.md lists tab in the nouns of Blocks and the rows of tab-next (leader t n) and tab-send, which agree with registry.rs and SHARED_ENTRIES; glossary.md names the tabs of the tabs block, of a stack and of a group; command-names.md rule 4 names the tab- prefix; layouts.md has a pane by person and a reply; configuration.md gives reply and pages; layout-model.md names group.
- verify: R-15: the glossary entry tab now says that the block tabs on the top row has one tab for each world, so the defect is gone.
- verify: R-16 to R-21 belong to requirements of other batches, so this batch did not check them.
- verify: The two tests of this requirement are synchronous unit tests with no wait.
- verify: I2 names crates/mu-model/src/state.rs as its Enforced path. The limit check is in its child module crates/mu-model/src/state/tabs.rs line 159, which tab_panes of state.rs calls at line 697. I read this as the module state enforcing I2, so I wrote no invariant-elsewhere finding. The design could name state/tabs.rs.
- verify: a_line_with_no_other_person in crates/mu-cli/tests/client.rs reads the title row through from_column, which trims trailing spaces. So a tab with an empty name would not show in that test. The empty-name case is caught by a_tab_of_persons_takes_the_first_spelling and by the property test each_line_is_in_all_and_in_its_tabs, so the scenario stays covered.
- verify: The sentence 'The core SHALL make no notice for it' of the 32-tab limit holds in the code: Tabs::tab returns None and no caller makes a notice. No test asserts that no notice is made, and no scenario states it.
- verify: The waits of the_two_sides_of_a_talk and a_page_to_several_characters (R-16, R-17) now wait for the second line in the tab all before /tab-next. server.rs pushes each line to all and to its tabs in the same event, and the TUI reads tab lines from the core in-process (model/panes.rs Source::new), so the later reads see both lines.
- verify: R-18 fix seen: has_its_layout of crates/mu-model/src/commands.rs now checks LayoutSet::has_id with no stamp, so a command check no longer drops the tabs. Requirement A tab lasts until the layout on the screen changes still holds, because snapshot and each event stamp the layout (state.rs 292, server.rs 212).
- verify: R-18 and R-20 are gone at head: has_its_layout reads LayoutSet::has_id, which stamps no new id, and the_layout_changed_before_a_tab_step now runs the commands with no line after the new configuration.
- verify: The clause about another current world in A step of a tab needs the shown tab and The entry tab-send needs the shown tab rests on the focus check of has_its_layout, which each_layout_command_stops_after_a_move_of_the_focus tests for the layout commands only. No scenario names this clause, so it lowers no grade.
- verify: The refusal tests of crates/mu-cli/tests/client.rs read the server events from the first event (Session::until keeps each event from the start), so first_input_is_the_marker proves that no reply reached the server before the marker.
- verify: unlisted-edge: the mirror of ver-1. If the layout on the screen sets group = "stream" on a shared output and the layout of another world sets no group on it, a line of that world goes only to the tab all, because tab_panes reads the table of the world of the line.
- verify: The client side of the first sentence holds: plan::layout_file of mu-model reads an unknown number as no group (crates/mu-model/src/plan.rs:21). No test covers that read, but no scenario names it.
- verify: a_bad_group_from_the_command_line uses the value players on the output comms where the scenario names world on pages. The path through group_value is the same, and the test asserts exit status 1, the text --group: players and the unchanged bytes of the file.
- verify: The new tests of this batch are request and answer calls on a started server, and none relies on a wait for a state of another component.
- verify: The 17 entries of Keymap::DEFAULT_SEQUENCES match the list of the requirement one to one, and the_default_sequences_follow_the_leader in crates/mu-tui/tests/keymap.rs asserts that the default keymap binds exactly those sequences and no other after the leader.
- verify: Batch 5 reads no read check of tasks.md, as the batch rules say.
- verify: R-19 and R-21 stay closed: tab_cells of crates/mu-tui/src/geometry.rs now measures each cell with UnicodeWidthStr::width, and title_row of view.rs draws the same texts and gaps, so the click ranges match the drawn names. a_click_on_a_tab_after_a_wide_name fails with the byte length of the old code.
- verify: title_cells still measures block ids by bytes, but a block id is ASCII (crates/mu-config/src/layout/step.rs), so its ranges equal its display width.
- verify: no_pane_with_a_group of update.rs checks only that a row contains `no tabs`, not that the row is a warning; a_tab_step_with_no_tabs of seen.rs reads the alert of the snapshot, which show_notice sets only for a warning or an error, so the scenario is covered.
- verify: a_new_page_pattern_reads_old_events waits for SETTINGS_APPLIED. Session::apply_open calls publish before on_replace records that event (crates/mu-core/src/session.rs 1050 and 1019), so the new page patterns are published before the test opens its second stream. The wait proves the state.
- verify: EventKind::Line always has Source::Game (crates/mu-core/src/event.rs 151), so the arm (EventKind::Line, _) of NameFinder::event gives page names only to game lines.
- verify: unlisted-edge: a pose in a page from a person whose name has a space, such as `From afar, Jo Ann waves` on tinymux, gives the tab `Jo`, because the pose patterns stop the name at a space. In their default setup the servers allow no space in a player name, so the requirement holds. Design `Not covered` does not list this case.
- verify: The SHALL sentence of `A later layer replaces the page form and the page patterns` also covers `names.pages`. The figment merge of crates/mu-core/src/world/merge.rs replaces a list, as it does for `names.patterns`. No test asserts that a game list replaces the tinymux list, because `aliases_and_marks` would give the same result if the lists were joined. The one scenario covers only `reply`, so this lowers no grade.
- verify: `ReplyForm` is in crates/mu-config/src/reply_form.rs, not in crates/mu-core. `Names` of crates/mu-core/src/world/names.rs holds it, as D2 says, so mu-model can use the type without a dependency on mu-core. This is no drift.
- verify: Verification runs 5, 7, 77-86 passed (exit 0). They cover each scenario of this batch, and no run failed.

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
| R-15 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Docs"],"Verify by a read of `docs/src/content/docs/glossary.md`: a reader learns what a tab is in each row where it shows."] | resolved | resolved in round 4 from fixed d0294a2b3ac1c4252777650cf26101cf9977b0fa | 3 |  | severity? should-fix 0.80 | The read check of task 7.1 on glossary.md does not hold: the entry tab defines a tab only as a name on the title row of a pane, so a reader does not learn that each world of the tabs block on the top row is a tab, which clarify Q2 names as one of the rows where a tab shows. |
| R-16 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",5957] | resolved | resolved in round 4 from fixed 3b913663a34d4c99317e9c3609c98aa5db708fb1 | 3 |  | severity? should-fix 0.68 | the_two_sides_of_a_talk waits only for the tab Bob in the title row. The first line alone makes that tab, because the second line has the same key and does not change the title. The test then asserts that the tab holds the second line too, with no wait for it. ScriptedGame sends each line as its own write, and server.rs pushes each event to its tab when it arrives. So this order fails with correct code: the server sends event 1, the client draws the tab Bob, the test types /tab-next, the client draws 'all [Bob]' with line 1 only, and the test reads the rows before event 2 reaches the client. |
| R-17 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",5975] | resolved | resolved in round 4 from fixed 3b913663a34d4c99317e9c3609c98aa5db708fb1 | 3 |  |  | a_page_to_several_characters waits only for the tab Carol+Bob in the title row, which the first line alone makes. It then counts two rows with hi or yes in that tab, with no wait for the second line. This order fails with correct code: the server sends event 1, the client draws Carol+Bob, the test types /tab-next and sees 'all [Carol+Bob]', and it reads the rows before the event of 'You paged (carol, bob)' reaches the client, so the count is 1. |
| R-18 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Scenario: The layout changed before a step"],"**THEN** no tab changes, and the listener gets no change from the command"] | resolved | resolved in round 4 from fixed 17b7dfc3e4714a906bfc7c672b28bd3430882667 | 3 |  | severity? should-fix 0.74 | A configuration that gives another layout does not stamp the layout id, so the first tab-next or tab-front with the old Seen stamps it inside has_its_layout, drops the tabs and marks each pane all. The command step then gives the listener a change, against the scenario The layout changed before a step. The test the_layout_changed_before_a_tab_step hides this, because it sends a game line after the new configuration, and that line stamps the layout before the command runs. |
| R-19 | 3 | 4 | blocker | in-change | wrong-behaviour | ["path","crates/mu-tui/src/geometry.rs",92] | resolved | resolved in round 4 from fixed 830bf4a6f36a8a4805510693506ebe2a266852ac | 3 |  | severity? should-fix 0.65 | tab_cells measures each tab name in bytes (text.len()), but ratatui draws the title row by display width. So a tab name with a character outside ASCII, which PlayerName allows (such as José), moves the click ranges of each later tab away from where the name is drawn. A click on the drawn name of a later tab then shows no tab, or the wrong one. |
| R-20 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A step of a tab needs the shown tab"] | resolved | resolved in round 4 from fixed 17b7dfc3e4714a906bfc7c672b28bd3430882667 | 3 |  |  | the requirement 'A step of a tab needs the shown tab' is PARTIAL: The sentence states that tab-next and the command that shows a named tab "SHALL change nothing, with no notice" when the layout on the screen has another id. Input: a configuration gives another layout, no line and no snapshot follow, and the client runs tab-next with its old Seen. The check stamps the new id, drops the tabs and marks each pane all, so the command gives the listener a change (ver-1). The test of the scenario adds a line that stamps the layout first, so it does not run this input. |
| R-21 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A key or a click picks the block of a stack"] | resolved | resolved in round 4 from fixed 830bf4a6f36a8a4805510693506ebe2a266852ac | 3 |  |  | the requirement 'A key or a click picks the block of a stack' is PARTIAL: The sentence 'A click on the name of a tab in a title row SHALL show that tab.' breaks for a tab name with a character outside ASCII. With the page tabs José and Bob, tab_cells puts the range of Bob one column right of where Bob is drawn, so a click on its first drawn column hits the gap and shows no tab (ver-1). pane-next and a click on a block id hold, and each scenario has a test that fails without its behavior. |
| R-22 | 5 | 5 | blocker | in-change | wrong-behaviour | ["path","crates/mu-model/src/state.rs",651] | fixed | d4e68e9ddda06e86241b8b80835b8f704ac953cf | 5 |  | severity? should-fix 0.70 | tab_panes takes the group from the layout of the world of the line, but the snapshot gives the tabs of a pane key with no check of the group of the layout on the screen. Two world layouts with the output comms and worlds = ["*"] share one pane key (Owner::Worlds of the same patterns). If the layout of the current world alpha/aria sets no group on comms and the layout of beta/bryn sets group = "stream", a line [Weather] Rain of bryn in chan-weather makes the tab bryn:chan-weather, and the snapshot of the screen of aria gives the pane of comms the tabs all and bryn:chan-weather, for an output with no group. |
| R-23 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Requirement: The table of an output in the API carries its group"],"A group number that the server does not know SHALL read as no group in a table, and SHALL make the server refuse a change."] | fixed | d47023a36ef764622180c536988b45d99b0e9fc5 | 5 |  | severity? should-fix 0.73 | The requirement says that a group number the server does not know reads as no group in a table, and D4 says the same for OutputTable. But layout_file of the server refuses such a number in the table of a SaveLayout plan with InvalidArgument. The test an_unknown_group_number_in_a_saved_layout asserts that refusal. No deviation is recorded in D4, and the sentence of the spec was not changed. |
| R-24 | 5 | 5 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/worlds.rs",802] | fixed | f769b787099d2ec50ae59c1ad6e49b7316e6d2f6 | 5 |  |  | a_typed_page_has_no_page_names still passes when the page patterns run on every event and not only on a game line. The typed text `page Bob=hi` matches no page pattern of tinymux, because each one is anchored to a received or an echoed form, so the empty page_names comes from the patterns and not from the rule that only a game line gets page names. It is the only test of the clause 'each event that is not a game line SHALL carry no page_names'. |
| R-25 | 5 | 5 | blocker | deviates-design | unmet-requirement | ["artifact",["specs/player-names/spec.md","Requirement: mu world match --pages shows the other persons of each line"],"It SHALL leave out the own character as the server does."] | fixed | 166ec3d09e9bb21d4089ca3145f6061c93241929 | 5 |  | scope? in-change 0.87; severity? should-fix 0.70 | mu world match --pages leaves out only the character part of the world id, but the server also leaves out the login name, so the verb does not leave out the own character as the server does. D3 says the verb has no login, but the resolved world that the verb reads holds `login`, which the server reads for the same filter. For the world alpha/jo-ann with the login name Jo Ann and the line `To (Jo Ann, Carol), Bob pages: hi`, the server gives the page names Carol and Bob, and the verb prints `Jo Ann+Carol+Bob`. |
| R-26 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A line with no other person"] | accepted | ticket: none; reason: The runs file of round 6 holds a passing run of a_tab_of_persons_takes_the_first_spelling and a_tab_of_an_output_with_worlds_names_its_world, the two tests that had no run. |  |  |  | covered row 'A line with no other person' has no verification run |
| R-27 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"One person in two worlds"] | accepted | ticket: none; reason: The runs file of round 6 holds a passing run of a_tab_of_persons_takes_the_first_spelling and a_tab_of_an_output_with_worlds_names_its_world, the two tests that had no run. |  |  |  | covered row 'One person in two worlds' has no verification run |
| R-28 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A snapshot gives the tabs of a pane"] | fixed | d4e68e9ddda06e86241b8b80835b8f704ac953cf | 5 |  |  | the requirement 'A snapshot gives the tabs of a pane' is PARTIAL: The sentence 'A pane of an output with no `group` SHALL give no tabs.' breaks for a shared pane. Input: the current world alpha/aria has comms with worlds = ["*"] and no group, the layout of beta/bryn has comms with worlds = ["*"] and group = "stream", and bryn sends [Weather] Rain in chan-weather. The snapshot gives the pane of comms on the screen the tabs all and bryn:chan-weather (ver-1). Both scenarios hold and have tests that fail without their behavior. |
| R-29 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The table of an output in the API carries its group"] | fixed | d47023a36ef764622180c536988b45d99b0e9fc5 | 5 |  |  | the requirement 'The table of an output in the API carries its group' is PARTIAL: The sentence 'A group number that the server does not know SHALL read as no group in a table' breaks for this input: a SaveLayout whose plan holds an OutputTable with group number 9. The server answers InvalidArgument and does not save the layout with no group (ver-1). ListLayouts, an absent group, none and an unknown number in an EditLayout change hold, and each scenario has a test that fails without its behavior. |
| R-30 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An event of a page names its other persons"] | fixed | f769b787099d2ec50ae59c1ad6e49b7316e6d2f6 | 5 |  |  | the requirement 'An event of a page names its other persons' is PARTIAL: The code holds: the page patterns run in order on the same text as names.patterns, the first match decides, each name comes one time in any case, and only a game line gets page names. The scenario A typed page has one test, and it has the masked-check finding ver-1: `page Bob=hi` matches no page pattern of tinymux, so the test passes when the page patterns run on every event. |
| R-31 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"mu world match --pages shows the other persons of each line"] | fixed | 166ec3d09e9bb21d4089ca3145f6061c93241929 | 5 |  |  | the requirement 'mu world match --pages shows the other persons of each line' is PARTIAL: The sentence 'It SHALL leave out the own character as the server does.' breaks for a world whose login name differs from the character part of its id. For alpha/jo-ann with the login name Jo Ann and the line `To (Jo Ann, Carol), Bob pages: hi`, the server gives Carol and Bob, and the verb prints `Jo Ann+Carol+Bob`, because NameFinder::line leaves out only the character part (ver-2). The rest holds: stdin, the + join, no line rule, errors on stderr with exit 0, and exit 2 for both flags, and both scenarios have tests that fail without their behavior. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261220-215535.250.yaml | 3a3280f9f71b235ea7724a36d967119db120bbd6 | sha256:2090ee3b36fca206386a3a25a6d556d67a9b2f1ca4516382b2e7f3f39f52fe41 |
| crates/mu-cli/src/layout_verb.rs | 48a54972cbe9f58bf3d02579199ade7558bb786f | sha256:08b2424f15d6b96686d8903838e9fdc25865a4638d62b8813f7372192102928c |
| crates/mu-cli/src/world.rs | 48d6cfe1f4486d12496ec6b73dbc403d345a9cde | sha256:d8187ececcff1a453ca91aafc3f8da8f1cc7eb794b8744bb096d41f897ab1dbb |
| crates/mu-cli/tests/client.rs | 5f31581a5062b7f114210577f6ccc8b7dc3b2e04 | sha256:55c384f4bffd738f5391391d405f38ef23270ce26c210f4edec8b6f03d512c1f |
| crates/mu-cli/tests/client_library.rs | e7e4297a70a58eebe228ea4bd5381e95892b9df8 | sha256:f51c11d1365238c7fea3a632b03aea4df564463679a21be0c9273dc0eefd7523 |
| crates/mu-cli/tests/layout.rs | e86ccda8634e39cc0ad5ffbd58fbd9dea8599cf2 | sha256:9a865b0eb42e4b7561f190f40c25d084f90f1dcf442af52694b6d9f71896bea3 |
| crates/mu-cli/tests/world_config.rs | db8b7d19bff96525aae4de76a268c31470e1c381 | sha256:dd0e1412de2accef0ce7300899a36f9a146b7b12afe3d07f6acc4ebc18ea2dea |
| crates/mu-cli/tests/worlds.rs | 52f61a735553ee8d4cbee652dcc08900826a2829 | sha256:45dea8a1a37e9603b2f41dce89786162ed58e6cdb621de9eca080cf35fccabc8 |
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
| crates/mu-model/src/commands.rs | 28fb1cc51ec14cb44f6e4eba291f0eb952c44dd0 | sha256:5e1e5d5fd595176f97c16641270a1a21e5530228b01883db256812995a4124f8 |
| crates/mu-model/src/edge.rs | 02ea8c44c4e37088f6de6adedd78a8e8dbc34bf7 | sha256:4315aecff1cf02a3d5a8aacf64896863e3efbb5c8f23127591d07ba0b10a9730 |
| crates/mu-model/src/key.rs | c330d88b37004f9e18972c16ee9571fcba0f0967 | sha256:bd097ff0093adb5200b4c08d728467bbdde870f3bdfea2fe99c4ebf2c3ccb319 |
| crates/mu-model/src/layouts.rs | 67806cc279c8cf61f4ac1894d9050e4f16d7e740 | sha256:b3ffc6b3fe613355e84f53c7ac99783b4e6ffca0799b377ab6be9f78f622db51 |
| crates/mu-model/src/lib.rs | 5e93194e9cc99f7a136572985125e9cbfa80ef80 | sha256:22cd295d07e12ab75fd4ebae728fc5fa9ccd47b93548af719ac45b22690b0346 |
| crates/mu-model/src/plan.rs | 7d215bcac962006e16ef228592ace5e433177d1d | sha256:6ae41bf44410968e95f46358da174bb092ed4fb97126ed2693409cf8ced3cd06 |
| crates/mu-model/src/server.rs | e350fa5b31d5b34b9ecf9cfa4c714f5a748464fc | sha256:44af3d09936a78d1806e4e8f303a9546e962b8efb1e1dbb7ef0171bbc24e3579 |
| crates/mu-model/src/state.rs | adfb1c5c15a1065e8afe1365eaf66416af52e1b5 | sha256:0bed0b937a7142908eeed0b1be72d2923feb450969d1a1ce930a3b4b41d73d86 |
| crates/mu-model/src/state/layout_set.rs | ab466b6688123a78923d831842876c7563503177 | sha256:37ab642384dca019d4d8bd9ff92b1d9b3470641465932d1f172fd746f5cf8f5e |
| crates/mu-model/src/state/lines.rs | e5d1905d5aa01c311dddb715a7f0ae4d49d9204c | sha256:aa5e187f50e7b82e5510654519d4a59f9401249fe841f2fbd914ae8c697d4266 |
| crates/mu-model/src/state/session.rs | b5e1ca0a28e5ce9e6f17f45f61a00d6e7a77e6e8 | sha256:40f03c7ba08428bcb2907417cc5abf40ea081c36a7e1a694c4c2eeef04297a48 |
| crates/mu-model/src/state/tabs.rs | 8aac71f79a1052cac58c01d8982f89ebfadcc588 | sha256:1b6f896403bf7796f9b9be8bde5ea28ff0693dd896e8e8bac40699f8915d0064 |
| crates/mu-model/src/state/tests.rs | 18b7d11ab57377cd8132f5e090696c0afc86513a | sha256:9da543152702b93ba70fe6e71610df42c97a951f148bdd7b6d78ad25281e9ad7 |
| crates/mu-model/src/tab_commands.rs | 2a2f645f83853ab33ac02354470094cce12f13cc | sha256:18324318a93dd36bb987af048cd1e673d58cc0c74b886d0e2b2e65af8fce83b8 |
| crates/mu-model/src/texts.rs | 7d5aec86b96ac30839583faf35fa6398da7709ff | sha256:5beb9211312aebc6ca16bc12a32c1609fe7acd0ebc648ce89acc533503a7b450 |
| crates/mu-model/tests/changes.rs | 263333b40e40159e3de8cf0ecb3b181b9c8e6d41 | sha256:f76b2968aa4062274df88c6dfe0b19a3e4ea85446783a2ccb83fb9200551a2cb |
| crates/mu-model/tests/seen.rs | 5084dd5801efbf7b16f8095be11858e8e6c84260 | sha256:3bc2e832d0edde5ab1015cfb5ec8804104e2b5564670419d8a5a2d39cf3ea811 |
| crates/mu-model/tests/support/mod.rs | 8c64deafd915ae9ebe607d726b9846070eb9e8fc | sha256:02fa5a7346fb91f4064cdde2f2fe4d0071995cc13ca8eb929ada4ddba512d2d1 |
| crates/mu-proto/proto/mu/v1/portal.proto | fc37a9053318e346befc1a48343586060f569e51 | sha256:c84ba0032abe73794b1e0606b592d71b0aace14c166818071b2a725b99a6c5f1 |
| crates/mu-server/src/convert.rs | c0a2f87208d5b1da3c200ef8c5950760b801235c | sha256:9aed7cfc21a6a0cb7146be7e2d2b63ebc2a2016b9ce114c14f5bb862edf75f52 |
| crates/mu-server/src/service.rs | 05404ab454903734fa9d99f3c673e80db87f4db8 | sha256:ba6883a3534dbd99fdceaa892e2722bed13bfae6d4c8baa7fb82f9368f0bd641 |
| crates/mu-tui/src/dictionary.rs | c6f841a567b83dae8a1a7021b37aa73d85e79e86 | sha256:834a1edc98872e8df45237d7ac78a24f8cf0334834fd754772730d8d9eede73b |
| crates/mu-tui/src/geometry.rs | 9362d2ed4ea1fe85bd5953111941685603c8d3a9 | sha256:8e421c8a44def5d64086369a549bf3c8e47bf13a4fab000462cc63e3852ae973 |
| crates/mu-tui/src/keymap.rs | 41c24c8e935d6474b37e519b62be2b49133846cd | sha256:7b9bb4ba0702173dc43055cf04207d9fb01cca9df9a831b022a46e9e80fae4b9 |
| crates/mu-tui/src/model.rs | 8064ac365b4e3e5bb98de39cc2a2c56461d02293 | sha256:77b10b7c43c96f4430e95cc2f6644541280dc6f5a270d2b3c4c17756af3f01a7 |
| crates/mu-tui/src/model/panes.rs | 4028708216dbe1147f35c458561c5fe738c6d9c2 | sha256:deefc9acffe941602e1187317acb85cff075c724430af43bab6087175bd4f7d7 |
| crates/mu-tui/src/registry.rs | d74c5d2c6d5cc2c026c64113a23067ed5b830bd0 | sha256:a300c650ae3e797755976f49028964e4e6e1ef962697c6bc6843f52e15d1934f |
| crates/mu-tui/src/update.rs | 52800c0bbb1beeef19c44d1aa75c018c6765cc37 | sha256:d85c976082f23cc50ce0cee556d87fd642d2cc347a32e75f0fcba91b951f7484 |
| crates/mu-tui/src/view.rs | 951b947dbb3fcb90a6d2045740c8905bed37411a | sha256:7b463de4f9d68318446efe6ee37d7f636a2bf4e5ac1f9077e76bb81a7ce125d7 |
| crates/mu-tui/tests/app.rs | 1ff3e29fc1c19acc65c60adeb8a9e752ecbe33a3 | sha256:2e3aa96ca1fc9c8d126bb4efcf133ef9453ea1ef2f6aff521b0ccb23d67142da |
| crates/mu-tui/tests/keymap.rs | c6323fbda3f7dc9d0cf1bda53985fcdcc999ee99 | sha256:e3f542c46d5326fc82b4f1d8a4d789b95e0868d93674044a47b704f533d7ed40 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | 1b956fa0eeb70247c4342292f13f7209eda403ee | sha256:66ac328d8af9b8f7c852aaaaf09b84a80cf88c4df77c1c194a85068503102b84 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | 70972a065b6f44d4fc4777e0866df033e98901ba | sha256:580b4fd44e67ff127514511d880831d2f88f3983c1cf94ebcb0296db3c6eedf1 |
| crates/mu-tui/tests/support/mod.rs | 1b102674a48660f4483307a5e752f3a1c17b5d38 | sha256:0dde75fdecd14b759a9254120f21209905f9b326b7812027b1334430497bc15c |
| crates/mu-tui/tests/update.rs | 964319be1a3e56f3f3e5fdc2a27fa986138c7a42 | sha256:b71fc59ef4214378cf403e3656c15ec88d34a58e727105fa2a40e55441aa7fb7 |
| docs/src/content/docs/decisions/command-names.md | c1ed04af833475f74106f349e18c7d28866d32c4 | sha256:19a2e48910cb572b7cc27077749b6529cf362bb2a2f30e109b974bd22a97e523 |
| docs/src/content/docs/decisions/layout-model.md | 6c08b9487392cc20a9b08a01001c95f5286d2ce8 | sha256:75cd004d3cfb871a6573bed493c46b518c1b027326d5ffa0dd9f2e908203071a |
| docs/src/content/docs/glossary.md | dc35eb7d43d5e3227dcc421e946c6b46ef573bab | sha256:dc963d9b3a18c4dcbad44c77c8aac344d41652f306d3781e92508d8a4f827db1 |
| docs/src/content/docs/guides/client.md | 0366bc67b5258f15ac1fb39660c9af324a7faaa1 | sha256:f5a7cf603d989c4200f17a102e57c108dcff23cb8c6c6979ff97dcf39adda639 |
| docs/src/content/docs/guides/commands.md | 326310b47ed252a5fff263d6d1ffc33214a4722e | sha256:3a849c264eebeab2cad4185ca93983911976ff44745cc57a37f8ccd3086e911c |
| docs/src/content/docs/guides/configuration.md | f7e9f3f6203d814d2ef48e42498cc13cdcd16075 | sha256:53e4652272f63f7c142da37447c5d843c2f3488204ca4bd05d51fdb05ded0883 |
| docs/src/content/docs/guides/layouts.md | 5ec4ef02ad100197bd3faee65c8f16b70d385d45 | sha256:5871497e39f3067e98cfd8e64e2bf61b1550e99451891395771456138a815b4d |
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
