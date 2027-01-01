---
name: older-streams
mode: full
status: adopted
recall: done
---
# Exploration: older-streams

## Problem

Question: How do the streams of older lines follow the line rules in use?

Why: A rule that a player adds or corrects acts only on new lines. Pages and channel lines from before the rule stay in `main`, so a pane does not show them, and a search for IC lines does.

If nothing is done: Each correction of a rule leaves the older lines wrong for good, because no command runs the rules again.

- K1: The hash chain of the journal covers the streams of each event.
- K2: A line of an internal stream keeps that stream, because only mu knows that it asked for the line.

## Parts

- The journal: format 5 with metadata in the place of the streams, and its migration
- The backup: version 3 with metadata, and the restore of the versions 1 and 2
- The side table with the streams of the rules in use
- The rules: one judgement for new and older lines
- The clients: reading again after a change of the rules
- The read positions across a change of the rules

## Facts

<!-- F1, F2. The source is a path, a command or a link -->

| id | fact | source |
|---|---|---|
| F1 | The rules run one time, before the record, and the journal keeps the streams. | crates/mu-core/src/session.rs, `on_bytes` |
| F2 | The hash of an event covers the count and each name of its streams. | docs/src/content/docs/decisions/journal-storage.md |
| F3 | The server finds the names of players when it sends an event, with the names of the configuration of that moment. | openspec/specs/player-names/spec.md, `The journal does not store names` |
| F4 | The Lua host gives no streams, today and in the release 0.1.0. | `git grep -n streams v0.1.0 -- crates/mu-core/src/lua.rs`, and the same search on the branch |
| F5 | One line costs 1.0 µs with 3 rules, 2.6 µs with 23 rules and 7.0 µs with 63 rules. | a temporary example over 200,000 lines, release build |
| F6 | The index of the lines is a table outside the hash chain, because it holds nothing that the events do not hold. | docs/src/content/docs/decisions/journal-storage.md |
| F7 | Later signatures cover the hash of the last event. | docs/src/content/docs/decisions/journal-storage.md |
| F8 | A read position is one number for each world and stream, and a line is read if one of its streams has a position at or above its number. | crates/mu-model/src/state/sight.rs, `Person::read` |
| F9 | A client that resumes on the same journal id keeps its events. | openspec/specs/event-journal/spec.md, `A client resumes without a gap` |
| F10 | A line that a script hid is not in the journal, but a capture counts it. | crates/mu-core/src/session.rs, `on_bytes` |
| F11 | The backup has the version 2, and a restore still reads the version 1. | crates/mu-cli/src/backup_format.rs |
| F12 | The client applies the styles of the rules when it shows a line, so a change of a color reaches older lines already. | crates/mu-model/src/state/line_styles.rs, `lay` |
| F13 | Only tests have a hook on a line from the game, and only tests have a handler. | `rg 'fn on_game_line' crates` and `rg '[.]handler[(]' crates` |

## Assumptions

