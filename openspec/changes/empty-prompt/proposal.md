# Proposal

## Why

An AresMUSH game sends a keepalive that holds only a color reset, with no line end. mu takes it as a prompt, so an empty row shows at the bottom of the pane, and the journal gets one event for each keepalive. In one journal, these events were about half of all events of the world. #616 tracks this change. The issue blocks the acceptance of Phase 2 (#548).

## What Changes

- The server records no event for a prompt with no visible text. So such a prompt takes no row, and a visible prompt stays on the screen when a keepalive comes after it.
- "Visible text" has the meaning that the change activity-mark gave it: a character that is not white space stays after the escape codes go. One shared function holds the rule for the server and for the client core.
- The new metric `mu.prompts.dropped` counts the dropped prompts of each world.
- **BREAKING**: the journal gets the format 4, which holds no prompt with no visible text. The move of an older journal file removes each of these prompts. The other events then get new numbers with no gap and new hashes, and the journal gets a new journal id. A journal with no such prompt keeps its id, its numbers and its hashes.
- **BREAKING**: `mu journal restore` leaves these prompts out too, with the same effect on the numbers, the hashes and the journal id.
- Before a move takes the place of the old file, the server compares each kept event with the old file. A difference stops the move, and the old file stays as it was.

What you notice:

- The last row of the pane of an AresMUSH world no longer goes empty between two lines.
- A visible prompt, such as `HP 10> `, stays until the next line or the next prompt with visible text.
- A prompt of only spaces or only color codes is dropped too. A prompt with a control character, such as a bell, is not, because the screen shows a sign for it.
- The first start of the new build moves the journal, with no flag and no question. `mu migrate --apply` and `mu doctor --fix` do the same with no server. The old file stays as `<file>.format-3`, and mu never deletes it.
- The line about the move names how many prompts went, if it is one or more. A restore prints a second line with that count.
- A client that was open before the move reads the journal from its start one time.
- After the move, a backup of the old build has other numbers and another journal id than the journal. It still restores.
- The old build does not open the moved file. It opens the copy.
- No warning and no log line names a dropped prompt. The metric is the only sign.

Differs from the convention of the field: a MUD client usually shows what the game sends and keeps a log of it as it came. Here a prompt that shows nothing leaves no trace but a count. A journal with a hash chain usually never removes an event. This change does it one time for each file, because the owner is the only user today and asked for it.

Not tested: no test runs against a live AresMUSH game. A fake game sends the same bytes.

No new term: the change adds no command, key, noun or verb. The glossary, the command reference and the decision page Command names stay as they are.

Not in this change:

- A visible prompt that comes again. If a game sends `Name: ` with no GA and then a keepalive, the server records `Name: ` with the color code as a second prompt. It looks the same on the screen, and it stays an event.
- The rule that a line of another source removes a prompt (#122).
- The framer of telnet. It gives the same prompts as today, and the session decides.
- A line with no visible text. An empty line of the game still shows and still is an event.
- The rules of the reconnect (#612, #617).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `event-journal`: a prompt with no visible text gives no event. The rules about the kept events and the journal id name the move to the format 4, and the check of a restart takes the format 4 as the current one.
- `terminal-client`: a prompt with no visible text changes nothing in the pane.
- `journal-migration`: the format 4 is the current format, and the move to it removes the prompts with no visible text.
- `journal-backup`: a restore leaves these prompts out.
- `data-migration`: the verb moves a journal to the format 4.
- `installation-doctor`: the check of the journal takes the format 4 as the current one.
- `telemetry`: the metric of the dropped prompts, and the span of a move to the format 4.

## Impact

- `crates/mu-config`: the shared function for visible text in `src/ansi.rs`.
- `crates/mu-core`: the prompt case in `src/session.rs`, the migration in `src/journal/migrate.rs`, and the format and the restore in `src/journal/file.rs` and `src/journal.rs`.
- `crates/mu-model`: `src/server.rs` uses the shared function, with no change of behavior.
- `crates/mu-proto`, `crates/mu-server` and `crates/mu-cli`: a new field of the answer to a restore, and the lines about a move and a restore.
- The pages about the journal storage, telemetry, stored data, the backup, the doctor and the architecture of the server.
- The change of the reconnect rules (#612, #617) can also edit `crates/mu-core/src/session.rs`. The change that lands second takes the edit of the first.
- No new dependency.
