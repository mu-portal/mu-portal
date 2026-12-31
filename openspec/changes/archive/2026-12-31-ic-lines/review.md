---
verdict: approve
phase: implementation
reviewed_at: 2026-12-31T14:01:35+00:00
head: 2de7d30f2e988692fd805bc6407765610df1ea2f
round: 7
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
| 1 | plan | pass | 1de99cacc4a8bfd507437ab10caf97756d91ef06 | ae0d21d9d7c84f8cbde66a482170f0b964540aab169c3847147ec30fbe706a1a | 5d5ccc0d9367 | changes-requested | 17 | 0 | 0 | 0 |  |
| 2 | plan | check | 6a09cb3a882262d25a22dabbadd4d41aa467592a | ce6b4ea5b0a334ba172a9a5706838f4ab7918dba7d5962511088f3a9da719627 | 2adc99bc6ca4 | approve | 0 | 0 | 0 | 0 |  |
| 3 | plan | check | 34411732d8cb0e9c9048afc10194c9e6f2b23ec8 | 1fe8596209f9506ad6011834ee928bfa7601f74f43cdde5655dc07d83f225f53 | 23407a563391 | approve | 0 | 0 | 0 | 0 |  |
| 4 | implementation | pass | 6448d361c56db97bc941d793b7988849c5024f96 | 97e2a9ac9b65408e901b88752badbcbabf85b26d88af104caf29f841ee5c6b54 | 23407a563391 | changes-requested | 7 | 0 | 0 | 17 |  |
| 5 | implementation | retry | cba8222944cafc5daa817bfef7f50d533b366c04 | a7ca72176ae6f9f771b90b17327e386e3781cda6ed74ba0ffd5f6adb5dd8a185 | 23407a563391 | approve | 0 | 0 | 0 | 7 |  |
| 6 | implementation | pass | de5d6183e23bdd7ebc3068fe70383491cff74404 | a7ca72176ae6f9f771b90b17327e386e3781cda6ed74ba0ffd5f6adb5dd8a185 | 23407a563391 | approve | 0 | 0 | 0 | 0 |  |
| 7 | implementation | pass | 2de7d30f2e988692fd805bc6407765610df1ea2f | c6892bb562cedf3e2620ee70f72bc591d86e61b822808270220f122612884ed2 | 23407a563391 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The field ic of a rule is true or false | MET | crates/mu-core/src/rules.rs:205 — ".ok_or_else(\|\| field_error(name, field, "must be true or false"))"; crates/mu-core/src/rules.rs:282 — "self.streams.is_empty() && !self.stop"; crates/mu-core/src/rules.rs:385 — "let rules = self.deciding(\|rule\| rule.style.is_some());"; crates/mu-cli/tests/world_config.rs:2395 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "ic"]);"; crates/mu-cli/tests/world_config.rs:2401 — "assert_eq!(fields(&rules, &["-----"]), ["main"]);" |  | 7 |
| A rule with ic takes no until | MET | crates/mu-core/src/rules.rs:259 — "return Err(field_error(name, "ic", "does not go with until"));"; crates/mu-cli/tests/world_config.rs:2409 — "&["games/alpha.toml", "rules.chan.ic", "until"]," |  | 7 |
| The first rule with ic that matches decides | MET | crates/mu-core/src/rules.rs:882 — ".find(\|rule\| hit(&rule.subject, &rule.pattern))"; crates/mu-core/src/rules.rs:883 — ".is_some_and(\|rule\| rule.ic == Some(false));"; crates/mu-core/src/rules.rs:412 — ".filter(\|rule\| rule.stop \|\| acts(rule))"; crates/mu-core/src/rules.rs:846 — "&& !self.window.is_login_or_answer(&mut call.reader, event)?;"; crates/mu-cli/tests/search.rs:1193 — "(vec!["Bob waves.", "-----"], vec!["Bob waves."])"; crates/mu-cli/tests/search.rs:1201 — "assert_eq!(ic_lines_with_ooc(dice, &lines).await, ["<OOC> Bob rolls 7"]);"; crates/mu-cli/tests/search.rs:1208 — "assert_eq!(ic_lines_with_ooc(keep, &lines).await, ["<OOC> Bob says hi"]);"; crates/mu-cli/tests/search.rs:1214 — "assert_eq!(ic_lines(&global, &["<OOC> hi"]).await, [""; 0]);"; crates/mu-core/src/ic.rs:659 — "assert_eq!(ic_lines(&events, &settings), [""; 0]);"; crates/mu-core/src/ic.rs:763 — "assert_eq!(ic_lines(&events, &settings), [""; 0]);" |  | 7 |
| A rule is a match part and actions | MET | crates/mu-core/src/rules.rs:40 — "const FIELDS: &[&str] = &["pattern", "until", "lines", "stream", "stop", "style", "ic"];"; crates/mu-core/src/rules.rs:43 — "const ACTIONS: &[&str] = &["stream", "stop", "style", "ic"];"; crates/mu-core/src/rules.rs:229 — "return Err(field_error(name, key, "is not a field of a rule"));"; crates/mu-cli/tests/world_config.rs:2378 — "assert_eq!(names(&text, "rules"), ["chan"]);"; crates/mu-cli/tests/world_config.rs:2389 — "assert_eq!(table["rules"]["sep"]["ic"].as_bool(), Some(false), "{text}");"; crates/mu-cli/tests/world_config.rs:2416 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "colour"]);"; crates/mu-cli/tests/world_config.rs:2456 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "pattern"]);"; crates/mu-cli/tests/world_config.rs:1900 — "fails_naming(&config.list(), &["games/alpha.toml", "rules.chan.id"]);"; crates/mu-cli/tests/world_config.rs:2669 — ""main\\tBob pages: hi\\n"" |  | 7 |
| `mu world match` shows the streams of each line | MET | crates/mu-cli/src/world.rs:617 — "let route = state.route(&world.rules, &line, world.match_kib);"; crates/mu-cli/src/world.rs:621 — "let _ = writeln!(text, "{}\\t{line}", route.streams);"; crates/mu-cli/tests/world_config.rs:3306 — "assert_eq!(output.status.code(), Some(1), "{}", support::ended(&output));"; crates/mu-cli/tests/world_config.rs:3380 — "assert_eq!(match_lines(&with_rules(NO_DEFAULTS), &["hi"]), "main\\thi\\n");"; crates/mu-cli/tests/world_config.rs:3393 — ".filter(\|line\| line.contains("chan") && line.contains("chan-role.play"))" |  | 7 |
| A login screen is not IC | MET | crates/mu-core/src/ic.rs:360 — "Some(Mark::Disconnect) => return Ok(true),"; crates/mu-core/src/ic.rs:358 — "None => return Ok(connects),"; crates/mu-core/src/ic.rs:571 — "assert_eq!(ic_lines(&events, &settings(&[], 1000, 0)), ["Bob waves."]);"; crates/mu-core/src/ic.rs:584 — "assert_eq!(ic_lines(&events, &settings(&[], 1000, 0)), ["Bob waves."]);"; crates/mu-core/src/ic.rs:590 — "assert_eq!(ic_lines(&events, &IcSettings::default()), ["Bob waves."]);" |  | 7 |
| The first lines after a login are not IC | MET | crates/mu-core/src/ic.rs:392 — "let since = time.duration_since(row.time).unwrap_or_default();"; crates/mu-core/src/ic.rs:402 — "if row.mark != Mark::Scene && since < *limit {"; crates/mu-core/src/ic.rs:612 — "assert_eq!(ic_lines(&events, &IcSettings::default()), ["Bob waves."]);"; crates/mu-core/src/ic.rs:622 — "assert_eq!(ic_lines(&events, &settings(&[], 1000, 2000)), [""; 0]);"; crates/mu-core/src/ic.rs:628 — "assert_eq!(ic_lines(&events, &settings(&[], 1000, 0)), ["Bob waves."]);"; crates/mu-core/src/ic.rs:634 — "assert_eq!(ic_lines(&events, &settings(&[], 1000, 2000)), [""; 0]);" |  | 7 |
| The answer to a command is not IC | MET | crates/mu-core/src/ic.rs:399 — "Mark::Command \| Mark::Scene => &mut answer,"; crates/mu-core/src/ic.rs:375 — "let mut answer = if self.ic.commands().is_empty() {"; crates/mu-core/src/journal.rs:158 — "(EventKind::Input, Source::Player) => self.sent,"; crates/mu-core/src/ic.rs:682 — "assert_eq!(ic_lines(&events, &settings), ["Bob waves."]);"; crates/mu-core/src/ic.rs:723 — "assert_eq!(ic_lines(&events, &settings(&[":"], 1000, 0)), [""; 0]);"; crates/mu-cli/tests/search.rs:1240 — "(vec!["Bob waves."], vec!["Aria nods.", "Bob waves."])" |  | 7 |
| A sent line matches a scene command by its mark or its first word | MET | crates/mu-core/src/world/ic.rs:83 — "if command.chars().any(char::is_alphanumeric) {"; crates/mu-core/src/world/ic.rs:86 — "rest.is_empty() \|\| (rest.len() > 1 && rest.starts_with('/'))"; crates/mu-core/src/ic.rs:786 — "assert_eq!(ic_lines(&events, &settings), sent[..5]);"; crates/mu-core/src/world/ic.rs:122 — "assert!(!ic.is_scene(line), "{line}");" |  | 7 |
| An empty line is IC only between two IC lines | MET | crates/mu-core/src/rules.rs:817 — "let Some(neighbors) = self.window.neighbors(&mut call.reader, event)? else {"; crates/mu-core/src/ic.rs:76 — "&& only_in_main(event)"; crates/mu-core/src/ic.rs:803 — "["Bob waves.", "", "Bob sits."]"; crates/mu-core/src/ic.rs:821 — "["Bob waves.", "", "Bob sits."]"; crates/mu-core/src/ic.rs:828 — "assert_eq!(ic_lines(&events, &settings(&[], 1000, 0)), ["Bob waves."]);" |  | 7 |
| A request can ask for only the IC lines | MET | crates/mu-server/src/service.rs:1151 — "kinds = LineKinds::GAME;"; crates/mu-server/src/service.rs:1176 — "if !search.only_main {"; crates/mu-core/src/journal.rs:209 — "&& (!self.only_main \|\| only_in_main(event))"; crates/mu-cli/tests/search.rs:1062 — "assert_eq!(texts(&reply), ["Bob waves."]);"; crates/mu-cli/tests/search.rs:1068 — "assert_eq!(ic_lines(global, &["Bob says hi"]).await, [""; 0]);"; crates/mu-cli/tests/search.rs:1075 — "assert_eq!(texts(&reply), ["wave bob", "Bob waves.", "Bob pages: hi"]);"; crates/mu-cli/tests/search.rs:1082 — "assert_eq!(texts(&reply), ["Cat sits."]);" |  | 7 |
| The exclude patterns of a world drop its lines | MET | crates/mu-core/src/rules.rs:866 — "let text = cut(&plain, settings.match_kib);"; crates/mu-core/src/rules.rs:879 — ".any(\|(index, pattern)\| hit(&format!("quote.exclude[{index}]"), pattern))"; crates/mu-server/src/service.rs:1179 — "let mut test = drop_test(journal, \|world\| portal.ic_settings(world));"; crates/mu-cli/tests/search.rs:1091 — "assert_eq!(ic_lines(&global, &lines).await, ["Bob waves."]);"; crates/mu-cli/tests/search.rs:1106 — "assert_eq!((texts(&before), texts(&after)), (vec!["<OOC> hi"], vec![]));"; crates/mu-cli/tests/search.rs:1124 — "assert_eq!(lines, [("<OOC> hi", BRYN)]);"; crates/mu-cli/tests/search.rs:1144 — "assert_eq!(ic_lines(&global, &[&long, "the END"]).await, [long]);" |  | 7 |
| A pattern that fails counts as no match | MET | crates/mu-core/src/rules.rs:874 — "matches.judge_quietly(&mut found, subject, timed) == Some(true)"; crates/mu-config/src/pattern.rs:251 — "self.report(errors, subject, kind, text);"; crates/mu-cli/tests/search.rs:1153 — "assert_eq!(ic_lines(&global, &[&letters, "zzz"]).await, [letters]);"; crates/mu-cli/tests/search.rs:1161 — "assert_eq!(ic_lines(global, &[&letters, "zzz"]).await, [letters]);"; crates/mu-core/src/rules.rs:1698 — "assert_eq!(page_texts(&page), [""; 0]);" |  | 7 |
| The limits of a call count the lines that a pattern drops | MET | crates/mu-core/src/journal.rs:270 — "page.examined += part.examined;"; crates/mu-core/src/journal.rs:288 — "if page.events.len() >= limit \|\| page.examined >= step {"; crates/mu-cli/tests/search.rs:1403 — "(vec![], true, vec!["Bob waves."])" |  | 7 |
| The exclude patterns of one call have a time limit | MET | crates/mu-core/src/rules.rs:791 — "stop: call.spent > EXCLUDE_BUDGET \|\| call.reader.is_spent(),"; crates/mu-core/src/rules.rs:873 — "call.spent = call.spent.saturating_add(timed.took);"; crates/mu-config/src/pattern.rs:261 — "if timed.took > SLOW_CALL {"; crates/mu-core/src/journal.rs:274 — "let judged = judge(&event)?;"; crates/mu-core/src/rules.rs:1664 — "assert_eq!((page_texts(&first), next), (lines[..6].to_vec(), Seq(6)));"; crates/mu-core/src/rules.rs:1677 — "assert_eq!(page_texts(&page), ["a2"]);"; crates/mu-core/src/rules.rs:1728 — "(vec!["a1", "a2", "a3"], Some(Seq(3)))"; crates/mu-core/src/journal/contract.rs:1505 — "matches!(appended, Some(Ok(())))," |  | 7 |
| The table ic sets what counts as an IC line | MET | crates/mu-core/src/world/check.rs:355 — "("ic.answer_ms", answer_ms, MAX_IC_MS),"; crates/mu-core/src/world/resolve.rs:365 — "answer_ms: Some(Ic::DEFAULT_ANSWER_MS),"; crates/mu-cli/tests/world_config.rs:1246 — "fails_naming(&time(value), &["games/alpha.toml", &path]);"; crates/mu-cli/tests/world_config.rs:1256 — "for line in ["answer_ms = 1000 # default", "login_ms = 500 # global.toml"] {"; crates/mu-cli/tests/world_config.rs:1265 — "&["games/alpha.toml", "ic.window"]," |  | 7 |
| The items of ic.commands | MET | crates/mu-core/src/world/check.rs:223 — "if command.chars().any(\|c\| c.is_whitespace() \|\| c.is_control()) {"; crates/mu-core/src/world/check.rs:219 — "check_name_items("ic.commands", commands)?;"; crates/mu-cli/tests/world_config.rs:1276 — "fails_naming(&command(text), &["games/alpha.toml", "ic.commands"]);"; crates/mu-cli/tests/world_config.rs:1286 — "fails_naming(&list(33).list(), &["games/alpha.toml", "ic.commands"]);" |  | 7 |
| The scene commands of the layers add up | MET | crates/mu-core/src/world/resolve.rs:515 — "if seen.insert(command.to_lowercase()) {"; crates/mu-core/src/world/resolve.rs:526 — "_ => LayerOrigin::Several(origins),"; crates/mu-cli/tests/world_config.rs:1303 — "let line = r#"commands = [":", "say", "+spose"] # types/mine.toml, games/alpha.toml"#;"; crates/mu-cli/tests/world_config.rs:1312 — "let line = r#"commands = [":"] # types/mine.toml"#;"; crates/mu-cli/tests/world_config.rs:1325 — "let line = "commands = [] # default";" |  | 7 |
| The scene commands of the built-in types | MET | crates/mu-core/src/world/types/tinymux.toml:68 — "'"', ":", ";", '\\', "say", "pose", "emit", "@emit", "@nemit", "@fsay", "@fpose", "@femit","; crates/mu-core/src/world/types/pennmush.toml:37 — ""semipose", "@nsemit", "@remit", "@lemit","; crates/mu-cli/tests/world_config.rs:1367 — "table["ic"]["commands"]," |  | 7 |
| A default rule finds each connect notice | MET | crates/mu-core/src/world/types/tinymux.toml:74 — "pattern = '''^[^,:="“”\\[\\]]{1,64} has (?:(?:re\|dis)?connected\|partially disconnected)\\.$'''"; crates/mu-core/src/world/types/evennia.toml:58 — "has (?:entered the game\|left the game(?: \\([^)]*\\))?)\\.$'''"; crates/mu-cli/tests/search.rs:1301 — "without(&[0, 1, 2, 3, 4]),"; crates/mu-cli/tests/search.rs:1326 — "assert_eq!(found, [lines[2..].to_vec()]);"; crates/mu-cli/tests/search.rs:1333 — "assert_eq!(ic_lines_of_types(&["tinymux"], keep, &lines).await, [lines]);" |  | 7 |
| A default rule finds the OOC talk of AresMUSH | MET | crates/mu-core/src/world/types/aresmush.toml:54 — "pattern = '^<OOC> '"; crates/mu-core/src/world/types/aresmush.toml:49 — "pattern = '''^(?!<FS3(?:Combat)?> )"; crates/mu-cli/tests/search.rs:1347 — "assert_eq!(found, [lines[1..].to_vec()]);" |  | 7 |
| Built-in types set only quirks and line rules | MET | crates/mu-core/src/world/layer.rs:535 — "struct QuirkIc {"; crates/mu-core/src/world/resolve.rs:140 — "format!("{name} is the name of a built-in type"),"; crates/mu-core/tests/world_config.rs:455 — "assert_eq!(rest, LayerFields::default(), "{}", layer.origin);"; crates/mu-core/tests/world_config.rs:520 — "assert!(error.contains(field), "{error}");"; crates/mu-cli/tests/world_config.rs:2270 — "fails_naming(&config.list(), &["types/tinymux.toml", "tinymux"]);" |  | 7 |
| The tables of a layer | MET | crates/mu-core/src/world/layer.rs:448 — "ic: Option<IcFields>,"; crates/mu-cli/tests/world_config.rs:496 — "has_line(tls, "enabled = true # global.toml");"; crates/mu-cli/tests/world_config.rs:497 — "has_line(tls, &format!("pin = \\"{pin}\\" # games/alpha.toml"));" |  | 7 |
| The line rules of the built-in types | MET | crates/mu-core/src/world/types/aresmush.toml:53 — "[rules.mux-ooc]"; crates/mu-core/src/world/resolve.rs:550 — "if is_built_in(layer) && off.contains(name) {"; crates/mu-cli/tests/world_config.rs:3475 — "assert_eq!(listed, expected, "{text}");"; crates/mu-cli/tests/world_config.rs:3504 — "assert_eq!(first_fields(&out), ["main", "chan-public,main"]);"; crates/mu-core/tests/world_config.rs:478 — "streams.contains(&"main") && rule.get("stop").is_none()," |  | 7 |
| Rules and scripts accumulate | MET | crates/mu-core/src/world/resolve.rs:562 — "if rules[old].0 < check_place {"; crates/mu-core/src/world/resolve.rs:604 — "Some((_, old)) => *old = script,"; crates/mu-cli/tests/world_config.rs:1823 — "assert_eq!(names(&text, "rules"), ["hl-aria", "hl-ooc", "hl-page"]);"; crates/mu-cli/tests/world_config.rs:1863 — "assert_eq!(names(&text, "rules"), ["hl-page"]);"; crates/mu-cli/tests/world_input.rs:461 — "assert_eq!(clean(&input(&config, &["hi"])), "hi?\\n");"; crates/mu-core/src/world/resolve.rs:1173 — "assert_eq!(rule_sources(&world.rules), []);" |  | 7 |
| Disable names rules and scripts apart | MET | crates/mu-core/src/world/resolve.rs:446 — "format!("{name} names no inherited entry of this kind{reason}"),"; crates/mu-cli/tests/world_config.rs:1928 — "assert_eq!(names(&text, "rules"), [] as [&str; 0]);"; crates/mu-cli/tests/world_config.rs:1941 — "fails_naming(&config.list(), &[aria, "disable.scripts", "page"]);" |  | 7 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A value that is no truth value | [{"file":"crates/mu-cli/tests/world_config.rs","test":"an_ic_that_is_no_truth_value"}] | covered | pass | 7 |
| A rule with ic changes no stream | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_ic_changes_no_stream"}] | covered | pass | 7 |
| An ic on a capture | [{"file":"crates/mu-cli/tests/world_config.rs","test":"an_ic_on_a_capture"}] | covered | pass | 7 |
| A rule that comes after the line | [{"file":"crates/mu-cli/tests/search.rs","test":"a_rule_that_comes_after_the_line"}] | covered | pass | 7 |
| A rule of the character before a rule of the game | [{"file":"crates/mu-cli/tests/search.rs","test":"a_rule_of_the_character_before_a_rule_of_the_game"}] | covered | pass | 7 |
| A stop before a rule with ic | [{"file":"crates/mu-cli/tests/search.rs","test":"a_stop_before_a_rule_with_ic"}] | covered | pass | 7 |
| A true value and the answer to a command | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_true_value_and_the_answer_to_a_command"}] | covered | pass | 7 |
| A true value and the text after a login | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_true_value_and_the_text_after_a_login"}] | covered | pass | 7 |
| A true value and an exclude pattern | [{"file":"crates/mu-cli/tests/search.rs","test":"a_true_value_and_an_exclude_pattern"}] | covered | pass | 7 |
| A rule with a stream loads | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_a_stream_loads"}] | covered | pass | 7 |
| An unknown field | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_an_unknown_field"}] | covered | pass | 7 |
| A rule with no action | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_no_action"}] | covered | pass | 7 |
| An action with no pattern | [{"file":"crates/mu-cli/tests/world_config.rs","test":"an_action_with_no_pattern"}] | covered | pass | 7 |
| A field id in a rule | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_field_id_in_a_rule"}] | covered | pass | 7 |
| A rule with only ic loads | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_only_ic_loads"}] | covered | pass | 7 |
| An unknown world | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_an_unknown_world"}] | covered | pass | 7 |
| No rules | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_with_no_rules"}] | covered | pass | 7 |
| A bad name on stderr | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_bad_name_on_stderr"}] | covered | pass | 7 |
| A login screen | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_login_screen"}] | covered | pass | 7 |
| An attempt that ends before the login | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::an_attempt_that_ends_before_the_login"}] | covered | pass | 7 |
| A line with no connect in the journal | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_line_with_no_connect_in_the_journal"}] | covered | pass | 7 |
| The lines after the login | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::the_lines_after_the_login"}] | covered | pass | 7 |
| A second login line | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_second_login_line"}] | covered | pass | 7 |
| A clock that goes back after the connect | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_clock_that_goes_back_after_the_connect"}] | covered | pass | 7 |
| A time of zero | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_login_time_of_zero"}] | covered | pass | 7 |
| The answer to who | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::the_answer_to_who"}] | covered | pass | 7 |
| The answer to a pose | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::the_answer_to_a_pose"}] | covered | pass | 7 |
| A pose after a command | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_pose_after_a_command"}] | covered | pass | 7 |
| A line that mu sends by itself | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_line_that_mu_sends_by_itself"}] | covered | pass | 7 |
| Lines of mu and of a script after a command | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::lines_of_mu_and_of_a_script_after_a_command"}] | covered | pass | 7 |
| An answer time of zero | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::an_answer_time_of_zero"}] | covered | pass | 7 |
| A command to another world | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_command_to_another_world"}] | covered | pass | 7 |
| A world with no scene command | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_world_with_no_scene_command"}] | covered | pass | 7 |
| A clock that goes back | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_clock_that_goes_back"}] | covered | pass | 7 |
| A scene command that comes after the line | [{"file":"crates/mu-cli/tests/search.rs","test":"a_scene_command_that_comes_after_the_line"}] | covered | pass | 7 |
| Marks and words | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::marks_and_words_of_sent_lines"},{"file":"crates/mu-core/src/world/ic.rs","test":"world::ic::tests::marks_and_words_of_a_scene_command"}] | covered | pass | 7 |
| An empty line in a pose and one before a list | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::an_empty_line_in_a_pose"}] | covered | pass | 7 |
| A page between two paragraphs | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_page_between_two_paragraphs"}] | covered | pass | 7 |
| An empty line at the end | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::an_empty_line_at_the_end"}] | covered | pass | 7 |
| A line with another stream | [{"file":"crates/mu-cli/tests/search.rs","test":"a_line_with_another_stream"}] | covered | pass | 7 |
| A line with the stream main and another stream | [{"file":"crates/mu-cli/tests/search.rs","test":"a_line_with_the_stream_main_and_another_stream"}] | covered | pass | 7 |
| A request with no field | [{"file":"crates/mu-cli/tests/search.rs","test":"a_request_with_no_field"}] | covered | pass | 7 |
| The query still applies | [{"file":"crates/mu-cli/tests/search.rs","test":"the_query_still_applies"}] | covered | pass | 7 |
| A pattern drops a line | [{"file":"crates/mu-cli/tests/search.rs","test":"a_pattern_drops_a_line"}] | covered | pass | 7 |
| A line with a color | [{"file":"crates/mu-cli/tests/search.rs","test":"a_line_with_a_color"}] | covered | pass | 7 |
| A pattern that comes after the line | [{"file":"crates/mu-cli/tests/search.rs","test":"a_pattern_that_comes_after_the_line"}] | covered | pass | 7 |
| Each world has its own patterns | [{"file":"crates/mu-cli/tests/search.rs","test":"each_world_has_its_own_patterns"}] | covered | pass | 7 |
| A world that the configuration no longer has | [{"file":"crates/mu-cli/tests/search.rs","test":"a_world_that_the_configuration_no_longer_has"}] | covered | pass | 7 |
| A pattern sees only the first KiB | [{"file":"crates/mu-cli/tests/search.rs","test":"a_pattern_sees_only_the_first_kib"}] | covered | pass | 7 |
| A pattern that backtracks too much | [{"file":"crates/mu-cli/tests/search.rs","test":"a_pattern_that_backtracks_too_much"}] | covered | pass | 7 |
| A rule that backtracks too much | [{"file":"crates/mu-cli/tests/search.rs","test":"a_rule_that_backtracks_too_much"}] | covered | pass | 7 |
| A search through dropped lines | [{"file":"crates/mu-cli/tests/search.rs","test":"a_search_through_dropped_lines"}] | covered | pass | 7 |
| A call that passes the limit | [{"file":"crates/mu-core/src/rules.rs","test":"rules::tests::a_call_that_passes_the_limit"}] | covered | pass | 7 |
| A slow pattern is off for the rest of the call | [{"file":"crates/mu-core/src/rules.rs","test":"rules::tests::a_slow_pattern_is_off_for_the_rest_of_the_call"}] | covered | pass | 7 |
| A match outside the lock | [{"file":"crates/mu-core/src/journal.rs","test":"journal::tests::a_match_outside_the_lock"},{"file":"crates/mu-core/src/journal/file.rs","test":"journal::file::tests::a_match_outside_the_lock"}] | covered | pass | 7 |
| A pattern of a rule counts too | [{"file":"crates/mu-core/src/rules.rs","test":"rules::tests::a_pattern_of_a_rule_counts_too"}] | covered | pass | 7 |
| The edges of the times | [{"file":"crates/mu-cli/tests/world_config.rs","test":"the_edges_of_the_ic_times"}] | covered | pass | 7 |
| The default times | [{"file":"crates/mu-cli/tests/world_config.rs","test":"the_default_ic_times"}] | covered | pass | 7 |
| A field that the table ic does not have | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_field_that_ic_does_not_have"}] | covered | pass | 7 |
| The edges of a scene command | [{"file":"crates/mu-cli/tests/world_config.rs","test":"the_edges_of_a_scene_command"}] | covered | pass | 7 |
| The edges of the list of a layer | [{"file":"crates/mu-cli/tests/world_config.rs","test":"the_edges_of_the_scene_commands"}] | covered | pass | 7 |
| A game adds a scene command | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_game_adds_a_scene_command"}] | covered | pass | 7 |
| An empty list removes nothing | [{"file":"crates/mu-cli/tests/world_config.rs","test":"an_empty_list_removes_no_scene_command"}] | covered | pass | 7 |
| No layer sets a scene command | [{"file":"crates/mu-cli/tests/world_config.rs","test":"no_layer_sets_a_scene_command"}] | covered | pass | 7 |
| The scene commands of each type | [{"file":"crates/mu-cli/tests/world_config.rs","test":"the_scene_commands_of_each_built_in_type"}] | covered | pass | 7 |
| The connect notices of each server | [{"file":"crates/mu-cli/tests/search.rs","test":"the_connect_notices_of_each_server"}] | covered | pass | 7 |
| A pose with the words of a notice | [{"file":"crates/mu-cli/tests/search.rs","test":"a_pose_with_the_words_of_a_notice"}] | covered | pass | 7 |
| The edges of the name of a notice | [{"file":"crates/mu-cli/tests/search.rs","test":"the_edges_of_the_name_of_a_notice"}] | covered | pass | 7 |
| A world that keeps the connect notices | [{"file":"crates/mu-cli/tests/search.rs","test":"a_world_that_keeps_the_connect_notices"}] | covered | pass | 7 |
| The marks of a room | [{"file":"crates/mu-cli/tests/search.rs","test":"the_marks_of_a_room"}] | covered | pass | 7 |
| Each built-in type reads as quirks | [{"file":"crates/mu-core/tests/world_config.rs","test":"built_in_types_hold_only_quirks_rules_and_scripts"},{"file":"crates/mu-core/tests/world_config.rs","test":"quirks_refuse_other_fields"}] | covered | pass | 7 |
| A global preference is not hidden by a type | [{"file":"crates/mu-cli/tests/world_config.rs","test":"global_preference_is_not_hidden_by_a_type"}] | covered | pass | 7 |
| A user type with a built-in name | [{"file":"crates/mu-cli/tests/world_config.rs","test":"user_type_with_a_built_in_name"}] | covered | pass | 7 |
| A built-in type sets no time of the table ic | [{"file":"crates/mu-core/tests/world_config.rs","test":"a_built_in_type_sets_no_ic_time"}] | covered | pass | 7 |
| A pin from the game and TLS from the global layer | [{"file":"crates/mu-cli/tests/world_config.rs","test":"pin_from_the_game_and_tls_from_the_global_layer"}] | covered | pass | 7 |
| The rules of each type | [{"file":"crates/mu-cli/tests/world_config.rs","test":"the_rules_of_each_type"}] | covered | pass | 7 |
| A rule off for each world | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_off_for_each_world"}] | covered | pass | 7 |
| A rule of the user with the id of a default | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_of_the_user_with_the_id_of_a_default"}] | covered | pass | 7 |
| A rule of the user with stop | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_of_the_user_with_stop"}] | covered | pass | 7 |
| Entries from each layer | [{"file":"crates/mu-cli/tests/world_config.rs","test":"entries_from_each_layer"}] | covered | pass | 7 |
| A layer disables an inherited rule | [{"file":"crates/mu-cli/tests/world_config.rs","test":"layer_disables_an_inherited_rule"}] | covered | pass | 7 |
| A layer replaces an inherited rule | [{"file":"crates/mu-cli/tests/world_config.rs","test":"layer_replaces_an_inherited_rule"}] | covered | pass | 7 |
| An entry with no id | [{"file":"crates/mu-cli/tests/world_config.rs","test":"entry_with_no_id"}] | covered | pass | 7 |
| A disable with no target | [{"file":"crates/mu-cli/tests/world_config.rs","test":"disable_with_no_target"}] | covered | pass | 7 |
| A layer disables an inherited script | [{"file":"crates/mu-cli/tests/world_input.rs","test":"a_layer_disables_an_inherited_script"}] | covered | pass | 7 |
| A layer replaces an inherited script | [{"file":"crates/mu-cli/tests/world_input.rs","test":"a_layer_replaces_an_inherited_script"}] | covered | pass | 7 |
| A rule of global.toml with the id of a built-in rule | [{"file":"crates/mu-core/src/world/resolve.rs","test":"world::resolve::tests::a_global_rule_replaces_a_built_in_rule"}] | covered | pass | 7 |
| A game disables a rule that two layers hold | [{"file":"crates/mu-core/src/world/resolve.rs","test":"world::resolve::tests::a_game_disables_a_rule_of_two_layers"}] | covered | pass | 7 |
| A disable of the rule keeps the script | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_disable_of_the_rule_keeps_the_script"}] | covered | pass | 7 |
| An id of the other kind | [{"file":"crates/mu-cli/tests/world_config.rs","test":"an_id_of_the_other_kind"}] | covered | pass | 7 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/ic_times|ic_does_not_have|scene_command/)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/scene_command/)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/marks_and_words/)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::tests::a_change_of_each_ic_field_is_live)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/only_ic|an_ic_|with_ic/)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/rules::tests/)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/a_search_for_every_event/)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/^ic::tests/)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/each_way_to_search|has_a_limit/)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(/a_rule_|a_stop_before|a_true_value/)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_scene_command_that_comes_after_the_line)'` (round 7)
- exit 0: `cargo run -p mu-core --release --locked --example ic_search_cost -- target/ic-search-cost` (round 7)
- exit 0: `cargo nextest run -p mu-cli -p mu-core --test world_config --locked -E 'test(/scene_commands_of_each|sets_no_ic_time/)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli -p mu-core --test search --test world_config --locked` (round 7)
- exit 0: `mise run lint:changes` (round 7)
- exit 0: `mise run check` (round 7)
- exit 0: `mise run docs:check` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_ic_that_is_no_truth_value)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_ic_changes_no_stream)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_ic_on_a_capture)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_rule_that_comes_after_the_line)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_rule_of_the_character_before_a_rule_of_the_game)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_stop_before_a_rule_with_ic)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_true_value_and_the_answer_to_a_command)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_true_value_and_the_text_after_a_login)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_true_value_and_an_exclude_pattern)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_a_stream_loads)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_an_unknown_field)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_no_action)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_action_with_no_pattern)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_field_id_in_a_rule)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_only_ic_loads)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_an_unknown_world)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_with_no_rules)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_bad_name_on_stderr)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_login_screen)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::an_attempt_that_ends_before_the_login)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_line_with_no_connect_in_the_journal)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::the_lines_after_the_login)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_second_login_line)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_clock_that_goes_back_after_the_connect)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_login_time_of_zero)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::the_answer_to_who)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::the_answer_to_a_pose)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_pose_after_a_command)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_line_that_mu_sends_by_itself)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::lines_of_mu_and_of_a_script_after_a_command)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::an_answer_time_of_zero)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_command_to_another_world)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_world_with_no_scene_command)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_clock_that_goes_back)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_scene_command_that_comes_after_the_line)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::marks_and_words_of_sent_lines)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::ic::tests::marks_and_words_of_a_scene_command)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::an_empty_line_in_a_pose)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_page_between_two_paragraphs)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::an_empty_line_at_the_end)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_with_another_stream)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_with_the_stream_main_and_another_stream)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_request_with_no_field)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_query_still_applies)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_drops_a_line)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_with_a_color)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_that_comes_after_the_line)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=each_world_has_its_own_patterns)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_world_that_the_configuration_no_longer_has)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_sees_only_the_first_kib)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_that_backtracks_too_much)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_rule_that_backtracks_too_much)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_search_through_dropped_lines)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_call_that_passes_the_limit)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_pattern_is_off_for_the_rest_of_the_call)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::file::tests::a_match_outside_the_lock) + test(=journal::tests::a_match_outside_the_lock)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_pattern_of_a_rule_counts_too)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_ic_times)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_default_ic_times)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_field_that_ic_does_not_have)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_a_scene_command)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_scene_commands)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_game_adds_a_scene_command)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_empty_list_removes_no_scene_command)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=no_layer_sets_a_scene_command)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_scene_commands_of_each_built_in_type)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_connect_notices_of_each_server)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pose_with_the_words_of_a_notice)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_edges_of_the_name_of_a_notice)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_world_that_keeps_the_connect_notices)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_marks_of_a_room)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=built_in_types_hold_only_quirks_rules_and_scripts)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=quirks_refuse_other_fields)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=global_preference_is_not_hidden_by_a_type)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=user_type_with_a_built_in_name)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=a_built_in_type_sets_no_ic_time)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pin_from_the_game_and_tls_from_the_global_layer)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_rules_of_each_type)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_off_for_each_world)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_of_the_user_with_the_id_of_a_default)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_of_the_user_with_stop)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=entries_from_each_layer)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=layer_disables_an_inherited_rule)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=layer_replaces_an_inherited_rule)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=entry_with_no_id)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=disable_with_no_target)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_layer_disables_an_inherited_script)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_layer_replaces_an_inherited_script)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::resolve::tests::a_global_rule_replaces_a_built_in_rule)'` (round 7)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::resolve::tests::a_game_disables_a_rule_of_two_layers)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_disable_of_the_rule_keeps_the_script)'` (round 7)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_id_of_the_other_kind)'` (round 7)

