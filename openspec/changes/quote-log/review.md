---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-19T16:32:56+00:00
head: 356853649cc7ff9673f3cd7b1446239e4bd7cd78
round: 5
next_id: 34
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
| R-25 | verify | blocker | in-change | The test the_keys_of_the_marks_in_the_review_step still passes when the in_review guards of mark, range, next_kinds and find are removed. The review step draws its rows from the copies of the marks taken at its start, its top row from the cached plan, and an empty bottom row. So a search-mark that drops the mark of `one`, a search-range that opens a range, or a search-kinds that changes the kinds behind the review step draws the same buffer. The changed marks or kinds show only after Esc or in the quote that Enter sends, and the test checks neither. | crates/mu-tui/tests/search_view.rs:1940 — "let before = draw(&mut app);" | After the keys, press Esc and assert that the bottom row holds `2 marked`, that the top row holds `all lines`, and that an Up leaves the count at 2; or press Enter and assert that the sends hold both `one` and `two`. Give the view a search text, so that Ctrl+P and Ctrl+N would start a find without the guard. |  | severity? should-fix 0.69 | false-test |
| R-26 | verify | blocker | in-change | new_values_after_a_reload reads ListWorlds as soon as `mu config reload` exits. That exit does not prove that the session of alpha/aria has published its new quote values. The reload path only puts a Replace request on the session's unbounded channel (Entry::take) and returns. The session task applies it later, in on_replace, then take_pending, then publish. ListWorlds reads `published` (Portal::quote). Here is an order in which the test fails with correct code: the server answers the reload, the CLI exits, and the test's ListWorlds call is served before the session task polls its queue. The reply then still holds `say `. The older test the_name_commands_of_an_open_session in the same file waits for a list change before it reads ListWorlds for this reason. | crates/mu-cli/tests/world_reload.rs:266 — "reload(server.socket()).await;" | Before new_values_after_a_reload reads the prefix again, subscribe with watch_config before the reload, and wait until list_changes passes its start value, as the_name_commands_of_an_open_session does. Or poll ListWorlds with wait_until until the prefix is `pose `. |  | severity? should-fix 0.67 | false-test |
| R-27 | verify | blocker | in-change | The test a_line_of_two_rows never draws the view after it opens, so the line of 100 letters has no wrap rows when Up runs. Shown::height gives 1 before the first wrap, and only the draw in view.rs wraps a line. The line is then one row, so a move by one row and a move by one line select the same line. A move that steps through the rows of a wrapped line still passes. The GIVEN of 'A line of two rows' (80 by 24, a line in 2 rows) is never set up. | crates/mu-tui/tests/search_view.rs:988 — "let mut app = opened(&journal);" | In a_line_of_two_rows, draw the app at 80 by 24 after opened, for example with list_rows(&mut app), and assert that the line of 100 letters takes 2 rows before the test presses Up. |  | severity? should-fix 0.68 | false-test |
| R-28 | verify | blocker | in-change | a_pattern_that_comes_after_the_line calls SearchLines as soon as `mu config reload` returns. That proves only that the reload handler queued the new settings. The session task of alpha/aria publishes the new quote values later, in on_replace, and Portal::exclude reads that published value. Order of events in which the test fails with correct code: ReloadConfig calls Portal::add for the existing world, and entry.take sends Request::Replace on the channel of the session. The reply goes out and the CLI exits. The test sends SearchLines, and the handler reads published.quote while it still holds no pattern, before the session task runs on_replace. `<OOC> hi` is then kept, and `after == []` fails. | crates/mu-cli/tests/search.rs:937 — "reload(session.server.socket()).await;" | After the reload, wait until the session of alpha/aria has applied the settings. One way is to read the event stream to the SETTINGS_APPLIED echo that on_replace records after apply_open, since a change of quote counts as live. Then call SearchLines. |  | severity? should-fix 0.69 | false-test |
| R-29 | verify | blocker | in-change | I14 names crates/mu-model/src/state/paced.rs as its Enforced path, but paced.rs never reads Sends. The two checks that keep Sends at one paced text live in texts.rs: send_text keeps a typed text while a paced send runs (line 51), and paced_refusal refuses a start while Sends has a released text of the world (line 143). PacedSends::start leaves the check to its caller. | design.md > Invariants — "I14: While a paced send of a world runs, `Sends` holds at most one text of that world" | Change the Enforced path of I14 in design.md to crates/mu-model/src/texts.rs (State::send_text and State::paced_refusal), or move both checks into PacedSends so that paced.rs enforces I14. |  |  | wrong-behaviour |
| R-31 | verify | blocker | in-change | the requirement 'A marked row of the search view has a style' is PARTIAL: The code holds the whole sentence. But the scenario 'A marked row and the selected row' names a truecolor terminal and the color red 229, green 192, blue 123, and its only test runs with truecolor false and asserts the nearest 256-color index (ver-1). A draw that ignores truecolor for modal-marked passes that test. | review > requirement — "A marked row of the search view has a style" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-32 | verify | blocker | in-change | the requirement 'The keys move the selection' is PARTIAL: This entry grades both requirements with this name. History search: the code and the tests hold for each scenario. Search view: the code moves the selection by one journal line, so the sentence holds. But the only test of 'A line of two rows' presses Up before any draw, so the line is not wrapped and fills one row. The test cannot fail for a move by row (ver-1). | review > requirement — "The keys move the selection" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-33 | verify | blocker | in-change | the requirement 'Enter in the review step sends the quote' is PARTIAL: The code holds: send_quote gives the core the quote and closes the view only when the core took it, and mark, range, next_kinds, find and review return in the review step. But the only test of the scenario "The keys of the marks in the review step" passes with those guards removed, because the review step draws no state that they change (ver-1). So no test fails without the rule that these entries do nothing in the review step. | review > requirement — "Enter in the review step sends the quote" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-30 | verify | should-fix | in-change | The scenario 'A marked row and the selected row' gives COLORTERM truecolor and asks for the foreground red 229, green 192, blue 123. Its test runs a model with no COLORTERM, so caps.truecolor is false, and it compares the cell with the nearest index of the 256-color table. If view.rs:277 passed false in place of truecolor, a truecolor terminal would draw the marked row in a 256-color index, and the test would still pass. | crates/mu-tui/tests/search_view.rs:1338 — "cell.fg == xterm(0xe5, 0xc0, 0x7b) && cell.modifier.contains(Modifier::BOLD)" | Add a test of this scenario to crates/mu-cli/tests/client.rs that starts the client with COLORTERM set to truecolor, as themed(..., TRUECOLOR) does. It opens the search view on one, two and three, presses Ctrl+T and then Up, and waits until the cells of three have look.fg == rgb(229, 192, 123), bold and no reverse, and the cells of two have reverse and no bold. |  |  | false-test |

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

## Judge

