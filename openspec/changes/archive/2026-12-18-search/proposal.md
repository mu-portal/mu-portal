# Proposal

## Why

The change is tracked by issue #546.

The journal keeps each line of each world, but a client can only read the lines that it loaded. So the user has no way to find a line from an earlier day. This is the last change that the acceptance of Phase 2 (#548) needs.

The change also prepares three later changes and builds none of them: the shared input history (#165), the jump of a pane to a line (#428), and the selection of lines to send again (#504, which also needs #142).

## What Changes

- The API gets the call `SearchLines`. It reads the lines of one world or of each world from the journal, newest first, and gives the lines that match a query. A line is a line of the game or a line that the player sent, and the call can filter by that kind. Each result is the event of the journal itself.
- One match rule for the whole product: a text matches when it holds each word of the search text as one piece, in the order of the search text. The search of the journal uses it, and so does each list of the client.
- **BREAKING** for the user of the client: Ctrl+R, the list of commands, the help view and the completion of a command no longer match words in any order, and they no longer match scattered letters.
- The journal file gets an index for the search, and its format becomes 3. The server moves a file of an older format at its start and keeps a copy of the old file, by the rules of the journal migration. The index holds no text of a line, only the number of its event.
- The client core gets a search and a view of the lines around one line, behind the one interface that each client uses. The terminal client gets the search view, the entry `search`, and the default key Ctrl+F.
- The crate `nucleo-matcher` leaves the workspace, because no list has a loose match. The terminal client gets the crate `jiff` for the local date and time of a line.

What you notice:

- Ctrl+F opens the search view for the world in focus. `/search drag cav` opens it with that text. The list of commands holds `search`.
- With no text, the view lists the newest lines of the world. The newest line is at the bottom, next to the search row.
- The search runs while you type. `drag cav` finds `The dragon enters the cave.` and not a line where `cave` comes first. `drag` does not find `dark rage`.
- The match ignores case, unless the search text holds an uppercase letter. A letter with an accent does not match the letter with no accent. No character has a special meaning.
- Each row shows the date and the time of the line in the time zone of your system, as `2026-11-29 21:14`. A line that you sent has `> ` before its text.
- Tab cycles the kinds: all lines, game lines, sent lines. Ctrl+A switches between the world in focus and all worlds, and each row then names its world. Both are entries of `[keys.modal]`, with the names `search-kinds` and `search-worlds`.
- The view loads 100 matches. It loads 100 more when the selection reaches the oldest one, up to 1000. It shows no total count. The bottom row of the frame shows the day that the search reached, while older lines can still match.
- Enter shows the selected line among the lines of its world around it, with the colors of the game. Up and Down move line by line, and the view reads older and newer lines from the journal. Esc goes back to the results, and a second Esc closes the view. The pane does not move.
- The view does not follow new lines. A move of the focus closes it, and a restore of the journal closes it too.
- Ctrl+R: `bob page` and `pgb` no longer find `page bob`. `page bob` and `pag bo` find it. The rank stays: an equal text, then a text that starts with the search text, then the others.
- The list of commands, the help view and the completion: `fn` no longer finds `focus-next`. `foc nex` and `next` find it.
- The first start after the update takes longer, one time. A measurement with 2 million lines gave about 25 seconds for each million lines. The journal file grows by about 1.2 times the size of its text. The old file stays as `<file>.format-2`, and the server never deletes it.
- A record of a line costs more with the index. The measurement gave about 0.4 ms for a record, so about 2,700 lines a second.
- A search text has at most 1024 bytes. The search view takes no more, and the server refuses a longer query.
- A search for a text of 1 or 2 characters reads the lines one by one, because the index needs 3 characters. It fills the list from the newest line down.
- The search view needs 4 rows next to the editor. With less room, Ctrl+F does nothing. The help view lists `search` in the group `Scroll`.
- For a caller of the API: a call of `SearchLines` gives at most 200 lines, and 100 with no limit named. It examines at most 20,000 lines, and its reply says where the next call goes on. It refuses a world that the server does not have, a limit above 200, a query of more than 1024 bytes, and a kind of line that the API does not have.
- A client from before this change works with the new server. It has no search.

Not tested:

- The read of the time zone of the system. The crate `jiff` does it, and the tests give the view a fixed zone.
- The cost of a record and of the move. A task measures both, and no test holds a time.
- A hand edit of the index in the journal file. The check of the hash chain covers the events and not the index.

Differs from the issue: the issue leaves the scope and the form of the query open. The owner chose the world in focus with a key for all worlds, and words in order with each word as one piece.

Differs from the convention of the field:

- fzf and the lists of commands in most editors match scattered letters and take the words in any order. Here a word is one piece and the order counts. The search of the journal lists by time and cannot rank, so a loose match hides the real line among many others.
- A log search in a chat or game client usually takes a regular expression, as `/lastlog -regexp` of irssi and `/recall` of TinyFugue do. This change has plain text only.
- Most search views show a total count. This one does not, because a count needs a read of each line of the world.

Not in this change:

- A jump of the pane to a found line (#428).
- The input history on disk (#165). The call can read the sent lines of a world from the newest one, which is what that change needs.
- A selection of lines in the view and a send of them to the game (#504, #142). The view of the lines around a line names each line by the number of its event, so that change can add the selection.
- A filter by date or by stream, a regular expression, and an export of the results.
- A command of `mu` that searches from the shell.
- A scope for the call. #296 gives each call a scope, and `SearchLines` only reads.
- A search of prompts, of the login line, of system events and of the messages of a side protocol.

## Capabilities

### New Capabilities

- `text-match`: the rule that decides whether a search text matches a text, and which characters it marks.
- `line-search`: the call `SearchLines` of the API: the lines that it reads, its pages, its limits and its refusals.
- `search-view`: the search view of the terminal client: how it opens, its rows, its keys and the view of the lines around one line.

### Modified Capabilities

- `history-search`: the match takes the rule of `text-match`, with no loose match and no match in another order. The rank stays.
- `entry-view`: the filter of the entries takes the rule of `text-match`.
- `command-completion`: the matches of a name and of a value take the rule of `text-match`, with no loose match.
- `client-model`: the core searches the journal for a client and reads the lines around a line, and a change names the search.
- `journal-migration`: the current format is 3, a file of the format 2 moves to it, and the copy has the number of the old format in its name.
- `event-journal`: the check of a restart refuses a format after 3.
- `telemetry`: the span of a search carries its counts and no text of the query, and the span of a migration names the format 3.

## Impact

- `crates/mu-config`: the new module `matching` with the match rule. `mu-core` and `mu-model` both use it, and it is the one crate that they share.
- `crates/mu-core`: the trait `Journal` gets `search`, with contract tests for the memory journal and the file journal. The file journal gets the index and the migration to the format 3.
- `crates/mu-proto`, `crates/mu-server`, `crates/mu-client`: the call `SearchLines`.
- `crates/mu-model`: the search and the context behind the core interface. `rank.rs` loses the loose tier. `Cargo.toml` loses `nucleo-matcher`, and `deny.toml` loses its license exception.
- `crates/mu-tui`: the search view, the entries `search`, `search-kinds` and `search-worlds`, and the default keys. `Cargo.toml` gets `jiff`.
- `crates/mu-cli/tests/workspace_boundary.rs`: the lists of allowed crates.
- Stored data: the journal file of the format 3. A backup does not change, because it holds only the events.
- Documentation: `guides/client.md`, `guides/first-run.md`, `guides/journal-backup.md`, `decisions/journal-storage.md`, `decisions/input-editor.md`, `architecture/terminal-client.mdx` and `architecture/server-and-clients.mdx`, and the description of `mu-model` in `architecture/model.c4`.
