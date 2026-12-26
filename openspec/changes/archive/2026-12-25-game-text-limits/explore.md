---
name: game-text-limits
mode: full
status: adopted
recall: done
---
# Exploration: game-text-limits

## Problem

Question: What may the text of a game do on the screen of the terminal client, and what can only the client draw?

Why: Issue #344, the parent of #122, #123, #124, #127, #223 and #836. A game can copy the look of a system line, send invisible characters, make text blink, lose its prompt to a line of another source, and use up the styles of a pane. Each of these came up alone, but they ask the same question.

If nothing is done: A player cannot tell a line of mu from a fake one, a copy can differ from what the screen shows, a prompt goes away for a reason that has nothing to do with the game, and a long session with many colors loses its colors until a restart.

- K1: The journal holds each line as the game sent it (rule emdksk4pxe). A rule of this change acts on the view only.
- K2: A rule lives in the shared client core, unless it is about the terminal. The planned Mac app then gets it too.
- K3: Only the cursor blinks by default (record 06s3w93rj1). A kind of line shows by a leader and a style, and never by an ASCII mark (record pz2tesr503).
- K4: No sent line is treated as a possible password (record zvtgrwe9b3).
- K5: The plan decides nothing for #640, #641, #642, #645 and #646, and closes no door for them.
- K6: Telemetry never records game text.

## Parts

