# Design

## Context

See proposal.md for the motivation, and explore.md for the choices of the owner and the measurements. These facts of the code shape the approach:

- The trait `Journal` in `crates/mu-core/src/journal.rs` has two shipped implementations: `MemoryJournal` in the same file and `FileJournal` in `crates/mu-core/src/journal/file.rs`. The contract tests in `crates/mu-core/src/journal/contract.rs` run on both. The trait reads by number only: `read` and `read_world`.
- `FileJournal` holds one SQLite connection behind one mutex, with `locking_mode = EXCLUSIVE` and WAL. So a read holds back each record for its whole time.
- The format of a journal file is the count of its migrations. `crates/mu-core/src/journal/migrate.rs` holds them as `Migrations::new(vec![M::up(FORMAT_1), M::up_with_hook(FORMAT_2, rekey_rows)])`. A move writes `<file>.new`, checks its chain, and keeps the old file as `<file>.format-1`. The suffix is the constant `COPY_SUFFIX`.
- The journal never deletes an event from a file. No statement of `crates/mu-core/src` deletes a row of `events`.
- The text of a game line in the journal holds its color codes. `plain` in `crates/mu-core/src/rules.rs` gives the text as the screen shows it.
- An event of the kind `input` from the source `player` is a line that the player sent. The journal records each one already.
- The allowed edges between the crates give `mu-core` and `mu-model` one shared crate, `mu-config`. `mu-config` can use `unicode-segmentation`.
- `crates/mu-model/src/rank.rs` ranks a list in two tiers. The first tier is code of the project that reads graphemes. The second tier is `nucleo-matcher`, for texts of at most 256 bytes. The history search, the entry view and the completion call `rank_words`.
- The core gives each call to the server as an `Effect`, and gets its answer as an `Input`. A client asks for a picture, a change names the pictures, and the client takes the answer. `crates/mu-model/src/state/pictures.rs` holds that state.
- The bundled SQLite of `rusqlite` has FTS5. A trigram index cannot help a piece of fewer than 3 characters.
- No code of the terminal client shows a date or a time today. `jiff` is in `Cargo.lock` through another crate, and no crate of the workspace names it.

In this document, "the core" is `mu-model` inside one client. A "line" is an event of the kind `line` from the game or of the kind `input` from the player. A "piece" is the run of characters that one word of a search text takes in a text. "The index" is the table of D4. "The lines around a line" is the second view of the search view, which D8 names `Around` in the code.

## Goals / Non-Goals

**Goals:**

- One function decides each match of the product, on the server and in each client.
- A search never holds the lock of the journal for longer than one short step.
- The index holds no copy of a line, and a result is the event itself.
- The core holds the rules of the search, so the later Mac app gets them with no code of its own.
- The call serves the later input history and the later selection of lines with no change of its messages.

**Non-Goals:**

- A rank of the lines of the journal. They come in the order of the journal.
- A count of all matches.
- An index for a piece of 1 or 2 characters.
- A second copy of the plain text in the file.

## Decisions

### D1: One match function in `mu-config`

The new module `crates/mu-config/src/matching.rs` holds the rule of the capability `text-match`:

- `Query::new(text)` splits the search text at white space into words. If the text holds an uppercase letter, it sets `reads_case`.
- `Query::find(&self, text) -> Option<Places>` gives the place of each word, or `None`. A place counts graphemes, as the places of `rank_words` do today, so a client marks whole cells.
- `Query::pieces(&self)` gives the words in the fold of the index, for D4.
- `fold(text)` is the one fold of the module: `char::to_lowercase` for each character. `find` uses it for both sides, unless `reads_case` is set. D4 uses it for the text of the index and for the pieces.

`find` compares grapheme by grapheme, with `unicode-segmentation`. So a letter with an accent as a character of its own is one grapheme, and it does not match the letter alone. The module does no Unicode normalization, as `rank.rs` does none today.

