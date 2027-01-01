# Proposal

## Why

A line rule puts a line into a stream, and a pane shows the lines of its streams. Today the server decides the streams of a line only at its arrival, and the journal keeps them. So a rule that a player adds or corrects applies only to new lines. The lines of last week stay where the old rules put them, and no command moves them. A search for the IC lines reads the same stored streams, so it keeps each old error too. Issue #984 tracks this change, in Phase 2, and the change closes it.

The stored streams are a result, and not a fact. The server can find them again from the text of the line and the rules. So the journal must keep the line as the game sent it, and the rules in use must give the streams.

## What Changes

- The rules in use decide the streams of each line, also of each older line. After a change of the rules, the server judges the lines of the world again.
- An open client reads its lines again at once after such a change, and each pane goes to its newest line.
- BREAKING: The journal gets the format 5, and a backup gets the version 3. An older build cannot read them. An event no longer holds its streams. It holds metadata, which is a small table of texts for a fact that mu cannot find out again.
- A table beside the events holds the streams under the rules in use. It is no part of the hash chain and of a backup, because the server can build it again.
- BREAKING: A script can no longer change, drop or move a line from the game before the journal records it. This changes only the Rust interface, because the Lua scripts of a user never had this function. The hooks for the lines of the player stay.
- The new decision page "The path of a line" says where each kind of work on a line belongs: before the game, in the record, in the view, or in a reaction.

This is a rule that a player adds today. The pages of last week then leave the pane of the scene and go to the pane of the pages:

```toml
# games/alpha.toml
[rules.pages]
pattern = '^\w+ pages: '
stream = "pages"
```

## Choices that the owner notices

- A line that no rule names goes to `main`. So do the lines of a world that is no longer in the configuration.
- A change of the rules never makes an older line unread. A line that was read stays read in its new stream, and an unread line stays unread. One limit stays: if an unread line moves into a stream in which a newer line was read, the line counts as read.
- Only a change that can change a stream makes a client read again, and `match_kib` counts as one. A new color, a new `ic` value or a new name of a rule does not.
- A client that was away during the change also reads its lines again at its next connect.
- The first start of the new build moves the journal file to the format 5, and a copy of the old file stays beside it. An older build cannot open the moved file.
- The first start judges each line of the journal one time. A later start with the same rules does not.
- The work after a change of the rules grows with the length of the journal. A pattern that needs more than 250 ms for one line is off for the rest of the older lines, and the log names it. The rule is on again for new lines.
- A judgement of an older line records no script error in the journal. The log gets one warning for each rule and world, with no text of a line.
- A change of the rules no longer ends a capture that is open.
- The metadata of one event has at most 4096 bytes. The server refuses more, and it never cuts a value. A key that starts with `mu.` belongs to mu. Today mu writes one key: `mu.reply` marks the reply to a hidden command.
- An unknown key stays in the journal and goes into a backup, so an older build loses nothing that a newer one wrote in the same format.
- A backup has the version 3. A restore reads the versions 1, 2 and 3.

## Differences from the convention of the field

- A MUD client usually runs its triggers only on a new line. Here the rules are a view of the journal, as a filter of a mail program that runs again over the old mail.
- An event store usually keeps the results of its rules in separate tables that it builds again after a change. This change does the same with the table of the streams.
- The limit of the metadata follows the message tags of IRCv3, which also refuse a longer value and do not cut it.

## Compatibility

The change ships a migration through `rusqlite_migration`, the library that the journal uses. The build opens files of the formats 1 to 4. The streams in an older file do not become part of the new events. The version 0.1.0 had no way for a script to set a stream, so each stored stream came from a line rule, and the rules in use give it again.

An older client works with the new server. It does not know the message about the change of the streams, so its stream ends and it connects again. It then keeps its old lines until it starts again.

Not tested against a live game.

## Not in this change

- A notice, a bell or a notification for a match: #931. It is the first reaction of the model.
- A rule that hides or rewrites a line in the view, and triggers that send: #59.
- Views and reactions of scripts: #60.
- Metadata that a script writes, and metadata in the clients.

## Documentation

- `decisions/path-of-a-line.mdx` (new): the four jobs on the path of a line, with a diagram.
- `decisions/lua-scripting.md`: what a script can do with a line, and where.
- `decisions/journal-storage.md`: the format 5, the metadata, the table of the streams and the cost of a change of the rules.
- `decisions/internal-streams.md`: the metadata marks the reply to a hidden command, and no script can name an internal stream.
- `decisions/presence.md`: what stays read after a change of the rules.
- `architecture/target.mdx` and the model in `architecture/`: the path of a line.
- `guides/configuration.md`: a rule also applies to older lines.
- `guides/journal-backup.md` and `guides/doctor.md`: the version 3 of a backup and the format 5.
- `glossary.md`: the metadata of an event, and the entries of the stream and of the line rule.

The change adds no client command and no verb, so the dictionary of the commands does not change. It gets one change note of the kind Changed. The hook that goes gets none, because no user could reach it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `event-journal`: the metadata of an event, streams that the rules in use give, the version of the streams in the first message, and the hash chain with no streams.
- `line-rules`: the rules in use decide the streams of each line, and a change of the rules judges each line again.
- `world-sessions`: the journal holds each line as the game sent it, and a hook changes or refuses only a line from the player.
- `player-names`: the metadata marks the reply of a hidden command.
- `client-connection`: a stream that ends for a change of the streams is no loss.
- `client-model`: a change of the streams fills the panes again and keeps the rest of the state, with an edit of the layout and the count of the loads.
- `terminal-client`: a change of the streams keeps an open modal, arrange mode, a drag of a border and the texts that wait.
- `device-presence`: a change of the streams keeps what was read.
- `journal-migration`: the move to the format 5.
- `journal-backup`: the version 3 of a backup, and a restore of the version 2.
- `data-migration`: `mu migrate` shows and runs the move to the format 5.
- `installation-doctor`: the check of the journal and the fix name the format 5.
- `telemetry`: the span of a migration names the format 5.

## Impact

`mu-core` changes the most: the event, the journal in memory and in a file, the migration, the rules, the hooks, the session and the portal. `mu-proto` gets one message, one field of the first message, and the metadata of a stored event. `mu-server` passes the change on to the open streams and to the presence. `mu-client` and `mu-model` read the lines again. `mu-cli` writes and reads the backup of the version 3. No dependency is new.
