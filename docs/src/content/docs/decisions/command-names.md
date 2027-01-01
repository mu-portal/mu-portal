---
title: Command names
description: Each command of the client is a noun, a verb and an optional detail, a dictionary in code holds the nouns and the verbs, and mu migrate writes the new names into the key bindings.
sidebar:
  order: 35
---

## Decision

Six rules name the commands of `mu client` and the subcommands of `mu layout` and `mu world`.

1. The name of each entry is a noun, then a verb, then an optional detail, joined with `-`, as in `layout-use-world`. Each noun belongs to one group of the help, and an entry is in the group of its noun.
2. The dictionary in the code of the client holds the nouns of each group and the list of the verbs. A test of each build checks each entry name against it, so a name that breaks the rule fails the build. The page [The client commands](/guides/commands/) copies the dictionary.
3. "Focus" means only the place where the keys go. The world in play is "the current world", and the commands that change it start with `world-`.
4. "Block" and "pane" keep the meanings of the layout model. A block is a thing that a line of a layout places, with a name. A pane is the rectangle that shows one block or a stack of blocks. A command that acts on a block by its name starts with `block-`, and a command that acts on a pane starts with `pane-`. A command that acts on a pane tab starts with `pane-tab-`, such as `pane-tab-next`, `pane-tab-prev` and `pane-tab-send`. The noun is `pane-tab` and not `tab`, because a world tab is a tab too. `pane-next` steps only the blocks of a stack and never a tab of a group.
5. A subcommand of `mu layout` or `mu world` that does the act of a client command takes the name of that command, such as `mu layout block-hide` for `/block-hide`. The top-level verbs of `mu`, such as `mu client`, are not entries, and the rule does not apply to them.
6. No old name stays as an alias. An old name in a key binding makes the client layer bad, and the configuration step `command-names` of `mu migrate` writes the new name.

The [glossary](/glossary/) gives the meaning of each term of the commands.

## The old names

These entries changed their names. Each other entry kept its name, and some moved to another group of the help.

| Old name | New name |
|---|---|
| `send`, `send-lines`, `send-stop` | `editor-send`, `editor-send-lines`, `editor-send-stop` |
| `newline`, `join-lines`, `delete-to-line-start` | `editor-newline`, `editor-join-lines`, `editor-delete-to-start` |
| `undo`, `redo` | `editor-undo`, `editor-redo` |
| `ignore` | none: a binding to `none` makes a key do nothing |
| `complete`, `complete-next`, `complete-menu` | `completion-accept`, `completion-next`, `completion-menu` |
| `search`, `quote` | `search-open`, `search-quote-open` |
| `search-kinds`, `search-quote` | `search-kind-next`, `search-quote-preview` |
| `search-worlds` | none: the search view shows the lines of one world |
| `focus-1` to `focus-9` | `world-switch-1` to `world-switch-9`, and later `world-switch` with a place from 1 to 9 |
| `focus-next`, `focus-prev`, `focus` | `world-next`, `world-prev`, `world-switch` |
| `connect`, `disconnect` | `world-connect`, `world-disconnect` |
| `refresh-player-names` | `players-refresh` |
| `place`, `pane-hide`, `pane-size` | `block-place`, `block-hide`, `block-size` |
| `output` | `output-set`, and its value `worlds focus` is now `worlds current` |
| `layout-plan`, `layout-insert`, `layout-edit`, `layout-delete` | `plan-show`, `plan-insert`, `plan-edit`, `plan-delete` |
| `layout-here` | `layout-use-world <name>`, and `layout-forget` with no name |
| `quiet` | `quiet-set` |
| `arrange` | `arrange-start` |
| `help`, `commands`, `leader`, `quit` | `help-toggle`, `commands-toggle`, `leader-start`, `client-quit` |

The subcommands of `mu layout` changed too: `show`, `place`, `hide`, `size`, `insert`, `edit`, `delete`, `output`, `quiet` and `describe` are now `plan-show`, `block-place`, `block-hide`, `block-size`, `plan-insert`, `plan-edit`, `plan-delete`, `output-set`, `quiet-set` and `block-list`. The value `--worlds focus` is now `--worlds current`. `mu world password` is now `mu world password-set`.

