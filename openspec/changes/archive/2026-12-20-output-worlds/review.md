---
verdict: approve
phase: implementation
reviewed_at: 2026-12-20T23:50:15+00:00
head: 0b6fc01561c78ac1575a71699983b4b248c93558
round: 6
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 8298ab116ec945f90678e643cc62737312b4adac | c01ef56ff1b7e4626570a36d22327758fb040dd3dc23794d02cf08e251ca01c7 | e335d551c284 | changes-requested | 16 | 0 | 0 | 0 |  |
| 2 | plan | check | 11e39531105e133798c8c914f73739024d870516 | 0ebcdc1cc36bef313f1434ca44da654ea4bf8b82af81e11de320ac2f3b655a02 | 804a5df96c81 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | db3c58576f161f15b68667d1fa0b3c5b43032a97 | f2db31e77d963e227815b9c4934df0769761e4c2b9eb596a4c4129afd061f9d4 | 22589ddbf3c0 | changes-requested | 7 | 0 | 0 | 16 |  |
| 4 | implementation | retry | a9bac7dfcb7dbb452a434b93c50acf78b8ed7684 | f2db31e77d963e227815b9c4934df0769761e4c2b9eb596a4c4129afd061f9d4 | 22589ddbf3c0 | approve | 0 | 0 | 0 | 7 |  |
| 5 | implementation | pass | f0f93a86ebba0a39ee26a504ed5f94aef7ae0537 | 9ebc63e5a1e175361a81f736e3df38b29741674b7df5ce37727278c91db5a5b2 | 1caafe954477 | approve-with-notes | 1 | 0 | 0 | 0 |  |
| 6 | implementation | pass | 0b6fc01561c78ac1575a71699983b4b248c93558 | aa51bb4a638befa201815a49df4f663b1bb101932d1d28fe8478e6e951b547ff | 1caafe954477 | approve | 0 | 0 | 0 | 1 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| An output can show the streams of a set of worlds | MET | crates/mu-config/src/layout/table.rs:67 — "(Some(worlds), Some(world)) => worlds.matches(world),"; crates/mu-model/src/key.rs:26 — "Some(worlds) => Self::Worlds(worlds.to_texts()),"; crates/mu-config/src/layout/table.rs:229 — ".any(\|(id, table)\| id.as_str() == MAIN && table.worlds.is_some())"; crates/mu-cli/tests/client.rs:3781 — "assert_eq!("; crates/mu-cli/tests/client.rs:3774 — "one_warning_in_main(&mut client, &["streamchat", "gamma/gil"]).await;"; crates/mu-cli/tests/layout.rs:563 — "output.status.success() && stdout(&output).contains("worlds = [\\"zeta/*\\"]")," |  | 6 |
| A line in an output of a set of worlds names its owner | MET | crates/mu-model/src/state/lines.rs:339 — ".then(\|\| owner.world().unwrap_or(crate::edge::CLIENT_OWNER));"; crates/mu-tui/src/window.rs:140 — "let mut moved = vec![(0, Style::default().add_modifier(Modifier::DIM))];"; crates/mu-cli/tests/client.rs:3818 — ".any(\|row\| row.trim() == "alpha/aria: You say, \\"[Public] one\\"")"; crates/mu-cli/tests/client.rs:3848 — ".strip_prefix("client: ")" |  | 6 |
| A world sends a line by its own layout | MET | crates/mu-model/src/state.rs:728 — "let layout = layouts.of(world);"; crates/mu-model/src/key.rs:76 — "PaneKey::new(Owner::of_output(table.worlds.as_ref(), world), id.clone())"; crates/mu-cli/tests/client.rs:3892 — "!packed(&sides(&client.rows()).1).contains("beta/bryn:")," |  | 6 |
| A line shows in each output that matches it | MET | crates/mu-config/src/layout/mod.rs:236 — "table.admits(world) && table.shows(id, streams)"; crates/mu-config/src/layout/mod.rs:252 — ".filter(\|(_, table)\| table.admits(world))"; crates/mu-cli/tests/client.rs:3914 — "one_warning_in_main(&mut client, &["streampages", "alpha/aria"]).await;" |  | 6 |
| The tables of a layout are checked | MET | crates/mu-config/src/layout/table.rs:28 — "#[serde(deny_unknown_fields)]"; crates/mu-server/src/migrate/output_worlds.rs:63 — ".is_some_and(\|value\| value.as_bool().is_some())"; crates/mu-cli/tests/layout.rs:428 — "&[FILE, "all_worlds", "output-worlds", "mu migrate --apply"],"; crates/mu-cli/tests/layout.rs:47 — "matching.len() == 1 && output.status.code() == Some(1) && stdout(&output).is_empty()," |  | 6 |
| At most one output is the main output | MET | crates/mu-config/src/layout/table.rs:233 — ""outputs.main.worlds: the output `main` shows the current world","; crates/mu-cli/tests/layout.rs:384 — "bad_file(&with_tail(&lines, tail), &["outputs.main", "worlds"]).await;"; crates/mu-cli/tests/layout.rs:464 — "matching == 1 && output.status.code() == Some(1) && stdout(&output).is_empty()," |  | 6 |
| The pane of a world | MET | crates/mu-model/src/key.rs:93 — "if outputs.clone().any(\|id\| *id == main) {"; crates/mu-model/src/key.rs:125 — "self.pane(&key_of(&self.layout.layout, self.focus.as_deref(), id))"; crates/mu-model/tests/snapshot.rs:248 — "PaneKey::new(Owner::Worlds(vec!["*".to_owned()]), block("side"))" |  | 6 |
| A place changes no table | MET | crates/mu-config/src/layout/mod.rs:356 — "Self::from_parts(steps, self.quiet.clone(), self.outputs.clone())"; crates/mu-tui/tests/arrange.rs:561 — "assert_eq!(app.layout().outputs(), &table);"; crates/mu-tui/tests/update.rs:5124 — "assert_eq!(model.layout().outputs(), &table);" |  | 6 |
| A prompt goes to the outputs that show its streams | MET | crates/mu-model/src/server.rs:215 — "for key in keys.iter().filter(\|key\| !key.owner.is_shared()) {"; crates/mu-model/src/key.rs:26 — "Some(worlds) => Self::Worlds(worlds.to_texts()),"; crates/mu-tui/tests/update.rs:1889 — "r#"worlds = ["alpha/aria"]"#,"; crates/mu-tui/tests/update.rs:1898 — "(0, 1),"; crates/mu-tui/tests/update.rs:1863 — "(1, 1, 0)" |  | 6 |
| A bad list of worlds is refused | MET | crates/mu-config/src/world_id.rs:221 — "let glob = text.to_ascii_lowercase();"; crates/mu-config/src/world_id.rs:233 — "if !glob.contains(['*', '?']) && glob.parse::<WorldId>().is_err() {"; crates/mu-config/src/world_id.rs:279 — "if texts.len() > PATTERNS_MAX {"; crates/mu-config/src/layout/table.rs:177 — "LayoutError::whole(word, format!("outputs.{id}.worlds: {reason}"))"; crates/mu-cli/tests/layout.rs:572 — "bad_file(&with_tail(SIDE, tail), &["outputs.side.worlds"]).await;"; crates/mu-config/tests/layout.rs:1988 — "text.contains("outputs.side.worlds") && text.contains("129"),"; crates/mu-cli/tests/layout.rs:588 — "shows(&with_tail(SIDE, tail), &["worlds = [\\"alpha/*\\"]"]).await;" |  | 6 |
| An output of a set of worlds keeps the notices only with the pattern of every world | MET | crates/mu-config/src/layout/table.rs:241 — "&& table.worlds.as_ref().is_none_or(WorldPatterns::has_every)"; crates/mu-config/src/world_id.rs:332 — "self.0.iter().any(\|pattern\| pattern.text == EVERY)"; crates/mu-config/src/layout/mod.rs:179 — "table::check(&steps, &outputs)?;"; crates/mu-cli/tests/layout.rs:597 — "bad_file(&with_tail(ONLY_SIDE, tail), &[FILE, "notices"]).await;"; crates/mu-tui/tests/update.rs:5232 — "table_of(&model, "side").worlds.map(\|list\| list.to_texts())," |  | 6 |
| A line has a kind and no part of the theme | MET | crates/mu-model/src/edge.rs:176 — "pub owner: Option<String>,"; crates/mu-model/src/state/lines.rs:335 — "let owner = pane"; crates/mu-model/src/state/lines.rs:339 — ".then(\|\| owner.world().unwrap_or(crate::edge::CLIENT_OWNER));"; crates/mu-model/src/key.rs:26 — "Some(worlds) => Self::Worlds(worlds.to_texts()),"; crates/mu-model/src/edge.rs:101 — "pub enum LineKind {"; crates/mu-model/tests/lines.rs:170 — "(LineKind::Notice(Level::Warning), "unknown command /nosuch")"; crates/mu-model/tests/lines.rs:189 — "assert_eq!((line.text.as_str(), line.runs), ("ab", vec![red]));"; crates/mu-model/tests/lines.rs:209 — "(Some(ARIA), "hi")" |  | 6 |
| No line has the mark of a notice | MET | crates/mu-tui/src/window.rs:110 — "match line.owner.as_deref() {"; crates/mu-tui/src/window.rs:138 — "let prefix = format!("{}: ", clean(owner));"; crates/mu-tui/src/window.rs:130 — "Some(leader) if !leader.is_empty() => format!("{} {text}", clean(leader)),"; crates/mu-model/src/state/lines.rs:339 — ".then(\|\| owner.world().unwrap_or(crate::edge::CLIENT_OWNER));"; crates/mu-tui/tests/app.rs:4705 — "holds("alpha/aria: 🔶 unknown command")"; crates/mu-tui/tests/app.rs:4708 — "&& !holds("-- "),"; crates/mu-tui/tests/update.rs:2510 — "&& !holds("-- ")," |  | 6 |
| EditLayout changes one line of a layout | MET | crates/mu-cli/src/layout_verb.rs:198 — "let worlds = worlds.map(world_patterns).transpose()?;"; crates/mu-server/src/service.rs:756 — "worlds: output"; crates/mu-config/src/layout/table.rs:88 — "worlds: change.worlds.unwrap_or_else(\|\| self.worlds.clone()),"; crates/mu-cli/tests/layout.rs:1168 — ""worlds = [\\"*\\"]","; crates/mu-cli/tests/layout.rs:1017 — ".any(\|line\| line == "3. output as notices right of main, 30%")," |  | 6 |
| The verbs of mu layout and mu world take the names of the client commands | MET | crates/mu-cli/src/layout_verb.rs:118 — "OutputSet {"; crates/mu-config/src/world_id.rs:371 — "WORLDS_CURRENT => Ok(None),"; crates/mu-cli/tests/layout.rs:2026 — "(Some(0), Some(1), true),"; crates/mu-cli/tests/layout.rs:1990 — "output.status.code() == Some(2) && stderr(&output).contains("hide")," |  | 6 |
| The table of an output in the API carries its worlds | MET | crates/mu-proto/proto/mu/v1/portal.proto:348 — "repeated string worlds = 4;"; crates/mu-proto/proto/mu/v1/portal.proto:367 — "PatternList worlds = 5;"; crates/mu-server/src/service.rs:346 — "worlds: table.worlds.unwrap_or_default(),"; crates/mu-server/src/service.rs:386 — "if list.patterns.is_empty() {"; crates/mu-cli/tests/client_library.rs:728 — "assert_eq!(mine.plan.outputs["comms"].worlds, ["alpha/*"]);"; crates/mu-cli/tests/client_library.rs:764 — "text.contains("show = [\\"pages\\"]") && text.contains("worlds = [\\"*\\"]"),"; crates/mu-cli/tests/client_library.rs:773 — "text.contains("show = [\\"chan-*\\"]") && !text.contains("worlds")," |  | 6 |
| The flag worlds of mu layout output-set takes the value of the command | MET | crates/mu-cli/src/layout_verb.rs:176 — "let list = worlds_value(text).map_err(\|(word, reason)\| {"; crates/mu-config/src/world_id.rs:366 — """ => Err(("; crates/mu-cli/tests/layout.rs:1197 — ".any(\|line\| line == "worlds = [\\"alpha/*\\", \\"beta/bryn\\"]"),"; crates/mu-cli/tests/layout.rs:1215 — "&& !shown.iter().any(\|line\| line.starts_with("worlds")),"; crates/mu-cli/tests/layout.rs:1227 — "output.status.code() == Some(1) && stderr(&output).contains(word),"; crates/mu-cli/tests/layout.rs:1231 — "assert_eq!(fs::read_to_string(dir.path().join(FILE)).unwrap(), content);" |  | 6 |
| The step output-worlds moves all_worlds to worlds | MET | crates/mu-server/src/migrate.rs:76 — "pub const STEPS: &[Step] = &[COMMAND_NAMES, OUTPUT_WORLDS];"; crates/mu-server/src/migrate/output_worlds.rs:63 — ".is_some_and(\|value\| value.as_bool().is_some())"; crates/mu-server/src/migrate/output_worlds.rs:82 — "Some(_) if id.get() == MAIN => {"; crates/mu-server/src/migrate/output_worlds.rs:85 — "Some(true) if !table.contains_key(WORLDS) => replace_with_every(table),"; crates/mu-server/src/migrate.rs:665 — "assert_eq!(names, ["command-names", "output-worlds"]);"; crates/mu-server/tests/config_migration.rs:961 — "layout_of_0_1_0("[outputs.chat]\\nshow = [\\"chat\\"]\\nworlds = [\\"*\\"]\\n")"; crates/mu-server/tests/config_migration.rs:1083 — "(Ok(Vec::new()), text.to_owned(), false)" |  | 6 |
| The built binary migrates an old layout file | MET | crates/mu-server/src/migrate.rs:418 — "check_load(snapshot, server_check, &file.path, &text)?;"; crates/mu-server/src/migrate.rs:424 — "let copy = format!("{}{}", file.path, copy_suffix(name));"; crates/mu-cli/tests/migrate.rs:340 — "assert_eq!(fs::read_to_string(&file).unwrap(), OLD_LAYOUT);"; crates/mu-cli/tests/migrate.rs:357 — "fs::read_to_string(beside(&file, ".before-output-worlds")).unwrap(),"; crates/mu-cli/tests/migrate.rs:374 — "assert_eq!(fs::read_to_string(&file).unwrap(), OLD_LAYOUT);"; crates/mu-cli/tests/doctor.rs:627 — "holds(&old[0], &["problem", "output-worlds", "mu migrate --apply"]);"; crates/mu-cli/tests/doctor.rs:633 — "!stdout(&after).contains("clients/layouts/mine.toml")," |  | 6 |
| The output-set command changes the table of an output | MET | crates/mu-model/src/layouts.rs:29 — "("worlds", _) => Ok(TableChange {"; crates/mu-model/src/layouts.rs:277 — "match table_change(field, value) {"; crates/mu-config/src/layout/table.rs:88 — "worlds: change.worlds.unwrap_or_else(\|\| self.worlds.clone()),"; crates/mu-config/src/layout/table.rs:233 — ""outputs.main.worlds: the output `main` shows the current world","; crates/mu-config/src/world_id.rs:233 — "if !glob.contains(['*', '?']) && glob.parse::<WorldId>().is_err() {"; crates/mu-tui/tests/update.rs:5197 — "refused_on(DEFAULT, "/output-set main worlds all", "worlds");"; crates/mu-tui/tests/update.rs:5202 — "refused_on(COMMS_BESIDE, "/output-set comms worlds alpha", "alpha");"; crates/mu-tui/tests/update.rs:5188 — "assert_eq!(model.layout(), &before, "{command}");"; crates/mu-tui/tests/update.rs:5108 — "assert_eq!(model.layout().lines(), DEFAULT[..4], "{command}");"; crates/mu-cli/tests/layout.rs:1326 — "let code = refused_command(&["output-set", "mine", "comm", "--show", "chan-*"], "comm").await;" |  | 6 |
| The output-set command takes a list of worlds | MET | crates/mu-config/src/world_id.rs:364 — "pub fn worlds_value(text: &str) -> Result<Option<WorldPatterns>, (String, &'static str)> {"; crates/mu-config/src/world_id.rs:370 — "WORLDS_ALL => Ok(Some(WorldPatterns::every())),"; crates/mu-config/src/world_id.rs:371 — "WORLDS_CURRENT => Ok(None),"; crates/mu-config/src/stream.rs:199 — "text.split(\|c: char\| c == ',' \|\| c.is_whitespace())"; crates/mu-tui/tests/update.rs:5140 — "let effects = run_command(&mut model, "/output-set comms worlds alpha/*, beta/bryn");"; crates/mu-tui/tests/update.rs:5164 — "assert!(screen.contains(r#"worlds = ["*"]"#), "{screen}");"; crates/mu-tui/tests/update.rs:5175 — "(Some(texts(&["chan-*"])), None)"; crates/mu-tui/tests/update.rs:5207 — "refused_on(COMMS_BESIDE, "/output-set comms worlds", "worlds");" |  | 6 |
| Keys change the current world | MET | crates/mu-tui/src/keymap.rs:765 — "keymap.bind(Chord::with(code, Modifiers::ALT), EntryId::of(entry));"; crates/mu-model/src/server.rs:190 — "let marked = !is_anti_idle(event) && !internal && self.session.mark_unseen(index);"; crates/mu-model/src/state/lines.rs:339 — ".then(\|\| owner.world().unwrap_or(crate::edge::CLIENT_OWNER));"; crates/mu-tui/src/window.rs:111 — "Some(owner) => prefixed(owner, shown),"; crates/mu-tui/tests/app.rs:2956 — "assert_eq!(sent_rows(&mut app), ["beta/bryn: > @@"]);"; crates/mu-tui/tests/app.rs:2957 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn");"; crates/mu-tui/tests/app.rs:503 — "assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");"; crates/mu-tui/tests/app.rs:484 — "("[alpha/aria] beta/bryn*", "[alpha/aria] beta/bryn*")" |  | 6 |
| The echo of a send is in the stream sent | MET | crates/mu-model/src/server.rs:203 — "let streams = if is_echo(event) {"; crates/mu-model/src/server.rs:204 — "Streams::sent()"; crates/mu-tui/tests/app.rs:3013 — "sent_rows(&mut app),"; crates/mu-tui/tests/app.rs:3015 — "["alpha/aria: > one", "beta/bryn: > two"]"; crates/mu-tui/tests/app.rs:2982 — "assert_eq!(sent_rows(&mut app), ["> hello"]);"; crates/mu-tui/tests/update.rs:2310 — "assert_eq!(hints_of(&mut model, "alpha/aria", "sent"), 1);" |  | 6 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A page from another world | crates/mu-cli/tests/client.rs: a_page_from_another_world | covered | pass | 6 |
| Two worlds of three | crates/mu-cli/tests/client.rs: two_worlds_of_three | covered | pass | 6 |
| A list that leaves out the current world | crates/mu-cli/tests/client.rs: a_list_that_leaves_out_the_current_world | covered | pass | 6 |
| A pattern that matches no world | crates/mu-cli/tests/layout.rs: a_pattern_that_matches_no_world | covered | pass | 6 |
| Patterns of all worlds | crates/mu-cli/tests/layout.rs: patterns_of_all_worlds | covered | pass | 6 |
| The main output of all worlds | crates/mu-cli/tests/layout.rs: the_main_output_of_all_worlds | covered | pass | 6 |
| The id all | crates/mu-cli/tests/layout.rs: the_id_all | covered | pass | 6 |
| The scope after the place | crates/mu-cli/tests/layout.rs: the_scope_after_the_place | covered | pass | 6 |
| A place command with the scope | crates/mu-tui/tests/update.rs: a_place_command_with_the_scope | covered | pass | 6 |
| Two worlds in one pane | crates/mu-cli/tests/client.rs: two_worlds_in_one_pane | covered | pass | 6 |
| One world in the list | crates/mu-cli/tests/client.rs: one_world_in_the_list | covered | pass | 6 |
| A notice in an output of all worlds | crates/mu-cli/tests/client.rs: a_notice_in_an_output_of_all_the_worlds | covered | pass | 6 |
| A notice of no world in a list of one game | crates/mu-cli/tests/client.rs: a_notice_of_no_world_in_a_list_of_one_game | covered | pass | 6 |
| A world with another layout | crates/mu-cli/tests/client.rs: a_world_with_another_layout | covered | pass | 6 |
| Two lists for one id | crates/mu-cli/tests/client.rs: two_lists_for_one_id | covered | pass | 6 |
| Two outputs show main | crates/mu-cli/tests/client.rs: two_outputs_show_main | covered | pass | 6 |
| A line in two streams of one output | crates/mu-cli/tests/client.rs: a_line_in_two_streams_of_one_output | covered | pass | 6 |
| A stream that only a list of other worlds shows | crates/mu-cli/tests/client.rs: a_stream_that_only_a_list_of_other_worlds_shows | covered | pass | 6 |
| A table of the editor | crates/mu-cli/tests/layout.rs: a_table_of_the_editor | covered | pass | 6 |
| An unknown field of a table | crates/mu-cli/tests/layout.rs: an_unknown_field_of_a_table | covered | pass | 6 |
| The old field all_worlds | crates/mu-cli/tests/layout.rs: the_old_field_all_worlds | covered | pass | 6 |
| A table of no line has no part in a check | crates/mu-cli/tests/layout.rs: a_table_of_no_line_has_no_part_in_a_check | covered | pass | 6 |
| A table of no line takes no line | crates/mu-tui/tests/update.rs: a_table_of_no_line_takes_no_line | covered | pass | 6 |
| Thirty-two tables | crates/mu-config/tests/layout.rs: thirty_two_tables_are_not_too_many | covered | pass | 6 |
| Too many tables | crates/mu-config/tests/layout.rs: too_many_tables | covered | pass | 6 |
| The main output is not the first output line | crates/mu-cli/tests/client.rs: the_main_output_is_not_the_first_output_line | covered | pass | 6 |
| No main output | crates/mu-cli/tests/layout.rs: no_main_output | covered | pass | 6 |
| No main output and no output of the notices | crates/mu-cli/tests/layout.rs: no_main_output_and_no_output_of_the_notices | covered | pass | 6 |
| A second main output | crates/mu-cli/tests/layout.rs: a_second_main_output | covered | pass | 6 |
| A second screen with no main | crates/mu-cli/tests/client.rs: a_second_screen_with_no_main | covered | pass | 6 |
| The default layout keeps main | crates/mu-cli/tests/layout.rs: the_default_layout_keeps_main | covered | pass | 6 |
| The table of main with all worlds in a layout with no main | crates/mu-cli/tests/layout.rs: the_table_of_main_with_all_worlds_in_a_layout_with_no_main | covered | pass | 6 |
| The lowest-numbered output line | crates/mu-model/tests/snapshot.rs: the_lowest_numbered_output_line | covered | pass | 6 |
| The main output beats the order of the lines | crates/mu-model/tests/snapshot.rs: the_main_output_beats_the_order_of_the_lines | covered | pass | 6 |
| The output in front of the stack | crates/mu-model/tests/snapshot.rs: the_output_in_front_of_the_stack; crates/mu-tui/tests/app.rs: the_output_in_front_of_the_stack | covered | pass | 6 |
| The first output shows all worlds | crates/mu-model/tests/snapshot.rs: the_first_output_shows_all_the_worlds | covered | pass | 6 |
| The pane of no world | crates/mu-model/tests/snapshot.rs: the_pane_of_no_world | covered | pass | 6 |
| A move keeps the table | crates/mu-tui/tests/arrange.rs: a_place_command_keeps_the_table | covered | pass | 6 |
| A hidden output keeps its table | crates/mu-tui/tests/update.rs: a_hidden_output_keeps_its_table | covered | pass | 6 |
| A table of no line | crates/mu-cli/tests/layout.rs: a_table_of_no_line | covered | pass | 6 |
| A prompt in two outputs | crates/mu-tui/tests/update.rs: a_prompt_goes_to_each_output_that_shows_its_stream | covered | pass | 6 |
| No prompt in an output of all worlds | crates/mu-tui/tests/update.rs: an_output_of_all_the_worlds_shows_no_prompt | covered | pass | 6 |
| No prompt in an output of one world | crates/mu-tui/tests/update.rs: an_output_of_one_world_shows_no_prompt | covered | pass | 6 |
| An empty list of worlds | crates/mu-cli/tests/layout.rs: an_empty_list_of_worlds | covered | pass | 6 |
| A game name with no wildcard | crates/mu-config/tests/layout.rs: a_game_name_with_no_wildcard | covered | pass | 6 |
| An empty pattern | crates/mu-config/tests/layout.rs: an_empty_pattern | covered | pass | 6 |
| A character that no world id holds | crates/mu-cli/tests/layout.rs: a_character_that_no_world_id_holds | covered | pass | 6 |
| A list of worlds at both limits | crates/mu-config/tests/layout.rs: a_list_of_worlds_at_both_limits | covered | pass | 6 |
| A list of 33 worlds | crates/mu-config/tests/layout.rs: a_list_of_33_worlds | covered | pass | 6 |
| A pattern of 130 characters | crates/mu-config/tests/layout.rs: a_pattern_of_130_characters | covered | pass | 6 |
| A pattern in upper case | crates/mu-cli/tests/layout.rs: a_pattern_in_upper_case | covered | pass | 6 |
| The only notices output of one game | crates/mu-cli/tests/layout.rs: the_only_notices_output_of_one_game | covered | pass | 6 |
| The only notices output of every world | crates/mu-cli/tests/layout.rs: the_only_notices_output_of_every_world | covered | pass | 6 |
| A command that narrows the only notices output | crates/mu-tui/tests/update.rs: a_command_that_narrows_the_only_notices_output | covered | pass | 6 |
| A notice | crates/mu-model/tests/lines.rs: a_notice_has_its_kind | covered | pass | 6 |
| A line with a color of the game | crates/mu-model/tests/lines.rs: a_game_color_is_a_run | covered | pass | 6 |
| A pane of all worlds | crates/mu-model/tests/lines.rs: a_line_names_its_owner | covered | pass | 6 |
| No mark | crates/mu-tui/tests/app.rs: no_line_has_the_mark | covered | pass | 6 |
| An edit places a block | crates/mu-cli/tests/layout.rs: an_edit_places_a_block | covered | pass | 6 |
| An edit gives the same file as the command | crates/mu-cli/tests/layout.rs: an_edit_gives_the_same_file_as_the_command | covered | pass | 6 |
| An insert from the command line | crates/mu-cli/tests/layout.rs: an_insert_from_the_command_line | covered | pass | 6 |
| A delete by id | crates/mu-cli/tests/layout.rs: a_delete_by_id | covered | pass | 6 |
| A table from the command line | crates/mu-cli/tests/layout.rs: a_table_from_the_command_line | covered | pass | 6 |
| A field that the verb does not name stays | crates/mu-cli/tests/layout.rs: a_field_that_the_verb_does_not_name_stays | covered | pass | 6 |
| An empty value resets a field | crates/mu-cli/tests/layout.rs: an_empty_value_resets_a_field | covered | pass | 6 |
| An output verb with no field | crates/mu-cli/tests/layout.rs: an_output_verb_with_no_field | covered | pass | 6 |
| The quiet streams from the command line | crates/mu-cli/tests/layout.rs: the_quiet_streams_from_the_command_line | covered | pass | 6 |
| A new verb | crates/mu-cli/tests/layout.rs: a_new_verb | covered | pass | 6 |
| An old verb of mu layout | crates/mu-cli/tests/layout.rs: an_old_verb_of_mu_layout | covered | pass | 6 |
| An old verb of mu world | crates/mu-cli/tests/layout.rs: an_old_verb_of_mu_world | covered | pass | 6 |
| The current world in an output | crates/mu-cli/tests/layout.rs: the_current_world_in_an_output | covered | pass | 6 |
| The list in a list of layouts | crates/mu-cli/tests/client_library.rs: the_list_in_a_list_of_layouts | covered | pass | 6 |
| An absent list in a change | crates/mu-cli/tests/client_library.rs: an_absent_list_in_a_change | covered | pass | 6 |
| An empty list in a change | crates/mu-cli/tests/client_library.rs: an_empty_list_in_a_change | covered | pass | 6 |
| A list of worlds from the command line | crates/mu-cli/tests/layout.rs: a_list_of_worlds_from_the_command_line | covered | pass | 6 |
| The current world from the command line | crates/mu-cli/tests/layout.rs: the_current_world_from_the_command_line | covered | pass | 6 |
| A bad world pattern from the command line | crates/mu-cli/tests/layout.rs: a_bad_world_pattern_from_the_command_line | covered | pass | 6 |
| An empty worlds flag | crates/mu-cli/tests/layout.rs: an_empty_worlds_flag | covered | pass | 6 |
| Every world becomes a list | crates/mu-server/tests/config_migration.rs: every_world_becomes_a_list | covered | pass | 6 |
| The current world loses the line | crates/mu-server/tests/config_migration.rs: the_current_world_loses_the_line | covered | pass | 6 |
| A comment stays beside the new key | crates/mu-server/tests/config_migration.rs: a_comment_stays_beside_the_new_key | covered | pass | 6 |
| The table main | crates/mu-server/tests/config_migration.rs: the_table_main | covered | pass | 6 |
| The table main with every world | crates/mu-server/tests/config_migration.rs: the_table_main_with_every_world | covered | pass | 6 |
| An inline table of outputs | crates/mu-server/tests/config_migration.rs: an_inline_table_of_outputs | covered | pass | 6 |
| A table with both keys | crates/mu-server/tests/config_migration.rs: a_table_with_both_keys | covered | pass | 6 |
| A value that is no boolean | crates/mu-server/tests/config_migration.rs: a_value_that_is_no_boolean | covered | pass | 6 |
| A client layer with the key | crates/mu-server/tests/config_migration.rs: a_client_layer_with_the_key | covered | pass | 6 |
| The plan of the step | crates/mu-cli/tests/migrate.rs: the_plan_of_the_step | covered | pass | 6 |
| The apply of the step | crates/mu-cli/tests/migrate.rs: the_apply_of_the_step | covered | pass | 6 |
| The restore of the step | crates/mu-cli/tests/migrate.rs: the_restore_of_the_step | covered | pass | 6 |
| mu doctor before and after the step | crates/mu-cli/tests/doctor.rs: mu_doctor_before_and_after_the_step | covered | pass | 6 |
| Name the streams of a new pane | crates/mu-tui/tests/update.rs: name_the_streams_of_a_new_pane | covered | pass | 6 |
| Back to the default | crates/mu-tui/tests/update.rs: back_to_the_default_drops_the_table | covered | pass | 6 |
| An id with no output | crates/mu-tui/tests/update.rs: a_table_change_that_is_refused_changes_nothing (/output-set comm show chan-*) | covered | pass | 6 |
| A mistyped id from the command line | crates/mu-cli/tests/layout.rs: a_mistyped_id_from_the_command_line | covered | pass | 6 |
| A refused change | crates/mu-tui/tests/update.rs: a_table_change_that_is_refused_changes_nothing (/output-set main omit notices) | covered | pass | 6 |
| A bad pattern | crates/mu-tui/tests/update.rs: a_table_change_that_is_refused_changes_nothing (/output-set main omit !pages) | covered | pass | 6 |
| A list of worlds for main | crates/mu-tui/tests/update.rs: a_list_of_worlds_for_main | covered | pass | 6 |
| A bad world pattern | crates/mu-tui/tests/update.rs: a_bad_world_pattern | covered | pass | 6 |
| A list of worlds | crates/mu-tui/tests/update.rs: a_list_of_worlds | covered | pass | 6 |
| Every world by a word | crates/mu-tui/tests/update.rs: every_world_by_a_word | covered | pass | 6 |
| Back to the current world | crates/mu-tui/tests/update.rs: back_to_the_current_world | covered | pass | 6 |
| Worlds with no value | crates/mu-tui/tests/update.rs: worlds_with_no_value | covered | pass | 6 |
| Next world | crates/mu-tui/tests/app.rs: alt_right_moves_focus | covered | pass | 6 |
| The second pair | crates/mu-tui/tests/app.rs: the_second_pair_moves_the_focus | covered | pass | 6 |
| Ctrl+N and Ctrl+P keep the focus | crates/mu-tui/tests/app.rs: ctrl_n_and_ctrl_p_keep_the_focus | covered | pass | 6 |
| Wrap around | crates/mu-tui/tests/app.rs: alt_left_wraps_around | covered | pass | 6 |
| Next world wraps at the end | crates/mu-tui/tests/app.rs: alt_right_wraps_at_the_end | covered | pass | 6 |
| Keys with no world | crates/mu-tui/tests/app.rs: keys_with_no_world | covered | pass | 6 |
| One world keeps the focus | crates/mu-tui/tests/app.rs: one_world_keeps_focus | covered | pass | 6 |
| Activity mark | crates/mu-tui/tests/app.rs: activity_mark | covered | pass | 6 |
| An anti-idle line gives no mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_gives_no_mark | covered | pass | 6 |
| An anti-idle line in a pane of all worlds gives no mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_in_a_pane_of_all_the_worlds_gives_no_mark | covered | pass | 6 |
| The reply to an anti-idle line gives a mark | crates/mu-tui/tests/app.rs: the_reply_to_an_anti_idle_line_gives_a_mark | covered | pass | 6 |
| An anti-idle line keeps a mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_keeps_a_mark | covered | pass | 6 |
| A hidden echo gives a mark | crates/mu-tui/tests/app.rs: a_hidden_echo_marks_a_world_out_of_focus | covered | pass | 6 |
| The default layout shows no echo | crates/mu-tui/tests/app.rs: the_default_layout_shows_no_echo | covered | pass | 6 |
| An output for the echo | crates/mu-tui/tests/app.rs: an_output_for_the_echo; crates/mu-tui/tests/app.rs: the_main_output_shows_no_echo; crates/mu-cli/tests/client.rs: the_default_dims | covered | pass | 6 |
| An output for the echo of all worlds | crates/mu-tui/tests/app.rs: an_output_for_the_echo_of_all_the_worlds | covered | pass | 6 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate output-worlds --strict` (round 6)
- exit 0: `cargo tree -p mu-config --locked -i wildmatch` (round 6)
- exit 0: `cargo nextest run -p mu-config --locked` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(worlds) + test(world_id) + test(wildcard) + test(upper_case) + test(notices_output) + test(matches_no_world)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(the_list_in_a_list_of_layouts) + test(list_in_a_change)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(from_the_command_line) + test(current_world_in_an_output) + test(empty_worlds_flag)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(worlds) + test(world_in_the_list) + test(lists_for_one_id) + test(other_worlds_shows) + test(another_world) + test(another_layout) + test(one_game) + test(leaves_out_the_current_world)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test update --test arrange --locked` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(shows_no_prompt) + test(prompt_goes_to_each_output)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui -p mu-model --locked` (round 6)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(output_worlds) + test(steps) + binary(config_migration)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test migrate --test doctor --test layout --locked -E 'test(the_step) + test(the_old_field_all_worlds)'` (round 6)
- exit 0: `mise run docs:check` (round 6)
- exit 0: `mise run lint:changes` (round 6)
- exit 0: `mise run check && mise run lint:specs && ! rg -n 'all_worlds' crates docs --glob '!crates/mu-server/src/migrate/output_worlds.rs' --glob '!crates/mu-server/tests/config_migration.rs' --glob '!crates/mu-cli/tests/migrate.rs' --glob '!crates/mu-cli/tests/doctor.rs' --glob '!crates/mu-cli/tests/layout.rs' --glob '!crates/mu-proto/proto/mu/v1/portal.proto' --glob '!docs/src/content/docs/guides/layouts.md' --glob '!docs/src/content/docs/guides/doctor.md'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_line_in_two_streams_of_one_output) + test(=a_list_that_leaves_out_the_current_world) + test(=a_notice_in_an_output_of_all_the_worlds) + test(=a_notice_of_no_world_in_a_list_of_one_game) + test(=a_page_from_another_world) + test(=a_second_screen_with_no_main) + test(=a_stream_that_only_a_list_of_other_worlds_shows) + test(=a_world_with_another_layout) + test(=one_world_in_the_list) + test(=the_main_output_is_not_the_first_output_line) + test(=two_lists_for_one_id) + test(=two_outputs_show_main) + test(=two_worlds_in_one_pane) + test(=two_worlds_of_three)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=an_absent_list_in_a_change) + test(=an_empty_list_in_a_change) + test(=the_list_in_a_list_of_layouts)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(=mu_doctor_before_and_after_the_step)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_bad_world_pattern_from_the_command_line) + test(=a_character_that_no_world_id_holds) + test(=a_delete_by_id) + test(=a_field_that_the_verb_does_not_name_stays) + test(=a_list_of_worlds_from_the_command_line) + test(=a_mistyped_id_from_the_command_line) + test(=a_new_verb) + test(=a_pattern_in_upper_case) + test(=a_pattern_that_matches_no_world) + test(=a_second_main_output) + test(=a_table_from_the_command_line) + test(=a_table_of_no_line) + test(=a_table_of_no_line_has_no_part_in_a_check) + test(=a_table_of_the_editor) + test(=an_edit_gives_the_same_file_as_the_command) + test(=an_edit_places_a_block) + test(=an_empty_list_of_worlds) + test(=an_empty_value_resets_a_field) + test(=an_empty_worlds_flag) + test(=an_insert_from_the_command_line) + test(=an_old_verb_of_mu_layout) + test(=an_old_verb_of_mu_world) + test(=an_output_verb_with_no_field) + test(=an_unknown_field_of_a_table) + test(=no_main_output) + test(=no_main_output_and_no_output_of_the_notices) + test(=patterns_of_all_worlds) + test(=the_current_world_from_the_command_line) + test(=the_current_world_in_an_output) + test(=the_default_layout_keeps_main) + test(=the_id_all) + test(=the_main_output_of_all_worlds) + test(=the_old_field_all_worlds) + test(=the_only_notices_output_of_every_world) + test(=the_only_notices_output_of_one_game) + test(=the_quiet_streams_from_the_command_line) + test(=the_scope_after_the_place) + test(=the_table_of_main_with_all_worlds_in_a_layout_with_no_main)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test migrate --locked -E 'test(=the_apply_of_the_step) + test(=the_plan_of_the_step) + test(=the_restore_of_the_step)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_game_name_with_no_wildcard) + test(=a_list_of_33_worlds) + test(=a_list_of_worlds_at_both_limits) + test(=a_pattern_of_130_characters) + test(=an_empty_pattern) + test(=thirty_two_tables_are_not_too_many) + test(=too_many_tables)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_game_color_is_a_run) + test(=a_line_names_its_owner) + test(=a_notice_has_its_kind)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=the_first_output_shows_all_the_worlds) + test(=the_lowest_numbered_output_line) + test(=the_main_output_beats_the_order_of_the_lines) + test(=the_output_in_front_of_the_stack) + test(=the_pane_of_no_world)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(=a_client_layer_with_the_key) + test(=a_comment_stays_beside_the_new_key) + test(=a_table_with_both_keys) + test(=a_value_that_is_no_boolean) + test(=an_inline_table_of_outputs) + test(=every_world_becomes_a_list) + test(=the_current_world_loses_the_line) + test(=the_table_main) + test(=the_table_main_with_every_world)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hidden_echo_marks_a_world_out_of_focus) + test(=activity_mark) + test(=alt_left_wraps_around) + test(=alt_right_moves_focus) + test(=alt_right_wraps_at_the_end) + test(=an_anti_idle_line_gives_no_mark) + test(=an_anti_idle_line_in_a_pane_of_all_the_worlds_gives_no_mark) + test(=an_anti_idle_line_keeps_a_mark) + test(=an_output_for_the_echo) + test(=an_output_for_the_echo_of_all_the_worlds) + test(=ctrl_n_and_ctrl_p_keep_the_focus) + test(=keys_with_no_world) + test(=no_line_has_the_mark) + test(=one_world_keeps_focus) + test(=the_default_layout_shows_no_echo) + test(=the_main_output_shows_no_echo) + test(=the_output_in_front_of_the_stack) + test(=the_reply_to_an_anti_idle_line_gives_a_mark) + test(=the_second_pair_moves_the_focus)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_place_command_keeps_the_table)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_bad_world_pattern) + test(=a_command_that_narrows_the_only_notices_output) + test(=a_hidden_output_keeps_its_table) + test(=a_list_of_worlds) + test(=a_list_of_worlds_for_main) + test(=a_place_command_with_the_scope) + test(=a_table_change_that_is_refused_changes_nothing) + test(=a_table_of_no_line_takes_no_line) + test(=back_to_the_current_world) + test(=back_to_the_default_drops_the_table) + test(=every_world_by_a_word) + test(=name_the_streams_of_a_new_pane) + test(=no_mark) + test(=worlds_with_no_value)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_prompt_goes_to_each_output_that_shows_its_stream) + test(=an_output_of_all_the_worlds_shows_no_prompt) + test(=an_output_of_one_world_shows_no_prompt)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_default_dims)'` (round 6)

## Dropped

None.

## Lens notes

- verify: Read check of task 7.1 on docs/src/content/docs/guides/layouts.md holds: the part An output of a set of worlds shows the channels of alpha/aria and beta/bryn in one pane, and the part A layout file of an older build names mu migrate --apply.
- verify: Read check of task 7.1 on docs/src/content/docs/guides/commands.md holds: the row of output-set names the forms worlds with patterns, all or current.
- verify: Read check of task 7.2 holds: the row of output-set in commands.md and the description in crates/mu-model/src/commands.rs line 142 hold the same text.
- verify: Invariants I1 to I4 are enforced at their Enforced paths, and their named tests exist (two_lists_for_one_id, world_patterns_round_trip, output_worlds_follows_command_names, the_sample_of_output_worlds_loads, a_list_of_worlds). Row R-24 is fixed: design.md D9 rule 4 and I3 now name the_sample_of_output_worlds_loads, which exists at crates/mu-server/tests/config_migration.rs:967.
- verify: Wait risk, no finding: two_lists_for_one_id (crates/mu-cli/tests/client.rs:3884) waits for Welcome, aria. on the left side and then asserts the right side holds no beta/bryn:. PtyClient feeds vt100 chunk by chunk, so a frame split by a read after the main cells could leave the old chat row. That needs the chat row at or below the row of the greeting, which this review did not confirm, so no order is named.
- verify: The scenario A move keeps the table is also run by a_move_keeps_the_table in crates/mu-tui/tests/arrange.rs, which drags the block, while a_place_command_keeps_the_table runs the /block-place of the WHEN step. Both compare the whole table, worlds included.
- verify: an_empty_pattern (crates/mu-config/tests/layout.rs:2003) still passes if the empty check of WorldPattern::new (crates/mu-config/src/world_id.rs:222) is removed, because the world-id check at line 233 refuses an empty text with the same field name. The behavior of the scenario holds either way, so this is no finding.
- verify: The scenarios A game name with no wildcard and An empty pattern name mu layout plan-show, and their tests read the layout through mu-config. The tests of mu-cli in crates/mu-cli/tests/layout.rs (an_empty_list_of_worlds, a_character_that_no_world_id_holds) prove that plan-show prints the same error of the field worlds on one line of stderr.
- verify: The scenario A command that narrows the only notices output checks the table with table_of in place of the printout of /output-set side. It asserts the same value, worlds = ["*"].
- verify: The prompt path has one writer of the unfinished line, crates/mu-model/src/server.rs:217, and it skips each shared key, so no other path gives a pane of worlds a prompt.
- verify: The new tests of this batch are synchronous model tests or runs of the mu binary that end before they assert, so no wait applies.
- verify: Batch 3 grades only the requirement A line has a kind and no part of the theme, so it reads no read check of tasks.md.
- verify: The tests of this requirement are synchronous unit tests of the core with no wait, so no unproven-wait applies.
- verify: a_line_names_its_owner fails if Owner::of_output loses its Worlds branch (the pane key becomes the world, and Panes::push keeps no owner) or if Panes::push stops keeping the owner of a shared pane.
- verify: Both tests of the scenario No mark (app.rs no_line_has_the_mark and update.rs no_mark) put in the echo of the login as a credential event with the text connect aria ****, and do not send the text through the editor. The THEN is about the drawn rows, so the assertion still checks it.
- verify: app.rs no_line_has_the_mark asserts the rows alpha/aria: 🔶 unknown command and alpha/aria: 💬 layouts: default. So a mark put after the owner prefix also fails it, besides the check that no row holds the mark.
- verify: No source file under crates/*/src holds the text of the mark, and the built-in leaders are emoji, so the only thing that comes before the text of a line is the leader of the theme and the owner prefix <owner>: of window.rs prefixed.
- verify: a_bad_world_pattern_from_the_command_line would also pass if the verb sent the raw text, because world_patterns of crates/mu-server/src/service.rs refuses `alpha` with status 1 and the same word. The scenario states only what the verb does, so this is no finding.
- verify: Batch 5 owns no read check and no row of prior.json: R-24 belongs to no requirement of this batch.
- verify: R-17 is gone at head: a_client_layer_with_the_key now asserts that the run gives Ok with no migrated file, so a step that ran on clients/global.toml would make check_load refuse the run and fail the test.
- verify: R-24 is gone at head: D9 rule 4 and I3 of design.md name the_sample_of_output_worlds_loads, which exists in crates/mu-server/tests/config_migration.rs and migrates the sample through migrate::run, whose check_load loads the new text.
- verify: The 'and the layout loads' and 'mu takes the layout mine' steps hold through migrate::run: check_load runs client_error on the new text before the write, and migrated_layout unwraps the run, so a layout that does not load fails each test.
- verify: the_table_main covers main with false only, which the general drop branch also removes; the_table_main_with_every_world covers the main branch, because without it main would get worlds and check_load would refuse the run.
- verify: A non-boolean all_worlds in main stays (a_value_in_main_that_is_no_boolean). D9 says main loses all_worlds whatever its value, but Not covered of design.md lists a value of all_worlds that is no boolean, so this lowers no grade.
- verify: The four binary tests run the mu process to its end and wait on no other component, so they rely on no wait.
- verify: back_to_the_current_world asserts the table of the layout (show chan-*, worlds none) and does not run /output-set comms to read the printed text; the print comes from OutputTable::text, which writes worlds only when it is set (crates/mu-config/src/layout/table.rs:112), and a_list_of_worlds and every_world_by_a_word assert the printed form.
- verify: worlds_with_no_value: the empty arm of worlds_value (crates/mu-config/src/world_id.rs:366) is also refused by the empty-list check of WorldPatterns::new, and the warning holds the command text `comms worlds`. The scenario behaviour (warning naming worlds, no effect, same layout) still fails the test if the refusal is removed, so no finding.
- verify: unlisted-edge: `/output-set comms worlds ALL` or `CURRENT` in upper case is refused as a bad pattern, because worlds_value compares the trimmed text with `all` and `current` before WorldPattern lowers the case. No scenario or line of Not covered names the case of the two words.
- verify: The prior rows of prior.json belong to other requirements of other batches; none names the two requirements of batch 7.
- verify: The scenario An output for the echo of all worlds names the fake world beta/bob; its test an_output_for_the_echo_of_all_the_worlds uses beta/bryn. The world name plays no part in the THEN, so this is no gap.
- verify: The part of the echo SHALL sentence 'whatever streams the event carries' is proven by the_echo_with_no_quiet_line in crates/mu-tui/tests/update.rs: send_echo gives the player event the stream main, and the test asserts one hint of the stream sent, which only the forced stream sent gives.
- verify: The unit tests of app.rs inject the player event that the server sends after Enter; the round trip of a typed line to the pane of sent is proven end to end by the_default_dims in crates/mu-cli/tests/client.rs, which asserts the dim row '> hello' right of the divider.
- verify: D6 holds: Look in crates/mu-tui/src/window.rs has no field all_worlds, and the prefix is drawn from line.owner alone; the owner is set only for a shared pane in crates/mu-model/src/state/lines.rs push.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: A notice of no world in a list of one game"],"**THEN** the pane of `notices` shows a line that starts with `client: \\ud83d\\udd36 `"] | resolved | resolved in round 3 from fixed d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  | severity? should-fix 0.76 | D6 draws the owner prefix only for a line that has an owner, but the core gives a line of no world no owner, so the `client: ` prefix of a notice of no world in a pane with `worlds` is lost. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Requirement: The flag worlds of mu layout output-set takes the value of the command"],"IF a pattern is bad, THEN the verb SHALL exit with status 1, name the pattern and write nothing."] | resolved | resolved in round 3 from fixed d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | D8 makes `--worlds` a text flag, so `--worlds focus` is a bad pattern with status 1, while the command-names scenario that task 3.2 says still passes requires status 2. No delta of this change modifies that scenario. |
| R-3 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","7. Docs and the change note"],"the forms of `worlds` match the description of the argument in `crates/mu-tui/src/registry.rs`"] | resolved | resolved in round 3 from fixed d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | Task 7.2 checks the forms of `worlds` against the argument description in `crates/mu-tui/src/registry.rs`, but that file only looks the entry up; the description text is in `SHARED_ENTRIES` of `crates/mu-model/src/commands.rs`. |
| R-4 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The field worlds in mu-config"],"Add the tests `a_pattern_that_matches_no_world`, `the_old_field_all_worlds`, `an_empty_list_of_worlds`"] | resolved | resolved in round 3 from fixed d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | The verify filter of task 2.2 does not select a_pattern_that_matches_no_world, so the named verification passes without running the test of its scenario. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","4. The client core"],"Add the tests `two_worlds_of_three`, `a_list_that_leaves_out_the_current_world`, `one_world_in_the_list`"] | resolved | resolved in round 3 from fixed d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | The verify filter of task 4.2 does not select a_list_that_leaves_out_the_current_world, so the task's verification never runs the proof of its scenario. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","6. The migration step"],"and `mu_doctor_before_and_after_the_step` to `crates/mu-cli/tests/doctor.rs`"] | resolved | resolved in round 3 from fixed d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | The verify filter of task 6.2 does not select mu_doctor_before_and_after_the_step, whose name holds after_the_step and not of_the_step. |
| R-7 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/data-migration/spec.md","Requirement: The step output-worlds moves all_worlds to worlds"],"It SHALL drop `all_worlds` from the table `main`, and keep a `worlds` that a table already has."] | resolved | resolved in round 3 from fixed d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | the_table_main and the sample give main only all_worlds = false, which the generic false rule already drops, so the main branch of apply (drop whatever value) is never tested with true. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D9: The step output-worlds"],"`apply` visits each table of `outputs`, as a table or an inline table."] | resolved | resolved in round 3 from fixed d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | D9 makes find and apply handle an output table written as an inline table, and no test or sample of task 6.1 holds an inline table. |
| R-9 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/config-store/spec.md","Requirement: The table of an output in the API carries its worlds"],"an absent list SHALL keep the field, an empty list SHALL remove it, and any other list SHALL replace it."] | resolved | resolved in round 3 from fixed d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | The absent case of the three-state worlds change (keep the field) has no test: every planned test sets or removes worlds, and the field-stays test has no worlds. |
| R-10 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Requirement: A bad list of worlds is refused"],"holds a pattern that is empty, longer than 129 characters, or has a character other than"] | resolved | resolved in round 3 from fixed d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | The requirement refuses an empty pattern, and no planned test passes worlds = [""]; only the empty list is tested. |
| R-11 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/client-layout/spec.md","Scenario: Two worlds of three"],"**AND** no pane of `chat` shows `[Public] three`"] | resolved | resolved in round 3 from fixed d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | two_worlds_of_three asserts the absence of [Public] three with no sync point for that line, so the test passes when the line simply has not arrived yet. |
| R-12 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D2: A list of world patterns in mu-config"],"at most `PATTERNS_MAX` (32) patterns"] | resolved | resolved in round 3 from fixed d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | D2 restates the 129-character limit as 2 * PART_MAX + 1 and a second PATTERNS_MAX of 32, though WORLD_KEY_MAX and stream::PATTERNS_MAX exist. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D2: A list of world patterns in mu-config"],"`current` removes the field, an empty text is an error, and any other text is a list."] | resolved | resolved in round 3 from fixed d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  | severity? should-fix 0.66 | mu layout output-set --worlds '' is an error by D2, while --show '' resets its field; no scenario or test covers the empty flag and Not covered does not list it. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D2: A list of world patterns in mu-config"],"Each `WorldPattern` keeps its text in lower case and a `wildmatch::WildMatch`"] | resolved | resolved in round 3 from fixed d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | WorldPatterns has an unbounded domain with a round trip (read, lower case, text of the table, TableFile, API message and back) that a few example tests do not pin. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D2: A list of world patterns in mu-config"],"splits a typed value on spaces and commas, as `Patterns::read` does"] | resolved | resolved in round 3 from fixed d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | WorldPatterns repeats the list code of Patterns (new with a count limit, read split on spaces and commas, to_texts, matches, Display) and varies only the per-pattern check. |
| R-16 | 1 | 3 | should-fix | in-change | next-change | ["artifact",["review","intent"],"A place changes no table"] | resolved | resolved in round 3 from fixed d2deb95deff1fd89eea60d8ddc20607527be4a6a | 1 |  |  | the requirement 'A place changes no table' carries no item of the proposal's What Changes and no part of the goal |
| R-17 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-server/tests/config_migration.rs",1063] | resolved | resolved in round 4 from fixed 12026de2c65c5feb5b8087c2b07221e8d35a3dd6 | 3 |  |  | a_client_layer_with_the_key ignores the result of the run, so it still passes if the step ran on clients/global.toml: check_load refuses a client layer with [outputs.chat] (ClientLayer has deny_unknown_fields and no outputs) before any copy or write, and the run puts nothing back to change. Removing the kind filter of chain or the FileKind::Layout limit for client layers leaves the test green. |
| R-18 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",3780] | resolved | resolved in round 4 from fixed 12026de2c65c5feb5b8087c2b07221e8d35a3dd6 | 3 |  |  | a_list_that_leaves_out_the_current_world checks only that the packed screen holds the texts streamchat and alpha/aria. The alert bar alone satisfies that check. The scenario names one warning line in the pane of main, and the test checks neither the pane, the count nor the level. |
| R-19 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",3893] | resolved | resolved in round 4 from fixed 12026de2c65c5feb5b8087c2b07221e8d35a3dd6 | 3 |  |  | a_stream_that_only_a_list_of_other_worlds_shows checks only that the packed screen holds streampages and alpha/aria. The alert bar alone satisfies that check. The scenario names one warning line in the pane of main, and the test checks neither the pane, the count nor the level. |
| R-20 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",3756] | resolved | resolved in round 4 from fixed 12026de2c65c5feb5b8087c2b07221e8d35a3dd6 | 3 |  |  | two_worlds_of_three uses the notice only as a wait on two substrings of the packed screen. It never asserts that one warning line holds both chat and gamma/gil, so a notice shown twice, or at another level, still passes. |
| R-21 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An output can show the streams of a set of worlds"] | resolved | resolved in round 4 from fixed 12026de2c65c5feb5b8087c2b07221e8d35a3dd6 | 3 |  |  | the requirement 'An output can show the streams of a set of worlds' is PARTIAL: The code holds the whole SHALL sentence. The scenarios Two worlds of three and A list that leaves out the current world have only tests with a weak-assertion finding (ver-3, ver-1): no test fails when the one warning line is missing from main or is shown twice. |
| R-22 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A line shows in each output that matches it"] | resolved | resolved in round 4 from fixed 12026de2c65c5feb5b8087c2b07221e8d35a3dd6 | 3 |  |  | the requirement 'A line shows in each output that matches it' is PARTIAL: The code holds the SHALL sentence. The scenario A stream that only a list of other worlds shows has only a test with a weak-assertion finding (ver-2): it passes when the warning shows only in the alert bar and not in the pane of main. |
| R-23 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The step output-worlds moves all_worlds to worlds"] | resolved | resolved in round 4 from fixed 12026de2c65c5feb5b8087c2b07221e8d35a3dd6 | 3 |  |  | the requirement 'The step output-worlds moves all_worlds to worlds' is PARTIAL: The code holds every part of the sentence and each scenario, but the only test of the scenario 'A client layer with the key' is masked (ver-1): it passes even when the step runs on the client layer, because the check of the new text refuses it before any write. |
| R-24 | 5 | 6 | should-fix | in-change | drift | ["artifact",["design.md","D9: The step output-worlds"],"which migrates the sample and loads the result"] | resolved | resolved in round 6 from fixed 5524b46dbce0da1c02ce635d89bdb598093c935b | 5 |  |  | D9 (stored-data rule 4) and I3 name every_world_becomes_a_list as the test that migrates the sample and loads the result. At head that test migrates its own small layout. The sample is migrated by the_sample_of_output_worlds_loads, which the design does not name, so the design points a reader at the wrong proof of the sample. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Changed-20261220-170459.416.yaml | ad7d030fbf9d5bb48c9fc645d1f2a3913c1fb9db | sha256:e17fdd59439d3946c3aaf1a93824729a83ecbf3bda07c480d2532aa03c9a597a |
| crates/mu-cli/src/layout_verb.rs | 9d00e0ffb677c9d65dbca52c2712632cb82b61fb | sha256:1d43c0664dafbd0b0ee6b66772a17be1d8d451d4fba21cb5f5329c2ca08a8f17 |
| crates/mu-cli/tests/client.rs | 1e23f644dee9508e4a364433cdb8176cbafa66f5 | sha256:9bd941253933a305aa0020d40ac7b4748c660c1d9124d6ae7ae0e5ac78d8ac2b |
| crates/mu-cli/tests/client_library.rs | 681a21a84dfd2f2edadaeefed3864c289a3a8c3b | sha256:0e02c97d9cb9e1ca12e9e1f8ef28fe8435a522838744b62df7283d07d6428bc4 |
| crates/mu-cli/tests/doctor.rs | f31720c78bfeb2151489b2b6d2dc542c1eb1309a | sha256:f38a3f39e5e5628de1d5d80f6350a83bf370acbef299c7c6d4958492f5b5d143 |
| crates/mu-cli/tests/layout.rs | 28e405d2466323423a15c3519c066778e7aaaf19 | sha256:9d0db584eb861654007893f97d01a70e9210a43259af2d66e9e1b87b4a86f8a0 |
| crates/mu-cli/tests/migrate.rs | 12fab1fb6c4d600cba138f284124ef0d0ba61782 | sha256:aafb599a7657d2ecd3578e0788fbe663565dfcb0ccd492d73283c89a3ac6c358 |
| crates/mu-config/src/layout/mod.rs | f1fa25cb19501987ae2ef54549990b0cd2263bdc | sha256:67328db923a76e34c4cde290c1b71e9f6e6f2862641a1b7e7dcb961494227783 |
| crates/mu-config/src/layout/solve.rs | 312687c9b5fc7b7b675b63617295ebb44fcd50f5 | sha256:7573da553f4aa0e8bbc60004812741304a97c5582c863c2eea37e426db78d959 |
| crates/mu-config/src/layout/table.rs | aaa81e9f1d4d9f832dec83246c42046cf151bd86 | sha256:7306ed4a407e867705eaaccc534aeebe4bd2df81aac2f0332eb20c55f0da9794 |
| crates/mu-config/src/lib.rs | f13752d32cda5047008628c6d13044bb2bc0200a | sha256:a978e40c34dfcff9a094d4177aae932c254d9d1782e82446f186fd5c90a87ccf |
| crates/mu-config/src/stream.rs | 419f0b1b500e07f73e8753497d641e3483bc11e6 | sha256:0ada25644784034d5a23b9a510d5d0532b913ec08d236d6860b01c775e707106 |
| crates/mu-config/src/world_id.rs | c041092b2a74acc3b0222b54d746a437fa86f5b2 | sha256:02015c50bb68a9bc6476e79b70ea58d5ce69b8414ad60490ce64fb8349c4fe8e |
| crates/mu-config/tests/layout.rs | 724c6c29d60bf1ae416a06dee372a701ced3a299 | sha256:313c930035bd904afa6edda39c506a7faa06d6d6c61cb1c4fe1503b4ea69b857 |
| crates/mu-model/src/commands.rs | 29e5872a1a2a2fd67a63a7c579d09365ac30a765 | sha256:261beba814fc95ab9798ec27243dd18f0a2dcc1621951caefac41acf7c0b20df |
| crates/mu-model/src/edge.rs | 18f33613ea3de6d0c27213700a1ffd8569ceebe3 | sha256:1f88f442c6ab6a03b1fbb722229d60ae7fcc6e7d3720382edd04dcdb9fa86ada |
| crates/mu-model/src/key.rs | 09a916654075a58bda0d694b20b6bb93691fbe7e | sha256:d5e84a7d668ad5e41bd5c3b291398b3182fd5e4e068a258081eb0e00bea765b6 |
| crates/mu-model/src/layouts.rs | efc762214d0a51a04b91bcf27e393b5663d902d5 | sha256:86881e3cffa5c5e3ec71d779269622ccc3293ac6d7f96735ba64cfc540b67fd2 |
| crates/mu-model/src/plan.rs | fa1f9401ceef6d1d4606c09f4dff2fd4cc64aa0f | sha256:56c7b92706aa859558ca5143d4ba0034b90836119b8f918c3b4d84c1ae70122c |
| crates/mu-model/src/server.rs | bb38814b294f1568f9daea98b2e62e895b4af182 | sha256:4a3b45cf4e70b0ad1617068ab23323fa65287a2d4a9d7b51ff1614416f027c82 |
| crates/mu-model/src/state.rs | 71519800d5d37c7abca7c08fa5af44bc1d385c60 | sha256:d30a3788779af53fc774199a62b7bb2884e1f9998c2a903bbedd7335c469816f |
| crates/mu-model/src/state/lines.rs | bc38e819494a88964809715e0516de91d149edd7 | sha256:a014a8e134ce60da8a659771ec64da917733ad57c7844f463ad220b697d139ca |
| crates/mu-model/src/state/notices.rs | 31d698d1d92cc2631e71b3a6c14165cdd0ce6527 | sha256:268325366894a54dee760525ee6560a33968f235a42905a860110b98011fc6ad |
| crates/mu-model/tests/changes.rs | 27f5128e040a53a4c8dbca1607242f1afaef33d2 | sha256:51ab0b1790348dff262efdf768cb6d51832e830c430a86e0b7c0e6a49960ebcf |
| crates/mu-model/tests/layout_edit.rs | 371be5d95a17cd6a223f643e860a579cdd4729e9 | sha256:5b7e639fea0f7f983b8f7072b36cef364e0e96a82eba6d4aea61d2c3769bf11e |
| crates/mu-model/tests/lines.rs | adf2c67f2dce305f2603a13a4196bad88e32ecd7 | sha256:407effd32679c9cdb25c2860850bee65b4ba67c307b438545e2a9752ff0ff491 |
| crates/mu-model/tests/pictures.rs | b79f4072d6ad9cea857d6e8cb301b384bc4638f6 | sha256:e3e869c6a95b7dbf1f9b90c4cf4ff01bbd68ac249f6d69e60b40e6cffe769e2d |
| crates/mu-model/tests/search.rs | 6335cdf7afc8ab82553bdefa12cbc0cb060716e5 | sha256:eac0ff1a479ca44411d1ee4e87aa6d4611345875b0c11e6b83effd6621777beb |
| crates/mu-model/tests/seen.rs | f81a1b324aeb30d4fd6166b7e282132fce46ed38 | sha256:949b6912cfc494a8c61e6ebc073d5a75b324f3868b2d124cf73218cc12209eda |
| crates/mu-model/tests/snapshot.rs | 09241d73a16a675347cfb5093d4773b0de9b6638 | sha256:8ce4fdeb542d59b42d604e30da9cf3dc05b831cb2c6cdb24764cae932979abc0 |
| crates/mu-model/tests/support/mod.rs | 74357f9de2e2b7a218d141e0f943ff91c670b6da | sha256:a8fa3fac84ecdc6459fead85c37361d89ff02a03ad3b7aeb47547aea2fc3f081 |
| crates/mu-proto/proto/mu/v1/portal.proto | c89f47f1b29d24778a198f62807a8573ed40a75d | sha256:e3421e934f2a8928c7be346f794407b6f53b905d50d3b4789959df974bce3575 |
| crates/mu-server/src/migrate.rs | 5821868d377285dc6b9a29c0a998d9cf20e3a319 | sha256:f5828099cb76ee0a86310e8eb16abc8c0ab9043cb5615b6169bcbcbc2ec3df0d |
| crates/mu-server/src/migrate/output_worlds.rs | 0507ab8de07ff58de2e2b13d6ac12b917b9a309f | sha256:26e4d6450c957154ac5fc6231181a7afb2bcb26344d8488de6847bd513b8a54e |
| crates/mu-server/src/service.rs | be93038993cc2aa090b163e3024f05fb35907b0b | sha256:1a67776b56bb5d65c8be971ee3ef7642711ec2e6aa35bb74a7d850b3181cdaea |
| crates/mu-server/tests/config_migration.rs | 1b0ed8252ac457f138a0b9a00eff33455501d4e6 | sha256:6246138fbcb1531aed6bc8f4f2328bf13d2cf7d8418e5b9afa2b88b52547263b |
| crates/mu-tui/src/model/panes.rs | 38e01dc062f0bc4ab12459f69174d8056f5ff50d | sha256:64f74b6758a4f9cdce570e3c1d9f49b40a263d20467e0aec52d86b987ca4ad0d |
| crates/mu-tui/src/window.rs | 265df19092061387b60ffa79d78e62196b53b327 | sha256:ec451fd937ab9c197d28b6e2eb12d6a9b34c02443d413a0bc671245e85f4d983 |
| crates/mu-tui/tests/app.rs | 08a3bbc1f5eaa42e61ba68d062926c7a5b5f7cef | sha256:20336e8f2a93d1b31860c11bec2193021f235d26e030c3b547be616a7a4fc997 |
| crates/mu-tui/tests/arrange.rs | 41917937dc821784ee7a3e71b4a81d79ac5e3305 | sha256:cabdf67e6b89ca4e730fc4cdfde7d8bced613e95121343bd00885a35db822aeb |
| crates/mu-tui/tests/pane.rs | 5e8630a5a118a9e33f690e3ed62fad9dee3b400d | sha256:86ba1e74223b111d0115fb5560508e16e444fccaf0af457813332ed602f9c11a |
| crates/mu-tui/tests/support/mod.rs | 5edd3169c63ba0378a61d49f07c98d62e7cc36b2 | sha256:3862bce6a9649eba88d497f286149017878d7d924ac5f26a05ca68ec2aaebf06 |
| crates/mu-tui/tests/update.rs | 779832823efb4b73a9a2d866c337c5194bd516e5 | sha256:663fde137e2680e647f46178859b417b37594275bd0e56978b1ac3ff36d41cd2 |
| docs/src/content/docs/decisions/layout-model.md | 4784c017b22660363f9ae50fdbff47fd5c01da9f | sha256:c6bc276148254aa7acc89e3a7bdbaeb5efb7acc02001df4f3fe58194310d0327 |
| docs/src/content/docs/glossary.md | 127adc19fcacde555efd36726a7afe658d3b2b9a | sha256:50953b453540d082e1a46e7d86b30470affa350020d907d1be57a9387e5ecf17 |
| docs/src/content/docs/guides/commands.md | d3a8c046e5c56ce8512611d7b85f8bee8c56652d | sha256:da08e494a732f75b61d262075d74592d8be0229503be6047bac8ef3142827d97 |
| docs/src/content/docs/guides/doctor.md | 35d7b5e805a8305a1a420b9dec278eb888e52c43 | sha256:419d66b85731d7631e77de079433372df344b060ea3aadab8a65806046e546e7 |
| docs/src/content/docs/guides/layouts.md | 88d8a040d9504b727c1d31e49e38ef6040206104 | sha256:bf8700232c849e7c629091391be7319553f5ef4722ed58fa6f90864bf572a8f7 |
| openspec/changes/output-worlds/.openspec.yaml | a23d9514b74146c8b251768157dc193b5239edaf |  |
| openspec/changes/output-worlds/clarify.md | c2e64f5190eb475edd2cf721dd5df33b237b8cee |  |
| openspec/changes/output-worlds/design.md | 0cf7d9f947c17bf4998367b1400cce7f2feb0cc1 |  |
| openspec/changes/output-worlds/explore.md | f1e3942da1eba4035f8276bb95cfdf899d501273 |  |
| openspec/changes/output-worlds/proposal.md | 1caa4b4149720666b942f8118f88bb869139b2b4 |  |
| openspec/changes/output-worlds/specs/client-layout/spec.md | d61d4583e43a3fd9336f6d73dc8a5fb68aa24534 |  |
| openspec/changes/output-worlds/specs/client-model/spec.md | 21aec53de8c0f631fdc9549cc38b783e84cd5120 |  |
| openspec/changes/output-worlds/specs/client-notices/spec.md | 3b523fc54e574d4135745ee329230462105cdd73 |  |
| openspec/changes/output-worlds/specs/config-store/spec.md | dd63d0b305b7c95df0c81bf39ad83f75d050a8b7 |  |
| openspec/changes/output-worlds/specs/data-migration/spec.md | 7adf3b3986b02df430cf1a3c029592187b982dfe |  |
| openspec/changes/output-worlds/specs/layout-editing/spec.md | b3e73d99a36e3274e0a17447205173658461abbc |  |
| openspec/changes/output-worlds/specs/terminal-client/spec.md | d136cb2129c6383e1bf14ba12d0a684d1abfc49a |  |
| openspec/changes/output-worlds/tasks.md | sha256:0cb973027e9342c6ece9a80b3df4fb691b4a11cc5e5a68de3d77255373765a44 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-20)

Verdict approve at head 11e39531105e133798c8c914f73739024d870516.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