A word takes the first place with the best start among its places that leave room for the later words. The start has three levels: the start of the text or after white space, after another character that is no letter and no digit, and the middle of a word. `start_score` of `rank.rs` has these levels today, and it moves into the module. "Leaves room" is a greedy check: each later word takes its first place after the word before it. The greedy check is exact, because the first place of a word leaves the most room for the next one.

The module has no dependency on SQLite, on the wire format or on a terminal.

Alternatives:

- `nucleo-matcher`. It matches the words in any order and as scattered letters, and `rank.rs` notes two defects of its substring match.
- The function in `mu-core`. `mu-model` cannot name `mu-core`.
- A regular expression that the code builds from the words. It needs an escape for each character, and it gives no rule for the start of a place.

### D2: The lists keep their rank on top of the match

`rank_words` in `crates/mu-model/src/rank.rs` keeps its signature. It calls `Query::find` for each text, and it ranks the texts that match as its first tier ranks today: an equal text, then a text that starts with the search text, then the others by the sum of the starts of their places. The second tier, `fuzzy`, `haystack`, `ranked_by` and `LONGEST_MATCH` go away. `add_tier` stays for the entry view, which ranks the names and then the names with their descriptions.

`nucleo-matcher` leaves `Cargo.toml`, `crates/mu-model/Cargo.toml`, the list of allowed crates in `crates/mu-cli/tests/workspace_boundary.rs`, and its license exception in `deny.toml`.

The callers do not change: `crates/mu-tui/src/history_search.rs`, `crates/mu-tui/src/entry_view.rs` and `crates/mu-model/src/matches.rs`.

Alternative: two rules, with the loose match for the short lists. The owner chose one rule (clarify.md, Q1).

### D3: The trait `Journal` gets `search`

```rust
fn search(&self, request: &SearchRequest) -> Result<SearchPage, JournalError>;

pub struct SearchRequest {
    pub world: Option<WorldId>,
    pub query: Query,
    pub kinds: LineKinds,   // game, sent, or both
    pub start: SearchStart, // Newest, Before(Seq) or After(Seq)
    pub limit: usize,
    pub step: usize,
}

pub struct SearchPage {
    pub events: Vec<Event>,
    pub next: Option<Seq>,
    pub reached: Option<Time>,
    pub examined: usize,
    pub indexed: bool,
}
```

A call examines at most `step` rows under one hold of the lock. If it has `limit` lines before that, it stops there. Each row that the journal read to decide counts as examined, also a row of another world or of another kind. If the call stopped at `step` or at `limit`, `next` is the number of the last row that it examined, also if no row is left after it. `next` is `None` only if the read ran out of rows first, so no extra read decides it. The server gives the step 20,000. A contract test gives a small step.

If `request.query.find(&plain(&event.text))` gives places, the line matches. `plain` and its sink `Plain` move from `crates/mu-core/src/rules.rs` to `crates/mu-config/src/ansi.rs`, beside `walk` and `SCREEN`. `mu-core` and `mu-model` both call that one function, so the server and the client match the same text.

`MemoryJournal` walks its events. `FileJournal` uses D4.

This is the seam of the change. The contract tests of `search` go into `crates/mu-core/src/journal/contract.rs`, and they run on `MemoryJournal` and on `FileJournal`, the two shipped implementations.

Alternative: a search in the server over `read_world`. It copies each event out of the journal to drop most of them, and it cannot use an index.

### D4: The index is a contentless FTS5 table in the journal file

The format 3 adds one table:

```sql
CREATE VIRTUAL TABLE line_index USING fts5(
    text,
    content = '',
    columnsize = 0,
    detail = none,
    tokenize = 'trigram case_sensitive 1'
);
```

The row id of an entry is the sequence number of its event. The entry is made from `fold(plain(text))` of a line. Other events get no entry. The table is contentless, so it stores only the index. A read of its text column gives NULL, and a statement on the table with no `MATCH` fails.

Three paths write an event into a journal file, and each one writes the entry in the same transaction:

