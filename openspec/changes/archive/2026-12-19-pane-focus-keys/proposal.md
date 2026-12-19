# Proposal

## Why

The change is tracked by issue #667.

In the panes, Ctrl+N runs `focus-next` and Ctrl+P runs `focus-prev`. The plan of the change quote-log binds the same two keys in the search view to `search-newer` and `search-older`. The two uses do not clash, because a key of the panes does not reach a modal. But one key then has two meanings. Ctrl+N and Ctrl+P are also the readline keys for the next and the previous line, and in the panes the editor never gets them.

## What Changes

- **BREAKING** for the user of the client: Ctrl+N and Ctrl+P no longer move the focus between worlds.
- `focus-prev` gets the default keys Alt+Left and Alt+Up, and `focus-next` gets Alt+Right and Alt+Down. TinyFugue uses Esc+Left and Esc+Right for the previous and the next world, and WeeChat uses Alt+Left, Alt+Right, Alt+Up and Alt+Down for the previous and the next buffer. mu reads Alt and an arrow from the code that most terminals send for it, `CSI 1;3` and the letter of the arrow. A terminal that sends Esc and then the code of the arrow gives mu Esc and typed text, as for Alt+Home today.
- In the panes, Ctrl+P gets the entry `history-prev` and Ctrl+N gets `history-next`, the entries of Up and Down. That is their readline meaning: they move the cursor one line, and on the first or the last line they walk the history.
- The sequences `leader f n` and `leader f p` stay.
- The client guide and the first-run guide list the new keys. The note on terminals says that a macOS terminal can send Option+Left and Option+Right as word moves, and names Alt+Up, Alt+Down and the leader sequences as the keys that still work.

What you notice:

- Alt+Right and Alt+Down move the focus to the next world, and Alt+Left and Alt+Up to the world before. Both directions wrap around, as before.
- Ctrl+P moves the cursor up one line of the pose editor. On the first line, it puts the next older sent text in the editor, as Up does. Ctrl+N does the same downward, as Down does.
- In the search view, Ctrl+P and Ctrl+N keep the meaning that the change quote-log gives them. Ctrl+P goes to the older side and Ctrl+N to the newer side in both places.
- Ghostty and Terminal.app on macOS send Option+Left and Option+Right as word moves by default. There, Alt+Left and Alt+Right move the cursor one word and do not change the world. Alt+Up, Alt+Down and Ctrl+G f n or f p still change it.
- Ctrl+Alt+Left and Ctrl+Alt+Right keep their meaning in the editor: the start and the end of the line. Alt+N and Alt+P stay without a default binding in the panes.
- The help lists `focus-next` as `alt+right, alt+down, ctrl+g f n`.
- A layer that binds `"ctrl+n" = "focus-next"` and `"ctrl+p" = "focus-prev"` brings the old keys back. The format of the layers does not change, so the change needs no migration, and a layer that binds Ctrl+N or Ctrl+P keeps its effect.
- Untested: no test runs a real terminal. What each terminal sends for the new keys comes from its documentation.

Not in this change:

- The keys of the search view. The change quote-log sets them.
- The keys of a modal, of the completion menu and of arrange mode.
- Ctrl+[ and Ctrl+] as focus keys. Without the kitty keyboard protocol, Ctrl+[ is the Esc byte, so it cannot be a key of its own. Alt+[ starts every escape code.

Where the change differs from the convention of the field: irssi and WeeChat keep Ctrl+N and Ctrl+P for the next and the previous window. mu gives these keys their readline meaning, which bash and Emacs give them.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `terminal-client`: the keys that move the focus become Alt+Left, Alt+Right, Alt+Up and Alt+Down. Ctrl+P and Ctrl+N walk the history as Up and Down do. Each scenario that moves the focus with Ctrl+N or Ctrl+P uses the new keys.
- `client-config`: the scenarios of the keys table name the new default keys.
- `entry-view`: the scenarios of the keys of an entry name the new default keys of `focus-next`.
- `key-sequences`: the scenario "Each default key of an entry still works" names the new default key.
- `client-layout`: the scenarios that move the focus use the new keys.
- `client-commands`: the scenarios that compare a key with a command and with the palette move the focus with Alt+Right.
- `client-theme`: the scenario of the color of a key names `alt+right` in the row of `focus-next`.

## Impact

- `crates/mu-tui/src/keymap.rs`: the default keymap of the panes and its doc comment.
- The tests that press Ctrl+N or Ctrl+P to move the focus: `crates/mu-tui/tests/app.rs`, `crates/mu-cli/tests/client.rs`, and others that the tasks name.
- `docs/src/content/docs/guides/client.md` and `docs/src/content/docs/guides/first-run.md`: the key tables, the example of the layers, and the note on terminals.
- A change note.
- No dependency, no API and no stored format changes.
