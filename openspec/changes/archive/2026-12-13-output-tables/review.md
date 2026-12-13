---
verdict: approve-with-notes
phase: implementation
reviewed_at: 2026-12-13T20:57:27+00:00
head: 6706c5433f15a9a2c5115cef9e9f515bf1924c83
round: 7
next_id: 36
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

| id | lens | severity | claim | evidence |
|---|---|---|---|---|
| R-26 | verify | blocker | the requirement 'The guide of the layouts describes the tables' is PARTIAL: The guide at head does all that the sentence states: it describes [outputs.<id>] and quiet, lists the four lines of default with quiet = ["sent"], and shows the table [outputs.sent] with show = ["sent"]. But the scenario 'The tables in the guide' has no test, because the project context forbids a test that reads the prose of a documentation page. The operator accepted this gap as R-26. | review > requirement — "The guide of the layouts describes the tables" |

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-26 | blocker | accepted | The scenario states what a documentation page holds, and the repository forbids tests that read documentation. The guide holds the table, checked by review. |  |
| R-33 | blocker | accepted | mise run check failed only on 20 s timeouts of mu-cli script_watch while fseventsd used a whole core. The change touches no script watching, the file passes alone, and one full run of the check passed. CI on the pull request is the gate. | https://github.com/seanb4t/mu-portal/issues/511 |
| R-34 | blocker | accepted | mise run check failed only on 20 s timeouts of mu-cli script_watch while fseventsd used a whole core. The change touches no script watching, the file passes alone, and one full run of the check passed. CI on the pull request is the gate. | https://github.com/seanb4t/mu-portal/issues/511 |
| R-35 | blocker | accepted | mise run check failed only on 20 s timeouts of mu-cli script_watch while fseventsd used a whole core. The change touches no script watching, the file passes alone, and one full run of the check passed. CI on the pull request is the gate. | https://github.com/seanb4t/mu-portal/issues/511 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 970f56cdf54712de046e3a9c5170d86f85b1057f | f6895363138bc91a5b83ef70c71802914a2de2d10f7e33d5ab2978e2529e4646 | 40c6586130d8 | changes-requested | 1 | 0 | 0 | 0 |  |
| 2 | plan | pass | 5215fbe34592081f17077c00078a306876581d92 | bd70ec7409d46dda4e3762c4985b076308b283cbcaeabeff0b5e6ea47b2c9450 | 40c6586130d8 | changes-requested | 15 | 0 | 0 | 1 | the plan agents never ran: round 1 stopped at a bad path citation |
| 3 | plan | check | 19b5ec29126ab6e8992d09696e4d6ef55f27d89d | ff4c93b7c7efa268515f6993b219ed4a512cf0d0f5b1c0b39c34a5e03fab26e5 | 16f7b840afd8 | approve | 0 | 0 | 0 | 0 |  |
| 4 | implementation | pass | c9e68404c64113e3e0f8608fd6c18097f69c5b46 | ff44e0234e574bf4c0c7fd3e08ee5abcb0080cd5b5963e7b614d1ac969b4206c | 16f7b840afd8 | changes-requested | 14 | 0 | 0 | 15 |  |
| 5 | implementation | retry | 26906c0bb9c2be5c25edb8a25dcada28639f6105 | a106eae554bd9c864eeface64b95da45216185898be528b6e062b70363190908 | 16f7b840afd8 | changes-requested | 3 | 0 | 3 | 11 |  |
| 6 | implementation | retry | 6b2621db1b358da3639848e7702d28d7d77f8e4b | a106eae554bd9c864eeface64b95da45216185898be528b6e062b70363190908 | 16f7b840afd8 | changes-requested | 2 | 1 | 1 | 4 | escalated: the operator picks spec, code or test |
| 7 | implementation | pass | 6706c5433f15a9a2c5115cef9e9f515bf1924c83 | a106eae554bd9c864eeface64b95da45216185898be528b6e062b70363190908 | 16f7b840afd8 | approve-with-notes | 0 | 1 | 0 | 0 | The merge of main changed reviewed files before pull request 512 merged |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A place changes no table | MET | crates/mu-config/src/layout/mod.rs:344 — "Self::from_parts(steps, self.quiet.clone(), self.outputs.clone())"; crates/mu-config/src/layout/mod.rs:230 — "self.ids_of(BlockKind::Output)"; crates/mu-tui/tests/arrange.rs:553 — "assert_eq!(app.layout().outputs(), &table);"; crates/mu-tui/tests/update.rs:4975 — "assert_eq!(model.layout().outputs(), &table);"; crates/mu-cli/tests/layout.rs:435 — "shows(&with_tail(TWO_LINES, tail), &["[outputs.gone]"]).await;" |  | 7 |
| A layout has a list of quiet streams | MET | crates/mu-config/src/layout/mod.rs:127 — "let quiet = table::list("quiet", &file.quiet)?;"; crates/mu-config/src/layout/mod.rs:280 — "let quiet = (!self.quiet.is_empty()).then(\|\| list_text("quiet", &self.quiet));"; crates/mu-cli/tests/layout.rs:441 — "shows(&with_tail(TWO_LINES, tail), &["2. editor below main", tail]).await;" |  | 7 |
| An output shows the streams of its table | MET | crates/mu-config/src/layout/table.rs:64 — "Some(show) => show.matches(name),"; crates/mu-config/src/layout/table.rs:65 — "None => name.as_str() == id.as_str() \|\| id.as_str() == MAIN && name.as_str() == NOTICES,"; crates/mu-cli/tests/client.rs:3143 — "(true, true, false, false),"; crates/mu-config/tests/layout.rs:236 — "prop_assert_eq!(table.shows(&id, &names(&streams)), shown);" |  | 7 |
| A table omits the lines of a stream | MET | crates/mu-config/src/layout/table.rs:57 — "&& !streams.iter().any(\|name\| self.omit.matches(name))"; crates/mu-config/src/layout/mod.rs:249 — ".filter(\|name\| outputs.iter().any(\|(_, table)\| table.omit.matches(name)))"; crates/mu-tui/tests/update.rs:4809 — "(1, 0)"; crates/mu-tui/tests/update.rs:4848 — "(1, 0, 0)"; crates/mu-tui/tests/update.rs:4870 — "!screen.contains("chan-ooc") && !screen.contains("[Ooc]"),"; crates/mu-cli/tests/layout.rs:411 — "bad_file(&with_tail(TWO_LINES, tail), &[FILE, "notices"]).await;" |  | 7 |
| The tables of a layout are checked | MET | crates/mu-config/src/layout/table.rs:129 — "if files.len() > TABLES_MAX {"; crates/mu-config/src/layout/table.rs:187 — "if step.kind != BlockKind::Output && tables.contains_key(&step.id) {"; crates/mu-config/src/layout/table.rs:27 — "#[serde(deny_unknown_fields)]"; crates/mu-config/tests/layout.rs:1773 — "assert_eq!(good(&COMMS[..2], &tables_of(32)).outputs().len(), 32);"; crates/mu-cli/tests/layout.rs:417 — "bad_file(&with_tail(TWO_LINES, tail), &["outputs.editor"]).await;"; crates/mu-tui/tests/update.rs:4890 — "assert_eq!(hints_of(&mut model, "alpha/aria", "pages"), 1);" |  | 7 |
| The guide of the layouts describes the tables | PARTIAL | docs/src/content/docs/guides/layouts.md:68 — "quiet = ["sent"]"; docs/src/content/docs/guides/layouts.md:294 — "[outputs.sent]"; docs/src/content/docs/guides/layouts.md:146 — "A layout file says what an output shows in a table `[outputs.<id>]`, where `<id>` is the id of the output." | The guide at head does all that the sentence states: it describes [outputs.<id>] and quiet, lists the four lines of default with quiet = ["sent"], and shows the table [outputs.sent] with show = ["sent"]. But the scenario 'The tables in the guide' has no test, because the project context forbids a test that reads the prose of a documentation page. The operator accepted this gap as R-26. | 7 |
| An output shows the lines of its id | MET | crates/mu-config/src/layout/table.rs:65 — "None => name.as_str() == id.as_str() \|\| id.as_str() == MAIN && name.as_str() == NOTICES,"; crates/mu-cli/tests/client.rs:2936 — "(true, 0, 1),"; crates/mu-tui/tests/app.rs:2843 — "assert!(!main.iter().any(\|row\| row.starts_with("> ")), "{main:?}");"; crates/mu-cli/tests/client.rs:2959 — "assert_eq!(shown, ["[channels]"], "{}", client.contents());" |  | 7 |
| One output is the main output | MET | crates/mu-config/src/layout/table.rs:195 — "if !outputs().any(\|step\| step.id.as_str() == MAIN) {"; crates/mu-cli/tests/client.rs:2984 — "(true, 1),"; crates/mu-cli/tests/layout.rs:348 — "bad_layout(&["editor", "output as side above editor"], &[FILE, "main"]).await;" |  | 7 |
| A line stays in the output where it arrived | MET | crates/mu-tui/src/model.rs:1454 — "let (keys, _) = self.route(owner.world(), &notices_stream());"; crates/mu-tui/src/model.rs:1222 — "let layout = self.layout_of(world);"; crates/mu-cli/tests/client.rs:3008 — "!packed(&sides(&client.rows()).0).contains(NOT_CONNECTED),"; crates/mu-tui/tests/update.rs:1838 — "assert_eq!(count(&rows, \|row\| row == "🔶 down"), 1, "{rows:?}");"; crates/mu-tui/tests/app.rs:3320 — "assert_eq!(block_rows(&mut app, "notices"), ["[notices]"]);" |  | 7 |
| A layout is a plan of numbered lines | MET | crates/mu-config/src/layout/mod.rs:40 — ".map(\|(index, line)\| format!("{}. {}", index + 1, line.as_ref()))"; crates/mu-config/src/layout/mod.rs:388 — "line: Some(index + 1),"; crates/mu-cli/tests/layout.rs:536 — "&["line 3", "quiet"],"; crates/mu-cli/tests/layout.rs:545 — "&["line 2", "showing"],"; crates/mu-cli/tests/client.rs:1816 — "assert_eq!(column_of(&client, 3, "│"), Some(41));" |  | 7 |
| A bad sentence makes its layout bad | MET | crates/mu-config/src/layout/table.rs:220 — ""a layout holds an `output` that shows the stream `notices`","; crates/mu-config/src/layout/mod.rs:177 — "table::check(&steps, &outputs)?;"; crates/mu-cli/tests/layout.rs:405 — "bad_file(&with_tail(TWO_LINES, tail), &[FILE, "notices"]).await;"; crates/mu-cli/tests/layout.rs:215 — "&[FILE, "line 2", "spawns"]," |  | 7 |
| A plan that mu writes again gives the same screen | MET | crates/mu-config/src/layout/mod.rs:344 — "Self::from_parts(steps, self.quiet.clone(), self.outputs.clone())"; crates/mu-config/tests/layout.rs:208 — "prop_assert_eq!(written.outputs(), layout.outputs());"; crates/mu-config/tests/layout.rs:211 — "prop_assert_eq!(Layout::from_file(&file), Ok(written), "{}", text);" |  | 7 |
| The built-in layouts | MET | crates/mu-config/src/layout/builtin.rs:47 — "quiet: &["sent"],"; crates/mu-config/tests/layout.rs:1874 — "assert_eq!(default.tables_text(), ["quiet = [\\"sent\\"]"]);"; crates/mu-cli/tests/client.rs:1955 — "assert_eq!(column_of(&client, 3, "│"), Some(56));" |  | 7 |
| The client draws dividers and title rows | MET | crates/mu-tui/src/view.rs:724 — "pub(crate) fn title_row(model: &Model, pane: &Placed) -> Line<'static> {"; crates/mu-tui/tests/app.rs:3187 — "assert_eq!(block_rows(&mut app, "main")[0], "[main]");"; crates/mu-tui/tests/app.rs:3180 — "assert_eq!(block_rows(&mut app, "main"), ["Welcome, aria."]);" |  | 7 |
| The client checks the layout that it gets | MET | crates/mu-tui/src/config.rs:242 — "match Layout::from_file(&crate::layout_file(&reply.layout)) {"; crates/mu-tui/tests/update.rs:4906 — "assert_eq!(model.layout().lines(), DEFAULT[..4]);"; crates/mu-tui/tests/update.rs:4910 — ".any(\|row\| support::is_error(row) && row.contains("layout"))," |  | 7 |
| A bad list of patterns is refused | MET | crates/mu-config/src/layout/table.rs:122 — ".map_err(\|(word, reason)\| LayoutError::whole(word, format!("{field}: {reason}")))"; crates/mu-config/src/stream.rs:286 — "if texts.len() > PATTERNS_MAX {"; crates/mu-cli/tests/layout.rs:449 — "&["outputs.side.show", "!chan-ooc", "omit"],"; crates/mu-config/tests/layout.rs:1709 — "assert!(text.contains("quiet") && text.contains("64"), "{text}");"; crates/mu-config/tests/stream.rs:239 — "(Patterns::new(&most).is_ok(), Patterns::new(&more).is_err())," |  | 7 |
| A line shows in each output that matches it | MET | crates/mu-config/src/layout/mod.rs:231 — ".filter(move \|id\| self.table(id).shows(id, streams))"; crates/mu-config/src/layout/table.rs:57 — "&& !streams.iter().any(\|name\| self.omit.matches(name))"; crates/mu-tui/tests/update.rs:1719 — "assert_eq!(count(&rows, \|row\| row == "Bob pages: hi"), 1, "{rows:?}");"; crates/mu-tui/tests/update.rs:1740 — "(1, 1)" |  | 7 |
| A stream with no output gets one notice | MET | crates/mu-config/src/layout/mod.rs:252 — "named.retain(\|name\| !self.is_quiet(name));"; crates/mu-tui/src/update.rs:2314 — "if model.first_no_output(stream.as_str(), &id) {"; crates/mu-tui/tests/update.rs:1752 — "support::is_warning(row) && row.contains("chan-public") && row.contains("alpha/aria")"; crates/mu-tui/tests/update.rs:2335 — "assert_eq!(hints_of(&mut model, "alpha/aria", "sent"), 1);" |  | 7 |
| A layout always keeps main and the notices | MET | crates/mu-config/src/layout/table.rs:195 — "if !outputs().any(\|step\| step.id.as_str() == MAIN) {"; crates/mu-config/src/layout/mod.rs:376 — "Self::from_parts(self.steps.clone(), self.quiet.clone(), outputs)"; crates/mu-cli/tests/client.rs:3256 — ".any(\|row\| support::is_warning(row.trim_start()) && row.contains("main"))"; crates/mu-tui/tests/update.rs:4946 — "("/output main omit notices", "notices")," |  | 7 |
| An output can show the streams of all worlds | MET | crates/mu-tui/src/model.rs:1199 — "let all_worlds = self.layout_of(world).table(id).all_worlds;"; crates/mu-config/src/layout/table.rs:203 — ".any(\|(id, table)\| id.as_str() == MAIN && table.all_worlds)"; crates/mu-cli/tests/client.rs:3326 — "main.iter().any(\|row\| row.trim() == "Welcome, aria.")"; crates/mu-cli/tests/layout.rs:494 — "bad_file(&with_tail(TWO_LINES, tail), &["outputs.main", "all_worlds"]).await;"; crates/mu-cli/tests/layout.rs:502 — "&["3. output as all right of main"],"; crates/mu-tui/tests/update.rs:1964 — "assert_eq!(rows_of(&mut model, "chat"), ["alpha/aria: one"]);" |  | 7 |
| A prompt goes to the outputs that show its streams | MET | crates/mu-tui/src/update.rs:2289 — "for key in keys.iter().filter(\|key\| key.owner != Owner::All) {"; crates/mu-tui/tests/update.rs:1921 — "let shown = \|model: &mut Model, id\| count(&rows_of(model, id), \|row\| row == "HP 10>");"; crates/mu-tui/tests/update.rs:1943 — "assert_eq!(count(&rows, \|row\| row.contains("HP 10>")), 0, "{rows:?}");" |  | 7 |
| A line in an output of all worlds names its owner | MET | crates/mu-tui/src/model.rs:1252 — "let (text, spans) = prefixed(owner.world().unwrap_or("client"), text, spans);"; crates/mu-tui/src/model.rs:1482 — "let mut moved = vec![(0, Style::default().add_modifier(Modifier::DIM))];"; crates/mu-tui/tests/update.rs:1954 — "["alpha/aria: one", "beta/bryn: two"]"; crates/mu-tui/tests/update.rs:1859 — ".strip_prefix("client: ")"; crates/mu-cli/tests/client.rs:3384 — ".strip_prefix("client: ")" |  | 7 |
| A world sends a line by its own layout | MET | crates/mu-tui/src/model.rs:1222 — "let layout = self.layout_of(world);"; crates/mu-tui/tests/update.rs:2178 — "assert_eq!(rows_of(&mut model, "chat"), ["alpha/aria: one"]);"; crates/mu-cli/tests/client.rs:3412 — "!packed(&sides(&client.rows()).1).contains("beta/bryn:")," |  | 7 |
| Ids and stream names are lower case | MET | crates/mu-config/src/layout/step.rs:49 — "let id = id.to_ascii_lowercase();"; crates/mu-config/src/stream.rs:224 — "let glob = text.to_ascii_lowercase();"; crates/mu-config/src/layout/table.rs:140 — ""outputs: two tables have this id","; crates/mu-cli/tests/layout.rs:518 — ""3. output as comms right of main","; crates/mu-cli/tests/layout.rs:529 — "bad_file(&with_tail(TWO_LINES, tail), &[FILE, "comms"]).await;" |  | 7 |
| A quiet stream gets no notice | MET | crates/mu-config/src/layout/mod.rs:252 — "named.retain(\|name\| !self.is_quiet(name));"; crates/mu-tui/src/update.rs:2314 — "if model.first_no_output(stream.as_str(), &id) {"; crates/mu-tui/tests/update.rs:2299 — "!screen.contains("chan-public") && !screen.contains("sent"),"; crates/mu-tui/tests/update.rs:2368 — "assert_eq!(hints_of(&mut model, "alpha/aria", "other"), 1);"; crates/mu-tui/tests/update.rs:2390 — "(false, 1)" |  | 7 |
| No line has the mark of a notice | MET | crates/mu-tui/src/text.rs:128 — "Some(leader) => format!("{} {}", clean(leader), clean(text)),"; crates/mu-tui/src/model.rs:1480 — "let prefix = format!("{owner}: ");"; crates/mu-tui/src/model.rs:1252 — "let (text, spans) = prefixed(owner.world().unwrap_or("client"), text, spans);"; crates/mu-tui/tests/app.rs:4474 — "holds("alpha/aria: 🔶 unknown command")"; crates/mu-tui/tests/app.rs:4477 — "&& !holds("-- "),"; crates/mu-tui/tests/update.rs:2535 — "&& !holds("-- ")," |  | 7 |
| The layout files | MET | crates/mu-config/src/layout/builtin.rs:12 — "#[serde(deny_unknown_fields)]"; crates/mu-server/src/store.rs:312 — "match Layout::from_file(&file) {"; crates/mu-config/src/names.rs:194 — "if crate::layout::BuiltIn::named(name).is_some() {"; crates/mu-cli/tests/config_store.rs:1182 — "one_notice(dir.path(), &["clients/layouts/mine.toml", "colour"]).await;"; crates/mu-cli/tests/config_store.rs:1173 — "one_notice(dir.path(), &["clients/layouts/default.toml", "built-in"]).await;" |  | 7 |
| The layout field names the layout in use | MET | crates/mu-server/src/service.rs:267 — "layout: plan(config.layout).into(),"; crates/mu-server/src/store.rs:560 — ""layout: no good layout is named {wanted}, so the layout is {DEFAULT_LAYOUT}""; crates/mu-cli/tests/config_store.rs:1193 — "has_line(&output, "layout = \\"bare\\" # clients/devices/laptop.toml"),"; crates/mu-cli/tests/config_store.rs:1203 — "one_line_with(&output, &["clients/global.toml", "gone"]);"; crates/mu-cli/tests/config_store.rs:1256 — "assert_ne!(first_line(&before), first_line(&after));" |  | 7 |
| ListLayouts gives every layout | MET | crates/mu-server/src/store.rs:495 — "let mut names: BTreeSet<&str> = BUILT_IN.iter().map(\|each\| each.name).collect();"; crates/mu-server/src/service.rs:289 — "plan: plan(layout.plan).into(),"; crates/mu-cli/tests/layout.rs:85 — "assert_eq!(names, ["default (built-in)", "mine"], "{text}");"; crates/mu-cli/tests/layout.rs:98 — ".filter(\|line\| line.contains(FILE) && line.contains("editor"))" |  | 7 |
| SaveLayout writes a layout file | MET | crates/mu-server/src/store.rs:1679 — "Layout::from_file(&plan).map_err(\|error\| refused(&format!("{name}: {error}")))?;"; crates/mu-server/src/store.rs:1520 — "write::write_whole(&root.join(&path), &path, &layout.file_text()).map_err(WriteError::Failed)"; crates/mu-config/src/layout/mod.rs:290 — "pub fn file_text(&self) -> String {"; crates/mu-cli/tests/layout.rs:1127 — "for line in ["quiet = [\\"sent\\"]", "[outputs.main]", "omit = [\\"pages\\"]"] {"; crates/mu-cli/tests/layout.rs:622 — "assert!(!dir.path().join("clients/layouts/mine.toml").exists());"; crates/mu-config/tests/names.rs:100 — "let error = LayoutName::new("default")" |  | 7 |
| mu layout prints layouts | MET | crates/mu-cli/src/layout_verb.rs:345 — "for line in checked.tables_text() {"; crates/mu-cli/src/layout_verb.rs:379 — "Ok(ExitCode::from(1))"; crates/mu-cli/tests/layout.rs:140 — "r#"quiet = ["sent"]"#,"; crates/mu-cli/tests/layout.rs:123 — "row_of(&text, "tabs") < row_of(&text, "main")" |  | 7 |
| EditLayout changes one line of a layout | MET | crates/mu-server/src/service.rs:614 — "Ok(Change::Output(id(&output.id)?, change))"; crates/mu-server/src/service.rs:616 — "Some(EditChange::QuietStreams(list)) => Ok(Change::Quiet(patterns("quiet", &list)?)),"; crates/mu-config/src/layout/table.rs:72 — "Some(show) => (!show.is_empty()).then_some(show),"; crates/mu-cli/src/layout_verb.rs:116 — "#[command(group(ArgGroup::new("field").required(true).multiple(true)))]"; crates/mu-cli/tests/layout.rs:1044 — "&& !shown.iter().any(\|line\| line.starts_with("show")),"; crates/mu-cli/tests/layout.rs:1034 — "for line in ["show = [\\"chan-*\\"]", "omit = [\\"chan-new\\"]"] {"; crates/mu-cli/tests/layout.rs:1094 — "refused_command(&["output", "mine", "main"], "--show").await;" |  | 7 |
| EditLayout refuses what it cannot save | MET | crates/mu-server/src/store.rs:1776 — "if built_in && device.is_none() {"; crates/mu-server/src/store.rs:1765 — "let changed = layout.apply(change).map_err(\|error\| refused(&error))?;"; crates/mu-cli/tests/layout.rs:897 — "file.lines().any(\|line\| line == "quiet = [\\"sent\\"]"),"; crates/mu-cli/tests/layout.rs:946 — "output.status.code() == Some(1) && stderr(&output).contains("editor")," |  | 7 |
| DescribeLayout gives the panes of a layout | MET | crates/mu-config/src/layout/solve.rs:635 — "let _ = write!(source, ", without {}", table.omit);"; crates/mu-server/src/service.rs:891 — "data_source: block.source,"; crates/mu-cli/tests/layout.rs:1202 — "assert!(source.contains("without pages"), "{source}");"; crates/mu-cli/tests/layout.rs:1193 — "assert_eq!(ids, ["main", "tabs", "editor", "statusline", "notices"]);"; crates/mu-cli/tests/layout.rs:1215 — "output.status.code() == Some(1) && stderr(&output).contains("gone")," |  | 7 |
| The output command changes the table of an output | MET | crates/mu-config/src/layout/mod.rs:363 — "if !self.holds(BlockKind::Output, id) && !self.outputs.contains_key(id) {"; crates/mu-config/src/layout/table.rs:72 — "Some(show) => (!show.is_empty()).then_some(show),"; crates/mu-tui/src/layouts.rs:280 — "Ok(change) => self.change_layout(Change::Output(id, change)),"; crates/mu-tui/tests/update.rs:4943 — "fn a_table_change_that_is_refused_changes_nothing() {"; crates/mu-tui/tests/update.rs:4939 — "assert!(model.layout().outputs().is_empty());"; crates/mu-cli/tests/layout.rs:1100 — "assert_eq!(code, Some(1));" |  | 7 |
| The quiet command changes the quiet streams | MET | crates/mu-tui/src/layouts.rs:296 — "Ok(quiet) => self.change_layout(Change::Quiet(quiet)),"; crates/mu-config/src/stream.rs:310 — "if texts == ["-"] {"; crates/mu-tui/tests/update.rs:4984 — "assert!(screen.contains(r#"quiet = ["sent", "chan-*"]"#), "{screen}");"; crates/mu-tui/tests/update.rs:4993 — "assert_eq!(hints_of(&mut model, "alpha/aria", "sent"), 1);" |  | 7 |
| The place command puts a block on the screen | MET | crates/mu-config/src/layout/change.rs:256 — "let Some(index) = self.steps.iter().position(\|each\| each.id == step.id) else {"; crates/mu-tui/src/layouts.rs:181 — "self.notice(Level::Warning, &format!("{sentence}: {error}"));"; crates/mu-tui/tests/app.rs:3739 — "assert_eq!(lines[4..], ["output as notices right of main, 30%"]);"; crates/mu-tui/tests/app.rs:3747 — "assert!(notice_with(&mut app, &["quiet"]));" |  | 7 |
| The pane commands hide and resize a block | MET | crates/mu-config/src/layout/change.rs:290 — "if held <= kind.row().min {"; crates/mu-config/src/layout/change.rs:319 — "if index == 0 && !matches!(size, Size::Max(_)) {"; crates/mu-tui/tests/app.rs:3807 — "assert_eq!(divider_column(&mut app), Some(40));"; crates/mu-tui/tests/app.rs:3822 — "assert!(notice_with(&mut app, &["notices"]));" |  | 7 |
| The plan commands list and edit the lines | MET | crates/mu-tui/src/layouts.rs:244 — ".chain(layout.tables_text())"; crates/mu-config/src/layout/change.rs:216 — "format!("line {} names this block as an anchor", listed(&users)),"; crates/mu-tui/tests/app.rs:3895 — "places.iter().all(Option::is_some) && places.is_sorted(),"; crates/mu-tui/tests/update.rs:5011 — "places.iter().all(Option::is_some) && places.is_sorted(),"; crates/mu-tui/tests/app.rs:3929 — "assert!(notice_with(&mut app, &["line 2", "main"]));" |  | 7 |
| A change keeps the other lines of the plan | MET | crates/mu-config/src/layout/mod.rs:344 — "Self::from_parts(steps, self.quiet.clone(), self.outputs.clone())"; crates/mu-config/src/layout/change.rs:237 — "let layout = self.with_steps(write::plan(wanted))?;"; crates/mu-config/tests/layout.rs:2025 — "assert_eq!(changed.layout.tables_text(), before.tables_text());"; crates/mu-config/tests/layout.rs:2096 — "prop_assert_eq!(changed.layout.outputs(), before.outputs());"; crates/mu-tui/tests/app.rs:3831 — "assert_eq!(lines[..4], sidebar_lines()[..4]);" |  | 7 |
| A drag of a divider resizes two panes | MET | crates/mu-config/src/layout/change.rs:446 — "(u32::from(cells) * 100).div_ceil(u32::from(total))"; crates/mu-tui/tests/app.rs:3941 — "saved(&effects, "mine")[4],"; crates/mu-tui/tests/app.rs:3951 — "assert_eq!(right - left + 1, 10);" |  | 7 |
| A drag inside a pane still selects text | MET | crates/mu-tui/src/update.rs:1308 — "fn release_left(model: &mut Model) -> Vec<Effect> {"; crates/mu-tui/tests/app.rs:4124 — "assert_eq!(effects, [Effect::ClipboardWrite("Welcome".to_owned())]);"; crates/mu-tui/tests/app.rs:4125 — "assert_eq!(divider_column(&mut app), Some(56));" |  | 7 |
| Each finished change saves the layout | MET | crates/mu-tui/src/layouts.rs:160 — "Ok(changed) if &changed.layout == self.layout() => Vec::new(),"; crates/mu-tui/src/update.rs:1312 — "if model.layout() == &drag.from {"; crates/mu-tui/src/layouts.rs:127 — "match save_target(&self.choice(), &name, Some(&self.device)) {"; crates/mu-tui/tests/app.rs:4220 — "assert_eq!(run_command(&mut app, "/place tabs above main"), []);"; crates/mu-tui/tests/update.rs:1359 — "r#"quiet = ["sent"]"#,"; crates/mu-cli/tests/client.rs:2375 — "assert!(!config.path().join("clients/devices/laptop.toml").exists());" |  | 7 |
| A new configuration ends an edit of the layout | MET | crates/mu-tui/src/config.rs:135 — "self.end_edits("the configuration changed", false);"; crates/mu-tui/src/config.rs:226 — "self.end_edits("the server did not take the change", false);"; crates/mu-tui/src/model.rs:1126 — "self.take_edits(true)"; crates/mu-tui/src/config.rs:204 — "self.say_ended("the screen was too small", ended);"; crates/mu-tui/tests/app.rs:4298 — "assert!(rows.contains("the drag ended"), "{rows}");"; crates/mu-tui/tests/arrange.rs:493 — "assert!(ended[0].contains("did not take the change"), "{ended:?}");"; crates/mu-tui/tests/app.rs:7952 — ".any(\|notice\| notice.contains("the screen was too small"))," |  | 7 |
| The name of a layout saved from a built-in layout | MET | crates/mu-config/src/world_id.rs:259 — "Choice::Entry(key) => format!("{}.{}", device, key.as_str().replace('/', ".")),"; crates/mu-tui/src/layouts.rs:148 — "&format!("the layout is not saved: {error}. Use /layout save <name>"),"; crates/mu-tui/tests/update.rs:1384 — "r#"quiet = ["sent"]"#,"; crates/mu-cli/tests/client.rs:2443 — ""world-layouts.\\"alpha/aria\\" = \\"laptop.alpha.aria\\" # clients/devices/laptop.toml","; crates/mu-cli/tests/client.rs:2514 — ".any(\|row\| row.starts_with("🔶 the layout is not saved"))" |  | 7 |
| The active rule shows the accent | MET | crates/mu-tui/src/view.rs:64 — ".set_style(if lit { accent } else { style });"; crates/mu-tui/src/view.rs:94 — ".find(\|border\| border.line.holds(column, row) && movable(model, border))"; crates/mu-cli/tests/client.rs:3749 — "look.fg == ACCENT && look.bold"; crates/mu-cli/tests/client.rs:3819 — "cell.contents() == "─" && look.fg == ACCENT && look.bold" |  | 7 |
| A stream name is an id | MET | crates/mu-config/src/stream.rs:38 — "BlockId::new(name).map(Self)"; crates/mu-config/src/layout/step.rs:33 — ""as", "above", "below", "left", "right", "of", "at", "top", "bottom", "with", "and", "max","; crates/mu-config/src/layout/step.rs:49 — "let id = id.to_ascii_lowercase();"; crates/mu-core/src/rules.rs:133 — "StreamName::new(text)"; crates/mu-cli/tests/world_config.rs:1955 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "with"]);"; crates/mu-cli/tests/world_config.rs:1963 — "assert_eq!(first_fields(&out), [fits.as_str(), "main"]);"; crates/mu-config/tests/stream.rs:247 — "assert!(StreamName::new(word).is_ok(), "{word}");"; crates/mu-config/tests/stream.rs:25 — "assert_eq!(name("Chan-Public").as_str(), "chan-public");" |  | 7 |
| Keys move the focus | MET | crates/mu-tui/src/update.rs:2238 — "let unseen = model.focus != Some(index) && !is_anti_idle(event) && !internal;"; crates/mu-tui/src/model.rs:1199 — "let all_worlds = self.layout_of(world).table(id).all_worlds;"; crates/mu-tui/src/model.rs:1252 — "let (text, spans) = prefixed(owner.world().unwrap_or("client"), text, spans);"; crates/mu-tui/tests/app.rs:2807 — "assert_eq!(sent_rows(&mut app), ["beta/bryn: > @@"]);"; crates/mu-tui/tests/app.rs:2808 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn");"; crates/mu-tui/tests/app.rs:482 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn*");"; crates/mu-tui/tests/app.rs:2682 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn*");" |  | 7 |
| The echo of a send is in the stream sent | MET | crates/mu-tui/src/update.rs:2254 — "let streams = if echo {"; crates/mu-tui/src/update.rs:2255 — "Streams::sent()"; crates/mu-tui/src/model.rs:1498 — "quiet: vec!["sent".to_owned()],"; crates/mu-tui/tests/app.rs:2833 — "assert_eq!(sent_rows(&mut app), ["> hello"]);"; crates/mu-tui/tests/app.rs:2843 — "assert!(!main.iter().any(\|row\| row.starts_with("> ")), "{main:?}");"; crates/mu-tui/tests/app.rs:2866 — "["alpha/aria: > one", "beta/bryn: > two"]"; crates/mu-tui/tests/app.rs:2734 — ".any(\|row\| row.starts_with("> ") \|\| row.contains("sent"))," |  | 7 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A move keeps the table | crates/mu-tui/tests/arrange.rs: a_place_command_keeps_the_table | covered | pass | 7 |
| A hidden output keeps its table | crates/mu-tui/tests/update.rs: a_hidden_output_keeps_its_table | covered | pass | 7 |
| A table of no line | crates/mu-cli/tests/layout.rs: a_table_of_no_line | covered | pass | 7 |
| A layout keeps its quiet streams | crates/mu-cli/tests/layout.rs: the_quiet_streams_print_after_the_lines | covered | pass | 7 |
| One output for all channels | crates/mu-cli/tests/client.rs: one_output_for_all_channels | covered | pass | 7 |
| A page stays out of main | crates/mu-tui/tests/update.rs: a_page_stays_out_of_main | covered | pass | 7 |
| A channel left out of a wildcard | crates/mu-tui/tests/update.rs: a_channel_left_out_of_a_wildcard | covered | pass | 7 |
| A line that each output omits | crates/mu-tui/tests/update.rs: a_line_that_each_output_omits_names_the_omitted_stream | covered | pass | 7 |
| An omitted stream that a wildcard shows | crates/mu-tui/tests/update.rs: an_omitted_stream_that_is_quiet_gives_nothing | covered | pass | 7 |
| The only output of the notices omits them | crates/mu-cli/tests/layout.rs: the_only_output_of_the_notices_omits_them | covered | pass | 7 |
| A table of the editor | crates/mu-cli/tests/layout.rs: a_table_of_the_editor | covered | pass | 7 |
| An unknown field of a table | crates/mu-cli/tests/layout.rs: an_unknown_field_of_a_table | covered | pass | 7 |
| A table of no line has no part in a check | crates/mu-cli/tests/layout.rs: a_table_of_no_line_has_no_part_in_a_check | covered | pass | 7 |
| A table of no line takes no line | crates/mu-tui/tests/update.rs: a_table_of_no_line_takes_no_line | covered | pass | 7 |
| Thirty-two tables | crates/mu-config/tests/layout.rs: thirty_two_tables_are_not_too_many | covered | pass | 7 |
| Too many tables | crates/mu-config/tests/layout.rs: too_many_tables | covered | pass | 7 |
| The tables in the guide | none: the project context forbids a test that reads the prose of a documentation page | missing | not-run | 7 |
| One output shows the notices too | crates/mu-cli/tests/client.rs: one_output_shows_the_notices_too | covered | pass | 7 |
| An output for the notices | crates/mu-cli/tests/client.rs: an_output_for_the_notices | covered | pass | 7 |
| An output with no stream yet | crates/mu-cli/tests/client.rs: an_output_with_no_stream_yet | covered | pass | 7 |
| The main output shows no echo | crates/mu-tui/tests/app.rs: the_main_output_shows_no_echo | covered | pass | 7 |
| The main output is not the first output line | crates/mu-cli/tests/client.rs: the_main_output_is_not_the_first_output_line | covered | pass | 7 |
| No main output | crates/mu-cli/tests/layout.rs: no_main_output | covered | pass | 7 |
| A refused line goes to the notices | crates/mu-cli/tests/client.rs: a_refused_line_goes_to_the_notices | covered | pass | 7 |
| A refused line of a world that lost the focus | crates/mu-cli/tests/client.rs: a_refused_line_of_a_world_that_lost_the_focus | covered | pass | 7 |
| A refused line after a Reset | crates/mu-tui/tests/update.rs: a_refused_line_notice_comes_back_after_a_reset | covered | pass | 7 |
| A line with no world goes to the notices | crates/mu-cli/tests/client.rs: a_line_with_no_world_goes_to_the_notices | covered | pass | 7 |
| A notice shows under the world in focus only | crates/mu-tui/tests/app.rs: a_notice_shows_under_the_world_in_focus_only | covered | pass | 7 |
| An output that comes later starts with new lines | crates/mu-tui/tests/app.rs: an_output_that_comes_later_starts_with_new_lines | covered | pass | 7 |
| The output above the tabs | crates/mu-cli/tests/client.rs: the_output_above_the_tabs | covered | pass | 7 |
| A block beside another | crates/mu-cli/tests/client.rs: a_block_beside_another | covered | pass | 7 |
| The numbers of the lines | crates/mu-cli/tests/layout.rs: the_numbers_of_the_lines | covered | pass | 7 |
| A quiet line is no line | crates/mu-cli/tests/layout.rs: a_quiet_line_is_no_line | covered | pass | 7 |
| A sentence names no stream | crates/mu-cli/tests/layout.rs: a_sentence_names_no_stream | covered | pass | 7 |
| An unknown block | crates/mu-cli/tests/layout.rs: an_unknown_block | covered | pass | 7 |
| A block twice | crates/mu-cli/tests/layout.rs: a_block_twice | covered | pass | 7 |
| A block that is not placed yet | crates/mu-cli/tests/layout.rs: a_block_that_is_not_placed_yet | covered | pass | 7 |
| No editor | crates/mu-cli/tests/layout.rs: no_editor | covered | pass | 7 |
| No output for the notices | crates/mu-cli/tests/layout.rs: no_output_for_the_notices | covered | pass | 7 |
| A percent out of range | crates/mu-cli/tests/layout.rs: a_percent_out_of_range | covered | pass | 7 |
| Too many lines | crates/mu-cli/tests/layout.rs: too_many_lines | covered | pass | 7 |
| Any layout reads back | crates/mu-config/tests/layout.rs: any_layout_reads_back | covered | pass | 7 |
| The default layout | crates/mu-cli/tests/config_store.rs: the_default_layout | covered | pass | 7 |
| The default screen | crates/mu-cli/tests/client.rs: the_default_screen | covered | pass | 7 |
| The sidebar layout | crates/mu-cli/tests/client.rs: the_sidebar_layout | covered | pass | 7 |
| The sidebar keeps notices out of main | crates/mu-cli/tests/client.rs: the_sidebar_keeps_notices_out_of_main | covered | pass | 7 |
| One built-in layout | crates/mu-cli/tests/layout.rs: one_built_in_layout | covered | pass | 7 |
| An old built-in name | crates/mu-cli/tests/config_store.rs: an_old_built_in_name | covered | pass | 7 |
| Two text panes | crates/mu-tui/tests/app.rs: two_text_panes | covered | pass | 7 |
| One text pane has no title row | crates/mu-tui/tests/app.rs: one_text_pane_has_no_title_row | covered | pass | 7 |
| A layout with no editor from the server | crates/mu-tui/tests/app.rs: a_layout_with_no_editor_from_the_server | covered | pass | 7 |
| A bad table from the server | crates/mu-tui/tests/update.rs: a_bad_table_from_the_server_keeps_the_layout | covered | pass | 7 |
| Only exclusions | crates/mu-cli/tests/layout.rs: only_exclusions | covered | pass | 7 |
| An empty list of patterns | crates/mu-cli/tests/layout.rs: an_empty_list_of_patterns | covered | pass | 7 |
| A reserved pattern | crates/mu-cli/tests/layout.rs: a_reserved_pattern | covered | pass | 7 |
| A pattern that is a word | crates/mu-cli/tests/layout.rs: a_pattern_that_is_a_word | covered | pass | 7 |
| A pattern that starts with a digit | crates/mu-cli/tests/layout.rs: a_pattern_that_starts_with_a_digit | covered | pass | 7 |
| A list at both limits | crates/mu-config/tests/stream.rs: thirty_two_patterns_are_not_too_many, a_pattern_of_64_characters | covered | pass | 7 |
| A list of 33 patterns | crates/mu-config/tests/layout.rs: a_quiet_list_of_33_patterns | covered | pass | 7 |
| A pattern of 65 characters | crates/mu-config/tests/layout.rs: a_quiet_pattern_of_65_characters | covered | pass | 7 |
| Two outputs show main | crates/mu-tui/tests/update.rs: two_outputs_show_main | covered | pass | 7 |
| A line in two streams of one output | crates/mu-cli/tests/client.rs: a_line_in_two_streams_of_one_output | covered | pass | 7 |
| A channel with no output | crates/mu-tui/tests/update.rs: a_stream_with_no_output_gives_one_notice | covered | pass | 7 |
| The notice of a stream comes back after a Reset | crates/mu-tui/tests/update.rs: the_hint_of_a_stream_with_no_output_comes_back_after_a_reset | covered | pass | 7 |
| The notice of a stream goes to the world of the line | crates/mu-tui/tests/update.rs: the_hint_of_a_stream_with_no_output_goes_to_the_world_of_the_line | covered | pass | 7 |
| The notice comes back after 256 newer pairs | crates/mu-tui/tests/update.rs: the_notice_comes_back_after_256_newer_pairs | covered | pass | 7 |
| The echo with no quiet line | crates/mu-tui/tests/update.rs: the_echo_with_no_quiet_line | covered | pass | 7 |
| A line that one output shows | crates/mu-tui/tests/update.rs: a_line_that_one_output_shows_gives_no_notice | covered | pass | 7 |
| A stream alone after a line that showed | crates/mu-tui/tests/update.rs: a_stream_alone_after_a_line_that_showed | covered | pass | 7 |
| Hide the main output | crates/mu-cli/tests/client.rs: hide_the_main_output | covered | pass | 7 |
| Hide the only output of the notices | crates/mu-cli/tests/client.rs: hide_the_only_output_of_the_notices | covered | pass | 7 |
| Hide a second output of the notices | crates/mu-cli/tests/client.rs: hide_a_second_output_of_the_notices | covered | pass | 7 |
| A page from another world | crates/mu-cli/tests/client.rs: a_page_from_another_world | covered | pass | 7 |
| Patterns of all worlds | crates/mu-cli/tests/layout.rs: patterns_of_all_worlds | covered | pass | 7 |
| The main output of all worlds | crates/mu-cli/tests/layout.rs: the_main_output_of_all_worlds | covered | pass | 7 |
| The id all | crates/mu-cli/tests/layout.rs: the_id_all | covered | pass | 7 |
| The scope after the place | crates/mu-cli/tests/layout.rs: the_scope_after_the_place | covered | pass | 7 |
| A place command with the scope | crates/mu-tui/tests/update.rs: a_place_command_with_the_scope | covered | pass | 7 |
| A prompt in two outputs | crates/mu-tui/tests/update.rs: a_prompt_goes_to_each_output_that_shows_its_stream | covered | pass | 7 |
| No prompt in an output of all worlds | crates/mu-tui/tests/update.rs: an_output_of_all_worlds_shows_no_prompt | covered | pass | 7 |
| Two worlds in one pane | crates/mu-cli/tests/client.rs: two_worlds_in_one_pane | covered | pass | 7 |
| A notice in an output of all worlds | crates/mu-cli/tests/client.rs: a_notice_in_an_output_of_all_worlds | covered | pass | 7 |
| A world with another layout | crates/mu-cli/tests/client.rs: a_world_with_another_layout | covered | pass | 7 |
| An id in upper case | crates/mu-cli/tests/layout.rs: an_id_in_upper_case | covered | pass | 7 |
| Two keys for one id | crates/mu-cli/tests/layout.rs: two_keys_for_one_id | covered | pass | 7 |
| A quiet stream by a glob | crates/mu-tui/tests/update.rs: a_quiet_stream_by_a_glob | covered | pass | 7 |
| An exclusion keeps the notice | crates/mu-tui/tests/update.rs: an_exclusion_keeps_the_notice | covered | pass | 7 |
| A quiet stream does not fill the memory of the notices | crates/mu-tui/tests/update.rs: a_quiet_stream_does_not_fill_the_memory_of_the_notices | covered | pass | 7 |
| The quiet streams of the layout of the world of the line | crates/mu-tui/tests/update.rs: the_quiet_streams_of_the_layout_of_the_world_of_the_line | covered | pass | 7 |
| No mark | crates/mu-tui/tests/app.rs: no_line_has_the_mark | covered | pass | 7 |
| A layout file in use | crates/mu-cli/tests/config_store.rs: a_layout_file_in_use | covered | pass | 7 |
| A bad layout file at start | crates/mu-cli/tests/config_store.rs: a_bad_layout_file_at_start | covered | pass | 7 |
| A file with a built-in name | crates/mu-cli/tests/config_store.rs: a_file_with_a_built_in_name | covered | pass | 7 |
| An unknown field of a layout file | crates/mu-cli/tests/config_store.rs: an_unknown_field_of_a_layout_file | covered | pass | 7 |
| The device names another layout | crates/mu-cli/tests/config_store.rs: the_device_names_another_layout | covered | pass | 7 |
| A layout that does not exist | crates/mu-cli/tests/config_store.rs: a_layout_that_does_not_exist | covered | pass | 7 |
| A change to a layout file changes the revision | crates/mu-cli/tests/config_store.rs: a_change_to_a_layout_file_changes_the_revision | covered | pass | 7 |
| The list with one player layout | crates/mu-cli/tests/layout.rs: the_list_with_one_player_layout | covered | pass | 7 |
| The list with a bad layout file | crates/mu-cli/tests/layout.rs: the_list_with_a_bad_layout_file | covered | pass | 7 |
| A save writes the file | crates/mu-cli/tests/layout.rs: a_save_writes_the_file | covered | pass | 7 |
| A save of a bad layout | crates/mu-cli/tests/layout.rs: a_save_of_a_bad_layout | covered | pass | 7 |
| A save with a built-in name | crates/mu-cli/tests/layout.rs: a_save_with_a_built_in_name; crates/mu-config/tests/names.rs: a_layout_name_of_a_built_in_layout | covered | pass | 7 |
| A save with a bad name | crates/mu-cli/tests/layout.rs: a_save_with_a_bad_name | covered | pass | 7 |
| A save with the name of two dots | crates/mu-cli/tests/layout.rs: a_save_with_the_name_of_two_dots | covered | pass | 7 |
| A save writes the tables | crates/mu-cli/tests/layout.rs: a_save_writes_the_tables | covered | pass | 7 |
| The picture of classic | crates/mu-cli/tests/layout.rs: the_picture_of_classic | covered | pass | 7 |
| The picture of default | crates/mu-cli/tests/layout.rs: the_picture_of_default | covered | pass | 7 |
| An edit places a block | crates/mu-cli/tests/layout.rs: an_edit_places_a_block | covered | pass | 7 |
| An edit gives the same file as the command | crates/mu-cli/tests/layout.rs: an_edit_gives_the_same_file_as_the_command | covered | pass | 7 |
| An insert from the command line | crates/mu-cli/tests/layout.rs: an_insert_from_the_command_line | covered | pass | 7 |
| A delete by id | crates/mu-cli/tests/layout.rs: a_delete_by_id | covered | pass | 7 |
| A table from the command line | crates/mu-cli/tests/layout.rs: a_table_from_the_command_line | covered | pass | 7 |
| A field that the verb does not name stays | crates/mu-cli/tests/layout.rs: a_field_that_the_verb_does_not_name_stays | covered | pass | 7 |
| An empty value resets a field | crates/mu-cli/tests/layout.rs: an_empty_value_resets_a_field | covered | pass | 7 |
| An output verb with no field | crates/mu-cli/tests/layout.rs: an_output_verb_with_no_field | covered | pass | 7 |
| The quiet streams from the command line | crates/mu-cli/tests/layout.rs: the_quiet_streams_from_the_command_line | covered | pass | 7 |
| An edit of a built-in layout | crates/mu-cli/tests/layout.rs: an_edit_of_a_built_in_layout | covered | pass | 7 |
| A bad edit | crates/mu-cli/tests/layout.rs: a_bad_edit | covered | pass | 7 |
| Describe gives each block | crates/mu-cli/tests/layout.rs: describe_gives_each_block | covered | pass | 7 |
| Describe of an unknown layout | crates/mu-cli/tests/layout.rs: describe_of_an_unknown_layout | covered | pass | 7 |
| The data source of a table | crates/mu-cli/tests/layout.rs: describe_gives_each_block | covered | pass | 7 |
| Name the streams of a new pane | crates/mu-tui/tests/update.rs: name_the_streams_of_a_new_pane | covered | pass | 7 |
| Back to the default | crates/mu-tui/tests/update.rs: back_to_the_default_drops_the_table | covered | pass | 7 |
| An id with no output | crates/mu-tui/tests/update.rs: a_table_change_that_is_refused_changes_nothing | covered | pass | 7 |
| A mistyped id from the command line | crates/mu-cli/tests/layout.rs: a_mistyped_id_from_the_command_line | covered | pass | 7 |
| A refused change | crates/mu-tui/tests/update.rs: a_table_change_that_is_refused_changes_nothing | covered | pass | 7 |
| A bad pattern | crates/mu-tui/tests/update.rs: a_table_change_that_is_refused_changes_nothing | covered | pass | 7 |
| Set the quiet streams | crates/mu-tui/tests/update.rs: set_and_print_the_quiet_streams | covered | pass | 7 |
| No quiet stream | crates/mu-tui/tests/update.rs: no_quiet_stream_gives_the_notice_of_sent | covered | pass | 7 |
| Add the notices | crates/mu-tui/tests/app.rs: add_the_notices | covered | pass | 7 |
| Move the tabs | crates/mu-tui/tests/app.rs: move_the_tabs | covered | pass | 7 |
| A bad sentence | crates/mu-tui/tests/app.rs: a_bad_sentence | covered | pass | 7 |
| A sentence names no stream | crates/mu-tui/tests/update.rs: a_table_change_that_is_refused_changes_nothing | covered | pass | 7 |
| A quiet line is no placement sentence | crates/mu-tui/tests/app.rs: a_quiet_line_is_no_placement_sentence | covered | pass | 7 |
| Hide the tabs | crates/mu-tui/tests/app.rs: hide_the_tabs | covered | pass | 7 |
| The editor stays | crates/mu-tui/tests/app.rs: the_editor_stays | covered | pass | 7 |
| Hide a second editor | crates/mu-tui/tests/app.rs: hide_a_second_editor | covered | pass | 7 |
| Resize the notices | crates/mu-tui/tests/app.rs: resize_the_notices | covered | pass | 7 |
| A size of the first block | crates/mu-tui/tests/app.rs: a_size_of_the_first_block | covered | pass | 7 |
| List the plan | crates/mu-tui/tests/app.rs: list_the_plan | covered | pass | 7 |
| The plan shows the quiet streams and the tables | crates/mu-tui/tests/update.rs: the_plan_shows_the_quiet_streams_and_the_tables | covered | pass | 7 |
| Insert in the middle | crates/mu-tui/tests/app.rs: insert_in_the_middle | covered | pass | 7 |
| Edit a line by its id | crates/mu-tui/tests/app.rs: edit_a_line_by_its_id | covered | pass | 7 |
| Delete a line that others need | crates/mu-tui/tests/app.rs: delete_a_line_that_others_need | covered | pass | 7 |
| Arrange mode writes the plan again | crates/mu-tui/tests/arrange.rs: a_change_that_writes_the_plan_again_gives_a_notice_at_the_save | covered | pass | 7 |
| A resize changes one line | crates/mu-tui/tests/app.rs: a_resize_changes_one_line | covered | pass | 7 |
| A hide of an anchor writes the plan again | crates/mu-tui/tests/app.rs: a_hide_of_an_anchor_shows_a_notice | covered | pass | 7 |
| A rewrite keeps the quiet line | crates/mu-tui/tests/update.rs: a_rewrite_keeps_the_quiet_streams_and_the_tables; crates/mu-config/tests/layout.rs: a_move_and_a_rewrite_keep_the_tables_and_the_quiet_streams | covered | pass | 7 |
| A moved block goes before the quiet line | crates/mu-config/tests/layout.rs: a_move_to_a_later_anchor_goes_to_the_end; crates/mu-config/tests/layout.rs: a_change_of_the_screen_keeps_the_tables_and_the_quiet_streams | covered | pass | 7 |
| A drag to the left | crates/mu-tui/tests/app.rs: a_drag_to_the_left | covered | pass | 7 |
| A drag past the smallest pane | crates/mu-tui/tests/app.rs: a_drag_past_the_smallest_pane | covered | pass | 7 |
| A selection beside a divider | crates/mu-tui/tests/app.rs: a_selection_beside_a_divider | covered | pass | 7 |
| A command that changes nothing | crates/mu-tui/tests/app.rs: a_command_that_changes_nothing | covered | pass | 7 |
| A drag back to its start | crates/mu-tui/tests/app.rs: a_drag_back_to_its_start | covered | pass | 7 |
| A save from a built-in layout | crates/mu-cli/tests/client.rs: a_save_from_a_built_in_layout; crates/mu-tui/tests/update.rs: a_save_from_a_built_in_layout_takes_the_device_name | covered | pass | 7 |
| A save to a player layout | crates/mu-cli/tests/client.rs: a_save_to_a_player_layout | covered | pass | 7 |
| A second client gets the change | crates/mu-cli/tests/client.rs: a_second_client_gets_the_change | covered | pass | 7 |
| A new configuration ends arrange mode | crates/mu-tui/tests/arrange.rs: a_new_configuration_ends_arrange_mode | covered | pass | 7 |
| A new configuration ends a drag | crates/mu-tui/tests/app.rs: a_new_configuration_ends_a_drag_and_says_so | covered | pass | 7 |
| The same configuration keeps arrange mode | crates/mu-tui/tests/arrange.rs: a_configuration_with_the_same_revision_keeps_arrange_mode | covered | pass | 7 |
| A failed save ends arrange mode | crates/mu-tui/tests/arrange.rs: a_failed_save_ends_arrange_mode_with_its_own_reason | covered | pass | 7 |
| A focus move ends arrange mode | crates/mu-tui/tests/arrange.rs: a_focus_move_ends_arrange_mode_and_puts_the_layout_back | covered | pass | 7 |
| A focus move ends a drag | crates/mu-tui/tests/app.rs: a_focus_move_during_a_drag_ends_the_drag_and_puts_the_layout_back | covered | pass | 7 |
| A small screen ends arrange mode | crates/mu-tui/tests/app.rs: a_small_screen_ends_arrange_mode | covered | pass | 7 |
| A save from the built-in layout of one world | crates/mu-cli/tests/client.rs: a_save_from_the_built_in_layout_of_one_world; crates/mu-tui/tests/update.rs: a_save_from_the_built_in_layout_of_a_world_sets_its_entry | covered | pass | 7 |
| The other world keeps its layout | crates/mu-cli/tests/client.rs: the_other_world_keeps_its_layout | covered | pass | 7 |
| A name that is too long | crates/mu-cli/tests/client.rs: a_name_that_is_too_long | covered | pass | 7 |
| A device with a built-in name | crates/mu-cli/tests/client.rs: a_device_with_a_built_in_name | covered | pass | 7 |
| Hover over a divider | crates/mu-cli/tests/client.rs: hover_over_a_divider | covered | pass | 7 |
| The mouse moves away | crates/mu-cli/tests/client.rs: the_mouse_moves_away | covered | pass | 7 |
| Hover over a rule that no drag can move | crates/mu-cli/tests/client.rs: hover_over_a_rule_that_no_drag_can_move | covered | pass | 7 |
| The rule of a drag | crates/mu-cli/tests/client.rs: the_rule_of_a_drag | covered | pass | 7 |
| A name that is a word of the sentences | crates/mu-cli/tests/world_config.rs: a_stream_name_that_is_a_word | covered | pass | 7 |
| The length of a name | crates/mu-cli/tests/world_config.rs: the_length_of_a_name | covered | pass | 7 |
| A word that the sentences no longer use | crates/mu-config/tests/stream.rs: the_words_of_the_old_sentences_are_names | covered | pass | 7 |
| Next world | crates/mu-tui/tests/app.rs: ctrl_n_moves_focus | covered | pass | 7 |
| Wrap around | crates/mu-tui/tests/app.rs: ctrl_p_wraps_around | covered | pass | 7 |
| Next world wraps at the end | crates/mu-tui/tests/app.rs: ctrl_n_wraps_at_the_end | covered | pass | 7 |
| Keys with no world | crates/mu-tui/tests/app.rs: keys_with_no_world | covered | pass | 7 |
| One world keeps the focus | crates/mu-tui/tests/app.rs: one_world_keeps_focus | covered | pass | 7 |
| Activity mark | crates/mu-tui/tests/app.rs: activity_mark | covered | pass | 7 |
| An anti-idle line gives no mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_gives_no_mark | covered | pass | 7 |
| An anti-idle line in a pane of all worlds gives no mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_in_a_pane_of_all_worlds_gives_no_mark | covered | pass | 7 |
| The reply to an anti-idle line gives a mark | crates/mu-tui/tests/app.rs: the_reply_to_an_anti_idle_line_gives_a_mark | covered | pass | 7 |
| An anti-idle line keeps a mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_keeps_a_mark | covered | pass | 7 |
| A hidden echo gives a mark | crates/mu-tui/tests/app.rs: a_hidden_echo_marks_a_world_out_of_focus | covered | pass | 7 |
| The default layout shows no echo | crates/mu-tui/tests/app.rs: the_default_layout_shows_no_echo | covered | pass | 7 |
| An output for the echo | crates/mu-tui/tests/app.rs: an_output_for_the_echo; the_main_output_shows_no_echo | covered | pass | 7 |
| An output for the echo of all worlds | crates/mu-tui/tests/app.rs: an_output_for_the_echo_of_all_worlds | covered | pass | 7 |

