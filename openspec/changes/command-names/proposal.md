# Proposal

## Why

The names of the client commands follow no single rule. "Focus" names the world in play, the editor that takes the keys, and the pane that the player moved to. The commands call a placed thing a pane, while the layout model calls it a block and keeps "pane" for the rectangle that holds it. Most names put the noun first, but some put the verb first, and some entries are doubled or do nothing. A player cannot guess a name from the help, and each new change, such as the tab commands of output-groups (#542), adds names in the style its author picks. The `mu` verbs that do the same acts as the client commands use other words again, such as `mu layout hide` for `pane-hide`.

The change is tracked by issue #691, in Phase 2. It lands before output-groups (#542). It waits on doctor (#256), because the rename needs a migration step for the key bindings that players saved.

## What Changes

- **BREAKING** Every client command follows one rule: the noun first, then the verb, as `<noun>-<verb>[-<detail>]`. Each noun belongs to one help group, and an entry is in the group of its noun.
- **BREAKING** "Focus" means only where the keys go. A change of the world in play is `world-*`. Prose names that world "the current world".
- **BREAKING** "Block" and "pane" keep the meanings of the layout model. A block is a thing that a line of a layout places, with an id. A pane is the rectangle that shows one block or a stack of blocks. A command that acts on a block by its id says `block-`, and a command that acts on a pane says `pane-`.
- **BREAKING** The `mu layout` and `mu world` verbs that do the act of a client command take the name of that command, without the noun that the verb group already names: `mu layout block-hide` for `/block-hide`. Old verbs get no alias.
- The help groups become Editor, Completion, History, Scroll, Search, Worlds, Blocks, Layouts, Arrange, Modal and Client, in that order. The group Focus goes away, Completion and Search are new, and the group Panes becomes Blocks.
- The entries `ignore` and `search-worlds` go away. A binding `none` keeps a key that does nothing.
- `layout-here` splits into `layout-use-world <name>` and `layout-forget`, to match `mu layout use --world` and `mu layout forget`.
- The default leader sequences follow the nouns: `leader w n` and `leader w p` change the world, `leader e n` moves the keys to the next editor, and `leader e s` stops a paced send.
- A dictionary of the commands in code lists the nouns of each help group and the verbs. A test checks each entry name against it, so a name that breaks the rule fails the build.
- The docs get the taxonomy: a decision page "Command names" with the reasons and a part of questions and answers, a reference page "Commands" with the grammar, the dictionary and every command by group with its argument, key contexts and default keys, and a glossary page with the terms of the commands (current world, focus, block, pane, stack, plan, layout, output, stream). The client guide links to the reference.
- `openspec/config.yaml` gets a rule for the proposal and a rule for the tasks: a change that adds, renames or removes a command or a verb, or adds a noun, a verb or a concept, names the docs pages that it changes, and adds tasks that update and review them.
- The LikeC4 model rewords the descriptions that say "the world in focus" or "the focus" for the world in play. No element or view changes. No Archify diagram names a command.
- One configuration migration step, `command-names`, in the list of doctor (#256), rewrites each old entry name in the values of `[keys]`, `[keys.modal]`, `[keys.completion]` and `[keys.arrange]` of each client layer. It writes `none` for `ignore` and `search-worlds`.

### The table of names

Client commands, in the order of the new help groups:

| Old name | New name | New group |
|---|---|---|
| `send` | `editor-send` | Editor |
| `send-lines` | `editor-send-lines` | Editor |
| `send-stop` | `editor-send-stop` | Editor (was Worlds) |
| `newline` | `editor-newline` | Editor |
| `join-lines` | `editor-join-lines` | Editor |
| `delete-to-line-start` | `editor-delete-to-start` | Editor |
| `undo` | `editor-undo` | Editor |
| `redo` | `editor-redo` | Editor |
| `editor-next` | `editor-next` | Editor (was Focus) |
| `ignore` | removed, and the migration writes `none` | none |
| `complete` | `completion-accept` | Completion |
| `complete-next` | `completion-next` | Completion |
| `complete-menu` | `completion-menu` | Completion |
| `history-prev` | `history-prev` | History |
| `history-next` | `history-next` | History |
| `history-search` | `history-search` | History |
| `scroll-page-up` | `scroll-page-up` | Scroll |
| `scroll-page-down` | `scroll-page-down` | Scroll |
| `scroll-up` | `scroll-up` | Scroll |
| `scroll-down` | `scroll-down` | Scroll |
| `scroll-top` | `scroll-top` | Scroll |
| `scroll-bottom` | `scroll-bottom` | Scroll |
| `search` | `search-open` | Search (was Scroll) |
| `quote` | `search-quote-open` | Search (was Scroll) |
| `search-kinds` | `search-kind-next` | Search (was Modal) |
| `search-older` | `search-older` | Search (was Modal) |
| `search-newer` | `search-newer` | Search (was Modal) |
| `search-mark` | `search-mark` | Search (was Modal) |
| `search-range` | `search-range` | Search (was Modal) |
| `search-quote` | `search-quote-preview` | Search (was Modal) |
| `search-worlds` | removed, and the migration writes `none` | none |
| `focus-1` to `focus-9` | `world-switch-1` to `world-switch-9` | Worlds (was Focus) |
| `focus-next` | `world-next` | Worlds (was Focus) |
| `focus-prev` | `world-prev` | Worlds (was Focus) |
| `focus <world>` | `world-switch <world>` | Worlds (was Focus) |
| `connect [world]` | `world-connect [world]` | Worlds |
| `disconnect [world]` | `world-disconnect [world]` | Worlds |
| `refresh-player-names [world]` | `players-refresh [world]` | Worlds |
| `place <sentence>` | `block-place <sentence>` | Blocks |
| `pane-hide <id>` | `block-hide <id>` | Blocks |
| `pane-size <id> <size>` | `block-size <id> <size>` | Blocks |
| `pane-next` | `pane-next` | Blocks |
| `output <id> ...` | `output-set <id> ...` | Blocks |
| `layout-use <name>` | `layout-use <name>` | Layouts |
| `layout-save <name>` | `layout-save <name>` | Layouts |
| `layout-list` | `layout-list` | Layouts |
| `layout-next` | `layout-next` | Layouts |
| `layout-plan` | `plan-show` | Layouts |
| `layout-insert <n> <sentence>` | `plan-insert <n> <sentence>` | Layouts |
| `layout-edit <n> <sentence>` | `plan-edit <n> <sentence>` | Layouts |
| `layout-delete <n>` | `plan-delete <n>` | Layouts |
| `layout-here <name>` | `layout-use-world <name>` | Layouts |
| `layout-here` with no name | `layout-forget` | Layouts |
| `quiet [streams]` | `quiet-set [streams]` | Layouts (was Panes) |
| `arrange` | `arrange-start` | Arrange |
| `arrange-save`, `arrange-cancel`, `arrange-pick-1` to `arrange-pick-26`, `arrange-above`, `arrange-below`, `arrange-left`, `arrange-right`, `arrange-stack`, `arrange-grow`, `arrange-shrink`, `arrange-hide`, `arrange-add` | unchanged | Arrange |
| `modal-close`, `modal-up`, `modal-down`, `modal-page-up`, `modal-page-down`, `modal-top`, `modal-bottom`, `modal-run`, `modal-erase` | unchanged | Modal |
| `help` | `help-toggle` | Client |
| `commands` | `commands-toggle` | Client |
| `leader` | `leader-start` | Client |
| `quit` | `client-quit` | Client |
| `alert-dismiss` | `alert-dismiss` | Client |

The argument `worlds focus` of `output-set` becomes `worlds current`. The argument `worlds all` stays.

The `mu` verbs:

| Old verb | New verb |
|---|---|
| `mu layout hide` | `mu layout block-hide` |
| `mu layout size` | `mu layout block-size` |
| `mu layout place` | `mu layout block-place` |
| `mu layout show` | `mu layout plan-show` |
| `mu layout insert` | `mu layout plan-insert` |
| `mu layout edit` | `mu layout plan-edit` |
| `mu layout delete` | `mu layout plan-delete` |
| `mu layout output` | `mu layout output-set` |
| `mu layout quiet` | `mu layout quiet-set` |
| `mu layout describe` | `mu layout block-list` |
| `mu layout output --worlds focus` | `mu layout output-set --worlds current` |
| `mu world password` | `mu world password-set` |

The verbs `mu layout list`, `mu layout use`, `mu layout forget`, the other `mu world` verbs, and the verbs of `mu secret`, `mu journal` and `mu config` keep their names. The top-level verbs `client`, `server`, `version`, `doctor` and `migrate` name a program or an act on the whole installation, and the rule does not cover them.

What you notice:

- After the update, a client layer with an old name in a binding is in an old form. The client skips the whole layer, as it does with any bad layer today, and the notice ends with `old form, step command-names: run mu migrate --apply`. `mu migrate --apply` rewrites the names, keeps the comments, and leaves `<file>.before-command-names` beside the file.
- A typed old name, such as `/focus-1`, is an unknown command, as any unknown name is today. No table of old names gives a hint.
- A command typed in two words, such as `/block place` or `/layout use`, is an unknown command. Type the name with `-`, such as `/block-place`.
- A script that calls an old `mu` verb, such as `mu layout hide`, gets a usage error.
- The default keys keep their chords. Only the leader sequences `leader f n`, `leader f p`, `leader f e` and `leader w s` move to `leader w n`, `leader w p`, `leader e n` and `leader e s`.
- `arrange-hide` stays next to `block-hide`. Every key of arrange mode keeps the prefix `arrange-`, and `arrange-hide` acts on the picked block with no argument.

Differs from the convention of the field:

- tmux and many editors put the verb first, such as `select-pane`. mu puts the noun first, to match `mu <noun> <verb>` and to keep the names of one noun together in completion.
- A rename of commands usually keeps the old names as aliases for a time. The owner chose a breaking change with no alias, because 0.1.0 is one week old. The migration step carries the saved bindings.

Not in this change:

- The bug #637 of a typed `/focus-1` with no world. The entry gets its new name, and the bug stays open.
- A general form for migrations of stored data that no database manages. Issue #692 holds it. This change writes its step in the form of doctor.
- A hint for a typed old name.
- New entries, and the tab commands of #542.
- A change of the top-level verbs.
- A glossary of every term of mu. Issue #693 holds it. This change adds only the terms of the commands.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `client-commands`: the naming rule, the help groups, the new names of the shared entries, `world-switch`, `world-connect`, `world-disconnect` and `client-quit`.
- `client-config`: the names in `[keys]` and its tables, and the notice of a layer with old names that names the step `command-names`.
- `key-sequences`: the entry `leader-start` and the new default leader sequences.
- `layout-editing`: `block-place`, `block-hide`, `block-size`, the `plan-*` commands, `layout-use-world`, `layout-forget`, `output-set`, `quiet-set` and `arrange-start`.
- `config-store`: the verbs `mu layout block-hide`, `block-size`, `block-place`, `plan-show`, `plan-insert`, `plan-edit`, `plan-delete`, `output-set`, `quiet-set` and `block-list`.
- `world-editing`: the verb `mu world password-set`.
- `search-view`: `search-open`, `search-quote-open`, `search-kind-next`, `search-quote-preview`, and the end of `search-worlds`.
- `terminal-client`, `client-layout`, `client-model`, `client-overlay`, `client-statusline`, `client-notices`, `client-theme`, `command-completion`, `entry-view`, `history-search`, `input-history`, `paced-send`, `player-names` and the other specs whose scenarios name an old entry or "the world in focus": the new names in their requirements and scenarios.

## Impact

- `crates/mu-model`: the names and descriptions of `SHARED_ENTRIES`, the macro of `world-switch-<n>`, and the split of `layout-here`.
- `crates/mu-tui`: the names, descriptions and groups of `ENTRIES`, `enum Group`, the default keymap and leader sequences.
- `crates/mu-config`: the list `ENTRIES` of entry names and their key contexts.
- `crates/mu-server`: one step `command-names` at the end of `STEPS` of doctor, of kind `ClientLayer`, with its sample and its test.
- `crates/mu-cli`: the names of the `mu layout` and `mu world` verbs, and `--worlds current`.
- Tests that name entries, in `crates/mu-tui/tests`, `crates/mu-model` and `crates/mu-cli/tests`.
- Docs: new pages `decisions/command-names.md`, `guides/commands.md` and `glossary.md`, and changes to the client guide, the layouts guide, the configuration guide and every page that names a command or a verb.
- `architecture/model.c4`, `architecture/views.c4` and `architecture/target.c4`: descriptions only.
- `openspec/config.yaml`: one rule for proposals and one for tasks.
- No new dependency.
- Blocked by #256 (doctor). Blocks #542 (output-groups).
