# Design

## Context

See `proposal.md` for the reason, and `explore.md` for the choices of the owner.

The code of today holds these facts:

- The core steps a tab. `Command::TabNext` of `crates/mu-model/src/edge.rs` has no value. `tab_next` of `crates/mu-model/src/tab_commands.rs` takes the first of `grouped_blocks`: the output blocks in front whose table has a group, in the order of the plan.
- Before a tab command runs, `has_its_tabs` of the same file compares the tab in front of the pane that the command acts on, and of each pane that the client named, with what the client showed.
- `Seen` of `crates/mu-model/src/edge.rs` is what a client showed. `Snapshot::seen` of `crates/mu-model/src/key.rs` makes it. The terminal client gives it at two places: `Model::run` in `crates/mu-tui/src/model.rs` for a key, a click and the list of commands, and the send of the editor in `crates/mu-tui/src/update.rs` for a typed text.
- The pane that has the scroll keys is a state of the terminal client alone: `scroll_block` of `crates/mu-tui/src/model.rs`, read by `scroll_place` of `crates/mu-tui/src/geometry.rs`.
- An entry with an optional argument is one row of `with_arg` in `crates/mu-model/src/commands.rs` and one row of `takes` in `crates/mu-config/src/entries.rs`. A key, a typed command, the completion and the list of commands then take the argument with no more code.

## Goals / Non-Goals

**Goals:**

- One function that chooses the pane of a step, for the check of the shown tabs and for the step.
- The same pane for a key and for a typed command.

**Non-Goals:**

- The core keeps no state of the scroll keys. The scroll stays a matter of each client, as `docs/src/content/docs/decisions/client-layers.md` says.
- No change of the editor state and of the quit code.

## Decisions

### D1: Two commands with an optional name

`Command::TabNext` becomes `TabNext(Option<String>)`, and `TabPrev(Option<String>)` comes beside it. The value is the text of the argument. Both need what `TabNext` needs today: `Needs::Tab`. The entries `pane-tab-next` and `pane-tab-prev` are two rows of `with_arg` with `ArgKind::Block`, not required. Their descriptions are `show the next tab of a pane, by default the pane with the scroll keys` and `show the tab before in a pane, by default the pane with the scroll keys`.

Alternative: one command with a direction. Refused: each other step of the core, such as `FocusNext` and `FocusPrev`, has two variants.

Alternative: a kind of argument of its own that offers only the panes with tabs. Refused: it adds a type to the interface for a shorter list of values.

### D2: `Seen` says which block has the scroll keys

`Seen` gets the field `scroll: Option<BlockName>`: the block in front of the pane that has the scroll keys of the client, or none. `Snapshot::seen` gives none, because a snapshot does not hold the scroll keys. The terminal client fills the field in one new method, `Model::seen_now` in `crates/mu-tui/src/model.rs`. The function `scroll` of `crates/mu-tui/src/update.rs` finds the same block today, from `scroll_place` and `front` of `crates/mu-tui/src/geometry.rs`. That code moves into one function `scroll_front` of `crates/mu-tui/src/geometry.rs`, and `scroll` and `Model::seen_now` both call it. `Model::run` and the send of the editor both call it, so no command goes to the core with another value.

The Mac app fills the same field with the block that its scroll keys move. A client with no such thing gives none and gets the first pane with tabs.

Alternative: the terminal client finds the pane and gives its name in the argument. Refused: the core reads a typed command, so the client then has to parse it a second time.

Alternative: the two entries belong to the terminal client, as `scroll-next` does. Refused: the Mac app then needs a second copy of the rule.

### D3: One function chooses the pane

A new function `step_block` in `crates/mu-model/src/tab_commands.rs` takes the `Seen`, the optional name and the name of the entry. It gives the block, or the text of a warning:

