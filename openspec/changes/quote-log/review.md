---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-19T18:24:36+00:00
head: cea825aadfa7eaf99959d125d0e1224676d4f5da
round: 11
next_id: 50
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
| R-43 | verify | blocker | in-change | the requirement 'The keys go to the next match' is PARTIAL: The sentence 'WHEN the user runs `search-older` or `modal-run` with a search text, the view SHALL select the newest line that matches and that is older than the selected line.' fails for the search text ` ` (one space), which text-match says matches each line: with `one` and `two` and `two` selected, Enter keeps `two` and makes no call, because SearchView::find treats a text of spaces as empty (ver-1). Finds with a word hold, and each scenario has a test that fails without its behavior. | review > requirement — "The keys go to the next match" | change the code or the test so that the requirement is met, or change the delta spec | new-evidence |  | unmet-requirement |
| R-47 | verify | blocker | in-change | A search text of only white space is not empty, and by text-match it matches each line, but SearchView::find treats it as empty and does nothing. Input: lines `one` and `two`, `two` selected, search text ` ` (one space), Enter. The requirement asks for `one` to be selected. The view keeps `two`, and makes no call. Searches::around_find of the core has the same trim check. | crates/mu-tui/src/search_view.rs:638 — "if self.in_review() \|\| self.text.trim().is_empty() \|\| !self.keep_range() {" | Settle one rule. Either change 'an empty search text' in this requirement (and in the client-model find requirement) to 'a search text with no word', which is what the code does, or drop the trim checks so that a text of spaces finds the next line. |  | severity? should-fix 0.81 | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | b16f14e53b12a69e9ae515bffe97ac3d66058919 | 7eb83028f9c5a36bf3ba5d6dd0885436b20e212ef43baba75f85e52ab7cccf5f | 5bb6800aa7a3 | approve-with-notes | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | 2b787630749defce29ee5395e9ca8862d4509720 | fab5ad9acb2f893199e2d92b6a1ebf12c8702b744a5b747de0aea706b5b9bc81 | 1c6b36f1ad39 | approve | 0 | 0 | 0 | 0 |  |
| 3 | plan | pass | ef804ca30d26fda37fa7d334484e6e3d6729c0bd | 45c2d54963418933ab756faab61ff60b90b4f1056cef56c124a025d42fbe957e | c927f653464f | approve-with-notes | 9 | 0 | 0 | 15 | the owner changed the search view to one screen, which rewrites two spec deltas |
| 4 | plan | check | e2be5fdb32c98ef5afed5eea1536310885aa6eb7 | 2a507df2a18cb7e3a0e77f05d421bc56603b0c6edd343c12da1b6d54581da62c | 1314f462bbe9 | approve | 0 | 0 | 0 | 0 |  |
| 5 | implementation | pass | 356853649cc7ff9673f3cd7b1446239e4bd7cd78 | c4fe85d741bba9b86622ca2d8f46d9c5e07e595481541fd964d1831df0983e00 | 3bfb15596ca9 | changes-requested | 9 | 0 | 0 | 9 |  |
| 6 | implementation | retry | b66a531c86b9f167bf6497f1453b9d8dff822047 | 427f34133dddf07dff36ac93d5812d8b6a209504b0a3f62e6af17dda4e61a637 | 3bfb15596ca9 | changes-requested | 1 | 0 | 1 | 8 |  |
| 7 | implementation | retry | 89564b9ed4f0dd137e246474c2a5ae525b50f336 | 427f34133dddf07dff36ac93d5812d8b6a209504b0a3f62e6af17dda4e61a637 | 3bfb15596ca9 | approve | 0 | 0 | 0 | 2 |  |
| 8 | implementation | pass | bfa0be0a8a486c977cdf8d23e325aeea6f489500 | efb5abba1ef6a42da79f8eebf922773630519ffd35f7d1907253814faa6d6d24 | f34484a183f2 | changes-requested | 11 | 0 | 0 | 0 |  |
| 9 | implementation | retry | 9318f22090ba000c058cb6e13d1a8d3f2a6eeb49 | efb5abba1ef6a42da79f8eebf922773630519ffd35f7d1907253814faa6d6d24 | f34484a183f2 | changes-requested | 1 | 0 | 1 | 10 |  |
| 10 | implementation | retry | a0c00a8ecf7ba2eaa37a35e4bafbbadfde3d503e | efb5abba1ef6a42da79f8eebf922773630519ffd35f7d1907253814faa6d6d24 | f34484a183f2 | approve | 0 | 0 | 0 | 2 |  |
| 11 | implementation | pass | cea825aadfa7eaf99959d125d0e1224676d4f5da | efb5abba1ef6a42da79f8eebf922773630519ffd35f7d1907253814faa6d6d24 | f34484a183f2 | changes-requested | 1 | 0 | 0 | 0 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A search can ask for the IC lines | MET | crates/mu-model/src/calls.rs:392 — "ic: kinds == SearchKinds::Ic,"; crates/mu-model/src/calls.rs:388 — "SearchKinds::All \| SearchKinds::Ic => Vec::new(),"; crates/mu-model/tests/search.rs:879 — "[call_of(SearchKinds::Ic, "", SearchFrom::Before(101), 100)]"; crates/mu-model/src/calls.rs:452 — "(true, vec![])," |  | 11 |
| The lines around a line have kinds | MET | crates/mu-model/src/state/search.rs:601 — "kinds: self.kinds,"; crates/mu-model/src/state/search.rs:613 — "kinds: self.kinds,"; crates/mu-model/tests/search.rs:906 — "vec![call_of(SearchKinds::Ic, "", SearchFrom::After(50), 100)]"; crates/mu-model/tests/search.rs:922 — "[call_of(SearchKinds::Ic, "", SearchFrom::Before(40), 100)]" |  | 11 |
| The core opens the newest lines of a world | MET | crates/mu-model/src/core.rs:290 — "if state.session.find_shown(&world).is_none() {"; crates/mu-model/src/state/search.rs:585 — "self.older = Some(SearchFrom::Newest);"; crates/mu-model/src/state/search.rs:256 — "let toward = if around.newer == 0 && around.older.is_some() {"; crates/mu-model/tests/search.rs:961 — "assert_eq!(calls(&rig), [call("", SearchFrom::After(50), 100)]);"; crates/mu-model/tests/search.rs:998 — "vec![call("", SearchFrom::Newest, 100)]," |  | 11 |
| The lines around a line take a search text | MET | crates/mu-model/src/state/search.rs:219 — "around.query = Query::new(&text);"; crates/mu-model/src/state/search.rs:293 — "line.matched = around.matched(&line.text);"; crates/mu-model/tests/search.rs:1030 — "vec![parts(&[StatePart::Around])],"; crates/mu-model/tests/search.rs:1061 — "Some(("two dragons".to_owned(), vec![4, 5, 6, 7, 8, 9]))" |  | 11 |
| The core finds the next line that matches | MET | crates/mu-model/src/state/search.rs:233 — "if around.query.text().trim().is_empty() {"; crates/mu-model/src/state/search.rs:643 — "self.open(Some(event.seq));"; crates/mu-model/tests/search.rs:1111 — "(false, Some(FindResult::Line(7))),"; crates/mu-model/tests/search.rs:1151 — "assert_eq!(calls(&rig), [call("dragon", SearchFrom::Newest, 1)]);" |  | 11 |
| A find reads on and the newest find wins | MET | crates/mu-model/src/state/search.rs:636 — "self.find = Some(Find { from, ..find });"; crates/mu-model/src/state/search.rs:244 — "self.drop_answer(Target::Find);"; crates/mu-model/src/state/search.rs:281 — "self.end_find();"; crates/mu-model/tests/search.rs:1211 — "vec![call("dra", SearchFrom::Before(50), 1)]"; crates/mu-model/tests/search.rs:1236 — "assert_eq!((calls(&rig), rig.snapshot().around), (vec![], None));" |  | 11 |
| The core reads the lines around a line | MET | crates/mu-model/src/state/search.rs:581 — "self.older = Some(SearchFrom::Before(event.saturating_add(1)));"; crates/mu-model/src/state/search.rs:600 — "query: String::new(),"; crates/mu-model/tests/search.rs:517 — "vec![call("", SearchFrom::After(50), 100)]"; crates/mu-model/tests/search.rs:571 — "assert_eq!(seqs(&rig), [1, 2, 3]);" |  | 11 |
| A page gives the lines around a line | MET | crates/mu-model/src/state/search.rs:678 — "self.lines.splice(0..0, found.rev());"; crates/mu-model/src/state/search.rs:657 — "if self.query.text().trim().is_empty() {"; crates/mu-model/tests/search.rs:582 — "assert_eq!((around_seqs(&rig), matched), (vec![49, 50, 51], false));" |  | 11 |
| A failed call of a search gives its reason | MET | crates/mu-model/src/state/search.rs:310 — "self.waits.clear();"; crates/mu-model/src/state/search.rs:312 — "around.find = None;"; crates/mu-model/tests/search.rs:463 — "[Some("the server is gone".to_owned()), None],"; crates/mu-model/tests/search.rs:1255 — "(false, None)" |  | 11 |
| A snapshot says what a search holds | MET | crates/mu-model/src/state/search.rs:412 — "finding: around.find.is_some() \|\| around.landing.is_some(),"; crates/mu-model/src/state/search.rs:413 — "found: around.found,"; crates/mu-model/tests/search.rs:748 — "(Some(3), None)"; crates/mu-model/tests/search.rs:1265 — "assert_eq!(find_of(&rig), (false, None));" |  | 11 |
| A marked row of the search view has a style | MET | crates/mu-config/src/theme.rs:466 — "(Part::ModalMarked, style("#e5c07b", true, false)),"; crates/mu-tui/src/view.rs:277 — "let marked = crate::theme::patch(model.theme.style(Part::ModalMarked), truecolor);"; crates/mu-tui/src/view.rs:616 — "if view.is_marked(row.line) {"; crates/mu-tui/src/view.rs:619 — "if Some(row.line) == view.selected() {"; crates/mu-cli/tests/config_store.rs:1539 — ""theme.modal-marked.fg = \\"#e5c07b\\" # default","; crates/mu-tui/tests/search_view.rs:1740 — "cell.modifier.contains(Modifier::REVERSED) && !cell.modifier.contains(Modifier::BOLD)"; crates/mu-tui/tests/search_view.rs:1752 — "\|cell: &ratatui::buffer::Cell\| has_mark(cell) && cell.modifier.contains(Modifier::REVERSED);"; crates/mu-tui/tests/search_view.rs:1776 — "cell.modifier.contains(Modifier::UNDERLINED) && !cell.modifier.contains(Modifier::BOLD)"; crates/mu-cli/tests/client.rs:3788 — "look.fg == rgb(229, 192, 123) && look.bold" |  | 11 |
| The keys move the selection | MET | crates/mu-tui/src/update.rs:548 — "let idle = bound.is_none_or(\|entry\| SEARCH_VIEW_ENTRIES.contains(&entry.entry().name));"; crates/mu-tui/src/update.rs:549 — "if open.search().is_some() && idle && opens("history-search") {"; crates/mu-tui/src/search_view.rs:815 — "self.selected = step.target(before, count, rows);"; crates/mu-tui/src/modal.rs:87 — "Self::Lines(count) => by(count, 1),"; crates/mu-tui/tests/history_search.rs:788 — "assert_eq!(selected(&app), Some("one"));"; crates/mu-tui/tests/search_view.rs:991 — "assert_eq!(rows.len(), 3, "{rows:?}");"; crates/mu-tui/tests/search_view.rs:993 — "assert_eq!(selected(&app), Some("one"));" |  | 11 |
| The default sequences of the panes | MET | crates/mu-tui/src/keymap.rs:610 — "("leader w s", "send-stop"),"; crates/mu-tui/src/keymap.rs:618 — "("leader s q", "quote"),"; crates/mu-tui/src/keymap.rs:744 — "for (text, entry) in Self::DEFAULT_SEQUENCES {"; crates/mu-tui/src/update.rs:1357 — "open_search(model, "quote", SearchKinds::Ic, text.as_deref());"; crates/mu-model/src/texts.rs:182 — "Stop::None => self.hint(Level::Warning, &format!("no send runs for {world}")),"; crates/mu-tui/tests/app.rs:7792 — "assert!(top.contains("IC lines"), "{top}");"; crates/mu-tui/tests/app.rs:7799 — "let warning = support::warning("no send runs for alpha/aria");"; crates/mu-tui/tests/app.rs:7809 — "assert!(moved && help_has(&app, "focus-next"));"; crates/mu-tui/tests/arrange.rs:781 — "assert!(app.arranges());" |  | 11 |
| A quote takes lines of the game of one world | MET | crates/mu-model/src/quote.rs:150 — "if lines.iter().any(\|line\| line.sent) {"; crates/mu-model/src/quote.rs:153 — "if let Some(other) = lines.iter().find(\|line\| line.world != world) {"; crates/mu-model/src/quote.rs:168 — "ordered.sort_by_key(\|line\| line.seq);"; crates/mu-model/tests/quote.rs:121 — "quoted(&rig, ARIA, lines, ""),"; crates/mu-model/tests/quote.rs:135 — "assert_eq!((took, rig.take().0), (None, vec![]));"; crates/mu-model/tests/quote.rs:142 — "assert_eq!((took, rig.take().0), (None, vec![]));" |  | 11 |
| A quote is plain text | MET | crates/mu-model/src/quote.rs:175 — "let text = plain(&line.text);"; crates/mu-model/src/quote.rs:79 — "for character in text.chars() {"; crates/mu-model/src/quote.rs:198 — ".map(\|group\| format!("{prefix}{}", group.join("\\n")))"; crates/mu-model/tests/quote.rs:151 — "quote(&rig, &["\\u{1b}[31ma dragon"], ""),"; crates/mu-model/tests/quote.rs:162 — "Some(owned(&["@emit %50\\\\% of a\\\\\\\\b"]))"; crates/mu-model/tests/quote.rs:169 — "assert_eq!(quote(&rig, &["é ] x"], ""), Some(owned(&["é ] x"])));" |  | 11 |
| With no groups each line is one text | MET | crates/mu-model/src/quote.rs:176 — "let blank = text.chars().all(char::is_whitespace);"; crates/mu-model/src/quote.rs:190 — "let alone = escaped.iter().filter(\|(_, blank)\| !blank);"; crates/mu-model/tests/quote.rs:179 — "Some(owned(&["@emit one", "@emit two"]))"; crates/mu-model/tests/quote.rs:186 — "assert_eq!(quote(&rig, &["a b", "  "], ""), Some(owned(&["a%bb"])));"; crates/mu-model/tests/quote.rs:194 — "Some(owned(&["one", "two"]))" |  | 11 |
| Lines join into groups under the size limit | MET | crates/mu-model/src/quote.rs:187 — "groups(&escaped, prefix.len(), line_break.len(), max_bytes)"; crates/mu-model/src/quote.rs:218 — "let fits = bytes + line_break + text.len() <= max_bytes;"; crates/mu-model/tests/quote.rs:205 — "Some(owned(&["@emit aaaa\\nbbbb", "@emit cccc"]))"; crates/mu-model/tests/quote.rs:214 — "Some(owned(&["@emit aaaa\\nbbbb"]))"; crates/mu-model/tests/quote.rs:223 — "Some(owned(&["@emit aaaa", "@emit bbbb"]))"; crates/mu-model/tests/quote.rs:235 — "(Some(owned(&["é\\\\%\\nab"])), Some(owned(&["é\\\\%", "ab"])))"; crates/mu-model/tests/quote.rs:522 — "prop_assert!(feeds == 0 \|\| at_game <= max_bytes, "{text:?} has {at_game} bytes");" |  | 11 |
| A line that is longer than the limit goes alone | MET | crates/mu-model/src/quote.rs:219 — "if !open.is_empty() && !fits {"; crates/mu-model/src/quote.rs:226 — "bytes = prefix + text.len();"; crates/mu-model/tests/quote.rs:247 — "Some(owned(&["@emit ab", &format!("@emit {long}"), "@emit cd"]))" |  | 11 |
| A group keeps an empty line only inside it | MET | crates/mu-model/src/quote.rs:225 — "if !blank {"; crates/mu-model/src/quote.rs:220 — "open.truncate(kept);"; crates/mu-model/tests/quote.rs:258 — "Some(owned(&["one\\n\\ntwo"]))"; crates/mu-model/tests/quote.rs:267 — "Some(owned(&["aaaa", "bbbb"]))"; crates/mu-model/tests/quote.rs:538 — ""{text:?} has a blank line at an edge"" |  | 11 |
| A quote has limits | MET | crates/mu-model/src/quote.rs:156 — "if lines.len() > LINES_MAX {"; crates/mu-model/src/quote.rs:159 — "let characters = prefix.chars().count();"; crates/mu-model/src/quote.rs:163 — "if prefix.chars().any(char::is_control) {"; crates/mu-model/src/quote.rs:180 — "if escaped.iter().all(\|(_, blank)\| *blank) {"; crates/mu-model/tests/quote.rs:284 — "assert!(warning.contains("at most 1000 lines"), "{warning}");"; crates/mu-model/tests/quote.rs:301 — "[true, false, false]"; crates/mu-model/tests/quote.rs:310 — "assert!(warning.contains("no line to send"), "{warning}");" |  | 11 |
| A quote says its counts before it goes | MET | crates/mu-model/src/texts.rs:112 — "let (lines, texts) = quote(world, lines, values, line_break, prefix)"; crates/mu-model/src/texts.rs:119 — "prefix: values.prefix().to_owned(),"; crates/mu-model/src/quote.rs:176 — "let blank = text.chars().all(char::is_whitespace);"; crates/mu-model/tests/quote.rs:335 — "assert_eq!((plan, rig.take().0), (plan_of(3, 2, 500, "@emit "), vec![]));"; crates/mu-model/tests/quote.rs:341 — "assert_eq!(plan(&rig, &["one", "", "two"], ""), plan_of(3, 1, 0, ""));"; crates/mu-model/tests/quote.rs:347 — "assert_eq!(plan(&rig, &["one"], ""), plan_of(1, 1, 1000, ""));"; crates/mu-model/tests/quote.rs:353 — "assert_eq!(plan(&rig, &["one"], "").wait_ms, 0);" |  | 11 |
| A quote goes as a paced send | MET | crates/mu-model/src/texts.rs:86 — "let wait_ms = of_world.quote().wait_ms();"; crates/mu-model/src/texts.rs:94 — "Ok(quote) => self.send_paced(world, quote.texts, wait_ms),"; crates/mu-model/tests/quote.rs:367 — "let [Effect::PacedWait { world, run, after }] = &after_answer[..] else {"; crates/mu-model/tests/quote.rs:380 — "Duration::from_millis(500),"; crates/mu-model/tests/quote.rs:392 — "assert_eq!(quote(&rig, &["one"], ""), None);" |  | 11 |
| A request can ask for only the IC lines | MET | crates/mu-core/src/journal.rs:160 — "&& (!self.only_main \|\| matches!(event.streams.names(), [name] if name.as_str() == MAIN))"; crates/mu-server/src/service.rs:787 — "kinds = LineKinds {"; crates/mu-server/src/service.rs:815 — "if !search.only_main {"; crates/mu-cli/tests/search.rs:893 — "assert_eq!(texts(&reply), ["Bob waves."]);"; crates/mu-cli/tests/search.rs:899 — "assert_eq!(ic_lines(global, &["Bob says hi"]).await, [""; 0]);"; crates/mu-cli/tests/search.rs:906 — "assert_eq!(texts(&reply), ["wave bob", "Bob waves.", "Bob pages: hi"]);"; crates/mu-cli/tests/search.rs:913 — "assert_eq!(texts(&reply), ["Cat sits."]);" |  | 11 |
| The exclude patterns of a world drop its lines | MET | crates/mu-core/src/rules.rs:841 — "let plain = plain(&event.text);"; crates/mu-core/src/rules.rs:842 — "let text = cut(&plain, exclude.match_kib);"; crates/mu-server/src/service.rs:818 — "let mut test = drop_test(\|world\| portal.exclude(world));"; crates/mu-core/src/portal.rs:434 — "self.router.read().get(world).map(\|entry\| {"; crates/mu-cli/tests/search.rs:922 — "assert_eq!(ic_lines(&global, &lines).await, ["Bob waves."]);"; crates/mu-cli/tests/search.rs:944 — "assert_eq!((texts(&before), texts(&after)), (vec!["<OOC> hi"], vec![]));"; crates/mu-cli/tests/search.rs:961 — "assert_eq!(lines, [("<OOC> hi", BRYN)]);"; crates/mu-cli/tests/search.rs:978 — "assert_eq!(texts(&reply), ["<OOC> hi"]);"; crates/mu-cli/tests/search.rs:985 — "assert_eq!(ic_lines(&global, &[&long, "the END"]).await, [long]);" |  | 11 |
| A pattern that fails counts as no match | MET | crates/mu-core/src/rules.rs:531 — "Ran::Failed(error) => {"; crates/mu-core/src/rules.rs:852 — "if matches.judge(&mut found, &subject, timed) == Some(true) {"; crates/mu-cli/tests/search.rs:994 — "assert_eq!(ic_lines(&global, &[&letters, "zzz"]).await, [letters]);" |  | 11 |
| A request for IC lines names no sent line | MET | crates/mu-server/src/service.rs:782 — "if kinds.sent && !request.kinds.is_empty() {"; crates/mu-cli/tests/search.rs:1017 — "assert_eq!(results, [None, None, refused, refused]);" |  | 11 |
| The limits of a call count the lines that a pattern drops | MET | crates/mu-core/src/journal.rs:217 — "step: step - page.examined,"; crates/mu-core/src/journal.rs:238 — "if page.events.len() >= limit \|\| page.examined >= step {"; crates/mu-cli/tests/search.rs:1036 — "(texts(&first), first.next != 0, texts(&second)),"; crates/mu-core/src/journal/contract.rs:1146 — "(stepped.examined, page_texts(&stepped), stepped.next)," |  | 11 |
| The exclude patterns of one call have a time limit | MET | crates/mu-core/src/rules.rs:851 — "*spent = spent.saturating_add(timed.took);"; crates/mu-core/src/rules.rs:860 — "stop: *spent > EXCLUDE_BUDGET,"; crates/mu-core/src/rules.rs:545 — "if timed.took > SLOW_CALL {"; crates/mu-core/src/journal.rs:229 — "if judged.stop {"; crates/mu-core/src/rules.rs:1703 — "assert_eq!((page_texts(&first), next), (lines[..6].to_vec(), Seq(6)));"; crates/mu-core/src/rules.rs:1715 — "assert_eq!(page_texts(&page), ["a2"]);"; crates/mu-core/src/journal/contract.rs:1238 — "matches!(appended, Some(Ok(())))," |  | 11 |
| A quote group reaches the live TinyMUX game | MET | crates/mu-core/src/world/types/tinymux.toml:38 — "prefix = "@emit ""; crates/mu-core/src/session.rs:1935 — ".map(\|line_break\| text.replace('\\n', line_break.as_str()))"; crates/mu-server/tests/live_games.rs:465 — "quote.escape().keys().all(\|c\| QUOTE_FIRST.contains(*c)),"; crates/mu-server/tests/live_games.rs:484 — "[visible(&first.text), visible(&second.text)]," |  | 11 |
| A quote group of the size limit comes back whole | MET | crates/mu-core/src/world/types/tinymux.toml:39 — "max_bytes = 3000"; crates/mu-server/tests/live_games.rs:493 — "text.replace('\\n', line_break).len(),"; crates/mu-server/tests/live_games.rs:503 — "line(event) && visible(&event.text) == *expected" |  | 11 |
| A paced send gives its texts in order with a wait | MET | crates/mu-model/src/state/paced.rs:219 — "if paced.wait.is_zero() {"; crates/mu-model/src/state/paced.rs:228 — "Step::Wait {"; crates/mu-model/src/calls.rs:204 — "tokio::time::sleep(after).await;"; crates/mu-model/tests/paced.rs:95 — "(vec![pair(ARIA, "one")], ARIA, Duration::from_millis(1000))"; crates/mu-model/src/calls.rs:523 — "("alpha/aria", 7, Duration::from_millis(1000))"; crates/mu-model/tests/paced.rs:107 — "(vec![pair(ARIA, "two")], 1)" |  | 11 |
| A paced send has limits | MET | crates/mu-model/src/texts.rs:126 — "if !(1..=TEXTS_MAX).contains(&count) {"; crates/mu-model/src/texts.rs:131 — "if wait_ms > WAIT_MAX_MS {"; crates/mu-model/tests/paced.rs:134 — "assert_eq!(begun, [false, true, false]);"; crates/mu-model/tests/paced.rs:148 — "assert_eq!(begun, [true, false]);" |  | 11 |
| A world has one paced send at a time | MET | crates/mu-model/src/texts.rs:143 — "if self.paced.runs(world) \|\| self.session.sends().released(world).is_some() {"; crates/mu-model/src/texts.rs:51 — "if self.paced.runs(&id) {"; crates/mu-model/tests/paced.rs:157 — "// The server took `one`, so only the paced send that waits holds the world."; crates/mu-model/tests/paced.rs:164 — "assert_eq!(begun, [false, true]);"; crates/mu-model/tests/paced.rs:185 — "Some(notice(Level::Warning, "a send to alpha/aria still runs"))," |  | 11 |
| A paced send needs a connected world | MET | crates/mu-model/src/texts.rs:136 — "let Some(index) = self.session.find_shown(world) else {"; crates/mu-model/src/texts.rs:139 — "if self.session.at(index).state() != WorldStatus::Connected {"; crates/mu-model/tests/paced.rs:204 — "Some(notice(Level::Warning, "alpha/aria is not connected"))"; crates/mu-model/tests/paced.rs:218 — "Some(notice(Level::Warning, "no world is named gamma/gil"))" |  | 11 |
| A text of a paced send is no command and no history | MET | crates/mu-model/src/texts.rs:153 — "&& let Some(send) = self.session.send(world, [text])"; crates/mu-model/tests/paced.rs:231 — "(vec![pair(ARIA, "/focus beta/bryn")], Some(ARIA))"; crates/mu-model/tests/paced.rs:245 — "(None, vec!["look".to_owned()])" |  | 11 |
| A typed text waits for the end of a paced send | MET | crates/mu-model/src/texts.rs:52 — "self.paced.keep(&id, texts);"; crates/mu-model/src/texts.rs:170 — "if let Some(send) = self.session.send(&world, kept) {"; crates/mu-model/tests/paced.rs:270 — "("one", "two", vec![pair(ARIA, "look")])"; crates/mu-model/tests/paced.rs:279 — "assert_eq!(sends_of(&rig.take().0), [pair(BRYN, "look")]);"; crates/mu-model/tests/paced.rs:289 — "(Some(BRYN), Some((1, 2)))" |  | 11 |
| A refusal ends a paced send | MET | crates/mu-model/src/state/paced.rs:213 — "return self.end(&world).map_or(Step::Typed, Step::Refused);"; crates/mu-model/src/server.rs:516 — ".filter(\|send\| !(paced && send.id() == id))"; crates/mu-model/tests/paced.rs:309 — "vec!["the send stopped: 1 of 3 sent (down)".to_owned()],"; crates/mu-model/tests/paced.rs:327 — "matches!(&warnings[..], [text] if text.starts_with("the send stopped: 0 of 2 sent"))," |  | 11 |
| The end of the stream ends a paced send | MET | crates/mu-model/src/server.rs:544 — "for ended in self.paced.end_each() {"; crates/mu-model/src/state/paced.rs:262 — "self.late.extend(paced.at_server);"; crates/mu-model/tests/paced.rs:349 — "(vec![ARIA.to_owned()], vec![pair(ARIA, "look")])"; crates/mu-model/tests/paced.rs:371 — "(vec![pair(ARIA, "look")], vec![], vec!["look".to_owned()])" |  | 11 |
| The entry send-stop ends the paced send of the world in focus | MET | crates/mu-tui/src/registry.rs:443 — "shared(Group::Worlds, "send-stop"),"; crates/mu-model/src/commands.rs:124 — "plain("; crates/mu-model/src/texts.rs:182 — "Stop::None => self.hint(Level::Warning, &format!("no send runs for {world}")),"; crates/mu-model/src/state/paced.rs:250 — "if paced.at_server.is_some() {"; crates/mu-model/tests/paced.rs:388 — "vec!["the send stopped: 1 of 3 sent".to_owned()],"; crates/mu-model/tests/paced.rs:405 — "vec!["the send stopped: 1 of 2 sent".to_owned()],"; crates/mu-model/tests/paced.rs:417 — "Some(notice(Level::Warning, "no send runs for alpha/aria"))"; crates/mu-model/tests/paced.rs:427 — "assert_eq!(paced(&rig, ARIA), Some((1, 2)));" |  | 11 |
| A paced send that ends by itself gives no notice | MET | crates/mu-model/src/server.rs:532 — "Step::Done(ended) => self.end_paced(ended, None),"; crates/mu-model/tests/paced.rs:439 — "(vec![], vec![], None)"; crates/mu-model/tests/paced.rs:549 — "[at_server.clone(), at_server.clone(), with_client, at_server]" |  | 11 |
| A snapshot names each paced send | MET | crates/mu-model/src/state/paced.rs:194 — "current: count((paced.taken + 1).min(paced.total)),"; crates/mu-model/src/state.rs:359 — "paced: self.paced.info(world.id()),"; crates/mu-model/tests/paced.rs:469 — "assert_eq!(paced(&rig, ARIA), Some((2, 3)));"; crates/mu-model/tests/paced.rs:487 — "[worlds.clone(), worlds.clone(), worlds]" |  | 11 |
| The search view shows the lines of one world | MET | crates/mu-tui/src/view.rs:572 — "fn draw_found("; crates/mu-tui/src/search_view.rs:721 — "self.lines = lines.iter().map(Shown::of).collect();"; crates/mu-tui/tests/search_view.rs:509 — "fn the_lines_between_two_matches() {"; crates/mu-tui/tests/search_view.rs:563 — "fn the_pane_stays() {" |  | 11 |
| A view with no line says why | MET | crates/mu-tui/src/search_view.rs:367 — "pub(crate) fn waits(&self) -> &str {"; crates/mu-tui/tests/search_view.rs:599 — "fn a_read_that_still_runs() {"; crates/mu-tui/tests/search_view.rs:620 — "fn a_world_with_no_sent_line() {" |  | 11 |
| Typed text finds while the user types | MET | crates/mu-tui/src/search_view.rs:629 — "let from = self.selected_line().map(\|line\| line.seq.saturating_add(1));"; crates/mu-tui/tests/search_view.rs:642 — "fn each_character_moves_the_selection() {"; crates/mu-tui/tests/search_view.rs:684 — "fn the_selected_line_matches() {" |  | 11 |
| The keys go to the next match | PARTIAL | crates/mu-tui/src/search_view.rs:638 — "if self.in_review() \|\| self.text.trim().is_empty() \|\| !self.keep_range() {"; crates/mu-tui/src/update.rs:1220 — "act_search(model, \|view\| view.find(Toward::Older));"; crates/mu-tui/tests/search_view.rs:702 — "fn ctrl_p_and_ctrl_n() {" | The sentence 'WHEN the user runs `search-older` or `modal-run` with a search text, the view SHALL select the newest line that matches and that is older than the selected line.' fails for the search text ` ` (one space), which text-match says matches each line: with `one` and `two` and `two` selected, Enter keeps `two` and makes no call, because SearchView::find treats a text of spaces as empty (ver-1). Finds with a word hold, and each scenario has a test that fails without its behavior. | 11 |
| The bottom row of the frame shows the state of a find | MET | crates/mu-tui/src/search_view.rs:890 — "_ if self.finds => Some(SEARCHING),"; crates/mu-tui/src/search_view.rs:821 — "self.note = None;"; crates/mu-tui/tests/search_view.rs:732 — "fn a_find_that_still_runs() {"; crates/mu-tui/tests/search_view.rs:766 — "fn a_move_clears_the_note() {" |  | 11 |
| The matched characters show in each line | MET | crates/mu-tui/src/view.rs:596 — "if row.matched.iter().any(\|each\| each.contains(&byte)) {"; crates/mu-model/src/state/search.rs:657 — "if self.query.text().trim().is_empty() {"; crates/mu-tui/tests/search_view.rs:788 — "fn a_match_in_a_line_that_is_not_selected() {"; crates/mu-tui/tests/search_view.rs:799 — "fn an_erased_search_text() {" |  | 11 |
| The top row of the frame names the world, the kinds and the time | MET | crates/mu-tui/src/search_view.rs:869 — "let mut text = format!(": {}, {kinds}", self.world);"; crates/mu-tui/tests/search_view.rs:939 — "fn the_time_of_a_line() {"; crates/mu-tui/tests/search_view.rs:950 — "fn the_date_follows_the_selection() {" |  | 11 |
| Esc closes the search view | MET | crates/mu-tui/src/update.rs:1158 — "if !left {"; crates/mu-tui/src/search_view.rs:613 — "self.end_review() \|\| self.range.take().is_some()"; crates/mu-tui/tests/search_view.rs:1039 — "fn one_esc() {"; crates/mu-tui/tests/search_view.rs:1051 — "fn a_new_search_starts_empty() {" |  | 11 |
| The search view closes with its world and its journal | MET | crates/mu-tui/src/model.rs:215 — "None => self.modal = None,"; crates/mu-tui/src/model.rs:268 — "modal.menu().is_some() \|\| modal.search().is_some() \|\| modal.search_view().is_some()"; crates/mu-tui/tests/search_view.rs:1285 — "fn the_world_leaves_the_list() {"; crates/mu-tui/tests/search_view.rs:1310 — "fn a_new_journal() {" |  | 11 |
| The kinds and the finds have modal entries | MET | crates/mu-tui/src/keymap.rs:520 — "keymap.bind(Chord::ctrl('p'), EntryId::of("search-older"));"; crates/mu-tui/src/registry.rs:648 — ""search-older","; crates/mu-tui/tests/search_view.rs:1154 — "fn another_key_for_the_older_match() {"; crates/mu-tui/tests/search_view.rs:1179 — "fn a_key_of_the_panes_in_the_view() {" |  | 11 |
| The entry search-worlds stays and does nothing | MET | crates/mu-tui/src/update.rs:1335 — "Action::Ignore \| Action::SearchWorlds => Vec::new(),"; crates/mu-config/src/entries.rs:262 — "modal("search-worlds"),"; crates/mu-tui/tests/search_view.rs:1190 — "fn a_layer_that_binds_the_entry() {"; crates/mu-tui/tests/keymap.rs:385 — "fn the_guide_lists_every_default_key() {" |  | 11 |
| The entry quote opens the search view on the IC lines | MET | crates/mu-tui/src/update.rs:1357 — "open_search(model, "quote", SearchKinds::Ic, text.as_deref());"; crates/mu-tui/src/registry.rs:411 — "name: "quote","; crates/mu-tui/tests/search_view.rs:471 — "fn the_command_opens_the_view() {"; crates/mu-tui/tests/search_view.rs:498 — "fn no_world_has_the_focus() {" |  | 11 |
| A key marks a line of the game | MET | crates/mu-tui/src/search_view.rs:566 — "if self.marks.remove(&line.seq).is_some() {"; crates/mu-tui/src/search_view.rs:569 — "if line.sent {"; crates/mu-tui/tests/search_view.rs:1424 — "assert_eq!((second, marked(&mut app)), (Some(2), Some(1)));"; crates/mu-tui/tests/search_view.rs:1435 — "let text = "only a game line can be marked";" |  | 11 |
| A key starts a range and keeps it | MET | crates/mu-tui/src/search_view.rs:560 — "if self.range.is_some() \|\| self.in_review() {"; crates/mu-tui/src/search_view.rs:587 — "self.range = self.selected_line().map(\|line\| line.seq);"; crates/mu-tui/src/search_view.rs:517 — "!line.sent && ends.as_ref().is_some_and(\|ends\| ends.contains(&line.seq))"; crates/mu-tui/tests/search_view.rs:1473 — "assert_eq!(marked_rows(&mut app), ["t3", "t5", "t6", "t7", "t8", "t9"]);"; crates/mu-tui/tests/search_view.rs:1498 — "assert_eq!(marked(&mut app), Some(1));"; crates/mu-tui/tests/search_view.rs:1850 — "assert_eq!(list_rows(&mut app), ["one", "two"]);" |  | 11 |
| A find or a change of the kinds keeps an open range as marks | MET | crates/mu-tui/src/search_view.rs:493 — "if push_limited(&mut next, &one_line(text)) && self.keep_range() {"; crates/mu-tui/src/search_view.rs:651 — "if self.in_review() \|\| !self.keep_range() {"; crates/mu-tui/src/search_view.rs:598 — "if self.marked_count() > MARKS_MAX {"; crates/mu-tui/tests/search_view.rs:1527 — "assert_eq!(counts, [Some(3); 4]);"; crates/mu-tui/tests/search_view.rs:1541 — "assert_eq!((selected(&app), count), (Some("t1"), Some(3)));"; crates/mu-tui/tests/search_view.rs:1603 — "assert_eq!(search_row(&mut app), "> type to find");" |  | 11 |
| The marks stay until the view closes | MET | crates/mu-tui/src/search_view.rs:228 — "marks: BTreeMap<u64, FoundLine>,"; crates/mu-tui/src/view.rs:616 — "if view.is_marked(row.line) {"; crates/mu-tui/tests/search_view.rs:1621 — "assert_eq!(marked_rows(&mut app), ["a cave"]);"; crates/mu-tui/tests/search_view.rs:1640 — "assert_eq!(marked_rows(&mut app), ["t1500"]);"; crates/mu-tui/tests/search_view.rs:1653 — "assert_eq!(marked_rows(&mut app), [] as [&str; 0]);" |  | 11 |
| The frame counts the marked lines | MET | crates/mu-tui/src/search_view.rs:541 — "let new = ranged.filter(\|line\| !self.marks.contains_key(&line.seq));"; crates/mu-tui/src/search_view.rs:896 — "let marked = (count > 0).then(\|\| format!("{count} marked"));"; crates/mu-tui/tests/search_view.rs:1665 — "assert_eq!(marked(&mut app), Some(3));" |  | 11 |
| A quote holds at most 1000 marked lines | MET | crates/mu-tui/src/search_view.rs:571 — "} else if self.marks.len() >= MARKS_MAX {"; crates/mu-tui/src/search_view.rs:412 — "if self.in_review() \|\| self.selected.is_none() \|\| !self.keep_range() {"; crates/mu-tui/src/search_view.rs:831 — "if self.range_len() > RANGE_ASKS_MAX {"; crates/mu-tui/tests/search_view.rs:1680 — "assert!(warned_after_close(&mut app, &journal, TOO_MANY));"; crates/mu-tui/tests/search_view.rs:1688 — "assert_eq!(marked(&mut app), Some(1100));"; crates/mu-tui/tests/search_view.rs:1713 — "assert_eq!((selected(&app), count), (Some("t1000"), Some(1000)));" |  | 11 |
| A key opens the review step | MET | crates/mu-tui/src/search_view.rs:419 — "let lines = self.marks.values().map(Shown::plain).collect();"; crates/mu-tui/src/search_view.rs:416 — "self.warning = Some(NO_MARK);"; crates/mu-tui/tests/search_view.rs:1861 — "assert_eq!(list_rows(&mut app), ["one", "three"]);"; crates/mu-tui/tests/search_view.rs:1887 — "assert!(plain.iter().zip(&red).all(\|(now, then)\| now != then));"; crates/mu-tui/tests/search_view.rs:1897 — "assert_eq!(draw(&mut app), before);" |  | 11 |
| The review step names what goes to the game | MET | crates/mu-tui/src/search_view.rs:855 — ".map_or((0, 0, 0), \|plan\| (plan.lines, plan.texts, plan.wait_ms));"; crates/mu-tui/src/update.rs:717 — "let of_world = \|prefix: String\| core.quote_plan(world.clone(), lines.clone(), prefix);"; crates/mu-tui/tests/search_view.rs:1905 — "for part in ["Quote", "alpha/aria", "3 lines", "2 sends", "wait 500 ms"] {"; crates/mu-tui/tests/search_view.rs:1917 — "for part in ["1 line,", "1 send,", "wait 1000 ms"] {" |  | 11 |
| The review step edits the prefix | MET | crates/mu-tui/src/search_view.rs:480 — "prefix.extend(text.chars().filter(\|c\| !c.is_control()).take(room));"; crates/mu-tui/src/search_view.rs:468 — "if self.prefix.is_none() {"; crates/mu-tui/tests/search_view.rs:1925 — "assert_eq!(search_row(&mut app), "> @emit");"; crates/mu-tui/tests/search_view.rs:1945 — "assert!(top.contains("2 sends"), "{top}");"; crates/mu-tui/tests/search_view.rs:1952 — "assert_eq!(search_row(&mut app), format!("> {}", "a".repeat(64)));"; crates/mu-tui/tests/search_view.rs:1962 — "assert_eq!(search_row(&mut app), "> say");" |  | 11 |
| Enter in the review step sends the quote | MET | crates/mu-tui/src/update.rs:755 — "let took = model.core().quote(world, lines, prefix);"; crates/mu-tui/src/search_view.rs:638 — "if self.in_review() \|\| self.text.trim().is_empty() \|\| !self.keep_range() {"; crates/mu-tui/tests/search_view.rs:1989 — "assert_eq!(sends_of(&update(&mut app, waited)), [(ARIA, "@emit two")]);"; crates/mu-tui/tests/search_view.rs:2002 — "assert_eq!(title(&app), Some("Quote"));"; crates/mu-tui/tests/search_view.rs:2042 — "assert_eq!(draw(&mut app), view);" |  | 11 |
| The review step moves with the selection | MET | crates/mu-tui/src/search_view.rs:422 — "selected: self.selected.replace(0),"; crates/mu-tui/src/search_view.rs:817 — "if self.in_review() {"; crates/mu-tui/tests/search_view.rs:2053 — "assert_eq!(selected(&app), Some("two"));"; crates/mu-tui/tests/search_view.rs:1863 — "assert_eq!(selected(&app), Some("one"));" |  | 11 |
| Esc drops an open range and leaves the review step | MET | crates/mu-tui/src/search_view.rs:613 — "self.end_review() \|\| self.range.take().is_some()"; crates/mu-tui/src/search_view.rs:438 — "self.selected = behind.selected;"; crates/mu-tui/tests/search_view.rs:2070 — "(Some("Search"), Some("t7"), Some(1))"; crates/mu-tui/tests/search_view.rs:2086 — "assert_eq!(search_row(&mut app), "> dragon");" |  | 11 |
| The marks have modal entries | MET | crates/mu-tui/src/keymap.rs:522 — "keymap.bind(Chord::ctrl('t'), EntryId::of("search-mark"));"; crates/mu-tui/src/registry.rs:662 — ""search-mark","; crates/mu-tui/src/search_view.rs:412 — "if self.in_review() \|\| self.selected.is_none() \|\| !self.keep_range() {"; crates/mu-tui/tests/search_view.rs:2091 — "fn another_key_for_the_mark() {"; crates/mu-tui/tests/search_view.rs:2115 — "fn no_selected_line() {" |  | 11 |
| The entry search opens the search view | MET | crates/mu-tui/src/update.rs:1353 — "open_search(model, "search", SearchKinds::All, text.as_deref());"; crates/mu-tui/src/update.rs:684 — "let warning = format!("{entry} needs a world in focus");"; crates/mu-tui/src/registry.rs:399 — "group: Group::Scroll,"; crates/mu-tui/tests/search_view.rs:455 — "fn the_command_gives_the_text() {"; crates/mu-tui/tests/search_view.rs:446 — "fn no_world_in_focus() {" |  | 11 |
| The newest line is at the bottom | MET | crates/mu-tui/src/view.rs:582 — "let top = inner.bottom().saturating_sub(held);"; crates/mu-tui/src/search_view.rs:276 — "asks: vec![Ask::Newest(kinds)],"; crates/mu-tui/tests/search_view.rs:579 — "fn an_empty_search_text() {" |  | 11 |
| The search row holds the search text | MET | crates/mu-tui/src/view.rs:557 — "Span::styled(view.hint(), styles.filter),"; crates/mu-tui/src/update.rs:395 — "open.type_text(clean.split('\\n').next().unwrap_or_default());"; crates/mu-tui/tests/search_view.rs:885 — "fn a_paste_goes_to_the_search_text() {" |  | 11 |
| A key cycles the kinds of line | MET | crates/mu-tui/src/search_view.rs:654 — "self.kinds = match self.kinds {"; crates/mu-tui/src/search_view.rs:664 — "Some(line) => Ask::Around(line.seq, self.kinds),"; crates/mu-tui/tests/search_view.rs:824 — "fn three_steps() {"; crates/mu-tui/tests/search_view.rs:860 — "fn the_place_stays() {" |  | 11 |
| The view reads older and newer lines from the journal | MET | crates/mu-tui/src/search_view.rs:760 — "if came && idle && info.older && self.range_len() <= RANGE_ASKS_MAX {"; crates/mu-tui/src/search_view.rs:834 — "if down && before.is_some() && before == count.checked_sub(1) {"; crates/mu-tui/tests/search_view.rs:997 — "fn older_lines() {"; crates/mu-tui/tests/search_view.rs:1009 — "fn a_find_on_the_oldest_loaded_line() {" |  | 11 |
| The search view uses the modal context | MET | crates/mu-tui/src/update.rs:552 — "if open.search_view().is_some() && bound.is_none() && opens("search") {"; crates/mu-tui/src/update.rs:481 — "if let Some(c) = printable(&key) {"; crates/mu-tui/tests/search_view.rs:1075 — "fn typed_text_does_not_reach_the_editor() {"; crates/mu-tui/tests/search_view.rs:1093 — "fn a_key_of_search_with_a_modal_key_under_it() {" |  | 11 |
| The search view takes the room next to the editor | MET | crates/mu-tui/src/modal.rs:450 — "beside_editor(anchor, (screen.width, u16::MAX), CHROME_Y + 2, screen)"; crates/mu-tui/src/update.rs:692 — "if !view.has_room(model.screen_rect()) {"; crates/mu-tui/src/view.rs:153 — ".is_some_and(\|open\| !open.has_room(area))"; crates/mu-tui/tests/search_view.rs:1244 — "fn above_the_editor() {"; crates/mu-tui/tests/search_view.rs:1265 — "fn a_resize_closes_the_view() {" |  | 11 |
| A failed search says so | MET | crates/mu-tui/src/model.rs:225 — "let warning = format!("the search failed: {reason}");"; crates/mu-tui/src/search_view.rs:358 — "pub(crate) fn fail(&mut self, text: String) {"; crates/mu-tui/tests/search_view.rs:2140 — "fn the_server_is_gone() {" |  | 11 |
| The top row counts the sends that wait | MET | crates/mu-model/src/state.rs:358 — "waiting: count(self.session.sends().waiting(world.id()) + self.paced.kept(world.id())),"; crates/mu-client/src/sends.rs:145 — ".map_or(0, \|queue\| queue.len().saturating_sub(1))"; crates/mu-model/src/texts.rs:51 — "if self.paced.runs(&id) {"; crates/mu-tui/src/view.rs:964 — "for count in [paced, waiting] {"; crates/mu-tui/tests/app.rs:1384 — "assert_eq!(top(&mut app), "[alpha/aria] (2 waiting) beta/bryn*");"; crates/mu-tui/tests/send.rs:161 — ""[alpha/aria] (sending 1/2) (1 waiting)".to_owned()," |  | 11 |
| The top row shows a paced send | MET | crates/mu-model/src/state/paced.rs:194 — "current: count((paced.taken + 1).min(paced.total)),"; crates/mu-model/src/state/paced.rs:261 — "let paced = self.worlds.remove(world)?;"; crates/mu-tui/src/view.rs:947 — "format!(" (sending {}/{})", paced.current, paced.total)"; crates/mu-tui/tests/send.rs:130 — ""[alpha/aria] (sending 1/2)","; crates/mu-tui/tests/send.rs:141 — "assert_eq!(top(&mut app), "alpha/aria (sending 1/2) [beta/bryn]");" |  | 11 |
| The table quote sets how a world takes a quote | MET | crates/mu-core/src/world/layer.rs:320 — "struct QuoteFile {"; crates/mu-core/src/world/check.rs:283 — "if prefix.chars().count() > MAX_QUOTE_PREFIX_CHARS {"; crates/mu-core/src/world/check.rs:307 — "if value.is_some_and(\|value\| value > max) {"; crates/mu-core/src/world/check.rs:469 — "if let Some(quote) = &fields.quote {"; crates/mu-cli/tests/world_config.rs:994 — "for text in [&"é".repeat(65), "a\\\\t"] {"; crates/mu-cli/tests/world_config.rs:1002 — "("max_bytes", [0, 65_536], [65_537, -1]),"; crates/mu-cli/tests/world_config.rs:1020 — "&["games/alpha.toml", "quote.delay"]," |  | 11 |
| The escape table of a quote | MET | crates/mu-core/src/world/check.rs:320 — "if entries.len() > MAX_QUOTE_ITEMS {"; crates/mu-core/src/world/check.rs:332 — "if !(1..=MAX_ESCAPE_VALUE_CHARS).contains(&value.chars().count()) {"; crates/mu-core/src/world/check.rs:337 — "if value.chars().any(char::is_control) {"; crates/mu-cli/tests/world_config.rs:1031 — "r#""x" = "éééééééé""#,"; crates/mu-cli/tests/world_config.rs:1062 — "fails_naming(&table(33), &["games/alpha.toml", "quote.escape"]);" |  | 11 |
| The exclude patterns of a quote | MET | crates/mu-core/src/world/check.rs:360 — "if text.is_empty() {"; crates/mu-core/src/world/check.rs:363 — "crate::rules::compile(text)"; crates/mu-cli/tests/world_config.rs:1067 — "for text in ["^(", ""] {"; crates/mu-cli/tests/world_config.rs:1079 — "fails_naming(&list(33).list(), &["games/alpha.toml", "quote.exclude"]);" |  | 11 |
| A later layer replaces a field of quote | MET | crates/mu-core/src/world/layer.rs:302 — "#[serde(from = "Vec<(String, String)>", into = "Vec<(String, String)>")]"; crates/mu-core/src/world/resolve.rs:330 — "wait_ms: Some(Quote::DEFAULT_WAIT_MS),"; crates/mu-cli/src/world.rs:618 — ""quote.escape" => world"; crates/mu-cli/tests/world_config.rs:1088 — ""escape = { \\"%\\" = \\"%%\\" } # games/alpha.toml","; crates/mu-cli/tests/world_config.rs:1105 — ""max_bytes = 0 # characters/alpha/aria.toml","; crates/mu-cli/tests/world_config.rs:1124 — ""wait_ms = 1000 # default"," |  | 11 |
| The quote values of the built-in types | MET | crates/mu-core/src/world/types/tinymux.toml:38 — "prefix = "@emit ""; crates/mu-core/src/world/types/tinymux.toml:53 — ""$" = '\\$'"; crates/mu-core/src/world/layer.rs:448 — "struct QuirkQuote {"; crates/mu-cli/tests/world_config.rs:1147 — "assert_eq!(escape.len(), 12, "{text}");"; crates/mu-cli/tests/world_config.rs:1169 — "for line in ["prefix = \\"\\" # default", "max_bytes = 0 # default"] {"; crates/mu-core/tests/world_config.rs:508 — "let error = parse_quirks("tinymux", text).unwrap_err().to_string();" |  | 11 |
| Built-in types set only quirks and line rules | MET | crates/mu-core/src/world/layer.rs:439 — "quote: Option<QuirkQuote>,"; crates/mu-core/src/world/builtin.rs:72 — "let quirks: Quirks = parse(&origin, text, LAYER_HIDDEN)?;"; crates/mu-core/tests/world_config.rs:428 — "if rest.quote == Some(QuoteFields::default()) {"; crates/mu-core/tests/world_config.rs:474 — "current = parent(&next).unwrap_or_else(\|\| panic!("{name}: {next} is not built in"));"; crates/mu-cli/tests/world_config.rs:1964 — "fails_naming(&config.list(), &["types/tinymux.toml", "tinymux"]);" |  | 11 |
| ListWorlds gives the quote values of each world | MET | crates/mu-server/src/service.rs:996 — "&self.portal.quote(&id).unwrap_or_default(),"; crates/mu-server/src/convert.rs:90 — "quote: Some(quote_values(quote)).into(),"; crates/mu-server/src/convert.rs:106 — "wait_ms: quote.wait_ms(),"; crates/mu-core/src/world/quote.rs:46 — "wait_ms: fields.wait_ms.unwrap_or(Self::DEFAULT_WAIT_MS),"; crates/mu-cli/tests/worlds.rs:535 — "(("@emit ".to_owned(), 12, 3000, 500), Some("\\\\%"))"; crates/mu-cli/tests/worlds.rs:549 — "assert_eq!(values, (String::new(), 0, 0, 1000));"; crates/mu-cli/tests/worlds.rs:557 — "assert_eq!(values, (String::new(), 0, 0, 0));"; crates/mu-cli/tests/world_reload.rs:281 — "("say ", "pose ")" |  | 11 |
| A reload applies the quote values of a changed world | MET | crates/mu-core/src/world/mod.rs:712 — "\|\| *quote != old.quote"; crates/mu-core/src/session.rs:309 — "quote: self.world.quote.clone(),"; crates/mu-core/src/session.rs:768 — "self.parts.router.changed();"; crates/mu-core/src/world/mod.rs:870 — "assert!(changes.live, "{field}");"; crates/mu-cli/tests/world_reload.rs:311 — "assert!(start < after, "{start} {after}");"; crates/mu-cli/tests/world_reload.rs:317 — "assert_eq!(game.connects(), 1);"; crates/mu-cli/tests/search.rs:944 — "assert_eq!((texts(&before), texts(&after)), (vec!["<OOC> hi"], vec![]));" |  | 11 |
| A fake world has the quote table of the global layer | MET | crates/mu-cli/src/server.rs:457 — "quote: host.global_quote().clone(),"; crates/mu-core/src/world/resolve.rs:155 — "None => Quote::default(),"; crates/mu-cli/tests/worlds.rs:568 — "assert_eq!(values, ("@emit ".to_owned(), 0, 100, 1000));"; crates/mu-cli/tests/worlds.rs:575 — "assert_eq!(values, (String::new(), 0, 0, 1000));" |  | 11 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The call of a search for IC lines | crates/mu-model/tests/search.rs: the_call_of_a_search_for_ic_lines; crates/mu-model/src/calls.rs: a_call_for_the_ic_lines_sets_ic_and_names_no_kind | covered | pass | 11 |
| The next page | crates/mu-model/tests/search.rs: the_next_page | covered | pass | 11 |
| A search for kinds stays as it was | crates/mu-model/tests/search.rs: a_search_for_kinds_stays_as_it_was; crates/mu-model/src/calls.rs: a_call_for_the_ic_lines_sets_ic_and_names_no_kind | covered | pass | 11 |
| The IC lines around an event | crates/mu-model/tests/search.rs: the_ic_lines_around_an_event | covered | pass | 11 |
| Older IC lines | crates/mu-model/tests/search.rs: older_ic_lines | covered | pass | 11 |
| The sent lines around an event | crates/mu-model/tests/search.rs: the_sent_lines_around_an_event | covered | pass | 11 |
| The newest lines | crates/mu-model/tests/search.rs: the_newest_lines | covered | pass | 11 |
| Newer lines after the newest | crates/mu-model/tests/search.rs: newer_lines_after_the_newest | covered | pass | 11 |
| The newest lines of a world that does not show | crates/mu-model/tests/search.rs: the_newest_lines_of_a_world_that_does_not_show | covered | pass | 11 |
| The matched characters of a held line | crates/mu-model/tests/search.rs: the_matched_characters_of_a_held_line | covered | pass | 11 |
| An empty search text | crates/mu-model/tests/search.rs: an_empty_search_text | covered | pass | 11 |
| The text stays for new lines | crates/mu-model/tests/search.rs: the_text_stays_for_new_lines | covered | pass | 11 |
| A find toward older lines | crates/mu-model/tests/search.rs: a_find_toward_older_lines | covered | pass | 11 |
| A find that gives a held line | crates/mu-model/tests/search.rs: a_find_that_gives_a_held_line | covered | pass | 11 |
| A find that gives a line far away | crates/mu-model/tests/search.rs: a_find_that_gives_a_line_far_away | covered | pass | 11 |
| A find toward newer lines | crates/mu-model/tests/search.rs: a_find_toward_newer_lines | covered | pass | 11 |
| A find that gives no line | crates/mu-model/tests/search.rs: a_find_that_gives_no_line | covered | pass | 11 |
| A find with no event | crates/mu-model/tests/search.rs: a_find_with_no_event | covered | pass | 11 |
| A find with an empty search text | crates/mu-model/tests/search.rs: a_find_with_an_empty_search_text | covered | pass | 11 |
| A find for the IC lines | crates/mu-model/tests/search.rs: a_find_for_the_ic_lines | covered | pass | 11 |
| A find in two calls | crates/mu-model/tests/search.rs: a_find_in_two_calls | covered | pass | 11 |
| Three quick finds | crates/mu-model/tests/search.rs: three_quick_finds | covered | pass | 11 |
| A closed view drops the find | crates/mu-model/tests/search.rs: a_closed_view_drops_the_find | covered | pass | 11 |
| The two calls | crates/mu-model/tests/search.rs: the_two_calls | covered | pass | 11 |
| A world that does not show | crates/mu-model/tests/search.rs: a_world_that_does_not_show | covered | pass | 11 |
| The search stays | crates/mu-model/tests/search.rs: the_search_stays | covered | pass | 11 |
| The order of the journal | crates/mu-model/tests/search.rs: the_order_of_the_journal | covered | pass | 11 |
| The server is gone | crates/mu-model/tests/search.rs: the_server_is_gone | covered | pass | 11 |
| A find that fails | crates/mu-model/tests/search.rs: a_find_that_fails | covered | pass | 11 |
| An open search | crates/mu-model/tests/search.rs: an_open_search | covered | pass | 11 |
| Open lines with no find | crates/mu-model/tests/search.rs: open_lines_with_no_find | covered | pass | 11 |
| The part shows with its source | crates/mu-cli/tests/config_store.rs: the_part_shows_with_its_source | covered | pass | 11 |
| A marked row and the selected row | crates/mu-tui/tests/search_view.rs: a_marked_row_and_the_selected_row; crates/mu-cli/tests/client.rs: a_marked_row_in_24_bit_color | covered | pass | 11 |
| A marked row that is selected | crates/mu-tui/tests/search_view.rs: a_marked_row_that_is_selected | covered | pass | 11 |
| A layer sets the part | crates/mu-tui/tests/search_view.rs: a_layer_sets_the_part | covered | pass | 11 |
| Ctrl+R again | crates/mu-tui/tests/history_search.rs: ctrl_r_again_moves_up | covered | pass | 11 |
| Another key moves the selection | crates/mu-tui/tests/history_search.rs: another_key_moves_the_selection | covered | pass | 11 |
| A move with no match | crates/mu-tui/tests/history_search.rs: a_move_with_no_match | covered | pass | 11 |
| A page and the ends of the list | crates/mu-tui/tests/history_search.rs: a_page_and_the_ends_of_the_list | covered | pass | 11 |
| The key of the search and a plain letter | crates/mu-tui/tests/history_search.rs: the_key_of_the_search_wins_over_a_plain_letter | covered | pass | 11 |
| A printable key types its character | crates/mu-tui/tests/history_search.rs: a_printable_key_types_its_character | covered | pass | 11 |
| The table of the modal keys wins | crates/mu-tui/tests/history_search.rs: the_modal_table_wins_over_the_key_of_the_search | covered | pass | 11 |
| Up and Down | crates/mu-tui/tests/history_search.rs: up_and_down | covered | pass | 11 |
| A move stops at each end | crates/mu-tui/tests/history_search.rs: a_move_stops_at_each_end | covered | pass | 11 |
| A key of the search view under the key of the search | crates/mu-tui/tests/history_search.rs: a_key_of_the_search_view_under_the_key_of_the_search | covered | pass | 11 |
| Up and Down | crates/mu-tui/tests/search_view.rs: up_and_down | covered | pass | 11 |
| A line of two rows | crates/mu-tui/tests/search_view.rs: a_line_of_two_rows | covered | pass | 11 |
| The leader opens the help | crates/mu-tui/tests/app.rs: the_leader_opens_the_help | covered | pass | 11 |
| The leader starts arrange mode | crates/mu-tui/tests/arrange.rs: the_leader_starts_arrange_mode | covered | pass | 11 |
| Each default key of an entry still works | crates/mu-tui/tests/app.rs: each_default_chord_still_works | covered | pass | 11 |
| The leader opens a quote | crates/mu-tui/tests/app.rs: the_leader_opens_a_quote | covered | pass | 11 |
| The leader stops a send | crates/mu-tui/tests/app.rs: the_leader_stops_a_send | covered | pass | 11 |
| The order of the journal | crates/mu-model/tests/quote.rs: the_order_of_the_journal | covered | pass | 11 |
| A sent line | crates/mu-model/tests/quote.rs: a_sent_line | covered | pass | 11 |
| A line of another world | crates/mu-model/tests/quote.rs: a_line_of_another_world | covered | pass | 11 |
| No color | crates/mu-model/tests/quote.rs: no_color | covered | pass | 11 |
| The escape table | crates/mu-model/tests/quote.rs: the_escape_table | covered | pass | 11 |
| A character with no key | crates/mu-model/tests/quote.rs: a_character_with_no_key | covered | pass | 11 |
| Three lines and an empty line | crates/mu-model/tests/quote.rs: three_lines_and_an_empty_line | covered | pass | 11 |
| An escape of the space | crates/mu-model/tests/quote.rs: an_escape_of_the_space | covered | pass | 11 |
| A size limit and no line break | crates/mu-model/tests/quote.rs: a_size_limit_and_no_line_break | covered | pass | 11 |
| Two groups | crates/mu-model/tests/quote.rs: two_groups | covered | pass | 11 |
| A size that equals the limit | crates/mu-model/tests/quote.rs: a_size_that_equals_the_limit | covered | pass | 11 |
| One byte over the limit | crates/mu-model/tests/quote.rs: one_byte_over_the_limit | covered | pass | 11 |
| The size counts bytes after the escape | crates/mu-model/tests/quote.rs: the_size_counts_bytes_after_the_escape | covered | pass | 11 |
| A long line between two short lines | crates/mu-model/tests/quote.rs: a_long_line_between_two_short_lines | covered | pass | 11 |
| An empty line between two paragraphs | crates/mu-model/tests/quote.rs: an_empty_line_between_two_paragraphs | covered | pass | 11 |
| An empty line at the edge of a group | crates/mu-model/tests/quote.rs: an_empty_line_at_the_edge_of_a_group | covered | pass | 11 |
| The count of the lines | crates/mu-model/tests/quote.rs: the_count_of_the_lines | covered | pass | 11 |
| The prefix | crates/mu-model/tests/quote.rs: the_prefix | covered | pass | 11 |
| Only empty lines | crates/mu-model/tests/quote.rs: only_empty_lines | covered | pass | 11 |
| The plan of a quote | crates/mu-model/tests/quote.rs: the_plan_of_a_quote | covered | pass | 11 |
| An empty line inside a group counts | crates/mu-model/tests/quote.rs: an_empty_line_inside_a_group_counts | covered | pass | 11 |
| A world with no quote value | crates/mu-model/tests/quote.rs: a_world_with_no_quote_value | covered | pass | 11 |
| A world with the wait 0 | crates/mu-model/tests/quote.rs: a_world_with_the_wait_0 | covered | pass | 11 |
| The texts go with the wait of the world | crates/mu-model/tests/quote.rs: the_texts_go_with_the_wait_of_the_world | covered | pass | 11 |
| A world with a running send | crates/mu-model/tests/quote.rs: a_world_with_a_running_send | covered | pass | 11 |
| A line with another stream | crates/mu-cli/tests/search.rs: a_line_with_another_stream | covered | pass | 11 |
| A line with the stream main and another stream | crates/mu-cli/tests/search.rs: a_line_with_the_stream_main_and_another_stream | covered | pass | 11 |
| A request with no field | crates/mu-cli/tests/search.rs: a_request_with_no_field | covered | pass | 11 |
| The query still applies | crates/mu-cli/tests/search.rs: the_query_still_applies | covered | pass | 11 |
| A pattern drops a line | crates/mu-cli/tests/search.rs: a_pattern_drops_a_line | covered | pass | 11 |
| A line with a color | crates/mu-cli/tests/search.rs: a_line_with_a_color | covered | pass | 11 |
| A pattern that comes after the line | crates/mu-cli/tests/search.rs: a_pattern_that_comes_after_the_line | covered | pass | 11 |
| Each world has its own patterns | crates/mu-cli/tests/search.rs: each_world_has_its_own_patterns | covered | pass | 11 |
| A world that the configuration no longer has | crates/mu-cli/tests/search.rs: a_world_that_the_configuration_no_longer_has | covered | pass | 11 |
| A pattern sees only the first KiB | crates/mu-cli/tests/search.rs: a_pattern_sees_only_the_first_kib | covered | pass | 11 |
| A pattern that backtracks too much | crates/mu-cli/tests/search.rs: a_pattern_that_backtracks_too_much | covered | pass | 11 |
| The kinds with the field | crates/mu-cli/tests/search.rs: the_kinds_with_the_field | covered | pass | 11 |
| A search through dropped lines | crates/mu-cli/tests/search.rs: a_search_through_dropped_lines | covered | pass | 11 |
| A call that passes the limit | crates/mu-core/src/rules.rs: a_call_that_passes_the_limit | covered | pass | 11 |
| A slow pattern is off for the rest of the call | crates/mu-core/src/rules.rs: a_slow_pattern_is_off_for_the_rest_of_the_call | covered | pass | 11 |
| A match outside the lock | crates/mu-core/src/journal/contract.rs: a_match_outside_the_lock | covered | pass | 11 |
| Two lines with each escaped character | crates/mu-server/tests/live_games.rs: tinymux (quote_groups, first group) | covered | pass | 11 |
| A group of the size of the limit | crates/mu-server/tests/live_games.rs: tinymux (quote_groups, group of the limit) | covered | pass | 11 |
| The wait after the answer | crates/mu-model/tests/paced.rs: the_wait_after_the_answer; crates/mu-model/src/calls.rs: a_paced_wait_gives_its_input_after_its_time | covered | pass | 11 |
| No wait | crates/mu-model/tests/paced.rs: no_wait | covered | pass | 11 |
| The focus moves | crates/mu-model/tests/paced.rs: the_focus_moves | covered | pass | 11 |
| The edges of the count | crates/mu-model/tests/paced.rs: the_edges_of_the_count | covered | pass | 11 |
| The edges of the wait | crates/mu-model/tests/paced.rs: the_edges_of_the_wait | covered | pass | 11 |
| A second paced send to the same world | crates/mu-model/tests/paced.rs: a_second_paced_send_to_the_same_world | covered | pass | 11 |
| A typed text with no answer | crates/mu-model/tests/paced.rs: a_typed_text_with_no_answer | covered | pass | 11 |
| A world that is down | crates/mu-model/tests/paced.rs: a_world_that_is_down | covered | pass | 11 |
| A world that the core does not have | crates/mu-model/tests/paced.rs: a_world_that_the_core_does_not_have | covered | pass | 11 |
| A text that starts with a slash | crates/mu-model/tests/paced.rs: a_text_that_starts_with_a_slash | covered | pass | 11 |
| The history | crates/mu-model/tests/paced.rs: the_history | covered | pass | 11 |
| A typed line during a paced send | crates/mu-model/tests/paced.rs: a_typed_line_during_a_paced_send | covered | pass | 11 |
| Another world | crates/mu-model/tests/paced.rs: another_world | covered | pass | 11 |
| A command during a paced send | crates/mu-model/tests/paced.rs: a_command_during_a_paced_send | covered | pass | 11 |
| The server refuses the second text | crates/mu-model/tests/paced.rs: the_server_refuses_the_second_text | covered | pass | 11 |
| No answer in time | crates/mu-model/tests/paced.rs: no_answer_in_time | covered | pass | 11 |
| The server stops | crates/mu-model/tests/paced.rs: the_server_stops | covered | pass | 11 |
| The stream ends with a text at the server | crates/mu-model/tests/paced.rs: the_stream_ends_with_a_text_at_the_server | covered | pass | 11 |
| A stop between two texts | crates/mu-model/tests/paced.rs: a_stop_between_two_texts | covered | pass | 11 |
| A stop with a text at the server | crates/mu-model/tests/paced.rs: a_stop_with_a_text_at_the_server | covered | pass | 11 |
| No paced send | crates/mu-model/tests/paced.rs: no_paced_send | covered | pass | 11 |
| The paced send of another world goes on | crates/mu-model/tests/paced.rs: the_paced_send_of_another_world_goes_on | covered | pass | 11 |
| The last text | crates/mu-model/tests/paced.rs: the_last_text | covered | pass | 11 |
| The second of three texts | crates/mu-model/tests/paced.rs: the_second_of_three_texts | covered | pass | 11 |
| A change for each step | crates/mu-model/tests/paced.rs: a_change_for_each_step | covered | pass | 11 |
| The lines between two matches | crates/mu-tui/tests/search_view.rs: the_lines_between_two_matches | covered | pass | 11 |
| The colors of the game | crates/mu-tui/tests/search_view.rs: the_colors_of_the_game | covered | pass | 11 |
| A long line wraps | crates/mu-tui/tests/search_view.rs: a_long_line_wraps | covered | pass | 11 |
| The sent lines show with the game lines | crates/mu-tui/tests/search_view.rs: the_sent_lines_show_with_the_game_lines | covered | pass | 11 |
| The pane stays | crates/mu-tui/tests/search_view.rs: the_pane_stays | covered | pass | 11 |
| A world with no sent line | crates/mu-tui/tests/search_view.rs: a_world_with_no_sent_line | covered | pass | 11 |
| A read that still runs | crates/mu-tui/tests/search_view.rs: a_read_that_still_runs | covered | pass | 11 |
| Each character moves the selection | crates/mu-tui/tests/search_view.rs: each_character_moves_the_selection | covered | pass | 11 |
| Backspace keeps the selection | crates/mu-tui/tests/search_view.rs: backspace_keeps_the_selection | covered | pass | 11 |
| No line matches | crates/mu-tui/tests/search_view.rs: no_line_matches | covered | pass | 11 |
| A match far before the loaded lines | crates/mu-tui/tests/search_view.rs: a_match_far_before_the_loaded_lines | covered | pass | 11 |
| The selected line matches | crates/mu-tui/tests/search_view.rs: the_selected_line_matches | covered | pass | 11 |
| Enter goes to the older match | crates/mu-tui/tests/search_view.rs: enter_goes_to_the_older_match | covered | pass | 11 |
| Ctrl+P and Ctrl+N | crates/mu-tui/tests/search_view.rs: ctrl_p_and_ctrl_n | covered | pass | 11 |
| Enter with an empty search text | crates/mu-tui/tests/search_view.rs: enter_with_an_empty_search_text | covered | pass | 11 |
| A find that still runs | crates/mu-tui/tests/search_view.rs: a_find_that_still_runs | covered | pass | 11 |
| No older match | crates/mu-tui/tests/search_view.rs: no_older_match | covered | pass | 11 |
| No newer match | crates/mu-tui/tests/search_view.rs: no_newer_match | covered | pass | 11 |
| A move clears the note | crates/mu-tui/tests/search_view.rs: a_move_clears_the_note | covered | pass | 11 |
| The matched characters | crates/mu-tui/tests/search_view.rs: the_matched_characters | covered | pass | 11 |
| A match in a line that is not selected | crates/mu-tui/tests/search_view.rs: a_match_in_a_line_that_is_not_selected | covered | pass | 11 |
| An erased search text | crates/mu-tui/tests/search_view.rs: an_erased_search_text | covered | pass | 11 |
| The world and the kinds | crates/mu-tui/tests/search_view.rs: the_world_and_the_kinds | covered | pass | 11 |
| The time of a line | crates/mu-tui/tests/search_view.rs: the_time_of_a_line | covered | pass | 11 |
| The date follows the selection | crates/mu-tui/tests/search_view.rs: the_date_follows_the_selection | covered | pass | 11 |
| One Esc | crates/mu-tui/tests/search_view.rs: one_esc | covered | pass | 11 |
| A new search starts empty | crates/mu-tui/tests/search_view.rs: a_new_search_starts_empty | covered | pass | 11 |
| A new line does not come into the view | crates/mu-tui/tests/search_view.rs: a_new_line_does_not_come_into_the_view | covered | pass | 11 |
| The world leaves the list | crates/mu-tui/tests/search_view.rs: the_world_leaves_the_list | covered | pass | 11 |
| A new journal | crates/mu-tui/tests/search_view.rs: a_new_journal | covered | pass | 11 |
| Another key for the kinds | crates/mu-tui/tests/search_view.rs: another_key_for_the_kinds | covered | pass | 11 |
| Another key for the older match | crates/mu-tui/tests/search_view.rs: another_key_for_the_older_match | covered | pass | 11 |
| A modal entry is no command | crates/mu-tui/tests/search_view.rs: a_modal_entry_is_no_command | covered | pass | 11 |
| The find keys in the list of commands | crates/mu-tui/tests/search_view.rs: the_find_keys_in_the_list_of_commands | covered | pass | 11 |
| A key of the panes in the view | crates/mu-tui/tests/search_view.rs: a_key_of_the_panes_in_the_view | covered | pass | 11 |
| A layer that binds the entry | crates/mu-tui/tests/search_view.rs: a_layer_that_binds_the_entry | covered | pass | 11 |
| Ctrl+A with the built-in keys | crates/mu-tui/tests/search_view.rs: ctrl_a_with_the_built_in_keys | covered | pass | 11 |
| The command opens the view | crates/mu-tui/tests/search_view.rs: the_command_opens_the_view | covered | pass | 11 |
| The quote command gives the text | crates/mu-tui/tests/search_view.rs: the_quote_command_gives_the_text | covered | pass | 11 |
| No world has the focus | crates/mu-tui/tests/search_view.rs: no_world_has_the_focus | covered | pass | 11 |
| A mark and its removal | crates/mu-tui/tests/search_view.rs: a_mark_and_its_removal | covered | pass | 11 |
| A mark on a sent line | crates/mu-tui/tests/search_view.rs: a_mark_on_a_sent_line | covered | pass | 11 |
| A range that grows and shrinks | crates/mu-tui/tests/search_view.rs: a_range_that_grows_and_shrinks | covered | pass | 11 |
| A range upward and downward of its start | crates/mu-tui/tests/search_view.rs: a_range_upward_and_downward_of_its_start | covered | pass | 11 |
| A kept range | crates/mu-tui/tests/search_view.rs: a_kept_range | covered | pass | 11 |
| A range over sent lines | crates/mu-tui/tests/search_view.rs: a_range_over_sent_lines | covered | pass | 11 |
| A mark key in an open range | crates/mu-tui/tests/search_view.rs: a_mark_key_in_an_open_range | covered | pass | 11 |
| A range in the IC lines | crates/mu-tui/tests/search_view.rs: a_range_in_the_ic_lines | covered | pass | 11 |
| Typed text during a range | crates/mu-tui/tests/search_view.rs: typed_text_during_a_range | covered | pass | 11 |
| A find key during a range | crates/mu-tui/tests/search_view.rs: a_find_key_during_a_range | covered | pass | 11 |
| Tab during a range | crates/mu-tui/tests/search_view.rs: tab_during_a_range | covered | pass | 11 |
| Typed text with a range past 1000 lines | crates/mu-tui/tests/search_view.rs: typed_text_with_a_range_past_1000_lines | covered | pass | 11 |
| Another kind and back | crates/mu-tui/tests/search_view.rs: another_kind_and_back | covered | pass | 11 |
| A mark far from the selection | crates/mu-tui/tests/search_view.rs: a_mark_far_from_the_selection | covered | pass | 11 |
| A new view has no mark | crates/mu-tui/tests/search_view.rs: a_new_view_has_no_mark | covered | pass | 11 |
| A marked line in a range | crates/mu-tui/tests/search_view.rs: a_marked_line_in_a_range | covered | pass | 11 |
| The line 1001 | crates/mu-tui/tests/search_view.rs: the_line_1001 | covered | pass | 11 |
| A range past 1000 lines | crates/mu-tui/tests/search_view.rs: a_range_past_1000_lines | covered | pass | 11 |
| The review key with a range past 1000 lines | crates/mu-tui/tests/search_view.rs: the_review_key_with_a_range_past_1000_lines | covered | pass | 11 |
| A range of the size of the view | crates/mu-tui/tests/search_view.rs: a_range_of_the_size_of_the_view | covered | pass | 11 |
| A range of the size of the view toward newer lines | crates/mu-tui/tests/search_view.rs: a_range_of_the_size_of_the_view_toward_newer_lines | covered | pass | 11 |
| The marked lines in the order of the journal | crates/mu-tui/tests/search_view.rs: the_marked_lines_in_the_order_of_the_journal | covered | pass | 11 |
| A long line with a color | crates/mu-tui/tests/search_view.rs: a_long_line_with_a_color | covered | pass | 11 |
| No marked line | crates/mu-tui/tests/search_view.rs: no_marked_line | covered | pass | 11 |
| Two groups | crates/mu-tui/tests/search_view.rs: two_groups | covered | pass | 11 |
| One line | crates/mu-tui/tests/search_view.rs: one_line | covered | pass | 11 |
| The prefix of the world | crates/mu-tui/tests/search_view.rs: the_prefix_of_the_world | covered | pass | 11 |
| An empty prefix | crates/mu-tui/tests/search_view.rs: an_empty_prefix | covered | pass | 11 |
| A typed prefix changes the counts | crates/mu-tui/tests/search_view.rs: a_typed_prefix_changes_the_counts | covered | pass | 11 |
| The limit of the prefix | crates/mu-tui/tests/search_view.rs: the_limit_of_the_prefix | covered | pass | 11 |
| The prefix stays after a step back | crates/mu-tui/tests/search_view.rs: the_prefix_stays_after_a_step_back | covered | pass | 11 |
| A quote of two lines | crates/mu-tui/tests/search_view.rs: a_quote_of_two_lines | covered | pass | 11 |
| A world with a running send | crates/mu-tui/tests/search_view.rs: a_world_with_a_running_send | covered | pass | 11 |
| The keys of the marks in the review step | crates/mu-tui/tests/search_view.rs: the_keys_of_the_marks_in_the_review_step | covered | pass | 11 |
| Down and Up | crates/mu-tui/tests/search_view.rs: down_and_up | covered | pass | 11 |
| Esc drops an open range | crates/mu-tui/tests/search_view.rs: esc_drops_an_open_range | covered | pass | 11 |
| Esc in the review step | crates/mu-tui/tests/search_view.rs: esc_in_the_review_step | covered | pass | 11 |
| Another key for the mark | crates/mu-tui/tests/search_view.rs: another_key_for_the_mark | covered | pass | 11 |
| The keys in the list of commands | crates/mu-tui/tests/search_view.rs: the_keys_in_the_list_of_commands | covered | pass | 11 |
| No selected line | crates/mu-tui/tests/search_view.rs: no_selected_line | covered | pass | 11 |
| A mark entry is no command | crates/mu-tui/tests/search_view.rs: a_mark_entry_is_no_command | covered | pass | 11 |
| Ctrl+F opens the view | crates/mu-tui/tests/search_view.rs: ctrl_f_opens_the_view | covered | pass | 11 |
| The command gives the text | crates/mu-tui/tests/search_view.rs: the_command_gives_the_text | covered | pass | 11 |
| Another key opens the view | crates/mu-tui/tests/search_view.rs: another_key_opens_the_view | covered | pass | 11 |
| The list of commands opens the view | crates/mu-tui/tests/search_view.rs: the_list_of_commands_opens_the_view | covered | pass | 11 |
| The text of the editor stays | crates/mu-tui/tests/search_view.rs: the_text_of_the_editor_stays | covered | pass | 11 |
| No world in focus | crates/mu-tui/tests/search_view.rs: no_world_in_focus | covered | pass | 11 |
| An empty search text | crates/mu-tui/tests/search_view.rs: an_empty_search_text | covered | pass | 11 |
| A paste goes to the search text | crates/mu-tui/tests/search_view.rs: a_paste_goes_to_the_search_text | covered | pass | 11 |
| Three steps | crates/mu-tui/tests/search_view.rs: three_steps | covered | pass | 11 |
| The fourth step | crates/mu-tui/tests/search_view.rs: the_fourth_step | covered | pass | 11 |
| The place stays | crates/mu-tui/tests/search_view.rs: the_place_stays | covered | pass | 11 |
| The search text stays | crates/mu-tui/tests/search_view.rs: the_search_text_stays | covered | pass | 11 |
| Tab in the list of commands | crates/mu-tui/tests/search_view.rs: tab_in_the_list_of_commands | covered | pass | 11 |
| Older lines | crates/mu-tui/tests/search_view.rs: older_lines | covered | pass | 11 |
| Newer lines than the search | crates/mu-tui/tests/search_view.rs: newer_lines_than_the_search | covered | pass | 11 |
| Back to the newest line | crates/mu-tui/tests/search_view.rs: back_to_the_newest_line | covered | pass | 11 |
| Typed text does not reach the editor | crates/mu-tui/tests/search_view.rs: typed_text_does_not_reach_the_editor | covered | pass | 11 |
| Ctrl+F in the view | crates/mu-tui/tests/search_view.rs: ctrl_f_in_the_view | covered | pass | 11 |
| Above the editor | crates/mu-tui/tests/search_view.rs: above_the_editor | covered | pass | 11 |
| No room | crates/mu-tui/tests/search_view.rs: no_room | covered | pass | 11 |
| A resize closes the view | crates/mu-tui/tests/search_view.rs: a_resize_closes_the_view | covered | pass | 11 |
| The server is gone | crates/mu-tui/tests/search_view.rs: the_server_is_gone | covered | pass | 11 |
| Two lines wait | crates/mu-tui/tests/app.rs: top_row_counts_the_sends_that_wait | covered | pass | 11 |
| A typed line behind a paced send | crates/mu-tui/tests/send.rs: a_typed_line_behind_a_paced_send | covered | pass | 11 |
| The steps of a quote of two texts | crates/mu-tui/tests/send.rs: the_steps_of_a_quote_of_two_texts | covered | pass | 11 |
| A world that is not in focus | crates/mu-tui/tests/send.rs: a_world_that_is_not_in_focus | covered | pass | 11 |
| The edges of the prefix | crates/mu-cli/tests/world_config.rs: the_edges_of_the_prefix | covered | pass | 11 |
| The edges of the numbers | crates/mu-cli/tests/world_config.rs: the_edges_of_the_numbers | covered | pass | 11 |
| A field that the table does not have | crates/mu-cli/tests/world_config.rs: a_field_that_the_table_does_not_have | covered | pass | 11 |
| The edges of an entry | crates/mu-cli/tests/world_config.rs: the_edges_of_an_entry | covered | pass | 11 |
| The edges of the table | crates/mu-cli/tests/world_config.rs: the_edges_of_the_table | covered | pass | 11 |
| A bad exclude pattern | crates/mu-cli/tests/world_config.rs: a_bad_exclude_pattern | covered | pass | 11 |
| The edges of the list | crates/mu-cli/tests/world_config.rs: the_edges_of_the_list | covered | pass | 11 |
| A game with its own escape | crates/mu-cli/tests/world_config.rs: a_game_with_its_own_escape | covered | pass | 11 |
| A character turns the groups off | crates/mu-cli/tests/world_config.rs: a_character_turns_the_groups_off | covered | pass | 11 |
| The defaults of quote | crates/mu-cli/tests/world_config.rs: the_defaults_of_quote | covered | pass | 11 |
| The values of tinymux | crates/mu-cli/tests/world_config.rs: the_values_of_tinymux | covered | pass | 11 |
| The family of tinymux | crates/mu-cli/tests/world_config.rs: the_family_of_tinymux | covered | pass | 11 |
| A type with no quote value | crates/mu-cli/tests/world_config.rs: a_type_with_no_quote_value | covered | pass | 11 |
| A built-in type sets no wait and no exclude pattern | crates/mu-core/tests/world_config.rs: a_built_in_type_sets_no_wait_and_no_exclude_pattern | covered | pass | 11 |
| Each built-in type reads as quirks | crates/mu-core/tests/world_config.rs: built_in_types_hold_only_quirks_rules_and_scripts | covered | pass | 11 |
| A global preference is not hidden by a type | crates/mu-cli/tests/world_config.rs: global_preference_is_not_hidden_by_a_type | covered | pass | 11 |
| A user type with a built-in name | crates/mu-cli/tests/world_config.rs: user_type_with_a_built_in_name | covered | pass | 11 |
| A built-in type that extends another | crates/mu-cli/tests/world_config.rs: built_in_type_that_extends_another | covered | pass | 11 |
| A built-in type extends only a built-in type | crates/mu-core/tests/world_config.rs: built_in_type_extends_only_a_built_in_type | covered | pass | 11 |
| A world of the type tinymux | crates/mu-cli/tests/worlds.rs: a_world_of_the_type_tinymux | covered | pass | 11 |
| A world with no quote table | crates/mu-cli/tests/worlds.rs: a_world_with_no_quote_table | covered | pass | 11 |
| A wait of zero | crates/mu-cli/tests/worlds.rs: a_wait_of_zero | covered | pass | 11 |
| New values after a reload | crates/mu-cli/tests/world_reload.rs: new_values_after_a_reload | covered | pass | 11 |
| A client learns the new prefix | crates/mu-cli/tests/world_reload.rs: a_client_learns_the_new_prefix | covered | pass | 11 |
| The global layer sets a prefix | crates/mu-cli/tests/worlds.rs: the_global_layer_sets_a_prefix | covered | pass | 11 |
| No configuration directory | crates/mu-cli/tests/worlds.rs: no_configuration_directory | covered | pass | 11 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(world_config)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli -p mu-core --locked -E 'binary(world_config)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli -p mu-core --locked -E 'binary(worlds) | binary(world_reload) | test(a_change_of_each_quote_field_is_live)'` (round 11)
- exit 0: `mise run test:games` (round 11)
- exit 0: `mise run docs:check` (round 11)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(journal)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli -p mu-core --locked -E 'binary(search) | test(a_call_that_passes_the_limit) | test(a_slow_pattern_is_off_for_the_rest_of_the_call)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(paced)'` (round 11)
- exit 0: `cargo nextest run -p mu-model -p mu-tui --locked -E 'binary(paced) | binary(texts) | binary(keymap)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(quote)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(search) | binary(changes)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui -p mu-cli --locked -E 'binary(search_view) | binary(client) | binary(keymap)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'binary(search_view) | binary(app) | binary(keymap)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui -p mu-cli --locked -E 'binary(search_view) | binary(config_store) | binary(history_search)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'binary(search_view)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'binary(send)'` (round 11)
- exit 0: `mise run lint:change-note` (round 11)
- exit 0: `mise run check && mise run docs:check && openspec validate quote-log --strict` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_part_shows_with_its_source)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_with_a_color)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_with_another_stream)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_with_the_stream_main_and_another_stream)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_drops_a_line)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_sees_only_the_first_kib)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_that_backtracks_too_much)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_that_comes_after_the_line)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_request_with_no_field)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_search_through_dropped_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_world_that_the_configuration_no_longer_has)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=each_world_has_its_own_patterns)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_kinds_with_the_field)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_query_still_applies)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_bad_exclude_pattern)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_character_turns_the_groups_off)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_field_that_the_table_does_not_have)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_game_with_its_own_escape)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_type_with_no_quote_value)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=built_in_type_that_extends_another)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=global_preference_is_not_hidden_by_a_type)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_defaults_of_quote)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_an_entry)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_list)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_numbers)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_prefix)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_table)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_family_of_tinymux)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_values_of_tinymux)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=user_type_with_a_built_in_name)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_client_learns_the_new_prefix)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=new_values_after_a_reload)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_wait_of_zero)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_world_of_the_type_tinymux)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_world_with_no_quote_table)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=no_configuration_directory)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_global_layer_sets_a_prefix)'` (round 11)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_match_outside_the_lock$/)'` (round 11)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_call_that_passes_the_limit$/)'` (round 11)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_slow_pattern_is_off_for_the_rest_of_the_call$/)'` (round 11)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=a_built_in_type_sets_no_wait_and_no_exclude_pattern)'` (round 11)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=built_in_type_extends_only_a_built_in_type)'` (round 11)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=built_in_types_hold_only_quirks_rules_and_scripts)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)a_call_for_the_ic_lines_sets_ic_and_names_no_kind$/)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)a_paced_wait_gives_its_input_after_its_time$/)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_change_for_each_step)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_command_during_a_paced_send)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_second_paced_send_to_the_same_world)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_stop_between_two_texts)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_stop_with_a_text_at_the_server)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_text_that_starts_with_a_slash)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_typed_line_during_a_paced_send)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_typed_text_with_no_answer)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_world_that_is_down)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_world_that_the_core_does_not_have)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=another_world)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=no_answer_in_time)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=no_paced_send)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=no_wait)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_edges_of_the_count)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_edges_of_the_wait)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_focus_moves)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_history)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_last_text)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_paced_send_of_another_world_goes_on)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_second_of_three_texts)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_server_refuses_the_second_text)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_server_stops)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_stream_ends_with_a_text_at_the_server)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_wait_after_the_answer)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_character_with_no_key)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_line_of_another_world)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_long_line_between_two_short_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_sent_line)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_size_limit_and_no_line_break)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_size_that_equals_the_limit)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_world_with_a_running_send)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_world_with_no_quote_value)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_world_with_the_wait_0)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=an_empty_line_at_the_edge_of_a_group)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=an_empty_line_between_two_paragraphs)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=an_empty_line_inside_a_group_counts)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=an_escape_of_the_space)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=no_color)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=one_byte_over_the_limit)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=only_empty_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_count_of_the_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_escape_table)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_order_of_the_journal)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_plan_of_a_quote)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_prefix)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_size_counts_bytes_after_the_escape)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_texts_go_with_the_wait_of_the_world)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=three_lines_and_an_empty_line)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=two_groups)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_closed_view_drops_the_find)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_for_the_ic_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_in_two_calls)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_that_fails)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_that_gives_a_held_line)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_that_gives_a_line_far_away)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_that_gives_no_line)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_toward_newer_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_toward_older_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_with_an_empty_search_text)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_with_no_event)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_search_for_kinds_stays_as_it_was)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_world_that_does_not_show)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=an_empty_search_text)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=an_open_search)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=newer_lines_after_the_newest)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=older_ic_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=open_lines_with_no_find)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_call_of_a_search_for_ic_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_ic_lines_around_an_event)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_matched_characters_of_a_held_line)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_newest_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_newest_lines_of_a_world_that_does_not_show)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_next_page)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_order_of_the_journal)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_search_stays)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_sent_lines_around_an_event)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_server_is_gone)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_text_stays_for_new_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_two_calls)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=three_quick_finds)'` (round 11)
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=tinymux)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=each_default_chord_still_works)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_a_quote)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_the_help)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_stops_a_send)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=top_row_counts_the_sends_that_wait)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_leader_starts_arrange_mode)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_key_of_the_search_view_under_the_key_of_the_search)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_move_stops_at_each_end)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_move_with_no_match)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_page_and_the_ends_of_the_list)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_printable_key_types_its_character)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=another_key_moves_the_selection)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=ctrl_r_again_moves_up)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=the_key_of_the_search_wins_over_a_plain_letter)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=the_modal_table_wins_over_the_key_of_the_search)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=up_and_down)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_find_key_during_a_range)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_find_that_still_runs)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_kept_range)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_key_of_search_with_a_modal_key_under_it)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_key_of_the_panes_in_the_view)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_layer_sets_the_part)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_layer_that_binds_the_entry)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_line_of_two_rows)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_long_line_with_a_color)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_long_line_wraps)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_mark_and_its_removal)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_mark_entry_is_no_command)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_mark_far_from_the_selection)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_mark_key_in_an_open_range)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_mark_on_a_sent_line)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_marked_line_in_a_range)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_marked_row_and_the_selected_row)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_marked_row_that_is_selected)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_match_far_before_the_loaded_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_match_in_a_line_that_is_not_selected)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_modal_entry_is_no_command)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_move_clears_the_note)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_new_journal)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_new_line_does_not_come_into_the_view)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_new_search_starts_empty)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_new_view_has_no_mark)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_paste_goes_to_the_search_text)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_quote_of_two_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_in_the_ic_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_of_the_size_of_the_view)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_of_the_size_of_the_view_toward_newer_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_over_sent_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_past_1000_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_that_grows_and_shrinks)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_upward_and_downward_of_its_start)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_read_that_still_runs)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_resize_closes_the_view)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_typed_prefix_changes_the_counts)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_world_with_a_running_send)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_world_with_no_sent_line)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=above_the_editor)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=an_empty_prefix)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=an_empty_search_text)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=an_erased_search_text)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=another_key_for_the_kinds)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=another_key_for_the_mark)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=another_key_for_the_older_match)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=another_key_opens_the_view)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=another_kind_and_back)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=back_to_the_newest_line)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=backspace_keeps_the_selection)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=ctrl_a_with_the_built_in_keys)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=ctrl_f_in_the_view)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=ctrl_f_opens_the_view)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=ctrl_p_and_ctrl_n)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=down_and_up)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=each_character_moves_the_selection)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=enter_goes_to_the_older_match)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=enter_with_an_empty_search_text)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=esc_drops_an_open_range)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=esc_in_the_review_step)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=newer_lines_than_the_search)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_line_matches)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_marked_line)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_newer_match)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_older_match)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_room)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_selected_line)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_world_has_the_focus)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_world_in_focus)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=older_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=one_esc)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=one_line)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=tab_during_a_range)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=tab_in_the_list_of_commands)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_colors_of_the_game)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_command_gives_the_text)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_command_opens_the_view)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_date_follows_the_selection)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_find_keys_in_the_list_of_commands)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_fourth_step)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_keys_in_the_list_of_commands)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_keys_of_the_marks_in_the_review_step)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_limit_of_the_prefix)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_line_1001)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_lines_between_two_matches)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_list_of_commands_opens_the_view)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_marked_lines_in_the_order_of_the_journal)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_matched_characters)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_pane_stays)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_place_stays)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_prefix_of_the_world)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_prefix_stays_after_a_step_back)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_quote_command_gives_the_text)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_review_key_with_a_range_past_1000_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_search_text_stays)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_selected_line_matches)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_sent_lines_show_with_the_game_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_server_is_gone)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_text_of_the_editor_stays)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_time_of_a_line)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_world_and_the_kinds)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_world_leaves_the_list)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=three_steps)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=two_groups)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=typed_text_does_not_reach_the_editor)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=typed_text_during_a_range)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=typed_text_with_a_range_past_1000_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=up_and_down)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=a_typed_line_behind_a_paced_send)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=a_world_that_is_not_in_focus)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=the_steps_of_a_quote_of_two_texts)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_that_opens_before_the_answer_to_a_find)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_that_opens_before_the_answer_to_a_find_in_the_held_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_that_opens_before_the_answer_to_a_read)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_texts_that_did_not_go_yet)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_texts_after_a_stop_with_a_text_at_the_server)'` (round 11)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_marked_row_in_24_bit_color)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=newer_lines_after_an_answer_with_no_line)'` (round 11)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=newer_lines_after_a_failed_read_of_the_newest_lines)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_find_on_the_oldest_loaded_line)'` (round 11)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_find_key_with_no_search_text_during_a_range)'` (round 11)

