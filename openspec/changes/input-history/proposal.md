# Proposal

## Why

The change is tracked by issue #165. It closes no other issue.

The input history of a world is what Up, Down and Ctrl+R read. Today it is a list in the memory of the client, so it is empty after each start of the client, and a text that the player sent from another client never appears in it. The owner hit this twice. The owner wants the history filled at each fresh connect of a client, each reconnect of a world, each restart of the server or the client, and each re-attach of a client.

The journal of the server already holds each sent line, but in the form that the game got: the line break of the world in place of each line feed, `/me` in place of a typed `//me`, and the text after each Lua hook. A client command such as `/search dragon` is not in the journal at all. So the owner chose that the journal keeps each typed text as the editor held it, as an event of its own kind.

## What Changes

- The journal gets a new kind of event, `typed`: a text that the player sent or ran as a client command, exactly as the editor of a client held it. Its source is the player. The game never gets it.
- The API gets the call `RecordTyped`. It writes a `typed` event for a world and gives its sequence number. The world can be disconnected. In the scope table of #296 the call is `play`, like `Send`.
- `SearchLines` gets the kind of line `LINE_KIND_TYPED`. A request that names no kind gets the lines of the game and the sent lines, as before.
- The client core calls `RecordTyped` for each text that it adds to the history of a world through a send or a client command.
- The client core fills the history of a world from the `typed` events of the journal, through `SearchLines`. The fill runs at three times: at the start of the client, after the server gives a new journal, and for a world after the list of the worlds first gives it.
- A `typed` event of another client joins the history of a running client as the newest entry. A reconnect of a world and a restart of the server resume the event stream on the same journal, so the stream gives each missed `typed` event and no fill runs.
- A journal from before this change has no `typed` event. For a world with none, the fill reads the sent lines once and converts each one back to the form of the editor.
- The core gives a change that names the history, so a client can read the history again. The history search of the terminal client reads it again while it is open.
- The guide of the client and the architecture pages say that the server keeps the history.

The change does not build these things:

- A typed text that is not sent yet, across a restart or from one surface to another (#378). A draft that a send during a walk pushes into the history stays in the memory of the client, and so do the texts that a refused send gives back.
- A history for each device or each pane, and a search across them. The history stays one list for each world. A later change can store the device of each `typed` event once pairing gives a device an id, and add a filter by device to Ctrl+R.
- A mark of a quoted send in the journal. A quote is a paced send and no typed text, so it never gets a `typed` event.
- A mask or a filter of its own for a typed text. A `typed` event gets the mask that the session already puts on the stored password of the world in each event, and nothing more.
- The jump of a pane to a line (#428), and the selection of lines to send again (#504). The follow-ups #660, #674 and #675 of the search and the quote.
- A migration of the journal. The schema, the hash chain and the rows of an old journal do not change. The design states why.

What you notice:

- After a start of the client, Up gives the texts that you sent and the commands that you ran before, the newest first, up to 1000 for each world. Ctrl+R lists them.
- A text comes back exactly as you typed it: with its line breaks, `//me` as `//me`, and the text before any Lua hook changed it.
- A text that you send from another client appears in this client at once, as the newest entry. If you are in a walk with Up, the walk stays where it is, and Down reaches the new text before your draft.
- While the fill runs, Up and Ctrl+R give only the texts of this run of the client. The older texts then appear in one step. No row says that the history loads.
- If the fill fails, a warning says `the input history of alpha/aria did not load:` and the reason. The fill runs again after the next resume or reset of the stream.
- When the server gives a new journal, the history of each world empties and fills again from that journal.
- A journal from before this change gives the sent lines once. For those lines the line break of the world becomes a line break again, a sent `/x` comes back as `//x`, a send of each line on its own comes back as one entry for each line, and a line that a hook changed comes back changed. A `%r` that you typed as text comes back as a line break. Once a world has a `typed` event, its older sent lines are not in the history.
- A quote group of an old journal comes back as an entry of the history. A quote that you send after this change never enters the history.
- Each sent text is in the journal twice: as the line that the game got, and as the typed text. The journal grows by that much.
- A command that you run while no world has the focus goes into no history, as before.
- If `RecordTyped` fails, for example while the client lost the server, the text stays in the history of this run but is not there after the next start. No warning says so.
- `RecordTyped` refuses an empty text, a text of more than 65,536 bytes, a text with a control character other than a line feed, and an unknown world.

The change differs from the convention of the field in one place. A shell such as zsh keeps its history in a file of the user, and the history of a MUD client is a file on the computer of the player. Here the server keeps the history in its journal, so each client of the player reads the same history.

## Capabilities

### New Capabilities

- `input-history`: the history of the typed texts of each world. The server keeps each typed text in its journal, and the client core fills the history from it, keeps it current from the event stream, and shows no typed text in a pane.

### Modified Capabilities

- `line-search`: `SearchLines` reads a third kind of line, the typed texts.
- `event-journal`: a typed text has the source player.
- `client-model`: a change of the core names the history of a world.
- `history-search`: after the history grows, the open history search reads it again.

## Impact

- `crates/mu-proto/proto/mu/v1/portal.proto`: the call `RecordTyped`, `EVENT_KIND_TYPED` and `LINE_KIND_TYPED`.
- `crates/mu-core`: the event kind `typed`, its source, its record through the session of the world, and the kind of the search of the journal.
- `crates/mu-server`: the handler of `RecordTyped`, and the conversion of the new kind.
- `crates/mu-client`: the call `record_typed`.
- `crates/mu-model`: the history, the fill, the record of typed texts, the own events, and the change of the history.
- `crates/mu-tui`: the history search reads the history again on its change.
- Documentation: `docs/src/content/docs/guides/client.md`, `docs/src/content/docs/architecture/terminal-client.mdx` and `docs/src/content/docs/architecture/server-and-clients.mdx`.
- No new dependency. The format of the journal file and its version do not change.
