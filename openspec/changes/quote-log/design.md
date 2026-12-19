# Design

## Context

See `proposal.md` for the reason. The record `explore.md` holds the facts, the choices of the owner and the prior art, and this design does not state them again.

The change `search` built the base: the call `SearchLines`, the search of the client core in `crates/mu-model/src/state/search.rs`, and the search view in `crates/mu-tui/src/search_view.rs`. Three facts of that base shape this design.

- A line keeps the streams of its arrival in the journal, so a filter by stream works on old lines. Only a line of the game gets streams from the line rules, and each other event has only `main`.
- `Journal::search` reads the journal in steps and stops after 20,000 examined rows, and it holds the lock of the journal for the whole read. So the server must drop the lines that are no IC lines, or a page of a search for IC lines can be empty for many calls. A match of a pattern must run outside that lock, because one match can take more than 250 ms.
- The core sends each typed text through the queue `Sends` of `crates/mu-client/src/sends.rs`. The queue has one text of a world with the server at a time. A refused text goes back to the editor or into the history.

The search view of that base has two screens: a list with one cut row for each line that matches, and behind Enter the lines around one row in full text. The owner used it and chose to keep only the second screen. D12 says how.

A client `Send` has no rate limit on the server. The limit of 20 sends a second applies to a send of a script only. So the wait of a paced send is the only pace.

The owner decided that the rules of a quote and the paced send belong to the core, and that the marks, the selection and the typed prefix stay in each client.

## Goals / Non-Goals

**Goals:**

- One place in the core turns lines into the texts of a quote, and one place sends texts with a pace. Issue #142 calls both with other input.
- A search for IC lines pages as each other search does, and it applies the exclude patterns of today to the lines of each earlier day.
- No change of the format of the journal, and no new call of the API.
- The search view is one screen, and a configuration file from before the change stays good.

**Non-Goals:**

- A paced send that the server runs, or that goes on after the client stops.
- A quote that is exact for each game. The built-in values cover the TinyMUX family, and a live test proves them for TinyMUX only.
- A stored mark that tells a quoted group from a typed line in the journal.
- A search of all worlds in the terminal client. The call `SearchLines` and the search of the core keep it for a later caller.

## Decisions

### D1: The IC lines are a condition of `Journal::search` and a loop around it

`SearchLinesRequest` gets the field `bool ic = 7`. The handler in `crates/mu-server/src/service.rs` refuses a request that sets `ic` and names `LINE_KIND_SENT`, with `invalid_argument`. For each other request with `ic`, it searches the lines of the game with the two parts below.

The first part is the new field `only_main` of `SearchRequest` in `crates/mu-core/src/journal.rs`. `SearchRequest::takes` tests it beside the kinds: with `only_main`, it takes only a line whose one stream is `main`. Both journals count a row as examined and then decide it with `takes`. So the SQL of `FileJournal` does not change, a line of a page or of a channel counts against the limit of 20,000 rows, and the read holds the lock of the journal no longer than a search with a query does.

The second part is the new function `search_dropping` of `crates/mu-core/src/journal.rs`. It takes a journal, a request and a drop test, and it calls `Journal::search` one time or more. Each call asks for the lines that the page still needs and for the rows that the step still allows. The function gives each line of an answer to the drop test, and it keeps the lines that the test does not drop. Then it goes on from the place that the journal gave. Four things stop it: a full page, the end of the rows, examined rows that reached the step, and a drop test that says stop. Its page names where the next call goes on: the place of its last call of the journal, or after a stop the number of the last line that the test judged.

The drop test runs between two calls of the journal, so no match runs under the lock of the journal. The journal examined each line that the test drops, so a dropped line counts against the limit of 20,000 rows of the call of the API.

A request with a small limit, and patterns that drop each line, make many short calls of the journal: at most one for each examined row. Task 2.3 measures that case.

The reply does not change. Each event of a reply to a request with `ic` is an IC line, so the client needs no flag.

Alternatives. A new kind `LINE_KIND_IC` in the list of the kinds: an IC line is a line of the game with more conditions and no kind of its own, and the list is a union, so `[IC, SENT]` has no clear meaning. A filter in the client: the client must then load and drop lines, a page can be empty, and each client writes the filter again. A new stream that the server gives at arrival: it covers no line that is in the journal already, and the owner asked for patterns that the user can change later. The patterns as a filter that `Journal::search` calls for each row: each match then runs under the lock of the journal. The stream condition in the SQL of `FileJournal`: the limit of the statement then counts only the rows that pass, so the read has no bound.

### D2: The exclude patterns come from the configuration of the server at the call

The world configuration compiles each text of `quote.exclude` with the function that compiles the pattern of a line rule in `crates/mu-core/src/rules.rs`. So the syntax, the engine and its backtrack limit are the same, and no pattern needs a group. `ResolvedWorld` holds the compiled patterns.

For a call with `ic`, the handler takes the patterns and the `match_kib` of each world from the portal, as it takes the names of a world for a line. It builds the drop test of D1 from them. The test gives a pattern the text of the line with no code of a color, cut by `cut` for `match_kib`, as a line rule gets it. A world that the portal does not hold has no pattern.

