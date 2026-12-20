---
name: command-names
mode: full
status: adopted
recall: done
---
# Exploration: command-names

## Problem

Question: What one set of naming rules do the client commands follow, and what is the new name of each command (issue #691)?

Why: The names mix three meanings of "focus", two words for one part of the screen (pane and block), two word orders, and doubled or empty entries. A player who reads the help or binds a key cannot guess a name from the rules. The change output-groups (#542) adds tab commands and needs the rules first.

If nothing is done: #542 and each later change add names in whichever style the author picks, and the number of names that a rename must carry later grows.

- K1: Key bindings in `[keys]` of a configuration layer store entry names, and 0.1.0 shipped on 2026-12-13, so the rule emdksk4pxe applies to a rename.
- K2: An unknown entry name makes its whole layer bad, and a bad layer is skipped with a notice (client-config spec; engram 0fzj45d1v6). A rename with no path for old names drops every field of that file, not only the binding.
- K3: Docs pages name no issue (rule xd1vy27jtn).
- K4: This change writes no code in this session; it ends at a proposal.

## Parts

- The grammar of a name and the meaning of each word (focus, world, pane, editor).
- The table of each old name and its new name: shared entries in mu-model, terminal entries in mu-tui, the entry names of mu-config.
- The help groups of `enum Group`.
- The path for old names in stored bindings and in typed commands.
- The default keys and leader sequences, which keep their keys and take the new names.
- The specs and docs that name commands.

## Facts

<!-- F1, F2. The source is a path, a command or a link -->

| id | fact | source |
|---|---|---|
| F1 | The shared entries are `focus-1`..`focus-9` (macro), `alert-dismiss`, `focus-next`, `focus-prev`, `focus <world>`, `connect`, `disconnect`, `refresh-player-names`, `send-stop`, `place`, `pane-hide`, `pane-size`, `output`, `quiet`, `pane-next`, `layout-use`, `layout-save`, `layout-list`, `layout-next`, `layout-plan`, `layout-insert`, `layout-delete`, `layout-edit`, `layout-here`. | crates/mu-model/src/commands.rs SHARED_ENTRIES |
| F2 | The terminal entries add Editor (`send`, `send-lines`, `newline`, `join-lines`, `delete-to-line-start`, `undo`, `redo`, `complete`, `complete-next`, `complete-menu`, `ignore`), History (`history-prev`, `history-next`, `history-search`), Scroll (`scroll-page-up`, `scroll-page-down`, `scroll-up`, `scroll-down`, `scroll-top`, `scroll-bottom`, `search`, `quote`), Focus (`editor-next`), Layouts (`arrange`), Arrange (`arrange-save`, `arrange-cancel`, `arrange-pick-1`..`26`, `arrange-above/below/left/right`, `arrange-stack`, `arrange-grow`, `arrange-shrink`, `arrange-hide`, `arrange-add`), Modal (`modal-close`, `modal-up`, `modal-down`, `modal-page-up`, `modal-page-down`, `modal-top`, `modal-bottom`, `modal-run`, `modal-erase`, `search-kinds`, `search-worlds`, `search-older`, `search-newer`, `search-mark`, `search-range`, `search-quote`), Client (`leader`, `help`, `commands`, `quit`, `alert-dismiss`). | crates/mu-tui/src/registry.rs ENTRIES |
| F3 | The help groups are Editor, History, Scroll, Focus, Worlds, Panes, Layouts, Arrange, Modal, Client, in that order. | crates/mu-tui/src/registry.rs enum Group |
| F4 | mu-config holds its own list of every entry name with its key contexts; it must agree with the registry. | crates/mu-config/src/entries.rs ENTRIES |
| F5 | The default keymap binds names in code: arrows and Alt to `focus-next`/`focus-prev`, Esc to `alert-dismiss`, `ignore` for a `none` binding, leader sequences such as `leader f n` = `focus-next`, `leader f e` = `editor-next`, `leader w s` = `send-stop`, `leader p n` = `pane-next`, `leader s q` = `quote`. | crates/mu-tui/src/keymap.rs |
| F6 | `ignore` is the entry that a binding `none` runs; `search-worlds` does nothing. | crates/mu-tui/src/keymap.rs:571; registry.rs |
| F7 | The `mu` verbs follow `mu <noun> <verb>`: `mu layout use/forget/place/hide/size/insert/edit/delete/output/quiet/describe/list/show`, `mu world list/show/match/input/add/import/password/remove/rename`, `mu secret set/list/remove/check`, `mu journal backup/restore`, `mu config show/reload`, plus `client`, `server`, `version`. | `mu <verb> --help` |
| F8 | The change doctor (#690, planned) adds `mu migrate` and an ordered list of configuration migration steps that edit TOML with `toml_edit`; the owner accepted project code for TOML steps as the exception to emdksk4pxe. It ships with no step; output-worlds (#543) adds the first. | openspec/changes/doctor/proposal.md |
| F9 | Command names appear in 25 spec files (most in client-layout, config-store, layout-editing, client-model, command-completion, client-config) and 10 docs pages (most in guides/client.md, guides/layouts.md). | rg over openspec/specs and docs |
| F10 | v0.1.0 is tagged and dated 2026-12-13. | CHANGELOG.md, git tag |
| F12 | The layout model defines a block as a thing that a line places, with an id (tabs, output, editor, statusline), and a pane as the rectangle that holds one block or a stack of blocks. | docs/src/content/docs/decisions/layout-model.md lines 10 and 27 |
| F11 | `layout-here` sets or removes the layout of the world in focus; the verb for the same act is `mu layout use --world` and `mu layout forget`. | commands.rs; `mu layout --help` |

## Assumptions

<!-- A1, A2. The status is open, tested, accepted or broken. The memory is the id of the engram record, or none: <reason> -->

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The step of doctor (#256) can rewrite the values of [keys] and its nested tables in each client layer, one file at a time, and the client-layer check accepts the new names in the same build. | The step cannot carry old bindings, and a player loses every field of a layer file. | tested | Reply of the doctor session 2026-12-20: Step has kind ClientLayer, sees one whole file as DocumentMut with nested tables, checks the new text before it writes. | none: the doctor change and its code hold it |
| A2 | No stored data other than the [keys] tables of client layers holds a command name. Layout files hold pane ids and sentences, not entry names; the word `focus` of `worlds focus` is an argument that is stored as `all_worlds = false`. | A stored name that the step misses breaks a file after the rename. | tested | crates/mu-config/src/entries.rs is the only reader of entry names (EntryName::named); crates/mu-model/src/layouts.rs:29 maps `worlds focus` to `all_worlds`. | none: the facts are in the code |
| A3 | Scripts and docs outside the repository that call old `mu` verbs are few, because 0.1.0 is one week old. | Players' scripts break with no hint. | accepted | Sean, round 2: no compatibility aliases, a breaking change. | none: the proposal and the change note state it |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | The word order of a name | noun, then verb: `<noun>-<verb>[-<detail>]` | operator | yes | yes | yes |
| C2 | The meaning of "focus" | only where the keys go; world changes are world-* | operator | yes | yes | yes |
| C3 | Pane or block | both, with the meanings of the layout model: block-* acts on a block by id (block-place, block-hide, block-size), pane-* acts on a pane (pane-next); the group Panes becomes Blocks. Sean first chose pane, then chose this after O4 | operator | yes | yes | yes |
| C4 | Are the mu verbs in scope | yes | operator | yes | yes | yes |
| C5 | How far the rule goes | every name; the noun is the noun of its help group | operator | yes | yes | yes |
| C6 | The path for old names in stored bindings | one migration step in the list of doctor (#256), no aliases; this change waits on #256 | operator | yes | yes | yes |
| C7 | The rule of the mu verbs | the verb is the client name without the noun that the verb group names (`mu layout block-hide`); no aliases for old verbs; a breaking change | operator | yes | yes | yes |
| C8 | A typed old name | unknown command, as today; no hint table | operator | no | yes | yes |
| C9 | The verb for a change of world | world-switch, world-switch-1..9, world-next, world-prev | operator | yes | yes | yes |
| C10 | arrange-hide next to pane-hide | keep both; every key of arrange mode stays arrange-* | operator | no | yes | yes |
| C11 | Default leader sequences | follow the nouns: leader w n/w p, leader e n, leader e s | operator | no | yes | yes |
| C12 | The full table of old and new names | as drafted in round 3 | operator | yes | yes | yes |
| C13 | A general form for migrations that no database manages | a new issue #692, which this change does not wait on | operator | no | no | yes |
| C14 | The top-level mu verbs (client, server, version, doctor, migrate) | outside the noun-then-verb rule | operator | no | yes | yes |
| C16 | The phrase for the world in play | "the current world" in descriptions, specs and docs; the argument `worlds focus` of `/output-set` and `mu layout output-set --worlds` becomes `worlds current` | operator | no | yes | yes |
| C15 | The bug #637 (typed /focus-1 with no world) | not fixed here; the entry is renamed and the bug stays open | agent | no | no | yes |

## Options

<!-- Two rows or more for each choice with hard: yes. One of them does not take for granted what the others do. depends on holds assumption ids, or none -->

| choice | option | depends on | source |
|---|---|---|---|
| C1 | noun, then verb (chosen) | none | F7 |
| C1 | verb, then noun, as tmux does (select-pane, kill-window) | none | P1 |
| C2 | focus = where the keys go (chosen) | none | issue #691 |
| C2 | focus = the world in play | none | issue #691 |
| C3 | pane only, rewriting the model | none | F1 |
| C3 | block and pane with exact meanings (chosen) | none | F12 |
| C3 | pane in command names only | none | F1 |
| C4 | verbs in scope (chosen) | A3 | F7 |
| C4 | verbs out of scope | none | F7 |
| C5 | every name (chosen) | none | F2 |
| C5 | only names that break the rules | none | F2 |
| C6 | migration step of doctor (chosen) | A1, A2 | F8 |
| C6 | hidden aliases, no migration | A2 | K2 |
| C7 | client name as the verb (chosen) | A3 | F7 |
| C7 | keep short verbs | none | F7 |
| C9 | world-switch (chosen) | none | round 3 |
| C9 | bare world-N | none | round 3 |
| C12 | the drafted table (chosen) | A1 | round 3 |
| C12 | only the renames that the issue lists | none | issue #691 |

## Stored names

<!-- N1, N2. Each thing whose name or key is stored, and what happens for each event. "not supported: <reason>" is an answer -->

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | An entry name in a value of [keys], [keys.modal], [keys.completion] or [keys.arrange] of a client layer | the migration step maps each old name to its new name; a layer in the old form is bad until `mu migrate --apply`, and the notice names the step | not supported: an entry has no place but its name | not supported: two keys can name one entry, and the step rewrites each value | the step maps both old names (for example `ignore`) to one new value (`none`) | the step writes `none` for `ignore` and `search-worlds`, which did nothing |
| N2 | A `mu` verb in a script of the player | no alias: the old verb is a usage error | not supported: not stored by mu | not supported: not stored by mu | not supported: not stored by mu | not supported: not stored by mu |

## Prior art

<!-- P1, P2. The verdict is adopt, wrap, borrow, build or not-searched. A source is an https link that was opened -->

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | One grammar for the command names of a terminal tool | borrow | tmux command names; helix command list | https://man7.org/linux/man-pages/man1/tmux.1.html, https://docs.helix-editor.com/commands.html | tmux uses one rule, verb then noun (select-pane, split-window, kill-window). We take one rule for every name, but noun first, to match `mu <noun> <verb>` and to group names in completion. |
| P2 | A migration of a TOML file that keeps comments | adopt | the change doctor | https://github.com/seanb4t/mu-portal/blob/main/openspec/changes/doctor/proposal.md | doctor (#256) ships the Step form with toml_edit; the owner accepted it as the exception to emdksk4pxe. |

## Walkthrough

1. The player updates mu. `clients/global.toml` holds `"alt+n" = "focus-next"` and `"ctrl+o" = "send-lines"`.
2. `mu client` starts. The layer is in the old form, so the client skips it and shows a notice that ends with `old form, step command-names: run mu migrate --apply`.
3. The player runs `mu migrate`. It lists the step for `clients/global.toml`. `mu migrate --apply` writes `"alt+n" = "world-next"` and `"ctrl+o" = "editor-send-lines"`, keeps the comments, and keeps `global.toml.before-command-names`.
4. The client loads the layer. F1 shows the help with the groups Editor, Completion, History, Scroll, Search, Worlds, Blocks, Layouts, Arrange, Modal, Client. The group Focus is gone.
5. The player types `/world-switch alpha/aria`, then `/block-hide notes`. Typing `/focus-1` gives the notice of an unknown command.
6. A script that runs `mu layout hide bare notes` fails with a usage error. `mu layout block-hide bare notes` works.

## Risks

<!-- R1, R2. The outcome is tested, designed-out or accepted -->

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A player who updates and does not run `mu migrate --apply` loses every field of an old client layer, not only the keys. | accepted | K2; Sean chose no aliases in round 2; the notice names the step and the command. |
| R2 | The rename lands before #256, so no step exists and old layers break with no path. | designed-out | The proposal makes #256 block #691, and the rename and its step land in one build (doctor reply, point 3). |
| R3 | mu-config and the registry disagree on a name. | designed-out | crates/mu-tui/tests/keymap.rs compares ENTRY_NAMES of mu-config with the registry (line 178), and checks that names are unique and kebab (entry_names_are_unique_and_kebab) and that the guide lists each default key. |
| R4 | A script calling an old `mu` verb breaks. | accepted | Sean, round 2: a breaking change with no aliases; the change note says so. |

## Attack

<!-- The session attacks its own record. looked at names the rows and files that you read for the check. found is none, or ids of ## Objections -->

| check | looked at | found |
|---|---|---|
| premise | C3, C6, C7, A1, A2, N1, F8, F12, doctor reply | O1, O4 |
| old-data | N1, R1, K2, walkthrough steps 1-3 | O2 |
| evidence | A1 (doctor reply), A3 and C1-C16 against rounds 1-4, R3 against keymap.rs | none |
| cells | C8, C10, C11, C13, C14, C16 | none |
| undecided | walkthrough, Parts, R1-R4 | O3 |
| unasked | Parts, C7, C16 | none |
| prior-art | P1 (tmux manual: select-pane, split-window, kill-window), P2 | none |
| contradiction | C2 against C16, C6 against C8, C5 against C10 | none |

## Objections

<!-- O1, O2. What the attack found. A point that a builder can settle alone is no objection. against is a row id. The answer is fixed, refuted or accepted. shown is yes or no -->

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C6 | The step maps by name alone, but `search-quote` keeps a different act under a new name while `quote` moves to `search-quote-open`. A step that maps names with no regard to the table could map the old `search-quote` binding to the act of the old `quote`. | fixed | The table gives each old name exactly one new name (search-quote -> search-quote-preview, quote -> search-quote-open), and no new name reuses an old name with another act; the design states this rule and the step test covers both names. | yes |
| O2 | N1 | An old binding of `search-worlds` or `ignore` has no new entry. If the step leaves the value, the layer stays bad after the run. | fixed | The step writes `none` for `ignore` and for `search-worlds` (both do nothing), so the layer loads and the key still does nothing. N1 is corrected to say so. | yes |
| O4 | C3 | The choice of pane took block and pane as one thing, but the layout model gives them different meanings: a stack puts several blocks in one pane, so pane-only names would make pane-next and block commands ambiguous. | fixed | F12; Sean chose to keep both words with the meanings of the model. | yes |
| O3 | C12 | The walkthrough relies on the order of the help groups, and no row decides where Completion and Search go. | fixed | The proposal fixes the order: Editor, Completion, History, Scroll, Search, Worlds, Blocks, Layouts, Arrange, Modal, Client (Panes renamed Blocks after O4); Sean confirmed it in round 5. | yes |

## Not yet specified

- The name of the step in STEPS (proposed: `command-names`), set in the design.
- The exact text of the descriptions that change from block to pane and from the world in focus to the current world: the builder writes them.
