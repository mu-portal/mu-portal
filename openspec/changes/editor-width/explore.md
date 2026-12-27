---
name: editor-width
mode: short
status: adopted
recall: done
---
# Exploration: editor-width

## Problem

Question: How does an editor beside another block take a width, with the same controls as each other pane?

Why: The owner uses a layout with two editors side by side. They share the row in halves, and no sentence, key or drag changes that. An editor is a pane with another kind of block (#908). Three smaller defects are in the same code and the same requirements: #836, #910 and #911.

If nothing is done: A second editor gets a width only through a column that has a width already. `/block-size main fill` stays silent, and two requirements stay wrong.

- K1: A layout file that loads today loads after the change with the same result.
- K2: The change adds no field to `portal.proto`, because #905 edits that file.
- K3: The change does not cover `arrange-omit` (#746).

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | No layout file that loads today holds a width on an editor | A file could get another meaning | tested | `made` in `crates/mu-config/src/layout/tree.rs` refuses each size of an editor but `max`, for each place | none: the code holds it |
| A2 | The API carries a line and a size as text | The change needs a new field in `portal.proto` | tested | `LayoutFile` in `crates/mu-config/src/layout/builtin.rs` says that the API carries the three fields of a file. `change_of` in `crates/mu-server/src/service.rs` reads the size with `Change::sized` | none: the code holds it |
| A3 | In a file that loads today, each part of a row with a size holds an output, so it keeps 10 columns already | The smallest width of a part with a size could change an old screen | tested | Only an `output` has `SizeRule::Free`, and the part of a line always holds the block of that line, because each change builds the tree from the lines again. `least` gives a part the most columns of its rows | none: the code holds it |
| A4 | The solver already counts the rows of an editor at its real width | An editor with a width would take a wrong count of rows | tested | `wanted_rows` in `crates/mu-config/src/layout/solve.rs` takes the widths from `sizes`, which reads the size of each part | none: the code holds it |
| A5 | The layout of #836 gives up rows by the rules of the spec, and another order of the lines gives the wanted screen | #836 needs another solver | tested | A run of `solve` at 120 by 40 with an editor of 1 and of 8 rows. With the lines of #836, `chat` and `dm` move. With `output as chat right of main and editor, 37%`, both keep their rows. The scenario "The editor before the notices" of `client-layout` asks for the wide editor | none: the design holds it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | One change, or the fixes of #910 and #911 first? | One change for all four issues | operator | no | yes | yes |
| C2 | Which form has a sentence with both sizes? | The width first, then `max`: `editor as scratch right of editor, 37%, max 3` | agent | yes | yes | yes |
| C3 | Which editor takes a width? | One left or right of an anchor, or at the left or the right edge. Above, below, at the top and at the bottom it takes only `max` | agent | no | yes | yes |
| C4 | What does a change of one size do to the other one? | It keeps the other one. `fill` clears both, as it clears the size of the line today | agent | no | yes | yes |
| C5 | How narrow can an editor get? | One whose line gives a width keeps 10 columns while the terminal has room. One with no width does as today | operator | no | yes | yes |
| C6 | Which panes give rows to an editor that grows (#836)? | The solver stays. The spec states the rule, a test holds it, and the guide shows the layout with a column that keeps its rows | operator | no | yes | yes |
| C7 | What does `/block-size main fill` say (#910)? | It is refused with the notice of the other sizes of that block. The notice names only blocks that can take a size | agent | no | yes | yes |
| C8 | What happens to the requirement about the text of the guide (#911)? | It goes away, because the project writes no requirement about the text of a page | agent | no | no | yes |
| C9 | Does `/block-size` take two sizes at a time? | No. It takes one size, and it keeps the other one | agent | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | yes | A line of a layout file gets a new allowed form |
| adds | no | The reader, the tree, the solver and the borders exist, and an editor joins them |
| hard | yes | A released file can hold the new form, so each later build must read it |
| visible | yes | The owner sets the width of an editor |
| breaks | no | Each file that loads today gives the same screen, and only a refusal becomes an allowed form |

## Options

| choice | option | depends on | source |
|---|---|---|---|
| C2 | The width, then `max`, each after a comma. One form for one meaning | A1 | `size_tail` in `crates/mu-config/src/layout/parse.rs` reads one comma and one size |
| C2 | Both orders, and mu writes the width first | A1 | the same |
| C2 | The width in a table of the editor, and no new form of a line | none | The decision page of the layout model keeps the place in the line, and a table says what a block shows |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The width on the line of an editor | The size stays, because `rename` changes only names | A move in arrange mode writes a line with no size, as for an output today | A layout saved under another name copies the lines as text | not supported: no command merges two layouts | A block that comes back has the size of its new line |

## Walkthrough

- The owner has the lines `output`, `editor below main` and `editor as scratch right of editor`, in a terminal of 80 columns. The two editors take the columns 1 to 40 and 42 to 80.
- The owner drags the rule between the editors to column 51. `scratch` takes the columns 52 to 80, and its line is `editor as scratch right of editor, 37%`.
- The owner runs `/block-size scratch max 3`. The line is `editor as scratch right of editor, 37%, max 3`.
- In arrange mode the owner picks `scratch` and presses `<`. The line has `32%` and still `max 3`.
- The owner runs `/block-size editor 40%`. A notice says that an editor takes a width only left or right of another block.
- The owner runs `/block-size main fill`. A notice says that the block of the first line has no size.

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A5, N1, `crates/mu-config/src/layout/change.rs`, `crates/mu-config/src/layout/write.rs` | O1 |
| old-data | A1, A3, K1 | O2 |
| evidence | A1 to A5, and the messages of the owner for C1, C5 and C6. The agent showed C2, C3 and C4 in the message that asked for them, and the owner did not object. It showed C7, C8, C9 and O1 in a later message, before the proposal | none |
| cells | C1 to C9 | none |
| undecided | Walkthrough, N1 | none |
| unasked | C7, C8, C9 | none |
| prior-art | No section, because the trigger `adds` is no | none |
| contradiction | C4 against C9, C5 against K1, C6 against K1 | none |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C2 | mu can write the plan again after a hide or a move. The writer lets no editor carry the size of a part, and it drops the size if the block has a `max`. So the width would get lost, or the change would be refused | fixed | The design changes `stands` and `step` in `crates/mu-config/src/layout/write.rs`, and the property test "any layout reads back" gets editors with both sizes | yes |
| O2 | C5 | A smallest width of 10 columns for each editor changes the screen of an old file with several editors in a narrow terminal | fixed | C5 holds only for a line with a width, and A1 says that no old file has one | yes |

## Not yet specified

None.
