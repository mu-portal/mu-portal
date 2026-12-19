# Proposal

## Why

The change is tracked by issue #504.

A scene pauses and starts again on a later day. The player who runs it reposts its last part, so that each player has the context. The client has those lines in its journal, but today the player copies them out of the terminal and pastes them line by line.

The owner used the search view of the change `search` and found its two screens too much: a list of cut rows, and behind Enter the lines around one row. The second screen alone does the work, and a range of poses needs the full text. So this change makes the search view one screen.

The change also builds the paced send, which sends several texts to a game one after the other with a wait. Issue #142 later calls it with a file or with a typed block, and this change builds neither of those two inputs.

## What Changes

- **BREAKING** The search view becomes one screen. It always shows the lines of one world in full text, in the order of the journal, as the lines around a line showed them. The search text no longer narrows a list. It marks the matched characters in each line, and it moves the selection to a match. The list of cut rows, the second screen behind Enter and the search of all worlds leave the view. `SearchLines` keeps its search of all worlds for other callers, and so does the search of the client core.
- The search view gets marks. The player marks lines of the game, one by one or as a range, and sends them back to the game through a review step.
- The search gets a fourth kind of line, the IC lines: a line of the game with no stream other than `main`, which no exclude pattern of its world matches. The server applies the kind in `SearchLines`, so it also covers lines that are in the journal already.
- The world configuration gets the table `quote` with `prefix`, `escape`, `max_bytes`, `wait_ms` and `exclude`. `ListWorlds` gives the first four to each client.
- The lines around a line of the client core get kinds of line, a search text that marks the matched characters, a read of the newest lines of a world, and a find of the next line that matches toward older or newer lines.
- The client core turns marked lines into sends: the text of each line with no color, each character of the escape table replaced, lines joined into groups under the size limit, and the prefix before each send.
- The client core gets the paced send: one text after the other, each after the answer of the one before it and a wait. It is a part of the one interface that each client uses, so the terminal client and the later Mac app share it.
- The built-in type `tinymux` gets values for a quote, and a live test sends a quote to the TinyMUX game of the repository. `pennmush` and `rhostmush` get those values from `tinymux`. A task reads the documentation of the two games first. If a fact differs, the plan changes before the values ship.
- A guide page tells how to quote, and states the risk of a prefix that makes the game evaluate the text.

The change does not build these things:

- The file input and the typed block of #142.
- An edit of the text of a marked line. The player edits only the prefix.
- The colors of the game in a quote. A quote is plain text.
- A quote of a line that the player sent, and a quote into another world than the world of the lines.
- A paced send that the server runs. If the client stops, the rest of a send does not go.
- Values for the built-in types `aresmush` and `evennia`. A later change adds them after a check of each game.
- A mark in the journal for a quoted line. The format of the stored data does not change, so the change has no migration. Issue #165 fills the input history from the journal, and it decides then how to tell a quoted group from a typed line.
- A mask or a filter for a line that the player sent. The decision of the owner on typed passwords stands.

What you notice:

