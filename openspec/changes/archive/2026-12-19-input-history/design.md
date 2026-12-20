# Design

## Context

See proposal.md for the reason. The record `explore.md` holds the facts F1 to F12 and the choices C1 to C16 that this design builds on.

The state of today:

- `History` in `crates/mu-model/src/history.rs` holds at most 1000 texts of one world, oldest first, and the walk with Up and Down. A push drops an empty text and a text equal to the newest entry, and it ends an open walk. Each change of the entries ends the walk.
- `record` and `take_back` in `crates/mu-model/src/state/session.rs` are the only code that adds to a history. `record` runs for a send (`crates/mu-model/src/texts.rs`) and for a client command (`crates/mu-model/src/commands.rs`).
- `Searches` in `crates/mu-model/src/state/search.rs` makes at most one call of `SearchLines` at a time for the search, the lines around a line and the find. A request that comes while a call runs waits in a queue. The function `line` of that file replaces the `line_break` of a world with LF in a sent line.
- `Subscribe` replays the journal from its oldest event after a Reset, and resumes on the same journal after a lost stream or a restart of the server (`crates/mu-client/src/events.rs`).
- The sends of one world go one at a time, and the answer of each send holds the sequence number of its event (`crates/mu-client/src/sends.rs`).
- `Command::Echo` of `crates/mu-core/src/command.rs` records a line of a world for the player and sends nothing to the game.
- The journal stores the kind of an event as a text name in the column `kind`, and the hash chain covers that name (`crates/mu-core/src/event.rs`, `crates/mu-core/src/journal/migrate.rs`).

## Goals / Non-Goals

**Goals:**

- One store, the journal, for the history of each world, for each client and each surface.
- The texts come back exactly as the editor held them.
- The terminal client draws the history, and the core holds each rule of it, so the later Mac app gets the same history through the same interface.

**Non-Goals:**

- A new store or a file on the client.
- A change of the format of the journal file.
- A history for each device or pane.

## Decisions

### D1: The kind `typed` and the call `RecordTyped`

`EventKind::Typed` in `crates/mu-core/src/event.rs` has the stored name `typed`. `Source::of` gives it the source of its origin, as for `input` and `echo`, so a `typed` event from a client has the source `player`. The new variant `Command::Typed { world, text }` of `crates/mu-core/src/command.rs` follows `Command::Echo`: the session of the world records the event with the stream `main` and sends nothing to the game. It runs no hook and needs no connection. `Command::name` gives `typed`, and no telemetry field holds the text.

The call `RecordTyped(RecordTypedRequest { world, text }) returns (RecordTypedResponse { seq })` goes into `crates/mu-proto/proto/mu/v1/portal.proto`, beside `Send`. Its handler in `crates/mu-server/src/service.rs` checks the text, submits the command with the origin `Player` through `Portal::submit` of `crates/mu-core/src/portal.rs`, and answers with the number. The checks: an unknown world is `not_found`, as `Send` does. An empty text, a text of more than 65,536 bytes and a text with a control character other than LF and tab are `invalid_argument`. The editor holds LF and a tab from a paste (`crates/mu-tui/src/text.rs`), and no other control character, and 65,536 bytes is far above a long pose.

The session records the event through the same path as each other event, so the mask that it puts on the stored password of the world in each event applies to a `typed` event as well. The change adds no mask and no filter of its own, and treats no typed text as a password.

`EVENT_KIND_TYPED` and `LINE_KIND_TYPED` get the next free numbers. `crates/mu-server/src/convert.rs` converts the kind both ways. The search of the journal in `crates/mu-core/src/journal.rs` gets the kind `typed` beside `game` and `sent`, and the handler of `SearchLines` maps `LINE_KIND_TYPED` to it. A request with no kind keeps the two old kinds, so the search view shows no typed text. A request with `ic` that names a kind other than `LINE_KIND_GAME` is `invalid_argument`, so `ic` never turns a request for typed texts into a request for game lines.

