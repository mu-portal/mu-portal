# Design

## Context

See proposal.md, Why. `explore.md` holds the facts F1 to F13 and the choices C1 to C14 of the owner.

- `mu-model` turns the text of an event into a line. `convert` in `crates/mu-model/src/convert.rs` takes the SGR codes out of a line of a game. `clean` and `clean_styled` in `crates/mu-model/src/text.rs` replace the control characters.
- `Panes::push` in `crates/mu-model/src/state/lines.rs` adds a line to a pane, and it removes the unfinished line for each kind of line. `PaneState::append` in `crates/mu-tui/src/pane.rs` does the same again on the side of the client.
- `Look::line` in `crates/mu-tui/src/window.rs` adds the leader and the style of the theme. So the source of a line shows only in its text and in its colors, and a game can send both.
- The function `plain` and the map `SCREEN` in `crates/mu-config/src/ansi.rs` also feed the rules, the search and the stored search index.

## Goals / Non-Goals

**Goals:**

- Each rule about the text lives in `mu-model`, so the planned Mac app gets it with no work.
- The terminal client holds only what is about the terminal: the column, its two glyphs and its style.

**Non-Goals:**

- No change of the journal, of `plain`, of `SCREEN` or of the search on the server.
- No rule for pictures or links that a game sends in another way.

## Decisions

### D1: One function in the core leaves the hidden characters out

A new module `crates/mu-model/src/hidden.rs` holds the rule on a whole text. It needs the whole text, because a tag character stays only inside one of three sequences after U+1F3F4. The rule is two ranges of direction characters (U+202A to U+202E, U+2066 to U+2069), one range of tag characters (U+E0000 to U+E007F) and three sequences (the flags of England, Scotland and Wales). `convert` applies it to its result, after it removed the escape sequences. `clean` and `clean_styled` apply it too, so a notice, a label of a tab and an echo follow the same rule. One helper in `crates/mu-model/src/text.rs` moves the ends of the runs. It takes the new length of each character, which is 0 for a character that goes. It comes out of `clean_styled`, which moves the ends in its own body today. The rule for hidden characters and the map of the control characters both use it, so no second copy exists. A run that then holds no character goes.

The rule gives the same text when it runs a second time, because a kept flag stays whole and nothing else of the two sets stays. A text with none of the characters takes no copy.

Alternatives:

- Change `SCREEN` or `plain`. The stored search index holds the text of `plain`, so that needs a new format of the journal (explore.md, F3). A rule of a player would also no longer match the text that the game sent.
- Take the set from `icu_properties`. The crate fits, and Unicode has a property for the tag sequences, `RGI_Emoji_Tag_Sequence`. But the set is three short ranges and three sequences, so a dependency of the core is not worth it. The prior art P3 of explore.md says that no property exists, which is wrong. The decision stays the same.
- Show U+FFFD in the text. The owner refused it (explore.md, C4).

### D2: A flag on the text says that a character was left out

`StyledText`, `Line` and `FoundLine` in `crates/mu-model/src/edge.rs` get the field `left_out`. D1 sets it. `Panes::push` keeps it only for the kind `Game`, so a line of the system, a notice, an echo and an image line always say no. The store keeps it in the record of the line.

An image line is the exception to D1. The server gives a picture only for a URL that the event names, so the core must send that URL as it came. `Panes::push` replaces only the control characters of an image line, as today, with the helper of D1 and the control map alone. The client then shows and copies `clean` of the URL, as `Look::line` does today.

### D3: The core drops blink when it writes a run

`convert` gets the setting as an argument. It still follows SGR 5, 6 and 25 in the style that a world carries from line to line. It leaves the two blink fields out of the style of a run while the setting is off. So a change of the setting acts on the next line, also if the game turned blink on before the change.

`State` in `crates/mu-model/src/state.rs` holds the setting next to `echo`, and `apply` in `crates/mu-model/src/configure.rs` takes it from the reply of the server. A line in a pane keeps its runs.

Alternative: ignore SGR 5 and 6 while the setting is off. Then a line after a change to `true` does not blink until the game sends the code again, and blink stays on after a change to `false`.

### D4: The setting takes the path of the field echo

`game-blink` is a field of `ClientLayer` in `crates/mu-config/src/layer.rs`, with an entry in `FIELD_PATHS` and the default `false`. The server puts it into a new field `game_blink` of `GetClientConfigResponse`, with the next free number at the time of the work. `mu config show` prints it. A new client with an old server reads the default of the protocol, which is `false`. An old client does not read the field.

