# Design

## Context

See proposal.md, Why. `explore.md` holds the choices C1 to C11 with who made them. Three facts of today shape the approach:

- `TelnetFramer` in `crates/mu-core/src/framer.rs` gives the unfinished text as a prompt at the end of a read, and at GA and EOR. A read of only ESC `[0m` adds bytes, so it gives a prompt. `on_bytes` in `crates/mu-core/src/session.rs` records each prompt as an event. No other code records one (explore.md, A1).
- The hash chain, the check at the open and the stream all need numbers with no gap. The hash before the first event covers the journal id.
- `crates/mu-core/src/journal/migrate.rs` moves an older journal file through a new file beside it. It checks the old chain first, checks the new chain, keeps a copy and renames last. The server start, `mu migrate --apply` and `mu doctor --fix` all call its `run`.

## Goals / Non-Goals

**Goals:**

- One rule for visible text, in one function, for the server, the migration, the restore and the client core.
- A removal of old events that cannot lose another event without an error.
- One removal routine for the migration and for the restore.

**Non-Goals:**

- No change to the framer, to the rule of the unfinished line in the client core, or to the terminal client.
- No tool that removes other events.
- No change to the lines of a backup. The version stays 2, because each line keeps its form.

## Decisions

### D1: The session drops the prompt

In `on_bytes` of `crates/mu-core/src/session.rs`, the case of a prompt asks for visible text before it records. With none, it records nothing and adds to the counter of D3. The framer does not know the world, so a drop in the framer cannot count for a world. The framer also keeps its text: the bytes of a keepalive with no GA and no EOR stay in the unfinished line, so the next line holds them as today. GA and EOR clear the unfinished line, as today. The login counts each byte before the framer, so a keepalive still counts there.

Nothing reaches the client, so the pane keeps its last row with no new rule in `crates/mu-model` or `crates/mu-tui`.

Alternative: the client core passes over the event. The journal then still grows, and the owner chose the server (C1).

### D2: One function says what visible text is

`has_visible_text(text: &str) -> bool` in `crates/mu-config/src/ansi.rs` is `!plain(text).trim().is_empty()`. `plain` gives the text as the screen shows it, so a control character is a sign on the screen and counts, and a part of an escape sequence at the end does not. `is_news` in `crates/mu-model/src/server.rs` holds the same rule today, written with `convert`. Both use `walk` with the map `SCREEN`, so `is_news` calls the new function with no change of behavior. The rule in the client core stays, because a client can meet a server of an older build.

The removal of D5 uses the same function. A later change of the rule does not clean an old journal again, because the file has the format 4 already. The comment of the function says so.

### D3: A counter shows each drop

`mu.prompts.dropped` is a sum with `mu.world`. A small method beside `dropped` in `crates/mu-core/src/session.rs` writes it, with the target of the metrics. It has no reason attribute, because there is one reason. The owner chose a counter and no log line (C5): a keepalive each 45 seconds floods a log. An unfinished text with no visible text can come at the end of more than one read, so the counter can count one text more than once. It counts prompts of the framer, as the journal did.

### D4: The journal gets the format 4

The four items of the page about stored data are:

1. The migration: from the format 3 to the format 4. The schema stays the same. The format 4 cannot hold a prompt of a game with no visible text, so the migration removes each one, and the copy keeps it. Each other value stays, but the number, the hash and the journal id change when a prompt goes. A file of the format 1 or 2 runs each migration that it lacks in one move.
2. The library: `rusqlite_migration`. `migrations()` in `crates/mu-core/src/journal/migrate.rs` gets one entry at its end, `M::up_with_hook` with a comment as its SQL and the routine of D5 as its hook. `FORMAT` in `crates/mu-core/src/journal/file.rs` becomes 4, and `chain_of` gives the same chain for the formats 2, 3 and 4.
3. The copy: `<file>.format-3`, as for each older format. The server makes it before the rename and never deletes it.
4. The test with old data: `crates/mu-cli/tests/fixtures/journal-format-3.db.hex` (new) with the five events of the other fixtures, and `crates/mu-cli/tests/fixtures/journal-format-3-prompts.db.hex` (new) with seven events, three of them prompts with no visible text. The build of the commit before this change makes both, by the steps at the head of `crates/mu-cli/tests/journal_migration.rs`.

