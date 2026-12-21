# Proposal

## Why

An output follows the current world. With `all_worlds = true` in its table, it shows every world. Nothing lies between the two. A player with four worlds cannot make one pane for the channels of two of them. #543 tracks this change.

The change uses the names of command-names (#691): `/output-set`, `mu layout output-set`, `worlds current` and "the current world". Its work starts after command-names merges.

## What Changes

- The table of an output can set `worlds`, a list of patterns of world ids.
- An output with `worlds` shows its streams for each world that matches a pattern, in one pane. If the current world changes, it keeps its lines.
- **BREAKING**: the field `all_worlds` goes away, with no alias and no warning period. `worlds = ["*"]` says the same thing.
- Each requirement and scenario that names `all_worlds` today names `worlds` instead, such as the rule that a place changes no table.
- **BREAKING**: in the API, `OutputTable.worlds` and `OutputChange.worlds` replace `all_worlds`, with no alias. The old field numbers and the old name are reserved.
- A migration step `output-worlds` writes `worlds = ["*"]` in place of `all_worlds = true` in a layout file, and drops `all_worlds = false`. `mu migrate --apply` and `mu doctor --fix` run it.
- An output with no `worlds` follows the current world, as it does today.
- Each line of an output with `worlds` names its owner, as a line of an output of all worlds does today.
- The table of `main` cannot set `worlds`.
- `/output-set <id> worlds <patterns>` and `mu layout output-set --worlds <patterns>` set the list. `worlds all` sets `["*"]`, and `worlds current` removes the field.

What you notice:

- `[outputs.comms]` with `show = ["chan-*", "pages"]` and `worlds = ["alpha/*", "beta/bryn"]` shows those streams for the worlds of `alpha` and for `beta/bryn`.
- A pattern is a glob with `*` and `?`, as in `show`. It matches the full id of a world, such as `alpha/aria`, and `*` also matches the `/`.
- A pattern with no `*` and no `?` must be a world id. So `worlds = ["alpha"]` makes its layout bad, and the error names the field and the pattern.
- Without `worlds` in its table, no pane shows more than one world. No default and no built-in layout sets it.
- After an update, a layout file with `all_worlds` is bad, and the client skips it, as it skips any bad layout file. The notice of the server names the file, the step `output-worlds` and `mu migrate --apply`, and so do `mu layout list` and `mu doctor`. The client says that no good layout has that name, and it uses the next choice or `default`.
- `mu migrate --apply` changes the file and leaves `<file>.before-output-worlds` beside it. You do not edit the file by hand.
- An empty `worlds` list makes its layout bad, and so does a list of more than 32 patterns or a pattern of more than 129 characters.
- A pattern that matches no world of the server is no error. A world that comes later can match it.
- The current world gets no special place. An output with `worlds` that leaves it out shows none of its lines.
- If no output shows a stream for a world, that stream counts as not shown for that world. So the notice of a stream with no output still tells the truth.
- A layout must keep an output of the notices. If an output with `worlds` is that output, its list must hold `*`.
- A client of one build on a server of another build does not see the field of the other build. `mu doctor` reports a server of another build.

Differs from the convention of the field: a MUD client ties each window to one world. Here one pane can show a chosen set of worlds, and only by configuration.

Not tested: no new case needs a live game.

Not in this change:

- A tab for each world in such a pane. The change "output-groups" (#542) holds the tabs.
- A reply from such a pane. With #542, the tab of a person belongs to one world, and a reply goes to that world.
- A window or a client that stays on one world while the current world changes.
- A set of worlds for the `tabs` block or the statusline.
- A hint to migrate in the client.
- A check of the build of the server at the start of a client.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `client-layout`: the field `worlds` of a table replaces `all_worlds`, the check of a table and of a pattern list of worlds, the lines that a pane of a set of worlds shows, and the output of the notices.
- `layout-editing`: the command `/output-set <id> worlds` takes a list of patterns.
- `config-store`: the verb `mu layout output-set --worlds` takes a list of patterns.
- `data-migration`: the step `output-worlds`.
- `client-model`: a line in a pane of a set of worlds names its owner.
- `client-notices` and `terminal-client`: the scenarios that set `all_worlds` set `worlds`.

## Impact

- `crates/mu-config`: the field `worlds`, the check of a table and of a world pattern, and the end of `all_worlds`.
- `crates/mu-server`: the step `output-worlds` at the end of `STEPS` in `migrate.rs`, after the step `command-names`, and the table of an output in the service.
- `crates/mu-model`: the owner of the pane of an output with `worlds`, the lines that it takes, the notice of a stream with no output, and the command `/output-set <id> worlds`.
- `crates/mu-tui`: the owner before each line of a pane that shows a set of worlds. It draws that today for an output of all worlds.
- `crates/mu-proto`: the table and the change of an output in `portal.proto`.
- `crates/mu-cli`: the flag `--worlds` of `mu layout output-set`.
- Docs: the guide of the layouts, the command reference (the argument of `output-set`), the guide of `mu doctor` and `mu migrate`, and the decision page of the layout model. The change adds, renames and removes no command and no verb, and it adds no word to the dictionary of the commands. The glossary entry of an output names the current world, so a task reviews it, and the decision page Command names does not change.
- No new dependency.
