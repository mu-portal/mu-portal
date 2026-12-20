# Proposal

## Why

Each layout must hold the output `main`. That rule fits one screen that is the whole client. A second client of the same person, with its own device name, can be a second screen. Such a screen shows only side streams, such as the pages and the channels. The rule refuses its layout. #538 tracks this change.

## What Changes

- A layout holds at most one `output` with the id `main`. A layout with none is a good layout.
- The client accepts a change that leaves the layout with no `main`, from a command, the mouse and arrange mode.
- In a layout with no `main`, the alert bar shows over the top row of the first output of the plan.
- In a layout with no `main`, each other rule that names the pane of a world uses the first output of the plan: the output on the lowest-numbered line. If that output is behind another output in a stack, the rules use the output in front. It stays the pane of the world when it shows no line of that world. The scroll keys, the return to the bottom after a send and the pane of no world are such rules. The client core names that pane, so each client uses the same one.
- The notice of a stream with no output does not change. So the stream `main` gets that notice in a layout that leaves it out, unless the stream is quiet.
- The built-in layout `default` keeps its four lines.

What you notice:

- The server and `mu layout show` accept a layout file with the lines `output as side` and `editor below side`, and a table `[outputs.side]` with `show = ["pages", "chan-*", "notices"]`.
- `/pane hide main` works while another output shows `notices`. Without such an output, the client refuses it with the reason of the notices.
- A second screen sets `quiet`, for example `quiet = ["*"]`, and then it gets no notice for the streams that it leaves out. With no `quiet`, each stream that no output shows gives its one notice for each world.
- `/pane hide main` and the hide key of arrange mode ask for no confirmation. Undo and Esc in arrange mode, and `/place output`, bring `main` back.
- A second `mu client --device side` beside the first client is a second screen. Its device layer names its own layout.
- An entry of `[world-layouts]` still beats the field `layout`, also an entry of `global.toml` against a device layer. So the second screen draws the layout of such an entry, until `/layout here side` on that screen writes an entry for that world into its device layer. The guide of the layouts shows this setup.
- An entry of `[world-layouts]` can name a layout with no `main`.
- A layout with no `editor` is still bad, and so is a layout with no output that shows `notices`.
- A second `main` is still bad, and the table of `main` still cannot set `all_worlds`.
- The words of a sentence do not change. `output` with no `as` still makes the block `main`.

Differs from the convention of the field: a MUD client keeps one main output window on each screen. Here a screen can leave it out, and only the notice of a stream with no output guards the lines of the stream `main`.

Not tested: no new case needs a live game.

Not in this change:

- A layout with no editor, or with no output that shows the notices.
- A notice that knows the other screens of the person. Two screens that both leave out a stream each give the notice. #539 gives the server the facts for a later rule.
- A surface name under the device name, for two windows of one device.
- A screen that follows the focus of another screen.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `client-layout`: a layout holds at most one `main`, a layout with none is good, and the client accepts a change that leaves none.
- `client-notices`: the place of the alert bar in a layout with no `main`.
- `terminal-client`: the pane that the scroll keys and a send act on, and the pane of no world, in a layout with no `main`.
- `client-model`: the snapshot names the pane of the world in focus, or of no world, so each client uses the same pane.

## Impact

- `crates/mu-config`: the check of a layout. The server takes the check from this crate.
- `crates/mu-model`: the pane of a world and the pane of no world in a layout with no `main`, a value of the snapshot that names them, and the refusals of a change that a command gives, such as `/pane hide main`.
- `crates/mu-tui`: the place where the alert bar draws, the scroll keys and the return to the bottom after a send on the pane that the core names, the hint in the pane of no world, and the refusals of a change by the mouse and in arrange mode.
- The guide of the layouts, and the decision page of the layout model.
- No change to the API and no new dependency.
