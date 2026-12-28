# Design

## Context

See `proposal.md` for the reason, and `explore.md` for the choices of the owner.

The code of today holds these facts:

- A binding is `Binding::Entry(&'static str)` or `Binding::None` in `crates/mu-config/src/layer.rs`. The function `check_keys` of that file checks each binding. The server calls it for a layer, and the client calls it for the built-in keys and for the layers.
- `check_keys` refuses an entry whose `needs_arg` is true. The table `ENTRY_NAMES` in `crates/mu-config/src/entries.rs` holds that field. The table does not say which entry takes an argument that it does not need, such as `world-connect`.
- The keymap in `crates/mu-tui/src/keymap.rs` maps a chord, a wheel step and a key sequence to an `EntryId`. The run of a key in `crates/mu-tui/src/update.rs` calls `run_entry` with no argument.
- `run_entry` already takes an argument. It checks the argument with `arity` of `crates/mu-model/src/commands.rs`, as a typed command does.
- The nine entries `world-switch-1` to `world-switch-9` come from the macro `world_switch_place!` in `crates/mu-model/src/commands.rs`. Each gives `Command::FocusIndex`. The entry `world-switch` gives `Command::Focus` with a name.
- A name of a world never is a number. `crates/mu-config/src/world_name.rs` holds the rule.
- A step of `mu migrate` is one `Step` of the list `STEPS` in `crates/mu-server/src/migrate.rs`. A run applies each step that finds its form, one after the other on the same text, and checks the last text with a load. The step `command-names` is in `crates/mu-server/src/migrate/command_names.rs`.
- The first release holds no step. The step `command-names` is in no release.

## Goals / Non-Goals

**Goals:**

- One check of an argument for a key and for a typed command.
- One place that says which entry takes an argument, in `crates/mu-config`, which the server and the client both read.
- A layer of each older build moves to the new form with one run of `mu migrate --apply`.

**Non-Goals:**

- A check of the value of an argument at the load of a layer. A world or a block of an argument can come later than the layer.
- A new form of the leader hint. #979 holds it.
- A change of the step `command-names`.

## Decisions

### D1: The value of a binding

`check_keys` reads the value in this order:

1. A value with a control character is refused. The reason names the value.
2. The value `none` gives `Binding::None`.
3. The text before the first space is the entry. The text after it, with no space at its ends, is the argument. An empty argument counts as none.
4. The entry `none` with an argument is refused with `none takes no argument`.
5. An unknown entry is refused with `no entry is named <entry>`, as today.
6. An argument for an entry that takes none is refused with `<entry> takes no argument, so a key cannot give it one`.
7. No argument for an entry that needs one is refused with `<entry> needs an argument: write it after the entry and a space`.
8. The checks of the key context and of `leader-start` stay as they are.

`Binding::Entry` becomes a variant with two fields: the name of the entry and the argument as `Option<String>`. So `Binding` is no longer `Copy`.

Alternative: a table as the value, `{ entry = "world-switch", argument = "1" }`. The owner chose the string (C1).

Alternative: a check of the argument at the load, such as "the world exists". Refused: the server checks a layer with no list of the worlds of a later time, and a typed command has no such check.

Enforced by the tests of `crates/mu-config/tests/keys.rs` and `crates/mu-cli/tests/config_store.rs`.

### D2: The table of the entry names says who takes an argument

The field `needs_arg: bool` of `EntryName` in `crates/mu-config/src/entries.rs` becomes `arg: ArgUse`. `ArgUse` is an enum with `None`, `Optional` and `Required`. The helper `plain` gives `None`, the helper `needs` gives `Required`, and a new helper `takes` gives `Optional`.

The test `the_entry_table_matches_the_registry` in `crates/mu-tui/tests/keymap.rs` compares the table with the registry today. It compares the three states after the change, so the two crates cannot differ.

Alternative: the check of the argument only in the client, at the run. Refused: the server then takes a layer that the client refuses, and `mu config show` does not name the bad binding.

### D3: The keymap keeps the argument

The keymap keeps, for each chord, each wheel step and each key sequence, the entry and the argument of its binding. A new type `Bound` in `crates/mu-tui/src/keymap.rs` holds the `EntryId` and the argument as `Option<Arc<str>>`. Each lookup that gives an `EntryId` today gives a `Bound`: `get`, `get_exact`, `wheel` and the step of a sequence. `Hint::Entry` holds a `Bound`.

