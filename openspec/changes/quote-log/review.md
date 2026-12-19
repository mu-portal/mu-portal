---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-19T17:20:38+00:00
head: bfa0be0a8a486c977cdf8d23e325aeea6f489500
round: 8
next_id: 46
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
| R-35 | verify | blocker | in-change | A read of the newest lines whose first answer holds no line but names a next place leaves Around.newer at 0. Only that first answer counts as the newest read, so the later answer with lines does not set newer. A read of newer lines then calls After(0), which gives the oldest lines of the world and appends them after the newest ones, out of the order of the journal. | crates/mu-model/src/state/search.rs:665 — "let newest = toward == Toward::Older && self.older == Some(SearchFrom::Newest);" | In the Older branch of Around::take, set newer from the newest held line when the read is of the newest lines and newer is still 0, so that the first answer that brings lines sets it (for example, test self.newer == 0 in place of newest). Add a test to crates/mu-model/tests/search.rs: around_newest, an answer with no event and next 60, an answer with the events 50 to 1, then around_more(Toward::Newer) gives After(50). |  | severity? should-fix 0.67 | wrong-behaviour |
| R-36 | verify | blocker | in-change | a_mark_key_in_an_open_range still passes when the range guard of SearchView::mark is removed. Without the guard, Ctrl+T on t8 adds a mark to t8, but t8 is also in the open range t9..t8, and marked_count and is_marked count a line that is marked and in the range one time. So the bottom row still holds 2 marked and the marked rows are still t8 and t9. The rule that search-mark does nothing while a range is open has no test that fails without it. | crates/mu-tui/tests/search_view.rs:1484 — "assert_eq!(marked(&mut app), Some(2));" | After the Ctrl+T in a_mark_key_in_an_open_range, press Esc and assert that the bottom row holds no `marked` and that marked_rows is empty. With the guard, Esc drops the range and no line keeps a mark. Without it, t8 keeps its mark. |  |  | false-test |
| R-37 | verify | blocker | in-change | The view reads older lines only when a move entry lands on the oldest held line. A find that selects a held line ends with no read, and set_lines asks for nothing. Example: the journal holds t1 to t300 of alpha/aria, and the view holds t201 to t300. The user types t201. The find gives t201, which the view holds, so it selects place 0 and loads no older lines, though t1 to t200 exist. The first Up then only starts the read and does not move the selection. The requirement says the view SHALL load 100 more lines when the selection reaches the oldest loaded line. | specs/search-view/spec.md > Requirement: The view reads older and newer lines from the journal — "WHEN the selection reaches the oldest loaded line, and the journal holds older lines, the view SHALL load 100 more of th" | After set_lines selects place 0, with info.older, no read running and a range of at most 900 lines, ask for More(Toward::Older). Hand that ask to the core from Model::follow_search after set_lines. Add a test where a typed text finds the oldest held line and the older lines then load. |  | severity? should-fix 0.73 | wrong-behaviour |
| R-38 | verify | blocker | in-change | a_marked_row_in_24_bit_color sends Ctrl+T and Up as soon as the frame title 'Search: alpha/aria' shows. That title is drawn in the first frame after Ctrl+F, while the view still shows 'loading' and has no selected line, because Core::around_newest only puts a SearchLines call in the outbox. The page comes later through the changes of the driver, and follow_search gives it to the view with set_lines. Order in which the test fails with correct code: Ctrl+F opens the view, the loop draws the frame with the title and 'loading', the test sees the title and writes Ctrl+T and Up, the select of the loop takes these terminal events before the change with the page, SearchView::mark finds no selected line and returns, the page then arrives and selects the answer with no mark, and wait_cells times out. | crates/mu-cli/tests/client.rs:3779 — "rows.iter().any(\|row\| row.contains("Search: alpha/aria"))" | Before the send of Ctrl+T, wait until the view shows its lines: for example wait until a row inside the frame holds the answer of the game and no row holds 'loading'. The modal covers the output pane, so only a loaded view row can show the answer. |  | severity? should-fix 0.70 | false-test |
| R-39 | verify | blocker | in-change | The test a_second_paced_send_to_the_same_world still passes when the check self.paced.runs(world) of paced_refusal is removed. The test starts the first paced send with the wait 0 and never answers `one`, so `one` is the released send of alpha/aria in Sends. The second check of the same line, sends().released(world).is_some(), then refuses the second start with the same warning `a send to alpha/aria still runs`. The check of a running paced send is needed only while the paced send waits between two texts, with no text at the server. Without it, PacedSends::start inserts a new Paced over the old one, and the texts that are left and the typed texts that it keeps are lost. The test of the quote, a_world_with_a_running_send in crates/mu-model/tests/quote.rs, has the same order (a text at the server), and the property test a_paced_send_loses_no_typed_text asserts no refusal and no warning, so no test fails deterministically without the check. | crates/mu-model/tests/paced.rs:157 — "started(&rig, ARIA, &["one", "two"], 0);" | In a_second_paced_send_to_the_same_world, start the first paced send with a wait such as 1000 ms and accept `one`, so that the paced send waits with no text at the server, before the second start to alpha/aria. Keep the assertions of the refusal, the warning and the start of beta/bryn. |  | severity? should-fix 0.65 | false-test |
| R-40 | verify | blocker | in-change | With an empty search text and an open range, Enter, Ctrl+P or Ctrl+N keeps the range as marks and closes it. SearchView::find calls keep_range before it checks the empty text. The requirement says that with an empty search text these entries do nothing. Example: the rows t1 to t9, a range opened at t9, the selection at t7 and no search text. Enter closes the range, so a later Up still shows 3 marked and not 4. The range requirement of another batch says that these entries keep an open range, so the spec gives two results for this input. D6 says the view keeps the range 'before it asks the core' for a find, and here no find is asked. | crates/mu-tui/src/search_view.rs:638 — "if self.in_review() \|\| !self.keep_range() \|\| self.text.trim().is_empty() {" | Settle which rule wins. By D6, check the empty search text before keep_range in SearchView::find, and add to the range requirement that with an empty search text these entries keep no range. Add a test in crates/mu-tui/tests/search_view.rs: an open range, an empty text and Enter, then Up, and assert that the count of marks grows. If the range rule wins instead, change the sentence of 'The keys go to the next match' and add the same test with the kept count. |  | severity? should-fix 0.64 | unmet-requirement |
| R-41 | verify | blocker | in-change | the requirement 'The core opens the newest lines of a world' is PARTIAL: The sentence says: 'These lines SHALL be the lines around a line of the core, and each rule of the lines around a line SHALL hold for them.' Input: around_newest of alpha/aria, a first answer with no event and next 60, then an answer with the events 50 to 1. Around.newer stays 0, so a read of newer lines calls After(0) in place of After(50), and the oldest lines of the world land after the newest ones (ver-1). The other parts hold: one call with no start and the limit 100, and no call for a world that does not show. | review > requirement — "The core opens the newest lines of a world" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-42 | verify | blocker | in-change | the requirement 'A world has one paced send at a time' is PARTIAL: The code holds the sentence: paced_refusal refuses a world with a paced send or a released send, and a paced text never waits behind another text. But the only test of the scenario 'A second paced send to the same world' keeps the first paced text at the server, so the check of a released send refuses the second start by itself, and the test passes with the check of a running paced send removed (ver-1). | review > requirement — "A world has one paced send at a time" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-43 | verify | blocker | in-change | the requirement 'The keys go to the next match' is PARTIAL: The sentence 'With an empty search text, these entries SHALL do nothing.' does not hold for one input: an empty search text, an open range from t9 to t7, and Enter. SearchView::find runs keep_range before the check of the empty text, so the range closes and its lines get marks (ver-1). The finds with a text hold, and each scenario has a test that fails without its behavior. The range requirement of another batch asks for the opposite on this input, so the spec has to settle which rule wins. | review > requirement — "The keys go to the next match" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-44 | verify | blocker | in-change | the requirement 'A key starts a range and keeps it' is PARTIAL: The code holds the whole sentence: range() opens a range at the selected line or keeps it, range_lines leaves out sent lines, and mark() returns while a range is open. But the only test of the scenario 'A mark key in an open range' still passes when that guard is removed, because a line that is marked and in the range counts one time (ver-1). So no test fails without the rule that search-mark does nothing in an open range. | review > requirement — "A key starts a range and keeps it" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-45 | verify | blocker | in-change | the requirement 'The view reads older and newer lines from the journal' is PARTIAL: The sentence says: 'WHEN the selection reaches the oldest loaded line, and the journal holds older lines, the view SHALL load 100 more of them.' The view asks for older lines only in move_selection. With t1 to t300 in the journal and t201 to t300 held, typing t201 finds the held line t201 and selects place 0, and no read of t101 to t200 starts (ver-1). The three scenarios hold, and their tests assert them. | review > requirement — "The view reads older and newer lines from the journal" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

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

## Judge

