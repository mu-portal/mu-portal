# Proposal

## Why

The screen rules run in the core, and each client draws what its last snapshot holds. The core can move on before the client takes the change. A command that names no target then acts on the newer state, and not on what the user saw. For example, `alert-dismiss` can remove an alert that the user never saw, and `connect` can connect another world.

The change is tracked by issue #620. It comes before the Mac app (#555), because it changes the interface of the core.

## What Changes

- **BREAKING** for a caller of `mu-model`: each command and each typed text carries one value, `Seen`. It says what the client showed: the world in focus, the worlds in their order, the id of the alert and the id of the layout. The snapshot gives this value.
- The snapshot gives an id to the alert and an id to the layout. Two alerts with the same text have two ids.
- `alert-dismiss` removes the alert that the client showed, and no other one.
- `connect`, `disconnect` and `refresh-player-names` with no world act on the world that the client showed in focus.
- `focus-1` to `focus-9`, `focus-next` and `focus-prev` count in the list of the worlds that the client showed.
- A command that changes, saves or chooses the layout of the screen runs only if the client showed the layout that the core holds now. `/layout use` is no such command: it names its layout and sets the one of the device, so it runs in each case.
- `layout-next` keeps the world and the layout of the key press until the server answers with the names of the layouts.
- The page "Client layers" gets the three rules of the issue.

What you notice, each time only if something changed in the moment before your key:

- A command for a world that just left the list does nothing. The warning is `no world is named alpha/aria`, the same text as for a typed command that names such a world. This also holds for `focus-3`.
- A layout command does nothing after the focus or the layout changed. The warning is `the layout on the screen changed first, so this command changed nothing`. A typed command stays in the editor, so you press Enter to run it again. These commands are `/place`, `/pane hide`, `/pane size`, `/output` and `/quiet` with a new value, `/layout insert`, `/layout delete`, `/layout edit`, `/layout save`, `/layout here` and `layout-next`.
- `pane-next` and a click on a title do nothing in that case, with no warning. You press the key again.
- A dismiss of an alert that is gone does nothing, with no notice. A newer alert stays until you dismiss it too.
- Nothing else changes: no key, command, default or limit.

Differs from the issue: the issue names an id, a world or a revision as the form of a target. The change uses ids and worlds, and no revision. While a journal loads, an event can change the worlds and the focus with no new revision, so one revision can name two states.

Differs from the convention of the field: a check of this kind usually compares one version number of the whole state. Here the client names the parts that it showed. So a new line or a new unseen mark does not refuse a command.

Not in this change:

- A check on the server. Another device can change a layout, and this core learns of it only with the next configuration. Until then, a save of this client still writes over that change. Issue #626 adds a version that the server checks, and it comes directly after this change.
- A version of a world in the calls of the server. #346 adds it with the edit of a world.
- A lease for a layout or for a world.
- A target for the start of arrange mode and for the completion. The part "Not covered" of the design gives the reasons.

Not tested: no test covers a native client, because none exists.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `client-model`: each command and each text says what the client showed, and the core acts on that. The alert and the layout have an id.

## Impact

- Code: `crates/mu-model` (the interface, the commands, the notices and the layouts) and `crates/mu-tui/src/model.rs` with `crates/mu-tui/src/update.rs`, which give the new value.
- Tests: each caller of the two calls in `crates/mu-model/tests`, `crates/mu-tui/tests` and `crates/mu-cli/tests/client_library.rs`.
- Documentation: `docs/src/content/docs/decisions/client-layers.md` and `docs/src/content/docs/guides/layouts.md`.
- No change of the API, of the stored data, of a dependency or of an edge between two crates.
