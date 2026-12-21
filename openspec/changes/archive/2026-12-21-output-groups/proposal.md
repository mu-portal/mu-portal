# Proposal

## Why

An output shows its lines as one log. For one tab for each channel, a layout needs one `output` line and one table for each channel. A new channel then needs an edit of the layout. Pages have no such form, because a layout cannot name a person. #542 tracks this change.

The change builds on four changes of 2026-12-20: command-names (#691), output-worlds (#543), optional-main and doctor. It uses their names, the field `worlds` and the list of configuration steps.

## What Changes

- The table of an output can set `group`. The values are `stream` and `player`.
- A pane of an output with a `group` has tabs. The first tab is `all`, and it shows each line of the output.
- With `group = "stream"`, each stream that the output shows gets a tab with its first line.
- With `group = "player"`, each set of other persons of a page gets a tab with the first such line.
- The title row of the pane names each tab. The name of the tab that shows is in square brackets, as for a stack.
- The event of a page names its other persons in a new field `page_names`, for a page that the player gets and for the echo of a page that the player sends. So both sides of a talk are in one tab. The new key `names.pages` of a world holds the patterns that find them, and each built-in type sets it.
- Each built-in type sets the page form `names.reply`, such as `page {names}={text}`. A later layer can replace it. The server gives it to a client as a new field `reply_form` of a world in `ListWorlds`.
- The new entry `tab-send <text>` sends the text to the persons of the tab that shows. The client core writes the page command in the form of the world.
- The new entry `tab-next` shows the next tab. A click on a name in the title row shows that tab.
- `Seen` holds the tab that the client showed in each pane with a group. `tab-send` and `tab-next` act only on that tab.
- `/output-set <id> group stream`, `player` or `none` sets or removes the field, and so does `mu layout output-set --group`.
- The noun `tab` joins the group Blocks of the dictionary of the commands. The glossary gets the term "tab".

What you notice:

- `[outputs.channels]` with `show = ["chan-*"]` and `group = "stream"` gives one tab for each channel that speaks.
- `[outputs.pages]` with `show = ["pages"]` and `group = "player"` gives one tab for each person who pages you or gets a page from you.
- No edit of the layout makes a tab or removes one.
- A page to several characters has one tab for that set of characters. Its name joins the names with `+`, such as `Bob+Jo Ann`.
- In an output with `worlds`, a tab belongs to one world. Its name starts with the character part of the world id, such as `aria:Bob` or `aria:chan-public`. A reply goes to the world of the tab.
- A pose in a page needs nothing new. `/tab-send :waves` sends a page that holds `:waves`.
- A tab shows the lines of the game, also the echo of a page that the player sends. The client adds no line of its own.
- `pane-next` still steps the blocks of a stack and never a tab. `tab-next` has the default key `leader t n`, and it steps the tabs of the first pane with a group in the order of the plan.
- `tab-send` goes to the one pane with `group = "player"`. With two such panes on the screen, it is refused with a reason that names them.
- With the tab `all` in front, with no pane of `group = "player"`, or for a world whose type sets no page form, `tab-send` is refused with a reason. The text stays in the editor.
- If the layout on the screen or the tab in front changed after the client drew it, `tab-next` does nothing, and `tab-send` sends nothing and gives a warning.
- A table with a `group` other than `stream` and `player` makes its layout bad.
- An output with no `group` does not change.
- A pane keeps at most 32 tabs beside `all`. A line for one more tab shows only in `all`.
- A tab stays until the client stops or the layout on the screen changes. At the next start, the lines of the journal make the tabs again.
- A whisper keeps its place in the log, and a tab of a person holds only pages.
- `mu world match <world> --pages --config <dir>` prints the other persons of each line that `names.pages` finds, joined by `+`, then a TAB and the line, so a player can check a pattern.
- An old layout file and an old world file load as they are, so the change has no step of `mu migrate`.
- An older client ignores `group` and shows one log. A newer client on an older server gets no `page_names` and no `reply_form`, so it makes no tab of a person and refuses `tab-send`.

Differs from the convention of the field: a MUD client makes each tab from one rule of its configuration. Here a tab comes from the data. A MUD client also sends what the player types. Here a reply is only the text, and the client writes the command.

Not tested:

- A reply on a live game. The tests check the text that mu writes, and not that a game takes it.
- A game whose players changed its page command.
- A list of several names in a reply on each built-in server. mu writes the names joined by `, `, a form that its own list parser reads.

Not in this change:

- A reply on a channel. On some servers the alias of a channel belongs to the player, so a type cannot hold it.
- A count of new lines on a tab. #539 gives the read cursors for it.
- A tab for each whisper.
- A group by another field, such as the world.
- An entry that steps a tab back, and an entry that names the pane of a step or a reply.
- A native client. The rules of the tabs and the reply are in the client core, so a later client gets them. This change draws the tabs only in the terminal client.

Docs pages that change: the command reference `guides/commands.md` (the entries `tab-next` and `tab-send`, the noun `tab`, the argument of `output-set`), the glossary (the term "tab", and the term "stack" names its tabs with it), the decision page Command names (a command that acts on a tab of a group starts with `tab-`), the guide of the layouts, the guide of the configuration (the keys `names.reply` and `names.pages`), and the decision page of the layout model. The dictionary of the commands in code gets the noun `tab` in the group Blocks, and no new verb.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `client-layout`: the field `group` of a table, the tabs of a pane with a group, their names in the title row, the limit of tabs, and the check of a table.
- `layout-editing`: the entry `tab-next`, a click on the name of a tab, and `/output-set <id> group`.
- `client-model`: the tabs of a pane in a snapshot, the lines of each tab, the shown tab in `Seen`, and the entry `tab-send`.
- `client-commands`: the noun `tab` of the dictionary and the two new entries.
- `key-sequences`: the default sequence `leader t n`.
- `player-names`: the field `page_names` of an event.
- `world-config`: the keys `names.reply` and `names.pages`, and their values for each built-in type.
- `config-store`: the field `group` in the API and the flag `--group` of `mu layout output-set`.

## Impact

- `crates/mu-config`: the field `group`, its file form, its change and its check.
- `crates/mu-core`: the keys `names.reply` and `names.pages`, their values in the built-in types, and the other persons of a page in the name finder.
- `crates/mu-server`: `page_names` in each event, `reply_form` in `ListWorlds`, and `group` in the table of an output.
- `crates/mu-model`: the tabs of a pane, the lines of each tab, the tab that shows, the shown tab in `Seen`, and the entries `tab-next` and `tab-send`.
- `crates/mu-tui`: the title row with the names of the tabs, a click on a name, the noun `tab` of the dictionary and the default key.
- `crates/mu-proto`: `Event.page_names`, `World.reply_form`, `OutputTable.group` and `OutputChange.group`. Each is a new field.
- `crates/mu-cli`: the flag `--group` of `mu layout output-set`, and `mu world match --pages`.
- No new dependency.