- `append`, for a record.
- The restore of a backup, which writes each event of the backup.
- The migration to the format 3, which has no events to write and fills the index from the rows that exist.

One function, `index_line`, makes the entry, and the three paths call it.

If a word of the query has 3 characters or more after the fold, the search uses the index. For each such word, the journal takes its windows of 3 characters. It quotes each window, doubles each `"` inside, and joins the windows with `AND`. It takes at most 32 windows, to limit the cost of one statement. The limit guards no refusal: FTS5 took an expression of 1022 windows in a test with SQLite 3.49.1. Fewer windows give more candidates and never fewer, so the result does not change. The statement gives candidates in the order of the read, with no filter by world:

```sql
SELECT e.* FROM line_index i JOIN events e ON e.seq = i.rowid
WHERE line_index MATCH ?1 AND i.rowid < ?2
ORDER BY i.rowid DESC LIMIT ?3
```

A read with the start `After` uses the same statement in the other direction, with `i.rowid > ?2 ORDER BY i.rowid ASC`.

The journal then drops a candidate of another world or kind, and it decides each other one with `Query::find` on the plain text of the event. So the index only chooses what to read, and the match rule decides. A query in which no word has 3 characters reads the rows of `events` in steps, through the index `events_world` for one world and through the primary key for all worlds.

The hash chain does not cover the index. The index holds nothing that the events do not hold, and the migration can build it again.

The migration follows the four items of the page contributing/stored-data:

1. The migration: from the format 2 to the format 3. Each value of the format 2 stays as it is. The format 3 adds the index, which the migration fills from the events. A file of the format 1 runs both migrations in one move.
2. The library: `rusqlite_migration`, with `M::up_with_hook(FORMAT_3, fill_index)` as the third entry of the list in `crates/mu-core/src/journal/migrate.rs`.
3. The copy: `<file>.format-<n>`, where `<n>` is the format of the old file. `COPY_SUFFIX` becomes a function of that format. The move has two more ties to the format 1. It reads the chain of the old file with `Chain::V1`, and it writes its unfinished copy to `<file>.format-1.part`. Both take the format of the old file. A file of the format 1 has the chain `Chain::V1`. A file of the format 2 has the chain `Chain::V2`, and the format 3 keeps that chain, so the read of the new file does not change.
4. The test with old data: `crates/mu-cli/tests/fixtures/journal-format-2.db.hex` (new), a file with the same five events that the build of the commit before this change made, by the steps at the head of `crates/mu-cli/tests/journal_migration.rs`, beside `crates/mu-cli/tests/fixtures/journal-format-1.db.hex`. The tests of `crates/mu-cli/tests/journal_migration.rs` open both with the new build.

A backup holds only the events, so its format does not change.

The facts about FTS5 come from its documentation and from a test with Python and SQLite 3.49.1 (explore.md, A1 and A2). The build has another version of SQLite, so task 2.1 reads the documentation again, and the contract tests of D3 hold the behavior.

Alternatives:

- An FTS5 table with the content of `events.text`. The text holds color codes, so a color inside a word hides the word.
- No index. A rare text in 5 million lines takes about 5 seconds, and each second of it holds back the records.
- A second file for the index. Two files can get out of step, and a copy of the journal then needs both.
- `detail = full`. The measurement gave an index of 3 times the text, and no faster search for this use.

### D5: The call `SearchLines`

```proto
rpc SearchLines(SearchLinesRequest) returns (SearchLinesResponse);

enum LineKind {
  LINE_KIND_UNSPECIFIED = 0;
  LINE_KIND_GAME = 1;
  LINE_KIND_SENT = 2;
}

message SearchLinesRequest {
  string world = 1;             // empty: each world
  string query = 2;             // empty: each line
  repeated LineKind kinds = 3;  // none: both
  oneof start {
    uint64 before = 4;
    uint64 after = 5;
  }
  uint32 limit = 6;             // 0: 100
}

message SearchLinesResponse {
  string journal_id = 1;
  repeated Event events = 2;
  uint64 next = 3;              // 0: the read reached the end
  int64 reached_time_ms = 4;    // 0: no line examined
}
```

