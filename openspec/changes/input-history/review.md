---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-19T22:15:07+00:00
head: e2ccfb2cb90fd2c0bfb8e565d3d0a9974bbc9e81
round: 6
next_id: 39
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
| R-26 | verify | blocker | deviates-design | A Reset empties each history through fill_reset and names no history part. When the new journal holds no typed or sent text of the world, the fill prepends nothing, so no change ever names the history. The terminal client re-reads an open history search only on StatePart::History, so the search keeps listing texts that the history no longer holds. | specs/client-model/spec.md > Requirement: Each other change names its parts — "WHEN something other than a new line changes, the core SHALL give the listener one change with the names of the parts th"; scope basis: design.md > D8: The change of the history, and the history search — "A send, a command and a Reset give no such part, because the client caused them or the worlds change with them." | In State::fill_reset, mark StatePart::History when a history held an entry before the clear, and add a test to crates/mu-model/tests/fill.rs: the history holds `old`, a Reset to another journal with no event of alpha/aria comes, and the change names the history. Or narrow the requirement sentence and D8 so that only a fill and a text of another client name the history, and state the stale open search in Not covered. |  | scope? in-change 0.70; severity? should-fix 0.65 | unmet-requirement |
| R-27 | verify | blocker | in-change | The open history search re-reads the history only when a Change that names StatePart::History reaches take_change. When the change queue of the terminal client is full, Queue::changed drops that Change and the loop gets Msg::Behind, which only calls sync(). A snapshot holds no history, so the open search keeps the old list after a fill lands or a text of another client joins. It stays that way until the next history change or until the search is opened again. | crates/mu-tui/src/run.rs:66 — "if self.changes.try_send(change).is_err() {" | On Msg::Behind, after model.sync(), also call follow_history (for example, make Model::sync_behind do sync() and then follow_history()), because a dropped Change can be the one that named StatePart::History. Add a test that sends Msg::Behind in place of a History change while the search is open and asserts the new rows. |  | severity? should-fix 0.83 | unmet-requirement |
| R-28 | verify | blocker | deviates-design | A RecordTyped call that fails at the client after the server wrote its event (a deadline or a broken transport after the append) adds no number to the taken set. Its typed event then joins the history through Fills::joins as a text of another client. Example: the history holds one, the user sends look and then b, the server writes both, the stream gives both events while the calls are open, the answer of look fails and the answer of b succeeds. The release joins look again, and the history holds one, look, b, look. | specs/input-history/spec.md > Requirement: A typed text of another client joins the history — "A `typed` event that this client wrote SHALL NOT enter the history a second time."; scope basis: design.md > D4: The own events of a client — "A failed answer counts as an answer: it lowers the count of calls as a success does, and adds no number to the set." | Keep the text of each failed RecordTyped call of a world until the next Reset, and take the first later typed event of that world with an equal text and no taken number without a join. A client token on RecordTyped that the event carries is the exact alternative. Add a test: send look and b, write both, fail the answer of look, give both events; the history holds look one time. Record the rule in D4. |  |  | unmet-requirement |
| R-29 | verify | blocker | in-change | The test of the scenario An own text comes back from the stream passes with the hold of D4 removed. The own event look comes while look is the newest entry, so History::arrive drops it as a repeat whether or not the core holds it or knows its number. | crates/mu-model/tests/fill.rs:618 — "fn an_own_text_comes_back_from_the_stream() {" | Let the user send a second text after look before the stream gives the event of look, and assert that the history holds look one time after the answer. Then only the hold and the taken set keep look out. |  |  | false-test |
| R-30 | verify | blocker | in-change | The test of the scenario A Reset to the same journal during a fill passes with Searches::drop_fill removed. Fills::reset drops the running fill, so the new fill takes the stale answer as its first step. The stale answer holds the same text one, and hold_step then drops the answer of the new step because no fill runs. The history holds one either way. | crates/mu-model/tests/fill.rs:475 — "rig.found(journal.to_vec(), 0, 0);" | Answer the call from before the Reset with an event that the new journal does not give, such as the typed text stale, or with a next other than 0, and assert that the history holds only one. |  |  | false-test |
| R-31 | verify | blocker | in-change | a_search_during_a_fill still passes when send_next loses its rule that a request of the search goes before a step of the fill. In that test the search request enters the waits queue before the step of beta/bryn, because the step joins the queue only after the answer of the alpha/aria call. So a plain first-in, first-out pop of the queue gives the same next call. D12 names this test as the only enforcement of the rule, and no other test puts a step of the fill in the queue before a request of the search or the lines around a line. | crates/mu-model/tests/fill.rs:561 — "rig.core" | Add a test in crates/mu-model/tests/fill.rs where a step of the fill already waits in the queue when a request of the search joins it. For example, a search call runs, the list gives alpha/aria so its step waits, and the search answer has a non-zero next so the search reads on. Or a new search replaces the running one. Assert that the next effect is the SearchLines call and not the FillStep. Then a first-in, first-out send_next fails it. |  |  | false-test |
| R-35 | verify | blocker | in-change | the requirement 'Each other change names its parts' is PARTIAL: The sentence 'the core SHALL give the listener one change with the names of the parts that changed' fails for a Reset: the history of alpha/aria holds `old`, a Reset to another journal with no typed or sent event of alpha/aria comes, the history becomes empty, and no change names the history (fill.rs:399 clears with no mark, fill.rs:459 marks only when the fill adds a text). Both scenarios of the history hold and are tested. | review > requirement — "Each other change names its parts" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-36 | verify | blocker | in-change | the requirement 'The search follows its world' is PARTIAL: The sentence says 'when texts join that history from the journal or from another client, the list SHALL show the new history'. Input: a text of another client joins while the change queue is full. The History change is dropped, Msg::Behind only calls sync(), and the open list stays old (ver-1). Also, the two new scenarios have no test that asserts the selected row stays selected (ver-2, ver-3). | review > requirement — "The search follows its world" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-37 | verify | blocker | in-change | the requirement 'A typed text of another client joins the history' is PARTIAL: The code breaks the sentence: A `typed` event that this client wrote SHALL NOT enter the history a second time. Input: the user sends look and then b, the server writes both, the answer of look fails at the client and the answer of b succeeds. The event of look has no taken number, joins through Fills::joins, and the history holds look twice (ver-1). The scenarios hold and have tests. | review > requirement — "A typed text of another client joins the history" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-38 | verify | blocker | in-change | the requirement 'The fill waits behind a search' is PARTIAL: The code meets the sentence and both scenarios. But the only test of the scenario 'A search during a fill' is masked (ver-1). With a first-in, first-out send_next it still passes. So no test fails when the rule 'the core SHALL send it before the next call of a fill' is removed. | review > requirement — "The fill waits behind a search" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-32 | verify | should-fix | in-change | The scenario 'The fill lands while the search is open' sends `new` and selects that row before the fill, and its THEN says that `new` is still selected. The test sends no text and opens the search on an empty list. It asserts only the rows and never the selection, so a follow_history that resets the selection would still pass. | crates/mu-tui/tests/history_search.rs:659 — "assert_eq!(listed(&app), Vec::<String>::new());" | Before Ctrl+R, send `new` after the Reset (through send and its taken reply). Assert that the selection is `new` before the fill. After the fill answer, assert `selected(&app) == Some("new")` as well as the rows. |  |  | false-test |
| R-33 | verify | should-fix | in-change | The scenario 'A text of another client while the search is open' needs the row `one` to stay selected when `+who` arrives as the newest row. The test opens the search on an empty history and asserts only that the list is `+who`. A follow_history that moves the selection to the last row passes it. | crates/mu-tui/tests/history_search.rs:674 — "assert_eq!(listed(&app), ["+who"]);" | Send `one`, and another text if needed, before Ctrl+R. Select `one`, give the typed event `+who`, and assert `listed(&app)` ends with `+who` and `selected(&app) == Some("one")`. |  |  | false-test |
| R-34 | verify | should-fix | in-change | D4 and D5 say each step of a fill carries the count of Resets of its start, and that an answer with an earlier count changes nothing. Effect::FillStep has no count. The code drops a stale answer through Searches::drop_fill, which marks the running call as not taken. The effect is the same, but design.md records no deviation. | design.md > D4: The own events of a client — "The core counts its Resets, and each `RecordTyped` call and each step of a fill carries the count of its start." | Write in D4 and D5 that a Reset drops the answer of the running step through Searches::drop_fill, and that only a RecordTyped call carries the count of Resets. |  | scope? deviates-design 0.60 | drift |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-11 | should-fix | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/677 |
| R-13 | should-fix | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/677 |
| R-14 | suggestion | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/677 |
| R-15 | suggestion | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/677 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 39a2751bfe8e0bebfac041eed969bc474356e2ba | ef7f579acbe92a75c195f07c69d085cece5f6303b112784565bcb971e29e6a9a | f5d50e362903 | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | 7d1ba23abc6df4669f72940b4e28276f7785d1fc | 500d1b9ca2e27c80c1c8e1a9242fb7bcbf0484926f6e8c13fe8cc193f1031007 | 8f7975bdf441 | approve | 0 | 0 | 0 | 0 |  |
| 3 | plan | check | 37eb25112765c65309a1bf3353731172e16ec5f0 | bcfb43906c152cf552f7c8bea724533f9da89fe3d26b4f4c3898bf73344e1842 | 8f7975bdf441 | approve | 0 | 0 | 0 | 0 |  |
| 4 | plan | pass | c05a209f25041215b0077e1e025e6037821ffd33 | bcfb43906c152cf552f7c8bea724533f9da89fe3d26b4f4c3898bf73344e1842 | 8f7975bdf441 | approve-with-notes | 10 | 0 | 0 | 11 | the owner asked for an independent read of the blocker fixes of round 2, which changed the design and added requirements |
| 5 | plan | check | 5453d0f02c2e1ab29f75f3cffe0fd7c07ac23fcd | b658adafadb6b61804376d449fc83f4e9ed6850d39683c8b3ca5a7c6210e398d | e90dcf2509ad | approve | 0 | 0 | 0 | 0 |  |
| 6 | implementation | pass | e2ccfb2cb90fd2c0bfb8e565d3d0a9974bbc9e81 | 2b142f8596b1a015d3e5a44c4a31a822b7b027586ad9267d2e164ebc82363b1c | 5a967da5da5d | changes-requested | 13 | 0 | 0 | 10 |  |