The file journal keeps no index entry for a `typed` event, because an entry would change the format of the file (D2). So the search of `crates/mu-core/src/journal/file.rs` reads in steps, and not through `line_index`, when the kinds of a request hold `typed`. A query then finds a typed text in both journals.

In the scope table of #296, `RecordTyped` writes the journal of a world, as `Send` does, so its scope is `play`.

Alternatives: a flag on `Send` that records only. It mixes a send and a record in one call, and a client command has no send. A separate store for the history on the server. The owner chose the journal as the one store.

### D2: No migration

The schema of the journal file, its `user_version` and its hash chain do not change. A `typed` event is one more row with one more value in the existing text column `kind`, and the column has no check of its values. A new build reads each row of an old file as before, so the rule of the page `contributing/stored-data` on migrations has nothing to migrate. An old build cannot read a file with a `typed` event, which the rule allows, because it promises no downgrade. A backup holds the kind name, and a restore into a new server takes it through `EventKind::from_name`. The test `a_journal_from_before_the_change` of task 5.2 opens a journal file that the code of today wrote, and fills from its sent lines.

### D3: The core records each typed text

`World::record` of `crates/mu-model/src/state/session.rs` gives back the text that it added, and the caller adds the effect `Effect::RecordTyped { world, text }` to the outbox. The draft that `record` pushes first gets no effect (C9), and neither do the texts of `take_back`. `crates/mu-model/src/calls.rs` runs the effect with `PortalClient::record_typed` of `crates/mu-client/src/client.rs`, and gives back `Input::Typed { world, result }` with the number or the reason. A failed record gives no notice (R4 of the record). The call has the deadline of the other unary calls.

### D4: The own events of a client

The core keeps for each world a set of taken numbers: the numbers of the `typed` events that this client wrote, from the answers of D3, and the numbers of the `typed` events of other clients that joined the history from the stream (D6). It also keeps the count of its `RecordTyped` calls that have no answer yet. An event of the kind `typed`, from the fill or from the stream, whose number is in the set is dropped. A number stays in the set until a Reset, so a fill that runs again after a failure adds no text a second time. While a call of a world has no answer, the core holds each `typed` event of the stream of that world, and the answer of a step of its fill, in order. When the last answer comes, the core takes the held items in order. A failed answer counts as an answer: it lowers the count of calls as a success does, and adds no number to the set. So if the server wrote the event of a failed call, that event joins the history later as a text of another client, and its text can show twice.

The core counts its Resets, and each `RecordTyped` call and each step of a fill carries the count of its start. A Reset clears the set, the count of calls and the held items. An answer that carries an earlier count changes nothing, so an answer that comes after a Reset cannot lower the count of calls below zero or drop an event of the new journal. This holds because each answer names the event of its own call, so no rule of text equality decides it.

### D5: The fill is one more user of the call slot of the search

`Searches` gets a fourth target, `Target::Fill`, and the state `Fill` in `crates/mu-model/src/state/fill.rs`. `Fill` holds a queue of worlds that wait, and for the world that runs: its bound, its phase (`Typed` or `Sent`), the texts that it kept, the text before them, and where the next call starts. `Searches::send_next` takes a request of the search, the lines around a line and the find before a step of the fill (C14). A step asks for `SearchLines` with the world, an empty query, the kind of its phase, `before` one more than its bound and then its `next`, and a limit of 200. A step goes out as the new effect `Effect::FillStep { world, kind, before, limit }` of `crates/mu-model/src/input.rs`, whose `kind` is the new public enum `FillKind { Typed, Sent }`. `crates/mu-model/src/calls.rs` maps `FillKind` to `LINE_KIND_TYPED` or `LINE_KIND_SENT`. The public `SearchKinds` does not change, so no client can ask the search view for typed texts.

The answer of a step keeps each text by the rules of the fill (C11): the read goes from newer to older, so a text equal to the one that the read kept last is dropped, and so is an empty text. This is the rule that pushes in journal order give, in both phases. The step stops at 1000 kept texts or at `next` equal to 0. In the phase `Typed`, a read that finds no `typed` event moves to the phase `Sent` and reads again from the bound (C16). An event that the taken set of D4 drops still counts as found, so a fill that runs again never reads sent lines for a world that has a `typed` event. The phase `Sent` converts each text with `line` of `crates/mu-model/src/state/search.rs` and then gives a text of one line that starts with `/` a second `/`.