The handler in `crates/mu-server/src/service.rs` checks the request, runs `Journal::search` with `tokio::task::spawn_blocking`, and turns the events with the code of `crates/mu-server/src/convert.rs` that `Subscribe` uses. The helper `blocking` of `crates/mu-server/src/store/worlds.rs` is private to the store and gives the error of a write, so the handler does not use it. A task that fails gives the status `internal`. The refusals are `not_found` for a world that the server does not have, and `invalid_argument` for a query of more than 1024 bytes, a limit above 200, the kind `LINE_KIND_UNSPECIFIED`, or a number that the enum does not name. Proto3 lets a client send such a number, so the handler refuses each kind that is not one of the two named ones.

A failed search writes no message of SQLite and no text of the request into a span or a log line. The span gets the error code only, as `failed` in the same file records it.

`crates/mu-client/src/client.rs` gets `PortalClient::search_lines`, in the form of its other unary calls.

The call only reads, so its scope in the table of #296 is `read`. The messages give #165 what it needs: the sent lines of a world, from the newest one, with an empty query. They give #504 the number and the id of each line.

Alternative: a server stream that sends each match at the moment that the server finds it. The client then cannot stop a long search with a new text unless it cancels the stream, and each client needs that code. With a unary call, a client just does not ask again.

### D6: The core holds the search

The new file `crates/mu-model/src/state/search.rs` holds two states, in the form of `crates/mu-model/src/state/pictures.rs`:

- `Search`: the scope, the search text, the kinds, the lines, the next number, the time that the read reached, and whether a call runs.
- `Around`: the world, the chosen event, the lines, and the next number of each side.

The core interface in `crates/mu-model/src/core.rs` gets these calls: `search`, `search_more`, `search_page`, `search_close`, `around`, `around_more`, `around_page`, `around_close` and `take_search_failure`. Each one holds only owned values. `StatePart` in `crates/mu-model/src/edge.rs` gets `Search` and `Around`, as it has `Pictures`. A change of a search is a `Changed::Parts` that names the part, so `Changed` gets no variant. `Effect` in `crates/mu-model/src/input.rs` gets `SearchLines`, and `Input` gets its answer. `crates/mu-model/src/calls.rs` makes the call.

The two states share one slot for a call, so the core has at most one call of `SearchLines` out. A request that comes while a call runs waits. Each state has at most one request that waits, and a newer request of that state replaces it. A request of one state never replaces the request of the other state. When a call ends, the core sends the requests that wait, in the order in which they came:

- A newer search waits. The core drops the answer of the older search, and it sends the newer search.
- A request of the other state waits. The core keeps the answer of the call that ended. If the step of that call needs more lines, the step goes on after the requests that wait. So a search stays open and reads on beside the lines around a line, and the second call of the lines around a line is not lost when a search starts between the two.
- A request for more lines around a line comes while a read of those lines runs. The core reads that side after the read, unless the read holds that side already.
- The call failed. The core gives the reason one time and empties the slot, so the server gets no further call until the client asks again.

The limit of a call is the lower of two counts: 100 minus the lines that this step has, and 1000 minus the lines that the state holds.

The journal holds a sent text as it went to the game, so a text of two lines holds the line break of its world, such as `%r`. The core knows the line break of each world from the list of the worlds. In a line that the player sent, the core puts a line feed in place of each line break, and the search view shows a line feed as `⏎`. The matched characters come from the match rule on that text. A line of the game keeps its text.

A line of a search is made by the code that makes a line of a pane, in `crates/mu-model/src/convert.rs` and `crates/mu-model/src/text.rs`. The matched characters come from `Query::find` on the plain text of the line. The server used the same function on the same text, so the client marks what the server matched.

