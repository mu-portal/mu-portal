# Proposal

## Why

Two presses of Ctrl+C or Ctrl+D within 2 seconds end the client, and a key that the person holds counts as many presses. So a slip ends the client, and the lines that are not sent yet are lost. Issue #996 tracks this change, in Phase 2, and the change closes it.

## What Changes

- **BREAKING** for a person who knows the two presses: a key of `client-quit` opens a confirm box, and no press of that key ends the client.
- In the box, Enter or Space ends the client, and Esc keeps it. Each other key, a paste and the mouse do nothing.
- The box names what the quit loses: the lines that are not sent yet, and a text that is not saved as a draft.
- `/client-quit` and the list of commands end the client at once. If the quit loses something, they open the box.
- On a screen under 40 columns or 8 rows, and while the journal loads, the same question shows as one line.
- The table `[keys.confirm]` of a client layer changes the keys of the box.

## Choices that the owner notices

- After a slip on Ctrl+D, a person who types on without a look loses the letters, and the first space ends the client. Their drafts stay, and the lines that are not sent yet are lost. The owner chose these keys.
- A quit on purpose is now Ctrl+C and then Enter. Ctrl+C two times leaves the client open.
- Shift+Enter, Ctrl+Space and each other key with a modifier do nothing in the box, although such a key does the work of the plain key in other places.
- The box closes the help, a list or a search that was open, and Esc does not bring it back. Arrange mode stays on.
- The box stays open until an answer, also when the size of the terminal changes, when the journal starts or ends its load, and when the server is lost. So an Enter for the box never sends the text of the editor.
- `/client-quit` gives no warning line any more. It opens the box, and a second `/client-quit` is not possible while the box is open.
- When the box opens, the client saves each draft at once. So a save that fails shows in the box.
- If the layers leave the box with no key to confirm or with no key to cancel, the client uses the default keys of the box and shows a warning.
- A step of the mouse wheel in `[keys.confirm]` makes its layer bad.
- There is no setting for the two presses of before. But a layer can bind Ctrl+C to `modal-run` in `[keys.confirm]`, and then a second Ctrl+C ends the client. The owner accepts this, because a person writes that binding on purpose.
- A text that a person types while no world exists has no draft. The box counts it as lost.
- A person who holds Enter on `/client-quit` can confirm the box with the repeat of that key. The owner accepts this limit.

Not tested: a terminal that sends its own key for Space with a modifier.

## Differences from the convention of the field

- In a shell, Ctrl+D ends the program at an empty line at once. mu asks, also with an empty editor.
- Many programs accept `y` and `n` in a confirm box, or close the box at any other key. This box reacts to its three keys only.

## Not in this change

- The question of a row in the list of the drafts. It keeps its keys.
- A question before another action, such as the disconnect of a world.
- A pass over the default keys (#979), and the hints of the main keys of each place (#987).
- The unreliable client tests of #1095.

## Documentation

The change adds no command and no word to the dictionary of the commands. It adds the concept "confirm box", so the glossary gets an entry. These pages change: the guide `guides/client.md` with a table of the keys of the box, the command reference `guides/commands.md`, `start/client.md`, `start/first-world.md`, the start page `index.mdx` with its picture, `contributing/tui-style.md`, `architecture/terminal-client.mdx` and `decisions/terminal-client-architecture.md`. The decision page Command names does not change, because no name of an entry changes. The change gets a change note of the kind Changed.

## Capabilities

### New Capabilities

- `client-quit`: the confirm box that a quit of the terminal client opens, its keys, its text and its short form.

### Modified Capabilities

- `terminal-client`: the requirements on the two presses and on their hint go, and the ones on a catch-up name the question. The scenarios that end the client use Ctrl+C and then Enter.
- `client-commands`: `/client-quit` opens the box if the quit loses something.
- `client-notices`: the requirement on the hint of a quit goes.
- `client-layout`: a small screen shows the question.
- `client-overlay`: Ctrl+C in a modal and in the completion menu opens the box.
- `client-config`: the table `[keys.confirm]`, its checks, and the refusal of a table with no answer.
- `client-model`: a snapshot names the drafts that are not saved.
- `layout-editing`: Ctrl+C in arrange mode opens the box.
- `history-search`: Ctrl+C in the history search opens the box.
- `key-sequences`: the scenario of Ctrl+C after a sequence names the box.
- `command-completion`: the hint of `/client-quit` has the new description.
- `entry-view`: the detail area of `client-quit` has the new description.

## Impact

- `crates/mu-config`, `crates/mu-proto`, `crates/mu-server`, `crates/mu-model`, `crates/mu-tui`, and the print of `mu config show` in `crates/mu-cli`.
- The API: one new list of bindings in the reply of the client configuration. An older client ignores it, and with an older server the client uses its default keys.
- The interface of the core: one new field in the snapshot, for the later Mac app too.
- The tables of keys in the docs, the pages above, one picture of the start page and one tape.
- No new crate. No change of a client layer that exists.
