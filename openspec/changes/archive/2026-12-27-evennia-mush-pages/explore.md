---
name: evennia-mush-pages
mode: short
status: adopted
recall: done
---
# Exploration: evennia-mush-pages

## Problem

Question: Which page lines in a MUSH form must the type `evennia` take as pages, and whose names must each one give?

Why: a game of the type can use the MUSH forms. A pose paged to several people gets only `main`, and a page in a MUSH form gets no tab for its persons. Issue 745, found in daily play.

If nothing is done: the pages stay in `main`, and `group = "player"` shows them only in `all`.

- K1: the fix stays in the world type files and their tests.
- K2: a stored line keeps its streams.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | Stock Evennia sends a page only as `Account <name> pages: <text>` and `You paged <names> with: '<text>'.`, and each MUSH form comes from the code of a game | a stock form would be missed | tested | `evennia/commands/default/comms.py` `CmdPage` of Evennia at 98b9df21; a search of `evennia/` for `From afar`, `Long distance` and `To (` found no line | none: a fact of the source |
| A2 | The first pattern of `names.pages` that matches decides, and each group of it gives a list that commas and the word `and` split | the patterns need another order | tested | the requirements of the spec `player-names` on page names | none: a rule of a spec |
| A3 | No game of the type sends `To (<names>): ` for a line that is no page | speech to some people of a room goes to `pages` | accepted | nobody saw such a line, and stock Evennia sends none | none: the rule of a user covers it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Is `To (…): ` a page? | Yes. A game with speech of this form writes a rule with `stop = true` | operator | no | yes | yes |
| C2 | Which forms get the persons of a page? | Each form that the rule `mux-page` of the type takes | operator | no | yes | yes |
| C3 | Does the player tab of a received page list the other receivers too? | Yes, the listed names and the sender, as on `tinymux` | agent | no | yes | yes |
| C4 | How many words does the sender of a pose in the `From afar, ` form hold? | One, because no mark ends the name, as on `tinymux` | agent | no | yes | yes |
| C5 | What happens to lines that are already stored? | They keep their streams. Their persons are found again when the server sends them, because page names are not stored | agent | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | page names are not stored, and no new stream name or format is made |
| adds | no | the type `tinymux` holds patterns of the same shape |
| hard | no | a later release or a rule of a user changes each choice for new lines |
| visible | yes | |
| breaks | yes | |

## Walkthrough

A player Carl on a game of the type has an output with `show = ["pages"]` and `group = "player"`.

```text
To (Ann, Bob): Carl waves.                  -> pages, main; tab of Ann and Bob
Long distance to Ann: Carl waves.           -> tab of Ann
From afar (to Ann, Carl), Cara waves.       -> tab of Ann and Cara
```

The first line is new in `pages` (C1). Each line gets a tab of its persons (C2, C3). Older lines keep their streams (C5).

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A game prints speech to some people of a room as `To (…): `, and the line goes to `pages` | accepted | the operator chose that the form is a page (C1) |

## Not yet specified

None.

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1, A2, A3; no name is stored by the change | none |
| old-data | C5, K2 | none |
| evidence | A1 and A2 against the read source and spec; C1 against the answer of the operator, C2 against the text of the issue | none |
| cells | C1 to C5: each can change later, and each is marked as noticed and shown | none |
| undecided | the walkthrough and R1 against C1 to C5 | none |
| unasked | C3 to C5: each follows from a tab for the persons of a page | none |
| prior-art | no search: no trigger asks for one | none |
| contradiction | C1 to C5 against each other and the question | none |

## Objections

None.