`keys_of`, `wheel_of` and `sequences_of` still take an `EntryId`, and give each key of that entry with its argument. So the row of `world-switch` in the help lists the nine default sequences.

A later binding of a key replaces the earlier one with its argument, as today.

Enforced by the tests of `crates/mu-tui/tests/keymap.rs`.

### D4: The run of a key gives the argument

`run_key_entry`, the run of a wheel step and the run in arrange mode in `crates/mu-tui/src/update.rs` and `crates/mu-tui/src/arrange.rs` pass the argument of the `Bound` to `run_entry`. `run_entry` checks it with `arity`, and the entry checks its value. So a key and a typed command with the same text take the same path from `run_entry` on.

The special cases of `run_key_entry` stay: the entries of `UNTRACKED`, and `completion-accept`. None of them takes an argument.

Enforced by the tests of `crates/mu-tui/tests/app.rs`.

### D5: `world-switch` takes a place

The entry `world-switch` in `crates/mu-model/src/commands.rs` reads its argument first as a place: exactly one character from `1` to `9`. A place gives `Command::FocusIndex`, and each other text gives `Command::Focus`. `Command::FocusIndex` and its code stay as they are, so the rule of the shown list holds for a place as today.

The macro `world_switch_place!` and the nine entries go away, in `crates/mu-model/src/commands.rs`, in the registry of `crates/mu-tui/src/registry.rs` and in `ENTRY_NAMES`.

The text `12` or `0` is no place. It goes to `Command::Focus`, and the warning `no world is named 12` shows. No world has such a name.

The completion of `world-switch` offers the worlds, as today, and no place.

Alternative: a place above 9. Refused: the default keys end at 9, and the owner asked for the nine places.

Enforced by the tests of `crates/mu-model/tests/seen.rs` and `crates/mu-tui/tests/app.rs`.

### D6: The names of the entries of a pane tab

`tab-next` becomes `pane-tab-next`, and `tab-send` becomes `pane-tab-send`, in `crates/mu-model/src/commands.rs`, `crates/mu-model/src/tab_commands.rs`, `crates/mu-model/src/texts.rs`, `crates/mu-model/src/edge.rs`, `crates/mu-tui/src/registry.rs` and `ENTRY_NAMES`. The dictionary in `crates/mu-tui/src/dictionary.rs` gets the noun `pane-tab` in the group `Blocks` and loses the noun `tab`. The function `noun_of` takes the longest noun, so `pane-tab-next` has the noun `pane-tab` and the verb `next`.

`pane-tab-send` takes its text as an argument that it does not need, as today. So `takes` of D2 names it, and a key can run it with a text or with none.

Enforced by the test `entry_names_follow_the_dictionary` in `crates/mu-tui/tests/keymap.rs` and the tests of the requirement "The entries of a pane tab are in the group Blocks".

### D7: The default keys

`crates/mu-config/src/default-keys.toml` loses the nine lines of `alt+1` to `alt+9` and gets `"leader w 1" = "world-switch 1"` to `"leader w 9" = "world-switch 9"`. The line of `leader t n` names `pane-tab-next`.

`rows_of` in `crates/mu-config/src/default_keys.rs` gives the argument with each row.

The script `docs/keys/tables.mjs` writes the value of a binding into the guide as it is. It needs no change, and `pnpm keys:build` writes the new tables.

### D8: The help and the hint show the argument

The help in `crates/mu-tui/src/entry_view.rs` writes a key with an argument as the key name, a space and the argument in parentheses: `f8 (beta/bryn)`. The detail area uses the same text.

The hint in `crates/mu-tui/src/statusline.rs` writes the entry of a next key, a space and the argument: `2 world-switch 2`.

Both texts are cut at the end of their row, as today.

Alternative for the help: one row for each argument of an entry. Refused: the view lists the entries of the registry, and a binding is no entry.

### D9: The step `key-arguments`

The four items that the page `contributing/stored-data` asks for:

1. The migration. The old form is a client layer whose keys tables hold the value `tab-next`, `tab-send`, or `world-switch-<n>` with `<n>` from 1 to 9. The new form holds `pane-tab-next`, `pane-tab-send` and `world-switch <n>`. Each value of the old form has a value of the new form. A value such as `world-switch-12` was no entry before, so it is no old form, and the layer stays bad with the reason of an unknown entry.
2. The library. A configuration file moves through a named step with the crate `toml_edit`, as the page states. The step is one `Step` at the end of `STEPS`, after `output-worlds`.
3. The copy. The run keeps the old bytes of each file as `<file>.before-key-arguments`. The journal does not change, so it gets no copy.
4. The test with old data. `a_name_of_before_both_steps` in `crates/mu-server/tests/config_migration.rs` moves a layer of the first release, with `focus-2`, to `world-switch 2`. `the_migration_rewrites_the_values` in the same file moves a layer of the build before this change, and shows that the new file loads.

