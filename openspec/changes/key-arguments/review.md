---
verdict: approve
phase: implementation
reviewed_at: 2026-12-29T02:22:46+00:00
head: acdb7204d2d30edcf3b64b8b84ef50d6a5c9e914
round: 5
next_id: 24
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
| 1 | plan | pass | c4e97f58744651b402186cae6ad0bad654d77cf8 | 183693d59b04922c4fa8fc527f1b546109af3852ada571e19b634b58f0acbe44 | 160282c5be2a | changes-requested | 17 | 0 | 0 | 0 |  |
| 2 | plan | check | 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 62945ad5c7dfee402e28ff42f8c8e53aceb1159edf046c8c110f45a45fcbbc1b | e4909c94e498 | approve | 0 | 0 | 0 | 0 |  |
| 3 | plan | check | 0691db192227e4b7e153c28f617026f0530e3ddd | 09f8f8192e5f2b6a802dc8d7cd6382449ff58c74d9222e5fcfb8c4dccf7f37cf | 7750dec75f9d | approve | 0 | 0 | 0 | 0 |  |
| 4 | implementation | pass | 109037448ae8a8256bc3c4c897e8b54e7516f619 | 713c8707697967efe57f154946d70eb3bbd12efa3b58ee645cc7ec96e2045afa | 26101ec64983 | changes-requested | 6 | 0 | 0 | 17 |  |
| 5 | implementation | retry | acdb7204d2d30edcf3b64b8b84ef50d6a5c9e914 | 5d538006a8c1e2b1118cd7da19a08b276b0e1dc36e98caabfa53b091250d1954 | 26101ec64983 | approve | 0 | 0 | 0 | 6 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Each front end runs an entry the same way | MET | crates/mu-tui/src/update.rs:637 — "let mut effects = run_entry(model, entry, arg);"; crates/mu-tui/src/update.rs:1696 — "(run_entry(model, entry, call.arg), scrolled)"; crates/mu-tui/src/update.rs:1210 — "let arg = match mu_model::arity(entry.entry().arg, arg, name) {"; crates/mu-cli/tests/client.rs:1126 — "async fn a_key_and_a_command_give_the_same_focus() {"; crates/mu-cli/tests/client.rs:5052 — "async fn the_palette_and_a_key_give_the_same_focus() {"; crates/mu-tui/tests/app.rs:2271 — "bad_command(&mut app, "/editor-undo", "not a command")," |  | 4 |
| Switch to a world by name or by place | MET | crates/mu-model/src/commands.rs:68 — "[digit @ b'1'..=b'9'] => Some(digit - b'0'),"; crates/mu-model/src/commands.rs:88 — "place_of(&world).map_or(Command::Focus(world), Command::FocusIndex)"; crates/mu-tui/tests/app.rs:2323 — "assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");"; crates/mu-tui/tests/app.rs:2333 — "("[alpha/aria] beta/bryn*", false, "")"; crates/mu-tui/tests/app.rs:2351 — "let held = bad_command(&mut app, "/world-switch 12", "no world is named 12");"; crates/mu-tui/tests/app.rs:2378 — "bad_command(&mut app, "/world-connect 2", "no world is named 2")," |  | 4 |
| Each entry name follows the dictionary | MET | crates/mu-tui/src/dictionary.rs:115 — "fn fault_of(group: Group, name: &str) -> Option<String> {"; crates/mu-tui/src/dictionary.rs:15 — "(Group::Blocks, &["block", "pane", "pane-tab", "output"]),"; crates/mu-tui/tests/keymap.rs:27 — "let faults = dictionary::check(&registry);"; crates/mu-tui/tests/keymap.rs:44 — "&& matches!(verb_first.as_slice(), [line] if line.contains("refresh-player-names"))" |  | 4 |
| An old entry name is an unknown command | MET | crates/mu-model/src/commands.rs:424 — "return Err(format!("unknown command /{}", parse.name));"; crates/mu-tui/src/update.rs:1682 — "if sent != Sent::Refused {"; crates/mu-tui/tests/app.rs:2205 — "bad_command(&mut app, "/tab-next", "unknown command /tab-next"),"; crates/mu-tui/tests/app.rs:2219 — "!rows.iter().any(\|row\| row.contains("world-switch-2")),"; crates/mu-model/tests/commands.rs:181 — "Some(notice(Level::Warning, "unknown command /search"))"; crates/mu-model/tests/commands.rs:169 — "Some(notice(Level::Warning, "unknown command /block"))" |  | 4 |
| The entries of a pane tab are in the group Blocks | MET | crates/mu-tui/src/registry.rs:500 — "shared(Group::Blocks, "pane-tab-next"),"; crates/mu-tui/src/registry.rs:501 — "shared(Group::Blocks, "pane-tab-send"),"; crates/mu-config/src/default-keys.toml:62 — ""leader t n" = "pane-tab-next""; crates/mu-tui/tests/app.rs:10358 — "fn the_help_lists_the_entries_of_a_tab() {"; crates/mu-tui/tests/keymap.rs:778 — "fn the_entries_of_a_tab_are_in_blocks() {"; crates/mu-config/tests/keys.rs:913 — "fn no_default_key_sends_a_text() {" |  | 4 |
| The keys table binds a key to an entry | MET | crates/mu-config/src/layer.rs:595 — "let (name, arg) = split_value(value);"; crates/mu-tui/src/keymap.rs:530 — "None => keymap.silence(chord),"; crates/mu-cli/tests/client.rs:1637 — ".wait_top("the focus", \|top\| top.contains(&focus))"; crates/mu-cli/tests/client.rs:1823 — "assert_eq!(event.text, "hi!");" |  | 4 |
| A bad binding makes its layer bad | MET | crates/mu-config/src/layer.rs:610 — "(ArgUse::Required, None) => {"; crates/mu-server/src/store.rs:574 — "let bindings = check_keys(context, table).map_err(\|error\| notice_of(error, context))?;"; crates/mu-cli/tests/config_store.rs:1534 — "&["clients/global.toml", "alt+f", "world-switch"],"; crates/mu-cli/tests/config_store.rs:1259 — "&["clients/global.toml", "ctrl+shift+z", "shift+ctrl+z"]," |  | 4 |
| A layer with an old entry name is in an old form | MET | crates/mu-server/src/migrate/command_names.rs:13 — "find: \|file\| holds_old_value(file, RENAMED_ENTRIES),"; crates/mu-server/src/migrate.rs:141 — "format!("old form, step {steps}: run mu migrate --apply")"; crates/mu-server/src/store.rs:620 — "&format!("{}; {note}", notice.text),"; crates/mu-cli/tests/config_store.rs:1309 — ""step command-names","; crates/mu-cli/tests/config_store.rs:1406 — ""old form, step command-names, key-arguments: run mu migrate --apply"," |  | 4 |
| A binding gives its entry an argument | MET | crates/mu-config/src/layer.rs:657 — "let arg = rest.trim_matches(' ');"; crates/mu-tui/src/update.rs:637 — "let mut effects = run_entry(model, entry, arg);"; crates/mu-tui/src/update.rs:1186 — "let mut effects = run_entry_in(model, entry, arg, over);"; crates/mu-cli/tests/client.rs:1681 — ""\\"f8\\" = \\"world-switch beta/bryn\\"","; crates/mu-cli/tests/client.rs:1748 — ".any(\|row\| starts_a_warning(row) && row.contains("no world is named nowhere"))"; crates/mu-cli/tests/client.rs:6409 — "("alpha/aria", "page Bob=see you")"; crates/mu-tui/tests/app.rs:9702 — "assert!(after.contains("[beta/bryn]"), "{after}");"; crates/mu-tui/tests/keymap.rs:319 — "assert_eq!(table, registry);" |  | 4 |
| A wrong argument of a binding makes its layer bad | MET | crates/mu-config/src/layer.rs:587 — "if value.chars().any(char::is_control) {"; crates/mu-config/src/layer.rs:592 — "if value.is_empty() \|\| value.starts_with(' ') {"; crates/mu-config/src/layer.rs:605 — "(ArgUse::None, Some(_)) => {"; crates/mu-server/src/store.rs:568 — "format!("{}: {}", context.path(&error.key), error.reason)"; crates/mu-config/tests/keys.rs:237 — ""the value of f8 holds a control character""; crates/mu-config/tests/keys.rs:243 — "assert_eq!(reason("f8", ""), "the value names no entry");"; crates/mu-config/tests/keys.rs:248 — "assert_eq!(reason("f8", " world-next"), "the value names no entry");"; crates/mu-cli/tests/config_store.rs:1543 — "&["clients/global.toml", "f5", "world-next"]," |  | 4 |
| A layer with a value of before key-arguments is in an old form | MET | crates/mu-server/src/migrate/key_arguments.rs:14 — "find: \|file\| holds_old_value(file, KEY_ARGUMENT_VALUES),"; crates/mu-config/src/entries.rs:359 — "pub const KEY_ARGUMENT_VALUES: &[(&str, &str)] = &["; crates/mu-server/src/migrate.rs:78 — "pub const STEPS: &[Step] = &[COMMAND_NAMES, OUTPUT_WORLDS, KEY_ARGUMENTS];"; crates/mu-cli/tests/config_store.rs:1355 — ""step key-arguments","; crates/mu-cli/tests/config_store.rs:1379 — "!stderr(&output).contains("key-arguments"),"; crates/mu-config/tests/keys.rs:901 — "assert_eq!(table, pairs);"; crates/mu-server/tests/config_migration.rs:968 — ""[keys]\\n\\"alt+1\\" = \\"world-switch 1\\"\\n\\"alt+9\\" = \\"world-switch 9\\"\\n"" |  | 4 |
| The step key-arguments rewrites the old values | MET | crates/mu-server/src/migrate.rs:78 — "pub const STEPS: &[Step] = &[COMMAND_NAMES, OUTPUT_WORLDS, KEY_ARGUMENTS];"; crates/mu-server/src/migrate/key_arguments.rs:15 — "apply: \|file\| replace_values(file, KEY_ARGUMENT_VALUES),"; crates/mu-server/src/migrate/command_names.rs:93 — "*value.decor_mut() = decor;"; crates/mu-config/src/entries.rs:359 — "pub const KEY_ARGUMENT_VALUES: &[(&str, &str)] = &["; crates/mu-server/src/migrate.rs:667 — "assert_eq!(names, ["command-names", "output-worlds", "key-arguments"]);"; crates/mu-cli/tests/config_store.rs:1430 — "assert_eq!(copy.unwrap(), OLD_VALUES);"; crates/mu-cli/tests/config_store.rs:1439 — "assert_eq!(stderr(&output), "");"; crates/mu-server/tests/config_migration.rs:955 — "(vec!["key-arguments".to_owned()], new, old, Ok(4))"; crates/mu-server/tests/config_migration.rs:986 — "vec!["command-names".to_owned(), "key-arguments".to_owned()],"; crates/mu-server/tests/config_migration.rs:1004 — "(Vec::<&str>::new(), (Vec::new(), text.to_owned()))"; crates/mu-config/tests/keys.rs:901 — "assert_eq!(table, pairs);" |  | 4 |
| A change of the current world counts in the shown list | MET | crates/mu-model/src/commands.rs:88 — "place_of(&world).map_or(Command::Focus(world), Command::FocusIndex)"; crates/mu-model/src/commands.rs:620 — "let Some(world) = place.and_then(\|place\| seen.worlds.get(place)).copied() else {"; crates/mu-model/src/commands.rs:625 — "None => self.hint(Level::Warning, &self.not_shown(world)),"; crates/mu-model/tests/seen.rs:310 — "assert_eq!(rig.send_seen(&seen, "/world-switch 2"), Sent::Taken);"; crates/mu-model/tests/seen.rs:322 — "(Some(ARIA), Some(warning("no world is named beta/bryn")))"; crates/mu-tui/tests/keymap.rs:251 — ".map(\|n\| Action::Shared(Command::FocusIndex(n)))" |  | 4 |
| A command says which tab the client showed | MET | crates/mu-model/src/key.rs:181 — "Some(ShownTab {"; crates/mu-tui/src/model.rs:438 — "self.core.run(self.seen.seen(), command);"; crates/mu-tui/src/update.rs:1680 — "let sent = model.core().send(model.seen.seen(), text, mode);"; crates/mu-model/tests/seen.rs:820 — "assert_eq!(rig.seen().tabs, [shown]);" |  | 4 |
| A step of a tab needs the shown tab | MET | crates/mu-model/src/commands.rs:326 — "Command::TabNext \| Command::TabFront(_) => Self::Tab,"; crates/mu-model/src/commands.rs:515 — "Needs::Tab \| Needs::TabOrWarning => self.has_its_tabs(seen, command),"; crates/mu-model/src/tab_commands.rs:76 — "self.front_tab(block) == shown.map(\|shown\| shown.tab)"; crates/mu-model/tests/seen.rs:1033 — "assert_eq!(rig.changed(), [], "{command:?}");"; crates/mu-model/tests/seen.rs:1047 — "["all", "[chan-public]", "chan-weather"]"; crates/mu-tui/tests/update.rs:5879 — "(Some("alpha/aria"), "[pages] \| all [bryn:Bob]", "")," |  | 4 |
| The entry pane-tab-send writes a page for the tab | MET | crates/mu-model/src/commands.rs:163 — ""pane-tab-send","; crates/mu-model/src/tab_commands.rs:151 — ".write(persons, text)"; crates/mu-model/src/tab_commands.rs:161 — ".and_then(\|(world, line)\| self.send_text(Some(world), &line, SendMode::Whole));"; crates/mu-cli/tests/client.rs:6390 — "("alpha/aria", "page Bob=see you")"; crates/mu-cli/tests/client.rs:6424 — "assert_eq!(event.text, "page \\"Jo Ann\\" Bob=:waves");"; crates/mu-cli/tests/client.rs:6455 — "("beta/bryn", "page Bob=hi")" |  | 4 |
| The entry pane-tab-send refuses with a reason | MET | crates/mu-model/src/commands.rs:381 — "&& let Err(reason) = self.reply_check(text)"; crates/mu-model/src/tab_commands.rs:114 — "return Err(reply_without_text());"; crates/mu-model/src/texts.rs:53 — ""/pane-tab-send needs a text, so it sent nothing".to_owned()"; crates/mu-cli/tests/client.rs:6471 — "editor_rows(rows, 1)[0].starts_with(text)"; crates/mu-model/tests/seen.rs:1311 — "assert_eq!(sent, Sent::Refused, "{word}");"; crates/mu-model/tests/seen.rs:1204 — ""no world is named beta/bryn, so /pane-tab-send sent nothing"" |  | 4 |
| The entry pane-tab-send needs the shown tab | MET | crates/mu-model/src/commands.rs:327 — "Command::TabSend(_) => Self::TabOrWarning,"; crates/mu-model/src/commands.rs:526 — "Needs::TabOrWarning => self.hint(Level::Warning, TAB_CHANGED),"; crates/mu-model/tests/seen.rs:1087 — "assert_eq!(rig.send_seen(&seen, "/pane-tab-send hi"), Sent::Refused);"; crates/mu-model/tests/seen.rs:1165 — "assert_eq!(sends(&rig), [(BRYN.to_owned(), "page Bob=hi".to_owned())]);"; crates/mu-model/tests/seen.rs:1184 — ""the tab on the screen changed first, so this command sent nothing"" |  | 4 |
| A command takes the name of a world | MET | crates/mu-model/src/commands.rs:68 — "[digit @ b'1'..=b'9'] => Some(digit - b'0'),"; crates/mu-model/src/commands.rs:440 — "if !place && matches!(kind, Some(ArgKind::World \| ArgKind::WorldOrPlace)) {"; crates/mu-model/src/commands.rs:458 — "Some(world) if self.session.find_named(&world).is_some() => Ok(world),"; crates/mu-model/tests/commands.rs:100 — "(Sent::Taken, Some(id(BRYN)), None)"; crates/mu-model/tests/commands.rs:112 — "Some(notice(Level::Warning, "no world is named 2")),"; crates/mu-model/tests/world_ids.rs:355 — "assert_eq!(rig.send("/world-connect alpha/cara"), Sent::Taken);"; crates/mu-model/tests/world_ids.rs:374 — "Some(notice(Level::Warning, "no world is named alpha/aria"))"; crates/mu-model/tests/world_ids.rs:384 — "let warning = format!("no world is named {}", id(BRYN));" |  | 4 |
| The statusline shows the next keys of a waiting sequence | MET | crates/mu-tui/src/statusline.rs:83 — "if !model.waiting().is_empty() {"; crates/mu-tui/src/statusline.rs:85 — "let cut = profile.cut(&text, width, false).0.len();"; crates/mu-tui/src/statusline.rs:137 — "Some(arg) => format!("{step} {} {arg}", bound.entry.entry().name),"; crates/mu-tui/src/statusline.rs:144 — "_ => format!("{step} more"),"; crates/mu-tui/src/keymap.rs:364 — "None if ends => hint.push((step, Hint::Entry(bound.clone()))),"; crates/mu-tui/tests/app.rs:8658 — ""leader: w Worlds  e Editor  p Blocks  t Blocks  l more  s more  h help-toggle  c""; crates/mu-tui/tests/app.rs:8675 — ""leader l: n layout-next  l layout-list  p plan-show  a arrange-start""; crates/mu-tui/tests/app.rs:8691 — "mu_tui::statusline::row(&app, 200).ends_with("  x more"),"; crates/mu-tui/tests/app.rs:8713 — "row.starts_with("leader x: 2 world-switch 2  b world-switch beta/bryn"),"; crates/mu-tui/tests/app.rs:8725 — "assert!(waiting != before && statusline(&app) == before, "{waiting}");" |  | 4 |
| Completion offers names and then values | MET | crates/mu-model/src/matches.rs:66 — ".map_or_else(Vec::new, \|arg\| self.candidates(arg.kind)),"; crates/mu-model/src/matches.rs:72 — "rank_words(word.text, &refs)"; crates/mu-model/src/commands.rs:479 — "ArgKind::World \| ArgKind::WorldOrPlace => {"; crates/mu-tui/tests/app.rs:7038 — "assert_eq!(editor_row(&mut app), "/world-switch beta/bryn");"; crates/mu-tui/tests/app.rs:6830 — "assert_eq!(app.input(), "/world-switch alpha/aria");"; crates/mu-tui/tests/app.rs:6806 — "assert_eq!(app.input(), "/block-hide scratch");"; crates/mu-tui/tests/app.rs:7768 — "assert_eq!(app.input(), "/layout-use ");"; crates/mu-tui/tests/update.rs:3914 — "assert_eq!(ranked, ["layout-use", "layout-use-world"]);"; crates/mu-tui/tests/app.rs:7273 — "(Some("search-open"), true),"; crates/mu-tui/tests/app.rs:7321 — "assert_eq!((menu_rows(&app), shown), (Some(Vec::new()), true));"; crates/mu-tui/tests/app.rs:7331 — "assert_eq!((menu_rows(&app), shown), (Some(Vec::new()), true));" |  | 4 |
| A whole name shows its argument and description | MET | crates/mu-tui/src/completion.rs:409 — "format!("{}  {}", crate::entry_view::arg_text(id), entry.description),"; crates/mu-tui/src/completion.rs:402 — "if word.kind == WordKind::Arg && !word.text.is_empty() {"; crates/mu-tui/src/editor.rs:101 — "let (cut, _) = self.caps.profile.cut(text, room, false);"; crates/mu-model/src/commands.rs:83 — ""switch to a world by its name or its place","; crates/mu-model/src/key.rs:263 — "Self::World \| Self::WorldOrPlace => "world","; crates/mu-tui/tests/app.rs:7145 — ""/world-switch <world>  switch to a world by its name or its place","; crates/mu-tui/tests/app.rs:7158 — ""/world-connect [world]  connect a world, the current world by default""; crates/mu-tui/tests/app.rs:7168 — ""/client-quit  leave the client; a second quit drops the lines not sent yet""; crates/mu-tui/tests/app.rs:7176 — "assert_eq!(editor_row(&mut app), "/world-switch b");"; crates/mu-tui/tests/app.rs:7187 — "assert_eq!(row, "/world-connect [world]  connect a world,");"; crates/mu-tui/tests/app.rs:7195 — "assert_eq!(app.input(), "/client-quit");" |  | 4 |
| The keys of an entry come from the keymaps in use | MET | crates/mu-tui/src/entry_view.rs:155 — "let chords = keymap.keys_of(id).into_iter().map(\|(chord, arg)\| {"; crates/mu-tui/src/entry_view.rs:757 — "Some(arg) => format!("{key} ({arg})"),"; crates/mu-tui/tests/app.rs:6328 — "assert!(row.contains("f8 (beta/bryn)"), "{row}");"; crates/mu-tui/tests/app.rs:6352 — "row.contains("ctrl+g w 1 (1), ctrl+g w 2 (2)") && !help_has(&app, "world-switch-1"),"; crates/mu-tui/tests/app.rs:5828 — "assert!(row.contains("ctrl+s"), "{row}");"; crates/mu-cli/tests/client.rs:4862 — "["alt+right", "alt+down", "alt+n"]" |  | 4 |
| A name that is nearer to the filter ranks first | MET | crates/mu-tui/src/entry_view.rs:605 — "let mut ranked = rank_words(filter, &names);"; crates/mu-model/src/rank.rs:23 — "let part = if text == query.text() {"; crates/mu-tui/tests/app.rs:6737 — "assert!(search < history, "{search} {history}");"; crates/mu-tui/tests/update.rs:3914 — "assert_eq!(ranked, ["layout-use", "layout-use-world"]);" |  | 4 |
| The keys column of the help has a largest width | MET | crates/mu-tui/src/entry_view.rs:182 — "let key = widest.min(KEYS_WIDTH);"; crates/mu-tui/src/entry_view.rs:489 — "let keys = cut(&self.columns.keys[id.index()], self.columns.key);"; crates/mu-tui/src/entry_view.rs:427 — "Span::styled(self.keys_text(id).to_owned(), styles.key),"; crates/mu-tui/tests/app.rs:6362 — "assert!(row.contains("connect a world"), "{row}");"; crates/mu-tui/tests/app.rs:6371 — "row.contains("ctrl+g w 1 (1), ctrl+g w 2 (2),…") && !row.contains("ctrl+g w 9 (9)"),"; crates/mu-tui/tests/app.rs:6383 — "assert!(detail.contains("ctrl+g w 9 (9)"), "{detail}");" |  | 4 |
| The default sequences of the panes | MET | crates/mu-config/src/default-keys.toml:50 — ""leader w 1" = "world-switch 1""; crates/mu-config/src/default-keys.toml:58 — ""leader w 9" = "world-switch 9""; crates/mu-config/src/default-keys.toml:62 — ""leader t n" = "pane-tab-next""; crates/mu-tui/src/keymap.rs:464 — "keymap.bind_sequence(sequence.clone(), Bound::with(EntryId::of(entry), arg));"; crates/mu-tui/src/update.rs:499 — "Stepped::Runs(bound) => return run_key_entry(model, &bound, None),"; crates/mu-tui/src/update.rs:637 — "let mut effects = run_entry(model, entry, arg);"; crates/mu-config/tests/keys.rs:874 — "assert_eq!("; crates/mu-tui/tests/app.rs:2107 — "assert_eq!(top(&mut app), "alpha/aria beta/bryn [gamma/gil]");"; crates/mu-tui/tests/app.rs:8450 — "assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");"; crates/mu-tui/tests/app.rs:8458 — "assert!(top.starts_with("[alpha/aria] "), "{top}");"; crates/mu-tui/tests/app.rs:464 — "assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");"; crates/mu-tui/tests/app.rs:8615 — "assert!(help_has(&app, "leader"));"; crates/mu-tui/tests/app.rs:8632 — "assert!(top.contains("IC lines"), "{top}");"; crates/mu-tui/tests/app.rs:8639 — "let warning = support::warning("no send runs for alpha/aria");"; crates/mu-tui/tests/app.rs:10158 — "assert_eq!(reversed_titles(&mut app), ["[chat]"]);"; crates/mu-tui/tests/update.rs:5924 — ""[comms] \| all [chan-public] chan-weather""; crates/mu-tui/tests/arrange.rs:1062 — "assert!(app.arranges());"; crates/mu-tui/tests/arrange.rs:1769 — "const NO_PICK: &str = " ARRANGE default  mark pick · + add · w save as · ctrl+s save · esc cancel";" |  | 4 |
| The entry pane-tab-next shows the next tab | MET | crates/mu-model/src/commands.rs:158 — ""pane-tab-next","; crates/mu-model/src/tab_commands.rs:32 — ".filter(\|step\| step.kind == BlockKind::Output && !behind(&step.name))"; crates/mu-model/src/tab_commands.rs:83 — "let Some((block, _)) = self.grouped_blocks().into_iter().next() else {"; crates/mu-model/src/state/tabs.rs:69 — "self.front = (self.front + 1) % self.tabs.len();"; crates/mu-model/src/texts.rs:48 — ""the screen shows no tabs, so /pane-tab-next changed nothing".to_owned()"; crates/mu-tui/tests/update.rs:5802 — ""[comms] \| [all] chan-public chan-weather","; crates/mu-tui/tests/update.rs:5838 — "assert_eq!(title_row(&mut model, "pages"), "[pages] \| [all] Bob");"; crates/mu-tui/tests/update.rs:5888 — "assert!(pane_shows(&mut model, "main", "no tabs"));"; crates/mu-model/tests/seen.rs:1065 — "assert!(alert.text.contains("no tabs"), "{}", alert.text);" |  | 4 |
| The leader, W and a digit switch to a world | MET | crates/mu-config/src/default-keys.toml:50 — ""leader w 1" = "world-switch 1""; crates/mu-config/src/default-keys.toml:58 — ""leader w 9" = "world-switch 9""; crates/mu-tui/src/update.rs:499 — "Stepped::Runs(bound) => return run_key_entry(model, &bound, None),"; crates/mu-model/src/commands.rs:88 — "place_of(&world).map_or(Command::Focus(world), Command::FocusIndex)"; crates/mu-model/src/commands.rs:620 — "let Some(world) = place.and_then(\|place\| seen.worlds.get(place)).copied() else {"; crates/mu-tui/tests/app.rs:2063 — "assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");"; crates/mu-tui/tests/app.rs:2070 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn*");"; crates/mu-tui/tests/app.rs:2081 — "("alpha/aria [beta/bryn]", "[alpha/aria] beta/bryn")"; crates/mu-tui/tests/app.rs:2088 — "assert_eq!(press(&mut app, alt(KeyCode::Char('2'))), []);"; crates/mu-tui/tests/app.rs:2100 — "assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");"; crates/mu-config/tests/keys.rs:871 — "*key == format!("leader w {place}") \|\| *key == format!("alt+{place}")"; crates/mu-tui/tests/keymap.rs:253 — "assert_eq!(places, expected);" |  | 4 |
| The top row shows the first list | MET | crates/mu-tui/src/view.rs:1282 — "vec![Span::styled("listing worlds", tab)]"; crates/mu-model/src/state/session.rs:571 — "!self.first_list && self.worlds.get(index).is_some_and(\|world\| !world.gone)"; crates/mu-model/src/state.rs:581 — "if !self.session.takes_focus(index) {"; crates/mu-model/src/server.rs:464 — "} else if let Some(first) = self.session.end_first_list() {"; crates/mu-model/src/texts.rs:110 — "let id = world.ok_or_else(\|\| no_world(nowhere))?;"; crates/mu-cli/src/client.rs:157 — "let list = reach.list(&steps);"; crates/mu-tui/tests/app.rs:3294 — "assert_eq!(top(&mut app), "listing worlds");"; crates/mu-tui/tests/app.rs:3309 — "assert_eq!(app.input(), "hi");"; crates/mu-tui/tests/app.rs:3320 — "[("alpha/aria", "hi")]"; crates/mu-tui/tests/app.rs:3351 — "press_all(&mut app, &[ctrl_g(), letter('w'), letter('1')]);"; crates/mu-tui/tests/app.rs:3353 — "assert_eq!(press(&mut app, key(KeyCode::Enter)), []);"; crates/mu-tui/tests/app.rs:3366 — "assert_eq!(top(&mut app), "[alpha/aria]");"; crates/mu-tui/tests/app.rs:3380 — "has_notice(&mut app, "the terminal gave no character widths"),"; crates/mu-tui/tests/app.rs:3390 — "assert_eq!(top(&mut app), "no worlds");" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A key and a command give the same focus | crates/mu-cli/tests/client.rs: a_key_and_a_command_give_the_same_focus | covered | pass | 4 |
| An editing entry is not a command | crates/mu-tui/tests/app.rs: an_editing_entry_is_not_a_command | covered | pass | 4 |
| The palette and a key give the same focus | crates/mu-cli/tests/client.rs: the_palette_and_a_key_give_the_same_focus | covered | pass | 4 |
| Focus by name | crates/mu-tui/tests/app.rs: focus_by_name | covered | pass | 4 |
| A world with a trailing space | crates/mu-tui/tests/app.rs: a_world_with_a_trailing_space | covered | pass | 4 |
| A place | crates/mu-tui/tests/app.rs: a_place | covered | pass | 4 |
| No world at the place | crates/mu-tui/tests/app.rs: no_world_at_the_place | covered | pass | 4 |
| A number that is no place | crates/mu-tui/tests/app.rs: a_number_that_is_no_place | covered | pass | 4 |
| The digit zero | crates/mu-tui/tests/app.rs: the_digit_zero | covered | pass | 4 |
| The last place | crates/mu-tui/tests/app.rs: the_last_place | covered | pass | 4 |
| A digit for another command | crates/mu-tui/tests/app.rs: a_digit_for_another_command | covered | pass | 4 |
| Every entry of the registry | crates/mu-tui/tests/keymap.rs: entry_names_follow_the_dictionary | covered | pass | 4 |
| A noun that belongs to another group | crates/mu-tui/tests/keymap.rs: entry_names_follow_the_dictionary | covered | pass | 4 |
| A verb first | crates/mu-tui/tests/keymap.rs: entry_names_follow_the_dictionary | covered | pass | 4 |
| A typed old name | crates/mu-tui/tests/app.rs: a_typed_old_name | covered | pass | 4 |
| An old name with a word after it | crates/mu-model/tests/commands.rs: an_old_name_with_a_word_after_it_is_unknown | covered | pass | 4 |
| Two words of an entry name | crates/mu-model/tests/commands.rs: two_words_are_no_entry_name | covered | pass | 4 |
| An old name in the palette | crates/mu-tui/tests/app.rs: an_old_name_in_the_palette | covered | pass | 4 |
| A typed entry of a place | crates/mu-tui/tests/app.rs: a_typed_entry_of_a_place | covered | pass | 4 |
| The typed old name of the tab step | crates/mu-tui/tests/app.rs: the_typed_old_name_of_the_tab_step | covered | pass | 4 |
| An entry of a place in the palette | crates/mu-tui/tests/app.rs: an_entry_of_a_place_in_the_palette | covered | pass | 4 |
| The help lists the entries of a tab | crates/mu-tui/tests/app.rs: the_help_lists_the_entries_of_a_tab | covered | pass | 4 |
| The dictionary holds the noun | crates/mu-tui/tests/keymap.rs: the_entries_of_a_tab_are_in_blocks | covered | pass | 4 |
| No default key sends a text | crates/mu-config/tests/keys.rs: no_default_key_sends_a_text | covered | pass | 4 |
| A new binding | crates/mu-cli/tests/client.rs: a_new_binding | covered | pass | 4 |
| The default keys stay | crates/mu-cli/tests/client.rs: the_default_keys_stay | covered | pass | 4 |
| A removed binding | crates/mu-cli/tests/client.rs: a_removed_binding | covered | pass | 4 |
| A binding replaces a default | crates/mu-cli/tests/client.rs: a_binding_replaces_a_default | covered | pass | 4 |
| A layer brings back the old focus keys | crates/mu-cli/tests/client.rs: a_layer_brings_back_the_old_focus_keys | covered | pass | 4 |
| None on a key with a modifier | crates/mu-cli/tests/client.rs: none_on_a_key_with_a_modifier | covered | pass | 4 |
| Two names of one key | crates/mu-cli/tests/config_store.rs: two_names_of_one_key | covered | pass | 4 |
| An uppercase key | crates/mu-cli/tests/config_store.rs: an_uppercase_key | covered | pass | 4 |
| A control character | crates/mu-cli/tests/config_store.rs: a_control_character | covered | pass | 4 |
| Shift with a digit | crates/mu-cli/tests/config_store.rs: shift_with_a_digit | covered | pass | 4 |
| An unknown entry | crates/mu-cli/tests/config_store.rs: an_unknown_entry | covered | pass | 4 |
| An unknown key name | crates/mu-cli/tests/config_store.rs: an_unknown_key_name | covered | pass | 4 |
| An entry that needs an argument | crates/mu-cli/tests/config_store.rs: an_entry_that_needs_an_argument | covered | pass | 4 |
| A binding of Shift+Tab | crates/mu-cli/tests/client.rs: a_binding_of_shift_tab | covered | pass | 4 |
| A binding of Ctrl+Shift+Z | crates/mu-cli/tests/client.rs: a_binding_of_ctrl_shift_z | covered | pass | 4 |
| An old name in the keys table | crates/mu-cli/tests/config_store.rs: an_old_name_in_the_keys_table | covered | pass | 4 |
| An old name in the modal table | crates/mu-cli/tests/config_store.rs: an_old_name_in_the_modal_table | covered | pass | 4 |
| An unknown name that was never an entry | crates/mu-cli/tests/config_store.rs: an_unknown_name_that_was_never_an_entry | covered | pass | 4 |
| A key switches to a named world | crates/mu-cli/tests/client.rs: a_key_switches_to_a_named_world | covered | pass | 4 |
| A key sequence with an argument | crates/mu-cli/tests/client.rs: a_key_sequence_with_an_argument | covered | pass | 4 |
| Spaces around the argument | crates/mu-cli/tests/client.rs: spaces_around_the_argument | covered | pass | 4 |
| A key sends a text | crates/mu-cli/tests/client.rs: a_key_sends_a_text | covered | pass | 4 |
| A wheel step with an argument | crates/mu-tui/tests/app.rs: a_wheel_step_with_an_argument | covered | pass | 4 |
| None with a space after it | crates/mu-cli/tests/client.rs: none_with_a_space_after_it | covered | pass | 4 |
| An argument for an entry that can run with none | crates/mu-cli/tests/config_store.rs: an_argument_for_an_entry_that_can_run_with_none | covered | pass | 4 |
| A wrong argument shows at the run | crates/mu-cli/tests/client.rs: a_wrong_argument_shows_at_the_run | covered | pass | 4 |
| An argument for an entry that takes none | crates/mu-cli/tests/config_store.rs: an_argument_for_an_entry_that_takes_none | covered | pass | 4 |
| An argument for none | crates/mu-cli/tests/config_store.rs: an_argument_for_none | covered | pass | 4 |
| Only spaces after an entry that needs an argument | crates/mu-cli/tests/config_store.rs: only_spaces_after_an_entry_that_needs_an_argument | covered | pass | 4 |
| A line feed in the argument | crates/mu-cli/tests/config_store.rs: a_line_feed_in_the_argument | covered | pass | 4 |
| A tab between the entry and the argument | crates/mu-config/tests/keys.rs: a_tab_between_the_entry_and_the_argument | covered | pass | 4 |
| An empty value | crates/mu-config/tests/keys.rs: an_empty_value | covered | pass | 4 |
| A value that starts with a space | crates/mu-config/tests/keys.rs: a_value_that_starts_with_a_space | covered | pass | 4 |
| An old place in the keys table | crates/mu-cli/tests/config_store.rs: an_old_place_in_the_keys_table | covered | pass | 4 |
| The old name of the tab step | crates/mu-cli/tests/config_store.rs: the_old_name_of_the_tab_step | covered | pass | 4 |
| The first and the last place | crates/mu-server/tests/config_migration.rs: the_first_and_the_last_place | covered | pass | 4 |
| A place above nine | crates/mu-cli/tests/config_store.rs: a_place_above_nine | covered | pass | 4 |
| Old values of two steps | crates/mu-cli/tests/config_store.rs: old_values_of_two_steps | covered | pass | 4 |
| The first value past the limit | crates/mu-cli/tests/config_store.rs: the_first_value_past_the_limit | covered | pass | 4 |
| The place zero | crates/mu-cli/tests/config_store.rs: the_place_zero | covered | pass | 4 |
| The migration rewrites the values | crates/mu-cli/tests/config_store.rs: the_step_key_arguments_rewrites_the_values | covered | pass | 4 |
| A name of before both steps | crates/mu-server/tests/config_migration.rs: a_name_of_before_both_steps | covered | pass | 4 |
| A layer with new values only | crates/mu-server/tests/config_migration.rs: a_layer_with_new_values_only | covered | pass | 4 |
| A value outside the keys tables stays | crates/mu-server/tests/config_migration.rs: a_value_outside_the_keys_tables_stays | covered | pass | 4 |
| The layer loads after the migration | crates/mu-cli/tests/config_store.rs: the_layer_loads_after_the_step_key_arguments | covered | pass | 4 |
| A new world before the place | crates/mu-model/tests/seen.rs: a_place_counts_in_the_shown_list | covered | pass | 4 |
| A typed place | crates/mu-model/tests/seen.rs: a_typed_place_counts_in_the_shown_list | covered | pass | 4 |
| The world at the place left the list | crates/mu-model/tests/seen.rs: a_place_of_a_gone_world_is_refused | covered | pass | 4 |
| A place past the end of the list | crates/mu-model/tests/seen.rs: a_place_past_the_shown_list_changes_nothing | covered | pass | 4 |
| The focus moved before a step | crates/mu-model/tests/seen.rs: a_step_starts_at_the_shown_world | covered | pass | 4 |
| The next world left the list | crates/mu-model/tests/seen.rs: a_step_skips_a_gone_world | covered | pass | 4 |
| The shown world in focus left the list | crates/mu-model/tests/seen.rs: a_step_starts_at_a_gone_world | covered | pass | 4 |
| A step back over the start | crates/mu-model/tests/seen.rs: a_step_back_goes_over_the_start | covered | pass | 4 |
| No other shown world is left | crates/mu-model/tests/seen.rs: a_step_with_no_other_world_changes_nothing | covered | pass | 4 |
| The shown tabs in a snapshot | crates/mu-model/tests/seen.rs: the_shown_tabs_in_a_snapshot | covered | pass | 4 |
| The layout changed before a step | crates/mu-model/tests/seen.rs: the_layout_changed_before_a_tab_step | covered | pass | 4 |
| Two steps from one snapshot | crates/mu-model/tests/seen.rs: two_tab_steps_from_one_snapshot | covered | pass | 4 |
| The first list between a command and its Enter | crates/mu-tui/tests/update.rs: the_first_list_between_a_command_and_its_enter | covered | pass | 4 |
| A click on a tab after a change of the current world | crates/mu-model/tests/seen.rs: a_click_on_a_tab_after_a_change_of_the_current_world | covered | pass | 4 |
| The pane of another world | crates/mu-model/tests/seen.rs: the_pane_of_another_world | covered | pass | 4 |
| A reply to one person | crates/mu-cli/tests/client.rs: a_reply_to_one_person | covered | pass | 4 |
| A reply to two persons | crates/mu-cli/tests/client.rs: a_reply_to_two_persons | covered | pass | 4 |
| A reply goes to the world of the tab | crates/mu-cli/tests/client.rs: a_reply_goes_to_the_world_of_the_tab | covered | pass | 4 |
| The tab all | crates/mu-cli/tests/client.rs: a_reply_in_the_tab_all | covered | pass | 4 |
| No pane of persons | crates/mu-cli/tests/client.rs: a_reply_with_no_pane_of_persons | covered | pass | 4 |
| Two panes of persons | crates/mu-cli/tests/client.rs: a_reply_with_two_panes_of_persons | covered | pass | 4 |
| A world with no page form | crates/mu-cli/tests/client.rs: a_reply_on_a_world_with_no_page_form | covered | pass | 4 |
| No text | crates/mu-cli/tests/client.rs: a_reply_with_no_text | covered | pass | 4 |
| The world of the tab left the list | crates/mu-model/tests/seen.rs: the_world_of_the_tab_left_the_list | covered | pass | 4 |
| Another tab in front | crates/mu-model/tests/seen.rs: another_tab_in_front_before_a_reply | covered | pass | 4 |
| A reply after a change of the current world | crates/mu-model/tests/seen.rs: a_reply_after_a_change_of_the_current_world | covered | pass | 4 |
| A reply for the pane of another world | crates/mu-model/tests/seen.rs: a_reply_for_the_pane_of_another_world | covered | pass | 4 |
| The new name after a rename | crates/mu-model/tests/world_ids.rs: the_new_name_after_a_rename | covered | pass | 4 |
| The old name after a rename | crates/mu-model/tests/world_ids.rs: the_old_name_after_a_rename | covered | pass | 4 |
| An id as the argument | crates/mu-model/tests/world_ids.rs: an_id_as_the_argument | covered | pass | 4 |
| A place for world-switch | crates/mu-model/tests/commands.rs: a_place_for_world_switch | covered | pass | 4 |
| The hint after the leader | crates/mu-tui/tests/app.rs: the_hint_after_the_leader | covered | pass | 4 |
| The hint after a group | crates/mu-tui/tests/app.rs: the_hint_after_a_group | covered | pass | 4 |
| A group of more than one kind | crates/mu-tui/tests/app.rs: a_group_of_more_than_one_kind | covered | pass | 4 |
| The segments come back | crates/mu-tui/tests/app.rs: the_segments_come_back | covered | pass | 4 |
| The hint of a key with an argument | crates/mu-tui/tests/app.rs: the_hint_of_a_key_with_an_argument | covered | pass | 4 |
| Names that run as a command | crates/mu-tui/tests/app.rs: undo_is_no_completion | covered | pass | 4 |
| The values of a world argument | crates/mu-tui/tests/app.rs: the_ghost_text_shows_the_rest_of_a_value, shift_tab_shows_the_next_match, tab_takes_the_first_value_of_an_empty_argument | covered | pass | 4 |
| The values of a block argument | crates/mu-tui/tests/app.rs: tab_completes_a_block_name | covered | pass | 4 |
| A whole name ranks first | crates/mu-tui/tests/app.rs: tab_takes_a_whole_name_first | covered | pass | 4 |
| A prefix ranks first | crates/mu-tui/tests/app.rs: a_prefix_ranks_first_in_the_menu | covered | pass | 4 |
| No loose match of a name | crates/mu-tui/tests/app.rs: no_loose_match_of_a_name | covered | pass | 4 |
| A required argument | crates/mu-tui/tests/app.rs: the_hint_of_a_required_argument | covered | pass | 4 |
| An optional argument with no space yet | crates/mu-tui/tests/app.rs: the_hint_of_an_optional_argument | covered | pass | 4 |
| No argument | crates/mu-tui/tests/app.rs: the_hint_of_an_entry_with_no_argument | covered | pass | 4 |
| A typed argument hides the hint | crates/mu-tui/tests/app.rs: a_typed_argument_hides_the_hint | covered | pass | 4 |
| The hint stops at the edge | crates/mu-tui/tests/app.rs: the_hint_stops_at_the_edge | covered | pass | 4 |
| A hint is not part of the text | crates/mu-tui/tests/app.rs: a_hint_is_not_part_of_the_text | covered | pass | 4 |
| The keys of an entry | crates/mu-tui/tests/update.rs: the_keys_of_an_entry; crates/mu-tui/tests/app.rs: the_help_lists_a_default_sequence | covered | pass | 4 |
| The keys of an arrange entry | crates/mu-tui/tests/app.rs: the_help_lists_the_keys_of_arrange_mode | covered | pass | 4 |
| The keys of a layer | crates/mu-cli/tests/client.rs: the_keys_of_a_layer | covered | pass | 4 |
| A removed key does not show | crates/mu-cli/tests/client.rs: a_removed_key_does_not_show | covered | pass | 4 |
| A key with an argument | crates/mu-tui/tests/app.rs: a_key_with_an_argument | covered | pass | 4 |
| The default keys of a place | crates/mu-tui/tests/app.rs: the_default_keys_of_a_place | covered | pass | 4 |
| A name that starts with the filter | crates/mu-tui/tests/app.rs: a_name_that_starts_with_the_filter | covered | pass | 4 |
| An equal name | crates/mu-tui/tests/update.rs: a_whole_name_ranks_first | partial | pass | 4 |
| A description shows beside the nine keys of a place | crates/mu-tui/tests/app.rs: a_description_shows_beside_the_nine_keys_of_a_place | covered | pass | 4 |
| A long keys text is cut | crates/mu-tui/tests/app.rs: a_long_keys_text_is_cut | covered | pass | 4 |
| The detail area holds each key | crates/mu-tui/tests/app.rs: the_detail_area_holds_each_key | covered | pass | 4 |
| The leader opens the help | crates/mu-tui/tests/app.rs: the_leader_opens_the_help | covered | pass | 4 |
| The leader starts arrange mode | crates/mu-tui/tests/arrange.rs: the_leader_starts_arrange_mode | partial | pass | 4 |
| Each default key of an entry still works | crates/mu-tui/tests/app.rs: alt_right_moves_focus | covered | pass | 4 |
| The leader opens a quote | crates/mu-tui/tests/app.rs: the_leader_opens_a_quote | covered | pass | 4 |
| The leader stops a send | crates/mu-tui/tests/app.rs: the_leader_stops_a_send | covered | pass | 4 |
| The leader changes the world | crates/mu-tui/tests/app.rs: the_leader_changes_the_world | covered | pass | 4 |
| The old focus letter does nothing | crates/mu-tui/tests/app.rs: the_old_focus_letter_does_nothing | covered | pass | 4 |
| The leader steps a tab | crates/mu-tui/tests/update.rs: the_leader_steps_a_tab | covered | pass | 4 |
| The leader gives the scroll keys to the next pane | crates/mu-tui/tests/app.rs: the_leader_gives_the_scroll_keys_to_the_next_pane | covered | pass | 4 |
| The leader switches to a place | crates/mu-tui/tests/app.rs: the_leader_switches_to_a_place | covered | pass | 4 |
| Step through the tabs | crates/mu-tui/tests/update.rs: step_through_the_tabs | covered | pass | 4 |
| Two panes with a group | crates/mu-tui/tests/update.rs: two_panes_with_a_group | covered | pass | 4 |
| No pane with a group | crates/mu-tui/tests/update.rs: no_pane_with_a_group | covered | pass | 4 |
| The second world | crates/mu-tui/tests/app.rs: the_second_world | covered | pass | 4 |
| No world at that place | crates/mu-tui/tests/app.rs: no_world_at_that_place | covered | pass | 4 |
| Back to the first world | crates/mu-tui/tests/app.rs: back_to_the_first_world | covered | pass | 4 |
| Alt and a digit run nothing | crates/mu-tui/tests/app.rs: alt_and_a_digit_run_nothing | covered | pass | 4 |
| A layer binds Alt and a digit again | crates/mu-tui/tests/app.rs: a_layer_binds_alt_and_a_digit_again | covered | pass | 4 |
| Before the first list | crates/mu-tui/tests/app.rs: before_the_first_list | covered | pass | 4 |
| A send before the first list | crates/mu-tui/tests/app.rs: a_send_before_the_first_list | covered | pass | 4 |
| Text typed before the first list | crates/mu-tui/tests/app.rs: text_typed_before_the_first_list | covered | pass | 4 |
| An event before the first list | crates/mu-tui/tests/app.rs: an_event_before_the_first_list | covered | pass | 4 |
| A focus key before the first list | crates/mu-tui/tests/app.rs: a_focus_key_before_the_first_list | covered | pass | 4 |
| A failed first list after an event | crates/mu-tui/tests/app.rs: a_failed_first_list_after_an_event | covered | pass | 4 |
| A notice before the first list | crates/mu-tui/tests/app.rs: a_notice_before_the_first_list | covered | pass | 4 |
| The first list fails | crates/mu-tui/tests/app.rs: the_first_list_fails | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `rg -n '^verdict: approve' openspec/changes/key-arguments/review.md` (round 4)
- exit 0: `git merge-base --is-ancestor origin/main HEAD` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test keymap --locked -E 'test(=the_entry_table_matches_the_registry)'` (round 5)
- exit 0: `cargo nextest run -p mu-config -p mu-tui --locked -E 'binary(keys) | binary(keymap)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli -p mu-tui --locked -E 'test(/^(a_key_switches_to_a_named_world|a_key_sequence_with_an_argument|spaces_around_the_argument|none_with_a_space_after_it|a_wrong_argument_shows_at_the_run|a_wheel_step_with_an_argument)$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/^(a_key_with_an_argument|the_hint_of_a_key_with_an_argument|a_keys_text_wider_than_the_column|the_hint_after_the_leader|the_columns_of_the_help_have_their_styles)$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-model -p mu-config --locked` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked` (round 5)
- exit 0: `cargo nextest run -p mu-tui --locked` (round 5)
- exit 0: `cargo nextest run -p mu-model -p mu-tui -p mu-config --locked` (round 5)
- exit 0: `cargo nextest run -p mu-cli -p mu-tui -p mu-config --locked -E 'test(/^(a_key_sends_a_text|the_typed_old_name_of_the_tab_step|no_default_key_sends_a_text)$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --locked` (round 5)
- exit 0: `mise run docs:check` (round 5)
- exit 0: `mise run lint:changes` (round 5)
- exit 0: `mise run check` (round 5)
- exit 0: `.agents/skills/brand-compliance/rubric.py --base origin/main` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_binding_of_ctrl_shift_z)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_binding_of_shift_tab)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_binding_replaces_a_default)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_key_and_a_command_give_the_same_focus)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_key_sends_a_text)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_key_sequence_with_an_argument)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_key_switches_to_a_named_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_layer_brings_back_the_old_focus_keys)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_new_binding)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_removed_binding)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_removed_key_does_not_show)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_goes_to_the_world_of_the_tab)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_in_the_tab_all)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_on_a_world_with_no_page_form)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_to_one_person)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_to_two_persons)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_with_no_pane_of_persons)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_with_no_text)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_with_two_panes_of_persons)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_wrong_argument_shows_at_the_run)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=none_on_a_key_with_a_modifier)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=none_with_a_space_after_it)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=spaces_around_the_argument)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_default_keys_stay)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_keys_of_a_layer)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_palette_and_a_key_give_the_same_focus)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_control_character)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_line_feed_in_the_argument)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_place_above_nine)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_argument_for_an_entry_that_can_run_with_none)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_argument_for_an_entry_that_takes_none)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_argument_for_none)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_entry_that_needs_an_argument)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_old_name_in_the_keys_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_old_name_in_the_modal_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_old_place_in_the_keys_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_entry)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_key_name)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_name_that_was_never_an_entry)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_uppercase_key)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=old_values_of_two_steps)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=only_spaces_after_an_entry_that_needs_an_argument)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=shift_with_a_digit)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_first_value_past_the_limit)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_layer_loads_after_the_step_key_arguments)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_old_name_of_the_tab_step)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_place_zero)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_step_key_arguments_rewrites_the_values)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=two_names_of_one_key)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test keys --locked -E 'test(=a_tab_between_the_entry_and_the_argument)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test keys --locked -E 'test(=a_value_that_starts_with_a_space)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test keys --locked -E 'test(=an_empty_value)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test keys --locked -E 'test(=no_default_key_sends_a_text)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=a_place_for_world_switch)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=an_old_name_with_a_word_after_it_is_unknown)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test commands --locked -E 'test(=two_words_are_no_entry_name)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_click_on_a_tab_after_a_change_of_the_current_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_place_counts_in_the_shown_list)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_place_of_a_gone_world_is_refused)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_place_past_the_shown_list_changes_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_reply_after_a_change_of_the_current_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_reply_for_the_pane_of_another_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_step_back_goes_over_the_start)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_step_skips_a_gone_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_step_starts_at_a_gone_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_step_starts_at_the_shown_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_step_with_no_other_world_changes_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_typed_place_counts_in_the_shown_list)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=another_tab_in_front_before_a_reply)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_layout_changed_before_a_tab_step)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_pane_of_another_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_shown_tabs_in_a_snapshot)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_world_of_the_tab_left_the_list)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=two_tab_steps_from_one_snapshot)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=an_id_as_the_argument)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=the_new_name_after_a_rename)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test world_ids --locked -E 'test(=the_old_name_after_a_rename)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(=a_layer_with_new_values_only)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(=a_name_of_before_both_steps)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(=a_value_outside_the_keys_tables_stays)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(=the_first_and_the_last_place)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_description_shows_beside_the_nine_keys_of_a_place)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_digit_for_another_command)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_failed_first_list_after_an_event)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_focus_key_before_the_first_list)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_group_of_more_than_one_kind)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hint_is_not_part_of_the_text)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_key_with_an_argument)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_layer_binds_alt_and_a_digit_again)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_long_keys_text_is_cut)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_name_that_starts_with_the_filter)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_notice_before_the_first_list)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_number_that_is_no_place)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_place)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_prefix_ranks_first_in_the_menu)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_send_before_the_first_list)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_typed_argument_hides_the_hint)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_typed_entry_of_a_place)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_typed_old_name)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_wheel_step_with_an_argument)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_world_with_a_trailing_space)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=alt_and_a_digit_run_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=alt_right_moves_focus)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_editing_entry_is_not_a_command)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_entry_of_a_place_in_the_palette)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_event_before_the_first_list)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_old_name_in_the_palette)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=back_to_the_first_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=before_the_first_list)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=focus_by_name)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_loose_match_of_a_name)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_world_at_that_place)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_world_at_the_place)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_completes_a_block_name)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_takes_a_whole_name_first)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=text_typed_before_the_first_list)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_default_keys_of_a_place)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_detail_area_holds_each_key)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_digit_zero)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_first_list_fails)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_ghost_text_shows_the_rest_of_a_value)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=shift_tab_shows_the_next_match)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_takes_the_first_value_of_an_empty_argument)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_help_lists_the_entries_of_a_tab)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_help_lists_the_keys_of_arrange_mode)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_after_a_group)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_after_the_leader)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_of_a_key_with_an_argument)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_of_a_required_argument)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_of_an_entry_with_no_argument)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_of_an_optional_argument)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_stops_at_the_edge)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_last_place)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_changes_the_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_gives_the_scroll_keys_to_the_next_pane)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_a_quote)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_the_help)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_stops_a_send)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_switches_to_a_place)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_old_focus_letter_does_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_second_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_segments_come_back)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_typed_old_name_of_the_tab_step)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=undo_is_no_completion)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_leader_starts_arrange_mode)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test keymap --locked -E 'test(=entry_names_follow_the_dictionary)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test keymap --locked -E 'test(=the_entries_of_a_tab_are_in_blocks)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_whole_name_ranks_first)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=no_pane_with_a_group)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=step_through_the_tabs)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_first_list_between_a_command_and_its_enter)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_keys_of_an_entry)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_help_lists_a_default_sequence)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_leader_steps_a_tab)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=two_panes_with_a_group)'` (round 5)

