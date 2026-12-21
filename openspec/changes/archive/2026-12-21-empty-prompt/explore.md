---
name: empty-prompt
mode: short
status: adopted
recall: done
---
# Exploration: empty-prompt

## Problem

Question: What must mu do with a prompt that holds no visible text, so that it takes no row of the pane and no event of the journal?

Why: AresMUSH sends a keepalive that holds only a color reset, with no line end. The framer gives it as a prompt. The client then shows an empty last row, and the text moves up by one row. The server records each one as an event. In one journal, 3591 of the 3602 prompts of an AresMUSH world had no visible text, about half of all events of that world.

If nothing is done: The empty row comes back about every 45 seconds, the last line of the game looks late, and the journal of an AresMUSH world grows to about two times its useful size.

- K1: From 0.1.0, a change to the format of stored data ships a migration through an existing open-source library, and a build does not have to support a downgrade (rule emdksk4pxe).
- K2: The change edits no other change of `openspec/changes/`.
- K3: A test in a fake game comes first. A live game is not the first proof.
- K4: No sent line is treated as a possible password (record zvtgrwe9b3).

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The session is the only code that records a prompt, so one check there stops each empty prompt | A second writer still records empty prompts | tested | `rg 'EventKind::Prompt' crates -g '*.rs'` finds one `record` call in code that is no test: `crates/mu-core/src/session.rs:1804` | none: a fact of the code |
| A2 | No event refers to another event by its number, so the events can get new numbers | A reference points at a wrong event after the removal | tested | `Event` and `StoredEvent` in `crates/mu-core/src/event.rs` and `crates/mu-core/src/journal.rs` hold no number but their own and their origin. The images are kept by address in `crates/mu-server/src/images/store.rs`. The search index has the number as its row id, so the removal builds it again | none: a fact of the code |
| A3 | A client that sees another journal id reads the journal from its start | A client goes on at a number that now names another event, and misses events | tested | `Cursor::hello` in `crates/mu-client/src/events.rs:388`, and the requirement "A client resumes without a gap" of `event-journal` | none: a spec holds it |
| A4 | The move of an older journal file writes a new file, checks it, keeps a copy and renames last, so a failure leaves the old file as it was | A failure in the middle can lose the journal | tested | `migrate` in `crates/mu-core/src/journal/migrate.rs:239`, and the tests of `crates/mu-cli/tests/journal_migration.rs` | none: a spec holds it |
| A5 | The only journals that exist are those of the owner, so a removal of events can break the rule that no event goes away | Another player loses events with no choice | accepted | The owner in round 3: "we have no users but me, I'm fine with a breaking one time offline migration here. It just needs to be safely done once." | none: the design of the change holds it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Where does an empty prompt end? | In the server: it records no event for it | operator | no | yes | yes |
| C2 | What happens to a visible prompt when an empty one comes? | It stays. Only a prompt with visible text or a new line replaces it | operator | no | yes | yes |
| C3 | What is visible text? | The rule of the change activity-mark: a character that is not white space stays after the escape codes go. One shared function holds it | operator | no | no | yes |
| C4 | What happens to the empty prompts that a journal holds already? | The server removes them | operator | yes | yes | yes |
| C5 | How does a person notice a wrong drop? | A counter for each world, `mu.prompts.dropped`. No warning line and no log line | operator | no | yes | yes |
| C6 | Does the change repair a visible prompt that comes again after a keepalive with no GA? | No. It is a known limit | operator | no | yes | yes |
| C7 | What does a restore of an old backup do with its empty prompts? | It removes them too | operator | yes | yes | yes |
| C8 | How does the removal run? | As the migration to the journal format 4, in the list of the migrations that exists. The server runs it at its start, and `mu migrate --apply` runs it with no server. The file `<file>.format-3` keeps the old journal | agent | yes | yes | yes |
| C9 | Which numbers and which journal id do the events get? | Numbers with no gap, new hashes, and a new journal id if one event or more goes. With no empty prompt in the file, each of them stays | agent | yes | yes | yes |
| C10 | What proves that no other event is lost? | The server compares each kept event of the old file with the new file before the rename, and stops the move at a difference | agent | no | no | yes |
| C11 | Does a move or a restore say what it removed? | Yes: the line of the move, the line of `mu migrate --apply` and the output of a restore name the count, if it is above 0 | agent | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | yes | the journal gets the format 4 |
| adds | no | each part uses what exists: the list of `rusqlite_migration`, the hook of a migration, `plain` of `mu-config` and the counters of the session |
| hard | yes | the removal of events |
| visible | yes | the empty row goes away, and a move names what it removed |
| breaks | yes | events go away, and the numbers, the hashes and the journal id of a changed journal are new |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | the journal format 4 | not supported: the count of the migrations is the format | a file on another path keeps its format | a copy of the file keeps its format, and an older build refuses it | not supported: one file is one journal | a new file starts with the format 4 |
| N2 | the journal id | not supported: nothing renames an id | the file keeps its id | a copy has the same id, and the check "A journal behind the client resets the client" covers it | not supported | the removal of one prompt or more makes a new id |
| N3 | the number of an event | the removal gives a new number, with no gap | the number goes with its file | a backup keeps the number of its journal | not supported | a second removal finds no empty prompt and changes nothing |
| N4 | the origin of an event | never changes: it holds the journal id and the number at the first record | goes with the event | goes with the event | the origin still names the old journal, so an import can find a duplicate by the event id | not supported |

