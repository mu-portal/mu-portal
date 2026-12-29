---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-29T23:07:55+00:00
head: 85736e5db4e58860c9625c2ec6f9241328fc5d01
round: 3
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
| R-14 | verify | blocker | in-change | The test of the wake still passes when `lines` does not wake the driver. The info notice `ready` of the test ends after 5 seconds, so `port.ends()` in the driver gives a Tick, and the loop then gives out the change that waits. The clock of the test is not paused and nextest ends a test only after 60 seconds. | crates/mu-model/tests/line_styles.rs:294 — "while !names_pane(&[changes.recv().await.expect("a change")], pane) {}" | Run the test with `start_paused = true`, and assert that the tokio clock did not move between the call `lines` and the change that names the pane. Check that the test fails without the `notify_one` of `lines`. |  |  | false-test |
| R-15 | verify | blocker | in-change | I5 names `pattern.rs` as the place that enforces it, but that file only keeps the set of the rules that are off. `Watch::run` does not read the set. The check that keeps an off rule from a match is in `StyleFinder::line_with` of `line_style.rs`. | design.md > Invariants — "I5: A rule that is off runs no match until the style rules change. Enforced: `crates/mu-config/src/pattern.rs`." | Name `crates/mu-config/src/line_style.rs` in the `Enforced:` part of I5. The behavior and its test `a_failed_rule_runs_no_more` hold. |  |  | wrong-behaviour |
| R-16 | verify | blocker | in-change | The test a_style_changes_no_stream still passes when the skip of a style-only rule in route_with is removed. RuleState::apply then runs the pattern, gives no stream name, and the empty list becomes main, which is the same output. Without the skip, a style pattern that backtracks too much gives a rule error, which the session stores as an event, against I4. No test notices that. | crates/mu-cli/tests/world_config.rs:4443 — "fn a_style_changes_no_stream() {" | Make the test fail without the skip: also run `mu world match` with no flag on a style-only rule with `pattern = '^(a\|aa)+\\1b'` and a line of 40 `a`, and assert the stream main and an empty stderr. A unit test of route_with with a guard that counts zero matches does the same. |  | severity? should-fix 0.72 | false-test |
| R-18 | verify | blocker | in-change | a verification run failed and matches no matrix row: exit 100 | review > unmatched-failure — "mise run check" | map the run to a scenario or fix it |  |  | unmet-requirement |
| R-19 | verify | blocker | in-change | the requirement 'A line has a kind and no part of the theme' is PARTIAL: By a read, the code holds and each scenario has a test with the right assertion. But the tests of the scenarios `A notice`, `A line with a color of the game` and `A pane of all worlds` are in crates/mu-model/tests/lines.rs, and the only recorded run that includes that file is `mise run check`, which failed with the exit code 100 and names no test. So no recorded run shows that they pass. A passing `cargo nextest run -p mu-model --test lines --locked`, or a passing `mise run check`, closes this. | review > requirement — "A line has a kind and no part of the theme" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-20 | verify | blocker | in-change | the requirement 'A pattern that fails turns its style off in the client' is PARTIAL: The code holds by a read. The scenario `A pattern that fails in a page` says that the listener gets a change with no other input. Its only test through the listener, a_page_with_a_failed_pattern_wakes_the_driver, also passes with the wake of `Core::lines` removed, because the end of the info notice `ready` gives the driver a Tick after 5 seconds (ver-2). a_page_with_a_failed_pattern_warns reads the change from the port itself, so it does not prove the wake. | review > requirement — "A pattern that fails turns its style off in the client" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-21 | verify | blocker | in-change | the requirement 'Each part of the chrome has a style' is PARTIAL: The code holds, and the test of each scenario asserts its THEN. But no passing verification run includes the tests of four scenarios: the_tab_in_focus, the_rules_and_the_statusline, a_title_row and a_game_line_keeps_its_colors. Only `mise run check` runs them, and that run ended with exit 100 and names no failed test. A passing run of these four tests at head, or of `mise run check`, removes this reason. No change to the code or the spec is needed for it. | review > requirement — "Each part of the chrome has a style" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-22 | verify | blocker | in-change | the requirement 'A rule is a match part and actions' is PARTIAL: The code holds. No passing run proves the scenarios: a_rule_with_a_stream_loads, a_rule_with_an_unknown_field, an_action_with_no_pattern and a_field_id_in_a_rule are in no filtered run, and the one run that selects them, `mise run check`, failed with the exit code 100. Repair the failed test and give a passing run of the whole suite, or add a passing run of these tests. | review > requirement — "A rule is a match part and actions" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-23 | verify | blocker | in-change | the requirement 'The styles of the rules follow the order of the check' is PARTIAL: The code holds, and the tests of the stop and of the cut prove their scenarios. The only test of the scenario `A style changes no stream` passes with the skip of a style-only rule removed, as ver-1 says. | review > requirement — "The styles of the rules follow the order of the check" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-17 | verify | should-fix | in-change | The guide lists `match` as a value of `on`, but the parser takes only `line` or the name of a group of the pattern. So a person who writes `on = "match"` from the guide gets an error at the load. | docs/src/content/docs/guides/configuration.md:358 — "- `match`: each match of the pattern in the line. This is the default." | Remove the item `match` from the list of values in the guide, and say that a style with no `on` applies to each match. |  |  | wrong-behaviour |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-18 | blocker | accepted | Sean accepted this on 2026-12-29 with the cause unknown. One run of mise run check failed at 85736e5d and its output was not saved, so the test has no name. The full suite passed 13 times at that commit after it, and one time at 61a66d7e. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 5ded1f77f08297c95e91bbbdd197dcd5d57b99cb | 088136ba360c3c4915286e65048f28623c60c97ef850a2cc3f5a71ca9fbf1f46 | 89dbfb494b46 | approve-with-notes | 13 | 0 | 0 | 0 |  |
| 2 | plan | check | 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 919bb517b182b8d19b5670bc052678e98baa967fa5c8a5291981a21dc25b9dd9 | 6d48d2ae4d31 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 85736e5db4e58860c9625c2ec6f9241328fc5d01 | d335be1e28a88949af8b975299478c9ea513c6b7a4e88f913c8c6847223cb323 | 6d48d2ae4d31 | changes-requested | 10 | 0 | 0 | 13 |  |

## Judge

