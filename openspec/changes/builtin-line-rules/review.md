---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-13T15:58:10+00:00
head: abfc6edfd5ad7b615d645d6cc39900e11c928b70
round: 3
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
| R-23 | verify | blocker | in-change | The only test of the scenario 'A line in two streams' now passes with the user rule `page` removed or broken. The world alpha extends tinymux, and the new default mux-page matches `Bob pages: hi` and gives the same streams `pages,main`. Unlike the other scenarios of user rules, D5 did not turn mux-page off here. | crates/mu-cli/tests/world_config.rs:2490 — "fn a_line_in_two_streams() {" | Add `AND global.toml sets disable.rules = ["mux-page"]` to the scenario, and build the config of `a_line_in_two_streams` with `with_rules_and(NO_PAGE, ...)`. |  | severity? should-fix 0.72 | false-test |
| R-24 | verify | blocker | in-change | the requirement 'A stream name comes from a template' is PARTIAL: The code does the whole sentence. The scenario 'A line in two streams' has no test that fails without its behavior: on `Bob pages: hi` the default mux-page of tinymux gives `pages,main`, so `a_line_in_two_streams` passes with the user rule `page` removed (ver-1). | review > requirement — "A stream name comes from a template" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 7dee363bbfd9567c55d5a72bae31ea6ae28f7c60 | e20a1db12c6c9ef250ab55bb2e69de49d7eb53d0464e9846fd8137fdc02a1283 | e099a8af9604 | approve-with-notes | 16 | 0 | 0 | 0 |  |
| 2 | plan | pass | b4f7ac4fa3e05ef11d1ce3443ed537627b7fce77 | b5dd406d0a2a21bc1a587c81c66e871daf70261ca06f3068e802ee33cceab66f | 2a4e7f320492 | approve-with-notes | 6 | 0 | 1 | 15 | the limit of 64, underscores, spaces and the Evennia page forms were added after round 1 |
| 3 | implementation | pass | abfc6edfd5ad7b615d645d6cc39900e11c928b70 | 162e49161a7b65e344da0b7533329b6a40d0234c642b9d0957d61de94ac64ce2 | 21da97b0ce50 | changes-requested | 2 | 0 | 0 | 7 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A stream with no output gets one notice | MET | crates/mu-tui/src/update.rs:2236 — "missing.retain(\|stream\| keys.is_empty() && !layout.is_quiet(stream));"; crates/mu-tui/src/update.rs:2240 — "if model.first_no_output(stream.as_str(), &id) {"; crates/mu-tui/src/model.rs:1398 — "if self.no_output.len() == NO_OUTPUT_MAX {"; crates/mu-tui/tests/update.rs:1759 — "fn a_line_that_one_output_shows_gives_no_notice() {"; crates/mu-tui/tests/update.rs:1781 — "fn a_stream_alone_after_a_line_that_showed() {"; crates/mu-tui/tests/update.rs:2601 — "fn the_notice_comes_back_after_256_newer_pairs() {" |  | 3 |
| Each block has a stable id | MET | crates/mu-config/src/layout/step.rs:10 — "matches!(byte, b'a'..=b'z' \| b'0'..=b'9' \| b'-' \| b'_')"; crates/mu-config/src/layout/step.rs:58 — "return Err(concat!("an id has at most ", id_max!(), " characters"));"; crates/mu-cli/tests/layout.rs:297 — "bad_layout(&lines(65), &["line 3", "64"]).await;"; crates/mu-config/tests/layout.rs:442 — "text.contains("line 2") && text.contains("at most 64 characters"),"; crates/mu-config/tests/layout.rs:35 — ""[a-z][a-z0-9_-]{0,63}"" |  | 3 |
| A rule is a match part and actions | MET | crates/mu-core/src/rules.rs:185 — "if !has_action(table) {"; crates/mu-core/src/rules.rs:195 — "if let Some(key) = table.keys().find(\|key\| !FIELDS.contains(&key.as_str())) {"; crates/mu-core/src/rules.rs:200 — ".ok_or_else(\|\| field_error(id, "pattern", "a rule with an action must have it"))?;"; crates/mu-cli/tests/world_config.rs:2076 — "&rule("hl-page", "pattern = \\"pages\\"\\ncolour = \\"red\\""),"; crates/mu-cli/tests/world_config.rs:1847 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "colour"]);"; crates/mu-cli/tests/world_config.rs:1410 — "fails_naming(&config.list(), &["games/alpha.toml", "rules.chan.id"]);" |  | 3 |
| The fields of a rule are checked at the load | MET | crates/mu-core/src/rules.rs:97 — ".filter(\|count\| (1..=LINES_MAX).contains(count))"; crates/mu-core/src/rules.rs:167 — "if texts.is_empty() \|\| texts.len() > STREAMS_MAX {"; crates/mu-core/src/rules.rs:213 — "if table.contains_key("lines") && matcher.until.is_none() {"; crates/mu-core/src/rules.rs:140 — "game_stream(text).map(Template::Fixed).map_err(\|reason\| {"; crates/mu-cli/tests/world_config.rs:1934 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "NOTICES"]);"; crates/mu-cli/tests/world_config.rs:2400 — "match_lines(&config, &["[Public] hi"]),"; crates/mu-cli/tests/world_config.rs:1948 — ""sent-mail\\tMAIL: one\\n"" |  | 3 |
| A pattern has the full syntax of fancy-regex | MET | crates/mu-core/src/rules.rs:84 — "RegexBuilder::new(text)"; crates/mu-core/src/rules.rs:582 — "let plain = plain(text);"; crates/mu-cli/tests/world_config.rs:2356 — "assert_eq!(match_lines(&config, &["[Ooc] hi"]), "chan-ooc\\t[Ooc] hi\\n");"; crates/mu-cli/tests/world_config.rs:2367 — ""echo\\they hey\\nmain\\they you\\n""; crates/mu-cli/tests/world_config.rs:2390 — "assert_eq!(match_lines(&config, &[line]), format!("public\\t{line}\\n"));" |  | 3 |
| A stream name comes from a template | PARTIAL | crates/mu-core/src/rules.rs:251 — "captures.expand(text, &mut expanded);"; crates/mu-core/src/rules.rs:253 — "let name = expanded.to_ascii_lowercase().replace(' ', "__");"; crates/mu-core/src/rules.rs:660 — "if streams.contains(&name) {"; crates/mu-cli/tests/world_config.rs:2422 — ""chan-rp__requests\\t[RP Requests] hi\\nchan-rp_request\\t[RP_request] yo\\n","; crates/mu-cli/tests/world_config.rs:2462 — "assert_eq!(stdout(&output), "chat\\t[Role.Play] hi\\n");"; crates/mu-cli/tests/world_config.rs:2490 — "fn a_line_in_two_streams() {" | The code does the whole sentence. The scenario 'A line in two streams' has no test that fails without its behavior: on `Bob pages: hi` the default mux-page of tinymux gives `pages,main`, so `a_line_in_two_streams` passes with the user rule `page` removed (ver-1). | 3 |
| A capture can span several lines | MET | crates/mu-core/src/rules.rs:619 — "if let (Some(capture), Some(until)) = (self.captures.get_mut(&rule.id), until) {"; crates/mu-core/src/rules.rs:640 — "if until.is_some() && *lines > 1 && !all_bad && !self.matches.is_off(&rule.id) {"; crates/mu-cli/tests/world_config.rs:2526 — "assert_eq!(first_fields(&text), ["who", "who", "who"]);"; crates/mu-cli/tests/world_config.rs:2546 — "assert_eq!(first_fields(&text), ["who", "who,chat", "who", "chat"]);"; crates/mu-cli/tests/world_config.rs:2579 — "assert_eq!(fields(&[who], &["WHO a.b", "Aria"]), ["main", "main"]);" |  | 3 |
| A bad name is reported once | MET | crates/mu-core/src/rules.rs:126 — "fn game_stream(text: &str) -> Result<StreamName, &'static str> {"; crates/mu-core/src/rules.rs:529 — "if self.reported.insert((subject.to_owned(), kind)) {"; crates/mu-core/src/rules.rs:635 — "let text = format!("rule {}: the stream `{name}` is refused: {reason}", rule.id);"; crates/mu-cli/tests/journal.rs:396 — "assert_eq!(errors.len(), 1, "{errors:?}");"; crates/mu-cli/tests/world_config.rs:2842 — "("main\\t[sent] hi\\nmain\\t[Sent] yo\\n".to_owned(), 1)," |  | 3 |
| Each rule that matches applies | MET | crates/mu-core/src/rules.rs:586 — "for rule in rules.compiled() {"; crates/mu-core/src/rules.rs:600 — "streams: Streams::new(streams).unwrap_or_else(\|_\| Streams::main()),"; crates/mu-cli/tests/world_config.rs:2096 — ""public,chat\\t[Public] hi\\nchat\\t[Help] yo\\n""; crates/mu-cli/tests/world_config.rs:2158 — "assert_eq!(match_lines(&config, &["hi"]), "chat,main,bob\\thi\\n");"; crates/mu-cli/tests/world_config.rs:2137 — ""main,chat\\t[Public] Aria says hi\\n"" |  | 3 |
| A rule with stop ends the check | MET | crates/mu-core/src/rules.rs:594 — "if rule.stop {"; crates/mu-core/src/rules.rs:633 — "let all_bad = names.is_empty() && bad.is_some();"; crates/mu-core/src/rules.rs:221 — ".ok_or_else(\|\| field_error(id, "stop", "must be true or false"))"; crates/mu-cli/tests/world_config.rs:2277 — "assert_eq!(first_fields(&text), ["bob", "pages"]);"; crates/mu-cli/tests/world_config.rs:2290 — "assert_eq!(match_lines(&config, &["hi"]), "a,b\\thi\\n");"; crates/mu-cli/tests/world_config.rs:2331 — ""main\\t[Role.Play] hi\\n"" |  | 3 |
| A stop holds for the lines of a capture | MET | crates/mu-core/src/rules.rs:628 — "return Some(names);"; crates/mu-core/src/rules.rs:620 — "capture.count += 1;"; crates/mu-cli/tests/world_config.rs:2629 — "["who", "who", "who", "chat"]"; crates/mu-cli/tests/world_config.rs:2655 — "["who", "chat", "who", "main"]"; crates/mu-cli/tests/world_config.rs:2667 — "["who", "fin", "who"]" |  | 3 |
| A stream name is an id | MET | crates/mu-config/src/layout/step.rs:10 — "matches!(byte, b'a'..=b'z' \| b'0'..=b'9' \| b'-' \| b'_')"; crates/mu-config/src/layout/step.rs:29 — "pub const ID_MAX: usize = id_max!();"; crates/mu-config/src/stream.rs:31 — "BlockId::new(name).map(Self)"; crates/mu-cli/tests/world_config.rs:1963 — "assert_eq!(first_fields(&out), [fits.as_str(), "main"]);"; crates/mu-cli/tests/world_config.rs:1955 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "showing"]);"; crates/mu-config/tests/stream.rs:54 — "assert_eq!(name("RP_request").as_str(), "rp_request");" |  | 3 |
| `mu world match` shows the streams of each line | MET | crates/mu-core/src/rules.rs:571 — "pub fn route(&mut self, rules: &Rules, text: &str, match_kib: MatchKib) -> Route {"; crates/mu-cli/tests/world_config.rs:2788 — "assert_eq!(match_lines(&with_rules(NO_DEFAULTS), &["hi"]), "main\\thi\\n");"; crates/mu-cli/tests/world_config.rs:2803 — "assert_eq!((matching, output.status.code()), (1, Some(0)), "{text}");"; crates/mu-cli/tests/world_config.rs:2714 — "assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));" |  | 3 |
| A slow rule is off until the world connects again | MET | crates/mu-core/src/rules.rs:510 — "if timed.took > SLOW_CALL {"; crates/mu-core/src/rules.rs:640 — "if until.is_some() && *lines > 1 && !all_bad && !self.matches.is_off(&rule.id) {"; crates/mu-core/src/rules.rs:587 — "if self.matches.is_off(&rule.id) {"; crates/mu-core/src/rules.rs:1518 — "[line("slow,rest", &[ErrorKind::SlowRule]), line("rest", &[])]"; crates/mu-core/src/rules.rs:1620 — "[line("main", &[ErrorKind::SlowRule, ErrorKind::BadName])]"; crates/mu-core/src/rules.rs:1572 — "assert!(text.contains("slow") && text.contains("250 ms"), "{text}");" |  | 3 |
| A script error names its kind | MET | crates/mu-core/src/rules.rs:346 — "Self::BadName => "bad-name","; crates/mu-core/src/rules.rs:253 — "let name = expanded.to_ascii_lowercase().replace(' ', "__");"; crates/mu-core/src/session.rs:1470 — "self.script_error(error.kind.name(), &error.text, 0).await?;"; crates/mu-core/src/session.rs:1556 — "self.script_error("line-break", LINE_BREAK_ERROR, depth)"; crates/mu-core/src/script.rs:69 — "Self::Error => "lua-error","; crates/mu-cli/tests/telemetry_engine.rs:595 — ""[Role.Play] hi","; crates/mu-cli/tests/telemetry_engine.rs:587 — "assert_eq!(memory.value("mu.script.errors", &labels), Some(1));"; crates/mu-core/src/rules.rs:1308 — "fn each_kind_has_its_name() {" |  | 3 |
| The line rules of the built-in types | MET | crates/mu-core/src/world/types/tinymux.toml:24 — "[rules.mux-channel]"; crates/mu-core/src/world/types/rhostmush.toml:11 — "[rules.mux-page]"; crates/mu-core/src/world/resolve.rs:443 — "if is_built_in(layer) && off.contains(id) {"; crates/mu-cli/tests/world_config.rs:2874 — "assert_eq!(listed, ["mux-channel", "mux-page"], "{text}");"; crates/mu-cli/tests/world_config.rs:2916 — ""chan-public\\t[Public] hi\\n""; crates/mu-core/tests/world_config.rs:377 — "streams.contains(&"main") && rule.get("stop").is_none()," |  | 3 |
| A default rule finds each page | MET | crates/mu-core/src/world/types/tinymux.toml:19 — "pattern = '''^(?:(?:To [^:]+, )?[^,:="()\\[\\]“”]+? pages: \|From afar, \|You paged [^:]+? with [‘']\|Long distance to [^:]+:"; crates/mu-core/src/world/types/aresmush.toml:17 — "pattern = '''^<PM> \\(to '''"; crates/mu-cli/tests/world_config.rs:2981 — "("(To: Aria(A) and Carol(C)) Bob(B) pages: hi", "pages,main"),"; crates/mu-cli/tests/world_config.rs:3047 — "("You paged Bob, but they are unable to page you.", "main")," |  | 3 |
| A default rule finds each channel line | MET | crates/mu-core/src/world/types/aresmush.toml:24 — "pattern = '''^<(?!PM>)([A-Za-z0-9_-](?:[A-Za-z0-9_ -]{0,57}[A-Za-z0-9_-])?)> '''"; crates/mu-core/src/rules.rs:253 — "let name = expanded.to_ascii_lowercase().replace(' ', "__");"; crates/mu-cli/tests/world_config.rs:3197 — "assert_eq!(stderr(&output), "", "{type_}");"; crates/mu-cli/tests/world_config.rs:3150 — "errors.lines().count() == 1 && errors.contains("mux-channel"),"; crates/mu-core/tests/world_config.rs:815 — "&[("mux-channel", ErrorKind::BadName)]" |  | 3 |
| Built-in types set only quirks and line rules | MET | crates/mu-core/src/world/layer.rs:316 — "#[serde(deny_unknown_fields)]"; crates/mu-core/src/world/layer.rs:328 — "rules: toml::Table,"; crates/mu-core/tests/world_config.rs:356 — "assert_eq!(rest, LayerFields::default(), "{}", layer.origin);"; crates/mu-core/src/world/builtin.rs:143 — "assert!(error.contains(field), "{text:?}: {error}");" |  | 3 |
| Rules and scripts accumulate | MET | crates/mu-core/src/world/resolve.rs:455 — "if rules[old].0 < check_place {"; crates/mu-cli/tests/world_config.rs:1333 — "assert_eq!(ids(&text, "rules"), ["hl-aria", "hl-ooc", "hl-page"]);"; crates/mu-cli/tests/world_config.rs:3119 — "("[Weather] Rain", "main"),"; crates/mu-core/src/world/resolve.rs:1003 — "[("page".to_owned(), "global.toml".to_owned())]" |  | 3 |
| Disable names rules and scripts apart | MET | crates/mu-core/src/world/resolve.rs:438 — "&fields.disable.rules,"; crates/mu-core/src/world/resolve.rs:480 — "&fields.disable.scripts,"; crates/mu-cli/tests/world_config.rs:1438 — "assert_eq!(ids(&text, "rules"), [] as [&str; 0]);"; crates/mu-cli/tests/world_config.rs:1451 — "fails_naming(&config.list(), &[aria, "disable.scripts", "page"]);" |  | 3 |
| The global layer disables what a built-in type holds | MET | crates/mu-core/src/world/resolve.rs:443 — "if is_built_in(layer) && off.contains(id) {"; crates/mu-core/src/world/resolve.rs:485 — "if is_built_in(layer) && off.contains(&file.id) {"; crates/mu-core/src/world/resolve.rs:393 — "format!("no built-in type has an entry of this kind with the id {id}"),"; crates/mu-core/src/world/resolve.rs:362 — "", because global.toml disables it""; crates/mu-core/src/world/layer.rs:360 — "rules: self.rules,"; crates/mu-core/src/world/resolve.rs:980 — "assert_eq!(rule_sources(&world.rules), []);"; crates/mu-core/src/world/resolve.rs:1030 — "let page = [("page".to_owned(), "global.toml".to_owned())];"; crates/mu-cli/tests/world_input.rs:965 — "assert_eq!(lines_of(&no_page_script(), &["p Bob=hi"]), ["p Bob=hi"]);"; crates/mu-cli/tests/world_input.rs:971 — "assert_eq!(lines_of(&config, &["p Bob=hi"]), ["p Bob=hi!"]);"; crates/mu-cli/tests/world_config.rs:1494 — "let config = global_on("disable.rules = [\\"mux-whisper\\"]\\n", "evennia", "");"; crates/mu-cli/tests/world_config.rs:1488 — "&["global.toml", "disable.scripts", "mux-pgae"],"; crates/mu-cli/tests/world_config.rs:1480 — "assert!(succeeds(&config.list()).contains("alpha/aria"));" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A channel with no output | crates/mu-tui/tests/update.rs: a_stream_with_no_output_gives_one_notice | covered | pass | 3 |
| The notice of a stream comes back after a Reset | crates/mu-tui/tests/update.rs: the_hint_of_a_stream_with_no_output_comes_back_after_a_reset | covered | pass | 3 |
| The notice of a stream goes to the world of the line | crates/mu-tui/tests/update.rs: the_hint_of_a_stream_with_no_output_goes_to_the_world_of_the_line | covered | pass | 3 |
| The notice comes back after 256 newer pairs | crates/mu-tui/tests/update.rs: the_notice_comes_back_after_256_newer_pairs | covered | pass | 3 |
| The echo with no quiet line | crates/mu-tui/tests/update.rs: the_echo_with_no_quiet_line | covered | pass | 3 |
| A line that one output shows | crates/mu-tui/tests/update.rs: a_line_that_one_output_shows_gives_no_notice | covered | pass | 3 |
| A stream alone after a line that showed | crates/mu-tui/tests/update.rs: a_stream_alone_after_a_line_that_showed | covered | pass | 3 |
| An id in a later line | crates/mu-cli/tests/client.rs: an_id_in_a_later_line | covered | pass | 3 |
| An id twice | crates/mu-cli/tests/layout.rs: an_id_twice | covered | pass | 3 |
| An id that is a word of the sentences | crates/mu-cli/tests/layout.rs: an_id_that_is_a_word_of_the_sentences | covered | pass | 3 |
| The length of an id | crates/mu-cli/tests/layout.rs: the_length_of_an_id | covered | pass | 3 |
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
| A lookbehind and a named group | crates/mu-cli/tests/world_config.rs: a_lookbehind_and_a_named_group | covered | pass | 3 |
| A back-reference | crates/mu-cli/tests/world_config.rs: a_back_reference | covered | pass | 3 |
| Case counts | crates/mu-cli/tests/world_config.rs: case_counts | covered | pass | 3 |
| A colored line | crates/mu-cli/tests/world_config.rs: a_colored_line | covered | pass | 3 |
| A space and an underscore in a captured name | crates/mu-cli/tests/world_config.rs: a_space_and_an_underscore_in_a_captured_name | covered | pass | 3 |
| One stream for each channel | crates/mu-cli/tests/world_config.rs: one_stream_for_each_channel | covered | pass | 3 |
| A name from a capture that is not valid | crates/mu-cli/tests/world_config.rs: a_name_from_a_capture_that_is_not_valid | covered | pass | 3 |
| A line in two streams | crates/mu-cli/tests/world_config.rs: a_line_in_two_streams | partial | pass | 3 |
| A bad name beside a good name of the rule | crates/mu-cli/tests/world_config.rs: a_bad_name_beside_a_good_name | covered | pass | 3 |
| A bad name beside the stream of another rule | crates/mu-cli/tests/world_config.rs: a_bad_name_beside_another_rule | covered | pass | 3 |
| A WHO list | crates/mu-cli/tests/world_config.rs: a_who_list | covered | pass | 3 |
| A line that starts and could end | crates/mu-cli/tests/world_config.rs: a_line_that_starts_and_could_end | covered | pass | 3 |
| Another rule during a capture | crates/mu-cli/tests/world_config.rs: another_rule_during_a_capture | covered | pass | 3 |
| A bad name starts no capture | crates/mu-cli/tests/world_config.rs: a_bad_name_starts_no_capture | covered | pass | 3 |
| A bad name beside a good name starts a capture | crates/mu-cli/tests/world_config.rs: a_bad_name_beside_a_good_name_starts_a_capture | covered | pass | 3 |
| Two bad names | crates/mu-cli/tests/journal.rs: two_bad_names | covered | pass | 3 |
| A capture names the notices | crates/mu-cli/tests/world_config.rs: a_capture_names_the_notices | covered | pass | 3 |
| A capture names sent | crates/mu-cli/tests/world_config.rs: a_capture_names_sent | covered | pass | 3 |
| Two rules match | crates/mu-cli/tests/world_config.rs: two_rules_match | covered | pass | 3 |
| A character rule and a global rule | crates/mu-cli/tests/world_config.rs: a_character_rule_and_a_global_rule | covered | pass | 3 |
| No match | crates/mu-cli/tests/world_config.rs: no_match | covered | pass | 3 |
| A rule that names main | crates/mu-cli/tests/world_config.rs: a_rule_that_names_main | covered | pass | 3 |
| Two rules name one stream | crates/mu-cli/tests/world_config.rs: two_rules_name_one_stream | covered | pass | 3 |
| A stop of a character rule | crates/mu-cli/tests/world_config.rs: a_stop_of_a_character_rule | covered | pass | 3 |
| The rules before a stop | crates/mu-cli/tests/world_config.rs: the_rules_before_a_stop | covered | pass | 3 |
| A stop with no stream | crates/mu-cli/tests/world_config.rs: a_stop_with_no_stream | covered | pass | 3 |
| A stop of false | crates/mu-cli/tests/world_config.rs: a_stop_of_false | covered | pass | 3 |
| A stop after a bad name | crates/mu-cli/tests/world_config.rs: a_stop_after_a_bad_name | covered | pass | 3 |
| A stop that is not a boolean | crates/mu-cli/tests/world_config.rs: a_stop_that_is_not_a_boolean | covered | pass | 3 |
| A capture with stop | crates/mu-cli/tests/world_config.rs: a_capture_with_stop | covered | pass | 3 |
| A capture with stop and no stream | crates/mu-cli/tests/world_config.rs: a_capture_with_stop_and_no_stream | covered | pass | 3 |
| A line that a capture does not see | crates/mu-cli/tests/world_config.rs: a_line_that_a_capture_does_not_see | covered | pass | 3 |
| An end that a capture does not see | crates/mu-cli/tests/world_config.rs: an_end_that_a_capture_does_not_see | covered | pass | 3 |
| A name that is a word of the sentences | crates/mu-cli/tests/world_config.rs: a_stream_name_that_is_a_word | covered | pass | 3 |
| The length of a name | crates/mu-cli/tests/world_config.rs: the_length_of_a_name | covered | pass | 3 |
| An unknown world | crates/mu-cli/tests/world_config.rs: match_an_unknown_world | covered | pass | 3 |
| No rules | crates/mu-cli/tests/world_config.rs: match_with_no_rules | covered | pass | 3 |
| A bad name on stderr | crates/mu-cli/tests/world_config.rs: a_bad_name_on_stderr | covered | pass | 3 |
| A slow pattern | crates/mu-core/src/rules.rs: a_slow_pattern, the_text_of_a_slow_rule | covered | pass | 3 |
| A slow pattern with no match | crates/mu-core/src/rules.rs: a_slow_pattern_with_no_match_tries_the_next_rule | covered | pass | 3 |
| A slow match that ends at the backtrack limit | crates/mu-core/src/rules.rs: a_slow_backtrack_limit_turns_the_rule_off | covered | pass | 3 |
| A slow pattern with a bad name | crates/mu-core/src/rules.rs: a_slow_pattern_with_a_bad_name; crates/mu-cli/tests/world_config.rs: a_bad_name_on_stderr | covered | pass | 3 |
| A match of exactly 250 ms | crates/mu-core/src/rules.rs: the_slow_limit_is_above_250_ms | covered | pass | 3 |
| A connect turns the rule on again | crates/mu-core/src/rules.rs: a_connect_turns_the_rule_on_again | covered | pass | 3 |
| A slow pattern starts no capture | crates/mu-core/src/rules.rs: a_slow_pattern_starts_no_capture | covered | pass | 3 |
| A slow until ends the capture | crates/mu-core/src/rules.rs: a_slow_until_ends_the_capture | covered | pass | 3 |
| A slow rule with stop | crates/mu-core/src/rules.rs: a_slow_rule_with_stop | covered | pass | 3 |
| A rule error names its kind | crates/mu-cli/tests/telemetry_engine.rs: rule_error_names_its_kind | covered | pass | 3 |
| A hook that adds a line break | crates/mu-cli/tests/telemetry_engine.rs: hook_line_break_names_its_kind | covered | pass | 3 |
| Each kind of a Lua script error | crates/mu-cli/tests/telemetry_engine.rs: each_kind_of_a_lua_script_error | covered | pass | 3 |
| A line with too many streams | crates/mu-cli/tests/telemetry_engine.rs: too_many_streams_names_its_kind | covered | pass | 3 |
| The rules of each type | crates/mu-cli/tests/world_config.rs: the_rules_of_each_type | covered | pass | 3 |
| A rule off for each world | crates/mu-cli/tests/world_config.rs: a_rule_off_for_each_world | covered | pass | 3 |
| A rule of the user with the id of a default | crates/mu-cli/tests/world_config.rs: a_rule_of_the_user_with_the_id_of_a_default | covered | pass | 3 |
| A rule of the user with stop | crates/mu-cli/tests/world_config.rs: a_rule_of_the_user_with_stop | covered | pass | 3 |
| Pages of TinyMUX | crates/mu-cli/tests/world_config.rs: pages_of_tinymux | covered | pass | 3 |
| Pages of PennMUSH | crates/mu-cli/tests/world_config.rs: pages_of_pennmush | covered | pass | 3 |
| Pages of RhostMUSH | crates/mu-cli/tests/world_config.rs: pages_of_rhostmush | covered | pass | 3 |
| Pages of Evennia | crates/mu-cli/tests/world_config.rs: pages_of_evennia | covered | pass | 3 |
| Pages of AresMUSH | crates/mu-cli/tests/world_config.rs: pages_of_aresmush | covered | pass | 3 |
| Lines that are not pages | crates/mu-cli/tests/world_config.rs: lines_that_are_not_pages | covered | pass | 3 |
| Lines that are not pages on the other servers | crates/mu-cli/tests/world_config.rs: lines_that_are_not_pages_on_the_other_servers | covered | pass | 3 |
| Lines that are not pages on RhostMUSH | crates/mu-cli/tests/world_config.rs: lines_that_are_not_pages_on_rhostmush | covered | pass | 3 |
| Lines that are not pages on Evennia | crates/mu-cli/tests/world_config.rs: lines_that_are_not_pages_on_evennia | covered | pass | 3 |
| Lines that are not pages on AresMUSH | crates/mu-cli/tests/world_config.rs: lines_that_are_not_pages_on_aresmush | covered | pass | 3 |
| Channels of TinyMUX | crates/mu-cli/tests/world_config.rs: channels_of_tinymux | covered | pass | 3 |
| Channels of RhostMUSH | crates/mu-cli/tests/world_config.rs: channels_of_rhostmush | covered | pass | 3 |
| Channels of Evennia | crates/mu-cli/tests/world_config.rs: channels_of_evennia | covered | pass | 3 |
| Channels of PennMUSH | crates/mu-cli/tests/world_config.rs: channels_of_pennmush | covered | pass | 3 |
| Channels of AresMUSH | crates/mu-cli/tests/world_config.rs: channels_of_aresmush | covered | pass | 3 |
| A page of AresMUSH is no channel | crates/mu-cli/tests/world_config.rs: a_page_of_aresmush_is_no_channel | covered | pass | 3 |
| A name that spaces make too long | crates/mu-cli/tests/world_config.rs: a_name_that_spaces_make_too_long | covered | pass | 3 |
| The edges of a channel name | crates/mu-cli/tests/world_config.rs: the_edges_of_a_channel_name | covered | pass | 3 |
| Each built-in type reads as quirks | crates/mu-core/tests/world_config.rs: built_in_types_hold_only_quirks_rules_and_scripts | covered | pass | 3 |
| A global preference is not hidden by a type | crates/mu-cli/tests/world_config.rs: global_preference_is_not_hidden_by_a_type | covered | pass | 3 |
| A user type with a built-in name | crates/mu-cli/tests/world_config.rs: user_type_with_a_built_in_name | covered | pass | 3 |
| A built-in type that extends another | crates/mu-cli/tests/world_config.rs: built_in_type_that_extends_another | covered | pass | 3 |
| A built-in type extends only a built-in type | crates/mu-core/tests/world_config.rs: built_in_type_extends_only_a_built_in_type | covered | pass | 3 |
| Entries from each layer | crates/mu-cli/tests/world_config.rs: entries_from_each_layer | covered | pass | 3 |
| A layer disables an inherited rule | crates/mu-cli/tests/world_config.rs: layer_disables_an_inherited_rule | covered | pass | 3 |
| A layer replaces an inherited rule | crates/mu-cli/tests/world_config.rs: layer_replaces_an_inherited_rule | covered | pass | 3 |
| An entry with no id | crates/mu-cli/tests/world_config.rs: entry_with_no_id | covered | pass | 3 |
| A disable with no target | crates/mu-cli/tests/world_config.rs: disable_with_no_target | covered | pass | 3 |
| A layer disables an inherited script | crates/mu-cli/tests/world_input.rs: a_layer_disables_an_inherited_script | covered | pass | 3 |
| A layer replaces an inherited script | crates/mu-cli/tests/world_input.rs: a_layer_replaces_an_inherited_script | covered | pass | 3 |
| A rule of global.toml with the id of a built-in rule | crates/mu-core/src/world/resolve.rs: a_global_rule_replaces_a_built_in_rule | covered | pass | 3 |
| A game disables a rule that two layers hold | crates/mu-core/src/world/resolve.rs: a_game_disables_a_rule_of_two_layers | covered | pass | 3 |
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

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-config -p mu-core -p mu-cli --locked`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked`
- exit 0: `cargo nextest run -p mu-tui --test update --locked`
- exit 0: `mise run test:games`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --locked --test client -E 'test(/(^|::)an_id_in_a_later_line$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test journal -E 'test(/(^|::)two_bad_names$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)an_id_that_is_a_word_of_the_sentences$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)an_id_twice$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test layout -E 'test(/(^|::)the_length_of_an_id$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test telemetry_engine -E 'test(/(^|::)each_kind_of_a_lua_script_error$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test telemetry_engine -E 'test(/(^|::)hook_line_break_names_its_kind$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test telemetry_engine -E 'test(/(^|::)rule_error_names_its_kind$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test telemetry_engine -E 'test(/(^|::)too_many_streams_names_its_kind$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_back_reference$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_bad_name_beside_a_good_name$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_bad_name_beside_a_good_name_starts_a_capture$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_bad_name_beside_another_rule$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_bad_name_on_stderr$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_bad_name_starts_no_capture$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_capture_names_sent$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_capture_names_the_notices$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_capture_with_stop$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_capture_with_stop_and_no_stream$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_character_rule_and_a_global_rule$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_colored_line$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_disable_of_the_rule_keeps_the_script$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_field_id_in_a_rule$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_fixed_stream_in_upper_case$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_fixed_stream_names_sent$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_fixed_stream_that_is_not_a_name$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_fixed_stream_that_starts_with_sent$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_global_disable_of_the_other_kind$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_global_disable_that_no_built_in_type_holds$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_line_in_two_streams$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_line_that_a_capture_does_not_see$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_line_that_starts_and_could_end$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_list_of_streams_names_the_notices$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_lookbehind_and_a_named_group$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_name_from_a_capture_that_is_not_valid$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_name_that_spaces_make_too_long$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_page_of_aresmush_is_no_channel$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_pattern_that_does_not_compile$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_rule_of_the_user_with_stop$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_rule_of_the_user_with_the_id_of_a_default$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_rule_off_for_each_world$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_rule_that_names_main$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_rule_with_a_stream_loads$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_rule_with_an_unknown_field$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_rule_with_no_action$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_second_disable_of_a_built_in_script$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_space_and_an_underscore_in_a_captured_name$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_stop_after_a_bad_name$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_stop_of_a_character_rule$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_stop_of_false$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_stop_that_is_not_a_boolean$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_stop_with_no_stream$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_stream_name_that_is_a_word$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_who_list$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)a_world_without_the_disabled_script$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)an_action_with_no_pattern$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)an_empty_list_of_streams$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)an_end_that_a_capture_does_not_see$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)an_id_of_the_other_kind$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)another_rule_during_a_capture$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)built_in_type_that_extends_another$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)case_counts$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)channels_of_aresmush$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)channels_of_evennia$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)channels_of_pennmush$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)channels_of_rhostmush$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)channels_of_tinymux$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)disable_with_no_target$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)entries_from_each_layer$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)entry_with_no_id$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)global_preference_is_not_hidden_by_a_type$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)layer_disables_an_inherited_rule$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)layer_replaces_an_inherited_rule$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)lines_of_zero$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)lines_out_of_range$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)lines_that_are_not_pages$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)lines_that_are_not_pages_on_aresmush$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)lines_that_are_not_pages_on_evennia$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)lines_that_are_not_pages_on_rhostmush$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)lines_that_are_not_pages_on_the_other_servers$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)lines_without_until$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)match_an_unknown_world$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)match_with_no_rules$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)no_match$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)one_stream_for_each_channel$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)pages_of_aresmush$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)pages_of_evennia$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)pages_of_pennmush$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)pages_of_rhostmush$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)pages_of_tinymux$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)the_edges_of_a_channel_name$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)the_length_of_a_name$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)the_rules_before_a_stop$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)the_rules_of_each_type$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)too_many_streams$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)two_rules_match$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)two_rules_name_one_stream$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_config -E 'test(/(^|::)user_type_with_a_built_in_name$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)a_built_in_script_off_for_each_world$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)a_game_script_with_the_disabled_id$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)a_layer_disables_an_inherited_script$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked --test world_input -E 'test(/(^|::)a_layer_replaces_an_inherited_script$/)'`
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(/(^|::)a_connect_turns_the_rule_on_again$/)'`
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(/(^|::)a_slow_backtrack_limit_turns_the_rule_off$/)'`
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(/(^|::)a_slow_pattern$/)'`
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(/(^|::)a_slow_pattern_starts_no_capture$/)'`
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(/(^|::)a_slow_pattern_with_a_bad_name$/)'`
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(/(^|::)a_slow_pattern_with_no_match_tries_the_next_rule$/)'`
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(/(^|::)a_slow_rule_with_stop$/)'`
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(/(^|::)a_slow_until_ends_the_capture$/)'`
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(/(^|::)the_slow_limit_is_above_250_ms$/)'`
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(/(^|::)the_text_of_a_slow_rule$/)'`
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(/(^|::)a_game_disables_a_rule_of_two_layers$/)'`
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(/(^|::)a_global_disable_keeps_the_global_entry$/)'`
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(/(^|::)a_global_rule_replaces_a_built_in_rule$/)'`
- exit 0: `cargo nextest run -p mu-core --locked --lib -E 'test(/(^|::)the_global_layer_disables_a_built_in_rule$/)'`
- exit 0: `cargo nextest run -p mu-core --locked --test world_config -E 'test(/(^|::)built_in_type_extends_only_a_built_in_type$/)'`
- exit 0: `cargo nextest run -p mu-core --locked --test world_config -E 'test(/(^|::)built_in_types_hold_only_quirks_rules_and_scripts$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)a_line_that_one_output_shows_gives_no_notice$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)a_stream_alone_after_a_line_that_showed$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)a_stream_with_no_output_gives_one_notice$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)the_echo_with_no_quiet_line$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)the_hint_of_a_stream_with_no_output_comes_back_after_a_reset$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)the_hint_of_a_stream_with_no_output_goes_to_the_world_of_the_line$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked --test update -E 'test(/(^|::)the_notice_comes_back_after_256_newer_pairs$/)'`

## Dropped

None.

## Lens notes

- verify: The sentence part 'The line SHALL stay in the journal' is unchanged by this change; the client code at update.rs writes nothing to the journal, and no test of this change names it.
- verify: The CLI test the_length_of_an_id asserts only that the error line holds `64`; the exact text 'at most 64 characters' is asserted by an_id_of_65_characters in crates/mu-config/tests/layout.rs and a_stream_name_of_65_characters in crates/mu-config/tests/stream.rs.
- verify: The `_` of an id is exercised by the generator `[a-z][a-z0-9_-]{0,63}` of a_line_reads_back, whose expect panics if BlockId::new refuses `_`, and by a_stream_name_with_an_underscore.
- verify: D4 holds: the retain at update.rs:2236 drops the missing streams before first_no_output when any pane takes the line, so such a stream never enters the memory of the pairs; a_stream_alone_after_a_line_that_showed fails if the order is reversed.
- verify: I3 is enforced at crates/mu-tui/src/update.rs:2236 and its test a_line_that_one_output_shows_gives_no_notice exists at crates/mu-tui/tests/update.rs:1759.
- verify: a_rule_with_a_stream_loads disables both defaults although its scenario GIVEN does not. The THEN still holds under the GIVEN as written, so no finding.
- verify: The tests of 'Lines out of range', 'Lines of zero' and 'Lines without until' name the rule chan where the scenarios name who. The code path is the same.
- verify: two_bad_names in crates/mu-cli/tests/journal.rs: the error is asserted with seq below the line `one`, and the session reads events in order, so once it holds the line `two` it holds every error of both lines. No unproven wait.
- verify: All six verification runs passed.
- verify: a_slow_pattern_with_a_bad_name asserts the error kinds [SlowRule, BadName] and the stream main, not the texts; the text with 250 ms is asserted by the_text_of_a_slow_rule and the text with chan-role.play by a_bad_name_on_stderr, both from the same format calls (rules.rs:512 and rules.rs:635), so the scenario counts as covered.
- verify: R-19 (fixed): match_with_no_rules now runs with NO_DEFAULTS (both built-in rules off), which is the GIVEN of the scenario No rules; the defect is gone.
- verify: The stop and capture tests of the user rules hold with the built-in rules on as well: global rules run before the rules of the type, and the inputs such as [Role.Play] contain a dot that the mux-channel class refuses, so no default masks or adds a stream.
- verify: The engine code of stop, capture and the slow guard (rules.rs route_with, apply, MatchGuard::judge) is unchanged by this change; the delta of these requirements is the 64-character limit and _ of an id (step.rs:10, step.rs:24), the space-to-__ map (rules.rs:253) and the disable lines of the tests.
- verify: The only change to this requirement is the line of the scenario 'A rule error names its kind', from `[Role Play] hi` to `[Role.Play] hi`, because D8 maps a captured space to `__`. At head the expansion lowercases and maps spaces (crates/mu-core/src/rules.rs:253), so the name is `chan-role.play`, and `.` is not an id byte (crates/mu-config/src/layout/step.rs:10), so the rule reports BadName.
- verify: world_with_rules (crates/mu-core/tests/support/mod.rs:87) builds the rules directly with no built-in type, so mux-channel and mux-page do not run in the telemetry tests, and `[Role.Play]` would not match the default channel class anyway.
- verify: The wait of rule_error_names_its_kind holds: script_error emits the metric before it records the ScriptError event (crates/mu-core/src/session.rs:846-853), so wait_event on ScriptError proves the counter is recorded.
- verify: No open task: apply.json lists all 10 tasks done.
- verify: The tests of the scenarios 'Entries from each layer' and 'A layer replaces an inherited rule' add NO_DEFAULTS to global.toml, a GIVEN that the scenario text does not state, unlike 'A layer disables an inherited rule'. The scenario THEN still holds at head with the defaults, which come after in the order of the check (a_rule_of_a_built_in_type_is_last), so no grade changes.
- verify: Prior R-10 (fixed): the property test the_built_in_rules_hold_for_any_line exists at crates/mu-core/tests/world_config.rs:826 and checks I1 and I2 over any text and over channel lines, so the row is not raised again.
- verify: D1, D2 and D3 match the TOML files: rhostmush holds only mux-page and gets mux-channel from tinymux, and each pattern is the one of the D3 table. I1 and I2 are enforced at their Enforced paths and their Test entries exist.
- verify: The live check page_streams in crates/mu-server/tests/live_games.rs:416 asserts exact streams for each line with a mux-page mark; pages() waits for those lines first, so the check is not empty on TinyMUX and Evennia.
- verify: resolve.rs has no change in this diff; the requirement is MODIFIED only in its scenario An id of the other kind in global.toml, which now uses mux-whisper, a script id alone of tinymux and evennia (builtin.rs:34, builtin.rs:56) and no rule id of any type file.
- verify: a_global_disable_of_the_other_kind is no masked check: mux-whisper is a built-in script, so a check that ignored the kind would accept it, and without check_global_disable the load succeeds, since accumulate_rules skips the remove for the global layer.
- verify: D1 holds at head: each of the five type files holds or inherits mux-page and mux-channel (rhostmush inherits mux-channel from tinymux), so one disable.rules entry in global.toml reaches every built-in family.
- verify: All six verification runs exited 0; run 1 covers the mu-core unit tests of resolve.rs and the mu-cli tests world_config.rs and world_input.rs.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Invariants"],"I1: A channel line of a built-in rule gives a valid stream name or no stream."] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | I1 is enforced in four TOML files, but its only edge test runs on tinymux, so the 27/28 bound of the evennia, pennmush and aresmush channel patterns has no test. |
| R-2 | 1 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-config/spec.md","Requirement: A default rule finds each channel line"],"`<name>` SHALL be 1 to 27 letters, digits and `-`."] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | The lower bound of the channel name is not tested: a class written `{0,27}` passes every planned edge, yet `[] hi` then gets the stream `chan-`, which is a valid id. |
| R-3 | 1 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D3: The patterns"],"A channel line is `^\\\\[([A-Za-z0-9-]{1,27})\\\\] `, or with `<` and `>`."] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | ped-3: No planned edge holds a non-ASCII letter: a class `[\\w-]{1,27}` passes all five planned names, yet `[Café] hi` gives `chan-café`, a bad name with a script error.; pfi-2: The channel-name rule (class and limit 27) is written in four type files (evennia a copy of tinymux, aresmush nearly of pennmush), and the edge test runs on tinymux alone. |
| R-4 | 1 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-config/spec.md","Requirement: A default rule finds each channel line"],"On `aresmush`, `<PM> ` SHALL NOT be a channel."] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | Only the `<PM>` side of the AresMUSH exclusion is tested; a lookahead `(?!PM)` also drops `<PMs>` or `<PM-Help>`, and every planned test still passes. |
| R-5 | 1 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-config/spec.md","Requirement: A default rule finds each page"],"A whisper, a message about an idle or absent player and a refused page SHALL get neither from this rule."] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | The negative side of mux-page is tested on tinymux and pennmush only; the own patterns of rhostmush (with its `.*?` prefix), evennia and aresmush have no whisper or idle line test. |
| R-6 | 1 | 2 | should-fix | in-change | drift | ["path","crates/mu-core/src/world/types/tinymux.toml",13] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | The received-page branches of mux-page repeat the page regexes of names.patterns in the same type files, and task 1.6 corrects only the rule after a live game shows another format. |
| R-7 | 1 | 2 | should-fix | in-change | drift | ["path","docs/src/content/docs/guides/layouts.md",177] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | The layouts.md spawn example keeps hand-written chan and page rules that copy the new built-in rules, and D6 does not remove them. |
| R-8 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"The live game tests of TinyMUX, AresMUSH and Evennia check the page lines."] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  | severity? should-fix 0.72 | The last risk says the live game test checks the page lines of AresMUSH, but the live AresMUSH game has no page line: its list of pages is empty and its one page to itself is refused. Task 1.6 adds no page there, so the AresMUSH check passes with no line to check. |
| R-9 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","D2: A built-in type sets rules"],"`Quirks` gets the field `rules`, with the guard `deserialize_with = \\"table\\"` of the other tables."] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | pap-2: D2 gives the new field `rules` of `Quirks` the guard `deserialize_with = "table"`, and Reuse names `rules` of `LayerFile` as that guard. At head, `rules` of `LayerFile` has only `#[serde(default)]` and no `table` guard. Also, `table` returns `Option<T>`, but `rules` is a plain `toml::Table`.; pfi-4: D2 gives Quirks.rules a `table` guard, but the `rules` of LayerFile that Reuse names as the pattern has none. |
| R-10 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I2: A built-in rule never takes a line out of `main`."] | resolved | resolved in round 3 from fixed 274b06167c2a26b55e212345d71ac398dcbc9e49 | 2 |  | severity? blocker 0.67 | I1 and I2 hold over every line, an unbounded domain, yet each is planned with fixed examples only. |
| R-11 | 1 | 2 | should-fix | in-change | next-change | ["artifact",["review","intent"],"A rule is a match part and actions"] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | the requirement 'A rule is a match part and actions' carries no item of the proposal's What Changes and no part of the goal |
| R-12 | 1 | 2 | should-fix | in-change | next-change | ["artifact",["review","intent"],"The fields of a rule are checked at the load"] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | the requirement 'The fields of a rule are checked at the load' carries no item of the proposal's What Changes and no part of the goal |
| R-13 | 1 | 2 | should-fix | in-change | next-change | ["artifact",["review","intent"],"A pattern has the full syntax of fancy-regex"] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | the requirement 'A pattern has the full syntax of fancy-regex' carries no item of the proposal's What Changes and no part of the goal |
| R-14 | 1 | 2 | should-fix | in-change | next-change | ["artifact",["review","intent"],"A capture can span several lines"] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | the requirement 'A capture can span several lines' carries no item of the proposal's What Changes and no part of the goal |
| R-15 | 1 | 2 | should-fix | in-change | next-change | ["artifact",["review","intent"],"A bad name is reported once"] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | the requirement 'A bad name is reported once' carries no item of the proposal's What Changes and no part of the goal |
| R-16 | 1 | 2 | should-fix | in-change | next-change | ["artifact",["review","intent"],"A stop holds for the lines of a capture"] | resolved | resolved in round 2 from fixed 4ba842db5675d723b199ec56c5f9e0341fa7bae9 | 1 |  |  | the requirement 'A stop holds for the lines of a capture' carries no item of the proposal's What Changes and no part of the goal |
| R-17 | 2 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D8: A captured space becomes `__`, and `_` is an id character"],"A fixed name of a rule with a space stays an error, and so does a name from a hook."] | resolved | resolved in round 3 from fixed 274b06167c2a26b55e212345d71ac398dcbc9e49 | 2 |  |  | D8 maps a space to `__` only in an expanded template, and a fixed name with a space stays a load error. No task tests the fixed side of that split. If the implementation maps spaces in `template()`, before the `$` check, `stream = "my chan"` loads as `my__chan` and every planned test still passes. |
| R-18 | 2 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: The length of an id"],"the stderr of the second run holds one line that contains `line 3` and `64`"] | resolved | resolved in round 3 from fixed 274b06167c2a26b55e212345d71ac398dcbc9e49 | 2 |  |  | The scenario "The length of an id" requires the error of an id of 65 characters to name `64`. Task 1.0 only changes the numbers of `an_id_of_33_characters`, which asserts `line 2` and the id text. The hard-coded message "at most 32 characters" then survives every planned test. |
| R-19 | 2 | 3 | should-fix | in-change | false-test | ["artifact",["specs/line-rules/spec.md","Scenario: No rules"],"**GIVEN** the configuration has no rule with an action"] | resolved | resolved in round 3 from fixed 274b06167c2a26b55e212345d71ac398dcbc9e49 | 2 |  |  | The scenario "No rules" assumes a configuration with no rule that has an action. Its test runs on `Config::base()`, whose game extends `tinymux`, so after task 1.3 the world holds `mux-page` and `mux-channel`. The test still passes, but it now proves only that the defaults miss `hi`. Task 1.2 does not name this scenario, because its text does not change. |
| R-20 | 2 | 3 | should-fix | in-change | drift | ["artifact",["tasks.md","1. The rules of the built-in types"],"take the number of its error from the constant, and let `is_id_byte` take `_`."] | resolved | resolved in round 3 from fixed 274b06167c2a26b55e212345d71ac398dcbc9e49 | 2 |  |  | D8 adds `_` to is_id_byte alone, but two error texts and the guide restate the id characters or bad names, and no task updates them. |
| R-21 | 2 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D6: The documentation"],"Its spawn example drops its rules `chan` and `page`, which copy the defaults"] | resolved | resolved in round 3 from fixed 274b06167c2a26b55e212345d71ac398dcbc9e49 | 2 |  |  | D6 removes the `chan` and `page` copies of the defaults from layouts.md only; configuration.md keeps the same two rules as examples. |
| R-22 | 2 | 3 | suggestion | in-change |  | ["path","crates/mu-config/tests/layout.rs",35] | resolved | resolved in round 3 from fixed 274b06167c2a26b55e212345d71ac398dcbc9e49 | 2 |  |  | Two round-trip properties of ids still generate the old domain, a 1 to 32 character id with no `_`: the plan line in `a_line_reads_back` and the wire codec in `the_wire_gives_the_same_streams`. The ids of 33 to 64 characters, and the ids with `_`, that D7 and D8 add never reach the layout writer, the parser or the wire codec. |
| R-23 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/world_config.rs",2490] | fixed | ed9cabce9fb7e9216f1f5d39fc713c3b79ad858d | 3 |  | severity? should-fix 0.72 | The only test of the scenario 'A line in two streams' now passes with the user rule `page` removed or broken. The world alpha extends tinymux, and the new default mux-page matches `Bob pages: hi` and gives the same streams `pages,main`. Unlike the other scenarios of user rules, D5 did not turn mux-page off here. |
| R-24 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A stream name comes from a template"] | fixed | ed9cabce9fb7e9216f1f5d39fc713c3b79ad858d | 3 |  |  | the requirement 'A stream name comes from a template' is PARTIAL: The code does the whole sentence. The scenario 'A line in two streams' has no test that fails without its behavior: on `Bob pages: hi` the default mux-page of tinymux gives `pages,main`, so `a_line_in_two_streams` passes with the user rule `page` removed (ver-1). |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/journal.rs | bdb567b99626a03beebc822d9158086f1e08a047 |
| crates/mu-cli/tests/layout.rs | 66376aba4d69107e1b9bb7c579771dc27572732a |
| crates/mu-cli/tests/telemetry_engine.rs | 832dc89e384605c1e2ad67a2492f644e3928cd33 |
| crates/mu-cli/tests/world_config.rs | 7cd54a90b6701f615e53b547f26e3fc9253be695 |
| crates/mu-config/src/layout/mod.rs | 61fb2d1b2cf81861666da235a4a571ceab8897f3 |
| crates/mu-config/src/layout/step.rs | b1c7a4f42356baea36b3ec022caaef55a631be46 |
| crates/mu-config/src/stream.rs | a21f79948b338b0c7df540653c3bcf7ef70d8a25 |
| crates/mu-config/tests/layout.rs | f4d207f608c6bd1d9754154aac43af0aaa4baaf3 |
| crates/mu-config/tests/stream.rs | 37a6b286e16fbc24ea0bf46b8f4d40cafb26eeb7 |
| crates/mu-core/src/rules.rs | e23c8057650f00d80d581823d31e20a6016a0953 |
| crates/mu-core/src/world/builtin.rs | fbaf91ee8662509cfe3bfa3ad2923b9fccc095ac |
| crates/mu-core/src/world/layer.rs | 98f6182fef294753750d307bc8dcb7a07ccee16b |
| crates/mu-core/src/world/types/aresmush.toml | b7a455e102e392268992b6c7a5d80c50c4469770 |
| crates/mu-core/src/world/types/evennia.toml | 11072f20f3435ec5a4b9ad1431b91080f9b9e118 |
| crates/mu-core/src/world/types/pennmush.toml | 3748122fa5ccff5c08215fbfe37628283c72c78a |
| crates/mu-core/src/world/types/rhostmush.toml | f96acf97521204647cf1cd8fd16c0d3c02fbd156 |
| crates/mu-core/src/world/types/tinymux.toml | a4533e5558b49a4e4bdb0436f09602e0858f3ab9 |
| crates/mu-core/tests/world_config.rs | b909a663e90b836de8877e577f76f5c0f8c6bf0f |
| crates/mu-server/tests/live_games.rs | 3258b8c7897f2625ee50f2c161a3da34018fcf0d |
| crates/mu-tui/src/update.rs | 421917fd25bb92662aa56e788dd3e5356e357982 |
| crates/mu-tui/tests/update.rs | 553afb91092d125e7da1961f1def3e2dfb29f6c8 |
| docs/src/content/docs/decisions/internal-streams.md | f6ea37bf5e675b94f4a0b57fc75f6250b1665ecb |
| docs/src/content/docs/decisions/world-type-profiles.md | 1f84b13b556782137e9743d9ce54f64f55718cf4 |
| docs/src/content/docs/guides/configuration.md | eab86d95644fa45aab4c13207d46abbfde634bd6 |
| docs/src/content/docs/guides/layouts.md | 6d951c2390cd0a20f834cdf9655b6eb3842f9b44 |
| openspec/changes/builtin-line-rules/.openspec.yaml | 34095b918e7018e6283d0e33cdea8e27d79d8c85 |
| openspec/changes/builtin-line-rules/clarify.md | c016564db4464b55cd5b147860b3a406aa15ec3f |
| openspec/changes/builtin-line-rules/design.md | ab191ceb02bce50856e88a8ace3ef8a7053b6036 |
| openspec/changes/builtin-line-rules/proposal.md | b2164dbda5999874b9328e325330faf499c049bc |
| openspec/changes/builtin-line-rules/specs/client-layout/spec.md | 81b95e961b5ea7f40058e10d59e54c3f3440d97b |
| openspec/changes/builtin-line-rules/specs/line-rules/spec.md | a2599f59528b014757348166a0832aeb239fc9e1 |
| openspec/changes/builtin-line-rules/specs/telemetry/spec.md | 9e778ec27806ed5951d75b4e6e6998c70264eb06 |
| openspec/changes/builtin-line-rules/specs/world-config/spec.md | e0ebc06a85603d616d311c691f69d46247146da6 |
| openspec/changes/builtin-line-rules/tasks.md | sha256:431aa198f9dea39e68fdff00d0d575a399f0d9204d1f09e3cb3a9bae06462632 |
| openspec/review.json | absent |

## Plan review (2026-12-13)

Verdict approve-with-notes at head b4f7ac4fa3e05ef11d1ce3443ed537627b7fce77.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-10 | plan-edges | should-fix | in-change | The property test of I1 and I2 gives each type any line and asserts no error of a rule. A random line almost never has the form `[<name>] `, so I1 gets no case from it. And where a generator does reach the long-name edge, the assertion is false: the spec requires a script error for a name whose spaces push the stream past 64. | design.md > Invariants — "which gives each type any line and finds `main` in its streams and no error of a rule" | In task 1.3, build `the_built_in_rules_hold_for_any_line` from two strategies: any::<String>(), and a channel-shaped line made of `[` or `<`, then `[A-Za-z0-9_ -]{0,61}`, then `] ` or `> `, then any text. Assert that `main` is always in the streams, and that each `chan-` stream is a valid StreamName of at most 64 characters. Assert a script error of `mux-channel` exactly when the name has 59 characters or less and its length plus its spaces is more than 59, and no error otherwise. Write the same condition into I1 and I2 of design.md. | regression | severity? blocker 0.67 | false-test |
| R-17 | plan-edges | should-fix | in-change | D8 maps a space to `__` only in an expanded template, and a fixed name with a space stays a load error. No task tests the fixed side of that split. If the implementation maps spaces in `template()`, before the `$` check, `stream = "my chan"` loads as `my__chan` and every planned test still passes. | design.md > D8: A captured space becomes `__`, and `_` is an id character — "A fixed name of a rule with a space stays an error, and so does a name from a hook." | In task 1.0, add `a_fixed_stream_with_a_space` to `crates/mu-cli/tests/world_config.rs`. It gives the game `alpha` the rule `chan` with `pattern = "x"` and `stream = "my chan"`, runs `mu world list --config <dir>`, and asserts exit status 1 and a stderr that names `games/alpha.toml`, `chan` and `my chan`. Run it with `cargo nextest run -p mu-cli --test world_config --locked`. |  |  | unmet-requirement |
| R-18 | plan-edges | should-fix | in-change | The scenario "The length of an id" requires the error of an id of 65 characters to name `64`. Task 1.0 only changes the numbers of `an_id_of_33_characters`, which asserts `line 2` and the id text. The hard-coded message "at most 32 characters" then survives every planned test. | specs/client-layout/spec.md > Scenario: The length of an id — "the stderr of the second run holds one line that contains `line 3` and `64`" | In task 1.0, add `the_length_of_an_id` to `crates/mu-cli/tests/layout.rs`. It runs `mu layout show mine` on `output`, `editor below main` and `output as <id> right of main`, with an id of 64 and then of 65 letters `a`. It asserts exit 0 for the first run, and for the second a stderr line that holds `line 3` and `64`. Also assert `64` in the error of `StreamName::new` with 65 characters in `crates/mu-config/tests/stream.rs`. |  |  | unmet-requirement |
| R-19 | plan-edges | should-fix | in-change | The scenario "No rules" assumes a configuration with no rule that has an action. Its test runs on `Config::base()`, whose game extends `tinymux`, so after task 1.3 the world holds `mux-page` and `mux-channel`. The test still passes, but it now proves only that the defaults miss `hi`. Task 1.2 does not name this scenario, because its text does not change. | specs/line-rules/spec.md > Scenario: No rules — "**GIVEN** the configuration has no rule with an action" | Add `**AND** global.toml sets disable.rules = ["mux-page", "mux-channel"]` to the scenario "No rules" in the line-rules delta, as D5 does for the other scenarios. Add the scenario to the Covers line of task 1.2, and write that global.toml in `match_with_no_rules`. |  |  | false-test |
| R-20 | plan-fit | should-fix | in-change | D8 adds `_` to is_id_byte alone, but two error texts and the guide restate the id characters or bad names, and no task updates them. | tasks.md > 1. The rules of the built-in types — "take the number of its error from the constant, and let `is_id_byte` take `_`." | In task 1.0, write the id characters once beside `is_id_byte`, as `NAME_RULE` does, and build both error texts from it. In task 3.1, add `_` to the guide's name rule and replace its `chan-role play` example, which D8 makes a good name. |  |  | drift |
| R-21 | plan-fit | should-fix | in-change | D6 removes the `chan` and `page` copies of the defaults from layouts.md only; configuration.md keeps the same two rules as examples. | design.md > D6: The documentation — "Its spawn example drops its rules `chan` and `page`, which copy the defaults" | In D6 and task 3.1, change the examples `rules.chan` and `rules.page` of configuration.md to rules that no default covers, or point them to `mux-channel` and `mux-page`. |  |  | drift |
| R-22 | plan-edges | suggestion | in-change | Two round-trip properties of ids still generate the old domain, a 1 to 32 character id with no `_`: the plan line in `a_line_reads_back` and the wire codec in `the_wire_gives_the_same_streams`. The ids of 33 to 64 characters, and the ids with `_`, that D7 and D8 add never reach the layout writer, the parser or the wire codec. | crates/mu-config/tests/layout.rs:35 — ""[a-z][a-z0-9-]{0,31}"" | In task 1.0, change both generators to `[a-z][a-z0-9_-]{0,63}` with proptest. In `crates/mu-config/tests/layout.rs`, filter out a line longer than LINE_MAX (256), because three anchors of 64 characters can pass it. Run them with `cargo nextest run -p mu-config --locked`. |  |  |  |

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
