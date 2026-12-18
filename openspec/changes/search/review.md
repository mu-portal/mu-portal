---
verdict: approve
phase: plan
reviewed_at: 2026-12-18T12:00:11+00:00
head: 69e48faba75b7137b91e1fa00014406c46ff69c7
round: 2
next_id: 20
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
| A search over the lines of a world | goal | SearchLines gives the lines that match; A search reads one world or each world; A line is a line of the game or a sent line; A text that holds each word in order matches; The core searches the journal for a client; The entry search opens the search view |
| that finds a line from an earlier day | goal | A search finds each line of the journal; A request names where the read starts; The lines come in pages; A call examines a limited count of lines; A search reads on to 100 lines; The view loads the lines in pages; The bottom row of the frame shows the reach of the search; A row shows the time and the kind of a line |
| and shows it | goal | A page gives the lines of a search; A row shows the text of a line in one row; Enter shows a line among the lines around it; The lines around a line show as the pane shows them; The core reads the lines around a line |
| The API gets the call `SearchLines`. It reads the lines of one world or of each world from the journal, newest first, and gives the lines that match a query. A line is a line of the game or a line that the player sent, and the call can filter by that kind. Each result is the event of the journal itself. | what-changes | SearchLines gives the lines that match; The match reads the text as the screen shows it; A line is a line of the game or a sent line; A search reads one world or each world; A request names where the read starts; The lines come in pages; A call examines a limited count of lines; A query has a limit; The span of a search carries its counts; No password and no line text in the telemetry |
| One match rule for the whole product: a text matches when it holds each word of the search text as one piece, in the order of the search text. The search of the journal uses it, and so does each list of the client. | what-changes | A text that holds each word in order matches; An uppercase letter makes the match read case; Each character stands for itself; The match gives the characters that the words took; The best match is at the bottom; The match covers the whole text; The filter ranks the entries that match; Completion offers names and then values |
| **BREAKING** for the user of the client: Ctrl+R, the list of commands, the help view and the completion of a command no longer match words in any order, and they no longer match scattered letters. | what-changes | The best match is at the bottom; The match covers the whole text; The filter ranks the entries that match; A name that is nearer to the filter ranks first; Completion offers names and then values; The ghost text shows the best match; Complete accepts the best match |
| The journal file gets an index for the search, and its format becomes 3. The server moves a file of an older format at its start and keeps a copy of the old file, by the rules of the journal migration. The index holds no text of a line, only the number of its event. | what-changes | The server moves an older journal file to the current format; A migration keeps a copy of the old file; A migration never replaces a copy; The server reports a migration; A journal file of a later format stops the start; The check of a restart reads the journal file; A search finds each line of the journal; A span for a migration of the journal |
| The client core gets a search and a view of the lines around one line, behind the one interface that each client uses. The terminal client gets the search view, the entry `search`, and the default key Ctrl+F. | what-changes | The core searches the journal for a client; A page gives the lines of a search; The newest search wins; A search reads on to 100 lines; A client asks for more lines of a search; The core reads the lines around a line; A page gives the lines around a line; A client asks for older or newer lines; A new journal ends a search; A failed call of a search gives its reason; A snapshot says what a search holds; Each other change names its parts; The entry search opens the search view; The newest line is at the bottom; A list with no line says why; The search row holds the search text; Typed text searches while the user types; A row shows the time and the kind of a line; A row shows the text of a line in one row; The top row of the frame names the scope and the kinds; The bottom row of the frame shows the reach of the search; The view loads the lines in pages; A key cycles the kinds of line; A key switches between one world and all worlds; A row names its world in a search of all worlds; Enter shows a line among the lines around it; The lines around a line show as the pane shows them; The lines around a line move with the selection; The view reads older and newer lines from the journal; Esc goes back and then closes; The search view uses the modal context; The keys move the selection of the list; The kinds and the scope have modal entries; The search view takes the room next to the editor; The search view follows its world and its journal; A failed search says so; Help replaces the search view |
| The crate `nucleo-matcher` leaves the workspace, because no list has a loose match. The terminal client gets the crate `jiff` for the local date and time of a line. | what-changes | The best match is at the bottom; The match covers the whole text; A row shows the time and the kind of a line |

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
| 1 | plan | pass | 7c8f402a9a913c8b4ef1f6bc907baf732d39eb31 | 2ca399ad328ff2cf4bf5664dc68b7b9ff684bc38db88499000bb693048092c2e | 12510e2cd763 | changes-requested | 19 | 0 | 0 | 0 |  |
| 2 | plan | check | 69e48faba75b7137b91e1fa00014406c46ff69c7 | bcf1d4a67853dbeabee4753229f16c2e8206c46357ed634f177a6a39f01f029c | 9dbf38d00e95 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/search-view/spec.md","Scenario: Older lines"],"**THEN** the row of `t150` is selected first, and then the row of `t50`"] | fixed | 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  | severity? should-fix 0.61 | The search-view scenario Older lines needs 100 lines before the chosen line, but the core that D6 builds reads 100 lines up to and including it, so Home selects t151 and then t51, not t150 and t50. |
| R-2 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D6: The core holds the search"],"`Changed` in `crates/mu-model/src/edge.rs` gets `Search` and `Around`."] | fixed | 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | D6 adds Search and Around as variants of Changed in the form of the pictures, but at head the pictures are a StatePart inside Changed::Parts, and the requirement names the search as a part of one change. |
| R-3 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: The index is a contentless FTS5 table in the journal file"],"`COPY_SUFFIX` becomes a function of that format."] | fixed | 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | D4 names COPY_SUFFIX as the one tie of the move to the format 1, but at head the move also checks the old file with Chain::V1, which refuses any format but 1, and writes a literal .format-1.part. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D7: The search view of the terminal client"],"The entries `search`, `search-kinds` and `search-worlds` go into `crates/mu-tui/src/registry.rs`."] | fixed | 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | D7 puts the three entries in the registry of mu-tui alone, but a [keys] or [keys.modal] layer is checked against ENTRY_NAMES of mu-config with its key contexts, so Alt+S and F2 bindings are refused. |
| R-5 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["tasks.md","1. One match rule"],"change the two tests that type `/fon` to type `/isconn` and to expect `disconnect`"] | fixed | 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | Task 1.3 changes two tests that type /fon, but at head five tests depend on the loose match of /fon, and task 1.2 forbids any other change of an expected value. |
| R-6 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["tasks.md","1. One match rule"],"add `the_words_in_another_order`, `two_words_on_two_lines`"] | fixed | 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | Task 1.2 adds the test the_words_in_another_order, but a test of that name exists at head and asserts that the words in another order match. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The journal"],"Covers: A search finds each line of the journal; Each character stands for itself"] | fixed | 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | The scenarios of `Each character stands for itself` and the case rule never reach the FTS5 index: the tests of 3.2 run on the memory journal that the test support sets, and 2.3 covers the requirement with three tests that decide none of its scenarios. A defect in the quoting of a window with `"` or in the fold of the pieces for a query with an uppercase letter passes every planned test. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The journal"],"`a_search_gives_what_the_match_rule_gives` of I1 as a property test"] | fixed | 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | The property test of I1 names no strategy. A strategy of random strings almost never makes a word of 3 characters that a line holds, so the index path, the start `after`, an uppercase query and a step below the count of candidates can all stay untested while the test passes. |
| R-9 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: The index is a contentless FTS5 table in the journal file"],"WHERE line_index MATCH ?1 AND i.rowid < ?2"] | fixed | 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | The start `after` has no enforcement point on the index path. D4 gives the one statement `i.rowid < ?2 ORDER BY i.rowid DESC`, and 2.3 says only that `FileJournal::search` uses the index. A read after a number with a word of 3 characters has no planned statement and no planned test on the file journal. The scenario `The lines after a line` uses an empty query, so it takes the walk path. |
| R-10 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/line-search/spec.md","Requirement: A call examines a limited count of lines"],"IF it reaches that count, THEN it SHALL stop and give the lines that it found, with `next` as the number of the last line that it examined."] | fixed | 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | At the equality of the step the requirement gives two values of `next`. A read whose last examined row is both row `step` and the last row of the journal reaches the count, so `next` is that row. It also did not stop before the end, so `next` is 0. No planned test reads exactly `step` rows, so either choice passes. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/line-search/spec.md","Requirement: The lines come in pages"],"IF the limit is above 200, THEN the call SHALL fail with `invalid_argument`."] | fixed | 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | The limit of a call is tested on one side only. The scenario refuses 201, and no test asks for 200 lines, so a check written as `>= 200` passes every planned test. |
| R-12 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The call `SearchLines`"],"or the kind `LINE_KIND_UNSPECIFIED`"] | fixed | 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | D5 refuses the kind `LINE_KIND_UNSPECIFIED`, but no scenario states it and 3.1 plans tests only for scenarios. A value that no enum name has, such as 7, decodes as an integer in proto3, and the design does not say whether the server refuses it. So the handler can read either value as `both` and no test fails. |
| R-13 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Requirement: A client asks for more lines of a search"],"A search SHALL hold at most 1000 lines, and a request for more past that SHALL make no call."] | fixed | 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | The cap of 1000 lines of a search is tested only from exactly 1000. Each call asks for 100 lines, so a search that holds 950 lines and asks for more can hold 1050. A step that the server ends early and that the core goes on with can also pass 100 lines. Neither D6 nor a task gives the limit of a call near the cap. |
| R-14 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/search-view/spec.md","Requirement: The search row holds the search text"],"The search text SHALL hold at most 1024 bytes, and a character past that SHALL NOT go into it."] | fixed | 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | The 1024-byte cap of the search text is tested only with ASCII letters typed one at a time. The code that the view reuses has no cap: the history search appends with `push_str`. A wide character that crosses byte 1024, a paste past the cap, and `/search` with a longer text are not tested. A cap made with `String::truncate(1024)` panics when byte 1024 falls inside a character. |
| R-15 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Invariants"],"I6: No field of a span, a metric or a log line holds the query."] | fixed | 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | I6 is tested only on the success path. `the_query_stays_out` sends a query that the server accepts. The refusal of a query over 1024 bytes and a failed search of the journal are the paths where the server writes an error. The handler already writes the text of a journal error to stderr for a restore. |
| R-16 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D3: The trait `Journal` gets `search`"],"`plain` stays in `mu-core`, because the client gets the plain text from its own walk of the same code in `mu-config`."] | fixed | 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | The client needs the plain text of a line, and D3 keeps `plain` in mu-core, so the client gets a second plain-text walk next to the existing one. The server and the client can then match different text. |
| R-17 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D5: The call `SearchLines`"],"runs `Journal::search` through the helper `blocking`"] | fixed | 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | D5 runs the search through the helper blocking, but that helper is private to the store module and maps a panic to a WriteError of a write. |
| R-18 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D9: The documentation and the model"],"the row of `SearchLines` in the table of the calls."] | fixed | 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | D9 and task 3.4 add SearchLines to the table of the calls, but the one table of server-and-clients.mdx lists the calls for the configuration. |
| R-19 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D6: The core holds the search"],"When the answer comes, the core drops it if a newer search waits, and it sends the request of the slot."] | fixed | 69e48faba75b7137b91e1fa00014406c46ff69c7 | 1 |  |  | The one slot that the search and the lines around a line share has two edges that no scenario covers and `## Not covered` does not list. In the first, a search answer comes while a request for the lines around a line waits. If the core drops that answer, the search loses lines, which the requirement forbids. In the second, a call fails while a newer search waits in the slot. Then the wait can be sent or dropped, and the reason can be shown or not. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/search/.openspec.yaml | 6fc48fb3720f285f33ff37ab121782d397597c5e |  |
| openspec/changes/search/clarify.md | d13a0c13f37ec9d898a2932dda5db39c2665f036 |  |
| openspec/changes/search/design.md | 43a3cd3f5d4911f5f368617144aae0b1673770f4 |  |
| openspec/changes/search/explore.md | b2d4036cdbccd6a2291da10a90e29f0523285d1d |  |
| openspec/changes/search/proposal.md | 1d2ee609375b11afd6c50af690edd219d89b74f1 |  |
| openspec/changes/search/specs/client-model/spec.md | 95f72422733cd5b584c3eee57ed16ba6fdf19256 |  |
| openspec/changes/search/specs/command-completion/spec.md | 0dd9e060b840cb72e05e29f3df054f4115b12d7b |  |
| openspec/changes/search/specs/entry-view/spec.md | d59f9596795632fbfc27c8e7c5ee86398667847c |  |
| openspec/changes/search/specs/event-journal/spec.md | 6e22d420d13493d67ab735608eeca66bb39b8420 |  |
| openspec/changes/search/specs/history-search/spec.md | 612e5e9b17e3ee47e32333024ec86db36a9745b7 |  |
| openspec/changes/search/specs/journal-migration/spec.md | 7550ff9b2419af0c875e0980aae1677f461ff114 |  |
| openspec/changes/search/specs/line-search/spec.md | 5f78217a36341144da12bbb4053fba00ed1f24dc |  |
| openspec/changes/search/specs/search-view/spec.md | 17e1db3d978d8a84635e1a9002bb132bae434598 |  |
| openspec/changes/search/specs/telemetry/spec.md | a4cda1087f2796461f36244279660f148ca075f3 |  |
| openspec/changes/search/specs/text-match/spec.md | 3ff620a20ae01f06500c9dfbb22b1d13160930f7 |  |
| openspec/changes/search/tasks.md | sha256:3824cbb3d90d52f4161f06176e3f0f52953c9d3c37e9e592790f34477ff4d993 |  |