When a fill ends, the state puts the texts into the history with `History::prepend`, and marks the part `History`. Each Reset drops the fill, its queue and its open call, whatever the journal id, and an answer of a step that carries an earlier count of Resets (D4) changes nothing. A world that leaves the list leaves the queue.

`Searches::answered` routes a failed call by its target. A failed call of the search, the lines around a line or the find keeps a waiting step of the fill. A failed step of the fill goes to the warning of D6, and the search shows no failure for it.

The fill and its read of the whole journal use the same call that the search view uses. They need no new call. The only change to the call slot is the routing of a failure by its target.

### D6: When a fill starts, and its bound

The core keeps the number of the last event that it read, and the `last_seq` of the last Reset, which is the end of its replay. After a start or a Reset, `World::learn` of `crates/mu-model/src/state/session.rs` notes the first list that gives a world, and the core then queues the fill of that world. Its bound is the greater of the two numbers, so a list that comes before the replay ends still gives a fill that reads the whole replay. A `typed` event of the stream for a world with a queued or running fill and a number above its bound joins the history at once (D7), and its number joins the taken set of D4. A `typed` event at or below the bound, or of a world whose fill did not start, changes nothing, because its fill reads it. A resume starts no fill (C2). A failed step drops the fill of its world, shows the warning of the requirement if the stream is up, and notes the world, so that the next `Resumed` or `Reset` queues its fill again with a new bound (C6). While the stream is lost, a failed step shows no warning, because the loss has its own notice and the fill runs again after the resume. The taken set of D4 keeps that fill from adding a text that the history already holds.

### D7: The history keeps an open walk

`History` gets two methods. `prepend(texts)` puts texts before the oldest entry, drops the oldest ones past 1000, and moves the place of an open walk by the count that it added. `arrive(text)` adds a text as the newest entry by the rule of a push, but keeps an open walk. If the limit drops the oldest entry, the place of the walk moves down by one. If that entry was the entry of the walk, the walk moves to the new oldest entry, and its draft stays. `push` keeps its rule, so a send and a client command still end a walk. A Reset calls `History::clear`, which drops the entries and the walk, before the core adds the texts that the Reset gives back.

The place of the walk is the only state that names an entry, so each method that changes the entries moves it, and the invariant of `Walk` holds.

### D8: The change of the history, and the history search

`StatePart::History` in `crates/mu-model/src/edge.rs` names a change of the entries of a history from a fill or from another client. A send and a command give no such part, because the client caused them. A Reset that clears a history with entries names the history, so an open history search does not keep the texts of the old journal. The terminal client in `crates/mu-tui/src/model.rs` reads the history of the world in focus again on that part while the history search is open, with `Search::set_history` of `crates/mu-tui/src/history_search.rs`, which keeps the selected text. This is the same path that returned texts take today.

### D9: A typed text shows in no pane

`on_event` of `crates/mu-model/src/server.rs` gives a `typed` event to the history state of D4 and D6, and returns before each other step: no pane line, no unseen mark, no change of the names or times of the world, and no list of the worlds for a world that it did not hold. The load of the journal still counts the event, so a load ends at its last event.

### D10: The spans and the metrics

`RecordTyped` is a new entry point of the server. It gets the span of each call of the API, which the service makes with the name of the call, and the session of the world records the command as it records each other command, with `mu.command` equal to `typed`. The client makes the span of its call by the rule of the client spans. The fill is a series of calls of `SearchLines`, and each one has the span of that call with its count of examined lines. The history is a state in memory, and it gets no span and no metric. No span or log holds a typed text.

### D11: The documentation and the model