The step is in the new file `crates/mu-server/src/migrate/key_arguments.rs`. It reads the bindings with the function `bindings_mut` of `crates/mu-server/src/migrate/command_names.rs`, which becomes `pub(super)`. Its table is the new constant `KEY_ARGUMENT_VALUES` in `crates/mu-config/src/entries.rs`, beside `RENAMED_ENTRIES`.

The step `command-names` does not change. It writes `world-switch-2` for `focus-2`, and the run applies `key-arguments` to that text before the load check. The test `renamed_entries_point_at_entries` in `crates/mu-config/src/entries.rs` accepts a new name that `KEY_ARGUMENT_VALUES` holds as an old value.

The notice of a bad layer names the step with the function `old_forms` of `crates/mu-server/src/migrate.rs`, with no new code.

Alternative: change the table of `command-names` to write `world-switch 2` at once. Refused: a layer that this step already moved still needs a second step, and one step with two forms is harder to test.

### D10: The pages and the change note

The proposal lists the pages under "Pages and words". The tables of the keys in `docs/src/content/docs/guides/client.md` come from `pnpm keys:build`. `mise run docs:check` compares them with the file of the default keys. Review alone covers the words of each other page.

The change note has the kind Changed. It says: a key binding can give an argument, the nine entries of a place are gone, the default keys of a place are `leader w 1` to `leader w 9`, `tab-next` and `tab-send` have new names, and a person runs `mu migrate --apply` one time. It also says that a device with an older build of the client reads a layer with a new value as bad, until the device gets the new build.

### D11: The order with the change `api-world-id`

The code of this change starts after the pull request of #924 is in `main` (C13). That change edits `crates/mu-model` and `crates/mu-tui` at many places.

Before the code starts, a task reads the requirements of `client-model` and `terminal-client` in `main` again. If the archive of `api-world-id` changed a requirement that a delta of this change holds, the delta takes the new text first.

## Risks / Trade-offs

- [A layer with an old value is bad after the new build starts] → The notice names the step and the verb. The change note says it. One run of `mu migrate --apply` moves each layer, and `mu migrate --restore` puts the copies back.
- [A device with an older build of the client reads a migrated layer as bad] → The owner accepted this (C16). The change note says it.
- [`Binding` is no longer `Copy`] → The uses are in `crates/mu-config/src/default_keys.rs`, `crates/mu-tui/src/keymap.rs` and the tests of `crates/mu-config/tests/keys.rs`. Each takes the value by move.
- [A key sends a text to a game with one press] → Only a binding that a person writes does that. The test `no_default_key_sends_a_text` holds the built-in keys to the rule.
- [The hint after `leader w` is longer than 80 columns] → The statusline cuts it, as each long hint today. #979 changes the form of the hint.
- [The open change `api-world-id` has a delta of `client-model` and `terminal-client`] → It modifies no requirement that this change modifies, read on 2026-12-28. D11 holds the check at the start of the code.

## Requirement map

| Requirement | Decision |
|---|---|
| A binding gives its entry an argument | D1, D2, D3, D4 |
| A wrong argument of a binding makes its layer bad | D1, D2 |
| A layer with a value of before key-arguments is in an old form | D9 |
| The step key-arguments rewrites the old values | D9 |
| Switch to a world by name or by place | D5 |
| Each entry name follows the dictionary | D5, D6 |
| An old entry name is an unknown command | D5, D6 |
| The entries of a pane tab are in the group Blocks | D6, D7 |
| The statusline shows the next keys of a waiting sequence | D3, D8 |
| The leader, W and a digit switch to a world | D5, D7 |
| The top row shows the first list | D7 |
| Completion offers names and then values | D5 |
| A change of the current world counts in the shown list | D5 |
| A command says which tab the client showed | D6 |
| A step of a tab needs the shown tab | D6 |
| The entry pane-tab-send writes a page for the tab | D6 |
| The entry pane-tab-send refuses with a reason | D6 |
| The entry pane-tab-send needs the shown tab | D6 |
| The default sequences of the panes | D7 |
| The keys of an entry come from the keymaps in use | D3, D8 |
| A name that is nearer to the filter ranks first | D5 |
| The entry pane-tab-next shows the next tab | D6 |

