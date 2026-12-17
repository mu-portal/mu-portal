# Proposal

## Why

The screen rules of a client are in `mu-tui`, beside the terminal. The screen rules say which worlds there are, which world has the focus, which pane shows a line, and what a command does. A native app needs the same rules, but it cannot use a crate that names ratatui and termina. Without a crate of its own for these rules, each surface writes them again, and the two copies drift apart.

The change is tracked by issue #570. The changes #291 and #294 prepared it: the rules of the connection are in `mu-client`, and the model of the terminal client has sub-models with no terminal.

## What Changes

- A new crate, `mu-model`, sits between `mu-client` and the views. It holds the worlds, the focus, the sends, the layouts, the notices and the lines of each pane. It also holds the input history, the matches of the completion and the commands that every client needs.
- The crate has two parts. The first is a state machine with no I/O. It takes an input and gives effects and changes. The second is a driver that performs the effects with `mu-client`.
- A client uses the crate through one type, `Core`. The client takes a snapshot, asks for pages of lines, and gives commands and texts. A listener of the client gets each change with its revision number.
- The terminal client uses that interface and no other way. It takes snapshots, it asks for the lines that it draws, and its listener wakes its event loop.
- `mu-tui` loses its edges to `mu-client` and to `mu-proto`. Its tests keep both as dev-dependencies, because they give the core the messages of a server.
- `mu-cli` starts the core and gives it to the terminal client.
- The entries of the groups Worlds, Panes and Layouts move, except the start of arrange mode. The entries that move the focus between worlds and `alert-dismiss` move too. A client adds its own entries to the same table, so one parser gives each refusal.
- BREAKING for a contributor, not for a user: the rule for the three files of the screen rules goes. The rule that replaces it reads the graph of the crates, so the whole crate `mu-model` links no terminal.

What you notice:

- If the theme changes, each notice line and each system line on the screen takes the new leader and the new style at once. Today such a line keeps the old ones until the journal loads again.
- Nothing else changes: no key, command, text, default, limit or refusal.

These parts stay in each client:

- The scroll position, the selection and the typed text. If the server refuses a send, the crate hands the text back, and the client puts it into its editor.
- The width of a character, the wrap, the colors of the theme and each drawing.
- The keys, the modals, the mouse, arrange mode and the armed quit.

Differs from the issue:

- The issue names two kinds of change, and the change keeps these two. A text that comes back from a refused send is a part of the state. So a client that missed a change still gets the text.
- While the journal loads, a listener gets no change for each line. At the end it gets one change that names each pane. With 100,000 lines in the journal, a change for each line costs time and shows nothing, because a box covers the panes.
- The snapshot holds no text of a line, as the issue says. The unfinished line of a pane, such as a prompt, is also text. So it comes with the page of the newest lines.

Differs from the convention of the field: a terminal program usually reads its own state directly. Here the terminal client copies the lines that it draws, as a native app must do. The owner chose this on 2026-12-16, so that one path serves both clients. The change measures the cost of the copy and records it.

Not in this change:

- The binding for Swift. It comes with the Mac app, and the crate for it is the only one that names UniFFI. That change also decides which side owns the async runtime across the binding. Here the program gives the Tokio runtime.
- A page of lines from the server, #554. The crate holds the last 100,000 lines of a pane, as the terminal client does today.
- An image line. No released code makes one. The terminal client keeps its drawing of an image.
- The drafts #538, #542, #543 and #539. They change the route of a line and the state of a world, and each one lands in the new crate after this change.

Not tested: no new case needs a live game. No test covers a native client, because none exists.

## Capabilities

### New Capabilities

- `client-model`: the screen rules that each client shares, and the interface that gives them: the snapshot, the pages of lines, the changes, the commands, the history, the matches and the edits of the layout.

### Modified Capabilities

- `client-connection`: the verbs of `mu` take the writer of a layout file from the shared screen rules, and no longer from the terminal client.
- `client-notices`: a notice line has the leader and the style of the theme in use, also after a change of the theme.
- `developer-workflow`: the rule that the screen rules name no terminal becomes a rule of the crate graph. The rule of the private fields covers the sub-models in both crates.

## Impact

- `crates/mu-model` is new. It depends on `mu-client`, `mu-config` and `mu-proto`.
- `crates/mu-tui`: the model, the update, the panes, the completion, the registry and the event loop. The tests keep their cases and their expected values. They build their messages through a new helper.
- `crates/mu-cli`: the verb `client`, the verbs that read a layout, and the list of crates of the telemetry. The tests of the workspace and of the source change too.
- The decision pages "Client layers", "Terminal client architecture" and "Telemetry", and the workspace page.
- The pages and the model of the architecture, and the picture of the target state.
- One change note of the kind `Changed`, for the theme of the older lines.
- No new third-party dependency, no change of the API and no change of stored data.
