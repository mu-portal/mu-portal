---
verdict: approve
phase: plan
reviewed_at: 2026-12-21T15:02:18+00:00
head: 9d78e2408e90386e009d82a1c05bd3a815b24713
round: 2
next_id: 13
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
| The server drops a prompt with no visible text and records no event for it. | goal | A prompt with no visible text gives no event |
| The empty row at the bottom of the pane goes away, and the visible prompt stays. | goal | A prompt with no visible text changes nothing in the pane |
| The rule of activity-mark says what visible text is. | goal | A prompt with no visible text gives no event |
| The change removes the events of this kind that a journal holds already. | goal | The move to the format 4 removes each prompt with no visible text; The server moves an older journal file to the current format |
| A counter per world. | goal | The metric of the dropped prompts |
| The restore removes them. | goal | A restore leaves out each prompt with no visible text |
| A breaking one time offline migration that is safely done once. | goal | The server moves an older journal file to the current format; A move that loses another event fails; A migration keeps a copy of the old file; A move that removes a prompt gives the journal a new id |
| The server records no event for a prompt with no visible text. So such a prompt takes no row, and a visible prompt stays on the screen when a keepalive comes after it. | what-changes | A prompt with no visible text gives no event; A prompt with no visible text changes nothing in the pane |
| "Visible text" has the meaning that the change activity-mark gave it: a character that is not white space stays after the escape codes go. One shared function holds the rule for the server and for the client core. | what-changes | A prompt with no visible text gives no event |
| The new metric `mu.prompts.dropped` counts the dropped prompts of each world. | what-changes | The metric of the dropped prompts |
| **BREAKING**: the journal gets the format 4, which holds no prompt with no visible text. The move of an older journal file removes each of these prompts. The other events then get new numbers with no gap and new hashes, and the journal gets a new journal id. A journal with no such prompt keeps its id, its numbers and its hashes. | what-changes | The journal file keeps each event across a restart; Each journal has a journal id; The check of a restart reads the journal file; The server moves an older journal file to the current format; A migration keeps a copy of the old file; The server reports a migration; The move to the format 4 removes each prompt with no visible text; A move that removes a prompt gives the journal a new id; A journal file of a format that is too new stops the start; mu migrate lists and writes nothing; mu migrate --apply runs each pending migration; The check of the journal reports its migration state; mu doctor --fix runs each fix that it can; A span for a migration of the journal |
| **BREAKING**: `mu journal restore` leaves these prompts out too, with the same effect on the numbers, the hashes and the journal id. | what-changes | A restore leaves out each prompt with no visible text; mu journal restore puts a backup in the place of an empty journal; A restored journal keeps the identity of the backup; A restore ends each open stream; Each journal has a journal id |
| Before a move takes the place of the old file, the server compares each kept event with the old file. A difference stops the move, and the old file stays as it was. | what-changes | A move that loses another event fails |
| The last row of the pane of an AresMUSH world no longer goes empty between two lines. | what-changes | A prompt with no visible text changes nothing in the pane |
| A visible prompt, such as `HP 10> `, stays until the next line or the next prompt with visible text. | what-changes | A prompt with no visible text changes nothing in the pane |
| A prompt of only spaces or only color codes is dropped too. A prompt with a control character, such as a bell, is not, because the screen shows a sign for it. | what-changes | A prompt with no visible text gives no event |
| The first start of the new build moves the journal, with no flag and no question. `mu migrate --apply` and `mu doctor --fix` do the same with no server. The old file stays as `<file>.format-3`, and mu never deletes it. | what-changes | The server moves an older journal file to the current format; mu migrate --apply runs each pending migration; mu doctor --fix runs each fix that it can; A migration keeps a copy of the old file |
| The line about the move names how many prompts went, if it is one or more. A restore prints a second line with that count. | what-changes | A move names the count of the removed prompts; A restore leaves out each prompt with no visible text |
| A client that was open before the move reads the journal from its start one time. | what-changes | A move that removes a prompt gives the journal a new id |
| After the move, a backup of the old build has other numbers and another journal id than the journal. It still restores. | what-changes | A move that removes a prompt gives the journal a new id; A restore leaves out each prompt with no visible text |
| The old build does not open the moved file. It opens the copy. | what-changes | A journal file of a format that is too new stops the start; A migration keeps a copy of the old file |
| No warning and no log line names a dropped prompt. The metric is the only sign. | what-changes | The metric of the dropped prompts |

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
| 1 | plan | pass | e604912834ea2194d9f209a8e5bf4b2c349cf360 | 636eea83b26584bc987578aeed0ba124334161a2a5c2af616a54a8634abb590b | 01c1d821cca4 | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | 9d78e2408e90386e009d82a1c05bd3a815b24713 | 8b2cc3fae435647fb31809c28943f4bcb79d1f795b7f501dabe939984ddc3455 | 3cf44d71a7c7 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/journal-migration/spec.md","Scenario: A journal of only empty prompts"],"**THEN** the journal holds no event, and the next event gets the sequence number 1"] | fixed | 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  |  | pap-1: D7 fails a move when the first number differs, but a journal of only empty prompts goes from first number 1 to 0, so the move that its scenario asks for is refused. D8 uses the same comparison, so a restore of such a backup fails too.; ped-1: D7 refuses the move of a journal that holds only empty prompts. The check of a file gives the first number 0 when no event is left and 1 before, so 'the first number differs' is true, and the server does not start. A restore of such a backup fails in the same way, because D8 compares as D7 does. The planned test a_journal_of_only_empty_prompts_becomes_empty goes red on D7 as it is written. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Requirement: A prompt with no visible text gives no event"],"The bytes of that prompt SHALL still count as part of the unfinished line, so a later prompt or line holds them."] | fixed | 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  |  | The requirement says that the bytes of each dropped prompt stay in the unfinished line. For a prompt that GA or EOR ends, the framer clears the text, and D1 and the non-goals keep the framer as it is, so no decision produces this. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/journal-migration/spec.md","Requirement: A move that loses another event fails"],"IF it does not, THEN the move SHALL fail, and the journal file SHALL hold the bytes of the old file."] | fixed | 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  |  | No planned test fails if `migrate` never calls the comparison of D7. The unit test of task 2.2 calls the comparison alone, and the test that I4 names fails earlier, in the SQL of the second migration. So the rule that a difference stops the move and keeps the old bytes has no proof. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I2: A move or a restore keeps each other event with each of its fields, in the same order."] | fixed | 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  |  | I2 also holds for a restore, but no planned test fails if `finish` of `FileRestore` does not call the comparison of D8. The two unit tests of task 3.1 are restores that succeed. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D7: The move compares the events of the two files"],"if the new file holds an empty prompt, if the first number differs, or if the journal id does not follow D6"] | fixed | 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  |  | D7 names five conditions that stop a move, and the two tests of task 2.2 reach only the digest and the count. No test gives the comparison a new file that still holds an empty prompt, that has another start, that keeps the journal id after a removal, or that has a new id with no removal. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D7: The move compares the events of the two files"],"It gives the count of the empty prompts and the count and the SHA3-512 digest of the others."] | fixed | 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  |  | The removal and the comparison share one test for an empty prompt. If that test forgets the kind, it also removes an input, an echo or a typed text that is blank, and the comparison passes, because it counts the same events as empty prompts. No planned test has such an event: the only event of a player in the fixture is `look`, and the property test mixes only lines and prompts. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: One routine removes the prompts"],"It reads the events in the order of their numbers, in pages, so the memory does not grow with the journal."] | fixed | 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  |  | D5 reads the events in pages while it deletes rows and moves later rows to lower numbers, and no planned test has more events than one page. An error at the end of a page shows only on a long journal. There the check of the chain or the comparison refuses the move, so the server does not start. The journal of the owner has about 7000 events. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["tasks.md","2. The journal format 4"],"Write \\"1 prompt\\" for one."] | fixed | 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  |  | The count 1 has no test. Task 2.4 asks for `1 prompt`, but each test of a line about a move removes three prompts or none. For a restore the requirement gives one fixed text, so a restore that leaves out one prompt prints `left out 1 prompts`, against the rule of the move. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D5: One routine removes the prompts"],"A world whose only events were empty prompts keeps its row in `worlds`, and its key is not used."] | fixed | 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  | severity? should-fix 0.66 | D5 says that the key of a world whose only events were empty prompts is not used. The open reads each row of worlds, so the next event of that world takes the key, and a rename to that id is refused as a world with events. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D5: One routine removes the prompts"],"The text of the schema of a moved file then differs from that of a new file, only for the files that lose a prompt."] | fixed | 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  |  | D5 rejects a second table because the schema text would differ from a new file. A new file already gets its events table through the same create and rename of the format 2, so a second table with the same columns ends with the same text. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/event-journal/spec.md","Requirement: A prompt with no visible text gives no event"],"The bytes of that prompt SHALL still count as part of the unfinished line"] | fixed | 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  |  | Keepalives with no GA stay in the unfinished line, and the framer cuts that line at 64 KiB into a line event. After 16384 keepalives of ESC `[0m` with no line end between them (about 8 days at one each 45 seconds), the game gives a line of only color codes. It is an event and an empty row, and no counter shows it. This happens today too. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore leaves out each prompt with no visible text"],"The other events SHALL keep their order, their ids, their origins, their worlds and each other field."] | fixed | 90e70406464da88ef3707754e99c06cd3e53b964 | 1 |  |  | The removal in a restore covers an unbounded domain, any mix of events in a backup of the version 1 or 2, and has only tests with fixed events. The move gets a property test. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/empty-prompt/.openspec.yaml | 3ffdb0f8b171bf5f0889ddb563fa306ff96207de |  |
| openspec/changes/empty-prompt/clarify.md | 6e78d7f3d1a614f1d4b4b19bc44f01868e4697b6 |  |
| openspec/changes/empty-prompt/design.md | 52e7eea36343ba51e652d2d19a7c8b9904d07f84 |  |
| openspec/changes/empty-prompt/explore.md | 00783c5ff0b7c77c651ac2c0808cc8f1d19ebf19 |  |
| openspec/changes/empty-prompt/proposal.md | c0dd8013ca740e497cda411170954c7e32800943 |  |
| openspec/changes/empty-prompt/specs/data-migration/spec.md | a5e38e0c6572559d4190d78c4c354579f4f6436a |  |
| openspec/changes/empty-prompt/specs/event-journal/spec.md | 7675d1dcc949008316fc186e405e9f718cff680e |  |
| openspec/changes/empty-prompt/specs/installation-doctor/spec.md | 17ef92e0598ee3de12d0b0a71d2a47ec8e3aeca6 |  |
| openspec/changes/empty-prompt/specs/journal-backup/spec.md | 0becf7f45fe3c1765751c578e8b4a86bdb299ad4 |  |
| openspec/changes/empty-prompt/specs/journal-migration/spec.md | 119f4ce0843c8baa124bc932c50ab4e6486bde0f |  |
| openspec/changes/empty-prompt/specs/telemetry/spec.md | 4c24fe188986a664867ba20a5d44d1024ea949f0 |  |
| openspec/changes/empty-prompt/specs/terminal-client/spec.md | 03fbebc85875c9f6caa86173148a7fc7a8e35db9 |  |
| openspec/changes/empty-prompt/tasks.md | sha256:dffec237f8bfe67dba7dd50e1d0c6a99d7f4867a9b641d902e5f5edd8fded9dc |  |
