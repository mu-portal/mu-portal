---
verdict: approve
phase: implementation
reviewed_at: 2026-12-23T02:19:04+00:00
head: 46c2326794e78d5d6310843e3491d62607407f76
round: 4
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
| 4 | implementation | pass | 46c2326794e78d5d6310843e3491d62607407f76 | 4cf29ac2e14c1eb0a3f880e1906d563239ffff45f0206a97b4f4842035430aad | b1b32c85a7a5 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A quote says its counts before it goes | MET | crates/mu-model/src/texts.rs:179 — "let (lines, texts) = quote(world, lines, values, line_break, prefix, ends)"; crates/mu-model/src/texts.rs:187 — "ends: values.ends().clone(),"; crates/mu-model/tests/quote.rs:467 — "assert_eq!((plan, rig.take().0), (plan_of(3, 2, 500, "@emit "), vec![]));"; crates/mu-model/tests/quote.rs:479 — "assert_eq!((plan.lines, plan.texts, plan.ends), (5, 4, ends));"; crates/mu-model/tests/quote.rs:487 — "assert_eq!((plan.lines, plan.texts, plan.ends), (1, 1, ends));"; crates/mu-model/tests/quote.rs:493 — "plan_of(3, 1, 0, "")"; crates/mu-model/tests/quote.rs:499 — "assert_eq!(plan(&rig, &["one"], ""), plan_of(1, 1, 1000, ""));"; crates/mu-model/tests/quote.rs:505 — "assert_eq!(plan(&rig, &["one"], "").wait_ms, 0);" |  | 4 |
| A quote can have a header and a footer | MET | crates/mu-model/src/quote.rs:216 — "groups.insert(0, vec![header]);"; crates/mu-model/src/quote.rs:219 — "groups.push(vec![footer]);"; crates/mu-tui/src/update.rs:800 — "let took = model.core().quote(world, lines, prefix, ends);"; crates/mu-model/tests/quote.rs:354 — "quoted_with(&rig, ARIA, lines(&["one", "two"]), "@emit ", &ends),"; crates/mu-model/tests/quote.rs:370 — "Some(owned(&["replay starts", "one\\ntwo"]))"; crates/mu-model/tests/quote.rs:380 — "Some(owned(&[&header, "one"]))"; crates/mu-model/tests/quote.rs:389 — "Some(owned(&["%chreplay", "5\\\\%"]))"; crates/mu-model/tests/quote.rs:397 — "assert_eq!(quote(&rig, &["one"], ""), Some(owned(&["one"])));"; crates/mu-model/tests/quote.rs:753 — "prop_assert_eq!(texts, expected);" |  | 4 |
| A header and a footer have limits | MET | crates/mu-model/src/quote.rs:185 — "check_quote_text(text, most).map_err(\|error\| Refusal::Text { name, most, error })?;"; crates/mu-model/src/quote.rs:202 — "return Err(Refusal::NoLine);"; crates/mu-config/src/quote_text.rs:8 — "pub const QUOTE_END_MAX: usize = 256;"; crates/mu-model/tests/quote.rs:417 — "assert_eq!(took.is_some(), good, "{name} {text:?}");"; crates/mu-model/tests/quote.rs:421 — "assert!(warning.contains(&named), "{text:?}: {warning}");"; crates/mu-model/tests/quote.rs:432 — "assert!(rig.core.quote(ARIA.to_owned(), lines, String::new(), ends));"; crates/mu-model/tests/quote.rs:441 — "assert!(warning.contains("no line to send"), "{warning}");" |  | 4 |
| A key marks a line of the game | MET | crates/mu-tui/src/search_view.rs:624 — "if self.marks.remove(&line.seq).is_some() {"; crates/mu-tui/src/search_view.rs:628 — "self.warning = Some(ONLY_GAME);"; crates/mu-tui/tests/search_view.rs:1476 — "assert_eq!((second, marked(&mut app)), (Some(2), Some(1)));"; crates/mu-tui/tests/search_view.rs:1488 — "assert!(warned_after_close(&mut app, &journal, text));" |  | 4 |
| A key opens the review step | MET | crates/mu-tui/src/search_view.rs:449 — "let lines = self.marks.values().map(plain).collect();"; crates/mu-tui/src/search_view.rs:445 — "self.warning = Some(NO_MARK);"; crates/mu-tui/tests/search_view.rs:1984 — "assert_eq!(list_rows(&mut app), ["one", "three"]);"; crates/mu-tui/tests/search_view.rs:2010 — "assert!(plain.iter().zip(&red).all(\|(now, then)\| now != then));"; crates/mu-tui/tests/search_view.rs:2021 — "assert!(warned_after_close(&mut app, &journal, "no line is marked"));" |  | 4 |
| The review step names what goes to the game | MET | crates/mu-tui/src/search_view.rs:941 — "": {}, {}, {}, wait {wait_ms} ms","; crates/mu-tui/src/update.rs:766 — "let plan = plan_of(prefix, ends);"; crates/mu-tui/tests/search_view.rs:2028 — "for part in ["Quote", "alpha/aria", "3 lines", "2 sends", "wait 500 ms"] {"; crates/mu-tui/tests/search_view.rs:2040 — "for part in ["1 line,", "1 send,", "wait 1000 ms"] {"; crates/mu-tui/tests/search_view.rs:2350 — "assert_top(&mut app, &["4 lines", "4 sends"]);" |  | 4 |
| Enter in the review step sends the quote | MET | crates/mu-tui/src/update.rs:800 — "let took = model.core().quote(world, lines, prefix, ends);"; crates/mu-tui/src/search_view.rs:486 — "self.ends.clone().unwrap_or_default(),"; crates/mu-tui/tests/search_view.rs:2112 — "assert_eq!(sends_of(&update(&mut app, waited)), [(ARIA, "@emit two")]);"; crates/mu-tui/tests/search_view.rs:2126 — "assert_eq!(list_rows(&mut app), ["two"]);"; crates/mu-tui/tests/search_view.rs:2157 — "assert_eq!(draw(&mut app), review);"; crates/mu-tui/tests/search_view.rs:2411 — "["@emit replay starts", "@emit one", "@emit replay ends"]"; crates/mu-tui/tests/search_view.rs:2438 — "assert_eq!(sent_texts(&mut app), ["replay starts", "one"]);" |  | 4 |
| The review step moves with the selection | MET | crates/mu-tui/src/search_view.rs:515 — "self.selected = self.selected.map(\|at\| at + 1);"; crates/mu-tui/src/search_view.rs:902 — "// The review step reads no line from the journal."; crates/mu-tui/tests/search_view.rs:2175 — "assert_eq!(selected(&app), Some("two"));"; crates/mu-tui/tests/search_view.rs:2355 — "assert_eq!(selected_rows(&mut app), ["replay starts"]);" |  | 4 |
| Esc drops an open range and leaves the review step | MET | crates/mu-tui/src/search_view.rs:697 — "self.end_review() \|\| self.range.take().is_some()"; crates/mu-tui/tests/search_view.rs:2192 — "(Some("Search"), Some("t7"), Some(1))"; crates/mu-tui/tests/search_view.rs:2206 — "assert_eq!(list_rows(&mut app), ["one", "a dragon"]);"; crates/mu-tui/tests/search_view.rs:2225 — "assert_eq!(marked(&mut app), Some(2));" |  | 4 |
| A key drops a row in the review step | MET | crates/mu-tui/src/search_view.rs:643 — "let dropped = self.lines.remove(at);"; crates/mu-tui/src/search_view.rs:646 — "self.marks.remove(&line.seq);"; crates/mu-tui/tests/search_view.rs:2220 — "assert_top(&mut app, &["2 lines"]);"; crates/mu-tui/tests/search_view.rs:2227 — "assert_eq!(marked_rows(&mut app), ["one", "three"]);"; crates/mu-tui/tests/search_view.rs:2234 — "assert_eq!(sent_texts(&mut app), ["two"]);"; crates/mu-tui/tests/search_view.rs:2242 — "assert_eq!(search_row(&mut app), "> say");"; crates/mu-tui/tests/search_view.rs:2250 — "assert_eq!(list_rows(&mut app), ["two"]);" |  | 4 |
| A drop selects a marked line | MET | crates/mu-tui/src/search_view.rs:658 — "self.selected = next.or_else(\|\| older.iter().rposition(is_line));"; crates/mu-tui/tests/search_view.rs:2222 — "assert_eq!(selected(&app), Some("three"));"; crates/mu-tui/tests/search_view.rs:2259 — "assert_eq!(selected_rows(&mut app), ["one"]);"; crates/mu-tui/tests/search_view.rs:2267 — "assert_eq!(list_rows(&mut app), ["one", "replay ends"]);"; crates/mu-tui/tests/search_view.rs:2280 — "assert_eq!(selected_rows(&mut app), ["two"]);" |  | 4 |
| The review step closes with its last marked line | MET | crates/mu-tui/src/search_view.rs:651 — "if self.marks.is_empty() {"; crates/mu-tui/tests/search_view.rs:2314 — "assert_eq!((title(&app), selected(&app)), (Some("Search"), Some("two")));"; crates/mu-tui/tests/search_view.rs:2323 — "assert_top(&mut app, &["Quote", "0 lines", "0 sends"]);"; crates/mu-tui/tests/search_view.rs:2333 — "assert_eq!(title(&app), Some("Search"));" |  | 4 |
| The review step shows the header and the footer | MET | crates/mu-tui/src/search_view.rs:514 — "self.lines.insert(0, Shown::plain(Source::Header, header));"; crates/mu-tui/src/search_view.rs:458 — "self.ends = None;"; crates/mu-tui/src/view.rs:598 — "if row.end {"; crates/mu-tui/tests/search_view.rs:2345 — "["replay starts", "one", "two", "replay ends"]"; crates/mu-tui/tests/search_view.rs:2386 — "assert_eq!((line.as_str(), above.concat()), ("one", header));"; crates/mu-tui/tests/search_view.rs:2399 — "assert_eq!(list_rows(&mut app), ["one", "replay ends"]);"; crates/mu-tui/tests/search_view.rs:2420 — "assert_eq!(sent_texts(&mut app), ["one"]);"; crates/mu-tui/tests/search_view.rs:2431 — "assert_eq!(list_rows(&mut app), ["replay starts", "one"]);" |  | 4 |
| The fields of the tables names and quote | MET | crates/mu-core/src/world/layer.rs:347 — "header: Option<String>,"; crates/mu-core/src/world/layer.rs:264 — "pub struct NamesFields {"; crates/mu-cli/tests/world_config.rs:898 — "fails_naming(&with_names(line).list(), &["games/alpha.toml", field]);" |  | 4 |
| The table quote sets how a world takes a quote | MET | crates/mu-core/src/world/check.rs:298 — "("quote.prefix", prefix, QUOTE_PREFIX_MAX),"; crates/mu-core/src/world/check.rs:322 — "if value.is_some_and(\|value\| value > max) {"; crates/mu-core/src/world/layer.rs:340 — "#[serde(deny_unknown_fields)]"; crates/mu-cli/tests/world_config.rs:999 — "fails_naming(&prefix(text), &["games/alpha.toml", "quote.prefix"]);"; crates/mu-cli/tests/world_config.rs:1015 — "fails_naming(&number(value), &["games/alpha.toml", &path]);"; crates/mu-cli/tests/world_config.rs:1038 — "&["games/alpha.toml", "quote.delay"]," |  | 4 |
| A later layer replaces a field of quote | MET | crates/mu-core/src/world/resolve.rs:343 — "header: Some(String::new()),"; crates/mu-core/src/world/merge.rs:25 — "figment = figment.merge(Named::new(place.to_string(), Serialized::defaults(layer)));"; crates/mu-cli/src/world.rs:662 — ""quote.header" => world.quote.header().into(),"; crates/mu-cli/tests/world_config.rs:1106 — ""escape = { \\"%\\" = \\"%%\\" } # games/alpha.toml","; crates/mu-cli/tests/world_config.rs:1136 — ""header = \\"\\" # characters/alpha/aria.toml","; crates/mu-cli/tests/world_config.rs:1147 — "for line in ["header = \\"\\" # default", "footer = \\"\\" # default"] {" |  | 4 |
| The quote values of the built-in types | MET | crates/mu-core/src/world/types/tinymux.toml:48 — "prefix = "@emit ""; crates/mu-core/src/world/layer.rs:476 — "struct QuirkQuote {"; crates/mu-cli/tests/world_config.rs:1188 — "assert_eq!(escape.len(), 12, "{text}");"; crates/mu-core/tests/world_config.rs:536 — "let error = parse_quirks("tinymux", &text).unwrap_err().to_string();" |  | 4 |
| The header and the footer of a quote | MET | crates/mu-core/src/world/check.rs:299 — "("quote.header", header, QUOTE_END_MAX),"; crates/mu-config/src/quote_text.rs:26 — "if count > most {"; crates/mu-cli/tests/world_config.rs:1025 — "assert_eq!(config(text).status.code(), Some(0), "{field} {text}");"; crates/mu-cli/tests/world_config.rs:1029 — "fails_naming(&config(text), &["games/alpha.toml", &path]);" |  | 4 |
| ListWorlds gives the quote values of each world | MET | crates/mu-server/src/convert.rs:110 — "header: quote.header().to_owned(),"; crates/mu-server/src/convert.rs:111 — "footer: quote.footer().to_owned(),"; crates/mu-server/src/service.rs:1112 — "&self.portal.quote(&id).unwrap_or_default(),"; crates/mu-proto/proto/mu/v1/portal.proto:268 — "string header = 5;"; crates/mu-cli/tests/worlds.rs:572 — "assert_eq!(ends, ("replay starts".to_owned(), "replay ends".to_owned()));"; crates/mu-cli/tests/worlds.rs:545 — "(("@emit ".to_owned(), 12, 3000, 500), Some("\\\\%"))"; crates/mu-cli/tests/worlds.rs:559 — "assert_eq!(values, (String::new(), 0, 0, 1000));"; crates/mu-cli/tests/worlds.rs:561 — "assert_eq!(ends, (String::new(), String::new()));"; crates/mu-cli/tests/worlds.rs:587 — "assert_eq!(values, (String::new(), 0, 0, 0));"; crates/mu-cli/tests/world_reload.rs:281 — "("say ", "pose ")" |  | 4 |
| A reload applies the quote values of a changed world | MET | crates/mu-core/src/world/quote.rs:121 — "&& self.header == other.header"; crates/mu-core/src/world/quote.rs:122 — "&& self.footer == other.footer"; crates/mu-core/src/world/mod.rs:834 — "\|\| *quote != old.quote"; crates/mu-core/src/session.rs:845 — "self.parts.router.changed();"; crates/mu-cli/tests/world_reload.rs:315 — "("replay starts", "scene starts")"; crates/mu-cli/tests/world_reload.rs:345 — "assert!(start < after, "{start} {after}");"; crates/mu-cli/tests/world_reload.rs:349 — "[("alpha/aria".to_owned(), CONNECTED)]"; crates/mu-core/src/world/mod.rs:1006 — "assert!(changes.live, "{field}");"; crates/mu-cli/tests/search.rs:1010 — "assert_eq!((texts(&before), texts(&after)), (vec!["<OOC> hi"], vec![]));" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The plan of a quote | crates/mu-model/tests/quote.rs: the_plan_of_a_quote | covered | pass | 4 |
| An empty line inside a group counts | crates/mu-model/tests/quote.rs: an_empty_line_inside_a_group_counts | covered | pass | 4 |
| A world with no quote value | crates/mu-model/tests/quote.rs: a_world_with_no_quote_value | covered | pass | 4 |
| A world with the wait 0 | crates/mu-model/tests/quote.rs: a_world_with_the_wait_0 | covered | pass | 4 |
| The plan of a quote with a header and a footer | crates/mu-model/tests/quote.rs: the_plan_of_a_quote_with_a_header_and_a_footer | covered | pass | 4 |
| The plan without the header of the world | crates/mu-model/tests/quote.rs: the_plan_without_the_header_of_the_world | covered | pass | 4 |
| A header and a footer around two lines | crates/mu-model/tests/quote.rs: a_header_and_a_footer_around_two_lines | covered | pass | 4 |
| A header with groups | crates/mu-model/tests/quote.rs: a_header_with_groups | covered | pass | 4 |
| A header that is longer than the size limit | crates/mu-model/tests/quote.rs: a_header_that_is_longer_than_the_size_limit | covered | pass | 4 |
| A header with a key of the escape table | crates/mu-model/tests/quote.rs: a_header_with_a_key_of_the_escape_table | covered | pass | 4 |
| The header of the world and a quote with none | crates/mu-model/tests/quote.rs: the_header_of_the_world_and_a_quote_with_none | covered | pass | 4 |
| The edges of a header and a footer | crates/mu-model/tests/quote.rs: the_edges_of_a_header_and_a_footer | covered | pass | 4 |
| 1000 lines with a header and a footer | crates/mu-model/tests/quote.rs: a_thousand_lines_with_a_header_and_a_footer | covered | pass | 4 |
| Only empty lines between a header and a footer | crates/mu-model/tests/quote.rs: only_empty_lines_between_a_header_and_a_footer | covered | pass | 4 |
| A mark and its removal | crates/mu-tui/tests/search_view.rs: a_mark_and_its_removal | covered | pass | 4 |
| A mark on a sent line | crates/mu-tui/tests/search_view.rs: a_mark_on_a_sent_line | covered | pass | 4 |
| The marked lines in the order of the journal | crates/mu-tui/tests/search_view.rs: the_marked_lines_in_the_order_of_the_journal | covered | pass | 4 |
| A long line with a color | crates/mu-tui/tests/search_view.rs: a_long_line_with_a_color | covered | pass | 4 |
| No marked line | crates/mu-tui/tests/search_view.rs: no_marked_line | covered | pass | 4 |
| Two groups | crates/mu-tui/tests/search_view.rs: two_groups | covered | pass | 4 |
| One line | crates/mu-tui/tests/search_view.rs: one_line | covered | pass | 4 |
| The counts with a header and a footer | crates/mu-tui/tests/search_view.rs: a_header_and_a_footer | covered | pass | 4 |
| A quote of two lines | crates/mu-tui/tests/search_view.rs: a_quote_of_two_lines | covered | pass | 4 |
| A world with a running send | crates/mu-tui/tests/search_view.rs: a_world_with_a_running_send | covered | pass | 4 |
| The keys of the marks in the review step | crates/mu-tui/tests/search_view.rs: the_keys_of_the_marks_in_the_review_step | covered | pass | 4 |
| A quote with a header and a footer | crates/mu-tui/tests/search_view.rs: a_quote_with_a_header_and_a_footer | covered | pass | 4 |
| The configuration changes during the review step | crates/mu-tui/tests/search_view.rs: the_configuration_changes_during_the_review_step | covered | pass | 4 |
| Down and Up | crates/mu-tui/tests/search_view.rs: down_and_up | covered | pass | 4 |
| The first selection with a header | crates/mu-tui/tests/search_view.rs: a_header_and_a_footer | covered | pass | 4 |
| Esc drops an open range | crates/mu-tui/tests/search_view.rs: esc_drops_an_open_range | covered | pass | 4 |
| Esc in the review step | crates/mu-tui/tests/search_view.rs: esc_in_the_review_step | covered | pass | 4 |
| A line in the middle | crates/mu-tui/tests/search_view.rs: a_line_in_the_middle | covered | pass | 4 |
| The dropped line does not go | crates/mu-tui/tests/search_view.rs: the_dropped_line_does_not_go | covered | pass | 4 |
| A typed prefix stays | crates/mu-tui/tests/search_view.rs: a_typed_prefix_stays_after_a_drop | covered | pass | 4 |
| Another key for the drop | crates/mu-tui/tests/search_view.rs: another_key_for_the_drop | covered | pass | 4 |
| The next newer line | crates/mu-tui/tests/search_view.rs: a_line_in_the_middle | covered | pass | 4 |
| The newest line | crates/mu-tui/tests/search_view.rs: the_newest_line | covered | pass | 4 |
| The newest line with a footer | crates/mu-tui/tests/search_view.rs: the_newest_line_with_a_footer | covered | pass | 4 |
| A drop of the header and of the footer | crates/mu-tui/tests/search_view.rs: a_drop_of_the_header_and_of_the_footer | covered | pass | 4 |
| The last line | crates/mu-tui/tests/search_view.rs: the_last_line | covered | pass | 4 |
| Only an empty line is left | crates/mu-tui/tests/search_view.rs: only_an_empty_line_is_left | covered | pass | 4 |
| The last line with a header and a footer | crates/mu-tui/tests/search_view.rs: the_last_line_with_a_header_and_a_footer | covered | pass | 4 |
| A header and a footer | crates/mu-tui/tests/search_view.rs: a_header_and_a_footer | covered | pass | 4 |
| A long header | crates/mu-tui/tests/search_view.rs: a_long_header | covered | pass | 4 |
| Only a footer | crates/mu-tui/tests/search_view.rs: only_a_footer | covered | pass | 4 |
| A quote with no header | crates/mu-tui/tests/search_view.rs: a_quote_with_no_header | covered | pass | 4 |
| A dropped header comes back | crates/mu-tui/tests/search_view.rs: a_dropped_header_comes_back | covered | pass | 4 |
| A wrong names table | crates/mu-cli/tests/world_config.rs: a_wrong_names_table | covered | pass | 4 |
| The edges of the prefix | crates/mu-cli/tests/world_config.rs: the_edges_of_the_prefix | covered | pass | 4 |
| The edges of the numbers | crates/mu-cli/tests/world_config.rs: the_edges_of_the_numbers | covered | pass | 4 |
| A field that the table does not have | crates/mu-cli/tests/world_config.rs: a_field_that_the_table_does_not_have | covered | pass | 4 |
| A game with its own escape | crates/mu-cli/tests/world_config.rs: a_game_with_its_own_escape | covered | pass | 4 |
| A character turns the groups off | crates/mu-cli/tests/world_config.rs: a_character_turns_the_groups_off | covered | pass | 4 |
| The defaults of quote | crates/mu-cli/tests/world_config.rs: the_defaults_of_quote | covered | pass | 4 |
| A character turns the header of its game off | crates/mu-cli/tests/world_config.rs: a_character_turns_the_header_of_its_game_off | covered | pass | 4 |
| The default header and footer | crates/mu-cli/tests/world_config.rs: the_default_header_and_footer | covered | pass | 4 |
| The values of tinymux | crates/mu-cli/tests/world_config.rs: the_values_of_tinymux | covered | pass | 4 |
| The family of tinymux | crates/mu-cli/tests/world_config.rs: the_family_of_tinymux | covered | pass | 4 |
| A type with no quote value | crates/mu-cli/tests/world_config.rs: a_type_with_no_quote_value | covered | pass | 4 |
| A built-in type sets no wait and no exclude pattern | crates/mu-core/tests/world_config.rs: a_built_in_type_sets_no_wait_and_no_exclude_pattern | covered | pass | 4 |
| A built-in type sets no header and no footer | crates/mu-core/tests/world_config.rs: a_built_in_type_sets_no_header_and_no_footer | covered | pass | 4 |
| The edges of the header and the footer | crates/mu-cli/tests/world_config.rs: the_edges_of_the_header_and_the_footer | covered | pass | 4 |
| A world of the type tinymux | crates/mu-cli/tests/worlds.rs: a_world_of_the_type_tinymux | covered | pass | 4 |
| A world with no quote table | crates/mu-cli/tests/worlds.rs: a_world_with_no_quote_table | covered | pass | 4 |
| A wait of zero | crates/mu-cli/tests/worlds.rs: a_wait_of_zero | covered | pass | 4 |
| New values after a reload | crates/mu-cli/tests/world_reload.rs: new_values_after_a_reload | covered | pass | 4 |
| A world with a header and a footer | crates/mu-cli/tests/worlds.rs: a_world_with_a_header_and_a_footer | covered | pass | 4 |
| A client learns the new prefix | crates/mu-cli/tests/world_reload.rs: a_client_learns_the_new_prefix | covered | pass | 4 |
| A client learns the new header | crates/mu-cli/tests/world_reload.rs: a_client_learns_the_new_header | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-config -p mu-core -p mu-model -p mu-tui --locked` (round 4)
- exit 0: `cargo nextest run -p mu-core -p mu-cli --test world_config --lib --locked` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --test world_reload --locked` (round 4)
- exit 0: `mise run docs:check` (round 4)
- exit 0: `cargo nextest run -p mu-model --locked` (round 4)
- exit 0: `cargo nextest run -p mu-tui --locked` (round 4)
- exit 0: `PR_TITLE="feat: drop a line and add a header and a footer to a quote" mise run lint:change-note` (round 4)
- exit 0: `cargo nextest run -p mu-cli --locked` (round 4)
- exit 0: `mise run check` (round 4)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_plan_of_a_quote)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=an_empty_line_inside_a_group_counts)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_world_with_no_quote_value)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_world_with_the_wait_0)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_plan_of_a_quote_with_a_header_and_a_footer)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_plan_without_the_header_of_the_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_header_and_a_footer_around_two_lines)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_header_with_groups)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_header_that_is_longer_than_the_size_limit)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_header_with_a_key_of_the_escape_table)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_header_of_the_world_and_a_quote_with_none)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_edges_of_a_header_and_a_footer)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_thousand_lines_with_a_header_and_a_footer)'` (round 4)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=only_empty_lines_between_a_header_and_a_footer)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_mark_and_its_removal)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_mark_on_a_sent_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_marked_lines_in_the_order_of_the_journal)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_long_line_with_a_color)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_marked_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=two_groups)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=one_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_header_and_a_footer)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_quote_of_two_lines)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_world_with_a_running_send)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_keys_of_the_marks_in_the_review_step)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_quote_with_a_header_and_a_footer)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_configuration_changes_during_the_review_step)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=down_and_up)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=esc_drops_an_open_range)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=esc_in_the_review_step)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_line_in_the_middle)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_dropped_line_does_not_go)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_typed_prefix_stays_after_a_drop)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=another_key_for_the_drop)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_newest_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_newest_line_with_a_footer)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_drop_of_the_header_and_of_the_footer)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_last_line)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=only_an_empty_line_is_left)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_last_line_with_a_header_and_a_footer)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_long_header)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=only_a_footer)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_quote_with_no_header)'` (round 4)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_dropped_header_comes_back)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_wrong_names_table)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_prefix)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_numbers)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_field_that_the_table_does_not_have)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_game_with_its_own_escape)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_character_turns_the_groups_off)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_defaults_of_quote)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_character_turns_the_header_of_its_game_off)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_default_header_and_footer)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_values_of_tinymux)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_family_of_tinymux)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_type_with_no_quote_value)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=a_built_in_type_sets_no_wait_and_no_exclude_pattern)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=a_built_in_type_sets_no_header_and_no_footer)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_header_and_the_footer)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_world_of_the_type_tinymux)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_world_with_no_quote_table)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_wait_of_zero)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=new_values_after_a_reload)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_world_with_a_header_and_a_footer)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_client_learns_the_new_prefix)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_client_learns_the_new_header)'` (round 4)