The search text, the selection and the scroll place stay in each client.

Alternative: the terminal client calls the server by itself. The Mac app then needs the same code a second time, and the rule of one call at a time has two copies.

### D7: The search view of the terminal client

The new file `crates/mu-tui/src/search_view.rs` holds the third kind of modal, beside `crates/mu-tui/src/entry_view.rs` and `crates/mu-tui/src/history_search.rs`. It holds the search text, the selection, the kinds, the scope, and which of the two lists shows. It draws what the core gives.

- The entries `search`, `search-kinds` and `search-worlds` go into `crates/mu-tui/src/registry.rs`. `search` takes an optional text, as `quiet` does. Their names also go into `ENTRY_NAMES` of `crates/mu-config/src/entries.rs`, which the configuration reads to accept a `[keys]` table: `search` with `plain`, for the context of the panes, and `search-kinds` and `search-worlds` with `modal`.
- The defaults go into `crates/mu-tui/src/keymap.rs`: Ctrl+F in the panes, Tab and Ctrl+A in the modal context.
- The search row and the paste use the code of the history search.
- The place of the box uses the code that places the history search, with no limit of 10 rows.
- The list of the lines around a line wraps each line with `crates/mu-tui/src/wrap.rs`, as a pane does.

The view gets the time zone as a value. At the start, `crates/mu-tui/src/run.rs` reads the zone of the system one time, with `jiff`. If the system gives none, the zone is UTC. A test gives a fixed offset. `jiff` goes into `crates/mu-tui/Cargo.toml` at the version 1, which `Cargo.lock` holds as 1.1.1, and into the list of allowed crates. Its license is MIT or Unlicense.

Alternatives:

- `chrono` or `time`. Both are in `Cargo.lock` too. `time` cannot read the zone of the system in a program with threads. `chrono` can read it. But with `chrono`, the zone of the system and a fixed offset are two types, so the view needs a type of its own to hold either one. With `jiff`, one type holds both. Task 5.1 reads the documentation of `jiff` for this.
- UTC in each row. The owner searches for "last Tuesday evening", and that is a local time.

### D8: The spans and the metrics

- The server makes the span `mu.v1.PortalService/SearchLines` by the rule for each call of the API. The handler adds `mu.search.examined`, `mu.search.matches` and `mu.search.indexed`. `call_span` in `crates/mu-server/src/service.rs` declares a fixed set of fields, and `tracing` drops a record of a field that the span did not declare. So `call_span` declares the three fields as empty, as it declares `mu.world`, and only the handler of `SearchLines` fills them. No field holds the query.
- `Journal::search` gets no span of its own. It runs inside the span of the call, and its counts are on that span.
- The record of an event is a hot path, so the entry of the index adds no span. `mu.journal.events` counts the records as before.
- The migration has the span `journal.migration` already, and it now carries the formats 2 and 3.
- The client makes the span of the kind client for the call by the rule of `crates/mu-client/src/telemetry.rs`. The core counts its changes by the rule of `crates/mu-model/src/telemetry.rs`. The change adds two parts of the state and no kind of change.
- No new metric. A search is an action of a user, and the span holds each number that a metric can hold.

### D9: The documentation and the model

- `docs/src/content/docs/guides/client.md`: a part on the search view, the new rows of the tables of the default keys, and the new match rule where the page explains Ctrl+R and the list of commands.
- `docs/src/content/docs/guides/first-run.md` and `docs/src/content/docs/decisions/input-editor.md`: the rows of Ctrl+R, and a row for Ctrl+F.
- `docs/src/content/docs/guides/journal-backup.md`: the name of the copy, `<file>.format-<n>`.
- `docs/src/content/docs/decisions/journal-storage.md`: the index, why it holds no text, and the measured cost of a record and of the move. The steps of the move that name the format 1 then name the format of the old file.
- `docs/src/content/docs/architecture/terminal-client.mdx`: the search view beside the history search.
- `docs/src/content/docs/architecture/server-and-clients.mdx`: a paragraph on `SearchLines` after the paragraph on `GetImage`. The one table of the page lists the calls for the configuration, so the call gets no row there.
- `architecture/model.c4`: the description of the element of `mu-model` names the search. The change adds no crate, no edge and no element, so no view changes.

