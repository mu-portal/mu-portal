# Proposal

## Why

The GitHub issue #418 tracks this change, and the change closes it. The owner found the problem in the Phase 1 acceptance night (#340). To send an earlier text again, the player walks the input history with Up and Down, one entry at a time. After a long evening, the text can be many entries back. Ctrl+R does nothing today.

## What Changes

- Ctrl+R opens the history search: a box above the editor that lists the input history of the world in focus.
- The newest text is at the bottom of the list, next to the search row. The search row is the last row of the box, right above the editor.
- Each typed character narrows the list. The client ranks the texts as it ranks the list of commands and the completion. The best match is at the bottom. Between two equal matches, the newer text is nearer to the bottom.
- Up, or Ctrl+R again, moves the selection to the row above. Down moves it back.
- Enter puts the selected text in the editor and closes the search. It does not send the text.
- Esc closes the search. The editor keeps its text and its cursor.
- If the editor holds one line of text, that text starts the search. A text of several lines starts an empty search.
- A text of several lines shows in one row, with a dim `⏎` in place of each line break. A long row ends with `…`. The match covers the whole text.
- The registry gets the entry `history-search` in the group `History`. `[keys]` can bind it to another key.

## Not in this change

- No history on the server (#165). On 2026-12-12 the owner chose two steps: this change searches the history that the client holds, and #165 then lets the server keep every typed text of a world. The search runs in the client, and the server takes no part. It finds only the texts that this client sent since its start.
- No search over the histories of all worlds. The owner left it to #165.
- No key that removes an entry from the history.
- No new table of keys, no new part of the theme and no change of the API.

## Capabilities

### New Capabilities

- `history-search`: the search of the input history of a world. It covers how the search opens, its list, its ranking, its rows, its place on the screen, and what Enter and Esc do.

### Modified Capabilities

- `input-editor`: "The editing keys follow readline" says that Ctrl+R does not change the editor. Now Ctrl+R opens the history search, and it still brings back no edit.
- `client-overlay`: the history search is a third kind of modal. It has no backdrop, its own size and its own first row. It uses the key context of `[keys.modal]`, and it also takes the key that opens it.

The requirements of `terminal-client` on the input history stay as they are. The search reads the same history, and Enter starts the same walk that Up starts.

## Choices the owner will notice

The owner decided these points: Enter does not send, one row for each text, only the world in focus, the newest at the bottom, the text of the editor as the first search text, and no binding of Ctrl+R in the help and in the list of commands. The points below are choices of Claude.

Keys:

- The search uses the keys of `[keys.modal]`. So PageUp, PageDown, Home, End, the mouse wheel and Backspace work as in the list of commands. A letter that a layer binds in `[keys.modal]` does not reach the search.
- In the help and in the list of commands, Ctrl+R has no binding and does nothing. In the open search, the key that `[keys]` binds to `history-search` moves the selection up. So a layer that moves `history-search` to another key moves both uses with one line. `[keys.modal]` can give that key another meaning.
- F1 and Ctrl+Shift+P close the search and open the help or the list of commands.
- Ctrl+C and Ctrl+D close the search and show the hint of a quit, as in each modal.
- In the completion menu, Ctrl+R closes the menu and opens the search.
- `/history-search` is no command. The help and the list of commands show the entry, and the list of commands runs it.
- Arrange mode does not change. There, Ctrl+R still picks the block `R`.

The list:

- The box takes the full width of the screen and shows at most 10 texts. It keeps its height while you type.
- The selection stops at each end of the list.
- A text that you sent several times shows once, at the place of its newest send.
- A text equal to the search text ranks best. Then come the texts that start with it, then the texts that hold each of its words, then the loose matches. So an older text that starts with the search text ranks before a newer text that holds it in the middle.
- A loose match, such as `pgb` for `page bob`, works only for a sent text of at most 256 bytes. A longer sent text, such as a pose, matches if it holds each word of the search text. The reason is a fault of `nucleo-matcher` with long texts.
- The search, the list of commands and the completion share one ranking, and this change repairs five faults in it. Today it misses a word at the end of some texts, it does not find `10PM` for `10pm`, it reads `a\ b` as `a b`, `!bob` lists the short texts without `bob`, and it takes `page ann, bob` as a text that starts with `page b`.
- The match ignores case, until the search text holds an uppercase letter. Then the whole search text is exact in case: `Bob waves` does not find `Bob Waves`.
- Accents count: `cafe` does not find `café`.
- If the match is after the cut of a long row, the row shows no marked character.
- With an empty history or no match, the list shows `no match`, and Enter does nothing.
- If the box has no room for 4 rows above or below the editor, Ctrl+R does nothing. If a resize or a longer text in the editor takes that room, the search closes. With the layout `default`, each screen that the client draws on has the room. A layout with no row of tabs can lack it on a screen of 8 rows, if the editor holds 2 lines.
- A password that you typed as a line shows in the list, as Up shows it today.

Enter:

- The cursor goes to the end of the text, so you can add to it. Up puts it at the start.
- Enter starts a walk at the selected text. So Up and Down go on from there, and Down after the newest text brings back what the editor held before.
- If you then send, that earlier text of the editor goes into the history before the sent text, as after a walk with Up today. So a search text such as `page bob` that you typed in the editor before Ctrl+R becomes an entry.
- Ctrl+Z does not take back the Enter, as it does not take back an Up.

Untested: no automatic test measures the speed. A prototype took 8 to 50 milliseconds for one key, with 1000 texts of 4096 characters. A real history has much shorter texts.

## Where this differs from the convention of the field

- readline searches with Ctrl+R in the order of time, and it shows one match on the line itself. This search shows a list and ranks it, as fzf does.
- fzf shows its search row under the list, as here. In fzf, Ctrl+R again switches the sort between the rank and the time. Here it moves the selection, as the issue asks.
- atuin runs the selected command with Enter by default for a new user. Here Enter never sends.

## Impact

- `crates/mu-tui`: a new module for the search, a third kind of content in the modal, the walk of the history, the repair of the shared ranking, the default keys and the drawing.
- `crates/mu-config`: the name `history-search` in the table of the entries.
- `docs/src/content/docs/`: the guides `guides/client.md` and `guides/first-run.md`, and the pages `decisions/input-editor.md`, `architecture/terminal-client.mdx` and `contributing/tui-style.md`.
- No new dependency. No change of the server, the API or a file format.