The setting is in a client layer and not in the configuration of a world, because it is about what a person wants to see on a device (explore.md, C7).

### D5: The core decides what ends an unfinished line

A method of `LineKind` says whether a line of that kind ends the unfinished line. The kinds `Game`, `Image` and `Echo(Player)` do. The kinds `System`, `Notice` and `Echo(System)` do not. A line of a script has the kind `Game` today, so it does. `Panes::push` asks this method.

A connect and a disconnect are lines of the system. So `on_event` in `crates/mu-model/src/server.rs` removes the unfinished line of each pane of that world, and marks each pane that had one. `flush` in `crates/mu-model/src/outbox.rs` already puts a marked pane after the lines of the same step, so a client reads the pane as it is.

`NewLines` gets the field `ends_unfinished`. When a line joins a change that waits, the change says yes if one of its lines does. `PaneState::append` in `crates/mu-tui/src/pane.rs` removes its copy of the unfinished line only then. `PaneState::push_line`, which adds one line to a pane with no source, asks the method of `LineKind`. So the rule is in one place, and a client needs no list of kinds. A prompt always comes as a marked pane after the lines, so no change holds lines from before and after a prompt.

The prompt branch of `on_event` converts the text first. It calls `has_visible_text` of `crates/mu-config/src/ansi.rs` on the converted text. If that text has no visible character, the prompt changes no pane. `can_be_news` calls the same function on the same converted text, so such a prompt gives no unseen mark.

Alternative: each client reads the kinds of the new lines. The rule would then exist two times, and the Mac app would need a third copy.

### D6: Each chunk of lines holds its own styles

The table of styles moves from the store of a pane into the chunk of 4096 lines, in `crates/mu-model/src/state/lines.rs`. The id of a style becomes 32 bits wide, and a run stays at 12 bytes (explore.md, F10). The store keeps one map from a style to its id, for the newest chunk only, and clears it when a new chunk starts. `push` starts the new chunk before it asks for the ids of the styles of its line. Today it asks first, and the first line of a chunk would then hold ids of the chunk before it. A chunk that goes away takes its styles with it. So the memory for styles follows the lines that the pane holds.

A style that many chunks use is there once for each chunk. A pane has at most 26 chunks, so this costs little.

Alternatives:

- A larger id with one table for each pane. The table then grows for as long as the client runs.
- One table with a count of the uses. It needs work for each dropped line, and the chunk already gives the right time to free.

### D7: The view draws the status column next to the text area

`draw_output` in `crates/mu-tui/src/view.rs` splits the first column off the area of the pane, and gives the rest to `OutputPane`. So the wrap, the scroll bar, the picture and the unfinished line keep their code. The hint of a client with no world keeps the full width, because it is no line.

`Look::line` gives each line its status: the source bar for the kinds `System`, `Notice` and `Echo`, the sign for a line that says `left_out`, or none. The kind decides first, so a line never needs both. `PaneState` gives the status of each row of its last render, and the view draws one glyph for each of these rows with the style of `source-bar`. The row of an unfinished line can have the sign, but no source bar.

`PaneState::position` takes the column directly left of the text area as the first cell of the text area. So a press and a drag need no change in `crates/mu-tui/src/update.rs`. The row of an unfinished line gives no position, as today. The glyphs are never in the text of a line, so a copy cannot hold them.

U+258E and U+FFFD are East Asian Ambiguous, so the startup probe can give them two cells. The view sets the glyph on its one cell with `set_char`, as `draw_rules` sets the rules between the panes. It does not use `draw_text`, which puts U+FFFD in place of a character that is wider than its room. The source bar would then look like the sign. A terminal that draws the glyph two cells wide shows the text of that row one cell further right, because the backend writes neighbouring cells with no cursor move. The owner accepted this shift (explore.md, A4).

The column moves the emoji of a system line to the second and the third column, where the frame of a modal can start. The terminal then draws no left border. So `clear` in `crates/mu-tui/src/view.rs` also removes a wide character that ends in the first column of a modal. The cell where it starts keeps its style, because it is outside the modal.

Alternatives:

- Put the source bar into the text, as a leader. A game can send the same text, and a wrapped row shows no leader.
- Trust the leader alone and remove its glyph from game text. A game can use another glyph that looks the same.

### D8: The search view draws the same column in its padding