## Dropped

None.

## Lens notes

- verify: The test a_rule_with_ic_changes_no_stream reads only the first field of stdout, which is the stream. It does not show that a rule with only ic runs no match when a line comes. The code does that in RuleState::route_with through keeps_streams (crates/mu-core/src/rules.rs:522), and no scenario asks for it.
- verify: The wait of change_alpha in crates/mu-cli/tests/search.rs holds: the session publishes the new settings in apply_open before it records SETTINGS_APPLIED, and SearchLines reads the published settings.
- verify: Each read check of tasks 1.1, 5.4, 7.1, 7.2, 7.3 and 7.4 holds. The guide of the client does not name the empty lines itself, but it names the other lines and links to the full list.
- verify: The item of Not covered about a clock that goes back while lines come names only a sent line as the thing that no longer counts. The same early end of the read in crates/mu-core/src/ic.rs line 393 also hides a connect or a login line: with login_ms 2000, a connect at 5000 ms, a line at 0 ms and a line at 2500 ms, the last line is IC. The input is listed, so no grade changes. The item could name the connect and the login line too.
- verify: The scenarios of the login, of the answers (but one) and of the empty lines run at the drop test and search_dropping in mu-core, not through SearchLines. The way of the values from the configuration to SearchLines is proved on the built binary by a_scene_command_that_comes_after_the_line, by the tests with ic.login_ms = 0 and by the tests of the rules with ic.
- verify: The waits of the changed tests hold: change_alpha waits for the event of the applied settings, which the session records after it publishes them, and session.line reads the event from the journal of the server that the search then reads.
- verify: the_rules_of_each_type asserts the exact list of the rules of each type, and the source of mux-page, mux-channel and mux-connect. It does not assert the source of mux-ooc. That rule has the layer and the code path of the other three rules of aresmush, so no change was found that breaks its source alone and passes the tests.
- verify: Decisions D5 and D7 hold in the code that this batch read. The read checks of tasks.md belong to batch 1, and the window and the search belong to the other batches.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["specs/line-search/spec.md","Requirement: The text of a login is not IC"],"if it came between a disconnect of its world, or the start of its journal, and the next connect"] | resolved | resolved in round 4 from fixed ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  | severity? should-fix 0.63 | D2 keeps the login screen of an attempt that dropped before its login as IC, because the next connect or disconnect after it is a disconnect. The requirement takes that line out, because it lies between a disconnect and the next connect. |
| R-2 | 1 | 4 | blocker | deviates-design | unmet-requirement | ["artifact",["specs/line-search/spec.md","Requirement: The text of a login is not IC"],"A line of the game SHALL NOT be an IC line if it came between a disconnect of its world, or the start of its journal, and the next connect."] | resolved | resolved in round 4 from fixed ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  | scope? in-change 0.66; severity? should-fix 0.60 | The login screen of an attempt that ends before the login is IC under D2. The session records its lines and then a second disconnect, so the next connect or disconnect after them is a disconnect. The requirement says that they are not IC, because they lie between a disconnect and the next connect. The same rule gives IC for a login screen whose connect is not in the journal yet. No scenario and no item of Not covered names either case. |
| R-3 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Choices that the owner notices"],"A login screen is never IC, also with `login_ms = 0`."] | resolved | resolved in round 4 from fixed ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | The plan says that a login screen always comes before the connect event. For a world with no stored login the session records the connect at once, so the screen comes after it, and with login_ms = 0 the screen is IC. |
| R-4 | 1 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Risks / Trade-offs"],"so a page of 100 lines reads about 75,000 rows more in the worst case"] | resolved | resolved in round 4 from fixed ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | The worst case of the window reads is not 75,000 rows. A page can have 200 lines, and each line that the window drops also starts a window, up to 20,000 lines in one call. No decision counts these rows against the limit of the call. |
| R-5 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Migration Plan"],"An older build that reads the new configuration refuses the table `ic`, as it refuses each unknown field."] | resolved | resolved in round 4 from fixed ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | The migration plan says that an older build refuses the table ic, but it gives no step to go back. An older build also refuses a rule that has ic beside another action, and a bad configuration stops the start of the server. |
| R-6 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["proposal.md","Choices that the owner notices"],"A login screen counts up to 500 events before its connect."] | resolved | resolved in round 4 from fixed ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | No task tests the limit of 500 events after a line. Task 4.5 gives the property test of I2 only small pages and steps, and names no journal that is longer than the limit. A verdict that uses each row that the window happens to hold passes, although a search from the newest line then finds a connect that a search from the oldest line does not. |
| R-7 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/line-search/spec.md","Requirement: The answer to a command is not IC"],"after the last line that the player sent to that world SHALL NOT be an IC line, unless that sent line is a scene command"] | resolved | resolved in round 4 from fixed ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | No planned test has the events of a second world among the events of a window. The requirement counts only a line sent to the same world. The journal in memory also counts each row of another world against the step, and the journal file does not, so a window can end earlier in memory. |
| R-8 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/line-search/spec.md","Requirement: The answer to a command is not IC"],"A line that mu or a script sent SHALL NOT count."] | resolved | resolved in round 4 from fixed ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | The scenario for a line that mu sends has no line of the player before it. A build that keeps the line of mu as the last sent line, and then finds no answer, passes the scenario. It then gives the answer to `who` as IC when an anti-idle command or a line of a script follows `who`. No scenario has a line of a script. |
| R-9 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Choices that the owner notices"],"The value 0 turns its time off."] | resolved | resolved in round 4 from fixed ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | No scenario and no task tests a search with `ic.answer_ms = 0`. The proposal says that 0 turns the time off, and only `login_ms` has a scenario for it. The line can have the same time as the sent line, and a clock that goes back also gives the time 0, so `0 < 0` is the edge. |
| R-10 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/line-rules/spec.md","Requirement: The first rule with ic that matches decides"],"`ic = true` SHALL change nothing else that says that a line is not IC."] | resolved | resolved in round 4 from fixed ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | The one scenario for the limit of `ic = true` uses an exclude pattern, which runs before the rules. A drop test that keeps a line at once on `ic = true` and asks no window passes it, and brings back the login text and the answers. |
| R-11 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/world-config/spec.md","Requirement: A default rule finds each connect notice"],"The name SHALL be 1 to 64 characters with no `,`, `:`, `=`,"] | resolved | resolved in round 4 from fixed ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | No scenario and no task tests the limits of the name in `mux-connect`: 1 to 64 characters, and eight characters that it cannot hold. Each notice in the scenarios has the name `Bob`, so a rule with no limit passes. |
| R-12 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["tasks.md","6. The built-in types"],"Make sure that each built-in rule keeps the line in `main`. Verify with `cargo nextest run -p mu-cli --test search --test world_config --locked`."] | resolved | resolved in round 4 from fixed ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | Task 6.2 asks that each built-in rule keeps the line in `main`, but its command runs only tests of `mu-cli`. The proof is `the_built_in_rules_keep_main` in `mu-core`. That test asks for a `stream` with `main` in each rule, so it fails for `mux-connect` and `mux-ooc`, which set no stream, although the line stays in `main`. |
| R-13 | 1 | 4 | should-fix | in-change | drift | ["artifact",["design.md","D2: A window holds the events around the line as small rows"],"a line of `main` with text, an empty line of `main`, or another event"] | resolved | resolved in round 4 from fixed ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | The window of D2 must decide again which line has the one stream main, a rule that SearchRequest::takes holds inline; the design names no shared predicate. |
| R-14 | 1 | 4 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"The checks of the table follow `check_name_commands` and `check_quote_numbers` in `crates/mu-core/src/world/check.rs`."] | resolved | resolved in round 4 from fixed ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | The ic.commands checks have the same limits as names.commands (32 items, 1 to 32 characters), but the design says to follow those checks, not to call them. |
| R-15 | 1 | 4 | suggestion | in-change |  | ["artifact",["specs/line-search/spec.md","Requirement: The text of a login is not IC"],"A line that came less than `ic.login_ms` milliseconds after the last connect, or after the last login line, SHALL NOT be an IC line either."] | resolved | resolved in round 4 from fixed ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | No scenario and no item of Not covered says what holds for a line whose clock is before the clock of the last connect or login line. The requirement for a sent line gives that time as 0, and the one for a login does not. |
| R-16 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","D4: `Rules::ic` gives the rules that decide, as `Rules::styles` does"],"`Rules::ic` gives each rule with `ic`, and each rule with `stop` before the last one of them"] | resolved | resolved in round 4 from fixed ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | Rules::ic repeats the cut and filter of Rules::styles; only the test for the action differs. |
| R-17 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"The checks of the table follow `check_name_commands` and `check_quote_numbers`"] | resolved | resolved in round 4 from fixed ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | The 0 to 10000 checks of ic.answer_ms and ic.login_ms would repeat the range loop of check_quote_numbers. |
| R-18 | 4 | 5 | blocker | in-change | unmet-requirement | ["path","crates/mu-core/src/world/types/aresmush.toml",49] | resolved | resolved in round 5 from fixed ac95e5d5bce2e2a2091fa990663a99ae6716395b | 4 |  | severity? should-fix 0.68 | The rule `mux-connect` of `aresmush` also matches a line that starts with `<FS3> ` or `<FS3Combat> `, because its name class allows `<`, `>` and spaces. For `<FS3> Bob has connected.` it sets `ic = false`, so the search drops the line. The requirement says that no rule of the type sets `ic` for such a line. |
| R-19 | 4 | 5 | should-fix | in-change | wrong-behaviour | ["path","docs/src/content/docs/guides/configuration.md",690] | resolved | resolved in round 5 from fixed ac95e5d5bce2e2a2091fa990663a99ae6716395b | 4 |  |  | The configuration guide says that the login screen is not IC with login_ms = 0. For a world with no stored login, the session records the connect before the screen, so its login screen is IC with that value. |
| R-20 | 4 | 5 | should-fix | in-change | drift | ["artifact",["design.md","D2: A window holds the events around the line as small rows"],"With no such event before the line, the next one decides: before a connect, the line is text of a login."] | resolved | resolved in round 5 from fixed ac95e5d5bce2e2a2091fa990663a99ae6716395b | 4 |  |  | D2 says that with no connect or disconnect before a line, the next one of them decides. The code reads past a disconnect and takes the line out if any connect follows within the 500 rows. For a line, a disconnect and a connect at the start of a journal, D2 gives no login screen and the code gives one. The code follows the requirement (before the first connect in the journal), so the sentence of D2 is wrong. |
| R-21 | 4 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A match outside the lock"] | resolved | resolved in round 5 from fixed ac95e5d5bce2e2a2091fa990663a99ae6716395b | 4 |  |  | covered row 'A match outside the lock' has no verification run |
| R-22 | 4 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A rule of global.toml with the id of a built-in rule"] | resolved | resolved in round 5 from fixed ac95e5d5bce2e2a2091fa990663a99ae6716395b | 4 |  |  | covered row 'A rule of global.toml with the id of a built-in rule' has no verification run |
| R-23 | 4 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A game disables a rule that two layers hold"] | resolved | resolved in round 5 from fixed ac95e5d5bce2e2a2091fa990663a99ae6716395b | 4 |  |  | covered row 'A game disables a rule that two layers hold' has no verification run |
| R-24 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A default rule finds the OOC talk of AresMUSH"] | resolved | resolved in round 5 from fixed ac95e5d5bce2e2a2091fa990663a99ae6716395b | 4 |  |  | the requirement 'A default rule finds the OOC talk of AresMUSH' is PARTIAL: The code breaks the sentence "No rule of the type SHALL set `ic` for a line that starts with `<FS3> ` or `<FS3Combat> `." For the line `<FS3> Bob has connected.` the rule `mux-connect` of the type matches with the name `<FS3> Bob` and sets `ic = false`, so the line is no IC line. The rule `mux-ooc` and the scenario hold. See ver-1. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Changed-20261230-194112.939.yaml | fdd349ae5917138f31c3c09bd6b56efb04e38a67 | sha256:19094b5fd60345c5b99c7003c248a36448316bd5b24e31d38b318db39d76c65d |
| crates/mu-cli/src/world.rs | e6bb5e2f9c1d3dddf379331030e90daf45565eba | sha256:4ffad68d741df0ac347e43ea91c8932a7294e83f8c54f6967efef0571a3fb1a9 |
| crates/mu-cli/tests/search.rs | a3de5bf925dfaefd26ae6c3fc7f68c2c9f64d684 | sha256:4f14bb9b91b772e5a6f3889335ece7d2f915e48b533eeb4b22723f4ebe2676b9 |
| crates/mu-cli/tests/world_config.rs | 4c69e4420f32ac44712db816c42a8559a5819ed5 | sha256:faaaac9a9c58645e879016decfdcf2509bda8b5830c1324c5782f18a7115ba58 |
| crates/mu-config/src/pattern.rs | 15c381b044ceecb9c96168780f5b8da5b31337b9 | sha256:da2b2cc72fafbda1f50a747dc367c44d5d933061ef3f90ce8a86a34fddf5f735 |
| crates/mu-core/examples/ic_search_cost.rs | fcddda10c1bc674ec351da5386b70bd43ad2f6ee | sha256:5c6322117a40f6e95b00ec51733bb6b67df868b3a2ded174fed29eb2c7421ec4 |
| crates/mu-core/src/ic.rs | 9ff5d8710d31070b82defadfc85d765ba2b42289 | sha256:5a50b569f67fb3021677580d01fa600d57c85b4727b9d67f958df2d0b7402815 |
| crates/mu-core/src/journal.rs | 987704317058c0279ca394a81e2e42e52a670faa | sha256:fda7186d4f9cd8d652a40427f68f5dedfe9fc854accaf375fee6ae2838bbf3cf |
| crates/mu-core/src/journal/contract.rs | c287580ce46def18f82ab7953fc80990b9fa5a03 | sha256:ab3f907873c007c24268085abb585bfd2de3391cab2358e4b2a1313163902cf5 |
| crates/mu-core/src/journal/file.rs | d8e1311e25f6a313dab0cdc1a1436554a0789341 | sha256:c2aadc018661080219f75072e772d764d08cb7af6f9c0768a249ba0f10e748a0 |
| crates/mu-core/src/lib.rs | b1a50f4ac332532a9c82736dcd215c6666c8eb5c | sha256:1ff2d326dd2caa87986c238232afa3b69e0a68cbab9a97fbc2a349b2d359c33d |
| crates/mu-core/src/portal.rs | a74f9b6d6a2df02eb0753b4bbe0b5d4377945267 | sha256:36ba89a9fbbf5f56341d08c12b637da856b47ea5d99ddbdd5457e7e218c4098a |
| crates/mu-core/src/rules.rs | 3bd67b32c66a03603a3191503611f321686e5289 | sha256:831cd4999ba0029439ede966e9df63291510aa5823beab86ab765196a494bbf6 |
| crates/mu-core/src/session.rs | 83c16f9e1b447145517ac82672bb2651fdaedfdf | sha256:d7a3e3471f2823ff6abce01b3d9f4b5d8471aad421a73790ffadcfd60776552d |
| crates/mu-core/src/world/check.rs | 0ba78af22598102b906a1f4218319b4b64136ded | sha256:7bbe81fe04d4abb865ff5490b021130fc038cc247cea2d26e9b2f1da5d6efc3f |
| crates/mu-core/src/world/ic.rs | b7de1205527c6f14cc49b2205d5afb56cd709e61 | sha256:c024d8d5955320e458ea4987bc0fb3ece003ef27c1a848d8dfaaafc37bb223dd |
| crates/mu-core/src/world/layer.rs | db232681b19527710304116f0a563616f3fe0ca2 | sha256:0db9a21707cf1cc564f7765b8adf038bc57b58857223dc6e9633a15bada84187 |
| crates/mu-core/src/world/mod.rs | 1c18e66301dd1b3a2e8cc77b61a72c13e5110a03 | sha256:8c82f3604cac5e8b579430a24c4c2fff632f26ec69160077f6a3fcc8f61979fc |
| crates/mu-core/src/world/resolve.rs | 7ac9473650a62b48d0c1948923bed8c37014d295 | sha256:7ff8d635c391174e28de1622415f155350f5bf7a875d79a11a3bf3ef3b4e2a72 |
| crates/mu-core/src/world/types/aresmush.toml | 4868cf250d555b5e46b0051b4c415a7cfc108092 | sha256:bc791cbed37956b0519759a7d7f740f79fe9dc551b931cb091d7bea7293fa7f6 |
| crates/mu-core/src/world/types/evennia.toml | e215387f8f4e36380996eb1e0da5c3c02bc9897a | sha256:2d6b974ede438e39415a85205b67c7b9bd2ac9cb62233f19bd2e540402cf5630 |
| crates/mu-core/src/world/types/pennmush.toml | 90e8c28b0c86bd36c5ea184e73cd5e1384583608 | sha256:474a41b8e1f5f5a59aa4e03af20d4734fcaa81508620adb1fa984816b6124313 |
| crates/mu-core/src/world/types/tinymux.toml | c1cf312a39179080745e69408dbf60c1eea6e95b | sha256:16219ac81cb445bcdf8382aa4aa1433867d72aff0d656ba29cfc24a0c878e366 |
| crates/mu-core/tests/world_config.rs | 41b8269ba1f44b31eae79475a346f135fb22ca43 | sha256:bf3ff2812f607f9c2e509116cbb0ffc4f37579e764aab2a92f4585727db3d85d |
| crates/mu-model/src/edge.rs | 9464121d65fb825dcf7c032ac583caa426d90875 | sha256:1857f955afe62d433621b14d8137699f6ec1ffbd31558a8e56fc2e47d39717c8 |
| crates/mu-proto/proto/mu/v1/portal.proto | dcd3f6accabd283a764cb7b43706a49f5911c2cf | sha256:7b6377de24f8657215682c94cb4521a0dc8039876ceae3806dec6c3145673a18 |
| crates/mu-server/src/service.rs | ed105c5ce4d53d089248d3c6b6c8533a2862ed9a | sha256:7c01a2fa183bfd7e104caef3c0cc1bbb5007dc2c0d5c6aabce6400182eff4fc6 |
| docs/src/content/docs/architecture/server-and-clients.mdx | 842eb5d2a3c99172732b1681f4ba21689c2e5089 | sha256:9a5e7bf1ff6c184a9c55e7f141ef5f8bd884ccaf39ec1ab926338d23904938da |
| docs/src/content/docs/decisions/journal-storage.md | 0402da205462585ce50957e61814c9b2c3dfd748 | sha256:de09728f6751761924044e48561bb6cdeeb1f685b3bbd3afecbc660ad3967262 |
| docs/src/content/docs/decisions/telemetry.md | 9565e38c402b24583f98a5240da4f830d49c66c0 | sha256:27b6c6f499fd4f8743e5334fb10be1b95aaa62aa2b196d89b1d33730cbb3f467 |
| docs/src/content/docs/decisions/world-type-profiles.md | 3501dd9ce25933f99c11732bf237a0cc102499ea | sha256:9b9f53802fb7b19c1ce78f05932eac7ef4dcc6ce04e0696477181559d126b8c2 |
| docs/src/content/docs/games/aresmush.md | 36327001252bb6736a7e0f1a2b59d8be39a869f1 | sha256:446711f9e6e0d6acf95e026e21da73efcd44d72bbf025708a2439dde1c734605 |
| docs/src/content/docs/games/evennia.md | d880c325ce9a51667828976d17481e10be74be67 | sha256:c7fe63e49a3a3ed8f5d0ea7bb831f6f9bae12b90e9c48b655979ae871ce9e203 |
| docs/src/content/docs/games/tinymux.md | a962f4b0034a5d14262f4032b19dcfaa8ee69485 | sha256:060ddafb993d425e9d4060d39b2336e547a67b4d92336c00eb35a3bf48f2e5ec |
| docs/src/content/docs/glossary.md | 87289b573374dc7fa35aaa9683f910213b5b6f1d | sha256:f306527c748f4e384c1d8f52ef0a1e8ea7dc5f06f1e9485b1d4135631c54bbce |
| docs/src/content/docs/guides/client.md | 93d7f5ed8484ce6d7af04e8daf29d8230b200fe2 | sha256:de0a412b0b39c48dd0be733233e1dfdc5ec3c349aaffcb51aadd2b07f50151e0 |
| docs/src/content/docs/guides/configuration.md | 161dc714aabcb924a7793baeef583483ca4a8c49 | sha256:dd6c70c223fae9cce62a2ad62d55dbc0bdcbbccf35d38814bbade1afba6d2c8a |
| openspec/changes/ic-lines/.openspec.yaml | 8e6b5c131a343fcb2783a83c5e2e777ab7b08f17 |  |
| openspec/changes/ic-lines/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/ic-lines/design.md | 7ba47a63fd1300cf0d1411c7d26951b395a41fef |  |
| openspec/changes/ic-lines/explore.md | cd9be534cbdb5c7eec77d01806db844d3882b52c |  |
| openspec/changes/ic-lines/proposal.md | f0e23214eef36a706cd4b7637baa6fec8a9dd606 |  |
| openspec/changes/ic-lines/specs/line-rules/spec.md | 1b42226ee44e33beef0ca566a5065df5672289cd |  |
| openspec/changes/ic-lines/specs/line-search/spec.md | 0ca876aead6d8750318cbfb4297010a3029fe6ab |  |
| openspec/changes/ic-lines/specs/world-config/spec.md | 774b2bc2ca8e2cf0ccd50ea189bff6d0a3689493 |  |
| openspec/changes/ic-lines/tasks.md | sha256:54edd60f96c34c2ccec1f397590a1caceb2ae942d76068ec29b4d4128ef13764 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-31)

Verdict approve at head 34411732d8cb0e9c9048afc10194c9e6f2b23ec8.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