- Ctrl+F opens the search view on the newest lines of the world in focus, each line in full text with its colors and its wrap, the newest line selected. Before, it opened a list with one cut row for each line.
- Typed text no longer hides the lines that do not match. It marks the matched characters in each line, and it moves the selection to the newest match at or before the selected line. The search row shows `type to find` while it is empty.
- Enter and Ctrl+P go to the next older match, and Ctrl+N goes to the next newer match. The new modal entries are `search-older` and `search-newer`. With no match, the selection stays, and the bottom row of the frame shows `no older match` or `no newer match`. While the server looks, it shows `searching`. A find reaches each line of the journal, so `narrow the search` no longer shows.
- Enter no longer opens a second screen, and one Esc closes the view.
- The top row of the frame holds the world, the kinds, and the date and the time of the selected line. The rows hold no date.
- The search of all worlds leaves the view, and Ctrl+A does nothing there. With no world in focus, `search` shows a warning and opens nothing. The entry `search-worlds` stays a known name that does nothing, so a client layer that binds it stays good and no configuration file needs a change.
- Ctrl+G, S, Q runs the new entry `quote`. It opens the search view on the kind `IC lines` for the world in focus. `/quote dragon` opens it with that search text. With no world in focus, `quote` shows a warning and opens nothing.
- Tab now cycles four kinds: all lines, game lines, IC lines, sent lines. Before, it cycled three. After Tab the view shows the lines of the new kind near the line that was selected.
- An IC line is a line of the game with no stream other than `main`. So pages and channel lines are out, and so is each line that one of your line rules gives a stream. Streams cannot tell command output, room OOC chat or connect messages from poses. For those you set `quote.exclude`, a list of at most 32 regular expressions, and a line that one of them matches is no IC line. A pattern that is slow makes the search for IC lines of that world slow, and the log of the server names it. It does not stop the server from writing the lines of a game.
- Ctrl+T marks or unmarks the selected line. Only a line of the game can be marked. A line that you sent cannot.
- Ctrl+R starts a range at the selected line. While you move with any move key, each line between the start and the selection shows as marked. Ctrl+R again keeps the range as marks. Esc drops an open range first, and only the next Esc closes the view.
- On the kind `IC lines` the view shows only IC lines, so a range takes the lines that you see. On the other kinds a range takes each line of the game between its ends.
- A find or a change of the kinds can move the view far away. So with an open range, typed text, Enter, Ctrl+P, Ctrl+N and Tab first keep the range as marks.
- The marks stay until the search view closes. A new search text and another kind keep them. The bottom row of the frame shows `13 marked`. A quote holds at most 1000 lines.
- A marked row has the style of the new theme part `modal-marked`.
- Alt+Enter or Ctrl+Enter opens the review step. Some terminals send Ctrl+Enter as Enter, and Alt+Enter works in each terminal. It shows only the marked lines, oldest first. Its top row holds `Quote`, the world, the count of the lines, the count of the sends and the wait. Its last row holds the prefix, which you can edit, or `no prefix`. Enter sends and closes the view. Esc goes back to the marks. A prefix that you edit stays until the view closes.
- With no setting, a quote has no prefix, no escape and no groups: each line is one send, an empty line is dropped, and the wait is 1000 ms. A game line with no prefix runs as a command in the game.
- With `quote.max_bytes` and a `line_break`, lines join into groups, and one send takes one group. A group is at most `max_bytes` bytes, as the game gets it. A line that is longer than the limit goes alone, and nothing cuts it. `max_bytes` takes 0 to 65536, and 0 means no groups.
- `quote.escape` is a table from one character to its replacement, with at most 32 keys. `quote.prefix` has at most 64 characters. `quote.wait_ms` takes 0 to 60000.
- A later layer replaces the whole value of a `quote` field, as it does for `names.patterns`.
- The type `tinymux` has `prefix = "@emit "`, an escape of `\` before each of the characters `%`, `\`, `[`, `]`, `{`, `}`, `;`, `,`, `(`, `)`, `^` and `$`, and `max_bytes = 3000`.
- During a paced send the top row shows `(sending 1/2)` after the world.
- A line that you type during a paced send waits until the send ends, and then it goes. The top row counts it in `(N waiting)`. A client command, such as `/send-stop`, runs at once.
- Ctrl+G, W, S runs the new entry `send-stop` for the world in focus. A refusal of the server, a lost connection and `send-stop` end a paced send. A notice says `the send stopped: 1 of 2 sent`. The rest is dropped and goes neither into the editor nor into the history.
- A world has at most one paced send. A second quote to that world is refused with a warning, and so is a quote to a world that is not connected. The review step then stays open with its lines.
- A quoted group does not enter the input history.
- A text of a paced send never runs as a client command. A line that starts with `/` goes to the game as it is.
- The hooks of the server see each send of a paced send as they see a typed line.
- For a caller of the API: the request of `SearchLines` gets the field `ic`. A request that sets it and names the kind of the sent lines is refused with `invalid_argument`. Each world of `ListWorlds` carries its quote values. No call is new, so the later table of scopes (#296) needs no new row.
- A client from before this change works with the new server. It has no quote.
- Not tested against a live game: the values of `pennmush` and `rhostmush`. A task reads their documentation, and no test sends a quote to such a game.
- Ctrl+T on a line that you sent shows a warning and marks nothing.
- The review step shows the lines as plain text. It does not show the escape or where one send ends.

Where the change differs from the convention of the field:

- fzf and similar lists mark a row with Tab. Here Tab cycles the kinds since the change `search`, so the mark is Ctrl+T.
- TinyFugue runs a `/quote` beside typed input, so a typed line goes between two quoted lines. Here a typed line waits for the end of the paced send, because the owner chose that.
- TinyFugue and MUSHclient send one command for each line. Here lines can join into one command, with the line break of the game, and the text is escaped for that.
- A pager such as `less` goes to the next match with `n` and `N`. Here each letter goes to the search text, so the keys are Enter, Ctrl+P and Ctrl+N. In the panes Ctrl+P and Ctrl+N move the focus between worlds, and in the search view they belong to the view.
- A text editor extends a selection with Shift and a move key. Here a range is a mode with its own key, because some terminals do not tell a key with Shift from the key alone.

## Capabilities

### New Capabilities

- `line-quote`: how the client core turns lines of the journal and the quote values of a world into the texts of a quote.
- `paced-send`: the send of several texts to one world, one after the other with a wait, with its progress, its early end and the typed lines that wait for it.

### Modified Capabilities

- `line-search`: `SearchLines` can give only IC lines, with the exclude patterns of each world.
- `world-config`: the table `quote` of a world, its limits and its sources, and the quote values of the built-in types.
- `world-sessions`: `ListWorlds` gives the quote values of each world.
- `search-view`: one screen with the lines of one world in place of the list and of the second screen, a search text that finds and marks in place of a filter, no search of all worlds, the fourth kind, the entry `quote`, the marks, the range, the review step, and what Esc does with an open range.
- `client-model`: the kinds, the search text and the find of the lines around a line, the read of the newest lines of a world, a search for IC lines, and the state of a find in the snapshot.
- `client-theme`: the part `modal-marked`.
- `terminal-client`: the top row shows a paced send, and the count of the waiting texts holds the typed texts that wait for its end.
- `key-sequences`: the default sequences `leader s q` and `leader w s`.
- `history-search`: a key of an entry of the search view still moves the selection of the history search, so Ctrl+R again moves it as before.
- `live-games`: a quote through the TinyMUX game.

## Impact

- `mu-proto`: one field in the request of `SearchLines`, and one message with the quote values in a world of `ListWorlds`. Both are additive.
- `mu-core`: the table `quote` in the world configuration, the built-in type `tinymux`, the search for IC lines of the journal with its drop test, and `mu world show`.
- `mu-server`: the handlers of `SearchLines` and `ListWorlds`.
- `mu-model`: the kind of IC lines, the lines around a line with their kinds, their search text and their find, the rules of a quote, the paced send, and the snapshot.
- `mu-tui`: the search view, which loses its list and its second screen, the keys, the theme part, and the top row. The tests of the removed scenarios go away.
- `mu-config`: the registry of the entries and the built-in theme.
- The documentation: the client guide, whose part on the search view is written again, and the configuration guide.
- No new dependency. No change of the format of the journal.
- Issue #142 builds on the paced send. Issue #165 gets a note about quoted groups in the journal.
