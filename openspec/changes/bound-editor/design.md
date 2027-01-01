# Design

## Context

See `proposal.md` for the reason. Today an editor is a text of one world, keyed by the world and the
block, and the client core does not know which editor sent a line. A history is one list for each
world. The drafts file has no column for a target. A layout change other than a rename drops the tabs
of each pane. Each journal event holds `metadata`, which the server does not send to the clients.

## Goals / Non-Goals

**Goals:**

- One place in the client core decides where the text of an editor goes, so each surface gets the same
  answer.
- No path gives the text of one target to another one.

**Non-Goals:**

- A binding to a group of streams.
- A change to the `input` events or to the lines of the game.
- A way for an older build to see a binding.

## Decisions

### D1: A layout holds a table of an editor

`LayoutFile` and `Layout` get `editors`, a map from an editor name to `to`. The checks follow the table
of an output: a bad name, a block that is no editor or another field makes the layout bad. The message
`Plan` of the API gets the field, and `mu-convert` carries it both ways. A rename of an output rewrites
each `to`, and a rename of an editor moves its table. `/editor-set` is a new change of a layout, saved
as `/block-place` saves. The alternative was a word of the plan line, which grows the grammar of a line
for one kind of block.

### D2: The target is a value of the client core

A new module of `mu-model` gives each editor its target: unbound, no target, the tab `all`, or a set of
persons in one world. It reads the layout and the tabs, also of an output that another block hides.
A target holds the names as the tab spells them. Two targets are equal when their names, in lower case
and sorted, are equal. A `TabId` cannot be the key, because it goes with the tabs. The world of a conversation is the world of its tab. The world of the other targets
is the current world. History, unsent text, the page form, completion and the line break all use the
world of the target.

### D3: One function writes what a bound editor sends

It takes the target, the text and the send mode, and gives the lines to send or a reason to refuse. A
client command goes to the command path as today. A blank text gives no line, and `editor-send-lines`
skips each blank line. A page command is `p` or `page` in any case, spaces, a text with no `=` and `=`,
all on the first line, and it goes as typed. Each other text is page text. Its line is written by
`page_line(world, names, text)`, which comes out of `reply_check` in
`crates/mu-model/src/tab_commands.rs`, so `pane-tab-send` and a bound send share one path and its
refusals. On the tab `all`, the names are the text before the first `=` of the first line, split at
commas. With `editor-send-lines`, each line after the first is written with the names of the first line.
A bound send makes the check of the shown layout and tab that `pane-tab-send` makes, and on a mismatch
sends nothing.
`pane-tab-send` and the pane tab steps ask the same module for the pane of a bound editor. The client
core gets the editor with each send, as it gets the scrolled block in `Seen` today. `Seen` also
holds the editors that showed as bound, so a send from one of them never goes as an ordinary line
after its binding went. A `pane-tab-send`
from a bound editor records the typed command in the history of the target, and records no page line.

### D4: A pane keeps its tabs while its contents stay

The core keeps the tabs of a pane whose output has the same `group`, `show`, `omit` and `worlds` in the
new layout, and drops the tabs of each other pane. It no longer compares the id of the layout alone.
The alternative was to keep tabs only for a change of bindings. A resize would then take the target
from an editor.

### D5: A history entry holds its target

The list of a world stays one list, and each entry holds its target. Up, Down and the history search
take only the entries of the target of the editor. The list keeps its limit of 1000 entries for each
world. A bound send records the typed text with its target, and does not record the page line. A text
run with no target goes into no list. Each target has its own walk and its own kept draft, so `older`,
`newer`, `walk_to`, `end_walk` and a new entry act only on the walk of the target of the editor. A push,
an arrival and the fill compare a text with the newest entry of the same target. A list for each target was the alternative. It needs its own
limit, and the fill from the journal would not know which targets exist.

### D6: The journal keeps the target in the metadata of the typed event

