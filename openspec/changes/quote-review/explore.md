---
name: quote-review
mode: short
status: adopted
recall: done
---
# Exploration: quote-review

## Problem

Question: How does a player drop a line from a quote in the review step, and how does a world put one text before and one text after the lines of a quote?

Why: The owner found both gaps in daily use on an Evennia game (#756, #757). The review step is the place where the player reads what goes to the game, so it is the place where a wrong line shows. The other players of a scene cannot tell a replay from new text.

If nothing is done: The player leaves the review step, finds the line in the whole log and opens the review step again. The player types a start line and an end line by hand for each quote.

- K1: The rules of what a quote sends are in the core `mu-model`, and each client uses them. The marks, the selection and the typed prefix stay in the client (change `quote-log`).
- K2: From 0.1.0, each change to the format of stored data ships a migration (engram emdksk4pxe). The configuration files are stored data.
- K3: Pages under `docs/` name no issue, pull request or commit (engram xd1vy27jtn).
- K4: The change `device-pairing` (#653) also edits `portal.proto` and the client guide. The owner allowed this overlap and accepts a merge conflict.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | A new optional field in `[quote]` leaves each older configuration file good. | The change needs a migration step. | tested | `QuoteFields` in `crates/mu-core/src/world/layer.rs` gives each absent field `None`, and `defaults()` in `crates/mu-core/src/world/resolve.rs` fills it. No stored value changes its meaning. | none: the code shows it |
| A2 | One text can go before the first group and one after the last with no change to the paced send. | The core needs a second kind of send. | tested | `send_paced` in `crates/mu-model/src/texts.rs` takes a list of up to 10000 texts, and a quote has at most 1000 lines and 2 markers. | none: the code shows it |
| A3 | The names `header` and `footer` can stay in the files of the players for a long time. | A rename needs a migration step. | accepted | The owner accepted the names after a comparison with `before`, `after`, `start` and `end`. | none: the spec of the table `quote` holds the names |
| A4 | A player who writes a header knows how the game reads it, as for the prefix. | A character of the escape table in a header runs as code of the player, or shows wrong. | accepted | The owner accepted that the escape table does not apply, with this cost named. | none: the spec of the quote holds the rule |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | One change or two? | One change for #756 and #757, because both edit the review step. | operator | no | no | yes |
| C2 | Which key drops a line in the review step? | `search-mark`, which is Ctrl+T. It drops the selected row, and the mark of that line goes too. | operator | no | yes | yes |
| C3 | What happens when the last quoted line goes? | The review step closes, and the lines of the search view show again with no mark. | operator | no | yes | yes |
| C4 | What are the names of the two fields? | `quote.header` and `quote.footer`. | operator | yes | yes | yes |
| C5 | Does the escape table apply to the header and the footer? | No, as for the prefix. The player wrote the text, so it can hold a color code of the game. | operator | yes | yes | yes |
| C6 | Can the player change the markers for one quote? | The header and the footer are rows of the review step, and Ctrl+T drops one for this quote. Esc and a new review step bring it back. The text cannot be edited there. | operator | no | yes | yes |
| C7 | With groups, does a marker join the group next to it? | No. Each marker is a send of its own, with the prefix before it. | operator | no | yes | yes |
| C8 | Can a marker hold a value, such as the count of the lines? | No. It is a fixed text. | operator | no | yes | yes |
| C9 | What are the limits of a marker? | At most 256 characters and no control character. An empty text means no marker. | agent | no | yes | yes |
| C10 | Do the markers count? | They count in the lines and the sends of the top row, and not for the limit of 1000 lines. | agent | no | yes | yes |
| C11 | Which row is selected after a removal? | The next newer quoted line, or else the next older one. A marker is never selected by a removal. | agent | no | yes | yes |
| C12 | Which row is selected when the review step opens? | The oldest quoted line, as today, and not the header. | agent | no | yes | yes |
| C13 | How does a marker row look? | It has the style of the theme part `modal-filter`, so it does not look like a line of the game. The change adds no theme part. | agent | no | yes | yes |
| C14 | Do the built-in types set a marker? | No. A marker is a choice of the player, as the wait is. | agent | no | yes | yes |
| C15 | Which phase does the change serve? | Phase 2. | operator | no | no | yes |
| C16 | What does the change leave out? | An edit of a marker in the review step, a value in a marker, an undo of a removal, and a header or a footer for the paced send of a file. | agent | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | yes | The table `quote` of a configuration file gets two fields. |
| adds | no | The change uses the merge of the layers, the plan of a quote and the paced send that exist. It adds no crate and no new entry. |
| hard | yes | A field name and its meaning stay in the files of the players. |
| visible | yes | The review step shows two more rows, and Ctrl+T acts there. |
| breaks | no | A file with no new field gives the same quote as before. Ctrl+T did nothing in the review step, so no use of it breaks. |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | `quote.header` and `quote.footer` in the files of the world configuration | not supported: a renamed field is an unknown field, which is an error that names the file. A later rename needs a migration step. | The fields move with the file of their layer. | A copied file holds the same texts, and they apply to the copy. | A later layer replaces the whole text. An empty text in a later layer turns the marker off. | A world that is made again reads its new file. |
| N2 | The fields `header` and `footer` of the message `QuoteValues` | A field keeps its number, and a new name changes only generated code. | not supported: a field number is never used again. | Does not apply. | Does not apply. | A server that starts again gives the values of its configuration. |

## Options

| choice | option | depends on | source |
|---|---|---|---|
| C4 | `header` and `footer` | A3 | The owner accepted it. |
| C4 | `before` and `after` | A3 | #757 names them as an example. `before` is close to the meaning of `prefix`. |
| C4 | No field: the client asks for the two texts at each quote. | none | The player types them for each quote, which is the problem of #757. |
| C5 | The escape table does not apply. | A4 | The prefix has the same rule today. |
| C5 | The escape table applies. | none | The text always shows as it is, and it cannot hold a color. |

## Walkthrough

1. The game file of `alpha` holds this table:

   ```toml
   [quote]
   prefix = "@emit "
   header = "--- replay starts ---"
   footer = "--- replay ends ---"
   ```

2. The player marks 3 lines with Ctrl+R and a move, and presses Alt+Enter. The oldest line is selected:

   ```
   ┌ Quote: alpha/aria, 5 lines, 5 sends, wait 1000 ms ────────────┐
   │ --- replay starts ---                                         │
   │ Bob leans on the bar.                                         │
   │ [Public] Cy: anyone up?                                       │
   │ Aria sets her glass down.                                     │
   │ --- replay ends ---                                           │
   │ > @emit                                                       │
   └───────────────────────────────────────────────────────────────┘
   ```

3. The player presses Down and Ctrl+T. The line of the channel goes, and the row of Aria is selected. The top row shows `4 lines, 4 sends`.
4. The player presses Enter. The game gets `@emit --- replay starts ---`, the two lines, and `@emit --- replay ends ---`, each 1000 ms after the answer to the one before.
5. For one short line, the player moves to each marker row and presses Ctrl+T, and then Enter. Only the line goes.
6. If the player presses Ctrl+T on the last quoted line, the lines of the search view show again with no mark.

## Attack

| check | looked at | found |
|---|---|---|
| premise | C4, C5, C6, N1. Each option of C5 takes for granted that one text serves each quote of a world. C6 lets the player drop it for one quote. | none |
| old-data | A1, K2, N1, `crates/mu-server/src/migrate.rs`. An older file has no new field, so no step has an old form to find. | none |
| evidence | C1 to C8 and C15 against the two issues, the table of the first message, the list of the second message, and the answer `just go ahead`. The rows C9 to C14 are of the agent, and both messages showed them. | none |
| cells | C7, C9, C10. A limit and a count can change later with no change of a file, except a lower limit. | none |
| undecided | Walkthrough steps 2 to 6. A reload can change the header while the review step is open. | O1 |
| unasked | C2 to C16 against #756 and #757. No row adds an entry, a key or a theme part. | none |
| prior-art | The trigger `adds` is no, so the record has no prior art. | none |
| contradiction | C11 against C6, C3 against C6. A removal of the last quoted line closes the review step, also with both markers there. | none |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C6 | A reload during the review step could send a header that the player did not see. | fixed | The client gives the core the texts of the rows that it shows, as it gives the prefix. So the rows that show are the rows that go. | no |

## Not yet specified

None.