The move runs at the server start, as each move before it. The server serves nobody during the move, so the move is offline. The player can also run it with `mu migrate --apply` and no server.

The rule that a migration loses nothing has one exception here. The owner decided it: "we have no users but me, I'm fine with a breaking one time offline migration here. It just needs to be safely done once." The copy still holds each removed event.

A new format stops an older build, which can write empty prompts again. So a file of the format 4 is clean for good.

Alternative: a verb that cleans the file one time, with no new format. Nothing then says if a file is clean, and the tests and the checks of a move do not cover it.

### D5: One routine removes the prompts

`remove_empty_prompts` in `crates/mu-core/src/journal/migrate.rs` takes the connection inside a transaction. A new file has no `meta` row, so the routine does nothing there. Otherwise it does this:

1. It counts the prompts of a game with no visible text. With none, it changes nothing.
2. It makes a new journal id. With the anchor 0, the chain starts at the genesis hash of that id. An anchor above 0 keeps its hash, as in the move to the format 2.
3. It reads the events in the order of their numbers, in pages, so the memory does not grow with the journal. Each page starts after the last old number that the routine read. The size of a page is a parameter, so a test can use small pages. It deletes each empty prompt. It gives each other event the next number and the hash of `link` with the key and the origin that the event has. A new number is never above the old one, and the events before it moved already, so no two events ever have one number.
4. It writes `journal_id`, `anchor_hash`, `last_seq` and `last_hash` into `meta`.
5. It clears the index of the lines with the command `delete-all` of FTS5, and fills it with `fill_index`. The table is contentless, and the documentation of FTS5 (section 6.4, read on 2026-12-21) says that the command works for such a table.

The origin of each event stays, so it names the old journal and the old number. A world whose only events were empty prompts keeps its row in `worlds`. Its next event uses the same key, and a rename to its id is refused, as for a world with events. A journal that a server wrote does not reach this state, because each connection records an event too.

Alternative: a second table and a rename, as for the format 2. It works too, but it needs a second copy of the definition of the table and more disk, and the update in place needs neither.

### D6: A removal gives a new journal id

A client keeps the journal id and the last number that it read. With the same id and a last number that is not lower, it goes on at the next number. After a removal, that number names another event. With another id, `Cursor::hello` in `crates/mu-client/src/events.rs` starts again from event 1, which is the rule for a new journal. So the id changes when a number can change, and only then.

### D7: The move compares the events of the two files

The check of the new chain proves that the new file agrees with itself. It does not prove that the removal took only the empty prompts. So `content_of` in `crates/mu-core/src/journal/file.rs` reads each event of a file in order. It gives the count of the empty prompts and the count and the SHA3-512 digest of the others. The removal and the comparison ask one function if an event is an empty prompt: the kind is a prompt, the source is the game, and the text is not visible. An error in that function passes the comparison, so the property test decides on its own which events stay. The digest covers the id, the origin, the world id, the kind, the source, the text, the time, the depth and the streams, each with its length. It does not cover the number, the hash or the key of the world, because a move changes them.

`migrate` reads the content of the old file before it closes it, and the content of the new file after the check of its chain. The move fails with `OpenError::Migrated` if a digest or a count differs, if the new file holds an empty prompt, if the number of the anchor differs, or if the journal id does not follow D6. It compares the anchor and not the first number, because a journal that loses each of its events has no first number. This replaces the present check of equal numbers. It runs only in a move and in a restore, so a normal start does no more work than today.

A correct removal never fails the comparison, so a test needs a wrong one. `migrate` takes the list of the migrations as a parameter, and `FileRestore` holds its removal routine as a function. The tests give each one a removal that also deletes a line and writes a valid chain.

### D8: The restore uses the same routine