The key is `mu.typed_to`. Its value is a JSON array of the names of the conversation, and an empty
array for the tab `all`. An event of an unbound editor has no key. `RecordTypedRequest` and `Event` of
the API get an optional message with the names, so an empty list and no list differ. A constructor of `Metadata` in
`crates/mu-core/src/metadata.rs` writes the key, `Command::Typed` and the record of the session carry
it, and the server reads it back into `Event`. The journal, its hash and a backup of the version 3
already keep the key. The names are stored as the tab spells them, and are compared as D2
says. The metadata of 4096 bytes holds the names of each page that a
game accepts. IF the names do not fit, THEN the server refuses the record and the client keeps the text
in its history. A new kind of event was the alternative. It needs a format of its own.

### D7: The drafts file gets a column of the target

The migration to the format 2 adds `target TEXT` to the table `drafts`. NULL is an editor with no
binding, and each row of the format 1 keeps NULL, so no value is lost. A bound target is a JSON value:
`"none"`, `[]` for the tab `all`, or the names as the tab spells them, compared as D2 says.
`mu-drafts` takes `serde_json` of the workspace for it, and the allowed list of
`crates/mu-cli/tests/workspace_boundary.rs` gets that entry. The list of
drafts shows those names. `rusqlite_migration` runs the step. The opener of
`crates/mu-identity/src/private_file.rs` keeps the old file as `drafts.db.format-1`. The test opens
`crates/mu-drafts/tests/data/drafts-format-1.db` with the new build. The client loads the saved drafts
of each bound editor when it shows the pane, so the mark shows before a visit to the tab.

### D8: A sent page remembers where it came from

The return path stays: `Sends` and `Returns` of `crates/mu-model/src/state/session.rs`, and
`take_returned` and `put_back` of `crates/mu-model/src/texts.rs`. Each waiting line of a bound editor
also carries its target, its typed line and the names that the typed text had. `put_back` routes by them:
the typed lines that did not go become the unsent text of the target, and the text that was there goes
into the history of the target, as for a world today. It records no page line. The lines of one send
come back as one text. A text with no names that starts with `/` gets one `/` more, so Enter does not
run it as a command. A returned text waits until the client gave the editor that it goes to.

### D9: The label and the row under a bound editor

The solver of a layout gives a bound editor with no rule below it one more row, with a rule. The label
starts on the rule below, and the counts get the columns that the label leaves. A label that does not
fit is cut with `Profile::cut` of `crates/mu-tui/src/width.rs` and ends with `ELLIPSIS`. The mark is a cell of
the title row with its own style.

### D10: The words and the styles are settings

`[editor-target]` follows `[editor-counts]`: the same layer merge and the same field of the reply of
the server. `label` is a template that the parser of `crates/mu-config/src/label.rs` reads, with the
set of fields as a parameter. Its one field is `tab`, which must be there one time, and `{{` is one
brace. The theme gets `editor-target`, `editor-target-open` and `tab-draft`.

### D11: Telemetry and diagrams

The change adds no entry point, no exit point and no seam. `RecordTyped`, `GetClientConfig` and the
layout messages get fields, and `/editor-set` runs as each command does. So it needs no new span and no
new metric. It builds no planned part of the target architecture, so the model does not change.

### What enforces each rule

Tests enforce each requirement. Review alone enforces the docs pages.

## Risks / Trade-offs

- [A path sends a bound text as typed] → One function writes each bound send (D3), and a test walks each
  target and each send key.
- [The per-target state touches many callers of the editors] → The key of an editor holds the target, so
  the compiler names each caller.
- [An older build ignores or removes a binding] → The change note tells the player to upgrade the server
  and each device first.

## Migration Plan

The server needs no migration of its own, because the journal format on `main` holds the key.
The client migrates the drafts file at its open (D7). No downgrade is supported. The change note names
the order: the server, then each device, then the first binding.

## Requirement map

