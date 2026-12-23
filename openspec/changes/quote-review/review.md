---
verdict: approve
phase: implementation
reviewed_at: 2026-12-23T02:06:55+00:00
head: 2b8fb55df85deb2ee02e9c1aad0ce0e2334745f8
round: 3
next_id: 6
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
| 1 | plan | pass | 957c4707738843437bbfb699056dbbc9aa928a58 | 2bbba44ed5c68a32363e7ec5c18fa98f9c95d4e04c313c0587b1d5b995f3c3cb | fa9da4d4f945 | approve-with-notes | 5 | 0 | 0 | 0 |  |
| 2 | plan | check | 291c60eebcbd50a95f6942f53f649c3f20290d9f | 45862fbec0b75eb36a9ff7823c4b2bd5b26a98a9a371d3c0ae1505a882410927 | b1b32c85a7a5 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 2b8fb55df85deb2ee02e9c1aad0ce0e2334745f8 | 4cf29ac2e14c1eb0a3f880e1906d563239ffff45f0206a97b4f4842035430aad | b1b32c85a7a5 | approve | 0 | 0 | 0 | 5 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A quote says its counts before it goes | MET | crates/mu-model/src/texts.rs:179 — "let (lines, texts) = quote(world, lines, values, line_break, prefix, ends)"; crates/mu-model/src/texts.rs:187 — "ends: values.ends().clone(),"; crates/mu-model/src/quote.rs:222 — "lines: groups.iter().map(Vec::len).sum(),"; crates/mu-model/tests/quote.rs:467 — "assert_eq!((plan, rig.take().0), (plan_of(3, 2, 500, "@emit "), vec![]));"; crates/mu-model/tests/quote.rs:479 — "assert_eq!((plan.lines, plan.texts, plan.ends), (5, 4, ends));"; crates/mu-model/tests/quote.rs:487 — "assert_eq!((plan.lines, plan.texts, plan.ends), (1, 1, ends));"; crates/mu-model/tests/quote.rs:735 — "let (plan, texts) = case.run_with(&ends(case.ends.0, case.ends.1));" |  | 3 |
| A quote can have a header and a footer | MET | crates/mu-model/src/quote.rs:216 — "groups.insert(0, vec![header]);"; crates/mu-model/src/quote.rs:219 — "groups.push(vec![footer]);"; crates/mu-tui/src/update.rs:798 — "let took = model.core().quote(world, lines, prefix, ends);"; crates/mu-model/tests/quote.rs:354 — "quoted_with(&rig, ARIA, lines(&["one", "two"]), "@emit ", &ends),"; crates/mu-model/tests/quote.rs:370 — "Some(owned(&["replay starts", "one\\ntwo"]))"; crates/mu-model/tests/quote.rs:380 — "Some(owned(&[&header, "one"]))"; crates/mu-model/tests/quote.rs:389 — "Some(owned(&["%chreplay", "5\\\\%"]))"; crates/mu-model/tests/quote.rs:397 — "assert_eq!(quote(&rig, &["one"], ""), Some(owned(&["one"])));"; crates/mu-model/tests/quote.rs:752 — "prop_assert_eq!(texts, expected);" |  | 3 |
| A header and a footer have limits | MET | crates/mu-model/src/quote.rs:185 — "check_quote_text(text, most).map_err(\|error\| Refusal::Text { name, most, error })?;"; crates/mu-model/src/quote.rs:176 — "if lines.len() > LINES_MAX {"; crates/mu-model/src/quote.rs:202 — "return Err(Refusal::NoLine);"; crates/mu-config/src/quote_text.rs:26 — "if count > most {"; crates/mu-model/tests/quote.rs:417 — "assert_eq!(took.is_some(), good, "{name} {text:?}");"; crates/mu-model/tests/quote.rs:421 — "assert!(warning.contains(&named), "{text:?}: {warning}");"; crates/mu-model/tests/quote.rs:432 — "assert!(rig.core.quote(ARIA.to_owned(), lines, String::new(), ends));"; crates/mu-model/tests/quote.rs:441 — "assert!(warning.contains("no line to send"), "{warning}");" |  | 3 |
| A key marks a line of the game | MET | crates/mu-tui/src/search_view.rs:624 — "if self.marks.remove(&line.seq).is_some() {"; crates/mu-tui/src/search_view.rs:628 — "self.warning = Some(ONLY_GAME);"; crates/mu-tui/tests/search_view.rs:1476 — "assert_eq!((second, marked(&mut app)), (Some(2), Some(1)));"; crates/mu-tui/tests/search_view.rs:1488 — "assert!(warned_after_close(&mut app, &journal, text));" |  | 3 |
| A key opens the review step | MET | crates/mu-tui/src/search_view.rs:449 — "let lines = self.marks.values().map(plain).collect();"; crates/mu-tui/src/search_view.rs:445 — "self.warning = Some(NO_MARK);"; crates/mu-tui/tests/search_view.rs:1984 — "assert_eq!(list_rows(&mut app), ["one", "three"]);"; crates/mu-tui/tests/search_view.rs:2010 — "assert!(plain.iter().zip(&red).all(\|(now, then)\| now != then));"; crates/mu-tui/tests/search_view.rs:2021 — "assert!(warned_after_close(&mut app, &journal, "no line is marked"));" |  | 3 |
| The review step names what goes to the game | MET | crates/mu-tui/src/search_view.rs:941 — "": {}, {}, {}, wait {wait_ms} ms","; crates/mu-tui/src/update.rs:764 — "let plan = plan_of(prefix, ends);"; crates/mu-tui/tests/search_view.rs:2028 — "for part in ["Quote", "alpha/aria", "3 lines", "2 sends", "wait 500 ms"] {"; crates/mu-tui/tests/search_view.rs:2040 — "for part in ["1 line,", "1 send,", "wait 1000 ms"] {"; crates/mu-tui/tests/search_view.rs:2350 — "assert_top(&mut app, &["4 lines", "4 sends"]);" |  | 3 |
| Enter in the review step sends the quote | MET | crates/mu-tui/src/update.rs:798 — "let took = model.core().quote(world, lines, prefix, ends);"; crates/mu-tui/src/search_view.rs:486 — "self.ends.clone().unwrap_or_default(),"; crates/mu-tui/tests/search_view.rs:2112 — "assert_eq!(sends_of(&update(&mut app, waited)), [(ARIA, "@emit two")]);"; crates/mu-tui/tests/search_view.rs:2126 — "assert_eq!(list_rows(&mut app), ["two"]);"; crates/mu-tui/tests/search_view.rs:2157 — "assert_eq!(draw(&mut app), review);"; crates/mu-tui/tests/search_view.rs:2389 — "["@emit replay starts", "@emit one", "@emit replay ends"]"; crates/mu-tui/tests/search_view.rs:2416 — "assert_eq!(sent_texts(&mut app), ["replay starts", "one"]);" |  | 3 |
| The review step moves with the selection | MET | crates/mu-tui/src/search_view.rs:515 — "self.selected = self.selected.map(\|at\| at + 1);"; crates/mu-tui/src/search_view.rs:902 — "// The review step reads no line from the journal."; crates/mu-tui/tests/search_view.rs:2175 — "assert_eq!(selected(&app), Some("two"));"; crates/mu-tui/tests/search_view.rs:2355 — "assert_eq!(selected_rows(&mut app), ["replay starts"]);" |  | 3 |
| Esc drops an open range and leaves the review step | MET | crates/mu-tui/src/search_view.rs:697 — "self.end_review() \|\| self.range.take().is_some()"; crates/mu-tui/tests/search_view.rs:2192 — "(Some("Search"), Some("t7"), Some(1))"; crates/mu-tui/tests/search_view.rs:2206 — "assert_eq!(list_rows(&mut app), ["one", "a dragon"]);"; crates/mu-tui/tests/search_view.rs:2227 — "assert_eq!(marked_rows(&mut app), ["one", "three"]);" |  | 3 |
| A key drops a row in the review step | MET | crates/mu-tui/src/search_view.rs:615 — "self.drop_row();"; crates/mu-tui/src/search_view.rs:646 — "self.marks.remove(&line.seq);"; crates/mu-tui/tests/search_view.rs:2219 — "assert_eq!(list_rows(&mut app), ["one", "three"]);"; crates/mu-tui/tests/search_view.rs:2234 — "assert_eq!(sent_texts(&mut app), ["two"]);"; crates/mu-tui/tests/search_view.rs:2242 — "assert_eq!(search_row(&mut app), "> say");"; crates/mu-tui/tests/search_view.rs:2250 — "assert_eq!(list_rows(&mut app), ["two"]);" |  | 3 |
| A drop selects a marked line | MET | crates/mu-tui/src/search_view.rs:658 — "self.selected = next.or_else(\|\| older.iter().rposition(is_line));"; crates/mu-tui/tests/search_view.rs:2222 — "assert_eq!(selected(&app), Some("three"));"; crates/mu-tui/tests/search_view.rs:2259 — "assert_eq!(selected_rows(&mut app), ["one"]);"; crates/mu-tui/tests/search_view.rs:2268 — "assert_eq!(selected_rows(&mut app), ["one"]);"; crates/mu-tui/tests/search_view.rs:2280 — "assert_eq!(selected_rows(&mut app), ["two"]);"; crates/mu-tui/tests/search_view.rs:2297 — "assert!(selected(&app).is_some(), "{case}");" |  | 3 |
| The review step closes with its last marked line | MET | crates/mu-tui/src/search_view.rs:651 — "if self.marks.is_empty() {"; crates/mu-tui/tests/search_view.rs:2314 — "assert_eq!((title(&app), selected(&app)), (Some("Search"), Some("two")));"; crates/mu-tui/tests/search_view.rs:2323 — "assert_top(&mut app, &["Quote", "0 lines", "0 sends"]);"; crates/mu-tui/tests/search_view.rs:2333 — "assert_eq!(title(&app), Some("Search"));" |  | 3 |
| The review step shows the header and the footer | MET | crates/mu-tui/src/search_view.rs:514 — "self.lines.insert(0, Shown::plain(Source::Header, header));"; crates/mu-tui/src/view.rs:598 — "if row.end {"; crates/mu-tui/src/search_view.rs:648 — "Source::Header => self.ends.get_or_insert_default().header.clear(),"; crates/mu-tui/tests/search_view.rs:2345 — "["replay starts", "one", "two", "replay ends"]"; crates/mu-tui/tests/search_view.rs:2364 — "assert_eq!((line.as_str(), above.concat()), ("one", header));"; crates/mu-tui/tests/search_view.rs:2377 — "assert_eq!(list_rows(&mut app), ["one", "replay ends"]);"; crates/mu-tui/tests/search_view.rs:2398 — "assert_eq!(sent_texts(&mut app), ["one"]);"; crates/mu-tui/tests/search_view.rs:2409 — "assert_eq!(list_rows(&mut app), ["replay starts", "one"]);" |  | 3 |
| The fields of the tables names and quote | MET | crates/mu-core/src/world/layer.rs:347 — "header: Option<String>,"; crates/mu-core/src/world/layer.rs:264 — "pub struct NamesFields {"; crates/mu-cli/tests/world_config.rs:898 — "fails_naming(&with_names(line).list(), &["games/alpha.toml", field]);" |  | 3 |
| The table quote sets how a world takes a quote | MET | crates/mu-core/src/world/check.rs:298 — "("quote.prefix", prefix, QUOTE_PREFIX_MAX),"; crates/mu-core/src/world/check.rs:322 — "if value.is_some_and(\|value\| value > max) {"; crates/mu-cli/tests/world_config.rs:999 — "fails_naming(&prefix(text), &["games/alpha.toml", "quote.prefix"]);"; crates/mu-cli/tests/world_config.rs:1015 — "fails_naming(&number(value), &["games/alpha.toml", &path]);"; crates/mu-cli/tests/world_config.rs:1038 — "&["games/alpha.toml", "quote.delay"]," |  | 3 |
| A later layer replaces a field of quote | MET | crates/mu-core/src/world/resolve.rs:343 — "header: Some(String::new()),"; crates/mu-cli/src/world.rs:662 — ""quote.header" => world.quote.header().into(),"; crates/mu-cli/tests/world_config.rs:1136 — ""header = \\"\\" # characters/alpha/aria.toml","; crates/mu-cli/tests/world_config.rs:1147 — "for line in ["header = \\"\\" # default", "footer = \\"\\" # default"] {"; crates/mu-cli/tests/world_config.rs:1106 — ""escape = { \\"%\\" = \\"%%\\" } # games/alpha.toml"," |  | 3 |
| The quote values of the built-in types | MET | crates/mu-core/src/world/types/tinymux.toml:48 — "prefix = "@emit ""; crates/mu-core/src/world/layer.rs:476 — "struct QuirkQuote {"; crates/mu-core/tests/world_config.rs:536 — "let error = parse_quirks("tinymux", &text).unwrap_err().to_string();"; crates/mu-cli/tests/world_config.rs:1188 — "assert_eq!(escape.len(), 12, "{text}");" |  | 3 |
| The header and the footer of a quote | MET | crates/mu-core/src/world/check.rs:299 — "("quote.header", header, QUOTE_END_MAX),"; crates/mu-core/src/world/check.rs:300 — "("quote.footer", footer, QUOTE_END_MAX),"; crates/mu-config/src/quote_text.rs:26 — "if count > most {"; crates/mu-cli/tests/world_config.rs:1029 — "fails_naming(&config(text), &["games/alpha.toml", &path]);" |  | 3 |
| ListWorlds gives the quote values of each world | MET | crates/mu-server/src/convert.rs:110 — "header: quote.header().to_owned(),"; crates/mu-server/src/convert.rs:111 — "footer: quote.footer().to_owned(),"; crates/mu-server/src/service.rs:1112 — "&self.portal.quote(&id).unwrap_or_default(),"; crates/mu-core/src/world/resolve.rs:343 — "header: Some(String::new()),"; crates/mu-cli/tests/worlds.rs:570 — "assert_eq!(ends, ("replay starts".to_owned(), "replay ends".to_owned()));"; crates/mu-cli/tests/worlds.rs:577 — "assert_eq!(ends, (String::new(), String::new()));"; crates/mu-cli/tests/worlds.rs:545 — "(("@emit ".to_owned(), 12, 3000, 500), Some("\\\\%"))"; crates/mu-cli/tests/worlds.rs:559 — "assert_eq!(values, (String::new(), 0, 0, 1000));"; crates/mu-cli/tests/worlds.rs:585 — "assert_eq!(values, (String::new(), 0, 0, 0));"; crates/mu-cli/tests/world_reload.rs:281 — "("say ", "pose ")" |  | 3 |
| A reload applies the quote values of a changed world | MET | crates/mu-core/src/world/quote.rs:121 — "&& self.header == other.header"; crates/mu-core/src/world/quote.rs:122 — "&& self.footer == other.footer"; crates/mu-core/src/session.rs:838 — "let changed = *published != settings;"; crates/mu-core/src/session.rs:845 — "self.parts.router.changed();"; crates/mu-cli/tests/world_reload.rs:315 — "("replay starts", "scene starts")"; crates/mu-cli/tests/world_reload.rs:345 — "assert!(start < after, "{start} {after}");"; crates/mu-cli/tests/world_reload.rs:351 — "assert_eq!(game.connects(), 1);"; crates/mu-core/src/world/mod.rs:1006 — "assert!(changes.live, "{field}");"; crates/mu-cli/tests/search.rs:1010 — "assert_eq!((texts(&before), texts(&after)), (vec!["<OOC> hi"], vec![]));" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The plan of a quote | crates/mu-model/tests/quote.rs: the_plan_of_a_quote | covered | pass | 3 |
| An empty line inside a group counts | crates/mu-model/tests/quote.rs: an_empty_line_inside_a_group_counts | covered | pass | 3 |
| A world with no quote value | crates/mu-model/tests/quote.rs: a_world_with_no_quote_value | covered | pass | 3 |
| A world with the wait 0 | crates/mu-model/tests/quote.rs: a_world_with_the_wait_0 | covered | pass | 3 |
| The plan of a quote with a header and a footer | crates/mu-model/tests/quote.rs: the_plan_of_a_quote_with_a_header_and_a_footer | covered | pass | 3 |
| The plan without the header of the world | crates/mu-model/tests/quote.rs: the_plan_without_the_header_of_the_world | covered | pass | 3 |
| A header and a footer around two lines | crates/mu-model/tests/quote.rs: a_header_and_a_footer_around_two_lines | covered | pass | 3 |
| A header with groups | crates/mu-model/tests/quote.rs: a_header_with_groups | covered | pass | 3 |
| A header that is longer than the size limit | crates/mu-model/tests/quote.rs: a_header_that_is_longer_than_the_size_limit | covered | pass | 3 |
| A header with a key of the escape table | crates/mu-model/tests/quote.rs: a_header_with_a_key_of_the_escape_table | covered | pass | 3 |
| The header of the world and a quote with none | crates/mu-model/tests/quote.rs: the_header_of_the_world_and_a_quote_with_none | covered | pass | 3 |
| The edges of a header and a footer | crates/mu-model/tests/quote.rs: the_edges_of_a_header_and_a_footer | covered | pass | 3 |
| 1000 lines with a header and a footer | crates/mu-model/tests/quote.rs: a_thousand_lines_with_a_header_and_a_footer | covered | pass | 3 |
| Only empty lines between a header and a footer | crates/mu-model/tests/quote.rs: only_empty_lines_between_a_header_and_a_footer | covered | pass | 3 |
| A mark and its removal | crates/mu-tui/tests/search_view.rs: a_mark_and_its_removal | covered | pass | 3 |
| A mark on a sent line | crates/mu-tui/tests/search_view.rs: a_mark_on_a_sent_line | covered | pass | 3 |
| The marked lines in the order of the journal | crates/mu-tui/tests/search_view.rs: the_marked_lines_in_the_order_of_the_journal | covered | pass | 3 |
| A long line with a color | crates/mu-tui/tests/search_view.rs: a_long_line_with_a_color | covered | pass | 3 |
| No marked line | crates/mu-tui/tests/search_view.rs: no_marked_line | covered | pass | 3 |
| Two groups | crates/mu-tui/tests/search_view.rs: two_groups | covered | pass | 3 |
| One line | crates/mu-tui/tests/search_view.rs: one_line | covered | pass | 3 |
| The counts with a header and a footer | crates/mu-tui/tests/search_view.rs: a_header_and_a_footer | covered | pass | 3 |
| A quote of two lines | crates/mu-tui/tests/search_view.rs: a_quote_of_two_lines | covered | pass | 3 |
| A world with a running send | crates/mu-tui/tests/search_view.rs: a_world_with_a_running_send | covered | pass | 3 |
| The keys of the marks in the review step | crates/mu-tui/tests/search_view.rs: the_keys_of_the_marks_in_the_review_step | covered | pass | 3 |
| A quote with a header and a footer | crates/mu-tui/tests/search_view.rs: a_quote_with_a_header_and_a_footer | covered | pass | 3 |
| The configuration changes during the review step | crates/mu-tui/tests/search_view.rs: the_configuration_changes_during_the_review_step | covered | pass | 3 |
| Down and Up | crates/mu-tui/tests/search_view.rs: down_and_up | covered | pass | 3 |
| The first selection with a header | crates/mu-tui/tests/search_view.rs: a_header_and_a_footer | covered | pass | 3 |
| Esc drops an open range | crates/mu-tui/tests/search_view.rs: esc_drops_an_open_range | covered | pass | 3 |
| Esc in the review step | crates/mu-tui/tests/search_view.rs: esc_in_the_review_step | covered | pass | 3 |
| A line in the middle | crates/mu-tui/tests/search_view.rs: a_line_in_the_middle | covered | pass | 3 |
| The dropped line does not go | crates/mu-tui/tests/search_view.rs: the_dropped_line_does_not_go | covered | pass | 3 |
| A typed prefix stays | crates/mu-tui/tests/search_view.rs: a_typed_prefix_stays_after_a_drop | covered | pass | 3 |
| Another key for the drop | crates/mu-tui/tests/search_view.rs: another_key_for_the_drop | covered | pass | 3 |
| The next newer line | crates/mu-tui/tests/search_view.rs: a_line_in_the_middle | covered | pass | 3 |
| The newest line | crates/mu-tui/tests/search_view.rs: the_newest_line | covered | pass | 3 |
| The newest line with a footer | crates/mu-tui/tests/search_view.rs: the_newest_line_with_a_footer | covered | pass | 3 |
| A drop of the header and of the footer | crates/mu-tui/tests/search_view.rs: a_drop_of_the_header_and_of_the_footer | covered | pass | 3 |
| The last line | crates/mu-tui/tests/search_view.rs: the_last_line | covered | pass | 3 |
| Only an empty line is left | crates/mu-tui/tests/search_view.rs: only_an_empty_line_is_left | covered | pass | 3 |
| The last line with a header and a footer | crates/mu-tui/tests/search_view.rs: the_last_line_with_a_header_and_a_footer | covered | pass | 3 |
| A header and a footer | crates/mu-tui/tests/search_view.rs: a_header_and_a_footer | covered | pass | 3 |
| A long header | crates/mu-tui/tests/search_view.rs: a_long_header | covered | pass | 3 |
| Only a footer | crates/mu-tui/tests/search_view.rs: only_a_footer | covered | pass | 3 |
| A quote with no header | crates/mu-tui/tests/search_view.rs: a_quote_with_no_header | covered | pass | 3 |
| A dropped header comes back | crates/mu-tui/tests/search_view.rs: a_dropped_header_comes_back | covered | pass | 3 |
| A wrong names table | crates/mu-cli/tests/world_config.rs: a_wrong_names_table | covered | pass | 3 |
| The edges of the prefix | crates/mu-cli/tests/world_config.rs: the_edges_of_the_prefix | covered | pass | 3 |
| The edges of the numbers | crates/mu-cli/tests/world_config.rs: the_edges_of_the_numbers | covered | pass | 3 |
| A field that the table does not have | crates/mu-cli/tests/world_config.rs: a_field_that_the_table_does_not_have | covered | pass | 3 |
| A game with its own escape | crates/mu-cli/tests/world_config.rs: a_game_with_its_own_escape | covered | pass | 3 |
| A character turns the groups off | crates/mu-cli/tests/world_config.rs: a_character_turns_the_groups_off | covered | pass | 3 |
| The defaults of quote | crates/mu-cli/tests/world_config.rs: the_defaults_of_quote | covered | pass | 3 |
| A character turns the header of its game off | crates/mu-cli/tests/world_config.rs: a_character_turns_the_header_of_its_game_off | covered | pass | 3 |
| The default header and footer | crates/mu-cli/tests/world_config.rs: the_default_header_and_footer | covered | pass | 3 |
| The values of tinymux | crates/mu-cli/tests/world_config.rs: the_values_of_tinymux | covered | pass | 3 |
| The family of tinymux | crates/mu-cli/tests/world_config.rs: the_family_of_tinymux | covered | pass | 3 |
| A type with no quote value | crates/mu-cli/tests/world_config.rs: a_type_with_no_quote_value | covered | pass | 3 |
| A built-in type sets no wait and no exclude pattern | crates/mu-core/tests/world_config.rs: a_built_in_type_sets_no_wait_and_no_exclude_pattern | covered | pass | 3 |
| A built-in type sets no header and no footer | crates/mu-core/tests/world_config.rs: a_built_in_type_sets_no_header_and_no_footer | covered | pass | 3 |
| The edges of the header and the footer | crates/mu-cli/tests/world_config.rs: the_edges_of_the_header_and_the_footer | covered | pass | 3 |
| A world of the type tinymux | crates/mu-cli/tests/worlds.rs: a_world_of_the_type_tinymux | covered | pass | 3 |
| A world with no quote table | crates/mu-cli/tests/worlds.rs: a_world_with_no_quote_table | covered | pass | 3 |
| A wait of zero | crates/mu-cli/tests/worlds.rs: a_wait_of_zero | covered | pass | 3 |
| New values after a reload | crates/mu-cli/tests/world_reload.rs: new_values_after_a_reload | covered | pass | 3 |
| A world with a header and a footer | crates/mu-cli/tests/worlds.rs: a_world_with_a_header_and_a_footer | covered | pass | 3 |
| A client learns the new prefix | crates/mu-cli/tests/world_reload.rs: a_client_learns_the_new_prefix | covered | pass | 3 |
| A client learns the new header | crates/mu-cli/tests/world_reload.rs: a_client_learns_the_new_header | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-config -p mu-core -p mu-model -p mu-tui --locked` (round 3)
- exit 0: `cargo nextest run -p mu-core -p mu-cli --test world_config --lib --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --test world_reload --locked` (round 3)
- exit 0: `mise run docs:check` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked` (round 3)
- exit 0: `PR_TITLE="feat: drop a line and add a header and a footer to a quote" mise run lint:change-note` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked` (round 3)
- exit 0: `mise run check` (round 3)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_plan_of_a_quote)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=an_empty_line_inside_a_group_counts)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_world_with_no_quote_value)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_world_with_the_wait_0)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_plan_of_a_quote_with_a_header_and_a_footer)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_plan_without_the_header_of_the_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_header_and_a_footer_around_two_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_header_with_groups)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_header_that_is_longer_than_the_size_limit)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_header_with_a_key_of_the_escape_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_header_of_the_world_and_a_quote_with_none)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_edges_of_a_header_and_a_footer)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_thousand_lines_with_a_header_and_a_footer)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=only_empty_lines_between_a_header_and_a_footer)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_mark_and_its_removal)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_mark_on_a_sent_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_marked_lines_in_the_order_of_the_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_long_line_with_a_color)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_marked_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=two_groups)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=one_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_header_and_a_footer)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_quote_of_two_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_world_with_a_running_send)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_keys_of_the_marks_in_the_review_step)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_quote_with_a_header_and_a_footer)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_configuration_changes_during_the_review_step)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=down_and_up)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=esc_drops_an_open_range)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=esc_in_the_review_step)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_line_in_the_middle)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_dropped_line_does_not_go)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_typed_prefix_stays_after_a_drop)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=another_key_for_the_drop)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_newest_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_newest_line_with_a_footer)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_drop_of_the_header_and_of_the_footer)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_last_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=only_an_empty_line_is_left)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_last_line_with_a_header_and_a_footer)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_long_header)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=only_a_footer)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_quote_with_no_header)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_dropped_header_comes_back)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_wrong_names_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_prefix)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_numbers)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_field_that_the_table_does_not_have)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_game_with_its_own_escape)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_character_turns_the_groups_off)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_defaults_of_quote)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_character_turns_the_header_of_its_game_off)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_default_header_and_footer)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_values_of_tinymux)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_family_of_tinymux)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_type_with_no_quote_value)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=a_built_in_type_sets_no_wait_and_no_exclude_pattern)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=a_built_in_type_sets_no_header_and_no_footer)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_header_and_the_footer)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_world_of_the_type_tinymux)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_world_with_no_quote_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_wait_of_zero)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=new_values_after_a_reload)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_world_with_a_header_and_a_footer)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_client_learns_the_new_prefix)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_client_learns_the_new_header)'` (round 3)

