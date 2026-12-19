---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-19T19:58:20+00:00
head: 39a2751bfe8e0bebfac041eed969bc474356e2ba
round: 1
next_id: 16
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| The input history is filled and working after a fresh client connect | goal | The core records each typed text; RecordTyped writes a typed event; The core fills the history from the journal; The fill keeps the rules of the history |
| The input history is filled and working after a world reconnect | goal | RecordTyped writes a typed event; A resume needs no fill; A typed text of another client joins the history |
| The input history is filled and working after a server restart | goal | A resume needs no fill; A new journal fills the history again; A failed fill gives a warning and runs again |
| The input history is filled and working after a client restart | goal | The core fills the history from the journal; A journal with no typed text fills from the sent lines |
| The input history is filled and working after a client re-attach | goal | The core fills the history from the journal |
| Up, Down, Ctrl+R, Ctrl+P and Ctrl+N work on the filled history | goal | A new entry keeps an open walk; The search follows its world; Each other change names its parts; The fill waits behind a search |
| The journal gets a new kind of event, `typed`: a text that the player sent or ran as a client command, exactly as the editor of a client held it. Its source is the player. The game never gets it. | what-changes | RecordTyped writes a typed event; Each event names its source; A typed text shows in no pane |
| The API gets the call `RecordTyped`. It writes a `typed` event for a world and gives its sequence number. The world can be disconnected. In the scope table of #296 the call is `play`, like `Send`. | what-changes | RecordTyped writes a typed event; RecordTyped refuses a bad request |
| `SearchLines` gets the kind of line `LINE_KIND_TYPED`. A request that names no kind gets the lines of the game and the sent lines, as before. | what-changes | A line is a line of the game or a sent line |
| The client core calls `RecordTyped` for each text that it adds to the history of a world through a send or a client command. | what-changes | The core records each typed text |
| The client core fills the history of a world from the `typed` events of the journal, through `SearchLines`. The fill runs at three times. | what-changes | The core fills the history from the journal; The fill keeps the rules of the history; A new journal fills the history again; A failed fill gives a warning and runs again; The fill waits behind a search |
| A `typed` event of another client joins the history of a running client as the newest entry. A reconnect of a world and a restart of the server resume the event stream on the same journal, so no fill runs. | what-changes | A typed text of another client joins the history; A new entry keeps an open walk; A resume needs no fill; A typed text shows in no pane |
| A journal from before this change has no `typed` event. For a world with none, the fill reads the sent lines once and converts each one back to the form of the editor. | what-changes | A journal with no typed text fills from the sent lines |
| The core gives a change that names the history, so a client can read the history again. The history search of the terminal client reads it again while it is open. | what-changes | Each other change names its parts; The search follows its world |
| The guide of the client and the architecture pages say that the server keeps the history. | what-changes | task 1.4; task 5.3 |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | After a failed fill, the refill of D6 reads with a new bound the own typed event whose number already left the set of D4 when the stream gave it, so the own text enters the history a second time. | specs/input-history/spec.md > Requirement: A typed text of another client joins the history — "A `typed` event that this client wrote SHALL NOT enter the history a second time." | In D4 keep each own number in the set until a Reset, and in D6 add the number of each live typed event that joined to that set, so a refill skips both. Add a failed fill and a refill to the steps of own_events_enter_once. |  |  | unmet-requirement |
| R-2 | plan-edges | blocker | in-change | A SearchLines request with LINE_KIND_TYPED and a query with a word of 3 characters or more finds no typed text in the file journal, because that query reads only line_index, and index_line writes no entry for a typed event. The memory journal scans the events and finds it, and every planned test uses an empty query. | specs/line-search/spec.md > Requirement: A line is a line of the game or a sent line — "The call SHALL read the events of the kinds `line` from the game, `input` from the player, and `typed`, and no other eve" | In task 1.2, let the search of the file journal read in steps instead of the index when its kinds hold typed. Do not add typed to index_line, because that needs a new format and D2 says no migration. Or refuse a query with LINE_KIND_TYPED and say so in the requirement. Add the contract test `a_search_for_typed_texts_with_a_query` to crates/mu-core/src/journal/contract.rs for both journals, with the query `waves` and the typed text `//me waves`. |  |  | wrong-behaviour |
| R-3 | plan-edges | blocker | in-change | At a start or a Reset the core asks for the list while the replay of the journal still runs. The bound of a fill is the last event read, so the list answer can come early with a low bound. The Sent fallback then reads only the sent lines below that bound, and the input events of the replay never join. A world whose typed events are all above the bound also gets sent lines. No planned test gives the list before the replay. | specs/input-history/spec.md > Requirement: The core fills the history from the journal — "the core SHALL read the `typed` events of that world through `SearchLines`, up to the last event that it read, newest fi" | In D6 and the requirement, make the bound of a fill after a start or a Reset the greater of the `last_seq` of the Reset and the last event read. In crates/mu-model/tests/fill.rs, add a test with the list answer before any replayed event for `a_line_break_comes_back` and `a_world_with_a_typed_text_reads_no_sent_line`. Note that `a_journal_from_before_the_change` of task 5.2 races the list against the replay as planned. |  |  | unmet-requirement |
| R-4 | plan-edges | blocker | in-change | The editor keeps a tab from a paste, but RecordTyped refuses each control character other than LF. A text with a tab is therefore never written to the journal, with no warning, and it is gone from the history after the next start. D1 relies on the editor holding no other control character, which is false. | crates/mu-tui/src/text.rs:15 — "'\\n' \| '\\t' => out.push(c)," | Let RecordTyped accept a tab. It refuses only a control character other than LF and tab. Change the requirement and D1 to match, and add the scenario and test `a_tab_is_kept` to crates/mu-cli/tests/typed.rs, which records `a`, a tab and `b` and reads it back with LINE_KIND_TYPED. |  |  | wrong-behaviour |
| R-5 | plan-approach | should-fix | in-change | D5 calls SearchKinds::Typed an internal variant, but SearchKinds is a public enum of the edge of the core that the terminal client matches exhaustively, so each client can pass it to the search and the search view must handle it. | design.md > D5: The fill is one more user of the call slot of the search — "`SearchKinds` gets the internal variant `Typed`, which no key of the search view reaches." | Keep the kind of the fill out of the public SearchKinds: give the fill request its own private kind in state/fill.rs or calls.rs that maps to LINE_KIND_TYPED, and change D5 and task 4.1 to say so. |  |  | wrong-behaviour |
| R-6 | plan-approach | should-fix | in-change | D5 says the fill needs no new state machine of calls, but the failure path of the call slot clears every waiting request and gives the reason to the search, so a failed search drops a waiting fill step for good and a failed fill step shows as a search failure. | design.md > D5: The fill is one more user of the call slot of the search — "They need no new call and no new state machine of calls." | State in D5 that Searches::answered routes a failed call by its target: a failed search keeps the wait of Target::Fill, and a failed fill step goes to the warning of D6 and not to the failure of the search. Add a test of a search that fails during a fill to task 4.1. |  |  | wrong-behaviour |
| R-7 | plan-approach | should-fix | in-change | D1 records the typed event through the session as Command::Echo is recorded, and that path masks the password of the world in each event, so a typed text that holds that password is not kept as typed, while the proposal and the guide of D11 say it is. | design.md > D1: The kind `typed` and the call `RecordTyped` — "The new variant `Command::Typed { world, text }` of `crates/mu-core/src/command.rs` follows `Command::Echo`" | Record in D1 that the session masks the password of the world in the typed text as in each event, and let D11 and task 5.3 say that the history gives that password masked. Or state that Command::Typed skips the mask, with the reason. |  | scope? deviates-design 0.85; severity? blocker 0.63 | wrong-behaviour |
| R-8 | plan-edges | should-fix | in-change | After a failed fill, the retry reads up to a new bound. That read includes texts that the history already holds. An own text whose stream event already left the own set enters a second time, and so does a text of another client that arrived while the failed fill was queued or running. The property test of I1 has no failed step and no retry. | design.md > D6: When a fill starts, and its bound — "so that the next `Resumed` or `Reset` queues its fill again with a new bound (C6)" | Retry with the first bound, and keep joining live typed events above it while the retry waits. Or skip in the refill each number that the history already took. Add a failed fill step to `own_events_enter_once`. Assert in `the_fill_runs_again_after_a_resume` that the history holds `two` one time after the retry ends, with the typed event of `two` given by the stream before the resume. |  |  | wrong-behaviour |
| R-9 | plan-edges | should-fix | in-change | A Reset clears the own set and the count of open RecordTyped calls, but the answer of a call that was open at the Reset still comes. The answer names no journal. Its decrement can underflow the count, and its number can drop the typed event of another client that has the same number in the new journal. | design.md > D4: The own events of a client — "A Reset clears the set, the count and the held items." | Give RecordTypedResponse a journal_id, as SearchLinesResponse has, or tag each call with the Reset count at its start. Ignore an answer of another journal or of an earlier Reset in D4. In `own_events_enter_once`, generate a Reset between a send and its answer, with another client's typed event at the same number in the new journal. |  | severity? blocker 0.62 | wrong-behaviour |
| R-10 | plan-edges | should-fix | in-change | D5 drops the fill at a Reset through Searches::journal, which closes only when the journal id changes. The client gives a Reset with the same journal id when the server's last_seq is below its cursor. A fill that runs then is not dropped. Its answer prepends into the cleared history, and the new fill prepends again. | design.md > D5: The fill is one more user of the call slot of the search — "A Reset of `Searches::journal` drops the fill and its queue." | Drop the fill, its queue and its open call at each Reset in D5, whatever the journal id. Add `a_reset_to_the_same_journal_during_a_fill` to crates/mu-model/tests/fill.rs. In it, the stream gives a Reset with the same journal id while a fill call runs, and the old answer comes after. Assert that the history holds each text one time. |  |  | wrong-behaviour |
| R-11 | plan-edges | should-fix | in-change | Only CR tests the control-character rule of RecordTyped. A check for CR alone would pass task 1.3. No test covers NUL, ESC, DEL or a C1 character, and the size tests do not tell bytes from characters. | specs/input-history/spec.md > Scenario: A carriage return — "a client calls `RecordTyped` for `alpha/aria` with `one`, CR and `two`" | Add `each_other_control_character_is_refused` to crates/mu-cli/tests/typed.rs, over U+0000, U+001B, U+007F and U+0085, each refused with invalid_argument and with no new event. Also add a text of 65,537 bytes made of 2-byte characters, which has fewer than 65,536 characters and is refused. |  |  | false-test |
| R-12 | plan-edges | should-fix | in-change | The IC guard of the SearchLines handler refuses only the sent kind, and then replaces the kinds with the game kind. If task 1.3 maps LINE_KIND_TYPED and leaves the guard as it is, a request with ic and only LINE_KIND_TYPED succeeds and gets game lines. No planned test sends ic with the typed kind. | crates/mu-server/src/service.rs:782 — "if kinds.sent && !request.kinds.is_empty() {" | Refuse ic with any kind other than LINE_KIND_GAME in the handler. In crates/mu-cli/tests/search.rs, extend `the_kinds_with_the_field` with [LINE_KIND_TYPED] and [LINE_KIND_GAME, LINE_KIND_TYPED], each expected to fail with invalid_argument. |  |  | wrong-behaviour |
| R-13 | plan-edges | should-fix | in-change | The THEN of 'A client command' also says that no input event is written. The task 3.1 tests assert only the RecordTyped effects, so a core that both records and sends `/search dragon` passes. | specs/input-history/spec.md > Scenario: A client command — "the journal holds a `typed` event `/search dragon` for `alpha/aria` and no `input` event for it" | In `a_client_command` of crates/mu-model/tests/fill.rs, assert that the core gives no Effect::Send. In `a_sent_text_with_an_escaped_slash`, assert that the Send effect holds `/me waves`. |  |  | false-test |
| R-14 | plan-approach | suggestion | in-change | D11 and task 1.4 put RecordTyped into the table of the calls of server-and-clients.mdx, but that page has only the table of the configuration calls, so the row would call RecordTyped a configuration call. | design.md > D11: The documentation and the model — "`docs/src/content/docs/architecture/server-and-clients.mdx` gets the row `RecordTyped` in the table of the calls" | Name in D11 and task 1.4 a paragraph of the part The search of the journal, or a new part, for RecordTyped instead of the table of the configuration calls. |  | severity? should-fix 0.77 |  |
| R-15 | plan-approach,plan-edges | suggestion | in-change | pap-6: A text sent before the fill lands that equals the newest text of the fill gives two equal entries side by side, because prepend of D7 checks no repeat against the oldest entry that the history holds; no scenario and no line of Not covered names this.; ped-10: prepend does not compare the newest text of the fill with the oldest entry. If the user sends `look` before the fill ends, and the newest typed text of the journal is also `look`, the history holds `look` twice in a row, which a push never leaves. The same happens with a text of another client that arrives during the fill. | design.md > D7: The history keeps an open walk — "`prepend(texts)` puts texts before the oldest entry, drops the oldest ones past 1000" | pap-6: Let prepend drop its newest text when it equals the oldest entry, or list the case under Not covered.; ped-10: Decide the seam in D7. Either drop the newest text of the fill when it equals the oldest entry, keeping the walk place right, or list the case under Not covered. Add `prepend_at_a_repeat_seam` to crates/mu-model/tests/history.rs. |  | severity? should-fix 0.74 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 39a2751bfe8e0bebfac041eed969bc474356e2ba | ef7f579acbe92a75c195f07c69d085cece5f6303b112784565bcb971e29e6a9a | f5d50e362903 | changes-requested | 15 | 0 | 0 | 0 |  |

