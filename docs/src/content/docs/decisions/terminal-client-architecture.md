---
title: Terminal client architecture
description: The terminal client uses the Elm architecture on the Termina backend, with widgets that keep their state by pane id.
sidebar:
  order: 22
---

## Decision

The terminal client uses the Elm architecture (TEA) at the top level, on the Termina backend of ratatui.

- One model holds the whole state of the client. Most of it is in eight parts, the sub-models, and each one owns the rules of its state.
- Every input becomes a `Msg`: a terminal event, an event of the server, a reply to a call or a reply to a terminal query.
- A keymap is a table from a key with its modifiers to an entry of the registry. The registry is one table of the entries that the player can run, and a client command chooses an entry too. `update` builds the `Action` of the entry. The client builds the default keymap in code. The client layers of the server can change it, and the client gets them with `GetClientConfig`. The [configuration ownership decision](/decisions/configuration-ownership/) gives the reason.
- One `update` function changes the model and returns a list of effects. It does no I/O. The event loop performs each effect: a call of `mu-client`, a write to the terminal, or the end of the loop.
- The model holds two state machines of `mu-client`, which do no I/O either. The queue of the sends, `Sends`, gives the order of the lines of each world and their identities. The retry of the configuration fetch, `ConfigFollow`, says when to fetch the configuration and when to try again. The model maps each answer of these types to its effects and its notices. The decision [Client layers](/decisions/client-layers/) gives the reason.
- `update` changes the model. `view` changes only the things that the section [What view changes](#what-view-changes) names.
- The result of the startup probe is a `Msg` too. The event loop sends it before the first input event, and it draws no frame until `update` handled it. So the first frame already has the widths and the graphics flag that the probe learned.
- One `view` function walks the layout tree and renders each widget. Each widget is a ratatui `StatefulWidget`, and its state knows nothing of the app.
- The layout is a tree of data with three node kinds: a split, tabs and a leaf.

The [terminal client architecture page](/architecture/terminal-client/) shows the parts and the path of one key press.

The backend is Termina, through the `termina` feature of ratatui. The client does not ask the terminal for its name with XTVERSION, because Termina drops the reply.

### The sub-models

Each sub-model is a file in `crates/mu-tui/src/model/`. Its fields are private, so the rest of the client can only call its methods, and each rule has one place. A sub-model does not know another sub-model, and it returns no effect. The methods of `Model` join the sub-models. `Model` also holds the state that is in no sub-model, such as the theme, the open modal, the catch-up and the size of the last frame.

| Sub-model | The rules that it owns | Knows the terminal |
|---|---|---|
| `Session` | Which worlds exist and in which order, which world has the focus, the queue of the sends, and when the client asks for the list of the worlds | No |
| `LayoutSet` | Which layout each world uses, which layouts come back after a refused save, and which block is in front of each stack | No |
| `Notices` | Which notices the statusline and the alert bar show, when a notice ends, and where a notice of no world goes | No |
| `Panes` | Which output pane a world and a block have, and the state of each pane | Yes |
| `Editors` | The editor of each world and block, the input focus, the completion, and the send that the client holds after a catch-up dropped text | Yes |
| `Keys` | The keymap of each key context, the key sequence that waits, the name of the key that runs, and the armed quit | Yes |
| `LateReplies` | Which keys are part of a late answer of the terminal, and whether one can still come | Yes |
| `Edits` | Arrange mode, the drag of a border, the press and the cell of the mouse, and which layout comes back when an edit ends | Yes |

`Session`, `LayoutSet` and `Notices` read no event of the terminal and draw nothing. `Session` uses the text styles of ratatui, because a line of a world carries them. A test reads the three files and fails if one of them names another part of a terminal library. Another test fails if a field of a sub-model is not private.

The functions that work out the place of each pane, and the cell of the editor that a modal sits next to, are in the module `geometry`. They read the model and draw nothing. Both `update` and `view` call them, so a click reaches the pane that the player sees. A test fails if `update` names `view`.

### What view changes

A draw knows things that no message brings, so `view` changes these parts of the model:

- The size of the frame. The next `update` works out the rectangles from it.
- The edits that a small screen ends. The first frame under the smallest size closes the modal and ends arrange mode, a drag, a selection and a key sequence that waits. If arrange mode or a drag ended, the first frame that is big enough again says so.
- The place of an open modal. If a modal next to the editor has no room, `view` closes it.
- The state of an editor that `view` draws for the first time.
- What each pane drew. When the newest row shows, `view` returns a scrolled pane to the bottom.

### The ratatui fork

The released `ratatui-termina` needs an older minor version of termina. Upstream moved to the newer one (ratatui/ratatui#2769), but no release holds that change yet. Until a release does, the client builds ratatui from the fork `seanb4t/ratatui`. The branch `mu` of the fork is the latest ratatui release with that one change.

- The entry `[patch.crates-io]` of the root `Cargo.toml` names one commit of the branch for each crate of the ratatui repository. All of them come from the fork, so that the build holds one `ratatui-core`. If a crate comes from crates.io, the test `ratatui_crates_come_from_the_fork` fails.
- A Renovate regex manager follows the branch. After a Renovate update of the commit, run `cargo update -p ratatui` on its branch.
- When a ratatui release needs the newer termina, remove the fork. Remove its entries from `[patch.crates-io]`, from `allow-git` of `deny.toml` and from `renovate.json`, and remove that test.

### The termina fork

A read of the terminal can end at any byte. The released `termina` takes an ESC that ends a read for the Escape key. The rest of the escape sequence, such as a mouse report, then arrives as typed text. The client builds `termina` from the fork `seanb4t/termina`. The branch `mu` of the fork is release 0.4.0 with one change: an ESC that ends a read waits 25 ms for the rest of its sequence.

- The Escape key arrives 25 ms later. A sequence whose rest comes after that time still splits.
- The entry `[patch.crates-io]` of the root `Cargo.toml` names one commit of the branch. If the crate comes from crates.io, the test `termina_comes_from_the_fork` fails.
- A Renovate regex manager follows the branch. After a Renovate update of the commit, run `cargo update -p termina` on its branch.
- When a `termina` release holds such a wait, remove the fork. Remove its entries from `[patch.crates-io]`, from `allow-git` of `deny.toml` and from `renovate.json`, and remove that test.

## Reason

A comparison checked three things in each backend, in Rex. The spike in `spikes/terminal-backend` ran the checks. To see the version of each backend that it used, run `cargo tree --manifest-path spikes/Cargo.toml -p terminal-backend --depth 1`.

| Check | crossterm | Termina |
|---|---|---|
| The replies to terminal queries arrive as events, and a key pressed during the queries still arrives as a key | Fails. The mode report, the cursor position and the device attributes reply are dropped. The XTVERSION reply arrives as 23 keys, Alt+P first | Passes for the mode report, the cursor position and the device attributes reply. The XTVERSION reply is dropped, with no stray key |
| Shift+Enter arrives with its modifier, and a paste of several lines arrives as one event | Passes | Passes |
| The event stream works in `tokio::select!` beside a second stream | Passes | Passes |

Neither backend passed all three checks. Termina gives every reply that the client reads as an event, so the client can drop a late reply by its kind. With crossterm, a late XTVERSION reply reaches the input line as keys. The terminal name is not part of any width rule.

One `update` at the top keeps the keymap in one place, and later the Lua scripts too. The other shape that the comparison considered gives each component its own update. That shape spreads the keymap over the components.

## Not tested

- The comparison ran in Rex on macOS only. It tests how each library parses bytes, and that does not depend on the terminal.
- The paste of check 2 was the bracketed paste bytes that `rex send` wrote. The paste action of the Rex app did not reach the pane.
- The comparison ran on an older minor version of termina than the client uses. No check covered the newer termina. To see the version that the client uses, run `cargo tree -p mu-tui -i termina`.
- The client on Termina ran in Rex only. There, the owner checked the copy by drag, the live resize and the kitty image by hand. No other terminal ran the client.
- In Rex, the owner also checked the two selections by hand. A drag with no modifier makes the selection of the client. Its copy is the line of the game, with the rows of a wrap joined. Shift with a drag makes the selection of Rex, and the client does not change. That copy holds the rows of the screen: a line break at each wrap, and the cell of the scroll bar at the right edge.

## Source

The comparison of issue 55, merged in pull request 114. The code is `spikes/terminal-backend`, and the reports are in `spikes/terminal-backend/results`. In `spikes/`, the commands `cargo run -p terminal-backend --bin crossterm-check` and `cargo run -p terminal-backend --bin termina-check` run the checks in the current terminal. Each one asks for the keys and the paste.
