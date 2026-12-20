# Proposal

## Why

An output follows the world in focus. With `all_worlds = true` in its table, it shows every world. Nothing lies between the two. A player with four worlds cannot make one pane for the channels of two of them. #543 tracks this change.

## What Changes

- The table of an output can set `worlds`, a list of patterns of world ids.
- An output with `worlds` shows its streams for each world that matches a pattern, in one pane. If the focus moves, it keeps its lines.
- **BREAKING**: the field `all_worlds` goes away, with no alias and no warning period. `worlds = ["*"]` says the same thing.
- A migration writes `worlds = ["*"]` in place of `all_worlds = true` in a layout file. `mu doctor` in its fix mode runs it, and a migration verb runs it too. #256 holds both, so this change waits for it.
- An output with no `worlds` follows the world in focus, as it does today.
- Each line of an output with `worlds` names its owner, as a line of an output of all worlds does today.
- The table of `main` cannot set `worlds`.

What you notice:

- `[outputs.comms]` with `show = ["chan-*", "pages"]` and `worlds = ["alpha/*", "beta/bryn"]` shows those streams for the worlds of `alpha` and for `beta/bryn`.
- A pattern is a glob with `*` and `?`, as in `show`. It matches the full id of a world, such as `alpha/aria`.
- Without `worlds` in its table, no pane shows more than one world. No default and no built-in layout sets it.
- After an update, `mu doctor` finds each layout file with `all_worlds`, and its fix mode changes the file to `worlds = ["*"]`. The migration verb of #256 does the same. You do not edit the file by hand.
- Until the migration runs, a layout file with `all_worlds` is bad, and the reason names the field.
- An empty `worlds` list makes its layout bad, and so does a list of more than 32 patterns.
- A pattern that matches no world of the server is no error. A world that comes later can match it.
- The world in focus gets no special place. An output with `worlds` that leaves it out shows none of its lines.
- If no output shows a stream for a world, that stream counts as not shown for that world. So the notice of a stream with no output still tells the truth.

Differs from the convention of the field: a MUD client ties each window to one world. Here one pane can show a chosen set of worlds, and only by configuration.

Not tested: no new case needs a live game.

Not in this change:

- A tab for each world in such a pane. The change "output-groups" (#542) holds the tabs.
- A reply from such a pane. With #542, the tab of a person belongs to one world, and a reply goes to that world.
- A window or a client that stays on one world while the focus moves elsewhere.
- A set of worlds for the `tabs` block or the statusline.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `client-layout`: the field `worlds` of a table replaces `all_worlds`, and the check of a table.
- `layout-editing`: the commands that show and change a table use `worlds`.

## Impact

- `crates/mu-config`: the field `worlds`, the check of a table and the end of `all_worlds`.
- The migration of a layout file with `all_worlds`, which `mu doctor` and the migration verb of #256 run.
- `crates/mu-model`: the choice of the worlds of an output, which decides the owner of its pane, the notice of a stream with no output, and the command `/output <id> worlds`.
- `crates/mu-tui`: the owner before each line of a pane that shows more than one world. It draws that today for an output of all worlds.
- `crates/mu-proto` and `crates/mu-server`: the table of an output in `portal.proto` carries `all_worlds` today, so the API changes with the field.
- `crates/mu-cli`: the flag `--worlds` of `mu layout`, which takes `all` or `focus` today.
- The guide of the layouts, and the decision page of the layout model.
- No new dependency.