judge: 12 questions, 0.001 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A search can ask for the IC lines | MET | crates/mu-model/src/calls.rs:388 — "SearchKinds::All \| SearchKinds::Ic => Vec::new(),"; crates/mu-model/src/calls.rs:392 — "ic: kinds == SearchKinds::Ic,"; crates/mu-model/tests/search.rs:870 — "fn the_next_page() {"; crates/mu-model/src/calls.rs:444 — "fn a_call_for_the_ic_lines_sets_ic_and_names_no_kind() {" |  | 5 |
| The lines around a line have kinds | MET | crates/mu-model/src/state/search.rs:594 — "kinds: self.kinds,"; crates/mu-model/src/state/search.rs:606 — "kinds: self.kinds,"; crates/mu-model/tests/search.rs:897 — "fn the_ic_lines_around_an_event() {"; crates/mu-model/tests/search.rs:1124 — "fn a_find_for_the_ic_lines() {" |  | 5 |
| The core opens the newest lines of a world | MET | crates/mu-model/src/core.rs:288 — "if state.session.find_shown(&world).is_none() {"; crates/mu-model/src/state/search.rs:578 — "self.older = Some(SearchFrom::Newest);"; crates/mu-model/src/state/search.rs:676 — "self.newer = self.lines.last().map_or(0, \|last\| last.seq);"; crates/mu-model/tests/search.rs:939 — "fn the_newest_lines() {"; crates/mu-model/tests/search.rs:965 — "fn the_newest_lines_of_a_world_that_does_not_show() {" |  | 5 |
| The lines around a line take a search text | MET | crates/mu-model/src/state/search.rs:219 — "around.query = Query::new(&text);"; crates/mu-model/src/state/search.rs:286 — "line.matched = around.matched(&line.text);"; crates/mu-model/src/state/search.rs:650 — "if self.query.text().trim().is_empty() {"; crates/mu-model/tests/search.rs:976 — "fn the_matched_characters_of_a_held_line() {"; crates/mu-model/tests/search.rs:1010 — "fn the_text_stays_for_new_lines() {" |  | 5 |
| The core finds the next line that matches | MET | crates/mu-model/src/state/search.rs:233 — "if around.query.text().trim().is_empty() {"; crates/mu-model/src/state/search.rs:608 — "limit: 1,"; crates/mu-model/src/state/search.rs:636 — "self.open(Some(event.seq));"; crates/mu-model/src/state/search.rs:702 — "self.found = Some(if self.holds(event) {"; crates/mu-model/tests/search.rs:1047 — "fn a_find_that_gives_a_line_far_away() {"; crates/mu-model/tests/search.rs:1090 — "fn a_find_that_gives_no_line() {" |  | 5 |
| A find reads on and the newest find wins | MET | crates/mu-model/src/state/search.rs:629 — "self.find = Some(Find { from, ..find });"; crates/mu-model/src/state/search.rs:244 — "self.drop_answer(Target::Find);"; crates/mu-model/src/state/search.rs:274 — "self.end_find();"; crates/mu-model/tests/search.rs:1156 — "fn three_quick_finds() {"; crates/mu-model/tests/search.rs:1141 — "fn a_find_in_two_calls() {" |  | 5 |
| The core reads the lines around a line | MET | crates/mu-model/src/state/search.rs:574 — "self.older = Some(SearchFrom::Before(event.saturating_add(1)));"; crates/mu-model/src/state/search.rs:576 — "self.sides = [(Toward::Older, STEP), (Toward::Newer, STEP)].into();"; crates/mu-model/src/core.rs:288 — "if state.session.find_shown(&world).is_none() {"; crates/mu-model/tests/search.rs:508 — "fn the_two_calls() {"; crates/mu-model/tests/search.rs:567 — "fn the_search_stays() {" |  | 5 |
| A page gives the lines around a line | MET | crates/mu-model/src/state/search.rs:284 — "let mut lines = page(&around.lines, before, count);"; crates/mu-model/tests/search.rs:575 — "fn the_order_of_the_journal() {" |  | 5 |
| A failed call of a search gives its reason | MET | crates/mu-model/src/state/search.rs:303 — "self.waits.clear();"; crates/mu-model/src/state/search.rs:305 — "around.find = None;"; crates/mu-model/src/state/search.rs:377 — "pub(crate) const fn take_failure(&mut self) -> Option<String> {"; crates/mu-model/tests/search.rs:454 — "fn the_server_is_gone() {"; crates/mu-model/tests/search.rs:1202 — "fn a_find_that_fails() {" |  | 5 |
| A snapshot says what a search holds | MET | crates/mu-model/src/state/search.rs:405 — "finding: around.find.is_some() \|\| around.landing.is_some(),"; crates/mu-model/src/edge.rs:330 — "pub enum FindResult {"; crates/mu-model/tests/search.rs:743 — "fn an_open_search() {"; crates/mu-model/tests/search.rs:1223 — "fn open_lines_with_no_find() {" |  | 5 |
| A marked row of the search view has a style | PARTIAL | crates/mu-config/src/theme.rs:466 — "(Part::ModalMarked, style("#e5c07b", true, false)),"; crates/mu-tui/src/view.rs:617 — "frame.buffer_mut().set_style(whole, marked);"; crates/mu-tui/src/view.rs:620 — "frame.buffer_mut().set_style(whole, selected);"; crates/mu-cli/tests/config_store.rs:1539 — ""theme.modal-marked.fg = \\"#e5c07b\\" # default","; crates/mu-tui/tests/search_view.rs:1681 — "assert!(three.iter().all(both), "{three:?}");"; crates/mu-tui/tests/search_view.rs:1706 — "assert!(three.iter().all(styled), "{three:?}");" | The code holds the whole sentence. But the scenario 'A marked row and the selected row' names a truecolor terminal and the color red 229, green 192, blue 123, and its only test runs with truecolor false and asserts the nearest 256-color index (ver-1). A draw that ignores truecolor for modal-marked passes that test. | 5 |
| The keys move the selection | PARTIAL | crates/mu-tui/src/update.rs:547 — "let idle = bound.is_none_or(\|entry\| SEARCH_VIEW_ENTRIES.contains(&entry.entry().name));"; crates/mu-tui/src/update.rs:548 — "if open.search().is_some() && idle && opens("history-search") {"; crates/mu-tui/tests/history_search.rs:784 — "assert_eq!(selected(&app), Some("one"));"; crates/mu-tui/src/search_view.rs:797 — "self.selected = step.target(before, count, rows);"; crates/mu-tui/src/search_view.rs:796 — "let count = self.lines.len();"; crates/mu-tui/tests/search_view.rs:980 — "assert_eq!(selected(&app), Some("two"));"; crates/mu-tui/tests/search_view.rs:989 — "key(&mut app, &journal, KeyCode::Up);" | This entry grades both requirements with this name. History search: the code and the tests hold for each scenario. Search view: the code moves the selection by one journal line, so the sentence holds. But the only test of 'A line of two rows' presses Up before any draw, so the line is not wrapped and fills one row. The test cannot fail for a move by row (ver-1). | 5 |
| The default sequences of the panes | MET | crates/mu-tui/src/keymap.rs:609 — "("leader w s", "send-stop"),"; crates/mu-tui/src/keymap.rs:617 — "("leader s q", "quote"),"; crates/mu-tui/src/update.rs:1353 — "open_search(model, "quote", SearchKinds::Ic, text.as_deref());"; crates/mu-model/src/texts.rs:182 — "Stop::None => self.hint(Level::Warning, &format!("no send runs for {world}")),"; crates/mu-tui/tests/app.rs:7723 — "assert!(top.contains("IC lines"), "{top}");"; crates/mu-tui/tests/app.rs:7730 — "let warning = support::warning("no send runs for alpha/aria");"; crates/mu-tui/tests/app.rs:7706 — "assert!(help_has(&app, "leader"));" |  | 5 |
| A quote takes lines of the game of one world | MET | crates/mu-model/src/quote.rs:150 — "if lines.iter().any(\|line\| line.sent) {"; crates/mu-model/src/quote.rs:153 — "if let Some(other) = lines.iter().find(\|line\| line.world != world) {"; crates/mu-model/src/quote.rs:168 — "ordered.sort_by_key(\|line\| line.seq);"; crates/mu-model/tests/quote.rs:121 — "quoted(&rig, ARIA, lines, ""),"; crates/mu-model/tests/quote.rs:135 — "assert_eq!((took, rig.take().0), (None, vec![]));" |  | 5 |
| A quote is plain text | MET | crates/mu-model/src/quote.rs:175 — "let text = plain(&line.text);"; crates/mu-model/src/quote.rs:79 — "for character in text.chars() {"; crates/mu-model/tests/quote.rs:162 — "Some(owned(&["@emit %50\\\\% of a\\\\\\\\b"]))"; crates/mu-model/tests/quote.rs:151 — "quote(&rig, &["\\u{1b}[31ma dragon"], "")," |  | 5 |
| With no groups each line is one text | MET | crates/mu-model/src/quote.rs:176 — "let blank = text.chars().all(char::is_whitespace);"; crates/mu-model/src/quote.rs:190 — "let alone = escaped.iter().filter(\|(_, blank)\| !blank);"; crates/mu-model/tests/quote.rs:186 — "assert_eq!(quote(&rig, &["a b", "  "], ""), Some(owned(&["a%bb"])));"; crates/mu-model/tests/quote.rs:179 — "Some(owned(&["@emit one", "@emit two"]))" |  | 5 |
| Lines join into groups under the size limit | MET | crates/mu-model/src/quote.rs:218 — "let fits = bytes + line_break + text.len() <= max_bytes;"; crates/mu-model/src/quote.rs:187 — "groups(&escaped, prefix.len(), line_break.len(), max_bytes)"; crates/mu-model/tests/quote.rs:235 — "(Some(owned(&["é\\\\%\\nab"])), Some(owned(&["é\\\\%", "ab"])))"; crates/mu-model/tests/quote.rs:522 — "prop_assert!(feeds == 0 \|\| at_game <= max_bytes, "{text:?} has {at_game} bytes");" |  | 5 |
| A line that is longer than the limit goes alone | MET | crates/mu-model/src/quote.rs:219 — "if !open.is_empty() && !fits {"; crates/mu-model/tests/quote.rs:247 — "Some(owned(&["@emit ab", &format!("@emit {long}"), "@emit cd"]))" |  | 5 |
| A group keeps an empty line only inside it | MET | crates/mu-model/src/quote.rs:220 — "open.truncate(kept);"; crates/mu-model/src/quote.rs:225 — "if !blank {"; crates/mu-model/tests/quote.rs:258 — "Some(owned(&["one\\n\\ntwo"]))"; crates/mu-model/tests/quote.rs:267 — "Some(owned(&["aaaa", "bbbb"]))" |  | 5 |
| A quote has limits | MET | crates/mu-model/src/quote.rs:156 — "if lines.len() > LINES_MAX {"; crates/mu-model/src/quote.rs:159 — "let characters = prefix.chars().count();"; crates/mu-model/src/quote.rs:163 — "if prefix.chars().any(char::is_control) {"; crates/mu-model/tests/quote.rs:284 — "assert!(warning.contains("at most 1000 lines"), "{warning}");"; crates/mu-model/tests/quote.rs:301 — "[true, false, false]" |  | 5 |
| A quote says its counts before it goes | MET | crates/mu-model/src/texts.rs:112 — "let (lines, texts) = quote(world, lines, values, line_break, prefix)"; crates/mu-model/src/quote.rs:195 — "lines: groups.iter().map(Vec::len).sum(),"; crates/mu-model/tests/quote.rs:335 — "assert_eq!((plan, rig.take().0), (plan_of(3, 2, 500, "@emit "), vec![]));"; crates/mu-model/tests/quote.rs:341 — "assert_eq!(plan(&rig, &["one", "", "two"], ""), plan_of(3, 1, 0, ""));"; crates/mu-model/tests/quote.rs:353 — "assert_eq!(plan(&rig, &["one"], "").wait_ms, 0);" |  | 5 |
| A quote goes as a paced send | MET | crates/mu-model/src/texts.rs:94 — "Ok(quote) => self.send_paced(world, quote.texts, wait_ms),"; crates/mu-model/tests/quote.rs:367 — "let [Effect::PacedWait { world, run, after }] = &after_answer[..] else {"; crates/mu-model/tests/quote.rs:392 — "assert_eq!(quote(&rig, &["one"], ""), None);" |  | 5 |
| A request can ask for only the IC lines | MET | crates/mu-core/src/journal.rs:160 — "&& (!self.only_main \|\| matches!(event.streams.names(), [name] if name.as_str() == MAIN))"; crates/mu-server/src/service.rs:787 — "kinds = LineKinds {"; crates/mu-server/src/service.rs:803 — "only_main: request.ic,"; crates/mu-cli/tests/search.rs:891 — "assert_eq!(texts(&reply), ["Bob waves."]);"; crates/mu-cli/tests/search.rs:897 — "assert_eq!(ic_lines(global, &["Bob says hi"]).await, [""; 0]);"; crates/mu-cli/tests/search.rs:904 — "assert_eq!(texts(&reply), ["wave bob", "Bob waves.", "Bob pages: hi"]);"; crates/mu-cli/tests/search.rs:911 — "assert_eq!(texts(&reply), ["Cat sits."]);" |  | 5 |
| The exclude patterns of a world drop its lines | MET | crates/mu-core/src/rules.rs:841 — "let plain = plain(&event.text);"; crates/mu-core/src/rules.rs:842 — "let text = cut(&plain, exclude.match_kib);"; crates/mu-core/src/portal.rs:433 — "pub fn exclude(&self, world: &WorldId) -> Option<Exclude> {"; crates/mu-server/src/service.rs:818 — "let mut test = drop_test(\|world\| portal.exclude(world));"; crates/mu-cli/tests/search.rs:920 — "assert_eq!(ic_lines(&global, &lines).await, ["Bob waves."]);"; crates/mu-cli/tests/search.rs:956 — "assert_eq!(lines, [("<OOC> hi", BRYN)]);"; crates/mu-cli/tests/search.rs:973 — "assert_eq!(texts(&reply), ["<OOC> hi"]);"; crates/mu-cli/tests/search.rs:980 — "assert_eq!(ic_lines(&global, &[&long, "the END"]).await, [long]);" |  | 5 |
| A pattern that fails counts as no match | MET | crates/mu-core/src/rules.rs:531 — "Ran::Failed(error) => {"; crates/mu-core/src/rules.rs:852 — "if matches.judge(&mut found, &subject, timed) == Some(true) {"; crates/mu-cli/tests/search.rs:989 — "assert_eq!(ic_lines(&global, &[&letters, "zzz"]).await, [letters]);" |  | 5 |
| A request for IC lines names no sent line | MET | crates/mu-server/src/service.rs:782 — "if kinds.sent && !request.kinds.is_empty() {"; crates/mu-cli/tests/search.rs:1012 — "assert_eq!(results, [None, None, refused, refused]);" |  | 5 |
| The limits of a call count the lines that a pattern drops | MET | crates/mu-core/src/journal.rs:217 — "step: step - page.examined,"; crates/mu-core/src/journal.rs:238 — "if page.events.len() >= limit \|\| page.examined >= step {"; crates/mu-cli/tests/search.rs:1031 — "(texts(&first), first.next != 0, texts(&second)),"; crates/mu-core/src/journal/contract.rs:1148 — "(3, vec![], Some(Seq(3)))" |  | 5 |
| The exclude patterns of one call have a time limit | MET | crates/mu-core/src/rules.rs:851 — "*spent = spent.saturating_add(timed.took);"; crates/mu-core/src/rules.rs:860 — "stop: *spent > EXCLUDE_BUDGET,"; crates/mu-core/src/rules.rs:545 — "if timed.took > SLOW_CALL {"; crates/mu-core/src/journal.rs:224 — "let judged = judge(&event);"; crates/mu-core/src/rules.rs:1703 — "assert_eq!((page_texts(&first), next), (lines[..6].to_vec(), Seq(6)));"; crates/mu-core/src/rules.rs:1715 — "assert_eq!(page_texts(&page), ["a2"]);"; crates/mu-core/src/journal/contract.rs:1242 — "assert_eq!((page_texts(&page), journal.last()), (vec!["a1"], Seq(2)));" |  | 5 |
| A quote group reaches the live TinyMUX game | MET | crates/mu-core/src/world/types/tinymux.toml:38 — "prefix = "@emit ""; crates/mu-core/src/world/types/tinymux.toml:41 — "[quote.escape]"; crates/mu-core/src/session.rs:1935 — ".map(\|line_break\| text.replace('\\n', line_break.as_str()))"; crates/mu-server/tests/live_games.rs:412 — "const QUOTE_FIRST: &str = "50% \\\\ [add(1,2)] {x}; (y) ^ $ mux-quote-1";"; crates/mu-server/tests/live_games.rs:465 — "quote.escape().keys().all(\|c\| QUOTE_FIRST.contains(*c)),"; crates/mu-server/tests/live_games.rs:484 — "[visible(&first.text), visible(&second.text)]," |  | 5 |
| A quote group of the size limit comes back whole | MET | crates/mu-core/src/world/types/tinymux.toml:39 — "max_bytes = 3000"; crates/mu-core/src/world/types/tinymux.toml:2 — "line_break = "%r""; crates/mu-core/src/session.rs:1935 — ".map(\|line_break\| text.replace('\\n', line_break.as_str()))"; crates/mu-server/tests/live_games.rs:493 — "text.replace('\\n', line_break).len(),"; crates/mu-server/tests/live_games.rs:503 — "line(event) && visible(&event.text) == *expected" |  | 5 |
| A paced send gives its texts in order with a wait | MET | crates/mu-model/src/state/paced.rs:222 — "Step::Wait {"; crates/mu-model/src/state/paced.rs:213 — "if paced.wait.is_zero() {"; crates/mu-model/src/calls.rs:204 — "tokio::time::sleep(after).await;"; crates/mu-model/tests/paced.rs:95 — "(vec![pair(ARIA, "one")], ARIA, Duration::from_millis(1000))"; crates/mu-model/src/calls.rs:523 — "("alpha/aria", 7, Duration::from_millis(1000))"; crates/mu-model/tests/paced.rs:107 — "(vec![pair(ARIA, "two")], 1)" |  | 5 |
| A paced send has limits | MET | crates/mu-model/src/texts.rs:126 — "if !(1..=TEXTS_MAX).contains(&count) {"; crates/mu-model/src/texts.rs:131 — "if wait_ms > WAIT_MAX_MS {"; crates/mu-model/tests/paced.rs:134 — "assert_eq!(begun, [false, true, false]);"; crates/mu-model/tests/paced.rs:148 — "assert_eq!(begun, [true, false]);" |  | 5 |
| A world has one paced send at a time | MET | crates/mu-model/src/texts.rs:143 — "if self.paced.runs(world) \|\| self.session.sends().released(world).is_some() {"; crates/mu-model/src/texts.rs:51 — "if self.paced.runs(&id) {"; crates/mu-model/tests/paced.rs:166 — "Some(notice(Level::Warning, "a send to alpha/aria still runs")),"; crates/mu-model/tests/paced.rs:180 — "(begun, alert, sends_of(&after_answer)),"; crates/mu-model/tests/paced.rs:647 — "if world.paced.is_some()" |  | 5 |
| A paced send needs a connected world | MET | crates/mu-model/src/texts.rs:136 — "let Some(index) = self.session.find_shown(world) else {"; crates/mu-model/src/texts.rs:139 — "if self.session.at(index).state() != WorldStatus::Connected {"; crates/mu-model/tests/paced.rs:202 — "Some(notice(Level::Warning, "alpha/aria is not connected"))"; crates/mu-model/tests/paced.rs:216 — "Some(notice(Level::Warning, "no world is named gamma/gil"))" |  | 5 |
| A text of a paced send is no command and no history | MET | crates/mu-model/src/texts.rs:153 — "&& let Some(send) = self.session.send(world, [text])"; crates/mu-model/tests/paced.rs:229 — "(vec![pair(ARIA, "/focus beta/bryn")], Some(ARIA))"; crates/mu-model/tests/paced.rs:243 — "(None, vec!["look".to_owned()])" |  | 5 |
| A typed text waits for the end of a paced send | MET | crates/mu-model/src/texts.rs:52 — "self.paced.keep(&id, texts);"; crates/mu-model/src/texts.rs:170 — "if let Some(send) = self.session.send(&world, kept) {"; crates/mu-model/tests/paced.rs:268 — "("one", "two", vec![pair(ARIA, "look")])"; crates/mu-model/tests/paced.rs:277 — "assert_eq!(sends_of(&rig.take().0), [pair(BRYN, "look")]);"; crates/mu-model/tests/paced.rs:287 — "(Some(BRYN), Some((1, 2)))" |  | 5 |
| A refusal ends a paced send | MET | crates/mu-model/src/state/paced.rs:207 — "return self.end(&world).map_or(Step::Typed, Step::Refused);"; crates/mu-model/src/server.rs:515 — ".filter(\|send\| !(paced && send.id() == id))"; crates/mu-model/tests/paced.rs:307 — "vec!["the send stopped: 1 of 3 sent (down)".to_owned()],"; crates/mu-model/tests/paced.rs:325 — "matches!(&warnings[..], [text] if text.starts_with("the send stopped: 0 of 2 sent"))," |  | 5 |
| The end of the stream ends a paced send | MET | crates/mu-model/src/server.rs:543 — "for ended in self.paced.end_each() {"; crates/mu-model/src/state/paced.rs:256 — "self.late.extend(paced.at_server);"; crates/mu-model/src/state/paced.rs:194 — "if self.late.remove(&id) {"; crates/mu-model/tests/paced.rs:347 — "(vec![ARIA.to_owned()], vec![pair(ARIA, "look")])"; crates/mu-model/tests/paced.rs:369 — "(vec![pair(ARIA, "look")], vec![], vec!["look".to_owned()])" |  | 5 |
| The entry send-stop ends the paced send of the world in focus | MET | crates/mu-tui/src/registry.rs:443 — "shared(Group::Worlds, "send-stop"),"; crates/mu-model/src/commands.rs:492 — "Command::SendStop => self.stop_paced(seen.focus.as_deref()),"; crates/mu-model/src/state/paced.rs:244 — "if paced.at_server.is_some() {"; crates/mu-model/tests/paced.rs:386 — "vec!["the send stopped: 1 of 3 sent".to_owned()],"; crates/mu-model/tests/paced.rs:403 — "vec!["the send stopped: 1 of 2 sent".to_owned()],"; crates/mu-model/tests/paced.rs:415 — "Some(notice(Level::Warning, "no send runs for alpha/aria"))"; crates/mu-model/tests/paced.rs:425 — "assert_eq!(paced(&rig, ARIA), Some((1, 2)));" |  | 5 |
| A paced send that ends by itself gives no notice | MET | crates/mu-model/src/server.rs:531 — "Step::Done(ended) => self.end_paced(ended, None),"; crates/mu-model/tests/paced.rs:437 — "(vec![], vec![], None)"; crates/mu-model/tests/paced.rs:524 — "let at_server = (vec![pair(ARIA, "look")], vec![]);" |  | 5 |
| A snapshot names each paced send | MET | crates/mu-model/src/state.rs:357 — "paced: self.paced.info(world.id()),"; crates/mu-model/src/state/paced.rs:188 — "current: count((paced.taken + 1).min(paced.total)),"; crates/mu-model/tests/paced.rs:448 — "assert_eq!(paced(&rig, ARIA), Some((2, 3)));"; crates/mu-model/tests/paced.rs:466 — "[worlds.clone(), worlds.clone(), worlds]" |  | 5 |
| The search view shows the lines of one world | MET | crates/mu-tui/src/search_view.rs:145 — "spans: spans_of(&line.runs),"; crates/mu-tui/src/search_view.rs:709 — "self.lines = lines.iter().map(Shown::of).collect();"; crates/mu-tui/tests/search_view.rs:515 — "assert_eq!(list_rows(&mut app), ["a dragon", "two", "a drake"]);"; crates/mu-tui/tests/search_view.rs:575 — "assert_eq!(support::block_rows(&mut app, "main"), before);" |  | 5 |
| A view with no line says why | MET | crates/mu-tui/src/search_view.rs:370 — "None if self.info.reading => LOADING,"; crates/mu-tui/src/view.rs:589 — "frame.render_widget(Paragraph::new(view.waits()), row);"; crates/mu-tui/tests/search_view.rs:628 — "assert_eq!(list_rows(&mut app), ["no line"]);"; crates/mu-tui/tests/search_view.rs:606 — "assert_eq!(list_rows(&mut app), ["loading"]);" |  | 5 |
| Typed text finds while the user types | MET | crates/mu-tui/src/search_view.rs:629 — "let from = self.selected_line().map(\|line\| line.seq.saturating_add(1));"; crates/mu-model/src/state/search.rs:238 — "(Some(event), Toward::Older) => (SearchFrom::Before(event), Toward::Older),"; crates/mu-tui/tests/search_view.rs:660 — "assert_eq!(selected(&app), Some("a dragon"));"; crates/mu-tui/tests/search_view.rs:689 — "assert_eq!(selected(&app), Some("two dragons"));" |  | 5 |
| The keys go to the next match | MET | crates/mu-tui/src/search_view.rs:638 — "if self.in_review() \|\| !self.keep_range() \|\| self.text.trim().is_empty() {"; crates/mu-tui/src/update.rs:1216 — "act_search(model, \|view\| view.find(Toward::Older));"; crates/mu-tui/tests/search_view.rs:708 — "(older.as_deref(), selected(&app)),"; crates/mu-tui/tests/search_view.rs:723 — "assert_eq!(calls, [vec![], vec![], vec![]]);" |  | 5 |
| The bottom row of the frame shows the state of a find | MET | crates/mu-tui/src/search_view.rs:870 — "_ if self.finds => Some(SEARCHING),"; crates/mu-tui/src/search_view.rs:803 — "self.note = None;"; crates/mu-tui/tests/search_view.rs:762 — "assert!(bottom.contains("no newer match"), "{bottom}");"; crates/mu-tui/tests/search_view.rs:772 — "assert!(!bottom.contains("match"), "{bottom}");" |  | 5 |
| The matched characters show in each line | MET | crates/mu-tui/src/view.rs:596 — "if row.matched.iter().any(\|each\| each.contains(&byte)) {"; crates/mu-model/src/state/search.rs:286 — "line.matched = around.matched(&line.text);"; crates/mu-tui/tests/search_view.rs:795 — "assert_eq!(matched(&buffer, "two dragon")[4..], [true; 6]);"; crates/mu-tui/tests/search_view.rs:807 — "assert_eq!(matched(&buffer, "a dragon"), [false; 8]);" |  | 5 |
| The top row of the frame names the world, the kinds and the time | MET | crates/mu-tui/src/search_view.rs:847 — "SearchKinds::Ic => "IC lines","; crates/mu-tui/src/search_view.rs:887 — "let local = time.to_zoned_datetime(self.zone.clone());"; crates/mu-tui/tests/search_view.rs:946 — "assert!(top.contains("2026-11-29 21:14"), "{top}");"; crates/mu-tui/tests/search_view.rs:961 — "assert!(second.contains("2026-11-28 09:30"), "{second}");" |  | 5 |
| Esc closes the search view | MET | crates/mu-tui/src/update.rs:1152 — "\|\| open.search_view_mut().is_some_and(SearchView::leave)"; crates/mu-tui/src/model.rs:237 — "self.core.around_close();"; crates/mu-tui/tests/search_view.rs:1034 — "assert_eq!((title(&app), app.input()), (None, "draft".to_owned()));"; crates/mu-tui/tests/search_view.rs:1045 — "assert_eq!(search_row(&mut app), "> type to find");" |  | 5 |
| The search view closes with its world and its journal | MET | crates/mu-tui/src/model.rs:215 — "None => self.modal = None,"; crates/mu-tui/src/model.rs:268 — "modal.menu().is_some() \|\| modal.search().is_some() \|\| modal.search_view().is_some()"; crates/mu-tui/tests/search_view.rs:1268 — "assert_eq!(list_rows(&mut app), ["one", "two"]);"; crates/mu-tui/tests/search_view.rs:1306 — "assert_eq!(title(&app), None);" |  | 5 |
| The kinds and the finds have modal entries | MET | crates/mu-tui/src/keymap.rs:519 — "keymap.bind(Chord::ctrl('p'), EntryId::of("search-older"));"; crates/mu-tui/src/update.rs:761 — "if let Some(view) = model.modal.as_mut().and_then(Modal::search_view_mut) {"; crates/mu-config/src/entries.rs:263 — "modal("search-older"),"; crates/mu-tui/tests/search_view.rs:1149 — "assert_eq!(selected(&app), Some("a dragon"));"; crates/mu-tui/tests/search_view.rs:1162 — "assert_eq!(draw(&mut app), before);" |  | 5 |
| The entry search-worlds stays and does nothing | MET | crates/mu-tui/src/update.rs:1331 — "Action::Ignore \| Action::SearchWorlds => Vec::new(),"; crates/mu-config/src/entries.rs:262 — "modal("search-worlds"),"; crates/mu-tui/tests/search_view.rs:1185 — "assert!(first.contains("alpha/aria, all lines"), "{first}");"; crates/mu-tui/tests/search_view.rs:1200 — "assert_eq!(search_row(&mut app), "> dra");" |  | 5 |
| The entry quote opens the search view on the IC lines | MET | crates/mu-tui/src/update.rs:1353 — "open_search(model, "quote", SearchKinds::Ic, text.as_deref());"; crates/mu-tui/src/registry.rs:410 — "group: Group::Scroll,"; crates/mu-tui/tests/search_view.rs:481 — "assert_eq!(list_rows(&mut app), ["Bob waves."]);"; crates/mu-tui/tests/search_view.rs:502 — "let warning = support::warning("quote needs a world in focus");" |  | 5 |
| A key marks a line of the game | MET | crates/mu-tui/src/search_view.rs:566 — "if self.marks.remove(&line.seq).is_some() {"; crates/mu-tui/src/search_view.rs:570 — "self.warning = Some(ONLY_GAME);"; crates/mu-tui/tests/search_view.rs:1411 — "assert_eq!((second, marked(&mut app)), (Some(2), Some(1)));"; crates/mu-tui/tests/search_view.rs:1423 — "assert!(warned_after_close(&mut app, &journal, text));" |  | 5 |
| A key starts a range and keeps it | MET | crates/mu-tui/src/search_view.rs:587 — "self.range = self.selected_line().map(\|line\| line.seq);"; crates/mu-tui/src/search_view.rs:517 — "!line.sent && ends.as_ref().is_some_and(\|ends\| ends.contains(&line.seq))"; crates/mu-tui/tests/search_view.rs:1460 — "assert_eq!(marked_rows(&mut app), ["t3", "t5", "t6", "t7", "t8", "t9"]);"; crates/mu-tui/tests/search_view.rs:1474 — "assert_eq!(marked_rows(&mut app), ["one", "two"]);"; crates/mu-tui/tests/search_view.rs:1778 — "assert_eq!(list_rows(&mut app), ["one", "two"]);" |  | 5 |
| A find or a change of the kinds keeps an open range as marks | MET | crates/mu-tui/src/search_view.rs:493 — "if push_limited(&mut next, &one_line(text)) && self.keep_range() {"; crates/mu-tui/src/search_view.rs:638 — "if self.in_review() \|\| !self.keep_range() \|\| self.text.trim().is_empty() {"; crates/mu-tui/src/search_view.rs:651 — "if self.in_review() \|\| !self.keep_range() {"; crates/mu-tui/tests/search_view.rs:1498 — "assert_eq!(counts, [Some(3); 4]);"; crates/mu-tui/tests/search_view.rs:1512 — "assert_eq!((selected(&app), count), (Some("t1"), Some(3)));"; crates/mu-tui/tests/search_view.rs:1531 — "assert_eq!(search_row(&mut app), "> type to find");" |  | 5 |
| The marks stay until the view closes | MET | crates/mu-tui/src/search_view.rs:228 — "marks: BTreeMap<u64, FoundLine>,"; crates/mu-tui/src/view.rs:616 — "if view.is_marked(row.line) {"; crates/mu-tui/tests/search_view.rs:1561 — "assert_eq!(marked(&mut app), Some(1));"; crates/mu-tui/tests/search_view.rs:1549 — "assert_eq!(marked_rows(&mut app), ["a cave"]);"; crates/mu-tui/tests/search_view.rs:1581 — "assert_eq!(marked_rows(&mut app), [] as [&str; 0]);" |  | 5 |
| The frame counts the marked lines | MET | crates/mu-tui/src/search_view.rs:541 — "let new = ranged.filter(\|line\| !self.marks.contains_key(&line.seq));"; crates/mu-tui/src/search_view.rs:876 — "let marked = (count > 0).then(\|\| format!("{count} marked"));"; crates/mu-tui/tests/search_view.rs:1593 — "assert_eq!(marked(&mut app), Some(3));" |  | 5 |
| A quote holds at most 1000 marked lines | MET | crates/mu-tui/src/search_view.rs:571 — "} else if self.marks.len() >= MARKS_MAX {"; crates/mu-tui/src/search_view.rs:598 — "if self.marked_count() > MARKS_MAX {"; crates/mu-tui/src/search_view.rs:813 — "if self.range_len() > RANGE_ASKS_MAX {"; crates/mu-tui/tests/search_view.rs:1608 — "assert!(warned_after_close(&mut app, &journal, TOO_MANY));"; crates/mu-tui/tests/search_view.rs:1641 — "assert_eq!((selected(&app), count), (Some("t1000"), Some(1000)));"; crates/mu-tui/tests/search_view.rs:1629 — "assert_eq!((selected(&app), count), (Some("t201"), Some(1000)));" |  | 5 |
| A key opens the review step | MET | crates/mu-tui/src/search_view.rs:419 — "let lines = self.marks.values().map(Shown::plain).collect();"; crates/mu-tui/src/search_view.rs:416 — "self.warning = Some(NO_MARK);"; crates/mu-tui/tests/search_view.rs:1789 — "assert_eq!(list_rows(&mut app), ["one", "three"]);"; crates/mu-tui/tests/search_view.rs:1815 — "assert!(plain.iter().zip(&red).all(\|(now, then)\| now != then));"; crates/mu-tui/tests/search_view.rs:1825 — "assert_eq!(draw(&mut app), before);" |  | 5 |
| The review step names what goes to the game | MET | crates/mu-tui/src/search_view.rs:836 — ".map_or((0, 0, 0), \|plan\| (plan.lines, plan.texts, plan.wait_ms));"; crates/mu-tui/src/update.rs:716 — "let of_world = \|prefix: String\| core.quote_plan(world.clone(), lines.clone(), prefix);"; crates/mu-tui/tests/search_view.rs:1833 — "for part in ["Quote", "alpha/aria", "3 lines", "2 sends", "wait 500 ms"] {"; crates/mu-tui/tests/search_view.rs:1845 — "for part in ["1 line,", "1 send,", "wait 1000 ms"] {" |  | 5 |
| The review step edits the prefix | MET | crates/mu-tui/src/search_view.rs:480 — "prefix.extend(text.chars().filter(\|c\| !c.is_control()).take(room));"; crates/mu-tui/src/search_view.rs:469 — "self.prefix = Some(plan.prefix.chars().take(PREFIX_MAX).collect());"; crates/mu-tui/src/view.rs:557 — "Span::styled(view.hint(), styles.filter),"; crates/mu-tui/tests/search_view.rs:1873 — "assert!(top.contains("2 sends"), "{top}");"; crates/mu-tui/tests/search_view.rs:1880 — "assert_eq!(search_row(&mut app), format!("> {}", "a".repeat(64)));"; crates/mu-tui/tests/search_view.rs:1890 — "assert_eq!(search_row(&mut app), "> say");" |  | 5 |
| Enter in the review step sends the quote | PARTIAL | crates/mu-tui/src/update.rs:751 — "let took = model.core().quote(world, lines, prefix);"; crates/mu-tui/src/update.rs:1213 — "if view.in_review() {"; crates/mu-tui/tests/search_view.rs:1905 — "assert_eq!(sends_of(&effects), [(ARIA, "@emit one")]);"; crates/mu-tui/tests/search_view.rs:1930 — "assert_eq!(title(&app), Some("Quote"));"; crates/mu-tui/tests/search_view.rs:1948 — "assert_eq!(draw(&mut app), before);" | The code holds: send_quote gives the core the quote and closes the view only when the core took it, and mark, range, next_kinds, find and review return in the review step. But the only test of the scenario "The keys of the marks in the review step" passes with those guards removed, because the review step draws no state that they change (ver-1). So no test fails without the rule that these entries do nothing in the review step. | 5 |
| The review step moves with the selection | MET | crates/mu-tui/src/search_view.rs:422 — "selected: self.selected.replace(0),"; crates/mu-tui/src/search_view.rs:800 — "// The review step reads no line from the journal."; crates/mu-tui/tests/search_view.rs:1956 — "assert_eq!(selected(&app), Some("two"));"; crates/mu-tui/tests/search_view.rs:1791 — "assert_eq!(selected(&app), Some("one"));" |  | 5 |
| Esc drops an open range and leaves the review step | MET | crates/mu-tui/src/search_view.rs:613 — "self.end_review() \|\| self.range.take().is_some()"; crates/mu-tui/src/update.rs:1152 — "\|\| open.search_view_mut().is_some_and(SearchView::leave)"; crates/mu-tui/tests/search_view.rs:1973 — "(Some("Search"), Some("t7"), Some(1))"; crates/mu-tui/tests/search_view.rs:1987 — "assert_eq!(list_rows(&mut app), ["one", "a dragon"]);"; crates/mu-tui/tests/search_view.rs:1990 — "assert_eq!(marked(&mut app), Some(1));" |  | 5 |
| The marks have modal entries | MET | crates/mu-tui/src/keymap.rs:521 — "keymap.bind(Chord::ctrl('t'), EntryId::of("search-mark"));"; crates/mu-tui/src/search_view.rs:412 — "if self.in_review() \|\| self.selected.is_none() \|\| !self.keep_range() {"; crates/mu-config/src/entries.rs:265 — "modal("search-mark"),"; crates/mu-tui/tests/search_view.rs:1997 — "bind_keys(&mut app, &[(KeyContext::Modal, &[("f3", "search-mark")])]);"; crates/mu-tui/tests/search_view.rs:2025 — "assert!(!bottom.contains("marked"), "{bottom}");" |  | 5 |
| The entry search opens the search view | MET | crates/mu-tui/src/update.rs:1349 — "open_search(model, "search", SearchKinds::All, text.as_deref());"; crates/mu-tui/src/update.rs:683 — "let warning = format!("{entry} needs a world in focus");"; crates/mu-tui/tests/search_view.rs:464 — "assert_eq!(selected(&app), Some("The dragon enters the cave."));"; crates/mu-tui/tests/search_view.rs:450 — "let warning = support::warning("search needs a world in focus");" |  | 5 |
| The newest line is at the bottom | MET | crates/mu-tui/src/search_view.rs:276 — "asks: vec![Ask::Newest(kinds)],"; crates/mu-tui/src/search_view.rs:727 — "self.selected = end.map(\|_\| after.saturating_sub(1));"; crates/mu-tui/tests/search_view.rs:587 — "assert_eq!(rows, ["one", "two", "three"]);"; crates/mu-tui/tests/search_view.rs:595 — "assert_eq!((reversed(two), reversed(three)), (false, true));" |  | 5 |
| The search row holds the search text | MET | crates/mu-tui/src/update.rs:394 — "open.type_text(clean.split('\\n').next().unwrap_or_default());"; crates/mu-tui/src/view.rs:557 — "Span::styled(view.hint(), styles.filter),"; crates/mu-tui/tests/search_view.rs:889 — "assert_eq!(search_row(&mut app), "> dragon");" |  | 5 |
| A key cycles the kinds of line | MET | crates/mu-tui/src/search_view.rs:657 — "SearchKinds::Ic => SearchKinds::Sent,"; crates/mu-tui/src/search_view.rs:664 — "Some(line) => Ask::Around(line.seq, self.kinds),"; crates/mu-tui/tests/search_view.rs:832 — "assert_eq!(selected(&app), Some("Bob pages: hi"));"; crates/mu-tui/tests/search_view.rs:871 — "assert_eq!(selected(&app), Some("t20"));" |  | 5 |
| The view reads older and newer lines from the journal | MET | crates/mu-tui/src/search_view.rs:816 — "if down && before.is_some() && before == count.checked_sub(1) {"; crates/mu-tui/src/search_view.rs:819 — "} else if self.selected == Some(0) && self.info.older {"; crates/mu-model/src/state/search.rs:18 — "const LINES_MAX: usize = 1000;"; crates/mu-tui/tests/search_view.rs:1002 — "assert_eq!(selected(&app), Some("t101"));"; crates/mu-tui/tests/search_view.rs:1010 — "assert_eq!(list_rows(&mut app), ["t1", "t2"]);"; crates/mu-tui/tests/search_view.rs:1020 — "assert_eq!(selected(&app), Some("t1500"));" |  | 5 |
| The search view uses the modal context | MET | crates/mu-tui/src/update.rs:551 — "if open.search_view().is_some() && bound.is_none() && opens("search") {"; crates/mu-tui/src/update.rs:481 — "open.type_text(c.encode_utf8(&mut [0; 4]));"; crates/mu-tui/tests/search_view.rs:1066 — "assert_eq!(found(&app).text(), "abc");"; crates/mu-tui/tests/search_view.rs:1076 — "assert_eq!(search_row(&mut app), "> dragon");"; crates/mu-tui/tests/search_view.rs:1089 — "assert_eq!(press(&mut app, KeyCode::Up, Modifiers::ALT), []);" |  | 5 |
| The search view takes the room next to the editor | MET | crates/mu-tui/src/update.rs:691 — "if !view.has_room(model.screen_rect()) {"; crates/mu-tui/src/view.rs:153 — ".is_some_and(\|open\| !open.has_room(area))"; crates/mu-tui/tests/search_view.rs:1238 — "assert_eq!(area.bottom() + 1, editor.y);"; crates/mu-tui/tests/search_view.rs:1258 — "assert_eq!((title(&app), app.input()), (None, "a\\nb".to_owned()));" |  | 5 |
| A failed search says so | MET | crates/mu-tui/src/model.rs:225 — "let warning = format!("the search failed: {reason}");"; crates/mu-tui/src/search_view.rs:359 — "self.failed = Some(text);"; crates/mu-model/src/state/search.rs:303 — "self.waits.clear();"; crates/mu-tui/tests/search_view.rs:2054 — "assert_eq!(update(&mut app, failed), []);"; crates/mu-tui/tests/search_view.rs:2055 — "assert_eq!(selected(&app), Some("t500"));" |  | 5 |
| The top row counts the sends that wait | MET | crates/mu-model/src/state.rs:356 — "waiting: count(self.session.sends().waiting(world.id()) + self.paced.kept(world.id())),"; crates/mu-client/src/sends.rs:145 — ".map_or(0, \|queue\| queue.len().saturating_sub(1))"; crates/mu-model/src/texts.rs:51 — "if self.paced.runs(&id) {"; crates/mu-tui/src/view.rs:963 — "for count in [paced, waiting] {"; crates/mu-tui/tests/app.rs:1341 — "assert_eq!(top(&mut app), "[alpha/aria] (2 waiting) beta/bryn*");"; crates/mu-tui/tests/send.rs:161 — ""[alpha/aria] (sending 1/2) (1 waiting)".to_owned()," |  | 5 |
| The top row shows a paced send | MET | crates/mu-model/src/state/paced.rs:188 — "current: count((paced.taken + 1).min(paced.total)),"; crates/mu-model/src/state/paced.rs:255 — "let paced = self.worlds.remove(world)?;"; crates/mu-tui/src/view.rs:947 — "format!(" (sending {}/{})", paced.current, paced.total)"; crates/mu-tui/tests/send.rs:130 — ""[alpha/aria] (sending 1/2)","; crates/mu-tui/tests/send.rs:141 — "assert_eq!(top(&mut app), "alpha/aria (sending 1/2) [beta/bryn]");" |  | 5 |
| The table quote sets how a world takes a quote | MET | crates/mu-core/src/world/check.rs:283 — "if prefix.chars().count() > MAX_QUOTE_PREFIX_CHARS {"; crates/mu-core/src/world/check.rs:307 — "if value.is_some_and(\|value\| value > max) {"; crates/mu-core/src/world/layer.rs:319 — "#[serde(deny_unknown_fields)]"; crates/mu-core/src/world/check.rs:469 — "if let Some(quote) = &fields.quote {"; crates/mu-cli/tests/world_config.rs:994 — "for text in [&"é".repeat(65), "a\\\\t"] {"; crates/mu-cli/tests/world_config.rs:1002 — "("max_bytes", [0, 65_536], [65_537, -1]),"; crates/mu-cli/tests/world_config.rs:1019 — "&with_quote("delay = 5").list()," |  | 5 |
| The escape table of a quote | MET | crates/mu-core/src/world/check.rs:320 — "if entries.len() > MAX_QUOTE_ITEMS {"; crates/mu-core/src/world/check.rs:332 — "if !(1..=MAX_ESCAPE_VALUE_CHARS).contains(&value.chars().count()) {"; crates/mu-core/src/world/check.rs:337 — "if value.chars().any(char::is_control) {"; crates/mu-cli/tests/world_config.rs:1031 — "r#""x" = "éééééééé""#,"; crates/mu-cli/tests/world_config.rs:1042 — "r#""x" = "a\\tb""#,"; crates/mu-cli/tests/world_config.rs:1062 — "fails_naming(&table(33), &["games/alpha.toml", "quote.escape"]);" |  | 5 |
| The exclude patterns of a quote | MET | crates/mu-core/src/world/check.rs:349 — "if patterns.len() > MAX_QUOTE_ITEMS {"; crates/mu-core/src/world/check.rs:360 — "if text.is_empty() {"; crates/mu-core/src/world/check.rs:363 — "crate::rules::compile(text)"; crates/mu-cli/tests/world_config.rs:1067 — "for text in ["^(", ""] {"; crates/mu-cli/tests/world_config.rs:1079 — "fails_naming(&list(33).list(), &["games/alpha.toml", "quote.exclude"]);" |  | 5 |
| A later layer replaces a field of quote | MET | crates/mu-core/src/world/layer.rs:302 — "#[serde(from = "Vec<(String, String)>", into = "Vec<(String, String)>")]"; figment2@0.11.5:src/coalesce.rs:60 — "Order::Merge => other,"; crates/mu-core/src/world/resolve.rs:330 — "wait_ms: Some(Quote::DEFAULT_WAIT_MS),"; crates/mu-cli/src/world.rs:617 — ""quote.prefix" => world.quote.prefix().into(),"; crates/mu-cli/tests/world_config.rs:1088 — ""escape = { \\"%\\" = \\"%%\\" } # games/alpha.toml","; crates/mu-cli/tests/world_config.rs:1104 — ""prefix = \\"\\" # characters/alpha/aria.toml","; crates/mu-cli/tests/world_config.rs:1124 — ""wait_ms = 1000 # default"," |  | 5 |
| The quote values of the built-in types | MET | crates/mu-core/src/world/types/tinymux.toml:38 — "prefix = "@emit ""; crates/mu-core/src/world/types/tinymux.toml:43 — "'\\' = '\\\\'"; crates/mu-core/src/world/layer.rs:448 — "struct QuirkQuote {"; crates/mu-cli/tests/world_config.rs:1147 — "assert_eq!(escape.len(), 12, "{text}");"; crates/mu-cli/tests/world_config.rs:1169 — "for line in ["prefix = \\"\\" # default", "max_bytes = 0 # default"] {"; crates/mu-core/tests/world_config.rs:508 — "let error = parse_quirks("tinymux", text).unwrap_err().to_string();" |  | 5 |
| Built-in types set only quirks and line rules | MET | crates/mu-core/src/world/layer.rs:439 — "quote: Option<QuirkQuote>,"; crates/mu-core/src/world/builtin.rs:72 — "let quirks: Quirks = parse(&origin, text, LAYER_HIDDEN)?;"; crates/mu-core/tests/world_config.rs:431 — "assert_eq!(rest, LayerFields::default(), "{}", layer.origin);"; crates/mu-cli/tests/world_config.rs:1964 — "fails_naming(&config.list(), &["types/tinymux.toml", "tinymux"]);"; crates/mu-cli/tests/world_config.rs:1213 — "has_line(&text, "line_break = \\"%r\\"");" |  | 5 |
| ListWorlds gives the quote values of each world | MET | crates/mu-server/src/service.rs:996 — "&self.portal.quote(&id).unwrap_or_default(),"; crates/mu-server/src/convert.rs:90 — "quote: Some(quote_values(quote)).into(),"; crates/mu-core/src/world/quote.rs:46 — "wait_ms: fields.wait_ms.unwrap_or(Self::DEFAULT_WAIT_MS),"; crates/mu-cli/tests/worlds.rs:535 — "(("@emit ".to_owned(), 12, 3000, 500), Some("\\\\%"))"; crates/mu-cli/tests/worlds.rs:549 — "assert_eq!(values, (String::new(), 0, 0, 1000));"; crates/mu-cli/tests/worlds.rs:557 — "assert_eq!(values, (String::new(), 0, 0, 0));"; crates/mu-cli/tests/world_reload.rs:269 — "("say ", "pose ")" |  | 5 |
| A reload applies the quote values of a changed world | MET | crates/mu-core/src/world/mod.rs:712 — "\|\| *quote != old.quote"; crates/mu-core/src/world/quote.rs:96 — "self.prefix == other.prefix"; crates/mu-core/src/session.rs:309 — "quote: self.world.quote.clone(),"; crates/mu-core/src/session.rs:768 — "self.parts.router.changed();"; crates/mu-core/src/portal.rs:437 — "quote: published.quote.clone(),"; crates/mu-cli/tests/world_reload.rs:299 — "assert!(start < after, "{start} {after}");"; crates/mu-cli/tests/world_reload.rs:305 — "assert_eq!(game.connects(), 1);"; crates/mu-core/src/world/mod.rs:870 — "assert!(changes.live, "{field}");" |  | 5 |
| A fake world has the quote table of the global layer | MET | crates/mu-cli/src/server.rs:457 — "quote: host.global_quote().clone(),"; crates/mu-core/src/world/resolve.rs:153 — "Quote::new(fields).map_err(\|error\| ConfigError::of_field(&layer.origin, &error))?"; crates/mu-cli/tests/worlds.rs:568 — "assert_eq!(values, ("@emit ".to_owned(), 0, 100, 1000));"; crates/mu-cli/tests/worlds.rs:575 — "assert_eq!(values, (String::new(), 0, 0, 1000));" |  | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The call of a search for IC lines | crates/mu-model/tests/search.rs: the_call_of_a_search_for_ic_lines; crates/mu-model/src/calls.rs: a_call_for_the_ic_lines_sets_ic_and_names_no_kind | covered | pass | 5 |
| The next page | crates/mu-model/tests/search.rs: the_next_page | covered | pass | 5 |
| A search for kinds stays as it was | crates/mu-model/tests/search.rs: a_search_for_kinds_stays_as_it_was; crates/mu-model/src/calls.rs: a_call_for_the_ic_lines_sets_ic_and_names_no_kind | covered | pass | 5 |
| The IC lines around an event | crates/mu-model/tests/search.rs: the_ic_lines_around_an_event | covered | pass | 5 |
| Older IC lines | crates/mu-model/tests/search.rs: older_ic_lines | covered | pass | 5 |
| The sent lines around an event | crates/mu-model/tests/search.rs: the_sent_lines_around_an_event | covered | pass | 5 |
| The newest lines | crates/mu-model/tests/search.rs: the_newest_lines | covered | pass | 5 |
| Newer lines after the newest | crates/mu-model/tests/search.rs: newer_lines_after_the_newest | covered | pass | 5 |
| The newest lines of a world that does not show | crates/mu-model/tests/search.rs: the_newest_lines_of_a_world_that_does_not_show | covered | pass | 5 |
| The matched characters of a held line | crates/mu-model/tests/search.rs: the_matched_characters_of_a_held_line | covered | pass | 5 |
| An empty search text | crates/mu-model/tests/search.rs: an_empty_search_text | covered | pass | 5 |
| The text stays for new lines | crates/mu-model/tests/search.rs: the_text_stays_for_new_lines | covered | pass | 5 |
| A find toward older lines | crates/mu-model/tests/search.rs: a_find_toward_older_lines | covered | pass | 5 |
| A find that gives a held line | crates/mu-model/tests/search.rs: a_find_that_gives_a_held_line | covered | pass | 5 |
| A find that gives a line far away | crates/mu-model/tests/search.rs: a_find_that_gives_a_line_far_away | covered | pass | 5 |
| A find toward newer lines | crates/mu-model/tests/search.rs: a_find_toward_newer_lines | covered | pass | 5 |
| A find that gives no line | crates/mu-model/tests/search.rs: a_find_that_gives_no_line | covered | pass | 5 |
| A find with no event | crates/mu-model/tests/search.rs: a_find_with_no_event | covered | pass | 5 |
| A find with an empty search text | crates/mu-model/tests/search.rs: a_find_with_an_empty_search_text | covered | pass | 5 |
| A find for the IC lines | crates/mu-model/tests/search.rs: a_find_for_the_ic_lines | covered | pass | 5 |
| A find in two calls | crates/mu-model/tests/search.rs: a_find_in_two_calls | covered | pass | 5 |
| Three quick finds | crates/mu-model/tests/search.rs: three_quick_finds | covered | pass | 5 |
| A closed view drops the find | crates/mu-model/tests/search.rs: a_closed_view_drops_the_find | covered | pass | 5 |
| The two calls | crates/mu-model/tests/search.rs: the_two_calls | covered | pass | 5 |
| A world that does not show | crates/mu-model/tests/search.rs: a_world_that_does_not_show | covered | pass | 5 |
| The search stays | crates/mu-model/tests/search.rs: the_search_stays | covered | pass | 5 |
| The order of the journal | crates/mu-model/tests/search.rs: the_order_of_the_journal | covered | pass | 5 |
| The server is gone | crates/mu-model/tests/search.rs: the_server_is_gone | covered | pass | 5 |
| A find that fails | crates/mu-model/tests/search.rs: a_find_that_fails | covered | pass | 5 |
| An open search | crates/mu-model/tests/search.rs: an_open_search | covered | pass | 5 |
| Open lines with no find | crates/mu-model/tests/search.rs: open_lines_with_no_find | covered | pass | 5 |
| The part shows with its source | crates/mu-cli/tests/config_store.rs: the_part_shows_with_its_source | covered | pass | 5 |
| A marked row and the selected row | crates/mu-tui/tests/search_view.rs: a_marked_row_and_the_selected_row | partial | pass | 5 |
| A marked row that is selected | crates/mu-tui/tests/search_view.rs: a_marked_row_that_is_selected | covered | pass | 5 |
| A layer sets the part | crates/mu-tui/tests/search_view.rs: a_layer_sets_the_part | covered | pass | 5 |
| Ctrl+R again | crates/mu-tui/tests/history_search.rs: ctrl_r_again_moves_up | covered | pass | 5 |
| Another key moves the selection | crates/mu-tui/tests/history_search.rs: another_key_moves_the_selection | covered | pass | 5 |
| A move with no match | crates/mu-tui/tests/history_search.rs: a_move_with_no_match | covered | pass | 5 |
| A page and the ends of the list | crates/mu-tui/tests/history_search.rs: a_page_and_the_ends_of_the_list | covered | pass | 5 |
| The key of the search and a plain letter | crates/mu-tui/tests/history_search.rs: the_key_of_the_search_wins_over_a_plain_letter | covered | pass | 5 |
| A printable key types its character | crates/mu-tui/tests/history_search.rs: a_printable_key_types_its_character | covered | pass | 5 |
| The table of the modal keys wins | crates/mu-tui/tests/history_search.rs: the_modal_table_wins_over_the_key_of_the_search | covered | pass | 5 |
| Up and Down | crates/mu-tui/tests/history_search.rs: up_and_down | covered | pass | 5 |
| A move stops at each end | crates/mu-tui/tests/history_search.rs: a_move_stops_at_each_end | covered | pass | 5 |
| A key of the search view under the key of the search | crates/mu-tui/tests/history_search.rs: a_key_of_the_search_view_under_the_key_of_the_search | covered | pass | 5 |
| Up and Down | crates/mu-tui/tests/search_view.rs: up_and_down | covered | pass | 5 |
| A line of two rows | crates/mu-tui/tests/search_view.rs: a_line_of_two_rows | partial | pass | 5 |
| The leader opens the help | crates/mu-tui/tests/app.rs: the_leader_opens_the_help | covered | pass | 5 |
| The leader starts arrange mode | crates/mu-tui/tests/arrange.rs: the_leader_starts_arrange_mode | covered | pass | 5 |
| Each default key of an entry still works | crates/mu-tui/tests/app.rs: each_default_chord_still_works | covered | pass | 5 |
| The leader opens a quote | crates/mu-tui/tests/app.rs: the_leader_opens_a_quote | covered | pass | 5 |
| The leader stops a send | crates/mu-tui/tests/app.rs: the_leader_stops_a_send | covered | pass | 5 |
| The order of the journal | crates/mu-model/tests/quote.rs: the_order_of_the_journal | covered | pass | 5 |
| A sent line | crates/mu-model/tests/quote.rs: a_sent_line | covered | pass | 5 |
| A line of another world | crates/mu-model/tests/quote.rs: a_line_of_another_world | covered | pass | 5 |
| No color | crates/mu-model/tests/quote.rs: no_color | covered | pass | 5 |
| The escape table | crates/mu-model/tests/quote.rs: the_escape_table | covered | pass | 5 |
| A character with no key | crates/mu-model/tests/quote.rs: a_character_with_no_key | covered | pass | 5 |
| Three lines and an empty line | crates/mu-model/tests/quote.rs: three_lines_and_an_empty_line | covered | pass | 5 |
| An escape of the space | crates/mu-model/tests/quote.rs: an_escape_of_the_space | covered | pass | 5 |
| A size limit and no line break | crates/mu-model/tests/quote.rs: a_size_limit_and_no_line_break | covered | pass | 5 |
| Two groups | crates/mu-model/tests/quote.rs: two_groups | covered | pass | 5 |
| A size that equals the limit | crates/mu-model/tests/quote.rs: a_size_that_equals_the_limit | covered | pass | 5 |
| One byte over the limit | crates/mu-model/tests/quote.rs: one_byte_over_the_limit | covered | pass | 5 |
| The size counts bytes after the escape | crates/mu-model/tests/quote.rs: the_size_counts_bytes_after_the_escape | covered | pass | 5 |
| A long line between two short lines | crates/mu-model/tests/quote.rs: a_long_line_between_two_short_lines | covered | pass | 5 |
| An empty line between two paragraphs | crates/mu-model/tests/quote.rs: an_empty_line_between_two_paragraphs | covered | pass | 5 |
| An empty line at the edge of a group | crates/mu-model/tests/quote.rs: an_empty_line_at_the_edge_of_a_group | covered | pass | 5 |
| The count of the lines | crates/mu-model/tests/quote.rs: the_count_of_the_lines | covered | pass | 5 |
| The prefix | crates/mu-model/tests/quote.rs: the_prefix | covered | pass | 5 |
| Only empty lines | crates/mu-model/tests/quote.rs: only_empty_lines | covered | pass | 5 |
| The plan of a quote | crates/mu-model/tests/quote.rs: the_plan_of_a_quote | covered | pass | 5 |
| An empty line inside a group counts | crates/mu-model/tests/quote.rs: an_empty_line_inside_a_group_counts | covered | pass | 5 |
| A world with no quote value | crates/mu-model/tests/quote.rs: a_world_with_no_quote_value | covered | pass | 5 |
| A world with the wait 0 | crates/mu-model/tests/quote.rs: a_world_with_the_wait_0 | covered | pass | 5 |
| The texts go with the wait of the world | crates/mu-model/tests/quote.rs: the_texts_go_with_the_wait_of_the_world | covered | pass | 5 |
| A world with a running send | crates/mu-model/tests/quote.rs: a_world_with_a_running_send | covered | pass | 5 |
| A line with another stream | crates/mu-cli/tests/search.rs: a_line_with_another_stream | covered | pass | 5 |
| A line with the stream main and another stream | crates/mu-cli/tests/search.rs: a_line_with_the_stream_main_and_another_stream | covered | pass | 5 |
| A request with no field | crates/mu-cli/tests/search.rs: a_request_with_no_field | covered | pass | 5 |
| The query still applies | crates/mu-cli/tests/search.rs: the_query_still_applies | covered | pass | 5 |
| A pattern drops a line | crates/mu-cli/tests/search.rs: a_pattern_drops_a_line | covered | pass | 5 |
| A line with a color | crates/mu-cli/tests/search.rs: a_line_with_a_color | covered | pass | 5 |
| A pattern that comes after the line | crates/mu-cli/tests/search.rs: a_pattern_that_comes_after_the_line | covered | pass | 5 |
| Each world has its own patterns | crates/mu-cli/tests/search.rs: each_world_has_its_own_patterns | covered | pass | 5 |
| A world that the configuration no longer has | crates/mu-cli/tests/search.rs: a_world_that_the_configuration_no_longer_has | covered | pass | 5 |
| A pattern sees only the first KiB | crates/mu-cli/tests/search.rs: a_pattern_sees_only_the_first_kib | covered | pass | 5 |
| A pattern that backtracks too much | crates/mu-cli/tests/search.rs: a_pattern_that_backtracks_too_much | covered | pass | 5 |
| The kinds with the field | crates/mu-cli/tests/search.rs: the_kinds_with_the_field | covered | pass | 5 |
| A search through dropped lines | crates/mu-cli/tests/search.rs: a_search_through_dropped_lines | covered | pass | 5 |
| A call that passes the limit | crates/mu-core/src/rules.rs: a_call_that_passes_the_limit | covered | pass | 5 |
| A slow pattern is off for the rest of the call | crates/mu-core/src/rules.rs: a_slow_pattern_is_off_for_the_rest_of_the_call | covered | pass | 5 |
| A match outside the lock | crates/mu-core/src/journal/contract.rs: a_match_outside_the_lock | covered | pass | 5 |
| Two lines with each escaped character | crates/mu-server/tests/live_games.rs: tinymux (quote_groups, first group) | covered | pass | 5 |
| A group of the size of the limit | crates/mu-server/tests/live_games.rs: tinymux (quote_groups, group of the limit) | covered | pass | 5 |
| The wait after the answer | crates/mu-model/tests/paced.rs: the_wait_after_the_answer; crates/mu-model/src/calls.rs: a_paced_wait_gives_its_input_after_its_time | covered | pass | 5 |
| No wait | crates/mu-model/tests/paced.rs: no_wait | covered | pass | 5 |
| The focus moves | crates/mu-model/tests/paced.rs: the_focus_moves | covered | pass | 5 |
| The edges of the count | crates/mu-model/tests/paced.rs: the_edges_of_the_count | covered | pass | 5 |
| The edges of the wait | crates/mu-model/tests/paced.rs: the_edges_of_the_wait | covered | pass | 5 |
| A second paced send to the same world | crates/mu-model/tests/paced.rs: a_second_paced_send_to_the_same_world | covered | pass | 5 |
| A typed text with no answer | crates/mu-model/tests/paced.rs: a_typed_text_with_no_answer | covered | pass | 5 |
| A world that is down | crates/mu-model/tests/paced.rs: a_world_that_is_down | covered | pass | 5 |
| A world that the core does not have | crates/mu-model/tests/paced.rs: a_world_that_the_core_does_not_have | covered | pass | 5 |
| A text that starts with a slash | crates/mu-model/tests/paced.rs: a_text_that_starts_with_a_slash | covered | pass | 5 |
| The history | crates/mu-model/tests/paced.rs: the_history | covered | pass | 5 |
| A typed line during a paced send | crates/mu-model/tests/paced.rs: a_typed_line_during_a_paced_send | covered | pass | 5 |
| Another world | crates/mu-model/tests/paced.rs: another_world | covered | pass | 5 |
| A command during a paced send | crates/mu-model/tests/paced.rs: a_command_during_a_paced_send | covered | pass | 5 |
| The server refuses the second text | crates/mu-model/tests/paced.rs: the_server_refuses_the_second_text | covered | pass | 5 |
| No answer in time | crates/mu-model/tests/paced.rs: no_answer_in_time | covered | pass | 5 |
| The server stops | crates/mu-model/tests/paced.rs: the_server_stops | covered | pass | 5 |
| The stream ends with a text at the server | crates/mu-model/tests/paced.rs: the_stream_ends_with_a_text_at_the_server | covered | pass | 5 |
| A stop between two texts | crates/mu-model/tests/paced.rs: a_stop_between_two_texts | covered | pass | 5 |
| A stop with a text at the server | crates/mu-model/tests/paced.rs: a_stop_with_a_text_at_the_server | covered | pass | 5 |
| No paced send | crates/mu-model/tests/paced.rs: no_paced_send | covered | pass | 5 |
| The paced send of another world goes on | crates/mu-model/tests/paced.rs: the_paced_send_of_another_world_goes_on | covered | pass | 5 |
| The last text | crates/mu-model/tests/paced.rs: the_last_text | covered | pass | 5 |
| The second of three texts | crates/mu-model/tests/paced.rs: the_second_of_three_texts | covered | pass | 5 |
| A change for each step | crates/mu-model/tests/paced.rs: a_change_for_each_step | covered | pass | 5 |
| The lines between two matches | crates/mu-tui/tests/search_view.rs: the_lines_between_two_matches | covered | pass | 5 |
| The colors of the game | crates/mu-tui/tests/search_view.rs: the_colors_of_the_game | covered | pass | 5 |
| A long line wraps | crates/mu-tui/tests/search_view.rs: a_long_line_wraps | covered | pass | 5 |
| The sent lines show with the game lines | crates/mu-tui/tests/search_view.rs: the_sent_lines_show_with_the_game_lines | covered | pass | 5 |
| The pane stays | crates/mu-tui/tests/search_view.rs: the_pane_stays | covered | pass | 5 |
| A world with no sent line | crates/mu-tui/tests/search_view.rs: a_world_with_no_sent_line | covered | pass | 5 |
| A read that still runs | crates/mu-tui/tests/search_view.rs: a_read_that_still_runs | covered | pass | 5 |
| Each character moves the selection | crates/mu-tui/tests/search_view.rs: each_character_moves_the_selection | covered | pass | 5 |
| Backspace keeps the selection | crates/mu-tui/tests/search_view.rs: backspace_keeps_the_selection | covered | pass | 5 |
| No line matches | crates/mu-tui/tests/search_view.rs: no_line_matches | covered | pass | 5 |
| A match far before the loaded lines | crates/mu-tui/tests/search_view.rs: a_match_far_before_the_loaded_lines | covered | pass | 5 |
| The selected line matches | crates/mu-tui/tests/search_view.rs: the_selected_line_matches | covered | pass | 5 |
| Enter goes to the older match | crates/mu-tui/tests/search_view.rs: enter_goes_to_the_older_match | covered | pass | 5 |
| Ctrl+P and Ctrl+N | crates/mu-tui/tests/search_view.rs: ctrl_p_and_ctrl_n | covered | pass | 5 |
| Enter with an empty search text | crates/mu-tui/tests/search_view.rs: enter_with_an_empty_search_text | covered | pass | 5 |
| A find that still runs | crates/mu-tui/tests/search_view.rs: a_find_that_still_runs | covered | pass | 5 |
| No older match | crates/mu-tui/tests/search_view.rs: no_older_match | covered | pass | 5 |
| No newer match | crates/mu-tui/tests/search_view.rs: no_newer_match | covered | pass | 5 |
| A move clears the note | crates/mu-tui/tests/search_view.rs: a_move_clears_the_note | covered | pass | 5 |
| The matched characters | crates/mu-tui/tests/search_view.rs: the_matched_characters | covered | pass | 5 |
| A match in a line that is not selected | crates/mu-tui/tests/search_view.rs: a_match_in_a_line_that_is_not_selected | covered | pass | 5 |
| An erased search text | crates/mu-tui/tests/search_view.rs: an_erased_search_text | covered | pass | 5 |
| The world and the kinds | crates/mu-tui/tests/search_view.rs: the_world_and_the_kinds | covered | pass | 5 |
| The time of a line | crates/mu-tui/tests/search_view.rs: the_time_of_a_line | covered | pass | 5 |
| The date follows the selection | crates/mu-tui/tests/search_view.rs: the_date_follows_the_selection | covered | pass | 5 |
| One Esc | crates/mu-tui/tests/search_view.rs: one_esc | covered | pass | 5 |
| A new search starts empty | crates/mu-tui/tests/search_view.rs: a_new_search_starts_empty | covered | pass | 5 |
| A new line does not come into the view | crates/mu-tui/tests/search_view.rs: a_new_line_does_not_come_into_the_view | covered | pass | 5 |
| The world leaves the list | crates/mu-tui/tests/search_view.rs: the_world_leaves_the_list | covered | pass | 5 |
| A new journal | crates/mu-tui/tests/search_view.rs: a_new_journal | covered | pass | 5 |
| Another key for the kinds | crates/mu-tui/tests/search_view.rs: another_key_for_the_kinds | covered | pass | 5 |
| Another key for the older match | crates/mu-tui/tests/search_view.rs: another_key_for_the_older_match | covered | pass | 5 |
| A modal entry is no command | crates/mu-tui/tests/search_view.rs: a_modal_entry_is_no_command | covered | pass | 5 |
| The find keys in the list of commands | crates/mu-tui/tests/search_view.rs: the_find_keys_in_the_list_of_commands | covered | pass | 5 |
| A key of the panes in the view | crates/mu-tui/tests/search_view.rs: a_key_of_the_panes_in_the_view | covered | pass | 5 |
| A layer that binds the entry | crates/mu-tui/tests/search_view.rs: a_layer_that_binds_the_entry | covered | pass | 5 |
| Ctrl+A with the built-in keys | crates/mu-tui/tests/search_view.rs: ctrl_a_with_the_built_in_keys | covered | pass | 5 |
| The command opens the view | crates/mu-tui/tests/search_view.rs: the_command_opens_the_view | covered | pass | 5 |
| The quote command gives the text | crates/mu-tui/tests/search_view.rs: the_quote_command_gives_the_text | covered | pass | 5 |
| No world has the focus | crates/mu-tui/tests/search_view.rs: no_world_has_the_focus | covered | pass | 5 |
| A mark and its removal | crates/mu-tui/tests/search_view.rs: a_mark_and_its_removal | covered | pass | 5 |
| A mark on a sent line | crates/mu-tui/tests/search_view.rs: a_mark_on_a_sent_line | covered | pass | 5 |
| A range that grows and shrinks | crates/mu-tui/tests/search_view.rs: a_range_that_grows_and_shrinks | covered | pass | 5 |
| A range upward and downward of its start | crates/mu-tui/tests/search_view.rs: a_range_upward_and_downward_of_its_start | covered | pass | 5 |
| A kept range | crates/mu-tui/tests/search_view.rs: a_kept_range | covered | pass | 5 |
| A range over sent lines | crates/mu-tui/tests/search_view.rs: a_range_over_sent_lines | covered | pass | 5 |
| A mark key in an open range | crates/mu-tui/tests/search_view.rs: a_mark_key_in_an_open_range | covered | pass | 5 |
| A range in the IC lines | crates/mu-tui/tests/search_view.rs: a_range_in_the_ic_lines | covered | pass | 5 |
| Typed text during a range | crates/mu-tui/tests/search_view.rs: typed_text_during_a_range | covered | pass | 5 |
| A find key during a range | crates/mu-tui/tests/search_view.rs: a_find_key_during_a_range | covered | pass | 5 |
| Tab during a range | crates/mu-tui/tests/search_view.rs: tab_during_a_range | covered | pass | 5 |
| Typed text with a range past 1000 lines | crates/mu-tui/tests/search_view.rs: typed_text_with_a_range_past_1000_lines | covered | pass | 5 |
| Another kind and back | crates/mu-tui/tests/search_view.rs: another_kind_and_back | covered | pass | 5 |
| A mark far from the selection | crates/mu-tui/tests/search_view.rs: a_mark_far_from_the_selection | covered | pass | 5 |
| A new view has no mark | crates/mu-tui/tests/search_view.rs: a_new_view_has_no_mark | covered | pass | 5 |
| A marked line in a range | crates/mu-tui/tests/search_view.rs: a_marked_line_in_a_range | covered | pass | 5 |
| The line 1001 | crates/mu-tui/tests/search_view.rs: the_line_1001 | covered | pass | 5 |
| A range past 1000 lines | crates/mu-tui/tests/search_view.rs: a_range_past_1000_lines | covered | pass | 5 |
| The review key with a range past 1000 lines | crates/mu-tui/tests/search_view.rs: the_review_key_with_a_range_past_1000_lines | covered | pass | 5 |
| A range of the size of the view | crates/mu-tui/tests/search_view.rs: a_range_of_the_size_of_the_view | covered | pass | 5 |
| A range of the size of the view toward newer lines | crates/mu-tui/tests/search_view.rs: a_range_of_the_size_of_the_view_toward_newer_lines | covered | pass | 5 |
| The marked lines in the order of the journal | crates/mu-tui/tests/search_view.rs: the_marked_lines_in_the_order_of_the_journal | covered | pass | 5 |
| A long line with a color | crates/mu-tui/tests/search_view.rs: a_long_line_with_a_color | covered | pass | 5 |
| No marked line | crates/mu-tui/tests/search_view.rs: no_marked_line | covered | pass | 5 |
| Two groups | crates/mu-tui/tests/search_view.rs: two_groups | covered | pass | 5 |
| One line | crates/mu-tui/tests/search_view.rs: one_line | covered | pass | 5 |
| The prefix of the world | crates/mu-tui/tests/search_view.rs: the_prefix_of_the_world | covered | pass | 5 |
| An empty prefix | crates/mu-tui/tests/search_view.rs: an_empty_prefix | covered | pass | 5 |
| A typed prefix changes the counts | crates/mu-tui/tests/search_view.rs: a_typed_prefix_changes_the_counts | covered | pass | 5 |
| The limit of the prefix | crates/mu-tui/tests/search_view.rs: the_limit_of_the_prefix | covered | pass | 5 |
| The prefix stays after a step back | crates/mu-tui/tests/search_view.rs: the_prefix_stays_after_a_step_back | covered | pass | 5 |
| A quote of two lines | crates/mu-tui/tests/search_view.rs: a_quote_of_two_lines | covered | pass | 5 |
| A world with a running send | crates/mu-tui/tests/search_view.rs: a_world_with_a_running_send | covered | pass | 5 |
| The keys of the marks in the review step | crates/mu-tui/tests/search_view.rs: the_keys_of_the_marks_in_the_review_step | partial | pass | 5 |
| Down and Up | crates/mu-tui/tests/search_view.rs: down_and_up | covered | pass | 5 |
| Esc drops an open range | crates/mu-tui/tests/search_view.rs: esc_drops_an_open_range | covered | pass | 5 |
| Esc in the review step | crates/mu-tui/tests/search_view.rs: esc_in_the_review_step | covered | pass | 5 |
| Another key for the mark | crates/mu-tui/tests/search_view.rs: another_key_for_the_mark | covered | pass | 5 |
| The keys in the list of commands | crates/mu-tui/tests/search_view.rs: the_keys_in_the_list_of_commands | covered | pass | 5 |
| No selected line | crates/mu-tui/tests/search_view.rs: no_selected_line | covered | pass | 5 |
| A mark entry is no command | crates/mu-tui/tests/search_view.rs: a_mark_entry_is_no_command | covered | pass | 5 |
| Ctrl+F opens the view | crates/mu-tui/tests/search_view.rs: ctrl_f_opens_the_view | covered | pass | 5 |
| The command gives the text | crates/mu-tui/tests/search_view.rs: the_command_gives_the_text | covered | pass | 5 |
| Another key opens the view | crates/mu-tui/tests/search_view.rs: another_key_opens_the_view | covered | pass | 5 |
| The list of commands opens the view | crates/mu-tui/tests/search_view.rs: the_list_of_commands_opens_the_view | covered | pass | 5 |
| The text of the editor stays | crates/mu-tui/tests/search_view.rs: the_text_of_the_editor_stays | covered | pass | 5 |
| No world in focus | crates/mu-tui/tests/search_view.rs: no_world_in_focus | covered | pass | 5 |
| An empty search text | crates/mu-tui/tests/search_view.rs: an_empty_search_text | covered | pass | 5 |
| A paste goes to the search text | crates/mu-tui/tests/search_view.rs: a_paste_goes_to_the_search_text | covered | pass | 5 |
| Three steps | crates/mu-tui/tests/search_view.rs: three_steps | covered | pass | 5 |
| The fourth step | crates/mu-tui/tests/search_view.rs: the_fourth_step | covered | pass | 5 |
| The place stays | crates/mu-tui/tests/search_view.rs: the_place_stays | covered | pass | 5 |
| The search text stays | crates/mu-tui/tests/search_view.rs: the_search_text_stays | covered | pass | 5 |
| Tab in the list of commands | crates/mu-tui/tests/search_view.rs: tab_in_the_list_of_commands | covered | pass | 5 |
| Older lines | crates/mu-tui/tests/search_view.rs: older_lines | covered | pass | 5 |
| Newer lines than the search | crates/mu-tui/tests/search_view.rs: newer_lines_than_the_search | covered | pass | 5 |
| Back to the newest line | crates/mu-tui/tests/search_view.rs: back_to_the_newest_line | covered | pass | 5 |
| Typed text does not reach the editor | crates/mu-tui/tests/search_view.rs: typed_text_does_not_reach_the_editor | covered | pass | 5 |
| Ctrl+F in the view | crates/mu-tui/tests/search_view.rs: ctrl_f_in_the_view; a_key_of_search_with_a_modal_key_under_it | covered | pass | 5 |
| Above the editor | crates/mu-tui/tests/search_view.rs: above_the_editor | covered | pass | 5 |
| No room | crates/mu-tui/tests/search_view.rs: no_room | covered | pass | 5 |
| A resize closes the view | crates/mu-tui/tests/search_view.rs: a_resize_closes_the_view | covered | pass | 5 |
| The server is gone | crates/mu-tui/tests/search_view.rs: the_server_is_gone | covered | pass | 5 |
| Two lines wait | crates/mu-tui/tests/app.rs: top_row_counts_the_sends_that_wait | covered | pass | 5 |
| A typed line behind a paced send | crates/mu-tui/tests/send.rs: a_typed_line_behind_a_paced_send | covered | pass | 5 |
| The steps of a quote of two texts | crates/mu-tui/tests/send.rs: the_steps_of_a_quote_of_two_texts | covered | pass | 5 |
| A world that is not in focus | crates/mu-tui/tests/send.rs: a_world_that_is_not_in_focus | covered | pass | 5 |
| The edges of the prefix | crates/mu-cli/tests/world_config.rs: the_edges_of_the_prefix | covered | pass | 5 |
| The edges of the numbers | crates/mu-cli/tests/world_config.rs: the_edges_of_the_numbers | covered | pass | 5 |
| A field that the table does not have | crates/mu-cli/tests/world_config.rs: a_field_that_the_table_does_not_have | covered | pass | 5 |
| The edges of an entry | crates/mu-cli/tests/world_config.rs: the_edges_of_an_entry | covered | pass | 5 |
| The edges of the table | crates/mu-cli/tests/world_config.rs: the_edges_of_the_table | covered | pass | 5 |
| A bad exclude pattern | crates/mu-cli/tests/world_config.rs: a_bad_exclude_pattern | covered | pass | 5 |
| The edges of the list | crates/mu-cli/tests/world_config.rs: the_edges_of_the_list | covered | pass | 5 |
| A game with its own escape | crates/mu-cli/tests/world_config.rs: a_game_with_its_own_escape | covered | pass | 5 |
| A character turns the groups off | crates/mu-cli/tests/world_config.rs: a_character_turns_the_groups_off | covered | pass | 5 |
| The defaults of quote | crates/mu-cli/tests/world_config.rs: the_defaults_of_quote | covered | pass | 5 |
| The values of tinymux | crates/mu-cli/tests/world_config.rs: the_values_of_tinymux | covered | pass | 5 |
| The family of tinymux | crates/mu-cli/tests/world_config.rs: the_family_of_tinymux | covered | pass | 5 |
| A type with no quote value | crates/mu-cli/tests/world_config.rs: a_type_with_no_quote_value | covered | pass | 5 |
| A built-in type sets no wait and no exclude pattern | crates/mu-core/tests/world_config.rs: a_built_in_type_sets_no_wait_and_no_exclude_pattern | covered | pass | 5 |
| Each built-in type reads as quirks | crates/mu-core/tests/world_config.rs: built_in_types_hold_only_quirks_rules_and_scripts | covered | pass | 5 |
| A global preference is not hidden by a type | crates/mu-cli/tests/world_config.rs: global_preference_is_not_hidden_by_a_type | covered | pass | 5 |
| A user type with a built-in name | crates/mu-cli/tests/world_config.rs: user_type_with_a_built_in_name | covered | pass | 5 |
| A built-in type that extends another | crates/mu-cli/tests/world_config.rs: built_in_type_that_extends_another | covered | pass | 5 |
| A built-in type extends only a built-in type | crates/mu-core/tests/world_config.rs: built_in_type_extends_only_a_built_in_type | covered | pass | 5 |
| A world of the type tinymux | crates/mu-cli/tests/worlds.rs: a_world_of_the_type_tinymux | covered | pass | 5 |
| A world with no quote table | crates/mu-cli/tests/worlds.rs: a_world_with_no_quote_table | covered | pass | 5 |
| A wait of zero | crates/mu-cli/tests/worlds.rs: a_wait_of_zero | covered | pass | 5 |
| New values after a reload | crates/mu-cli/tests/world_reload.rs: new_values_after_a_reload | covered | pass | 5 |
| A client learns the new prefix | crates/mu-cli/tests/world_reload.rs: a_client_learns_the_new_prefix | covered | pass | 5 |
| The global layer sets a prefix | crates/mu-cli/tests/worlds.rs: the_global_layer_sets_a_prefix | covered | pass | 5 |
| No configuration directory | crates/mu-cli/tests/worlds.rs: no_configuration_directory | covered | pass | 5 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(world_config)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli -p mu-core --locked -E 'binary(world_config)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli -p mu-core --locked -E 'binary(worlds) | binary(world_reload) | test(a_change_of_each_quote_field_is_live)'` (round 5)
- exit 0: `mise run test:games` (round 5)
- exit 0: `mise run docs:check` (round 5)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(journal)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli -p mu-core --locked -E 'binary(search) | test(a_call_that_passes_the_limit) | test(a_slow_pattern_is_off_for_the_rest_of_the_call)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(paced)'` (round 5)
- exit 0: `cargo nextest run -p mu-model -p mu-tui --locked -E 'binary(paced) | binary(texts) | binary(keymap)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(quote)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(search) | binary(changes)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui -p mu-cli --locked -E 'binary(search_view) | binary(client) | binary(keymap)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'binary(search_view) | binary(app) | binary(keymap)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui -p mu-cli --locked -E 'binary(search_view) | binary(config_store) | binary(history_search)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'binary(search_view)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'binary(send)'` (round 5)
- exit 0: `mise run lint:change-note` (round 5)
- exit 0: `mise run check && mise run docs:check && openspec validate quote-log --strict` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_part_shows_with_its_source)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_with_a_color)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_with_another_stream)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_with_the_stream_main_and_another_stream)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_drops_a_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_sees_only_the_first_kib)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_that_backtracks_too_much)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_that_comes_after_the_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_request_with_no_field)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_search_through_dropped_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_world_that_the_configuration_no_longer_has)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=each_world_has_its_own_patterns)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_kinds_with_the_field)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_query_still_applies)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_bad_exclude_pattern)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_character_turns_the_groups_off)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_field_that_the_table_does_not_have)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_game_with_its_own_escape)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_type_with_no_quote_value)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=built_in_type_that_extends_another)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=global_preference_is_not_hidden_by_a_type)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_defaults_of_quote)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_an_entry)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_list)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_numbers)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_prefix)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_family_of_tinymux)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_values_of_tinymux)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=user_type_with_a_built_in_name)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_client_learns_the_new_prefix)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=new_values_after_a_reload)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_wait_of_zero)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_world_of_the_type_tinymux)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_world_with_no_quote_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=no_configuration_directory)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_global_layer_sets_a_prefix)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_match_outside_the_lock$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_call_that_passes_the_limit$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_slow_pattern_is_off_for_the_rest_of_the_call$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=a_built_in_type_sets_no_wait_and_no_exclude_pattern)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=built_in_type_extends_only_a_built_in_type)'` (round 5)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=built_in_types_hold_only_quirks_rules_and_scripts)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)a_call_for_the_ic_lines_sets_ic_and_names_no_kind$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)a_paced_wait_gives_its_input_after_its_time$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_change_for_each_step)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_command_during_a_paced_send)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_second_paced_send_to_the_same_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_stop_between_two_texts)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_stop_with_a_text_at_the_server)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_text_that_starts_with_a_slash)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_typed_line_during_a_paced_send)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_typed_text_with_no_answer)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_world_that_is_down)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_world_that_the_core_does_not_have)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=another_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=no_answer_in_time)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=no_paced_send)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=no_wait)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_edges_of_the_count)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_edges_of_the_wait)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_focus_moves)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_history)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_last_text)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_paced_send_of_another_world_goes_on)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_second_of_three_texts)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_server_refuses_the_second_text)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_server_stops)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_stream_ends_with_a_text_at_the_server)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_wait_after_the_answer)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_character_with_no_key)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_line_of_another_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_long_line_between_two_short_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_sent_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_size_limit_and_no_line_break)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_size_that_equals_the_limit)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_world_with_a_running_send)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_world_with_no_quote_value)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_world_with_the_wait_0)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=an_empty_line_at_the_edge_of_a_group)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=an_empty_line_between_two_paragraphs)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=an_empty_line_inside_a_group_counts)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=an_escape_of_the_space)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=no_color)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=one_byte_over_the_limit)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=only_empty_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_count_of_the_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_escape_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_order_of_the_journal)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_plan_of_a_quote)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_prefix)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_size_counts_bytes_after_the_escape)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_texts_go_with_the_wait_of_the_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=three_lines_and_an_empty_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=two_groups)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_closed_view_drops_the_find)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_for_the_ic_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_in_two_calls)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_that_fails)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_that_gives_a_held_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_that_gives_a_line_far_away)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_that_gives_no_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_toward_newer_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_toward_older_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_with_an_empty_search_text)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_with_no_event)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_search_for_kinds_stays_as_it_was)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_world_that_does_not_show)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=an_empty_search_text)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=an_open_search)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=newer_lines_after_the_newest)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=older_ic_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=open_lines_with_no_find)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_call_of_a_search_for_ic_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_ic_lines_around_an_event)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_matched_characters_of_a_held_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_newest_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_newest_lines_of_a_world_that_does_not_show)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_next_page)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_order_of_the_journal)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_search_stays)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_sent_lines_around_an_event)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_server_is_gone)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_text_stays_for_new_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_two_calls)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=three_quick_finds)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=tinymux)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=each_default_chord_still_works)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_a_quote)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_the_help)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_stops_a_send)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=top_row_counts_the_sends_that_wait)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_leader_starts_arrange_mode)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_key_of_the_search_view_under_the_key_of_the_search)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_move_stops_at_each_end)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_move_with_no_match)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_page_and_the_ends_of_the_list)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_printable_key_types_its_character)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=another_key_moves_the_selection)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=ctrl_r_again_moves_up)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=the_key_of_the_search_wins_over_a_plain_letter)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=the_modal_table_wins_over_the_key_of_the_search)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=up_and_down)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_find_key_during_a_range)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_find_that_still_runs)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_kept_range)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_key_of_search_with_a_modal_key_under_it)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_key_of_the_panes_in_the_view)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_layer_sets_the_part)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_layer_that_binds_the_entry)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_line_of_two_rows)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_long_line_with_a_color)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_long_line_wraps)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_mark_and_its_removal)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_mark_entry_is_no_command)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_mark_far_from_the_selection)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_mark_key_in_an_open_range)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_mark_on_a_sent_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_marked_line_in_a_range)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_marked_row_and_the_selected_row)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_marked_row_that_is_selected)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_match_far_before_the_loaded_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_match_in_a_line_that_is_not_selected)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_modal_entry_is_no_command)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_move_clears_the_note)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_new_journal)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_new_line_does_not_come_into_the_view)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_new_search_starts_empty)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_new_view_has_no_mark)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_paste_goes_to_the_search_text)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_quote_of_two_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_in_the_ic_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_of_the_size_of_the_view)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_of_the_size_of_the_view_toward_newer_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_over_sent_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_past_1000_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_that_grows_and_shrinks)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_upward_and_downward_of_its_start)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_read_that_still_runs)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_resize_closes_the_view)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_typed_prefix_changes_the_counts)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_world_with_a_running_send)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_world_with_no_sent_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=above_the_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=an_empty_prefix)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=an_empty_search_text)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=an_erased_search_text)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=another_key_for_the_kinds)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=another_key_for_the_mark)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=another_key_for_the_older_match)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=another_key_opens_the_view)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=another_kind_and_back)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=back_to_the_newest_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=backspace_keeps_the_selection)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=ctrl_a_with_the_built_in_keys)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=ctrl_f_in_the_view)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=ctrl_f_opens_the_view)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=ctrl_p_and_ctrl_n)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=down_and_up)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=each_character_moves_the_selection)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=enter_goes_to_the_older_match)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=enter_with_an_empty_search_text)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=esc_drops_an_open_range)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=esc_in_the_review_step)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=newer_lines_than_the_search)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_line_matches)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_marked_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_newer_match)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_older_match)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_room)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_selected_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_world_has_the_focus)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_world_in_focus)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=older_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=one_esc)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=one_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=tab_during_a_range)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=tab_in_the_list_of_commands)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_colors_of_the_game)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_command_gives_the_text)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_command_opens_the_view)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_date_follows_the_selection)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_find_keys_in_the_list_of_commands)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_fourth_step)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_keys_in_the_list_of_commands)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_keys_of_the_marks_in_the_review_step)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_limit_of_the_prefix)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_line_1001)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_lines_between_two_matches)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_list_of_commands_opens_the_view)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_marked_lines_in_the_order_of_the_journal)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_matched_characters)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_pane_stays)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_place_stays)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_prefix_of_the_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_prefix_stays_after_a_step_back)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_quote_command_gives_the_text)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_review_key_with_a_range_past_1000_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_search_text_stays)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_selected_line_matches)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_sent_lines_show_with_the_game_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_server_is_gone)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_text_of_the_editor_stays)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_time_of_a_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_world_and_the_kinds)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_world_leaves_the_list)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=three_steps)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=two_groups)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=typed_text_does_not_reach_the_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=typed_text_during_a_range)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=typed_text_with_a_range_past_1000_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=up_and_down)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=a_typed_line_behind_a_paced_send)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=a_world_that_is_not_in_focus)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=the_steps_of_a_quote_of_two_texts)'` (round 5)

## Dropped

None.

## Lens notes

- verify: Read checks of batch 1: the read checks of tasks 1.6 (configuration.md), 2.3 (journal-storage.md), 2.4 (server-and-clients.mdx), 3.3 and 4.3 (architecture/model.c4) and 5.6 (guides/client.md) each hold at head. The read check of task 1.1 asks whether D8 contradicts the external documentation of PennMUSH and RhostMUSH. That documentation is not in the repository, so this review judged only that D8 states the read and its result (design.md D8, last paragraph), and raised no finding.
- verify: Task 2.3 says to stop and tell the owner if an append waits more than 100 ms. journal-storage.md records 4 of 91 runs above 100 ms (longest 307 ms) during the second call, and 2 of 90 runs above 100 ms with no search. The page attributes the waits to the index, not to the search. This review cannot see whether the owner was told.
- verify: unlisted-edge: a failed call that the core no longer takes (an older find whose answer was to be dropped) clears the waits in Searches::answered, so a newer find that waited behind it does not run and the client gets the reason. This matches the rule that a failure stops the read, and the older test a_failure_while_a_newer_search_waits pins the same behaviour for the search. No scenario covers it for a find, and Not covered does not list it.
- verify: The scenario Older IC lines gives the events 40 to 60. Its test holds the events 40 to 50 and then asks for older lines. The asserted call, before 40, is the same.
- verify: a_layer_sets_the_part gives the client the layer as a GetClientConfigResponse with the keys modal-marked.bold and modal-marked.underline. It does not read a clients/global.toml. The server reads a [theme.<part>] table through the generic Part::named of crates/mu-config/src/theme.rs, and the_part_shows_with_its_source proves that modal-marked is in Part::ALL, so the row is graded covered.
- verify: The draw order of D7 holds at head: draw_found in crates/mu-tui/src/view.rs patches modal-match on the matched characters, then sets the marked style on the whole row, then the selected style on top. ratatui Buffer::set_style patches each cell, so modal-marked adds to the cell under it, and modal-selected adds to both.
- verify: The built-in value fg #e5c07b, bold true, no background is in crates/mu-config/src/theme.rs:466 and is pinned exactly by crates/mu-config/tests/theme.rs:137.
- verify: Two requirements of the change have the heading 'The keys move the selection': the MODIFIED one of specs/history-search/spec.md and the ADDED one of specs/search-view/spec.md. The gate allows one entry per name, so the one requirements entry grades both, at the lower grade. The history-search part alone is MET. The first ten matrix rows are history-search and the last two are search-view. Both capabilities have a scenario 'Up and Down'.
- verify: History search: the rule that a key bound in the modal context to an entry of the search view counts as not bound (update.rs:547) is exercised by two tests, because the default modal keymap binds Ctrl+R to search-range and Ctrl+T to search-mark (keymap.rs:521-522). Without that clause both ctrl_r_again_moves_up and a_key_of_the_search_view_under_the_key_of_the_search select the wrong row, since act_search does nothing outside the search view.
- verify: Search view: PageUp and PageDown move by page_step(rows) lines, not rows. With wrapped lines a page can move past one screen of rows. The sentence says the other move entries move 'as they move the selection of the entry view', where each entry is one row, so no input gives a result that the sentence rules out.
- verify: crates/mu-tui/tests/keymap.rs the_default_sequences_follow_the_leader compares the bound sequences with Keymap::DEFAULT_SEQUENCES, the same constant that Keymap::default binds, so it does not pin the list of the requirement. It is not changed by the diff and is the test of no scenario; the constant at crates/mu-tui/src/keymap.rs:603-620 was read and matches the 16 sequences of the SHALL sentence exactly.
- verify: The tests of this requirement are synchronous and rely on no wait.
- verify: The plan returns the prefix of the world (texts.rs:119), as the requirement says, but each plan test gives a prefix equal to the world prefix, so a plan that echoed the given prefix would pass too. The scenarios as written cannot tell the two apart; no grade is lowered.
- verify: unlisted-edge: quote.rs:156 counts the given lines before the dedup of line 169, so 1001 given lines with one duplicate are refused though the quote would hold 1000 lines.
- verify: unlisted-edge: quote_plan (texts.rs:104) uses default values for a world that does not show and gives non-zero counts, while Core::quote refuses that world; the doc of Core::quote_plan says the counts are 0 for a quote that the core does not take, which also does not hold for a refused paced send (a world not connected).
- verify: FoundLine.text is already plain when a page gives it (state/search.rs:721), so the plain() call of quote.rs:175 only matters for a caller that builds lines itself; the test no_color feeds raw SGR codes and proves that path.
- verify: a_pattern_that_backtracks_too_much cannot tell 'go on with the next pattern' from 'keep the line and skip the rest of the patterns' on the failing line, because ^zzz does not match the line of 40 letters a. The code goes on (rules.rs:845-856 continues the loop on None), and the scenario as written holds, so no finding.
- verify: Invariants I8 (contract.rs:1067), I9 (search.rs:986), I10 (contract.rs:1224) and I11 (journal.rs:1009 property test, rules.rs:1695) each have their named test at head, and the enforced paths hold the check.
- verify: The warning of the drop test names the world in the field mu.world and the pattern as quote.exclude[n], with no text of a line (service.rs:820-822, rules.rs:846), as D2 says.
- verify: The live test builds each text with its own helper quote_text (live_games.rs:420) from the resolved quote values, as task 1.5 asks. It does not call the quote function of crates/mu-model/src/quote.rs, so it proves the built-in values of tinymux against the game, and not the escape walk of the core; the property tests of crates/mu-model/tests/quote.rs cover that walk.
- verify: Not every entry of the escape table is load-bearing in the first group: TinyMUX does not evaluate ^, $, ( or ) in plain @emit text, so dropping one of those entries from tinymux.toml would still pass. Entries for [, ], \\ and % are proven by the add(1,2) call and the backslash in the line. The requirement asks only that the line holds each character and comes back equal, which holds.
- verify: verification-runs.txt line 4 records `mise run test:games` with exit 0; that task runs `cargo nextest run -p mu-server --test live_games --run-ignored only --profile games`, so the ignored test tinymux ran and passed.
- verify: The 999 ms half of 'The wait after the answer' rests on two tests: paced.rs asserts the effect PacedWait with after = 1000 ms, and calls.rs a_paced_wait_gives_its_input_after_its_time asserts with paused time that the input comes at exactly 1000 ms.
- verify: 'No answer in time' feeds the refusal ClientError::NoAnswer that the driver gives at CALL_LIMIT. The 30 s limit itself is code of mu-client from before this change, with its own tests in crates/mu-cli/tests/client_library.rs.
- verify: In a_change_for_each_step, the changes at the start and at the end also come from the count unsent, but the change at the second text comes only from the paced info, because sent_ms changes only on an event. So the test fails if the snapshot drops the paced send.
- verify: The tests of paced.rs feed inputs to the core in sequence and use no timed wait, so no wait in them can race.
- verify: unlisted-edge: search-newer with a search text and no selected line (the view still loads its first lines) runs a find from the newest line toward older lines, because Core::around_find maps no start to Newest and Older. The note then reads no older match after Ctrl+N. D12 says the view asks with no start, and no scenario covers it.
- verify: unlisted-edge: SearchView::find (crates/mu-tui/src/search_view.rs:638) keeps an open range as marks before it checks for an empty search text. So Ctrl+P, Ctrl+N or Enter with an empty text and an open range keeps the range. 'The keys go to the next match' says these entries do nothing with an empty text, while 'A find or a change of the kinds keeps an open range as marks' says a run of them keeps the range. The two sentences disagree for this input, and the code follows the second.
- verify: The helper matched() of crates/mu-tui/tests/search_view.rs:320 is true only for the color #61afef together with bold. The negative checks of the_matched_characters and an_erased_search_text therefore would pass on a cell with the color and no bold. The positive checks hold, so the risk is small.
- verify: The doc comment of modal_run in crates/mu-tui/src/update.rs:1190 still says that Enter in the search view opens the lines around the selected line. The code at line 1216 runs a find toward older lines.
- verify: Verification runs 12, 13 and 15 ran binary(search_view) and passed. No run failed.
- verify: a_quote_of_two_lines asserts the Send effects of the client, `@emit one` and then `@emit two` after the answer and the wait, and not a record of the server. The effects are the output of the code of the project, so the row counts as covered.
- verify: The tests of batch 10 run synchronously through the serve helper and Msg::PacedWait, so no test relies on a wait.
- verify: The test ctrl_f_in_the_view (crates/mu-tui/tests/search_view.rs:1072) is unchanged by the diff. With the built-in keys it would also pass without the rule at crates/mu-tui/src/update.rs:551, because the modal keymap binds neither Ctrl+F nor f. a_key_of_search_with_a_modal_key_under_it (line 1080) proves that rule with Alt+Up, so the requirement keeps a test that fails without it.
- verify: unlisted-edge: search-kinds with no selected line (a view that shows no line) asks for the newest lines, but set_lines still selects by the held event of the last selected line. So after an empty kind the view can select an older line than the newest line of the new kind. No scenario covers this, and Not covered of design.md does not list it.
- verify: The code follows D6, D7 and D12 at head: the find after a change of the text asks Before one above the selected line, modal-run and search-older ask Before, search-newer asks After, and search-kinds opens Around the selected line with the new kinds.
- verify: Batch 11 reads no read check of tasks.md. apply.json lists all 24 tasks as done.
- verify: Task 5.5 asks each test of crates/mu-tui/tests/send.rs to set its wait in global.toml. The tests set wait_ms 500 through QuoteValues of the ListWorlds message (send.rs line 79), since the mu-tui tests run no server. The requirement is unaffected.
- verify: The count of the waiting texts excludes the texts of a paced send by construction: Sends::waiting counts only the sends behind the released one, a paced text never waits in Sends (the refusal of texts.rs line 143), and the texts that did not go stay in Paced.left, which no count reads.
- verify: The tests of this batch drive the paced wait with Msg::PacedWait directly and read no clock, so no wait of a test needs proof.
- verify: the_values_of_tinymux asserts the count of 12 entries and the value for %, as its scenario states. The other 11 values of the tinymux escape table were read in tinymux.toml at head and each is a backslash and the character; the live test of task 1.5 (run 4, exit 0) sends each escaped character through the game.
- verify: The -1 cases of the_edges_of_the_numbers are refused by the u32 type of QuoteFile, not by check_quote_numbers; the test still asserts the file and the field in stderr, and run 1 passed.
- verify: The reply cannot carry quote.exclude: QuoteValues of portal.proto has no field for it, and convert::quote_values leaves the patterns out.
- verify: A change of quote.exclude alone also counts as a change of the list of the worlds, because Quote's PartialEq compares the pattern texts and publish then calls router.changed(). The requirement does not forbid this.
- verify: The waits of a_client_learns_the_new_prefix hold. list_changes moves only on an add, a removal or a publish. A good game file gives no notice, so store_hash does not change. The first message after the reload is therefore the publish of alpha/aria.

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
| R-25 | 5 | 5 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/search_view.rs",1940] | fixed | 7abe7b10c0fd371340c6e173aef3e8a594e2453c | 5 |  | severity? should-fix 0.69 | The test the_keys_of_the_marks_in_the_review_step still passes when the in_review guards of mark, range, next_kinds and find are removed. The review step draws its rows from the copies of the marks taken at its start, its top row from the cached plan, and an empty bottom row. So a search-mark that drops the mark of `one`, a search-range that opens a range, or a search-kinds that changes the kinds behind the review step draws the same buffer. The changed marks or kinds show only after Esc or in the quote that Enter sends, and the test checks neither. |
| R-26 | 5 | 5 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/world_reload.rs",266] | fixed | 7abe7b10c0fd371340c6e173aef3e8a594e2453c | 5 |  | severity? should-fix 0.67 | new_values_after_a_reload reads ListWorlds as soon as `mu config reload` exits. That exit does not prove that the session of alpha/aria has published its new quote values. The reload path only puts a Replace request on the session's unbounded channel (Entry::take) and returns. The session task applies it later, in on_replace, then take_pending, then publish. ListWorlds reads `published` (Portal::quote). Here is an order in which the test fails with correct code: the server answers the reload, the CLI exits, and the test's ListWorlds call is served before the session task polls its queue. The reply then still holds `say `. The older test the_name_commands_of_an_open_session in the same file waits for a list change before it reads ListWorlds for this reason. |
| R-27 | 5 | 5 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/search_view.rs",988] | fixed | 7abe7b10c0fd371340c6e173aef3e8a594e2453c | 5 |  | severity? should-fix 0.68 | The test a_line_of_two_rows never draws the view after it opens, so the line of 100 letters has no wrap rows when Up runs. Shown::height gives 1 before the first wrap, and only the draw in view.rs wraps a line. The line is then one row, so a move by one row and a move by one line select the same line. A move that steps through the rows of a wrapped line still passes. The GIVEN of 'A line of two rows' (80 by 24, a line in 2 rows) is never set up. |
| R-28 | 5 | 5 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/search.rs",937] | fixed | 7abe7b10c0fd371340c6e173aef3e8a594e2453c | 5 |  | severity? should-fix 0.69 | a_pattern_that_comes_after_the_line calls SearchLines as soon as `mu config reload` returns. That proves only that the reload handler queued the new settings. The session task of alpha/aria publishes the new quote values later, in on_replace, and Portal::exclude reads that published value. Order of events in which the test fails with correct code: ReloadConfig calls Portal::add for the existing world, and entry.take sends Request::Replace on the channel of the session. The reply goes out and the CLI exits. The test sends SearchLines, and the handler reads published.quote while it still holds no pattern, before the session task runs on_replace. `<OOC> hi` is then kept, and `after == []` fails. |
| R-29 | 5 | 5 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I14: While a paced send of a world runs, `Sends` holds at most one text of that world"] | fixed | eb45ad0ef2e4ee4cc4f299c52602538e6c54e2a6 | 5 |  |  | I14 names crates/mu-model/src/state/paced.rs as its Enforced path, but paced.rs never reads Sends. The two checks that keep Sends at one paced text live in texts.rs: send_text keeps a typed text while a paced send runs (line 51), and paced_refusal refuses a start while Sends has a released text of the world (line 143). PacedSends::start leaves the check to its caller. |
| R-30 | 5 | 5 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/search_view.rs",1338] | fixed | 7abe7b10c0fd371340c6e173aef3e8a594e2453c | 5 |  |  | The scenario 'A marked row and the selected row' gives COLORTERM truecolor and asks for the foreground red 229, green 192, blue 123. Its test runs a model with no COLORTERM, so caps.truecolor is false, and it compares the cell with the nearest index of the 256-color table. If view.rs:277 passed false in place of truecolor, a truecolor terminal would draw the marked row in a 256-color index, and the test would still pass. |
| R-31 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A marked row of the search view has a style"] | fixed | 7abe7b10c0fd371340c6e173aef3e8a594e2453c | 5 |  |  | the requirement 'A marked row of the search view has a style' is PARTIAL: The code holds the whole sentence. But the scenario 'A marked row and the selected row' names a truecolor terminal and the color red 229, green 192, blue 123, and its only test runs with truecolor false and asserts the nearest 256-color index (ver-1). A draw that ignores truecolor for modal-marked passes that test. |
| R-32 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The keys move the selection"] | fixed | 7abe7b10c0fd371340c6e173aef3e8a594e2453c | 5 |  |  | the requirement 'The keys move the selection' is PARTIAL: This entry grades both requirements with this name. History search: the code and the tests hold for each scenario. Search view: the code moves the selection by one journal line, so the sentence holds. But the only test of 'A line of two rows' presses Up before any draw, so the line is not wrapped and fills one row. The test cannot fail for a move by row (ver-1). |
| R-33 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Enter in the review step sends the quote"] | fixed | 7abe7b10c0fd371340c6e173aef3e8a594e2453c | 5 |  |  | the requirement 'Enter in the review step sends the quote' is PARTIAL: The code holds: send_quote gives the core the quote and closes the view only when the core took it, and mark, range, next_kinds, find and review return in the review step. But the only test of the scenario "The keys of the marks in the review step" passes with those guards removed, because the review step draws no state that they change (ver-1). So no test fails without the rule that these entries do nothing in the review step. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261219-111713.962.yaml | cd0f678eeadc72d12471cb89d93448d47b1fbc65 | sha256:d34bf512b9ff98e98137d9d3ea194183d49080a13a3f153c2c819fd25ae1b1e9 |
| .changes/unreleased/Changed-20261219-111713.970.yaml | 89908ccefc22370280a1d539bf2757b4cdc1a1fc | sha256:68a1026f2ffca8052c9e0147cd95a6fffa7f8f24c395cec637b8a1fb993d6364 |
| architecture/model.c4 | 3677d4c718743f95bb906dd950b9b518b08f05f2 | sha256:09a7ac0f33706faa70a5b0991c4cdf9701d423bdcb23747adf49014194138445 |
| crates/mu-cli/src/server.rs | 090af0bd1cfd281426ab6dff49262c78162fc6b8 | sha256:a6cc69eed4472fe8fc8982a5b840c20bd64f06c32417ae9ff9ea63bd80035155 |
| crates/mu-cli/src/world.rs | 3301f69e758178050336128277507bc0581f910d | sha256:c3c817476f76356d9bcb3ba529755a3a85d88a5e86657841b1c33c82fe8f970b |
| crates/mu-cli/tests/client.rs | 2c977c100958302cb579d748974e022e9d5798fc | sha256:b96ce42f0aa893bc2862477b5928456a02cd215b0c6dc84ec46992bb324d6cff |
| crates/mu-cli/tests/config_store.rs | 568b80f5ea9f720a17a6c2233ee90bd8394a76ed | sha256:6381aa41878c4749d4d64d2dda24428b481caa1580dc6b8f572e3a3aad6d2572 |
| crates/mu-cli/tests/search.rs | 2444a28d5152603259a11486f70e5270f0284840 | sha256:7dbad6ec7040462474a4c25c3fe15ec0381bf8bd1e7730ec8b7f280836e203e1 |
| crates/mu-cli/tests/world_config.rs | d53c94f58521a3738ce49dd98f39049142fea55a | sha256:80283e415e40adbfa7ad1a09cc41cdf42ba4ec94d6f556b00ac235e95da11d5c |
| crates/mu-cli/tests/world_reload.rs | 08b7e8af59ad25a630c1ad233fe6f68868c41542 | sha256:cac9b63572b3d611469b42dd34d101f8dcd86e2644e192ee70a25e11a7093b9c |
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
| crates/mu-core/src/rules.rs | fbc4b630510844c7f29d566f5065574d7f518c11 | sha256:66ceaf0c70784e9838327aa57c5a6b48d0c4f3d79e5e2b66335b3440a6ab55a6 |
| crates/mu-core/src/session.rs | 94e3c9d66ea923d7db03fc30601cc804e404aecd | sha256:78f479320911a2e55497e5b28a81644ce85ad03143bb9f5d6b2cdc8b07cb48fb |
| crates/mu-core/src/who.rs | 5c317c0f17d654fd983454af330a196bfaee8a2d | sha256:5249b7bd1b1ad85b2bffb78650359fd1a40bf45d6bf1b33bbb0d72b7b58a6aa7 |
| crates/mu-core/src/world/check.rs | 8032172ca36ab4b1a040f73821f027c9e7430d6a | sha256:2fb62809458c0b0ee650ff47e8cd7984ea59a1b70f59b59b7977549f7b52190a |
| crates/mu-core/src/world/layer.rs | 07f0f0ce8fceb0fc6ac8c7edc671a53d1d22845d | sha256:f821e18cb8d4605324216c41e431207658765f25126575b0f3c95834032993eb |
| crates/mu-core/src/world/mod.rs | 080a20342c813d2ce57a627dbeebba0a5abcc6a9 | sha256:f3d47bbfcd11f0782e1bd20b0b777909a6fa844463a0a0aa4d983cd684cb057e |
| crates/mu-core/src/world/quote.rs | fb78593c02db0d1a5360a91f478a1d4ce21b1b61 | sha256:b6a9386dd22f462036e3ec3fccf32151202164a63622247940f2a253e6376def |
| crates/mu-core/src/world/resolve.rs | 19b5f14f48aaa77b615e50037bbe32db0a929d87 | sha256:46045cf17e4bee48d0b71268f5fe5c9b009ecbc9a5f80acbeae61703503f7d1d |
| crates/mu-core/src/world/types/tinymux.toml | 27dd36672415d77e37cf457da59a993955718cf8 | sha256:8a2f0090e8db00260b58faa0175e07233765345cf1b35b747a425aaa2d4a8809 |
| crates/mu-core/tests/world_config.rs | ecb6c32105d97ad3716400f3204fbdb023edc032 | sha256:e0bf5712ea319c7b733bf1362b814d58a833e858c0433abc1707b4a96d2342db |
| crates/mu-model/src/calls.rs | 7c4c8e1e84d9d0e2fb245142ce75157a69979620 | sha256:3e7fb5682393114d6971d0c21ad9332c8e14b5672564b98495fe0a7e21ed1ff0 |
| crates/mu-model/src/commands.rs | ff1009383b3d429caf13d5c4ef49db566ec49c86 | sha256:2a93828fe0739dc7b4f7a09891147803c51d0d4d635ba5e7a0ebe9d52916310c |
| crates/mu-model/src/core.rs | 12ee5748b56e34e7fccd099712112e26cf059efc | sha256:dd5910bfe7f09f89dae5f78951c12ff46fa599aff6c8d2193533f8789cb99b82 |
| crates/mu-model/src/edge.rs | 7c1be3dfbf50af600d8c4620cfa81a03ce74ce59 | sha256:b19785e82764015885b5e5a5cceb750649ade0a438b64c6ff77f68fba430c6a6 |
| crates/mu-model/src/input.rs | 3fcea5fefa5f3bef52321d388abfe02aad2df423 | sha256:da758c8e6d0ddfae65379597de13c3175fb5b3cb0ded111268daa0ee52c7ee0c |
| crates/mu-model/src/lib.rs | b5af8907e311cb3578a4b75155463daddd507cc2 | sha256:66f3cfa9962977f86a35d49922bf98ff3bc8fd946ee86098ee76dd114168c18a |
| crates/mu-model/src/quote.rs | 33ee341b72af4f622ed2066cd15330d2931d32d1 | sha256:b4d9af7e16c26c731b7204b13884fd7787c20b6b7889d4e04fa80c09dc0d3dba |
| crates/mu-model/src/server.rs | 24b0cf0d72a1a2d0066ad3ced7e2d751ad087796 | sha256:ad3d826b937b0c12b099189882305510c4da41db98ce7f749ec21fb7e516ce3f |
| crates/mu-model/src/state.rs | ebef4cf863eeeedf5d40c3f6f83a86b070fbb95f | sha256:481300fa2ee4e8a9de2eb6a97f3ae9720b7de619bc08683b5d1eb61b888e8635 |
| crates/mu-model/src/state/paced.rs | 12e26131f72a75c5540e3487897e1f56fcab9ce2 | sha256:b1d93178707e96ea5a7ce76f1c4aed9623e9b7cfc07da3f4edb6a2df47382083 |
| crates/mu-model/src/state/search.rs | cd7c92858e16aa2ce3faf7731baa0ee2d80e44ea | sha256:6f07c9574ace45b21e60e504d2ebdf4b059c26c21ac3d7066a2ad3db424b34a8 |
| crates/mu-model/src/state/session.rs | 33a114196997b1f4d378562f7e6cbcf174c9f4bb | sha256:ff012110b5571f3dcd23399680250121538fa6b2b127ee821e1ac1745781d453 |
| crates/mu-model/src/texts.rs | 57a347b0174d2fa5fb16c56e97c73273d3e81a1e | sha256:95071debf6d2bf2bb2a0f4daa5d7be976983fae8b0d9547fa7d3b78b19c7cdd4 |
| crates/mu-model/tests/changes.rs | 9dad7572265540f83c13a8cab4aedf4ac976c225 | sha256:311c717cb7852dbbf4d7f95fdb484a0f42f6ec8a50a233318e26b10522295d5a |
| crates/mu-model/tests/paced.rs | f4542f69c891ab4402e57f81465da5f685536bc4 | sha256:8e6163b7b6c1d5a74f379c3eab3b1953a2998992aa403f0fac4becd9a049fdc5 |
| crates/mu-model/tests/quote.rs | 0c9a495e75e235eabab600d09a30915881923b10 | sha256:1fc9e3885d56dfec65aa842cfc780091619362615f45995d7d9dd1306efce148 |
| crates/mu-model/tests/search.rs | 2f3c79fd9abd8d1b8532284065fc19d480258f61 | sha256:b74010768d11a6fe02802f1985bd36947ee8d9c9de8cfa423beab6f2d9fe37e5 |
| crates/mu-model/tests/support/mod.rs | 3023b16ff9e3a56065ac533661613f1d8e9912ed | sha256:fea1ba3793b2f45c74e2bdd71935614f9079cce4b10b2a5d56328d94d0cacd61 |
| crates/mu-proto/proto/mu/v1/portal.proto | 3e94e01b3d3ddceb60649aad9bf98a6e3096807d | sha256:0cbda4f99b8c832add86a5bf646be96b372341462600a74bcf841d0e9ad63396 |
| crates/mu-server/src/convert.rs | e71b1836ac0e0536db5f5500f7fb7ab3005dd23e | sha256:08edbcaf7b38a0f6f4497f6947194042e7f49ea86c8101eaad233d4eeb0ef922 |
| crates/mu-server/src/host.rs | 9fdebdf49b5a4f8162f26ef735a4c69b26ac21f8 | sha256:298958e7ebbefa1b6162ad648bb108275e5f60d19e6b87174c1f8049f5a4e823 |
| crates/mu-server/src/service.rs | 75c430fdd2ac88a97dfe8229a968b1477ba77833 | sha256:9d933bcf45673d13c1daa74cee2265002552bc4e37269183f5f18c8fb6951e74 |
| crates/mu-server/src/store.rs | 73e57716cf75cc41f94a5e594febc5f7892449e5 | sha256:d11a3536c07fe47fea32731d0d5007b0a999f7b31e7ebc20e501a1cf50ad6bca |
| crates/mu-server/tests/live_games.rs | 754b2b5712feabf2fab1e479af6f79e3a0f62b7e | sha256:098a253945ed0a9b227305bc965a30a7098f0ca291ef8d17415a50414312f5bc |
| crates/mu-tui/src/keymap.rs | 802b059b08ece2630ef7e537060bab7ac4f3cad4 | sha256:b4c97225403987720edf60f1b62207a583754348e3aa9535abf9b34b515a3dc8 |
| crates/mu-tui/src/modal.rs | e7665f7ce527037e2b6cd22aea36adfd3bbf641f | sha256:4ae511e98578e2a5ed00355f26cc372b0ccd2f82115b9f77a64c5009903e0c6e |
| crates/mu-tui/src/model.rs | e1edc9eb2939863d577b6cc259f6ab4973d89fc5 | sha256:965830296a5cee5477d9b1f3081eb1005871d1c6c3a32e1b02f28306f7d5ab2b |
| crates/mu-tui/src/registry.rs | 5bc03fd2bcbc863dc4eed9e847afec8a96ff3d95 | sha256:6e9f81c8778df48bff9b4cdac6089e26def27e32f1c6e6650a5395f99c81675b |
| crates/mu-tui/src/search_view.rs | faac02937e99a15a27de1182ff64e3ed86074181 | sha256:2db59e05ed429cf42356bac31ac5279c407ed95fc4d3eb5e564e5433f3cc7622 |
| crates/mu-tui/src/update.rs | 9916500b523f0e8311003ea01c6ec5b8f2b0ceb8 | sha256:d3057e1d3b631532c17d6263ca3d3ef1f072e5f273e815bfa4641b0e26733a6f |
| crates/mu-tui/src/view.rs | bfadc1203148dd36352591bdaa7c71722cd10f22 | sha256:91f2f351d1e8820e91192db6a49fe765c6217ca823467a67705f75d10b31ca0c |
| crates/mu-tui/tests/app.rs | bb3fc64e71a9f64d598d8f1233cd51593c29e31e | sha256:708cf097810f74b0d689e553c94f5be6c4857fc25a0f3c6bb2cd47a91545ab80 |
| crates/mu-tui/tests/history_search.rs | 3b18a0a4d3a92c68604256b8a5aaeef701e2017e | sha256:d1c97d33ad67835709fcf3ac27d4b5845bf1748ee297e4e605f854593828b3f6 |
| crates/mu-tui/tests/keymap.rs | d7d3fd1865337b17eef64d61c9f66b2a6bc0f3ad | sha256:cf073da75fc5a1eb01a2fa57b70d815081a3b308a25826a2ca7cae4f4682920f |
| crates/mu-tui/tests/search_view.rs | b454de5447ada841b28d8e342d0fc6427fbbe037 | sha256:1557da7a0a65d2ec9ba96612a86a7d9f149b74864a59ba1c41913d69c74bf24f |
| crates/mu-tui/tests/send.rs | b6b9a5a878db638ba5106469ddfeeb418daa3782 | sha256:40e0d5a816a190fcb174191da3914f22759c3afeb457b4e79e9b8ca83d6c0394 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | 87c482e8469284953e64de1b2e2f4e78837afdc7 | sha256:7b85fc1d931c8de93bfd6753f513084d5b291c4a2da2f7acca141a6875ed45a6 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | 93b44bf223e4c739e109ded28df598f195595a0b | sha256:fea34d746c3b616cf0ed2d38827e86c872f5e2b7558c66832325feda3ed1b692 |
| crates/mu-tui/tests/support/client.rs | ba70f990d68164533033200c3c90aa5d20b515c4 | sha256:08653639727f9d78803e6adc43a9cce34c41373369a634c468498010e0ff8b89 |
| docs/src/content/docs/architecture/server-and-clients.mdx | f61b66841b93f90cb2d0e8f965f5a4587f22cf3f | sha256:bb25cfba36a2f6c7ee60cca5d181ab502a2121524dc4978fce57aadf500f6717 |
| docs/src/content/docs/decisions/journal-storage.md | 9c989d37648917c75df970a8828ef20d8420c6b7 | sha256:d634fc7d8b3c890fd6b53ec5d89852eff7700f9235d7bda3b28955a1d10c07f5 |
| docs/src/content/docs/guides/client.md | d90088bdcf058630d36f7a75f852c8d421b2c4c1 | sha256:97212f76eb54a2eb48361a46fdac9eee5f863f16d627db0ccd0160e3f4384943 |
| docs/src/content/docs/guides/configuration.md | c075fbf6bac896e13149f4aaaef88f75cac82b30 | sha256:bd21c7589e051266a0eff9dba86e3ac0a57d14bac5536bdc1f3051c4a7af7db1 |
| openspec/changes/quote-log/.openspec.yaml | d71bfb17f9bddde62d19532b9d7d9cbdd4155344 |  |
| openspec/changes/quote-log/clarify.md | 4b97da8bd99086fc2dddd6eb15c9e70d1f878ee1 |  |
| openspec/changes/quote-log/design.md | c4c1db768a9b641e7546e0eea59c4725dc1fefdb |  |
| openspec/changes/quote-log/explore.md | bdbd236fb0bf8734fac7c75f437f8c809693db70 |  |
| openspec/changes/quote-log/proposal.md | aba2f0a565ffa044cedf122528751033ab081fe7 |  |
| openspec/changes/quote-log/specs/client-model/spec.md | 1425548c21c30da9ea1b1de8768b4ed6257d5867 |  |
| openspec/changes/quote-log/specs/client-theme/spec.md | f8427ac826726f1cc3273a569855a2792bde9d4c |  |
| openspec/changes/quote-log/specs/history-search/spec.md | d2cfab00ee7cd3b029ced4fb5db34c0ed91de57a |  |
| openspec/changes/quote-log/specs/key-sequences/spec.md | 3d6b151ac58d69fa3174c00433731603f9837a8a |  |
| openspec/changes/quote-log/specs/line-quote/spec.md | ae8972581efc485ddd53121b64315e972dfce295 |  |
| openspec/changes/quote-log/specs/line-search/spec.md | 67f4b1c7806d875a0315ace2dd37711996ff3a4c |  |
| openspec/changes/quote-log/specs/live-games/spec.md | dcd9b7a571f5ec2ca6dfa329722a5ef49158345b |  |
| openspec/changes/quote-log/specs/paced-send/spec.md | a59a27c7a20aac5417d2425e891a0915ae7ad9c5 |  |
| openspec/changes/quote-log/specs/search-view/spec.md | 7c56d8ff47715bbd2769617b2c7569670d27a1df |  |
| openspec/changes/quote-log/specs/terminal-client/spec.md | 5639d1a139151729eea65bce31e305eab576958f |  |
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