### Not run

- The tables in the guide: The guide at head holds quiet = ["sent"] after the four lines of default (line 68) and the table [outputs.sent] with show = ["sent"] (lines 294-295), but no test checks the page.

## Verification runs

- exit 0: `cargo nextest run -p mu-config --test stream --locked`
- exit 0: `cargo nextest run -p mu-config --test layout --locked`
- exit 0: `cargo nextest run -p mu-config --locked`
- exit 0: `cargo check -p mu-proto --locked`
- exit 0: `cargo nextest run -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_block_beside_another)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_device_with_a_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_line_in_two_streams_of_one_output)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_line_with_no_world_goes_to_the_notices)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_name_that_is_too_long)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_notice_in_an_output_of_all_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_page_from_another_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_refused_line_goes_to_the_notices)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_refused_line_of_a_world_that_lost_the_focus)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_from_a_built_in_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_from_the_built_in_layout_of_one_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_to_a_player_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_second_client_gets_the_change)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_world_with_another_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=an_output_for_the_notices)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=an_output_with_no_stream_yet)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide_a_second_output_of_the_notices)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide_the_main_output)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide_the_only_output_of_the_notices)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hover_over_a_divider)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hover_over_a_rule_that_no_drag_can_move)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=one_output_for_all_channels)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=one_output_shows_the_notices_too)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_default_screen)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_main_output_is_not_the_first_output_line)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_mouse_moves_away)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_other_world_keeps_its_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_output_above_the_tabs)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_rule_of_a_drag)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_sidebar_keeps_notices_out_of_main)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_sidebar_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=two_worlds_in_one_pane)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_bad_layout_file_at_start)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_change_to_a_layout_file_changes_the_revision)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_file_with_a_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_layout_file_in_use)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_layout_that_does_not_exist)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_old_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_a_layout_file)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_default_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_device_names_another_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_bad_edit)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_block_that_is_not_placed_yet)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_block_twice)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_delete_by_id)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_field_that_the_verb_does_not_name_stays)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_mistyped_id_from_the_command_line)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_pattern_that_is_a_word)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_pattern_that_starts_with_a_digit)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_percent_out_of_range)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_quiet_line_is_no_line)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_reserved_pattern)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_save_of_a_bad_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_save_with_a_bad_name)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_save_with_a_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_save_with_the_name_of_two_dots)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_save_writes_the_file)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_save_writes_the_tables)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_sentence_names_no_stream)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_table_from_the_command_line)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_table_of_no_line)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_table_of_no_line_has_no_part_in_a_check)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_table_of_the_editor)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_edit_gives_the_same_file_as_the_command)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_edit_of_a_built_in_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_edit_places_a_block)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_empty_list_of_patterns)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_empty_value_resets_a_field)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_id_in_upper_case)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_insert_from_the_command_line)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_output_verb_with_no_field)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_unknown_block)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_unknown_field_of_a_table)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=describe_gives_each_block)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=describe_of_an_unknown_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=no_editor)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=no_main_output)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=no_output_for_the_notices)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=one_built_in_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=only_exclusions)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=patterns_of_all_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_id_all)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_list_with_a_bad_layout_file)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_list_with_one_player_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_main_output_of_all_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_numbers_of_the_lines)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_only_output_of_the_notices_omits_them)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_picture_of_classic)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_picture_of_default)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_quiet_streams_from_the_command_line)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_quiet_streams_print_after_the_lines)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_scope_after_the_place)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=too_many_lines)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=two_keys_for_one_id)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_stream_name_that_is_a_word)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_length_of_a_name)'`
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_change_of_the_screen_keeps_the_tables_and_the_quiet_streams)'`
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_move_and_a_rewrite_keep_the_tables_and_the_quiet_streams)'`
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_move_to_a_later_anchor_goes_to_the_end)'`
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_quiet_list_of_33_patterns)'`
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_quiet_pattern_of_65_characters)'`
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=any_layout_reads_back)'`
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=thirty_two_tables_are_not_too_many)'`
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=too_many_tables)'`
- exit 0: `cargo nextest run -p mu-config --test names --locked -E 'test(=a_layout_name_of_a_built_in_layout)'`
- exit 0: `cargo nextest run -p mu-config --test stream --locked -E 'test(=a_pattern_of_64_characters)'`
- exit 0: `cargo nextest run -p mu-config --test stream --locked -E 'test(=the_words_of_the_old_sentences_are_names)'`
- exit 0: `cargo nextest run -p mu-config --test stream --locked -E 'test(=thirty_two_patterns_are_not_too_many)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_bad_sentence)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_command_that_changes_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_drag_back_to_its_start)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_drag_past_the_smallest_pane)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_drag_to_the_left)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_focus_move_during_a_drag_ends_the_drag_and_puts_the_layout_back)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hidden_echo_marks_a_world_out_of_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hide_of_an_anchor_shows_a_notice)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_layout_with_no_editor_from_the_server)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_new_configuration_ends_a_drag_and_says_so)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_notice_shows_under_the_world_in_focus_only)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_quiet_line_is_no_placement_sentence)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_resize_changes_one_line)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_selection_beside_a_divider)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_size_of_the_first_block)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_small_screen_ends_arrange_mode)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=activity_mark)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=add_the_notices)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_gives_no_mark)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_in_a_pane_of_all_worlds_gives_no_mark)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_keeps_a_mark)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_output_for_the_echo)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_output_for_the_echo_of_all_worlds)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_output_that_comes_later_starts_with_new_lines)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_n_moves_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_n_wraps_at_the_end)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_p_wraps_around)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=delete_a_line_that_others_need)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=edit_a_line_by_its_id)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=hide_a_second_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=hide_the_tabs)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=insert_in_the_middle)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=keys_with_no_world)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=list_the_plan)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=move_the_tabs)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_line_has_the_mark)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_text_pane_has_no_title_row)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_world_keeps_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=resize_the_notices)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_default_layout_shows_no_echo)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_editor_stays)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_main_output_shows_no_echo)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_reply_to_an_anti_idle_line_gives_a_mark)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_text_panes)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_change_that_writes_the_plan_again_gives_a_notice_at_the_save)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_configuration_with_the_same_revision_keeps_arrange_mode)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_failed_save_ends_arrange_mode_with_its_own_reason)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_focus_move_ends_arrange_mode_and_puts_the_layout_back)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_new_configuration_ends_arrange_mode)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_place_command_keeps_the_table)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_bad_table_from_the_server_keeps_the_layout)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_channel_left_out_of_a_wildcard)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_hidden_output_keeps_its_table)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_line_that_each_output_omits_names_the_omitted_stream)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_line_that_one_output_shows_gives_no_notice)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_page_stays_out_of_main)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_place_command_with_the_scope)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_prompt_goes_to_each_output_that_shows_its_stream)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_quiet_stream_by_a_glob)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_quiet_stream_does_not_fill_the_memory_of_the_notices)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_refused_line_notice_comes_back_after_a_reset)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_rewrite_keeps_the_quiet_streams_and_the_tables)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_save_from_a_built_in_layout_takes_the_device_name)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_save_from_the_built_in_layout_of_a_world_sets_its_entry)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_stream_alone_after_a_line_that_showed)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_stream_with_no_output_gives_one_notice)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_table_change_that_is_refused_changes_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_table_of_no_line_takes_no_line)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=an_exclusion_keeps_the_notice)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=an_omitted_stream_that_is_quiet_gives_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=an_output_of_all_worlds_shows_no_prompt)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=back_to_the_default_drops_the_table)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=name_the_streams_of_a_new_pane)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=no_quiet_stream_gives_the_notice_of_sent)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=set_and_print_the_quiet_streams)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_echo_with_no_quiet_line)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_hint_of_a_stream_with_no_output_comes_back_after_a_reset)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_hint_of_a_stream_with_no_output_goes_to_the_world_of_the_line)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_notice_comes_back_after_256_newer_pairs)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_plan_shows_the_quiet_streams_and_the_tables)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_quiet_streams_of_the_layout_of_the_world_of_the_line)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=two_outputs_show_main)'`