`FileRestore` in `crates/mu-core/src/journal/file.rs` writes each event of the backup as today and checks it against the chain of the backup. So a changed line still names its line, also the line of an empty prompt. `finish` first checks the end of the chain of the backup. Then it reads the content of the new file, runs the routine of D5 in the same transaction, and compares the content as in D7. With no empty prompt, the restored journal is the same as today.

`Restore::finish` then gives a new struct with the head of the journal and the count of the removed prompts. `RestoreJournalResponse` in `crates/mu-proto/proto/mu/v1/portal.proto` gets the field `dropped_prompts = 3`, and its field `events` counts the events of the restored journal. An older server never sets the new field, and an older verb ignores it, so the API change is not breaking.

### D9: A move and a restore name what they removed

`Migrated` in `crates/mu-core/src/journal/migrate.rs` gets the count of the removed prompts. The line of the server and the line of `crates/mu-cli/src/migrate_verb.rs` name it if it is above 0. `crates/mu-cli/src/journal_verb.rs` prints a second line after a restore. The server also logs a restore that left out a prompt, with the count and the new journal id, because the answer of the call can get lost. One function in `crates/mu-core/src/journal/migrate.rs` makes the words of the count for the four lines: `1 prompt with no visible text`, or `3 prompts with no visible text`. The list of `mu migrate` with no `--apply` reads only the header of the file, so it names the two formats and no count.

The span `journal.migration` stays as it is. The change adds no entry point, no exit point and no seam, so it needs no new span.

### D10: The order of the work and the files