`draw_found` in `crates/mu-tui/src/view.rs` leaves one empty column at the left of the lines. It draws the status there with the same function as D7. The status comes from `sent` and `left_out` of `FoundLine`. The styles of a marked and of a selected row cover the whole row today, so they also add to this cell.

`line` in `crates/mu-model/src/state/search.rs` takes the text and the runs of a game line from one call of `convert`. Today it takes the text from `plain`. The search for the matched characters runs on that text, because `matched` counts its graphemes. A sent line splits at each line break of its world first, because a line break can hold a character that the later steps change. Each part still goes through `plain`, which removes its escape codes. Then the rule for hidden characters runs on the part, and a line feed joins the parts. The echo of a sent line and the text for the input history split first too. A quote takes the text of `FoundLine`, so it needs no change.

### D9: No telemetry

The change adds no entry point and no exit point, so it adds no span. The code runs for each line on a hot path of the client. A count of the lines with a hidden character would serve no question that an operator asks today. No log line names the text or the hidden character.

### D10: The change claims support for no standard

The change takes two lists from Unicode, and each has a test for its members.

| Source | What the change takes | Test |
|---|---|---|
| UAX #9, the explicit directional embeddings, overrides and isolates and their two ends | the nine characters U+202A LRE, U+202B RLE, U+202C PDF, U+202D LRO, U+202E RLO, U+2066 LRI, U+2067 RLI, U+2068 FSI and U+2069 PDI | `each_direction_character_goes` |
| UTS #51, the emoji tag sequences for general interchange | the three flags, each U+1F3F4, then the tag characters of `gbeng` (England), `gbsct` (Scotland) or `gbwls` (Wales), then U+E007F | `the_three_flags_stay` |

It does not claim the bidirectional algorithm, the advice of UTS #55 on source code, the check for characters that look alike of UTS #39, or the blink rates of ECMA-48.

## Risks / Trade-offs

- [A game draws `▎` in its first column of text] → Accepted (explore.md, R1). It is one column to the right of the real one, and the guide says so.
- [A game writes a false `world: ` on a wrapped row of a shared pane] → Accepted (explore.md, R2). The guide says so.
- [A terminal draws `▎` two cells wide, so the last letter of a full row can reach the next pane] → Accepted (explore.md, A4). The rules between the panes have the same limit there.
- [A search for `gold` does not find a line with a hidden character inside that word] → Accepted (explore.md, R4). The server matches the text that the game sent. A search for another word of the line finds it.
- [Unicode adds a fourth flag] → The client then shows the black flag alone, and the sign. The fix is one more sequence in D1.
- [A new kind of line has no rule in D5 or D7] → Both use a `match` with no default arm, so the compiler asks for the answer.
- [Many tests of the screen move by one column] → They change in the same task as the column. The rows of the snapshots show nothing else that is new.
- [`pane-scroll` edits the same files] → This change starts after it merged (explore.md, C14).

## Migration Plan

The change alters no stored data. The journal holds each line as the game sent it, and the stored search index stays as it is. The new field of a client layer is optional, so an old layer stays valid. An older `mu` refuses a layer with `game-blink`, as it refuses each unknown field. It also refuses a layer with the table `[theme.source-bar]`, as it refuses each unknown part. A rollback thus needs the removal of both from each client layer.

## Requirement map

| Requirement | Decision |
|---|---|
| The core leaves hidden characters out of a line | D1, D8, D10 |
| A line says that hidden characters were left out | D2 |
| A picture keeps the URL that the event names | D2 |
| A prompt of only hidden characters changes nothing | D5 |
| What ends an unfinished line | D5 |
| A change with lines says if it ends the unfinished line | D5 |
| The core gives blink only with the setting | D3 |
| A pane has no limit of styles | D6 |
| The newest page holds the unfinished line | D5 |
| A line has a kind and no part of the theme | D3 |
| Each output pane has a status column | D7 |
| The source bar marks each line that the game did not send | D7 |
| A sign marks a line with a hidden character | D2, D7 |
| A cell of the status column maps to the start of its row | D7 |
| The pane shows one unfinished line | D5 |
| Lines show their source | D7 |
| An unfinished line shows once | D5 |
| The client measures character widths at startup | D7 |
| The search view has a status column | D8 |
| The status column has a style | D7 |
| The field game-blink sets the blink of game text | D3, D4 |
| The fields of a client layer | D4 |

## Reuse

