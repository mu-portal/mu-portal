---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-31T01:56:42+00:00
head: 6448d361c56db97bc941d793b7988849c5024f96
round: 4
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
| R-18 | verify | blocker | in-change | The rule `mux-connect` of `aresmush` also matches a line that starts with `<FS3> ` or `<FS3Combat> `, because its name class allows `<`, `>` and spaces. For `<FS3> Bob has connected.` it sets `ic = false`, so the search drops the line. The requirement says that no rule of the type sets `ic` for such a line. | crates/mu-core/src/world/types/aresmush.toml:49 — "pattern = '''^[^,:="“”\\[\\]]{1,64} has (?:dis)?connected(?: here)?\\.$'''" | Start the pattern of `mux-connect` in `aresmush.toml` with `^(?!<FS3(?:Combat)?> )`, and add the lines `<FS3> Bob has connected.` and `<FS3Combat> Bob has disconnected.` to the kept lines of `the_marks_of_a_room`. If the owner wants the rule to stay as it is, limit the sentence of the requirement to the rule `mux-ooc`. |  | severity? should-fix 0.68 | unmet-requirement |
| R-24 | verify | blocker | in-change | the requirement 'A default rule finds the OOC talk of AresMUSH' is PARTIAL: The code breaks the sentence "No rule of the type SHALL set `ic` for a line that starts with `<FS3> ` or `<FS3Combat> `." For the line `<FS3> Bob has connected.` the rule `mux-connect` of the type matches with the name `<FS3> Bob` and sets `ic = false`, so the line is no IC line. The rule `mux-ooc` and the scenario hold. See ver-1. | review > requirement — "A default rule finds the OOC talk of AresMUSH" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-19 | verify | should-fix | in-change | The configuration guide says that the login screen is not IC with login_ms = 0. For a world with no stored login, the session records the connect before the screen, so its login screen is IC with that value. | docs/src/content/docs/guides/configuration.md:690 — "With 0, no time counts, but the login screen is still not IC" | In the row of login_ms, limit the sentence to a world with a stored login, and say that only login_ms takes the login screen out for a world with no stored login. |  |  | wrong-behaviour |
| R-20 | verify | should-fix | in-change | D2 says that with no connect or disconnect before a line, the next one of them decides. The code reads past a disconnect and takes the line out if any connect follows within the 500 rows. For a line, a disconnect and a connect at the start of a journal, D2 gives no login screen and the code gives one. The code follows the requirement (before the first connect in the journal), so the sentence of D2 is wrong. | design.md > D2: A window holds the events around the line as small rows — "With no such event before the line, the next one decides: before a connect, the line is text of a login." | Change the sentence of D2: with no connect and no disconnect before the line, the line is text of a login if a connect comes within the 500 rows after it, also behind a disconnect. Keep the code and the test the_first_attempts_of_a_world. |  |  | drift |
| R-21 | verify | should-fix | in-change | covered row 'A match outside the lock' has no verification run | review > not-run — "A match outside the lock" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-22 | verify | should-fix | in-change | covered row 'A rule of global.toml with the id of a built-in rule' has no verification run | review > not-run — "A rule of global.toml with the id of a built-in rule" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-23 | verify | should-fix | in-change | covered row 'A game disables a rule that two layers hold' has no verification run | review > not-run — "A game disables a rule that two layers hold" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |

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

## Judge

judge: 6 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The field ic of a rule is true or false | MET | crates/mu-core/src/rules.rs:205 — ".ok_or_else(\|\| field_error(name, field, "must be true or false"))"; crates/mu-core/src/rules.rs:282 — "self.streams.is_empty() && !self.stop"; crates/mu-cli/tests/world_config.rs:2395 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "ic"]);"; crates/mu-cli/tests/world_config.rs:2401 — "assert_eq!(fields(&rules, &["-----"]), ["main"]);" |  | 4 |
| A rule with ic takes no until | MET | crates/mu-core/src/rules.rs:259 — "return Err(field_error(name, "ic", "does not go with until"));"; crates/mu-cli/tests/world_config.rs:2409 — "&["games/alpha.toml", "rules.chan.ic", "until"]," |  | 4 |
| The first rule with ic that matches decides | MET | crates/mu-core/src/rules.rs:880 — ".find(\|rule\| hit(&rule.subject, &rule.pattern))"; crates/mu-core/src/rules.rs:412 — ".filter(\|rule\| rule.stop \|\| acts(rule))"; crates/mu-core/src/rules.rs:845 — "&& !self.window.is_login_or_answer(&mut call.reader, event)?;"; crates/mu-cli/tests/search.rs:1193 — "(vec!["Bob waves.", "-----"], vec!["Bob waves."])"; crates/mu-cli/tests/search.rs:1201 — "assert_eq!(ic_lines_with_ooc(dice, &lines).await, ["<OOC> Bob rolls 7"]);"; crates/mu-cli/tests/search.rs:1208 — "assert_eq!(ic_lines_with_ooc(keep, &lines).await, ["<OOC> Bob says hi"]);"; crates/mu-cli/tests/search.rs:1214 — "assert_eq!(ic_lines(&global, &["<OOC> hi"]).await, [""; 0]);"; crates/mu-core/src/ic.rs:639 — "assert_eq!(ic_lines(&events, &settings), [""; 0]);"; crates/mu-core/src/ic.rs:743 — "assert_eq!(ic_lines(&events, &settings), [""; 0]);" |  | 4 |
| A rule is a match part and actions | MET | crates/mu-core/src/rules.rs:43 — "const ACTIONS: &[&str] = &["stream", "stop", "style", "ic"];"; crates/mu-core/src/rules.rs:229 — "return Err(field_error(name, key, "is not a field of a rule"));"; crates/mu-cli/tests/world_config.rs:2389 — "assert_eq!(table["rules"]["sep"]["ic"].as_bool(), Some(false), "{text}");"; crates/mu-cli/tests/world_config.rs:2416 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "colour"]);"; crates/mu-cli/tests/world_config.rs:2456 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "pattern"]);" |  | 4 |
| `mu world match` shows the streams of each line | MET | crates/mu-cli/src/world.rs:621 — "let _ = writeln!(text, "{}\\t{line}", route.streams);"; crates/mu-cli/src/world.rs:486 — ".ok_or_else(\|\| fail(&format!("{name}: no configured world has this name")))"; crates/mu-cli/tests/world_config.rs:3380 — "assert_eq!(match_lines(&with_rules(NO_DEFAULTS), &["hi"]), "main\\thi\\n");"; crates/mu-cli/tests/world_config.rs:3306 — "assert_eq!(output.status.code(), Some(1), "{}", support::ended(&output));"; crates/mu-cli/tests/world_config.rs:3397 — "(1, Some(0))," |  | 4 |
| A login screen is not IC | MET | crates/mu-core/src/ic.rs:360 — "Some(Mark::Disconnect) => return Ok(true),"; crates/mu-core/src/ic.rs:358 — "None => return Ok(connects),"; crates/mu-core/src/ic.rs:566 — "assert_eq!(ic_lines(&events, &settings(&[], 1000, 0)), ["Bob waves."]);"; crates/mu-core/src/ic.rs:579 — "assert_eq!(ic_lines(&events, &settings(&[], 1000, 0)), ["Bob waves."]);"; crates/mu-core/src/ic.rs:585 — "assert_eq!(ic_lines(&events, &IcSettings::default()), ["Bob waves."]);" |  | 4 |
| The first lines after a login are not IC | MET | crates/mu-core/src/ic.rs:396 — "Mark::Connect \| Mark::Login if since < login => return Ok(true),"; crates/mu-core/src/ic.rs:391 — "let since = time.duration_since(row.time).unwrap_or_default();"; crates/mu-core/src/ic.rs:607 — "assert_eq!(ic_lines(&events, &IcSettings::default()), ["Bob waves."]);"; crates/mu-core/src/ic.rs:617 — "assert_eq!(ic_lines(&events, &settings(&[], 1000, 2000)), [""; 0]);"; crates/mu-core/src/ic.rs:629 — "assert_eq!(ic_lines(&events, &settings(&[], 1000, 2000)), [""; 0]);" |  | 4 |
| The answer to a command is not IC | MET | crates/mu-core/src/ic.rs:397 — "Mark::Command if since < answer => return Ok(true),"; crates/mu-core/src/ic.rs:399 — "Mark::Command \| Mark::Scene => answer = Duration::ZERO,"; crates/mu-core/src/ic.rs:662 — "assert_eq!(ic_lines(&events, &settings), ["Bob waves."]);"; crates/mu-core/src/ic.rs:703 — "assert_eq!(ic_lines(&events, &settings(&[":"], 1000, 0)), [""; 0]);"; crates/mu-cli/tests/search.rs:1240 — "(vec!["Bob waves."], vec!["Aria nods.", "Bob waves."])" |  | 4 |
| A sent line matches a scene command by its mark or its first word | MET | crates/mu-core/src/world/ic.rs:84 — "word.strip_prefix(&command.to_lowercase())"; crates/mu-core/src/world/ic.rs:89 — "line.starts_with(command.as_str())"; crates/mu-core/src/ic.rs:766 — "assert_eq!(ic_lines(&events, &settings), sent[..5]);" |  | 4 |
| An empty line is IC only between two IC lines | MET | crates/mu-core/src/rules.rs:816 — "let Some(neighbors) = self.window.neighbors(&mut call.reader, event)? else {"; crates/mu-core/src/ic.rs:76 — "&& only_in_main(event)"; crates/mu-core/src/ic.rs:783 — "["Bob waves.", "", "Bob sits."]"; crates/mu-core/src/ic.rs:801 — "["Bob waves.", "", "Bob sits."]"; crates/mu-core/src/ic.rs:808 — "assert_eq!(ic_lines(&events, &settings(&[], 1000, 0)), ["Bob waves."]);" |  | 4 |
| A request can ask for only the IC lines | MET | crates/mu-server/src/service.rs:1164 — "only_main: request.ic,"; crates/mu-server/src/service.rs:1176 — "if !search.only_main {"; crates/mu-cli/tests/search.rs:1062 — "assert_eq!(texts(&reply), ["Bob waves."]);"; crates/mu-cli/tests/search.rs:1068 — "assert_eq!(ic_lines(global, &["Bob says hi"]).await, [""; 0]);"; crates/mu-cli/tests/search.rs:1075 — "assert_eq!(texts(&reply), ["wave bob", "Bob waves.", "Bob pages: hi"]);"; crates/mu-cli/tests/search.rs:1082 — "assert_eq!(texts(&reply), ["Cat sits."]);" |  | 4 |
| The exclude patterns of a world drop its lines | MET | crates/mu-core/src/rules.rs:864 — "let text = cut(&plain, settings.match_kib);"; crates/mu-server/src/service.rs:1179 — "let mut test = drop_test(journal, \|world\| portal.ic_settings(world));"; crates/mu-cli/tests/search.rs:1091 — "assert_eq!(ic_lines(&global, &lines).await, ["Bob waves."]);"; crates/mu-cli/tests/search.rs:1106 — "assert_eq!((texts(&before), texts(&after)), (vec!["<OOC> hi"], vec![]));"; crates/mu-cli/tests/search.rs:1124 — "assert_eq!(lines, [("<OOC> hi", BRYN)]);"; crates/mu-cli/tests/search.rs:1144 — "assert_eq!(ic_lines(&global, &[&long, "the END"]).await, [long]);" |  | 4 |
| A pattern that fails counts as no match | MET | crates/mu-core/src/rules.rs:872 — "matches.judge(&mut found, subject, timed) == Some(true)"; crates/mu-cli/tests/search.rs:1153 — "assert_eq!(ic_lines(&global, &[&letters, "zzz"]).await, [letters]);"; crates/mu-cli/tests/search.rs:1161 — "assert_eq!(ic_lines(global, &[&letters, "zzz"]).await, [letters]);" |  | 4 |
| The limits of a call count the lines that a pattern drops | MET | crates/mu-core/src/journal.rs:288 — "if page.events.len() >= limit \|\| page.examined >= step {"; crates/mu-cli/tests/search.rs:1401 — "(vec![], true, vec!["Bob waves."])" |  | 4 |
| The exclude patterns of one call have a time limit | MET | crates/mu-core/src/rules.rs:790 — "stop: call.spent > EXCLUDE_BUDGET \|\| call.reader.is_spent(),"; crates/mu-core/src/rules.rs:871 — "call.spent = call.spent.saturating_add(timed.took);"; crates/mu-core/src/rules.rs:1662 — "assert_eq!((page_texts(&first), next), (lines[..6].to_vec(), Seq(6)));"; crates/mu-core/src/rules.rs:1675 — "assert_eq!(page_texts(&page), ["a2"]);"; crates/mu-core/src/rules.rs:1695 — "(vec!["a1", "a2", "a3"], Some(Seq(3)))"; crates/mu-core/src/journal/contract.rs:1489 — "assert_eq!((page_texts(&page), journal.last()), (vec!["a1"], Seq(2)));" |  | 4 |
| The table ic sets what counts as an IC line | MET | crates/mu-core/src/world/check.rs:355 — "("ic.answer_ms", answer_ms, MAX_IC_MS),"; crates/mu-core/src/world/resolve.rs:365 — "answer_ms: Some(Ic::DEFAULT_ANSWER_MS),"; crates/mu-cli/tests/world_config.rs:1246 — "fails_naming(&time(value), &["games/alpha.toml", &path]);"; crates/mu-cli/tests/world_config.rs:1256 — "for line in ["answer_ms = 1000 # default", "login_ms = 500 # global.toml"] {" |  | 4 |
| The items of ic.commands | MET | crates/mu-core/src/world/check.rs:223 — "if command.chars().any(\|c\| c.is_whitespace() \|\| c.is_control()) {"; crates/mu-core/src/world/check.rs:219 — "check_name_items("ic.commands", commands)?;"; crates/mu-cli/tests/world_config.rs:1276 — "fails_naming(&command(text), &["games/alpha.toml", "ic.commands"]);"; crates/mu-cli/tests/world_config.rs:1286 — "fails_naming(&list(33).list(), &["games/alpha.toml", "ic.commands"]);" |  | 4 |
| The scene commands of the layers add up | MET | crates/mu-core/src/world/resolve.rs:515 — "if seen.insert(command.to_lowercase()) {"; crates/mu-core/src/world/resolve.rs:526 — "_ => LayerOrigin::Several(origins),"; crates/mu-cli/tests/world_config.rs:1303 — "let line = r#"commands = [":", "say", "+spose"] # types/mine.toml, games/alpha.toml"#;"; crates/mu-cli/tests/world_config.rs:1312 — "let line = r#"commands = [":"] # types/mine.toml"#;"; crates/mu-cli/tests/world_config.rs:1325 — "let line = "commands = [] # default";" |  | 4 |
| The scene commands of the built-in types | MET | crates/mu-core/src/world/types/tinymux.toml:67 — "commands = ["; crates/mu-core/src/world/types/pennmush.toml:37 — ""semipose", "@nsemit", "@remit", "@lemit","; crates/mu-core/src/world/types/rhostmush.toml:1 — "extends = "tinymux""; crates/mu-cli/tests/world_config.rs:1367 — "table["ic"]["commands"]," |  | 4 |
| A default rule finds each connect notice | MET | crates/mu-core/src/world/types/tinymux.toml:74 — "{1,64} has (?:(?:re\|dis)?connected\|partially disconnected)\\.$'''"; crates/mu-core/src/world/types/evennia.toml:58 — "{1,64} has (?:entered the game\|left the game(?: \\([^)]*\\))?)\\.$'''"; crates/mu-core/src/rules.rs:522 — "if rule.keeps_streams() \|\| self.matches.is_off(&rule.name) {"; crates/mu-cli/tests/search.rs:1301 — "without(&[0, 1, 2, 3, 4]),"; crates/mu-cli/tests/search.rs:1326 — "assert_eq!(found, [lines[2..].to_vec()]);"; crates/mu-cli/tests/search.rs:1333 — "assert_eq!(ic_lines_of_types(&["tinymux"], keep, &lines).await, [lines]);" |  | 4 |
| A default rule finds the OOC talk of AresMUSH | PARTIAL | crates/mu-core/src/world/types/aresmush.toml:54 — "pattern = '^<OOC> '"; crates/mu-core/src/world/types/aresmush.toml:49 — "pattern = '''^[^,:="“”\\[\\]]{1,64} has (?:dis)?connected(?: here)?\\.$'''"; crates/mu-cli/tests/search.rs:1345 — "assert_eq!(found, [lines[1..].to_vec()]);" | The code breaks the sentence "No rule of the type SHALL set `ic` for a line that starts with `<FS3> ` or `<FS3Combat> `." For the line `<FS3> Bob has connected.` the rule `mux-connect` of the type matches with the name `<FS3> Bob` and sets `ic = false`, so the line is no IC line. The rule `mux-ooc` and the scenario hold. See ver-1. | 4 |
| Built-in types set only quirks and line rules | MET | crates/mu-core/src/world/layer.rs:535 — "struct QuirkIc {"; crates/mu-core/src/world/resolve.rs:140 — "format!("{name} is the name of a built-in type"),"; crates/mu-core/tests/world_config.rs:455 — "assert_eq!(rest, LayerFields::default(), "{}", layer.origin);"; crates/mu-core/tests/world_config.rs:517 — "let error = parse_quirks("tinymux", &format!("[ic]\\n{field} = 5\\n"))"; crates/mu-cli/tests/world_config.rs:2270 — "fails_naming(&config.list(), &["types/tinymux.toml", "tinymux"]);"; crates/mu-cli/tests/world_config.rs:2264 — "has_line(&succeeds(&config.show("alpha/aria")), "columns = 100");" |  | 4 |
| The tables of a layer | MET | crates/mu-core/src/world/layer.rs:448 — "ic: Option<IcFields>,"; crates/mu-cli/tests/world_config.rs:496 — "has_line(tls, "enabled = true # global.toml");"; crates/mu-cli/tests/world_config.rs:497 — "has_line(tls, &format!("pin = \\"{pin}\\" # games/alpha.toml"));" |  | 4 |
| The line rules of the built-in types | MET | crates/mu-core/src/world/types/aresmush.toml:53 — "[rules.mux-ooc]"; crates/mu-core/src/world/resolve.rs:561 — "if let Some(old) = rules.iter().position(\|(_, old)\| old.name == entry.name) {"; crates/mu-cli/tests/world_config.rs:3475 — "assert_eq!(listed, expected, "{text}");"; crates/mu-cli/tests/world_config.rs:3504 — "assert_eq!(first_fields(&out), ["main", "chan-public,main"]);"; crates/mu-cli/tests/world_config.rs:3521 — ""chan-public\\t[Public] hi\\n""; crates/mu-cli/tests/world_config.rs:3539 — ""public\\t[Public] hi\\n""; crates/mu-core/tests/world_config.rs:944 — "prop_assert!(names.contains(&"main"), "{type_}: {names:?}");" |  | 4 |
| Rules and scripts accumulate | MET | crates/mu-core/src/world/resolve.rs:562 — "if rules[old].0 < check_place {"; crates/mu-core/src/world/resolve.rs:604 — "Some((_, old)) => *old = script,"; crates/mu-cli/tests/world_config.rs:1823 — "assert_eq!(names(&text, "rules"), ["hl-aria", "hl-ooc", "hl-page"]);"; crates/mu-cli/tests/world_config.rs:1863 — "assert_eq!(names(&text, "rules"), ["hl-page"]);"; crates/mu-cli/tests/world_config.rs:1878 — "assert_eq!(names(&text, "rules"), ["hl-page", "hl-ooc"]);"; crates/mu-cli/tests/world_input.rs:461 — "assert_eq!(clean(&input(&config, &["hi"])), "hi?\\n");"; crates/mu-core/src/world/resolve.rs:1164 — "[("page".to_owned(), "global.toml".to_owned())]"; crates/mu-core/src/world/resolve.rs:1173 — "assert_eq!(rule_sources(&world.rules), []);" |  | 4 |
| Disable names rules and scripts apart | MET | crates/mu-core/src/world/resolve.rs:446 — "format!("{name} names no inherited entry of this kind{reason}"),"; crates/mu-cli/tests/world_config.rs:1928 — "assert_eq!(names(&text, "rules"), [] as [&str; 0]);"; crates/mu-cli/tests/world_config.rs:1941 — "fails_naming(&config.list(), &[aria, "disable.scripts", "page"]);" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A value that is no truth value | [{"file":"crates/mu-cli/tests/world_config.rs","test":"an_ic_that_is_no_truth_value"}] | covered | pass | 4 |
| A rule with ic changes no stream | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_ic_changes_no_stream"}] | covered | pass | 4 |
| An ic on a capture | [{"file":"crates/mu-cli/tests/world_config.rs","test":"an_ic_on_a_capture"}] | covered | pass | 4 |
| A rule that comes after the line | [{"file":"crates/mu-cli/tests/search.rs","test":"a_rule_that_comes_after_the_line"}] | covered | pass | 4 |
| A rule of the character before a rule of the game | [{"file":"crates/mu-cli/tests/search.rs","test":"a_rule_of_the_character_before_a_rule_of_the_game"}] | covered | pass | 4 |
| A stop before a rule with ic | [{"file":"crates/mu-cli/tests/search.rs","test":"a_stop_before_a_rule_with_ic"}] | covered | pass | 4 |
| A true value and the answer to a command | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_true_value_and_the_answer_to_a_command"}] | covered | pass | 4 |
| A true value and the text after a login | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_true_value_and_the_text_after_a_login"}] | covered | pass | 4 |
| A true value and an exclude pattern | [{"file":"crates/mu-cli/tests/search.rs","test":"a_true_value_and_an_exclude_pattern"}] | covered | pass | 4 |
| A rule with a stream loads | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_a_stream_loads"}] | covered | pass | 4 |
| An unknown field | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_an_unknown_field"}] | covered | pass | 4 |
| A rule with no action | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_no_action"}] | covered | pass | 4 |
| An action with no pattern | [{"file":"crates/mu-cli/tests/world_config.rs","test":"an_action_with_no_pattern"}] | covered | pass | 4 |
| A field id in a rule | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_field_id_in_a_rule"}] | covered | pass | 4 |
| A rule with only ic loads | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_with_only_ic_loads"}] | covered | pass | 4 |
| An unknown world | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_an_unknown_world"}] | covered | pass | 4 |
| No rules | [{"file":"crates/mu-cli/tests/world_config.rs","test":"match_with_no_rules"}] | covered | pass | 4 |
| A bad name on stderr | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_bad_name_on_stderr"}] | covered | pass | 4 |
| A login screen | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_login_screen"}] | covered | pass | 4 |
| An attempt that ends before the login | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::an_attempt_that_ends_before_the_login"}] | covered | pass | 4 |
| A line with no connect in the journal | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_line_with_no_connect_in_the_journal"}] | covered | pass | 4 |
| The lines after the login | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::the_lines_after_the_login"}] | covered | pass | 4 |
| A second login line | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_second_login_line"}] | covered | pass | 4 |
| A clock that goes back after the connect | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_clock_that_goes_back_after_the_connect"}] | covered | pass | 4 |
| A time of zero | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_login_time_of_zero"}] | covered | pass | 4 |
| The answer to who | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::the_answer_to_who"}] | covered | pass | 4 |
| The answer to a pose | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::the_answer_to_a_pose"}] | covered | pass | 4 |
| A pose after a command | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_pose_after_a_command"}] | covered | pass | 4 |
| A line that mu sends by itself | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_line_that_mu_sends_by_itself"}] | covered | pass | 4 |
| Lines of mu and of a script after a command | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::lines_of_mu_and_of_a_script_after_a_command"}] | covered | pass | 4 |
| An answer time of zero | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::an_answer_time_of_zero"}] | covered | pass | 4 |
| A command to another world | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_command_to_another_world"}] | covered | pass | 4 |
| A world with no scene command | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_world_with_no_scene_command"}] | covered | pass | 4 |
| A clock that goes back | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_clock_that_goes_back"}] | covered | pass | 4 |
| A scene command that comes after the line | [{"file":"crates/mu-cli/tests/search.rs","test":"a_scene_command_that_comes_after_the_line"}] | covered | pass | 4 |
| Marks and words | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::marks_and_words_of_sent_lines"},{"file":"crates/mu-core/src/world/ic.rs","test":"world::ic::tests::marks_and_words_of_a_scene_command"}] | covered | pass | 4 |
| An empty line in a pose and one before a list | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::an_empty_line_in_a_pose"}] | covered | pass | 4 |
| A page between two paragraphs | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::a_page_between_two_paragraphs"}] | covered | pass | 4 |
| An empty line at the end | [{"file":"crates/mu-core/src/ic.rs","test":"ic::tests::an_empty_line_at_the_end"}] | covered | pass | 4 |
| A line with another stream | [{"file":"crates/mu-cli/tests/search.rs","test":"a_line_with_another_stream"}] | covered | pass | 4 |
| A line with the stream main and another stream | [{"file":"crates/mu-cli/tests/search.rs","test":"a_line_with_the_stream_main_and_another_stream"}] | covered | pass | 4 |
| A request with no field | [{"file":"crates/mu-cli/tests/search.rs","test":"a_request_with_no_field"}] | covered | pass | 4 |
| The query still applies | [{"file":"crates/mu-cli/tests/search.rs","test":"the_query_still_applies"}] | covered | pass | 4 |
| A pattern drops a line | [{"file":"crates/mu-cli/tests/search.rs","test":"a_pattern_drops_a_line"}] | covered | pass | 4 |
| A line with a color | [{"file":"crates/mu-cli/tests/search.rs","test":"a_line_with_a_color"}] | covered | pass | 4 |
| A pattern that comes after the line | [{"file":"crates/mu-cli/tests/search.rs","test":"a_pattern_that_comes_after_the_line"}] | covered | pass | 4 |
| Each world has its own patterns | [{"file":"crates/mu-cli/tests/search.rs","test":"each_world_has_its_own_patterns"}] | covered | pass | 4 |
| A world that the configuration no longer has | [{"file":"crates/mu-cli/tests/search.rs","test":"a_world_that_the_configuration_no_longer_has"}] | covered | pass | 4 |
| A pattern sees only the first KiB | [{"file":"crates/mu-cli/tests/search.rs","test":"a_pattern_sees_only_the_first_kib"}] | covered | pass | 4 |
| A pattern that backtracks too much | [{"file":"crates/mu-cli/tests/search.rs","test":"a_pattern_that_backtracks_too_much"}] | covered | pass | 4 |
| A rule that backtracks too much | [{"file":"crates/mu-cli/tests/search.rs","test":"a_rule_that_backtracks_too_much"}] | covered | pass | 4 |
| A search through dropped lines | [{"file":"crates/mu-cli/tests/search.rs","test":"a_search_through_dropped_lines"}] | covered | pass | 4 |
| A call that passes the limit | [{"file":"crates/mu-core/src/rules.rs","test":"rules::tests::a_call_that_passes_the_limit"}] | covered | pass | 4 |
| A slow pattern is off for the rest of the call | [{"file":"crates/mu-core/src/rules.rs","test":"rules::tests::a_slow_pattern_is_off_for_the_rest_of_the_call"}] | covered | pass | 4 |
| A match outside the lock | [{"file":"crates/mu-core/src/journal/contract.rs","test":"a_match_outside_the_lock"}] | covered | not-run | 4 |
| A pattern of a rule counts too | [{"file":"crates/mu-core/src/rules.rs","test":"rules::tests::a_pattern_of_a_rule_counts_too"}] | covered | pass | 4 |
| The edges of the times | [{"file":"crates/mu-cli/tests/world_config.rs","test":"the_edges_of_the_ic_times"}] | covered | pass | 4 |
| The default times | [{"file":"crates/mu-cli/tests/world_config.rs","test":"the_default_ic_times"}] | covered | pass | 4 |
| A field that the table ic does not have | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_field_that_ic_does_not_have"}] | covered | pass | 4 |
| The edges of a scene command | [{"file":"crates/mu-cli/tests/world_config.rs","test":"the_edges_of_a_scene_command"}] | covered | pass | 4 |
| The edges of the list of a layer | [{"file":"crates/mu-cli/tests/world_config.rs","test":"the_edges_of_the_scene_commands"}] | covered | pass | 4 |
| A game adds a scene command | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_game_adds_a_scene_command"}] | covered | pass | 4 |
| An empty list removes nothing | [{"file":"crates/mu-cli/tests/world_config.rs","test":"an_empty_list_removes_no_scene_command"}] | covered | pass | 4 |
| No layer sets a scene command | [{"file":"crates/mu-cli/tests/world_config.rs","test":"no_layer_sets_a_scene_command"}] | covered | pass | 4 |
| The scene commands of each type | [{"file":"crates/mu-cli/tests/world_config.rs","test":"the_scene_commands_of_each_built_in_type"}] | covered | pass | 4 |
| The connect notices of each server | [{"file":"crates/mu-cli/tests/search.rs","test":"the_connect_notices_of_each_server"}] | covered | pass | 4 |
| A pose with the words of a notice | [{"file":"crates/mu-cli/tests/search.rs","test":"a_pose_with_the_words_of_a_notice"}] | covered | pass | 4 |
| The edges of the name of a notice | [{"file":"crates/mu-cli/tests/search.rs","test":"the_edges_of_the_name_of_a_notice"}] | covered | pass | 4 |
| A world that keeps the connect notices | [{"file":"crates/mu-cli/tests/search.rs","test":"a_world_that_keeps_the_connect_notices"}] | covered | pass | 4 |
| The marks of a room | [{"file":"crates/mu-cli/tests/search.rs","test":"the_marks_of_a_room"}] | covered | pass | 4 |
| Each built-in type reads as quirks | [{"file":"crates/mu-core/tests/world_config.rs","test":"built_in_types_hold_only_quirks_rules_and_scripts"},{"file":"crates/mu-core/tests/world_config.rs","test":"quirks_refuse_other_fields"}] | covered | pass | 4 |
| A global preference is not hidden by a type | [{"file":"crates/mu-cli/tests/world_config.rs","test":"global_preference_is_not_hidden_by_a_type"}] | covered | pass | 4 |
| A user type with a built-in name | [{"file":"crates/mu-cli/tests/world_config.rs","test":"user_type_with_a_built_in_name"}] | covered | pass | 4 |
| A built-in type sets no time of the table ic | [{"file":"crates/mu-core/tests/world_config.rs","test":"a_built_in_type_sets_no_ic_time"}] | covered | pass | 4 |
| A pin from the game and TLS from the global layer | [{"file":"crates/mu-cli/tests/world_config.rs","test":"pin_from_the_game_and_tls_from_the_global_layer"}] | covered | pass | 4 |
| The rules of each type | [{"file":"crates/mu-cli/tests/world_config.rs","test":"the_rules_of_each_type"}] | covered | pass | 4 |
| A rule off for each world | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_off_for_each_world"}] | covered | pass | 4 |
| A rule of the user with the id of a default | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_of_the_user_with_the_id_of_a_default"}] | covered | pass | 4 |
| A rule of the user with stop | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_rule_of_the_user_with_stop"}] | covered | pass | 4 |
| Entries from each layer | [{"file":"crates/mu-cli/tests/world_config.rs","test":"entries_from_each_layer"}] | covered | pass | 4 |
| A layer disables an inherited rule | [{"file":"crates/mu-cli/tests/world_config.rs","test":"layer_disables_an_inherited_rule"}] | covered | pass | 4 |
| A layer replaces an inherited rule | [{"file":"crates/mu-cli/tests/world_config.rs","test":"layer_replaces_an_inherited_rule"}] | covered | pass | 4 |
| An entry with no id | [{"file":"crates/mu-cli/tests/world_config.rs","test":"entry_with_no_id"}] | covered | pass | 4 |
| A disable with no target | [{"file":"crates/mu-cli/tests/world_config.rs","test":"disable_with_no_target"}] | covered | pass | 4 |
| A layer disables an inherited script | [{"file":"crates/mu-cli/tests/world_input.rs","test":"a_layer_disables_an_inherited_script"}] | covered | pass | 4 |
| A layer replaces an inherited script | [{"file":"crates/mu-cli/tests/world_input.rs","test":"a_layer_replaces_an_inherited_script"}] | covered | pass | 4 |
| A rule of global.toml with the id of a built-in rule | [{"file":"crates/mu-core/src/world/resolve.rs","test":"a_global_rule_replaces_a_built_in_rule"}] | covered | not-run | 4 |
| A game disables a rule that two layers hold | [{"file":"crates/mu-core/src/world/resolve.rs","test":"a_game_disables_a_rule_of_two_layers"}] | covered | not-run | 4 |
| A disable of the rule keeps the script | [{"file":"crates/mu-cli/tests/world_config.rs","test":"a_disable_of_the_rule_keeps_the_script"}] | covered | pass | 4 |
| An id of the other kind | [{"file":"crates/mu-cli/tests/world_config.rs","test":"an_id_of_the_other_kind"}] | covered | pass | 4 |

### Not run

- A match outside the lock: no verification run proves a_match_outside_the_lock
- A rule of global.toml with the id of a built-in rule: no verification run proves a_global_rule_replaces_a_built_in_rule
- A game disables a rule that two layers hold: no verification run proves a_game_disables_a_rule_of_two_layers

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/ic_times|ic_does_not_have|scene_command/)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/scene_command/)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/marks_and_words/)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::tests::a_change_of_each_ic_field_is_live)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/only_ic|an_ic_|with_ic/)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/rules::tests/)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/a_search_for_every_event/)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/^ic::tests/)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/each_way_to_search|has_a_limit/)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(/a_rule_|a_stop_before|a_true_value/)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_scene_command_that_comes_after_the_line)'` (round 4)
- exit 0: `cargo run -p mu-core --release --locked --example ic_search_cost -- target/ic-search-cost` (round 4)
- exit 0: `cargo nextest run -p mu-cli -p mu-core --test world_config --locked -E 'test(/scene_commands_of_each|sets_no_ic_time/)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli -p mu-core --test search --test world_config --locked` (round 4)
- exit 0: `mise run lint:changes` (round 4)
- exit 0: `mise run check` (round 4)
- exit 0: `mise run docs:check` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_ic_that_is_no_truth_value)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_ic_changes_no_stream)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_ic_on_a_capture)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_rule_that_comes_after_the_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_rule_of_the_character_before_a_rule_of_the_game)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_stop_before_a_rule_with_ic)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_true_value_and_the_answer_to_a_command)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_true_value_and_the_text_after_a_login)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_true_value_and_an_exclude_pattern)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_a_stream_loads)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_an_unknown_field)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_no_action)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_action_with_no_pattern)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_field_id_in_a_rule)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_only_ic_loads)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_an_unknown_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_with_no_rules)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_bad_name_on_stderr)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_login_screen)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::an_attempt_that_ends_before_the_login)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_line_with_no_connect_in_the_journal)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::the_lines_after_the_login)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_second_login_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_clock_that_goes_back_after_the_connect)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_login_time_of_zero)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::the_answer_to_who)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::the_answer_to_a_pose)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_pose_after_a_command)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_line_that_mu_sends_by_itself)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::lines_of_mu_and_of_a_script_after_a_command)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::an_answer_time_of_zero)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_command_to_another_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_world_with_no_scene_command)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_clock_that_goes_back)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_scene_command_that_comes_after_the_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::marks_and_words_of_sent_lines)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::ic::tests::marks_and_words_of_a_scene_command)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::an_empty_line_in_a_pose)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::a_page_between_two_paragraphs)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=ic::tests::an_empty_line_at_the_end)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_with_another_stream)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_with_the_stream_main_and_another_stream)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_request_with_no_field)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_query_still_applies)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_drops_a_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_with_a_color)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_that_comes_after_the_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=each_world_has_its_own_patterns)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_world_that_the_configuration_no_longer_has)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_sees_only_the_first_kib)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_that_backtracks_too_much)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_rule_that_backtracks_too_much)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_search_through_dropped_lines)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_call_that_passes_the_limit)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_pattern_is_off_for_the_rest_of_the_call)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/::a_match_outside_the_lock$/)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_pattern_of_a_rule_counts_too)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_ic_times)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_default_ic_times)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_field_that_ic_does_not_have)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_a_scene_command)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_scene_commands)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_game_adds_a_scene_command)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_empty_list_removes_no_scene_command)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=no_layer_sets_a_scene_command)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_scene_commands_of_each_built_in_type)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_connect_notices_of_each_server)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pose_with_the_words_of_a_notice)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_edges_of_the_name_of_a_notice)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_world_that_keeps_the_connect_notices)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_marks_of_a_room)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=built_in_types_hold_only_quirks_rules_and_scripts)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=quirks_refuse_other_fields)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=global_preference_is_not_hidden_by_a_type)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=user_type_with_a_built_in_name)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=a_built_in_type_sets_no_ic_time)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pin_from_the_game_and_tls_from_the_global_layer)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_rules_of_each_type)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_off_for_each_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_of_the_user_with_the_id_of_a_default)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_of_the_user_with_stop)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=entries_from_each_layer)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=layer_disables_an_inherited_rule)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=layer_replaces_an_inherited_rule)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=entry_with_no_id)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=disable_with_no_target)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_layer_disables_an_inherited_script)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_layer_replaces_an_inherited_script)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/::a_global_rule_replaces_a_built_in_rule$/)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/::a_game_disables_a_rule_of_two_layers$/)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_disable_of_the_rule_keeps_the_script)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_id_of_the_other_kind)'` (round 4)