## Dropped

None.

## Lens notes

- verify: The read checks of tasks 1.6, 2.3, 2.4, 3.3, 4.3 and 5.6 hold: configuration.md, journal-storage.md, server-and-clients.mdx, architecture/model.c4 and client.md each make their statement.
- verify: Read check of task 1.1: D8 of design.md states the facts of the three games and records the read of task 1.1. This review reads no documentation of TinyMUX, PennMUSH or RhostMUSH, so it judged only that D8 states the facts and holds no contradiction inside the repository.
- verify: Prior rows R-35, R-41 and R-46 are fixed at head: Around::take sets newer from the first answer with a line (crates/mu-model/src/state/search.rs:680), around_more turns a read of newer lines into a read of older lines until then (line 256), and newer_lines_after_an_answer_with_no_line and newer_lines_after_a_failed_read_of_the_newest_lines fail without each fix.
- verify: The unit test a_call_for_the_ic_lines_sets_ic_and_names_no_kind maps Ic, Game and All, not Sent. The mapping of Sent at crates/mu-model/src/calls.rs:390 is older than the change, and ic is false for it by the expression kinds == SearchKinds::Ic. Adding Sent to the array of that test would make the scenario 'The sent lines around an event' fully checked at the request.
- verify: unlisted-edge: a call of a find whose answer a newer find already dropped can fail. Searches::answered then clears the waits, so the newer find that waits never goes, and the client gets the reason. This matches the older rule of a_failure_while_a_newer_search_waits, and the requirement on a failed call allows it, since the next find of the client calls again.
- verify: D7 holds at head: draw_found in crates/mu-tui/src/view.rs draws the game styles, then modal-match on matched bytes, then modal-marked on a marked row, then modal-selected on top, each through Buffer::set_style, which adds to the cell.
- verify: Prior rows R-30, R-31 and R-38 of this requirement no longer hold: a_marked_row_in_24_bit_color tests the truecolor path, and it now waits for the answer line inside the frame of the view, which the view draws only after set_lines selected a line.
- verify: a_layer_sets_the_part gives the client the layer through a GetClientConfigResponse in place of clients/global.toml; the server side of a [theme] part is the generic path that the_part_shows_with_its_source and the older config_store tests run.
- verify: This batch grades the two requirements named 'The keys move the selection' (history-search and search-view) in one entry, as the earlier round did.
- verify: R-27 and R-32 hold no more: a_line_of_two_rows now draws at 80 by 24 and asserts 3 rows before Up, so the long line is wrapped and a move by row would select the long line.
- verify: a_key_of_the_search_view_under_the_key_of_the_search fails without the SEARCH_VIEW_ENTRIES check of update.rs:548: Ctrl+T is then bound to search-mark in the modal context, which does nothing in the history search, so `two` stays selected. ctrl_r_again_moves_up covers the same rule for the default Ctrl+R = search-range.
- verify: unlisted-edge: PageUp and PageDown in the search view move by page_step(rows) lines, not rows, so with wrapped lines a page can move past the rows that show. The requirement says the move entries move as in the entry view, where each entry is one row, so no wrong result is stated.
- verify: The test the_default_sequences_follow_the_leader of crates/mu-tui/tests/keymap.rs compares the bound sequences with Keymap::DEFAULT_SEQUENCES itself, so it checks that the keymap binds exactly that constant, not its content. The content was checked by a read: the 16 entries of keymap.rs:604-621 are exactly the list of the requirement.
- verify: D7 holds for this requirement: the modal keymap at head (keymap.rs:500-531) has no Ctrl+A, quote is an own entry of group Scroll (registry.rs:409-419), and send-stop is a shared entry of group Worlds (registry.rs:443).
- verify: unlisted-edge: Core::quote counts the given lines against the limit of 1000 before it drops a repeated sequence number (crates/mu-model/src/quote.rs:156 before :169), so 1001 given lines with one repeat are refused though the quote would hold 1000 lines. The terminal client gives the marks from a map, so it never repeats a line.
- verify: The scenarios of 'A quote says its counts before it goes' give the same prefix as the world has, so crates/mu-model/tests/quote.rs alone cannot tell the prefix of the world from the given prefix. The terminal test the_prefix_of_the_world of crates/mu-tui/tests/search_view.rs asks the real core for a plan with an empty prefix (crates/mu-tui/src/update.rs:720) and asserts the prefix '@emit ' of the world, so a plan that echoed the given prefix fails there.
- verify: The test a_world_with_a_running_send keeps the first paced text at the server, so either check of paced_refusal refuses the quote. The behaviour under test here is that Core::quote returns the result of send_paced (crates/mu-model/src/texts.rs:94), and a quote that ignored that result fails the test. The separate masking of the check of a running paced send belongs to the paced-send batch (R-39).
- verify: a_line_with_another_stream and a_request_with_no_field rely on send_text returning after the sent line is in the journal. SendResponse carries the seq of its event, so the line is journaled before the reply, and the test is not racy.
- verify: a_pattern_that_comes_after_the_line waits for SETTINGS_APPLIED. Session::apply_open calls publish() before on_replace records that event (crates/mu-core/src/session.rs:1050 and 1019), and Portal::exclude reads the published value, so the wait proves the state that the search needs.
- verify: The scenario 'A pattern that backtracks too much' gives the second pattern no line to judge after the failure on the 40-letter line, so the rule 'go on with the next pattern' for the same line rests on the code (the loop continues when judge gives None at crates/mu-core/src/rules.rs:852) and not on this test. The scenario's THEN is asserted.
- verify: Batch 6 reads no read check of tasks.md: batch 1 owns them.
- verify: The live test builds each quote text with its own helper quote_text (prefix, per-character escape, LF join) from the resolved Quote of the built-in type, not with the quote function of mu-model. The requirements ask only for the text that the quote values give, so this is no finding.
- verify: The session turns each LF of a send into the line_break %r (crates/mu-core/src/session.rs:1935), so the game gets exactly max_bytes bytes: 6 bytes of prefix, 41 lines of 70 letters with %r, and a last line of 42 characters, 3000 bytes in all.
- verify: D8 holds at head: tinymux.toml sets prefix '@emit ', max_bytes 3000 and the 12 escape keys, and pennmush.toml and rhostmush.toml only extend tinymux. The Games workflow runs the live test for a change under crates/mu-core/src/world/types/**, as D11 says.
- verify: Run 145 (cargo nextest ... live_games --run-ignored only -E 'test(=tinymux)') and run 4 (mise run test:games) both exited 0.
- verify: Waits of quote_groups read the journal subscription from Seq(1) in order and filter by seq after the input event, so no event is lost to a race. The second line of the first group is the next Line after the first one; the only other source of output at that time is the anti-idle line @@, which the same test proves gets no answer. No unproven-wait finding.
- verify: The 30 s limit of 'No answer in time' is older code of the driver (CALL_LIMIT in calls.rs). The test no_answer_in_time feeds the answer that the driver gives at that limit, so it proves the reaction of the core and not the timer.
- verify: The 999 ms and 1000 ms parts of 'The wait after the answer' rest on two tests: the core gives Effect::PacedWait with 1000 ms at the answer (paced.rs), and the unit test a_paced_wait_gives_its_input_after_its_time runs the timer with paused time and asserts an elapsed time of exactly 1000 ms.
- verify: a_change_for_each_step would also see a Worlds change from the unsent count alone. The content of the paced part is proved by the_second_of_three_texts and the_last_text, so the scenario holds.
- verify: Invariants I4, I5, I6, I7 and I14 have their Enforced paths and their tests at head: I14 is now enforced in texts.rs (paced_refusal and send_text), as design.md says.
- verify: Prior rows R-3, R-16, R-21, R-29, R-39 and R-42 of this batch are fixed at head: a_second_paced_send_to_the_same_world now has the server take `one` first, so only the check of a running paced send refuses the second start.
- verify: The default key Ctrl+A of search-worlds: ctrl_a_with_the_built_in_keys passes whether or not Ctrl+A is bound to search-worlds, because the entry does nothing. The rule that the modal context binds no key to it is held by the_guide_lists_every_default_key in crates/mu-tui/tests/keymap.rs together with the guide table, so no finding.
- verify: enter_with_an_empty_search_text would still pass with the empty-text guard of SearchView::find removed (the core guard makes no call, and the bottom row would show `searching`, which has no `match`). a_find_key_with_no_search_text_during_a_range fails without that guard, so the rule has a test.
- verify: The IC filter of the test journal in crates/mu-tui/tests/search_view.rs answers by the kinds that the client sends, so the_command_opens_the_view fails if quote opens with other kinds. The exclude patterns and streams of the server are tested in other batches.
- verify: Batch 10 reads no read check of tasks.md; batch 1 owns them. Each task of apply.json is done, so no open-task finding.
- verify: Each test of this batch runs the model synchronously through the serve helper of crates/mu-tui/tests/search_view.rs, so no wait of this batch needs a proof.
- verify: The spec gives two rules for an empty search text with an open range and Enter, Ctrl+P or Ctrl+N: 'With an empty search text, these entries SHALL do nothing' and 'WHEN the user runs search-older, search-newer or modal-run while a range is open, the client SHALL do the same'. SearchView::find (search_view.rs:638) follows the first, and a_find_key_with_no_search_text_during_a_range asserts that the range stays open. The grade reads the specific rule as the one that wins; the spec could say so in the range requirement.
- verify: unlisted-edge: a find asked before a range opens lands after it, and the range with the marks gives more than 1000 lines. set_lines (search_view.rs:718) then shows the warning and drops the range, though no scenario and no line of Not covered says what happens to that range.
- verify: The fixed rows R-25, R-34 and R-36 are gone: the_keys_of_the_marks_in_the_review_step now asserts the rows, the selection and the draw after Esc, and a_mark_key_in_an_open_range asserts the count after Down. R-40 is gone: find checks the empty text before keep_range.
- verify: Batch 11 is not batch 1, so it reads no read check of tasks.md. apply.json lists each of the 24 tasks as done, so no open-task finding.
- verify: The defects of prior rows R-37 and R-45 are gone: SearchView::set_lines (crates/mu-tui/src/search_view.rs:758-762) now asks for older lines when a find or new lines bring the selection to the oldest held line, and a_find_on_the_oldest_loaded_line fails without that ask.
- verify: unlisted-edge: a find that lands on a line the view does not hold, or a change of the kinds, makes the core drop the held lines (Around::open) before the read of the new lines. If that read then fails, the view shows the warning with no line and no selection, not the lines it showed before the find. At the moment of the failure the view shows only `loading`, so the sentence of 'A failed search says so' holds literally. Neither a scenario nor '## Not covered' of design.md names this order.
- verify: The default binding of Ctrl+Enter to search-quote (crates/mu-tui/src/keymap.rs:524-527) has no test. The sentence of 'The marks have modal entries' states it, but no scenario of that requirement names it, so the grade stays MET.
- verify: ctrl_f_in_the_view would still pass without the rule at crates/mu-tui/src/update.rs:552, because the built-in modal keymap has no Ctrl+F and no plain `f` to fall back to. a_key_of_search_with_a_modal_key_under_it (Alt+Up, with Up as the fallback) fails without that rule, so the sentence has a test.
- verify: Task 5.5 asks that each test of crates/mu-tui/tests/send.rs set its wait in global.toml. The tests set wait_ms 500 through the QuoteValues of the ListWorlds message (send.rs:79), which is the value the client reads from the server. The path from global.toml to ListWorlds has its own tests in crates/mu-cli/tests/worlds.rs, so this changes no grade.
- verify: The tests of send.rs run each step synchronously through support::update and draw the top row with a TestBackend, so they rely on no wait.
- verify: Batch 13 reads no read check of tasks.md; batch 1 owns them.
- verify: The sentence part that a later layer replaces the whole list quote.exclude holds by the generic figment merge of merge.rs, which replaces an array, as it does for names.patterns. No scenario of this batch tests the replacement of exclude, and the spec names none, so it lowers no grade.
- verify: Each quote error of the exclude list names quote.exclude[<n>], which holds the text quote.exclude that the scenarios ask for.
- verify: Batch 14 grades three requirements of specs/world-sessions/spec.md. Not batch 1, so no read checks were read.
- verify: The part 'The reply SHALL NOT carry quote.exclude' holds by structure: QuoteValues in portal.proto has no exclude field, and convert::quote_values leaves the patterns out.
- verify: The part of 'A reload applies the quote values of a changed world' on quote.exclude alone is tested by a_pattern_that_comes_after_the_line in crates/mu-cli/tests/search.rs, which waits for the SETTINGS_APPLIED event that on_replace records after apply_live and publish.
- verify: The waits of new_values_after_a_reload and a_client_learns_the_new_prefix hold: for a world that is already listed, Portal::add only calls entry.take and bumps no list change, so the only router.changed() after the reload is the one in Session::publish, after the new quote is published. WatchConfig emits on a client part change only when its store hash changes, and that hash covers only clients/ and world-file notices.
- verify: unlisted-edge: a reload that changes the table quote of global.toml does not reach a fake world, which takes global_quote only at the start, as it takes the global rules and scripts (D3). No scenario covers a reload for a fake world, and Not covered does not list it.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The paced send is a state of the core"],"When the stream ends, `Sends::lost` gives back each text that waited. The core drops the text of the paced send from that list"] | resolved | resolved in round 3 from fixed 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | pap-1: D5 says the paced text is in the list that Sends::lost gives at the end of the stream. But lost keeps the send that is with the server, so after D5 ends the paced send, the later refusal of that text goes into the editor.; ped-1: I6 breaks when the stream ends while a text of the paced send is with the server. Sends::lost keeps the released send, so the text that D5 drops from the lost list is never in that list. D5 ends the paced send at the end of the stream. The later refusal of that text then goes through on_answer and give_back, so the text returns to the editor. The planned scenario 'The server stops' has no text with the server, so no test reaches this case. |
| R-2 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Reuse"],"The filter of the IC lines follows the kinds filter of `Journal::search` in `crates/mu-core/src/journal.rs` and `crates/mu-core/src/journal/file.rs`"] | resolved | resolved in round 3 from fixed 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | Reuse says the IC filter follows the kinds filter, which SearchRequest::takes applies after each examined row. D1 instead puts streams = 'main' into the SQL of FileJournal. There the LIMIT counts only the rows that pass, so the rows of pages and channels are read with no bound while the lock is held. |
| R-3 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-client/src/sends.rs",122] | resolved | resolved in round 3 from fixed 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  | severity? blocker 0.68 | Core::send_paced does not refuse a world whose typed texts are still in Sends, so the first paced text can queue behind a typed text. If the server refuses that typed text, Sends gives back the refused text and each text queued behind it, the paced text included. on_answer sends those texts back to the client, which breaks I6. The paced send never gets an answer for its own id, so it never ends, and its kept typed texts never go, which breaks I7. D5 handles only an answer to the id of the paced text, and no task tests this order. |
| R-4 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["tasks.md","2. The IC lines"],"with `ic` and 32 exclude patterns that match no line, with a release build"] | resolved | resolved in round 3 from fixed 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | Task 2.3 checks that one call holds the journal lock for at most 100 ms, but it measures only patterns that match no line, which is the cheap middle of the range. The filter runs inside the journal read with no time limit. One match can run up to 1,000,000 backtracks, and a call can examine 20,000 rows with 32 patterns each, so the worst case is a pattern at the backtrack limit on every row. That case is not measured. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Requirement: A quote group of the size limit comes back whole"],"send one text of a quote whose size is the `max_bytes` of the built-in type `tinymux`"] | resolved | resolved in round 3 from fixed 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | The requirement asks for a live group whose size is max_bytes, but the scenario only fills a group with 70-letter lines 'up to' the limit. Each line costs 70 letters plus 2 bytes of %r, so with the prefix of 6 bytes, 41 lines give 2956 bytes and 42 lines go over 3000. The group then stays about 44 bytes under the limit, and a game that cuts below 3000 bytes still passes. |
| R-6 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D3: The table `quote` and its way to the client"],"A client that gets no message, from a server of before this change, uses an empty prefix, no escape, `max_bytes` 0 and a wait of 1000 ms."] | resolved | resolved in round 3 from fixed 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | A configured `quote.wait_ms = 0` must reach the client as 0, but the default of a missing message is 1000. A convert in crates/mu-model/src/convert.rs that reads 0 as unset still passes every planned test. The tests of ListWorlds and of the plan use only the waits 500 and 1000, and 'No wait' calls send_paced directly. |
| R-7 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-config/spec.md","Requirement: The escape table of a quote"],"A value SHALL be a text of 1 to 8 characters with no control character."] | resolved | resolved in round 3 from fixed 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | The rule that an escape value holds no control character has no test. The scenario 'The edges of an entry' tests a control character only as a key, so a parse that skips the value check passes task 1.2. |
| R-8 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/search-view/spec.md","Requirement: A quote holds at most 1000 marked lines"],"IF a run of `search-mark`, a second `search-range` or `search-quote` gives more than 1000 marked lines, THEN it SHALL do nothing"] | resolved | resolved in round 3 from fixed 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | The 1000-line limit of the marks is tested only for search-mark. No test keeps a range, or runs search-quote with an open range, that would make more than 1000 marks. So the rules that the run then does nothing and that the range stays open are unproven. |
| R-9 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/line-search/spec.md","Requirement: The exclude patterns of a world drop its lines"],"It SHALL give the pattern only the first `match_kib` KiB of that text, as a line rule gets it."] | resolved | resolved in round 3 from fixed 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | No test checks the match_kib cut of the exclude patterns. Each planned line is short, so a filter that matches the whole text, or one that leaves out `cut`, passes task 2.2. |
| R-10 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"The lines of the texts of a quote, with the escape undone, are the given lines that are not blank, each one time"] | resolved | resolved in round 3 from fixed 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | I2 does not match the spec. It says that the texts hold only the given lines that are not blank, but the requirement keeps a blank line inside a group. A property test written from I2 then either fails on correct output or is loosened until it no longer checks where blank lines go. 'With the escape undone' also has more than one answer for an escape table that does not invert, such as `a` to `b`, and the planned generator does not exclude such tables. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["tasks.md","1. The quote values of a world"],"Let the schema of a built-in type in `crates/mu-core/src/world/builtin.rs` take `quote.prefix`, `quote.escape` and `quote.max_bytes`"] | resolved | resolved in round 3 from fixed 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  | severity? should-fix 0.63 | The schema of a built-in type is the struct Quirks in layer.rs, not builtin.rs. Task 1.3 and Reuse send the author to the wrong file. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D3: The table `quote` and its way to the client"],"`crates/mu-core/src/world/parse.rs`, `merge.rs` and `resolve.rs` get the table `quote` with its five fields"] | resolved | resolved in round 3 from fixed 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | D3 puts the table quote and its limits into parse.rs. But parse.rs holds only the generic parse. The fields of a layer are in LayerFile of layer.rs, and the limits are in check.rs. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["artifact",["tasks.md","4. The rules of a quote"],"Read the quote values of each world from `ListWorlds` in `crates/mu-model/src/convert.rs`"] | resolved | resolved in round 3 from fixed 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | crates/mu-model/src/convert.rs converts the SGR codes of game text and reads no world of ListWorlds. Task 4.1 and Reuse name it as the place that reads the quote values. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D5: The paced send is a state of the core"],"`send-stop` is a command of the core in `crates/mu-model/src/commands.rs`, in the group `Worlds`."] | resolved | resolved in round 3 from fixed 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  | severity? blocker 0.75 | D5 puts send-stop into the group Worlds in commands.rs. But commands.rs has no groups. The group of a shared entry is set by shared() in the registry of mu-tui, and task 3.2 does not name that file. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-client/src/sends.rs",386] | resolved | resolved in round 3 from fixed 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | I6 and I7 cover an unbounded set of orders: answers, refusals, typed texts, send-stop, the end of the stream and late waits. One example test for each way a send ends missed the orders of ped-1 and ped-2. Sends already has a proptest state machine of this kind. |
| R-16 | 3 | 5 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/paced-send/spec.md","Requirement: The entry send-stop ends the paced send of the world in focus"],"the core SHALL end the paced send of the world in focus and drop the texts that did not go to the server"] | resolved | resolved in round 5 from fixed bf8245127df8b8123505be896134125b7c69261b | 3 |  |  | D5 lets a paced send start while typed texts of the world are in Sends, so its first text waits in Sends behind them. D5 counts a text given to Sends as the text with the server, and send-stop then waits for its answer. Sends has no way to take a waiting send out, so after send-stop that text is still released and goes to the game, and the notice counts it as sent. The requirement asks send-stop to drop each text that did not go to the server. No scenario covers a stop in this order. |
| R-17 | 3 | 5 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D3: The table `quote` and its way to the client"],"counts a difference of each of the five fields of `quote` as a live change"] | resolved | resolved in round 5 from fixed bf8245127df8b8123505be896134125b7c69261b | 3 |  | severity? blocker 0.65 | ResolvedWorld::changes_from must count a change of each of the five quote fields as live. The planned reload tests change only prefix (task 1.4) and exclude (task 2.2). The repository compares compiled patterns with a hand-written PartialEq, as Names does. A quote equality or changes_from that leaves out escape, max_bytes or wait_ms would pass every planned test. A reload that changes only the wait would then never reach the portal or the client. |
| R-18 | 3 | 5 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/world-config/spec.md","Requirement: The escape table of a quote"],"A value SHALL be a text of 1 to 8 characters with no control character."] | resolved | resolved in round 5 from fixed bf8245127df8b8123505be896134125b7c69261b | 3 |  |  | The value of an escape entry is limited to 1 to 8 characters, but each planned value is ASCII, so the test cannot tell a count of characters from a count of bytes. A check that uses str::len would pass task 1.2. It would then refuse a good value of 5 to 8 non-ASCII characters. The prefix and the key each have a test with `é`, but the value has none. |
| R-19 | 3 | 5 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I3: The plan of a quote and the quote itself give the same count of texts for the same lines and the same prefix."] | resolved | resolved in round 5 from fixed bf8245127df8b8123505be896134125b7c69261b | 3 |  |  | The requirement makes both counts of the plan, the lines and the texts, equal to those of the quote. The property test of I3 compares only the count of texts. The planned example cases never keep a blank line inside a group. One example is "The plan of a quote", where a count of the non-blank given lines also gives 3. A plan that leaves out a kept inner blank line, or that counts the given lines, would pass. The review step would then show a line count that differs from the lines the quote sends. |
| R-20 | 3 | 5 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/search-view/spec.md","Requirement: A quote holds at most 1000 marked lines"],"WHILE a range is open, the view SHALL ask for more lines only while the range holds at most 900 lines, so that no line of the range leaves the view."] | resolved | resolved in round 5 from fixed bf8245127df8b8123505be896134125b7c69261b | 3 |  |  | The 900-line guard that keeps an open range inside the held lines has a test only for the older direction (Home). Around drops lines in two separate code paths. A read of newer lines drops the oldest held lines, which are the lines of a range that grows downward. A guard that only the older read checks would pass "A range of the size of the view". A range that grows with End would then lose its oldest lines. |
| R-21 | 3 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["specs/paced-send/spec.md","Requirement: A paced send needs a connected world"],"IF the world of a paced send is not in the state `connected`, or the core does not have that world, THEN the core SHALL NOT start the paced send"] | resolved | resolved in round 5 from fixed bf8245127df8b8123505be896134125b7c69261b | 3 |  |  | Core::send_paced must refuse a world that the core does not have, with a warning that names the world. The only planned scenario of the requirement uses a world that the core has, in the state disconnected. So the null case of the world lookup has no test, and a guard that checks only the state of a known world passes task 3.1. |
| R-22 | 3 | 5 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I11: A call of `search_dropping` examines one line or more, and the next call starts after the last line that this call judged, so a search always moves on and skips no line."] | resolved | resolved in round 5 from fixed bf8245127df8b8123505be896134125b7c69261b | 3 |  |  | I11 says that search_dropping always moves on and skips no line. The domain is unbounded: drop sets, stop points, page limits, steps, and the three starts. It has only example tests. The one test of a stop, named for I11, reads forward from the oldest line, but the view reads with Newest and Before. Next-place errors that occur in one direction only, or only at a stop in the middle of a journal answer, would get through. |
| R-23 | 3 | 5 | suggestion | in-change |  | ["artifact",["specs/line-quote/spec.md","Requirement: With no groups each line is one text"],"the core SHALL make one text for each line that holds a character other than white space"] | resolved | resolved in round 5 from fixed bf8245127df8b8123505be896134125b7c69261b | 3 |  | severity? should-fix 0.75 | An escape key can be a white-space character, such as `" " = "%b"`, which keeps runs of spaces on a MUSH. The spec judges whether a line is blank and gives no order. D4 escapes in step 3 and judges blankness in steps 4 to 6. With such a key, a line of spaces is non-blank after the escape and goes as a text, and a group can start or end with it. Neither ## Not covered nor a scenario settles this. |
| R-24 | 3 | 5 | suggestion | in-change |  | ["artifact",["design.md","D2: The exclude patterns come from the configuration of the server at the call"],"The drop test runs each match through the guard of the line rules in `crates/mu-core/src/rules.rs`."] | resolved | resolved in round 5 from fixed bf8245127df8b8123505be896134125b7c69261b | 3 |  | severity? should-fix 0.75 | D2 has the mu-server handler run exclude matches through Watch, MatchGuard and cut, but these are pub(crate) in mu-core. The design names no widened visibility or mu-core home for the drop test. |
| R-25 | 5 | 6 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/search_view.rs",1940] | resolved | resolved in round 6 from fixed 7abe7b10c0fd371340c6e173aef3e8a594e2453c | 5 |  | severity? should-fix 0.69 | The test the_keys_of_the_marks_in_the_review_step still passes when the in_review guards of mark, range, next_kinds and find are removed. The review step draws its rows from the copies of the marks taken at its start, its top row from the cached plan, and an empty bottom row. So a search-mark that drops the mark of `one`, a search-range that opens a range, or a search-kinds that changes the kinds behind the review step draws the same buffer. The changed marks or kinds show only after Esc or in the quote that Enter sends, and the test checks neither. |
| R-26 | 5 | 6 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/world_reload.rs",266] | resolved | resolved in round 6 from fixed 7abe7b10c0fd371340c6e173aef3e8a594e2453c | 5 |  | severity? should-fix 0.67 | new_values_after_a_reload reads ListWorlds as soon as `mu config reload` exits. That exit does not prove that the session of alpha/aria has published its new quote values. The reload path only puts a Replace request on the session's unbounded channel (Entry::take) and returns. The session task applies it later, in on_replace, then take_pending, then publish. ListWorlds reads `published` (Portal::quote). Here is an order in which the test fails with correct code: the server answers the reload, the CLI exits, and the test's ListWorlds call is served before the session task polls its queue. The reply then still holds `say `. The older test the_name_commands_of_an_open_session in the same file waits for a list change before it reads ListWorlds for this reason. |
| R-27 | 5 | 6 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/search_view.rs",988] | resolved | resolved in round 6 from fixed 7abe7b10c0fd371340c6e173aef3e8a594e2453c | 5 |  | severity? should-fix 0.68 | The test a_line_of_two_rows never draws the view after it opens, so the line of 100 letters has no wrap rows when Up runs. Shown::height gives 1 before the first wrap, and only the draw in view.rs wraps a line. The line is then one row, so a move by one row and a move by one line select the same line. A move that steps through the rows of a wrapped line still passes. The GIVEN of 'A line of two rows' (80 by 24, a line in 2 rows) is never set up. |
| R-28 | 5 | 6 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/search.rs",937] | resolved | resolved in round 6 from fixed 7abe7b10c0fd371340c6e173aef3e8a594e2453c | 5 |  | severity? should-fix 0.69 | a_pattern_that_comes_after_the_line calls SearchLines as soon as `mu config reload` returns. That proves only that the reload handler queued the new settings. The session task of alpha/aria publishes the new quote values later, in on_replace, and Portal::exclude reads that published value. Order of events in which the test fails with correct code: ReloadConfig calls Portal::add for the existing world, and entry.take sends Request::Replace on the channel of the session. The reply goes out and the CLI exits. The test sends SearchLines, and the handler reads published.quote while it still holds no pattern, before the session task runs on_replace. `<OOC> hi` is then kept, and `after == []` fails. |
| R-29 | 5 | 6 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I14: While a paced send of a world runs, `Sends` holds at most one text of that world"] | resolved | resolved in round 6 from fixed eb45ad0ef2e4ee4cc4f299c52602538e6c54e2a6 | 5 |  |  | I14 names crates/mu-model/src/state/paced.rs as its Enforced path, but paced.rs never reads Sends. The two checks that keep Sends at one paced text live in texts.rs: send_text keeps a typed text while a paced send runs (line 51), and paced_refusal refuses a start while Sends has a released text of the world (line 143). PacedSends::start leaves the check to its caller. |
| R-30 | 5 | 6 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/search_view.rs",1338] | resolved | resolved in round 6 from fixed 7abe7b10c0fd371340c6e173aef3e8a594e2453c | 5 |  |  | The scenario 'A marked row and the selected row' gives COLORTERM truecolor and asks for the foreground red 229, green 192, blue 123. Its test runs a model with no COLORTERM, so caps.truecolor is false, and it compares the cell with the nearest index of the 256-color table. If view.rs:277 passed false in place of truecolor, a truecolor terminal would draw the marked row in a 256-color index, and the test would still pass. |
| R-31 | 5 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A marked row of the search view has a style"] | resolved | resolved in round 6 from fixed 7abe7b10c0fd371340c6e173aef3e8a594e2453c | 5 |  |  | the requirement 'A marked row of the search view has a style' is PARTIAL: The code holds the whole sentence. But the scenario 'A marked row and the selected row' names a truecolor terminal and the color red 229, green 192, blue 123, and its only test runs with truecolor false and asserts the nearest 256-color index (ver-1). A draw that ignores truecolor for modal-marked passes that test. |
| R-32 | 5 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The keys move the selection"] | resolved | resolved in round 6 from fixed 7abe7b10c0fd371340c6e173aef3e8a594e2453c | 5 |  |  | the requirement 'The keys move the selection' is PARTIAL: This entry grades both requirements with this name. History search: the code and the tests hold for each scenario. Search view: the code moves the selection by one journal line, so the sentence holds. But the only test of 'A line of two rows' presses Up before any draw, so the line is not wrapped and fills one row. The test cannot fail for a move by row (ver-1). |
| R-33 | 5 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Enter in the review step sends the quote"] | resolved | resolved in round 7 from fixed 5fa61cc969d618ac27babacb1a60c38b4d6463f2 | 6 |  |  | the requirement 'Enter in the review step sends the quote' is PARTIAL: The code holds: send_quote gives the core the quote and closes the view only when the core took it, and mark, range, next_kinds, find and review return in the review step. But the only test of the scenario "The keys of the marks in the review step" passes with those guards removed, because the review step draws no state that they change (ver-1). So no test fails without the rule that these entries do nothing in the review step. |
| R-34 | 6 | 7 | blocker | in-change | false-test | ["path","crates/mu-tui/src/search_view.rs",412] | resolved | resolved in round 7 from fixed 5fa61cc969d618ac27babacb1a60c38b4d6463f2 | 6 |  |  | the_keys_of_the_marks_in_the_review_step still passes when the in_review guard of SearchView::review is removed. A second Alt+Enter in the review step then runs review again: it builds the same review lines from the marks, selects row 0 and gets the same plan synchronously in follow_search, so the draw is equal. It also overwrites `behind` with the review lines, so after Esc the view holds only the plain copies of `two` and `four`. The checks after Esc pass anyway: the kinds, the search text and the marks are unchanged, the selected row 0 is `two` because the oldest mark is also the selected line of the view, marked_rows draws `two` and `four`, and Up at row 0 marks nothing. No assertion reads the rows of the view after Esc, so the rule that search-quote does nothing in the review step has no test that fails without it. |
| R-35 | 8 | 9 | blocker | in-change | wrong-behaviour | ["path","crates/mu-model/src/state/search.rs",665] | resolved | resolved in round 9 from fixed 0f698300701a1bce7360f74b77e1b31a25d55f26 | 8 |  | severity? should-fix 0.67 | A read of the newest lines whose first answer holds no line but names a next place leaves Around.newer at 0. Only that first answer counts as the newest read, so the later answer with lines does not set newer. A read of newer lines then calls After(0), which gives the oldest lines of the world and appends them after the newest ones, out of the order of the journal. |
| R-36 | 8 | 9 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/search_view.rs",1484] | resolved | resolved in round 9 from fixed 1f80178cc0f97e06ae881b5656cecaea29e131c0 | 8 |  |  | a_mark_key_in_an_open_range still passes when the range guard of SearchView::mark is removed. Without the guard, Ctrl+T on t8 adds a mark to t8, but t8 is also in the open range t9..t8, and marked_count and is_marked count a line that is marked and in the range one time. So the bottom row still holds 2 marked and the marked rows are still t8 and t9. The rule that search-mark does nothing while a range is open has no test that fails without it. |
| R-37 | 8 | 9 | blocker | in-change | wrong-behaviour | ["artifact",["specs/search-view/spec.md","Requirement: The view reads older and newer lines from the journal"],"WHEN the selection reaches the oldest loaded line, and the journal holds older lines, the view SHALL load 100 more of them."] | resolved | resolved in round 9 from fixed 1f80178cc0f97e06ae881b5656cecaea29e131c0 | 8 |  | severity? should-fix 0.73 | The view reads older lines only when a move entry lands on the oldest held line. A find that selects a held line ends with no read, and set_lines asks for nothing. Example: the journal holds t1 to t300 of alpha/aria, and the view holds t201 to t300. The user types t201. The find gives t201, which the view holds, so it selects place 0 and loads no older lines, though t1 to t200 exist. The first Up then only starts the read and does not move the selection. The requirement says the view SHALL load 100 more lines when the selection reaches the oldest loaded line. |
| R-38 | 8 | 9 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",3779] | resolved | resolved in round 9 from fixed eef3f8c38ed6bb236acb32763254de45a9efff84 | 8 |  | severity? should-fix 0.70 | a_marked_row_in_24_bit_color sends Ctrl+T and Up as soon as the frame title 'Search: alpha/aria' shows. That title is drawn in the first frame after Ctrl+F, while the view still shows 'loading' and has no selected line, because Core::around_newest only puts a SearchLines call in the outbox. The page comes later through the changes of the driver, and follow_search gives it to the view with set_lines. Order in which the test fails with correct code: Ctrl+F opens the view, the loop draws the frame with the title and 'loading', the test sees the title and writes Ctrl+T and Up, the select of the loop takes these terminal events before the change with the page, SearchView::mark finds no selected line and returns, the page then arrives and selects the answer with no mark, and wait_cells times out. |
| R-39 | 8 | 9 | blocker | in-change | false-test | ["path","crates/mu-model/tests/paced.rs",157] | resolved | resolved in round 9 from fixed eef3f8c38ed6bb236acb32763254de45a9efff84 | 8 |  | severity? should-fix 0.65 | The test a_second_paced_send_to_the_same_world still passes when the check self.paced.runs(world) of paced_refusal is removed. The test starts the first paced send with the wait 0 and never answers `one`, so `one` is the released send of alpha/aria in Sends. The second check of the same line, sends().released(world).is_some(), then refuses the second start with the same warning `a send to alpha/aria still runs`. The check of a running paced send is needed only while the paced send waits between two texts, with no text at the server. Without it, PacedSends::start inserts a new Paced over the old one, and the texts that are left and the typed texts that it keeps are lost. The test of the quote, a_world_with_a_running_send in crates/mu-model/tests/quote.rs, has the same order (a text at the server), and the property test a_paced_send_loses_no_typed_text asserts no refusal and no warning, so no test fails deterministically without the check. |
| R-40 | 8 | 9 | blocker | in-change | unmet-requirement | ["path","crates/mu-tui/src/search_view.rs",638] | resolved | resolved in round 9 from fixed 1f80178cc0f97e06ae881b5656cecaea29e131c0 | 8 |  | severity? should-fix 0.64 | With an empty search text and an open range, Enter, Ctrl+P or Ctrl+N keeps the range as marks and closes it. SearchView::find calls keep_range before it checks the empty text. The requirement says that with an empty search text these entries do nothing. Example: the rows t1 to t9, a range opened at t9, the selection at t7 and no search text. Enter closes the range, so a later Up still shows 3 marked and not 4. The range requirement of another batch says that these entries keep an open range, so the spec gives two results for this input. D6 says the view keeps the range 'before it asks the core' for a find, and here no find is asked. |
| R-41 | 8 | 10 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The core opens the newest lines of a world"] | resolved | resolved in round 10 from fixed 9f2ad4453f444363526f0bb4c60e126310a7c134 | 9 |  |  | the requirement 'The core opens the newest lines of a world' is PARTIAL: The sentence says: 'These lines SHALL be the lines around a line of the core, and each rule of the lines around a line SHALL hold for them.' Input: around_newest of alpha/aria, a first answer with no event and next 60, then an answer with the events 50 to 1. Around.newer stays 0, so a read of newer lines calls After(0) in place of After(50), and the oldest lines of the world land after the newest ones (ver-1). The other parts hold: one call with no start and the limit 100, and no call for a world that does not show. |
| R-42 | 8 | 9 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A world has one paced send at a time"] | resolved | resolved in round 9 from fixed eef3f8c38ed6bb236acb32763254de45a9efff84 | 8 |  |  | the requirement 'A world has one paced send at a time' is PARTIAL: The code holds the sentence: paced_refusal refuses a world with a paced send or a released send, and a paced text never waits behind another text. But the only test of the scenario 'A second paced send to the same world' keeps the first paced text at the server, so the check of a released send refuses the second start by itself, and the test passes with the check of a running paced send removed (ver-1). |
| R-43 | 8 | 11 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The keys go to the next match"] | fixed | b135530a74b33d99b74b4b4af08a1966b72268ed | 11 |  |  | the requirement 'The keys go to the next match' is PARTIAL: The sentence 'With an empty search text, these entries SHALL do nothing.' does not hold for one input: an empty search text, an open range from t9 to t7, and Enter. SearchView::find runs keep_range before the check of the empty text, so the range closes and its lines get marks (ver-1). The finds with a text hold, and each scenario has a test that fails without its behavior. The range requirement of another batch asks for the opposite on this input, so the spec has to settle which rule wins. |
| R-44 | 8 | 9 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A key starts a range and keeps it"] | resolved | resolved in round 9 from fixed 1f80178cc0f97e06ae881b5656cecaea29e131c0 | 8 |  |  | the requirement 'A key starts a range and keeps it' is PARTIAL: The code holds the whole sentence: range() opens a range at the selected line or keeps it, range_lines leaves out sent lines, and mark() returns while a range is open. But the only test of the scenario 'A mark key in an open range' still passes when that guard is removed, because a line that is marked and in the range counts one time (ver-1). So no test fails without the rule that search-mark does nothing in an open range. |
| R-45 | 8 | 9 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The view reads older and newer lines from the journal"] | resolved | resolved in round 9 from fixed 1f80178cc0f97e06ae881b5656cecaea29e131c0 | 8 |  |  | the requirement 'The view reads older and newer lines from the journal' is PARTIAL: The sentence says: 'WHEN the selection reaches the oldest loaded line, and the journal holds older lines, the view SHALL load 100 more of them.' The view asks for older lines only in move_selection. With t1 to t300 in the journal and t201 to t300 held, typing t201 finds the held line t201 and selects place 0, and no read of t101 to t200 starts (ver-1). The three scenarios hold, and their tests assert them. |
| R-46 | 9 | 10 | blocker | in-change | wrong-behaviour | ["path","crates/mu-model/src/state/search.rs",673] | resolved | resolved in round 10 from fixed 9f2ad4453f444363526f0bb4c60e126310a7c134 | 9 |  | severity? should-fix 0.65 | The fix of R-35 sets Around.newer only when a line comes. So a read of the newest lines whose call fails before its first line still has newer 0. The failure keeps the state and allows a later ask for more. A read of newer lines then calls After(0) and gets the oldest lines of the world. Example: around_newest of alpha/aria, the first call fails, the client asks for newer lines and gets the events 1 to 100. It then asks for older lines, and older is still SearchFrom::Newest. The newest events, such as 201 to 300, are spliced before 1 to 100, so a page is not in the order of the journal. The same holds after an answer with no line and next 60 followed by a failed call (older Before(60)). The terminal client does not reach this, because it asks for newer lines only with a selected line. A client of the core can. |
| R-47 | 11 | 11 | blocker | in-change | unmet-requirement | ["path","crates/mu-tui/src/search_view.rs",638] | fixed | b135530a74b33d99b74b4b4af08a1966b72268ed | 11 |  | severity? should-fix 0.81 | A search text of only white space is not empty, and by text-match it matches each line, but SearchView::find treats it as empty and does nothing. Input: lines `one` and `two`, `two` selected, search text ` ` (one space), Enter. The requirement asks for `one` to be selected. The view keeps `two`, and makes no call. Searches::around_find of the core has the same trim check. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261219-111713.962.yaml | cd0f678eeadc72d12471cb89d93448d47b1fbc65 | sha256:d34bf512b9ff98e98137d9d3ea194183d49080a13a3f153c2c819fd25ae1b1e9 |
| .changes/unreleased/Changed-20261219-111713.970.yaml | 89908ccefc22370280a1d539bf2757b4cdc1a1fc | sha256:68a1026f2ffca8052c9e0147cd95a6fffa7f8f24c395cec637b8a1fb993d6364 |
| architecture/model.c4 | 3677d4c718743f95bb906dd950b9b518b08f05f2 | sha256:09a7ac0f33706faa70a5b0991c4cdf9701d423bdcb23747adf49014194138445 |
| crates/mu-cli/src/server.rs | 090af0bd1cfd281426ab6dff49262c78162fc6b8 | sha256:a6cc69eed4472fe8fc8982a5b840c20bd64f06c32417ae9ff9ea63bd80035155 |
| crates/mu-cli/src/world.rs | 3301f69e758178050336128277507bc0581f910d | sha256:c3c817476f76356d9bcb3ba529755a3a85d88a5e86657841b1c33c82fe8f970b |
| crates/mu-cli/tests/client.rs | f46357a8d3896a4d962bbc785c129d2d22a667be | sha256:fa8bbd1ad692d7a046b097577c34aaecd1699bb5b8d9e12ca925e459660a0395 |
| crates/mu-cli/tests/config_store.rs | 568b80f5ea9f720a17a6c2233ee90bd8394a76ed | sha256:6381aa41878c4749d4d64d2dda24428b481caa1580dc6b8f572e3a3aad6d2572 |
| crates/mu-cli/tests/search.rs | 0f3b517b3e6ce1d6834ea4c6131063e8be822526 | sha256:49537f0d06fed92c390f9269e1f1377bfdc74f59bb75443571b71a1a6e8d7c17 |
| crates/mu-cli/tests/world_config.rs | d53c94f58521a3738ce49dd98f39049142fea55a | sha256:80283e415e40adbfa7ad1a09cc41cdf42ba4ec94d6f556b00ac235e95da11d5c |
| crates/mu-cli/tests/world_reload.rs | 2b0688910f3dc699355bd3c0a335a1d8c12540cb | sha256:03d253724e2388cbfe17a54e42197424cec0bf8ec19883213285fdf4a768caa0 |
| crates/mu-cli/tests/worlds.rs | 4ce8ee388bca99685519b07307be541a5ffa4a47 | sha256:be6d35e17efa4658bb5e2e3f6f3a0a621c50064c943fd832a94da7f9a0e69a4c |
| crates/mu-config/src/entries.rs | 64eb8dd0bf7161697a9b5651c7639c5b0f046348 | sha256:30802dff1f0cdcb93581f2c707519dd413adcdf222c70e824fe7a0030cf0c266 |
| crates/mu-config/src/theme.rs | 1182116331b144feb4dcc8534b1e074d8c5b93b0 | sha256:13f16a51e08c55cfc819591673af056ba6fdbb1a115dfecab0ff9eab4aede455 |
| crates/mu-config/tests/theme.rs | 8dd4614baff993b40e50306c17c8b22769f5cb40 | sha256:adcbac901a442d22583566e9c78c8f4fbf1896398115360bca5fd9f521d97566 |
| crates/mu-core/examples/ic_search_cost.rs | 620fa6ca7da337ad828715a461c0a0ebb287a89a | sha256:c5935b6d70db5dbb75cc39e8a0703d87d683c858bf3c3a3c21015405ba166265 |
| crates/mu-core/src/journal.rs | 9de1e36408e0c0da49390f94db8890afeb09cd77 | sha256:330b532bd783f5b7ac96af6c7cb3ffcef27ea9c465027d3d79b63f36683d1422 |
| crates/mu-core/src/journal/contract.rs | 438fd7b7b476487be93e7b39cd1a831e343968b6 | sha256:865adffcbb5764ae87bfff1e7001c224cfad79e5b5f532b4df8be5bdba33b3de |
| crates/mu-core/src/lib.rs | 3a0964d3215f9405022ff683bd59f8219d5ae026 | sha256:e868d708761e9afee6fc3a6ccc16bf5f27995927d1bb73463a92ea1ef9c11979 |
| crates/mu-core/src/player_names.rs | 4baf4c288eeb7d860e03ff18b0509fb826f45db1 | sha256:1b390935f1c14c2eb8d8c2e6d76cc59fd25f727f0c70fdb23ebc549b5211cc4f |
| crates/mu-core/src/portal.rs | fea41cf15bf8cb237923287fe7d1f9a45aa6938c | sha256:21016cdcaa2f9a56d7eeaff1d6026a4e1186e01c53abc8b2864e959da659b355 |
| crates/mu-core/src/rules.rs | 6b2b2f3788eb07dfd6a43986e2f4af6d8bbba3c3 | sha256:61c740f7bca2b2e154da38884b5975d2449203b1cf733822d34b03452d78b93c |
| crates/mu-core/src/session.rs | 94e3c9d66ea923d7db03fc30601cc804e404aecd | sha256:78f479320911a2e55497e5b28a81644ce85ad03143bb9f5d6b2cdc8b07cb48fb |
| crates/mu-core/src/who.rs | 5c317c0f17d654fd983454af330a196bfaee8a2d | sha256:5249b7bd1b1ad85b2bffb78650359fd1a40bf45d6bf1b33bbb0d72b7b58a6aa7 |
| crates/mu-core/src/world/check.rs | 8032172ca36ab4b1a040f73821f027c9e7430d6a | sha256:2fb62809458c0b0ee650ff47e8cd7984ea59a1b70f59b59b7977549f7b52190a |
| crates/mu-core/src/world/layer.rs | 07f0f0ce8fceb0fc6ac8c7edc671a53d1d22845d | sha256:f821e18cb8d4605324216c41e431207658765f25126575b0f3c95834032993eb |
| crates/mu-core/src/world/mod.rs | 080a20342c813d2ce57a627dbeebba0a5abcc6a9 | sha256:f3d47bbfcd11f0782e1bd20b0b777909a6fa844463a0a0aa4d983cd684cb057e |
| crates/mu-core/src/world/quote.rs | fb78593c02db0d1a5360a91f478a1d4ce21b1b61 | sha256:b6a9386dd22f462036e3ec3fccf32151202164a63622247940f2a253e6376def |
| crates/mu-core/src/world/resolve.rs | 23f178f578b5ffe78666e23ae268868363b38980 | sha256:535e7c49868e4cbb0cea9332aa4d3ba3859242f458e332b808d7e9a3729542a2 |
| crates/mu-core/src/world/types/tinymux.toml | 27dd36672415d77e37cf457da59a993955718cf8 | sha256:8a2f0090e8db00260b58faa0175e07233765345cf1b35b747a425aaa2d4a8809 |
| crates/mu-core/tests/world_config.rs | ecb6c32105d97ad3716400f3204fbdb023edc032 | sha256:e0bf5712ea319c7b733bf1362b814d58a833e858c0433abc1707b4a96d2342db |
| crates/mu-model/src/calls.rs | 7c4c8e1e84d9d0e2fb245142ce75157a69979620 | sha256:3e7fb5682393114d6971d0c21ad9332c8e14b5672564b98495fe0a7e21ed1ff0 |
| crates/mu-model/src/commands.rs | ff1009383b3d429caf13d5c4ef49db566ec49c86 | sha256:2a93828fe0739dc7b4f7a09891147803c51d0d4d635ba5e7a0ebe9d52916310c |
| crates/mu-model/src/core.rs | 531be7c8915f775b891f03c8d2e062a7c3ce5d09 | sha256:354f23d675820446bc572219e19d85336affa4279d64e270d61f2719bea425a3 |
| crates/mu-model/src/edge.rs | 5046c9c5fc0a5bf089c729f55c823bf1b815c4d6 | sha256:dd7909e661ebb2c6c0987e17b955ca6a17b0d1e210f4577fa12330d11066e94d |
| crates/mu-model/src/input.rs | 3fcea5fefa5f3bef52321d388abfe02aad2df423 | sha256:da758c8e6d0ddfae65379597de13c3175fb5b3cb0ded111268daa0ee52c7ee0c |
| crates/mu-model/src/lib.rs | b5af8907e311cb3578a4b75155463daddd507cc2 | sha256:66f3cfa9962977f86a35d49922bf98ff3bc8fd946ee86098ee76dd114168c18a |
| crates/mu-model/src/quote.rs | 33ee341b72af4f622ed2066cd15330d2931d32d1 | sha256:b4d9af7e16c26c731b7204b13884fd7787c20b6b7889d4e04fa80c09dc0d3dba |
| crates/mu-model/src/server.rs | 0e222eb9efe9390b14f6a5d48bb60dae8bbb52fb | sha256:25389577f9a77ca4495de7badd81b6a2ee05e40bf5aa408f94ae83e3561259a5 |
| crates/mu-model/src/state.rs | 7e9bd0305ec5be8acbda0629cece19a5ab7d7c60 | sha256:8498be826fc80f015ab08e77714ebfa7e045bc190473369c1d19e23af7614ffd |
| crates/mu-model/src/state/paced.rs | 9ce18212bec84def362c64e846ab6e12cf3d1f9e | sha256:5b74a56c140851f3c77c350732b326c4a0cda5ae159a438ac9381411a2074b8b |
| crates/mu-model/src/state/search.rs | fcd6d3e0a02b266493f762028c90ed631b21960c | sha256:78f4a189c91b2a00cf7410dbd0ebe99815239fe52d845a8f62ee9fc0f5bc9b22 |
| crates/mu-model/src/state/session.rs | 33a114196997b1f4d378562f7e6cbcf174c9f4bb | sha256:ff012110b5571f3dcd23399680250121538fa6b2b127ee821e1ac1745781d453 |
| crates/mu-model/src/texts.rs | 57a347b0174d2fa5fb16c56e97c73273d3e81a1e | sha256:95071debf6d2bf2bb2a0f4daa5d7be976983fae8b0d9547fa7d3b78b19c7cdd4 |
| crates/mu-model/tests/changes.rs | 9dad7572265540f83c13a8cab4aedf4ac976c225 | sha256:311c717cb7852dbbf4d7f95fdb484a0f42f6ec8a50a233318e26b10522295d5a |
| crates/mu-model/tests/paced.rs | 2fbd2ad53b2a75dd73eae0a7522b362679698e3e | sha256:2b01212ecf8e56b41b469aa5ad94461ecf837210039e0954db10fdcc4874d8a1 |
| crates/mu-model/tests/quote.rs | 84bfd626a182af246f14b06575683c1b3381fcf3 | sha256:1db003bcf693abdaf261281e4dadfaf6f503e52b0b8ed11cf4c1761a63126a74 |
| crates/mu-model/tests/search.rs | f46dbf26e0aa4f1c693ef448cb408fa30548c8ab | sha256:2f4c66c347b7398649c6de982b64ad55bd51f94926a35dd08728a4cb93b123b4 |
| crates/mu-model/tests/support/mod.rs | 3023b16ff9e3a56065ac533661613f1d8e9912ed | sha256:fea1ba3793b2f45c74e2bdd71935614f9079cce4b10b2a5d56328d94d0cacd61 |
| crates/mu-proto/proto/mu/v1/portal.proto | 3e94e01b3d3ddceb60649aad9bf98a6e3096807d | sha256:0cbda4f99b8c832add86a5bf646be96b372341462600a74bcf841d0e9ad63396 |
| crates/mu-server/src/convert.rs | e71b1836ac0e0536db5f5500f7fb7ab3005dd23e | sha256:08edbcaf7b38a0f6f4497f6947194042e7f49ea86c8101eaad233d4eeb0ef922 |
| crates/mu-server/src/host.rs | 9fdebdf49b5a4f8162f26ef735a4c69b26ac21f8 | sha256:298958e7ebbefa1b6162ad648bb108275e5f60d19e6b87174c1f8049f5a4e823 |
| crates/mu-server/src/service.rs | 75c430fdd2ac88a97dfe8229a968b1477ba77833 | sha256:9d933bcf45673d13c1daa74cee2265002552bc4e37269183f5f18c8fb6951e74 |
| crates/mu-server/src/store.rs | 73e57716cf75cc41f94a5e594febc5f7892449e5 | sha256:d11a3536c07fe47fea32731d0d5007b0a999f7b31e7ebc20e501a1cf50ad6bca |
| crates/mu-server/tests/live_games.rs | 754b2b5712feabf2fab1e479af6f79e3a0f62b7e | sha256:098a253945ed0a9b227305bc965a30a7098f0ca291ef8d17415a50414312f5bc |
| crates/mu-tui/src/keymap.rs | 1d271f7f3a04471041bcd39f010c5042f8630601 | sha256:b4c97225403987720edf60f1b62207a583754348e3aa9535abf9b34b515a3dc8 |
| crates/mu-tui/src/modal.rs | e7665f7ce527037e2b6cd22aea36adfd3bbf641f | sha256:4ae511e98578e2a5ed00355f26cc372b0ccd2f82115b9f77a64c5009903e0c6e |
| crates/mu-tui/src/model.rs | e1edc9eb2939863d577b6cc259f6ab4973d89fc5 | sha256:965830296a5cee5477d9b1f3081eb1005871d1c6c3a32e1b02f28306f7d5ab2b |
| crates/mu-tui/src/registry.rs | 6dbc7badb5671c4b01d1a39dc3a891d475e3d906 | sha256:3f44d0fddc40028b78cf45357bebf1014d1788a54b495df914b1506c95f2dcc4 |
| crates/mu-tui/src/search_view.rs | c1f500ad37d2a7eabd43161f7a1755473bccde68 | sha256:e47f329bebd53698e736248ccc0b78a7fa445de229291e31d41ffbf47d41a11f |
| crates/mu-tui/src/update.rs | c56cb6d1399326cacbb35ec0432e71133695ed5b | sha256:608963b3ff087d920bcbea459f8beffa6ad636159f25e7ecbcf96b01680fa449 |
| crates/mu-tui/src/view.rs | 565cff83e85dfebf51749c542a62a84df2783596 | sha256:7500322aafd881704cae60b558e504352f8e9b7b4b140797610b2cddef6c6099 |
| crates/mu-tui/tests/app.rs | c8f53137848b0e6599eb14dc36840843e7ed2499 | sha256:708cf097810f74b0d689e553c94f5be6c4857fc25a0f3c6bb2cd47a91545ab80 |
| crates/mu-tui/tests/history_search.rs | 937e77ef843bb9aefde97ff2c833f822a81b8bc3 | sha256:d1c97d33ad67835709fcf3ac27d4b5845bf1748ee297e4e605f854593828b3f6 |
| crates/mu-tui/tests/keymap.rs | f7ec96c4c5c1823f6d08fc37b063ba44c010594a | sha256:cf073da75fc5a1eb01a2fa57b70d815081a3b308a25826a2ca7cae4f4682920f |
| crates/mu-tui/tests/search_view.rs | 53c8cecc61e7ac246d1c9180f1c983fdb717b688 | sha256:aedd121bc5129b5c6188ec63c916d71b949c85a8a70a00545029a90e441d3bf5 |
| crates/mu-tui/tests/send.rs | 0ad47830e079d9ced6b923b9daa3627da7de35a8 | sha256:73d733ed96e3f9ef768bb59b9c42ff4649090ef8883fb1c0417a5c8ed3ad6d55 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | 87c482e8469284953e64de1b2e2f4e78837afdc7 | sha256:7b85fc1d931c8de93bfd6753f513084d5b291c4a2da2f7acca141a6875ed45a6 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | fd69c043de0fc774f5a849163baf430e4338cf4e | sha256:fea34d746c3b616cf0ed2d38827e86c872f5e2b7558c66832325feda3ed1b692 |
| crates/mu-tui/tests/support/client.rs | ba70f990d68164533033200c3c90aa5d20b515c4 | sha256:08653639727f9d78803e6adc43a9cce34c41373369a634c468498010e0ff8b89 |
| docs/src/content/docs/architecture/server-and-clients.mdx | f61b66841b93f90cb2d0e8f965f5a4587f22cf3f | sha256:bb25cfba36a2f6c7ee60cca5d181ab502a2121524dc4978fce57aadf500f6717 |
| docs/src/content/docs/decisions/journal-storage.md | 9c989d37648917c75df970a8828ef20d8420c6b7 | sha256:d634fc7d8b3c890fd6b53ec5d89852eff7700f9235d7bda3b28955a1d10c07f5 |
| docs/src/content/docs/guides/client.md | a528952dbcf8ec620c6470548da8a1ec2319972f | sha256:029a788d3921022668191e1eeb1b287cd9df938b756209c1398701dbf1b6eb81 |
| docs/src/content/docs/guides/configuration.md | c075fbf6bac896e13149f4aaaef88f75cac82b30 | sha256:bd21c7589e051266a0eff9dba86e3ac0a57d14bac5536bdc1f3051c4a7af7db1 |
| openspec/changes/quote-log/.openspec.yaml | d71bfb17f9bddde62d19532b9d7d9cbdd4155344 |  |
| openspec/changes/quote-log/clarify.md | 4b97da8bd99086fc2dddd6eb15c9e70d1f878ee1 |  |
| openspec/changes/quote-log/design.md | 1cbe002dfc28e8ab129bc2e329383834908d6d17 |  |
| openspec/changes/quote-log/explore.md | bdbd236fb0bf8734fac7c75f437f8c809693db70 |  |
| openspec/changes/quote-log/proposal.md | 24d7ac54ab5caa973639c7cd33ea9f26b086f100 |  |
| openspec/changes/quote-log/specs/client-model/spec.md | 1425548c21c30da9ea1b1de8768b4ed6257d5867 |  |
| openspec/changes/quote-log/specs/client-theme/spec.md | f8427ac826726f1cc3273a569855a2792bde9d4c |  |
| openspec/changes/quote-log/specs/history-search/spec.md | d2cfab00ee7cd3b029ced4fb5db34c0ed91de57a |  |
| openspec/changes/quote-log/specs/key-sequences/spec.md | 02a1e12975d3d57b43416f0158be263600dc221e |  |
| openspec/changes/quote-log/specs/line-quote/spec.md | ae8972581efc485ddd53121b64315e972dfce295 |  |
| openspec/changes/quote-log/specs/line-search/spec.md | 67f4b1c7806d875a0315ace2dd37711996ff3a4c |  |
| openspec/changes/quote-log/specs/live-games/spec.md | dcd9b7a571f5ec2ca6dfa329722a5ef49158345b |  |
| openspec/changes/quote-log/specs/paced-send/spec.md | a59a27c7a20aac5417d2425e891a0915ae7ad9c5 |  |
| openspec/changes/quote-log/specs/search-view/spec.md | 7c56d8ff47715bbd2769617b2c7569670d27a1df |  |
| openspec/changes/quote-log/specs/terminal-client/spec.md | e1367e780840f78ffde2ce484b31a199d5d5adc3 |  |
| openspec/changes/quote-log/specs/world-config/spec.md | 8fb22a4b5b513f5500b49f52687fea42941fcd36 |  |
| openspec/changes/quote-log/specs/world-sessions/spec.md | 64ad511fdd7b4cca985705635a918f105ab18e38 |  |
| openspec/changes/quote-log/tasks.md | sha256:00ebaef679da00a208dd64ccc18f1981495ac29cdba80b33d734d0e8ce58c992 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-19)

Verdict approve at head e2be5fdb32c98ef5afed5eea1536310885aa6eb7.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
