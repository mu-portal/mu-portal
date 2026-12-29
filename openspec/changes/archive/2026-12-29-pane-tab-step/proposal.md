# Proposal

## Why

A layout can hold two panes with pane tabs, such as `chat` and `dm`. `pane-tab-next` steps only one of them, no entry steps back, and the only key is a sequence of three presses. So a click is the one way to the tabs of the second pane.

Issue #980 tracks the work. It is the second of the four key changes that the exploration of `key-arguments` ordered. That record decided the name `pane-tab-prev`, the pane of a step with no name, and the default keys. `explore.md` of this change holds the rest.

## What Changes

- `pane-tab-next` takes the name of a pane as an optional argument, such as `/pane-tab-next dm`.
- A new entry, `pane-tab-prev`, steps to the tab before, with the same optional argument.
- If the pane with the scroll keys has tabs, a step with no name takes that pane. In each other case it takes the first pane with tabs, as today.
- New default keys: `alt+period` and `leader t n` for `pane-tab-next`, `alt+,` and `leader t p` for `pane-tab-prev`.
- A step for a named pane that has no tabs in front changes nothing and gives a warning with the reason.
- Each command of a client says which block has the scroll keys. This is a new field of the interface of the client model, which the later Mac app fills too.

## Not in this change

- A default key for a second pane. A default cannot name a pane, because a player gives the names. The guide shows the two lines of a layer.
- A pane by its place, such as "the second pane with tabs". The owner chose the two lines of a layer.
- A step that brings a hidden block to the front.
- An entry that shows a tab by its name or its place.
- The other default keys and the leader hint (#979), the main keys of each place (#987), and an editor bound to a pane (#981).
- A step of `mu migrate`. No entry and no value gets a new name, so each layer of today stays good.
- A change of the world step, of `pane-next` or of `scroll-next`.

## Choices that the owner notices

- Alt+period and Alt+comma step the tabs of `chat` in a layout with `main`, `chat` and `dm`. After Alt+S gives the scroll keys to `dm`, they step the tabs of `dm`.
- `leader t n` and a typed `/pane-tab-next` take the same pane. So after Alt+S they can step another pane than before this change.
- A single key for `dm` is `"alt+n" = "pane-tab-next dm"` and `"alt+p" = "pane-tab-prev dm"` in `[keys]`. These two keys then no longer move the cursor by a paragraph in the editor.
- A step back from the tab `all` goes to the last tab.
- A step with a name does not change which pane has the scroll keys.
- `/pane-tab-next DM` names the pane `dm`, because the name of a block has no capital letters.
- The warnings are `no block on the screen is named notes, so /pane-tab-next changed nothing`, `dm is behind another block, so /pane-tab-next changed nothing` and `main has no tabs, so /pane-tab-next changed nothing`. The key of a named pane shows the first one in each world whose layout has no such pane.
- The completion after `/pane-tab-next ` offers each block of the layout, also a block with no tabs, as it does for `/block-hide`.
- If you run one of the two entries from the list of commands, the list asks for the pane. Enter on the empty field runs the entry with no name.
- In arrange mode, Alt+period and Alt+comma run `arrange-show` and `arrange-rename`, because a key with modifiers and no binding runs the binding of the plain key. They do that today.
- Where Option is no Alt key, such as Terminal.app with its default settings, Alt+period types a character. The two leader sequences work there.
- If the screen has no room for a named pane of the layout, the step changes its tab with no warning. The core does not know the size of the screen.
- A device with an older build of the client reads a layer with `pane-tab-next dm` or `pane-tab-prev` as bad, until the device gets the new build. The owner accepted this for each new value in the record of `key-arguments` (C16).
- Untested items: the words of the pages are read and not tested. `docs:check` compares the key tables of the guide with the file of the default keys. The record of `key-arguments` says that the two single keys reach the client. No trial covers the other terminals.

## Where the change differs from the convention of the field

- Clients with tabs often use Ctrl+Tab and Ctrl+Shift+Tab. mu does not, because most terminals take these keys for their own tabs.
- WeeChat and irssi step one list of buffers. mu has a list of tabs for each pane, so a step needs a pane.

## Pages and words

- The command reference `docs/src/content/docs/guides/commands.md`: the row of `pane-tab-next`, a new row for `pane-tab-prev`.
- The guide `docs/src/content/docs/guides/client.md`: the tables of the keys, an example of a pair of keys for a second pane, and the paragraph on the scroll keys.
- The guide `docs/src/content/docs/guides/layouts.md`: the paragraph on the step of a tab.
- The page `docs/src/content/docs/start/client.md`: a row for Alt+period and Alt+comma.
- The glossary `docs/src/content/docs/glossary.md`: the entries "tab", "pane tab" and "scroll keys".
- The decision page Command names `docs/src/content/docs/decisions/command-names.md`: the entry `pane-tab-prev` and the optional name of a pane.
- The decision `docs/src/content/docs/decisions/client-layers.md`: the values that a command carries.
- The dictionary of the commands gets no new word. It holds the noun `pane-tab` and the verb `prev`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `layout-editing`: `pane-tab-next` takes the pane with the scroll keys or a named pane, `pane-tab-prev` steps back, the warnings of a name, and the two single keys.
- `client-model`: a command says which pane has the scroll keys, and `pane-tab-prev` needs the shown tab as `pane-tab-next` does.
- `client-commands`: the group Blocks holds `pane-tab-prev`, and the two entries of the step take a block name.
- `key-sequences`: the default sequences get `leader t p`.

## Impact

- `crates/mu-config`: the names of the entries and the default keys.
- `crates/mu-model`: the two commands, the choice of the pane, the texts of the warnings and the new field of what a client showed.
- `crates/mu-tui`: the registry, and the value that the client gives with each command.
- The pages above, and a change note.
- Stored data: no change of a format.