## Judge

judge: 18 questions, 0.001 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Each other change names its parts | PARTIAL | crates/mu-model/src/state/fill.rs:378 — "self.outbox.mark(StatePart::History);"; crates/mu-model/src/state/fill.rs:460 — "self.outbox.mark(StatePart::History);"; crates/mu-model/src/edge.rs:604 — "History,"; crates/mu-model/tests/fill.rs:388 — "assert_eq!(rig.changed(), [Changed::Parts(vec![StatePart::History])]);"; crates/mu-model/tests/fill.rs:614 — "assert_eq!(rig.changed(), [Changed::Parts(vec![StatePart::History])]);" | The sentence 'the core SHALL give the listener one change with the names of the parts that changed' fails for a Reset: the history of alpha/aria holds `old`, a Reset to another journal with no typed or sent event of alpha/aria comes, the history becomes empty, and no change names the history (fill.rs:399 clears with no mark, fill.rs:459 marks only when the fill adds a text). Both scenarios of the history hold and are tested. | 6 |
| Each event names its source | MET | crates/mu-core/src/event.rs:155 — "EventKind::Input \| EventKind::Echo \| EventKind::Typed => match origin {"; crates/mu-core/src/portal.rs:541 — "self.submit(Envelope::player(Command::Typed {"; crates/mu-core/src/session.rs:1911 — "let event = self.record(EventKind::Typed, origin, &text, depth).await?;"; crates/mu-core/src/session.rs:860 — "source: Source::of(kind, origin),"; crates/mu-server/src/service.rs:1065 — ".record_typed(&world, request.text)"; crates/mu-cli/tests/typed.rs:82 — "assert_eq!(event.source, Source::SOURCE_PLAYER);"; crates/mu-core/src/event.rs:228 — "assert_eq!(Source::of(kind, Origin::Player), Source::Player);"; crates/mu-cli/tests/journal.rs:121 — "assert_eq!(echo.source, Source::SOURCE_GAME);" |  | 6 |
| The search follows its world | PARTIAL | crates/mu-tui/src/model.rs:165 — "matches!(&change.what, Changed::Parts(parts) if parts.contains(&StatePart::History));"; crates/mu-tui/src/model.rs:188 — "search.set_history(&self.core.history(focus.clone()));"; crates/mu-model/src/state/fill.rs:460 — "self.outbox.mark(StatePart::History);"; crates/mu-tui/tests/history_search.rs:1178 — "assert_eq!(selected(&app), Some("old"));"; crates/mu-tui/tests/history_search.rs:666 — "assert_eq!(listed(&app), ["one", "two"]);"; crates/mu-tui/tests/history_search.rs:674 — "assert_eq!(listed(&app), ["+who"]);" | The sentence says 'when texts join that history from the journal or from another client, the list SHALL show the new history'. Input: a text of another client joins while the change queue is full. The History change is dropped, Msg::Behind only calls sync(), and the open list stays old (ver-1). Also, the two new scenarios have no test that asserts the selected row stays selected (ver-2, ver-3). | 6 |
| The core records each typed text | MET | crates/mu-model/src/state/session.rs:153 — "self.history.push(text).then(\|\| text.to_owned())"; crates/mu-model/src/texts.rs:43 — "self.record_typed(&id, typed);"; crates/mu-model/src/commands.rs:349 — "self.record_typed(&id, typed);"; crates/mu-model/tests/fill.rs:191 — "vec![pair(ARIA, "//me waves")],"; crates/mu-cli/tests/client.rs:5325 — "assert_eq!(texts, ["/search dragon", "one\\ntwo", "//me waves"]);" |  | 6 |
| RecordTyped writes a typed event | MET | crates/mu-core/src/session.rs:1911 — "let event = self.record(EventKind::Typed, origin, &text, depth).await?;"; crates/mu-server/src/service.rs:1065 — ".record_typed(&world, request.text)"; crates/mu-cli/tests/typed.rs:61 — "assert!(!looked, "the game got `look`");"; crates/mu-cli/tests/typed.rs:74 — "assert_eq!((event.seq, event.text.as_str()), (seq, text));" |  | 6 |
| RecordTyped refuses a bad request | MET | crates/mu-server/src/service.rs:738 — ".any(\|c\| c.is_control() && c != '\\n' && c != '\\t')"; crates/mu-server/src/service.rs:731 — "if text.len() > TYPED_MAX {"; crates/mu-cli/tests/typed.rs:39 — "assert_eq!(after, before + 1);"; crates/mu-cli/tests/typed.rs:99 — "Refusal::NotFound" |  | 6 |
| A typed text shows in no pane | MET | crates/mu-model/src/server.rs:175 — "if event.kind.as_known() == Some(EventKind::EVENT_KIND_TYPED) {"; crates/mu-model/tests/fill.rs:284 — "(before, unseen, vec![])" |  | 6 |
| The core fills the history from the journal | MET | crates/mu-model/src/state/fill.rs:128 — "if self.replay_end > self.last_read {"; crates/mu-model/src/state/fill.rs:459 — "if history.prepend(kept) > 0 {"; crates/mu-model/tests/fill.rs:316 — "assert_eq!(ups, [Some("two".to_owned()), Some("one".to_owned())]);"; crates/mu-model/tests/fill.rs:330 — "assert_eq!(history(&rig, ARIA), ["one", "two"]);" |  | 6 |
| The fill keeps the rules of the history | MET | crates/mu-model/src/state/fill.rs:304 — "if text.is_empty() \|\| running.kept.last() == Some(&text) {"; crates/mu-model/src/state/fill.rs:308 — "if running.kept.len() == HISTORY_LIMIT {"; crates/mu-model/tests/fill.rs:400 — "assert_eq!(history(&rig, ARIA), wanted);"; crates/mu-model/tests/fill.rs:596 — "prop_assert_eq!(history(&rig, ARIA), pushed);" |  | 6 |
| A journal with no typed text fills from the sent lines | MET | crates/mu-model/src/state/fill.rs:317 — "if running.kind == FillKind::Typed && !running.found {"; crates/mu-model/src/state/fill.rs:439 — "if !text.contains('\\n') && text.starts_with('/') {"; crates/mu-model/tests/fill.rs:451 — "assert_eq!(history(&rig, ARIA), ["//me waves"]);"; crates/mu-model/tests/fill.rs:787 — "assert_eq!(history(&rig, ARIA), ["two"]);" |  | 6 |
| A typed text of another client joins the history | PARTIAL | crates/mu-model/src/state/fill.rs:226 — "own.taken.insert(seq);"; crates/mu-model/src/state/fill.rs:190 — "if let Some(seq) = seq {"; crates/mu-model/tests/fill.rs:606 — "assert_eq!(history(&rig, ARIA), ["one", "+who"]);" | The code breaks the sentence: A `typed` event that this client wrote SHALL NOT enter the history a second time. Input: the user sends look and then b, the server writes both, the answer of look fails at the client and the answer of b succeeds. The event of look has no taken number, joins through Fills::joins, and the history holds look twice (ver-1). The scenarios hold and have tests. | 6 |
| A new entry keeps an open walk | MET | crates/mu-model/src/history.rs:61 — "walk.place += added;"; crates/mu-model/src/history.rs:43 — "walk.place = walk.place.saturating_sub(1);"; crates/mu-model/tests/fill.rs:653 — "[Some("+who".to_owned()), Some("draft".to_owned())]"; crates/mu-model/tests/fill.rs:677 — "[Some("two".to_owned()), Some("draft".to_owned())]" |  | 6 |
| A resume needs no fill | MET | crates/mu-model/src/state/fill.rs:161 — ".filter(\|(_, own)\| own.status == Status::Failed)"; crates/mu-model/tests/fill.rs:693 — "(vec![], strings(&["one", "+who"]))" |  | 6 |
| A new journal fills the history again | MET | crates/mu-model/src/state/fill.rs:398 — "self.searches.drop_fill();"; crates/mu-model/src/server.rs:79 — "self.fill_reset(last_seq);"; crates/mu-model/src/state/fill.rs:183 — "if resets != self.resets {"; crates/mu-model/tests/fill.rs:491 — "assert_eq!(history(&rig, ARIA), ["+who"]);"; crates/mu-model/tests/fill.rs:519 — "assert_eq!(history(&rig, ARIA), ["new", "wait"]);"; crates/mu-model/tests/fill.rs:984 — "prop_assert_eq!(counts, wanted, "the history is {:?}", history);" |  | 6 |
| A failed fill gives a warning and runs again | MET | crates/mu-model/src/state/fill.rs:420 — "&& !self.session.lost()"; crates/mu-model/src/state/fill.rs:331 — "own.status = Status::Failed;"; crates/mu-model/tests/fill.rs:714 — "strings(&["the input history of alpha/aria did not load: unavailable"]),"; crates/mu-model/tests/fill.rs:731 — "(vec![], vec![step(ARIA, FillKind::Typed, 2)])"; crates/mu-model/tests/fill.rs:765 — "assert_eq!((count("two"), count("+who")), (1, 1));" |  | 6 |
| The fill waits behind a search | PARTIAL | crates/mu-model/src/state/search.rs:490 — "let first = self.waits.iter().position(\|waits\| *waits != Target::Fill);"; crates/mu-model/src/state/search.rs:354 — "self.waits.retain(\|waits\| *waits == Target::Fill);"; crates/mu-model/src/state/fill.rs:234 — "if self.running.is_none() {"; crates/mu-model/tests/fill.rs:549 — "(rig.snapshot().search_failed, steps(&effects)),"; crates/mu-model/tests/fill.rs:560 — "assert_eq!(steps(&rig.take().0), [step(ARIA, FillKind::Typed, 3)]);"; crates/mu-model/tests/fill.rs:566 — "assert_eq!((searches_of(&effects).len(), steps(&effects)), (1, vec![]));" | The code meets the sentence and both scenarios. But the only test of the scenario 'A search during a fill' is masked (ver-1). With a first-in, first-out send_next it still passes. So no test fails when the rule 'the core SHALL send it before the next call of a fill' is removed. | 6 |
| A line is a line of the game or a sent line | MET | crates/mu-core/src/journal.rs:126 — "(EventKind::Typed, Source::Player) => self.typed,"; crates/mu-core/src/journal.rs:107 — "pub const BOTH: Self = Self {"; crates/mu-server/src/service.rs:796 — "Some(proto::LineKind::LINE_KIND_TYPED) => kinds.typed = true,"; crates/mu-server/src/service.rs:809 — "if (kinds.sent \|\| kinds.typed) && !request.kinds.is_empty() {"; crates/mu-core/src/journal/file.rs:1279 — "let expression = if request.kinds.typed {"; crates/mu-server/src/convert.rs:43 — "EventKind::Typed => proto::EventKind::EVENT_KIND_TYPED,"; crates/mu-cli/tests/search.rs:366 — "assert_eq!("; crates/mu-cli/tests/search.rs:384 — "assert_eq!(texts(&reply), ["//me waves"]);"; crates/mu-cli/tests/search.rs:1094 — "assert_eq!(results, [None, None, refused, refused, refused, refused]);"; crates/mu-cli/tests/search.rs:403 — "assert_eq!(texts(&reply), [""; 0]);"; crates/mu-core/src/journal/contract.rs:937 — "assert_eq!(found(&*journal, &request), ["//me waves"]);"; crates/mu-core/src/journal/contract.rs:927 — "assert_eq!(found(&*journal, &request), ["/me waves", "Bob waves."]);" |  | 6 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The focus moves | crates/mu-model/tests/changes.rs: a_move_of_the_focus_names_its_parts | covered | pass | 6 |
| A prompt changes | crates/mu-model/tests/changes.rs: a_prompt_names_its_pane | covered | pass | 6 |
| The theme changes | crates/mu-model/tests/changes.rs: a_theme_names_the_configuration | covered | pass | 6 |
| A notice goes after its time | crates/mu-model/tests/changes.rs: an_expired_notice_names_the_notices | covered | pass | 6 |
| A notice shows until its time | crates/mu-model/tests/changes.rs: an_expired_notice_names_the_notices | covered | pass | 6 |
| A picture comes | crates/mu-model/tests/pictures.rs: a_picture_names_its_part | covered | pass | 6 |
| The lines of a search come | crates/mu-model/tests/changes.rs: the_lines_of_a_search_come | covered | pass | 6 |
| The fill of a history ends | crates/mu-model/tests/fill.rs: the_fill_of_a_history_ends | covered | pass | 6 |
| A typed text of another client comes | crates/mu-model/tests/fill.rs: a_typed_text_of_another_client_comes | covered | pass | 6 |
| Sources of a session | crates/mu-cli/tests/journal.rs: sources_of_a_session | covered | pass | 6 |
| The source of a typed text | crates/mu-cli/tests/typed.rs: the_source_of_a_typed_text | covered | pass | 6 |
| A refused text while the search is open | crates/mu-tui/tests/history_search.rs: a_refused_text_while_the_search_is_open | covered | pass | 6 |
| A refused text at the limit of the history | crates/mu-tui/tests/history_search.rs: a_refused_text_at_the_limit_of_the_history | covered | pass | 6 |
| The world leaves the list | crates/mu-tui/tests/history_search.rs: the_search_closes_when_its_world_leaves_the_list | covered | pass | 6 |
| The fill lands while the search is open | crates/mu-tui/tests/history_search.rs: the_fill_lands_while_the_search_is_open | partial | pass | 6 |
| A text of another client while the search is open | crates/mu-tui/tests/history_search.rs: a_text_of_another_client_while_the_search_is_open | partial | pass | 6 |
| A sent text with an escaped slash | crates/mu-model/tests/fill.rs: a_sent_text_with_an_escaped_slash; crates/mu-cli/tests/client.rs: the_history_survives_a_restart_of_the_client | covered | pass | 6 |
| A sent text with a line break | crates/mu-model/tests/fill.rs: a_sent_text_with_a_line_break; crates/mu-cli/tests/client.rs: the_history_survives_a_restart_of_the_client | covered | pass | 6 |
| A client command | crates/mu-model/tests/fill.rs: a_client_command; crates/mu-cli/tests/client.rs: the_history_survives_a_restart_of_the_client | covered | pass | 6 |
| A command with no world in focus | crates/mu-model/tests/fill.rs: a_command_with_no_world_in_focus | covered | pass | 6 |
| A quote is no typed text | crates/mu-model/tests/fill.rs: a_quote_is_no_typed_text | covered | pass | 6 |
| A typed text of a connected world | crates/mu-cli/tests/typed.rs: a_typed_text_of_a_connected_world | covered | pass | 6 |
| A typed text of a disconnected world | crates/mu-cli/tests/typed.rs: a_typed_text_of_a_disconnected_world | covered | pass | 6 |
| An unknown world | crates/mu-cli/tests/typed.rs: an_unknown_world | covered | pass | 6 |
| An empty text | crates/mu-cli/tests/typed.rs: an_empty_text | covered | pass | 6 |
| A text at the size limit | crates/mu-cli/tests/typed.rs: a_text_at_the_size_limit | covered | pass | 6 |
| A carriage return | crates/mu-cli/tests/typed.rs: a_carriage_return | covered | pass | 6 |
| A tab is kept | crates/mu-cli/tests/typed.rs: a_tab_is_kept | covered | pass | 6 |
| A typed text of another client | crates/mu-model/tests/fill.rs: a_typed_text_of_another_client | covered | pass | 6 |
| A start of the client | crates/mu-model/tests/fill.rs: a_start_of_the_client | covered | pass | 6 |
| A text sent before the fill ends | crates/mu-model/tests/fill.rs: a_text_sent_before_the_fill_ends | covered | pass | 6 |
| The list comes before the replay | crates/mu-model/tests/fill.rs: the_list_comes_before_the_replay | covered | pass | 6 |
| A world that joins the list later | crates/mu-model/tests/fill.rs: a_world_that_joins_the_list_later | covered | pass | 6 |
| More than 1000 texts | crates/mu-model/tests/fill.rs: more_than_1000_texts | covered | pass | 6 |
| A repeated text | crates/mu-model/tests/fill.rs: a_repeated_text; crates/mu-model/tests/fill.rs: a_fill_equals_the_pushes | covered | pass | 6 |
| A line break comes back | crates/mu-model/tests/fill.rs: a_line_break_comes_back | covered | pass | 6 |
| A sent slash comes back escaped | crates/mu-model/tests/fill.rs: a_sent_slash_comes_back_escaped | covered | pass | 6 |
| A world with a typed text reads no sent line | crates/mu-model/tests/fill.rs: a_world_with_a_typed_text_reads_no_sent_line | covered | pass | 6 |
| A text from another client | crates/mu-model/tests/fill.rs: a_text_from_another_client | covered | pass | 6 |
| An own text comes back from the stream | crates/mu-model/tests/fill.rs: own_events_enter_once; crates/mu-model/tests/fill.rs: a_failed_record_releases_the_held_texts | covered | pass | 6 |
| A text of another client during a walk | crates/mu-model/tests/fill.rs: a_text_of_another_client_during_a_walk | covered | pass | 6 |
| The fill lands during a walk | crates/mu-model/tests/fill.rs: the_fill_lands_during_a_walk | covered | pass | 6 |
| A restart of the server | crates/mu-model/tests/fill.rs: a_restart_of_the_server | covered | pass | 6 |
| A Reset to the same journal during a fill | crates/mu-model/tests/fill.rs: own_events_enter_once; crates/mu-model/tests/fill.rs: a_reset_to_the_same_journal_during_a_fill | covered | pass | 6 |
| An answer of RecordTyped after a Reset | crates/mu-model/tests/fill.rs: an_answer_of_record_typed_after_a_reset | covered | pass | 6 |
| Another journal | crates/mu-model/tests/fill.rs: another_journal | covered | pass | 6 |
| The server refuses the read | crates/mu-model/tests/fill.rs: the_server_refuses_the_read | covered | pass | 6 |
| A fill call fails when the stream is lost | crates/mu-model/tests/fill.rs: a_fill_call_that_fails_when_the_stream_is_lost | covered | pass | 6 |
| The fill runs again after a resume | crates/mu-model/tests/fill.rs: the_fill_runs_again_after_a_resume | covered | pass | 6 |
| A fill that runs again adds no text twice | crates/mu-model/tests/fill.rs: a_fill_that_runs_again_adds_no_text_twice | covered | pass | 6 |
| A search fails during a fill | crates/mu-model/tests/fill.rs: a_search_fails_during_a_fill | covered | pass | 6 |
| A search during a fill | crates/mu-model/tests/fill.rs: a_search_during_a_fill | partial | pass | 6 |
| Two kinds named | crates/mu-cli/tests/search.rs: two_kinds_named | covered | pass | 6 |
| An unspecified kind | crates/mu-cli/tests/search.rs: an_unspecified_kind | covered | pass | 6 |
| An unknown kind | crates/mu-cli/tests/search.rs: an_unknown_kind | covered | pass | 6 |
| A sent line | crates/mu-cli/tests/search.rs: a_sent_line | covered | pass | 6 |
| Only the lines of the game | crates/mu-cli/tests/search.rs: only_the_lines_of_the_game | covered | pass | 6 |
| Only the sent lines, from the newest one | crates/mu-cli/tests/search.rs: only_the_sent_lines_from_the_newest_one | covered | pass | 6 |
| A prompt is no line | crates/mu-cli/tests/search.rs: a_prompt_is_no_line | covered | pass | 6 |
| The login line is no line | crates/mu-cli/tests/search.rs: the_login_line_is_no_line | covered | pass | 6 |
| Only the typed texts | crates/mu-cli/tests/search.rs: only_the_typed_texts; crates/mu-core/src/journal/contract.rs: a_search_for_typed_texts_reads_only_typed_texts | covered | pass | 6 |
| A query finds a typed text | crates/mu-cli/tests/search.rs: a_query_finds_a_typed_text; crates/mu-core/src/journal/contract.rs: a_search_for_typed_texts_with_a_query | covered | pass | 6 |
| IC lines with the typed kind | crates/mu-cli/tests/search.rs: ic_lines_with_the_typed_kind; the_kinds_with_the_field | covered | pass | 6 |
| No kind gives no typed text | crates/mu-cli/tests/search.rs: no_kind_gives_no_typed_text; crates/mu-core/src/journal/contract.rs: a_search_with_no_kind_reads_no_typed_text | covered | pass | 6 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-core --locked` (round 6)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(journal)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli -p mu-server --locked -E 'binary(typed) | binary(search)'` (round 6)
- exit 0: `mise run docs:check` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(history)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) | binary(texts) | binary(commands) | binary(paced)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) | binary(lines) | binary(load)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) | binary(search)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'binary(history_search)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(the_history_survives_a_restart_of_the_client) | test(a_text_of_another_client_reaches_the_history) | test(a_journal_from_before_the_change)'` (round 6)
- exit 0: `mise run lint:change-note` (round 6)
- exit 0: `mise run check` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(changes) & test(=a_move_of_the_focus_names_its_parts)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(changes) & test(=a_prompt_names_its_pane)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(changes) & test(=a_theme_names_the_configuration)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(changes) & test(=an_expired_notice_names_the_notices)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(pictures) & test(=a_picture_names_its_part)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(changes) & test(=the_lines_of_a_search_come)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=the_fill_of_a_history_ends)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_typed_text_of_another_client_comes)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(journal) & test(=sources_of_a_session)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(typed) & test(=the_source_of_a_typed_text)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'binary(history_search) & test(=a_refused_text_while_the_search_is_open)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'binary(history_search) & test(=a_refused_text_at_the_limit_of_the_history)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'binary(history_search) & test(=the_search_closes_when_its_world_leaves_the_list)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'binary(history_search) & test(=the_fill_lands_while_the_search_is_open)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --locked -E 'binary(history_search) & test(=a_text_of_another_client_while_the_search_is_open)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_sent_text_with_an_escaped_slash)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(client) & test(=the_history_survives_a_restart_of_the_client)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_sent_text_with_a_line_break)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_client_command)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_command_with_no_world_in_focus)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_quote_is_no_typed_text)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(typed) & test(=a_typed_text_of_a_connected_world)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(typed) & test(=a_typed_text_of_a_disconnected_world)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(typed) & test(=an_unknown_world)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(typed) & test(=an_empty_text)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(typed) & test(=a_text_at_the_size_limit)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(typed) & test(=a_carriage_return)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(typed) & test(=a_tab_is_kept)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_typed_text_of_another_client)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_start_of_the_client)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_text_sent_before_the_fill_ends)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=the_list_comes_before_the_replay)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_world_that_joins_the_list_later)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=more_than_1000_texts)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_repeated_text)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_fill_equals_the_pushes)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_line_break_comes_back)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_sent_slash_comes_back_escaped)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_world_with_a_typed_text_reads_no_sent_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_text_from_another_client)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=own_events_enter_once)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_failed_record_releases_the_held_texts)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_text_of_another_client_during_a_walk)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=the_fill_lands_during_a_walk)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_restart_of_the_server)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_reset_to_the_same_journal_during_a_fill)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=an_answer_of_record_typed_after_a_reset)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=another_journal)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=the_server_refuses_the_read)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_fill_call_that_fails_when_the_stream_is_lost)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=the_fill_runs_again_after_a_resume)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_fill_that_runs_again_adds_no_text_twice)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_search_fails_during_a_fill)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --locked -E 'binary(fill) & test(=a_search_during_a_fill)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(search) & test(=two_kinds_named)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(search) & test(=an_unspecified_kind)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(search) & test(=an_unknown_kind)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(search) & test(=a_sent_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(search) & test(=only_the_lines_of_the_game)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(search) & test(=only_the_sent_lines_from_the_newest_one)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(search) & test(=a_prompt_is_no_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(search) & test(=the_login_line_is_no_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(search) & test(=only_the_typed_texts)'` (round 6)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(a_search_for_typed_texts_reads_only_typed_texts)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(search) & test(=a_query_finds_a_typed_text)'` (round 6)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(a_search_for_typed_texts_with_a_query)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(search) & test(=ic_lines_with_the_typed_kind)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(search) & test(=the_kinds_with_the_field)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(search) & test(=no_kind_gives_no_typed_text)'` (round 6)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(a_search_with_no_kind_reads_no_typed_text)'` (round 6)

