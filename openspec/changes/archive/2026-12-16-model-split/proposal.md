# Proposal

## Why

The type `Model` of the terminal client has 52 fields, and each function of `update.rs` can read and write each one. So no rule of the model has an owner, and a change of one field can break a rule that another file holds. The next change, `client-model` (#570), moves the screen rules into a crate with no terminal. It needs whole parts to move, not single fields.

The change is tracked by issue #294. It is finding 7 of the architecture review of 2026-12-02.

## What Changes

- 38 of the 52 fields move into eight sub-models. Each sub-model has private fields, and a function outside it calls its methods:
  - `Session`: the worlds, the focus, the sends and the list of the worlds
  - `LayoutSet`: the layouts, their names and the block in front of each stack
  - `Notices`: the kept notices, the alerts and the notice of the statusline
  - `Panes`: the state of each output pane
  - `Editors`: the editors, the input focus and the completion
  - `Keys`: the four keymaps, the key sequence that waits and the armed quit
  - `LateReplies`: the late answers of the startup probe
  - `Edits`: arrange mode, the drag of a border and the mouse
- The first three sub-models name no terminal. They are on the side of the cut that #570 moves.
- The geometry of the screen moves from `view` into a module of its own. `update` and arrange mode call that module, and they name no function of `view`.
- Three new source rules hold the private fields and these two boundaries.

What you notice: nothing. No key, text, default, limit or refusal changes. No existing test of the terminal client changes, and that is the proof. The change only adds tests.

Differs from the issue:

- The issue asks for one pull request for each sub-model. The owner chose one pull request on 2026-12-16, because the implementation review reads the diff between the branch and `main`.
- The issue names five sub-models. Two of them, `layouts` and `input`, hold a part with a terminal and a part with none, so each is split. `Keys` is new, because its state is the one that most functions write.
- The issue asks that the geometry comes in as a message or as a field. The size of the screen stays such a field. `view` writes it, inside the draw that the event loop starts. It must first read the old size, to see whether the screen got too small or big enough again. The rectangles are a function of that size, the layout and the editors. A stored copy of them can be older than the model.

Not in this change:

- A new crate, the snapshot and the listener. #570 holds them.
- The 14 fields that stay in `Model`. The design lists each one with its reason.
- A split of `update.rs` into several files, and a limit for the complexity of a function. `step` and `act` get shorter, because their rules move into methods.
- Typed errors in the library crates, #298, and one entry id type, #292.

Not tested: no new case needs a live game.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `developer-workflow`: three new requirements for the source rules of `mu-tui`. The sub-models keep their fields private, `update` works without `view`, and the screen rules of the model name no terminal.

## Impact

- `crates/mu-tui/src`: `model.rs` becomes the module `model` with one file for each sub-model. `update.rs`, `view.rs`, `config.rs`, `layouts.rs`, `arrange.rs`, `completion.rs`, `statusline.rs` and `run.rs` call methods in place of fields. The new file `geometry.rs` holds the functions of the geometry.
- `crates/mu-cli/tests/source_rules.rs`: three new rules.
- The public names of `mu-tui` stay the same. `mu-cli` does not change.
- The decision page of the terminal client architecture, and the description of the model in `architecture/model.c4`.
- No change note, because a user sees no change. The pull request says so.
- No new dependency, no change of the API and no change of stored data.