1. With a name, `BlockName::new` reads it. If no output block in front with a group has the name, it gives one of three warnings. A block that is not in front of its stack is `behind another block`. Another block of the layout `has no tabs`. Each other text, also one that `BlockName::new` refuses, is `no block on the screen is named <text>`. The warning holds the text as the player typed it.
2. With no name, and if `grouped_blocks` holds the block of `Seen::scroll`, it takes that block.
3. In each other case, it takes the first of `grouped_blocks`. With none, it gives the warning `no tabs`, which names the entry.

`has_its_tabs` and the step both call it. For a warning, `has_its_tabs` counts no acted pane, so the command goes on to the step, which shows the warning. The checks of the layout id and of the shown tabs still come first. So a step from an old layout stays silent, as the standing requirement says.

The test whether a block is behind another one is a closure of `grouped_blocks` today. It becomes a method of `State` in the same file, and `grouped_blocks` and `step_block` both call it.

The three texts are functions of `crates/mu-model/src/texts.rs`, beside `no_tabs`, which gets the name of the entry as a parameter.

### D4: The step back

`PaneTabs::step` of `crates/mu-model/src/state/tabs.rs` gets the parameter `forward: bool`, as `move_focus` of `crates/mu-model/src/commands.rs` has one. Back from the first tab, which is `all`, comes the last one. `tab_next` becomes `tab_step`, which takes the block from `step_block` and gets the direction.

### D5: The default keys

`crates/mu-config/src/default-keys.toml` gets `"alt+period" = "pane-tab-next"` and `"alt+," = "pane-tab-prev"` after the line of `alt+s`, and `"leader t p" = "pane-tab-prev"` after `leader t n`. `pnpm keys:build` writes the tables of the guide. The dictionary in `crates/mu-tui/src/dictionary.rs` holds the noun and the verb already.

The editor widget reads neither of the two single keys, as F10 of the record of `key-arguments` lists. So no key of the editor goes away.

### D6: No migration

The format of a client layer does not change. `pane-tab-next` with no argument stays a good value, and `KEY_ARGUMENT_VALUES` still writes it. So the change has no step of `mu migrate`, no copy of a file and no test with old data.

### D7: The pages and the change note

The proposal lists the pages. The change note has the kind Added. It says: the name of a pane for `pane-tab-next`, the new entry, the default keys, which pane a step with no name takes, the two lines for a second pane, and that an older build of the client reads a layer with such a line as bad. Review alone covers the words. `mise run docs:check` compares the tables of the keys with the file.

### D8: No span and no metric

The change adds no entry point, no exit point and no seam, so it adds no telemetry.

## Risks / Trade-offs

- [A player pressed `leader t n` for `chat` while `dm` had the scroll keys, and now steps `dm`] → The owner chose this (C4 of the record of `key-arguments`). The name of the pane shows in reverse, and the change note says it.
- [`Seen` gets a field, so each place that builds one changes] → Only `Snapshot::seen` and `after_moves` of `crates/mu-model/src/commands.rs` build one, and `after_moves` copies the other fields.
- [Another change edits `crates/mu-model` and `crates/mu-tui` for the editor state and the quit] → This change edits other functions. The first task takes the newest `main`, and the last one takes it again before the pull request.
- [`Model::seen_now` solves the layout one more time for each command] → Each frame solves it too, and a command runs one time for a press.

## Requirement map

| Requirement | Decision |
|---|---|
| The entry pane-tab-next shows the next tab | D1, D2, D3 |
| The entry pane-tab-prev shows the tab before | D1, D3, D4 |
| A tab step takes the name of a pane | D1, D3 |
| A tab step with a name that has no tabs in front gives a warning | D3 |
| The single keys of the tab step | D5 |
| A step of a tab needs the shown tab | D1, D3 |
| A command says which pane has the scroll keys | D2, D3 |
| The entries of a pane tab are in the group Blocks | D1 |
| The default sequences of the panes | D5 |

## Reuse