## Dropped

None.

## Lens notes

- verify: All ten tasks are done in apply.json, so no open-task finding.
- verify: The seven verification runs all exited 0.
- verify: a_hidden_output_keeps_its_table in crates/mu-tui/tests/update.rs would still pass if /pane hide comms were refused, because the table is then unchanged too. The mu-config test a_hidden_output_keeps_its_table asserts that the hide succeeds and the table stays, so the scenario keeps a test that fails without its behavior.
- verify: D5 holds: Layout::tables_text is the one function for the text of quiet and the tables. mu layout show, mu config show, /layout plan and the file writer of the server use it.
- verify: Prior rows R-18, R-19 and R-31 are fixed at head: hints_of matches the notice text, the guide has [outputs.sent], and the 32-table and 32-pattern tests use literals.
- verify: All 10 tasks are done in apply.json, and the 7 verification runs passed. This batch has no open-task finding.
- verify: The rows of prior.json about this batch are fixed at head: the 65-character and 33-pattern tests now check `quiet` with `64` and `32` (R-21, R-28), thirty_two_patterns_are_not_too_many uses the literals 32 and 33 (R-31), the test of a bad table from the server checks an error line (R-22, R-27), and hints_of matches the text of the notice (R-18).
- verify: Every change of the plan (hide, resize, fill, place, rewrite) and each table and quiet change goes through Layout::from_parts, which runs table::check, so a change from a command, the mouse or arrange mode cannot drop main or the last output of the notices.
- verify: The client and the server check a layout with the same function, Layout::from_file. The proto OutputTable cannot carry an empty `show` apart from an absent one, so the client reads an empty `show` from the wire as the default. The server never sends an empty `show`, because it refuses such a file.
- verify: The test of 'A prompt in two outputs' counts rows equal to `HP 10>` and does not tell an unfinished line from a finished one. The unfinished form is pinned by crates/mu-tui/tests/app.rs press_on_the_unfinished_line, and update.rs:2293 sets it for each key, so no finding.
- verify: The tests of 'An exclusion keeps the notice' and 'The quiet streams of the layout of the world of the line' count the hint by its text, not by its level. The one hint path (update.rs:2315, Level::Warning) is checked with is_warning by the test of 'A channel with no output' (update.rs:1752), so a change of level fails a test; no finding.
- verify: The dim owner prefix (model.rs:1482) has no scenario and no test that reads the style of the prefix cells.
- verify: unlisted-edge: a pattern `RE:chan` is refused as a pattern with a bad character, not as a reserved one, because Pattern::new checks `re:` before it lowers the case (stream.rs:218). It is still refused and the error names the field, so no requirement gives a wrong result.
- verify: All waits of the new pty tests in crates/mu-cli/tests/client.rs for this batch wait on the final screen state (wait_rows) or on a notice whose text only the routing of the line produces (`streamchat`), so no unproven wait was found.
- verify: All tasks of apply.json are done; no open-task finding.
- verify: All 10 tasks of apply.json are done, so batch 4 has no open-task finding.
- verify: The tests give the echo of `connect aria secret` as the SOURCE_CREDENTIAL event that the server sends back. They do not type the send. A send adds no line of its own: enqueue in crates/mu-tui/src/update.rs only gives an Effect::Send, so the THEN loses nothing.
- verify: crates/mu-tui/tests/update.rs: no_mark is a second test of the scenario, with the layout NOTICES_OF_ALL. It checks that no row holds `-- `, but it does not check the owner prefix, so app.rs: no_line_has_the_mark is the test that proves the part of the sentence after the owner prefix.
- verify: All seven verification runs passed (0 failed). All ten tasks are done in apply.json.
- verify: The proto-to-LayoutFile mapping, with its rule that an empty `show` is the default, has two copies: `plan`/`layout_file` in crates/mu-server/src/service.rs:296-335 and `plan_message`/`layout_file` in crates/mu-tui/src/layouts.rs:18-58. The server cannot depend on mu-tui, and no decision names one place for it. No finding, because no scenario gives a wrong result today.
- verify: unlisted-edge: `mu layout quiet mine - sent` keeps `-` as a pattern, because Patterns::read treats `-` as the empty list only when it is the one word (crates/mu-config/src/stream.rs:310). No scenario or Not covered entry names this input.
- verify: a_save_with_a_built_in_name (crates/mu-cli/tests/layout.rs:626) is unchanged by the diff. On its own it would still pass without the built-in name check, because save_layout prefixes the error of the bad plan `editor` with the name `default` (crates/mu-server/src/store.rs:1679). crates/mu-config/tests/names.rs:99 covers the check, so the grade stays MET.
- verify: no_quiet_stream_gives_the_notice_of_sent counts the hint text through hints_of and does not check its level. The one call that gives this hint (crates/mu-tui/src/update.rs:2317) is Level::Warning, and update.rs:1752 asserts is_warning on that same hint, so the level is still under test.
- verify: a_rewrite_keeps_the_quiet_streams_and_the_tables (mu-tui) does not assert that the hide took place. The mu-config test a_move_and_a_rewrite_keep_the_tables_and_the_quiet_streams asserts rewritten and the kept tables_text for the same plan. The info line that contains `plan` is asserted by a_hide_of_an_anchor_shows_a_notice on the same command.
- verify: The e2e test a_save_from_a_built_in_layout reads only `place` of laptop.toml. The `quiet = ["sent"]` of the saved plan is asserted on the SaveLayout effect in a_save_from_a_built_in_layout_takes_the_device_name. The server write of quiet belongs to the config-store requirements of another batch.
- verify: Every task in apply.json is done, so this batch raises no open-task finding.
- verify: The PTY tests of the active rule (client.rs 3745-3826) are unchanged by the diff; only the SIDEBAR lines they use gained quiet and the table outputs.main, so their waits are not new.
- verify: a_focus_move_ends_arrange_mode_and_puts_the_layout_back uses one layout for both worlds, as the scenario states; the code puts the layout back before the focus moves (model.rs 1126), so it lands under the old world.
- verify: WORDS at crates/mu-config/src/layout/step.rs:32 holds exactly the keywords of parse.rs (as, above, below, left, right, of, at, with, and, max) and the edges top and bottom; all, worlds and showing are gone, as D4 says.
- verify: a_stream_name_that_is_a_word asserts exit status 1 and stderr names games/alpha.toml, chan and with through fails_naming (crates/mu-cli/tests/support/mod.rs:278). No other check refuses with, so the test is not masked.
- verify: the_length_of_a_name compares the first fields with the 64 letters a and main exactly; the 65 letters fail only the ID_MAX check of BlockId::new.
- verify: Keys move the focus: only the scenario 'An anti-idle line in a pane of all worlds gives no mark' changed in this change; its test (app.rs:2793) now sets all_worlds through an [outputs.sent] table, and would fail if the table were ignored, because the pane of sent of the focused world alpha/aria would then be empty.
- verify: The test of 'An output for the echo of all worlds' uses the world beta/bryn where the scenario names beta/bob; the behaviour checked is the same.
- verify: the_default_layout_shows_no_echo would fail if `quiet = ["sent"]` were dropped from default: the notice line of a stream with no output goes to main through add_line (model.rs:1453), and the test refuses any row that contains `sent`.
- verify: The tests of both requirements are synchronous model tests with no waits, so no unproven-wait applies.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"citation design.md `crates/mu-server/src/store/write.rs` ## Reuse cites a path that does not exist; mark it (new) or (removed)"] | resolved | resolved in round 2 from fixed 270d053baf37373f0d44c708664b8717a871a641 | 1 |  |  | spec_check.py: citation design.md `crates/mu-server/src/store/write.rs` ## Reuse cites a path that does not exist; mark it (new) or (removed) |
| R-2 | 2 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["specs/layout-editing/spec.md","Requirement: The output command changes the table of an output"],"an id with no output on the screen and no table, SHALL change nothing and give a warning."] | resolved | resolved in round 4 from fixed 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  | severity? should-fix 0.68 | The row of the output command names D7 alone, and D7 never says to refuse an id that has no output on the screen and no table. D1 keeps any off-screen table that differs from the default, so a change built from D1 and D7 keeps the table of a mistyped id. Nothing stops `mu layout output mine comm --show chan-*` through EditLayout either, and no CLI scenario tests that case. |
| R-3 | 2 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: The main output of all worlds"],"stderr holds one line that contains `outputs.main` and `all_worlds`"] | resolved | resolved in round 4 from fixed 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  | severity? should-fix 0.76 | The four `mu layout show` scenarios of 'An output can show the streams of all worlds' are covered only by task 3.1, whose `cargo nextest run -p mu-tui` cannot run the CLI or the table check of mu-config. |
| R-4 | 2 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: The only output of the notices omits them"],"stderr holds one line that contains `clients/layouts/mine.toml` and `notices`"] | resolved | resolved in round 4 from fixed 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  | severity? should-fix 0.84 | 'The only output of the notices omits them' is a `mu layout show` stderr scenario covered only by task 3.1 (mu-tui); the notices check lives in task 1.3, which does not cover this requirement. |
| R-5 | 2 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: A table of no line"],"**THEN** the exit status is 0, and stdout holds `[outputs.gone]`"] | resolved | resolved in round 4 from fixed 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  | severity? should-fix 0.82 | 'A table of no line' asserts stdout of `mu layout show` holds `[outputs.gone]`, but its covering task 1.3 verifies with mu-config only, and the task that prints tables (4.1) does not cover it. |
| R-6 | 2 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: A layout keeps its quiet streams"],"**THEN** stdout holds `quiet = [\\"sent\\", \\"chan-*\\"]` after the numbered lines"] | resolved | resolved in round 4 from fixed 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  | severity? should-fix 0.86 | 'A layout keeps its quiet streams' asserts the printed order of `mu layout show`, but its covering task 1.2 verifies with mu-config only; task 4.1 prints `quiet` and does not cover the requirement. |
| R-7 | 2 | 4 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: A layout that mu writes reads back to the same layout: the same tree, ids, quiet list and tables. Enforced: `crates/mu-config/src/layout/write.rs`."] | resolved | resolved in round 4 from fixed 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  |  | pap-1: I1 says a layout that mu writes reads back with the same quiet list and tables, and it names mu-config layout/write.rs as the enforcement point. That file only writes steps from a tree. Today the test parses the written lines back, and so it covers quiet. After D1 and D5, quiet and the tables are no lines: the TOML writer that Reuse puts in mu-server writes them, and the cited property test never runs that writer.; ped-6: I1 names mu-config write.rs and a mu-config property test, but quiet and tables are written to TOML by `layout_text` in mu-server, which takes only lines; the planned property test never runs the file writer, so a writer that drops `all_worlds` passes it. |
| R-8 | 2 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Requirement: A bad list of patterns is refused"],"The error SHALL name the field."] | resolved | resolved in round 4 from fixed 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  |  | Task 1.1 covers 'A bad list of patterns is refused' with tests of stream.rs alone; a `Pattern` cannot know its field, so no planned test proves that the error names `outputs.side.show`, `omit` or `quiet`. |
| R-9 | 2 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D7: The two commands and their verbs"],"An empty value does what the command with nothing does."] | resolved | resolved in round 4 from fixed 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  |  | D7 makes an empty `--show ''` reset `show` while an absent `--show` leaves it, but a proto3 `repeated` field has no presence and cannot be `optional` or sit in a oneof; D6 names no wrapper, and no task tests the empty value, so `--omit x` alone can reset `show`. |
| R-10 | 2 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-layout/spec.md","Requirement: A place changes no table"],"A table of an id that no line places SHALL have no effect."] | resolved | resolved in round 4 from fixed 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  |  | Tables now live beside the plan, so the notices check and routing can count a table of an id that no line places; no task tests that a hidden output's table with `show = ["notices"]` does not satisfy I4 or receive lines. |
| R-11 | 2 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-layout/spec.md","Scenario: A list of 33 patterns"],"**GIVEN** a layout file whose `quiet` holds 33 patterns"] | resolved | resolved in round 4 from fixed 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  |  | The new limits of 32 patterns, 64 characters and 32 tables are tested only past the limit (33, 65, 33); no task tests 32 patterns, a 64-character pattern or 32 tables as accepted, so an off-by-one passes. |
| R-12 | 2 | 4 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"The write of a layout file follows `crates/mu-server/src/store.rs` and `write::layout_text` in `crates/mu-server/src/write.rs`."] | resolved | resolved in round 4 from fixed 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  |  | The text of `quiet` and `[outputs.<id>]` is needed by the server, `mu layout show` and the client, but the design puts the writer only in mu-server, which mu-tui cannot use. |
| R-13 | 2 | 4 | should-fix | in-change | drift | ["artifact",["design.md","D1: A `Layout` is the plan, the quiet list and the tables"],"where `OutputTable` is `show: Option<Vec<Pattern>>`, `omit: Vec<Pattern>` and `all_worlds: bool`"] | resolved | resolved in round 4 from fixed 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  |  | D1 types `quiet`, `show` and `omit` as bare `Vec<Pattern>`, so the match rule and the list limits of `Patterns` must be written again for those fields. |
| R-14 | 2 | 4 | should-fix | in-change | drift | ["artifact",["design.md","D7: The two commands and their verbs"],"`/output <id> show <patterns>` and `omit <patterns>` take patterns with spaces or commas between them"] | resolved | resolved in round 4 from fixed 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  | severity? suggestion 0.64 | The client commands and the `mu layout` verbs each need to split a pattern list and to read `-` or an empty value, and the design names no shared function. |
| R-15 | 2 | 4 | suggestion | in-change |  | ["artifact",["design.md","D6: The API carries one `Plan` message"],"`NamedLayout`, `ClientConfig` (its `layout` field), `SaveLayoutRequest` and `EditLayoutResponse` carry a `Plan` in place of their lines."] | resolved | resolved in round 4 from fixed 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  |  | D6 names a message `ClientConfig` with a `layout` field. portal.proto has no such message. The field is `layout` of GetClientConfigResponse, beside `layout_name`. |
| R-16 | 2 | 4 | suggestion | in-change |  | ["artifact",["design.md","D2: An output shows a line by the line, not by the stream"],"An output shows a line if one of its streams matches `show` and none of its streams matches `omit`."] | resolved | resolved in round 4 from fixed 270e7e44ae2243c87a75305d306473c18d18875c | 2 |  |  | D2's rule that `omit` wins over `show` holds over unbounded stream sets and tables, and only example cases are planned. |
| R-17 | 4 | 5 | blocker | in-change | unmet-requirement | ["path","openspec/changes/output-tables/tasks.md",26] | resolved | resolved in round 5 from fixed fde698f7fe9de60a84acc57b5a4156f32cd235b7 | 4 |  |  | ver-1.1: Task 5.1 is not done. It runs a server and a client with a layout file of D5 to check the change. It is not the review or the archive.; ver-7.1: Task 5.1 is not done: apply.json lists it with done false, and its step is a live check of the routing, not this review or the archive.; ver-8.1: Task 5.1 is not done in apply.json. It is a live check of a server and a client, not this review or the archive, so the exception for open tasks does not apply.; ver-9.1: Task 5.1 is not done: the live check of a server with a layout file of D5, a client, a page and a channel line has not been run. |
| R-18 | 4 | 5 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/update.rs",4833] | resolved | resolved in round 5 from fixed 48bfbf29ff6d3caa7be75f3a50c0a3426a72d9b7 | 4 |  | severity? should-fix 0.61 | The check that no warning names the stream `main` can never fail. hints_of searches the packed rows, which have no whitespace, for `alpha/ariashowsthestreamstream main,`. That text holds a space and the word `stream` twice, so the count is always 0, even if D3 named `main`. The mu-config test an_omitted_line_names_the_stream_of_no_show_or_else_the_omitted_one still covers the rule, so this lowers no grade. |
| R-19 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Requirement: The guide of the layouts describes the tables"],"It SHALL show a table that shows the stream `sent`."] | resolved | resolved in round 5 from fixed 48bfbf29ff6d3caa7be75f3a50c0a3426a72d9b7 | 4 |  | severity? should-fix 0.78 | The guide has no table that shows the stream `sent`. Its only example that shows the echo places `output as sent` with no `[outputs.sent]` table, so the echo shows only through the default of the id. The tables of the guide show only `main` and `chan-*`. |
| R-20 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Verification"],"- [ ] 5.1 Start a server with a layout file of D5, attach a client, and send a page and a channel line."] | resolved | resolved in round 5 from fixed fde698f7fe9de60a84acc57b5a4156f32cd235b7 | 4 |  |  | ver-2.1: Task 5.1 is not done. It is a check against a live server and client, not the review or the archive, so it cannot stay open while the review runs.; ver-3.1: Task 5.1 is not done. It is a live check of the routing by tables, not the review or the archive, so it must not stay open.; ver-4.1: Task 5.1 is not done: the run of a server with a layout file of D5, an attached client, and a page and a channel line in the panes their tables name.; ver-5.1: Task 5.1 is not done: apply.json lists it with done false. Its step is a live run of a server and a client with a layout file of D5, not this review or the archive.; ver-6.1: Task 5.1 is not done: apply.json lists it with done false, and its step is a live run of a server and a client, not this review or the archive. |
| R-21 | 4 | 5 | should-fix | in-change | false-test | ["path","crates/mu-config/tests/stream.rs",205] | resolved | resolved in round 5 from fixed 48bfbf29ff6d3caa7be75f3a50c0a3426a72d9b7 | 4 |  |  | The only test of the scenario 'A pattern of 65 characters' checks only that a 65-letter Pattern is refused. The scenario says the error names `quiet` and holds `64`. If the message lost `64`, or the field prefix of `quiet` were dropped, no test would fail. |
| R-22 | 4 | 5 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/update.rs",4895] | resolved | resolved in round 5 from fixed 48bfbf29ff6d3caa7be75f3a50c0a3426a72d9b7 | 4 |  |  | The test of 'A bad table from the server' only checks that the whole screen contains the word `layout`. The scenario names an error line. The test still passes if the client shows the notice at another level, or if `layout` shows on any other row. |
| R-23 | 4 | 5 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",3893] | resolved | resolved in round 5 from fixed 48bfbf29ff6d3caa7be75f3a50c0a3426a72d9b7 | 4 |  |  | Scenario 'List the plan' says the screen shows the four numbered lines and then `quiet = ["sent"]`. list_the_plan checks only that each row is somewhere on the screen, so a /layout plan that prints quiet before the lines still passes. |
| R-24 | 4 | 5 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/update.rs",4989] | resolved | resolved in round 5 from fixed 48bfbf29ff6d3caa7be75f3a50c0a3426a72d9b7 | 4 |  |  | Scenario 'The plan shows the quiet streams and the tables' says that the numbered lines come first, then quiet, then the table. the_plan_shows_the_quiet_streams_and_the_tables uses screen.contains for each line, so it never checks that order. |
| R-25 | 4 | 5 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/layout.rs",1081] | resolved | resolved in round 5 from fixed 48bfbf29ff6d3caa7be75f3a50c0a3426a72d9b7 | 4 |  |  | Scenario 'A mistyped id from the command line' names exit status 1. a_mistyped_id_from_the_command_line goes through refused_command, which accepts any failed status. A refusal that exits with 2, or that dies on a signal, still passes. Other tests in the file assert status.code(). |
| R-26 | 4 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The guide of the layouts describes the tables"] | accepted | ticket: none; reason: The scenario states what a documentation page holds, and the repository forbids tests that read documentation. The guide holds the table, checked by review. | 4 | operator override |  | the requirement 'The guide of the layouts describes the tables' is PARTIAL: The sentence says: It SHALL show a table that shows the stream `sent`. The guide lists the four lines of `default` with `quiet = ["sent"]`, and describes `[outputs.<id>]` and `quiet`, but no `[outputs.<id>]` table of the guide shows `sent` (ver-3). The project allows no test of the prose of a page, so the scenario has no test. |
| R-27 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The client checks the layout that it gets"] | resolved | resolved in round 5 from fixed 48bfbf29ff6d3caa7be75f3a50c0a3426a72d9b7 | 4 |  |  | the requirement 'The client checks the layout that it gets' is PARTIAL: The code checks the table with the server's rules and keeps the layout. But the only test of 'A bad table from the server' checks the screen for the word `layout`, not for an error line (ver-3). So that scenario has no test that fails when its THEN is wrong. |
| R-28 | 4 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A bad list of patterns is refused"] | resolved | resolved in round 6 from fixed b1cbe661390e02b474d698cf2e85b6dee5965461 | 5 |  |  | the requirement 'A bad list of patterns is refused' is PARTIAL: The code refuses each bad list and names the field. But the only test of 'A pattern of 65 characters' asserts is_err alone. It does not check that the error names `quiet` and holds `64` (ver-2). |
| R-29 | 4 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The output command changes the table of an output"] | resolved | resolved in round 6 from fixed b1cbe661390e02b474d698cf2e85b6dee5965461 | 5 |  |  | the requirement 'The output command changes the table of an output' is PARTIAL: The code does all that the requirement states. The only test of 'A mistyped id from the command line' asserts any failed status, not exit status 1 (ver-4), so the scenario has no test that fails when the exit code is wrong. |
| R-30 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The plan commands list and edit the lines"] | resolved | resolved in round 5 from fixed 48bfbf29ff6d3caa7be75f3a50c0a3426a72d9b7 | 4 |  |  | the requirement 'The plan commands list and edit the lines' is PARTIAL: The code prints the numbered lines, then quiet, then the tables. The tests of 'List the plan' and 'The plan shows the quiet streams and the tables' check only that each line is present, so neither fails if the order changes (ver-2, ver-3). |
| R-31 | 5 | 6 | blocker | in-change | false-test | ["path","crates/mu-config/tests/stream.rs",213] | resolved | resolved in round 6 from fixed b1cbe661390e02b474d698cf2e85b6dee5965461 | 5 |  | severity? should-fix 0.75 | thirty_two_patterns_are_not_too_many takes its count from PATTERNS_MAX of the code under test. If PATTERNS_MAX became 31, the test would still pass: 31 patterns are taken and 32 are refused. a_quiet_list_of_33_patterns would also still pass, because the message at stream.rs:246 holds a literal 32. So no test fails when the scenario 'A list at both limits' (32 patterns are taken) breaks. |
| R-32 | 5 | 6 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/update.rs",4961] | resolved | resolved in round 6 from fixed b1cbe661390e02b474d698cf2e85b6dee5965461 | 5 |  |  | The only test of 'An id with no output', 'A refused change' and 'A bad pattern' checks that the word is somewhere on the screen. Each scenario names a warning line. The code gives Level::Warning, but if the notice came at another level (info or error), the test still passes. The support module has is_warning, and app.rs has notice_with, which checks Level::Warning. This is the same gap as R-22. |
| R-33 | 5 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"mise run check"] | accepted | ticket: https://github.com/seanb4t/mu-portal/issues/511; reason: mise run check failed only on 20 s timeouts of mu-cli script_watch while fseventsd used a whole core. The change touches no script watching, the file passes alone, and one full run of the check passed. CI on the pull request is the gate. | 5 | operator override |  | a verification run failed and matches no matrix row: exit 100 |
| R-34 | 6 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"mise run check"] | accepted | ticket: https://github.com/seanb4t/mu-portal/issues/511; reason: mise run check failed only on 20 s timeouts of mu-cli script_watch while fseventsd used a whole core. The change touches no script watching, the file passes alone, and one full run of the check passed. CI on the pull request is the gate. |  | operator override |  | a verification run failed and matches no matrix row: exit 100 |
| R-35 | 6 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"mise run check"] | accepted | ticket: https://github.com/seanb4t/mu-portal/issues/511; reason: mise run check failed only on 20 s timeouts of mu-cli script_watch while fseventsd used a whole core. The change touches no script watching, the file passes alone, and one full run of the check passed. CI on the pull request is the gate. |  | operator override |  | a verification run failed and matches no matrix row: exit 100 |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/src/config_verb.rs | c6165beb74293b22eea229ea1747530866f31e88 |
| crates/mu-cli/src/layout_verb.rs | ae11d2846c131a0283fdc094cd6b6bf841521bd3 |
| crates/mu-cli/tests/client.rs | cd3ac0eb775dae4aef7ac117a90edb544a0f46ce |
| crates/mu-cli/tests/config_store.rs | 9fb7186df26b206a225bccc99a6816b045f3a912 |
| crates/mu-cli/tests/layout.rs | 73d6308a0ad12d671c498c3fc56a323cd12079e6 |
| crates/mu-cli/tests/support/mod.rs | 02d2e6a2e70d7551551d0891adfc62bf7bd36b13 |
| crates/mu-cli/tests/world_config.rs | 80299ca0dbe7f56c54816fa77a9387fb909f2c00 |
| crates/mu-client/src/lib.rs | 67dd029127cec58d290388639ea0a04e194ea3da |
| crates/mu-config/src/entries.rs | 9ee95c95c90afb709f1c8ef461b8a6ad022a55dc |
| crates/mu-config/src/layout/builtin.rs | cd1b4241142e424dd5cd823b7cfe9fa69467e3c1 |
| crates/mu-config/src/layout/change.rs | e566e44bc4ca5e66cc8861fd82b86b5d523a6ead |
| crates/mu-config/src/layout/mod.rs | bdf6a77a2b692778cae3263f3bd52e38efc1bf36 |
| crates/mu-config/src/layout/parse.rs | d3e7a91fe92d0a6240e470d6087e1f4840e0fc77 |
| crates/mu-config/src/layout/solve.rs | 6d3ca1a494be2327dc1962548e2b13b5b539d399 |
| crates/mu-config/src/layout/step.rs | ba489ba1d455b9ef186c77cf73d667b7c22be17a |
| crates/mu-config/src/layout/table.rs | def61715f4b64dc48b6ebd84c5922a64026ee1ce |
| crates/mu-config/src/layout/tree.rs | 99e4328c43b1985b42daced9f45f2dad6f1fb734 |
| crates/mu-config/src/layout/write.rs | db02174d0541c4c79d6ea4b8d0c05686f4b9ace5 |
| crates/mu-config/src/stream.rs | 36869a5b63eebd9f60ccf782f70ed8fa3b648df1 |
| crates/mu-config/tests/layout.rs | 19b779216ac64ce6dd300bc55f87c526e99b2c1c |
| crates/mu-config/tests/stream.rs | 67ed978a6a8b230e12cb5b23fef92d62f9cdb20e |
| crates/mu-config/tests/support/mod.rs | 7f100fecc9094f568d8af5d8813e9d0ad3b4326f |
| crates/mu-proto/proto/mu/v1/portal.proto | dcd1ae9b72bddc8ad16380a6f49eacb059250d8e |
| crates/mu-server/src/service.rs | e27b52b80d880a79c05010b3987ec48b3698f3a9 |
| crates/mu-server/src/store.rs | bdcff59b100933f1cfb895d6b71f7d45937855cf |
| crates/mu-server/src/write.rs | e2aee8ca1af3c5f5e48048bd3ffa34754f4c47d8 |
| crates/mu-server/tests/store.rs | 845f65f4d1e2a59ffd111f6de0c37488ba0cc3f3 |
| crates/mu-tui/src/arrange.rs | 25d36b306dea97379e8aa22d7697e1379fbc6a3d |
| crates/mu-tui/src/config.rs | d77fbcf333687a81bf36c2d6ba733b818d7e4f91 |
| crates/mu-tui/src/layouts.rs | b77d17e9f2f3758dc32cac8ef26caef862892698 |
| crates/mu-tui/src/lib.rs | f2387161ae7da5cd39c18584b6b84928e22f7bea |
| crates/mu-tui/src/model.rs | fbf16c2fe899cf869c339888a6e3fa38391f2a19 |
| crates/mu-tui/src/registry.rs | e15fa545a5f382f22e7cfa9d9634c40adb1c85db |
| crates/mu-tui/src/run.rs | 717340d3afef4b9a752b67b7fc701ff065b0b24f |
| crates/mu-tui/src/update.rs | 1ca061731fd30993a413512885c96e900d2c2568 |
| crates/mu-tui/tests/app.rs | 5ce7c3b49984a005f618f1117e13e44e34edc014 |
| crates/mu-tui/tests/arrange.rs | 382a40869cb38af452087620ed574d8e1cc44888 |
| crates/mu-tui/tests/history_search.rs | 19cef588d536d13c6706c63676810e3c8d35147f |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | 95bcd6f596959b16048e0590306b58de8748a880 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | 01bce0cd104a18965f3d29e5a8789c3d18ebac1d |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_palette.snap | d7c8a96e167bf6aed8456014d8036c3e258dd2a6 |
| crates/mu-tui/tests/support/mod.rs | 7646d3cc92375ecae1ccf55c01c0f0aa5240724f |
| crates/mu-tui/tests/update.rs | a799cc0888cdf36d5e14902cd02c17c3bd5748c5 |
| docs/src/content/docs/decisions/internal-streams.md | 1f18af2d4a2afe9f209922ed0815ea456d2bde2a |
| docs/src/content/docs/decisions/layout-model.md | 37a30c2725b3b3da1d1e8749d271c5b7f62d953c |
| docs/src/content/docs/guides/client.md | 8f34337c0ce59d768a2045cfc797420d6e1531ce |
| docs/src/content/docs/guides/configuration.md | f4b84f91e89ef788342547156791ec2202bfe8ad |
| docs/src/content/docs/guides/layouts.md | 2b6459cf7a1e1e70acebeeb5dc40649c6eabd9e8 |
| openspec/changes/archive/2026-12-13-live-settings-reload/.openspec.yaml | 5259ffda36b7e8113caabe2b7aabd747127ec172 |
| openspec/changes/archive/2026-12-13-live-settings-reload/clarify.md | 4df1a4bb0ed9be39c853afc0be8036f87c5626c2 |
| openspec/changes/archive/2026-12-13-live-settings-reload/design.md | d34bb4fb258c8af9972abed9c621fb02c59df9a9 |
| openspec/changes/archive/2026-12-13-live-settings-reload/proposal.md | 4b0f341a265d6ebea737a188fde010343d054fef |
| openspec/changes/archive/2026-12-13-live-settings-reload/review.md | 052f74608159c4d36e8021a780348d0a9aff1bfe |
| openspec/changes/archive/2026-12-13-live-settings-reload/specs/config-store/spec.md | 87095c75a8c927584c9262f81e36042decf554b0 |
| openspec/changes/archive/2026-12-13-live-settings-reload/specs/line-rules/spec.md | c0f5ba8abef585a9022294a7caf454b4b4f3a362 |
| openspec/changes/archive/2026-12-13-live-settings-reload/specs/telnet-protocol/spec.md | 65a3388a73a92d0d29d7c13f19b0e7bbf094cf1a |
| openspec/changes/archive/2026-12-13-live-settings-reload/specs/world-editing/spec.md | 3534dc583c11d28295a0f51317bee5d49f365736 |
| openspec/changes/archive/2026-12-13-live-settings-reload/specs/world-sessions/spec.md | bd93af246606f4ab24e8f55a6aaa042613f42b11 |
| openspec/changes/archive/2026-12-13-live-settings-reload/tasks.md | 8c1da66ca75d7eadc2981ab73ef0a0c9adc5b2bb |
| openspec/changes/live-settings-reload/.openspec.yaml | absent |
| openspec/changes/live-settings-reload/clarify.md | absent |
| openspec/changes/live-settings-reload/design.md | absent |
| openspec/changes/live-settings-reload/proposal.md | absent |
| openspec/changes/live-settings-reload/review.md | absent |
| openspec/changes/live-settings-reload/specs/config-store/spec.md | absent |
| openspec/changes/live-settings-reload/specs/line-rules/spec.md | absent |
| openspec/changes/live-settings-reload/specs/telnet-protocol/spec.md | absent |
| openspec/changes/live-settings-reload/specs/world-editing/spec.md | absent |
| openspec/changes/live-settings-reload/specs/world-sessions/spec.md | absent |
| openspec/changes/live-settings-reload/tasks.md | absent |
| openspec/changes/output-tables/.openspec.yaml | 263c438ddb04aada78a68db870afd832f2d8761f |
| openspec/changes/output-tables/clarify.md | 0316ba2db44847ccd19585c844fe2062b69b49ef |
| openspec/changes/output-tables/design.md | e6ad2f20bdc867534bb5a62ea5f0e7dc1fb799fa |
| openspec/changes/output-tables/proposal.md | da45138ecdd92470126dca2f7f4d6d4fb199b5ce |
| openspec/changes/output-tables/specs/client-layout/spec.md | e021b98eacbb63254da1e8c9984b3b48dde4f486 |
| openspec/changes/output-tables/specs/client-notices/spec.md | 59de9047ced9dbc79044ed84913147d7a8bb259c |
| openspec/changes/output-tables/specs/config-store/spec.md | 0f952e4258ecd6cd01dad56717a3825c3cdadc8e |
| openspec/changes/output-tables/specs/layout-editing/spec.md | 24e015592b6e4cebed934d013680d122de16e14c |
| openspec/changes/output-tables/specs/line-rules/spec.md | 5d89d54e1db30dc2b4813a7f67f1686e0c1b7ae1 |
| openspec/changes/output-tables/specs/terminal-client/spec.md | 5a73360c9a6fe56936be9828d12ce8ee3fe583c9 |
| openspec/changes/output-tables/tasks.md | sha256:97034e64718ab8d7137ffac56b4f6007b0296795be0ec2e1f2b423ec728953d8 |
| openspec/review.json | absent |
| openspec/specs/config-store/spec.md | cf3c2cb38f63ead452b7719d872ee81c5add09d2 |
| openspec/specs/line-rules/spec.md | b5a8805c1bd106c41498fcc4d64ced006a5ed943 |
| openspec/specs/telnet-protocol/spec.md | 1fe2708c676b906596e18ad50afe17f0d836051f |
| openspec/specs/world-editing/spec.md | 2e635b0471b4df7cd6e7166aac621e67df6a2316 |
| openspec/specs/world-sessions/spec.md | 4d5bfd2ac74e09204a085e5659db07a65553e912 |

## Plan review (2026-12-13)

Verdict approve at head 19b5ec29126ab6e8992d09696e4d6ef55f27d89d.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