## Dropped

None.

## Lens notes

- verify: The read checks of tasks 1.4 and 3.3 hold: configuration.md, server-and-clients.mdx, client.md, commands.md and glossary.md each make their statement.
- verify: I1 to I4 are enforced at the paths that design.md names, and each named test exists and asserts its invariant.
- verify: The wait of a_client_learns_the_new_header holds: the session counts a change of the list only after it published the new quote values (crates/mu-core/src/session.rs, publish).
- verify: unlisted-edge: a header or a footer with a character outside the charset iso-8859-1 of its world reaches the game with a ? in its place. The configuration guide says so, and Not covered of design.md does not list it.
- verify: The two scenarios that say the server records the player events are asserted at the client: the world, the text and the order of each call of Send. The recording of a sent text as a player event is existing behavior, which typed_line_reaches_the_server in crates/mu-cli/tests/client.rs asserts.
- verify: The new tests of the review step run the core and the model in one thread. Their helpers drain each change before they return, so no test relies on a timed wait.
- verify: D1 and D8 hold for the configuration: one limit and one check in mu-config with no copy left, and the two tests with old data are outside the changed lines. The other decisions were left to the other batches.
- verify: unlisted-edge: A header or a footer with a character outside ISO-8859-1 on a world with that charset passes the check of the configuration. The configuration guide says that the game gets a ? for it, but Not covered of design.md does not list it.
- verify: The wait of a_client_learns_the_new_header holds: Session::publish stores the new quote values before it counts the change of the list, so ListWorlds after the new count reads the new header.
- verify: The scenario tests of the header in worlds.rs and world_reload.rs fail when quote_values leaves the two fields out, because the schema default is an empty text.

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
| crates/mu-cli/tests/worlds.rs | b1d54da371152417e8b55610496372806410cb7d | sha256:2f0c686d71ba15e51fa546238315d07bece1a320ea89b77fbdc1e47682170c1f |
| crates/mu-config/src/lib.rs | cafbcb042c8a8c426053605a70fd2009a985eff8 | sha256:a6a3a52a6d8126eb564468d0ca2d9950617ab8f46184a193415a3752dd29690b |
| crates/mu-config/src/quote_text.rs | cbf97190a952f4bd160e088e8e92c11818633e8d | sha256:3994acd92f4bb483b142dfce105777e84e00944229b87e17c7bd26a458cf5b51 |
| crates/mu-config/src/theme.rs | 2ddeea39f1f85c37fdf960dbf352078704e3ce0d | sha256:47681a2765aa1cfc6377163dee9a5c5a0c7faa706708df142293f99c340b7011 |
| crates/mu-core/src/world/check.rs | dcae19ab97b5287150f3b56be0568329b9b457fc | sha256:1f8940b4bc6dc92bd388676598a70cf599ab2e830373e79d6007f7f2a8d4bf28 |
| crates/mu-core/src/world/layer.rs | 54738b64c66441bf129f0ccaec8fc2ab17920375 | sha256:3d1170b5b022d69b7664c329eb8b58668ff592dbd741edd3290581b4d9c02ec6 |
| crates/mu-core/src/world/mod.rs | e89de8c5a5c05f19a5ab08a9f96f5689b95d3b06 | sha256:11f355ce1a5e977c8162e9ce328c928b970451e75d774075727f71deaac9a521 |
| crates/mu-core/src/world/quote.rs | 5c33dcc4c4ab739f5ca033eed8b77565c909491c | sha256:39e1ee6d5b8b10b549d8dfcde01e94a34e1916326684b082e703d4d02b7d8280 |
| crates/mu-core/src/world/resolve.rs | 23c6743a1a00fc8f4a1dfdc6e6d0e209615e2c1c | sha256:b5e1aa7ecdfbb67773f252b9c51e60330cc4d27092a236d576d8e8cb85207418 |
| crates/mu-core/tests/world_config.rs | 099df2192831e1581db63bea20a3491baf9ab3dc | sha256:5971b2965033c63a46928bed1b1b41ebaabf1a7903b5cd203f75e7170e96b618 |
| crates/mu-model/src/core.rs | ee71fe58535dd89e8e03607d048cd2a519f22373 | sha256:dd53d3f750d93896eb08b999a7cf903a6e7c8d20b8a4870d0d838c14e1ee93e4 |
| crates/mu-model/src/edge.rs | f62488ad4d0ec9dee5866bec209736c65a4e36dc | sha256:78a0d3b9a13fedc9dd3233e5489a42774fd1ac4b35c407e9611e28117e0dbc88 |
| crates/mu-model/src/lib.rs | 563a75a94b6b7492928ed04210e3f9468dfa778b | sha256:72376833e4c0945de855b85e33e0c46c180139aee7c5374c1f5937e50135be0d |
| crates/mu-model/src/quote.rs | 4a55bb3e9c4c57544c05c959f9a3e79318986c8b | sha256:bac4a1bbd733cd6066c664382a109dbc371586b686382a3ae519665f0650d3cd |
| crates/mu-model/src/texts.rs | 86561de724c24c312f818430aac4ec063a0ff59f | sha256:f6e141584947a01800b225113f2d50217de95808d4cc191654c74512926fac4e |
| crates/mu-model/tests/quote.rs | 219974d4bd5f65a782b2aeb3c3b810a14721024c | sha256:18ebae6d5b4a168053e821c5fc1fc845adbbd214ebadba6f1fcee2204993f792 |
| crates/mu-proto/proto/mu/v1/portal.proto | 27bf2c737c0e85d8b274c566d67defb13fd8f8e5 | sha256:c1d77e780f85341cd1d0be75884d299bd8774911a9da0b415bc625dfc107b797 |
| crates/mu-server/src/convert.rs | 371c29d87c0f6da0d8feb6014c1450c460ad5eb9 | sha256:63ef99eca25383de44abeabf127b2a3a0045ec3f9dda541faacdb8b31f0b1591 |
| crates/mu-tui/src/entry_view.rs | 266a15bd01b880fbd073dce1b32180197e6ea268 | sha256:47681a2765aa1cfc6377163dee9a5c5a0c7faa706708df142293f99c340b7011 |
| crates/mu-tui/src/modal.rs | e01e3a6f70cd688257e61ea1974a8d7281c4b24c | sha256:371001d791e01744549982ee345f24107f257e28dfcfcaa526138707c3da2322 |
| crates/mu-tui/src/pane.rs | f974561407f3f23dced2781f65c3b714d5537ee2 | sha256:98a5d4e8ce15b58b525e09bd2168536babd2735311d8e3f3ea9aaa93bbcbe695 |
| crates/mu-tui/src/registry.rs | 9398d5f81580bec653f6fa1a7e4e44e5927cd8bd | sha256:5f6c0e562f07fb56096ed804804a5fb331166c0b09ab29f6798513a5052650a4 |
| crates/mu-tui/src/search_view.rs | b63d6f3d729d8141c426f5f9a1138bd65131c8d1 | sha256:9216186442e2927a771aed69ba02b21fc0f0a297561521bb1ece6922d7d1e8db |
| crates/mu-tui/src/update.rs | 85b9304a76d9758bde51c0868c09869335088ea3 | sha256:22afdbcc6c0b0360bd2b3a16a66a44c7b0faeadb7614b7bc21f14df582428e99 |
| crates/mu-tui/src/view.rs | 9c9c8ff79ce6f7cefa1b4fcb2ea63ba13f4bbb3b | sha256:96483fe8a3cdd9213ea694a83cf2def1d54dccfab349d287f5b581d2fbc05f73 |
| crates/mu-tui/tests/search_view.rs | a03b9100097347a5f064e148d4780db619154691 | sha256:25d3f8ff9dfd898b879eded36c0b955a17f3e3a9f37a9a9ef9d37c70cd846ae2 |
| docs/src/content/docs/architecture/server-and-clients.mdx | 88a6f6d0d2b0c3a428bbec58bd3ae03d913fc883 | sha256:1459aac6019f2afc1473706d2e1c04c5be2593673716b37c14bcf853f5150d1f |
| docs/src/content/docs/glossary.md | 2934e21f26dbfe2e638a80c66b05f4135d2068c2 | sha256:f80effeeffea0990eb868c25b7c85dec54942c4489fee2947690a98cca0e4972 |
| docs/src/content/docs/guides/client.md | 5f6e1cd07b9161d770cfef01f1d494bc5395879f | sha256:c155ee8d06cc1522469807fdb295f0ae08c9bd4581a645e872e815e058107f80 |
| docs/src/content/docs/guides/commands.md | 3644108225e22a33fbe03a33fefcda58a06becc4 | sha256:14b9bf9bd172f6766613f075ded4f88b30dc84905abb8ec7d1625ea77996ac19 |
| docs/src/content/docs/guides/configuration.md | b760d56c1f07094d52d9e93abda849fe360edd88 | sha256:f508d5fa52a536dfed0c8330b087543f736de16029fd59188d29413720b8d590 |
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
