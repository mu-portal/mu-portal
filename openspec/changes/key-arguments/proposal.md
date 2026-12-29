# Proposal

## Why

A key binding names an entry and gives it no argument. So the client has nine entries, `world-switch-1` to `world-switch-9`, that differ only in a digit, and no key can run an entry for a named thing, such as the tabs of the pane `dm`. The default keys of the nine entries, `alt+1` to `alt+9`, also never reach the client in a terminal multiplexer that takes Alt and a digit.

Issue #977 tracks the work. It is the first of four changes that the exploration in `explore.md` ordered: this change, then #980, #979 and #987. The change also does the rename of the entries of a pane tab that the decision Surfaces holds, which is a part of #449.

## What Changes

- The value of a binding of `[keys]` and of its tables is an entry, or an entry, a space and an argument. It is the text of the command with no slash, such as `"leader w 1" = "world-switch 1"` and `"f8" = "block-hide notes"`.
- A key runs each entry with an argument that the entry takes. A binding with an argument for an entry that takes none makes its layer bad. A binding with no argument for an entry that needs one still makes its layer bad. A value with a control character, such as a line feed, makes its layer bad too. So does an empty value and a value that starts with a space.
- `world-switch` takes a world or a place. A place is one digit from `1` to `9`, and it means the world at that place in the top row.
- **BREAKING**: the nine entries `world-switch-1` to `world-switch-9` go away.
- **BREAKING**: the default keys `alt+1` to `alt+9` go away. The new default keys of a place are `leader w 1` to `leader w 9`.
- **BREAKING**: `tab-next` becomes `pane-tab-next`, and `tab-send` becomes `pane-tab-send`. The dictionary of the commands gets the noun `pane-tab` in place of the noun `tab`.
- `pane-tab-send` runs from a key with a text, such as `"f6" = "pane-tab-send hello"`.
- A new step of `mu migrate`, `key-arguments`, writes the new value into each client layer: `world-switch <n>` for `world-switch-<n>`, `pane-tab-next` for `tab-next` and `pane-tab-send` for `tab-send`. A layer with an old value is bad until the step runs, and its notice names the step.
- The help shows a key that carries an argument with the argument in parentheses, such as `ctrl+g w 1 (1)`.
- The keys column of the help is at most 32 cells wide. A longer keys text ends with `…` in the row, and the detail area does not cut it to the column.
- The hint of a waiting key sequence shows the argument after the entry, such as `1 world-switch 1`.

## Not in this change

- A pane name as the argument of `pane-tab-next`, the entry `pane-tab-prev` and a single key for the tab step. #980 holds them.
- The other changes of the default keys, the labels of the leader hint and a hint that fits 80 columns. #979 holds them.
- The main keys of each place on the screen. #987 holds them.
- An entry for a world tab. #449 holds it.
- One entry for `arrange-pick-1` to `arrange-pick-26`. The entries and their keys stay.
- A softer failure for a client of an older build. The owner accepted that such a client reads a layer with a new value as bad.
- A value with two entries, a list of commands or a script.
- A check of the argument at the load of a layer. The entry checks its argument at each run, as for a typed command.
- A place above 9.

## Choices that the owner notices

- A key can run an entry that sends a text to a game: `"f6" = "pane-tab-send hello"` sends `hello` to the persons of the tab in front. No default key does that.
- The argument of a binding is the text after the first space of the value, with no space at its ends. An entry name holds no space.
- `/world-switch 2` as a typed command switches to the second world of the top row. Before, only a key did that.
- The description of `world-switch` becomes `switch to a world by its name or its place`. The help and the hint of a typed `/world-switch ` show it.
- A layer with old values of both steps gets one notice that names both: `old form, step command-names, key-arguments: run mu migrate --apply`.
- Only `world-switch` reads a digit as a place. `/world-connect 2` still reads `2` as the name of a world.
- `none` with spaces after it is `none`.
- A place with no world does nothing and gives no notice, for a key and for a typed command, as `alt+3` does today.
- `world-switch 0` and `world-switch 12` are no places. They give the warning for an unknown world, as each text that names no world does.
- `/world-switch-3`, `/tab-next` and `/tab-send` are unknown commands after the change. No old name stays as an alias.
- After the change, a layer that names an old entry is bad, and no binding of that layer loads, until `mu migrate --apply` runs. The notice ends with `old form, step key-arguments: run mu migrate --apply`.
- The step keeps a copy of each file that it changes as `<file>.before-key-arguments`.
- A layer of the first release, with a name such as `focus-2`, runs both steps in one run and ends with `world-switch 2`.
- The step `command-names` does not change. It still writes `world-switch-2` for `focus-2`, and the new step reads that text in the same run.
- A device with an older build of the client reads a layer with a new value as bad, until the device gets the new build. The owner accepted this on 2026-12-28.
- The row of `world-switch` in the help shows `ctrl+g w 1 (1), ctrl+g w 2 (2),…`, and the detail area shows its nine keys as far as its two rows hold them. The help has nine rows less.
- The limit of 32 cells is one cell more than the widest keys text of today. Without a limit, the nine keys push each description of the help off a screen of 160 columns.
- The hint after `leader w` holds thirteen next keys and is longer than 80 columns. The statusline cuts it at the end of the row, as it cuts each long hint today. #979 changes the form of the hint.
- A player who wants `alt+1` again writes `"alt+1" = "world-switch 1"` in `[keys]`.
- Untested items: the words of the pages are read and not tested. The guide tables of the keys come from `pnpm keys:build`, and `docs:check` compares them.

