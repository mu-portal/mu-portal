# Proposal

## Why

An output shows its lines as one log. For one tab for each channel, a layout needs one `output` line and one table for each channel. A new channel then needs an edit of the layout. Pages have no such form, because a layout cannot name a person. #542 tracks this change.

## What Changes

- The table of an output can set `group`. The values are `stream` and `player`.
- A pane with a `group` has tabs. The first tab is `all`, and it shows each line of the output.
- With `group = "stream"`, each stream that the output shows gets a tab with its first line.
- With `group = "player"`, each person of a line gets a tab with the first such line.
- The title row of the pane names each tab. The name of the tab that shows is in square brackets, as in a stack.
- The event of a page names its other characters, also for a page that the player sends. So both sides of a talk are in one tab.
- Each built-in type sets the form of its page command, in the table `names`. A later layer can replace the form.
- In the tab of a person, the player can reply with only the text. The client writes the page command in the form of the type.

What you notice:

- `[outputs.channels]` with `show = ["chan-*"]` and `group = "stream"` gives one tab for each channel that speaks.
- `[outputs.pages]` with `show = ["pages"]` and `group = "player"` gives one tab for each person who pages or gets a page.
- No edit of the layout makes a tab or removes one.
- A page to several characters has one tab for that set of characters.
- A pose in a page needs nothing new. The reply `:waves` goes out as a page that holds `:waves`.
- A tab shows the lines of the game, also the echo of a page that the player sends. The client adds no line of its own.
- The entry `pane-next` and a click on a name in the title row change the tab, as they do for a stack.
- The command `/reply <text>` sends the text to the person of the tab that shows. It is a command of the client core, so each client has it.
- With the tab `all` in front, or in a pane with no `group`, `/reply` is refused with a reason.
- A world whose type sets no page form refuses `/reply` with a reason.
- A table with a `group` other than `stream` and `player` makes its layout bad.
- An output with no `group` does not change.
- A pane keeps at most 32 tabs beside `all`. A line for one more tab shows only in `all`.
- A tab stays until the client stops or the layout changes.

Differs from the convention of the field: a MUD client makes each tab from one rule of its configuration. Here a tab comes from the data. A MUD client also sends what the player types. Here a reply is only the text, and the client writes the command.

Not tested: a reply on a game whose players changed its page command.

Not in this change:

- A reply on a channel. On some servers the alias of a channel belongs to the player, so a type cannot hold it.
- A count of new lines on a tab. #539 gives the read cursors for it.
- A tab for each whisper. A whisper keeps its place in the log.
- A group by another field, such as the world.
- A native client. The rules of the tabs and the reply are in the client core, so a later client gets them. This change draws the tabs only in the terminal client.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `client-layout`: the field `group` of a table, the tabs of a pane with a group, and the check of a table.
- `layout-editing`: the entry `pane-next` and a click in the title row also change the tab of a group.
- `player-names`: the event of a page that the player sends names its other characters.
- `world-config`: the page form in the table `names`, and the form of each built-in type.
- `client-commands`: the command `/reply`.

## Impact

- `crates/mu-config`: the field `group`, the page form and the checks of both.
- `crates/mu-server`: the names of a page that the player sends.
- `crates/mu-model`: the tabs of a pane, the lines of each tab and the tab that shows, the entry `pane-next` and a click on a tab, and the command `/reply`.
- `crates/mu-tui`: the title row, which draws the names of the tabs, and the click on a name in it.
- `crates/mu-proto`: `ListWorlds` gives no page form today, so the core needs a new field of a world to write a reply. If the design needs a new field for the other characters, the event changes too.
- The guide of the layouts, and the decision page of the layout model.
- No new dependency.