- The status column of an output pane and of the search view (#124, #123)
- The hidden characters that the client core leaves out (#123)
- Blink and its setting (#223)
- The life of the prompt (#122)
- The styles of a pane (#127)
- The rows of a growing editor (#836), which leaves this change

## Facts

| id | fact | source |
|---|---|---|
| F1 | The core gives each line a kind apart from its text: game, echo, system, notice or image. | `LineKind` in `crates/mu-model/src/edge.rs` |
| F2 | The terminal client shows the kind only inside the text and by a style: a leader for a system line and a notice, and `> ` for an echo. | `Look::line` in `crates/mu-tui/src/window.rs`, `echo_rows` in `crates/mu-model/src/text.rs` |
| F3 | `plain` and the map `SCREEN` also feed the rules, the search and the stored search index. A change of them needs a new format of the journal. | `crates/mu-config/src/ansi.rs`, `index_line` in `crates/mu-core/src/journal/file.rs` |
| F4 | A lone direction character has a width of 0. The pane does not draw it with the default widths, but the copy holds it. A tag character joins the grapheme before it, so it reaches the terminal. | a scratch program with `unicode-width` 0.2.3 and `unicode-segmentation` 1.14.0, `draw_text` in `crates/mu-tui/src/pane.rs` |
| F5 | The nine characters U+202A to U+202E and U+2066 to U+2069 are all characters with an explicit class of the bidirectional algorithm. | a scratch program over each code point with `icu_properties` 2.4.0 |
| F6 | Unicode lists three tag sequences for general interchange: the flags of England, Scotland and Wales. | https://unicode.org/Public/emoji/latest/emoji-sequences.txt |
| F7 | SGR 5 and 6 become two flags of `TextStyle`, and the client passes them to the terminal. | `crates/mu-model/src/convert.rs`, `text_style` in `crates/mu-tui/src/theme.rs` |
| F8 | The field `echo` of a client layer goes through the server to the core, and acts on lines that come after a change. | `crates/mu-config/src/layer.rs`, `crates/mu-model/src/configure.rs`, `rows` in `crates/mu-model/src/server.rs` |
| F9 | Each new line of a pane removes its prompt, in the core and again in the terminal client. | `Panes::push` in `crates/mu-model/src/state/lines.rs`, `PaneState::append` in `crates/mu-tui/src/pane.rs` |
| F10 | The style table of a pane has ids of 16 bits and is never freed. A run takes 12 bytes with an id of 16 or of 32 bits. | `LineStore::intern` in `crates/mu-model/src/state/lines.rs`, the scratch program |
| F11 | The search view keeps one empty column at each side of its lines. | `padded` in `crates/mu-tui/src/view.rs` |
| F12 | The window size that the game gets comes from the configuration of the world, not from the width of a pane. | `openspec/specs/telnet-protocol/spec.md`, `crates/mu-core/src/framer.rs` |
| F13 | A pane has at least 10 columns. | `PANE_COLUMNS_MIN` in `crates/mu-config/src/layout/change.rs` |

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | No rule of this change alters stored data | the change needs a migration of the journal | tested | F1, F3 and F8: the filter runs in `mu-model` after the journal, and `plain` stays as it is | none: the code and the design hold it |
| A2 | Game text reaches a client only through `convert` and `clean` of `mu-model` | a character gets past the rule | tested | the uses of `convert`, `clean` and `clean_styled` in `crates/mu-model/src` and `crates/mu-tui/src`; `line` in `state/search.rs` takes `plain` and moves to `convert` in this change | none: the design names each use |
| A3 | A new optional field of a client layer needs no migration | an old configuration does not load | tested | each field of `ClientLayer` has a default, and an absent field stays absent | none: the code holds it |
| A4 | A terminal gives U+258E and U+FFFD one cell | the column pushes the text of the row | accepted | both are East Asian Ambiguous, as the signs of the scroll bar and of the rules between panes that the client draws today | none: the client already depends on it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Is #836 in this change? | No. It gets a small change of its own, because it is about the layout. | operator | no | yes | yes |
| C2 | How does a line show that the client made it? | Each output pane keeps its leftmost column as a status column that game text never fills. The bar `▎` shows there on each row of a system line, a notice and an echo. | operator | no | yes | yes |
| C3 | Which characters does the client treat as hidden? | The nine explicit direction characters, and each tag character outside the flags of England, Scotland and Wales. Joiners, direction marks and other zero-width characters stay. | operator | no | yes | yes |
| C4 | What happens to a hidden character? | The client leaves it out of the text, so the screen, a copy and a quote hold the same text. The status column shows `�` on each row of that line, also for a prompt. | operator | no | yes | yes |
| C5 | What does the client do with blink? | It drops blink by default. The field `game-blink` of a client layer keeps it. | operator | no | yes | yes |
| C6 | Which lines follow a change of `game-blink`? | The lines that come after it, as with `echo`. | operator | no | yes | yes |
| C7 | Where does the setting live, and what is its name? | `game-blink` in the client layers, true or false, default false. | operator | yes | yes | yes |
| C8 | What removes a prompt? | A game line or a new prompt in that pane, the echo of a send of the player in that pane, and a connect or a disconnect of the world. A system line, a notice and an anti-idle line go above it. | operator | no | yes | yes |
| C9 | What happens at the limit of the styles? | There is none. Each chunk of lines holds its own styles, which go away with it. | operator | no | yes | yes |
| C10 | Does the search view have the status column? | Yes, in the empty column at its left, so it loses no column of text. | operator | no | yes | yes |
| C11 | Which theme part is new? | `source-bar`, purple `#c678dd`. It styles the bar and the sign, which are the two glyphs of the status column. The leaders and the `> ` of an echo stay. | operator | no | yes | yes |
| C12 | Which position does a cell of the status column give? | The start of its row. A copy never holds the bar or the sign. | operator | no | yes | yes |
| C13 | Do control characters change? | No. Each still shows as `�` in the text, as today. | agent | no | yes | yes |
| C14 | When is it built? | After the change `pane-scroll` (#829) merged, because both edit the pane and the theme. | operator | no | no | yes |

## Options

| choice | option | depends on | source |
|---|---|---|---|
| C7 | A field in the client layers, next to `echo` | A3 | `crates/mu-config/src/layer.rs` |
| C7 | A field in the configuration of a world, so that one game may blink | none | `openspec/specs/world-config/spec.md` |
| C7 | No setting | none | the first recommendation of this exploration |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | the field `game-blink` in a client layer | a later rename needs a step of `mu doctor`, as `echo_mode` had | a layer file that moves keeps the field | a copied layer holds the same value | the later layer wins, as for `echo` | an absent field means false |
| N2 | the table `source-bar` in `[theme]` | a later rename needs a step of `mu doctor` | a layer file that moves keeps the table | a copied layer holds the same value | each field merges alone, as for each part | an absent table means the built-in style |

## Prior art

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | Keep the marks of a program apart from untrusted content | borrow | terminal application UI spoofing untrusted output looks like program own message | https://textslashplain.com/2017/01/14/the-line-of-death/ | The article gives the rule that content must not reach the area of the program. A column that content never fills is that rule for a pane. |
| P2 | Know which direction characters are risky | borrow | Unicode source code spoofing bidirectional formatting characters | https://www.unicode.org/reports/tr9/ and https://doc.rust-lang.org/rustc/lints/listing/deny-by-default.html | The standard lists the explicit characters, and the lint of rustc names nine of them. |
| P3 | Unicode data for the hidden characters | build | icu_properties BidiClass lookup for a char | https://github.com/unicode-org/icu4x/blob/main/components/properties/README.md | The crate fits and its license is allowed. But the set is two short ranges, and the tag characters have no property of their own. A dependency of the core for two ranges is not worth it. |
| P4 | Which tag sequences are real emoji | borrow | emoji tag sequence RGI list | https://unicode.org/Public/emoji/latest/emoji-sequences.txt | The file lists three. |

## Walkthrough

- The player starts `mu client`. The world `alpha/aria` connects. The row `▎🔌 connected` has a purple bar in the first column. The text of the game starts in the second column.
- The game sends `🔌 connect aria ****`. The row shows the same words, but its status column is empty. So the player sees that the game sent it.
- The game sends `go`, U+202E and `ld`. The row shows `gold`, with `�` in the status column. A copy of the row gives `gold`.
- The game sends `HP: 10>` with no line end. The last row shows it. A notice comes. It goes above the prompt, and the prompt stays.
- The connection drops. The system line of the disconnect shows, and the prompt goes.
- The game sends a line with SGR 5. It keeps its color and does not blink. The player sets `game-blink = true`, and the next such line blinks.
- The player opens the search view. A sent line has the bar in the empty column at the left. A game line that starts with `> ` has none.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A game draws its own `▎` in its first column of text, one column right of the real one | accepted | The operator saw this limit and accepted it |
| R2 | In a pane of several worlds, a game fakes the text `<world>: ` on a wrapped row | accepted | The operator saw this limit and accepted it |
| R3 | Each pane loses one column of text | accepted | The operator chose the column with this cost |
| R4 | A search for `gold` does not find the line with a hidden character, because the server matches the original text | accepted | The operator agreed that the search on the server keeps the original text |
| R5 | A prompt that holds only hidden characters would leave an empty last row | designed-out | The core treats a prompt with no text after the filter as one with no visible text, so the pane does not change |
| R6 | Two changes edit the same files | designed-out | C14 |

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A4, C2, C4, C7, N1, N2, `Panes::push` | O1 |
| old-data | A1, A3, F3, `index_line`, N1 | none |
| evidence | A1 to A4, F4, F5, F10 and the answers of the operator in this session | none |
| cells | C1 to C14, columns hard, notice and shown | none |
| undecided | Walkthrough, Parts, R1 to R6, a prompt in `on_event` | O2 |
| unasked | Problem, C10, C11 and the answer of the operator to each | none |
| prior-art | P1 to P4 and each opened source | none |
| contradiction | C2 against C4, C3 against F4, C8 against R5 | O1 |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C4 | The status column has one cell, so an echo with a hidden character asks for the bar and the sign at the same time. | refuted | C2 asks for the bar on each row of an echo, so the bar shows. A sign then shows only on a line of a game. | no |
| O2 | C8 | A prompt with only hidden characters makes a new last row with no text, which the spec forbids for a prompt with no visible text. | fixed | R5: the core tests the text after the filter | no |

## Not yet specified

None.