judge: 12 questions, 0.001 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A search can ask for the IC lines | MET | crates/mu-model/src/calls.rs:392 — "ic: kinds == SearchKinds::Ic,"; crates/mu-model/src/calls.rs:388 — "SearchKinds::All \| SearchKinds::Ic => Vec::new(),"; crates/mu-model/src/state/search.rs:534 — "kinds: self.kinds,"; crates/mu-model/tests/search.rs:879 — "[call_of(SearchKinds::Ic, "", SearchFrom::Before(101), 100)]"; crates/mu-model/src/calls.rs:452 — "(true, vec![])," |  | 8 |
| The lines around a line have kinds | MET | crates/mu-model/src/state/search.rs:594 — "kinds: self.kinds,"; crates/mu-model/src/state/search.rs:606 — "kinds: self.kinds,"; crates/mu-model/tests/search.rs:906 — "vec![call_of(SearchKinds::Ic, "", SearchFrom::After(50), 100)]"; crates/mu-model/tests/search.rs:922 — "[call_of(SearchKinds::Ic, "", SearchFrom::Before(40), 100)]" |  | 8 |
| The core opens the newest lines of a world | PARTIAL | crates/mu-model/src/state/search.rs:578 — "self.older = Some(SearchFrom::Newest);"; crates/mu-model/src/core.rs:289 — "if state.session.find_shown(&world).is_none() {"; crates/mu-model/src/state/search.rs:676 — "self.newer = self.lines.last().map_or(0, \|last\| last.seq);"; crates/mu-model/tests/search.rs:961 — "assert_eq!(calls(&rig), [call("", SearchFrom::After(50), 100)]);" | The sentence says: 'These lines SHALL be the lines around a line of the core, and each rule of the lines around a line SHALL hold for them.' Input: around_newest of alpha/aria, a first answer with no event and next 60, then an answer with the events 50 to 1. Around.newer stays 0, so a read of newer lines calls After(0) in place of After(50), and the oldest lines of the world land after the newest ones (ver-1). The other parts hold: one call with no start and the limit 100, and no call for a world that does not show. | 8 |
| The lines around a line take a search text | MET | crates/mu-model/src/state/search.rs:221 — "around.answers += 1;"; crates/mu-model/src/state/search.rs:286 — "line.matched = around.matched(&line.text);"; crates/mu-model/tests/search.rs:990 — "vec![parts(&[StatePart::Around])],"; crates/mu-model/tests/search.rs:1021 — "Some(("two dragons".to_owned(), vec![4, 5, 6, 7, 8, 9]))" |  | 8 |
| The core finds the next line that matches | MET | crates/mu-model/src/state/search.rs:608 — "limit: 1,"; crates/mu-model/src/state/search.rs:233 — "if around.query.text().trim().is_empty() {"; crates/mu-model/src/state/search.rs:636 — "self.open(Some(event.seq));"; crates/mu-model/tests/search.rs:1063 — "vec![call("", SearchFrom::Before(8), 100)],"; crates/mu-model/tests/search.rs:1097 — "(false, Some(FindResult::NoLine(Toward::Older)))," |  | 8 |
| A find reads on and the newest find wins | MET | crates/mu-model/src/state/search.rs:626 — "Toward::Older => SearchFrom::Before(answer.next),"; crates/mu-model/src/state/search.rs:244 — "self.drop_answer(Target::Find);"; crates/mu-model/src/state/search.rs:274 — "self.end_find();"; crates/mu-model/tests/search.rs:1171 — "vec![call("dra", SearchFrom::Before(50), 1)]"; crates/mu-model/tests/search.rs:1149 — "vec![call("dragon", SearchFrom::Before(30), 1)]," |  | 8 |
| The core reads the lines around a line | MET | crates/mu-model/src/state/search.rs:574 — "self.older = Some(SearchFrom::Before(event.saturating_add(1)));"; crates/mu-model/src/core.rs:289 — "if state.session.find_shown(&world).is_none() {"; crates/mu-model/tests/search.rs:517 — "vec![call("", SearchFrom::After(50), 100)]"; crates/mu-model/tests/search.rs:571 — "assert_eq!(seqs(&rig), [1, 2, 3]);" |  | 8 |
| A page gives the lines around a line | MET | crates/mu-model/src/state/search.rs:284 — "let mut lines = page(&around.lines, before, count);"; crates/mu-model/tests/search.rs:582 — "assert_eq!((around_seqs(&rig), matched), (vec![49, 50, 51], false));" |  | 8 |
| A failed call of a search gives its reason | MET | crates/mu-model/src/state/search.rs:303 — "self.waits.clear();"; crates/mu-model/src/state/search.rs:305 — "around.find = None;"; crates/mu-model/tests/search.rs:463 — "[Some("the server is gone".to_owned()), None],"; crates/mu-model/tests/search.rs:1215 — "(false, None)" |  | 8 |
| A snapshot says what a search holds | MET | crates/mu-model/src/state/search.rs:405 — "finding: around.find.is_some() \|\| around.landing.is_some(),"; crates/mu-model/src/edge.rs:326 — "pub found: Option<FindResult>,"; crates/mu-model/tests/search.rs:748 — "(Some(3), None)"; crates/mu-model/tests/search.rs:1225 — "assert_eq!(find_of(&rig), (false, None));" |  | 8 |
| A marked row of the search view has a style | MET | crates/mu-config/src/theme.rs:466 — "(Part::ModalMarked, style("#e5c07b", true, false)),"; crates/mu-tui/src/view.rs:277 — "let marked = crate::theme::patch(model.theme.style(Part::ModalMarked), truecolor);"; crates/mu-tui/src/view.rs:617 — "frame.buffer_mut().set_style(whole, marked);"; crates/mu-tui/src/view.rs:620 — "frame.buffer_mut().set_style(whole, selected);"; crates/mu-cli/tests/config_store.rs:1539 — ""theme.modal-marked.fg = \\"#e5c07b\\" # default","; crates/mu-tui/tests/search_view.rs:1666 — "has_mark(cell) && !cell.modifier.contains(Modifier::REVERSED)"; crates/mu-cli/tests/client.rs:3785 — "look.fg == rgb(229, 192, 123) && look.bold"; crates/mu-tui/tests/search_view.rs:1707 — "cell.modifier.contains(Modifier::UNDERLINED) && !cell.modifier.contains(Modifier::BOLD)" |  | 8 |
| The keys move the selection | MET | crates/mu-tui/src/search_view.rs:797 — "self.selected = step.target(before, count, rows);"; crates/mu-tui/src/modal.rs:87 — "Self::Lines(count) => by(count, 1),"; crates/mu-tui/src/search_view.rs:816 — "if down && before.is_some() && before == count.checked_sub(1) {"; crates/mu-tui/src/update.rs:547 — "let idle = bound.is_none_or(\|entry\| SEARCH_VIEW_ENTRIES.contains(&entry.entry().name));"; crates/mu-tui/src/history_search.rs:159 — "self.selected = step.target(self.selected, self.rows.len(), rows);"; crates/mu-tui/tests/search_view.rs:991 — "assert_eq!(rows.len(), 3, "{rows:?}");"; crates/mu-tui/tests/search_view.rs:993 — "assert_eq!(selected(&app), Some("one"));"; crates/mu-tui/tests/search_view.rs:1023 — "assert_eq!(selected(&app), Some("t1500"));"; crates/mu-tui/tests/history_search.rs:788 — "assert_eq!(selected(&app), Some("one"));" |  | 8 |
| The default sequences of the panes | MET | crates/mu-tui/src/keymap.rs:610 — "("leader w s", "send-stop"),"; crates/mu-tui/src/keymap.rs:618 — "("leader s q", "quote"),"; crates/mu-tui/src/keymap.rs:744 — "for (text, entry) in Self::DEFAULT_SEQUENCES {"; crates/mu-tui/src/update.rs:1353 — "open_search(model, "quote", SearchKinds::Ic, text.as_deref());"; crates/mu-model/src/texts.rs:182 — "Stop::None => self.hint(Level::Warning, &format!("no send runs for {world}")),"; crates/mu-tui/tests/app.rs:7792 — "assert!(top.contains("IC lines"), "{top}");"; crates/mu-tui/tests/app.rs:7799 — "let warning = support::warning("no send runs for alpha/aria");"; crates/mu-tui/tests/app.rs:7809 — "assert!(moved && help_has(&app, "focus-next"));" |  | 8 |
| A quote takes lines of the game of one world | MET | crates/mu-model/src/quote.rs:150 — "if lines.iter().any(\|line\| line.sent) {"; crates/mu-model/src/quote.rs:153 — "if let Some(other) = lines.iter().find(\|line\| line.world != world) {"; crates/mu-model/src/quote.rs:168 — "ordered.sort_by_key(\|line\| line.seq);"; crates/mu-model/tests/quote.rs:121 — "quoted(&rig, ARIA, lines, ""),"; crates/mu-model/tests/quote.rs:135 — "assert_eq!((took, rig.take().0), (None, vec![]));" |  | 8 |
| A quote is plain text | MET | crates/mu-model/src/quote.rs:175 — "let text = plain(&line.text);"; crates/mu-model/src/quote.rs:79 — "for character in text.chars() {"; crates/mu-model/tests/quote.rs:162 — "Some(owned(&["@emit %50\\\\% of a\\\\\\\\b"]))"; crates/mu-model/tests/quote.rs:151 — "quote(&rig, &["\\u{1b}[31ma dragon"], "")," |  | 8 |
| With no groups each line is one text | MET | crates/mu-model/src/quote.rs:176 — "let blank = text.chars().all(char::is_whitespace);"; crates/mu-model/src/quote.rs:190 — "let alone = escaped.iter().filter(\|(_, blank)\| !blank);"; crates/mu-model/tests/quote.rs:186 — "assert_eq!(quote(&rig, &["a b", "  "], ""), Some(owned(&["a%bb"])));"; crates/mu-model/tests/quote.rs:179 — "Some(owned(&["@emit one", "@emit two"]))" |  | 8 |
| Lines join into groups under the size limit | MET | crates/mu-model/src/quote.rs:187 — "groups(&escaped, prefix.len(), line_break.len(), max_bytes)"; crates/mu-model/src/quote.rs:218 — "let fits = bytes + line_break + text.len() <= max_bytes;"; crates/mu-model/tests/quote.rs:235 — "(Some(owned(&["é\\\\%\\nab"])), Some(owned(&["é\\\\%", "ab"])))"; crates/mu-model/tests/quote.rs:214 — "Some(owned(&["@emit aaaa\\nbbbb"]))" |  | 8 |
| A line that is longer than the limit goes alone | MET | crates/mu-model/src/quote.rs:223 — "if open.is_empty() {"; crates/mu-model/tests/quote.rs:247 — "Some(owned(&["@emit ab", &format!("@emit {long}"), "@emit cd"]))" |  | 8 |
| A group keeps an empty line only inside it | MET | crates/mu-model/src/quote.rs:220 — "open.truncate(kept);"; crates/mu-model/src/quote.rs:225 — "if !blank {"; crates/mu-model/tests/quote.rs:258 — "Some(owned(&["one\\n\\ntwo"]))"; crates/mu-model/tests/quote.rs:267 — "Some(owned(&["aaaa", "bbbb"]))" |  | 8 |
| A quote has limits | MET | crates/mu-model/src/quote.rs:156 — "if lines.len() > LINES_MAX {"; crates/mu-model/src/quote.rs:159 — "let characters = prefix.chars().count();"; crates/mu-model/src/quote.rs:163 — "if prefix.chars().any(char::is_control) {"; crates/mu-model/src/quote.rs:180 — "if escaped.iter().all(\|(_, blank)\| *blank) {"; crates/mu-model/tests/quote.rs:284 — "assert!(warning.contains("at most 1000 lines"), "{warning}");"; crates/mu-model/tests/quote.rs:301 — "[true, false, false]"; crates/mu-model/tests/quote.rs:310 — "assert!(warning.contains("no line to send"), "{warning}");" |  | 8 |
| A quote says its counts before it goes | MET | crates/mu-model/src/texts.rs:112 — "let (lines, texts) = quote(world, lines, values, line_break, prefix)"; crates/mu-model/src/texts.rs:118 — "wait_ms: values.wait_ms(),"; crates/mu-model/src/quote.rs:195 — "lines: groups.iter().map(Vec::len).sum(),"; crates/mu-model/tests/quote.rs:335 — "assert_eq!((plan, rig.take().0), (plan_of(3, 2, 500, "@emit "), vec![]));"; crates/mu-model/tests/quote.rs:341 — "assert_eq!(plan(&rig, &["one", "", "two"], ""), plan_of(3, 1, 0, ""));"; crates/mu-model/tests/quote.rs:353 — "assert_eq!(plan(&rig, &["one"], "").wait_ms, 0);" |  | 8 |
| A quote goes as a paced send | MET | crates/mu-model/src/texts.rs:94 — "Ok(quote) => self.send_paced(world, quote.texts, wait_ms),"; crates/mu-model/tests/quote.rs:380 — "Duration::from_millis(500),"; crates/mu-model/tests/quote.rs:392 — "assert_eq!(quote(&rig, &["one"], ""), None);" |  | 8 |
| A request can ask for only the IC lines | MET | crates/mu-core/src/journal.rs:160 — "&& (!self.only_main \|\| matches!(event.streams.names(), [name] if name.as_str() == MAIN))"; crates/mu-server/src/service.rs:787 — "kinds = LineKinds {"; crates/mu-server/src/service.rs:815 — "if !search.only_main {"; crates/mu-cli/tests/search.rs:893 — "assert_eq!(texts(&reply), ["Bob waves."]);"; crates/mu-cli/tests/search.rs:906 — "assert_eq!(texts(&reply), ["wave bob", "Bob waves.", "Bob pages: hi"]);"; crates/mu-cli/tests/search.rs:913 — "assert_eq!(texts(&reply), ["Cat sits."]);" |  | 8 |
| The exclude patterns of a world drop its lines | MET | crates/mu-core/src/rules.rs:841 — "let plain = plain(&event.text);"; crates/mu-core/src/rules.rs:842 — "let text = cut(&plain, exclude.match_kib);"; crates/mu-core/src/portal.rs:433 — "pub fn exclude(&self, world: &WorldId) -> Option<Exclude> {"; crates/mu-cli/tests/search.rs:928 — "assert_eq!(ic_lines(&excluding("['^<OOC>']"), &lines).await, [""; 0]);"; crates/mu-cli/tests/search.rs:944 — "assert_eq!((texts(&before), texts(&after)), (vec!["<OOC> hi"], vec![]));"; crates/mu-cli/tests/search.rs:985 — "assert_eq!(ic_lines(&global, &[&long, "the END"]).await, [long]);" |  | 8 |
| A pattern that fails counts as no match | MET | crates/mu-core/src/rules.rs:531 — "Ran::Failed(error) => {"; crates/mu-core/src/rules.rs:852 — "if matches.judge(&mut found, &subject, timed) == Some(true) {"; crates/mu-cli/tests/search.rs:994 — "assert_eq!(ic_lines(&global, &[&letters, "zzz"]).await, [letters]);" |  | 8 |
| A request for IC lines names no sent line | MET | crates/mu-server/src/service.rs:782 — "if kinds.sent && !request.kinds.is_empty() {"; crates/mu-cli/tests/search.rs:1017 — "assert_eq!(results, [None, None, refused, refused]);" |  | 8 |
| The limits of a call count the lines that a pattern drops | MET | crates/mu-core/src/journal.rs:217 — "step: step - page.examined,"; crates/mu-core/src/journal.rs:238 — "if page.events.len() >= limit \|\| page.examined >= step {"; crates/mu-cli/tests/search.rs:1036 — "(texts(&first), first.next != 0, texts(&second)),"; crates/mu-core/src/journal/contract.rs:1148 — "(3, vec![], Some(Seq(3)))" |  | 8 |
| The exclude patterns of one call have a time limit | MET | crates/mu-core/src/rules.rs:860 — "stop: *spent > EXCLUDE_BUDGET,"; crates/mu-core/src/rules.rs:545 — "if timed.took > SLOW_CALL {"; crates/mu-core/src/journal.rs:229 — "if judged.stop {"; crates/mu-core/src/rules.rs:1703 — "assert_eq!((page_texts(&first), next), (lines[..6].to_vec(), Seq(6)));"; crates/mu-core/src/rules.rs:1715 — "assert_eq!(page_texts(&page), ["a2"]);"; crates/mu-core/src/journal/contract.rs:1242 — "assert_eq!((page_texts(&page), journal.last()), (vec!["a1"], Seq(2)));" |  | 8 |
| A quote group reaches the live TinyMUX game | MET | crates/mu-core/src/world/types/tinymux.toml:38 — "prefix = "@emit ""; crates/mu-core/src/world/types/tinymux.toml:44 — ""[" = '\\['"; crates/mu-core/src/session.rs:1935 — ".map(\|line_break\| text.replace('\\n', line_break.as_str()))"; crates/mu-server/tests/live_games.rs:412 — "const QUOTE_FIRST: &str = "50% \\\\ [add(1,2)] {x}; (y) ^ $ mux-quote-1";"; crates/mu-server/tests/live_games.rs:465 — "quote.escape().keys().all(\|c\| QUOTE_FIRST.contains(*c)),"; crates/mu-server/tests/live_games.rs:484 — "[visible(&first.text), visible(&second.text)]," |  | 8 |
| A quote group of the size limit comes back whole | MET | crates/mu-core/src/world/types/tinymux.toml:39 — "max_bytes = 3000"; crates/mu-core/src/session.rs:1935 — ".map(\|line_break\| text.replace('\\n', line_break.as_str()))"; crates/mu-server/tests/live_games.rs:493 — "text.replace('\\n', line_break).len(),"; crates/mu-server/tests/live_games.rs:503 — "line(event) && visible(&event.text) == *expected" |  | 8 |
| A paced send gives its texts in order with a wait | MET | crates/mu-model/src/state/paced.rs:213 — "if paced.wait.is_zero() {"; crates/mu-model/src/server.rs:529 — "self.outbox.effect(Effect::PacedWait { world, run, after });"; crates/mu-model/src/calls.rs:204 — "tokio::time::sleep(after).await;"; crates/mu-model/tests/paced.rs:83 — "fn the_wait_after_the_answer() {"; crates/mu-model/src/calls.rs:502 — "async fn a_paced_wait_gives_its_input_after_its_time() {"; crates/mu-model/tests/paced.rs:101 — "fn no_wait() {" |  | 8 |
| A paced send has limits | MET | crates/mu-model/src/texts.rs:126 — "if !(1..=TEXTS_MAX).contains(&count) {"; crates/mu-model/src/texts.rs:131 — "if wait_ms > WAIT_MAX_MS {"; crates/mu-model/tests/paced.rs:124 — "fn the_edges_of_the_count() {"; crates/mu-model/tests/paced.rs:142 — "fn the_edges_of_the_wait() {" |  | 8 |
| A world has one paced send at a time | PARTIAL | crates/mu-model/src/texts.rs:143 — "if self.paced.runs(world) \|\| self.session.sends().released(world).is_some() {"; crates/mu-model/tests/paced.rs:155 — "fn a_second_paced_send_to_the_same_world() {"; crates/mu-model/tests/paced.rs:173 — "fn a_typed_text_with_no_answer() {" | The code holds the sentence: paced_refusal refuses a world with a paced send or a released send, and a paced text never waits behind another text. But the only test of the scenario 'A second paced send to the same world' keeps the first paced text at the server, so the check of a released send refuses the second start by itself, and the test passes with the check of a running paced send removed (ver-1). | 8 |
| A paced send needs a connected world | MET | crates/mu-model/src/texts.rs:137 — "return Some(unknown_world(world));"; crates/mu-model/src/texts.rs:139 — "if self.session.at(index).state() != WorldStatus::Connected {"; crates/mu-model/tests/paced.rs:192 — "fn a_world_that_is_down() {"; crates/mu-model/tests/paced.rs:208 — "fn a_world_that_the_core_does_not_have() {" |  | 8 |
| A text of a paced send is no command and no history | MET | crates/mu-model/src/texts.rs:153 — "&& let Some(send) = self.session.send(world, [text])"; crates/mu-model/tests/paced.rs:224 — "fn a_text_that_starts_with_a_slash() {"; crates/mu-model/tests/paced.rs:234 — "fn the_history() {" |  | 8 |
| A typed text waits for the end of a paced send | MET | crates/mu-model/src/texts.rs:52 — "self.paced.keep(&id, texts);"; crates/mu-model/src/texts.rs:170 — "if let Some(send) = self.session.send(&world, kept) {"; crates/mu-model/tests/paced.rs:256 — "fn a_typed_line_during_a_paced_send() {"; crates/mu-model/tests/paced.rs:273 — "fn another_world() {"; crates/mu-model/tests/paced.rs:281 — "fn a_command_during_a_paced_send() {" |  | 8 |
| A refusal ends a paced send | MET | crates/mu-model/src/state/paced.rs:207 — "return self.end(&world).map_or(Step::Typed, Step::Refused);"; crates/mu-model/src/server.rs:515 — ".filter(\|send\| !(paced && send.id() == id))"; crates/mu-model/src/server.rs:534 — "self.end_paced(ended, Some((Level::Warning, reason.as_deref())));"; crates/mu-model/tests/paced.rs:294 — "fn the_server_refuses_the_second_text() {"; crates/mu-model/tests/paced.rs:315 — "fn no_answer_in_time() {" |  | 8 |
| The end of the stream ends a paced send | MET | crates/mu-model/src/server.rs:543 — "for ended in self.paced.end_each() {"; crates/mu-model/src/state/paced.rs:256 — "self.late.extend(paced.at_server);"; crates/mu-model/src/state/paced.rs:194 — "if self.late.remove(&id) {"; crates/mu-model/tests/paced.rs:334 — "fn the_server_stops() {"; crates/mu-model/tests/paced.rs:352 — "fn the_stream_ends_with_a_text_at_the_server() {" |  | 8 |
| The entry send-stop ends the paced send of the world in focus | MET | crates/mu-tui/src/registry.rs:443 — "shared(Group::Worlds, "send-stop"),"; crates/mu-model/src/commands.rs:492 — "Command::SendStop => self.stop_paced(seen.focus.as_deref()),"; crates/mu-model/src/state/paced.rs:245 — "paced.left.clear();"; crates/mu-model/src/texts.rs:182 — "Stop::None => self.hint(Level::Warning, &format!("no send runs for {world}")),"; crates/mu-model/tests/paced.rs:376 — "fn a_stop_between_two_texts() {"; crates/mu-model/tests/paced.rs:393 — "fn a_stop_with_a_text_at_the_server() {"; crates/mu-model/tests/paced.rs:410 — "fn no_paced_send() {"; crates/mu-model/tests/paced.rs:420 — "fn the_paced_send_of_another_world_goes_on() {" |  | 8 |
| A paced send that ends by itself gives no notice | MET | crates/mu-model/src/server.rs:531 — "Step::Done(ended) => self.end_paced(ended, None),"; crates/mu-model/tests/paced.rs:431 — "fn the_last_text() {" |  | 8 |
| A snapshot names each paced send | MET | crates/mu-model/src/state.rs:357 — "paced: self.paced.info(world.id()),"; crates/mu-model/src/state/paced.rs:188 — "current: count((paced.taken + 1).min(paced.total)),"; crates/mu-model/src/state.rs:626 — "a.worlds != b.worlds"; crates/mu-model/tests/paced.rs:444 — "fn the_second_of_three_texts() {"; crates/mu-model/tests/paced.rs:452 — "fn a_change_for_each_step() {" |  | 8 |
| The search view shows the lines of one world | MET | crates/mu-tui/src/search_view.rs:709 — "self.lines = lines.iter().map(Shown::of).collect();"; crates/mu-tui/src/view.rs:592 — "for (row, y) in shown.iter().zip(top..) {"; crates/mu-tui/tests/search_view.rs:515 — "assert_eq!(list_rows(&mut app), ["a dragon", "two", "a drake"]);"; crates/mu-tui/tests/search_view.rs:534 — "assert_eq!(colors(&draw(&mut app)), of_the_pane);" |  | 8 |
| A view with no line says why | MET | crates/mu-tui/src/search_view.rs:370 — "None if self.info.reading => LOADING,"; crates/mu-tui/src/search_view.rs:371 — "None => NO_LINE,"; crates/mu-tui/tests/search_view.rs:628 — "assert_eq!(list_rows(&mut app), ["no line"]);"; crates/mu-tui/tests/search_view.rs:606 — "assert_eq!(list_rows(&mut app), ["loading"]);" |  | 8 |
| Typed text finds while the user types | MET | crates/mu-tui/src/search_view.rs:629 — "let from = self.selected_line().map(\|line\| line.seq.saturating_add(1));"; crates/mu-tui/tests/search_view.rs:649 — "(Some("a drake"), Some("a dragon"))"; crates/mu-tui/tests/search_view.rs:689 — "assert_eq!(selected(&app), Some("two dragons"));" |  | 8 |
| The keys go to the next match | PARTIAL | crates/mu-tui/src/search_view.rs:638 — "if self.in_review() \|\| !self.keep_range() \|\| self.text.trim().is_empty() {"; crates/mu-tui/src/search_view.rs:641 — "let from = self.selected_line().map(\|line\| line.seq);"; crates/mu-tui/tests/search_view.rs:723 — "assert_eq!(calls, [vec![], vec![], vec![]]);" | The sentence 'With an empty search text, these entries SHALL do nothing.' does not hold for one input: an empty search text, an open range from t9 to t7, and Enter. SearchView::find runs keep_range before the check of the empty text, so the range closes and its lines get marks (ver-1). The finds with a text hold, and each scenario has a test that fails without its behavior. The range requirement of another batch asks for the opposite on this input, so the spec has to settle which rule wins. | 8 |
| The bottom row of the frame shows the state of a find | MET | crates/mu-tui/src/search_view.rs:871 — "Some(Toward::Older) => Some("no older match"),"; crates/mu-tui/src/search_view.rs:803 — "self.note = None;"; crates/mu-tui/tests/search_view.rs:741 — "assert!(bottom.contains("searching"), "{bottom}");"; crates/mu-tui/tests/search_view.rs:762 — "assert!(bottom.contains("no newer match"), "{bottom}");" |  | 8 |
| The matched characters show in each line | MET | crates/mu-tui/src/view.rs:596 — "if row.matched.iter().any(\|each\| each.contains(&byte)) {"; crates/mu-tui/tests/search_view.rs:782 — "assert_eq!(matched(&buffer, "drag"), [true; 4]);"; crates/mu-tui/tests/search_view.rs:795 — "assert_eq!(matched(&buffer, "two dragon")[4..], [true; 6]);"; crates/mu-tui/tests/search_view.rs:807 — "assert_eq!(matched(&buffer, "a dragon"), [false; 8]);" |  | 8 |
| The top row of the frame names the world, the kinds and the time | MET | crates/mu-tui/src/search_view.rs:850 — "let mut text = format!(": {}, {kinds}", self.world);"; crates/mu-tui/src/search_view.rs:56 — "const MINUTE: &str = "%Y-%m-%d %H:%M";"; crates/mu-tui/tests/search_view.rs:946 — "assert!(top.contains("2026-11-29 21:14"), "{top}");"; crates/mu-tui/tests/search_view.rs:961 — "assert!(second.contains("2026-11-28 09:30"), "{second}");" |  | 8 |
| Esc closes the search view | MET | crates/mu-tui/src/update.rs:1152 — "\|\| open.search_view_mut().is_some_and(SearchView::leave)"; crates/mu-tui/src/model.rs:237 — "self.core.around_close();"; crates/mu-tui/tests/search_view.rs:1037 — "assert_eq!((title(&app), app.input()), (None, "draft".to_owned()));"; crates/mu-tui/tests/search_view.rs:1048 — "assert_eq!(search_row(&mut app), "> type to find");" |  | 8 |
| The search view closes with its world and its journal | MET | crates/mu-tui/src/model.rs:215 — "None => self.modal = None,"; crates/mu-tui/src/model.rs:268 — "modal.menu().is_some() \|\| modal.search().is_some() \|\| modal.search_view().is_some()"; crates/mu-tui/tests/search_view.rs:1271 — "assert_eq!(list_rows(&mut app), ["one", "two"]);"; crates/mu-tui/tests/search_view.rs:1281 — "assert_eq!((title(&app), app.focused()), (None, Some(BRYN)));" |  | 8 |
| The kinds and the finds have modal entries | MET | crates/mu-tui/src/keymap.rs:520 — "keymap.bind(Chord::ctrl('p'), EntryId::of("search-older"));"; crates/mu-config/src/entries.rs:263 — "modal("search-older"),"; crates/mu-tui/tests/search_view.rs:1152 — "assert_eq!(selected(&app), Some("a dragon"));"; crates/mu-tui/tests/search_view.rs:1165 — "assert_eq!(draw(&mut app), before);" |  | 8 |
| The entry search-worlds stays and does nothing | MET | crates/mu-tui/src/update.rs:1331 — "Action::Ignore \| Action::SearchWorlds => Vec::new(),"; crates/mu-config/src/entries.rs:262 — "modal("search-worlds"),"; crates/mu-tui/tests/search_view.rs:1188 — "assert!(first.contains("alpha/aria, all lines"), "{first}");"; crates/mu-tui/tests/search_view.rs:1203 — "assert_eq!(search_row(&mut app), "> dra");" |  | 8 |
| The entry quote opens the search view on the IC lines | MET | crates/mu-tui/src/update.rs:1353 — "open_search(model, "quote", SearchKinds::Ic, text.as_deref());"; crates/mu-tui/src/registry.rs:410 — "group: Group::Scroll,"; crates/mu-tui/tests/search_view.rs:480 — "assert!(top.contains("alpha/aria, IC lines"), "{top}");"; crates/mu-tui/tests/search_view.rs:502 — "let warning = support::warning("quote needs a world in focus");" |  | 8 |
| A key marks a line of the game | MET | crates/mu-tui/src/search_view.rs:566 — "if self.marks.remove(&line.seq).is_some() {"; crates/mu-tui/src/search_view.rs:570 — "self.warning = Some(ONLY_GAME);"; crates/mu-tui/tests/search_view.rs:1414 — "assert_eq!((second, marked(&mut app)), (Some(2), Some(1)));"; crates/mu-tui/tests/search_view.rs:1426 — "assert!(warned_after_close(&mut app, &journal, text));" |  | 8 |
| A key starts a range and keeps it | PARTIAL | crates/mu-tui/src/search_view.rs:587 — "self.range = self.selected_line().map(\|line\| line.seq);"; crates/mu-tui/src/search_view.rs:517 — "!line.sent && ends.as_ref().is_some_and(\|ends\| ends.contains(&line.seq))"; crates/mu-tui/tests/search_view.rs:1463 — "assert_eq!(marked_rows(&mut app), ["t3", "t5", "t6", "t7", "t8", "t9"]);"; crates/mu-tui/tests/search_view.rs:1484 — "assert_eq!(marked(&mut app), Some(2));" | The code holds the whole sentence: range() opens a range at the selected line or keeps it, range_lines leaves out sent lines, and mark() returns while a range is open. But the only test of the scenario 'A mark key in an open range' still passes when that guard is removed, because a line that is marked and in the range counts one time (ver-1). So no test fails without the rule that search-mark does nothing in an open range. | 8 |
| A find or a change of the kinds keeps an open range as marks | MET | crates/mu-tui/src/search_view.rs:493 — "if push_limited(&mut next, &one_line(text)) && self.keep_range() {"; crates/mu-tui/src/search_view.rs:638 — "if self.in_review() \|\| !self.keep_range() \|\| self.text.trim().is_empty() {"; crates/mu-tui/src/search_view.rs:651 — "if self.in_review() \|\| !self.keep_range() {"; crates/mu-tui/tests/search_view.rs:1515 — "assert_eq!((selected(&app), count), (Some("t1"), Some(3)));"; crates/mu-tui/tests/search_view.rs:1534 — "assert_eq!(search_row(&mut app), "> type to find");" |  | 8 |
| The marks stay until the view closes | MET | crates/mu-tui/src/search_view.rs:228 — "marks: BTreeMap<u64, FoundLine>,"; crates/mu-tui/src/update.rs:689 — "let view = SearchView::new(world, kinds, text, model.zone.clone(), anchor);"; crates/mu-tui/tests/search_view.rs:1571 — "assert_eq!(marked_rows(&mut app), ["t1500"]);"; crates/mu-tui/tests/search_view.rs:1584 — "assert_eq!(marked_rows(&mut app), [] as [&str; 0]);" |  | 8 |
| The frame counts the marked lines | MET | crates/mu-tui/src/search_view.rs:542 — "self.marks.len() + new.count()"; crates/mu-tui/src/search_view.rs:876 — "let marked = (count > 0).then(\|\| format!("{count} marked"));"; crates/mu-tui/tests/search_view.rs:1596 — "assert_eq!(marked(&mut app), Some(3));" |  | 8 |
| A quote holds at most 1000 marked lines | MET | crates/mu-tui/src/search_view.rs:571 — "} else if self.marks.len() >= MARKS_MAX {"; crates/mu-tui/src/search_view.rs:598 — "if self.marked_count() > MARKS_MAX {"; crates/mu-tui/src/search_view.rs:813 — "if self.range_len() > RANGE_ASKS_MAX {"; crates/mu-tui/tests/search_view.rs:1611 — "assert!(warned_after_close(&mut app, &journal, TOO_MANY));"; crates/mu-tui/tests/search_view.rs:1632 — "assert_eq!((selected(&app), count), (Some("t201"), Some(1000)));"; crates/mu-tui/tests/search_view.rs:1644 — "assert_eq!((selected(&app), count), (Some("t1000"), Some(1000)));" |  | 8 |
| A key opens the review step | MET | crates/mu-tui/src/search_view.rs:419 — "let lines = self.marks.values().map(Shown::plain).collect();"; crates/mu-tui/src/search_view.rs:416 — "self.warning = Some(NO_MARK);"; crates/mu-tui/tests/search_view.rs:1792 — "assert_eq!(list_rows(&mut app), ["one", "three"]);"; crates/mu-tui/tests/search_view.rs:1818 — "assert!(plain.iter().zip(&red).all(\|(now, then)\| now != then));"; crates/mu-tui/tests/search_view.rs:1829 — "assert!(warned_after_close(&mut app, &journal, "no line is marked"));" |  | 8 |
| The review step names what goes to the game | MET | crates/mu-tui/src/search_view.rs:836 — ".map_or((0, 0, 0), \|plan\| (plan.lines, plan.texts, plan.wait_ms));"; crates/mu-tui/src/update.rs:716 — "let of_world = \|prefix: String\| core.quote_plan(world.clone(), lines.clone(), prefix);"; crates/mu-tui/tests/search_view.rs:1836 — "for part in ["Quote", "alpha/aria", "3 lines", "2 sends", "wait 500 ms"] {"; crates/mu-tui/tests/search_view.rs:1848 — "for part in ["1 line,", "1 send,", "wait 1000 ms"] {" |  | 8 |
| The review step edits the prefix | MET | crates/mu-tui/src/search_view.rs:480 — "prefix.extend(text.chars().filter(\|c\| !c.is_control()).take(room));"; crates/mu-tui/src/search_view.rs:469 — "self.prefix = Some(plan.prefix.chars().take(PREFIX_MAX).collect());"; crates/mu-tui/tests/search_view.rs:1856 — "assert_eq!(search_row(&mut app), "> @emit");"; crates/mu-tui/tests/search_view.rs:1876 — "assert!(top.contains("2 sends"), "{top}");"; crates/mu-tui/tests/search_view.rs:1893 — "assert_eq!(search_row(&mut app), "> say");" |  | 8 |
| Enter in the review step sends the quote | MET | crates/mu-tui/src/update.rs:751 — "let took = model.core().quote(world, lines, prefix);"; crates/mu-tui/src/search_view.rs:412 — "if self.in_review() \|\| self.selected.is_none() \|\| !self.keep_range() {"; crates/mu-tui/tests/search_view.rs:1920 — "assert_eq!(sends_of(&update(&mut app, waited)), [(ARIA, "@emit two")]);"; crates/mu-tui/tests/search_view.rs:1934 — "assert_eq!(list_rows(&mut app), ["two"]);"; crates/mu-tui/tests/search_view.rs:1973 — "assert_eq!(draw(&mut app), view);" |  | 8 |
| The review step moves with the selection | MET | crates/mu-tui/src/search_view.rs:422 — "selected: self.selected.replace(0),"; crates/mu-tui/src/search_view.rs:799 — "if self.in_review() {"; crates/mu-tui/tests/search_view.rs:1984 — "assert_eq!(selected(&app), Some("two"));" |  | 8 |
| Esc drops an open range and leaves the review step | MET | crates/mu-tui/src/search_view.rs:613 — "self.end_review() \|\| self.range.take().is_some()"; crates/mu-tui/src/update.rs:1152 — "\|\| open.search_view_mut().is_some_and(SearchView::leave)"; crates/mu-tui/tests/search_view.rs:2001 — "(Some("Search"), Some("t7"), Some(1))"; crates/mu-tui/tests/search_view.rs:2018 — "assert_eq!(marked(&mut app), Some(1));" |  | 8 |
| The marks have modal entries | MET | crates/mu-config/src/entries.rs:265 — "modal("search-mark"),"; crates/mu-tui/src/keymap.rs:522 — "keymap.bind(Chord::ctrl('t'), EntryId::of("search-mark"));"; crates/mu-tui/src/search_view.rs:563 — "let Some(line) = self.selected_line().cloned() else {"; crates/mu-tui/src/update.rs:761 — "if let Some(view) = model.modal.as_mut().and_then(Modal::search_view_mut) {"; crates/mu-tui/tests/search_view.rs:2028 — "assert_eq!(marked(&mut app), Some(1));"; crates/mu-tui/tests/search_view.rs:2042 — "assert_eq!(draw(&mut app), before);"; crates/mu-tui/tests/search_view.rs:2053 — "assert!(!bottom.contains("marked"), "{bottom}");"; crates/mu-tui/tests/search_view.rs:2063 — "assert_eq!(app.input(), "/search-mark");" |  | 8 |
| The entry search opens the search view | MET | crates/mu-tui/src/update.rs:683 — "let warning = format!("{entry} needs a world in focus");"; crates/mu-tui/src/update.rs:1349 — "open_search(model, "search", SearchKinds::All, text.as_deref());"; crates/mu-tui/src/keymap.rs:713 — "keymap.bind(Chord::ctrl('f'), EntryId::of("search"));"; crates/mu-tui/src/registry.rs:399 — "group: Group::Scroll,"; crates/mu-tui/tests/search_view.rs:464 — "assert_eq!(selected(&app), Some("The dragon enters the cave."));"; crates/mu-tui/tests/search_view.rs:450 — "let warning = support::warning("search needs a world in focus");"; crates/mu-tui/tests/search_view.rs:431 — "assert_eq!(search_row(&mut app), "> type to find");" |  | 8 |
| The newest line is at the bottom | MET | crates/mu-tui/src/search_view.rs:276 — "asks: vec![Ask::Newest(kinds)],"; crates/mu-tui/src/view.rs:582 — "let top = inner.bottom().saturating_sub(held);"; crates/mu-tui/src/search_view.rs:630 — "self.ask(Ask::Find(from, Toward::Older));"; crates/mu-tui/tests/search_view.rs:587 — "assert_eq!(rows, ["one", "two", "three"]);"; crates/mu-tui/tests/search_view.rs:595 — "assert_eq!((reversed(two), reversed(three)), (false, true));" |  | 8 |
| The search row holds the search text | MET | crates/mu-tui/src/view.rs:557 — "Span::styled(view.hint(), styles.filter),"; crates/mu-tui/src/update.rs:394 — "open.type_text(clean.split('\\n').next().unwrap_or_default());"; crates/mu-tui/tests/search_view.rs:889 — "assert_eq!(search_row(&mut app), "> dragon");"; crates/mu-tui/tests/search_view.rs:891 — "assert_eq!((title(&app), app.input()), (None, String::new()));" |  | 8 |
| A key cycles the kinds of line | MET | crates/mu-tui/src/search_view.rs:655 — "SearchKinds::All => SearchKinds::Game,"; crates/mu-tui/src/search_view.rs:664 — "Some(line) => Ask::Around(line.seq, self.kinds),"; crates/mu-tui/src/search_view.rs:727 — "self.selected = end.map(\|_\| after.saturating_sub(1));"; crates/mu-tui/tests/search_view.rs:832 — "assert_eq!(selected(&app), Some("Bob pages: hi"));"; crates/mu-tui/tests/search_view.rs:841 — "assert_eq!(selected(&app), Some("wave bob"));"; crates/mu-tui/tests/search_view.rs:871 — "assert_eq!(selected(&app), Some("t20"));"; crates/mu-tui/tests/search_view.rs:879 — "assert_eq!(search_row(&mut app), "> bob");" |  | 8 |
| The view reads older and newer lines from the journal | PARTIAL | crates/mu-tui/src/search_view.rs:819 — "} else if self.selected == Some(0) && self.info.older {"; crates/mu-tui/src/search_view.rs:817 — "self.ask(Ask::More(Toward::Newer));"; crates/mu-tui/tests/search_view.rs:1005 — "assert_eq!(selected(&app), Some("t101"));"; crates/mu-tui/tests/search_view.rs:1013 — "assert_eq!(list_rows(&mut app), ["t1", "t2"]);"; crates/mu-tui/tests/search_view.rs:1023 — "assert_eq!(selected(&app), Some("t1500"));" | The sentence says: 'WHEN the selection reaches the oldest loaded line, and the journal holds older lines, the view SHALL load 100 more of them.' The view asks for older lines only in move_selection. With t1 to t300 in the journal and t201 to t300 held, typing t201 finds the held line t201 and selects place 0, and no read of t101 to t200 starts (ver-1). The three scenarios hold, and their tests assert them. | 8 |
| The search view uses the modal context | MET | crates/mu-tui/src/update.rs:551 — "if open.search_view().is_some() && bound.is_none() && opens("search") {"; crates/mu-tui/src/update.rs:481 — "open.type_text(c.encode_utf8(&mut [0; 4]));"; crates/mu-tui/tests/search_view.rs:1071 — "assert_eq!((title(&app), app.input()), (None, String::new()));"; crates/mu-tui/tests/search_view.rs:1079 — "assert_eq!(search_row(&mut app), "> dragon");"; crates/mu-tui/tests/search_view.rs:1093 — "assert_eq!(selected(&app), Some("a cave"));" |  | 8 |
| The search view takes the room next to the editor | MET | crates/mu-tui/src/modal.rs:450 — "beside_editor(anchor, (screen.width, u16::MAX), CHROME_Y + 2, screen)"; crates/mu-tui/src/update.rs:691 — "if !view.has_room(model.screen_rect()) {"; crates/mu-tui/src/view.rs:153 — ".is_some_and(\|open\| !open.has_room(area))"; crates/mu-tui/tests/search_view.rs:1241 — "assert_eq!(area.bottom() + 1, editor.y);"; crates/mu-tui/tests/search_view.rs:1251 — "assert_eq!((title(&app), app.input()), (None, "a\\nb".to_owned()));"; crates/mu-tui/tests/search_view.rs:1261 — "assert_eq!((title(&app), app.input()), (None, "a\\nb".to_owned()));" |  | 8 |
| A failed search says so | MET | crates/mu-tui/src/model.rs:225 — "let warning = format!("the search failed: {reason}");"; crates/mu-model/src/state/search.rs:311 — "return None;"; crates/mu-tui/src/search_view.rs:672 — "self.failed = None;"; crates/mu-tui/tests/search_view.rs:2083 — "assert_eq!(selected(&app), Some("t500"));"; crates/mu-tui/tests/search_view.rs:2094 — "assert!(warnings(&mut app).contains(&support::warning(FAILED)));" |  | 8 |
| The top row counts the sends that wait | MET | crates/mu-model/src/state.rs:356 — "waiting: count(self.session.sends().waiting(world.id()) + self.paced.kept(world.id())),"; crates/mu-tui/src/view.rs:963 — "for count in [paced, waiting] {"; crates/mu-model/src/texts.rs:51 — "if self.paced.runs(&id) {"; crates/mu-tui/tests/app.rs:1384 — "assert_eq!(top(&mut app), "[alpha/aria] (2 waiting) beta/bryn*");"; crates/mu-tui/tests/send.rs:161 — ""[alpha/aria] (sending 1/2) (1 waiting)".to_owned()," |  | 8 |
| The top row shows a paced send | MET | crates/mu-tui/src/view.rs:947 — "format!(" (sending {}/{})", paced.current, paced.total)"; crates/mu-model/src/state/paced.rs:188 — "current: count((paced.taken + 1).min(paced.total)),"; crates/mu-model/src/state/paced.rs:255 — "let paced = self.worlds.remove(world)?;"; crates/mu-tui/tests/send.rs:130 — ""[alpha/aria] (sending 1/2)","; crates/mu-tui/tests/send.rs:141 — "assert_eq!(top(&mut app), "alpha/aria (sending 1/2) [beta/bryn]");" |  | 8 |
| The table quote sets how a world takes a quote | MET | crates/mu-core/src/world/check.rs:283 — "if prefix.chars().count() > MAX_QUOTE_PREFIX_CHARS {"; crates/mu-core/src/world/check.rs:307 — "if value.is_some_and(\|value\| value > max) {"; crates/mu-core/src/world/layer.rs:319 — "#[serde(deny_unknown_fields)]"; crates/mu-core/src/world/check.rs:469 — "if let Some(quote) = &fields.quote {"; crates/mu-cli/tests/world_config.rs:994 — "for text in [&"é".repeat(65), "a\\\\t"] {"; crates/mu-cli/tests/world_config.rs:1002 — "("max_bytes", [0, 65_536], [65_537, -1]),"; crates/mu-cli/tests/world_config.rs:1020 — "&["games/alpha.toml", "quote.delay"]," |  | 8 |
| The escape table of a quote | MET | crates/mu-core/src/world/check.rs:320 — "if entries.len() > MAX_QUOTE_ITEMS {"; crates/mu-core/src/world/check.rs:332 — "if !(1..=MAX_ESCAPE_VALUE_CHARS).contains(&value.chars().count()) {"; crates/mu-core/src/world/check.rs:337 — "if value.chars().any(char::is_control) {"; crates/mu-cli/tests/world_config.rs:1031 — "r#""x" = "éééééééé""#,"; crates/mu-cli/tests/world_config.rs:1042 — "r#""x" = "a\\tb""#,"; crates/mu-cli/tests/world_config.rs:1062 — "fails_naming(&table(33), &["games/alpha.toml", "quote.escape"]);" |  | 8 |
| The exclude patterns of a quote | MET | crates/mu-core/src/world/check.rs:349 — "if patterns.len() > MAX_QUOTE_ITEMS {"; crates/mu-core/src/world/check.rs:360 — "if text.is_empty() {"; crates/mu-core/src/world/check.rs:363 — "crate::rules::compile(text)"; crates/mu-cli/tests/world_config.rs:1067 — "for text in ["^(", ""] {"; crates/mu-cli/tests/world_config.rs:1079 — "fails_naming(&list(33).list(), &["games/alpha.toml", "quote.exclude"]);" |  | 8 |
| A later layer replaces a field of quote | MET | crates/mu-core/src/world/layer.rs:302 — "#[serde(from = "Vec<(String, String)>", into = "Vec<(String, String)>")]"; figment2@0.11.5:src/coalesce.rs:60 — "Order::Merge => other,"; crates/mu-core/src/world/resolve.rs:326 — "quote: Some(QuoteFields {"; crates/mu-cli/src/world.rs:617 — ""quote.prefix" => world.quote.prefix().into(),"; crates/mu-cli/tests/world_config.rs:1088 — ""escape = { \\"%\\" = \\"%%\\" } # games/alpha.toml","; crates/mu-cli/tests/world_config.rs:1104 — ""prefix = \\"\\" # characters/alpha/aria.toml","; crates/mu-cli/tests/world_config.rs:1124 — ""wait_ms = 1000 # default"," |  | 8 |
| The quote values of the built-in types | MET | crates/mu-core/src/world/types/tinymux.toml:38 — "prefix = "@emit ""; crates/mu-core/src/world/types/tinymux.toml:42 — ""%" = '\\%'"; crates/mu-core/src/world/layer.rs:448 — "struct QuirkQuote {"; crates/mu-cli/tests/world_config.rs:1147 — "assert_eq!(escape.len(), 12, "{text}");"; crates/mu-cli/tests/world_config.rs:1157 — "let line = "prefix = \\"@emit \\" # built-in tinymux";"; crates/mu-cli/tests/world_config.rs:1169 — "for line in ["prefix = \\"\\" # default", "max_bytes = 0 # default"] {"; crates/mu-core/tests/world_config.rs:508 — "let error = parse_quirks("tinymux", text).unwrap_err().to_string();" |  | 8 |
| Built-in types set only quirks and line rules | MET | crates/mu-core/src/world/layer.rs:439 — "quote: Option<QuirkQuote>,"; crates/mu-core/src/world/layer.rs:427 — "#[serde(deny_unknown_fields)]"; crates/mu-core/tests/world_config.rs:431 — "assert_eq!(rest, LayerFields::default(), "{}", layer.origin);"; crates/mu-core/tests/world_config.rs:473 — "assert!(!seen.contains(&next), "{name}: a loop through {next}");"; crates/mu-cli/tests/world_config.rs:1964 — "fails_naming(&config.list(), &["types/tinymux.toml", "tinymux"]);"; crates/mu-cli/tests/world_config.rs:1213 — "has_line(&text, "line_break = \\"%r\\"");" |  | 8 |
| ListWorlds gives the quote values of each world | MET | crates/mu-server/src/service.rs:996 — "&self.portal.quote(&id).unwrap_or_default(),"; crates/mu-server/src/convert.rs:90 — "quote: Some(quote_values(quote)).into(),"; crates/mu-core/src/world/quote.rs:46 — "wait_ms: fields.wait_ms.unwrap_or(Self::DEFAULT_WAIT_MS),"; crates/mu-proto/proto/mu/v1/portal.proto:215 — "message QuoteValues {"; crates/mu-cli/tests/worlds.rs:535 — "(("@emit ".to_owned(), 12, 3000, 500), Some("\\\\%"))"; crates/mu-cli/tests/worlds.rs:549 — "assert_eq!(values, (String::new(), 0, 0, 1000));"; crates/mu-cli/tests/worlds.rs:557 — "assert_eq!(values, (String::new(), 0, 0, 0));"; crates/mu-cli/tests/world_reload.rs:281 — "("say ", "pose ")" |  | 8 |
| A reload applies the quote values of a changed world | MET | crates/mu-core/src/world/mod.rs:712 — "\|\| *quote != old.quote"; crates/mu-core/src/world/quote.rs:96 — "self.prefix == other.prefix"; crates/mu-core/src/session.rs:309 — "quote: self.world.quote.clone(),"; crates/mu-core/src/session.rs:768 — "self.parts.router.changed();"; crates/mu-core/src/world/mod.rs:870 — "assert!(changes.live, "{field}");"; crates/mu-cli/tests/world_reload.rs:311 — "assert!(start < after, "{start} {after}");"; crates/mu-cli/tests/world_reload.rs:317 — "assert_eq!(game.connects(), 1);" |  | 8 |
| A fake world has the quote table of the global layer | MET | crates/mu-cli/src/server.rs:457 — "quote: host.global_quote().clone(),"; crates/mu-core/src/world/resolve.rs:155 — "None => Quote::default(),"; crates/mu-cli/tests/worlds.rs:568 — "assert_eq!(values, ("@emit ".to_owned(), 0, 100, 1000));"; crates/mu-cli/tests/worlds.rs:575 — "assert_eq!(values, (String::new(), 0, 0, 1000));" |  | 8 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The call of a search for IC lines | crates/mu-model/tests/search.rs: the_call_of_a_search_for_ic_lines; crates/mu-model/src/calls.rs: a_call_for_the_ic_lines_sets_ic_and_names_no_kind | covered | pass | 8 |
| The next page | crates/mu-model/tests/search.rs: the_next_page | covered | pass | 8 |
| A search for kinds stays as it was | crates/mu-model/tests/search.rs: a_search_for_kinds_stays_as_it_was; crates/mu-model/src/calls.rs: a_call_for_the_ic_lines_sets_ic_and_names_no_kind | covered | pass | 8 |
| The IC lines around an event | crates/mu-model/tests/search.rs: the_ic_lines_around_an_event | covered | pass | 8 |
| Older IC lines | crates/mu-model/tests/search.rs: older_ic_lines | covered | pass | 8 |
| The sent lines around an event | crates/mu-model/tests/search.rs: the_sent_lines_around_an_event | covered | pass | 8 |
| The newest lines | crates/mu-model/tests/search.rs: the_newest_lines | covered | pass | 8 |
| Newer lines after the newest | crates/mu-model/tests/search.rs: newer_lines_after_the_newest | covered | pass | 8 |
| The newest lines of a world that does not show | crates/mu-model/tests/search.rs: the_newest_lines_of_a_world_that_does_not_show | covered | pass | 8 |
| The matched characters of a held line | crates/mu-model/tests/search.rs: the_matched_characters_of_a_held_line | covered | pass | 8 |
| An empty search text | crates/mu-model/tests/search.rs: an_empty_search_text | covered | pass | 8 |
| The text stays for new lines | crates/mu-model/tests/search.rs: the_text_stays_for_new_lines | covered | pass | 8 |
| A find toward older lines | crates/mu-model/tests/search.rs: a_find_toward_older_lines | covered | pass | 8 |
| A find that gives a held line | crates/mu-model/tests/search.rs: a_find_that_gives_a_held_line | covered | pass | 8 |
| A find that gives a line far away | crates/mu-model/tests/search.rs: a_find_that_gives_a_line_far_away | covered | pass | 8 |
| A find toward newer lines | crates/mu-model/tests/search.rs: a_find_toward_newer_lines | covered | pass | 8 |
| A find that gives no line | crates/mu-model/tests/search.rs: a_find_that_gives_no_line | covered | pass | 8 |
| A find with no event | crates/mu-model/tests/search.rs: a_find_with_no_event | covered | pass | 8 |
| A find with an empty search text | crates/mu-model/tests/search.rs: a_find_with_an_empty_search_text | covered | pass | 8 |
| A find for the IC lines | crates/mu-model/tests/search.rs: a_find_for_the_ic_lines; crates/mu-model/src/calls.rs: a_call_for_the_ic_lines_sets_ic_and_names_no_kind | covered | pass | 8 |
| A find in two calls | crates/mu-model/tests/search.rs: a_find_in_two_calls | covered | pass | 8 |
| Three quick finds | crates/mu-model/tests/search.rs: three_quick_finds | covered | pass | 8 |
| A closed view drops the find | crates/mu-model/tests/search.rs: a_closed_view_drops_the_find | covered | pass | 8 |
| The two calls | crates/mu-model/tests/search.rs: the_two_calls | covered | pass | 8 |
| A world that does not show | crates/mu-model/tests/search.rs: a_world_that_does_not_show | covered | pass | 8 |
| The search stays | crates/mu-model/tests/search.rs: the_search_stays | covered | pass | 8 |
| The order of the journal | crates/mu-model/tests/search.rs: the_order_of_the_journal | covered | pass | 8 |
| The server is gone | crates/mu-model/tests/search.rs: the_server_is_gone | covered | pass | 8 |
| A find that fails | crates/mu-model/tests/search.rs: a_find_that_fails | covered | pass | 8 |
| An open search | crates/mu-model/tests/search.rs: an_open_search | covered | pass | 8 |
| Open lines with no find | crates/mu-model/tests/search.rs: open_lines_with_no_find | covered | pass | 8 |
| The part shows with its source | crates/mu-cli/tests/config_store.rs: the_part_shows_with_its_source | covered | pass | 8 |
| A marked row and the selected row | crates/mu-tui/tests/search_view.rs: a_marked_row_and_the_selected_row; crates/mu-cli/tests/client.rs: a_marked_row_in_24_bit_color | covered | pass | 8 |
| A marked row that is selected | crates/mu-tui/tests/search_view.rs: a_marked_row_that_is_selected | covered | pass | 8 |
| A layer sets the part | crates/mu-tui/tests/search_view.rs: a_layer_sets_the_part | covered | pass | 8 |
| Up and Down | crates/mu-tui/tests/search_view.rs: up_and_down | covered | pass | 8 |
| A line of two rows | crates/mu-tui/tests/search_view.rs: a_line_of_two_rows | covered | pass | 8 |
| Ctrl+R again | crates/mu-tui/tests/history_search.rs: ctrl_r_again_moves_up | covered | pass | 8 |
| Another key moves the selection | crates/mu-tui/tests/history_search.rs: another_key_moves_the_selection | covered | pass | 8 |
| A move with no match | crates/mu-tui/tests/history_search.rs: a_move_with_no_match | covered | pass | 8 |
| A page and the ends of the list | crates/mu-tui/tests/history_search.rs: a_page_and_the_ends_of_the_list | covered | pass | 8 |
| The key of the search and a plain letter | crates/mu-tui/tests/history_search.rs: the_key_of_the_search_wins_over_a_plain_letter | covered | pass | 8 |
| A printable key types its character | crates/mu-tui/tests/history_search.rs: a_printable_key_types_its_character | covered | pass | 8 |
| The table of the modal keys wins | crates/mu-tui/tests/history_search.rs: the_modal_table_wins_over_the_key_of_the_search | covered | pass | 8 |
| Up and Down | crates/mu-tui/tests/history_search.rs: up_and_down | covered | pass | 8 |
| A move stops at each end | crates/mu-tui/tests/history_search.rs: a_move_stops_at_each_end | covered | pass | 8 |
| A key of the search view under the key of the search | crates/mu-tui/tests/history_search.rs: a_key_of_the_search_view_under_the_key_of_the_search | covered | pass | 8 |
| The leader opens the help | crates/mu-tui/tests/app.rs: the_leader_opens_the_help | covered | pass | 8 |
| The leader starts arrange mode | crates/mu-tui/tests/arrange.rs: the_leader_starts_arrange_mode | covered | pass | 8 |
| Each default key of an entry still works | crates/mu-tui/tests/app.rs: each_default_chord_still_works | covered | pass | 8 |
| The leader opens a quote | crates/mu-tui/tests/app.rs: the_leader_opens_a_quote | covered | pass | 8 |
| The leader stops a send | crates/mu-tui/tests/app.rs: the_leader_stops_a_send | covered | pass | 8 |
| The order of the journal | crates/mu-model/tests/quote.rs: the_order_of_the_journal | covered | pass | 8 |
| A sent line | crates/mu-model/tests/quote.rs: a_sent_line | covered | pass | 8 |
| A line of another world | crates/mu-model/tests/quote.rs: a_line_of_another_world | covered | pass | 8 |
| No color | crates/mu-model/tests/quote.rs: no_color | covered | pass | 8 |
| The escape table | crates/mu-model/tests/quote.rs: the_escape_table | covered | pass | 8 |
| A character with no key | crates/mu-model/tests/quote.rs: a_character_with_no_key | covered | pass | 8 |
| Three lines and an empty line | crates/mu-model/tests/quote.rs: three_lines_and_an_empty_line | covered | pass | 8 |
| An escape of the space | crates/mu-model/tests/quote.rs: an_escape_of_the_space | covered | pass | 8 |
| A size limit and no line break | crates/mu-model/tests/quote.rs: a_size_limit_and_no_line_break | covered | pass | 8 |
| Two groups | crates/mu-model/tests/quote.rs: two_groups | covered | pass | 8 |
| A size that equals the limit | crates/mu-model/tests/quote.rs: a_size_that_equals_the_limit | covered | pass | 8 |
| One byte over the limit | crates/mu-model/tests/quote.rs: one_byte_over_the_limit | covered | pass | 8 |
| The size counts bytes after the escape | crates/mu-model/tests/quote.rs: the_size_counts_bytes_after_the_escape | covered | pass | 8 |
| A long line between two short lines | crates/mu-model/tests/quote.rs: a_long_line_between_two_short_lines | covered | pass | 8 |
| An empty line between two paragraphs | crates/mu-model/tests/quote.rs: an_empty_line_between_two_paragraphs | covered | pass | 8 |
| An empty line at the edge of a group | crates/mu-model/tests/quote.rs: an_empty_line_at_the_edge_of_a_group | covered | pass | 8 |
| The count of the lines | crates/mu-model/tests/quote.rs: the_count_of_the_lines | covered | pass | 8 |
| The prefix | crates/mu-model/tests/quote.rs: the_prefix | covered | pass | 8 |
| Only empty lines | crates/mu-model/tests/quote.rs: only_empty_lines | covered | pass | 8 |
| The plan of a quote | crates/mu-model/tests/quote.rs: the_plan_of_a_quote | covered | pass | 8 |
| An empty line inside a group counts | crates/mu-model/tests/quote.rs: an_empty_line_inside_a_group_counts | covered | pass | 8 |
| A world with no quote value | crates/mu-model/tests/quote.rs: a_world_with_no_quote_value | covered | pass | 8 |
| A world with the wait 0 | crates/mu-model/tests/quote.rs: a_world_with_the_wait_0 | covered | pass | 8 |
| The texts go with the wait of the world | crates/mu-model/tests/quote.rs: the_texts_go_with_the_wait_of_the_world | covered | pass | 8 |
| A world with a running send | crates/mu-model/tests/quote.rs: a_world_with_a_running_send | covered | pass | 8 |
| A line with another stream | crates/mu-cli/tests/search.rs: a_line_with_another_stream | covered | pass | 8 |
| A line with the stream main and another stream | crates/mu-cli/tests/search.rs: a_line_with_the_stream_main_and_another_stream | covered | pass | 8 |
| A request with no field | crates/mu-cli/tests/search.rs: a_request_with_no_field | covered | pass | 8 |
| The query still applies | crates/mu-cli/tests/search.rs: the_query_still_applies | covered | pass | 8 |
| A pattern drops a line | crates/mu-cli/tests/search.rs: a_pattern_drops_a_line | covered | pass | 8 |
| A line with a color | crates/mu-cli/tests/search.rs: a_line_with_a_color | covered | pass | 8 |
| A pattern that comes after the line | crates/mu-cli/tests/search.rs: a_pattern_that_comes_after_the_line | covered | pass | 8 |
| Each world has its own patterns | crates/mu-cli/tests/search.rs: each_world_has_its_own_patterns | covered | pass | 8 |
| A world that the configuration no longer has | crates/mu-cli/tests/search.rs: a_world_that_the_configuration_no_longer_has | covered | pass | 8 |
| A pattern sees only the first KiB | crates/mu-cli/tests/search.rs: a_pattern_sees_only_the_first_kib | covered | pass | 8 |
| A pattern that backtracks too much | crates/mu-cli/tests/search.rs: a_pattern_that_backtracks_too_much | covered | pass | 8 |
| The kinds with the field | crates/mu-cli/tests/search.rs: the_kinds_with_the_field | covered | pass | 8 |
| A search through dropped lines | crates/mu-cli/tests/search.rs: a_search_through_dropped_lines | covered | pass | 8 |
| A call that passes the limit | crates/mu-core/src/rules.rs: a_call_that_passes_the_limit | covered | pass | 8 |
| A slow pattern is off for the rest of the call | crates/mu-core/src/rules.rs: a_slow_pattern_is_off_for_the_rest_of_the_call | covered | pass | 8 |
| A match outside the lock | crates/mu-core/src/journal/contract.rs: a_match_outside_the_lock | covered | pass | 8 |
| Two lines with each escaped character | crates/mu-server/tests/live_games.rs: tinymux (quote_groups, the first group) | covered | pass | 8 |
| A group of the size of the limit | crates/mu-server/tests/live_games.rs: tinymux (quote_groups, the group of the limit) | covered | pass | 8 |
| The wait after the answer | crates/mu-model/tests/paced.rs: the_wait_after_the_answer; crates/mu-model/src/calls.rs: a_paced_wait_gives_its_input_after_its_time | covered | pass | 8 |
| No wait | crates/mu-model/tests/paced.rs: no_wait | covered | pass | 8 |
| The focus moves | crates/mu-model/tests/paced.rs: the_focus_moves | covered | pass | 8 |
| The edges of the count | crates/mu-model/tests/paced.rs: the_edges_of_the_count | covered | pass | 8 |
| The edges of the wait | crates/mu-model/tests/paced.rs: the_edges_of_the_wait | covered | pass | 8 |
| A second paced send to the same world | crates/mu-model/tests/paced.rs: a_second_paced_send_to_the_same_world | partial | pass | 8 |
| A typed text with no answer | crates/mu-model/tests/paced.rs: a_typed_text_with_no_answer | covered | pass | 8 |
| A world that is down | crates/mu-model/tests/paced.rs: a_world_that_is_down | covered | pass | 8 |
| A world that the core does not have | crates/mu-model/tests/paced.rs: a_world_that_the_core_does_not_have | covered | pass | 8 |
| A text that starts with a slash | crates/mu-model/tests/paced.rs: a_text_that_starts_with_a_slash | covered | pass | 8 |
| The history | crates/mu-model/tests/paced.rs: the_history | covered | pass | 8 |
| A typed line during a paced send | crates/mu-model/tests/paced.rs: a_typed_line_during_a_paced_send | covered | pass | 8 |
| Another world | crates/mu-model/tests/paced.rs: another_world | covered | pass | 8 |
| A command during a paced send | crates/mu-model/tests/paced.rs: a_command_during_a_paced_send | covered | pass | 8 |
| The server refuses the second text | crates/mu-model/tests/paced.rs: the_server_refuses_the_second_text | covered | pass | 8 |
| No answer in time | crates/mu-model/tests/paced.rs: no_answer_in_time | covered | pass | 8 |
| The server stops | crates/mu-model/tests/paced.rs: the_server_stops | covered | pass | 8 |
| The stream ends with a text at the server | crates/mu-model/tests/paced.rs: the_stream_ends_with_a_text_at_the_server | covered | pass | 8 |
| A stop between two texts | crates/mu-model/tests/paced.rs: a_stop_between_two_texts | covered | pass | 8 |
| A stop with a text at the server | crates/mu-model/tests/paced.rs: a_stop_with_a_text_at_the_server | covered | pass | 8 |
| No paced send | crates/mu-model/tests/paced.rs: no_paced_send | covered | pass | 8 |
| The paced send of another world goes on | crates/mu-model/tests/paced.rs: the_paced_send_of_another_world_goes_on | covered | pass | 8 |
| The last text | crates/mu-model/tests/paced.rs: the_last_text | covered | pass | 8 |
| The second of three texts | crates/mu-model/tests/paced.rs: the_second_of_three_texts | covered | pass | 8 |
| A change for each step | crates/mu-model/tests/paced.rs: a_change_for_each_step | covered | pass | 8 |
| The lines between two matches | crates/mu-tui/tests/search_view.rs: the_lines_between_two_matches | covered | pass | 8 |
| The colors of the game | crates/mu-tui/tests/search_view.rs: the_colors_of_the_game | covered | pass | 8 |
| A long line wraps | crates/mu-tui/tests/search_view.rs: a_long_line_wraps | covered | pass | 8 |
| The sent lines show with the game lines | crates/mu-tui/tests/search_view.rs: the_sent_lines_show_with_the_game_lines | covered | pass | 8 |
| The pane stays | crates/mu-tui/tests/search_view.rs: the_pane_stays | covered | pass | 8 |
| A world with no sent line | crates/mu-tui/tests/search_view.rs: a_world_with_no_sent_line | covered | pass | 8 |
| A read that still runs | crates/mu-tui/tests/search_view.rs: a_read_that_still_runs | covered | pass | 8 |
| Each character moves the selection | crates/mu-tui/tests/search_view.rs: each_character_moves_the_selection | covered | pass | 8 |
| Backspace keeps the selection | crates/mu-tui/tests/search_view.rs: backspace_keeps_the_selection | covered | pass | 8 |
| No line matches | crates/mu-tui/tests/search_view.rs: no_line_matches | covered | pass | 8 |
| A match far before the loaded lines | crates/mu-tui/tests/search_view.rs: a_match_far_before_the_loaded_lines | covered | pass | 8 |
| The selected line matches | crates/mu-tui/tests/search_view.rs: the_selected_line_matches | covered | pass | 8 |
| Enter goes to the older match | crates/mu-tui/tests/search_view.rs: enter_goes_to_the_older_match | covered | pass | 8 |
| Ctrl+P and Ctrl+N | crates/mu-tui/tests/search_view.rs: ctrl_p_and_ctrl_n | covered | pass | 8 |
| Enter with an empty search text | crates/mu-tui/tests/search_view.rs: enter_with_an_empty_search_text | covered | pass | 8 |
| A find that still runs | crates/mu-tui/tests/search_view.rs: a_find_that_still_runs | covered | pass | 8 |
| No older match | crates/mu-tui/tests/search_view.rs: no_older_match | covered | pass | 8 |
| No newer match | crates/mu-tui/tests/search_view.rs: no_newer_match | covered | pass | 8 |
| A move clears the note | crates/mu-tui/tests/search_view.rs: a_move_clears_the_note | covered | pass | 8 |
| The matched characters | crates/mu-tui/tests/search_view.rs: the_matched_characters | covered | pass | 8 |
| A match in a line that is not selected | crates/mu-tui/tests/search_view.rs: a_match_in_a_line_that_is_not_selected | covered | pass | 8 |
| An erased search text | crates/mu-tui/tests/search_view.rs: an_erased_search_text | covered | pass | 8 |
| The world and the kinds | crates/mu-tui/tests/search_view.rs: the_world_and_the_kinds | covered | pass | 8 |
| The time of a line | crates/mu-tui/tests/search_view.rs: the_time_of_a_line | covered | pass | 8 |
| The date follows the selection | crates/mu-tui/tests/search_view.rs: the_date_follows_the_selection | covered | pass | 8 |
| One Esc | crates/mu-tui/tests/search_view.rs: one_esc | covered | pass | 8 |
| A new search starts empty | crates/mu-tui/tests/search_view.rs: a_new_search_starts_empty | covered | pass | 8 |
| A new line does not come into the view | crates/mu-tui/tests/search_view.rs: a_new_line_does_not_come_into_the_view | covered | pass | 8 |
| The world leaves the list | crates/mu-tui/tests/search_view.rs: the_world_leaves_the_list | covered | pass | 8 |
| A new journal | crates/mu-tui/tests/search_view.rs: a_new_journal | covered | pass | 8 |
| Another key for the kinds | crates/mu-tui/tests/search_view.rs: another_key_for_the_kinds | covered | pass | 8 |
| Another key for the older match | crates/mu-tui/tests/search_view.rs: another_key_for_the_older_match | covered | pass | 8 |
| A modal entry is no command | crates/mu-tui/tests/search_view.rs: a_modal_entry_is_no_command | covered | pass | 8 |
| The find keys in the list of commands | crates/mu-tui/tests/search_view.rs: the_find_keys_in_the_list_of_commands | covered | pass | 8 |
| A key of the panes in the view | crates/mu-tui/tests/search_view.rs: a_key_of_the_panes_in_the_view | covered | pass | 8 |
| A layer that binds the entry | crates/mu-tui/tests/search_view.rs: a_layer_that_binds_the_entry | covered | pass | 8 |
| Ctrl+A with the built-in keys | crates/mu-tui/tests/search_view.rs: ctrl_a_with_the_built_in_keys | covered | pass | 8 |
| The command opens the view | crates/mu-tui/tests/search_view.rs: the_command_opens_the_view | covered | pass | 8 |
| The quote command gives the text | crates/mu-tui/tests/search_view.rs: the_quote_command_gives_the_text | covered | pass | 8 |
| No world has the focus | crates/mu-tui/tests/search_view.rs: no_world_has_the_focus | covered | pass | 8 |
| A mark and its removal | crates/mu-tui/tests/search_view.rs: a_mark_and_its_removal | covered | pass | 8 |
| A mark on a sent line | crates/mu-tui/tests/search_view.rs: a_mark_on_a_sent_line | covered | pass | 8 |
| A range that grows and shrinks | crates/mu-tui/tests/search_view.rs: a_range_that_grows_and_shrinks | covered | pass | 8 |
| A range upward and downward of its start | crates/mu-tui/tests/search_view.rs: a_range_upward_and_downward_of_its_start | covered | pass | 8 |
| A kept range | crates/mu-tui/tests/search_view.rs: a_kept_range | covered | pass | 8 |
| A range over sent lines | crates/mu-tui/tests/search_view.rs: a_range_over_sent_lines | covered | pass | 8 |
| A mark key in an open range | crates/mu-tui/tests/search_view.rs: a_mark_key_in_an_open_range | partial | pass | 8 |
| A range in the IC lines | crates/mu-tui/tests/search_view.rs: a_range_in_the_ic_lines | covered | pass | 8 |
| Typed text during a range | crates/mu-tui/tests/search_view.rs: typed_text_during_a_range | covered | pass | 8 |
| A find key during a range | crates/mu-tui/tests/search_view.rs: a_find_key_during_a_range | covered | pass | 8 |
| Tab during a range | crates/mu-tui/tests/search_view.rs: tab_during_a_range | covered | pass | 8 |
| Typed text with a range past 1000 lines | crates/mu-tui/tests/search_view.rs: typed_text_with_a_range_past_1000_lines | covered | pass | 8 |
| Another kind and back | crates/mu-tui/tests/search_view.rs: another_kind_and_back | covered | pass | 8 |
| A mark far from the selection | crates/mu-tui/tests/search_view.rs: a_mark_far_from_the_selection | covered | pass | 8 |
| A new view has no mark | crates/mu-tui/tests/search_view.rs: a_new_view_has_no_mark | covered | pass | 8 |
| A marked line in a range | crates/mu-tui/tests/search_view.rs: a_marked_line_in_a_range | covered | pass | 8 |
| The line 1001 | crates/mu-tui/tests/search_view.rs: the_line_1001 | covered | pass | 8 |
| A range past 1000 lines | crates/mu-tui/tests/search_view.rs: a_range_past_1000_lines | covered | pass | 8 |
| The review key with a range past 1000 lines | crates/mu-tui/tests/search_view.rs: the_review_key_with_a_range_past_1000_lines | covered | pass | 8 |
| A range of the size of the view | crates/mu-tui/tests/search_view.rs: a_range_of_the_size_of_the_view | covered | pass | 8 |
| A range of the size of the view toward newer lines | crates/mu-tui/tests/search_view.rs: a_range_of_the_size_of_the_view_toward_newer_lines | covered | pass | 8 |
| The marked lines in the order of the journal | crates/mu-tui/tests/search_view.rs: the_marked_lines_in_the_order_of_the_journal | covered | pass | 8 |
| A long line with a color | crates/mu-tui/tests/search_view.rs: a_long_line_with_a_color | covered | pass | 8 |
| No marked line | crates/mu-tui/tests/search_view.rs: no_marked_line | covered | pass | 8 |
| Two groups | crates/mu-tui/tests/search_view.rs: two_groups | covered | pass | 8 |
| One line | crates/mu-tui/tests/search_view.rs: one_line | covered | pass | 8 |
| The prefix of the world | crates/mu-tui/tests/search_view.rs: the_prefix_of_the_world | covered | pass | 8 |
| An empty prefix | crates/mu-tui/tests/search_view.rs: an_empty_prefix | covered | pass | 8 |
| A typed prefix changes the counts | crates/mu-tui/tests/search_view.rs: a_typed_prefix_changes_the_counts | covered | pass | 8 |
| The limit of the prefix | crates/mu-tui/tests/search_view.rs: the_limit_of_the_prefix | covered | pass | 8 |
| The prefix stays after a step back | crates/mu-tui/tests/search_view.rs: the_prefix_stays_after_a_step_back | covered | pass | 8 |
| A quote of two lines | crates/mu-tui/tests/search_view.rs: a_quote_of_two_lines | covered | pass | 8 |
| A world with a running send | crates/mu-tui/tests/search_view.rs: a_world_with_a_running_send | covered | pass | 8 |
| The keys of the marks in the review step | crates/mu-tui/tests/search_view.rs: the_keys_of_the_marks_in_the_review_step | covered | pass | 8 |
| Down and Up | crates/mu-tui/tests/search_view.rs: down_and_up | covered | pass | 8 |
| Esc drops an open range | crates/mu-tui/tests/search_view.rs: esc_drops_an_open_range | covered | pass | 8 |
| Esc in the review step | crates/mu-tui/tests/search_view.rs: esc_in_the_review_step | covered | pass | 8 |
| Another key for the mark | crates/mu-tui/tests/search_view.rs: another_key_for_the_mark | covered | pass | 8 |
| The keys in the list of commands | crates/mu-tui/tests/search_view.rs: the_keys_in_the_list_of_commands | covered | pass | 8 |
| No selected line | crates/mu-tui/tests/search_view.rs: no_selected_line | covered | pass | 8 |
| A mark entry is no command | crates/mu-tui/tests/search_view.rs: a_mark_entry_is_no_command | covered | pass | 8 |
| Ctrl+F opens the view | crates/mu-tui/tests/search_view.rs: ctrl_f_opens_the_view | covered | pass | 8 |
| The command gives the text | crates/mu-tui/tests/search_view.rs: the_command_gives_the_text | covered | pass | 8 |
| Another key opens the view | crates/mu-tui/tests/search_view.rs: another_key_opens_the_view | covered | pass | 8 |
| The list of commands opens the view | crates/mu-tui/tests/search_view.rs: the_list_of_commands_opens_the_view | covered | pass | 8 |
| The text of the editor stays | crates/mu-tui/tests/search_view.rs: the_text_of_the_editor_stays | covered | pass | 8 |
| No world in focus | crates/mu-tui/tests/search_view.rs: no_world_in_focus | covered | pass | 8 |
| An empty search text | crates/mu-tui/tests/search_view.rs: an_empty_search_text | covered | pass | 8 |
| A paste goes to the search text | crates/mu-tui/tests/search_view.rs: a_paste_goes_to_the_search_text | covered | pass | 8 |
| Three steps | crates/mu-tui/tests/search_view.rs: three_steps | covered | pass | 8 |
| The fourth step | crates/mu-tui/tests/search_view.rs: the_fourth_step | covered | pass | 8 |
| The place stays | crates/mu-tui/tests/search_view.rs: the_place_stays | covered | pass | 8 |
| The search text stays | crates/mu-tui/tests/search_view.rs: the_search_text_stays | covered | pass | 8 |
| Tab in the list of commands | crates/mu-tui/tests/search_view.rs: tab_in_the_list_of_commands | covered | pass | 8 |
| Older lines | crates/mu-tui/tests/search_view.rs: older_lines | covered | pass | 8 |
| Newer lines than the search | crates/mu-tui/tests/search_view.rs: newer_lines_than_the_search | covered | pass | 8 |
| Back to the newest line | crates/mu-tui/tests/search_view.rs: back_to_the_newest_line | covered | pass | 8 |
| Typed text does not reach the editor | crates/mu-tui/tests/search_view.rs: typed_text_does_not_reach_the_editor | covered | pass | 8 |
| Ctrl+F in the view | crates/mu-tui/tests/search_view.rs: ctrl_f_in_the_view | covered | pass | 8 |
| Above the editor | crates/mu-tui/tests/search_view.rs: above_the_editor | covered | pass | 8 |
| No room | crates/mu-tui/tests/search_view.rs: no_room | covered | pass | 8 |
| A resize closes the view | crates/mu-tui/tests/search_view.rs: a_resize_closes_the_view | covered | pass | 8 |
| The server is gone | crates/mu-tui/tests/search_view.rs: the_server_is_gone | covered | pass | 8 |
| Two lines wait | crates/mu-tui/tests/app.rs: top_row_counts_the_sends_that_wait | covered | pass | 8 |
| A typed line behind a paced send | crates/mu-tui/tests/send.rs: a_typed_line_behind_a_paced_send | covered | pass | 8 |
| The steps of a quote of two texts | crates/mu-tui/tests/send.rs: the_steps_of_a_quote_of_two_texts | covered | pass | 8 |
| A world that is not in focus | crates/mu-tui/tests/send.rs: a_world_that_is_not_in_focus | covered | pass | 8 |
| The edges of the prefix | crates/mu-cli/tests/world_config.rs: the_edges_of_the_prefix | covered | pass | 8 |
| The edges of the numbers | crates/mu-cli/tests/world_config.rs: the_edges_of_the_numbers | covered | pass | 8 |
| A field that the table does not have | crates/mu-cli/tests/world_config.rs: a_field_that_the_table_does_not_have | covered | pass | 8 |
| The edges of an entry | crates/mu-cli/tests/world_config.rs: the_edges_of_an_entry | covered | pass | 8 |
| The edges of the table | crates/mu-cli/tests/world_config.rs: the_edges_of_the_table | covered | pass | 8 |
| A bad exclude pattern | crates/mu-cli/tests/world_config.rs: a_bad_exclude_pattern | covered | pass | 8 |
| The edges of the list | crates/mu-cli/tests/world_config.rs: the_edges_of_the_list | covered | pass | 8 |
| A game with its own escape | crates/mu-cli/tests/world_config.rs: a_game_with_its_own_escape | covered | pass | 8 |
| A character turns the groups off | crates/mu-cli/tests/world_config.rs: a_character_turns_the_groups_off | covered | pass | 8 |
| The defaults of quote | crates/mu-cli/tests/world_config.rs: the_defaults_of_quote | covered | pass | 8 |
| The values of tinymux | crates/mu-cli/tests/world_config.rs: the_values_of_tinymux | covered | pass | 8 |
| The family of tinymux | crates/mu-cli/tests/world_config.rs: the_family_of_tinymux | covered | pass | 8 |
| A type with no quote value | crates/mu-cli/tests/world_config.rs: a_type_with_no_quote_value | covered | pass | 8 |
| A built-in type sets no wait and no exclude pattern | crates/mu-core/tests/world_config.rs: a_built_in_type_sets_no_wait_and_no_exclude_pattern | covered | pass | 8 |
| Each built-in type reads as quirks | crates/mu-core/tests/world_config.rs: built_in_types_hold_only_quirks_rules_and_scripts | covered | pass | 8 |
| A global preference is not hidden by a type | crates/mu-cli/tests/world_config.rs: global_preference_is_not_hidden_by_a_type | covered | pass | 8 |
| A user type with a built-in name | crates/mu-cli/tests/world_config.rs: user_type_with_a_built_in_name | covered | pass | 8 |
| A built-in type that extends another | crates/mu-cli/tests/world_config.rs: built_in_type_that_extends_another | covered | pass | 8 |
| A built-in type extends only a built-in type | crates/mu-core/tests/world_config.rs: built_in_type_extends_only_a_built_in_type | covered | pass | 8 |
| A world of the type tinymux | crates/mu-cli/tests/worlds.rs: a_world_of_the_type_tinymux | covered | pass | 8 |
| A world with no quote table | crates/mu-cli/tests/worlds.rs: a_world_with_no_quote_table | covered | pass | 8 |
| A wait of zero | crates/mu-cli/tests/worlds.rs: a_wait_of_zero | covered | pass | 8 |
| New values after a reload | crates/mu-cli/tests/world_reload.rs: new_values_after_a_reload | covered | pass | 8 |
| A client learns the new prefix | crates/mu-cli/tests/world_reload.rs: a_client_learns_the_new_prefix | covered | pass | 8 |
| The global layer sets a prefix | crates/mu-cli/tests/worlds.rs: the_global_layer_sets_a_prefix | covered | pass | 8 |
| No configuration directory | crates/mu-cli/tests/worlds.rs: no_configuration_directory | covered | pass | 8 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(world_config)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli -p mu-core --locked -E 'binary(world_config)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli -p mu-core --locked -E 'binary(worlds) | binary(world_reload) | test(a_change_of_each_quote_field_is_live)'` (round 8)
- exit 0: `mise run test:games` (round 8)
- exit 0: `mise run docs:check` (round 8)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(journal)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli -p mu-core --locked -E 'binary(search) | test(a_call_that_passes_the_limit) | test(a_slow_pattern_is_off_for_the_rest_of_the_call)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(paced)'` (round 8)
- exit 0: `cargo nextest run -p mu-model -p mu-tui --locked -E 'binary(paced) | binary(texts) | binary(keymap)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(quote)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(search) | binary(changes)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui -p mu-cli --locked -E 'binary(search_view) | binary(client) | binary(keymap)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'binary(search_view) | binary(app) | binary(keymap)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui -p mu-cli --locked -E 'binary(search_view) | binary(config_store) | binary(history_search)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'binary(search_view)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'binary(send)'` (round 8)
- exit 0: `mise run lint:change-note` (round 8)
- exit 0: `mise run check && mise run docs:check && openspec validate quote-log --strict` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_part_shows_with_its_source)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_with_a_color)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_with_another_stream)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_line_with_the_stream_main_and_another_stream)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_drops_a_line)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_sees_only_the_first_kib)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_that_backtracks_too_much)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_pattern_that_comes_after_the_line)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_request_with_no_field)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_search_through_dropped_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=a_world_that_the_configuration_no_longer_has)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=each_world_has_its_own_patterns)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_kinds_with_the_field)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test search --locked -E 'test(=the_query_still_applies)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_bad_exclude_pattern)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_character_turns_the_groups_off)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_field_that_the_table_does_not_have)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_game_with_its_own_escape)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_type_with_no_quote_value)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=built_in_type_that_extends_another)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=global_preference_is_not_hidden_by_a_type)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_defaults_of_quote)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_an_entry)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_list)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_numbers)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_prefix)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_the_table)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_family_of_tinymux)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_values_of_tinymux)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=user_type_with_a_built_in_name)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_client_learns_the_new_prefix)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=new_values_after_a_reload)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_wait_of_zero)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_world_of_the_type_tinymux)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_world_with_no_quote_table)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=no_configuration_directory)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_global_layer_sets_a_prefix)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_match_outside_the_lock$/)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_call_that_passes_the_limit$/)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_slow_pattern_is_off_for_the_rest_of_the_call$/)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=a_built_in_type_sets_no_wait_and_no_exclude_pattern)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=built_in_type_extends_only_a_built_in_type)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=built_in_types_hold_only_quirks_rules_and_scripts)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)a_call_for_the_ic_lines_sets_ic_and_names_no_kind$/)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)a_paced_wait_gives_its_input_after_its_time$/)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_change_for_each_step)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_command_during_a_paced_send)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_second_paced_send_to_the_same_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_stop_between_two_texts)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_stop_with_a_text_at_the_server)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_text_that_starts_with_a_slash)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_typed_line_during_a_paced_send)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_typed_text_with_no_answer)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_world_that_is_down)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=a_world_that_the_core_does_not_have)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=another_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=no_answer_in_time)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=no_paced_send)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=no_wait)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_edges_of_the_count)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_edges_of_the_wait)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_focus_moves)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_history)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_last_text)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_paced_send_of_another_world_goes_on)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_second_of_three_texts)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_server_refuses_the_second_text)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_server_stops)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_stream_ends_with_a_text_at_the_server)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test paced --locked -E 'test(=the_wait_after_the_answer)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_character_with_no_key)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_line_of_another_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_long_line_between_two_short_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_sent_line)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_size_limit_and_no_line_break)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_size_that_equals_the_limit)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_world_with_a_running_send)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_world_with_no_quote_value)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=a_world_with_the_wait_0)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=an_empty_line_at_the_edge_of_a_group)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=an_empty_line_between_two_paragraphs)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=an_empty_line_inside_a_group_counts)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=an_escape_of_the_space)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=no_color)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=one_byte_over_the_limit)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=only_empty_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_count_of_the_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_escape_table)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_order_of_the_journal)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_plan_of_a_quote)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_prefix)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_size_counts_bytes_after_the_escape)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=the_texts_go_with_the_wait_of_the_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=three_lines_and_an_empty_line)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test quote --locked -E 'test(=two_groups)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_closed_view_drops_the_find)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_for_the_ic_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_in_two_calls)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_that_fails)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_that_gives_a_held_line)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_that_gives_a_line_far_away)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_that_gives_no_line)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_toward_newer_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_toward_older_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_with_an_empty_search_text)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_find_with_no_event)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_search_for_kinds_stays_as_it_was)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=a_world_that_does_not_show)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=an_empty_search_text)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=an_open_search)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=newer_lines_after_the_newest)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=older_ic_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=open_lines_with_no_find)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_call_of_a_search_for_ic_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_ic_lines_around_an_event)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_matched_characters_of_a_held_line)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_newest_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_newest_lines_of_a_world_that_does_not_show)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_next_page)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_order_of_the_journal)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_search_stays)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_sent_lines_around_an_event)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_server_is_gone)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_text_stays_for_new_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=the_two_calls)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test search --locked -E 'test(=three_quick_finds)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=tinymux)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=each_default_chord_still_works)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_a_quote)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_the_help)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_stops_a_send)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=top_row_counts_the_sends_that_wait)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_leader_starts_arrange_mode)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_key_of_the_search_view_under_the_key_of_the_search)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_move_stops_at_each_end)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_move_with_no_match)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_page_and_the_ends_of_the_list)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=a_printable_key_types_its_character)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=another_key_moves_the_selection)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=ctrl_r_again_moves_up)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=the_key_of_the_search_wins_over_a_plain_letter)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=the_modal_table_wins_over_the_key_of_the_search)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test history_search --locked -E 'test(=up_and_down)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_find_key_during_a_range)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_find_that_still_runs)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_kept_range)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_key_of_search_with_a_modal_key_under_it)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_key_of_the_panes_in_the_view)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_layer_sets_the_part)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_layer_that_binds_the_entry)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_line_of_two_rows)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_long_line_with_a_color)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_long_line_wraps)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_mark_and_its_removal)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_mark_entry_is_no_command)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_mark_far_from_the_selection)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_mark_key_in_an_open_range)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_mark_on_a_sent_line)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_marked_line_in_a_range)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_marked_row_and_the_selected_row)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_marked_row_that_is_selected)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_match_far_before_the_loaded_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_match_in_a_line_that_is_not_selected)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_modal_entry_is_no_command)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_move_clears_the_note)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_new_journal)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_new_line_does_not_come_into_the_view)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_new_search_starts_empty)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_new_view_has_no_mark)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_paste_goes_to_the_search_text)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_quote_of_two_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_in_the_ic_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_of_the_size_of_the_view)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_of_the_size_of_the_view_toward_newer_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_over_sent_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_past_1000_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_that_grows_and_shrinks)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_range_upward_and_downward_of_its_start)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_read_that_still_runs)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_resize_closes_the_view)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_typed_prefix_changes_the_counts)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_world_with_a_running_send)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=a_world_with_no_sent_line)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=above_the_editor)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=an_empty_prefix)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=an_empty_search_text)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=an_erased_search_text)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=another_key_for_the_kinds)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=another_key_for_the_mark)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=another_key_for_the_older_match)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=another_key_opens_the_view)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=another_kind_and_back)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=back_to_the_newest_line)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=backspace_keeps_the_selection)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=ctrl_a_with_the_built_in_keys)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=ctrl_f_in_the_view)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=ctrl_f_opens_the_view)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=ctrl_p_and_ctrl_n)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=down_and_up)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=each_character_moves_the_selection)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=enter_goes_to_the_older_match)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=enter_with_an_empty_search_text)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=esc_drops_an_open_range)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=esc_in_the_review_step)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=newer_lines_than_the_search)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_line_matches)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_marked_line)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_newer_match)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_older_match)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_room)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_selected_line)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_world_has_the_focus)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=no_world_in_focus)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=older_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=one_esc)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=one_line)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=tab_during_a_range)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=tab_in_the_list_of_commands)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_colors_of_the_game)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_command_gives_the_text)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_command_opens_the_view)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_date_follows_the_selection)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_find_keys_in_the_list_of_commands)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_fourth_step)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_keys_in_the_list_of_commands)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_keys_of_the_marks_in_the_review_step)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_limit_of_the_prefix)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_line_1001)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_lines_between_two_matches)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_list_of_commands_opens_the_view)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_marked_lines_in_the_order_of_the_journal)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_matched_characters)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_pane_stays)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_place_stays)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_prefix_of_the_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_prefix_stays_after_a_step_back)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_quote_command_gives_the_text)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_review_key_with_a_range_past_1000_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_search_text_stays)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_selected_line_matches)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_sent_lines_show_with_the_game_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_server_is_gone)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_text_of_the_editor_stays)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_time_of_a_line)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_world_and_the_kinds)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=the_world_leaves_the_list)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=three_steps)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=two_groups)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=typed_text_does_not_reach_the_editor)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=typed_text_during_a_range)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=typed_text_with_a_range_past_1000_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test search_view --locked -E 'test(=up_and_down)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=a_typed_line_behind_a_paced_send)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=a_world_that_is_not_in_focus)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=the_steps_of_a_quote_of_two_texts)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_marked_row_in_24_bit_color)'` (round 8)