The drop test runs each match through the guard of the line rules in `crates/mu-core/src/rules.rs`. The function that builds the drop test is a public function of that file. `Watch`, `MatchGuard` and `cut` stay private to `mu-core`, and `mu-server` gets no copy of the guard. `Watch` times the match and catches a panic, and a `MatchGuard` with the noun `exclude pattern` judges the result. The guard lives for one call. So a match that returns an error counts as no match, and a pattern whose match takes more than 250 ms or panics is off for the rest of the call. The result of a slow match stands for its line. The handler writes each error of the guard to the log as a warning, with the id of the world and the number of the pattern in its list, and with no text of a line. The guard reports each kind of error of a pattern one time for a call. Today the text of the guard says that a pattern is off until the world connects again, which is false for a guard of one call. So `MatchGuard::new` gets a second text that says how long a pattern stays off. The line rules and the name patterns give the text of today, and the drop test gives `for the rest of this call`. The test writes no event to the journal, because a search changes nothing.

The drop test also adds the times of its matches. When the sum is above 1000 ms, the test says stop, and the call ends as D1 says. A pattern that is slow on each line then makes each call short, and the search moves by a few lines for each call. The log names the pattern.

Task 2.3 measures three calls: one with 32 patterns that match nothing, one with a pattern at the backtrack limit on each line, and one with a limit of one line and a pattern that drops each line.

### D3: The table `quote` and its way to the client

The table `quote` with its five fields follows the pattern of `names.commands` and `names.patterns`. `LayerFile` of `crates/mu-core/src/world/layer.rs` gets the fields, `crates/mu-core/src/world/check.rs` gets the limits, and `merge.rs` and `resolve.rs` of that folder merge and resolve them. An error names the file and the field, and a later layer replaces the whole value of a field. `mu world show` prints the five fields with their sources.

The schema of a built-in type is the struct `Quirks` of `crates/mu-core/src/world/layer.rs`. It takes `quote.prefix`, `quote.escape` and `quote.max_bytes`, and refuses `quote.wait_ms` and `quote.exclude`. A wait and an exclude pattern are a choice of the player and no quirk of a game.

`World` of `ListWorlds` gets the field `QuoteValues quote = 6`, a message with `string prefix = 1`, `map<string, string> escape = 2`, `uint32 max_bytes = 3` and `uint32 wait_ms = 4`. The server always sets the message. A client that gets no message, from a server of before this change, uses an empty prefix, no escape, `max_bytes` 0 and a wait of 1000 ms. Only a missing message gives these defaults. Inside a message, `wait_ms` 0 is a wait of 0 ms, and `max_bytes` 0 is a quote with no groups. The core keeps the values of a world beside its `line_break` in `crates/mu-model/src/state/session.rs`.

A reload applies the values by the path of `line_break` and `names`. `ResolvedWorld::changes_from` of `crates/mu-core/src/world/mod.rs` counts a difference of each of the five fields of `quote` as a live change. Without that, a reload that changes only `quote` makes no edit of the world, and the portal keeps the old values. The unit test `a_change_of_each_quote_field_is_live` changes one field at a time, because the reload tests change only `prefix` and `exclude`. With it, the portal holds the new values after a reload, the change counts as a change of the list of the worlds, and the next call of `SearchLines` reads the new patterns. The comparison of two lists of compiled patterns reads their texts.

A fake world gets the `quote` table of `global.toml` from the host, as it gets the global rules and scripts in `crates/mu-cli/src/server.rs`. The tests of the terminal client need this.

For the table of scopes of #296: `SearchLines` and `ListWorlds` stay calls that read, and `Send` stays the only call of a quote that plays. The change adds no call.

### D4: The rules of a quote are pure functions of the core

The new module `crates/mu-model/src/quote.rs` holds `QuoteValues`, and one function that takes lines, the values of a world and a prefix, and gives the texts or a refusal. `Core::quote_plan` and `Core::quote` call it. The module has no state and makes no call, so its tests need no server.

The steps of the function are these, in this order.

1. Refuse a sent line, a line of another world, more than 1000 lines, and a bad prefix.
2. Sort the lines by sequence number, and take each number one time.
3. Take the text of each line with no code of a color. A line is blank if this text holds no character other than white space. Each later step uses this answer, so an escape key that is white space, such as a space to `%b`, never makes a blank line a line to send.
4. Replace each character of a line that is a key of the escape table. The function walks the characters of the line one time, so a replacement is never replaced again.
5. Refuse a quote in which each line is blank, with the warning `no line to send`.
6. With `max_bytes` 0 or no line break: give one text for each line that is not blank.
7. With groups: walk the lines, and add a line to the open group while the prefix, the lines and the bytes of the line break for each line feed stay at or under `max_bytes`. Then close the group and open the next one. Drop each blank line at the start and at the end of a group.
8. Put the prefix before each text. A text holds a line feed between two lines, and the server puts the line break of the world in its place.

The plan of a quote runs the same function and gives the counts, so the counts of the review step are those of the send.

Issue #142 calls the same function with the lines of a file or of a block, with its own prefix, and then calls the paced send of D5. It can also give texts to the paced send with no call of this module.

Alternatives. The rules in `crates/mu-tui/src/search_view.rs`: the Mac app must then write them again, which the owner ruled out. The rules on the server, in a new call: the server then needs the marks of the client, and the change adds a call that plays.

### D5: The paced send is a state of the core

The new module `crates/mu-model/src/state/paced.rs` holds at most one paced send for each world: its texts that did not go, the count of all texts, the count of the texts that the server took, the id of the text that is with the server, the typed texts that it keeps, its wait, and a number that counts the paced sends of the core.