<!-- A1, A2. The status is open, tested, accepted or broken. The memory is the id of the engram record, or none: <reason> -->

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | Each stored stream but `__player_names` came from a rule. | The migration loses a choice that nobody can find again. | tested | F4 | none: the design holds it |
| A2 | A pass over the lines of a world at a change of the rules is fast enough. | A reload waits for a long time. | accepted | F5: about 7 seconds for a million lines with 63 rules | none: the design holds it |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | How do older lines get their streams? | The server applies the rules in use each time it sends a line or searches the journal. | operator | yes | yes | yes |
| C2 | What does an open client do after a change of the rules? | It reads its lines again at once. | operator | no | yes | yes |
| C3 | What happens to a line that no rule names, and to a world that left the configuration? | The line goes to `main`, and so does each line of such a world. | operator | no | yes | yes |
| C4 | Can a change of the rules make an older line unread? | No. | operator | no | yes | yes |
| C5 | What does the journal store in the place of the streams? | Format 5 stores metadata, a key with a value. A key holds only what mu cannot work out again from the text and the configuration. | operator | yes | no | yes |
| C6 | Who owns a key? | A key that starts with `mu.` belongs to mu, and the spec names each one. This change writes only `mu.reply`. Metadata from scripts and in the clients is left out. | operator | yes | no | yes |
| C7 | What happens to a key that a build does not know? | The hash chain covers it, and the build keeps it and passes it on in a backup. | operator | yes | no | yes |
| C8 | Does a line that a script hid count in a capture? | The question went with C19: no script hides a line of the game before the journal, so each such line is there and counts. | operator | no | no | yes |
| C9 | What happens to the unread state of a line that moves to another stream? | The line keeps it: read stays read, and unread stays unread. | operator | no | yes | yes |
| C10 | How much metadata can one event have? | At most 4 KiB for all keys and values together. A value is text. A write above the limit is refused and never cut. | operator | yes | no | yes |
| C11 | Which change of the rules makes a client read again? | Only one that can change a stream. A client that was away reads again when it comes back. | operator | no | yes | yes |
| C12 | Does a read of older lines record script errors? | No. | operator | no | yes | yes |
| C13 | What does a slow rule do on older lines? | One match above 250 ms turns the rule off for the rest of that read. | operator | no | yes | yes |
| C14 | Which streams does a read give that starts inside a capture? | The same ones as a read from the start. | operator | no | yes | yes |
| C15 | Where are the streams of the rules in use? | In a side table of the journal file, outside the hash chain and the backup, with a note of the rules that built it. | operator | no | no | yes |
| C16 | What happens to an unread line that moves to a stream with a newer line that was read? | It counts as read, because a stream has one position. | operator | no | yes | yes |
| C17 | What happens to the hook that runs on a line from the game? | The whole hook goes, not only its streams. Only tests use it. Hooks on a line from the player stay. | operator | no | no | yes |
| C18 | Does a change of the rules end a capture? | No. Each line, older or new, has the streams that the new rules give it from the start of its connection. | operator | no | yes | yes |
| C19 | Can a rule or a script change what the journal records from the game? | No. The journal holds the line as the game sent it, with the password masked. A line that a later rule hides stays in the journal. | operator | yes | yes | yes |
| C20 | What does a view of a line, such as its streams, rest on? | Only the journal and the rules in use: no clock, no stored variable and no sending. The lines that the player sent are in the journal too, so a view can follow a mode. | operator | yes | no | yes |
| C21 | When does a reaction to a line run, such as a notification or a sent command? | At most one time, only for a new line, and after its view. A crash of the server can lose one. This change builds no reaction. | operator | yes | yes | yes |
| C22 | Which change builds what? | This one: the view for the streams, the end of the hook, and the model in the decision pages. Issue 931: the first reaction. Issue 59: hiding, and triggers that send. Issue 60: both for scripts. The colors stay in the client. | operator | no | no | yes |

## Options

<!-- Two rows or more for each choice with hard: yes. One of them does not take for granted what the others do. depends on holds assumption ids, or none -->

| choice | option | depends on | source |
|---|---|---|---|
| C1 | The rules in use decide at each read | A2 | F3 |
| C1 | A command writes new streams into the journal | none | the issue |
| C5 | Metadata for what mu cannot find again | A1 | P1 |
| C5 | Keep the streams of the record, and ignore them | none | F2 |
| C6 | A prefix for the owner of a key | none | P1 |
| C6 | One field for the internal streams only | none | openspec/specs/line-rules/spec.md |
| C7 | An unknown key stays and is covered by the chain | none | P1 |
| C7 | An unknown key is an error, so each new key needs a format | none | crates/mu-core/src/journal/migrate.rs |
| C10 | One limit in bytes for a line, with no cutting | none | P1 |
| C19 | The journal holds the line of the game, and a view changes what shows | none | P2 |
| C19 | A hook changes or drops the line before the journal | none | docs/src/content/docs/decisions/lua-scripting.md |
| C20 | A view rests only on the journal and the rules | none | P2 |
| C20 | A view can read variables, and its result is stored | none | docs/src/content/docs/decisions/lua-scripting.md |
| C21 | At most one time, and a crash can lose one | none | P2 |
| C21 | At least one time, with a stored place, and a crash can repeat one | none | P2 |
| C10 | No limit | none | the size of a line has no limit in the journal today |

