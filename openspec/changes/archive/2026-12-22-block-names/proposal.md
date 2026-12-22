# Proposal

## Why

Arrange mode names a new output by itself, such as `main-2`, and no key or command changes the name or says what the pane shows. A player who wants another name hides the pane, places it again and sets its table again, and loses its lines.

This change is tracked by issue #740, in Phase 2. It follows arrange mode (#726).

## What Changes

- A new command `/block-rename <id> <name>` and a new verb `mu layout block-rename <layout> <id> <name>` give a block on the screen another name. The line of the block and each anchor that names it change in place, and its size and table go with the name.
- A renamed pane keeps its lines and tabs, and a renamed editor keeps its text and the input focus, on every client that shows the layout.
- Arrange mode gets three text lines: `,` names the picked block, `.` sets the streams that the picked output shows, and `w` saves the layout under a new name.
- The `.` line lists the streams of the lines that the client got, and Tab completes them.
- A block that arrange mode just placed stays picked.
- The last row of arrange mode shows the name of the layout. On a narrow screen it drops the undo part first, then the name.
- **BREAKING** The default key of `arrange-save` is Ctrl+S, no longer Enter. Enter only accepts a text line.
- **BREAKING** `w` no longer picks a pane, so 21 letters pick panes, and the marks after `v` move by one letter.
- The API gets the renames of a save, and the server passes them to the other clients. No stored file gets a new field.

## Choices that the owner notices

Keys and names:

- `,` runs `arrange-rename`, `.` runs `arrange-show`, `w` runs `arrange-save-as`, Ctrl+S runs `arrange-save`. Each is configurable in `[keys.arrange]`.
- In a text line each character is text. Enter (`editor-send`) accepts it and stays in the mode, Ctrl+S accepts it and saves, Esc closes only the line. Ctrl+Z after the line takes the change back.
- Outside a text line, Enter only shows which key saves.
- `w` saves as `/layout-save` does and leaves the mode.

Names and tables:

- A name follows the rule of a block id. A bad or taken name changes nothing, shows the reason and keeps the text line open.
- `main` can be renamed to and away from. The layout rules refuse the bad results. A renamed `main` with no `show` gets `show = ["main", "notices"]`.
- An output with no `show` whose name mu gave (`main-2`) shows the streams of its new name. With a name that the player chose, mu writes `show` with the old name.
- A block with no table takes a table that an earlier block left under the new name. A block with its own table replaces that table. A notice says which.
- The `.` line starts with the current `show`. An empty text gives the default. `omit`, `worlds` and `group` stay with `/output-set`.

Limits and refusals:

- Only a block on the screen can be renamed.
- The `.` line lists at most 64 streams, those seen last. A stream that no line carried is not in the list.
- The server keeps the renames of at most 32 saves of each layout, in memory. A client that misses more, or that was away when the server restarted, shows the renamed pane with no lines until it starts again.
- A layout file that a person renames a block in by hand moves no lines.
- A layout cannot be renamed or deleted.

Untested: the look of the text line in a real terminal is covered by cell tests only.

## Differences from the convention of the field

- Enter does not save the mode. Many dialogs confirm with Enter, but here Enter accepts a text line, so a second Enter would end the mode by accident.
- The rename key is `,`, as in tmux, and not F2.

## Not in this change

- A rename or a delete of a saved layout.
- A list of the stream names of the line rules of the server.
- `omit`, `worlds` and `group` in arrange mode.
- A rename of a stream or of a line rule.

## Documentation

The guides `guides/layouts.md`, `guides/commands.md` and `guides/client.md`, the glossary, and the decision page Command names change. The dictionary of the commands gets the verb `rename`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `layout-editing`: the block-rename command, the text lines of arrange mode, the save key and the last row.
- `client-layout`: the lines, tabs, text and focus of a renamed block.
- `client-config`: the keymap scenarios that leave arrange mode, for the new save key.
- `entry-view` and `key-sequences`: the scenarios that name Enter as the save key.
- `config-store`: the renames of `SaveLayout`, the rename of `EditLayout` and `mu layout block-rename`.

## Impact

`mu-config` (the layout change, the entries and default keys), `mu-proto` (`portal.proto`), `mu-server` (the renames that it keeps), `mu-client`, `mu-model` (panes, commands, seen streams), `mu-tui` (arrange mode, editors), `mu-cli` (the verb), the docs and a change note. No new dependency. No migration, because no stored format changes.