`Core::send_paced(world, texts, wait)` starts one. It refuses a count outside 1 to 10,000, a wait above 60,000 ms, a world that the core does not have or that is not connected, a world with a paced send, and a world that has a text in `Sends`. `Sends::released` of `crates/mu-client/src/sends.rs` answers the last question. Each refusal gives a warning and sends nothing.

The last refusal has this reason. A text that the user types during a paced send stays in the list of the paced send, as a later paragraph says. So with this refusal, `Sends` never holds a text of a paced send behind another text. `Sends::add` then releases each text of a paced send at once, and a text that the core gave to `Sends` is with the server. Without the refusal, the first text of a paced send can wait behind a typed text. `send-stop` cannot take a waiting text out of `Sends`, so that text still goes to the game after the stop.

A text goes through `Sends::add` as a typed text does, so the rule of one text of a world with the server stays in one place, and the rule of no answer in 30 s applies. The core does not put the text into the history. The core keeps the id of the send until its answer comes, also after the paced send ended. When an answer comes for that id, the paced send handles it before the code of a typed send does.

- The server took the text: the core adds one to the count. If texts are left, it gives the new effect `Effect::PacedWait { world, run, after }`. `crates/mu-model/src/calls.rs` waits and gives back `Input::PacedWait { world, run }`, by the pattern of `Effect::RetryConfig`. With a wait of 0 the core sends the next text at the answer and gives no effect.
- `Input::PacedWait` comes: if the world has a paced send with that number, the core sends the next text. If not, the core does nothing. So a wait of a paced send that ended never sends a text.
- The server refused the text, or no answer came in time: the paced send ends with a warning.

The answer to a text of a paced send can come after its paced send ended. This happens when the stream ends while the text is with the server. For a refusal, `Sends` gives back the refused send together with each send that waited behind it, and a typed text can wait behind that text by then. `on_answer` of `crates/mu-model/src/server.rs` takes the send with the id of the paced text out of that list, and then gives the rest back. So no path puts a text of a paced send into an editor or into the history.

While a world has a paced send, a typed text for that world goes into the list of the paced send and into the history, and the core says that it took the text. A command runs as before. When the paced send ends, the core gives the kept texts to `Sends::add` in their order.

`send-stop` is a command of the core in `crates/mu-model/src/commands.rs`, by the pattern of `disconnect`. The terminal client lists it in the group `Worlds` with `shared(Group::Worlds, "send-stop")` in `crates/mu-tui/src/registry.rs`. It drops the texts that did not go. If a text is with the server, the paced send stays until that answer comes, so the notice counts that text if the server takes it. Then the paced send ends.

When the stream ends, `Sends::lost` gives back each text that waited behind the text with the server, and it keeps that one text until its answer. No text of a paced send is in that list, because none waits. The core ends the paced send with a warning, and lets the kept typed texts wait for the client by the rule of a returned text. If a text of the paced send is with the server at that moment, the core still has its id. The answer to it is then a refusal, and the rule above keeps the text out of the editor.

The snapshot names each world with a paced send, with the count of its texts and the number of its current text. The count of the waiting texts of a world holds the kept typed texts. Each step gives a change of the part that names the sends of a world.

Alternatives. A new function of `Sends` that takes a waiting text out at `send-stop`: the queue then gets a part that only this case needs, and the notice must tell a text that waits from a text with the server. The refusal needs no new part. A paced send on the server, in a new call: a stop of the client does not end it, but it needs a new call that plays, a state on the server and a way to stop it. The owner chose the core. A timer in each client: the pace then differs between the clients.

### D6: The marks are a state of the terminal client

`crates/mu-tui/src/search_view.rs` holds the marks: a map from the sequence number of a line to a copy of the line as the page of the core gave it. The copy lets a mark outlive a find or a change of the kinds, which can replace the lines that the core holds.

The view holds one open range: the sequence number of its start. The lines of the range are the held lines from the start to the selection. Nothing copies them until the range is kept. A kept range becomes marks. A find and a change of the kinds can replace the held lines. So with an open range, the view keeps the range as marks before it asks the core for one of them. If the marks then pass 1000 lines, the view shows the warning of the limit and asks the core for nothing.

The core holds at most 1000 lines around a line, and past that count it drops lines of the other side. So during a range, the view asks for more lines only while the range holds at most 900 lines. A read of 100 lines then drops only lines outside the range, and no line of an open range leaves the held lines.

The review step is the second screen of the view. It shows the copies of the marked lines as plain text, asks `Core::quote_plan` for the counts after each change of the prefix, and calls `Core::quote` on `modal-run`. If the core took the quote, the view closes. If not, the review step stays open.

### D7: The kinds, the entries, the keys and the theme part

The kinds of the view become a value of four: all lines, game lines, IC lines, sent lines. The view gives its kinds to the lines around a line of the core, as D12 says.

The entry `quote` is an entry of the terminal client in `crates/mu-tui/src/registry.rs`, as `search` is, because it opens a view. `send-stop` is a command of the core, and the registry lists it as a shared entry, as D5 says. `search-mark`, `search-range`, `search-quote`, `search-older` and `search-newer` are modal entries. `ENTRY_NAMES` of `crates/mu-config/src/entries.rs` gets the seven names. `crates/mu-tui/src/keymap.rs` gets the default keys and the two leader sequences, and it loses the default key Ctrl+A of the modal context.

