# Design

## Context

A plan line is read by `crates/mu-config/src/layout/parse.rs`, and a `Step` holds the `Selection` (scope and patterns) of its output. The `quiet` line is a second kind of `Line`. The API carries a layout as `repeated string`, the client edits it and saves the lines with `SaveLayout`, and `mu layout` uses `EditLayout`. `Model::route` in `crates/mu-tui/src/model.rs` is the one rule of where a line goes. The server writes a layout file whole, so it keeps no comment.

## Goals / Non-Goals

**Goals:** one place for what an output shows, a sentence that only places, and one type that carries a whole layout through the file, the API and the client.

**Non-Goals:** internal streams (#447), a gag (#59), and a conversion of old files.

## Decisions

### D1: A `Layout` is the plan, the quiet list and the tables

`Layout` holds `steps`, `quiet: Patterns` and `outputs: BTreeMap<BlockId, OutputTable>`, where `OutputTable` is `show: Option<Patterns>`, `omit: Patterns` and `all_worlds: bool`. `Patterns` can be empty, and it owns the any-match rule and the limits of a list. Only `show` needs at least 1 pattern. A `Step` holds no `Selection`, and the enum `Line` goes away: each line is a `Step`. A layout asks its own tables for what an output shows.

A table with each field at its default is not kept, so two layouts with the same effect are equal and mu writes no empty table. The one exception is a table whose output is not on the screen: it stays only while it differs from the default, which is when it has an effect to give back.

Alternative: keep the `Selection` in the `Step` and join the tables in at the parse. Then a hidden pane loses its table, and `/place` needs its two forms (`Change::Move`, `Change::Place`) again. With tables beside the plan, both forms become one, and a move keeps the streams with no code for it.

### D2: An output shows a line by the line, not by the stream

An output shows a line if one of its streams matches `show` and none of its streams matches `omit`. With no `show`, the list is the id of the output, and `main` and `notices` for `main`. `check_streams` asks the same rule for the stream `notices`, so a layout whose only output of the notices omits them is bad.

### D3: The notice of a line that no output shows

If no output shows a line, the client names the streams of the line that no `show` matches. If each stream is matched, it names the streams that an `omit` matches, because an `omit` is then the reason. It then drops the quiet ones. So a page that `main` omits names `pages` and not `main`, and a quiet `chan-ooc` that each output omits stays silent. Alternative: name each stream of the line. That warns about `main` while the pane of `main` shows that stream.

### D4: Patterns lose `!`

`show`, `omit` and `quiet` are one type, a list of globs that matches if one glob matches. A pattern that starts with `!` is refused with a reason that names `omit`. `re:` and `/` stay reserved. The words `all`, `worlds` and `showing` leave `WORDS` in `crates/mu-config/src/layout/step.rs`, because no sentence uses them. Rejected by the owner: `!` in `quiet` only (clarify Q2).

### D5: The layout file

```toml
place = ["output", "editor below main", "output as comms right of main"]
quiet = ["sent"]

[outputs.comms]
show = ["chan-*"]
omit = ["chan-ooc"]
all_worlds = true
```

`LayoutFile` gets `quiet` and `outputs`, both optional, with `deny_unknown_fields` on each table. A key of `outputs` follows the rule of an id and is lower-cased; two keys that give one id are an error. An error names the field, such as `outputs.comms.show`. mu writes `place`, then `quiet` if it is not empty, then the tables in the order of the ids. One function in `mu-config`, beside `numbered`, gives the text of `quiet` and of the tables. The layout file of the server, `mu layout show`, `/layout plan`, `/output <id>` and `/quiet` all use it.

### D6: The API carries one `Plan` message

`Plan` holds `repeated string lines`, `repeated string quiet` and `map<string, OutputTable> outputs`. `NamedLayout`, `GetClientConfigResponse` (its `layout` field), `SaveLayoutRequest` and `EditLayoutResponse` carry a `Plan` in place of their lines. `EditLayoutRequest` gets two changes: `output` (the id, and an optional new value of each of `show`, `omit` and `all_worlds`) and `quiet` (a list). A list of a change is the message `PatternList` with `repeated string patterns`, because a `repeated` field of proto3 has no presence. So an absent list changes nothing, and an empty one resets the field. No field keeps its old form, because no release is published. Alternative: the tables as TOML text in the lines. That makes a second parser of the file format in each caller.

### D7: The two commands and their verbs

`/output <id>` prints the table. `/output <id> show <patterns>` and `omit <patterns>` take patterns with spaces or commas between them, which one function of `mu-config` reads for the commands and for the verbs, and `worlds all` or `worlds focus` sets `all_worlds`. `show` with nothing goes back to the default, and `omit` with nothing empties it. `/quiet` prints the list, `/quiet <patterns>` sets it, and `/quiet -` empties it. No stream starts with `-`, so `-` hides no name. Each change is a `Change` of the model, so it saves as `/place` does, and a change of `default` makes a layout of the device. The change that sets a table refuses an id that no line places as an output and that has no table, with a reason that names the id. The check is in `mu-config`, so the command and `EditLayout` share it.

`mu layout output <layout> <id>` takes `--show`, `--omit` and `--worlds`, and needs at least one. An empty value does what the command with nothing does. `mu layout quiet <layout> <patterns>…` needs at least one argument, and `-` empties the list. `mu layout show` prints the current values.

### D8: Internal streams later

#447 adds the prefix `__`. A list takes such a name today, because `_` is a character of a name. #447 adds in `crates/mu-config/src/stream.rs` that a glob with a wildcard does not match an internal stream, and that such a stream is quiet. Its output is then `output as names right of main` with `[outputs.names]` `show = ["__player_names"]`. This change writes that form into `docs/src/content/docs/decisions/internal-streams.md`, and #447 still adds the rules.

### D9: The order with #492

#492 changes the line rules of `evennia` and the reading of names. The work can meet it in `docs/src/content/docs/guides/configuration.md`. The implementation starts its edit of that page after the pull request of #492 merges, or rebases on it.

## Risks / Trade-offs

- [A player layout with `showing` turns bad at the upgrade] → The notice names the file, the line and the word, and the client falls back to `default`. The owner of the one install edits the files.
- [The change is large: model, API, two front ends] → The task groups follow the crates from `mu-config` out, and each group ends green.
- [`omit` on `main` hides a line that no other output shows] → D3 gives the warning.

## Requirement map

| Requirement | Decision |
|---|---|
| A layout has a list of quiet streams | D1, D5 |
| A place changes no table | D1 |
| An output shows the streams of its table | D1, D2 |
| A table omits the lines of a stream | D2, D3 |
| The tables of a layout are checked | D1, D5 |
| The guide of the layouts describes the tables | D5 |
| An output shows the lines of its id | D1 |
| One output is the main output | D1 |
| A line stays in the output where it arrived | D1 |
| A layout is a plan of numbered lines | D1 |
| A bad sentence makes its layout bad | D1 |
| A plan that mu writes again gives the same screen | D1 |
| The built-in layouts | D1 |
| The client draws dividers and title rows | D1 |
| The client checks the layout that it gets | D6 |
| A bad list of patterns is refused | D4 |
| A line shows in each output that matches it | D2 |
| A stream with no output gets one notice | D3 |
| A layout always keeps main and the notices | D1 |
| An output can show the streams of all worlds | D1 |
| A prompt goes to the outputs that show its streams | D1 |
| A line in an output of all worlds names its owner | D1 |
| A world sends a line by its own layout | D1 |
| Ids and stream names are lower case | D1 |
| A quiet stream gets no notice | D1 |
| No line has the mark of a notice | D1 |
| The layout files | D5 |
| The layout field names the layout in use | D6 |
| ListLayouts gives every layout | D6 |
| SaveLayout writes a layout file | D5, D6 |
| mu layout prints layouts | D5, D7 |
| EditLayout changes one line of a layout | D6, D7 |
| EditLayout refuses what it cannot save | D1 |
| DescribeLayout gives the panes of a layout | D1 |
| The output command changes the table of an output | D7 |
| The quiet command changes the quiet streams | D7 |
| The place command puts a block on the screen | D1 |
| The pane commands hide and resize a block | D1 |
| The plan commands list and edit the lines | D1 |
| A change keeps the other lines of the plan | D1 |
| A drag of a divider resizes two panes | D1 |
| A drag inside a pane still selects text | D1 |
| Each finished change saves the layout | D1 |
| A new configuration ends an edit of the layout | D1 |
| The name of a layout saved from a built-in layout | D1 |
| The active rule shows the accent | D1 |
| A stream name is an id | D4 |
| Keys move the focus | D1 |
| The echo of a send is in the stream sent | D1 |

## Reuse

- The tables follow the tables of a layer file, read with `serde` in `crates/mu-config/src/layer.rs`, and `LayoutFile` in `crates/mu-config/src/layout/builtin.rs`.
- The text of `quiet` and of the tables is one function in `crates/mu-config/src/layout/mod.rs`.
- The patterns reuse `Pattern` and `Patterns` of `crates/mu-config/src/stream.rs`, on the library `wildmatch`.
- The write of a layout file follows `crates/mu-server/src/store.rs` and `write::layout_text` in `crates/mu-server/src/write.rs`, which calls the function of `mu-config`.
- The commands follow the entries `place` and `pane-size` in `crates/mu-tui/src/registry.rs` and `crates/mu-config/src/entries.rs`.
- The verbs follow `Size` in `crates/mu-cli/src/layout_verb.rs`.
- The changes follow `Change` in `crates/mu-config/src/layout/change.rs`.

## Invariants

- I1: A layout that mu writes reads back to the same layout: the same tree, ids, quiet list and tables. Enforced: `crates/mu-config/src/layout/mod.rs`. Test: a property test in `crates/mu-config/tests/layout.rs` that writes any layout as the text of a layout file, and reads it through `LayoutFile` to an equal layout.
- I2: An output shows a line at most one time. Enforced: `crates/mu-tui/src/model.rs`. Test: `crates/mu-tui/tests/update.rs`, a line in two streams of one output.
- I3: No change of the plan drops or alters a table or the quiet list. Enforced: `crates/mu-config/src/layout/change.rs`. Test: the property test of the changes in `crates/mu-config/tests/layout.rs`.
- I4: Each layout that loads has `main` of the world in focus and an output that shows a notice. Enforced: `crates/mu-config/src/layout/mod.rs`. Test: `crates/mu-config/tests/layout.rs`.

## Not covered

- A comment in a layout file does not survive a change that mu writes. This is so today.
- Two clients that edit the tables of one layout at the same moment: the last save wins, as for two edits of a line today.
- A line that already lies in a pane stays there when `show` or `omit` changes.
- A hidden output keeps its table, so a later line that places another block with that id, such as `editor as comms`, is refused. The reason names the table.