| Requirement | Decision |
|---|---|
| A bound editor takes the tab in front as its target | D2 |
| A bound editor sends a page to its target | D3 |
| A page command goes as typed | D3 |
| The send keys keep their line breaks | D3 |
| A returned page goes back to its conversation | D8 |
| The tab all starts a new page | D3 |
| A bound editor with no target sends nothing | D2, D3 |
| A bound send needs the shown tab | D3 |
| The fill keeps the rules of the history | D5 |
| Each world keeps an input history | D5 |
| The label names the target | D9 |
| A long label still counts the persons | D9 |
| Each conversation has its own unsent text | D2, D7 |
| A tab with unsent text shows a mark | D7, D9 |
| Each conversation has its own history | D5 |
| The pane tab keys step the output of a bound editor | D3 |
| A layout can set the target of an editor | D1 |
| A layout can hold several editors | D2, D5 |
| A rule lies between each two panes | D9 |
| A tab lasts until the layout on the screen changes | D4 |
| The editor-set command sets the target of an editor | D1 |
| A rename keeps a binding | D1 |
| The entry pane-tab-send writes a page for the tab | D3 |
| The entry pane-tab-send refuses with a reason | D3 |
| The fields of a client layer | D10 |
| The table editor-target sets the label and the mark | D10 |
| The label of a bound editor has a style | D10 |
| The draft mark has a style | D10 |
| An editor gets its draft back | D7 |
| A draft of a conversation goes only to that conversation | D7 |
| A typed record keeps the destination | D6 |

## Reuse

- The table of an editor follows `crates/mu-config/src/layout/table.rs`, and its changes follow
  `crates/mu-config/src/layout/change.rs`.
- The carry of the table follows `crates/mu-convert/src/lib.rs`.
- The target module `crates/mu-model/src/target.rs` (new) follows `crates/mu-model/src/tab_commands.rs`,
  which already finds a pane, its tab in front and the page form.
- The line of a page uses `crates/mu-config/src/reply_form.rs`, through the function that comes out of
  `crates/mu-model/src/tab_commands.rs`.
- A returned page uses `crates/mu-model/src/state/session.rs` and `crates/mu-model/src/texts.rs`.
- The template of the label follows `crates/mu-config/src/label.rs`, and its cut
  `crates/mu-tui/src/width.rs`.
- The key of the typed record follows `mu.reply` in `crates/mu-core/src/metadata.rs`.
- The history uses `crates/mu-model/src/history.rs` and the fill of `crates/mu-model/src/state/fill.rs`.
- The text of each target uses the store of `crates/mu-tui/src/model/editors.rs` and the drafts of
  `crates/mu-tui/src/drafts.rs`.
- The migration of the drafts follows the list in `crates/mu-drafts/src/lib.rs`.
- The extra row uses the solver of `crates/mu-config/src/layout/solve.rs`, and the label follows the
  counts in `crates/mu-tui/src/view.rs`.
- The settings follow `[editor-counts]` in `crates/mu-config/src/layer.rs`.

## Invariants

- I1: A bound editor sends to the world only a page or a page command. Enforced: `crates/mu-model/src/target.rs`. Test: `each_bound_send_is_a_page`.
- I2: A text of one target shows in no editor with another target. Enforced: `crates/mu-tui/src/model/editors.rs`, `crates/mu-model/src/history.rs`. Test: `a_text_stays_with_its_target`.
- I3: The page line of a bound editor is in no history. Enforced: `crates/mu-model/src/texts.rs`. Test: `a_page_line_is_in_no_history`.
- I4: A bound send and the same typed page give the same `input` event. Enforced: `crates/mu-model/src/texts.rs`. Test: `a_reply_leaves_two_records`.

## Not covered

- A rename of a person in a game. The text and the history of the old name stay under the old name.
- An older build. It ignores a binding and can remove it, as the Risks say.
- A conversation whose tab does not exist after a restart. Its draft stays saved, and shows when the tab
  comes back. The list of drafts shows it before that.
- A history older than the newest 1000 typed texts of a world after a restart.
- A script that rewrites or hides a page. The history keeps the typed text.
- A page command with another word than `p` or `page`. It is page text for the tab in front.