The edit of `crates/mu-core/src/session.rs` is one match arm and one small method. The change of the reconnect rules (#612, #617) can edit the same file. The change that lands second rebases onto the first.

### Source files

- `crates/mu-config/src/ansi.rs`
- `crates/mu-core/src/session.rs`
- `crates/mu-core/src/journal.rs`
- `crates/mu-core/src/journal/file.rs`
- `crates/mu-core/src/journal/migrate.rs`
- `crates/mu-model/src/server.rs`
- `crates/mu-proto/proto/mu/v1/portal.proto`
- `crates/mu-server/src/backup.rs`
- `crates/mu-server/src/service.rs`
- `crates/mu-cli/src/journal_verb.rs`
- `crates/mu-cli/src/migrate_verb.rs`

## Risks / Trade-offs

- [The rule drops a prompt that a player needs] → D3 counts each drop, and a table of tests holds the rule.
- [The removal loses another event] → D7 stops the move, and the copy of D4 keeps the old file.
- [The move of a large journal takes long and needs disk for three files] → The same as each move before it. It runs one time.
- [A restored journal does not equal its backup] → The owner chose it (C7). The backup file does not change, and the output names the count.
- [A client reads a long journal again from its start after the move] → One time for each client.

## Migration Plan

The first start of the new build moves the file. To go back, stop the server, move the journal file away and put `<file>.format-3` in its place, as the guide of the backup says for each move.

## Requirement map

| Requirement | Decision |
|---|---|
| A prompt with no visible text gives no event | D1, D2 |
| The journal file keeps each event across a restart | D4 |
| Each journal has a journal id | D6 |
| The check of a restart reads the journal file | D4 |
| A prompt with no visible text changes nothing in the pane | D1 |
| The server moves an older journal file to the current format | D4, D5, D6 |
| A migration keeps a copy of the old file | D4 |
| The server reports a migration | D4, D9 |
| The move to the format 4 removes each prompt with no visible text | D2, D4, D5 |
| A move that removes a prompt gives the journal a new id | D5, D6 |
| A move that loses another event fails | D7 |
| A move names the count of the removed prompts | D9 |
| A journal file of a format that is too new stops the start | D4 |
| mu journal restore puts a backup in the place of an empty journal | D8 |
| A restored journal keeps the identity of the backup | D8 |
| A restore ends each open stream | D6, D8 |
| A restore leaves out each prompt with no visible text | D5, D8, D9 |
| mu migrate lists and writes nothing | D4 |
| mu migrate --apply runs each pending migration | D4 |
| The check of the journal reports its migration state | D4 |
| mu doctor --fix runs each fix that it can | D4 |
| A span for a migration of the journal | D4, D9 |
| The metric of the dropped prompts | D3 |

## Reuse

- `has_visible_text` uses `plain` of `crates/mu-config/src/ansi.rs`, the text that the rules and the search match on.
- The counter follows `dropped` in `crates/mu-core/src/session.rs`.
- The migration is one more entry of `migrations()` in `crates/mu-core/src/journal/migrate.rs`, which the crate `rusqlite_migration` runs.
- `remove_empty_prompts` uses `stored_of`, `link`, `genesis` and the columns of `crates/mu-core/src/journal/file.rs`, and `fill_index` of `crates/mu-core/src/journal/migrate.rs`.
- `content_of` uses the crate `sha3`, as the hash chain of `crates/mu-core/src/journal/file.rs` does.
- The new fixtures `crates/mu-cli/tests/fixtures/journal-format-3.db.hex` (new), `crates/mu-cli/tests/fixtures/journal-format-3-prompts.db.hex` (new) and `crates/mu-cli/tests/fixtures/journal-backup-v2-prompts.jsonl` (new) follow `crates/mu-cli/tests/fixtures/journal-format-2.db.hex` and `crates/mu-cli/tests/fixtures/journal-backup-v1.jsonl`.
- The tests of the session in `crates/mu-core/tests/empty_prompt.rs` (new) use the fake game and the helpers of `crates/mu-core/tests/support/mod.rs`.
- The tests of the screen use `on_game` of `crates/mu-cli/tests/client.rs`.

## Invariants

- I1: The server records no prompt of a game with no visible text. Enforced: `crates/mu-core/src/session.rs`. Test: `a_keepalive_of_only_a_color_code_gives_no_event` and `a_prompt_of_only_spaces_gives_no_event` in `crates/mu-core/tests/empty_prompt.rs`.
- I2: A move or a restore keeps each other event with each of its fields, in the same order. Enforced: `crates/mu-core/src/journal/file.rs`. Test: `any_mix_of_events_moves_whole` and `a_move_that_loses_a_line_keeps_the_old_file` in `crates/mu-core/src/journal/migrate.rs`, and `any_mix_of_events_restores_whole` and `a_restore_that_loses_a_line_is_refused` in `crates/mu-core/src/journal/file.rs`.
- I3: The journal id changes exactly when a prompt goes. Enforced: `crates/mu-core/src/journal/migrate.rs`. Test: `a_removal_gives_a_new_journal_id` and `a_journal_of_the_format_3` in `crates/mu-cli/tests/journal_migration.rs`, and `each_condition_of_the_comparison_refuses` in `crates/mu-core/src/journal/migrate.rs`.
- I4: A move that fails leaves the journal file with its old bytes. Enforced: `crates/mu-core/src/journal/migrate.rs`. Test: `a_move_that_loses_a_line_keeps_the_old_file` in `crates/mu-core/src/journal/migrate.rs` and `a_migration_that_fails_on_the_new_file_keeps_the_old_file` in `crates/mu-cli/tests/journal_migration.rs`.
- I5: The numbers of a journal have no gap after a removal. Enforced: `crates/mu-core/src/journal/file.rs`. Test: `any_mix_of_events_moves_whole` and `a_removal_at_the_edges_of_a_page` in `crates/mu-core/src/journal/migrate.rs`.

## Not covered

- A visible prompt with no GA that a keepalive follows. The framer gives `Name: ` again with the color code, and the server records it (C6).
- A prompt of characters that draw nothing but are not white space, such as U+200B. The rule of activity-mark counts them as visible.
- A very long row of keepalives with no GA and no line between them. Their bytes stay in the unfinished line, and the framer cuts that line at 64 KiB into a line event. With ESC `[0m` each 45 seconds, that takes about 8 days and gives one empty line. This happens today too.
- A line with no visible text, because an empty line of a game is part of its text.
- An empty prompt that a server of an older build sends to a new client. The client shows it as before, until that server restarts with the new build.
- Two moves at the same time. The lock of the journal file stops the second, as today.