The search is no planned part of `architecture/target.c4`, so the target model does not change.

### D10: What enforces each rule

| Rule | Enforced by |
|---|---|
| One match function for each match | `crates/mu-cli/tests/workspace_boundary.rs` refuses `nucleo-matcher`. Review makes sure that no second match exists. |
| The lines of a search are the lines that the rule accepts | The contract tests of D3, on both journals |
| Each path into a journal file writes the index | The contract tests and the tests of `crates/mu-cli/tests/journal_migration.rs` and `crates/mu-cli/tests/journal_backup.rs` |
| A call examines at most its step | A contract test with a small step, and the test of the call with 20,001 lines |
| A stored format ships a migration | The four items of D4, and the tests with both fixtures |
| No text in the telemetry | The test `the_query_stays_out` of `crates/mu-cli/tests/telemetry.rs` |
| The interface holds only owned values | `the_interface_of_mu_model_holds_owned_values` in `crates/mu-cli/tests/source_rules.rs` |
| The edges between the crates | `crates/mu-cli/tests/workspace_boundary.rs` |
| The documentation names no issue | Review alone |

## Risks / Trade-offs

- [A search holds the lock of the journal, and a record waits] → A call examines at most 20,000 rows under one hold. The measurement gave about 1.1 million rows a second, so one hold is about 20 ms.
- [A record is slower with the index] → The measurement gave 0.37 ms a record, which is about 2,700 records a second. The feed of the project measures at most 1000 lines a second. Task 2.6 measures it with the code of the change.
- [The first start after the update takes long, and it needs disk for a second file] → The owner accepted it with the measured cost. The server writes its line of the migration, and the guide names the copy.
- [The index gets out of step, and a search misses a line with no error] → The entry and the event share one transaction, and one function makes each entry (I2).
- [The fold of the index differs from the fold of the match, and the index hides a line] → One function, `fold`, makes both (I1). The tokenizer is case-sensitive, so SQLite folds nothing.
- [A long query makes a costly expression] → At most 32 windows go into the expression.
- [A query of common windows makes FTS5 read long lists before the first candidate, and the step does not bound that work] → Task 2.6 measures such a query on 1 million lines. If one call holds the lock for more than 100 ms, the task stops for the owner.
- [A search for each typed character floods the server] → The core has one call out, and only the newest text goes on (I5).
- [The owner misses the loose match in the list of commands] → The owner chose one rule, and the proposal lists what no longer matches.
- [A number of a line means another line after a restore] → A new journal id closes the search (the requirement "A new journal ends a search").
- [A test of the time of a row depends on the zone of the machine] → The view gets the zone as a value.

## Migration Plan

The server moves the journal file at its first start with the new build. No step of the user is needed. A build from before this change refuses a file of the format 3, as the rule for a later format says. To go back, the user stops the server and puts the copy `<file>.format-2` in the place of the journal file. The lines that the server recorded after the move are then not in the journal.

## Requirement map