## Stored names

<!-- N1, N2. Each thing whose name or key is stored, and what happens for each event. "not supported: <reason>" is an answer -->

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | A metadata key such as `mu.reply` | not supported: the spec fixes the name of each key of mu | stays with its event | a backup and a restore keep it | not supported: a key is there one time for each event | the same key has the same meaning |
| N2 | The world of a row of the side table | the row names the number of the event, so nothing changes | not supported: a world does not move | a backup leaves the table out, and a restore builds it | not supported: worlds do not merge | the rules of the new world decide |
| N3 | The stream of a read position | the lines get the new name at the change of the rule, and the position goes with the lines that were read | the same as renamed | not in a backup | the highest read line decides, as C16 says | the old position is still there |

## Prior art

<!-- P1, P2. The verdict is adopt, wrap, borrow, build or not-searched. A source is an https link that was opened -->

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | Metadata on a line of a chat protocol | borrow | none: the known specification was opened directly | https://ircv3.net/specs/extensions/message-tags | Keys with a prefix for their owner, optional text values, each key one time, a limit of 4094 bytes for each writer, and no cutting |
| P2 | Views that can be built again, and effects that run one time | borrow | event sourcing replay side effects projections rebuild | https://wiki.mudlet.org/w/Manual:Trigger_Engine, https://spatie.be/docs/laravel-event-sourcing/v5/advanced-usage/replaying-events | A replay builds the views again and never runs the reactions |

## Walkthrough

1. The game sent `Bob beeps you.` last week, and no rule named it. The line shows in `main`, and the pane `pages` does not have it.
2. The player adds the rule `beep` with `pattern = '^(\w+) beeps you\.$'` and `stream = ["pages", "main"]`, and runs `mu config reload`.
3. The open client reads its lines again. The pane `pages` now holds `Bob beeps you.` at its place in time, and each pane shows its newest line.
4. No world gets the mark `*`, because the player read the line before.
5. The player searches for the IC lines. The result does not hold `Bob beeps you.` any more.
6. The player removes the rule and reloads. The line is in `main` alone again.

## Risks

<!-- R1, R2. The outcome is tested, designed-out or accepted -->

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A migration loses data. | designed-out | The server checks the old chain, compares each field, and keeps a copy of the old file |
| R2 | The side table does not agree with the rules. | designed-out | The table names the rules that built it, and one transaction writes both |
| R3 | A slow rule holds the server at a change of the rules. | designed-out | C13: one match above 250 ms turns the rule off for the rest of the pass |
| R4 | An older build cannot open the new file. | accepted | The copy of the old file stays, as for each earlier move |

## Attack

<!-- The session attacks its own record. looked at names the rows and files that you read for the check. found is none, or ids of ## Objections -->

| check | looked at | found |
|---|---|---|
| premise | A1, A2, N1 to N3 | O1 |
| old-data | F1, F2, F11, R1 | none |
| evidence | F4, F5, F12, F13, C1 to C22 against the conversation | none |
| cells | C1 to C22 | none |
| undecided | the walkthrough, the parts and R1 to R4 | O2 |
| unasked | the parts against the question | none |
| prior-art | P1, P2 | none |
| contradiction | C9 and C16, C5 and C15, C8 and C19 | O3 |

## Objections

<!-- O1, O2. What the attack found. A point that a builder can settle alone is no objection. against is a row id. The answer is fixed, refuted or accepted. shown is yes or no -->

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C9 | A rule that changes while the server is stopped loses the read state, because the old streams are gone. | fixed | C15: the side table still holds the old streams at the next start | yes |
| O2 | C11 | A client that resumes on the same journal id does not learn that the streams changed. | fixed | The first message of a stream names the version of the streams | yes |
| O3 | C16 | An unread line can become read, against C9. | accepted | The operator accepted the limit, because a stream has one position | yes |

## Not yet specified

None.