judge: 8 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A line has a kind and no part of the theme | PARTIAL | crates/mu-model/src/state.rs:325 — "let failed = line_styles::lay(session, lines);"; crates/mu-model/tests/line_styles.rs:118 — "assert_eq!((changed, runs(&rig, "Hi Aria")), (Some(want.clone()), want));"; crates/mu-model/tests/lines.rs:175 — "(LineKind::Notice(Level::Warning), "unknown command /nosuch")"; crates/mu-model/tests/lines.rs:192 — "assert_eq!((line.text.as_str(), line.runs), ("ab", vec![red]));"; crates/mu-model/tests/lines.rs:284 — "(Some(ARIA), "hi")" | By a read, the code holds and each scenario has a test with the right assertion. But the tests of the scenarios `A notice`, `A line with a color of the game` and `A pane of all worlds` are in crates/mu-model/tests/lines.rs, and the only recorded run that includes that file is `mise run check`, which failed with the exit code 100 and names no test. So no recorded run shows that they pass. A passing `cargo nextest run -p mu-model --test lines --locked`, or a passing `mise run check`, closes this. | 3 |
| A style of a rule changes only the fields that it names | MET | crates/mu-model/src/state/line_styles.rs:227 — "fg: look.fg.unwrap_or(game.fg),"; crates/mu-model/src/state/line_styles.rs:220 — "let game = if self.reset == Some(true) {"; crates/mu-model/src/state/line_styles/tests.rs:48 — "assert_eq!(join(&game, &[(0..4, me)]), [run(0, 4, want)]);"; crates/mu-model/src/state/line_styles/tests.rs:60 — "[run(0, 4, colors(GREEN, Color::Default))]"; crates/mu-model/src/state/line_styles/tests.rs:74 — "[run(0, 4, colors(YELLOW, Color::Default))]"; crates/mu-model/src/state/line_styles/tests.rs:90 — "[run(0, 2, bold(RED)), run(2, 4, bold(BLUE))]" |  | 3 |
| The earlier rule wins each field | MET | crates/mu-model/src/state/line_styles.rs:208 — "look.fg = look.fg.or(later.fg);"; crates/mu-model/src/state/line_styles.rs:167 — "piece.reset = piece.reset.or(style.reset());"; crates/mu-model/src/state/line_styles/tests.rs:102 — "assert_eq!(join(&[], &[(0..4, mine), (0..4, all)]), [run(0, 4, red)]);"; crates/mu-model/src/state/line_styles/tests.rs:111 — "[run(0, 3, colors(CYAN, BLUE)), run(3, 7, colors(RED, BLUE))]"; crates/mu-model/src/state/line_styles/tests.rs:122 — "[run(0, 4, colors(RED, Color::Default))]" |  | 3 |
| Only a line of the game gets the style of a rule | MET | crates/mu-model/src/server.rs:403 — "&& event.source.as_known() == Some(Source::SOURCE_GAME))"; crates/mu-model/src/state.rs:593 — "let lines = lines.filter_map(\|line\| Some((panes.game(id, line.number)?, line)));"; crates/mu-model/tests/line_styles.rs:137 — "[(Some(ARIA), vec![bold(0, 4)]), (Some(BRYN), Vec::new())]"; crates/mu-model/tests/line_styles.rs:162 — "assert_eq!(got, [plain("Aria"), plain("> Aria"), plain("Aria")]);"; crates/mu-model/tests/line_styles.rs:177 — "assert_eq!(got, [Vec::new(), Vec::new()]);" |  | 3 |
| A change of the style rules changes the lines that a pane holds | MET | crates/mu-model/src/state.rs:363 — "self.restyle(world);"; crates/mu-model/src/state/lines.rs:451 — "pane.styles += 1;"; crates/mu-tui/src/window.rs:417 — "if self.styles != styles {"; crates/mu-model/tests/line_styles.rs:187 — "assert!(names_pane(&rig.changed(), rig.main(ARIA)));"; crates/mu-model/tests/line_styles.rs:213 — "assert_eq!(runs(&rig, "Aria"), [color(0, 4, 1)]);"; crates/mu-model/tests/line_styles.rs:204 — "(before.0 + 1, vec![bold(9000, 9004)])"; crates/mu-model/tests/line_styles.rs:224 — "assert_eq!((before, runs(&rig, "ab")), (vec![bold(0, 2)], Vec::new()));"; crates/mu-model/tests/line_styles.rs:233 — "assert!(!names_pane(&rig.changed(), rig.main(ARIA)));"; crates/mu-cli/tests/client.rs:4413 — "wait_cells(&client, "Aria", \|look\| look.fg == vt100::Color::Idx(5)).await;" |  | 3 |
| A pattern that fails turns its style off in the client | PARTIAL | crates/mu-config/src/pattern.rs:291 — "self.turn_off(subject);"; crates/mu-config/src/line_style.rs:323 — "if *spent > PASS_BUDGET && !self.guard.is_off(&rule.name) {"; crates/mu-model/src/core.rs:91 — "self.shared.wake.notify_one();"; crates/mu-model/tests/line_styles.rs:249 — "assert_eq!(warnings.len(), 1, "{warnings:?}");"; crates/mu-model/tests/line_styles.rs:294 — "while !names_pane(&[changes.recv().await.expect("a change")], pane) {}"; crates/mu-config/src/line_style.rs:515 — "assert_eq!(pass(&mut finder, &mut guard, 2), [false, false]);"; crates/mu-config/src/line_style.rs:564 — "assert_eq!(guard.calls, 6);" | The code holds by a read. The scenario `A pattern that fails in a page` says that the listener gets a change with no other input. Its only test through the listener, a_page_with_a_failed_pattern_wakes_the_driver, also passes with the wake of `Core::lines` removed, because the end of the info notice `ready` gives the driver a Tick after 5 seconds (ver-2). a_page_with_a_failed_pattern_warns reads the change from the port itself, so it does not prove the wake. | 3 |
| A failed rule stays off until the style rules change | MET | crates/mu-model/src/state/line_styles.rs:44 — "if self.listed == listed {"; crates/mu-model/src/state/line_styles.rs:62 — "self.finder = StyleFinder::new(rules, UNTIL);"; crates/mu-model/tests/line_styles.rs:305 — "assert_eq!((runs(&rig, "aab"), warnings(&rig).len()), (Vec::new(), 1));"; crates/mu-model/tests/line_styles.rs:315 — "assert_eq!(runs(&rig, "aab"), [bold(0, 3)]);" |  | 3 |
| A rule that the client cannot read is off | MET | crates/mu-model/src/state/line_styles.rs:52 — "Err(reason) => unread.push(format!("; crates/mu-model/src/state.rs:365 — "self.warn_of_rule(world, &text);"; crates/mu-model/tests/line_styles.rs:326 — "assert_eq!(runs(&rig, "Aria"), [bold(0, 4)]);"; crates/mu-model/tests/line_styles.rs:332 — "assert!(two.contains("two") && two.contains("blink"), "{two}");" |  | 3 |
| A panic in a match does not end the client | MET | crates/mu-tui/src/screen.rs:133 — "if in_match() {"; crates/mu-config/src/pattern.rs:179 — "IN_MATCH.set(self.0);"; crates/mu-tui/tests/screen.rs:251 — "(ran.load(Ordering::Relaxed), restore.panicked()),"; crates/mu-tui/tests/screen.rs:273 — "(true, Some(Panic::Task))" |  | 3 |
| Each part of the chrome has a style | PARTIAL | crates/mu-model/src/state/line_styles.rs:227 — "fg: look.fg.unwrap_or(game.fg),"; crates/mu-tui/src/window.rs:148 — "LineKind::Game \| LineKind::Echo(Sender::Player) => (line.text, spans_of(&line.runs)),"; crates/mu-tui/src/pane.rs:1019 — "let style = link_at(offset).map_or(own, \|_\| over(link_style, own));"; crates/mu-cli/tests/client.rs:4402 — ".all(\|look\| look.fg == rgb(229, 192, 123) && look.bold)"; crates/mu-cli/tests/client.rs:4252 — ".all(\|look\| look.fg == rgb(168, 157, 141) && !look.bold),"; crates/mu-cli/tests/client.rs:4295 — "rule.iter().all(\|(_, look)\| look.fg == rgb(92, 99, 112))"; crates/mu-cli/tests/client.rs:4319 — "looks.iter().all(\|look\| look.fg == rgb(168, 157, 141)),"; crates/mu-cli/tests/client.rs:4364 — "&& red.iter().all(\|look\| look.fg == vt100::Color::Idx(1))" | The code holds, and the test of each scenario asserts its THEN. But no passing verification run includes the tests of four scenarios: the_tab_in_focus, the_rules_and_the_statusline, a_title_row and a_game_line_keeps_its_colors. Only `mise run check` runs them, and that run ended with exit 100 and names no failed test. A passing run of these four tests at head, or of `mise run check`, removes this reason. No change to the code or the spec is needed for it. | 3 |
| ListWorlds gives the style rules of a world | MET | crates/mu-core/src/rules.rs:362 — "let Some(last) = compiled.iter().rposition(\|rule\| rule.style.is_some()) else {"; crates/mu-core/src/rules.rs:368 — ".filter(\|rule\| rule.stop \|\| rule.style.is_some())"; crates/mu-server/src/service.rs:1360 — "line_styles: Some(convert::line_styles(&line_styles)).into(),"; crates/mu-model/src/server.rs:530 — "self.learn_styles(id, styles.unwrap_or_default());"; crates/mu-cli/tests/live_settings.rs:395 — "assert_eq!(style_names(&server).await, ["quiet", "me"]);"; crates/mu-cli/tests/live_settings.rs:407 — "assert_eq!(style_names(&server).await, [""; 0]);" |  | 3 |
| A change of the style rules counts in the watch | MET | crates/mu-core/src/session.rs:347 — "line_styles: self.rules.styles(self.match_kib),"; crates/mu-core/src/session.rs:839 — "let changed = *published != settings;"; crates/mu-core/src/session.rs:846 — "self.parts.router.changed();"; crates/mu-cli/tests/live_settings.rs:417 — "(1, Some("\\"blue\\""))"; crates/mu-cli/tests/live_settings.rs:440 — "assert_eq!(style_names(&server).await, ["me"]);"; crates/mu-cli/tests/live_settings.rs:448 — "assert_eq!((rise, styles.match_kib), (1, 16));"; crates/mu-cli/tests/live_settings.rs:458 — "assert_eq!(rise, 0);" |  | 3 |
| A rule is a match part and actions | PARTIAL | crates/mu-core/src/rules.rs:41 — "const ACTIONS: &[&str] = &["stream", "stop", "style"];"; crates/mu-core/src/rules.rs:207 — "return Err(field_error(name, key, "is not a field of a rule"));"; crates/mu-cli/tests/world_config.rs:2200 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "colour"]);"; crates/mu-cli/tests/world_config.rs:1745 — "fails_naming(&config.list(), &["games/alpha.toml", "rules.chan.id"]);" | The code holds. No passing run proves the scenarios: a_rule_with_a_stream_loads, a_rule_with_an_unknown_field, an_action_with_no_pattern and a_field_id_in_a_rule are in no filtered run, and the one run that selects them, `mise run check`, failed with the exit code 100. Repair the failed test and give a passing run of the whole suite, or add a passing run of these tests. | 3 |
| The action style is a table of fields | MET | crates/mu-config/src/line_style.rs:113 — "_ if FIELDS.contains(&field) => self.look.set_look(field, value)?,"; crates/mu-core/src/rules.rs:176 — ".ok_or_else(\|\| field_error(name, "style", "must be a table"))?;"; crates/mu-cli/tests/world_config.rs:4377 — "&["games/alpha.toml", "rules.chan.style.colour"],"; crates/mu-cli/tests/world_config.rs:4395 — "refuses_style("{ bg = 256 }", "rules.me.style.bg");"; crates/mu-cli/tests/world_config.rs:4415 — "refuses_style("{ on = \\"line\\" }", "rules.me.style");" |  | 3 |
| A rule with style takes no until | MET | crates/mu-core/src/rules.rs:172 — "return Err(field_error(name, "style", "does not go with until"));"; crates/mu-cli/tests/world_config.rs:4438 — "&["games/alpha.toml", "rules.who.style", "until"]," |  | 3 |
| The field on chooses the text of a style | MET | crates/mu-config/src/line_style.rs:105 — "if !pattern.capture_names().flatten().any(\|name\| name == text) {"; crates/mu-config/src/line_style.rs:381 — "found.push(0..len);"; crates/mu-config/src/line_style.rs:411 — "found.retain(\|bytes\| !bytes.is_empty());"; crates/mu-cli/tests/world_config.rs:4517 — "["me 0-4 bold, me 14-18 bold"]"; crates/mu-cli/tests/world_config.rs:4539 — "["x 0-2 bold", ""]"; crates/mu-cli/tests/world_config.rs:4562 — "["x 4-7 bold"]" |  | 3 |
| The styles of the rules follow the order of the check | PARTIAL | crates/mu-config/src/line_style.rs:339 — "if rule.stop {"; crates/mu-core/src/rules.rs:368 — ".filter(\|rule\| rule.stop \|\| rule.style.is_some())"; crates/mu-core/src/rules.rs:444 — "if rule.only_styles() \|\| self.matches.is_off(&rule.name) {"; crates/mu-cli/tests/world_config.rs:4591 — "assert_eq!(first_fields(&text), ["", "me 0-4 bold"]);"; crates/mu-cli/tests/world_config.rs:4613 — "["end 8191-8192 bold"]" | The code holds, and the tests of the stop and of the cut prove their scenarios. The only test of the scenario `A style changes no stream` passes with the skip of a style-only rule removed, as ver-1 says. | 3 |
| `mu world match --styles` shows the styles of each line | MET | crates/mu-cli/src/world.rs:662 — "let _ = writeln!(text, "{}\\t{line}", styles_field(&finder, &plain, &spans));"; crates/mu-cli/src/world.rs:76 — "#[arg(long, conflicts_with_all = ["names", "pages"])]"; crates/mu-cli/tests/world_config.rs:4458 — ""b 3-7 bold, a 0-2 fg=red\\tHi Aria\\n\\tBob\\n""; crates/mu-cli/tests/world_config.rs:4469 — "assert_eq!(error.lines().count(), 1, "{error}");"; crates/mu-cli/tests/world_config.rs:4484 — "error.contains("--styles") && error.contains(flag)," |  | 3 |
| The form of a printed style | MET | crates/mu-cli/src/world.rs:670 — "let place = \|byte: usize\| plain[..byte].chars().count();"; crates/mu-config/src/line_style.rs:204 — "ThemeValue::Bool(false) => write!(f, "{field}=false")?,"; crates/mu-cli/tests/world_config.rs:4495 — "["me 3-7 reset fg=#e5c07b bg=17 bold underline=false"]"; crates/mu-cli/tests/world_config.rs:4506 — "["me 2-6 bold"]" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A notice | crates/mu-model/tests/lines.rs: a_notice_has_its_kind | covered | pass | 3 |
| A line with a color of the game | crates/mu-model/tests/lines.rs: a_game_color_is_a_run | covered | pass | 3 |
| A pane of all worlds | crates/mu-model/tests/lines.rs: a_line_names_its_owner | covered | pass | 3 |
| A line with a color of a rule | crates/mu-model/tests/line_styles.rs: a_rule_colors_a_new_line_and_a_page | covered | pass | 3 |
| The background of the game stays | crates/mu-model/src/state/line_styles/tests.rs: the_background_of_the_game_stays | covered | pass | 3 |
| One part goes | crates/mu-model/src/state/line_styles/tests.rs: one_part_of_the_game_goes | covered | pass | 3 |
| A reset | crates/mu-model/src/state/line_styles/tests.rs: a_reset_clears_the_style_of_the_game | covered | pass | 3 |
| A match over two styles of the game | crates/mu-model/src/state/line_styles/tests.rs: a_match_over_two_styles_of_the_game | covered | pass | 3 |
| Two rules on one name | crates/mu-model/src/state/line_styles/tests.rs: two_rules_on_one_name | covered | pass | 3 |
| A name in a styled line | crates/mu-model/src/state/line_styles/tests.rs: a_name_in_a_styled_line | covered | pass | 3 |
| A reset of a later rule | crates/mu-model/src/state/line_styles/tests.rs: a_reset_of_a_later_rule | covered | pass | 3 |
| A pane of two worlds | crates/mu-model/tests/line_styles.rs: a_pane_of_two_worlds_uses_the_rules_of_each | covered | pass | 3 |
| Lines that are not from the game | crates/mu-model/tests/line_styles.rs: only_a_line_of_the_game_gets_a_style | covered | pass | 3 |
| A line of a search | crates/mu-model/tests/line_styles.rs: a_search_shows_no_style_of_a_rule | covered | pass | 3 |
| A new rule on an old line | crates/mu-model/tests/line_styles.rs: a_new_rule_styles_an_old_line | covered | pass | 3 |
| A rule goes | crates/mu-model/tests/line_styles.rs: a_rule_that_goes_leaves_the_game_style | covered | pass | 3 |
| Another cut | crates/mu-model/tests/line_styles.rs: another_cut_styles_an_old_line | covered | pass | 3 |
| A rule goes off | crates/mu-model/tests/line_styles.rs: a_rule_that_goes_off_names_the_pane | covered | pass | 3 |
| The same rules | crates/mu-model/tests/line_styles.rs: the_same_rules_change_nothing | covered | pass | 3 |
| A line on the screen | crates/mu-cli/tests/client.rs: a_reload_colors_a_shown_line | covered | pass | 3 |
| A pattern that backtracks too much | crates/mu-model/tests/line_styles.rs: a_failed_pattern_warns_one_time | covered | pass | 3 |
| A pattern that fails in a page | crates/mu-model/tests/line_styles.rs: a_page_with_a_failed_pattern_warns | partial | pass | 3 |
| A slow match | crates/mu-config/src/line_style.rs: a_slow_match | covered | pass | 3 |
| A page that takes too long | crates/mu-config/src/line_style.rs: a_page_that_takes_too_long | covered | pass | 3 |
| A page at the limit | crates/mu-config/src/line_style.rs: a_page_at_the_limit | covered | pass | 3 |
| A panic of the engine | crates/mu-config/src/line_style.rs: a_panic_of_the_engine | covered | pass | 3 |
| A connect keeps the rule off | crates/mu-model/tests/line_styles.rs: a_connect_keeps_a_failed_rule_off | covered | pass | 3 |
| Another rule turns it on | crates/mu-model/tests/line_styles.rs: another_rule_turns_a_failed_rule_on | covered | pass | 3 |
| Two bad rules and a good one | crates/mu-model/tests/line_styles.rs: a_rule_that_the_client_cannot_read | covered | pass | 3 |
| A panic in a match | crates/mu-tui/tests/screen.rs: a_panic_in_a_match_runs_no_hook | covered | pass | 3 |
| A panic after a match | crates/mu-tui/tests/screen.rs: a_panic_after_a_match_runs_the_hook | covered | pass | 3 |
| The tab in focus | crates/mu-cli/tests/client.rs: the_tab_in_focus | covered | pass | 3 |
| The rules and the statusline | crates/mu-cli/tests/client.rs: the_rules_and_the_statusline | covered | pass | 3 |
| A title row | crates/mu-cli/tests/client.rs: a_title_row | covered | pass | 3 |
| A game line keeps its colors | crates/mu-cli/tests/client.rs: a_game_line_keeps_its_colors | covered | pass | 3 |
| A line rule colors a name | crates/mu-cli/tests/client.rs: a_line_rule_colors_a_name | covered | pass | 3 |
| A style and the stop before it | crates/mu-cli/tests/live_settings.rs: list_worlds_gives_the_style_rules | covered | pass | 3 |
| A world with no style | crates/mu-cli/tests/live_settings.rs: list_worlds_of_a_world_with_no_style | covered | pass | 3 |
| A new color | crates/mu-cli/tests/live_settings.rs: a_new_style_counts_in_the_watch | covered | pass | 3 |
| A world with no session | crates/mu-cli/tests/live_settings.rs: a_new_style_of_a_world_with_no_session | covered | pass | 3 |
| Another cut | crates/mu-cli/tests/live_settings.rs: a_new_match_kib_of_a_style | covered | pass | 3 |
| Another stream | crates/mu-cli/tests/live_settings.rs: a_new_stream_does_not_count | covered | pass | 3 |
| A rule with a stream loads | crates/mu-cli/tests/world_config.rs: a_rule_with_a_stream_loads | covered | pass | 3 |
| An unknown field | crates/mu-cli/tests/world_config.rs: a_rule_with_an_unknown_field | covered | pass | 3 |
| A rule with no action | crates/mu-cli/tests/world_config.rs: a_rule_with_no_action | covered | pass | 3 |
| An action with no pattern | crates/mu-cli/tests/world_config.rs: an_action_with_no_pattern | covered | pass | 3 |
| A field id in a rule | crates/mu-cli/tests/world_config.rs: a_field_id_in_a_rule | covered | pass | 3 |
| A style of each field loads | crates/mu-cli/tests/world_config.rs: a_style_of_each_field_loads | covered | pass | 3 |
| An unknown field of a style | crates/mu-cli/tests/world_config.rs: an_unknown_field_of_a_style | covered | pass | 3 |
| A bad color | crates/mu-cli/tests/world_config.rs: a_bad_color_of_a_style | covered | pass | 3 |
| An index past the last color | crates/mu-cli/tests/world_config.rs: an_index_past_the_last_color | covered | pass | 3 |
| An attribute that is no boolean | crates/mu-cli/tests/world_config.rs: an_attribute_that_is_no_boolean | covered | pass | 3 |
| A style that sets nothing | crates/mu-cli/tests/world_config.rs: a_style_that_sets_nothing | covered | pass | 3 |
| A style that is no table | crates/mu-cli/tests/world_config.rs: a_style_that_is_no_table | covered | pass | 3 |
| A style on a capture | crates/mu-cli/tests/world_config.rs: a_style_on_a_capture | covered | pass | 3 |
| Each match | crates/mu-cli/tests/world_config.rs: a_style_on_each_match | covered | pass | 3 |
| The whole line | crates/mu-cli/tests/world_config.rs: a_style_on_the_line | covered | pass | 3 |
| A match with no text on the whole line | crates/mu-cli/tests/world_config.rs: a_style_on_a_line_with_no_match_text | covered | pass | 3 |
| A named group | crates/mu-cli/tests/world_config.rs: a_style_on_a_group | covered | pass | 3 |
| A group that did not take part | crates/mu-cli/tests/world_config.rs: a_style_on_a_group_with_no_part | covered | pass | 3 |
| A match with no text | crates/mu-cli/tests/world_config.rs: a_style_on_an_empty_match | covered | pass | 3 |
| A group that the pattern does not have | crates/mu-cli/tests/world_config.rs: a_style_on_an_unknown_group | covered | pass | 3 |
| A stop before a style | crates/mu-cli/tests/world_config.rs: a_stop_before_a_style | covered | pass | 3 |
| A stop of the rule itself | crates/mu-cli/tests/world_config.rs: a_stop_with_a_style | covered | pass | 3 |
| A stop on the lines of a capture | crates/mu-cli/tests/world_config.rs: a_stop_of_a_capture_and_a_style | covered | pass | 3 |
| A style changes no stream | crates/mu-cli/tests/world_config.rs: a_style_changes_no_stream | covered | pass | 3 |
| A word after the cut | crates/mu-cli/tests/world_config.rs: a_style_after_the_cut | covered | pass | 3 |
| Two rules on a line | crates/mu-cli/tests/world_config.rs: styles_of_two_rules | covered | pass | 3 |
| A pattern that backtracks too much | crates/mu-cli/tests/world_config.rs: styles_of_a_slow_pattern | covered | pass | 3 |
| Two flags | crates/mu-cli/tests/world_config.rs: styles_and_names_conflict | covered | pass | 3 |
| Each kind of field | crates/mu-cli/tests/world_config.rs: each_kind_of_field_of_a_style | covered | pass | 3 |
| Characters and color codes | crates/mu-cli/tests/world_config.rs: styles_count_characters | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-config -p mu-core --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked` (round 3)
- exit 0: `cargo nextest run -p mu-config --test theme --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/style|index_past|no_boolean/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_on_a_capture)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --locked -E 'test(/line_style/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_changes_no_stream)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/style|match/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/a_style_on/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/a_stop|after_the_cut/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(/list_worlds/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(/a_new_style|a_new_match_kib|a_new_stream/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/line_styles/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(=new_styles_reload_the_window)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test screen --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(/a_line_rule_colors|a_reload_colors/)'` (round 3)
- exit 0: `mise run lint:changes` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=one_rule_colors_a_name_in_five_worlds)'` (round 3)
- exit 100: `mise run check` (round 3)
- exit 0: `mise run docs:check` (round 3)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_notice_has_its_kind)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_game_color_is_a_run)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_line_names_its_owner)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_rule_colors_a_new_line_and_a_page)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)the_background_of_the_game_stays$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)one_part_of_the_game_goes$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)a_reset_clears_the_style_of_the_game$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)a_match_over_two_styles_of_the_game$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)two_rules_on_one_name$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)a_name_in_a_styled_line$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)a_reset_of_a_later_rule$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_pane_of_two_worlds_uses_the_rules_of_each)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=only_a_line_of_the_game_gets_a_style)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_search_shows_no_style_of_a_rule)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_new_rule_styles_an_old_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_rule_that_goes_leaves_the_game_style)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=another_cut_styles_an_old_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_rule_that_goes_off_names_the_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=the_same_rules_change_nothing)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reload_colors_a_shown_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_failed_pattern_warns_one_time)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_page_with_a_failed_pattern_warns)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --lib --locked -E 'test(/(^|::)a_slow_match$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --lib --locked -E 'test(/(^|::)a_page_that_takes_too_long$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --lib --locked -E 'test(/(^|::)a_page_at_the_limit$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-config --lib --locked -E 'test(/(^|::)a_panic_of_the_engine$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_connect_keeps_a_failed_rule_off)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=another_rule_turns_a_failed_rule_on)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_rule_that_the_client_cannot_read)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test screen --locked -E 'test(=a_panic_in_a_match_runs_no_hook)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test screen --locked -E 'test(=a_panic_after_a_match_runs_the_hook)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_tab_in_focus)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_rules_and_the_statusline)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_title_row)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_game_line_keeps_its_colors)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_line_rule_colors_a_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=list_worlds_gives_the_style_rules)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=list_worlds_of_a_world_with_no_style)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=a_new_style_counts_in_the_watch)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=a_new_style_of_a_world_with_no_session)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=a_new_match_kib_of_a_style)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=a_new_stream_does_not_count)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_a_stream_loads)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_an_unknown_field)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_no_action)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_action_with_no_pattern)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_field_id_in_a_rule)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_of_each_field_loads)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_unknown_field_of_a_style)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_bad_color_of_a_style)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_index_past_the_last_color)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_attribute_that_is_no_boolean)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_that_sets_nothing)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_that_is_no_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_on_a_capture)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_on_each_match)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_on_the_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_on_a_line_with_no_match_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_on_a_group)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_on_a_group_with_no_part)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_on_an_empty_match)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_on_an_unknown_group)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_stop_before_a_style)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_stop_with_a_style)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_stop_of_a_capture_and_a_style)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_changes_no_stream)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_after_the_cut)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=styles_of_two_rules)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=styles_of_a_slow_pattern)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=styles_and_names_conflict)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=each_kind_of_field_of_a_style)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=styles_count_characters)'` (round 3)

