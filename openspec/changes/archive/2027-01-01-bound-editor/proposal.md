# Proposal

## Why

A player who reads a page conversation in its own pane must type `/pane-tab-send` before each reply,
and an editor below that pane still sends to the world as typed. Issue 981 tracks this change. It
closes no other issue.

## What Changes

- A layout can bind an editor to an output with `group = "player"`, with `[editors.<name>]` `to`. The
  command `/editor-set <editor> to <output|none>` sets and removes the binding.
- A bound editor sends to the conversation of the tab in front of that output, as a page. A line
  with no leading `/` is page text.
- On the tab `all`, `name=text` starts a new page. The pane stays on `all`.
- The line below a bound editor names the target. mu adds a line when the editor has none.
- Each conversation has its own unsent text and its own history. A tab with unsent text shows a
  mark, `~` by default.
- `/pane-tab-send` in a bound editor takes the pane of that editor. The pane tab keys step that pane.
- The journal keeps the destination with the record of the typed text. The sent lines and the lines
  of the game stay as they are.
- A text that starts with `p <names>=` or `page <names>=` goes as typed from a bound editor.
- A pane keeps its conversation tabs through a layout change that leaves its contents alone. This
  holds for every pane with tabs.
- The words of the label and the mark are settings, and the theme styles them.

Not in this change:

- A binding to an output with `group = "stream"`. A channel has no reply form.
- A key or a row of arrange mode for the binding.
- A change to the lines that the journal records for a send or from the game.

What the player will notice:

- No default layout binds an editor, and the command has no default key.
- Only a client command and a page command leave a bound editor as typed.
- A pane behind another one keeps its conversation as the target, so a page can go to a
  conversation that is not on the screen.
- A plain game command goes through an editor with no binding.
- The mark is `~`, not `+`, because `+` joins the names of a group.
- An older `mu` on another device ignores a binding. Its editor then sends to the world, its Up
  offers the lines of a bound editor, and a save of a layout there removes the bindings. The server
  and each device need the new version before a player binds an editor.
- After a restart, the history is filled from the newest 1,000 typed texts of a world, which all its
  conversations share.
- A renamed person in a game starts with no unsent text and no history under the new name.

Where this differs from the field: a chat client has one input for each conversation window. Here the
input is an editor that a layout places, and it follows the tab of a pane. mu takes the history and
unsent text for each conversation from those clients.

## Capabilities

### New Capabilities

- `editor-targets`: the binding of an editor to a pane, its target, what it sends, its label, and the
  history and unsent text of each conversation.

### Modified Capabilities

- `client-layout`: the table of an editor in a layout, the sharing of the history, the line below a
  bound editor, and how long a tab lasts.
- `layout-editing`: the command `/editor-set`, and a rename of a bound output or editor.
- `client-model`: `pane-tab-send` in a bound editor.
- `client-config`: the table `[editor-target]`.
- `client-theme`: the style of the label and of the mark.
- `editor-drafts`: a draft belongs to a conversation.
- `draft-list`: the drafts of conversations.
- `input-history`: the destination of a typed record, and the fill of a history for each target.
- `terminal-client`: the input history of a world holds a history for each target.

## Impact

- `mu-config` (layout files, settings, theme), `mu-model`, `mu-tui`, `mu-drafts` (a new format of the
  drafts file), `mu-proto`, `mu-server` and `mu-core` (the typed record).
- The journal change uses the event metadata of the change `older-streams` (issue 984). The code of
  this change starts after that change merges.
- The change of issue 907 edits `client-layout` and `layout-editing` too. The change that merges
  second brings in the other.
- Docs: the guides for the client, layouts, configuration and commands, the reference of the
  commands, the glossary, and the decision pages Surfaces and Command names. The dictionary of the
  commands needs no new word: it holds the noun `editor` and the verb `set`.