## Where the change differs from the convention of the field

- WeeChat and irssi bind Alt and a digit to the buffer of that number by default. mu binds no Alt and a digit, because a terminal multiplexer often takes these keys.
- WeeChat and TinyFugue bind a key to a whole command line, and a line can hold several commands. mu binds a key to one entry with one argument.
- irssi, tmux and Zellij give the argument in a field of its own. mu gives it in the same string as the entry.

## Pages and words

- The command reference `docs/src/content/docs/guides/commands.md`: the rows of `world-switch`, `pane-tab-next` and `pane-tab-send`, and no row for the nine entries. The sentence on the context `none` goes away, and each entry that needs an argument gets the context in which a key can run it.
- The guide `docs/src/content/docs/guides/client.md`: the tables of the keys, the part on a binding, and the part on the terminals that names `alt+1`.
- The guides `docs/src/content/docs/guides/layouts.md` and `docs/src/content/docs/guides/configuration.md`, the page `docs/src/content/docs/start/client.md` and the decision `docs/src/content/docs/decisions/input-editor.md`: each place that names an old entry or `alt+1`.
- The glossary `docs/src/content/docs/glossary.md`: the entries "tab" and "pane tab".
- The decision `docs/src/content/docs/decisions/command-names.md`: the noun `pane-tab`, the nine entries that went away, and the argument of a binding.
- The decision `docs/src/content/docs/decisions/surfaces.md`: the rename of the two entries is built.
- The guide `docs/src/content/docs/guides/doctor.md`: one paragraph on the step `key-arguments`, beside the two steps of today.
- The pages `docs/src/content/docs/other-clients/tinyfugue.md`, `docs/src/content/docs/other-clients/atlantis.md` and `docs/src/content/docs/other-clients/potato.md`: a key can send a text.
- The dictionary of the commands in `crates/mu-tui/src/dictionary.rs`: the noun `pane-tab` comes, and the noun `tab` goes. No verb changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `client-config`: the value of a binding can hold an argument, the cases that make a layer bad change in two standing requirements and one new one, and the step `key-arguments` rewrites the old values.
- `client-commands`: `world-switch` takes a place, the nine entries go away, the entries of a pane tab get their new names, and a key can run each entry.
- `client-model`: the core switches to a place through `world-switch`, and its requirements of a pane tab name the new entries.
- `terminal-client`: the keys of a place are `leader w 1` to `leader w 9`, and Alt and a digit run nothing.
- `key-sequences`: the default sequences get the nine places and the new name of the tab step.
- `layout-editing`: the entry of the tab step has the name `pane-tab-next`.
- `entry-view`: the keys of an entry show the argument of a binding, and the keys column of the help has a largest width.
- `client-statusline`: the hint of a sequence shows the argument of a binding. The scenario of the hint after the leader also gets the step `t`, which the client shows today and the spec does not hold.
- `command-completion`: the hint of `/world-switch ` shows the new description. Also the scenario of a whole name no longer names a removed entry.

## Impact

- `crates/mu-config`: the names of the entries, the check of the bindings, the default keys and the table of the old values.
- `crates/mu-model`: the shared entries `world-switch`, `pane-tab-next` and `pane-tab-send`.
- `crates/mu-tui`: the registry, the dictionary, the keymap, the run of a key, the help and the hint.
- `crates/mu-server`: the list of the steps of `mu migrate`.
- The pages above, and a change note.
- Stored data: the client layers. No other file changes.