| Requirement | Decision |
|---|---|
| A text that holds each word in order matches | D1 |
| An uppercase letter makes the match read case | D1 |
| Each character stands for itself | D1, D4 |
| The match gives the characters that the words took | D1, D2 |
| SearchLines gives the lines that match | D3, D5 |
| The match reads the text as the screen shows it | D3, D4 |
| A line is a line of the game or a sent line | D3, D5 |
| A search reads one world or each world | D3, D5 |
| A request names where the read starts | D3, D5 |
| The lines come in pages | D3, D5 |
| A call examines a limited count of lines | D3, D4 |
| A query has a limit | D5 |
| A search finds each line of the journal | D3, D4 |
| The entry search opens the search view | D7 |
| The newest line is at the bottom | D6, D7 |
| A list with no line says why | D6, D7 |
| The search row holds the search text | D7 |
| The search text has a limit | D7 |
| Typed text searches while the user types | D6, D7 |
| A row shows the time and the kind of a line | D6, D7 |
| A row shows the text of a line in one row | D1, D7 |
| The top row of the frame names the scope and the kinds | D7 |
| The bottom row of the frame shows the reach of the search | D6, D7 |
| The view loads the lines in pages | D6, D7 |
| A key cycles the kinds of line | D7 |
| A key switches between one world and all worlds | D7 |
| A row names its world in a search of all worlds | D7 |
| Enter shows a line among the lines around it | D6, D7 |
| The lines around a line show as the pane shows them | D6, D7 |
| The lines around a line move with the selection | D7 |
| The view reads older and newer lines from the journal | D6, D7 |
| Esc goes back and then closes | D7 |
| The search view uses the modal context | D7 |
| The keys move the selection of the list | D7 |
| The kinds and the scope have modal entries | D7 |
| The search view takes the room next to the editor | D7 |
| The search view follows its world and its journal | D6, D7 |
| A failed search says so | D6, D7 |
| Help replaces the search view | D7 |
| The core searches the journal for a client | D6 |
| A page gives the lines of a search | D1, D6 |
| The newest search wins | D6 |
| A search reads on to 100 lines | D6 |
| A client asks for more lines of a search | D6 |
| The core reads the lines around a line | D6 |
| A page gives the lines around a line | D6 |
| A client asks for older or newer lines | D6 |
| A new journal ends a search | D6 |
| A failed call of a search gives its reason | D6 |
| A snapshot says what a search holds | D6 |
| Each other change names its parts | D6 |
| The best match is at the bottom | D1, D2 |
| The match covers the whole text | D1, D2 |
| A name that is nearer to the filter ranks first | D2 |
| The filter ranks the entries that match | D1, D2 |
| Completion offers names and then values | D1, D2 |
| The ghost text shows the best match | D2 |
| Complete accepts the best match | D2 |
| The server moves an older journal file to the current format | D4 |
| A migration keeps a copy of the old file | D4 |
| A migration never replaces a copy | D4 |
| The server reports a migration | D4 |
| A journal file of a later format stops the start | D4 |
| The check of a restart reads the journal file | D4 |
| The span of a search carries its counts | D8 |
| No password and no line text in the telemetry | D8 |
| A span for a migration of the journal | D4, D8 |

## Reuse