- `crates/mu-model/src/hidden.rs` (new) uses the helper for the ends of the runs that comes out of `clean_styled` in `crates/mu-model/src/text.rs`.
- The field `game-blink` follows the field `echo` in `crates/mu-config/src/layer.rs`, `crates/mu-server/src/store.rs`, `crates/mu-server/src/service.rs`, `crates/mu-cli/src/config_verb.rs` and `crates/mu-model/src/configure.rs`. As a boolean it follows `seen.terminal-focus` in the same files.
- The removal of the unfinished lines of a world follows `clear_where` of `crates/mu-model/src/state/lines.rs`, which gives the ids of the panes that changed.
- The part `source-bar` follows `modal-marked` in `crates/mu-config/src/theme.rs`.
- The glyphs of the status column follow `draw_rules` of `crates/mu-tui/src/view.rs`, which sets one character on one cell.
- `crates/mu-model/tests/hidden.rs` (new) and `crates/mu-model/tests/unfinished.rs` (new) use the rig of `crates/mu-model/tests/support/mod.rs`.
- `crates/mu-tui/tests/status_column.rs` (new) uses the helpers of `crates/mu-tui/tests/support/mod.rs`.

## Invariants

- I1: No text of a line, of an unfinished line or of a line of a search holds a hidden character, except the URL of an image line. Enforced: `crates/mu-model/src/hidden.rs`. Test: the property test `no_text_holds_a_hidden_character` in `crates/mu-model/tests/hidden.rs`.
- I2: The rule for hidden characters gives the same text and the same runs when it runs again. Enforced: `crates/mu-model/src/hidden.rs`. Test: the property test `the_rule_runs_two_times` in `crates/mu-model/src/hidden.rs`.
- I3: Each run starts and ends at a character of its text, and holds at least one. Enforced: `crates/mu-model/src/hidden.rs`. Test: the property test `the_runs_stay_on_their_characters` in `crates/mu-model/src/hidden.rs`.
- I4: No text of a game reaches the status column of an output pane. Enforced: `crates/mu-tui/src/view.rs`. Test: the property test `a_game_line_leaves_the_status_column_alone` in `crates/mu-tui/tests/status_column.rs`.
- I5: A client that follows the changes holds the same unfinished line as the core. Enforced: `crates/mu-model/src/outbox.rs`. Test: the property test `a_snapshot_and_the_later_changes_give_the_state` in `crates/mu-model/tests/changes.rs`, whose client then follows `ends_unfinished`, and `a_login_while_a_prompt_shows` in `crates/mu-tui/tests/app.rs` for the terminal client.
- I6: With `game-blink` off, no style of a line holds blink. Enforced: `crates/mu-model/src/convert.rs`. Test: `blink_is_off` in `crates/mu-model/tests/lines.rs`.
- I7: A line keeps its styles for as long as the pane holds it. Enforced: `crates/mu-model/src/state/lines.rs`. Test: `the_styles_of_a_line_stay_after_a_freed_chunk`, `the_first_line_of_a_chunk_has_its_styles` and `more_than_65536_styles_in_one_chunk` in `crates/mu-model/src/state/lines/tests.rs`.
- I8: The journal, the rules, the search on the server and its stored index read the text as the game sent it. Enforced: `crates/mu-config/src/ansi.rs`, where this change edits only comments. Test: none: no code changes there, and the tests of `plain` and of the index stay as they are.

## Not covered

- A character that looks like another one, such as a Cyrillic letter in a Latin name. A game with players of many languages needs these letters.
- The zero-width characters and the marks U+200E, U+200F and U+061C. Arabic, Hebrew, Persian and emoji need them. A game can still put them into a word, and a copy holds them.
- The order of a row in a script that goes from right to left. The terminal decides it.
- A line of a script has no source bar, because the player chose the script and the client cannot tell its line from a line of the game by the kind.
- A search on the server for a text with a hidden character inside it, or for the text that shows. The view can then mark characters in a line that a find does not stop at.
- The names of players that the server learned from a line. They come from `plain` as today, so a name with a hidden character stays as the game sent it.
- A prompt whose finished line goes to another pane by a rule. The prompt stays until the next line of the game in its own pane, as today.
- A client that loses its server. The prompt stays, because the client does not know the state of the game.
- A client before its first configuration. It holds the default, so a line of that time does not blink, as the field `echo` also has its default then.
- A chunk with more than 4294967295 different styles. A new style then gets the default style. Such a chunk does not fit into memory.
- A pane of one column. It has no room for text, and the layout gives an output at least 10 columns.