## Dropped

None.

## Lens notes

- verify: The retry names no requirement, so this envelope grades none and writes no matrix row.
- verify: R-18 is gone: apply.json lists each of the 20 tasks as done. Task 7.2 now holds only the brand-compliance run and the suite review, and the review of the implementation, the pull request and the label are in the part Workflow follow-up of tasks.md.
- verify: R-19, R-20 and R-21 are gone: the three binary tests in crates/mu-cli/tests/config_store.rs (lines 1575, 1590 and 1599) now assert the reason of their own check, and the older check of an unknown entry gives another reason.
- verify: R-22 is gone: an_equal_name_before_a_longer_name in crates/mu-tui/src/entry_view.rs gives rank_entries the longer name first, so it fails without the rank of an equal name. The comment of an_equal_name in crates/mu-tui/tests/app.rs now says that it shows the rows of the palette and not the rank.
- verify: R-23 is gone: a_whole_name_before_a_longer_name in crates/mu-model/tests/commands.rs gives the core the longer entry first, so it fails without the rank of a whole name. The comment of tab_takes_a_whole_name_first in crates/mu-tui/tests/app.rs points to it.
- verify: D5 of design.md now puts ArgKind::WorldOrPlace in crates/mu-model/src/edge.rs, and the next paragraph says that one function of that file, place_of, reads a place. The function is in crates/mu-model/src/commands.rs, as I9 and task 3.1 say. Only the words of D5 are unclear, and no behavior depends on them.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-commands/spec.md","Scenario: A place"],"the user types `/world-switch 2` and presses Enter"] | resolved | resolved in round 4 from fixed 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  |  | A typed `/world-switch 2` never reaches the place rule of D5. State::check first passes each argument of the kind World to world_arg, which refuses a text that names no world, so the command warns `no world is named 2`. |
| R-2 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"new build, and the change note says so"] | resolved | resolved in round 4 from fixed 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  | severity? should-fix 0.61 | The goal asks that the change note tells of the client of an older build, and no requirement and no read check carries that part. Task 6.4 names the content, but it verifies only with the lint of the notes, which does not read the words. |
| R-3 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Scenario: The default keys of a place"],"the row of `world-switch` holds `ctrl+g w 1 (1), ctrl+g w 2 (2)`"] | resolved | resolved in round 4 from fixed 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  | severity? should-fix 0.72 | The nine default keys of world-switch make its keys text 142 columns wide. The help pads the keys of every row to the widest keys text (31 columns today), so the description of every entry starts past column 170. The standing scenario "The columns of the help have their styles" wants `connect a world` visible in the help at 160 columns, so it fails, and at 80 or 120 columns no row of the help shows a description. No scenario and no line of "Not covered" says this: that line speaks only of the row that is too long. |
| R-4 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D8: The help and the hint show the argument"],"Both texts are cut at the end of their row, as today."] | resolved | resolved in round 4 from fixed 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  |  | D8 says that only the long row of the help is cut. The keys column is as wide as the longest keys text, so the nine sequences of `world-switch` (142 cells) push the description of every entry past the edge of a screen of 160 columns. The kept scenario of the help styles then fails. |
| R-5 | 1 | 4 | should-fix | in-change | next-change | ["artifact",["proposal.md","Modified Capabilities"],"the value of a binding can hold an argument, the cases that make a layer bad change"] | resolved | resolved in round 4 from fixed 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  | severity? blocker 0.62 | The proposal says that the cases of client-config that make a layer bad change, but the delta only adds requirements. The kept text still says that a binding of an entry that needs an argument makes its layer bad, so the archived spec contradicts `"f8" = "world-switch beta/bryn"`. |
| R-6 | 1 | 4 | should-fix | in-change | next-change | ["artifact",["design.md","Risks / Trade-offs"],"It modifies no requirement that this change modifies, read on 2026-12-28."] | resolved | resolved in round 4 from fixed 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  |  | The risk row cites `api-world-id` as free of conflict because it modifies no shared requirement. That change also adds one: a command that takes a world acts on the world with exactly the typed name. `world-switch 2` breaks it, and task 1.1 reads only the requirements that this change modifies. |
| R-7 | 1 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D5: `world-switch` takes a place"],"reads its argument first as a place: exactly one character from `1` to `9`"] | resolved | resolved in round 4 from fixed 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  |  | A typed `/world-switch 2` never reaches the place reading that D5 puts into the entry. For each entry with a world argument, `State::check` first calls `world_arg`, which refuses `2` with `no world is named 2`. A key goes around that check through `run_entry`, so the statement of D4 and I8 that a key and a typed command share one check is not true either. |
| R-8 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["design.md","D5: `world-switch` takes a place"],"exactly one character from `1` to `9`"] | resolved | resolved in round 4 from fixed 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  |  | No planned test gives `world-switch` the upper edge 9. The planned cases are 1, 2, 3, 0 and 12, so a range that ends at 8 passes them all. The test that checks each of the nine places today, `world_switch_rows_match_their_index`, goes away with the nine entries, and no task replaces it. |
| R-9 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Requirement: The leader, W and a digit switch to a world"],"the key sequences `leader w 1` to `leader w 9` SHALL make the world at that place in the top row the current world"] | resolved | resolved in round 4 from fixed 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  |  | No planned test holds each default sequence `leader w <n>` to the place `<n>`. The scenarios press only the digits 1, 2 and 3, and the help scenario reads only the first two. The test `the_default_keymaps_hold_the_keys_of_the_file` compares the keymap with the file itself, so a line `"leader w 9" = "world-switch 8"` passes every test. |
| R-10 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/client-config/spec.md","Requirement: The step key-arguments rewrites the old values"],"`world-switch-<n>` with `<n>` from 1 to 9"] | resolved | resolved in round 4 from fixed 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  | severity? blocker 0.78 | No planned test holds each row of the migration table to its own place, and none tests the edges 1 and 9. `key_argument_values_pass_the_check` checks only that a new text is valid and that there are eleven rows, and the migration scenarios use only the places 2 and 3. A row that turns `world-switch-9` into `world-switch 8` passes, and the migration then silently changes what a key of a player does. |
| R-11 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The argument of a binding"],"from each run of a key, a wheel step and a key sequence"] | resolved | resolved in round 4 from fixed 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  |  | No planned test runs a wheel step with an argument. The wheel runs its entry in its own function, with two calls that pass `None`, apart from the path of a key and of a sequence. If the build leaves `None` there, `"wheel-down" = "world-switch 2"` loads and then only warns that the entry needs a world, and each planned test still passes. |
| R-12 | 1 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Reuse"],"The check of an argument at a run: the function `arity` of `crates/mu-model/src/commands.rs`, with no change."] | resolved | resolved in round 4 from fixed 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  |  | The design reuses `arity` as the only shared check, but typed commands also pass `State::check`, which refuses the text `2` as an unknown world before `world-switch` reads a place. |
| R-13 | 1 | 4 | should-fix | in-change | drift | ["artifact",["design.md","D9: The step `key-arguments`"],"It reads the bindings with the function `bindings_mut` of `crates/mu-server/src/migrate/command_names.rs`, which becomes `pub(super)`."] | resolved | resolved in round 4 from fixed 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  | severity? suggestion 0.70 | The new step shares only `bindings_mut`, so it must write again the find and the comment-keeping replace of `command-names`, with only the table changed. |
| R-14 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","D10: The pages and the change note"],"The proposal lists the pages under \\"Pages and words\\"."] | resolved | resolved in round 4 from fixed 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  | severity? should-fix 0.82 | pap-6: D10 relies on the list of the proposal for the pages. For the command reference that list misses the sentence that an entry with the context `none` needs an argument, so no key can run it, and the 12 entries with that context. Both are false after the change.; pap-7: D10 relies on the list of the proposal for the pages, and that list names only the page for TinyFugue for the new power of a key. The pages for Atlantis and Potato also say that no key sends a text of your choice, so two pages stay false. |
| R-15 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","D6: The names of the entries of a pane tab"],"`crates/mu-model/src/texts.rs`, `crates/mu-model/src/edge.rs`, `crates/mu-tui/src/registry.rs` and `ENTRY_NAMES`."] | resolved | resolved in round 4 from fixed 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  | severity? should-fix 0.65 | D6 and task 4.1 rename the entries in `crates/mu-model/src/edge.rs`, but that file holds neither `tab-next` nor `tab-send`. It holds only the variants TabNext and TabSend, and the design does not say whether they change. |
| R-16 | 1 | 4 | suggestion | in-change |  | ["artifact",["proposal.md","What Changes"],"It is the text of the command with no slash"] | resolved | resolved in round 4 from fixed 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  |  | The value of a binding is meant to be the text of the command with no slash, for any argument. Two parsers read it: the new split in `check_keys` and `command::parse`. Only three fixed examples tie the spaces of the two together. |
| R-17 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","D1: The value of a binding"],"The entry `none` with an argument is refused with `none takes no argument`."] | resolved | resolved in round 4 from fixed 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  | severity? should-fix 0.82 | The order of D1 gives an odd result for `none` with only spaces after it, and for a value that is empty or starts with a space. `"none "` is not equal to `none`, has no argument for step 4, and falls to step 5 with `no entry is named none`, while the spec says that an empty argument counts as none. An empty entry name gives the reason `no entry is named ` with no name. |
| R-18 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. The checks and the pull request"],"- [ ] 7.2 Run the skill `brand-compliance` for the new texts, the implementation review with"] | resolved | resolved in round 5 from fixed e5ef0a9769248627af4b7467ddae66fb4436533e | 4 |  | severity? should-fix 0.60 | ver-1.1: Task 7.2 is not done. It holds this review, and also the brand-compliance run, the suite review, the pull request and the label, so it is not a task whose only step is this review.; ver-10.1: Task 7.2 is not done. It is not only this review: it also holds the brand-compliance run, the suite review, the pull request and the label, so the exception for a review task does not cover it. |
| R-19 | 4 | 5 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/config_store.rs",1580] | resolved | resolved in round 5 from fixed e5ef0a9769248627af4b7467ddae66fb4436533e | 4 |  | severity? should-fix 0.77 | The binary test a_tab_between_the_entry_and_the_argument passes with the control character check removed. The value then has no space, so the older check of an unknown entry refuses it, and that notice names the same file and key. The unit test of the same name in crates/mu-config/tests/keys.rs does pin the reason, so the grade stays. |
| R-20 | 4 | 5 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/config_store.rs",1586] | resolved | resolved in round 5 from fixed e5ef0a9769248627af4b7467ddae66fb4436533e | 4 |  | severity? should-fix 0.74 | The binary test an_empty_value passes with the check of an empty value removed. The split then gives an empty entry name, and the older check of an unknown entry refuses it with a notice that names the same file and key. The unit test of the same name in crates/mu-config/tests/keys.rs does pin the reason, so the grade stays. |
| R-21 | 4 | 5 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/config_store.rs",1592] | resolved | resolved in round 5 from fixed e5ef0a9769248627af4b7467ddae66fb4436533e | 4 |  | severity? should-fix 0.73 | The binary test a_value_that_starts_with_a_space passes with the check of a space at the start removed. The split at the first space then gives an empty entry name, and the older check of an unknown entry refuses it with a notice that names the same file and key. The unit test of the same name in crates/mu-config/tests/keys.rs does pin the reason, so the grade stays. |
| R-22 | 4 | 5 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",6743] | resolved | resolved in round 5 from fixed e5ef0a9769248627af4b7467ddae66fb4436533e | 4 |  |  | `an_equal_name` still passes when the rank of an equal name is removed. The registry lists `layout-use` before `layout-use-world`, both names score 2, and the stable sort keeps the registry order. The old input `world-switch` failed there, because `world-switch-1` stood before `world-switch` in the registry. |
| R-23 | 4 | 5 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",7766] | resolved | resolved in round 5 from fixed e5ef0a9769248627af4b7467ddae66fb4436533e | 4 |  | severity? should-fix 0.61 | `tab_takes_a_whole_name_first` still passes when the rank of a whole name is removed. Completion ranks the names in the order of the registry, which already holds `layout-use` before `layout-use-world`, so the first match is `layout-use` with no rank at all. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Changed-20261228-201613.084.yaml | 3420d2c0fdce13bc243cd2f039ead61b4bccd57c | sha256:3f2141128eeea0d51c39bfbf5180068d70b00bd5e72495d38543aa2e91f28fbb |
| crates/mu-cli/tests/client.rs | 425622c8f382f65bb1aa95a94b4e4ec5ef77b58d | sha256:c624f184da968474eb1ca572ba3ad791eeca6098a8a8db76aaf04cea4e967958 |
| crates/mu-cli/tests/config_store.rs | 12c275ded98685ee65bf5f4e2dd3ea3fb7e2fcb9 | sha256:820f011a681a035eaf295deaeaa63a575ba9fd6812932a8200e5630f4ab93664 |
| crates/mu-config/src/default-keys.toml | 35a02d3b28f0ecbc527a2569eb502b7d8858693a | sha256:1235309523d3cabf31182113479a947be75d5fcf4d05e7755261d1f8ebb35fae |
| crates/mu-config/src/default_keys.rs | 6d72611d50b5cbf418d28177a4a3f9827dcab251 | sha256:e198861f7ed1e2394168458d89379078fbe98eebd9405cc6309888b0856fead0 |
| crates/mu-config/src/entries.rs | a45c8fb4d688644623e8b650a72ac132831c7a9a | sha256:5583f4d56828bac41e31b406eb6174cd5967da2b084fb8bc6a18dac62a252511 |
| crates/mu-config/src/layer.rs | 0c14047fad3c728f09d060bcbb371ad8df1fc341 | sha256:2c78dc56da34378e5b236716db9c7bcf05b783b636a1cd36ae20d00c33ab2c9f |
| crates/mu-config/src/lib.rs | 7c55e01261a8b56756097d8dd7e2ca1b133cd927 | sha256:363afa4532098b00f957e69c03ebfe6ed20c03b09bf2d0cfd642049cf52af840 |
| crates/mu-config/tests/keys.rs | 98318cbe50ca75863a73879641582c6f928739e6 | sha256:7094dd0c04d10195e1f8cdec64db02af8e2d7026c14091e3499e737f2a994590 |
| crates/mu-model/src/commands.rs | 2174252dccd67d8af3300533b10149601c3ed2be | sha256:863f2de5ec872052398b726f8d5dc986bac07b86f193d6fad17985afa645bdf1 |
| crates/mu-model/src/edge.rs | b13b773f2d233a110a346c440930f60473d8af56 | sha256:231c2a85719bb2443f917a0ed940ee17a0a4167c7df93c03e743fe1c126067e5 |
| crates/mu-model/src/key.rs | cbfda9af098b55739e0c9d54f65a534373e96632 | sha256:731577a39d1c8b9179d4153e4bc10bd6449b012ff2e7f13f0a6bc873935524fb |
| crates/mu-model/src/tab_commands.rs | cc92733827772d0e7c5eb129f91d975db5bfdb43 | sha256:86d878cb2fc6ae7d0f65c27f22597c0d4138179fbd35b0133a52accb803f81eb |
| crates/mu-model/src/texts.rs | bae7611ecdc93075b04f8d95af91bf512e938f43 | sha256:cc1916827b91e126f068a155ba882bd8858736f44bb45b6f1907c3f8d72954a5 |
| crates/mu-model/tests/commands.rs | 18a3942a81d82f65efde4537c1908ece00b33ea2 | sha256:3dbaa5bc7aa09e3040472af974cbcbff5d518c089928f94afec168ef69934a97 |
| crates/mu-model/tests/seen.rs | a73f363d45e75f9a93b860e96da0588af257c8de | sha256:3cce6ac0c60e18eb8522436f8f53a5c695d92d38e71a4444b3de02015546762f |
| crates/mu-proto/proto/mu/v1/portal.proto | 4c2bec9bd14cba3eb55b173e2d0d6dae2605c2d5 | sha256:5eaa26674a9670e74e4acfc9e641c71bcd374a0da79681776f977218ba31621a |
| crates/mu-server/src/migrate.rs | 8eae3f98fb59dcb1bc849314736d7d9dd0ec6c00 | sha256:7ad1d2569a689e3654c13b0f31d168df5374c028b378cfd097cdde0d1d01922c |
| crates/mu-server/src/migrate/command_names.rs | a24b1462289126a482a6de8221231c54250bf5c7 | sha256:9f953c7d35a890516f0f0acc6e8ca27ec13e0ee21a7db1ead086d0d171df7198 |
| crates/mu-server/src/migrate/key_arguments.rs | fece68e1150e594f6cedbf0a8470207c9b9860b1 | sha256:e91c642fb05a5ae319265ffbf74f16bf75ac250b6cfe751c0e911b33b14df038 |
| crates/mu-server/src/store.rs | 7c9504888744042f47be69013e14c338d7c38ce6 | sha256:d1f4df19bb226fe62b78af18fa2dda89709a7bfd67aa377f6b807d17b801a77f |
| crates/mu-server/tests/config_migration.rs | 35fa90b43166ef1ee2c2dff0a8dc5dd6e4e59e2f | sha256:058fc778da60d03f9bb61d8f728216ddeae168be32c4ff97a698c4c740f9bfde |
| crates/mu-tui/src/arrange.rs | 7873e8068dea3c6173e381f7e053ad32fb97f5a8 | sha256:c7352a4d27e0a6655246681b5545a1fc9269ce6888f4eaf216d7dec826369cbd |
| crates/mu-tui/src/dictionary.rs | 1dde6602fdabd2008f833af5fd01b4459e1897ed | sha256:e49419390b2f5ef80e8a0071dcf4ec346f70c1095924764e576f642e96235aaf |
| crates/mu-tui/src/entry_view.rs | fad21f1b1de934b25b9e8047f59cd255a5e271d1 | sha256:bcc320fb08c1ca411242cdf92eb9cd9720bceb60d5e679720d7401279a8b15f2 |
| crates/mu-tui/src/keymap.rs | 82ee2c9c64546eee840b5223b58590e227f9e2d6 | sha256:025bdea84719c486e47e94144a69bde5827ae98e2e6e89cd465155ea9c5b094f |
| crates/mu-tui/src/lib.rs | f8161016f74b961198e364eae932061d1956b62f | sha256:7505d69c27e2344271b681eeeea1789d74e43924c65095796a9172cb55c5150f |
| crates/mu-tui/src/model/keys.rs | c29ff608074e28eed934bdbed1207b73f52657fe | sha256:2a58f69f777925c70ef06a2c5a3d4d4f435cdc060bd4faef9cc7e10918754f97 |
| crates/mu-tui/src/registry.rs | 5324bb61128418bd5df40edc434e4b69b2e6f747 | sha256:031dbe4db91c4340f130400685772228796ed88676650d0286d807e5227d4a3d |
| crates/mu-tui/src/statusline.rs | d40b8119a2124aea943190a4ffb901708622d906 | sha256:26c2ca193c498cd9c0279cf858b86ee1658057e553d5deb8c234b996c97a09a3 |
| crates/mu-tui/src/update.rs | 46336042c8cb7236c5e6450fcc3da76ae5aff08b | sha256:40570b878dcf2c815822cfc1e0a475751d59a64e8bc26388b15841c69994be53 |
| crates/mu-tui/tests/app.rs | 7412cd4ca41b2f67e79f97ac06cff2a7c7ffb5d2 | sha256:8da88af7005a509db59d61a4ff7be3c43234db93b924f921bcb7c6cedfc854ea |
| crates/mu-tui/tests/keymap.rs | 293251bcd02d5b825542e62f3f8e3acc444fcfd6 | sha256:2735ff97a342f01e904f40bc24162c165c3dc785eb53ef945b9ac791578faaf6 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | e6b5cc5030cfe9b431c73fb4a4df704c10ab1af2 | sha256:70479caf145630229a0ba27c5eba67ed56c5a1f62e0c74a1ffcd62eb9103b227 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | e785c35f23f52be6ff9fca4f0c13619e1a90a88d | sha256:02beb480b534a3a16bba287d31b361d8197c5b63ff4ed650949aa3c0df95930c |
| crates/mu-tui/tests/update.rs | a993aea1e42d3a5976d87ce8ad5f77efec4f6034 | sha256:7ad6249629c23a74c64d311d5169051e309afb0656a7157a23c6d0aee7c7aa79 |
| docs/src/content/docs/architecture/terminal-client.mdx | 7c0d3d1d0f00de72a05559b7fe45c76c57b58fb5 | sha256:9e7938cbdf7eeba5f3911dcec3572d405a6539d643e208548689e911c8a0d85a |
| docs/src/content/docs/decisions/command-names.md | 02ad5e34f860640a1afc37383a3e9330d9c760fc | sha256:86c3d5c6e468ea8d61e3e259a37b2abb4fc6b543cb5bd75295344659733ec5ef |
| docs/src/content/docs/decisions/input-editor.md | 5dedcadbcc5d29cf33fdffe2ae75397d5f127319 | sha256:d3da2fce71a6a8ba6c82abd70834cb3fb11b32d2e5d56cdac7670c716610fc02 |
| docs/src/content/docs/decisions/surfaces.md | b2f568c3e22e8d44d30629f5b14b0c891a672719 | sha256:e713e094f60dd4dc2e7333807c43f2e4ee785d16a1ad915e9c4ec1f57e52c18a |
| docs/src/content/docs/glossary.md | 774af53e7902a1c7deb150469c2c7f570c9637b3 | sha256:da35460ea55d941a9532306aa3131348b4089e3cef483f094aec13290b37c4fa |
| docs/src/content/docs/guides/client.md | 06e84f11a9543695c3b61422623c6fc61ea35ab8 | sha256:ca9e408722d04f153d1bc1cdccc4ef2e02afa583645c20bf20c80fd5e84e852d |
| docs/src/content/docs/guides/commands.md | a283a93005683d0a043fa9a2f5b09f3684913d72 | sha256:5c6c57112cc70a5c048d35679bfa6970af842a5ef9bd344c2d38e6e67f8dba28 |
| docs/src/content/docs/guides/configuration.md | 25efd11b97554c825095fcf0646f0593c3956b9e | sha256:400f9b7df00921bab271089a4d963f8aacd8034cae3f07fd42ee005f16fba6be |
| docs/src/content/docs/guides/doctor.md | d961943712ed7d32595850c0d4871a6ec799f546 | sha256:036d63bb7cc297d8438005991679371b9b324e7a38095e84992682ac8876242d |
| docs/src/content/docs/guides/layouts.md | bd42ff2c7fe3dd64e401700484e757288efbc02c | sha256:7e00c12e5c0355701a342fe469a08ee71bf66259eefbaeea889e842eeaf25d6b |
| docs/src/content/docs/other-clients/atlantis.md | ad94f72002238ff697ba3ed3624f74113432c0ed | sha256:d5d00c7ead7c205ae9d88e4d96390ef37372d85158bec676944747dd68fede12 |
| docs/src/content/docs/other-clients/potato.md | f0eac87ac55d2f541ea77cb8f678e98e3e6597ca | sha256:ce3e8b2a58e74c7c10ef14ffb1ac0486a267705a4fc6538d2721101e79eaffd3 |
| docs/src/content/docs/other-clients/tinyfugue.md | 50bb0be4bace672d9fca2f2a406ff48d44cce301 | sha256:05cdb40991741f2075b7df736023c8ed3eccd1d877043a8984d2268a6e7d66a1 |
| docs/src/content/docs/start/client.md | 095045fcbf12903ebdcbc6c06cf5784b2a0e2f6d | sha256:00caf9787f1dc61355f5d182e665ed6d701326502ba814593fbd74b46fb062d2 |
| openspec/changes/key-arguments/.openspec.yaml | 9abe25e580c259ee1078730fb7ee2fdfe5828630 |  |
| openspec/changes/key-arguments/clarify.md | 5256825599452fe66f2d0ba28643c94103cbca16 |  |
| openspec/changes/key-arguments/design.md | 128f93252435d0d47a318f260bbdba0d3f210d67 |  |
| openspec/changes/key-arguments/explore.md | 254e74019ad80acfa7cc65cba618b1b6ed928352 |  |
| openspec/changes/key-arguments/proposal.md | 60d4b65a9fcab0e12d22a0b6ce042a8ac5878c33 |  |
| openspec/changes/key-arguments/specs/client-commands/spec.md | fb7c7700d291f7ff13e77deaa3f993aa1a99fc79 |  |
| openspec/changes/key-arguments/specs/client-config/spec.md | cc9e7cbf6b25c7c47a7efe39f0dd915468108b4c |  |
| openspec/changes/key-arguments/specs/client-model/spec.md | 1c25e0960de02510f35d25300568ae902be95d50 |  |
| openspec/changes/key-arguments/specs/client-statusline/spec.md | 31f4789cc15a8a7eb61f5affa1027b27276c607e |  |
| openspec/changes/key-arguments/specs/command-completion/spec.md | 8b4433dce0f545f6f4433f92b56ee69f2c1980e4 |  |
| openspec/changes/key-arguments/specs/entry-view/spec.md | f6e09f32181edde234efd08f26e579c5c18ba3d2 |  |
| openspec/changes/key-arguments/specs/key-sequences/spec.md | e495c21ca571908d23a67da4edf8a8ab44db2bdb |  |
| openspec/changes/key-arguments/specs/layout-editing/spec.md | f11c34386b028f8b0d7be9747dee30ca48e1da54 |  |
| openspec/changes/key-arguments/specs/terminal-client/spec.md | 7eede62c89a8d328a10d94d9a0cf1b0414706edf |  |
| openspec/changes/key-arguments/tasks.md | sha256:03115f52d845a50f4ae5b497a75ebf7fb50ec89a0f0bbf77fcf844bf57c14b98 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-28)

Verdict approve at head 0691db192227e4b7e153c28f617026f0530e3ddd.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