Ctrl+P and Ctrl+N are free in the modal context. In the panes they run `focus-prev` and `focus-next`, and a key of the panes does not reach a modal. So the view can take both with no change of the keys of the panes.

Ctrl+R is the default key of `history-search` in the panes, and a second Ctrl+R moves the selection of an open history search up, unless the modal context binds that key. The modal context now binds Ctrl+R to `search-range`. The entries of the search view do nothing in the history search. So a key that the modal context binds to one of them does not count there, and a second Ctrl+R still moves the selection of the history search.

A terminal with no key protocol sends Ctrl+Enter as Enter. In such a terminal Ctrl+Enter runs `modal-run`, and Alt+Enter opens the review step.

`crates/mu-config/src/theme.rs` gets the part `modal-marked`, by the pattern of `modal-selected`. The view draws the colors of the game first, then the style of `modal-match` on the matched characters, then the style of a marked row, and the style of the selected row on top.

### D8: The built-in values of the TinyMUX family

The file `crates/mu-core/src/world/types/tinymux.toml` gets `quote.prefix = "@emit "`, `quote.max_bytes = 3000` and the escape table of 12 characters. The table is the list of the function `escape()` of TinyMUX. `pennmush` and `rhostmush` extend `tinymux` and set no quote value.

The record `explore.md` has these facts from the TinyMUX documentation: `@emit` evaluates its text, `\` before a character stops the evaluation of that character, and `%r` gives a line end. The game cuts a result that is longer than its buffer, with no error. The buffer of TinyMUX has 8000 bytes in the 2.13 releases and 32,768 bytes in the 2.14 builds. The value 3000 leaves room for the escape, and for a game of the family with a smaller buffer.

Two things prove these values. The live test of task 1.5 sends a group with each escaped character, and a group of the size of the limit, to the TinyMUX container of the repository. Task 1.1 reads the documentation of PennMUSH and of RhostMUSH for the same four facts. If a fact differs for one of the two games, the task stops, and the plan changes first: that type then sets an empty prefix, an empty escape table and `max_bytes = 0`.

The read of task 1.1 found the four facts in the help of both games. PennMUSH documents the same 12 characters for `escape()`, a buffer of 8192 bytes and a command line of at most 4096 bytes. RhostMUSH documents 11 of the 12 characters, without `$`, and a buffer of 4000 bytes by default. On RhostMUSH `\` escapes the next character of a text, so `\$` gives a plain `$` there. So both types keep the values of `tinymux`.

### D9: The spans and the metrics

The change adds no span and no metric.

- `SearchLines` has its span with `mu.search.examined`, `mu.search.matches` and `mu.search.indexed`. The handler adds the examined rows of each call of the journal. A line that a pattern drops counts in `examined`, so the span shows the cost of the patterns.
- A paced send is a series of calls of `Send`. Each call has its span on the server, and the queue of the client has its metrics.
- The core counts the changes that a listener gets, and a step of a paced send is one such change.
- The match of a pattern runs for each line of a search. That is a hot path, so it gets no span.

No text of a line, of a prefix or of a pattern goes into a log or a span. The warning of D2 holds the id of the world and a number.

### D10: The documentation and the model

`docs/src/content/docs/guides/client.md` gets a part on a quote: the entry, the marks, the range, the review step, the stop, and what a typed line does during a send. `docs/src/content/docs/guides/configuration.md` gets the table `quote`. Both pages state that a prefix such as `@emit ` makes the game evaluate the text, and that the escape table is what stops a line of another player from running as code with the rights of the character. `docs/src/content/docs/architecture/server-and-clients.mdx` gets the field `ic` and the quote values of `ListWorlds`.

`architecture/model.c4` names the rules of a quote and the paced send in the description of `mu-model`. The target architecture has no planned part for them, so no part changes its state.

### D11: What enforces each rule

| Rule | Enforced by |
|---|---|
| A reply to a request with `ic` holds only IC lines | The contract tests of `Journal` for both implementations, and the tests of `crates/mu-cli/tests/search.rs` |
| A dropped line counts as examined | The contract test `a_dropped_line_counts_as_examined`, and the test `a_search_through_dropped_lines` |
| No match of a pattern runs under the lock of the journal | The structure of `search_dropping`, and the contract test `a_match_outside_the_lock` |
| One call spends at most 1000 ms and one match on its patterns | The tests `a_call_that_passes_the_limit` and `a_slow_pattern_is_off_for_the_rest_of_the_call`, with the guard of the tests of `crates/mu-core/src/rules.rs`, which reads no clock |
| The limits of the table `quote` | The tests of `crates/mu-cli/tests/world_config.rs` |
| A built-in type sets no wait and no exclude pattern | The schema of a built-in type, and its test in `crates/mu-core/tests/world_config.rs` |
| A text of a quote is at most `max_bytes` bytes, or holds one line | The property test `a_group_is_under_the_limit_or_one_line` |
| A quote loses no line and adds none | The property test `the_texts_hold_each_line_in_order` |
| One text of a paced send is with the server at a time, and the next waits | The tests of `crates/mu-model/tests/paced.rs` with paused time |
| A text of a paced send enters no history and no editor | The tests `the_history`, `the_server_refuses_the_second_text` and `the_stream_ends_with_a_text_at_the_server`, and the property test `a_paced_send_loses_no_typed_text` |
| A text of a paced send never waits behind another text | The test `a_typed_text_with_no_answer` of `crates/mu-model/tests/paced.rs`, and the property test `a_paced_send_loses_no_typed_text` |
| A reload that changes one field of `quote` reaches the portal | The unit test `a_change_of_each_quote_field_is_live` of `crates/mu-core/src/world/mod.rs`, and the tests of `crates/mu-cli/tests/world_reload.rs` |
| A search for IC lines moves on and skips no line, in each direction | The property test `search_dropping_gives_each_kept_line_one_time` of `crates/mu-core/src/journal.rs` |
| The built-in values of `tinymux` give back each line as it was | The live test of task 1.5, which CI runs for a change of a built-in type |
| The built-in values fit PennMUSH and RhostMUSH | Review alone, with the read of task 1.1. No test sends a quote to such a game |
| The newest find wins, and an answer of an older find changes nothing | The test `three_quick_finds` of `crates/mu-model/tests/search.rs` |
| A client layer that binds `search-worlds` stays good | The test `a_layer_that_binds_the_entry` of `crates/mu-tui/tests/search_view.rs` |
| No line of an open range leaves the held lines | The tests `a_range_of_the_size_of_the_view`, `a_range_of_the_size_of_the_view_toward_newer_lines`, `a_find_key_during_a_range` and `typed_text_with_a_range_past_1000_lines` |
| A page under `docs/` names no issue and no commit | Review alone |
| A mark and a typed prefix stay in the client, and the rules of a quote in the core | The crate edges of `crates/mu-cli/tests/workspace_boundary.rs`, and review |

### D12: The search view is one screen over the lines around a line

The view keeps one screen, and it reads only the lines around a line of the core: `Around` of `crates/mu-model/src/state/search.rs`. That part holds lines in the order of the journal, reads older and newer lines in steps of 100, and holds at most 1000 lines. `draw_around` of `crates/mu-tui/src/view.rs` draws them as a pane draws a line. The change keeps both, and it removes the list of the view: its rows, its cut of a text, its reach in the bottom row and its scope.

The core changes in four places.

- The kinds. `SearchKinds` of `crates/mu-model/src/edge.rs` gets a fourth value for the IC lines. `Effect::SearchLines` carries the kinds as before, and `crates/mu-model/src/calls.rs` turns the fourth value into `ic` and no kind. So the search and the lines around a line get the IC lines by one path. `Core::around` takes the kinds, and `Around` keeps them for each later call.
- The newest lines. `Core::around_newest(world, kinds)` opens the lines around a line with one call from `SearchFrom::Newest`. The lines around a line belong to one world, so the view needs a world in focus.
- The search text. `Core::around_text(text)` keeps a `Query` in `Around`. `around_page` gives it to the function `line` of `crates/mu-model/src/state/search.rs`, which computes the matched characters of a line of a search today. So the style of a match needs no call, and the rule of a match is that of `crates/mu-config/src/matching.rs` on each side.
- The find. `Core::around_find(from, toward)` is a third target of the one call that the search state has out, beside the search and the lines around a line. It gives `Effect::SearchLines` with the text as the query, the kinds, the start `Before(from)`, `After(from)` or `Newest`, and the limit 1. An answer with no line that names a next place makes the next call from that place. An answer with a line that `Around` holds ends the find. An answer with another line opens the lines around that line, by the path of `Core::around`, and keeps the text. `Around` keeps the result of the last find, and `AroundInfo` gives it to the snapshot: whether a find runs, the found event, or the side that had no match. A new find replaces a find that waits, and the state drops the answer of a find that is no longer the newest.

The view asks for a find after each change of the search text, with `Before` one above the number of the selected line, so the selected line can be the match. `modal-run` and `search-older` ask with `Before` the number of the selected line, and `search-newer` asks with `After`. With no selected line the view asks with no start. When the snapshot names a found event, the view selects that line.

If a held line matches, a find still calls the server. One rule then covers each case. The call has the limit 1, so it ends at the first row that matches.

A find for a text that no line matches reads the journal to its end, in calls of at most 20,000 examined rows. The search of the change `search` does the same for a text with fewer than 100 matches. A newer find or a close of the view ends the series, and the view shows `searching` in between.

A find for IC lines has the limit 1 and the exclude patterns of the world. That is the third call that task 2.3 measures.

On `search-kinds` the view opens the lines around the selected line with the new kinds, through `Core::around`. With no selected line it opens the newest lines. Then it selects the line of that event, or the newest held line that is older, or the oldest held line.

The entry `search-worlds` stays in `ENTRY_NAMES` and in the registry, with an action that does nothing and a description that says so. The rule of the project on stored data covers the configuration files: a new build must open the files of an older build. A layer that names an unknown entry is a bad layer, and the project has no migration of a client layer. So the name stays, and only its default key goes.

The search of the core stays as it is: `Core::search`, `Core::search_more` and `Core::search_page`, for one world or for all worlds, with their requirements and their tests. The terminal client no longer calls it. The owner asked to leave what exists for a search of all worlds, for a later caller such as an MCP server.

Alternatives. The first plan of this change, marks on both screens: the owner used the view and chose one screen. A filter on the one screen, which hides each line that does not match: a range then takes lines that the player does not see, or the poses lose the lines between them. A find that looks in the held lines first: two paths then give one result, and each needs its tests. No entry `search-worlds`: a client layer that binds it becomes bad, and the change then needs a migration of configuration files. No search in the core: the owner asked to leave it.

## Risks / Trade-offs

- [A line of another player holds code of the game, and a prefix such as `@emit ` makes the game evaluate it with the rights of the character] → The escape table of the built-in type, the live test with each escaped character, and the text in both guide pages. A world with a prefix and no escape table has no such guard, and the guide says so.
- [The escape list of TinyMUX is wrong for a game of the family] → Task 1.1 reads the documentation of the two other games before their values ship, and D8 names the fallback.
- [A pattern of `quote.exclude` is slow on each line] → No match runs under the lock of the journal, so the server still writes each line of a game. The time limit of D2 ends each call, and the log names the pattern. The search for IC lines of that world stays slow until the user corrects the pattern.
- [A search for IC lines with 32 patterns takes long] → Task 2.3 measures it. If one call takes more than 500 ms, the task stops and tells the owner.
- [The client stops in the middle of a paced send] → The rest does not go, and no record of it stays. The guide says so. The player sees in the game which lines arrived.
- [A game changes a line on the way back: it compresses spaces, or it adds a name before the text] → Not solved. A quote goes as the prefix sends it, and the review step shows the lines before the send.
- [A pattern of `quote.exclude` drops a line that the player wants] → The kind `game lines` still shows each line of the game, and a mark works there.
- [A player who knows the list misses the overview of each match] → Enter and Ctrl+P walk the matches, each in its context. A list of matches can come back later as a view of the search of the core, which stays.
- [A find for a text with no match reads a large journal to its end] → Each call examines at most 20,000 rows, the view shows `searching`, and the next key ends the find. The decision page of the journal has the measured time of such a read.
- [A client layer binds `search-worlds`] → The name stays an entry that does nothing, so the layer stays good.
- [A player types a line and sends a quote before the server answers that line] → The core refuses the quote with a warning, and the review step stays open with its lines. A second Enter after the answer sends the quote.
- [A terminal sends Ctrl+Enter as Enter] → Alt+Enter is the second default key, and `[keys.modal]` takes another key.

## Migration Plan

None. The change alters no stored data: the journal keeps its format, and the two changes of the API are new fields. A layer of a world configuration from before the change has no table `quote` and reads as before.

## Requirement map

| Requirement | Decision |
|---|---|
| A request can ask for only the IC lines | D1 |
| The exclude patterns of a world drop its lines | D1, D2 |
| A pattern that fails counts as no match | D2 |
| A request for IC lines names no sent line | D1 |
| The limits of a call count the lines that a pattern drops | D1 |
| The exclude patterns of one call have a time limit | D1, D2 |
| The table quote sets how a world takes a quote | D3 |
| The escape table of a quote | D3 |
| The exclude patterns of a quote | D2, D3 |
| A later layer replaces a field of quote | D3 |
| The quote values of the built-in types | D3, D8 |
| Built-in types set only quirks and line rules | D3 |
| ListWorlds gives the quote values of each world | D3 |
| A reload applies the quote values of a changed world | D2, D3 |
| A fake world has the quote table of the global layer | D3 |
| A quote takes lines of the game of one world | D4 |
| A quote is plain text | D4 |
| With no groups each line is one text | D4 |
| Lines join into groups under the size limit | D4 |
| A line that is longer than the limit goes alone | D4 |
| A group keeps an empty line only inside it | D4 |
| A quote has limits | D4 |
| A quote says its counts before it goes | D3, D4 |
| A quote goes as a paced send | D4, D5 |
| A paced send gives its texts in order with a wait | D5 |
| A paced send has limits | D5 |
| A world has one paced send at a time | D5 |
| A paced send needs a connected world | D5 |
| A text of a paced send is no command and no history | D5 |
| A typed text waits for the end of a paced send | D5 |
| A refusal ends a paced send | D5 |
| The end of the stream ends a paced send | D5 |
| The entry send-stop ends the paced send of the world in focus | D5, D7 |
| A paced send that ends by itself gives no notice | D5 |
| A snapshot names each paced send | D5 |
| A search can ask for the IC lines | D12 |
| The lines around a line have kinds | D12 |
| The core opens the newest lines of a world | D12 |
| The lines around a line take a search text | D12 |
| The core finds the next line that matches | D12 |
| A find reads on and the newest find wins | D12 |
| The core reads the lines around a line | D12 |
| A page gives the lines around a line | D12 |
| A failed call of a search gives its reason | D12 |
| A snapshot says what a search holds | D12 |
| The entry search opens the search view | D12 |
| The search view shows the lines of one world | D12 |
| The newest line is at the bottom | D12 |
| A view with no line says why | D12 |
| The search row holds the search text | D12 |
| Typed text finds while the user types | D12 |
| The keys go to the next match | D7, D12 |
| The bottom row of the frame shows the state of a find | D12 |
| The matched characters show in each line | D7, D12 |
| The top row of the frame names the world, the kinds and the time | D12 |
| The keys move the selection | D12 |
| The view reads older and newer lines from the journal | D12 |
| Esc closes the search view | D12 |
| The search view closes with its world and its journal | D12 |
| The search view uses the modal context | D7, D12 |
| The search view takes the room next to the editor | D12 |
| A failed search says so | D12 |
| The kinds and the finds have modal entries | D7 |
| The entry search-worlds stays and does nothing | D12 |
| The entry quote opens the search view on the IC lines | D7 |
| A key marks a line of the game | D6 |
| A key starts a range and keeps it | D6 |
| A find or a change of the kinds keeps an open range as marks | D6 |
| The marks stay until the view closes | D6 |
| The frame counts the marked lines | D6 |
| A quote holds at most 1000 marked lines | D6 |
| A key opens the review step | D6 |
| The review step names what goes to the game | D4, D6 |
| The review step edits the prefix | D6 |
| Enter in the review step sends the quote | D6 |
| The review step moves with the selection | D6 |
| Esc drops an open range and leaves the review step | D6 |
| The marks have modal entries | D7 |
| A key cycles the kinds of line | D7, D12 |
| The top row counts the sends that wait | D5 |
| The top row shows a paced send | D5 |
| A marked row of the search view has a style | D7 |
| The default sequences of the panes | D7 |
| A quote group reaches the live TinyMUX game | D8 |
| A quote group of the size limit comes back whole | D8 |

## Reuse

- The condition of the one stream `main` goes into `SearchRequest::takes` of `crates/mu-core/src/journal.rs`, beside the kinds. So `crates/mu-core/src/journal/file.rs` needs no new statement. The function `search_dropping` calls `Journal::search` and adds no read of its own. Its contract tests go into `crates/mu-core/src/journal/contract.rs`.
- The exclude patterns use the compile function, `plain` and `cut` of the line rules: `crates/mu-core/src/rules.rs` and `crates/mu-config/src/ansi.rs`. The time of a match and its errors go through `Watch` and `MatchGuard` of the same file, which the line rules and the name patterns use. The change adds no regex crate. The handler reads the patterns of a world from `crates/mu-core/src/portal.rs`, as it reads the names of a world.
- The table `quote` follows `names.commands` and `names.patterns` in `crates/mu-core/src/world/names.rs`, `crates/mu-core/src/world/layer.rs`, `crates/mu-core/src/world/check.rs`, `crates/mu-core/src/world/merge.rs` and `crates/mu-core/src/world/resolve.rs`. The schema of a built-in type is the struct `Quirks` of `crates/mu-core/src/world/layer.rs`. A reload compares two worlds in `crates/mu-core/src/world/mod.rs`.
- The quote values of `ListWorlds` follow `line_break` and `name_commands` in `crates/mu-proto/proto/mu/v1/portal.proto` and `crates/mu-server/src/convert.rs`. The core keeps them beside `line_break` in `crates/mu-model/src/state/session.rs`.
- The rules of a quote are the new module `crates/mu-model/src/quote.rs` (new). It follows `crates/mu-model/src/texts.rs`, the module of the core that turns the text of an editor into sends.
- The paced send is the new module `crates/mu-model/src/state/paced.rs` (new). It sends through `Sends` of `crates/mu-client/src/sends.rs`, and its timer follows `Effect::RetryConfig` in `crates/mu-model/src/input.rs` and `crates/mu-model/src/calls.rs`.
- `Sends::released` of `crates/mu-client/src/sends.rs` says whether a world has a text with no answer. The paced send asks it before a start, so the queue gets no new function.
- The command `send-stop` follows `disconnect` in `crates/mu-model/src/commands.rs` and in the shared entries of `crates/mu-tui/src/registry.rs`. A text of a paced send leaves a list of `Sends` in `crates/mu-model/src/server.rs`, where the core handles each answer.
- The one screen of the search view is the view of the lines around a line that `crates/mu-tui/src/search_view.rs` and `draw_around` of `crates/mu-tui/src/view.rs` have. The change removes the list beside it and adds no second way to draw a line.
- The kinds, the newest lines, the search text and the find go into `Around` of `crates/mu-model/src/state/search.rs`. They use its one call `Effect::SearchLines` of `crates/mu-model/src/input.rs`, `SearchFrom::Newest` of that file, the function `line` that computes the matched characters, and `Query` of `crates/mu-config/src/matching.rs`. The find adds no call of the API.
- The entries `search-older` and `search-newer` follow `search-kinds` in `crates/mu-tui/src/registry.rs`, `crates/mu-config/src/entries.rs` and `crates/mu-tui/src/keymap.rs`.
- The marks, the range and the review step go into `crates/mu-tui/src/search_view.rs`, on that one screen. The mark of the top row goes beside the count of the waiting sends in `crates/mu-tui/src/view.rs`.
- The part `modal-marked` follows `modal-selected` in `crates/mu-config/src/theme.rs` and `crates/mu-tui/src/theme.rs`.
- The tests of the core go into `crates/mu-model/tests/quote.rs` (new) and `crates/mu-model/tests/paced.rs` (new), with the fake server of `crates/mu-model/tests/support/mod.rs`. The property tests use `proptest`, which the workspace has. The property test of the paced send follows the steps of the property test of `Sends` in `crates/mu-client/src/sends.rs`.
- The live test goes into `crates/mu-server/tests/live_games.rs`.

## Invariants

- I1: A text of a quote, as the game gets it, has at most `max_bytes` bytes, or it holds exactly one line. Enforced: `crates/mu-model/src/quote.rs`. Test: `a_group_is_under_the_limit_or_one_line`, a property test in `crates/mu-model/tests/quote.rs`.
- I2: Split each text of a quote at its line feeds, after the prefix. The parts of all texts are then the given lines with the escape applied, each one time, in the order of the sequence numbers, without each blank line at the edge of a text. A blank line inside a text stays. A line is blank by its text before the escape. Enforced: `crates/mu-model/src/quote.rs`. Test: `the_texts_hold_each_line_in_order`, a property test in `crates/mu-model/tests/quote.rs` that applies the escape forward and never undoes it, and whose generator also draws a white-space character as a key.
- I3: The plan of a quote and the quote itself give the same count of texts and the same count of lines for the same lines and the same prefix. The count of lines of a quote is the count of the parts of its texts, split at line feeds. Enforced: `crates/mu-model/src/quote.rs`. Test: `the_plan_counts_the_texts_of_the_quote`, a property test in `crates/mu-model/tests/quote.rs` whose generator puts blank lines between two lines of a group.
- I4: At most one text of a paced send is with the server, and the next text never goes before the answer and the wait. Enforced: `crates/mu-model/src/state/paced.rs`. Test: `the_wait_after_the_answer` in `crates/mu-model/tests/paced.rs`.
- I5: A wait that ends after its paced send ended sends no text. This also holds while the same world has a new paced send. Enforced: `crates/mu-model/src/state/paced.rs`. Test: `a_wait_of_an_ended_send_sends_nothing` in `crates/mu-model/tests/paced.rs`.
- I6: No text of a paced send enters the history of a world or the texts that wait for a client, in each order of answers, refusals, typed texts, stops and ends of the stream. Enforced: `crates/mu-model/src/server.rs`. Test: `a_paced_send_loses_no_typed_text`, a property test in `crates/mu-model/tests/paced.rs` that asserts I6 and I7 after each step.
- I7: A typed text that the core took during a paced send goes to the server or waits for the client. It is never lost. Enforced: `crates/mu-model/src/state/paced.rs`. Test: `a_paced_send_loses_no_typed_text`, the property test of I6, and `a_typed_text_survives_each_end` for each of the four ways a paced send ends.
- I8: A search with `only_main` changes no event of the journal, and gives no line with a stream other than `main`. Enforced: `crates/mu-core/src/journal.rs`. Test: `a_search_for_ic_lines_reads_only_main` in `crates/mu-core/src/journal/contract.rs`.
- I9: A failed match of an exclude pattern never fails a call and never drops a line. Enforced: `crates/mu-core/src/rules.rs`. Test: `a_pattern_that_backtracks_too_much` in `crates/mu-cli/tests/search.rs`.
- I10: No match of an exclude pattern runs while the lock of the journal is held. Enforced: `crates/mu-core/src/journal.rs`. Test: `a_match_outside_the_lock` in `crates/mu-core/src/journal/contract.rs`.
- I11: A call of `search_dropping` examines one line or more, and the next call starts after the last line that this call judged, so a search always moves on and skips no line. Enforced: `crates/mu-core/src/journal.rs`. Test: `search_dropping_gives_each_kept_line_one_time`, a property test in `crates/mu-core/src/journal.rs` that reads from the newest line, before a line and after a line, and `a_call_that_passes_the_limit` in `crates/mu-core/src/rules.rs`.
- I12: If a find is not the newest find, or the lines around a line are closed, its answer changes nothing. Enforced: `crates/mu-model/src/state/search.rs`. Test: `three_quick_finds` in `crates/mu-model/tests/search.rs`.
- I13: Each line that a find selects matches the search text, has the kinds of the view, and lies on the asked side of the line that the find started from. Enforced: `crates/mu-model/src/state/search.rs`. Test: `a_find_that_gives_a_line_far_away` in `crates/mu-model/tests/search.rs`.
- I14: While a paced send of a world runs, `Sends` holds at most one text of that world, and that text is the text of the paced send that is with the server. Enforced: `crates/mu-model/src/state/paced.rs`. Test: `a_paced_send_loses_no_typed_text`, the property test of I6, which asserts I14 after each step, and `a_typed_text_with_no_answer` in `crates/mu-model/tests/paced.rs`.

## Not covered

- A game that changes the text of a quote: runs of spaces that become one space, a name that the game puts before an emit, a line that the game wraps. The change sends the lines and does not compare what comes back.
- A quote whose lines hold a character that the character set of the world does not have. The server handles it as it handles a typed line.
- A line of more than `max_bytes` bytes that the game cuts. The line goes alone and uncut, and the game decides.
- The escape and the group edges in the review step. The review step shows the lines as text, and the top row gives the count of the sends.
- A paced send across a restart of the client. The rest does not go, and nothing records it.
- A world that reconnects during a wait. If the world is connected at the end of the wait, the next text goes. If not, the server refuses it, and the paced send ends.
- A pattern of `quote.exclude` that is slow on each line. The search for IC lines of that world then moves by a few lines for each call, and no part of the client says why. The log of the server names the pattern.
- A search of all worlds in the terminal client. The player gives another world the focus and searches there.
- A count of the matches, and a list of them. The view shows one match at a time in its context.
- A find that goes on from the oldest line to the newest line, or the other way. A find stops at the end of the journal with a note.
- A range across a find. A find keeps the open range as marks first, and the player starts a new range at the found line.
- A mark on a line that a restore of the journal removed. A new journal closes the view, and the marks go with it.
- Marks in a second client. Each client has its own marks.
- A top row that is too narrow for the mark of a paced send. The top row cuts its text as it does today.
- The values of PennMUSH and RhostMUSH against a live game. The repository has no container of these games.
