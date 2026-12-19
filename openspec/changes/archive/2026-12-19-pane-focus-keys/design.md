# Design

## Context

See proposal.md, part Why. `Keymap::default` in `crates/mu-tui/src/keymap.rs` builds the default keymap of the panes in code. A key that the keymap does not bind goes to the editor library, ratatui-textarea. `Keymap::get` gives a key with modifiers and no entry of its own the entry of the same key with no modifier, except for the entries in `NO_FALLBACK`: `history-prev` and `history-next`.

The editor library binds the arrow keys with no modifier, with Ctrl and with Ctrl+Alt, and never with Alt alone. `history_prev` and `history_next` in `crates/mu-tui/src/update.rs` move the cursor one line, and walk the history on the first or the last line. The record `explore.md` holds the facts and the choices of the owner.

The test `the_guide_lists_every_default_key` reads the part "Default keys" of the client guide and compares it with the default keymap. So the guide table and the keymap change together.

## Goals / Non-Goals

**Goals:**

- Change the default bindings of the panes only. No entry, no key name and no format of a layer changes.

**Non-Goals:**

- No change to the keys of a modal, of the completion menu or of arrange mode.
- No new entry. Ctrl+P and Ctrl+N use the existing entries `history-prev` and `history-next`.

## Decisions

### D1: The focus keys are Alt+Left, Alt+Right, Alt+Up and Alt+Down

`Keymap::default` binds Alt+Right and Alt+Down to `focus-next`, and Alt+Left and Alt+Up to `focus-prev`, in that order. So the help lists `focus-next` as `alt+right, alt+down, ctrl+g f n`. The bindings of Ctrl+N and Ctrl+P to the focus entries go.

Alternatives: Alt+N and Alt+P shadow the paragraph moves of the editor. Ctrl+Alt+Left and Ctrl+Alt+Right shadow its line start and line end, and GNOME and Xfce take them for workspaces. Ctrl+[ is the Esc byte without the kitty keyboard protocol, and Alt+[ starts each escape code. Alt+Left and Alt+Right alone fail in Ghostty and Terminal.app on macOS, which send Option+Left and Option+Right as Esc b and Esc f. Alt+Up and Alt+Down cover that case, as in WeeChat.

### D2: Ctrl+P and Ctrl+N bind the history entries

`Keymap::default` binds Ctrl+P to `history-prev` and Ctrl+N to `history-next`. So they act as Up and Down: they move the cursor one line, and walk the history on the first or the last line. The binding is exact, so `NO_FALLBACK` needs no change.

Alternative: no binding. Then the editor library gets the keys and only moves the cursor one line, and never walks the history.

### D3: The tests move the focus with the new keys

Each test that presses Ctrl+N or Ctrl+P to move the focus presses Alt+Right or Alt+Left instead. A test that still passes after the change with no focus move gets an assertion that the focus moved, so that it tests the move again. In a pty test, Alt+Right is the legacy code `\x1b[1;3C` and Alt+Left is `\x1b[1;3D`, as Alt+Home is `\x1b[1;3H` in `crates/mu-cli/tests/client.rs`. A test of a layer keeps the key of its layer.

### D4: The guides name the new keys

The key tables of the client guide and of the first-run guide list the new keys. The note on terminals in the client guide says that a macOS terminal can send Option+Left and Option+Right as word moves, and names Alt+Up, Alt+Down, `leader f n` and `leader f p`. The note on Ctrl+Shift+P changes too: a terminal without the kitty keyboard protocol sends that key as Ctrl+P, which now runs `history-prev`. The example of the layers that binds `alt+n` to `focus-next` stays, because Alt+N has no default. Its line `"ctrl+n" = "none"` goes, because Ctrl+N no longer runs a focus entry.

## Risks / Trade-offs

- [A user who learned Ctrl+N and Ctrl+P presses them and gets the history] → The change note says so. A layer with `"ctrl+n" = "focus-next"` and `"ctrl+p" = "focus-prev"` brings the old keys back.
- [Alt+Left and Alt+Right do not reach mu in the default setup of Ghostty and Terminal.app on macOS] → Alt+Up and Alt+Down, and the leader sequences, still work. The guide says so.
- [The help shows more keys in the row of each focus entry] → Accepted. The row lists each key that runs the entry.

## Requirement map

| Requirement | Decision |
|---|---|
| Keys move the focus | D1, D2 |
| Each world keeps its own scroll position | D3 |
| Alt+Enter sends each line as a command | D3 |
| The sends to a world go in order | D3 |
| A refusal changes only its world | D3 |
| The client takes back the texts that wait when the stream ends | D3 |
| Each world keeps an input history | D3 |
| Each world keeps its own editor | D3 |
| Ctrl+P and Ctrl+N act as Up and Down | D2 |
| The keys of an entry come from the keymaps in use | D1 |
| The keys of an entry show its key sequences | D1 |
| The default sequences of the panes | D1 |
| The keys table binds a key to an entry | D1, D3 |
| The blocks of the screen | D3 |
| A layout can hold several editors | D3 |
| Each front end runs an entry the same way | D3 |
| The built-in styles of the entry view parts | D1 |

## Reuse

- The default bindings follow the bindings of Alt+1 to Alt+9, Alt+Home and Alt+End in `crates/mu-tui/src/keymap.rs`.
- The pty tests send the new keys as the test of Alt+Home in `crates/mu-cli/tests/client.rs` sends its key.
- The test of the defaults follows the tests of the default keymap in `crates/mu-tui/tests/keymap.rs`.

## Invariants

- I1: The default keymap of the panes binds no focus entry to Ctrl+N or Ctrl+P. Enforced: `crates/mu-tui/src/keymap.rs`. Test: `the_focus_keys_are_off_ctrl_n_and_ctrl_p` in `crates/mu-tui/tests/keymap.rs`.
- I2: The part "Default keys" of the client guide lists exactly the default keys. Enforced: `crates/mu-tui/tests/keymap.rs`. Test: `the_guide_lists_every_default_key`.

## Not covered

- What a real terminal sends for Alt and an arrow. No test runs a real terminal, and the facts come from the documentation of each terminal.
- A terminal that sends Alt and an arrow as Esc and then the code of the arrow, in one write. Termina reads Esc and Esc as Esc alone, so mu gets Esc and then the typed text `[D`. Alt+Home behaves the same today. mu reads Alt and an arrow only from the code `CSI 1;3` and the letter of the arrow.
- A terminal that sends Esc and an arrow slowly, as two presses. mu then reads Esc and the arrow apart, so Esc dismisses the alert and the arrow moves the cursor. That holds for each Alt key today.
- The text of the guides. Review alone covers it, because no test reads the prose of a page. The test of I2 reads only the tables of default keys.
