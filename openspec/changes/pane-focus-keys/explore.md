---
name: pane-focus-keys
mode: short
status: adopted
recall: done
---
# Exploration: pane-focus-keys

## Problem

Question: Which default keys of the panes run `focus-next` and `focus-prev`, and what do Ctrl+N and Ctrl+P do in the panes after the move?

Why: In the panes, Ctrl+N and Ctrl+P move the focus between worlds. The plan of the change quote-log binds the same two keys in the search view to `search-newer` and `search-older`. One key then has two meanings. Ctrl+N and Ctrl+P are also the readline keys for the next and the previous line. Issue #667 tracks it.

If nothing is done: Ctrl+N changes the world in the panes and walks the matches in the search view, and the editor does not get the readline meaning of the two keys.

- K1: The format of the client layers does not change, so no migration. A `[keys]` table that binds Ctrl+N or Ctrl+P keeps its effect.
- K2: The keys of the search view in quote-log stay as that plan sets them.
- K3: `leader f n` and `leader f p` stay.
- K4: The guide, the default keymap and the configuration stay in step, held by a test (engram dar7tme9ye).

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | A key of the panes never reaches a modal, so the pane binding of Ctrl+N and Ctrl+P does not change the search view | The history entries run inside the search view | tested | The panes use `[keys]` and a modal uses `[keys.modal]`, two tables. The part Default keys of `docs/src/content/docs/guides/client.md` lists them apart. The quote-log plan binds Ctrl+N and Ctrl+P in the modal key table (`openspec/changes/quote-log/proposal.md` line 40) | none: a fact of the code, not a decision |
| A2 | The editor library does not use Alt+Left, Alt+Right, Alt+Up or Alt+Down, so the new keys shadow no editor key | The editor loses a cursor move | tested | The pinned fork of ratatui-textarea, `src/textarea.rs` at rev 462cce4, binds the arrow keys with no modifier, with Ctrl and with Ctrl+Alt, never with Alt alone | none: a fact of the code, not a decision |
| A3 | `history-prev` and `history-next` behave as readline's Ctrl+P and Ctrl+N: they move the cursor one line, and on the first or the last line they walk the history | Ctrl+P does not move the cursor in a text of several lines | tested | `history_prev` and `history_next` in `crates/mu-tui/src/update.rs` walk the history on the first or the last line. On another line, they move the cursor one line | none: a fact of the code, not a decision |
| A4 | Termina reads the legacy codes `CSI 1;3C` and `CSI 1;3A` as an arrow with Alt, as it reads `CSI 1;3H` as Home with Alt | The pty tests and the terminals that send the legacy code do not reach the focus entries | tested | `crates/mu-cli/tests/client.rs` line 278 sends `\x1b[1;3H` for Alt+Home, and the default Alt+Home runs `scroll-top` | none: a fact of the code, not a decision |
| A5 | A terminal on macOS sends Option+Left and Option+Right as Alt+Left and Alt+Right | Alt+Left and Alt+Right do not reach mu in the default setup of those terminals | broken | Ghostty binds `alt+left=esc:b` and `alt+right=esc:f` by default on macOS (https://github.com/ghostty-org/ghostty/issues/3106, commit 5bb2c62), because Terminal.app does the same. mu then reads Alt+B and Alt+F, and the editor moves one word | none: a fact of a third-party tool |
| A6 | Ghostty on macOS sends Option+Up and Option+Down as Alt+Up and Alt+Down | The second pair fails as the first does | accepted | The default remap of Ghostty on macOS names only `cmd+left`, `cmd+right`, `alt+left` and `alt+right` (https://github.com/ghostty-org/ghostty/issues/3106). No test runs a real terminal. A hand check in Ghostty by the owner is a follow-up of the plan review | none: the operator accepted it in this session |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Which default keys run `focus-prev` and `focus-next` in the panes? | Alt+Left and Alt+Right. Prior art: TinyFugue 5 Esc+Left and Esc+Right, WeeChat Alt+Left and Alt+Right | operator | no | yes | yes |
| C2 | What do Ctrl+N and Ctrl+P do in the panes? | Ctrl+N runs `history-next` and Ctrl+P runs `history-prev`, as Down and Up do | operator | no | yes | yes |
| C3 | Do `leader f n` and `leader f p` stay? | Yes | operator | no | yes | yes |
| C4 | What does the guide say about a terminal that does not send the new keys? | The note on terminals names the keys, says that macOS terminals send Option+Left and Option+Right as word moves, and points to Alt+Up, Alt+Down and `leader f n` and `leader f p` | operator | no | yes | yes |
| C5 | An OpenSpec change or a direct pull request? | An OpenSpec change, because the main spec client-config names Ctrl+N as the default of `focus-next` | operator | no | no | yes |
| C6 | Does the change add a migration of the client layers? | No. The format does not change (K1) | agent | no | no | yes |
| C7 | Does a second pair of keys run the focus entries? | Yes: Alt+Up runs `focus-prev` and Alt+Down runs `focus-next`, as in WeeChat. Ctrl+[ and Ctrl+] were refused because Ctrl+[ is the Esc byte, Alt+[ because it starts every escape code, and the other modifiers because the editor, macOS, kitty or a window manager use them | operator | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | The change stores no name, key or format. The key names `alt+left`, `alt+right`, `alt+up` and `alt+down` exist in the format already |
| adds | no | The keys and the entries exist. The change only moves default bindings |
| hard | no | A default binding changes again in a later release, and a user layer overrides it |
| visible | yes | The owner presses the keys every day |
| breaks | yes | Ctrl+N and Ctrl+P no longer move the focus, so a user who relies on them must learn the new keys |

## Walkthrough

- The user starts `mu client` with the fake worlds `alpha/aria` and `beta/bryn`. The top row shows `[alpha/aria]`.
- The user presses Alt+Right. The top row shows `[beta/bryn]`. Alt+Left goes back to `[alpha/aria]`. Alt+Down and Alt+Up do the same.
- The user types two lines in the pose editor, with Ctrl+J between them, and presses Ctrl+P. The cursor moves to the first line. A second Ctrl+P puts the last sent text in the editor, as Up does.
- The user opens the search view with Ctrl+F. Ctrl+P and Ctrl+N there go to the older and the newer match, as the quote-log plan sets.
- In Ghostty or Terminal.app on macOS with the default setup, Alt+Left moves the cursor one word back and does not change the world. Alt+Up and Ctrl+G f p still change it.
- The help lists `focus-next` as `alt+right, alt+down, ctrl+g f n`.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | Alt+Left and Alt+Right do not reach mu in the default setup of Ghostty and Terminal.app on macOS | designed-out | C7 adds Alt+Up and Alt+Down, and C4 names them in the guide |
| R2 | A user who learned Ctrl+N and Ctrl+P presses them and gets the history | accepted | The operator chose C2. The change note says it, and a user layer can bind `"ctrl+n" = "focus-next"` again (K1) |
| R3 | Each test of mu that presses Ctrl+N or Ctrl+P to change the world breaks | designed-out | The tasks change those tests to the new keys. `crates/mu-tui/tests/app.rs` and `crates/mu-cli/tests/client.rs` hold them |

## Attack

| check | looked at | found |
|---|---|---|
| premise | C1, C7, A2, A5, A6, the default keybinds of Ghostty | O1 |
| old-data | K1, C6, `crates/mu-cli/tests/config_store.rs` | none |
| evidence | A1 to A6, the answers of the operator in this session | none |
| cells | C1 to C7 | none |
| undecided | the walkthrough, R1 to R3 | none |
| unasked | C2, C4, C7 | none |
| prior-art | the key pages of irssi, WeeChat and TinyFugue | none |
| contradiction | C1 and C4 against A5 | O1 |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C1 | The new default keys do not work in the default setup of Ghostty and Terminal.app on macOS, the platform of the owner | fixed | C7: the operator added Alt+Up and Alt+Down as a second pair in this session | yes |

## Not yet specified

None.
