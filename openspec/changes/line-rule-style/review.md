---
verdict: approve
phase: implementation
reviewed_at: 2026-12-30T00:56:22+00:00
head: 564e36495b2a8046b6d8010d2eba60cc988ca0c1
round: 6
next_id: 31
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
| R-29 | verify | blocker | in-change | The test of an unknown field of a style still passes when the check of the fields of a line rule (`FIELDS.contains` in `LineStyle::set`) is removed. Its input `colour` then reaches the older check in `Style::set_look`, which refuses it too, and `LineStyle::new` still names the field. Only `underline-color` tells the two checks apart: the theme takes it and a line rule must refuse it. No test gives it to a line rule, so it could load, and the client would drop it with no error. | crates/mu-cli/tests/world_config.rs:4374 — "let config = game_rule(&styled("Aria", "{ colour = \\"red\\" }"));" | Add a second case to `an_unknown_field_of_a_style`: `style = { underline-color = "red" }` must fail and name `rules.chan.style.underline-color`. Keep the case `colour`. The code needs no change. |  | severity? should-fix 0.64 | false-test |
| R-30 | verify | blocker | in-change | the requirement 'The action style is a table of fields' is PARTIAL: The code holds for the whole sentence. The gap is in one test. The only test of the scenario `An unknown field of a style` passes with the field check of `LineStyle::set` removed, because `Style::set_look` of the theme refuses `colour` too (ver-1). A line rule must also refuse `underline-color`, which the theme takes, and no test gives it one. A case with `underline-color` closes this. No change to the code or the spec is needed. | review > requirement — "The action style is a table of fields" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-18 | blocker | accepted | Sean accepted this on 2026-12-29 with the cause unknown. One run of mise run check failed at 85736e5d and its output was not saved, so the test has no name. The full suite passed 13 times at that commit after it, and one time at 61a66d7e. |  |
| R-29 | blocker | accepted | Sean accepted this on 2026-12-29. The code refuses the field, and only the test is weak: it uses a field that an older check refuses too. A separate pull request after the archive adds a case with underline-color to an_unknown_field_of_a_style. |  |
| R-30 | blocker | accepted | Sean accepted this on 2026-12-29. The code refuses the field, and only the test is weak: it uses a field that an older check refuses too. A separate pull request after the archive adds a case with underline-color to an_unknown_field_of_a_style. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 5ded1f77f08297c95e91bbbdd197dcd5d57b99cb | 088136ba360c3c4915286e65048f28623c60c97ef850a2cc3f5a71ca9fbf1f46 | 89dbfb494b46 | approve-with-notes | 13 | 0 | 0 | 0 |  |
| 2 | plan | check | 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 919bb517b182b8d19b5670bc052678e98baa967fa5c8a5291981a21dc25b9dd9 | 6d48d2ae4d31 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 85736e5db4e58860c9625c2ec6f9241328fc5d01 | d335be1e28a88949af8b975299478c9ea513c6b7a4e88f913c8c6847223cb323 | 6d48d2ae4d31 | changes-requested | 10 | 0 | 0 | 13 |  |
| 4 | implementation | retry | f0afe3748cdb8b3667d6b07fba5a77d287e16711 | e4e060907dd21aec838d3ebeef0a8a299846383f03e67e16a5dfc2fa941f1de8 | 6d48d2ae4d31 | approve | 0 | 0 | 0 | 9 |  |
| 5 | implementation | pass | 646268a5dcb913ecb2d7f3e05ebebb5150d355f9 | 76d647634241f64196b3c8f255b8e979feffd6cd98ca8aa06c0e6b8a5d65c774 | 01db28ba4489 | changes-requested | 4 | 0 | 0 | 0 |  |
| 6 | implementation | pass | 564e36495b2a8046b6d8010d2eba60cc988ca0c1 | 035a4a72506c1d3da4c60b254016b9ce07404fad50b2e03af10a8684b20d5493 | 68827cd85151 | changes-requested | 2 | 0 | 0 | 4 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A line has a kind and no part of the theme | MET | crates/mu-model/src/state.rs:326 — "let failed = line_styles::lay(&mut Watch, line_styles::Of::NewLines, session, lines);"; crates/mu-model/src/state.rs:596 — "let failed = line_styles::lay(&mut Watch, line_styles::Of::Page, session, lines);"; crates/mu-model/tests/line_styles.rs:124 — "assert_eq!((changed, runs(&rig, "Hi Aria")), (Some(want.clone()), want));"; crates/mu-model/tests/lines.rs:192 — "assert_eq!((line.text.as_str(), line.runs), ("ab", vec![red]));" |  | 6 |
| A style of a rule changes only the fields that it names | MET | crates/mu-model/src/state/line_styles.rs:244 — "let game = if self.reset == Some(true) {"; crates/mu-model/src/state/line_styles.rs:251 — "fg: look.fg.unwrap_or(game.fg),"; crates/mu-model/src/state/line_styles/tests.rs:57 — "assert_eq!(join(&game, &[(0..4, me)]), [run(0, 4, want)]);"; crates/mu-model/src/state/line_styles/tests.rs:83 — "[run(0, 4, colors(YELLOW, Color::Default))]" |  | 6 |
| The earlier rule wins each field | MET | crates/mu-model/src/state/line_styles.rs:190 — "piece.reset = piece.reset.or(style.reset());"; crates/mu-model/src/state/line_styles.rs:232 — "look.fg = look.fg.or(later.fg);"; crates/mu-model/src/state/line_styles/tests.rs:111 — "assert_eq!(join(&[], &[(0..4, mine), (0..4, all)]), [run(0, 4, red)]);"; crates/mu-model/src/state/line_styles/tests.rs:120 — "[run(0, 3, colors(CYAN, BLUE)), run(3, 7, colors(RED, BLUE))]" |  | 6 |
| Only a line of the game gets the style of a rule | MET | crates/mu-model/src/server.rs:403 — "&& event.source.as_known() == Some(Source::SOURCE_GAME))"; crates/mu-model/src/state.rs:595 — "let lines = lines.filter_map(\|line\| Some((panes.game(id, line.number)?, line)));"; crates/mu-model/tests/line_styles.rs:143 — "[(Some(ARIA), vec![bold(0, 4)]), (Some(BRYN), Vec::new())]"; crates/mu-model/tests/line_styles.rs:168 — "assert_eq!(got, [plain("Aria"), plain("> Aria"), plain("Aria")]);"; crates/mu-model/tests/line_styles.rs:183 — "assert_eq!(got, [Vec::new(), Vec::new()]);" |  | 6 |
| A change of the style rules changes the lines that a pane holds | MET | crates/mu-model/src/state.rs:364 — "self.restyle(world);"; crates/mu-model/src/state/lines.rs:451 — "pane.styles += 1;"; crates/mu-tui/src/window.rs:417 — "if self.styles != styles {"; crates/mu-model/tests/line_styles.rs:193 — "assert!(names_pane(&rig.changed(), rig.main(ARIA)));"; crates/mu-model/tests/line_styles.rs:265 — "assert_eq!((before, runs(&rig, "ab")), (vec![bold(0, 2)], Vec::new()));"; crates/mu-cli/tests/client.rs:4413 — "wait_cells(&client, "Aria", \|look\| look.fg == vt100::Color::Idx(5)).await;" |  | 6 |
| A pattern that fails turns its style off in the client | MET | crates/mu-config/src/line_style.rs:338 — ".judge_strictly(&mut self.errors, &rule.name, timed);"; crates/mu-config/src/line_style.rs:370 — "(!self.guard.is_off(&rule.name)).then_some((&span.bytes, style))"; crates/mu-model/src/core.rs:91 — "self.shared.wake.notify_one();"; crates/mu-model/tests/line_styles.rs:290 — "assert_eq!(warnings.len(), 1, "{warnings:?}");"; crates/mu-model/tests/line_styles.rs:339 — "assert_eq!(start.elapsed(), Duration::ZERO);"; crates/mu-config/src/line_style.rs:531 — "assert_eq!(pass(&mut finder, &mut guard, 2), [false, false]);" |  | 6 |
| The time of a style rule adds up over a page and over the new lines | MET | crates/mu-config/src/line_style.rs:339 — "if *spent > PASS_BUDGET && !self.guard.is_off(&rule.name) {"; crates/mu-model/src/state/line_styles.rs:130 — "let before = (of == Of::Page).then(\|\| styles.finder.start_pass());"; crates/mu-model/src/state.rs:560 — "line_styles::start_passes(&mut self.session);"; crates/mu-config/src/line_style.rs:580 — "assert_eq!(guard.calls, 6);"; crates/mu-model/src/state/line_styles/tests.rs:254 — "assert_eq!(lines(&mut state, Of::NewLines, 1), 1);"; crates/mu-model/src/state/line_styles/tests.rs:270 — "assert_eq!(lines(&mut state, Of::Page, 2), 0);" |  | 6 |
| A failed rule stays off until the style rules change | MET | crates/mu-model/src/state/line_styles.rs:44 — "if self.listed == listed {"; crates/mu-model/src/state/line_styles.rs:62 — "self.finder = StyleFinder::new(rules, UNTIL);"; crates/mu-model/tests/line_styles.rs:350 — "assert_eq!((runs(&rig, "aab"), warnings(&rig).len()), (Vec::new(), 1));"; crates/mu-model/tests/line_styles.rs:360 — "assert_eq!(runs(&rig, "aab"), [bold(0, 3)]);" |  | 6 |
| A rule that the client cannot read is off | MET | crates/mu-model/src/state/line_styles.rs:52 — "Err(reason) => unread.push(format!("; crates/mu-model/src/state.rs:366 — "self.warn_of_rule(world, &text);"; crates/mu-model/tests/line_styles.rs:371 — "assert_eq!(runs(&rig, "Aria"), [bold(0, 4)]);"; crates/mu-model/tests/line_styles.rs:377 — "assert!(two.contains("two") && two.contains("blink"), "{two}");" |  | 6 |
| A panic in a match does not end the client | MET | crates/mu-tui/src/screen.rs:133 — "if in_match() {"; crates/mu-config/src/pattern.rs:184 — "IN_MATCH.set(self.0);"; crates/mu-tui/tests/screen.rs:252 — "(false, None)"; crates/mu-tui/tests/screen.rs:273 — "(true, Some(Panic::Task))" |  | 6 |
| Each part of the chrome has a style | MET | crates/mu-tui/src/window.rs:148 — "LineKind::Game \| LineKind::Echo(Sender::Player) => (line.text, spans_of(&line.runs)),"; crates/mu-model/src/state/line_styles.rs:143 — "if let Some(runs) = joined(&line.runs, styles) {"; crates/mu-tui/src/view.rs:1273 — "let line = Paragraph::new(Line::from(spans)).style(model.part(Part::Statusline));"; crates/mu-cli/tests/client.rs:4402 — ".all(\|look\| look.fg == rgb(229, 192, 123) && look.bold)"; crates/mu-cli/tests/client.rs:4364 — "&& red.iter().all(\|look\| look.fg == vt100::Color::Idx(1))"; crates/mu-cli/tests/client.rs:4252 — ".all(\|look\| look.fg == rgb(168, 157, 141) && !look.bold),"; crates/mu-cli/tests/client.rs:4295 — "rule.iter().all(\|(_, look)\| look.fg == rgb(92, 99, 112))"; crates/mu-cli/tests/client.rs:4319 — "looks.iter().all(\|look\| look.fg == rgb(168, 157, 141))," |  | 6 |
| ListWorlds gives the style rules of a world | MET | crates/mu-core/src/rules.rs:362 — "let Some(last) = compiled.iter().rposition(\|rule\| rule.style.is_some()) else {"; crates/mu-core/src/rules.rs:368 — ".filter(\|rule\| rule.stop \|\| rule.style.is_some())"; crates/mu-server/src/service.rs:1360 — "line_styles: Some(convert::line_styles(&line_styles)).into(),"; crates/mu-model/src/server.rs:530 — "self.learn_styles(id, styles.unwrap_or_default());"; crates/mu-cli/tests/live_settings.rs:401 — "assert_eq!(rules, [("quiet", true, true), ("me", false, false)]);"; crates/mu-cli/tests/live_settings.rs:413 — "assert_eq!(style_names(&server).await, [""; 0]);" |  | 6 |
| A change of the style rules counts in the watch | MET | crates/mu-core/src/session.rs:347 — "line_styles: self.rules.styles(self.match_kib),"; crates/mu-core/src/session.rs:839 — "let changed = *published != settings;"; crates/mu-core/src/session.rs:846 — "self.parts.router.changed();"; crates/mu-cli/tests/live_settings.rs:423 — "(1, Some("\\"blue\\""))"; crates/mu-cli/tests/live_settings.rs:445 — "wait_until(BOUND, "a change of the list", risen).await;"; crates/mu-cli/tests/live_settings.rs:454 — "assert_eq!((rise, styles.match_kib), (1, 16));"; crates/mu-cli/tests/live_settings.rs:464 — "assert_eq!(rise, 0);" |  | 6 |
| A rule is a match part and actions | MET | crates/mu-core/src/rules.rs:41 — "const ACTIONS: &[&str] = &["stream", "stop", "style"];"; crates/mu-core/src/rules.rs:206 — "if let Some(key) = table.keys().find(\|key\| !FIELDS.contains(&key.as_str())) {"; crates/mu-core/src/rules.rs:211 — ".ok_or_else(\|\| field_error(name, "pattern", "a rule with an action must have it"))?;"; crates/mu-cli/tests/world_config.rs:2194 — "assert_eq!(names(&text, "rules"), ["chan"]);"; crates/mu-cli/tests/world_config.rs:2200 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "colour"]);"; crates/mu-cli/tests/world_config.rs:2220 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "pattern"]);"; crates/mu-cli/tests/world_config.rs:1745 — "fails_naming(&config.list(), &["games/alpha.toml", "rules.chan.id"]);"; crates/mu-cli/tests/world_config.rs:2433 — ""main\\tBob pages: hi\\n"" |  | 6 |
| The action style is a table of fields | PARTIAL | crates/mu-config/src/line_style.rs:117 — "_ if FIELDS.contains(&field) => self.look.set_look(field, value)?,"; crates/mu-core/src/rules.rs:176 — ".ok_or_else(\|\| field_error(name, "style", "must be a table"))?;"; crates/mu-cli/tests/world_config.rs:4377 — "&["games/alpha.toml", "rules.chan.style.colour"],"; crates/mu-cli/tests/world_config.rs:4395 — "refuses_style("{ bg = 256 }", "rules.me.style.bg");"; crates/mu-cli/tests/world_config.rs:4415 — "refuses_style("{ on = \\"line\\" }", "rules.me.style");" | The code holds for the whole sentence. The gap is in one test. The only test of the scenario `An unknown field of a style` passes with the field check of `LineStyle::set` removed, because `Style::set_look` of the theme refuses `colour` too (ver-1). A line rule must also refuse `underline-color`, which the theme takes, and no test gives it one. A case with `underline-color` closes this. No change to the code or the spec is needed. | 6 |
| A rule with style takes no until | MET | crates/mu-core/src/rules.rs:172 — "return Err(field_error(name, "style", "does not go with until"));"; crates/mu-cli/tests/world_config.rs:4438 — "&["games/alpha.toml", "rules.who.style", "until"]," |  | 6 |
| The field on chooses the text of a style | MET | crates/mu-config/src/line_style.rs:109 — "if !pattern.capture_names().flatten().any(\|name\| name == text) {"; crates/mu-config/src/line_style.rs:397 — "found.push(0..len);"; crates/mu-config/src/line_style.rs:417 — "found.extend(each?.name(name).map(\|group\| group.range()));"; crates/mu-config/src/line_style.rs:427 — "found.retain(\|bytes\| !bytes.is_empty());"; crates/mu-cli/tests/world_config.rs:4530 — "["me 0-4 bold, me 14-18 bold"]"; crates/mu-cli/tests/world_config.rs:4541 — "["me 0-17 bg=blue", ""]"; crates/mu-cli/tests/world_config.rs:4552 — "["x 0-2 bold", ""]"; crates/mu-cli/tests/world_config.rs:4564 — "["page 0-3 italic"]"; crates/mu-cli/tests/world_config.rs:4575 — "["x 4-7 bold"]"; crates/mu-cli/tests/world_config.rs:4583 — "["x 1-3 bold"]"; crates/mu-cli/tests/world_config.rs:4593 — "&["global.toml", "rules.page.style.on", "whom"]," |  | 6 |
| The styles of the rules follow the order of the check | MET | crates/mu-config/src/line_style.rs:324 — "let text = cut(plain, self.rules.match_bytes());"; crates/mu-config/src/line_style.rs:355 — "if rule.stop {"; crates/mu-core/src/rules.rs:368 — ".filter(\|rule\| rule.stop \|\| rule.style.is_some())"; crates/mu-core/src/rules.rs:444 — "if rule.only_styles() \|\| self.matches.is_off(&rule.name) {"; crates/mu-cli/tests/world_config.rs:4604 — "assert_eq!(first_fields(&text), ["", "me 0-4 bold"]);"; crates/mu-cli/tests/world_config.rs:4611 — "assert_eq!(styles(&rules, &["Aria"]), ["a 0-4 bold"]);"; crates/mu-cli/tests/world_config.rs:4618 — "assert_eq!(styles(&rules, &["WHO Aria", "Aria"]), ["", "me 0-4 bold"]);"; crates/mu-cli/tests/world_config.rs:4447 — ""main\\tAria waves.\\n""; crates/mu-cli/tests/world_config.rs:4460 — "(format!("main\\t{line}\\n"), String::new())"; crates/mu-cli/tests/world_config.rs:4626 — "["end 8191-8192 bold"]" |  | 6 |
| `mu world match --styles` shows the styles of each line | MET | crates/mu-cli/src/world.rs:76 — "#[arg(long, conflicts_with_all = ["names", "pages"])]"; crates/mu-cli/src/world.rs:660 — "crate::warn("world", &error);"; crates/mu-cli/src/world.rs:662 — "let _ = writeln!(text, "{}\\t{line}", styles_field(&finder, &plain, &spans));"; crates/mu-cli/tests/world_config.rs:4471 — ""b 3-7 bold, a 0-2 fg=red\\tHi Aria\\n\\tBob\\n""; crates/mu-cli/tests/world_config.rs:4481 — "assert_eq!(succeeds(&output), format!("\\t{line}\\n").repeat(2));"; crates/mu-cli/tests/world_config.rs:4482 — "assert_eq!(error.lines().count(), 1, "{error}");"; crates/mu-cli/tests/world_config.rs:4497 — "error.contains("--styles") && error.contains(flag)," |  | 6 |
| The form of a printed style | MET | crates/mu-cli/src/world.rs:670 — "let place = \|byte: usize\| plain[..byte].chars().count();"; crates/mu-config/src/line_style.rs:209 — "ThemeValue::Bool(false) => write!(f, "{field}=false")?,"; crates/mu-cli/tests/world_config.rs:4508 — "["me 3-7 reset fg=#e5c07b bg=17 bold underline=false"]"; crates/mu-cli/tests/world_config.rs:4519 — "["me 2-6 bold"]" |  | 6 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A notice | crates/mu-model/tests/lines.rs: a_notice_has_its_kind | covered | pass | 6 |
| A line with a color of the game | crates/mu-model/tests/lines.rs: a_game_color_is_a_run | covered | pass | 6 |
| A pane of all worlds | crates/mu-model/tests/lines.rs: a_line_names_its_owner | covered | pass | 6 |
| A line with a color of a rule | crates/mu-model/tests/line_styles.rs: a_rule_colors_a_new_line_and_a_page | covered | pass | 6 |
| The background of the game stays | crates/mu-model/src/state/line_styles/tests.rs: the_background_of_the_game_stays | covered | pass | 6 |
| One part goes | crates/mu-model/src/state/line_styles/tests.rs: one_part_of_the_game_goes | covered | pass | 6 |
| A reset | crates/mu-model/src/state/line_styles/tests.rs: a_reset_clears_the_style_of_the_game | covered | pass | 6 |
| A match over two styles of the game | crates/mu-model/src/state/line_styles/tests.rs: a_match_over_two_styles_of_the_game | covered | pass | 6 |
| Two rules on one name | crates/mu-model/src/state/line_styles/tests.rs: two_rules_on_one_name | covered | pass | 6 |
| A name in a styled line | crates/mu-model/src/state/line_styles/tests.rs: a_name_in_a_styled_line | covered | pass | 6 |
| A reset of a later rule | crates/mu-model/src/state/line_styles/tests.rs: a_reset_of_a_later_rule | covered | pass | 6 |
| A pane of two worlds | crates/mu-model/tests/line_styles.rs: a_pane_of_two_worlds_uses_the_rules_of_each | covered | pass | 6 |
| Lines that are not from the game | crates/mu-model/tests/line_styles.rs: only_a_line_of_the_game_gets_a_style | covered | pass | 6 |
| A line of a search | crates/mu-model/tests/line_styles.rs: a_search_shows_no_style_of_a_rule | covered | pass | 6 |
| A new rule on an old line | crates/mu-model/tests/line_styles.rs: a_new_rule_styles_an_old_line | covered | pass | 6 |
| A rule goes | crates/mu-model/tests/line_styles.rs: a_rule_that_goes_leaves_the_game_style | covered | pass | 6 |
| Another cut | crates/mu-model/tests/line_styles.rs: another_cut_styles_an_old_line | covered | pass | 6 |
| A rule goes off | crates/mu-model/tests/line_styles.rs: a_rule_that_goes_off_names_the_pane | covered | pass | 6 |
| The same rules | crates/mu-model/tests/line_styles.rs: the_same_rules_change_nothing | covered | pass | 6 |
| A line on the screen | crates/mu-cli/tests/client.rs: a_reload_colors_a_shown_line | covered | pass | 6 |
| A pattern that backtracks too much | crates/mu-model/tests/line_styles.rs: a_failed_pattern_warns_one_time | covered | pass | 6 |
| A pattern that fails in a page | crates/mu-model/tests/line_styles.rs: a_page_with_a_failed_pattern_wakes_the_driver | covered | pass | 6 |
| A slow match | crates/mu-config/src/line_style.rs: a_slow_match | covered | pass | 6 |
| A panic of the engine | crates/mu-config/src/line_style.rs: a_panic_of_the_engine | covered | pass | 6 |
| A page that takes too long | crates/mu-config/src/line_style.rs: a_page_that_takes_too_long | covered | pass | 6 |
| A page at the limit | crates/mu-config/src/line_style.rs: a_page_at_the_limit | covered | pass | 6 |
| New lines that take too long together | crates/mu-model/src/state/line_styles/tests.rs: the_time_of_new_lines_adds_up_over_the_steps | covered | pass | 6 |
| New lines after the changes went out | crates/mu-model/src/state/line_styles/tests.rs: a_take_ends_the_time_of_the_new_lines | covered | pass | 6 |
| A page between two new lines | crates/mu-model/src/state/line_styles/tests.rs: a_page_has_a_time_of_its_own | covered | pass | 6 |
| A connect keeps the rule off | crates/mu-model/tests/line_styles.rs: a_connect_keeps_a_failed_rule_off | covered | pass | 6 |
| Another rule turns it on | crates/mu-model/tests/line_styles.rs: another_rule_turns_a_failed_rule_on | covered | pass | 6 |
| Two bad rules and a good one | crates/mu-model/tests/line_styles.rs: a_rule_that_the_client_cannot_read | covered | pass | 6 |
| A panic in a match | crates/mu-tui/tests/screen.rs: a_panic_in_a_match_runs_no_hook | covered | pass | 6 |
| A panic after a match | crates/mu-tui/tests/screen.rs: a_panic_after_a_match_runs_the_hook | covered | pass | 6 |
| The tab in focus | crates/mu-cli/tests/client.rs: the_tab_in_focus | covered | pass | 6 |
| The rules and the statusline | crates/mu-cli/tests/client.rs: the_rules_and_the_statusline | covered | pass | 6 |
| A title row | crates/mu-cli/tests/client.rs: a_title_row | covered | pass | 6 |
| A game line keeps its colors | crates/mu-cli/tests/client.rs: a_game_line_keeps_its_colors | covered | pass | 6 |
| A line rule colors a name | crates/mu-cli/tests/client.rs: a_line_rule_colors_a_name | covered | pass | 6 |
| A style and the stop before it | crates/mu-cli/tests/live_settings.rs: list_worlds_gives_the_style_rules | covered | pass | 6 |
| A world with no style | crates/mu-cli/tests/live_settings.rs: list_worlds_of_a_world_with_no_style | covered | pass | 6 |
| A new color | crates/mu-cli/tests/live_settings.rs: a_new_style_counts_in_the_watch | covered | pass | 6 |
| A world with no session | crates/mu-cli/tests/live_settings.rs: a_new_style_of_a_world_with_no_session | covered | pass | 6 |
| Another cut | crates/mu-cli/tests/live_settings.rs: a_new_match_kib_of_a_style | covered | pass | 6 |
| Another stream | crates/mu-cli/tests/live_settings.rs: a_new_stream_does_not_count | covered | pass | 6 |
| A rule with a stream loads | crates/mu-cli/tests/world_config.rs: a_rule_with_a_stream_loads | covered | pass | 6 |
| An unknown field | crates/mu-cli/tests/world_config.rs: a_rule_with_an_unknown_field | covered | pass | 6 |
| A rule with no action | crates/mu-cli/tests/world_config.rs: a_rule_with_no_action | covered | pass | 6 |
| An action with no pattern | crates/mu-cli/tests/world_config.rs: an_action_with_no_pattern | covered | pass | 6 |
| A field id in a rule | crates/mu-cli/tests/world_config.rs: a_field_id_in_a_rule | covered | pass | 6 |
| A style of each field loads | crates/mu-cli/tests/world_config.rs: a_style_of_each_field_loads | covered | pass | 6 |
| An unknown field of a style | crates/mu-cli/tests/world_config.rs: an_unknown_field_of_a_style | partial | pass | 6 |
| A bad color | crates/mu-cli/tests/world_config.rs: a_bad_color_of_a_style | covered | pass | 6 |
| An index past the last color | crates/mu-cli/tests/world_config.rs: an_index_past_the_last_color | covered | pass | 6 |
| An attribute that is no boolean | crates/mu-cli/tests/world_config.rs: an_attribute_that_is_no_boolean | covered | pass | 6 |
| A style that sets nothing | crates/mu-cli/tests/world_config.rs: a_style_that_sets_nothing | covered | pass | 6 |
| A style that is no table | crates/mu-cli/tests/world_config.rs: a_style_that_is_no_table | covered | pass | 6 |
| A style on a capture | crates/mu-cli/tests/world_config.rs: a_style_on_a_capture | covered | pass | 6 |
| Each match | crates/mu-cli/tests/world_config.rs: a_style_on_each_match | covered | pass | 6 |
| The whole line | crates/mu-cli/tests/world_config.rs: a_style_on_the_line | covered | pass | 6 |
| A match with no text on the whole line | crates/mu-cli/tests/world_config.rs: a_style_on_a_line_with_no_match_text | covered | pass | 6 |
| A named group | crates/mu-cli/tests/world_config.rs: a_style_on_a_group | covered | pass | 6 |
| A group that did not take part | crates/mu-cli/tests/world_config.rs: a_style_on_a_group_with_no_part | covered | pass | 6 |
| A match with no text | crates/mu-cli/tests/world_config.rs: a_style_on_an_empty_match | covered | pass | 6 |
| A group that the pattern does not have | crates/mu-cli/tests/world_config.rs: a_style_on_an_unknown_group | covered | pass | 6 |
| A stop before a style | crates/mu-cli/tests/world_config.rs: a_stop_before_a_style | covered | pass | 6 |
| A stop of the rule itself | crates/mu-cli/tests/world_config.rs: a_stop_with_a_style | covered | pass | 6 |
| A stop on the lines of a capture | crates/mu-cli/tests/world_config.rs: a_stop_of_a_capture_and_a_style | covered | pass | 6 |
| A style changes no stream | crates/mu-cli/tests/world_config.rs: a_style_changes_no_stream | covered | pass | 6 |
| A word after the cut | crates/mu-cli/tests/world_config.rs: a_style_after_the_cut | covered | pass | 6 |
| Two rules on a line | crates/mu-cli/tests/world_config.rs: styles_of_two_rules | covered | pass | 6 |
| A pattern that backtracks too much | crates/mu-cli/tests/world_config.rs: styles_of_a_slow_pattern | covered | pass | 6 |
| Two flags | crates/mu-cli/tests/world_config.rs: styles_and_names_conflict | covered | pass | 6 |
| Each kind of field | crates/mu-cli/tests/world_config.rs: each_kind_of_field_of_a_style | covered | pass | 6 |
| Characters and color codes | crates/mu-cli/tests/world_config.rs: styles_count_characters | covered | pass | 6 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-config -p mu-core --locked` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked` (round 6)
- exit 0: `cargo nextest run -p mu-config --test theme --locked` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/style|index_past|no_boolean/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_on_a_capture)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --locked -E 'test(/line_style/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/a_style_changes_no_stream|a_slow_style_gives/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/style|match/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/a_style_on/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/a_stop|after_the_cut/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(/list_worlds/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(/a_new_style|a_new_match_kib|a_new_stream/)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/line_styles/)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked` (round 6)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(=new_styles_reload_the_window)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test screen --locked` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(/a_line_rule_colors|a_reload_colors/)'` (round 6)
- exit 0: `mise run lint:changes` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=one_rule_colors_a_name_in_five_worlds)'` (round 6)
- exit 0: `mise run check` (round 6)
- exit 0: `mise run docs:check` (round 6)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/line_styles/)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --lib --locked -E 'test(/pattern/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked` (round 6)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_notice_has_its_kind)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_game_color_is_a_run)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_line_names_its_owner)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_rule_colors_a_new_line_and_a_page)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)the_background_of_the_game_stays$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)one_part_of_the_game_goes$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)a_reset_clears_the_style_of_the_game$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)a_match_over_two_styles_of_the_game$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)two_rules_on_one_name$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)a_name_in_a_styled_line$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)a_reset_of_a_later_rule$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_pane_of_two_worlds_uses_the_rules_of_each)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=only_a_line_of_the_game_gets_a_style)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_search_shows_no_style_of_a_rule)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_new_rule_styles_an_old_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_rule_that_goes_leaves_the_game_style)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=another_cut_styles_an_old_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_rule_that_goes_off_names_the_pane)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=the_same_rules_change_nothing)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reload_colors_a_shown_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_failed_pattern_warns_one_time)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_page_with_a_failed_pattern_warns)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --lib --locked -E 'test(/(^|::)a_slow_match$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --lib --locked -E 'test(/(^|::)a_page_that_takes_too_long$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --lib --locked -E 'test(/(^|::)a_page_at_the_limit$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --lib --locked -E 'test(/(^|::)a_panic_of_the_engine$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_connect_keeps_a_failed_rule_off)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=another_rule_turns_a_failed_rule_on)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_rule_that_the_client_cannot_read)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test screen --locked -E 'test(=a_panic_in_a_match_runs_no_hook)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test screen --locked -E 'test(=a_panic_after_a_match_runs_the_hook)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_tab_in_focus)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_rules_and_the_statusline)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_title_row)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_game_line_keeps_its_colors)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_line_rule_colors_a_name)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=list_worlds_gives_the_style_rules)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=list_worlds_of_a_world_with_no_style)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=a_new_style_counts_in_the_watch)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=a_new_style_of_a_world_with_no_session)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=a_new_match_kib_of_a_style)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test live_settings --locked -E 'test(=a_new_stream_does_not_count)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_a_stream_loads)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_an_unknown_field)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_no_action)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_action_with_no_pattern)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_field_id_in_a_rule)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_of_each_field_loads)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_unknown_field_of_a_style)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_bad_color_of_a_style)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_index_past_the_last_color)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_attribute_that_is_no_boolean)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_that_sets_nothing)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_that_is_no_table)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_on_each_match)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_on_the_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_on_a_line_with_no_match_text)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_on_a_group)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_on_a_group_with_no_part)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_on_an_empty_match)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_on_an_unknown_group)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_stop_before_a_style)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_stop_with_a_style)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_stop_of_a_capture_and_a_style)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_changes_no_stream)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_style_after_the_cut)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=styles_of_two_rules)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=styles_of_a_slow_pattern)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=styles_and_names_conflict)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=each_kind_of_field_of_a_style)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=styles_count_characters)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_page_with_a_failed_pattern_wakes_the_driver)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)the_time_of_new_lines_adds_up_over_the_steps$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)a_take_ends_the_time_of_the_new_lines$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)a_page_has_a_time_of_its_own$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --lib --locked -E 'test(/(^|::)a_group_that_calls_itself_has_a_limit$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-config --lib --locked -E 'test(/(^|::)a_page_past_the_limit$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_rule_that_only_stops_ends_the_check)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test line_styles --locked -E 'test(=a_new_rule_marks_a_pane_of_many_worlds)'` (round 6)

## Dropped

None.

## Lens notes

- verify: The fixed rows R-25 and R-27 are closed at head: the requirement no longer names a repeated name, and Rules::new of crates/mu-core/src/rules.rs refuses a second rule with one name, so no list of the server holds one.
- verify: Each read check of tasks.md holds: line_style.rs, configuration.md, client.md, index.mdx, the three pages of other-clients, client-chrome.md, client-layers.md and glossary.md.
- verify: docs/src/content/docs/guides/configuration.md line 481 says that a rule of yours named mux-page with no stream and no stop does nothing. With a style, such a rule now gives colors.
- verify: The search view also adds modal-marked and modal-selected to a row with a line of a game. Two other requirements of client-theme state this, and the change does not touch it, so it lowers no grade.
- verify: R-26 and R-28: the rule `talk` with only a stream now comes before `me` in list_worlds_gives_the_style_rules, so the test fails when the filter of Rules::styles goes. Both defects are gone.
- verify: A world with no style rule gives `match_kib` 0, not its own value. The comment in portal.proto states this, and no rule reads the value, so the requirement holds.
- verify: A change of `match_kib` also counts through NameSettings, so the count in a_new_match_kib_of_a_style rises without the comparison of the style rules. The behavior that the scenario asks for still holds then.
- verify: Waits: `rise` sends an input line after the reload through the same request queue of the session, and the session publishes in on_replace before it reads that line, so the count is final when the test reads it.
- verify: No test has a rule with `stop` in a world with no style. By a read, Rules::styles gives no rule there. No scenario names this input.
- verify: The read checks of tasks.md belong to batch 1, so this batch judged none of them. The rows R-25 to R-28 belong to requirements of other batches.
- verify: R-16 and R-23 stay closed: a_slow_style_gives_no_error_for_the_streams asserts an empty stderr, which fails when the skip in route_with is removed.
- verify: No task of apply.json is open.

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
| R-14 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-model/tests/line_styles.rs",294] | resolved | resolved in round 4 from fixed a49be7629fb3a76d84d7fbf20901aaf95edc7ef2 | 3 |  |  | The test of the wake still passes when `lines` does not wake the driver. The info notice `ready` of the test ends after 5 seconds, so `port.ends()` in the driver gives a Tick, and the loop then gives out the change that waits. The clock of the test is not paused and nextest ends a test only after 60 seconds. |
| R-15 | 3 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I5: A rule that is off runs no match until the style rules change. Enforced: `crates/mu-config/src/pattern.rs`."] | resolved | resolved in round 4 from fixed 61a66d7e1a9b4bcd3c7c4ec748f7e2843be5174b | 3 |  |  | I5 names `pattern.rs` as the place that enforces it, but that file only keeps the set of the rules that are off. `Watch::run` does not read the set. The check that keeps an off rule from a match is in `StyleFinder::line_with` of `line_style.rs`. |
| R-16 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/world_config.rs",4443] | resolved | resolved in round 4 from fixed a49be7629fb3a76d84d7fbf20901aaf95edc7ef2 | 3 |  | severity? should-fix 0.72 | The test a_style_changes_no_stream still passes when the skip of a style-only rule in route_with is removed. RuleState::apply then runs the pattern, gives no stream name, and the empty list becomes main, which is the same output. Without the skip, a style pattern that backtracks too much gives a rule error, which the session stores as an event, against I4. No test notices that. |
| R-17 | 3 | 4 | should-fix | in-change | wrong-behaviour | ["path","docs/src/content/docs/guides/configuration.md",358] | resolved | resolved in round 4 from fixed 8c4f2d73c0387bf864b61a167d99cce2bd1678dc | 3 |  |  | The guide lists `match` as a value of `on`, but the parser takes only `line` or the name of a group of the pattern. So a person who writes `on = "match"` from the guide gets an error at the load. |
| R-18 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"mise run check"] | accepted | ticket: none; reason: Sean accepted this on 2026-12-29 with the cause unknown. One run of mise run check failed at 85736e5d and its output was not saved, so the test has no name. The full suite passed 13 times at that commit after it, and one time at 61a66d7e. |  | operator override |  | a verification run failed and matches no matrix row: exit 100 |
| R-19 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A line has a kind and no part of the theme"] | resolved | resolved in round 4 from fixed 61a66d7e1a9b4bcd3c7c4ec748f7e2843be5174b | 3 |  |  | the requirement 'A line has a kind and no part of the theme' is PARTIAL: By a read, the code holds and each scenario has a test with the right assertion. But the tests of the scenarios `A notice`, `A line with a color of the game` and `A pane of all worlds` are in crates/mu-model/tests/lines.rs, and the only recorded run that includes that file is `mise run check`, which failed with the exit code 100 and names no test. So no recorded run shows that they pass. A passing `cargo nextest run -p mu-model --test lines --locked`, or a passing `mise run check`, closes this. |
| R-20 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A pattern that fails turns its style off in the client"] | resolved | resolved in round 4 from fixed a49be7629fb3a76d84d7fbf20901aaf95edc7ef2 | 3 |  |  | the requirement 'A pattern that fails turns its style off in the client' is PARTIAL: The code holds by a read. The scenario `A pattern that fails in a page` says that the listener gets a change with no other input. Its only test through the listener, a_page_with_a_failed_pattern_wakes_the_driver, also passes with the wake of `Core::lines` removed, because the end of the info notice `ready` gives the driver a Tick after 5 seconds (ver-2). a_page_with_a_failed_pattern_warns reads the change from the port itself, so it does not prove the wake. |
| R-21 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Each part of the chrome has a style"] | resolved | resolved in round 4 from fixed 61a66d7e1a9b4bcd3c7c4ec748f7e2843be5174b | 3 |  |  | the requirement 'Each part of the chrome has a style' is PARTIAL: The code holds, and the test of each scenario asserts its THEN. But no passing verification run includes the tests of four scenarios: the_tab_in_focus, the_rules_and_the_statusline, a_title_row and a_game_line_keeps_its_colors. Only `mise run check` runs them, and that run ended with exit 100 and names no failed test. A passing run of these four tests at head, or of `mise run check`, removes this reason. No change to the code or the spec is needed for it. |
| R-22 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A rule is a match part and actions"] | resolved | resolved in round 4 from fixed 61a66d7e1a9b4bcd3c7c4ec748f7e2843be5174b | 3 |  |  | the requirement 'A rule is a match part and actions' is PARTIAL: The code holds. No passing run proves the scenarios: a_rule_with_a_stream_loads, a_rule_with_an_unknown_field, an_action_with_no_pattern and a_field_id_in_a_rule are in no filtered run, and the one run that selects them, `mise run check`, failed with the exit code 100. Repair the failed test and give a passing run of the whole suite, or add a passing run of these tests. |
| R-23 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The styles of the rules follow the order of the check"] | resolved | resolved in round 4 from fixed a49be7629fb3a76d84d7fbf20901aaf95edc7ef2 | 3 |  |  | the requirement 'The styles of the rules follow the order of the check' is PARTIAL: The code holds, and the tests of the stop and of the cut prove their scenarios. The only test of the scenario `A style changes no stream` passes with the skip of a style-only rule removed, as ver-1 says. |
| R-25 | 5 | 6 | blocker | in-change | unmet-requirement | ["path","crates/mu-model/src/state/line_styles.rs",52] | resolved | resolved in round 6 from fixed a0cc19bb3ae46c7b3c477447ad3060cae604e2bd | 5 |  | severity? should-fix 0.61 | The check for a repeated name looks only at the rules that were read, not at the earlier rules of the list. For a list with the rule `me` with the pattern `(` and then the rule `me` with the pattern `Aria`, the core uses the second rule, so `Aria` gets its style. It shows only the warning of the first rule, which says that the style rule `me` is off. The requirement makes the second rule off too, with a warning of its own. The server of this change sends no such list. |
| R-26 | 5 | 6 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/live_settings.rs",388] | resolved | resolved in round 6 from fixed a0cc19bb3ae46c7b3c477447ad3060cae604e2bd | 5 |  |  | The test of the listed style rules still passes when the filter that leaves out a rule with only a stream is removed. Its stream rule `chan` is in global.toml, after the last rule with a style, so the cut `compiled[..=last]` already drops it. In no other test does a rule with only a stream come before a rule with a style: the built-in stream rules are last in the order, and `chan` of a_new_stream_does_not_count comes after `me`. |
| R-27 | 5 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A rule that the client cannot read is off"] | resolved | resolved in round 6 from fixed a0cc19bb3ae46c7b3c477447ad3060cae604e2bd | 5 |  |  | the requirement 'A rule that the client cannot read is off' is PARTIAL: Both scenarios hold and have a test. But the sentence `IF a style rule of a list has a pattern that does not compile, a field that the client does not know or the name of an earlier rule, THEN the core SHALL show one warning that names the world and the rule` covers a list with the rule `me` with the pattern `(` and then the rule `me` with the pattern `Aria`. The second rule has the name of an earlier rule, and the core uses it with no warning, so `Aria` gets its style. The check looks only at the rules that were read (ver-1). A check against each earlier rule of the list, or a sentence that counts only an earlier rule that reads, closes this. |
| R-28 | 5 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"ListWorlds gives the style rules of a world"] | resolved | resolved in round 6 from fixed a0cc19bb3ae46c7b3c477447ad3060cae604e2bd | 5 |  |  | the requirement 'ListWorlds gives the style rules of a world' is PARTIAL: The code holds by a read. The gap is in the test. The sentence `These rules SHALL be each rule with style, and each rule with stop that comes before one of them` leaves out a rule with only a stream, also one before a style. The only test of the scenario `A style and the stop before it` passes with that filter removed, because its stream rule comes after the last style (ver-1). A stream rule before `me` in that test closes this. No change to the code is needed. |
| R-29 | 6 | 6 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/world_config.rs",4374] | accepted | ticket: none; reason: Sean accepted this on 2026-12-29. The code refuses the field, and only the test is weak: it uses a field that an older check refuses too. A separate pull request after the archive adds a case with underline-color to an_unknown_field_of_a_style. |  | operator override | severity? should-fix 0.64 | The test of an unknown field of a style still passes when the check of the fields of a line rule (`FIELDS.contains` in `LineStyle::set`) is removed. Its input `colour` then reaches the older check in `Style::set_look`, which refuses it too, and `LineStyle::new` still names the field. Only `underline-color` tells the two checks apart: the theme takes it and a line rule must refuse it. No test gives it to a line rule, so it could load, and the client would drop it with no error. |
| R-30 | 6 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The action style is a table of fields"] | accepted | ticket: none; reason: Sean accepted this on 2026-12-29. The code refuses the field, and only the test is weak: it uses a field that an older check refuses too. A separate pull request after the archive adds a case with underline-color to an_unknown_field_of_a_style. |  | operator override |  | the requirement 'The action style is a table of fields' is PARTIAL: The code holds for the whole sentence. The gap is in one test. The only test of the scenario `An unknown field of a style` passes with the field check of `LineStyle::set` removed, because `Style::set_look` of the theme refuses `colour` too (ver-1). A line rule must also refuse `underline-color`, which the theme takes, and no test gives it one. A case with `underline-color` closes this. No change to the code or the spec is needed. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261229-174649.376.yaml | e4771262bf66aa09989497abb718d886da308496 | sha256:df8f191fd793ea28f86711e4d8b28f0096055c0a726ca707021da681f0b30f13 |
| .github/workflows/games.yml | 8c7bdefd0ba354084164aff0e1f34984cdecc17e | sha256:382ad17357b49dd7039c843bc59040283df51b30ba811816f6cb06d24927847f |
| Cargo.lock | bb62ab6f79247ee451f04f71143dfed0a5ee0c39 | sha256:bb9d6ddaf546719dffbe1f7f14d9f907a8e2fbd876c7999b6269aa7527460417 |
| architecture/model.c4 | cb317b49124d512508e5a9facd1103aa3a540fc3 | sha256:53851385e2131c0b7330a8551196679103bab9f56bef837c88ef7f1dd2cb9456 |
| crates/mu-cli/src/world.rs | 83002658c00e6d10a7dae9f2b04f40090264af75 | sha256:08728b59823a916ff58104457935ded34e8811dbe61efb3cf5ccbc40302e768f |
| crates/mu-cli/tests/client.rs | b97ee567a89fb5a0652071b87ba9ba26acc8c75e | sha256:45bb92fc91d1a50ebd932cb698585435c861908c74750ee86594a46373366558 |
| crates/mu-cli/tests/live_settings.rs | d96272cf93e2a8a7bcce1c771460833c0887c6ef | sha256:573550fd30e0bc9ba72523690dfaf8c1a277e620d237f609b6918eea9e6172dc |
| crates/mu-cli/tests/repo_config.rs | 449bbe9ed83a3cd18e9a20d0313a188416a3b9d6 | sha256:e2e7602f6c88beadae11a987edf250a1504d1668db8f7957e433adf76b18fd3e |
| crates/mu-cli/tests/source_rules.rs | 959669667f5ca9626e01107762583396ad20d180 | sha256:e26cac8cfc16da6fe02a86786b478cca5060e0e1b3137adc1fc12aee5fc7fb21 |
| crates/mu-cli/tests/workspace_boundary.rs | 4194a1350e33c47135f49aaed42aa610385913fd | sha256:efe76030a2d824faa42f23037753279ca4afb80da6e040815cfa0513e5d26a07 |
| crates/mu-cli/tests/world_config.rs | 4a408e1b43eff95660ee52eb116ed17a377ac943 | sha256:75606bc6c5c768e5026fde8a929aff9e1cb58c32a221f0bd71c3bacf21248773 |
| crates/mu-config/Cargo.toml | c5b4b32260f08442475dbd7db4a322301e11cd8c | sha256:c594c735f99df3555454523fae6b0dba7844d7804b5436a22aa2b53ce77cf5c0 |
| crates/mu-config/src/lib.rs | 24c3b1b97e026c673ffc7602584520fa0348388c | sha256:8a931c684f257488d91777d917d53172db3c4e651e5e027a5ebd9b5e23e99877 |
| crates/mu-config/src/line_style.rs | bbf46fc5267442870243f1f11af54cd65ef214f5 | sha256:b6cca6dbdd82302b1618995f941882eff7078ab28f8c15437bf866338db11802 |
| crates/mu-config/src/pattern.rs | a532fbb8530d9c5d32bf04441e934ef1ea9972a3 | sha256:319d96394d1f3cc9353232670106a5ed86620111e86a99407d2f68e67df0cfa8 |
| crates/mu-config/src/theme.rs | d160b1a80a96a7f0ee9ab0a5e74f2989bcf38a2a | sha256:297cdbcd80d6502be7ccaa0864e086a2cf47904b499ba8675b35e1bcf4217a69 |
| crates/mu-core/src/player_names.rs | fa6ae41f46903f4aadc057d1e9ff8ad259a3b56b | sha256:221f436742dee1375a524e2e6bc173193da67adf0517c43c91dd5319d8f54e48 |
| crates/mu-core/src/portal.rs | cccb275a00aeaf80c78c3884a965664dd080002c | sha256:3df2ca68cd0d2c3558c337b00dab83ecfe61a65b830ebbc902731fd1a968bf18 |
| crates/mu-core/src/rules.rs | 13404c5c20ee6199fb3b7be8f4d50aee14540924 | sha256:3ce9e38edfe20ed6a772ba058bc059499d9e18e5fb8f789167d477b3e8027bc6 |
| crates/mu-core/src/session.rs | 128f836837a54d4a673645ac558e2ae329269308 | sha256:716f245357feda82eabd6c4a0aa691b86bd66727ba518b3effc51e35e400a567 |
| crates/mu-model/src/core.rs | 987fd731ba6952d0950949def6fa85cc556a5c60 | sha256:63ea66dca09ea7f5e7859c371257f5d192d3b80e58f0078157980064a8c4f94c |
| crates/mu-model/src/edge.rs | be0b9a5b5de9218cff8f37f860c573de9574ea46 | sha256:ae772472acf9f412a2e047e288c16bc0f7122e323aea94b49898c2c580dedb26 |
| crates/mu-model/src/outbox.rs | 09309194dfa6154c6211d4fa6944107300a1c1d1 | sha256:e993a9f1dae2cc7aca1d073399b22fe1dea8b63c71a1c4ac6eb33cb6171e855b |
| crates/mu-model/src/server.rs | a7c9126555c4991bfaea66fcb30cb898fb7f8d7e | sha256:2636ecbca1522355a2edd3ea1a8a526ab44525532308945a34055753b965b5d2 |
| crates/mu-model/src/state.rs | f19b3465b10b5568f921bb79942416c326b16af6 | sha256:d445295948efe5bf11617c365f0732a64df048187613b5c150882c55dd80b86b |
| crates/mu-model/src/state/line_styles.rs | 3d8da8f7c60988422391edbbf0f50777e245fc0e | sha256:225daadedcfa412e9b0cbf0cd6433582dadfd186e055c855ddb10b84e2678ba0 |
| crates/mu-model/src/state/line_styles/tests.rs | 8ca2db6e15c8ef3372de160ebe8692f4220252f4 | sha256:502eb6087459c8f14f641ac75472ef622e3a4e8ece872fc44eb3e6fd4e342aa3 |
| crates/mu-model/src/state/lines.rs | 51caf93f44a274949bba1ce940a2672f1221d974 | sha256:9f687b6bc18c2fdafb3f4404536655f141bbe055bc3256570bcd7ef5468ec09d |
| crates/mu-model/src/state/lines/tests.rs | 5727df240cb58252af0efc3d1edf78bb115071cf | sha256:ac532a7245ff5634640d39cb2f4a9a31d2a6da73a091cbf34382d08f6290bebd |
| crates/mu-model/src/state/renames.rs | 38c1926beee172f2162e9e3fdd4107d805473b56 | sha256:fe714f6f7c8eee56778f74627855d5f8740a39649a64014e3963db5cd9af3a58 |
| crates/mu-model/src/state/session.rs | ac7d61128c651221cc68dfa82c1bf246265490ba | sha256:182c1018f355f5db0cbd5f769c4673197d7447f8d879dcdd18c6359558a65af9 |
| crates/mu-model/tests/line_styles.rs | 6a79ded18e8c3826061c98638c97d0659932e27c | sha256:1d6e583f8f1d625eeab327ee85eba1c011f114532ddb249891b1b0ec5417490d |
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
| docs/src/content/docs/architecture/crate-layout.mdx | ef4f535ba130689e60c3e25e633a9e221ca0ff81 | sha256:4c65a017aba874402c4219ff8388b65dffc8ff5da74c94f3d85d99c8a5da247b |
| docs/src/content/docs/architecture/server-and-clients.mdx | f332b5e423e56a37d5c6e31705bd857308d09c9b | sha256:d94ef70dd81a3e8fc21d2e7ff667c18c27bef92d93208b669d9656a6aa79d8f9 |
| docs/src/content/docs/contributing/workspace.md | 565cdb46fce3a8789ac1c0109363a5082e211a0f | sha256:e7dd345b3c5655b65280e81bead466f194e77822a04901a341649911bca37e81 |
| docs/src/content/docs/decisions/client-chrome.md | 7a4dde330b6e33d02da95cacd9bcb74d9b9a60ac | sha256:78554bd1f5e67f26a6d6040ae0bb11282b2854bd14f6d006f07bd55e9913fa03 |
| docs/src/content/docs/decisions/client-layers.md | 83d5436f57b9b9f4ce2903259bec0b1eeb98bd87 | sha256:f1db0e359856477a8d7cb853e82b60ee59b174f9a6e42d02e525920ecfe1129c |
| docs/src/content/docs/glossary.md | 3f52995a150a072edd1f08a3f7b0582fd708b1c7 | sha256:e71dd5c5d6042f31a8ccdb0b4f3a48882d11f9bc54afa20cab97c74c12406887 |
| docs/src/content/docs/guides/client.md | 43e2f7bb56db316b632d98bc7d2e8b9c976bcb0a | sha256:c66bfefe7db6c4e22d1cd268c7e4a5148fc931b10ab724dde5af4d6ed49f8795 |
| docs/src/content/docs/guides/configuration.md | 7b2f198b61251cdc9b12cfa29cb5f80727e4de39 | sha256:9ee5e0a9593ce947e55aec6148f5c2258f76e5a6d216b31981d32257fcd052ac |
| docs/src/content/docs/guides/devices.md | b6b7869e502ea234f89cd07f29168d8270f10b14 | sha256:7534eb688b7af49c29332b2c58f61d889357b75b6aded49784f010a0d96f10b4 |
| docs/src/content/docs/index.mdx | 6db05f3782069e07e585888cde271c902b0d326e | sha256:de8cfcc09be450e36d9c1f262e084f2270df160c465ca9a52e972a560454cf76 |
| docs/src/content/docs/other-clients/atlantis.md | 6880ba87e77b2c384ea730dd0ed0ffd44f57c3bc | sha256:f81589abee5a0799702ab37453a2203e55ef4611603487256faddc91195b1406 |
| docs/src/content/docs/other-clients/index.md | 7d702f711573c4401a3c2bf3c465e30b0deed348 | sha256:0af77d05ef3d968976f8c7acd4c0d9f98324e617ddf626be9f5c2e045ff09a16 |
| docs/src/content/docs/other-clients/potato.md | 9c6aced50cd81cb5f3406ffc1831c578858528b9 | sha256:4de77ec4d6988383bb0de20cf9c6d1358b0cf5207244051218f8fb69cbdd51c0 |
| docs/src/content/docs/other-clients/tinyfugue.md | 3a72fa9a9fda2abf606b7d574fd117eaee8a8b92 | sha256:d1f88dceedd2ce04c213f421c7e96142fdf08690e506faf7c5498a2524bcc587 |
| openspec/changes/line-rule-style/.openspec.yaml | 32133ccb661bb669edcffc82c192b655cbb592bf |  |
| openspec/changes/line-rule-style/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/line-rule-style/design.md | 6827d7c41c1a776fc2952386a925def227bf0711 |  |
| openspec/changes/line-rule-style/explore.md | 893c3dc5c307f99cd9005befd6d806b6485b4c42 |  |
| openspec/changes/line-rule-style/proposal.md | 6a8dcfc72350019c2ea99358232edc000792f14e |  |
| openspec/changes/line-rule-style/specs/client-model/spec.md | f56a1cb88ae323ec62c745c72b31f0b02d67dd69 |  |
| openspec/changes/line-rule-style/specs/client-theme/spec.md | d8158970e755648c0e43818cf5af64f3c44d5c65 |  |
| openspec/changes/line-rule-style/specs/config-store/spec.md | 3656a151d96e86a9be9edd96d96952ffd0e23556 |  |
| openspec/changes/line-rule-style/specs/line-rules/spec.md | 12f7551c2a28743bedc7d5b5c681eb1cb011e64a |  |
| openspec/changes/line-rule-style/tasks.md | sha256:f2f38f7a2b8d4e7d6c6e7146a7762ad878bab619475cb34e67af95f6bef8fb32 |  |
| openspec/review.json | absent |  |
| spikes/Cargo.lock | 910909552028a5a6d83821101c8ea0171079ccb4 | sha256:bb9d6ddaf546719dffbe1f7f14d9f907a8e2fbd876c7999b6269aa7527460417 |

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