`docs/src/content/docs/guides/client.md` says in the part on the history search that the server keeps the typed texts of each world, that each client has the same history after a start, and that a text comes back as it was typed. `docs/src/content/docs/architecture/terminal-client.mdx` replaces the sentence that the history lives in the core of the client and not on the server, and says how the core fills it. `docs/src/content/docs/architecture/server-and-clients.mdx` gets the row `RecordTyped` in the table of the calls, and the kind `typed` in the paragraph on `SearchLines`.

The target architecture has no planned part for the history, and no part changes its state. `architecture/model.c4` already names the history in the description of `mu-model`, so it does not change.

### D12: What enforces each rule

| Rule | Enforced by |
|---|---|
| A send and a client command write a `typed` event with the text of the editor | The tests of task 3.1 and the end-to-end tests of task 5.2 |
| A draft, a returned text and a paced send write no `typed` event | The tests `a_command_with_no_world_in_focus`, `a_quote_is_no_typed_text` and `a_draft_writes_no_typed_text` of task 3.1 |
| `RecordTyped` writes one event and sends nothing to the game | The tests of task 1.3 |
| `RecordTyped` refuses a bad request and writes nothing | The tests of task 1.3 |
| A typed text with a tab is kept, and `ic` with a kind other than the game is refused | The tests `a_tab_is_kept` of task 1.3 and the extended `the_kinds_with_the_field` |
| A query finds a typed text in both journals | The contract test `a_search_for_typed_texts_with_a_query` of task 1.2 |
| A request of `SearchLines` with no kind gets no typed text | The test `no_kind_gives_no_typed_text`, and the contract tests of task 1.2 for both journals |
| A typed text shows in no pane | The test `a_typed_text_of_another_client` of task 3.2 |
| The fill keeps at most 1000 texts and the rule of no repeat | The tests of task 4.1, and the property test `a_fill_equals_the_pushes` |
| No text comes in twice, and no text of another client is lost | The tests of task 4.2, and the property test `own_events_enter_once` |
| An open walk stays on its entry | The tests of `crates/mu-model/tests/history.rs` of task 2.1, and the property test `a_walk_keeps_its_entry` |
| The fill waits behind a search | The test `a_search_during_a_fill` |
| The core holds the rules, and the terminal client only draws | The crate edges of `crates/mu-cli/tests/workspace_boundary.rs`, and review |
| A page under `docs/` names no issue, pull request or commit | Review alone |
| No span or log holds a typed text | Review alone |

## Risks / Trade-offs

- [A world with many lines of the game and no `typed` event reads its whole journal at each start, because a call examines at most 20,000 lines] → The fill runs behind each request of the search view (D5), one world at a time. The span of each call shows its count of examined lines. A world gets its first `typed` event with its first send after the change, and then the fill stops at 1000 texts.
- [A world with fewer than 1000 typed texts reads to its oldest event at each start] → The same cost as above. Each call stays within the limits of `SearchLines`.
- [The journal holds each sent text twice] → A typed text is short next to the lines of the game. The owner chose the original text (clarify Q4).
- [An older client of the same server shows a `typed` event as an unknown kind] → The server and its clients come from one release. Before 1.0 the API can change in a minor release.

## Migration Plan

No migration (D2). A rollback to a build before the change cannot open a journal with a `typed` event. The page `contributing/stored-data` allows that, because it promises no downgrade.

## Requirement map

| Requirement | Decision |
|---|---|
| The core records each typed text | D3 |
| RecordTyped writes a typed event | D1, D2 |
| RecordTyped refuses a bad request | D1 |
| A typed text shows in no pane | D9 |
| The core fills the history from the journal | D5, D6 |
| The fill keeps the rules of the history | D5 |
| A journal with no typed text fills from the sent lines | D5 |
| A typed text of another client joins the history | D4, D6, D7 |
| A new entry keeps an open walk | D7 |
| A resume needs no fill | D6 |
| A new journal fills the history again | D5, D6, D7 |
| A failed fill gives a warning and runs again | D6 |
| The fill waits behind a search | D5 |
| A line is a line of the game or a sent line | D1 |
| Each event names its source | D1 |
| Each other change names its parts | D8 |
| The search follows its world | D8 |

## Reuse

