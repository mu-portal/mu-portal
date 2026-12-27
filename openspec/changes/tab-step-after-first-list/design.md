# Design

## Context

See `proposal.md` for the reason. These facts shape the design:

- With each command, a client gives a `Seen`: the current world, the id of the layout and the tab in front of each pane that it showed. `has_its_layout` in `crates/mu-model/src/commands.rs` compares it with the core before a command runs.
- Until the first list of the worlds ends, no world is the current world. Events of the worlds can come before that, so a pane with `worlds = ["*"]` can show a tab already.
- The event loop of the client takes one input at a time, and a change of the core can come between two keys. So the core can have a current world while `Seen` still names none.
- The check asks for the same current world for each command that needs the layout. For `tab-next` a difference is silent, and the text stays in the editor. After the Enter, the client takes the change and moves the text into the editor of the new current world. That is the screen of both failures.
- `Tabs` in `crates/mu-model/src/state/tabs.rs` gives each tab an id from one counter. A pane of an output with no `worlds` has a key with its world, so each world has other tabs there.

Not the cause, by a read of the code: the reader of the terminal, a paste, the late answers to the probe, the menu of completions and the keys that the client drops while the journal loads. A change of the layout drops the tabs, and both failures still showed the tab.

## Goals / Non-Goals

**Goals:**

- A tab command depends only on what it acts on: the layout and the tabs in front.

**Non-Goals:**

- A new field of `Seen`, or another meaning of a field.
- A sync of the client before each Enter. The core would then compare the command with a screen that the player did not see.

## Decisions

### D1: The ids of the tabs replace the comparison of the worlds

`has_its_layout` asks for the id of the layout for each command, as today. For `Needs::Tab` and `Needs::TabOrWarning` it then asks `has_its_tabs`, and not for the same world. For `Needs::Layout` and `Needs::LayoutOrWarning` it still asks for the same world.

This is safe, because the id of a tab says more than the world:

- A shared pane has the same tabs for each current world. The same id in front means that the player saw this tab in front.
- A pane of one world has other ids for each world. After a change of the current world, the ids differ, and the check refuses.
- If only one of two such panes has tabs, the check compares an id with nothing, and refuses.
- If neither has tabs, there is no tab to act on. `tab-next` then changes no tab, and `tab-send` gives the warning of `reply_check`.

`reply_check` takes the world of the tab. A tab has no world only in a pane of one world, and there the ids prove that the current world is the one that the client showed.

Alternative: treat only "no world shown" as a match. It repairs the start of a client, but not the same race at a change of the current world, such as the removal of a world.

Alternative: a warning in place of the silence. The player would then know that the Enter did nothing, but the command would still not run.

### D2: One test for the race, and tests of the check in the core

The test `the_first_list_between_a_command_and_its_enter` in `crates/mu-tui/tests/update.rs` gives the core the first list after the text and before the Enter, and the model does not take the change in between. So it forces the order with no wait, and it fails each time without D1. The other scenarios call the core with an older `Seen` in `crates/mu-model/tests/seen.rs`, as the tests there do.

### D3: The test on the built client waits for the current world

`a_reply_goes_to_the_world_of_the_tab` in `crates/mu-cli/tests/client.rs` waits until the top row shows `[alpha/aria]`, before it types a line. D1 makes `/tab-next` work without it. But `/tab-send` needs the page form of the world, which comes with the list of the worlds. The tab alone does not prove that the list arrived.

No other test of that file has the fault, by a read of each one. The other tests that type into a pane of tabs use a pane of one world, whose tabs show only after that world is the current one. The other tests wait for a greeting, for a world in the top row or for a text of a pane of one world.

### D4: A reply looks for the world as the send does

`reply_check` looks for the world of the tab with `find_shown`, as `send_text` does. Before, it used `find`, which also gives a world that left the list. The check then passed, the send failed, and the client cleared the text. D1 opens a new way to this loss, because the removal of the current world no longer stops `tab-send` first. The loss was there before for a client with the newest snapshot too.

### What enforces each rule

The tests of the scenarios enforce each requirement. Review alone enforces that a new test on the built client waits for the state that it needs.

### Telemetry, seams, diagrams and stored data

The change adds no entry point, no exit point and no seam. It builds no planned part of the architecture and changes no stored data. So it needs no span, no contract test, no diagram and no migration.

## Risks / Trade-offs

- [A tab command now runs after a change of the current world, where it did nothing before] → It runs only if the shown tab is still in front, so it does what the player saw.
- [#924 changes the type of the world in `Seen`] → This change removes one use of that field and adds none. #749 blocks #905, and #924 comes after #905, so both start from this result.

## Requirement map

| Requirement | Decision |
|---|---|
| A step of a tab needs the shown tab | D1, D2, D3 |
| The entry tab-send refuses with a reason | D4 |
| The entry tab-send needs the shown tab | D1, D2, D3 |

## Reuse

- The check: `has_its_layout` in `crates/mu-model/src/commands.rs` and `has_its_tabs` in `crates/mu-model/src/tab_commands.rs`.
- The tests of the core: `Rig` in `crates/mu-model/tests/support/mod.rs`, and `show_tab`, `tab_names`, `with_comms` and `with_pages` in `crates/mu-model/tests/seen.rs`.
- The test of the race: `Client::starting`, `with_layouts`, `page_line` and `press_first` in `crates/mu-tui/tests/update.rs`.
- The wait for the current world: `wait_top` in `crates/mu-cli/tests/support/process.rs`.

## Invariants

- I1: A tab command changes no tab and sends no page, unless the tab in front of each pane that it acts on is the one that the client showed. Enforced: `crates/mu-model/src/tab_commands.rs`. Test: `the_pane_of_another_world`.

## Not covered

- A tab command for a shared pane, if the layout also has a pane of one world with tabs and the current world changed. `has_its_tabs` compares each pane that the client showed, and the second pane has other tabs now. So the command does nothing, which is the careful result.
- A new current world with another layout. The layout on the screen is then another one, so `tab-next` still does nothing with no notice.
- `pane-next` and a click on a block of a stack. Issue #926 holds them.
- A tab command that comes while the journal loads. The client drops each key then, as the spec of the terminal client says.