- The match function: `crates/mu-config/src/matching.rs` (new) takes the grapheme code, `reads_case`, `folded` and `start_score` of `crates/mu-model/src/rank.rs`, and `unicode-segmentation`, which `crates/mu-config/Cargo.toml` names.
- The rank of a list: `rank_words` and `add_tier` in `crates/mu-model/src/rank.rs`.
- The search of a journal: the trait and `MemoryJournal` in `crates/mu-core/src/journal.rs`, `FileJournal` in `crates/mu-core/src/journal/file.rs`, and the contract tests in `crates/mu-core/src/journal/contract.rs`.
- The plain text of a line: `plain` of `crates/mu-core/src/rules.rs`, which moves to `crates/mu-config/src/ansi.rs`, beside `walk`.
- The index: FTS5 of the SQLite that `rusqlite` bundles. The migration: `rusqlite_migration` and the form of `rekey_rows` in `crates/mu-core/src/journal/migrate.rs`.
- The old data: `crates/mu-cli/tests/fixtures/journal-format-1.db.hex`, `crates/mu-cli/tests/fixtures/journal-format-2.db.hex` (new), and the helpers of `crates/mu-cli/tests/journal_migration.rs`.
- The call: the unary calls of `crates/mu-proto/proto/mu/v1/portal.proto`, their handlers in `crates/mu-server/src/service.rs`, the events of `crates/mu-server/src/convert.rs`, and the calls of `crates/mu-client/src/client.rs`.
- The tests of the call: `crates/mu-cli/tests/search.rs` (new), in the form of `crates/mu-cli/tests/journal.rs`, with the helpers of `crates/mu-cli/tests/support/mod.rs`.
- The state of the core: `crates/mu-model/src/state/search.rs` (new), in the form of `crates/mu-model/src/state/pictures.rs`. The effect and the input: `crates/mu-model/src/input.rs` and `crates/mu-model/src/calls.rs`.
- The tests of the core: `crates/mu-model/tests/search.rs` (new), in the form of `crates/mu-model/tests/pictures.rs`, with the helper of `crates/mu-model/tests/support/mod.rs`.
- The view: `crates/mu-tui/src/search_view.rs` (new), in the form of `crates/mu-tui/src/history_search.rs`, with the frame of `crates/mu-tui/src/modal.rs` and the wrap of `crates/mu-tui/src/wrap.rs`. The names of the entries: `ENTRY_NAMES` in `crates/mu-config/src/entries.rs`.
- The tests of the view: `crates/mu-tui/tests/search_view.rs` (new), in the form of `crates/mu-tui/tests/history_search.rs`, with the helper of `crates/mu-tui/tests/support/mod.rs`.
- The time of a row: `jiff`, which `Cargo.lock` holds already.
- The telemetry tests: `crates/mu-cli/tests/telemetry.rs` and the collector of `crates/mu-cli/tests/support/collector.rs`.

## Invariants

- I1: For each query and each journal, `search` gives exactly the lines of the scope for which `Query::find` gives places, each one time, in the order of the read. Enforced: `crates/mu-core/src/journal/file.rs`. Test: `a_search_gives_what_the_match_rule_gives`.
- I2: Each line of a journal file has its entry in the index, and the entry is written in the transaction of the event. Enforced: `crates/mu-core/src/journal/file.rs`. Test: `each_path_into_the_file_fills_the_index`.
- I3: A call of `search` examines at most `step` rows. Enforced: `crates/mu-core/src/journal/file.rs`. Test: `a_search_stops_at_its_step`.
- I4: The places that `Query::find` gives are in the order of the words, they share no grapheme, and each place holds its word after the fold. Enforced: `crates/mu-config/src/matching.rs`. Test: `the_places_hold_the_words_in_order`.
- I5: The core has at most one call of `SearchLines` out, and no answer of an older search shows after a newer search started. Enforced: `crates/mu-model/src/state/search.rs`. Test: `the_newest_search_wins`.
- I6: No field of a span, a metric or a log line holds the query. Enforced: `crates/mu-server/src/service.rs`. Test: `the_query_stays_out`.
- I7: A search changes no row of the journal. Enforced: `crates/mu-core/src/journal/file.rs`. Test: `a_search_changes_no_event`.
- I8: The interface of the core holds only owned values. Enforced: `crates/mu-cli/tests/source_rules.rs`. Test: `the_interface_of_mu_model_holds_owned_values`.

## Not covered

- A hand edit of the table of the index. The hash chain covers the events and not the index, so the server does not find it. A search can then miss a line.
- Two forms of one letter. A text with `é` as one character does not match a search text with `e` and the accent as a second character. The match does no normalization.
- The lines of a world that the server no longer has. A search of that world fails with `not_found`. A search of all worlds finds them, and the lines around one of them do not open.
- A line that comes between two calls of one read. A read to older lines never gives it. A read to newer lines gives it.
- A change of the time zone of the system while the client runs. The client reads the zone one time.
- A search during a migration or a restore. The server does not serve then.
- A second client that searches at the same time. Each call takes the lock in its turn, so each one waits for at most one step of the other.
- A world with fewer lines than events of other kinds. A read in steps counts each row, so the client needs more calls for it.
- The words of a search text in an entry of the index with more than 32 windows. The index then gives more candidates, and the result is the same.
