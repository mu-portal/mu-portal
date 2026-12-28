---
name: default-keys-pass
mode: full
status: adopted
recall: done
---
# Exploration: default-keys-pass

## Problem

Question: Which default keys does each entry of the terminal client get, by which rule, and what else makes the first hours with the client easier?

Why: The owner plays on five games each day with this client, in Rex on macOS. Some default keys never reach the client, some entries have no key, and the key of one entry does not help to guess the key of another one. Issue #979 tracks the pass. It takes in #977 (the world-switch keys) and the default keys of #980 (the tab step).

If nothing is done: `alt+1` to `alt+9` and `alt+l` stay keys that a multiplexer takes. No key steps the tabs of a second pane, and no entry steps a tab back. Each later change adds one more key with no rule.

- K1: Each key binding stays configurable through the client layers, `[keys]` and its contexts (engram bwmw38at5g).
- K2: `crates/mu-config/src/default-keys.toml` is the one source of the default keys. `pnpm keys:build` writes the tables of the guide, and `docs:check` compares them. No Rust test does.
- K3: `world-switch-1` to `world-switch-9` move to `leader w 1` to `leader w 9`. `alt+1` to `alt+9` are no default keys (#977, the owner, 2026-12-28). C2 keeps the keys and replaces the nine entries.
- K4: A surface has no mode (`docs/src/content/docs/decisions/surfaces.md`). A key that depends on a state uses only a state that the model has today: the current world, the focus, the scroll keys.
- K5: The leader is the entry `leader-start` and the word `leader`, by default Ctrl+G. A sequence has two to four steps, only `[keys]` takes one, the wait has no time limit, and a wrong key ends the wait and is dropped (engram v7t44jzzvt, #230).
- K6: The help is for reading and runs nothing. Only the list of commands runs an entry (engram vmt5djk6s3).
- K7: The name of an entry is a noun, a verb and an optional detail. No old name stays as an alias, and an old name in a layer needs a step of `mu migrate` (`decisions/command-names.md`).
- K8: No entry uses the bare noun `tab`. An entry for a pane tab starts with `pane-tab-`, and one for a world tab with `world-tab-` (`decisions/surfaces.md`, Consequences).
- K9: An editor bound to a pane (#981) and the keys of the native app (#752) are not parts of this pass.
- K10: A page under `docs/` names no GitHub issue and no commit (rule xd1vy27jtn).
- K11: This exploration only reads. The change starts later, and the owner decides each point.

## Parts

1. The rule for the default keys.
2. The table: each entry, its key today, its proposed key.
3. The keys that a terminal or a multiplexer takes or changes, and what the client does about each.
4. A key binding with an argument.
5. The tab step of #980: its entries, the pane of a step with no name, and its default keys.
6. Ease of use beyond keys.
7. The order of the pull requests.

## Facts

| id | fact | source |
|---|---|---|
| F1 | The registry holds 119 entries, and `ENTRY_NAMES` of `mu-config` holds the same 119 names. By group: Editor 9, Completion 3, History 3, Scroll 7, Search 8, Worlds 15, Blocks 8, Layouts 11, Arrange 41, Modal 9, Client 5 | `crates/mu-tui/src/registry.rs:276-746`, `crates/mu-config/src/entries.rs:161-289`, counted with a script over both files |
| F2 | By key context: 48 entries run in the panes only. `editor-undo` runs in the panes and in arrange mode. `help-toggle` and `commands-toggle` run in the panes and in a modal. `client-quit` runs in each context. 12 entries need an argument, so no key runs them. 10 run in a modal only, 5 in a modal and the completion menu, 40 in arrange mode only | `crates/mu-config/src/entries.rs:112-289` |
| F3 | The file of the default keys binds 139 keys: 65 in `[keys]` (45 single keys, 2 wheel steps, 18 leader sequences), 22 in `[keys.modal]`, 10 in `[keys.completion]`, 42 in `[keys.arrange]` | `crates/mu-config/src/default-keys.toml` |
| F4 | Four entries that a key can run have no default key: `players-refresh`, `tab-send`, `layout-forget`, `quiet-set`. `arrange-pick-22` to `arrange-pick-26` have none either | `default-keys.toml`, `entries.rs` |
| F5 | Nine entries have a leader sequence and no single key: `editor-send-stop`, `search-quote-open`, `world-connect`, `world-disconnect`, `pane-next`, `tab-next`, `layout-list`, `layout-next`, `plan-show` | `default-keys.toml:55-72` |
| F6 | Nine entries have a single key and a leader sequence: `editor-next`, `scroll-top`, `scroll-bottom`, `scroll-next`, `world-next`, `world-prev`, `arrange-start`, `help-toggle`, `commands-toggle` | `default-keys.toml` |
| F7 | 16 keys run another entry in another context. Of the same kind in each context: Esc (dismiss, close, cancel), Enter (send, run), Up and Down, PageUp and PageDown, the wheel, Ctrl+P and Ctrl+N (older, newer). Of another kind: Tab (`completion-accept`, `search-kind-next`, `modal-down`), Ctrl+R (`history-search`, `search-range`), Ctrl+Space (open, close the menu), Alt+Enter and Ctrl+Enter (`editor-send-lines`, `search-quote-preview`) | `default-keys.toml` |
| F8 | A binding names an entry or `none`, and gives no argument. `check_keys` refuses an entry that needs an argument, and a key runs its entry with no argument | `crates/mu-config/src/layer.rs:514-615`, `crates/mu-tui/src/update.rs:499`, `:515`, `:633` |
| F9 | The keymap sees each key first. A key that the keymap does not bind goes to the editor widget, `ratatui-textarea`, which then reads it with its own keys. So the widget takes no key before the keymap. A terminal that sends Option+Left as Esc B gives the client Alt+B, which no default binds, and the widget moves one word back | `crates/mu-tui/src/update.rs:466-536`, the fork of `ratatui-textarea` at commit 462cce4, `src/textarea.rs:286-672` |
| F10 | If the keymap leaves a key, the widget reads it. The widget reads these keys: Ctrl+A, Ctrl+E, Home, End (line start, end). Ctrl+B, Left, Right (one character). Alt+B, Alt+F, Ctrl+Left, Ctrl+Right (one word). Alt+P, Alt+N, Alt+`[`, Alt+`]`, Ctrl+Up, Ctrl+Down (one paragraph). Alt+`<`, Alt+`>` (top, bottom). Ctrl+H, Backspace, Delete. Ctrl+W, Alt+H, Alt+Backspace, Alt+D, Alt+Delete (one word deleted). Ctrl+K (to the end of the line). Ctrl+Y (paste of the cut text), Ctrl+X (cut). Ctrl+V and Alt+V (page). Shift with a move selects. The keymap takes Ctrl+U, Ctrl+J, Ctrl+R, Ctrl+P, Ctrl+N, Ctrl+F, Ctrl+C, Ctrl+D and Ctrl+M before the widget, so their widget meanings do not apply | the same file of the fork, `src/textarea.rs:286-672`, and `default-keys.toml` |
| F11 | A key with modifiers and no entry of its own takes the entry of the same key with no modifier. `history-prev` and `history-next` are the exception | `crates/mu-tui/src/keymap.rs:140-143`, `:496-505` |
| F12 | If the terminal answers the query of the kitty keyboard flags, the client pushes only the flag "disambiguate escape codes" | `crates/mu-tui/src/screen.rs:145-151`, `decisions/input-editor.md` |
| F13 | While a leader sequence waits, the statusline shows each next key with the heading of the group of its entries, or `more` for entries of two groups. Today it reads `leader: w Worlds  e Editor  p Blocks  t Blocks  l more  s more  h help-toggle  c commands-toggle`. At 80 columns the client cut it after `c` | `crates/mu-tui/src/statusline.rs:127-141`, the trial of 2026-12-28 |
| F14 | The specs fix the world keys as requirements: Alt+Right and Alt+Down for the next world, Alt+Left and Alt+Up for the one before, and Alt+1 to Alt+9. More than 40 scenarios of the specs press Alt+Right to change the world | `openspec/specs/terminal-client/spec.md:704`, `:1501`, a search of `openspec/specs` |
| F15 | `tab-next` steps the first pane on the screen with a group. A click on a tab runs the command `TabFront` with the block and the tab, and no entry does. No entry steps a tab back | `crates/mu-model/src/tab_commands.rs:60-91`, `crates/mu-model/src/commands.rs:166-170` |
| F16 | The nine entries `world-switch-N` come from one macro and run `Command::FocusIndex(n)`. `world-switch` takes the name of a world. Each part of a world name starts with a letter, so a number is never a world name | `crates/mu-model/src/commands.rs:66-99`, `crates/mu-config/src/world_name.rs:14-16` |
| F17 | A client layer stores the name of an entry as the value of a binding. An unknown name makes the whole layer bad. The step `command-names` of `mu migrate` wrote the new names one time, from the table `RENAMED_ENTRIES`. The steps today are `command-names` and `output-worlds` | `crates/mu-config/src/entries.rs:291-343`, `crates/mu-server/src/migrate.rs:76`, `decisions/command-names.md` |
| F18 | The decision Surfaces renames `tab-next` and `tab-send` to `pane-tab-next` and `pane-tab-send`. Issue #449 holds that rename, and it is not built | `decisions/surfaces.md:99`, issue #888, part "Open points" |
| F19 | The client keeps one choice that a key changes and that is no focus: the pane that has the scroll keys. `scroll-next`, by default Alt+S, gives them to the next output pane, and the pane tab row of that pane shows its name in reverse | `docs/src/content/docs/guides/client.md:613-619`, the glossary, entry "scroll keys" |
| F20 | The help lists each of the 119 entries as one row, 140 rows with the headings. 35 of them are `arrange-pick-N` and `world-switch-N` | `crates/mu-tui/src/entry_view.rs`, the trial of 2026-12-28 (`1-16/140`) |
| F21 | With no world, the output shows `Type /help-toggle for the commands and the keys.` With a world, no part of the default screen names F1, Ctrl+G or Ctrl+Shift+P. The default statusline is `world`, `state`, `notice` and `idle` | `crates/mu-tui/src/view.rs:1190-1194`, `guides/client.md:318-339` |
| F22 | The notice for a bad name is `unknown command /<name>`. It names no near command and no way to list the commands | `crates/mu-model/src/commands.rs:432`, the trial of 2026-12-28 |
| F23 | `tab-send` shows its argument as optional, and with no text it only warns `/tab-send needs a text, so it sent nothing` | `crates/mu-model/src/commands.rs:171-177`, `crates/mu-model/src/texts.rs:52` |
| F24 | The page of the first day lists Alt+1 to Alt+9, and has no row for F1, Ctrl+G, Ctrl+Shift+P or Tab. It names `/help-toggle` in its text | `docs/src/content/docs/start/client.md` |
| F25 | The script that writes the guide tables prints each value of the file as it is, so a value with a space needs no change of the script | `docs/keys/tables.mjs:27-36` |
| F26 | Rex takes these keys by default: `alt+left` and `alt+right` (the action `pane.send_key`, which sends the word moves), `ctrl+tab` and `ctrl+shift+tab` (next and previous tab), `ctrl+shift+up` and `ctrl+shift+down` (move a tab), and the keys with Cmd. `rex.unbind("alt+left")` gives a key back to the program in the terminal. A setting chooses whether Option sends Alt or types a character. Rex takes no Alt and a digit by default: the configuration of the owner does | https://www.superlogical.com/rex/docs/reference/mac-actions, https://www.superlogical.com/rex/docs/customize/keyboard-shortcuts, https://www.superlogical.com/rex/docs/reference/mac-settings, read on 2026-12-28 |
| F27 | In Rex with the kitty mode on, the client of this worktree received and named each of 25 keys that `rex send-key` sent, among them `alt+,`, `alt+.` (named `alt+period`), `alt+n`, `alt+p`, `alt+pageup`, `ctrl+pageup`, `ctrl+tab`, `alt+shift+left`, `f2` and `ctrl+shift+p`. `rex send-key` goes around the shortcuts of Rex, so the trial shows the code that Rex sends and what the client reads, and not which keys Rex takes | the trial of 2026-12-28: a temporary home, a server with two fake worlds, each key bound to `client-quit`, the name read from the quit hint |
| F28 | WeeChat and irssi agree on Alt+1 to Alt+0 (jump to a buffer by number), Alt+A (jump to the next buffer with activity), Ctrl+P and Ctrl+N (the buffer before, the next one), PageUp and PageDown, Up and Down (history), Tab and Shift+Tab (completion), and the readline keys of the input line. WeeChat also steps buffers with Alt+Left, Alt+Right, Alt+Up and Alt+Down | https://raw.githubusercontent.com/weechat/weechat/main/src/gui/curses/gui-curses-key.c (lines 118-186), https://raw.githubusercontent.com/irssi/irssi/master/src/fe-text/gui-readline.c (lines 1344, 1497-1525), read on 2026-12-28 |
| F29 | TinyFugue steps the worlds with Esc Left and Esc Right, and with Esc `{` and Esc `}`. Esc W goes to the next world with activity. Ctrl+P and Ctrl+N walk the input history. Tab pages forward, and completion is Esc Tab. Esc and a digit is a repeat count. Version 5.0 moved the world step off Esc B and Esc F. If a player presses the old key, it prints a warning one time | https://raw.githubusercontent.com/ingwarsw/tinyfugue/main/lib/tf/kbbind.tf (lines 358-411), a maintained copy of the library of version 5.0, read on 2026-12-28. The research agent read `world-q.tf` and `kb-old.tf` |
| F30 | The clients with windows, Mudlet, MUSHclient, BeipMU and Potato, use Ctrl+Tab and Ctrl+Shift+Tab for the next and the previous world, and Ctrl and a digit for a world by number | the report of the research agent of 2026-12-28, which names each source: `mudlet.cpp` of Mudlet, the documentation of MUSHclient, `Shortcuts.md` of BeipMU, `potato.tcl` of Potato. Not opened by the session |
| F31 | Each surveyed client but one binds a key to a command with an argument, and none ships nine entries for nine places. Two forms exist. An entry with a data field: irssi `/BIND meta-q change_window 16`, tmux `bind 1 { select-window -t:=1 }`, Zellij binds the key `1` to the action `GoToTab 1`, Rex `rex.bind(key, action, args)`. A free command line: WeeChat `BIND("meta-1", "/buffer *1")`, TinyFugue `/bind` | https://raw.githubusercontent.com/irssi/irssi/master/docs/help/in/bind.in (line 29), https://raw.githubusercontent.com/tmux/tmux/master/key-bindings.c (line 407), https://raw.githubusercontent.com/zellij-org/zellij/main/zellij-utils/assets/keybinds/default.kdl, the WeeChat file of F28 (line 177), the Rex page of F26, read on 2026-12-28 |
| F32 | The default preset of Zellij takes, in each mode but the locked one, Ctrl with G, Q, P, N, S, O, T, H and B, and Alt with F, N, I, O, P, H, J, K, L, the four arrows, `=`, `+`, `-`, `[` and `]`. Ctrl+G locks and unlocks. The root table of tmux binds only mouse events by default, and its prefix is Ctrl+B | the Zellij file of F31 (lines 7-8, 233-279), the tmux file of F31 (42 lines with `bind -n`, each a mouse event; line 387), read on 2026-12-28 |

| F33 | On macOS, Option is no Alt key by default in Terminal.app, iTerm2, kitty and Alacritty. Each one has a setting for it. Ghostty treats Option as Alt by default only for the layouts U.S. Standard and U.S. International. In WezTerm the left Option is Alt. The kitty flag does not change this for a letter or a punctuation key, so such a key types a character into the editor | https://support.apple.com/guide/terminal/change-profiles-keyboard-settings-trmlkbrd/mac, https://raw.githubusercontent.com/kovidgoyal/kitty/master/kitty/options/definition.py (line 3685), https://raw.githubusercontent.com/alacritty/alacritty/master/extra/man/alacritty.5.scd (line 193), read on 2026-12-28. The research agent read the sources of iTerm2, Ghostty and WezTerm |
| F34 | Ghostty on macOS binds Alt+Left and Alt+Right to Esc B and Esc F, and the binding does not look at the kitty mode. It binds no Alt+Up and no Alt+Down | https://raw.githubusercontent.com/ghostty-org/ghostty/main/src/config/Config.zig (lines 7469-7496), read on 2026-12-28 |
| F35 | Keys that a terminal takes by default. Ctrl+Tab and Ctrl+Shift+Tab: Terminal.app, iTerm2, Ghostty, kitty, WezTerm and Rex. Alt and a digit: Ghostty on Linux. Alt+Enter: WezTerm. Ctrl+Enter: Ghostty on Linux. Ctrl+PageUp and Ctrl+PageDown: Ghostty on Linux and WezTerm. Shift+PageUp and Shift+PageDown: iTerm2, WezTerm and Ghostty on Linux. Ctrl+Shift+P: Ghostty on Linux, kitty and WezTerm. No terminal of the list takes a function key, PageUp, PageDown, Alt+comma or Alt+period by default | the report of the research agent of 2026-12-28 with a source for each terminal. The session checked the kitty file of F33 (line 4545) and the Rex pages of F26 |
| F36 | tmux drops the request for the kitty flags, and its option `extended-keys` is off by default. So inside tmux the client reads Ctrl+Shift+Z as Ctrl+Z, and Shift+Enter and Ctrl+Enter as Enter. tmux takes only its prefix Ctrl+B by default. Common tmux setups bind Alt and a digit, Alt with H, J, K and L, and Alt with an arrow in the root table | https://raw.githubusercontent.com/tmux/tmux/master/input.c (lines 292, 1620-1642), https://raw.githubusercontent.com/tmux/tmux/master/options-table.c (line 492), read on 2026-12-28. The research agent read the pages of the tmux setups |
| F37 | WezTerm has the kitty keyboard protocol, and it is off by default. So WezTerm has the same limits as F36 for Ctrl+Shift and a letter, Shift+Enter and Ctrl+Enter | https://wezterm.org/config/lua/config/enable_kitty_keyboard.html, opened by the research agent on 2026-12-28 |
| F38 | The preset "unlock first" of Zellij takes only Ctrl+G from the Ctrl keys while it is locked. It still takes each Alt key of F32 | https://raw.githubusercontent.com/zellij-org/zellij/main/zellij-utils/assets/keybinds/unlock-first.kdl (lines 6-10, 220), read on 2026-12-28 |
| F39 | `quiet-set` with no argument shows the quiet streams. `layout-forget` removes the layout of the current world. `players-refresh` with no argument asks the game of the current world for its players | `crates/mu-model/src/commands.rs:115-118`, `:157-160`, `:234-237` |
| F40 | The guide says that Option types a character in Terminal.app, and that Terminal.app and Ghostty send Option+Left and Option+Right as word moves. It names no other terminal, and it does not say how a player gives these keys to the client | `docs/src/content/docs/guides/client.md:1152-1154` |
| F41 | Arrange mode shows a row of its keys that reads the key map. A modal shows only the rows in view in the bottom row of its frame. The search view shows only notes there, such as `searching` and `3 marked`. The statusline shows keys only while a leader sequence waits | `crates/mu-tui/src/arrange_view.rs:402-471`, `crates/mu-tui/src/view.rs:400-409`, `crates/mu-tui/src/search_view.rs:980-995`, `crates/mu-tui/src/statusline.rs:84`, `:128` |

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The name of an entry never holds a space, so the first word of the value of a binding is the entry, and the rest is the argument | The string form of C1 cannot tell the entry from its argument | tested | Each of the 119 names of `ENTRY_NAMES` holds only letters, digits and hyphens (F1). `decisions/command-names.md` fixes the form noun, verb, detail | none: the code and the decision page hold it |
| A2 | A number is never the name of a world, so `world-switch 3` can mean the third place | `world-switch 3` has two meanings | tested | F16: each part of a world name starts with a letter, and the name holds a slash | none: the code holds it |
| A3 | A step of `mu migrate` can write the new names into each client layer, as the step `command-names` did | A layer with an old name stays bad until the player edits it by hand | tested | F17: the step `command-names` rewrote the values of `[keys]` from a table of old and new names | none: the code holds it |
| A4 | The pane that has the scroll keys is the pane whose tabs the player wants to step | The step with no name moves the tabs of a pane that the player does not look at | accepted | The owner chose this pane in C4 on 2026-12-28 | none: C4 is not hard to undo |
| A5 | A terminal that sends Alt sends Alt+comma and Alt+period to the client | The two keys of the tab step do not arrive, and only the leader sequences do | tested | F27: Rex sent both, and the client named them. F35: no terminal of the list binds them by default. F32: Zellij does not take them | none: the record holds it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | How does a key binding give its entry an argument? | The value of a binding is one string: the entry, a space, and the argument, the same text as the command with no slash. Examples: `"leader w 1" = "world-switch 1"`, `"f8" = "pane-tab-next dm"` | operator | yes | yes | yes |
| C2 | Do the nine entries `world-switch-1` to `world-switch-9` stay? | No. `world-switch` takes a world or a place from 1 to 9. The default keys are `leader w 1` to `leader w 9`. A step of `mu migrate` writes `world-switch N` into each layer | operator | yes | yes | yes |
| C3 | Does the rename of `tab-next` and `tab-send` happen in this work? | Yes, in the same step of `mu migrate` as C2. The names are `pane-tab-next` and `pane-tab-send`, and the new entry is `pane-tab-prev` | operator | yes | yes | yes |
| C4 | Which pane does a tab step with no pane name take? | The pane that has the scroll keys, if it has tabs. If it has none, the first pane with tabs | operator | no | yes | yes |
| C5 | Which rule gives an entry its default keys? | Six points. 1: a single key is for an entry that a player runs while typing or many times an hour. 2: an entry whose only keys need Alt, or Ctrl with Shift or Enter, also gets a leader sequence. 3: a sequence is `leader`, the letter of the noun and the letter of the verb, and a digit names a place. The nouns are `w` world, `e` editor, `s` scroll, `f` search, `p` pane, `t` tab and `l` layout, and `h` help and `c` commands have one step. 4: no new default goes on a key that a terminal of F26, F32 or F35 or a common multiplexer setup takes. The Alt arrows of the world step are the one exception. 5: no new default goes on a key that the editor widget reads (F10). A default of today that replaces a key of the widget stays. 6: an entry that changes the setup and runs a few times a year gets no key | operator | no | yes | yes |
| C6 | Which default keys does the tab step get? | `pane-tab-next`: `alt+period` and `leader t n`. `pane-tab-prev`: `alt+,` and `leader t p`. No default uses Ctrl+Tab | operator | no | yes | yes |
| C7 | Does `alt+l` stay a default key of `arrange-start`? | No. `arrange-start` keeps only `leader l a` | operator | no | yes | yes |
| C8 | Which leader sequences change? | New: `leader e l` for `editor-send-lines`, `leader e j` for `editor-join-lines`, `leader e r` for `editor-redo`, `leader w r` for `players-refresh`, `leader f f` for `search-open`. `search-quote-open` moves from `leader s q` to `leader f q`. Each other default of the panes, the modal, the completion menu and arrange mode stays | operator | no | yes | yes |
| C9 | Which ease-of-use points beyond keys go into the pass? | Four groups. 1: the notice for an unknown command names the list of commands and its key, the leader hint labels each first letter with its noun and fits 80 columns, and `tab-send` shows its text as required. 2: the page of the first day gets rows for F1, Ctrl+G and the list of commands, and loses Alt+1 to Alt+9. 3: the help shows `arrange-pick-1` to `arrange-pick-26` as one row. 4: the guide says for each terminal how Option becomes Alt, how a player gives Option+Left and Option+Right back to the client, and which defaults do not arrive in tmux, WezTerm and Zellij | operator | no | yes | yes |
| C10 | How does each place show its main keys? | The place that takes the keys shows its few main keys, read from the key map. A modal shows them at the left of the bottom row of its frame. The statusline gets a field `keys` for the panes, by default `f1 help · ctrl+g keys`, that a player moves or removes like each other field. Arrange mode keeps its row. This replaces a line of the first minutes that goes away after one press. The work is issue #987 and the fourth pull request | operator | no | yes | yes |
| C11 | What happens with an entry that goes to the next world with unseen activity? | It is not in this pass. It is issue #988. This pass gives no other entry the keys `alt+a` and `leader w a` | operator | no | yes | yes |
| C12 | How many pull requests does the work get, and in which order? | Four, in this order. 1: the binding with an argument, `world-switch` by place, the removal of the nine entries, the rename to `pane-tab-next` and `pane-tab-send`, the step of `mu migrate` and `leader w 1` to `leader w 9`. It closes #977. 2: the tab step for a named pane, `pane-tab-prev` and the keys of C6. It closes #980. 3: the key changes of C7 and C8 and the points of C9. It closes #979. 4: the key hints of C10. It closes #987 | operator | no | no | yes |
| C13 | When does the work start? | The proposal can be written now. The code starts after the pull request of #924 is in main | operator | no | no | yes |
| C14 | Which length does this exploration have? | Full, because the work has several parts and stores names | agent | no | no | yes |
| C15 | Which entries can a key run with an argument? | Each entry, with an argument that the entry accepts. A key can so run `pane-tab-send` with a fixed text, which sends that text to a game. No default key does that. The page for TinyFugue players changes to say so | operator | yes | yes | yes |
| C16 | What does a device with an older build of the client do with a layer that holds a new name or an argument? | The older client reads the layer as bad and names the entry that it does not know, until the device gets the new build. The change adds no softer failure. The change note says so | operator | yes | yes | yes |

## Options

| choice | option | depends on | source |
|---|---|---|---|
| C1 | The value of a binding is the entry and its argument in one string, the same text as the command with no slash: `"leader w 1" = "world-switch 1"` | A1 | F31: WeeChat and TinyFugue bind a key to a command line |
| C1 | The value of a binding is a table: `"leader w 1" = { entry = "world-switch", argument = "1" }` | none | F31: irssi, tmux, Zellij and Rex bind a key to an entry with a data field |
| C1 | A binding names only an entry. Each place gets an entry of its own, as `world-switch-3` today, and the tab step gets entries by the place of the pane | none | F8, F16: the code of today |
| C15 | A key runs each entry with an argument that the entry accepts | A1 | F31: WeeChat, irssi, tmux and TinyFugue |
| C15 | A key gives an argument to each entry except one that sends a text to a game | none | `docs/src/content/docs/other-clients/tinyfugue.md`: no key sends a text of your choice today |
| C16 | An older client reads the whole layer as bad until the device gets the new build | none | `crates/mu-tui/src/config.rs:71`, rule emdksk4pxe: no downgrade support |
| C16 | The client skips only the binding that it cannot read and keeps the other bindings of the layer | none | not built. It helps only builds from then on |
| C2 | Remove the nine entries `world-switch-N`. `world-switch` takes a world or a place from 1 to 9. A step of `mu migrate` writes `world-switch N` into the layers | A2, A3 | F16, F17 |
| C2 | Keep the nine entries, and only move their default keys to `leader w 1` to `leader w 9` | none | issue #977 as decided on 2026-12-28 |
| C3 | Rename `tab-next` and `tab-send` to `pane-tab-next` and `pane-tab-send` in the same step of `mu migrate`, and add the new entry as `pane-tab-prev` | A3 | F18: the decision Surfaces |
| C3 | Keep `tab-next` and `tab-send`, add `tab-prev`, and rename the three later with the world tabs | none | F18: issue #449 holds the rename |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The name of an entry as the value of a binding in a client layer: `world-switch-1` to `world-switch-9`, `tab-next`, `tab-send` | A step of `mu migrate` writes the new value. Before the step runs, the layer is bad, and the client says which name it does not know (F17) | not supported: a binding has no place of its own. It moves with the file of its layer | A layer that a player copies from an old backup holds the old names. The step runs again and writes the new names, because it changes only an old name | not supported: the client reads each layer as one table and merges no two files | A player who writes an old name again gets the error for an unknown entry. The table of renamed entries lets the error name the new entry |
| N2 | The name of a pane as the argument of a binding, such as `pane-tab-next dm` | `block-rename` changes the name in the layout, and the binding keeps the old name. The key then shows a notice that names the missing pane. Not supported: the client does not edit a layer | The binding is in a layer and not in a layout. It works in each layout that has a pane with that name | A layout that is copied to another world keeps the names of its panes, so the binding works there too | not supported: two panes do not merge | A pane that the player removes and makes again with the same name works with the binding again, because the binding holds the name |
| N3 | The place of a world as the argument of a binding, such as `world-switch 3` | not supported: a place has no name | If the order of the worlds changes, the place means another world. This is the behavior of `world-switch-3` today | not supported: a place is no object | not supported: a place is no object | not supported: a place is no object |

## Prior art

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | A key binding that gives its command an argument | borrow | key binding syntax command argument in terminal chat clients and multiplexers, default binding of jump to window by number | https://raw.githubusercontent.com/irssi/irssi/master/docs/help/in/bind.in, https://raw.githubusercontent.com/tmux/tmux/master/key-bindings.c, https://raw.githubusercontent.com/weechat/weechat/main/src/gui/curses/gui-curses-key.c | F31: each client has one entry for a place and many bindings with a number. The form is a pattern. The parser of the layers is our code |
| P2 | Default keys of a client for many worlds or buffers | borrow | default key bindings of terminal chat and MUD clients for next buffer, buffer by number, buffer with activity | https://raw.githubusercontent.com/weechat/weechat/main/src/gui/curses/gui-curses-key.c, https://raw.githubusercontent.com/irssi/irssi/master/src/fe-text/gui-readline.c, https://raw.githubusercontent.com/ingwarsw/tinyfugue/main/lib/tf/kbbind.tf | F28, F29: the habits of the field. The keys of the world step agree with WeeChat. The clients do not agree on Ctrl+P and Ctrl+N |
| P3 | The form and the hint of a sequence after a prefix key | borrow | prefix key group letter action letter hint of next keys in multiplexers and editors | https://raw.githubusercontent.com/zellij-org/zellij/main/zellij-utils/assets/keybinds/unlock-first.kdl, https://raw.githubusercontent.com/tmux/tmux/master/key-bindings.c | Zellij "unlock first" is prefix, group letter, action letter, with the same prefix Ctrl+G. tmux keeps a text for each key. The client has the sequences already (K5), so only the rule for the letters and the label of a group are new |

## Walkthrough

1. The owner starts the client in Rex with five worlds and a layout with the panes `main`, `chat` and `dm`.
2. The owner presses Ctrl+G. The statusline shows `leader: w world  e editor  s scroll  f search  p pane  t tab  l layout  h help  c commands`.
3. The owner presses W. The statusline shows `leader w: n next  p prev  1-9 place  c connect  d disconnect  r players`.
4. The owner presses 3. The third world of the top row becomes the current world. Alt+3 still goes to the tab of Rex.
5. The owner presses Alt+S until the pane `dm` has the scroll keys. The pane tab row of `dm` shows its name in reverse.
6. The owner presses Alt+period. The next tab of `dm` comes to the front. Alt+comma, the key `alt+,`, shows the tab before.
7. The owner writes `"f8" = "pane-tab-next chat"` into `[keys]` of a layer. This key steps the tabs of `chat` from each place.
8. The owner presses F1. The help shows one row for `world-switch` and no row for `world-switch-1`.
9. The owner types `/nosuch`. The notice names the list of commands and its key.
10. The owner opens the search view. The bottom row of its frame shows `enter older · tab kinds · ctrl+t mark · alt+enter quote · esc close` at the left. The statusline of the panes shows `f1 help · ctrl+g keys` in its field `keys`.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | After the change, a layer that names `world-switch-3` or `tab-next` is bad, and its other bindings do not load | designed-out | N1, A3: the step of `mu migrate` writes the new names, and the client names the unknown entry until the step runs |
| R2 | Another agent edits the TUI at many places for another change, and this change edits `update.rs`, the registry and the shared commands too | designed-out | C13: the code starts after that change is in main |
| R3 | In a terminal where Option is no Alt key, Alt+period types a character into the editor | designed-out | F33, and the rule: each entry with an Alt key also has a leader sequence |
| R4 | The specs fix Alt+1 to Alt+9 as a requirement | designed-out | F14: the change holds a delta spec for that requirement. The keys of the world step do not change, so their scenarios stay |

## Attack

| check | looked at | found |
|---|---|---|
| premise | C1 to C4 with their options, A1 to A5, N1 to N3, `crates/mu-config/src/layer.rs:547-615`, `crates/mu-tui/src/config.rs:71`, `docs/src/content/docs/other-clients/tinyfugue.md` | O1, O4 |
| old-data | N1, R1, A3, F17, the layers of a device with an older build | O4 |
| evidence | A1 to A5 with F1, F16, F17, F27, F32 and F35. Each row C1 to C16 against the answers of the owner in the five rounds of this conversation | none |
| cells | The cells `hard` and `notice` of C1 to C16. C4 to C13 change no stored data, so a later change undoes them | none |
| undecided | The ten steps of the walkthrough, the seven parts, R1 to R4, `## Not yet specified` | none |
| unasked | The seven parts against the question of the problem and issue #979. The key hints and the activity jump came from the owner or went to issues #987 and #988 | none |
| prior-art | P1 to P3 with the files that the session opened: the irssi, tmux, WeeChat, TinyFugue and Zellij sources of F28, F29, F31, F32 and F38 | none |
| contradiction | K3 against C2, C5 against F10 and the table of the defaults, C6 against the grammar of `crates/mu-config/src/key.rs`, the sequences of C8 against the sequences of today | O2, O3 |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C1 | The string form lets a key run each entry with an argument, also `pane-tab-send` with a fixed text. The check of the layers refuses a key for the 12 entries that need an argument today (F8), and the page for TinyFugue players says that no key sends a text. A builder who follows C1 builds this, and no row decided it | accepted | The owner chose "every command" in C15 on 2026-12-28 | yes |
| O2 | C6 | The record named the keys `alt+comma` and `alt+shift+period`. The grammar of the keys has the name `period` and no name `comma`: the file of the defaults writes `","`. A key with Shift and a punctuation sign was not in the trial | fixed | C6 and the walkthrough now write `alt+,`, and the examples of C1 use `f8`. F27: the client named `alt+,` and `alt+period` | no |
| O3 | C5 | Point 5 of the rule said that no default goes on a key that the editor widget reads. The defaults of today put entries on Ctrl+U, Ctrl+J, Ctrl+R, Ctrl+P, Ctrl+N and Ctrl+F, which the widget reads (F10) | fixed | C5 now says that no new default goes on such a key, and that the defaults of today stay. The round asked the owner with the words "no new default" | no |
| O4 | C2 | The client checks the bindings of a layer, and the server does not (`crates/mu-tui/src/config.rs:71`). A device with an older build of the client reads a layer with `world-switch 1` or `pane-tab-next` as bad, and no binding of that layer loads there | accepted | The owner accepted it in C16 on 2026-12-28. Rule emdksk4pxe: no downgrade support | yes |

## Not yet specified

- The form of the leader hint for the nine sequences `leader w 1` to `leader w 9`, such as `1-9 place`.
- The list of the main keys of each modal for C10, and what a frame shows that is too narrow for them.
- The error for a binding that gives an argument to an entry that takes none.
- How the help and the list of commands show a key that carries an argument.