## Dropped

None.

## Lens notes

- verify: Task 3.1 asks that a rule with only `ic` runs no match when a line comes. `Rule::keeps_streams` does this, but no test counts the matches, because `a_rule_with_ic_changes_no_stream` also passes if the rule runs and adds no stream. No requirement states it.
- verify: Each read check of tasks.md holds at head: the documents make the statements.
- verify: I4 says that a read takes at most 20,000 rows on each side of a line. The window grows in whole blocks of 1024 rows, so it can read up to 1,023 rows more. The verdict uses only the rows inside the limit, so no result changes.
- verify: Run 17, mise run check, ran the whole workspace, so it also ran each contract test for the journal in memory and for the journal file.
- verify: ver-1: I know of no stock AresMUSH code that sends a line such as `<FS3> Bob has connected.`, but a channel with the name `FS3` can. The item of Not covered about a notice with a mark before the name says that the rule does not find such a line. Here the rule does find it, so the item does not excuse the result.
- verify: the_edges_of_a_scene_command: its one control character is a tab, which the check for a space also refuses. So the test does not prove the check for other control characters. The scenario names only the tab, so the scenario is covered.
- verify: the_rules_of_each_type checks the source of `mux-page`, `mux-channel` and `mux-connect`, but not of `mux-ooc`. The type `aresmush` extends no type and one function prints each source, so no separate fault can hide there.
- verify: This batch reads no read check of tasks.md. Batch 1 does.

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
| R-18 | 4 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-core/src/world/types/aresmush.toml",49] | fixed | ac95e5d5bce2e2a2091fa990663a99ae6716395b | 4 |  | severity? should-fix 0.68 | The rule `mux-connect` of `aresmush` also matches a line that starts with `<FS3> ` or `<FS3Combat> `, because its name class allows `<`, `>` and spaces. For `<FS3> Bob has connected.` it sets `ic = false`, so the search drops the line. The requirement says that no rule of the type sets `ic` for such a line. |
| R-19 | 4 | 4 | should-fix | in-change | wrong-behaviour | ["path","docs/src/content/docs/guides/configuration.md",690] | fixed | ac95e5d5bce2e2a2091fa990663a99ae6716395b | 4 |  |  | The configuration guide says that the login screen is not IC with login_ms = 0. For a world with no stored login, the session records the connect before the screen, so its login screen is IC with that value. |
| R-20 | 4 | 4 | should-fix | in-change | drift | ["artifact",["design.md","D2: A window holds the events around the line as small rows"],"With no such event before the line, the next one decides: before a connect, the line is text of a login."] | fixed | ac95e5d5bce2e2a2091fa990663a99ae6716395b | 4 |  |  | D2 says that with no connect or disconnect before a line, the next one of them decides. The code reads past a disconnect and takes the line out if any connect follows within the 500 rows. For a line, a disconnect and a connect at the start of a journal, D2 gives no login screen and the code gives one. The code follows the requirement (before the first connect in the journal), so the sentence of D2 is wrong. |
| R-21 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A match outside the lock"] | fixed | ac95e5d5bce2e2a2091fa990663a99ae6716395b | 4 |  |  | covered row 'A match outside the lock' has no verification run |
| R-22 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A rule of global.toml with the id of a built-in rule"] | fixed | ac95e5d5bce2e2a2091fa990663a99ae6716395b | 4 |  |  | covered row 'A rule of global.toml with the id of a built-in rule' has no verification run |
| R-23 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A game disables a rule that two layers hold"] | fixed | ac95e5d5bce2e2a2091fa990663a99ae6716395b | 4 |  |  | covered row 'A game disables a rule that two layers hold' has no verification run |
| R-24 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A default rule finds the OOC talk of AresMUSH"] | fixed | ac95e5d5bce2e2a2091fa990663a99ae6716395b | 4 |  |  | the requirement 'A default rule finds the OOC talk of AresMUSH' is PARTIAL: The code breaks the sentence "No rule of the type SHALL set `ic` for a line that starts with `<FS3> ` or `<FS3Combat> `." For the line `<FS3> Bob has connected.` the rule `mux-connect` of the type matches with the name `<FS3> Bob` and sets `ic = false`, so the line is no IC line. The rule `mux-ooc` and the scenario hold. See ver-1. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Changed-20261230-194112.939.yaml | fdd349ae5917138f31c3c09bd6b56efb04e38a67 | sha256:19094b5fd60345c5b99c7003c248a36448316bd5b24e31d38b318db39d76c65d |
| crates/mu-cli/src/world.rs | e6bb5e2f9c1d3dddf379331030e90daf45565eba | sha256:4ffad68d741df0ac347e43ea91c8932a7294e83f8c54f6967efef0571a3fb1a9 |
| crates/mu-cli/tests/search.rs | ac41f431055ebaf9a46609dbfb53d475c53a9f79 | sha256:78d3cab79589e3a94f0f17e0c799dbf7bc4074cfea16cb72e4db70893eaa4afb |
| crates/mu-cli/tests/world_config.rs | 4c69e4420f32ac44712db816c42a8559a5819ed5 | sha256:faaaac9a9c58645e879016decfdcf2509bda8b5830c1324c5782f18a7115ba58 |
| crates/mu-core/examples/ic_search_cost.rs | aa531f213e20fe023940e71da6ef6fb8b9b16d35 | sha256:f4cdd2511613bab846dd04d53470fdd10376b843a493aaa8141ecff93ee635f7 |
| crates/mu-core/src/ic.rs | bdf830cf67f1370fad6695618fc9e287e5683c70 | sha256:705bdd36acf17e1721bd8f046417aa7b540d4ec939ce8cc98447e01dbc3aa721 |
| crates/mu-core/src/journal.rs | 0833ba01d97caac8f105a10917a9992e8608b3e8 | sha256:719404e2f3f8476ae38fa1bbac4c1a0d89c2a1958f3bea1ea4871edee4e0d53f |
| crates/mu-core/src/journal/contract.rs | fa6f75c8a04743ea3c1077bed5f24c0e0bab8ac6 | sha256:7e7450f2b8bca2e9138f9061f0eb5b6afb06a6737274e851d71a1fa268d8e924 |
| crates/mu-core/src/lib.rs | b1a50f4ac332532a9c82736dcd215c6666c8eb5c | sha256:1ff2d326dd2caa87986c238232afa3b69e0a68cbab9a97fbc2a349b2d359c33d |
| crates/mu-core/src/portal.rs | a74f9b6d6a2df02eb0753b4bbe0b5d4377945267 | sha256:36ba89a9fbbf5f56341d08c12b637da856b47ea5d99ddbdd5457e7e218c4098a |
| crates/mu-core/src/rules.rs | a0d38bb56b45d9a5881ae6a3c348112f5d61223f | sha256:1418fc29ca4befed16c90b00b0856157393bbfda669bf788776870eeb60a6c6a |
| crates/mu-core/src/session.rs | 83c16f9e1b447145517ac82672bb2651fdaedfdf | sha256:d7a3e3471f2823ff6abce01b3d9f4b5d8471aad421a73790ffadcfd60776552d |
| crates/mu-core/src/world/check.rs | 0ba78af22598102b906a1f4218319b4b64136ded | sha256:7bbe81fe04d4abb865ff5490b021130fc038cc247cea2d26e9b2f1da5d6efc3f |
| crates/mu-core/src/world/ic.rs | 5ebc066b6178ad63c5344d2de280d7988aa2cdef | sha256:dffedacf37e838f3429443fc2d53861990789b368fedf1549bf4714d207bdad1 |
| crates/mu-core/src/world/layer.rs | ec4e267c4fee60a8bd11cfc55bbfd12caf7c68ae | sha256:4d6aff77354a1a6d6d6a88fbd2fe9b4afd94f17b002a1895d74e3daae8c4c375 |
| crates/mu-core/src/world/mod.rs | 1c18e66301dd1b3a2e8cc77b61a72c13e5110a03 | sha256:8c82f3604cac5e8b579430a24c4c2fff632f26ec69160077f6a3fcc8f61979fc |
| crates/mu-core/src/world/resolve.rs | df44d452e0b08985cd25f5c43fe1344b69be2f8b | sha256:7f0e99e0ba263454937c1ab59caf1c482a2b7bb748eb64a3d1bc72fe4cf20e45 |
| crates/mu-core/src/world/types/aresmush.toml | 73304ae042ff8323627228b810e03fa22e7d8d3f | sha256:b9268daecb4e259976c493a55b37a21dd7b1501263a9b5356c20a6668dcc5665 |
| crates/mu-core/src/world/types/evennia.toml | e215387f8f4e36380996eb1e0da5c3c02bc9897a | sha256:2d6b974ede438e39415a85205b67c7b9bd2ac9cb62233f19bd2e540402cf5630 |
| crates/mu-core/src/world/types/pennmush.toml | 90e8c28b0c86bd36c5ea184e73cd5e1384583608 | sha256:474a41b8e1f5f5a59aa4e03af20d4734fcaa81508620adb1fa984816b6124313 |
| crates/mu-core/src/world/types/tinymux.toml | c1cf312a39179080745e69408dbf60c1eea6e95b | sha256:16219ac81cb445bcdf8382aa4aa1433867d72aff0d656ba29cfc24a0c878e366 |
| crates/mu-core/tests/world_config.rs | 41b8269ba1f44b31eae79475a346f135fb22ca43 | sha256:bf3ff2812f607f9c2e509116cbb0ffc4f37579e764aab2a92f4585727db3d85d |
| crates/mu-model/src/edge.rs | 9464121d65fb825dcf7c032ac583caa426d90875 | sha256:1857f955afe62d433621b14d8137699f6ec1ffbd31558a8e56fc2e47d39717c8 |
| crates/mu-proto/proto/mu/v1/portal.proto | 8479bea578ae12ee4ad558fad418b58a9fa12cb4 | sha256:d63ce182e09a6f9b323b9342b8af7014ddb5873cf00f1ca53af9d63e51736021 |
| crates/mu-server/src/service.rs | ed105c5ce4d53d089248d3c6b6c8533a2862ed9a | sha256:7c01a2fa183bfd7e104caef3c0cc1bbb5007dc2c0d5c6aabce6400182eff4fc6 |
| docs/src/content/docs/architecture/server-and-clients.mdx | 3e62f48493fadbf6b3c7e0157627bc60127d8fa5 | sha256:4215c8862418462868f69c55631c7eeead1eb425e11999d8c89462b9030639a1 |
| docs/src/content/docs/decisions/journal-storage.md | 0402da205462585ce50957e61814c9b2c3dfd748 | sha256:de09728f6751761924044e48561bb6cdeeb1f685b3bbd3afecbc660ad3967262 |
| docs/src/content/docs/decisions/world-type-profiles.md | 3501dd9ce25933f99c11732bf237a0cc102499ea | sha256:9b9f53802fb7b19c1ce78f05932eac7ef4dcc6ce04e0696477181559d126b8c2 |
| docs/src/content/docs/games/aresmush.md | 36327001252bb6736a7e0f1a2b59d8be39a869f1 | sha256:446711f9e6e0d6acf95e026e21da73efcd44d72bbf025708a2439dde1c734605 |
| docs/src/content/docs/games/evennia.md | d880c325ce9a51667828976d17481e10be74be67 | sha256:c7fe63e49a3a3ed8f5d0ea7bb831f6f9bae12b90e9c48b655979ae871ce9e203 |
| docs/src/content/docs/games/tinymux.md | a962f4b0034a5d14262f4032b19dcfaa8ee69485 | sha256:060ddafb993d425e9d4060d39b2336e547a67b4d92336c00eb35a3bf48f2e5ec |
| docs/src/content/docs/glossary.md | 87289b573374dc7fa35aaa9683f910213b5b6f1d | sha256:f306527c748f4e384c1d8f52ef0a1e8ea7dc5f06f1e9485b1d4135631c54bbce |
| docs/src/content/docs/guides/client.md | 93d7f5ed8484ce6d7af04e8daf29d8230b200fe2 | sha256:de0a412b0b39c48dd0be733233e1dfdc5ec3c349aaffcb51aadd2b07f50151e0 |
| docs/src/content/docs/guides/configuration.md | d29c0f62a1e5515ad35b75b8784329bc91064a70 | sha256:3b5154a0a2c7f3bda8470cb2e1ccfe0c759c5a2468845e6b8e58e9eb2edcb0c5 |
| openspec/changes/ic-lines/.openspec.yaml | 8e6b5c131a343fcb2783a83c5e2e777ab7b08f17 |  |
| openspec/changes/ic-lines/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/ic-lines/design.md | b734f468132005c4e0401eee66fc2b8131513cfd |  |
| openspec/changes/ic-lines/explore.md | c96ed70fec604de2eccf2be2b2685ef4df65a901 |  |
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
