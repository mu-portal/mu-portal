# Proposal

## Why

A sentence such as `editor below main` is easy to read, and it is also the command after `/place`. But a sentence of an output also names its streams, its exclusions and the scope `of all worlds`, and the `quiet` line places no block. Each new setting adds grammar and a reserved word. There is also no way to keep a line out of an output by one of its streams. #460 tracks this change.

## What Changes

- **BREAKING** The sentences in `place` only place blocks and give their sizes. `showing` and `of all worlds` are no forms of a sentence, and the `quiet` line is no line of a plan.
- A layout gets a table `[outputs.<id>]` with `show`, `omit` and `all_worlds`, and a top-level list `quiet`.
- `omit` leaves out each line that is in one of its streams, also if the line is in a stream of `show`.
- **BREAKING** `!` is no part of a pattern.
- A command `/output <id>` and a verb `mu layout output` set the table of an output. A command `/quiet` and a verb `mu layout quiet` set the quiet streams.
- The API carries the lines, the tables and the quiet streams of each layout.
- The built-in layout `default` has four lines and `quiet = ["sent"]`.

What you notice:

- A layout file with `showing`, `of all worlds` or a `quiet` line is bad. The server skips it with its notice, and you edit it by hand. mu converts nothing.
- `/place output as comms right of main` makes a pane for the stream `comms`. `/output comms show chan-* pages` then names its streams.
- `/output <id> show` with no pattern goes back to the default. `omit` with no pattern and `/quiet -` empty a list.
- `/output` sets a table for an output on the screen, or for an id that already has a table. It refuses each other id, so a typing error makes no table.
- A hidden pane keeps its table.
- A table for an id that the plan places as another block, such as `editor`, makes the layout bad.
- Limits: a list has at most 32 patterns of at most 64 characters, `show` has at least 1 pattern, and a layout has at most 32 tables. The limit of 32 lines counts the lines of `place` only.
- The words `all`, `worlds` and `showing` are free, so an id or a stream can have one of these names.
- `quiet` cannot exclude a stream from a wildcard. To keep one channel loud, list the quiet ones.
- A line that `omit` keeps out of every output gives the notice of a stream with no output, unless that stream is quiet.
- `/layout plan` and `mu layout show` print the numbered lines, then `quiet` and each table as a layout file writes them. A table has no line number, so `/layout edit` does not take it.

Differs from the convention of the field: MUD clients set the streams of a window in a dialog. Here they are a table of a file, set by a command.

Not tested: no new case needs a live game.

Not in this change:

- A gag in a rule (#59).
- Internal streams with the prefix `__` (#447). This change writes the form that #447 uses into the decision page.
- A conversion of old layout files. No release is published.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `client-layout`: the streams of an output come from its table, `omit` leaves lines out, and `quiet` is a list of the layout.
- `layout-editing`: the commands `/output` and `/quiet`, and the plan commands without a `quiet` line.
- `config-store`: the fields of a layout file, the calls that carry a layout, and the verbs `mu layout output` and `mu layout quiet`.
- `line-rules`: `showing`, `all` and `worlds` are no longer reserved names.
- `terminal-client`: two scenarios write an output of all worlds with a table.
- `client-notices`: one scenario writes its layout with tables.

## Impact

- `crates/mu-config` (layout model and patterns), `crates/mu-proto` (`portal.proto`), `crates/mu-server` (read, check and write of layout files), `crates/mu-tui` (routing and commands), `crates/mu-cli` (`mu layout`).
- The guides of the layouts and of the configuration, and the decision pages of the layout model and of internal streams.
- No new dependency.