## Dropped

None.

## Lens notes

- verify: The run `mise run check` failed with the exit code 100, which cargo nextest gives for a failed test. The record names no test and no output is in the handoff directory, so the cause is unknown. Task 7.3 is marked done and says that each check passes. The controller must name the failed test before the archive.
- verify: `## Not covered` of design.md says that the guide tells that a group with the name `line` cannot be chosen. The guide does not say so.
- verify: No test checks that a rule which goes off in the middle of a page also loses the spans of the earlier lines of that page. `StyleFinder::styles` does it by a read.
- verify: The run `mise run check` of verification-runs.txt ended with exit 100, and the handoff holds no output of it. So the failed step or test is unknown, and task 7.3 is ticked although its command failed in the recorded run.
- verify: Logs of the session at /private/tmp/claude-501/s/241841049290/scratchpad (check.log, check1.log, check2.log, load1.log, load2.log, load3.log) each show 7217 tests passed. check.log shows a pass of each of the four tests that the grade names. The logs name no commit, so they do not count as a verification run at head. Together with the failed run they point to a failure that comes and goes.
- verify: This batch judged the decisions on the path of its requirement only: D1, D5, D6, D7 and D8 in mu-model and mu-tui, and the finder of D3. It found no drift there. It did not check D2, D4, D9 and D10.
- verify: verification-runs.txt records exit 100 for `mise run check` and names no failing test, so this batch cannot say what failed. The two live_settings runs that cover this batch exit 0. Task 7.3 says that each check passes, so the controller must find the failing test before the archive.
- verify: A world with no style rule gives `match_kib` 0, not the value of the world. The comment in portal.proto says so. This batch reads the requirement as the `match_kib` that goes with the given rules, so the grade stays MET. A stricter reading of `for each world` would need a clearer sentence in the spec.
- verify: The count of `Another cut` also rises through `NameSettings.match_kib`, which `Published` held before this change. So only the second value of the assertion, `styles.match_kib`, proves the new code.
- verify: No test of this batch reads the field `stop` of a listed rule, or lists a world that has a rule with `stop` and no rule with `style`. The code handles both, and no scenario names them.
- verify: The run `mise run check` ended with the exit code 100, the code of nextest for a failed test. The handoff names no test and holds no log, so this batch could not find the failed test. Task 7.3 is ticked and says that each check passes.
- verify: By a read of the code and the tests, nothing in the five tests of `A rule is a match part and actions` looks broken. The grade is PARTIAL only because no passing run holds them.
- verify: This batch read D3, D4 and D10 as far as its requirements need them. The other decisions belong to the requirements of the other batches.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-model/spec.md","Scenario: A connect turns the rule on again"],"the core runs `slow` on that line, and the text `aab` is bold"] | resolved | resolved in round 3 from fixed 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  |  | pap-1: In the terminal client a connect does not keep a failed rule on: D8 makes the window read its old lines again, and the line that failed turns the rule off again, with a new warning, before a new line comes.; ped-3: A connect does not turn a failed rule on for the pane that still holds the failing line. The connect raises the number of the pane, the client reads its page again, the old line fails again, and the rule is off with a second warning before the next line comes. The planned test can pass because it need not read a page between the connect and the line. |
| R-2 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: Joined styles become plain runs"],"so the color of a rule wins over the color of a link"] | resolved | resolved in round 3 from fixed 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  |  | D6 says that the color of a rule wins over the color of a link, but the TUI drops a default color and an attribute that is off, so a rule with `fg = "default"` or `underline = false` leaves a link in the link style. |
| R-3 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Goals / Non-Goals"],"A bad pattern costs a client one short pause and no more."] | resolved | resolved in round 3 from fixed 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  |  | The goal that a bad pattern costs one short pause has no enforcement point for a page. The guard judges one rule on one line, so a pattern that stays just under the backtrack limit on each line never goes off and holds the core lock for the sum of a page of 200 to 1000 lines. |
| R-4 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Requirement: A pattern that fails turns its style off in the client"],"A result of a slow match SHALL stand for its line."] | resolved | resolved in round 3 from fixed 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  |  | The spec says that the result of a slow match stands for its line, and the pane cannot keep it. The rule goes off on that line, the number of the pane rises, and the client reads the line again with the rule off, so the style goes. Only a unit test of the finder covers the sentence. |
| R-5 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: `World` carries the style rules"],"A client that cannot read a rule, because the pattern does not compile or a field is unknown, counts it as a rule that failed (D7)."] | resolved | resolved in round 3 from fixed 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  |  | D4 states that a rule which the client cannot read counts as a failed rule, and no task creates or tests that path. Without it, one unknown field or one pattern of a newer server can drop the whole list or go off with no warning. |
| R-6 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Requirement: A change of the style rules counts in the watch"],"WHEN a reload changes the style rules or the `match_kib` of a listed world"] | resolved | resolved in round 3 from fixed 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  |  | The requirement makes a change of `match_kib` alone count in the watch, and no scenario and no test changes only that value, neither at the server nor in the core that compares the rules. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D7: A failed rule goes off, for one world, with one warning"],"The call wakes the driver only if an error came."] | resolved | resolved in round 3 from fixed 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  |  | No named test covers a pattern that fails first in a page read, which is the usual path: a reload adds a bad pattern while old lines are on the screen. D7 gives that path its own notice and wake, and the scenario of the warning sends new lines only. |
| R-8 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","4. The way to a client"],"cargo nextest run -p mu-cli --test live_settings --locked -E 'test(/count/)'"] | resolved | resolved in round 3 from fixed 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  |  | The verification of task 4.2 does not run one of its three tests. The filter takes names with `count`, and `a_new_style_of_a_world_with_no_session` does not hold that text, so the task passes with the case of a world with no session broken or missing. |
| R-9 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D3: A module `line_style` of `mu-config` holds the rules, the checks and the finder"],"An engine error turns the rule off too, as the name finder does"] | resolved | resolved in round 3 from fixed 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  |  | D2 does not move the off-policy of guarded_captures in mu-core (engine error turns off, panic text replaced), so StyleFinder in mu-config must write it a second time. |
| R-10 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D4: `World` carries the style rules"],"a map from a field to its value as TOML text, the form of the theme in `GetClientConfigResponse`"] | resolved | resolved in round 3 from fixed 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  | severity? suggestion 0.85 | D4 sends a style as field-to-TOML-text like the theme reply, but names no shared encode or decode; theme.rs does both inline in Theme::to_reply and from_reply. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/client-model/spec.md","Requirement: A style of a rule changes only the fields that it names"],"`false` SHALL turn an attribute off, and `default` SHALL give the color of the terminal"] | resolved | resolved in round 3 from fixed 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  | severity? should-fix 0.71 | On a URL, a rule with `fg = "default"` or `underline = false` has no effect on the screen. The core gives plain runs, and the terminal client then reads the default color as no color and lays the theme part `link` under it. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D4: `World` carries the style rules"],"The style has `reset`, `on` and a map from a field to its value as TOML text"] | resolved | resolved in round 3 from fixed 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  |  | A style goes to a map of TOML texts at the server and back through the parser in the client, and only fixed examples test that trip. The domain holds each color form, three states of each attribute, `reset` and any group name in `on`. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/line-rules/spec.md","Requirement: The field on chooses the text of a style"],"A match or a group with no text SHALL get no style."] | resolved | resolved in round 3 from fixed 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  | severity? should-fix 0.64 | Two edges of `on = "line"` have no stated result: a pattern that matches with no text, such as `^`, on a line with text, and `^$` on an empty line. One sentence gives the whole line a style if the pattern matches, and another gives a match with no text none. |
| R-14 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-model/tests/line_styles.rs",294] | fixed | a49be7629fb3a76d84d7fbf20901aaf95edc7ef2 | 3 |  |  | The test of the wake still passes when `lines` does not wake the driver. The info notice `ready` of the test ends after 5 seconds, so `port.ends()` in the driver gives a Tick, and the loop then gives out the change that waits. The clock of the test is not paused and nextest ends a test only after 60 seconds. |
| R-15 | 3 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I5: A rule that is off runs no match until the style rules change. Enforced: `crates/mu-config/src/pattern.rs`."] | fixed | 61a66d7e1a9b4bcd3c7c4ec748f7e2843be5174b | 3 |  |  | I5 names `pattern.rs` as the place that enforces it, but that file only keeps the set of the rules that are off. `Watch::run` does not read the set. The check that keeps an off rule from a match is in `StyleFinder::line_with` of `line_style.rs`. |
| R-16 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/world_config.rs",4443] | fixed | a49be7629fb3a76d84d7fbf20901aaf95edc7ef2 | 3 |  | severity? should-fix 0.72 | The test a_style_changes_no_stream still passes when the skip of a style-only rule in route_with is removed. RuleState::apply then runs the pattern, gives no stream name, and the empty list becomes main, which is the same output. Without the skip, a style pattern that backtracks too much gives a rule error, which the session stores as an event, against I4. No test notices that. |
| R-17 | 3 | 3 | should-fix | in-change | wrong-behaviour | ["path","docs/src/content/docs/guides/configuration.md",358] | fixed | 8c4f2d73c0387bf864b61a167d99cce2bd1678dc | 3 |  |  | The guide lists `match` as a value of `on`, but the parser takes only `line` or the name of a group of the pattern. So a person who writes `on = "match"` from the guide gets an error at the load. |
| R-18 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"mise run check"] | accepted | ticket: none; reason: Sean accepted this on 2026-12-29 with the cause unknown. One run of mise run check failed at 85736e5d and its output was not saved, so the test has no name. The full suite passed 13 times at that commit after it, and one time at 61a66d7e. |  | operator override |  | a verification run failed and matches no matrix row: exit 100 |
| R-19 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A line has a kind and no part of the theme"] | fixed | 61a66d7e1a9b4bcd3c7c4ec748f7e2843be5174b | 3 |  |  | the requirement 'A line has a kind and no part of the theme' is PARTIAL: By a read, the code holds and each scenario has a test with the right assertion. But the tests of the scenarios `A notice`, `A line with a color of the game` and `A pane of all worlds` are in crates/mu-model/tests/lines.rs, and the only recorded run that includes that file is `mise run check`, which failed with the exit code 100 and names no test. So no recorded run shows that they pass. A passing `cargo nextest run -p mu-model --test lines --locked`, or a passing `mise run check`, closes this. |
| R-20 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A pattern that fails turns its style off in the client"] | fixed | a49be7629fb3a76d84d7fbf20901aaf95edc7ef2 | 3 |  |  | the requirement 'A pattern that fails turns its style off in the client' is PARTIAL: The code holds by a read. The scenario `A pattern that fails in a page` says that the listener gets a change with no other input. Its only test through the listener, a_page_with_a_failed_pattern_wakes_the_driver, also passes with the wake of `Core::lines` removed, because the end of the info notice `ready` gives the driver a Tick after 5 seconds (ver-2). a_page_with_a_failed_pattern_warns reads the change from the port itself, so it does not prove the wake. |
| R-21 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Each part of the chrome has a style"] | fixed | 61a66d7e1a9b4bcd3c7c4ec748f7e2843be5174b | 3 |  |  | the requirement 'Each part of the chrome has a style' is PARTIAL: The code holds, and the test of each scenario asserts its THEN. But no passing verification run includes the tests of four scenarios: the_tab_in_focus, the_rules_and_the_statusline, a_title_row and a_game_line_keeps_its_colors. Only `mise run check` runs them, and that run ended with exit 100 and names no failed test. A passing run of these four tests at head, or of `mise run check`, removes this reason. No change to the code or the spec is needed for it. |
| R-22 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A rule is a match part and actions"] | fixed | 61a66d7e1a9b4bcd3c7c4ec748f7e2843be5174b | 3 |  |  | the requirement 'A rule is a match part and actions' is PARTIAL: The code holds. No passing run proves the scenarios: a_rule_with_a_stream_loads, a_rule_with_an_unknown_field, an_action_with_no_pattern and a_field_id_in_a_rule are in no filtered run, and the one run that selects them, `mise run check`, failed with the exit code 100. Repair the failed test and give a passing run of the whole suite, or add a passing run of these tests. |
| R-23 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The styles of the rules follow the order of the check"] | fixed | a49be7629fb3a76d84d7fbf20901aaf95edc7ef2 | 3 |  |  | the requirement 'The styles of the rules follow the order of the check' is PARTIAL: The code holds, and the tests of the stop and of the cut prove their scenarios. The only test of the scenario `A style changes no stream` passes with the skip of a style-only rule removed, as ver-1 says. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261229-174649.376.yaml | e4771262bf66aa09989497abb718d886da308496 | sha256:df8f191fd793ea28f86711e4d8b28f0096055c0a726ca707021da681f0b30f13 |
| Cargo.lock | bb62ab6f79247ee451f04f71143dfed0a5ee0c39 | sha256:bb9d6ddaf546719dffbe1f7f14d9f907a8e2fbd876c7999b6269aa7527460417 |
| crates/mu-cli/src/world.rs | a6b13152ebd3c2584a13f075a35d44c8264201fb | sha256:3388265eb75699dfe2d09477fd85c88298982e8b80325dd3720acc8b9a89fdac |
| crates/mu-cli/tests/client.rs | b97ee567a89fb5a0652071b87ba9ba26acc8c75e | sha256:45bb92fc91d1a50ebd932cb698585435c861908c74750ee86594a46373366558 |
| crates/mu-cli/tests/live_settings.rs | f19854696320d72e352d79f03663c97ecd47c938 | sha256:e3e647609c7665b91d7d2bb72409c61c4d74b3da157a684ac9291d8f629949a9 |
| crates/mu-cli/tests/source_rules.rs | 959669667f5ca9626e01107762583396ad20d180 | sha256:e26cac8cfc16da6fe02a86786b478cca5060e0e1b3137adc1fc12aee5fc7fb21 |
| crates/mu-cli/tests/workspace_boundary.rs | 4194a1350e33c47135f49aaed42aa610385913fd | sha256:efe76030a2d824faa42f23037753279ca4afb80da6e040815cfa0513e5d26a07 |
| crates/mu-cli/tests/world_config.rs | 392f4f86f47efa756759073a979ac6a1a1a87b14 | sha256:eba3da5182ebb2fcc7d56118f5170ad5a242360f9e2676f705d05c750eabdb31 |
| crates/mu-config/Cargo.toml | c5b4b32260f08442475dbd7db4a322301e11cd8c | sha256:c594c735f99df3555454523fae6b0dba7844d7804b5436a22aa2b53ce77cf5c0 |
| crates/mu-config/src/lib.rs | 24c3b1b97e026c673ffc7602584520fa0348388c | sha256:8a931c684f257488d91777d917d53172db3c4e651e5e027a5ebd9b5e23e99877 |
| crates/mu-config/src/line_style.rs | 2dcc96363561e2b81db9fa749d18188cdbc523a5 | sha256:93c4d45527bef7ea6e2a4893501014105f7760f86b3e4c06879a10439ff805c9 |
| crates/mu-config/src/pattern.rs | 0c41c992531e7b102d4db16ba6be9d3698b7fab0 | sha256:5cceacafe47cf5a12f2214738d4bba79adf348bf0274c901569f42cc3826ac70 |
| crates/mu-config/src/theme.rs | d160b1a80a96a7f0ee9ab0a5e74f2989bcf38a2a | sha256:297cdbcd80d6502be7ccaa0864e086a2cf47904b499ba8675b35e1bcf4217a69 |
| crates/mu-core/src/player_names.rs | fa6ae41f46903f4aadc057d1e9ff8ad259a3b56b | sha256:221f436742dee1375a524e2e6bc173193da67adf0517c43c91dd5319d8f54e48 |
| crates/mu-core/src/portal.rs | cccb275a00aeaf80c78c3884a965664dd080002c | sha256:3df2ca68cd0d2c3558c337b00dab83ecfe61a65b830ebbc902731fd1a968bf18 |
| crates/mu-core/src/rules.rs | 13404c5c20ee6199fb3b7be8f4d50aee14540924 | sha256:3ce9e38edfe20ed6a772ba058bc059499d9e18e5fb8f789167d477b3e8027bc6 |
| crates/mu-core/src/session.rs | 128f836837a54d4a673645ac558e2ae329269308 | sha256:716f245357feda82eabd6c4a0aa691b86bd66727ba518b3effc51e35e400a567 |
| crates/mu-model/src/core.rs | 987fd731ba6952d0950949def6fa85cc556a5c60 | sha256:63ea66dca09ea7f5e7859c371257f5d192d3b80e58f0078157980064a8c4f94c |
| crates/mu-model/src/edge.rs | be0b9a5b5de9218cff8f37f860c573de9574ea46 | sha256:ae772472acf9f412a2e047e288c16bc0f7122e323aea94b49898c2c580dedb26 |
| crates/mu-model/src/outbox.rs | 09309194dfa6154c6211d4fa6944107300a1c1d1 | sha256:e993a9f1dae2cc7aca1d073399b22fe1dea8b63c71a1c4ac6eb33cb6171e855b |
| crates/mu-model/src/server.rs | 8182f533ec686a68a6a61d44c47e58cd471d5271 | sha256:78c4709147675aa568224516bb570707dc9dbb0d733c189e7bae072de0f05037 |
| crates/mu-model/src/state.rs | 6110f5e653a4c0556b2d4d4ecf95dba10f7471fe | sha256:092225c847d2e5ad23375fed0c6123e384893cf4226e220792530ac9f430c857 |
| crates/mu-model/src/state/line_styles.rs | 0b0c65988b33919b23112269bf8a0a32f07217b0 | sha256:2f51006be99746519bf3df4f3372e86e5818dd9a70988329cc9c25c5715ba8c3 |
| crates/mu-model/src/state/line_styles/tests.rs | c49582c320fe007bb2b3943b17ec36c8d22750c4 | sha256:7053308ee40e5b802eab06947374e6299f2e55bc7a600c375b809ce8b75792ad |
| crates/mu-model/src/state/lines.rs | 51caf93f44a274949bba1ce940a2672f1221d974 | sha256:9f687b6bc18c2fdafb3f4404536655f141bbe055bc3256570bcd7ef5468ec09d |
| crates/mu-model/src/state/lines/tests.rs | 5727df240cb58252af0efc3d1edf78bb115071cf | sha256:ac532a7245ff5634640d39cb2f4a9a31d2a6da73a091cbf34382d08f6290bebd |
| crates/mu-model/src/state/renames.rs | 38c1926beee172f2162e9e3fdd4107d805473b56 | sha256:fe714f6f7c8eee56778f74627855d5f8740a39649a64014e3963db5cd9af3a58 |
| crates/mu-model/src/state/session.rs | 0f2ec6bef454131dc06fe8c36493a6aab03e4215 | sha256:3ae06a0999c66f1572a11e16bf49bb91164ad9ed198e215b94306f310099a8df |
| crates/mu-model/tests/line_styles.rs | 290fa232d580a6c15b8515d4ca3f73ecb3ebba9b | sha256:8a6facc05b1419181f738299eb98b45e6c876eae255740358dd241a3a061562b |
| crates/mu-model/tests/support/mod.rs | 910d8043a4420c4e5aa609c8dd129f0681f8f161 | sha256:155a45439b177891464eedd0dea69d4936df5e45ce146930351c9585c128c304 |
| crates/mu-proto/proto/mu/v1/portal.proto | e2c4cc8924bafd82b25e87d8a7098dc46e655dc0 | sha256:f3991cbfbce210ac156d12f327cd626f418c97eb6cb8279d381501cf0ce4fc27 |
| crates/mu-server/src/convert.rs | ddfe00a99e6c3a4ae12896d2e3f1bae936898173 | sha256:700066c5cb5f68e645dac9f411a6c343538a5a51e7a679009259ed5a0efc5306 |
| crates/mu-server/src/service.rs | 1d8768b119a2a6f2d59bf1a2d05aa09183d3769c | sha256:d61b71ba4a8eba20450da8807255506274e5169a7a2fd8e8d26c08a381c30b3b |
| crates/mu-tui/src/model/panes.rs | 2ad6016c552f6f469539682d2ed0f0a66f6c8758 | sha256:6c4c5ebeb46fedc628baf479c3c02aca32f8157a927a5d3376d97a6098fc29e9 |
| crates/mu-tui/src/pane.rs | 98fac2e8f889beddc58a27f95e79d23b24756e8c | sha256:f598c58d1cbd61a52060c91d620803a9f9892a82bd06f59c86eece08d89b1bee |
| crates/mu-tui/src/screen.rs | d60d9c99fc2f840d27f950baa0b0cfc2ae263ae4 | sha256:795fc8e14f5bd898ddba8b3445a736fe4423e3cdd782e119788f26a9e1de1b2a |
| crates/mu-tui/src/window.rs | c4c712d1e78aee7a430500847ac3366f6bd3ffca | sha256:e549136e0a601807276f1580a9be86557248b4ef0a3222f811a8b5ff18d82244 |
| crates/mu-tui/tests/app.rs | 685d43ee2da36fafc679b5fbca01cfe79e2f31bb | sha256:1632158cb8b1cdf319d9794639ec2f9febebec566a73b8a380691d620568accd |
| crates/mu-tui/tests/screen.rs | 0ff271a77a20a4d1532365d30035794fc5253799 | sha256:394857a4ac1896ca624e03e491533f0616c7045cb0c85bf8e165e9b103972398 |
| docs/src/content/docs/decisions/client-chrome.md | 7a4dde330b6e33d02da95cacd9bcb74d9b9a60ac | sha256:78554bd1f5e67f26a6d6040ae0bb11282b2854bd14f6d006f07bd55e9913fa03 |
| docs/src/content/docs/decisions/client-layers.md | 9383410a567a3b230058c6c9cbba91ecf8c26146 | sha256:4ebc6d3b98d30d6a325f4f9af21809ea39d3c38019484ccfac814f9678caa4da |
| docs/src/content/docs/glossary.md | 3f52995a150a072edd1f08a3f7b0582fd708b1c7 | sha256:e71dd5c5d6042f31a8ccdb0b4f3a48882d11f9bc54afa20cab97c74c12406887 |
| docs/src/content/docs/guides/client.md | 43e2f7bb56db316b632d98bc7d2e8b9c976bcb0a | sha256:c66bfefe7db6c4e22d1cd268c7e4a5148fc931b10ab724dde5af4d6ed49f8795 |
| docs/src/content/docs/guides/configuration.md | ab57453fd8c9d31c5a1e898faffa7854271fc72c | sha256:51d83f9332ca2e828ffc6d85357602df66c294705b06103b6e0007e73bc9b0b6 |
| docs/src/content/docs/index.mdx | 6db05f3782069e07e585888cde271c902b0d326e | sha256:de8cfcc09be450e36d9c1f262e084f2270df160c465ca9a52e972a560454cf76 |
| docs/src/content/docs/other-clients/atlantis.md | 6880ba87e77b2c384ea730dd0ed0ffd44f57c3bc | sha256:f81589abee5a0799702ab37453a2203e55ef4611603487256faddc91195b1406 |
| docs/src/content/docs/other-clients/index.md | 7d702f711573c4401a3c2bf3c465e30b0deed348 | sha256:0af77d05ef3d968976f8c7acd4c0d9f98324e617ddf626be9f5c2e045ff09a16 |
| docs/src/content/docs/other-clients/potato.md | 9c6aced50cd81cb5f3406ffc1831c578858528b9 | sha256:4de77ec4d6988383bb0de20cf9c6d1358b0cf5207244051218f8fb69cbdd51c0 |
| docs/src/content/docs/other-clients/tinyfugue.md | 3a72fa9a9fda2abf606b7d574fd117eaee8a8b92 | sha256:d1f88dceedd2ce04c213f421c7e96142fdf08690e506faf7c5498a2524bcc587 |
| openspec/changes/line-rule-style/.openspec.yaml | 32133ccb661bb669edcffc82c192b655cbb592bf |  |
| openspec/changes/line-rule-style/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/line-rule-style/design.md | 64ee416f4d48f9163d0e092876b992581f239987 |  |
| openspec/changes/line-rule-style/explore.md | 893c3dc5c307f99cd9005befd6d806b6485b4c42 |  |
| openspec/changes/line-rule-style/proposal.md | 156bd741acb7416c8d83143eedd7f298a2350390 |  |
| openspec/changes/line-rule-style/specs/client-model/spec.md | a6b47f3fa1734d0c2baa9756a6cc3e43972301c3 |  |
| openspec/changes/line-rule-style/specs/client-theme/spec.md | d8158970e755648c0e43818cf5af64f3c44d5c65 |  |
| openspec/changes/line-rule-style/specs/config-store/spec.md | 53a7f6e8159ed0c509256ad77aab14dd6528506b |  |
| openspec/changes/line-rule-style/specs/line-rules/spec.md | 12f7551c2a28743bedc7d5b5c681eb1cb011e64a |  |
| openspec/changes/line-rule-style/tasks.md | sha256:7a13cf23771b8447915567966646632ff2329ad07cb6e4f9544a00abfc31f5f0 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-29)

Verdict approve at head 1006fac64cfe8dc1b2ea679b700b06f8fc431502.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