## Dropped

None.

## Lens notes

- verify: Each read check of tasks 1.4 and 3.3 holds at head: configuration.md, server-and-clients.mdx, client.md, commands.md and glossary.md make their statements.
- verify: The test a_world_with_no_header_and_no_footer in crates/mu-cli/tests/worlds.rs also passes when quote_values leaves the two fields out, because the default of a proto text is empty. The test a_world_with_a_header_and_a_footer catches that omission.
- verify: The wait of a_client_learns_the_new_header holds: the session publishes its new values in Session::publish before it counts the change of the list, and ListWorlds reads those published values.
- verify: This batch compared D3 to D7 and the invariants I1 to I4 with the code. The requirements of the configuration, the server and the core, with D1, D2, D8 and D10 and the read checks, belong to batch 1.
- verify: unlisted-edge: a player who holds Ctrl+T past the last quoted line marks the selected line of the search view again, because the review step is closed by then. No requirement gives a wrong result on it.
- verify: Batch 3 read decisions D1 and D8 only. The read checks of tasks.md belong to batch 1, and the core, the wire and the review step belong to the other batches.
- verify: Task 1.3 puts the empty header and footer in the test of a world with no quote table. The branch tests them in a_world_with_no_header_and_no_footer, on a game of the type tinymux. The default comes from the same layer in both cases, so no behaviour is left untested.
- verify: The wait of a_client_learns_the_new_header holds: the session writes its published values before it counts the change of the list (crates/mu-core/src/session.rs, publish), and ListWorlds reads those values.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/search-view/spec.md","Scenario: The newest line with a footer"],"the review step shows the lines `one` and `two` with the row of `two` selected"] | resolved | resolved in round 3 from fixed 291c60eebcbd50a95f6942f53f649c3f20290d9f | 1 |  |  | No planned test drops the newest marked line when no footer shows, which is the last row of the list and the default configuration. A drop that keeps the index then selects a place past the end, and SearchView::fit indexes the lines with it and panics. With a footer the kept index lands on the footer row, so the planned tests do not reach this case. |
| R-2 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/search-view/spec.md","Requirement: The review step shows the header and the footer"],"each with its whole text, with its wrap and in the style of `modal-filter`"] | resolved | resolved in round 3 from fixed 291c60eebcbd50a95f6942f53f649c3f20290d9f | 1 |  |  | The spec guarantees that the review step shows a header and a footer whole and with their wrap, and a text can have 256 characters. Each planned scenario uses a text that fits in one row, so a cut text, or a second row without the style, passes every test. |
| R-3 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/line-quote/spec.md","Requirement: A header and a footer have limits"],"the core SHALL NOT take the quote, and it SHALL give a warning that names the reason"] | resolved | resolved in round 3 from fixed 291c60eebcbd50a95f6942f53f649c3f20290d9f | 1 |  |  | The limits of the core apply to each of the two texts and ask for a warning that names the reason. The planned scenario tests the length only on the header and the control character only on the footer, and it asserts no warning. A core that takes a footer of 257 characters or a header with a tab, or that names the wrong text, passes. |
| R-4 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D1: Two fields of the table `quote`"],"`check_quote_prefix` becomes `check_quote_text`, which takes the name of the field and the most characters."] | resolved | resolved in round 3 from fixed 291c60eebcbd50a95f6942f53f649c3f20290d9f | 1 |  |  | D1 and D4 write the header and footer rule (256 characters, no control character) in mu-core and again in mu-model, and not once in mu-config, which both use. In mu-model, D4 also names no shared check with the prefix. |
| R-5 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-model/src/quote.rs",180] | resolved | resolved in round 3 from fixed 7fae2e1b83045b76908def6757c37c8640ce95fb | 1 |  | severity? should-fix 0.66 | A drop can leave only marked lines that hold white space. The core then refuses the quote, so the plan has 0 lines and 0 sends while the review step still shows the header, the empty line and the footer. No scenario and no item of Not covered names this input. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261222-205232.099.yaml | 3541b4b38745cfebd49640fa1391f13de3a962a4 | sha256:a4573d42e3c4aec38c6dc5efcfc3a55a08c18c22145205dd5323701e63c776e7 |
| .changes/unreleased/Changed-20261222-205232.125.yaml | 80fe3f8340c829f4efd4d455b043f5a9a6505610 | sha256:3a080d819769b73ed423d8b55d8a3955c38486ed7445eb467434656383ab14b2 |
| crates/mu-cli/src/world.rs | 14c04f931eff2f2066dde3dcc501104cb8a2a6bd | sha256:0c355aae77ff4da8dcde8a6e2ae824c728c16b58d3a8e2c55a210876a51d3a63 |
| crates/mu-cli/tests/world_config.rs | 0f0fa7ad260f466c291060ad0f33cd8fb275535d | sha256:2154fe8c371e1f7c0828be1722f853103582d916d45a0b1024e0e0d6cb7c3658 |
| crates/mu-cli/tests/world_reload.rs | 8100c63663ced44f19ca071021902ab5b741ebe8 | sha256:4fd3aefc67882865bc6794cca63939cdb8f749bbc783eb6668aa14c1cdb4dbee |
| crates/mu-cli/tests/worlds.rs | 59a308af7942422ac401b6e181be4b49e59acc88 | sha256:1d7311c4065f74d97eae550d49dfc0b33cd6e872fa46fad696e497468aa1da6a |
| crates/mu-config/src/lib.rs | cafbcb042c8a8c426053605a70fd2009a985eff8 | sha256:a6a3a52a6d8126eb564468d0ca2d9950617ab8f46184a193415a3752dd29690b |
| crates/mu-config/src/quote_text.rs | cbf97190a952f4bd160e088e8e92c11818633e8d | sha256:3994acd92f4bb483b142dfce105777e84e00944229b87e17c7bd26a458cf5b51 |
| crates/mu-core/src/world/check.rs | dcae19ab97b5287150f3b56be0568329b9b457fc | sha256:1f8940b4bc6dc92bd388676598a70cf599ab2e830373e79d6007f7f2a8d4bf28 |
| crates/mu-core/src/world/layer.rs | 54738b64c66441bf129f0ccaec8fc2ab17920375 | sha256:3d1170b5b022d69b7664c329eb8b58668ff592dbd741edd3290581b4d9c02ec6 |
| crates/mu-core/src/world/mod.rs | e89de8c5a5c05f19a5ab08a9f96f5689b95d3b06 | sha256:11f355ce1a5e977c8162e9ce328c928b970451e75d774075727f71deaac9a521 |
| crates/mu-core/src/world/quote.rs | dfa2d6f3e6ab12ec41d141ad5485ba678b2a6efd | sha256:ffc102644eae13a5fccd7e60b5a18331aca2132322c64be8ead1e0811e83b561 |
| crates/mu-core/src/world/resolve.rs | 23c6743a1a00fc8f4a1dfdc6e6d0e209615e2c1c | sha256:b5e1aa7ecdfbb67773f252b9c51e60330cc4d27092a236d576d8e8cb85207418 |
| crates/mu-core/tests/world_config.rs | 099df2192831e1581db63bea20a3491baf9ab3dc | sha256:5971b2965033c63a46928bed1b1b41ebaabf1a7903b5cd203f75e7170e96b618 |
| crates/mu-model/src/core.rs | 18d72fef873b8b01d0f18803f7f6b1684ab5b608 | sha256:2b0f0d5722be60e9bc17981bd90895437513e4ca34f66e24591aa57a7fcfad3a |
| crates/mu-model/src/edge.rs | f62488ad4d0ec9dee5866bec209736c65a4e36dc | sha256:78a0d3b9a13fedc9dd3233e5489a42774fd1ac4b35c407e9611e28117e0dbc88 |
| crates/mu-model/src/lib.rs | 563a75a94b6b7492928ed04210e3f9468dfa778b | sha256:72376833e4c0945de855b85e33e0c46c180139aee7c5374c1f5937e50135be0d |
| crates/mu-model/src/quote.rs | 707fa04bffc063832d644d38b4d3aa795947173f | sha256:ab72ecb42610863e2345660838515cc05bad696f9257e5514bf20d3083409f52 |
| crates/mu-model/src/texts.rs | 2757396f0907c21a4837e03022cac1f04433c40a | sha256:3254802feb7def03021668b5f7b508e1e40ba1d32fe07bb2a579bb3cc0562712 |
| crates/mu-model/tests/quote.rs | 2d477bdedcb2380bceb42192be731461395eba31 | sha256:c62462e5fe43cd603cfc37d9be422dee50f86487c9ec0c6b5f9f61379f2a89f0 |
| crates/mu-proto/proto/mu/v1/portal.proto | 4a35009ab033a78e7077a0d76b626109657e46c3 | sha256:e4659f024ca23a11f83310a0f0021104f8de377177b38a0d73bbd4de05759d67 |
| crates/mu-server/src/convert.rs | 371c29d87c0f6da0d8feb6014c1450c460ad5eb9 | sha256:63ef99eca25383de44abeabf127b2a3a0045ec3f9dda541faacdb8b31f0b1591 |
| crates/mu-tui/src/modal.rs | e01e3a6f70cd688257e61ea1974a8d7281c4b24c | sha256:371001d791e01744549982ee345f24107f257e28dfcfcaa526138707c3da2322 |
| crates/mu-tui/src/registry.rs | 9398d5f81580bec653f6fa1a7e4e44e5927cd8bd | sha256:5f6c0e562f07fb56096ed804804a5fb331166c0b09ab29f6798513a5052650a4 |
| crates/mu-tui/src/search_view.rs | 9372786c2dc08eb81c7203b28ac7341d1c1df401 | sha256:1e57cf60ae6b441e7b6f90234487f5522fab457683ec2398da65ed653c2d18c1 |
| crates/mu-tui/src/update.rs | 70fa9fe3776d8dbe68cea60e495b97b08d1def66 | sha256:74bd6660685c20681b05893bfa60db43eaaf4d41ba857ea76971068b12675336 |
| crates/mu-tui/src/view.rs | da0d9106f52b56292c14b41945498218f610a6c5 | sha256:d7e648e6c8233dc5db52bba1be915fed07facbb81767af7a6338de46a4096683 |
| crates/mu-tui/tests/search_view.rs | 86492d634ddcd2d51c501faee03d430fec0f1c58 | sha256:1ef5509fbb56e34be1e53237ec754b9c15dbb5c474e2f753f592de292a3888cb |
| docs/src/content/docs/architecture/server-and-clients.mdx | 88a6f6d0d2b0c3a428bbec58bd3ae03d913fc883 | sha256:1459aac6019f2afc1473706d2e1c04c5be2593673716b37c14bcf853f5150d1f |
| docs/src/content/docs/glossary.md | 2934e21f26dbfe2e638a80c66b05f4135d2068c2 | sha256:f80effeeffea0990eb868c25b7c85dec54942c4489fee2947690a98cca0e4972 |
| docs/src/content/docs/guides/client.md | 5f6e1cd07b9161d770cfef01f1d494bc5395879f | sha256:c155ee8d06cc1522469807fdb295f0ae08c9bd4581a645e872e815e058107f80 |
| docs/src/content/docs/guides/commands.md | 3644108225e22a33fbe03a33fefcda58a06becc4 | sha256:14b9bf9bd172f6766613f075ded4f88b30dc84905abb8ec7d1625ea77996ac19 |
| docs/src/content/docs/guides/configuration.md | 7d5fed461bd64839730dbd2befd6805f314e7676 | sha256:cec75f4d7df39e6c674d1f0556e6f4ddfbfc35fe6395c67fcb3c2bbdd2061648 |
| openspec/changes/quote-review/.openspec.yaml | edd8fd4d29a463fbc23a7b606ba089c22aac91cb |  |
| openspec/changes/quote-review/clarify.md | c48fcedeeee9c091907f1e7f32a5b6086d836a25 |  |
| openspec/changes/quote-review/design.md | 0111b20af64956cf9579914cd42f8d4420417e6f |  |
| openspec/changes/quote-review/explore.md | d917743f667e040d377fbfb2826940d3a5974218 |  |
| openspec/changes/quote-review/proposal.md | a2e5824485b294e6e10c33dd40c56c4682538f57 |  |
| openspec/changes/quote-review/specs/line-quote/spec.md | b21662605de429332f76fedfccaf62210d9c7110 |  |
| openspec/changes/quote-review/specs/search-view/spec.md | ff5a948cf465d80f24519e8c16f13cc09d09d418 |  |
| openspec/changes/quote-review/specs/world-config/spec.md | 1e8ec4c6681a3ce9ff111ecf5350abd5499a4596 |  |
| openspec/changes/quote-review/specs/world-sessions/spec.md | e2e5c9e26aa02451f6477dfa6473bce694c75c3b |  |
| openspec/changes/quote-review/tasks.md | sha256:434630d9b962e5e39a708db9504dfea57d57907700937b3c5e4895705e9ef853 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-23)

Verdict approve at head 291c60eebcbd50a95f6942f53f649c3f20290d9f.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