The entries `block-rename`, `arrange-rename`, `arrange-show` and `arrange-save-as` came after this decision. They follow its rules, and `rename` is a verb of the dictionary. `mu layout block-rename` does the act of `/block-rename`.

The entries `arrange-omit` and `arrange-list-unshown` came after this decision and follow its rules. `omit` is a new verb of the dictionary, the word of the field of an output that the entry sets. `list` is a verb of the dictionary, and `unshown` is the detail.

The entry `editor-set` came after this decision and follows its rules. Its noun is `editor` and its verb is `set`. It binds an editor to an output of pages, or unbinds it.

The entry `scroll-next` came after this decision too. It gives the scroll keys to the next output pane. Its noun is `scroll` and not `pane`, because it changes which pane the entries of the group Scroll move, and `pane-next` already steps the blocks of a stack. It does not change the focus, because the keys that you type still go to the editor.

A later change let a binding give its entry an argument, such as `"f8" = "world-switch beta/bryn"`. The nine entries `world-switch-1` to `world-switch-9` then went away. `world-switch` takes a place from 1 to 9 in place of a name, and the default keys of a place are `leader w 1` to `leader w 9`. So an entry needs no detail for each value of its argument. The same change gave the two entries of a pane tab their names: `tab-next` is now `pane-tab-next`, and `tab-send` is now `pane-tab-send`. The configuration step `key-arguments` of `mu migrate` writes the new values into the client layers.

The entry `pane-tab-prev` came next, and `pane-tab-next` got an optional argument. Both take the name of a block, so that a player with two panes of tabs can give each pane its own pair of keys. They keep the noun `pane-tab` and do not start with `block-`, because they act on the tabs of the pane that shows the block. No default key names a block, because a player chooses the names of the blocks. With no name, the two entries take the pane that has the scroll keys, so Alt+S also chooses the pane whose tabs step.

The entries `draft-list`, `draft-next-world` and `draft-delete` came with the list of the drafts. Their noun is `draft`, a noun of the group Editor, because a draft is the text of an editor. The noun is not `editor`, because the entries act on each draft of the device and not on the editor with the input focus. `draft-list` takes the name of a world or `*`, so one entry opens the list with each start. The pull has no entry of its own. It is `modal-run`, which runs the selected row of each modal.

The default key sequences follow the nouns. `leader w n` and `leader w p` change the current world, `leader t n` and `leader t p` step the tabs of a pane, `leader e n` gives the input focus to the next editor, and `leader e s` stops a send of several lines. `leader f n`, `leader f p`, `leader f e` and `leader w s` are gone.

## Questions and answers

### Why does the noun come first?

The help and the list of commands sort and filter by the start of the name. With the noun first, the entries of one thing stand together in a sorted list, such as each `world-` entry. The noun also gives the group, so a reader who knows the group can guess the start of the name.

### Why are a block and a pane different?

The layout model had the two words before the commands used them. A line of a layout places a block, and the block has a name. Several blocks can share one pane as a stack, and the pane shows one of them at a time. So "hide the block `notices`" and "show the next block of this pane" act on different things. The old commands used "pane" for both, and the names did not tell which one a command changed.

### Why does focus mean only the keys?

The old names used "focus" for three things: the world in play, the editor that takes the keys, and the pane that the player moved to. A reader could not tell from `focus-next` which one moved. Each terminal program and each editor uses "focus" for the place where the keys go, so the word keeps that meaning. The world in play got its own term, the current world.

### Why is there no alias for an old name?

The first release was one week old when the names changed, so few players had bindings to keep. An alias keeps two names for each entry in the help, the completion and the docs, and a new player then meets both. A migration step changes each binding one time, and after it only one name exists.

### What happens to my key bindings?

A client layer that binds a key to an old name is bad, and the server skips the whole layer, not only its keys. The client then shows a notice that names the file and ends with `old form, step command-names: run mu migrate --apply`. The default keys still work during that time.

### What do I run after the update?

