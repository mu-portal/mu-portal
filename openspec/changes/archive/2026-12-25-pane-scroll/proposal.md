# Proposal

## Why

A layout can show several output panes, such as `main`, `chat` and `dm`, but only the pane of the world scrolls. A player who turns the wheel over `dm` sees that pane stay still, and only the search view shows its older lines.

Issue #829 tracks this change, in Phase 2. The change closes no other issue.

## What Changes

- A step of the mouse wheel over an output pane scrolls that pane.
- A new command `scroll-next` gives the scroll keys to the next output pane. PageUp, PageDown, Alt+Home, Alt+End and each typed scroll command then move that pane.
- The title row shows which pane has the scroll keys.
- A pane that is scrolled back shows a mark when newer lines wait below.
- A typed scroll command, such as `/scroll-page-up`, has an effect. Today, Enter returns the pane to the bottom right after the command.

## Choices that the owner notices

The wheel:

- The wheel stays a key binding. A step whose entry scrolls, such as `scroll-up` or `scroll-page-up`, acts on the pane under the pointer. A step that is bound to another entry, such as `world-next`, keeps its meaning.
- The wheel does not change which pane has the scroll keys.
- Over a stack, the wheel scrolls the block in front. If that block has tabs, it scrolls the tab in front.
- The title row of a pane belongs to that pane. The issue does not name the title row.
- Over an editor, a rule, the tabs of the worlds or the statusline, a scroll step moves the pane of the world, also when another pane has the scroll keys.
- Over an output with no line yet, a scroll step moves nothing.
- With an open modal, in arrange mode, on a screen under the minimum and while the journal loads, the wheel acts as before.

The scroll keys:

- `scroll-next` has the default keys Alt+S and `leader s n`. Both were free.
- It goes through the output panes in the order of the screen, and then back to the first. With one output pane, it does nothing. There is no entry for the way back.
- The name in the title row is in reverse, by the new theme part `title-scroll`. When the pane of the world has the scroll keys, no title changes, so the screen looks as before.
- The choice holds the id of the block. It stays after a switch of the world and follows a rename. While no pane on the screen holds that block, the scroll keys move the pane of the world.
- If another output is in front of `main` in its stack, the scroll keys and the wheel move the output in front. Today, they move the hidden `main`.
- If the screen has no room for the pane of the world, the scroll keys move the first output pane on the screen.
- If the chosen output has no line yet, the scroll keys move nothing.
- The client does not store the choice. After a start, the pane of the world has the scroll keys.

Lines that wait:

- The mark is `↓` in the last cell of the scroll bar, by the new theme part `scroll-unseen`, in the colors of `tab-unseen`. It shows in each output pane, also in `main`.
- It shows only after a line came that the pane did not show at its bottom. It goes when the pane is at the bottom again. It gives no count. A scroll bar of one row shows no mark.
- A sent line returns only the pane of the world to the bottom, as before.
- A typed scroll command returns no pane to the bottom, except `/scroll-bottom`. Each other command returns the pane of the world, as before, and so does a scroll command that the client refuses, such as `/scroll-top 3`.

The tests read the cells of the two marks. A look at both in a real terminal showed that they are easy to see.

## Differences from the convention of the field

- In tmux and Vim, the scroll keys follow the selected pane. In `mu` the editor always has the focus, so the scroll keys have a pane of their own. Emacs has the same idea with `scroll-other-window`, and lazygit with its keys for the main view.
- WeeChat gives its scroll command the number of a window. Here the scroll entries take no argument, because a key binding of `mu` cannot hold one.
- WeeChat, as this change, binds the wheel as a key and scrolls the window under the pointer. tmux also selects that pane.
- WeeChat and MUSHclient show the word `MORE`. This change shows one sign in the scroll bar, so that no row of text is lost.

## Not in this change

- An argument for the scroll entries, such as `/scroll-page-up dm`.
- An entry that goes to the pane before.
- A click that gives a pane the scroll keys, and a click on the mark.
- A count of the lines that wait.

## Documentation

The guides `guides/client.md`, `guides/layouts.md` and `guides/commands.md`, the page `start/client.md`, and the decision pages Command names and Layout model change. The glossary gets the term "scroll keys". `scroll-next` uses the noun `scroll` and the verb `next`, so the dictionary of the commands gets no new word.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `terminal-client`: the pane that the wheel and the scroll keys move, the entry `scroll-next`, its sign in the title row, and Enter with a scroll command.
- `output-pane`: the mark for newer lines.
- `client-theme`: the parts `title-scroll` and `scroll-unseen`.
- `key-sequences`: the default sequence `leader s n`.

## Impact

`mu-config` (the entry, the default keys and the theme parts), `mu-tui` (the update, the title row and the pane), the tests of `mu-cli`, the docs and a change note. The API, `mu-model`, the server and the stored data do not change. No new dependency. An older server refuses a layer that names the new entry or a new theme part. An older client refuses the theme of a newer server and keeps its last theme. The project does not support a client and a server of two versions.