- `Command::TabPrev`: a variant beside `TabNext` in `crates/mu-model/src/edge.rs`, as `FocusPrev` is beside `FocusNext`.
- The rows of the two entries: `with_arg` in `crates/mu-model/src/commands.rs`, `shared` in `crates/mu-tui/src/registry.rs` and `takes` in `crates/mu-config/src/entries.rs`, as for `players-refresh`.
- The values of the argument: `ArgKind::Block`, which `block-hide` uses, in `crates/mu-model/src/edge.rs`, with no change.
- The field `Seen::scroll`: beside `tabs` in `crates/mu-model/src/edge.rs`.
- `Model::seen_now`: calls `Snapshot::seen` of `crates/mu-model/src/key.rs`, and `scroll_front` of `crates/mu-tui/src/geometry.rs`.
- `scroll_front`: the code of `scroll` in `crates/mu-tui/src/update.rs`, moved and not copied.
- `step_block`: uses `grouped_blocks` and its test for a block behind another one, both of `crates/mu-model/src/tab_commands.rs`, and `BlockName::new` of `crates/mu-config/src/layout/step.rs`.
- The warnings: functions beside `no_tabs` in `crates/mu-model/src/texts.rs`.
- The step back: the parameter `forward`, as in `move_focus` of `crates/mu-model/src/commands.rs`.
- The tests: the helpers of `crates/mu-model/tests/seen.rs`, `crates/mu-tui/tests/update.rs`, `crates/mu-tui/tests/app.rs` and `crates/mu-cli/tests/client.rs`.
- The tables of the guide: `docs/keys/tables.mjs`, with no change.
- No new crate and no new tool.

## Invariants

- I1: A tab step changes the tab in front of at most one pane. Enforced: `crates/mu-model/src/tab_commands.rs`. Test: `a_step_of_the_second_pane` in `crates/mu-tui/tests/update.rs`.
- I2: A step forward and then a step back in the same pane give the tab of before, for each number of tabs and each tab in front at the start. Enforced: `crates/mu-model/src/state/tabs.rs`. Test: `a_step_and_a_step_back` in `crates/mu-model/tests/seen.rs`.
- I3: A step with a name never steps a pane of another name. Enforced: `crates/mu-model/src/tab_commands.rs`. Test: `a_name_with_no_tabs_in_front` in `crates/mu-model/tests/seen.rs`.
- I4: A typed command and a key give the same block of the scroll keys to the core. Enforced: `crates/mu-tui/src/model.rs`. Test: `a_key_and_a_typed_step_take_the_pane_with_the_scroll_keys` in `crates/mu-tui/tests/update.rs`.
- I5: The table of the entry names and the registry agree on the argument of the two entries. Enforced: `crates/mu-config/src/entries.rs`. Test: `the_entry_table_matches_the_registry` in `crates/mu-tui/tests/keymap.rs`.
- I6: The check of the shown tabs reads the pane that the step takes. Enforced: `crates/mu-model/src/tab_commands.rs`. Test: `the_check_reads_the_stepped_pane` in `crates/mu-model/tests/seen.rs`.

## Not covered

- A pane of the layout for which the screen has no room. The core does not know the size of the screen. So a step with the name of such a pane changes its tab with no warning, and a step with no name can take such a pane as the first pane with tabs. The step of today has the same limit.
- Two commands from one snapshot, such as `pane-next` and then `pane-tab-next` with no name. The second one can take the first pane with tabs, because the block that the client gave is no longer in front. The terminal client takes a new snapshot after each command, so this touches only a client that does not.
- A binding with the old name of a pane after a rename. The client changes no layer, and the key shows the warning.
- Two panes with one name. A layout refuses them.
- A device with an older build of the client. It reads a layer with a name after `pane-tab-next`, or with `pane-tab-prev`, as bad.
- The two single keys in a terminal that sends no Alt key. The two leader sequences work there.
- The words of the pages. Review alone covers them.