Run `mu migrate --apply` one time. The step `command-names` writes the new name of each entry into the values of `[keys]`, `[keys.modal]`, `[keys.completion]` and `[keys.arrange]`. It keeps each key, each comment and each other value. It writes `none` for `ignore` and `search-worlds`, and `layout-forget` for `layout-here`. Before it writes a file, it keeps the old text as `<file>.before-command-names`. `mu migrate --restore --apply` puts the old text back. The guide [Check and migrate](/guides/doctor/#mu-migrate) describes the verb. A script that calls an old subcommand of `mu layout` or `mu world` gets a usage error, so change the script by the table above.

## Reason

Before this decision, the names followed no single rule. "Focus" had three meanings, the commands called a block a pane, some names put the verb first, and some entries did the same thing as others or nothing. A player could not guess the name of a command from what it does, and each new command added one more form.

A rule that a test checks holds for each later command. The dictionary is in code, and not only on a docs page, because a test can read the code and cannot read a docs page. The rules of the OpenSpec configuration ask each change that adds or renames a command, a noun or a verb to update the command reference, the glossary and this page.

## Consequences

- An old name of an entry runs nothing. A typed `/focus` gives the warning of an unknown command, as any other unknown name does.
- The step writes `none` for a binding of `ignore`. A single key bound to `none` does nothing, as a key of `ignore` did. A key sequence bound to `none` is removed, so the help and the statusline no longer list it.
- A new entry needs a noun of its group and a verb of the list, or a change of the dictionary.
- The top-level verbs of `mu` keep their own names.

## The verbs for devices

`mu` has four top-level verbs for a [device](/glossary/#device) on another machine. The six rules do not apply to them, but each one has one meaning.

| Verb | Where it runs | What it does | Why this name |
|---|---|---|---|
| `mu pair` | The host of the server | Opens a pairing and shows its link | "Pair" is the common word for a link between two devices with a code on both screens |
| `mu join` | The device | Takes the link and stores the server | The device joins a server that exists. "Pair" on both sides does not tell which side shows the link |
| `mu leave` | The device | Forgets a joined server | It is the opposite of `join` |
| `mu device list`, `mu device show` | The host, or a device with the scope `owner` | Shows each device, or one device with its settings | The noun comes first, as in the client commands |
| `mu device rename` | The host, or a device with the scope `owner` | Gives a device another name | It is the verb of `mu world rename` |
| `mu device edit` | The host, or a device with the scope `owner` | Opens the settings of a device in the editor of the person | "Edit" says that an editor opens |
| `mu device get` | The host, or a device with the scope `owner` | Prints the value that a client of a device has for one field | "Get", "set" and "unset" are the common words for one setting, as in `git config` |
| `mu device set` | The host, or a device with the scope `owner` | Sets one field in the settings of a device | It is the pair of `get` |
| `mu device unset` | The host, or a device with the scope `owner` | Takes one field out of the settings of a device | "Unset" takes back a `set`, so the value of an earlier layer applies again. `remove` is the verb that deletes a whole world or surface |
| `mu device revoke` | The host, or a device with the scope `owner` | Removes a paired device and its settings | "Revoke" says that the access ends, also for an open connection |

`leave` and `revoke` are different things. `leave` changes only the device, and the server still accepts the key of the device. `revoke` changes only the server, and the device still has the server in its list.

## The verbs for surfaces

The verbs of `mu surface` take their names from the verbs of `mu device`, so one word has one meaning for both. They run on the host, or on a device with the scope `owner`.

| Verb | What it does | Why this name |
|---|---|---|
| `mu surface list`, `mu surface show` | Shows each [surface](/glossary/#surface), or one surface with its settings | They are the verbs of `mu device` |
| `mu surface rename` | Gives a surface another name | It is the verb of `mu device rename` |
| `mu surface edit` | Opens the settings of a surface in the editor of the person | It is the verb of `mu device edit` |
| `mu surface get`, `mu surface set`, `mu surface unset` | Prints, sets or removes one field of the settings of a surface | They are the verbs of `mu device` |
| `mu surface remove` | Deletes a surface that no client runs, and its settings | It is the verb of `mu world remove`. "Revoke" ends an access, and a surface gives none |

No verb makes a surface, because the first start of a client with a new name makes it. The flag that names a surface is `--surface` for each verb that has such a flag. A verb of `mu surface` takes the name as its argument.