- The kind `typed` follows the kinds of `crates/mu-core/src/event.rs`, and its command follows `Command::Echo` of `crates/mu-core/src/command.rs`.
- The handler of `RecordTyped` follows the handler of `Send` in `crates/mu-server/src/service.rs`, through `Portal::submit` of `crates/mu-core/src/portal.rs`, with the conversion of `crates/mu-server/src/convert.rs`.
- The client call follows `PortalClient::send` and `PortalClient::search_lines` of `crates/mu-client/src/client.rs`.
- The fill uses the call slot, the queue and the conversion `line` of `crates/mu-model/src/state/search.rs`, with its state in `crates/mu-model/src/state/fill.rs` (new).
- The effect and its input follow `Effect::SearchLines` and `Input::Searched` of `crates/mu-model/src/input.rs` and `crates/mu-model/src/calls.rs`.
- The history methods extend `crates/mu-model/src/history.rs`, and its record extends `crates/mu-model/src/state/session.rs`.
- The history search reads the history again through `Search::set_history` of `crates/mu-tui/src/history_search.rs`, as `crates/mu-tui/src/model.rs` does for returned texts.
- The tests of the core follow the rig of `crates/mu-model/tests/support/mod.rs` and the file `crates/mu-model/tests/search.rs`, in `crates/mu-model/tests/fill.rs` (new). The tests of the call follow `crates/mu-cli/tests/search.rs`, in `crates/mu-cli/tests/typed.rs` (new). The end-to-end tests follow `crates/mu-cli/tests/client.rs`.

## Invariants

- I1: A text that this client recorded enters its history one time, and a `typed` event of another client enters it one time, in the order of the journal after the texts of the fill. Enforced: `crates/mu-model/src/state/fill.rs`. Test: the property test `own_events_enter_once` of `crates/mu-model/tests/fill.rs`.
- I2: The texts of a fill equal the texts that 1000 pushes of the same events in journal order leave. Enforced: `crates/mu-model/src/state/fill.rs`. Test: the property test `a_fill_equals_the_pushes` of `crates/mu-model/tests/fill.rs`.
- I3: The place of an open walk is the place of an entry, and `prepend` and `arrive` keep the walk on the same text unless the limit dropped it. Enforced: `crates/mu-model/src/history.rs`. Test: the property test `a_walk_keeps_its_entry` of `crates/mu-model/tests/history.rs`.
- I4: A history holds at most 1000 entries. Enforced: `crates/mu-model/src/history.rs`. Test: `more_than_1000_texts` and `a_walk_keeps_its_entry`.
- I5: A `typed` event never becomes a line of a pane. Enforced: `crates/mu-model/src/server.rs`. Test: `a_typed_text_of_another_client` of `crates/mu-model/tests/fill.rs`.
- I6: A request of `SearchLines` with no kind gives no `typed` event. Enforced: `crates/mu-core/src/journal.rs`. Test: `no_kind_gives_no_typed_text` of `crates/mu-cli/tests/search.rs`.

## Not covered

- A `typed` event that another client wrote, of a world whose fill failed, before the next resume or Reset. The next fill reads it, so it comes late and is not lost.
- A text that the history held before a Reset, from a client command that the server never recorded because `RecordTyped` failed. It is gone after the Reset, as after a restart.
- The order between a typed text and its sent line in the journal. The two calls run apart, and the history reads only the typed texts, so their order does not matter.
- A world that is renamed while the client runs. The renamed world is a new world for the client, and its fill reads the typed texts of the world under the new name, because the journal gives each event of the old name under the new one (spec world-rename). The history of the old name stays in the client until the next start.
- A typed text that is not sent yet. A later change (#378).
- A `RecordTyped` call that fails at the client after the server wrote its event, for example because the answer was lost. The client cannot tell that event from a text of another client, so its text can enter the history a second time.
- A text that a Reset with the same journal id gives back, whose `typed` event the journal already holds. The fill reads that event again, so the text can show twice. The client gives such a Reset only when the journal holds fewer events than the client read.
- An older client of a newer server. See Risks.