## Dropped

None.

## Lens notes

- verify: The read checks of tasks 1.4 and 5.3 hold: server-and-clients.mdx section 'The typed texts', client.md section 'The history search' and terminal-client.mdx section 'The editors and the history' each make their statement.
- verify: Task 1.4 asks for a row RecordTyped in the table of the calls of server-and-clients.mdx; the page has a section 'The typed texts' instead. The read check holds, and prior row R-14 on that table is deferred.
- verify: proposal.md says RecordTyped refuses a text with a control character other than a line feed, while D1 and server-and-clients.mdx also allow a tab. The text of the proposal is older than the fix of R-4.
- verify: The nine scenario tests each assert the exact list of parts of the change, so a mark of a pane or a missing mark of the history fails them. The verification runs 6 to 9 and 13 (mise run check runs cargo nextest run --workspace) passed.
- verify: Source::of gives a typed event the source of its origin, so a typed event of the origin script or system would not have the source player. The one producer of Command::Typed is Portal::record_typed (crates/mu-core/src/portal.rs:541), which always uses Envelope::player, so no input at head gives a typed text another source.
- verify: The scenario 'Sources of a session' is unchanged by the delta. Its test crates/mu-cli/tests/journal.rs sources_of_a_session ran in the run of mise run check (cargo nextest run --workspace), exit 0; crates/mu-core/tests/portal.rs sources_of_a_session ran in cargo nextest run -p mu-core, exit 0.
- verify: The end-to-end test a_text_of_another_client_reaches_the_history of crates/mu-cli/tests/client.rs waits for the `+who` row in the open search. It also asserts no selection.
- verify: Search::set_history (crates/mu-tui/src/history_search.rs:147) keeps the selected text, and the unit test the_selected_text_stays_after_a_new_history checks that rule on the search alone. No test checks it on the fill path or the other-client path of Model::follow_history.
- verify: Batch 4 writes no read-check finding, as only batch 1 reads the read checks. All 14 tasks of apply.json are done, so there is no open-task finding.
- verify: The revised requirement on a fill call that fails while the stream is lost holds: on_fill shows the warning only when session.lost() is false, and Session::resume and Session::reset clear the flag.
- verify: Fills::hold_step returns None both when it holds an answer and when no fill runs, so on_fill cannot tell them apart. The answer of a step with no running fill changes nothing, so this gives no wrong result today.
- verify: The waits of the new tests on the built binary in crates/mu-cli/tests/client.rs and crates/mu-cli/tests/typed.rs wait for a state that the server journal or the screen of the acting client holds. No unproven wait was found.
- verify: The code holds the whole sentence. Searches::send_next (crates/mu-model/src/state/search.rs:488-499) sends each waiting request of the search, the lines around a line and the find before a waiting step of the fill. Fills::next_step (crates/mu-model/src/state/fill.rs:232-265) starts the next world only when no fill runs, so the fills run one after the other.
- verify: a_search_fails_during_a_fill is not masked: the old failure path dropped every waiting request, and the test fails if the retain of the fill step at crates/mu-model/src/state/search.rs:354 goes.
- verify: The tests of this requirement drive the core synchronously through the Rig, so they rely on no wait.
- verify: no_kind_gives_no_typed_text uses the query look where the scenario names an empty query, because the fake world writes a welcome line. The server of the test has a journal in memory, which filters each event through LineKinds::holds, and the contract test a_search_with_no_kind_reads_no_typed_text runs the empty query on both journals, so the THEN is still decided.
- verify: The resolved rows R-2 and R-12 of prior.json are fixed at head: file.rs reads in steps when the kinds hold typed (line 1279), and the IC guard of service.rs refuses the typed kind (line 809).

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/input-history/spec.md","Requirement: A typed text of another client joins the history"],"A `typed` event that this client wrote SHALL NOT enter the history a second time."] | resolved | resolved in round 4 from fixed 00e4a7eb2167750183c5e89bd23c11cdc6c94203 | 1 |  |  | After a failed fill, the refill of D6 reads with a new bound the own typed event whose number already left the set of D4 when the stream gave it, so the own text enters the history a second time. |
| R-2 | 1 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["specs/line-search/spec.md","Requirement: A line is a line of the game or a sent line"],"The call SHALL read the events of the kinds `line` from the game, `input` from the player, and `typed`, and no other event."] | resolved | resolved in round 4 from fixed 00e4a7eb2167750183c5e89bd23c11cdc6c94203 | 1 |  |  | A SearchLines request with LINE_KIND_TYPED and a query with a word of 3 characters or more finds no typed text in the file journal, because that query reads only line_index, and index_line writes no entry for a typed event. The memory journal scans the events and finds it, and every planned test uses an empty query. |
| R-3 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/input-history/spec.md","Requirement: The core fills the history from the journal"],"the core SHALL read the `typed` events of that world through `SearchLines`, up to the last event that it read, newest first."] | resolved | resolved in round 4 from fixed 00e4a7eb2167750183c5e89bd23c11cdc6c94203 | 1 |  |  | At a start or a Reset the core asks for the list while the replay of the journal still runs. The bound of a fill is the last event read, so the list answer can come early with a low bound. The Sent fallback then reads only the sent lines below that bound, and the input events of the replay never join. A world whose typed events are all above the bound also gets sent lines. No planned test gives the list before the replay. |
| R-4 | 1 | 4 | blocker | in-change | wrong-behaviour | ["path","crates/mu-tui/src/text.rs",15] | resolved | resolved in round 4 from fixed 00e4a7eb2167750183c5e89bd23c11cdc6c94203 | 1 |  |  | The editor keeps a tab from a paste, but RecordTyped refuses each control character other than LF. A text with a tab is therefore never written to the journal, with no warning, and it is gone from the history after the next start. D1 relies on the editor holding no other control character, which is false. |
| R-5 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The fill is one more user of the call slot of the search"],"`SearchKinds` gets the internal variant `Typed`, which no key of the search view reaches."] | resolved | resolved in round 4 from fixed 00e4a7eb2167750183c5e89bd23c11cdc6c94203 | 1 |  |  | D5 calls SearchKinds::Typed an internal variant, but SearchKinds is a public enum of the edge of the core that the terminal client matches exhaustively, so each client can pass it to the search and the search view must handle it. |
| R-6 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The fill is one more user of the call slot of the search"],"They need no new call and no new state machine of calls."] | resolved | resolved in round 4 from fixed 00e4a7eb2167750183c5e89bd23c11cdc6c94203 | 1 |  |  | D5 says the fill needs no new state machine of calls, but the failure path of the call slot clears every waiting request and gives the reason to the search, so a failed search drops a waiting fill step for good and a failed fill step shows as a search failure. |
| R-7 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D1: The kind `typed` and the call `RecordTyped`"],"The new variant `Command::Typed { world, text }` of `crates/mu-core/src/command.rs` follows `Command::Echo`"] | resolved | resolved in round 4 from fixed 00e4a7eb2167750183c5e89bd23c11cdc6c94203 | 1 |  | scope? deviates-design 0.85; severity? blocker 0.63 | D1 records the typed event through the session as Command::Echo is recorded, and that path masks the password of the world in each event, so a typed text that holds that password is not kept as typed, while the proposal and the guide of D11 say it is. |
| R-8 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: When a fill starts, and its bound"],"so that the next `Resumed` or `Reset` queues its fill again with a new bound (C6)"] | resolved | resolved in round 4 from fixed 00e4a7eb2167750183c5e89bd23c11cdc6c94203 | 1 |  |  | After a failed fill, the retry reads up to a new bound. That read includes texts that the history already holds. An own text whose stream event already left the own set enters a second time, and so does a text of another client that arrived while the failed fill was queued or running. The property test of I1 has no failed step and no retry. |
| R-9 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The own events of a client"],"A Reset clears the set, the count and the held items."] | resolved | resolved in round 4 from fixed 00e4a7eb2167750183c5e89bd23c11cdc6c94203 | 1 |  | severity? blocker 0.62 | A Reset clears the own set and the count of open RecordTyped calls, but the answer of a call that was open at the Reset still comes. The answer names no journal. Its decrement can underflow the count, and its number can drop the typed event of another client that has the same number in the new journal. |
| R-10 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The fill is one more user of the call slot of the search"],"A Reset of `Searches::journal` drops the fill and its queue."] | resolved | resolved in round 4 from fixed 00e4a7eb2167750183c5e89bd23c11cdc6c94203 | 1 |  |  | D5 drops the fill at a Reset through Searches::journal, which closes only when the journal id changes. The client gives a Reset with the same journal id when the server's last_seq is below its cursor. A fill that runs then is not dropped. Its answer prepends into the cleared history, and the new fill prepends again. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/input-history/spec.md","Scenario: A carriage return"],"a client calls `RecordTyped` for `alpha/aria` with `one`, CR and `two`"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/677; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | Only CR tests the control-character rule of RecordTyped. A check for CR alone would pass task 1.3. No test covers NUL, ESC, DEL or a C1 character, and the size tests do not tell bytes from characters. |
| R-12 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-server/src/service.rs",782] | resolved | resolved in round 4 from fixed 00e4a7eb2167750183c5e89bd23c11cdc6c94203 | 1 |  |  | The IC guard of the SearchLines handler refuses only the sent kind, and then replaces the kinds with the game kind. If task 1.3 maps LINE_KIND_TYPED and leaves the guard as it is, a request with ic and only LINE_KIND_TYPED succeeds and gets game lines. No planned test sends ic with the typed kind. |
| R-13 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/input-history/spec.md","Scenario: A client command"],"the journal holds a `typed` event `/search dragon` for `alpha/aria` and no `input` event for it"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/677; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | The THEN of 'A client command' also says that no input event is written. The task 3.1 tests assert only the RecordTyped effects, so a core that both records and sends `/search dragon` passes. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D11: The documentation and the model"],"`docs/src/content/docs/architecture/server-and-clients.mdx` gets the row `RecordTyped` in the table of the calls"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/677; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  | severity? should-fix 0.77 | D11 and task 1.4 put RecordTyped into the table of the calls of server-and-clients.mdx, but that page has only the table of the configuration calls, so the row would call RecordTyped a configuration call. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D7: The history keeps an open walk"],"`prepend(texts)` puts texts before the oldest entry, drops the oldest ones past 1000"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/677; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  | severity? should-fix 0.74 | pap-6: A text sent before the fill lands that equals the newest text of the fill gives two equal entries side by side, because prepend of D7 checks no repeat against the oldest entry that the history holds; no scenario and no line of Not covered names this.; ped-10: prepend does not compare the newest text of the fill with the oldest entry. If the user sends `look` before the fill ends, and the newest typed text of the journal is also `look`, the history holds `look` twice in a row, which a push never leaves. The same happens with a text of another client that arrives during the fill. |
| R-16 | 4 | 6 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The own events of a client"],"While a call of a world has no answer, the core holds each `typed` event of the stream of that world, and the answer of a step of its fill, in order."] | resolved | resolved in round 6 from fixed 2e317e6ec7d7b9091ecb50c0064d731bffddb2e2 | 4 |  |  | No planned test gives a failed answer of RecordTyped. D4 holds each typed event of the stream and each fill answer of the world while a call has no answer, so a failure path that does not lower the count of calls holds them until the next Reset, and the texts of other clients never join. |
| R-17 | 4 | 6 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/input-history/spec.md","Requirement: A journal with no typed text fills from the sent lines"],"SHALL put a second `/` before a text of one line that starts with `/`"] | resolved | resolved in round 6 from fixed 2e317e6ec7d7b9091ecb50c0064d731bffddb2e2 | 4 |  |  | The fallback adds a second slash only to a sent text of one line. Only the one-line side is tested. A sent line `/a%rb` must come back as `/a`, LF, `b` with one slash, because the send keeps the slash of a text with a line break. A fill that escapes each text that starts with a slash passes every planned test. |
| R-18 | 4 | 6 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/input-history/spec.md","Requirement: The fill keeps the rules of the history"],"It SHALL drop an empty text and a text equal to the next older text of the read."] | resolved | resolved in round 6 from fixed 2e317e6ec7d7b9091ecb50c0064d731bffddb2e2 | 4 |  |  | The drop of an empty text and of a repeat is tested only in the Typed phase, where RecordTyped refuses an empty text. Only the Sent phase can read an empty text, because an empty Enter reaches the server. The spec's 'next older text of the read' keeps both `a` of the sent lines `a`, empty, `a`. The design and C11 keep one, as pushes do, and no test decides it. |
| R-19 | 4 | 6 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/input-history/spec.md","Requirement: A journal with no typed text fills from the sent lines"],"A world with one `typed` event or more SHALL get no sent line."] | resolved | resolved in round 6 from fixed 2e317e6ec7d7b9091ecb50c0064d731bffddb2e2 | 4 |  |  | No test covers a fill that runs again, over a journal with old sent lines, whose Typed read holds only typed events that the taken set drops. If the code counts kept texts as the typed events of D5, the fill moves to the Sent phase. It then adds the old sent lines, and the sent line of the own text a second time. The world has a typed event, so the spec forbids both. |
| R-20 | 4 | 6 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D9: A typed text shows in no pane"],"and no list of the worlds for a world that it did not hold"] | resolved | resolved in round 6 from fixed 2e317e6ec7d7b9091ecb50c0064d731bffddb2e2 | 4 |  |  | Today on_event inserts a world that the client does not hold and asks for the list before any other step. D9 says a typed event does neither, but the one planned test uses a world that the client holds. A typed event of an unheld world, such as beta/bryn before a reload, is the edge, and nothing tests it. |
| R-21 | 4 | 6 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/input-history/spec.md","Requirement: A new journal fills the history again"],"drop each entry and the walk of each history, add the texts that the Reset gives back, and fill each history again from the new journal"] | resolved | resolved in round 6 from fixed 2e317e6ec7d7b9091ecb50c0064d731bffddb2e2 | 4 |  |  | The requirement adds the texts that a Reset gives back after it drops the entries. No scenario or test runs a Reset while a send waits, so the order of History::clear and take_back has no test. A clear after return_waiting loses the returned text. |
| R-22 | 4 | 6 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: When a fill starts, and its bound"],"A `typed` event at or below the bound, or of a world whose fill did not start, changes nothing, because its fill reads it."] | resolved | resolved in round 6 from fixed 2e317e6ec7d7b9091ecb50c0064d731bffddb2e2 | 4 |  |  | A live typed event at the bound must change nothing, and one above it joins. No test puts a typed event at the bound. That happens when the list comes before the replay and the replay then gives a typed event at last_seq. The only such scenario has no typed event, so a `>=` comparison passes every planned test and the text enters twice. |
| R-23 | 4 | 6 | should-fix | in-change | false-test | ["artifact",["tasks.md","5. The terminal client and the end-to-end proof"],"runs `/search dragon` with one client, quits it, starts a second client on the same server"] | resolved | resolved in round 6 from fixed 2e317e6ec7d7b9091ecb50c0064d731bffddb2e2 | 4 |  |  | In the test of task 5.2, the first client quits after /search dragon with no state to wait for. RecordTyped calls are spawned tasks, and no screen shows their end. The quit returns at once, so the last record can be lost, and the second client then waits for a text that the journal never got. The test can fail with the behaviour intact. |
| R-24 | 4 | 6 | suggestion | in-change |  | ["artifact",["design.md","D5: The fill is one more user of the call slot of the search"],"The kind of a step is a private type of `crates/mu-model/src/state/fill.rs`, which `crates/mu-model/src/calls.rs` maps to `LINE_KIND_TYPED` or `LINE_KIND_SENT`."] | resolved | resolved in round 6 from fixed 2e317e6ec7d7b9091ecb50c0064d731bffddb2e2 | 4 |  |  | D5 makes the kind of a fill step a private type of fill.rs that calls.rs maps, but a step reaches calls.rs only as an Effect. Effect is a public enum that lib.rs re-exports, and Effect::SearchLines carries the public SearchKinds. So the step needs a new public variant or field, and D5 names neither. The tests of crates/mu-model/tests/fill.rs read effects through the public API alone. |
| R-25 | 4 | 6 | suggestion | in-change |  | ["artifact",["design.md","D4: The own events of a client"],"A Reset clears the set, the count of calls and the held items."] | resolved | resolved in round 6 from fixed 2e317e6ec7d7b9091ecb50c0064d731bffddb2e2 | 4 |  | severity? should-fix 0.65 | A text that waits behind a send gets its RecordTyped at once (D3). A Reset gives it back into the history, and D4 clears the taken set at the Reset. After a Reset to the same journal, the new fill reads the typed event of that text again, so the history holds it twice. No scenario covers this, and Not covered does not list it. |
| R-26 | 6 | 6 | blocker | deviates-design | unmet-requirement | ["artifact",["specs/client-model/spec.md","Requirement: Each other change names its parts"],"WHEN something other than a new line changes, the core SHALL give the listener one change with the names of the parts that changed."] |  |  |  |  | scope? in-change 0.70; severity? should-fix 0.65 | A Reset empties each history through fill_reset and names no history part. When the new journal holds no typed or sent text of the world, the fill prepends nothing, so no change ever names the history. The terminal client re-reads an open history search only on StatePart::History, so the search keeps listing texts that the history no longer holds. |
| R-27 | 6 | 6 | blocker | in-change | unmet-requirement | ["path","crates/mu-tui/src/run.rs",66] |  |  |  |  | severity? should-fix 0.83 | The open history search re-reads the history only when a Change that names StatePart::History reaches take_change. When the change queue of the terminal client is full, Queue::changed drops that Change and the loop gets Msg::Behind, which only calls sync(). A snapshot holds no history, so the open search keeps the old list after a fill lands or a text of another client joins. It stays that way until the next history change or until the search is opened again. |
| R-28 | 6 | 6 | blocker | deviates-design | unmet-requirement | ["artifact",["specs/input-history/spec.md","Requirement: A typed text of another client joins the history"],"A `typed` event that this client wrote SHALL NOT enter the history a second time."] |  |  |  |  |  | A RecordTyped call that fails at the client after the server wrote its event (a deadline or a broken transport after the append) adds no number to the taken set. Its typed event then joins the history through Fills::joins as a text of another client. Example: the history holds one, the user sends look and then b, the server writes both, the stream gives both events while the calls are open, the answer of look fails and the answer of b succeeds. The release joins look again, and the history holds one, look, b, look. |
| R-29 | 6 | 6 | blocker | in-change | false-test | ["path","crates/mu-model/tests/fill.rs",618] |  |  |  |  |  | The test of the scenario An own text comes back from the stream passes with the hold of D4 removed. The own event look comes while look is the newest entry, so History::arrive drops it as a repeat whether or not the core holds it or knows its number. |
| R-30 | 6 | 6 | blocker | in-change | false-test | ["path","crates/mu-model/tests/fill.rs",475] |  |  |  |  |  | The test of the scenario A Reset to the same journal during a fill passes with Searches::drop_fill removed. Fills::reset drops the running fill, so the new fill takes the stale answer as its first step. The stale answer holds the same text one, and hold_step then drops the answer of the new step because no fill runs. The history holds one either way. |
| R-31 | 6 | 6 | blocker | in-change | false-test | ["path","crates/mu-model/tests/fill.rs",561] |  |  |  |  |  | a_search_during_a_fill still passes when send_next loses its rule that a request of the search goes before a step of the fill. In that test the search request enters the waits queue before the step of beta/bryn, because the step joins the queue only after the answer of the alpha/aria call. So a plain first-in, first-out pop of the queue gives the same next call. D12 names this test as the only enforcement of the rule, and no other test puts a step of the fill in the queue before a request of the search or the lines around a line. |
| R-32 | 6 | 6 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/history_search.rs",659] |  |  |  |  |  | The scenario 'The fill lands while the search is open' sends `new` and selects that row before the fill, and its THEN says that `new` is still selected. The test sends no text and opens the search on an empty list. It asserts only the rows and never the selection, so a follow_history that resets the selection would still pass. |
| R-33 | 6 | 6 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/history_search.rs",674] |  |  |  |  |  | The scenario 'A text of another client while the search is open' needs the row `one` to stay selected when `+who` arrives as the newest row. The test opens the search on an empty history and asserts only that the list is `+who`. A follow_history that moves the selection to the last row passes it. |
| R-34 | 6 | 6 | should-fix | in-change | drift | ["artifact",["design.md","D4: The own events of a client"],"The core counts its Resets, and each `RecordTyped` call and each step of a fill carries the count of its start."] |  |  |  |  | scope? deviates-design 0.60 | D4 and D5 say each step of a fill carries the count of Resets of its start, and that an answer with an earlier count changes nothing. Effect::FillStep has no count. The code drops a stale answer through Searches::drop_fill, which marks the running call as not taken. The effect is the same, but design.md records no deviation. |
| R-35 | 6 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Each other change names its parts"] |  |  |  |  |  | the requirement 'Each other change names its parts' is PARTIAL: The sentence 'the core SHALL give the listener one change with the names of the parts that changed' fails for a Reset: the history of alpha/aria holds `old`, a Reset to another journal with no typed or sent event of alpha/aria comes, the history becomes empty, and no change names the history (fill.rs:399 clears with no mark, fill.rs:459 marks only when the fill adds a text). Both scenarios of the history hold and are tested. |
| R-36 | 6 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The search follows its world"] |  |  |  |  |  | the requirement 'The search follows its world' is PARTIAL: The sentence says 'when texts join that history from the journal or from another client, the list SHALL show the new history'. Input: a text of another client joins while the change queue is full. The History change is dropped, Msg::Behind only calls sync(), and the open list stays old (ver-1). Also, the two new scenarios have no test that asserts the selected row stays selected (ver-2, ver-3). |
| R-37 | 6 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A typed text of another client joins the history"] |  |  |  |  |  | the requirement 'A typed text of another client joins the history' is PARTIAL: The code breaks the sentence: A `typed` event that this client wrote SHALL NOT enter the history a second time. Input: the user sends look and then b, the server writes both, the answer of look fails at the client and the answer of b succeeds. The event of look has no taken number, joins through Fills::joins, and the history holds look twice (ver-1). The scenarios hold and have tests. |
| R-38 | 6 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The fill waits behind a search"] |  |  |  |  |  | the requirement 'The fill waits behind a search' is PARTIAL: The code meets the sentence and both scenarios. But the only test of the scenario 'A search during a fill' is masked (ver-1). With a first-in, first-out send_next it still passes. So no test fails when the rule 'the core SHALL send it before the next call of a fill' is removed. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261219-162250.060.yaml | 58687e9e4b72b0881d9f10abc2c2c7846ff5909f | sha256:cd505a5e85a2719a1b26b240124653c47cd48a5060681081053917084534a2a2 |
| crates/mu-cli/schemas/journal-backup-v2.schema.json | 56a5e0ece5dfdbe3c6f560608e81339797d96b81 | sha256:9e14827dafa928d1212a32006d5b04686c69506c6aa7a706a268b64397b2777a |
| crates/mu-cli/tests/client.rs | 528e9ebc41bc0108cb8a82156bbba7c0133df45c | sha256:ba68b2cf5ae9a4727b086c8089baf9c2dce724b97c3d2cfa0bed8c99262c0537 |
| crates/mu-cli/tests/search.rs | 74a236aeaaff02c8acaf618d6210421193ceb00b | sha256:f7a8f23599f48207d33da136c35e39cdf884536c62945f01814e4026981a7f13 |
| crates/mu-cli/tests/typed.rs | e1337a51dfedf7a45ab3eafe233cd1b4aa2af56f | sha256:aebe2187943abebcfd46cc469e4981bdac70defd8c5918c70633335f3a035aca |
| crates/mu-client/src/client.rs | a46630b9b7ceb125b93b3ab231cb08ae9c2b3654 | sha256:2357f237a1bb2baec9d7bea2b22fe79209d5473d1065b009a13b10875cd6a65c |
| crates/mu-core/examples/ic_search_cost.rs | f3e72321c81021e78face2a1902294ef844fc406 | sha256:6439db288662b1cabc76da7f0ade54e69698097b86293a3ad3d8a1d87c5f4c6b |
| crates/mu-core/src/command.rs | f2e749297400b8f052bb96daf2b911c1b790c471 | sha256:cfe6f24b50d882097327d02b2a39b884edee82b1876f9b343438fadf84a9d849 |
| crates/mu-core/src/event.rs | fb1649832eb4bbae9c35bff08aeaafb96a263f4a | sha256:1611016339ddf69bd9148d760c9ede193f46016d230e1e7cbca6b74f72c5702a |
| crates/mu-core/src/journal.rs | efec1a45ce489dcde4ce620c60a31f1c45237866 | sha256:07752b9c901308cf8f36d9b6b78c474494ff8076f49c67c761948061170ab618 |
| crates/mu-core/src/journal/contract.rs | 67746637a893470d484f70351de6a2a701d4014f | sha256:3a3e6cb762a1f019ea5622693494ddc39f9fc636e26e300a8364dfaeed149b06 |
| crates/mu-core/src/journal/file.rs | a66af5c8e95b3e6b9ca9e51cdf7b79467da716d3 | sha256:a753db26deac5eca3d915e889f4095c09a2bb1f2694987c285d456670e27bbec |
| crates/mu-core/src/portal.rs | cf850a7fb10a635e996e97b75b67fbce07dab1a8 | sha256:d535c46a35a4ecb78a73f51594b963b847c9d203b326c535f0bab9d8fee2c627 |
| crates/mu-core/src/rules.rs | c3391acbb36e8829ac078a84508b1baf87757952 | sha256:2faad8b56c16c5876dafc2922ada3244bee5e00f8536d8d2e3f572bda963e5d5 |
| crates/mu-core/src/session.rs | 5a555690c2f88fda112518b3ada5735ec76862fb | sha256:592239fb490f986114dfa7ea839b9a3a89e9b3793d003211b847190a581f07dd |
| crates/mu-model/src/calls.rs | 8863d64e3b6cd02524260c48cf7302318e518a9e | sha256:7d6cffc7a3b0c764207d7f57e71e2dcae3c6ea2480d953580bfe04d6a9807ae6 |
| crates/mu-model/src/commands.rs | 7072e46a707c42bb2fa1b377b0c22b644ee971a7 | sha256:6ef4dd18a738245fb2d67d00b17deef3b38a2f5cf81a0068dd2affce3fc87705 |
| crates/mu-model/src/edge.rs | 4d9fdcf0d5a55212cbbe7e49d1a85061d97d0bd6 | sha256:3851a98b39352d732e9ec3eb5cb1a98ba0796998891f57e929fb465d8b8f97f0 |
| crates/mu-model/src/history.rs | 6b2821b768596e5d3bddbd5d4c44c39af6102090 | sha256:b515f50d42f3e23f9e01a0459c55258445163c62976e018a82f64d644ce3ef6e |
| crates/mu-model/src/input.rs | ecff56c571fc1437bcecd25a1d991fb96e031691 | sha256:a1553b74ce7289ec1c0514d0c3961b02678c08a9e2cd7f4911d022c3da7cb232 |
| crates/mu-model/src/lib.rs | d64cbdf9fd7b50fe89416742177e05ca12ada89c | sha256:ff7203d2c148ffdbfd817f45b0066f511afac87f2e1236bf2d7272638e791b2e |
| crates/mu-model/src/server.rs | b400040f542e94e978d5f5c51eba23a264050e25 | sha256:02f0855c37928a96888a3efd3a6cf03892ff54e765058a05d25a660fb22e14da |
| crates/mu-model/src/state.rs | 5d535718b9d8bcd62b94367cf5d3ae4ec6fbece6 | sha256:97cda4fdb959d0fd649741a3167483abd021092d35724ac64c66b47913de4e0f |
| crates/mu-model/src/state/fill.rs | 7e5b118b4fcba36bec1fc64ba28aa6b220d04044 | sha256:2858122f2c137f48de29b69fa057a1c65aa2f5c373aeb53d389a2732a993cc60 |
| crates/mu-model/src/state/search.rs | 6bc1a8742f21486f4ac7ad6cddc183584001e9c0 | sha256:4b58f1fba293f52d395df2692b882e9c0536860950483173554df0912f690ed4 |
| crates/mu-model/src/state/session.rs | 4d6e5f7f75209ba670755454ad343ccf58c018f3 | sha256:3e71d1ee06d163bef13036e99fcbc13228873ac6fe39c596fbac8b4220cc5be2 |
| crates/mu-model/src/texts.rs | 33f9597b8d76756607e59f9d511916fad3cef403 | sha256:adc440dcc338356a4b88ea30a95df944675f0fede82286c421cbeb480ab33aec |
| crates/mu-model/tests/changes.rs | 41295888b4ccc581114ddba06ed83312660f1d2c | sha256:757fe3bc0d2f5a765fb1c51d5c96a46f2a83d3689a46393ac3e80b4d8164ee24 |
| crates/mu-model/tests/fill.proptest-regressions | d55234713c2c7389ca0cfe827fcb363feb468a0e | sha256:fe7c0dbb66077986b6ae099eb59ede8fed4fdf61cf8f0e09711856aa91013863 |
| crates/mu-model/tests/fill.rs | 553662d84c4e919e12684a38cd206111f09f0247 | sha256:d71ccb3c7903c18745181aef494e34938495d87e6704faeeb2264ba9f75b2c31 |
| crates/mu-model/tests/history.rs | cf33f84c2538a7efcdf29a0a5f4b549b6d1c03bd | sha256:988611e42f5a1fbf4bf788835f1c133d1b6e0a1edf5f18697da650f3aaf8d0d1 |
| crates/mu-model/tests/support/mod.rs | 29e21e0ac0a856fddea85764ea516a29ea2d566b | sha256:f6b4d3ebc97a70508444e97e9e5b34d0c2c551bb5b17a98359d6e66c94fab620 |
| crates/mu-proto/proto/mu/v1/portal.proto | 25af43b17c031e61520a3f8dff43ed9ce681f8d3 | sha256:256ebe8d873ead29b77f2db4b2b2189e7ae20840c3336ed890b14036d28ab439 |
| crates/mu-server/src/convert.rs | 4774feac0ac9b7cdbc1042655f6a157cae2261b0 | sha256:8f783aeb8e97ec320cd9e6e5da2510aa18106daf53b832793930870cdb4a3415 |
| crates/mu-server/src/service.rs | 4673c56cd48d0424c23e01385d82c36fa9ff761f | sha256:92c31067a674ead246b46262f332c1c335797abfbfba36839a61210ca770aae6 |
| crates/mu-tui/src/model.rs | 9c8df2b34ed335a72f805bb7aa131d090351134b | sha256:a43cb38894a8e38107709b07e884101ff8a18e318626437d4bcfaf88ff8f1ba0 |
| crates/mu-tui/tests/history_search.rs | d8d722fc1f66dd78fdc6b7c20eaddf31c14c6d79 | sha256:18ecc9acd410d121323d58167a5a1804d53e0ac89fb800804d3c409e10f649d8 |
| crates/mu-tui/tests/support/client.rs | d4d6ef05cafe4f7816c1eee8c1abd7a4712ee0dc | sha256:e1e60bc2b5dfdb3162f2ead6a4730b649a2ebfe66b88523059f05042b193a210 |
| docs/src/content/docs/architecture/server-and-clients.mdx | 01eaf5419efaf8b7e84a9073fed8570a10170e5c | sha256:185548fdad24f87263f7c032a79ce6959eb8090fb1036a4a419fcb7adde0eaf7 |
| docs/src/content/docs/architecture/terminal-client.mdx | c577b4cbf75b61c6d72adbf1c2d95515209b8b29 | sha256:06ebfaeaf3c53f8d32a437171d78cc7a3d708aef17b77ddcbd18ecc2134c137b |
| docs/src/content/docs/guides/client.md | 215d9454e5234127f948b89d675bcd4cd3ec464e | sha256:025eb3fe7f531b17a8cc0bc7487f93b45400a9b4d0b5ce69b33ec4abcefd8143 |
| openspec/changes/input-history/.openspec.yaml | 2761d35ba5e378b427bd8e159064aa06d5ce5abe |  |
| openspec/changes/input-history/clarify.md | 3b3b6de45ab0fbe82b8c8f1c470aaf104e981277 |  |
| openspec/changes/input-history/design.md | 740f441239d42157b6fbd520863830bfa172621a |  |
| openspec/changes/input-history/explore.md | c277dfc5e979a2236392ce0ea881291956b6bac9 |  |
| openspec/changes/input-history/proposal.md | f78329207fdb9c3856c6603b0362a66dcc554c12 |  |
| openspec/changes/input-history/specs/client-model/spec.md | 243c1cc1b121ca57cbdfdb249fca5fe304bdf87c |  |
| openspec/changes/input-history/specs/event-journal/spec.md | c969dd26f52febc6b1bcc9a8a4d0bf1a79ae981d |  |
| openspec/changes/input-history/specs/history-search/spec.md | 5aa41e4e0f1433f82526a0b3f4f25d693ac03757 |  |
| openspec/changes/input-history/specs/input-history/spec.md | 68b236fde6fa48f2aa9c17bcf04de9460a8e4070 |  |
| openspec/changes/input-history/specs/line-search/spec.md | 5ab8c0aba05ff90c9c35e9fd49994dbdc4d00dca |  |
| openspec/changes/input-history/tasks.md | sha256:0d6307d3af1e28e347667b9453da2b46609b78b7fad43c8bcd20c2b11c2494a5 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-19)

Verdict approve at head 5453d0f02c2e1ab29f75f3cffe0fd7c07ac23fcd.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