## Reuse

- `crates/mu-server/src/migrate/key_arguments.rs` (new): one `Step`, as `crates/mu-server/src/migrate/command_names.rs` is one, with its function `bindings_mut` and the crate `toml_edit` of `Cargo.toml`.
- The constant `KEY_ARGUMENT_VALUES`: a table of old and new texts in `crates/mu-config/src/entries.rs`, as `RENAMED_ENTRIES` in the same file.
- The enum `ArgUse`: in `crates/mu-config/src/entries.rs`. It holds the two facts of the type `Arg` of `crates/mu-model/src/commands.rs` that a layer needs. `crates/mu-config` cannot read `crates/mu-model`, so the test of D2 ties the two.
- The check of an argument at a run: the function `arity` of `crates/mu-model/src/commands.rs`, with no change.
- The switch to a place: `Command::FocusIndex` and `focus_place` of `crates/mu-model/src/commands.rs`, with no change.
- The type `Bound`: in `crates/mu-tui/src/keymap.rs`, in place of the bare `EntryId` in the three lists of `Keymap`.
- The text of a key in the help: the function `sequence_text` and the list of key texts in `crates/mu-tui/src/entry_view.rs`.
- The hint: the function `hint` of `crates/mu-tui/src/statusline.rs` and `Keymap::hint` of `crates/mu-tui/src/keymap.rs`.
- The notice of an old form: the functions `old_forms` and `old_form_text` of `crates/mu-server/src/migrate.rs`, with no change.
- The tests of a step: `crates/mu-server/tests/config_migration.rs` and `crates/mu-cli/tests/config_store.rs`, with the helpers of `crates/mu-cli/tests/support/mod.rs`.
- The tables of the guide: `docs/keys/tables.mjs`, with no change.
- No new crate and no new tool.

## Invariants

- I1: In a layer that loads, each argument belongs to an entry that takes one, and each entry that needs an argument has one. Enforced: `crates/mu-config/src/layer.rs`. Test: `an_argument_for_an_entry_that_takes_none` in `crates/mu-config/tests/keys.rs`.
- I2: The table of the entry names and the registry agree on which entry takes an argument and which entry needs one. Enforced: `crates/mu-config/src/entries.rs`. Test: `the_entry_table_matches_the_registry` in `crates/mu-tui/tests/keymap.rs`.
- I3: Each built-in binding passes the check of a layer. Enforced: `crates/mu-config/src/default_keys.rs`. Test: `the_default_keys_follow_the_rules_of_a_layer` in `crates/mu-config/tests/keys.rs`.
- I4: No built-in key runs `pane-tab-send`. Enforced: `crates/mu-config/src/default-keys.toml`. Test: `no_default_key_sends_a_text` in `crates/mu-config/tests/keys.rs`.
- I5: Each new text of `KEY_ARGUMENT_VALUES` passes the check of a binding, and no old text of it names an entry. Enforced: `crates/mu-config/src/entries.rs`. Test: `key_argument_values_pass_the_check` in `crates/mu-config/tests/keys.rs`.
- I6: The step `key-arguments` gives the same text for the same input. Enforced: `crates/mu-server/src/migrate/key_arguments.rs` (new). Test: `the_steps_give_the_same_text_twice` in `crates/mu-server/src/migrate.rs`.
- I7: The step changes only a value of a keys table. Enforced: `crates/mu-server/src/migrate/key_arguments.rs` (new). Test: `a_value_outside_the_keys_tables_stays` in `crates/mu-server/tests/config_migration.rs`.
- I8: A key and a typed command give their argument to the same check. Enforced: `crates/mu-tui/src/update.rs`. Test: `a_wrong_argument_shows_at_the_run` in `crates/mu-tui/tests/app.rs`.

## Not covered

- A device with an older build of the client. It reads a layer with a new value as bad, and names the entry that it does not know. The owner accepted this (C16).
- The value of an argument at the load of a layer. A binding with the name of a world that does not exist loads, and the key shows a warning at each press.
- A layer that was bad for a second reason before the step. An example is `world-switch-2` in `[keys.modal]`. The step writes the new value, the load check refuses the file, and the run fails with the reason and changes no file. The step `command-names` does the same today.
- A hint or a row of the help that is longer than its row. The text is cut at the end of the row.
- A place above 9, and a place for a typed number with more than one digit.
- The words of the pages. Review alone covers them.