## Judge

judge: 30 questions, 0.002 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: The term re-attach of the goal names no part of the repository. The plan treats it as a start of the client, which the fill at a start covers.
- plan-approach: The mid-run envelope was not written separately; this final envelope replaces the first partial one.
- plan-edges: I1: A text that this client recorded, and a typed event of another client, each enter the history one time \| enforced at crates/mu-model/src/state/fill.rs (D4, D6) \| boundary test own_events_enter_once. It lacks a failed fill and a Reset between a send and its answer (ped-3, ped-4).
- plan-edges: I2: The texts of a fill equal the texts that pushes in journal order leave \| enforced at crates/mu-model/src/state/fill.rs \| boundary test a_fill_equals_the_pushes, which includes empty texts and pages of up to 200
- plan-edges: I3: An open walk stays on its entry through prepend and arrive \| enforced at crates/mu-model/src/history.rs \| boundary test a_walk_keeps_its_entry and arrive_at_the_limit_moves_the_walk
- plan-edges: I4: A history holds at most 1000 entries \| enforced at crates/mu-model/src/history.rs and fill.rs \| boundary test more_than_1000_texts, with 1001, which is one past the limit
- plan-edges: I5: A typed event never becomes a line of a pane \| enforced at crates/mu-model/src/server.rs on_event \| boundary test a_typed_text_of_another_client
- plan-edges: I6: A SearchLines request with no kind gives no typed event \| enforced at LineKinds of crates/mu-core/src/journal.rs \| boundary test no_kind_gives_no_typed_text and the contract tests of 1.2
- plan-edges: I7: RecordTyped refuses an empty text, more than 65,536 bytes, and a control character other than LF \| enforced at the handler in crates/mu-server/src/service.rs \| boundary test an_empty_text, a_text_at_the_size_limit (65,536 and 65,537) and a_carriage_return. Only CR tests the control set (ped-6, ped-7).
- plan-edges: I8: A refused RecordTyped writes no event \| enforced at the checks of the handler before Portal::submit \| boundary test an_empty_text only. The other refusal scenarios do not assert that no event was written.
- plan-edges: I9: A typed search applies the query rules \| enforced at none on the index path of crates/mu-core/src/journal/file.rs \| boundary test none (ped-1)
- plan-edges: I10: A request with ic names no kind other than game \| enforced at crates/mu-server/src/service.rs:782 \| boundary test the_kinds_with_the_field, which has no typed kind (ped-8)
- plan-edges: I11: Each event kind round-trips through its name \| enforced at EventKind::ALL and from_name in crates/mu-core/src/event.rs, where the test at line 233 checks ALL against the variants \| boundary test each_kind_has_a_name, extended in 1.1
- plan-edges: I12: The journal file takes the kind name typed with no migration \| enforced at the schema, where crates/mu-core/src/journal/migrate.rs:40 has kind TEXT NOT NULL and no CHECK \| boundary test a_journal_from_before_the_change
- plan-edges: I13: A world with a typed event gets no sent line \| enforced at the phase switch in fill.rs \| boundary test a_world_with_a_typed_text_reads_no_sent_line, which holds only in the rig order (ped-2)
- plan-edges: No enforcement point is a standalone script. Each one is Rust code that only the test suite runs, so no probe ran.
- plan-edges: Past 10 findings: a property-candidate for the round trip of the Sent fallback. For any editor text T without the line break of the world, fill_from_sent(send(T)) == T, with proptest by the pattern of crates/mu-model/tests/changes.rs. One known exception is a text whose first line starts with `//` that is sent each line on its own: it comes back with three slashes.
- plan-fit: Each Reuse row names the closest pattern: Command::Echo, Portal::submit, the Send handler, SearchLines and the Searches call slot.
- plan-fit: The private fn line in crates/mu-model/src/state/search.rs must become pub(super) for fill.rs. The design already names it as reused.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/input-history/spec.md","Requirement: A typed text of another client joins the history"],"A `typed` event that this client wrote SHALL NOT enter the history a second time."] |  |  |  |  |  | After a failed fill, the refill of D6 reads with a new bound the own typed event whose number already left the set of D4 when the stream gave it, so the own text enters the history a second time. |
| R-2 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/line-search/spec.md","Requirement: A line is a line of the game or a sent line"],"The call SHALL read the events of the kinds `line` from the game, `input` from the player, and `typed`, and no other event."] |  |  |  |  |  | A SearchLines request with LINE_KIND_TYPED and a query with a word of 3 characters or more finds no typed text in the file journal, because that query reads only line_index, and index_line writes no entry for a typed event. The memory journal scans the events and finds it, and every planned test uses an empty query. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/input-history/spec.md","Requirement: The core fills the history from the journal"],"the core SHALL read the `typed` events of that world through `SearchLines`, up to the last event that it read, newest first."] |  |  |  |  |  | At a start or a Reset the core asks for the list while the replay of the journal still runs. The bound of a fill is the last event read, so the list answer can come early with a low bound. The Sent fallback then reads only the sent lines below that bound, and the input events of the replay never join. A world whose typed events are all above the bound also gets sent lines. No planned test gives the list before the replay. |
| R-4 | 1 | 1 | blocker | in-change | wrong-behaviour | ["path","crates/mu-tui/src/text.rs",15] |  |  |  |  |  | The editor keeps a tab from a paste, but RecordTyped refuses each control character other than LF. A text with a tab is therefore never written to the journal, with no warning, and it is gone from the history after the next start. D1 relies on the editor holding no other control character, which is false. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The fill is one more user of the call slot of the search"],"`SearchKinds` gets the internal variant `Typed`, which no key of the search view reaches."] |  |  |  |  |  | D5 calls SearchKinds::Typed an internal variant, but SearchKinds is a public enum of the edge of the core that the terminal client matches exhaustively, so each client can pass it to the search and the search view must handle it. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The fill is one more user of the call slot of the search"],"They need no new call and no new state machine of calls."] |  |  |  |  |  | D5 says the fill needs no new state machine of calls, but the failure path of the call slot clears every waiting request and gives the reason to the search, so a failed search drops a waiting fill step for good and a failed fill step shows as a search failure. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D1: The kind `typed` and the call `RecordTyped`"],"The new variant `Command::Typed { world, text }` of `crates/mu-core/src/command.rs` follows `Command::Echo`"] |  |  |  |  | scope? deviates-design 0.85; severity? blocker 0.63 | D1 records the typed event through the session as Command::Echo is recorded, and that path masks the password of the world in each event, so a typed text that holds that password is not kept as typed, while the proposal and the guide of D11 say it is. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: When a fill starts, and its bound"],"so that the next `Resumed` or `Reset` queues its fill again with a new bound (C6)"] |  |  |  |  |  | After a failed fill, the retry reads up to a new bound. That read includes texts that the history already holds. An own text whose stream event already left the own set enters a second time, and so does a text of another client that arrived while the failed fill was queued or running. The property test of I1 has no failed step and no retry. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The own events of a client"],"A Reset clears the set, the count and the held items."] |  |  |  |  | severity? blocker 0.62 | A Reset clears the own set and the count of open RecordTyped calls, but the answer of a call that was open at the Reset still comes. The answer names no journal. Its decrement can underflow the count, and its number can drop the typed event of another client that has the same number in the new journal. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The fill is one more user of the call slot of the search"],"A Reset of `Searches::journal` drops the fill and its queue."] |  |  |  |  |  | D5 drops the fill at a Reset through Searches::journal, which closes only when the journal id changes. The client gives a Reset with the same journal id when the server's last_seq is below its cursor. A fill that runs then is not dropped. Its answer prepends into the cleared history, and the new fill prepends again. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/input-history/spec.md","Scenario: A carriage return"],"a client calls `RecordTyped` for `alpha/aria` with `one`, CR and `two`"] |  |  |  |  |  | Only CR tests the control-character rule of RecordTyped. A check for CR alone would pass task 1.3. No test covers NUL, ESC, DEL or a C1 character, and the size tests do not tell bytes from characters. |
| R-12 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-server/src/service.rs",782] |  |  |  |  |  | The IC guard of the SearchLines handler refuses only the sent kind, and then replaces the kinds with the game kind. If task 1.3 maps LINE_KIND_TYPED and leaves the guard as it is, a request with ic and only LINE_KIND_TYPED succeeds and gets game lines. No planned test sends ic with the typed kind. |
| R-13 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/input-history/spec.md","Scenario: A client command"],"the journal holds a `typed` event `/search dragon` for `alpha/aria` and no `input` event for it"] |  |  |  |  |  | The THEN of 'A client command' also says that no input event is written. The task 3.1 tests assert only the RecordTyped effects, so a core that both records and sends `/search dragon` passes. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D11: The documentation and the model"],"`docs/src/content/docs/architecture/server-and-clients.mdx` gets the row `RecordTyped` in the table of the calls"] |  |  |  |  | severity? should-fix 0.77 | D11 and task 1.4 put RecordTyped into the table of the calls of server-and-clients.mdx, but that page has only the table of the configuration calls, so the row would call RecordTyped a configuration call. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D7: The history keeps an open walk"],"`prepend(texts)` puts texts before the oldest entry, drops the oldest ones past 1000"] |  |  |  |  | severity? should-fix 0.74 | pap-6: A text sent before the fill lands that equals the newest text of the fill gives two equal entries side by side, because prepend of D7 checks no repeat against the oldest entry that the history holds; no scenario and no line of Not covered names this.; ped-10: prepend does not compare the newest text of the fill with the oldest entry. If the user sends `look` before the fill ends, and the newest typed text of the journal is also `look`, the history holds `look` twice in a row, which a push never leaves. The same happens with a text of another client that arrives during the fill. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/input-history/.openspec.yaml | 2761d35ba5e378b427bd8e159064aa06d5ce5abe |  |
| openspec/changes/input-history/clarify.md | b3620f251a0064f996d73d9fbb4c7f0990196e9f |  |
| openspec/changes/input-history/design.md | b03cad6769eef0141a072fc6e2509d5647ee8d68 |  |
| openspec/changes/input-history/explore.md | c3ef5c9c613718767d68b33e98600ecb9ab803ae |  |
| openspec/changes/input-history/proposal.md | 57cf379a4cc0ec4cc4bd90c762f1f456a1a77ed4 |  |
| openspec/changes/input-history/specs/client-model/spec.md | 243c1cc1b121ca57cbdfdb249fca5fe304bdf87c |  |
| openspec/changes/input-history/specs/event-journal/spec.md | c969dd26f52febc6b1bcc9a8a4d0bf1a79ae981d |  |
| openspec/changes/input-history/specs/history-search/spec.md | 5aa41e4e0f1433f82526a0b3f4f25d693ac03757 |  |
| openspec/changes/input-history/specs/input-history/spec.md | 28c5f039576537bb072dba2657fe968b1eebdb94 |  |
| openspec/changes/input-history/specs/line-search/spec.md | c20ed03dc229684da70676d3a00362e1a09bd3bf |  |
| openspec/changes/input-history/tasks.md | sha256:98a782a72496e83c8e53231f84b744ee423429bbb12fbf629bae5a87c146264d |  |
