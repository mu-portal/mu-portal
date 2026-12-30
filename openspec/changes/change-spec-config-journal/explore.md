---
name: change-spec-config-journal
mode: short
status: adopted
recall: done
---
# Exploration: change-spec-config-journal

## Problem

Question: which words of five specs must change, so that each listed requirement and scenario states what mu does?

Why: four follow-up issues merged code, or found an old word, and left the spec text as it was. A reader of the spec then expects another behavior or meets an old name.

If nothing is done: the specs keep saying key for the id of a world, and three behaviors of mu stand in no spec.

- K1: the merged code decides what is true. A proposed text of an issue is a draft.
- K2: the change alters no behavior.
- K3: each changed spec text needs the yes of Sean.
- K4: a reader who has only the requirement and the scenario understands the scenario.
- K5: the requirement of world-rename about the layout entries belongs to another change.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | mu config show gives defaults only for the tables seen and time-dividers that a server does not send | the requirement must cover each setting | tested | field_value in crates/mu-cli/src/config_verb.rs: echo, layout and the other fields print the value of the reply as it is | none: no choice is hard to undo |
| A2 | mu ignores each link to nothing under scripts whose name is not that of a Lua file | the requirement is wrong | tested | mu world list on a link at scripts/global, scripts/games, scripts/types, scripts/characters, scripts/games/alpha and scripts/characters/alpha/aria: exit 0; scripts/global/b.lua and a link scripts itself: exit 1 | none: no choice is hard to undo |
| A3 | the server has no time limit for a silent upload of a restore | the spec must state the limit | tested | crates/mu-server/src/backup.rs holds no timeout | none: no choice is hard to undo |
| A4 | a restart records a world as up while the server still reads its password | the requirement is wrong | tested | records in crates/mu-server/src/control.rs, and the test a_restart_during_the_password_read_of_the_start_records_the_world_up | none: no choice is hard to undo |
| A5 | a modified requirement cannot change the title of a scenario | the journal-backup requirements can keep their names | tested | openspec validate refuses the delta with the new titles | none: engram tbatjgtk2n holds it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | does the spec state a time limit for the upload of a restore? | no, because mu has none and this change alters no behavior | operator | no | no | yes |
| C2 | does the spec make a link to nothing in the place of a layer directory an error? | no, it states what mu does today, which ignores the link | operator | no | no | yes |
| C3 | how do the titles of four scenarios in journal-backup change? | two requirements are removed and added under a new name, as Sean chose for such a case before | operator | no | no | yes |
| C4 | does the line about one world name with two keys in journal-backup change too? | yes, it uses the same old word in a requirement that the change already touches | operator | no | no | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | the change edits spec text, and the field world_key keeps its name |
| adds | no | the change adds no dependency and no component |
| hard | no | a revert of the spec text restores the old state |
| visible | no | mu does the same before and after the change |
| breaks | no | the change removes no behavior |

## Not yet specified

None.
