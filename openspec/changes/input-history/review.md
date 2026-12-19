---
verdict: approve
phase: plan
reviewed_at: 2026-12-19T20:18:14+00:00
head: 37eb25112765c65309a1bf3353731172e16ec5f0
round: 3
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

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/input-history/spec.md","Requirement: A typed text of another client joins the history"],"A `typed` event that this client wrote SHALL NOT enter the history a second time."] | fixed | 00e4a7eb2167750183c5e89bd23c11cdc6c94203 | 1 |  |  | After a failed fill, the refill of D6 reads with a new bound the own typed event whose number already left the set of D4 when the stream gave it, so the own text enters the history a second time. |
| R-2 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/line-search/spec.md","Requirement: A line is a line of the game or a sent line"],"The call SHALL read the events of the kinds `line` from the game, `input` from the player, and `typed`, and no other event."] | fixed | 00e4a7eb2167750183c5e89bd23c11cdc6c94203 | 1 |  |  | A SearchLines request with LINE_KIND_TYPED and a query with a word of 3 characters or more finds no typed text in the file journal, because that query reads only line_index, and index_line writes no entry for a typed event. The memory journal scans the events and finds it, and every planned test uses an empty query. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/input-history/spec.md","Requirement: The core fills the history from the journal"],"the core SHALL read the `typed` events of that world through `SearchLines`, up to the last event that it read, newest first."] | fixed | 00e4a7eb2167750183c5e89bd23c11cdc6c94203 | 1 |  |  | At a start or a Reset the core asks for the list while the replay of the journal still runs. The bound of a fill is the last event read, so the list answer can come early with a low bound. The Sent fallback then reads only the sent lines below that bound, and the input events of the replay never join. A world whose typed events are all above the bound also gets sent lines. No planned test gives the list before the replay. |
| R-4 | 1 | 1 | blocker | in-change | wrong-behaviour | ["path","crates/mu-tui/src/text.rs",15] | fixed | 00e4a7eb2167750183c5e89bd23c11cdc6c94203 | 1 |  |  | The editor keeps a tab from a paste, but RecordTyped refuses each control character other than LF. A text with a tab is therefore never written to the journal, with no warning, and it is gone from the history after the next start. D1 relies on the editor holding no other control character, which is false. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The fill is one more user of the call slot of the search"],"`SearchKinds` gets the internal variant `Typed`, which no key of the search view reaches."] | fixed | 00e4a7eb2167750183c5e89bd23c11cdc6c94203 | 1 |  |  | D5 calls SearchKinds::Typed an internal variant, but SearchKinds is a public enum of the edge of the core that the terminal client matches exhaustively, so each client can pass it to the search and the search view must handle it. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The fill is one more user of the call slot of the search"],"They need no new call and no new state machine of calls."] | fixed | 00e4a7eb2167750183c5e89bd23c11cdc6c94203 | 1 |  |  | D5 says the fill needs no new state machine of calls, but the failure path of the call slot clears every waiting request and gives the reason to the search, so a failed search drops a waiting fill step for good and a failed fill step shows as a search failure. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D1: The kind `typed` and the call `RecordTyped`"],"The new variant `Command::Typed { world, text }` of `crates/mu-core/src/command.rs` follows `Command::Echo`"] | fixed | 00e4a7eb2167750183c5e89bd23c11cdc6c94203 | 1 |  | scope? deviates-design 0.85; severity? blocker 0.63 | D1 records the typed event through the session as Command::Echo is recorded, and that path masks the password of the world in each event, so a typed text that holds that password is not kept as typed, while the proposal and the guide of D11 say it is. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: When a fill starts, and its bound"],"so that the next `Resumed` or `Reset` queues its fill again with a new bound (C6)"] | fixed | 00e4a7eb2167750183c5e89bd23c11cdc6c94203 | 1 |  |  | After a failed fill, the retry reads up to a new bound. That read includes texts that the history already holds. An own text whose stream event already left the own set enters a second time, and so does a text of another client that arrived while the failed fill was queued or running. The property test of I1 has no failed step and no retry. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The own events of a client"],"A Reset clears the set, the count and the held items."] | fixed | 00e4a7eb2167750183c5e89bd23c11cdc6c94203 | 1 |  | severity? blocker 0.62 | A Reset clears the own set and the count of open RecordTyped calls, but the answer of a call that was open at the Reset still comes. The answer names no journal. Its decrement can underflow the count, and its number can drop the typed event of another client that has the same number in the new journal. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The fill is one more user of the call slot of the search"],"A Reset of `Searches::journal` drops the fill and its queue."] | fixed | 00e4a7eb2167750183c5e89bd23c11cdc6c94203 | 1 |  |  | D5 drops the fill at a Reset through Searches::journal, which closes only when the journal id changes. The client gives a Reset with the same journal id when the server's last_seq is below its cursor. A fill that runs then is not dropped. Its answer prepends into the cleared history, and the new fill prepends again. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/input-history/spec.md","Scenario: A carriage return"],"a client calls `RecordTyped` for `alpha/aria` with `one`, CR and `two`"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/677; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | Only CR tests the control-character rule of RecordTyped. A check for CR alone would pass task 1.3. No test covers NUL, ESC, DEL or a C1 character, and the size tests do not tell bytes from characters. |
| R-12 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-server/src/service.rs",782] | fixed | 00e4a7eb2167750183c5e89bd23c11cdc6c94203 | 1 |  |  | The IC guard of the SearchLines handler refuses only the sent kind, and then replaces the kinds with the game kind. If task 1.3 maps LINE_KIND_TYPED and leaves the guard as it is, a request with ic and only LINE_KIND_TYPED succeeds and gets game lines. No planned test sends ic with the typed kind. |
| R-13 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/input-history/spec.md","Scenario: A client command"],"the journal holds a `typed` event `/search dragon` for `alpha/aria` and no `input` event for it"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/677; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | The THEN of 'A client command' also says that no input event is written. The task 3.1 tests assert only the RecordTyped effects, so a core that both records and sends `/search dragon` passes. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D11: The documentation and the model"],"`docs/src/content/docs/architecture/server-and-clients.mdx` gets the row `RecordTyped` in the table of the calls"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/677; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  | severity? should-fix 0.77 | D11 and task 1.4 put RecordTyped into the table of the calls of server-and-clients.mdx, but that page has only the table of the configuration calls, so the row would call RecordTyped a configuration call. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D7: The history keeps an open walk"],"`prepend(texts)` puts texts before the oldest entry, drops the oldest ones past 1000"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/677; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  | severity? should-fix 0.74 | pap-6: A text sent before the fill lands that equals the newest text of the fill gives two equal entries side by side, because prepend of D7 checks no repeat against the oldest entry that the history holds; no scenario and no line of Not covered names this.; ped-10: prepend does not compare the newest text of the fill with the oldest entry. If the user sends `look` before the fill ends, and the newest typed text of the journal is also `look`, the history holds `look` twice in a row, which a push never leaves. The same happens with a text of another client that arrives during the fill. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/input-history/.openspec.yaml | 2761d35ba5e378b427bd8e159064aa06d5ce5abe |  |
| openspec/changes/input-history/clarify.md | 3b3b6de45ab0fbe82b8c8f1c470aaf104e981277 |  |
| openspec/changes/input-history/design.md | 51b27ccd393ad905b2b172a706979dbf21b4545f |  |
| openspec/changes/input-history/explore.md | c277dfc5e979a2236392ce0ea881291956b6bac9 |  |
| openspec/changes/input-history/proposal.md | 7d5713c6460b27292d7c760cc5ee925d286218c6 |  |
| openspec/changes/input-history/specs/client-model/spec.md | 243c1cc1b121ca57cbdfdb249fca5fe304bdf87c |  |
| openspec/changes/input-history/specs/event-journal/spec.md | c969dd26f52febc6b1bcc9a8a4d0bf1a79ae981d |  |
| openspec/changes/input-history/specs/history-search/spec.md | 5aa41e4e0f1433f82526a0b3f4f25d693ac03757 |  |
| openspec/changes/input-history/specs/input-history/spec.md | e032cc643ea5c69e58011e7317005ece3117d368 |  |
| openspec/changes/input-history/specs/line-search/spec.md | 5ab8c0aba05ff90c9c35e9fd49994dbdc4d00dca |  |
| openspec/changes/input-history/tasks.md | sha256:7f52a3e31ffaaec3886c853bee92ea289565da36b0e5f10ff599a6242830ccc1 |  |
