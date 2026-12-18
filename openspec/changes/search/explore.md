---
name: search
mode: full
status: adopted
recall: done
---
# Exploration: search

## Problem

Question: The journal holds years of lines. How does a player find a line of a world from an earlier day, and see it?

Why: The journal keeps each line, but the client has no way to find one. The owner needs it for the Phase 2 acceptance (#548): "A search finds a line from an earlier day". Issue #546 tracks the change.

If nothing is done: Phase 2 cannot close. A player scrolls by hand, and only through the last 100,000 lines that the client holds for each pane.

- K1: A search looks in the current world by default (owner, #546).
- K2: The words of a query must appear in the line in the order of the query. A word does not have to be a full word, and the matches do not have to be next to each other. `drag cav` finds "the dragon enters the cave", and not a line where "cave" comes before "dragon" (owner, #546).
- K3: No sent line is a possible password. The journal masks the login password already, and the change adds no mask, no filter and no open question (engram zvtgrwe9b3).
- K4: The terminal client and the later Mac app use one interface of `mu-model`: a snapshot, pages of lines and a listener. The scroll position, the selection and the typed text stay in each client. The rules of the search are in the core (engram k8z6psssy9).
- K5: The index is in the journal file, so the change ships a migration through `rusqlite_migration` (rule emdksk4pxe, engram 3fb6vx90xz).
- K6: The search call can filter by the kind of line, sent by the player or from the game, so that the shared input history (#165, engram ahe19v50yf) can use it. The change builds no history on disk (owner, 2026-12-17).
- K7: The plan uses one matcher for this search and for the history search (Ctrl+R), or it says why they differ. The result view must be usable later by #504 with a selection of lines (owner, 2026-12-17).
- K8: #504, #142, #165 and #428 are not part of the change, and the change closes no door for them.
- K9: The new call must be easy to place in the scope table of #296. A search only reads.
- K10: Reuse a library or a feature of SQLite before a matcher of our own (rule 5rk42v8qs1).

## Parts

- The match rule: one function in `mu-core`. It says whether a line matches a query.
- The journal: a search of both journals, the index in the journal file, and its migration.
- The API: one call that reads the lines of a world, newest first, with a filter.
- The core: the state of a search in `mu-model`, with pages of results and a change for the listener.
- The terminal client: the view, its key and its command.
- The documentation: the decision page for the journal storage, the reference of the keys and commands, and the architecture model.

## Facts

| id | fact | source |
|---|---|---|
| F1 | The journal records each line that a client sends, as an event of the kind `input` with the source `player`, with its time. So the first input from the input history holds already. | openspec/specs/event-journal/spec.md ("Each event names its source"), crates/mu-core/src/event.rs:32-109, crates/mu-core/src/session.rs:1880 |
| F2 | The text of a game line in the journal holds the color codes of the game. `mu_core::rules::plain` gives the text as the screen shows it, without the codes. | crates/mu-core/src/rules.rs:779-789 |
| F3 | The file journal has one SQLite connection behind one mutex, with `locking_mode = EXCLUSIVE`. A read holds the same lock as a record, and no second connection can read the file. | crates/mu-core/src/journal/file.rs:445, 543, 744 |
| F4 | The trait `Journal` has two shipped implementations, the memory journal and the file journal, and contract tests for both. It has `append`, `read` and `read_world`, and no search. | crates/mu-core/src/journal.rs:196-290, crates/mu-core/src/journal/contract.rs |
| F5 | `rusqlite` 0.43.0 with the feature `bundled` builds SQLite 3.54.1 with FTS5. | Cargo.toml:140-144, Cargo.lock (libsqlite3-sys 0.40.0), its build.rs:177 and sqlite3.h:149 |
| F6 | The trigram tokenizer of FTS5 finds substrings of 3 characters or more. A shorter substring needs a scan. `case_sensitive` is 0 or 1. With `detail=none`, a full-text query holds no token longer than 3 characters. The index does not serve a `LIKE` with an `ESCAPE` clause. An external content table needs triggers, and a contentless table stores only the index. | https://www.sqlite.org/fts5.html, parts 4.3.4, 4.4 and 6.12, read through Context7 on 2026-12-17 |
| F7 | The format of a journal file is the count of its schema migrations, now 2. A migration writes a new file `<file>.new`, keeps the old file as `<file>.format-<n>`, and never changes the file in its place. | crates/mu-core/src/journal/migrate.rs:85-86, docs/src/content/docs/contributing/stored-data.md ("How a migration runs") |
| F8 | `PortalService` has 29 calls, and none searches. An `Event` of the API carries `seq`, `world`, `kind`, `source`, `text`, `time_ms` and `streams`. | crates/mu-proto/proto/mu/v1/portal.proto:7-103, 131-151 |
| F9 | The rank of the history search has two tiers: a text that holds each word of the filter in any order, by code of mu, and a loose match by `nucleo-matcher` 0.3.1 for a text of at most 256 bytes. The file notes two defects of the substring match of that crate. The terminal client holds the state of the Ctrl+R modal and calls `rank_words`. | crates/mu-model/src/rank.rs:12-26, 63-66, 142-146, crates/mu-tui/src/history_search.rs:40-65, 210 |
| F10 | `mu-core` can depend only on `mu-config`. `mu-model` can depend on `mu-client`, `mu-config` and `mu-proto`. So the server and the client core share no crate that can hold a matcher, except `mu-config`. | crates/mu-cli/tests/workspace_boundary.rs:20-42 |
| F11 | The core keeps the last 100,000 lines of each pane. A line has a number in its pane and no sequence number of the journal. | openspec/specs/client-model/spec.md ("A page gives lines by their number"), crates/mu-model/src/edge.rs:166-177 |
| F12 | The core has a pattern for an answer that comes later: the client asks, a change names a part, and the client takes the answer. The pictures use it. | crates/mu-model/src/core.rs:182-194, openspec/specs/client-model/spec.md ("The client takes each answer one time") |
| F13 | No default key binds Ctrl+F. Ctrl+R opens the history search, and Ctrl+G is the leader. | crates/mu-tui/src/keymap.rs:586-717 |
| F14 | At start, the client reads the whole journal and keeps the newest lines. #428 asks to change that, and it is not started. | openspec/specs/terminal-client/spec.md ("The client draws the replay of the journal once"), issue #428 |
| F15 | A call of the client that gives one answer has a time limit of 30 seconds. | crates/mu-client/src/limit.rs:10 |
| F16 | #504 asks for a view of the past lines of a world, a search in that view, a selection of several lines, and a send of the selection. | issue #504 |

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | A contentless FTS5 table with the tokenizer `trigram case_sensitive 1` and `detail=none` gives each line that holds a piece of 3 characters or more, when the query is the AND of the 3-character windows of the piece. Punctuation, quotes and other scripts are in the windows. The table holds no text. | The index misses a line, and a search does not find it. | tested | Python 3 with SQLite 3.49.1, 2026-12-17: the pieces `b's=`, `s=hi,`, `šar`, `"now"`, `本語の` and `b<tab>h` each gave only their row. A read of the text column failed with "table does not support scanning". Task: the contract tests of the journal repeat this with the SQLite of the build. | none: the test covers it |
| A2 | A record with the index is fast enough for a burst of game text. | A burst of lines holds the lock of the journal too long, and the worlds wait. | tested | Python 3 with SQLite 3.49.1, 2026-12-17, 300,000 lines in the table, WAL, one record a transaction: 9 microseconds with no index and 368 with the index, so about 2,700 records a second. 100 records a transaction: 63 microseconds. The feed of the project measures at most 1000 lines a second (docs/src/content/docs/decisions/native-log.md). | none: the test covers it |
| A3 | The shared input history (#165) needs from the call only a filter for the sent lines, an empty query and pages from the newest line. | #165 needs a second call or a change of this one. | accepted | The owner agreed on 2026-12-17 that the search call filters by the kind of line, so that #165 can use it. Issue #165 asks only for the history of a world on disk. | ahe19v50yf |
| A4 | "The index has to point back to the original lines" means that a search result leads to the original line and its content. The index holds no copy of a line. Each entry is the number of an event, the server reads the event itself for each hit, and each result carries the number and the id of its event. | The owner meant another link, and the form of the index is wrong. | accepted | The owner on 2026-12-17: "I want to be able to go from 'search result' -> 'original line/content'". The answer of the session, that a result is the original event and that Enter shows the original lines around it, got no objection. | none: the choice C7 records it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | How does one word of a query match? | As one piece: the letters of a word are next to each other in the line. The words come in the order of the query, and no two pieces overlap. | operator | no | yes | yes |
| C2 | Does Ctrl+R keep its own match rule? | No. Ctrl+R takes the rule of C1. It loses the match in any order and the loose match. The owner said: "I don't care what mu does today, take that out of the equation". | operator | no | yes | yes |
| C3 | In which order does Ctrl+R list the texts that match? | It keeps its rank: an equal text, then a text that starts with the search text, then the others, with the best match at the bottom. | operator | no | yes | yes |
| C4 | What happens on a choice of a result? | The view shows the line among the lines of its world around it, read from the journal. The pane does not jump. | operator | no | yes | yes |
| C5 | Does the view show the lines that the player sent? | Yes, beside the lines of the game. One key cycles: all, game only, sent only. | operator | no | yes | yes |
| C6 | How does the scope widen to all worlds? | One key in the view switches between the world in focus and all worlds. | operator | no | yes | yes |
| C7 | Does the journal file get an index now? | Yes. The index points back to the original lines: it holds no copy of a line, only the number of its event. It is a contentless FTS5 table with the trigram tokenizer, `detail=none`, over the text without color codes in lowercase. The journal format becomes 3. | operator | yes | yes | yes |
| C8 | How does the search open? | The entry `search`. Ctrl+F runs it by default, the list of commands holds it, and `/search <text>` opens the view with that text. | operator | no | yes | yes |
| C9 | When does the search run? | While the user types. The core keeps one call open and shows only the answer for the newest text. | operator | no | yes | yes |
| C10 | Which events does a search read? | The lines of the game (kind `line`, source `game`) and the lines that the player sent (kind `input`, source `player`). No prompt, no login line, no system event and no message of a side protocol. | agent | no | yes | yes |
| C11 | In which order do the results show, and how many? | The newest match is at the bottom, next to the search row. The view loads 100 matches, and 100 more when the selection moves above the oldest one. It shows no total count. The frame shows the rows on the screen, the count of the loaded matches with `+` while older ones can exist, and the day that the search reached. | agent | no | yes | yes |
| C12 | What does a row show? | The date and the time of the line in the time zone of the client, the world in the list of all worlds, `> ` before a sent line, and the text in one row with `…` if it is cut. The matched characters have the style `modal-match`. | agent | no | yes | yes |
| C13 | Which keys does the view have? | The move keys of each modal. Enter opens the context of the selected line. Tab runs `search-kinds`, and Ctrl+A runs `search-worlds`. Esc goes from the context back to the results, and from the results it closes the view. | agent | no | yes | yes |
| C14 | Where does the match rule live? | In `mu-config`, the one crate that the server engine and the client core share. The journal and Ctrl+R call the same function. | agent | no | no | yes |
| C15 | Do the list of commands, the help view and the completion keep a loose match? | No. Each list of the client matches by the rule of C1, and each ranked list keeps a rank: an equal text, then a text that starts with the search text, then the others. The owner leaned to one rule ("seems like that's the right way") and asked for a recommendation on merits. The session recommended one rule everywhere and went on with it. | agent | no | yes | yes |
| C16 | How does a call stay short? | A call examines at most 20,000 lines or candidates under one hold of the lock. It returns at most 200 lines, and the number where the next call goes on. A query has at most 1024 bytes. | agent | no | no | yes |
| C17 | Does an open view follow new lines? | No. The results are the matches at the time of the search. The context reads newer lines when the user moves below its newest line. A reset of the journal closes the view, and so does a move of the focus. | agent | no | yes | yes |
| C18 | What does the change leave out? | A jump of the pane (#428), the input history on disk (#165), a selection and a send of lines (#504, #142), a filter by stream or by date, a regular expression, and an export of the results. The owner wants a later way to mark a set of lines from a search result and quote it back to the game, so the context view names each line by the number of its event. | agent | no | yes | yes |
| C20 | What happens to the crate `nucleo-matcher`? | It leaves the workspace, with its license exception in `deny.toml`, because no list has a loose match after C15. | agent | no | no | yes |
| C21 | What does the view show with an empty search text? | The newest lines of the scope, because a query with no word matches each line. | agent | no | yes | yes |
| C19 | What does the API call look like? | One unary call `SearchLines` of `PortalService`: a world or none, a query that can be empty, the kinds of line, a number to read before or after, and a limit. It only reads, so its scope in the table of #296 is `read`. | agent | no | no | yes |

## Options

| choice | option | depends on | source |
|---|---|---|---|
| C7 | A contentless FTS5 trigram table, `detail=none`, keyed by the number of the event, over the text that mu folds itself. The index gives candidates, and the shared match rule decides. | A1, A2, A4 | https://www.sqlite.org/fts5.html (4.3.4, 4.4), the measurement of A1 and A2 |
| C7 | An external content FTS5 table over `events.text`, kept in step by triggers, with the case fold of SQLite. It fails on F2: the text holds color codes, and a color inside a word hides the word. | none | https://www.sqlite.org/fts5.html (4.4.3), crates/mu-core/src/rules.rs:779 |
| C7 | No index. The server reads the lines newest first in steps and matches each one. The format stays 2. It does not need FTS5 at all. The measurement gave about 1.1 million lines a second, and a rare text in 5 million lines takes about 5 seconds. | none | the measurement of 2026-12-17: 2 million lines, 174 MB of text, a pass over one world of 667,000 lines in 0.6 seconds |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The row id of an index entry: the sequence number of its event in the journal file. | A rename of a world changes no event and no number, and the index holds no world, so nothing changes. | A moved journal file carries its index, because the index is in the file. | A copy of the file carries the index. A backup holds only the events, and a restore writes each event through the insert of the journal, which writes the index entry. | not supported: mu has no import of events into a journal. A later one writes each event through the insert of the journal, which writes the index entry. | A migration writes a new file and fills the index from the events. A memory journal has no index. |
| N2 | The entry names `search`, `search-kinds` and `search-worlds`, which a `[keys]` table of a user can hold. | not supported: a later rename breaks the lines of a user. The server then reports the bad layer, as for each unknown entry. | The configuration belongs to the server, so the names move with its directory. | A copied layer keeps the names. | Two layers that bind the same key follow the layer order of the configuration. | A removed and added binding is a normal edit. |
| N3 | The call `SearchLines` and the numbers of its fields. | not supported after 1.0. Before 1.0 the API can change in a minor release. | not supported: a call belongs to `PortalService`. A split of the service is an open point of #296. | none | none | none |
| N4 | The sequence number of a line in an open view of the client, valid for one journal id. | A rename of the world ends the reads under the old id, and the view closes with its world. | none | none | none | A restore gives a new journal. The core gets a reset and closes each open view. |

## Prior art

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | A substring search over millions of short lines in SQLite. | adopt | "report of SQLite FTS5 trigram tokenizer index size and query speed for substring search over millions of chat or log lines, with detail=none" | https://www.sqlite.org/fts5.html https://andrewmara.com/blog/faster-sqlite-like-queries-using-fts5-trigram-indexes | FTS5 is in the SQLite that the build bundles (F5), under the public domain. The report measures 18 million strings: a scan in 1.75 seconds, the index in 14 ms, and `detail=none` at about half the index size. |
| P2 | An index that only gives candidates, with the real match after it. | borrow | the same query | https://github.com/kenn-io/agentsview/blob/v0.52.0/internal/db/substring_index.go | That code uses `detail=none` as a superset and applies its match to each candidate. It notes that the index folds case for every script and `LIKE` only for ASCII. So mu folds the text itself. |
| P3 | What goes wrong with a trigram index. | borrow | the same query | https://github.com/iAmCorey/Wake/issues/79 https://github.com/NousResearch/hermes-agent/issues/43690 | A term below 3 characters cannot use the index, so the design keeps the pass in steps for it. Structured data in the index made it 18 times the text, so the index takes only lines of the game and sent lines. |
| P4 | The form of a query with several words. | build | "fzf search syntax: how a query with a space between two terms matches, order of terms, fuzzy versus exact match with a quote prefix" | https://junegunn.github.io/fzf/search-syntax/ | fzf matches each term alone and in any order, and a term as scattered letters. The rule of the owner needs the order and one piece for each word, which is the exact term of fzf plus the order. `nucleo-matcher`, which the repository has, matches in any order too, and rank.rs notes two defects of its substring match. The rule is a loop over `str::find`. |
| P5 | How a chat or game client shows a hit of a search in old lines. | borrow | "how a chat or MUD terminal client searches its scrollback log from earlier days: command that lists matching lines with dates and jumps to the line in context" | https://irssi.org/documentation/help/lastlog/ https://parimd.com/tinyfugue/help/commands/recall.html https://www.tintin.mudhalla.net/manual/grep.php | irssi and TinyFugue print the lines before and after a match, with the date on request, and TinyFugue reads the input history with the same command. TinTin++ shows the newest matches first, one page at a time. The view takes these three things. |

## Walkthrough

1. The owner updates `mu` and starts the server. The journal file has the format 2, so the server moves it to the format 3 before it serves: it writes `journal.db.new` with the index, keeps the old file as `journal.db.format-2`, and renames the new file. The start takes about 25 seconds for each million lines, one time.
2. In the terminal client, `alpha/aria` has the focus. The owner presses Ctrl+F. A modal with the title `Search` opens. Its top row names the scope and the kinds:

   ```text
   ┌ Search ─ alpha/aria ─ all lines ─────────────────────────────┐
   │                                                              │
   │ 2026-12-16 22:41  The storm breaks over the harbor.          │
   │ 2026-12-17 20:03  > look                                     │
   │ 2026-12-17 20:03  The harbor is quiet tonight.               │
   │ > type to filter                                             │
   └──────────────────────────────────────────────── 1-3/100+ ────┘
   ```

   With no text, the list shows the newest lines of the world.
3. The owner types `drag cav`. After each character the list shows the matches for the new text, with the newest match at the bottom and the matched characters marked:

   ```text
   │ 2026-11-29 21:14  The dragon enters the cave.                │
   │ 2026-12-03 19:50  > say did the dragon leave the cave?       │
   │ > drag cav                                                   │
   └────────────────────────────── 1-2/2+ back to 2026-11-12 ────┘
   ```

   A line with "cave" before "dragon" is not in the list. While the server still reads older lines, the bottom row shows the day that the search reached.
4. The owner presses Tab. The top row shows `game lines`, and the sent line leaves the list. Tab again shows `sent lines`, and a third Tab shows `all lines`.
5. The owner presses Ctrl+A. The top row shows `all worlds`, and each row names its world after the time.
6. The owner moves the selection to the line of 2026-11-29 and presses Enter. The view shows that line among the lines of `alpha/aria` around it, as the pane shows them, with the chosen line marked. PageUp reads older lines from the journal, and PageDown newer ones.
7. Esc goes back to the results, with the same selection. A second Esc closes the view. The editor holds the text that it held before.
8. Later the owner presses Ctrl+R and types `bob page`. The history search shows `no match`, because `page bob=hi` holds the words in the other order. `page bob` finds it.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A search holds the one lock of the journal file, so a record waits (F3). | designed-out | C16: a call examines at most 20,000 lines or candidates under one hold. The measurement gave about 1.1 million lines a second, so one hold is about 20 ms. A contract test gives a small step and makes sure that the caller gets each match one time. |
| R2 | A record gets slower with the index. | tested | A2: 368 microseconds a record, about 2,700 records a second, above the 1000 lines a second of the feed of the project. A task measures a record with the code of the change and writes the number on the decision page. |
| R3 | The move to the format 3 takes long on a large journal and needs disk for a second file. | accepted | The owner chose the index in the round of 2026-12-17 with the measured cost in the question: about 25 seconds for each million lines, and the index is 1.2 times the text. The copy `<file>.format-2` is the rule of the page contributing/stored-data. |
| R4 | The index gets out of step with the events, and a search misses a line without an error. | designed-out | The journal writes the index entry in the transaction of the event. A restore and a migration write each event through the same insert (N1). |
| R5 | A piece of 1 or 2 characters cannot use the index (F6). | designed-out | The server reads the lines of the world in steps for a query with no piece of 3 characters, and the list fills from the newest line down (C11, C16). |
| R6 | A search for each typed character floods the server. | designed-out | C9: the core keeps one call open at a time, and it goes on only for the newest text. |
| R7 | The owner misses the loose match of Ctrl+R. | accepted | The owner chose "One rule for both" in the round of 2026-12-17. The option named that `bob page` and `pgb` no longer find `page bob`. |
| R8 | A number of a line means another line after a restore of the journal. | designed-out | N4, C17: a reset closes each open view. |
| R9 | SQLite and Rust fold the case of a character in two ways, so the index hides a line that the rule matches. | designed-out | C7: mu folds the text before the index gets it, and the tokenizer is case-sensitive. The query goes through the same fold. |

## Attack

| check | looked at | found |
|---|---|---|
| premise | C7 and its three options, A1, A2, A4, N1 to N4, crates/mu-core/src/journal/file.rs:377-526, crates/mu-core/src/journal/migrate.rs:376-389. The index takes the text through a fold of mu, and the query goes through the same fold, so a character whose lowercase form has two characters is the same on both sides. The record and the restore use one insert. The migration has its own copy loop, so it needs its own fill of the index. | O1 |
| old-data | F7, R3, N1, N2, walkthrough step 1. A file of the format 2 moves to the format 3 at the start, and a file of the format 1 runs both migrations in one move. A layer of a user that binds Ctrl+F wins over the new default, by the rule of the client configuration. A backup holds no index and does not change. | none |
| evidence | A1, A2, A3, A4, R1, R2, R3, R7 and each row that says operator, compared with the conversation. A1 and A2 tested SQLite 3.49.1 through Python, and the build has SQLite 3.54.1 in Rust, so each row names the task that repeats it. C15 says agent, because the owner asked for a recommendation and did not say yes in words. | none |
| cells | Each row of the choices. C10 fixes what the index holds, and a later change of it costs one more migration with no loss, because the events hold everything. C19 can change before 1.0. | none |
| undecided | The walkthrough, the parts and R1 to R9. The empty search text had no choice, so C21 states it. The count of lines that a view keeps is a detail for the design. | O2 |
| unasked | The parts against the problem and K1 to K10. The context view, the key for all worlds, the key for the kinds and the rule for the other lists each come from an answer of the owner. | none |
| prior-art | P1 to P5 and their sources. P1 names the license, the bundled version and the test of the behavior. P4 quotes the page of fzf that says that `git add` also matches `add ... git`. | none |
| contradiction | K2 against C1, C3 against C15, C6 against C17, C9 against C16. K2 says that the matches of two words can be apart, and C1 says that the letters of one word are together, so they agree. | none |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C7 | A builder who writes the index entry only in the insert of the journal leaves a migrated journal with an empty index, because the migration copies its rows in a loop of its own. Each search then finds nothing in the old lines, with no error. | fixed | The walkthrough step 1 and N1 say that the migration fills the index from the events. The design names the hook of the migration, and a task tests a search on a migrated file of the format 2. | yes |
| O2 | C21 | The walkthrough showed a list for an empty search text, and no choice decided it. | fixed | C21 states it, and the operator saw the walkthrough. | yes |

## Not yet specified

- The count of lines that the core keeps for one open view, and which end it drops first.
- The wording of the notices of the view, such as the text for a search that failed.
- The time that the move to the format 3 takes with the code of the change, which a task measures.