## Dropped

None.

## Lens notes

- verify: Each task of apply.json is done, so no open-task finding.
- verify: The read checks of tasks 1.6, 2.3, 2.4, 3.3, 4.3 and 5.6 hold: configuration.md, journal-storage.md, server-and-clients.mdx, model.c4 and client.md each make their statement.
- verify: Read check of task 1.1: D8 of design.md states the facts of TinyMUX, PennMUSH and RhostMUSH and gives a source for each. No repository file contradicts it. The documentation of the games is outside the repository, so this review could not compare D8 with it.
- verify: I12 and I13 name crates/mu-model/src/state/search.rs and their tests three_quick_finds and a_find_that_gives_a_line_far_away. Both tests exist, and both passed.
- verify: The tests of this batch compare an Effect with SearchKinds::Ic. The unit test a_call_for_the_ic_lines_sets_ic_and_names_no_kind of calls.rs proves that Ic becomes ic with no kind, so the IC scenarios rest on both tests.
- verify: journal-storage.md records 4 of 91 runs in which an append waited more than 100 ms while the second call ran. Task 2.3 says to stop and tell the owner in that case. The page explains the result, and the task is done. This review cannot see whether the owner was told.
- verify: Prior rows R-30 and R-31 are gone at head: crates/mu-cli/tests/client.rs a_marked_row_in_24_bit_color runs with COLORTERM truecolor and asserts the 24-bit color of the marked row, so a draw that ignores truecolor for modal-marked (view.rs:277) fails it.
- verify: a_layer_sets_the_part gives the client the theme fields modal-marked.bold and modal-marked.underline through apply_config, as the server sends them, and not through a clients/global.toml file. The layer parse of [theme] is generic over Part::ALL, which holds ModalMarked (crates/mu-config/src/theme.rs:100).
- verify: Task 5.3 names crates/mu-tui/src/theme.rs for the part, but that file maps each part generically through patch(), so it needs no change; the behaviour holds.
- verify: This one entry grades both requirements named 'The keys move the selection': the ADDED one of specs/search-view/spec.md and the MODIFIED one of specs/history-search/spec.md.
- verify: Search view: the selection is an index into the held lines (SearchView::move_selection), so modal-up and modal-down move by one line, and a line of several wrap rows takes one step. The other move entries use the same ModalMove::target as the entry view, with page_step of the rows in view. A move to the oldest held line asks for older lines, and a move down from the newest held line asks for newer lines, so a move stops only at the ends of the journal; back_to_the_newest_line walks 1500 lines to t1 and back to t1500.
- verify: R-27 is gone: a_line_of_two_rows now draws at 80 by 24 before Up and asserts that the view has 3 rows, so the line of 100 letters fills two rows when Up runs.
- verify: The scenario 'A line of two rows' selects the wrapped line and presses Up. A move by row that starts from the top row of the selected line would give the same result; only Down from a wrapped line would tell the two apart. The test follows the scenario as written, so this is a remark on the scenario and no finding.
- verify: History search: modal_entry in update.rs treats a modal key bound to one of the seven entries of SEARCH_VIEW_ENTRIES as not bound, so Ctrl+R (search-range by default) and Ctrl+T (search-mark by default) under history-search run modal-up. ctrl_r_again_moves_up and a_key_of_the_search_view_under_the_key_of_the_search each fail without that rule, because the modal keymap then gives an entry that does nothing in the history search.
- verify: The tests of this requirement run synchronously through serve() and wait on no other component, so they have no wait to check.
- verify: the_default_sequences_follow_the_leader in crates/mu-tui/tests/keymap.rs compares the bound sequences with Keymap::DEFAULT_SEQUENCES itself, so it proves 'and no other' against the constant, not the list of the requirement. The list of the constant matches the 16 sequences of the requirement at head, and each new sequence has a behaviour test, so this lowers no grade.
- verify: The test of 'The leader opens a quote' reads SearchView::header, the text that the frame draws after the title, and not the drawn top row of the frame.
- verify: unlisted-edge: quote.rs checks the 1000-line limit on the given entries before it removes duplicate sequence numbers, so 1001 entries that hold 1000 distinct lines are refused. D4 puts the limit in step 1 before the dedup of step 2, so the code follows the design. The search view gives each marked line once.
- verify: The scenario 'The plan of a quote' gives the same prefix as the prefix of the world, so it cannot tell the two apart. The code returns the prefix of the world (texts.rs:119), and the terminal client asks for the plan with an empty prefix and takes plan.prefix (crates/mu-tui/src/update.rs:719), so a plan that echoed the given prefix would fail the search-view test the_prefix_of_the_world.
- verify: The test no_color gives a FoundLine whose text holds a raw SGR code. A page of the core already gives the text with no color code (edge.rs:267), so plain() in quote.rs is a second guard. The test fails without it.
- verify: Invariants I1, I2 and I3 are enforced in crates/mu-model/src/quote.rs, and their property tests a_group_is_under_the_limit_or_one_line, the_texts_hold_each_line_in_order and the_plan_counts_the_texts_of_the_quote exist in crates/mu-model/tests/quote.rs, with white-space escape keys and blank lines inside groups in the generator.
- verify: The 500 ms wait of 'The texts go with the wait of the world' is asserted as the after value of Effect::PacedWait. The sleep itself is the unit test a_paced_wait_gives_its_input_after_its_time in crates/mu-model/src/calls.rs:502, which a verification run passed. The test of the scenario feeds Input::PacedWait directly and relies on no real wait.
- verify: a_pattern_that_comes_after_the_line now waits for SETTINGS_APPLIED, which on_replace records after publish (session.rs:1001-1021), so the wait proves the published patterns that Portal::exclude reads. Prior R-28 is fixed.
- verify: a_pattern_that_backtracks_too_much reaches the Failed path: the decision page journal-storage.md line 131 records that this pattern on 40 letters a passes the backtrack limit of rules.rs BACKTRACK_LIMIT. Its input does not show that the drop test goes on with the next pattern on the same failed line, since ^zzz does not match that line. The code does go on (rules.rs:845-856, judge returns None and the loop continues), so no grade is lowered.
- verify: a_match_outside_the_lock proves I10 by structure: Journal::search takes no drop test, and search_dropping calls judge only on the events of a finished journal call (journal.rs:214-234).
- verify: The live test builds its texts with its own helper quote_text (live_games.rs:420), not with the function of crates/mu-model/src/quote.rs. The requirements ask the live test to prove the quote values of the type, and task 1.5 asks for this helper, so this is no finding. The live test proves the values, and the tests of crates/mu-model/tests/quote.rs prove the function.
- verify: The world of the live test extends the built-in type tinymux and sets no quote field (live_games.rs:633-647), so world.quote at line 281 holds the values of tinymux.toml. An empty escape table, an empty prefix or max_bytes 0 each make the test fail: the unescaped [add(1,2)] evaluates, a text with no prefix runs as a command, and lines_of_the_limit underflows at line 441.
- verify: The group of the limit: prefix 6 bytes, 41 lines of 70 characters, 41 line breaks %r of 2 bytes, and a last line of 42 characters give 3000 bytes. Line 492 asserts this before the send. The rows of prior R-5 (a group that stayed under the limit) no longer hold.
- verify: The verification runs of mise run test:games and of the test tinymux with --run-ignored only both exited 0.
- verify: D11 says CI runs the live test for a change of a built-in type: .github/workflows/games.yml:18 lists crates/mu-core/src/world/types/** and line 53 runs mise run test:games.
- verify: Prior rows R-1, R-3, R-15, R-16, R-21 and R-29 were read against head: the late set of PacedSends keeps a paced text out of the editor after the end of the stream, paced_refusal refuses a world with a released send, the property test a_paced_send_loses_no_typed_text exists, a_world_that_the_core_does_not_have exists, and I14 now names crates/mu-model/src/texts.rs. None is raised again.
- verify: Invariants I4, I5, I6, I7 and I14 of design.md: each Enforced path holds the check, and each named test exists in crates/mu-model/tests/paced.rs.
- verify: a_change_for_each_step: at the start and at the end the count unsent of the part Worlds changes anyway, but at the second text unsent stays 1, so that step of the test depends on the paced info of the snapshot.
- verify: The scenario 'No answer in time' feeds the refusal NoAnswer that the driver gives at the time limit of a call. The 30 s limit itself is code of mu-client from before this change.
- verify: Batch 9 reads no read check of tasks.md, as a batch other than 1.
- verify: a_key_of_the_panes_in_the_view cannot fail if Ctrl+N had no binding in the modal context. With the built-in keys, Ctrl+N of the panes is history-next, which moves no focus, and a key of the panes does not reach a modal. The binding itself is proven by ctrl_p_and_ctrl_n and no_newer_match, so the requirement keeps its grade.
- verify: The helper matched() of crates/mu-tui/tests/search_view.rs counts a cell as matched only with the color #61afef and bold. So the negative checks of 'The matched characters' and 'An erased search text' would pass for a cell with that color and no bold. The view patches the style of modal-match as one style, so that failure is unlikely.
- verify: unlisted-edge: a search text of white space only. SearchView::text_changed and Core::around_find start no find for it, so the selection stays and no note shows. No scenario covers it, and Not covered of design.md does not list it.
- verify: unlisted-edge: a move of the selection while a find runs. The answer of the find then still selects its line, over the move. No scenario covers it, and Not covered of design.md does not list it.
- verify: The tests of this batch run the real core of mu-model inside the client, with a fake server in the test (Journal::answer). They have no waits: each answer goes in synchronously through serve().
- verify: The review step draws its rows with no style of modal-marked: is_marked returns false in the review step (crates/mu-tui/src/search_view.rs:548). The sentence 'A marked line that the view shows SHALL have the style of modal-marked' can be read to cover the review step. D6 says the review step shows the copies 'as plain text', so this is read as the decided form and raises no finding.
- verify: With marks and no selected line, for example after Tab to sent lines in a world with none, search-quote does nothing and shows no warning (search_view.rs:412). 'A key opens the review step' says the review step shows WHEN at least one line is marked, but 'The marks have modal entries' says each mark entry does nothing with no selected line. The code follows the second requirement. The spec could state which rule wins.
- verify: The tests of this batch run the client synchronously through serve() in crates/mu-tui/tests/search_view.rs, so no wait is involved.
- verify: No row of prior.json falls on the requirements of this batch with its defect still present: R-25 and R-34 (the review-step guards) are fixed by the Esc checks of the_keys_of_the_marks_in_the_review_step at lines 1970-1976, and R-8 and R-20 are covered by the tests of the 1000 limit and of both range sizes.
- verify: three_steps, the_command_opens_the_view and the IC rows of this batch get their IC filter from the fake server of crates/mu-tui/tests/search_view.rs, which reads SearchKinds::Ic from the effect. The view sends the IC kinds and draws the answer. The conversion of SearchKinds::Ic to the field ic in crates/mu-model/src/calls.rs belongs to another batch.
- verify: ctrl_f_in_the_view would also pass without the rule at crates/mu-tui/src/update.rs:551, because the modal keymap binds neither Ctrl+F nor F. The test is older than this change. The rule itself has a test that fails without it: a_key_of_search_with_a_modal_key_under_it.
- verify: unlisted-edge: an Up at place 0 that only starts the read of older lines does not move the selection once the lines come, because only a move down keeps a pending move. Inside the normal flow the read starts when the selection reaches place 0, so the user does not see it. ver-1 names the path where the user does.
- verify: Task 5.5 asks each test of crates/mu-tui/tests/send.rs to set its wait in global.toml. The helper quoted() sets wait_ms 500 in the QuoteValues of the ListWorlds reply instead (send.rs:78). The terminal client never reads global.toml, so the scenarios lose nothing; recorded here only.
- verify: The count of the waiting texts is Sends::waiting plus PacedSends::kept (crates/mu-model/src/state.rs:356). With the refusal of D5 that keeps Sends at one paced text (texts.rs:143) and the keep of typed texts during a paced send (texts.rs:51), no text of a paced send enters the count. the_steps_of_a_quote_of_two_texts asserts the exact row with a second text left, so a count that held paced texts fails it.
- verify: The tests of this batch drive the model synchronously: the end of the paced wait is a message the test delivers itself (send.rs:105), so no test of this batch relies on a wait.
- verify: The sentence of 'A later layer replaces a field of quote' also covers the list exclude. No scenario or test replaces an exclude list across layers. The code holds: the merge uses Figment merge, which replaces an array whole (figment2 coalesce.rs, Order::Merge => other), as names.patterns already relies on.
- verify: The test the_values_of_tinymux checks the count of 12 escape entries and the entry for % only, as its scenario says. The other 11 entries of tinymux.toml match the sentence by a read, and the live test of task 1.5 sends each escaped character.
- verify: The value -1 of quote.max_bytes and quote.wait_ms is refused by the u32 parse and not by check_quote_numbers. The scenario asks only that the error names the file and the field, and the test asserts both.
- verify: Decisions D3 (the fields in LayerFile, the limits in check.rs, the merge, Quirks taking prefix, escape and max_bytes only, show printing five fields) and D8 (the values in tinymux.toml, no quote value in pennmush.toml and rhostmush.toml) match the code at head.
- verify: The wait of new_values_after_a_reload and of a_client_learns_the_new_prefix is proven: only Session::publish (session.rs:768) and an added or removed world bump list_changes, and the store hash of the watch covers only clients/ and notices, so a change of games/alpha.toml moves the watch only after the session published its new quote values.
- verify: The doc comment of Portal::list_changes (crates/mu-core/src/portal.rs:384) names a new line break or new NameSettings as a change of the list, but a publish of new quote values or images now also counts. No behaviour depends on the comment.
- verify: A fake world takes the global quote table only at the start of the server, as it takes the global rules and scripts. No requirement of this batch asks a reload to change a fake world.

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
| R-35 | 8 | 8 | blocker | in-change | wrong-behaviour | ["path","crates/mu-model/src/state/search.rs",665] | fixed | 0f698300701a1bce7360f74b77e1b31a25d55f26 | 8 |  | severity? should-fix 0.67 | A read of the newest lines whose first answer holds no line but names a next place leaves Around.newer at 0. Only that first answer counts as the newest read, so the later answer with lines does not set newer. A read of newer lines then calls After(0), which gives the oldest lines of the world and appends them after the newest ones, out of the order of the journal. |
| R-36 | 8 | 8 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/search_view.rs",1484] | fixed | 1f80178cc0f97e06ae881b5656cecaea29e131c0 | 8 |  |  | a_mark_key_in_an_open_range still passes when the range guard of SearchView::mark is removed. Without the guard, Ctrl+T on t8 adds a mark to t8, but t8 is also in the open range t9..t8, and marked_count and is_marked count a line that is marked and in the range one time. So the bottom row still holds 2 marked and the marked rows are still t8 and t9. The rule that search-mark does nothing while a range is open has no test that fails without it. |
| R-37 | 8 | 8 | blocker | in-change | wrong-behaviour | ["artifact",["specs/search-view/spec.md","Requirement: The view reads older and newer lines from the journal"],"WHEN the selection reaches the oldest loaded line, and the journal holds older lines, the view SHALL load 100 more of them."] | fixed | 1f80178cc0f97e06ae881b5656cecaea29e131c0 | 8 |  | severity? should-fix 0.73 | The view reads older lines only when a move entry lands on the oldest held line. A find that selects a held line ends with no read, and set_lines asks for nothing. Example: the journal holds t1 to t300 of alpha/aria, and the view holds t201 to t300. The user types t201. The find gives t201, which the view holds, so it selects place 0 and loads no older lines, though t1 to t200 exist. The first Up then only starts the read and does not move the selection. The requirement says the view SHALL load 100 more lines when the selection reaches the oldest loaded line. |
| R-38 | 8 | 8 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",3779] | fixed | eef3f8c38ed6bb236acb32763254de45a9efff84 | 8 |  | severity? should-fix 0.70 | a_marked_row_in_24_bit_color sends Ctrl+T and Up as soon as the frame title 'Search: alpha/aria' shows. That title is drawn in the first frame after Ctrl+F, while the view still shows 'loading' and has no selected line, because Core::around_newest only puts a SearchLines call in the outbox. The page comes later through the changes of the driver, and follow_search gives it to the view with set_lines. Order in which the test fails with correct code: Ctrl+F opens the view, the loop draws the frame with the title and 'loading', the test sees the title and writes Ctrl+T and Up, the select of the loop takes these terminal events before the change with the page, SearchView::mark finds no selected line and returns, the page then arrives and selects the answer with no mark, and wait_cells times out. |
| R-39 | 8 | 8 | blocker | in-change | false-test | ["path","crates/mu-model/tests/paced.rs",157] | fixed | eef3f8c38ed6bb236acb32763254de45a9efff84 | 8 |  | severity? should-fix 0.65 | The test a_second_paced_send_to_the_same_world still passes when the check self.paced.runs(world) of paced_refusal is removed. The test starts the first paced send with the wait 0 and never answers `one`, so `one` is the released send of alpha/aria in Sends. The second check of the same line, sends().released(world).is_some(), then refuses the second start with the same warning `a send to alpha/aria still runs`. The check of a running paced send is needed only while the paced send waits between two texts, with no text at the server. Without it, PacedSends::start inserts a new Paced over the old one, and the texts that are left and the typed texts that it keeps are lost. The test of the quote, a_world_with_a_running_send in crates/mu-model/tests/quote.rs, has the same order (a text at the server), and the property test a_paced_send_loses_no_typed_text asserts no refusal and no warning, so no test fails deterministically without the check. |
| R-40 | 8 | 8 | blocker | in-change | unmet-requirement | ["path","crates/mu-tui/src/search_view.rs",638] | fixed | 1f80178cc0f97e06ae881b5656cecaea29e131c0 | 8 |  | severity? should-fix 0.64 | With an empty search text and an open range, Enter, Ctrl+P or Ctrl+N keeps the range as marks and closes it. SearchView::find calls keep_range before it checks the empty text. The requirement says that with an empty search text these entries do nothing. Example: the rows t1 to t9, a range opened at t9, the selection at t7 and no search text. Enter closes the range, so a later Up still shows 3 marked and not 4. The range requirement of another batch says that these entries keep an open range, so the spec gives two results for this input. D6 says the view keeps the range 'before it asks the core' for a find, and here no find is asked. |
| R-41 | 8 | 8 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The core opens the newest lines of a world"] | fixed | 0f698300701a1bce7360f74b77e1b31a25d55f26 | 8 |  |  | the requirement 'The core opens the newest lines of a world' is PARTIAL: The sentence says: 'These lines SHALL be the lines around a line of the core, and each rule of the lines around a line SHALL hold for them.' Input: around_newest of alpha/aria, a first answer with no event and next 60, then an answer with the events 50 to 1. Around.newer stays 0, so a read of newer lines calls After(0) in place of After(50), and the oldest lines of the world land after the newest ones (ver-1). The other parts hold: one call with no start and the limit 100, and no call for a world that does not show. |
| R-42 | 8 | 8 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A world has one paced send at a time"] | fixed | eef3f8c38ed6bb236acb32763254de45a9efff84 | 8 |  |  | the requirement 'A world has one paced send at a time' is PARTIAL: The code holds the sentence: paced_refusal refuses a world with a paced send or a released send, and a paced text never waits behind another text. But the only test of the scenario 'A second paced send to the same world' keeps the first paced text at the server, so the check of a released send refuses the second start by itself, and the test passes with the check of a running paced send removed (ver-1). |
| R-43 | 8 | 8 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The keys go to the next match"] | fixed | 1f80178cc0f97e06ae881b5656cecaea29e131c0 | 8 |  |  | the requirement 'The keys go to the next match' is PARTIAL: The sentence 'With an empty search text, these entries SHALL do nothing.' does not hold for one input: an empty search text, an open range from t9 to t7, and Enter. SearchView::find runs keep_range before the check of the empty text, so the range closes and its lines get marks (ver-1). The finds with a text hold, and each scenario has a test that fails without its behavior. The range requirement of another batch asks for the opposite on this input, so the spec has to settle which rule wins. |
| R-44 | 8 | 8 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A key starts a range and keeps it"] | fixed | 1f80178cc0f97e06ae881b5656cecaea29e131c0 | 8 |  |  | the requirement 'A key starts a range and keeps it' is PARTIAL: The code holds the whole sentence: range() opens a range at the selected line or keeps it, range_lines leaves out sent lines, and mark() returns while a range is open. But the only test of the scenario 'A mark key in an open range' still passes when that guard is removed, because a line that is marked and in the range counts one time (ver-1). So no test fails without the rule that search-mark does nothing in an open range. |
| R-45 | 8 | 8 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The view reads older and newer lines from the journal"] | fixed | 1f80178cc0f97e06ae881b5656cecaea29e131c0 | 8 |  |  | the requirement 'The view reads older and newer lines from the journal' is PARTIAL: The sentence says: 'WHEN the selection reaches the oldest loaded line, and the journal holds older lines, the view SHALL load 100 more of them.' The view asks for older lines only in move_selection. With t1 to t300 in the journal and t201 to t300 held, typing t201 finds the held line t201 and selects place 0, and no read of t101 to t200 starts (ver-1). The three scenarios hold, and their tests assert them. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261219-111713.962.yaml | cd0f678eeadc72d12471cb89d93448d47b1fbc65 | sha256:d34bf512b9ff98e98137d9d3ea194183d49080a13a3f153c2c819fd25ae1b1e9 |
| .changes/unreleased/Changed-20261219-111713.970.yaml | 89908ccefc22370280a1d539bf2757b4cdc1a1fc | sha256:68a1026f2ffca8052c9e0147cd95a6fffa7f8f24c395cec637b8a1fb993d6364 |
| architecture/model.c4 | 3677d4c718743f95bb906dd950b9b518b08f05f2 | sha256:09a7ac0f33706faa70a5b0991c4cdf9701d423bdcb23747adf49014194138445 |
| crates/mu-cli/src/server.rs | 090af0bd1cfd281426ab6dff49262c78162fc6b8 | sha256:a6cc69eed4472fe8fc8982a5b840c20bd64f06c32417ae9ff9ea63bd80035155 |
| crates/mu-cli/src/world.rs | 3301f69e758178050336128277507bc0581f910d | sha256:c3c817476f76356d9bcb3ba529755a3a85d88a5e86657841b1c33c82fe8f970b |
| crates/mu-cli/tests/client.rs | f0fe8ed6ed8ff380e63491f212957e51f610d9da | sha256:bfa5337244ec5efa9871fe49c47e2b8f49c10fb4b8a64520502460ec8987d29e |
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
| crates/mu-model/src/core.rs | d314e3a5306ab49cf5346ea9979f9da642a8e2f1 | sha256:d31dc1eebb85ea472dab09c7189de3e4dd84685015f1b3e882e3b63bfe0d0aa2 |
| crates/mu-model/src/edge.rs | e3792d30ca15b79c062dad3311ad92d6c2a0e8d4 | sha256:a7b75398663c41577d2e7561d0c505685d346c9ef08bc467ea1ba3e161b95d11 |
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
| crates/mu-tui/src/keymap.rs | 1d271f7f3a04471041bcd39f010c5042f8630601 | sha256:b4c97225403987720edf60f1b62207a583754348e3aa9535abf9b34b515a3dc8 |
| crates/mu-tui/src/modal.rs | e7665f7ce527037e2b6cd22aea36adfd3bbf641f | sha256:4ae511e98578e2a5ed00355f26cc372b0ccd2f82115b9f77a64c5009903e0c6e |
| crates/mu-tui/src/model.rs | e1edc9eb2939863d577b6cc259f6ab4973d89fc5 | sha256:965830296a5cee5477d9b1f3081eb1005871d1c6c3a32e1b02f28306f7d5ab2b |
| crates/mu-tui/src/registry.rs | 6dbc7badb5671c4b01d1a39dc3a891d475e3d906 | sha256:3f44d0fddc40028b78cf45357bebf1014d1788a54b495df914b1506c95f2dcc4 |
| crates/mu-tui/src/search_view.rs | faac02937e99a15a27de1182ff64e3ed86074181 | sha256:2db59e05ed429cf42356bac31ac5279c407ed95fc4d3eb5e564e5433f3cc7622 |
| crates/mu-tui/src/update.rs | 327b865ee1d9a273060a8481394fcb6afc87b0cc | sha256:ae0dd68e8dd17fa8667f2fd4c726f3bb2dadf2d5d5d06c88ba4df7d617441b46 |
| crates/mu-tui/src/view.rs | bfadc1203148dd36352591bdaa7c71722cd10f22 | sha256:91f2f351d1e8820e91192db6a49fe765c6217ca823467a67705f75d10b31ca0c |
| crates/mu-tui/tests/app.rs | c8f53137848b0e6599eb14dc36840843e7ed2499 | sha256:708cf097810f74b0d689e553c94f5be6c4857fc25a0f3c6bb2cd47a91545ab80 |
| crates/mu-tui/tests/history_search.rs | 937e77ef843bb9aefde97ff2c833f822a81b8bc3 | sha256:d1c97d33ad67835709fcf3ac27d4b5845bf1748ee297e4e605f854593828b3f6 |
| crates/mu-tui/tests/keymap.rs | f7ec96c4c5c1823f6d08fc37b063ba44c010594a | sha256:cf073da75fc5a1eb01a2fa57b70d815081a3b308a25826a2ca7cae4f4682920f |
| crates/mu-tui/tests/search_view.rs | f5299cbdfd40e92fbd4f046d6054b6c37d2fb6cb | sha256:7ef45e7296c28c40ae2817725fc8f65d255f85be1d0de848e20fa8e0932e8a1b |
| crates/mu-tui/tests/send.rs | 0ad47830e079d9ced6b923b9daa3627da7de35a8 | sha256:73d733ed96e3f9ef768bb59b9c42ff4649090ef8883fb1c0417a5c8ed3ad6d55 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | 87c482e8469284953e64de1b2e2f4e78837afdc7 | sha256:7b85fc1d931c8de93bfd6753f513084d5b291c4a2da2f7acca141a6875ed45a6 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | fd69c043de0fc774f5a849163baf430e4338cf4e | sha256:fea34d746c3b616cf0ed2d38827e86c872f5e2b7558c66832325feda3ed1b692 |
| crates/mu-tui/tests/support/client.rs | ba70f990d68164533033200c3c90aa5d20b515c4 | sha256:08653639727f9d78803e6adc43a9cce34c41373369a634c468498010e0ff8b89 |
| docs/src/content/docs/architecture/server-and-clients.mdx | f61b66841b93f90cb2d0e8f965f5a4587f22cf3f | sha256:bb25cfba36a2f6c7ee60cca5d181ab502a2121524dc4978fce57aadf500f6717 |
| docs/src/content/docs/decisions/journal-storage.md | 9c989d37648917c75df970a8828ef20d8420c6b7 | sha256:d634fc7d8b3c890fd6b53ec5d89852eff7700f9235d7bda3b28955a1d10c07f5 |
| docs/src/content/docs/guides/client.md | 7feab47d239821a3ee334b39ea3f837a91712c88 | sha256:97212f76eb54a2eb48361a46fdac9eee5f863f16d627db0ccd0160e3f4384943 |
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
