---
name: editor-counts
mode: short
status: adopted
recall: done
---
# Exploration: editor-counts

## Problem

Question: how does each editor show the counts of its own text and the room left against the draft limit, with no row taken from the text?

Why: a person who writes a long text cannot see its size, or how close it is to the size at which the client stops saving it.

If nothing is done: the only count is the opt-in status line segment `typed` (characters of the focused editor), and the limit shows only as a warning after it is passed.

- K1: the readout takes no row from the text of an editor.
- K2: each editor shows the counts of its own text (from the ask).
- K3: nothing blinks or animates (recalled decision 06s3w93rj1).

## Assumptions

<!-- A1, A2. The status is open, tested, accepted or broken. The memory is the id of the engram record, or none: <reason> -->

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The segment `typed` counts code points | the two numbers can differ | tested | crates/mu-tui/src/statusline.rs:44 uses chars().count() | none: a code fact |
| A2 | The only size limit on editor text is the draft limit, 1,048,576 bytes for one editor of one world | the readout measures the wrong limit | tested | crates/mu-model/src/state/drafts.rs:15; spec editor-drafts, A draft has at most 1 MiB | none: held by the spec |
| A3 | The 65,536 byte limit does not stop a send, only its record in the input history | the readout leaves out a limit that blocks a send | accepted | crates/mu-server/src/service.rs:1062 checks RecordTyped only; portal.proto SendRequest has no max; transport limits not read | none: a code fact |
| A4 | An editor has no frame or title, and the default layout has a divider line above and below it | the readout has no place | tested | snapshot app__the_picture_of_each_built_in_layout; spec client-layout, The client draws dividers and title rows | none: held by the spec |
| A5 | A drag of a divider works by its place, not by the character drawn on it | the readout breaks resizing with the mouse | tested | crates/mu-tui/src/view.rs active_line uses border.line.holds | none: a code fact |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Where does the readout go? | The right end of the divider line below the editor, or the one above if none is below; with neither, nothing | operator | no | yes | yes |
| C2 | When does it show? | Only while the editor holds text | operator | no | yes | yes |
| C3 | What does it count and how does it show the limit? | Characters as `typed` counts them, words as runs between spaces, lines as hard lines, percent used of 1 MiB | operator | no | yes | yes |
| C4 | What shows above 1 MiB, and is the history limit shown? | The warning color and `over 1 MiB, not saved` in place of the percent; the history limit is not shown | operator | no | yes | yes |
| C5 | What goes first in a narrow editor? | Lines, then words, then the percent; above the limit the warning stays longest; if nothing fits, the line stays plain | operator | no | yes | yes |
| C6 | How is it styled? | Its own theme part; by default the color of the divider line, and the warning color above the limit | operator | no | yes | yes |
| C7 | Does it show in arrange mode? | No | operator | no | yes | yes |
| C8 | How does the percent round? | Down, and `<1%` below 1 | agent | no | yes | yes |
| C9 | Is a count of one singular? | Yes, `1 line` and `2 lines`, the same for each count | agent | no | yes | yes |
| C10 | Which of two stacked editors gets a shared line? | The upper one; the lower one shows nothing on it | agent | no | yes | yes |
| C11 | Can a person choose the counts and their words? | Yes: each count can be left out, and the words can be shortened to letters or removed | operator | no | yes | yes |
| C12 | How does a person set the counts? | The table `[editor-counts]` of a client layer: `show`, a list of `chars`, `words`, `lines`, `limit` in the order shown (default all, `[]` turns the readout off), and `labels`, one of `words`, `letters`, `none` for all counts | operator | no | yes | yes |
| C13 | Which theme parts does the readout take? | `editor-count` and `editor-count-over`; with no theme setting they give the line color and the warning color | operator | no | yes | yes |
| C14 | Does the warning above the limit show when `limit` is left out? | Yes, in full in every label style; only `show = []` hides it | operator | no | yes | yes |

## Triggers

<!-- yes or no in each row. A no needs a reason -->

| trigger | answer | reason |
|---|---|---|
| stores | yes | theme part names and setting names that a person writes into a layer file |
| adds | no | no dependency; view.rs already draws a name over a row in draw_scroll_title |
| hard | no | each new name is optional, and a later rename can keep the old name as an alias |
| visible | yes | it is a new thing on screen |
| breaks | no | nothing is removed; a divider drag works by place (A5) |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | theme part `editor-count` | an old theme line makes its layer bad unless the build keeps the old name as an alias | a part has no place to move to | a copied layer file keeps it | the later layer wins, field by field, as for each part | the same name takes the same meaning |
| N2 | theme part `editor-count-over` | as N1 | as N1 | as N1 | as N1 | as N1 |
| N3 | table `[editor-counts]` | an old table makes its layer bad unless the build keeps the old name as an alias | the table stays in a client layer | a copied layer file keeps it | each field of a later layer wins | the same table takes the same meaning |
| N4 | field `show` and its words `chars`, `words`, `lines`, `limit` | as N3 | as N3 | as N3 | a later list replaces the earlier list, as for the statusline lists | as N3 |
| N5 | field `labels` and its words `words`, `letters`, `none` | as N3 | as N3 | as N3 | a later value wins | as N3 |

## Walkthrough

1. A person runs `mu client` with no new setting. The editor is empty and the line below it is plain.
2. The person types a pose. The right end of that line reads `40 chars · 8 words · 1 line · <1% of 1 MiB`, in the color of the line.
3. The person makes the pane narrow. The line count goes first, then the words, then the percent.
4. The person sets `labels = "letters"` in a client layer. The client applies it live: `40c · 8w · 1l · <1%`.
5. The person pastes more than 1,048,576 bytes. The readout takes the warning color and reads `40c · over 1 MiB, not saved` or the form of the label style, and the warning notice appears.

```
She waves from the doorway and steps in.
──────────────────────── 40 chars · 8 words · 1 line · <1% of 1 MiB ─
```

## Attack

| check | looked at | found |
|---|---|---|
| premise | C1 to C14, A1 to A5, the spec editor-drafts for an editor with no world and for a history walk | none |
| old-data | N1 to N5, the layer struct in crates/mu-config/src/layer.rs: a layer with no new table gets the defaults | none |
| evidence | A1 to A5 and the operator answers in the conversation; A3 is now accepted, because transport limits were not read | none |
| cells | the hard and notice cells of C1 to C14, and the hard trigger | none |
| undecided | the walkthrough steps, against C1 to C14 | none |
| unasked | C11 to C14 against the ask and the operator message about settings | none |
| prior-art | the adds trigger is no, so there is no verdict to support | none |
| contradiction | C1 against C10, C3 against C14, C5 against C12, K1 to K3 | none |

## Objections

None.

## Not yet specified

- A bad value or a repeated name in `[editor-counts]`: follow what the statusline lists do, and show it in the table of requirements.
- Spacing around the readout, and the draw on a line with a joint or an active drag: the design settles them.
- The count must not cost a full pass over a 1 MiB text on each draw: the design settles it.
