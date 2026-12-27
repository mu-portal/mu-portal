---
name: aresmush-room-lines
mode: short
status: adopted
recall: done
---
# Exploration: aresmush-room-lines

## Problem

Question: Which lines of AresMUSH that start with `<Name> ` must the rule `mux-channel` of the type `aresmush` leave alone?

Why: the OOC talk of a room gets the stream `chan-ooc`, so it leaves a main output that omits `chan-*`. Issue 891, found in daily play.

If nothing is done: each user writes a rule of their own in each game file.

- K1: the fix stays in the world type files and their tests.
- K2: a stored line keeps its streams.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | A channel line of AresMUSH is the start marker, the channel name, the end marker, then an optional title and the text | the room talk and a channel named OOC could be told apart | tested | `plugins/channels/helpers.rb` `name_with_markers` and `emit_to_channel` of AresMUSH at 83cedb05 | none: a fact of the source |
| A2 | The OOC talk of a room is `<OOC> ` and the pose | the exclusion misses the room talk | tested | `plugins/scenes/helpers/posing.rb` `emit_pose` of AresMUSH at 83cedb05 | none: a fact of the source |
| A3 | The stock source starts no other room line with `<Word> ` than `<OOC> `, `<PM> `, `<FS3> ` and `<FS3Combat> ` | another system line stays in a chan- stream | accepted | a search of `plugins`, `engine` and `install` of AresMUSH at 83cedb05; `<System>` is only in a log file of the website and `<DELETED>` only in the text of a job; plugins of other authors were not read | none: the rule of a user covers a line that the search missed |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | What wins when a game has a channel named `OOC`? | The room wins. A person with such a channel writes a rule | operator | no | yes | yes |
| C2 | Which other starts does the rule leave alone? | `<FS3> ` and `<FS3Combat> `, with `<OOC> ` and `<PM> ` | operator | no | yes | yes |
| C3 | Does the case of the start matter? | Yes. Only the exact forms of the source are left alone, so a channel `Ooc` still gets `chan-ooc` | agent | no | yes | yes |
| C4 | What happens to lines that are already stored? | Nothing. They keep their streams, and the change note says so | operator | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | no new name, key or format: the rule only gives fewer streams to new lines |
| adds | no | the rule already leaves `<PM> ` alone with a lookahead |
| hard | no | a rule of a user or a later release changes it for new lines |
| visible | yes | |
| breaks | yes | |

## Walkthrough

A player on an AresMUSH game has a layout whose main output omits `chan-*`.

```text
<OOC> Marishka says, "Also, I understand if interest has been lost."   -> main
<FS3> Marishka rolls Alertness: Good (8 3 2)                           -> main
<Chat> <FS3> Marishka rolls Alertness: Good (8 3 2)                    -> chan-chat, main
<Public> [D] Stark: Do not cry.                                        -> chan-public, main
<Ooc> Bob says, "hi"                                                   -> chan-ooc, main
```

The first two lines now show in the main output (C1, C2). The roll that the game also sends to a channel stays a channel line. Older lines stay where they were (C4).

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A real channel named `OOC`, `FS3` or `FS3Combat` loses its stream | accepted | the operator chose that the room wins (C1); a rule of the user gives the stream back |
| R2 | An output that showed `chan-fs3` or `chan-fs3combat` stays empty for new lines | accepted | the issue asks to leave alone each start that is no channel (C2); the change note names the two streams |

## Not yet specified

None.

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1, A2, A3; no name is stored by the change | none |
| old-data | C4, K2; stored lines keep their streams | none |
| evidence | A1 to A3 against the read source; C1 against the answer of the operator, C2 against the text of the issue | none |
| cells | C1 to C4: each can change for new lines, and each is marked as noticed and shown | none |
| undecided | the walkthrough, R1, R2 against C1 to C4 | none |
| unasked | C3 and C4: both are part of the same rule | none |
| prior-art | no search: no trigger asks for one | none |
| contradiction | C1 to C4 against each other and the question | none |

## Objections

None.