## Options

| choice | option | depends on | source |
|---|---|---|---|
| C4 | remove the empty prompts (chosen by the owner) | A2, A5 | clarify round 1 |
| C4 | keep them, and let the client core pass over them | none | clarify round 1, the recommendation that the owner did not take |
| C7 | the restore removes them (chosen by the owner) | A2, A5 | clarify round 3 |
| C7 | the restore gives the events of the backup back with no change | none | clarify round 3, the recommendation that the owner did not take |
| C8 | a migration to the format 4 in the existing list | A4 | `crates/mu-core/src/journal/migrate.rs:88` |
| C8 | a verb that the player runs one time, and no new format | none | an older build can then still write empty prompts into the cleaned file, and nothing says if a file is clean |
| C9 | new numbers, new hashes and a new journal id | A2, A3 | `crates/mu-client/src/events.rs:388` |
| C9 | keep the numbers with gaps, and the journal id | none | `walk` in `crates/mu-core/src/journal/file.rs:1067` and the requirement "A stream never skips a number" refuse a gap, so both must change |
| C9 | new numbers and the old journal id | A2 | a client that read event 100 goes on at 101, which is now another event |

## Walkthrough

1. The player starts a server of the new build on a journal of the format 3 with 7000 events, and 3591 of them are empty prompts. stderr shows one line:

   ```text
   the journal /home/aria/.local/share/mu/journal.db moved from format 3 to format 4 without 3591 prompts with no visible text, and the copy of the old file is /home/aria/.local/share/mu/journal.db.format-3
   ```

2. A client that was open sees a new journal id and reads the journal from event 1.
3. The game sends `Bryn waves.` and then a keepalive each 45 seconds. The last row of the pane stays `Bryn waves.`.
4. The game sends the prompt `HP 10> ` and then a keepalive with GA. The last row stays `HP 10> `.
5. The player looks at `mu.prompts.dropped` of the world in the collector. It grows by one for each keepalive.
6. Later the player restores a backup of the old build. stdout shows two lines:

   ```text
   /home/aria/mu-backup.jsonl: 3409 events restored to the journal 01KCWN2T8Q4M6R9V3X5Z7B1D0F
   /home/aria/mu-backup.jsonl: left out 3591 prompts with no visible text
   ```

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | The removal loses an event that is no empty prompt | designed-out | C10: a digest over each kept event of the old file must equal the digest of the new file before the rename. The copy `<file>.format-3` stays |
| R2 | A bug in the rule drops a prompt that a player needs | designed-out | C5: the counter shows the drops of each world. The shared function has a table of tests |
| R3 | An open client goes on at a wrong number after the move | designed-out | C9: the new journal id makes the client read from event 1 (A3) |
| R4 | A restored journal no longer equals its backup | accepted | The owner chose it in round 3. The backup file itself does not change |
| R5 | The session loop changes at the same time as the change about the reconnect rules | designed-out | The design names the file `crates/mu-core/src/session.rs`, and the edit is one match arm and one small function |

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A5, C4, C8, C9, `Cursor::hello`, `Inner::insert`, `walk` | O1 |
| old-data | N1 to N4, the formats 1 to 3, a backup of the versions 1 and 2, an anchor above 0 | O2 |
| evidence | each tested row against its file, and the answers of the owner in the three rounds | none |
| cells | C10 has hard no: a check that writes nothing. C5 and C6 store nothing | none |
| undecided | the steps 1, 2 and 6 of the walkthrough against C8, C9 and C11 | none |
| unasked | C11: the owner asked how a drop is noticed, for the prompts of a running game. The same reason holds for a removal | none |
| prior-art | the trigger adds is no, so no source is claimed | none |
| contradiction | C4 against K1: the rule asks for a migration, and the page about stored data says that a design names what happens to each value that the new format cannot hold | none |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C7 | The restore learns of the first empty prompt only after it wrote the events before it, and their hashes cover the old journal id | fixed | The restore first writes the whole backup as today and checks its chain. Then it runs the same removal as the migration, in the same transaction. The place is `FileRestore::finish` in `crates/mu-core/src/journal/file.rs:1663` | yes |
| O2 | C9 | A journal with an anchor above 0 has no genesis hash, so a new journal id does not reach its chain | refuted | The anchor keeps its hash, as in the move to the format 2, and the client compares the id of the first message and not the chain: `Rekey::new` in `crates/mu-core/src/journal/migrate.rs:457` | yes |

## Not yet specified

None.
