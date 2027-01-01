---
title: The client commands
description: Each command of mu client by group, with its argument, the key contexts in which a key runs it and its default keys, and the rule that gives each command its name.
sidebar:
  order: 11
---

This page lists each entry of `mu client`. An entry is one thing that the client can do, such as `world-next`. You run an entry with one of its keys, from the list of commands, or as a command. A command is a line that starts with `/` and the name of the entry, such as `/world-switch beta/bryn`. The help of the client, which F1 opens, lists the same entries for the build that you run. The guide [The client configuration](/guides/client/#the-keys-table) shows how to bind a key to an entry, and the [glossary](/glossary/) gives the meaning of each term of the commands.

## The rule of the names

The name of an entry is a noun, then a verb, then an optional detail, joined with `-`:

```text
layout-use-world
^^^^^^ ^^^ ^^^^^
noun   verb detail
```

The noun names what the entry acts on, and the verb names what it does. A noun can be more than one word, such as `search-quote`. Each noun belongs to one group, and the help lists each entry under the group of its noun. A detail tells apart entries that have the same noun and verb. An example is `world` in `layout-use-world`: that entry sets the layout for one world, and `layout-use` sets it for all worlds that have no entry of their own.

The subcommands of `mu layout` and `mu world` follow the same rule, such as `mu layout block-place` and `mu world password-set`. The top-level verbs of `mu`, such as `mu client` and `mu doctor`, are not entries, and the rule does not apply to them.

The page [Command names](/decisions/command-names/) gives the reasons of the rule, and the old name of each entry.

## The dictionary

The dictionary is the list of the nouns of each group and the list of the verbs. It is in the code of the client, and a test of each build checks each entry name against it. This table is a copy of it.

| Group | Nouns |
|---|---|
| Editor | `editor`, `draft` |
| Completion | `completion` |
| History | `history` |
| Scroll | `scroll` |
| Search | `search`, `search-quote` |
| Worlds | `world`, `players` |
| Blocks | `block`, `pane`, `pane-tab`, `output` |
| Layouts | `layout`, `plan`, `quiet` |
| Arrange | `arrange` |
| Modal | `modal` |
| Client | `alert`, `leader`, `help`, `commands`, `client` |

The verbs are `send`, `newline`, `join`, `delete`, `undo`, `redo`, `next`, `prev`, `accept`, `menu`, `search`, `page`, `up`, `down`, `top`, `bottom`, `open`, `kind`, `older`, `newer`, `mark`, `range`, `preview`, `switch`, `connect`, `disconnect`, `refresh`, `place`, `hide`, `size`, `set`, `use`, `save`, `list`, `show`, `omit`, `insert`, `edit`, `forget`, `rename`, `start`, `cancel`, `pick`, `above`, `below`, `left`, `right`, `stack`, `grow`, `shrink`, `add`, `close`, `run`, `erase`, `toggle`, `quit` and `dismiss`.

### Name a new command

1. Find the group of the thing that the command acts on.
2. Take a noun of that group. If no noun fits, add a new noun to that group. A noun belongs to one group only.
3. Take a verb of the list. If no verb fits, add a new verb to the list.
4. Add a detail only if another entry has the same noun and verb.
5. Add each new noun or verb to the dictionary in code and to this page in the same change.

For example, a command that clears the lines of a pane acts on the lines of one output pane, so its group is Scroll. Its noun is `scroll`, and `clear` is not in the list of verbs, so the change adds it. The name is `scroll-clear`.

## The key contexts

A key context is the state of the client in which a table of keys applies. A key runs an entry only in the contexts of that entry.

| Context | When it applies | Table |
|---|---|---|
| panes | No modal is open, and arrange mode is off | `[keys]` |
| modal | A modal is open, such as the help or the search view | `[keys.modal]` |
| completion | The completion menu is open | `[keys.completion]` |
| arrange | Arrange mode is on, and no box is open | `[keys.arrange]` |
| confirm | The confirm box asks whether to leave the client | `[keys.confirm]` |

An entry with an argument in angle brackets needs that argument. A key runs such an entry only if its binding gives the argument, as the part [A binding with an argument](/guides/client/#a-binding-with-an-argument) shows. An argument in square brackets is optional. A default key that starts with `leader` is a key sequence after Ctrl+G, as the part [Key sequences](/guides/client/#key-sequences) describes.

The column "Command line" says whether the entry runs as a command. An entry that edits the text of the pose editor does not, because the command is that text. An entry of the modal, completion or arrange context alone does not either.

## The commands

### Editor

The pose editor, where you write the text for a world.

| Command | Argument | Contexts | Default keys | Command line | What it does |
|---|---|---|---|---|---|
| `editor-send` |  | panes | `enter`, `ctrl+m` | no, it edits the text | Send the text of the editor as one line |
| `editor-send-lines` |  | panes | `alt+enter`, `ctrl+enter` | no, it edits the text | Send each line of the editor as its own line |
| `editor-send-stop` |  | panes | `leader e s` | yes | Stop the send of several lines to the current world |
| `editor-newline` |  | panes | `shift+enter`, `ctrl+j` | no, it edits the text | Insert a line break |
| `editor-join-lines` |  | panes | `alt+r` | no, it edits the text | Join the lines with the line break of the world |
| `editor-delete-to-start` |  | panes | `ctrl+u` | no, it edits the text | Delete from the start of the line to the cursor |
| `editor-undo` |  | panes, arrange | `ctrl+z`; arrange: `ctrl+z` | no, it edits the text | Undo the last edit |
| `editor-redo` |  | panes | `ctrl+shift+z` | no, it edits the text | Bring back the edit that undo removed |
| `editor-next` |  | panes | `alt+e`, `leader e n` | yes | Give the input focus to the next editor |
| `editor-set` | `<text>` | panes |  | yes | Set the target of an editor: its name, then to, then an output or none |
| `draft-list` | `[world]` | panes |  | yes | List the drafts of a world, to pull one into the editor. With no argument, the list starts with the current world, and with `*` it starts with all worlds |
| `draft-next-world` |  | modal | `ctrl+w` | no | In the list of the drafts, show the drafts of the next world, or of all worlds |
| `draft-delete` |  | modal | `ctrl+x` | no | In the list of the drafts, ask whether to delete the selected draft |

The entry `editor-set` binds an editor to an output whose `group` is `player`, such as an output of the pages. Run `/editor-set reply to pages` to bind the editor `reply` to the output `pages`, and `/editor-set reply to none` to unbind it. A bound editor sends your text as a page to the persons of the pane tab in front of that output. A page command that you type, such as `p jo=hi`, goes to the names in it. An editor with no binding sends its text to the current world, as you typed it. The guide [Layouts](/guides/layouts/#an-editor-for-the-pages) says what a bound editor sends.

### Completion

The completion of a command or a list of names in the editor.

| Command | Argument | Contexts | Default keys | Command line | What it does |
|---|---|---|---|---|---|
| `completion-accept` |  | panes | `tab` | no, it edits the text | In a command or a list of names, put the best match in place of the word under the cursor |
| `completion-next` |  | panes | `shift+tab` | no, it edits the text | In a command or a list of names, show the next match as the ghost text |
| `completion-menu` |  | panes | `ctrl+space` | no, it edits the text | In a command or a list of names, open the menu of the matches next to the editor |

### History

The input history of the current world.

| Command | Argument | Contexts | Default keys | Command line | What it does |
|---|---|---|---|---|---|
| `history-prev` |  | panes | `up`, `ctrl+p` | no, it edits the text | On the first line, put the previous entry of the history in the editor |
| `history-next` |  | panes | `down`, `ctrl+n` | no, it edits the text | On the last line, put the next entry of the history, or the draft, in the editor |
| `history-search` |  | panes | `ctrl+r` | no, it edits the text | Search the history of the world, and put the selected text in the editor |

### Scroll

The lines of one output pane. By default, it is the pane of the current world, and `scroll-next` chooses another one. A step of the mouse wheel scrolls the pane under the pointer. The part [The scroll of a pane](/guides/client/#the-scroll-of-a-pane) gives the rules.

| Command | Argument | Contexts | Default keys | Command line | What it does |
|---|---|---|---|---|---|
| `scroll-page-up` |  | panes | `pageup` | yes | Scroll the pane back one page |
| `scroll-page-down` |  | panes | `pagedown` | yes | Scroll the pane forward one page |
| `scroll-up` |  | panes | `wheel-up` | yes | Scroll the pane back three rows |
| `scroll-down` |  | panes | `wheel-down` | yes | Scroll the pane forward three rows |
| `scroll-top` |  | panes | `alt+home`, `leader s t` | yes | Scroll the pane to its oldest line |
| `scroll-bottom` |  | panes | `alt+end`, `leader s b` | yes | Return the pane to the bottom |
| `scroll-next` |  | panes | `alt+s`, `leader s n` | yes | Give the scroll keys to the next output pane |

### Search

The search view, which reads the lines of the current world in the journal.

| Command | Argument | Contexts | Default keys | Command line | What it does |
|---|---|---|---|---|---|
| `search-open` | `[text]` | panes | `ctrl+f` | yes | Search the lines of the world in the journal, also of an earlier day |
| `search-quote-open` | `[text]` | panes | `leader s q` | yes | Open the search view on the IC lines of the world, to send lines back to the game |
| `search-kind-next` |  | modal | `tab` | no | In the search view, show the next kind: all lines, game lines, IC lines or sent lines |
| `search-older` |  | modal | `ctrl+p` | no | In the search view, go to the next older line that matches the search text |
| `search-newer` |  | modal | `ctrl+n` | no | In the search view, go to the next newer line that matches the search text |
| `search-mark` |  | modal | `ctrl+t` | no | In the search view, mark or unmark a line for a quote, or drop a row of the review step |
| `search-range` |  | modal | `ctrl+r` | no | In the search view, start a range of marks at the selected line, or keep the open range |
| `search-quote-preview` |  | modal | `alt+enter`, `ctrl+enter` | no | In the search view, show the marked lines and what a quote of them sends, before it goes |

### Worlds

The worlds of the server and the players of a game.

| Command | Argument | Contexts | Default keys | Command line | What it does |
|---|---|---|---|---|---|
| `world-next` |  | panes | `alt+right`, `alt+down`, `leader w n` | yes | Switch to the next world |
| `world-prev` |  | panes | `alt+left`, `alt+up`, `leader w p` | yes | Switch to the previous world |
| `world-switch` | `<world>` | panes | `leader w 1` to `leader w 9`, each with its place | yes | Switch to a world by its name or its place. A place is a number from 1 to 9 in the world tab row |
| `world-connect` | `[world]` | panes | `leader w c` | yes | Connect a world, the current world by default |
| `world-disconnect` | `[world]` | panes | `leader w d` | yes | Disconnect a world, the current world by default |
| `players-refresh` | `[world]` | panes |  | yes | Ask a game for its players, the current world by default |

### Blocks

The blocks of the screen, the panes that hold them, the outputs and the tabs of an output with a group.

| Command | Argument | Contexts | Default keys | Command line | What it does |
|---|---|---|---|---|---|
| `block-place` | `<text>` | panes |  | yes | Put a block on the screen with a sentence, such as: tabs at top |
| `block-hide` | `<block name>` | panes |  | yes | Take a block off the screen |
| `block-size` | `<text>` | panes |  | yes | Set the size of a block: its name, then 30%, 12, max 3 or fill |
| `block-rename` | `<block name>` | panes |  | yes | Rename a block: its name, then the new name |
| `pane-next` |  | panes | `leader p n` | yes | Show the next block of a stack |
| `pane-tab-next` | `[block name]` | panes | `alt+period`, `leader t n` | yes | Show the next tab of a pane, by default the pane with the scroll keys |
| `pane-tab-prev` | `[block name]` | panes | `alt+,`, `leader t p` | yes | Show the tab before in a pane, by default the pane with the scroll keys |
| `pane-tab-send` | `[text]` | panes |  | yes | Send a page to the persons of the tab in front |
| `output-set` | `<text>` | panes |  | yes | An output: its name, then show, omit, worlds or group, then its value |

### Layouts

The layouts, the plan of a layout and its quiet streams. An entry that chooses a layout chooses it for the [surface](/guides/client/#the-surfaces-of-a-device) of your client. The flag `--surface` of `mu layout` does the same from a shell, and `mu surface` lists and changes the surfaces.

| Command | Argument | Contexts | Default keys | Command line | What it does |
|---|---|---|---|---|---|
| `layout-use` | `<layout name>` | panes |  | yes | Set the layout of this surface |
| `layout-save` | `<text>` | panes |  | yes | Save the layout on the screen under a name |
| `layout-list` |  | panes | `leader l l` | yes | Show the name of each layout |
| `layout-next` |  | panes | `leader l n` | yes | Use the next layout in the order of the names |
| `plan-show` |  | panes | `leader l p` | yes | Show the numbered lines of the layout on the screen |
| `plan-insert` | `<text>` | panes |  | yes | Put a line into the plan: its number, then a sentence |
| `plan-edit` | `<text>` | panes |  | yes | Replace a line of the plan: its number or the name of its block, then a sentence |
| `plan-delete` | `<text>` | panes |  | yes | Remove a line of the plan, by its number or the name of its block |
| `layout-use-world` | `<layout name>` | panes |  | yes | Set the layout of the current world |
| `layout-forget` |  | panes |  | yes | Remove the layout of the current world, so another layout of the settings shows |
| `quiet-set` | `[text]` | panes |  | yes | Show or set the quiet streams of the layout, - for none |

### Arrange

Arrange mode, which moves the blocks of the screen with keys or the mouse.

| Command | Argument | Contexts | Default keys | Command line | What it does |
|---|---|---|---|---|---|
| `arrange-start` |  | panes | `alt+l`, `leader l a` | yes | Arrange the blocks of the screen with keys or the mouse |
| `arrange-save` |  | arrange | `ctrl+s` | no | Leave arrange mode and save the layout |
| `arrange-cancel` |  | arrange | `esc` | no | Drop the pick, or leave arrange mode and restore the layout |
| `arrange-pick-1` to `arrange-pick-26` |  | arrange | `a` to `z` without `h`, `j`, `k`, `l` and `w`, for the first 21 entries; the last 5 have no default key | no | Pick that block of the screen, or name it as the second block |
| `arrange-above` |  | arrange | `k`, `up` | no | Place the pick above its neighbor, or above the second block |
| `arrange-below` |  | arrange | `j`, `down` | no | Place the pick below its neighbor, or below the second block |
| `arrange-left` |  | arrange | `h`, `left` | no | Place the pick left of its neighbor, or left of the second block |
| `arrange-right` |  | arrange | `l`, `right` | no | Place the pick right of its neighbor, or right of the second block |
| `arrange-stack` |  | arrange | `=` | no | Stack the pick with the second block |
| `arrange-grow` |  | arrange | `>` | no | Make the pick larger by one step |
| `arrange-shrink` |  | arrange | `<` | no | Make the pick smaller by one step |
| `arrange-hide` |  | arrange | `-` | no | Hide the pick |
| `arrange-add` |  | arrange | `plus` | no | List the blocks that the layout can take, to pick one |
| `arrange-rename` |  | arrange | `,` | no | Give the pick another name |
| `arrange-show` |  | arrange | `period` | no | Set the streams that the picked output shows |
| `arrange-omit` |  | arrange | `;` | no | Set the streams that the picked output leaves out |
| `arrange-list-unshown` |  | arrange | `'` | no | List the streams that no pane shows |
| `arrange-save-as` |  | arrange | `w` | no | Save the layout under another name |

### Modal

The keys of a box over the panes, such as the help, the list of commands and the completion menu.

| Command | Argument | Contexts | Default keys | Command line | What it does |
|---|---|---|---|---|---|
| `modal-close` |  | modal, completion, confirm | `esc`; completion: `esc`, `ctrl+space`; confirm: `esc` | no | Close the modal, or go back to the list. In the confirm box, keep the client |
| `modal-up` |  | modal, completion | `up`, `wheel-up`; completion: `shift+tab`, `wheel-up` | no | Move the selection back one row |
| `modal-down` |  | modal, completion | `down`, `wheel-down`; completion: `tab`, `wheel-down` | no | Move the selection forward one row |
| `modal-page-up` |  | modal | `pageup` | no | Move the selection back one page |
| `modal-page-down` |  | modal | `pagedown` | no | Move the selection forward one page |
| `modal-top` |  | modal | `home` | no | Move the selection to the first row |
| `modal-bottom` |  | modal | `end` | no | Move the selection to the last row |
| `modal-run` |  | modal, completion, confirm | `enter`; completion: `enter`; confirm: `enter`, `space` | no | Open the page of the selected entry in the help, run it in the list of commands, or pull the selected draft into the editor. In the confirm box, leave the client |
| `modal-erase` |  | modal, completion | `backspace`; completion: `backspace` | no | Remove the last character of the filter |

### Client

The client itself.

| Command | Argument | Contexts | Default keys | Command line | What it does |
|---|---|---|---|---|---|
| `alert-dismiss` |  | panes | `esc` | yes | Remove the alert bar of a warning or an error |
| `leader-start` |  | panes | `ctrl+g` | yes | Wait for the next keys of a leader sequence |
| `help-toggle` |  | panes, modal | `f1`, `leader h`; modal: `f1` | yes | Open or close the help |
| `commands-toggle` |  | panes, modal | `ctrl+shift+p`, `leader c`; modal: `ctrl+shift+p` | yes | Open or close the list of commands, to run one |
| `client-quit` |  | panes, modal, completion, arrange | `ctrl+c`, `ctrl+d`, in each context | yes | Leave the client; it asks first if a key runs it or a text is lost |
