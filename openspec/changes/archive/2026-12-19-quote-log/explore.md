---
name: quote-log
mode: full
status: adopted
recall: done
---
# Exploration: quote-log

## Problem

Question: How does a player select several past lines of a world and send them back to the game, with a wait between the sends, so that a later change (#142) can send a file or a typed block through the same paced send?

Why: A scene pauses and starts again on a later day. The player who runs it reposts its last part, 5 to 20 poses, so that each player has the context. Today the player copies the text out of the terminal and pastes it line by line. Issue #504 asks for this, and it is the first open item of the Phase 2 plan (#549).

If nothing is done: The player keeps the copy and paste by hand. #142 has no paced send to build on, so it builds its own.

- K1: The search view of the change `search` is the base. The change builds no second view of past lines.
- K2: The terminal client and the later Mac app use one interface of `mu-model`. The scroll position, the selection and the typed text stay in each client. The rules of what a selection sends, and the paced send, are in the core.
- K3: The change builds the paced send as a part that #142 calls with other input. It builds neither the file input nor the typed block of #142.
- K4: A line that the player sent is never treated as a possible password (engram zvtgrwe9b3). The change adds no mask and no filter for it.
- K5: From 0.1.0, each change to the format of stored data ships a migration (rule emdksk4pxe).
- K6: #296 will give each API call a scope. A send is `play`. A new or changed call must be easy to place in that table.
- K7: Pages under `docs/` name no issue, pull request or commit (rule xd1vy27jtn).
- K8: Reuse an existing library, pattern or part of the project before a new one (rule 5rk42v8qs1).

## Parts

- The IC filter of the search: a fourth kind of line, and the exclude patterns of a world, on the server.
- The search view as one screen: the lines of one world in full text, a search text that finds and marks, and no list.
- The marks on that screen: one row and a range.
- The review step: the marked lines in order, the prefix, and the key that sends.
- The rules that turn marked lines into sends: plain text, escape, groups under a size limit, the prefix.
- The paced send in the core: one send after the other, the wait, the typed lines that wait, the early end, the progress.
- The world settings of a quote, and how the server gives them to a client.
- The built-in values of the game types, after a check of each fact.

## Facts

| id | fact | source |
|---|---|---|
| F1 | The search view has a list (one row for each line, cut with `…`, newest at the bottom, 100 lines for each load and at most 1000) and a view of the lines around one line (full text with wrap, journal order, both kinds, at most 1000 lines). With an empty search text the list shows the newest lines of the scope. | openspec/specs/search-view/spec.md |
| F2 | In the list, Tab runs `search-kinds` (all lines, game lines, sent lines) and Ctrl+A runs `search-worlds`. In the view of the lines around a line, typed text and `modal-run` do nothing. When the focus moves or the server gives a new journal, the view closes. | openspec/specs/search-view/spec.md |
| F3 | `SearchLines` is a unary call that changes nothing. Its reply holds events of the journal with each field that `Subscribe` gives, so each line has its streams. A call examines at most 20,000 rows and gives at most 200 lines. | openspec/specs/line-search/spec.md, crates/mu-proto/proto/mu/v1/portal.proto |
| F4 | Line rules run only on lines from the game. Each other event has the one stream `main`. The built-in types give streams only to pages (`pages`) and channel lines (`chan-<name>`). A line keeps the streams of its arrival, so a new rule does not change the lines that are in the journal. | openspec/specs/line-rules/spec.md, crates/mu-core/src/world/types/tinymux.toml |
| F5 | The server has no rate limit for a `Send` of a client. The limit of 20 for each second covers only the commands and the log lines of a script. | crates/mu-core/src/session.rs, crates/mu-core/src/script.rs |
| F6 | `Send` takes one text for one world. It replaces each LF with the `line_break` of the world. If the world has none, it refuses a text with LF. It refuses CR, an unknown world and a world that is not connected. A hook can refuse or drop the text. The journal records the sent text as an `input` event of the player. | openspec/specs/world-sessions/spec.md, crates/mu-core/src/session.rs |
| F7 | The client queue `Sends` holds the sends of a world in order. The first one is with the server, and the next goes after its answer. A refusal gives the texts back: one for the editor, the others for the history. A call with no answer in 30 s counts as refused. | crates/mu-client/src/sends.rs, crates/mu-model/src/server.rs, openspec/specs/terminal-client/spec.md |
| F8 | The core has a timer pattern: the effect `RetryConfig { after }` makes the runtime sleep and then give the input `RetryConfig`. | crates/mu-model/src/input.rs, crates/mu-model/src/calls.rs |
| F9 | The world configuration has layers (type chain, global, game, character). `names.patterns` is a list of at most 32 regular expressions in the syntax of a line rule, and a later layer replaces the whole list. `ListWorlds` gives each client the `line_break` and the `names.commands` of a world. | `openspec/specs/world-config/spec.md`, `openspec/specs/world-sessions/spec.md` |
| F10 | A built-in type sets only line rules and a fixed list of quirk fields. `pennmush` and `rhostmush` extend `tinymux` and get each quirk that they do not set. `tinymux` has `line_break = "%r"`. | openspec/specs/world-config/spec.md, crates/mu-core/src/world/types/tinymux.toml |
| F11 | The input history is one list for each world, in memory. #165 will fill it from the sent lines of the journal. | crates/mu-model/src/history.rs, issue #165 |
| F12 | The top row shows `(N waiting)` for the texts of a world that wait behind the text with the server. | openspec/specs/terminal-client/spec.md |
| F13 | The modal context binds no key to Ctrl+T, Ctrl+R or Alt+Enter. The panes bind the leader sequences `s t`, `s b`, `w c` and `w d`, so `s q` and `w s` are free. The modal context binds Ctrl+A to `search-worlds`, and no key to Ctrl+P or Ctrl+N, which run `focus-prev` and `focus-next` in the panes. | crates/mu-tui/src/keymap.rs, openspec/specs/key-sequences/spec.md |
| F14 | On TinyMUX, `@emit` evaluates its text: `%` starts a substitution, `[` starts a function call, and `\` makes the next character literal. `escape()` puts `\` before each of the characters `%`, `\`, `[`, `]`, `{`, `}`, `;`, `,`, `(`, `)`, `^` and `$`. The help of `@emit` lists the switches `/here`, `/html` and `/room`, and no `/noeval`. A text is limited by `LBUF_SIZE`, 8000 bytes, and a longer result is cut with no message. | https://www.tinymux.org/wiki/softcode/expression-evaluation/, https://www.tinymux.org/wiki/functions/escape/, https://www.tinymux.org/wiki/commands/@emit/, https://www.tinymux.org/wiki/softcode/string-manipulation/ |
| F15 | The help of PennMUSH 1.8.3 gives `@emit` the switch `/noeval`, which stops the evaluation of the message. | https://www.godwars.net/~mudbytes/preview/f/2a/2aa93f18f7fd051877585c195c6fffb6b88d5671.html |
| F16 | The repository has live tests against a TinyMUX, an AresMUSH and an Evennia game in containers. They are off by default, and one task runs them. | openspec/specs/live-games/spec.md |
| F17 | The core holds the lines around a line apart from its search. It reads 100 lines to each side of an event with an empty query, holds at most 1000 lines, and reads on in steps of 100. One function of the core computes the matched characters of a line from a search text. `SearchLines` takes a query with `before` or `after` and a limit, so a call with the limit 1 gives the next line that matches on one side. | crates/mu-model/src/state/search.rs, crates/mu-proto/proto/mu/v1/portal.proto |
| F18 | A client layer that names an unknown entry is a bad layer. The rule of the project on migrations counts the configuration files as stored data, and the project has no migration of a client layer. | openspec/specs/client-config/spec.md, engram emdksk4pxe |

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | On TinyMUX, a `\` before each character of the `escape()` list makes `@emit` show the text of a line as it was, and `%r` between two escaped lines gives a line break. | The built-in values of `tinymux` send wrong text, or text that runs as code. | tested | F14 gives the rule from the wiki of the server. The plan adds a live test against the TinyMUX container that sends a group with each of these characters and reads the lines back, before the type gets its values. | none: a fact of a game server that its documents hold, not a decision of the project |
| A2 | The player keeps the client open while a paced send runs. | The groups that did not go are lost, and the player sees no report. | accepted | The owner chose the client core for the wait in round 2, with the cost named: if the client stops, the rest is not sent. | none: the owner declined an engram record for this plan |
| A3 | A user can read a world setting name such as `quote.prefix` and keep it in a configuration file for a long time. | A later rename breaks each file that holds the name. | accepted | The owner chose a world setting for the prefix in round 1 and one table for the settings in round 2. | none: the owner declined an engram record for this plan |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | How many changes build #504? | One change builds the marks on the search view and the paced send. #142 no longer blocks #504, and it later calls the paced send with a file or a typed block. | operator | no | no | yes |
| C2 | On which screen can the player mark lines? | On the one screen of the search view. The first answer was both screens of the view of that time, and C20 replaced it. | operator | no | yes | yes |
| C3 | How does the player mark? | `search-mark` marks or unmarks the selected line. `search-range` starts a range at the selected line. While the player moves, each line between the start and the selection shows as marked. `search-range` again keeps the range as marks. `modal-close` drops an open range first. `search-quote` takes an open range with the marks. | operator | no | yes | yes |
| C4 | Which lines can be marked? | Only a line of the game, of the world in focus. A sent line cannot be marked. In the kind `IC lines` the view shows only IC lines, so a range takes the lines that the player sees. In the other kinds the view shows each line of its kind, and a range takes each line of the game between its ends. The marks stay until the search view closes. At most 1000 lines can be marked. | operator | no | yes | yes |
| C5 | Which lines does a quote offer first? | The entry `quote` opens the search view with the new kind `IC lines`: a line of the game with no stream other than `main`, which no exclude pattern of its world matches. Tab cycles all lines, game lines, IC lines, sent lines. | operator | no | yes | yes |
| C6 | Where do the exclude patterns live, and who applies them? | `quote.exclude` of the world configuration is a list of at most 32 regular expressions in the syntax of a line rule. The server applies them in `SearchLines`, so they also cover lines that are in the journal already. | operator | yes | yes | yes |
| C7 | What happens between the marks and the send? | A review step shows only the marked lines in order, and a row with the counts, the world, the wait and the prefix. The player can edit the prefix. Enter sends, and Esc goes back. The text of a line cannot be edited. | operator | no | yes | yes |
| C8 | What does a line become? | The text of the line with no color. Each character that `quote.escape` names becomes its replacement. With `quote.max_bytes` and a `line_break`, lines join into groups under that size, and one send takes one group. The prefix comes before each send. | operator | no | yes | yes |
| C9 | Where do the prefix, the escape table, the size limit and the wait come from? | From the table `quote` of the world configuration: `prefix`, `escape`, `max_bytes` and `wait_ms`. The server gives them to each client with `ListWorlds`. | operator | yes | yes | yes |
| C10 | Which built-in types get values? | A type gets values only after a check against the documents of the game or a live game. `tinymux` gets `prefix = "@emit "`, the escape of F14 and `max_bytes = 3000` after its live test. If a task finds the same rules in the documents of `pennmush` and `rhostmush`, those two types keep the values. `aresmush` and `evennia` get none in this change. | operator | no | yes | yes |
| C11 | What are the defaults with no setting? | No prefix, no escape, no groups (each line is one send, and an empty line is dropped), and a wait of 1000 ms. `wait_ms` takes 0 to 60000. `max_bytes` takes 0 to 65536, and 0 means no groups. A line that is longer than the limit goes alone, and nothing cuts it. A key of the escape table is one character. | operator | no | yes | yes |
| C12 | Where does the wait run? | In the client core. It sends one group, waits for the answer and then for the wait, and sends the next. No new server call. If the client stops, the rest does not go. | operator | no | yes | yes |
| C13 | What happens to a line that the player types while a paced send runs? | It waits until the paced send ends, and then it goes. The top row counts it in `(N waiting)`. A client command runs at once. | operator | no | yes | yes |
| C14 | What ends a paced send early? | A refusal of the server, a lost connection or the entry `send-stop`. A notice says how many sends went. The rest is dropped and does not go into the editor or the history. A world has at most one paced send, and a second one is refused with a notice. | operator | no | yes | yes |
| C15 | Do the quoted groups enter the input history? | No. The change stores no mark in the journal. #165 gets a note that it must decide how to tell a quoted group from a typed line. | operator | no | yes | yes |
| C16 | Which names and keys do the entries get? | `quote` (command, Ctrl+G s q), `send-stop` (command, Ctrl+G w s), and the modal entries `search-mark` (Ctrl+T), `search-range` (Ctrl+R) and `search-quote` (Alt+Enter and Ctrl+Enter). The live range replaces the entries for Shift+Up and Shift+Down of round 3, so the change has no such entries. | operator | yes | yes | yes |
| C17 | How does a marked row show, and how does a paced send show? | A marked row, and a row of an open range, has the style of the new theme part `modal-marked`. The frame of the search view shows the count of the marked lines. The top row of the screen shows `(sending 1/2)` after the world. | operator | no | yes | yes |
| C18 | What does the change leave out? | The file input and the typed block of #142. An edit of the text of a marked line. The colors of the game in a quote. A quote of a sent line. A quote into another world than the world of the lines. A paced send that the server runs. Built-in values for `aresmush` and `evennia`. A stored mark for a quoted line in the journal. Entries that mark with Shift and a move key. | operator | no | yes | yes |
| C19 | Does the reply of `SearchLines` flag its IC lines? | No. Each screen of the kind `IC lines` shows only IC lines, and in the other kinds a mark needs only the kind of a line, which the client has. The request gets one new field, and the reply does not change. | agent | no | no | no |
| C20 | Does the search view keep its two screens? | No. One screen shows the lines of one world in full text. The search text marks the matched characters and moves the selection to a match, and it hides no line. The list, the second screen behind Enter and the search of all worlds leave the view. `SearchLines` and the search of the core keep the search of all worlds for a later caller. | operator | no | yes | yes |
| C21 | Which keys go to the next match? | Enter and Ctrl+P go to the next older match, and Ctrl+N goes to the next newer match. In the panes Ctrl+P and Ctrl+N keep their work. | operator | no | yes | yes |
| C22 | Which names and texts does the one screen get? | The modal entries `search-older` and `search-newer`. The entry `search-worlds` stays a known name that does nothing and has no default key, so a client layer that binds it stays good (F18). The empty search row shows `type to find`. The bottom row shows `searching`, `no older match` or `no newer match`. An empty view shows `loading` or `no line`. `search` with no world in focus shows a warning. A find or a change of the kinds keeps an open range as marks first. | agent | yes | yes | yes |

## Options

| choice | option | depends on | source |
|---|---|---|---|
| C6 | A list of regular expressions in the world configuration, applied by the server at the time of the search. | A3 | F9, round 1 of the owner |
| C6 | No setting: the user writes a line rule that gives a stream to the lines to drop. | none | F4. It covers only lines that come after the rule exists. |
| C6 | A list of stream names in the world configuration that a quote can hold. | A3 | round 1, the second option that the owner did not choose |
| C9 | A table `quote` in the world configuration, given to clients by `ListWorlds`. | A3 | F9, round 1 and round 2 of the owner |
| C9 | No setting: the client remembers the last prefix of each world until it stops. | none | round 1, the option that the owner did not choose |
| C9 | A table in the client configuration layer. | A3 | The layer has a closed list of fields, and a prefix is a fact of the game, not of the device. |
| C16 | The names of C16, each with the prefix of its home (`search-` for the view, `send-` for the queue). | A3 | F13, round 3 of the owner |
| C16 | No new entry for the marks: the mouse selects, as in the output pane. | none | The terminal client must work with keys alone, and the Mac app needs the same rules. |
| C22 | The entry `search-worlds` stays a known name that does nothing. | none | F18. No configuration file changes. |
| C22 | The entry `search-worlds` goes away. | none | F18. A layer that binds it becomes a bad layer, so the change then needs a migration of configuration files. |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The fields `quote.prefix`, `quote.escape`, `quote.max_bytes`, `quote.wait_ms` and `quote.exclude` in the files of the world configuration | not supported: a renamed field is an unknown field, and the server names the file and the field as an error. A later rename needs a migration of the configuration. | The fields move with the file of their layer. A world that the user renames keeps its file, so it keeps the values. | A copied file holds the same values, and they apply to the copy as to each other field. | A later layer replaces the whole value of a field, as `names.patterns` does. No two lists join. | A world that is made again reads the fields of its new file. Nothing of the old world stays. |
| N2 | The entry names `quote`, `send-stop`, `search-mark`, `search-range`, `search-quote`, `search-older` and `search-newer` in `[keys]` and `[keys.modal]` of a client layer | not supported: a layer that names an unknown entry is a bad layer, so a rename needs a migration of the layers. | A layer that moves keeps its keys. | A copied layer binds the same keys. | A later layer wins for one key, by the rule of `[keys]`. | A new layer starts with the built-in keys. |
| N3 | The theme part `modal-marked` in `[theme]` of a client layer | not supported: the same rule as N2. | The same as N2. | The same as N2. | A later layer wins for each attribute, by the rule of `[theme]`. | A new layer starts with the built-in style. |
| N4 | The field `ic` of the request of `SearchLines`, and the field `quote` of a world in `ListWorlds` | A field keeps its number, and a new name changes only generated code. Before 1.0 the API can change in a minor release. | not supported: a field number is never used again for another meaning. | Does not apply: a message is not copied between servers. | Does not apply. | A server that is made again gives the values of its configuration. |
| N5 | The marks of the search view, by journal id and sequence number | Does not apply: the marks live in memory and end with the view. | Does not apply. | Does not apply. | Does not apply. | A new journal closes the search view, so no mark names a line of an old journal. |

## Prior art

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | Send many lines to a game with a wait between them and a text before each line | borrow | MUD client quote command sends lines with a delay and a prefix | https://tf-macros.sourceforge.net/help/tf/commands/quote.html, https://tf-macros.sourceforge.net/help/tf/topics/processes.html | TinyFugue `/quote` takes a prefix, a wait for each line and a source. Its example uses a wait of 1 second. It runs beside typed input. The change takes the prefix and the wait, and differs for typed input because the owner chose that a typed line waits. |
| P2 | A confirm step before a paste goes to a game | borrow | MUD client paste to world with a delay between lines and a confirm dialog | https://www.gammon.com.au/mushclient/doc/dialog/IDD_PREFS_P13.html | MUSHclient puts a text before each line, waits in milliseconds between lines, and can ask the user to confirm these values for each paste. The review step takes this form. |
| P3 | Send text of other players through a command that evaluates it | borrow | MUSH server help escape special characters in evaluated text | https://www.tinymux.org/wiki/functions/escape/, https://www.tinymux.org/wiki/softcode/expression-evaluation/ | The server documents the characters that need `\`. The escape table of a world holds this rule as data, so each game type can have its own. |
| P4 | Replace single characters of a text by a table | build | none | none | A map from one character to a text is a few lines of the standard library. `aho-corasick` is in the lock file, but a key of one character needs no pattern search. |
| P5 | Wait a fixed time between two sends | not-searched | none | none | The repository has the pattern (F8): an effect with a duration, a sleep in the runtime, and an input. `governor` limits a rate and drops what is over it, which is not a wait after an answer (F5). |
| P6 | Match many lines against a list of regular expressions with a guard | not-searched | none | none | `fancy-regex` is the engine of the line rules and of `names.patterns` in this repository (F9), with a limit of the text that a match reads. The exclude patterns use the same engine and the same limit. |

## Walkthrough

1. A scene of `alpha/aria` paused yesterday. Today the player presses Ctrl+G, S and Q (the entry `quote`). The search view opens on the kind `IC lines`, with the newest line selected:

   ```
   ┌ Search  alpha/aria  IC lines  2026-12-17 21:09 ──────────────────────────┐
   │ Bob leans on the bar and looks at the door, then at the clock over it.   │
   │ Aria sets her glass down. "You heard it too?"                            │
   │ Cy comes in from the rain and shakes out his coat. He nods at Bob and    │
   │ takes the stool by the window.                                           │
   │ > type to find                                                           │
   └──────────────────────────────────────────────────────────────────────────┘
   ```

   The pages, the channel lines, the commands of the player and each line that an exclude pattern of the world matches are not in the view. Each line shows in full text, and the top row holds the time of the selected line.
2. The player presses Ctrl+R (`search-range`) on the last pose. The row gets the style `modal-marked`, and the bottom row of the frame shows `1 marked`.
3. The player presses Up twelve times, or PageUp. Each line between the start and the selection shows as marked at once, and the frame shows `13 marked`. Esc drops the range. Ctrl+R again keeps it, and then Ctrl+T adds or removes one line.
4. For an old scene the player types a word of it. The selection goes to the newest line with that word, the word shows in the style of a match, and the lines around it stay in view. Enter goes to the next older match, and Ctrl+N goes back to a newer one. Then Ctrl+R, the move keys and Ctrl+T work in the same way.
5. The player presses Alt+Enter (`search-quote`). The view shows only the marked lines, oldest first, and this row in place of the search row:

   ```
   │ Send 13 lines in 2 sends to alpha/aria, 1 s apart. Prefix: @emit ▏        │
   ```

   Typed text and Backspace edit the prefix. With no prefix the row shows `no prefix`. Esc goes back to the marks.
6. The player presses Enter. The search view closes. The top row of the screen shows `[alpha/aria] (sending 1/2)`. The core sends the first group, waits for the answer and for 1 second, and sends the second group. The game shows each group as one emit with its line breaks.
7. During the send the player types `look` and presses Enter. The editor clears, and the top row shows `(sending 1/2) (1 waiting)`. After the last group, `look` goes to the game.
8. A send that goes wrong: the player presses Ctrl+G, W and S (`send-stop`), or the server refuses a group. A notice says `the send stopped: 1 of 2 sent`. If the server gave a reason, the notice holds it. The lines that waited go to the game then.
9. The game configuration that makes step 5 and 6 work on a MUSH:

   ```toml
   [quote]
   prefix = "@emit "
   max_bytes = 3000
   wait_ms = 1000
   exclude = ['^<OOC>', ' has (dis)?connected\.$']

   [quote.escape]
   "%" = '\%'
   "[" = '\['
   ```

   The built-in type `tinymux` holds the prefix, the size and the whole escape table, so a user of that type writes only `exclude`.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | The text of another player runs as code of the player who reposts it, because the prefix names a command that evaluates its text. | designed-out | The escape table (C8, C9) makes each special character literal. `tinymux` gets its table only after the live test of A1 (C10). For a type with no table the review step shows the prefix that the player typed, and the guide page states the risk. |
| R2 | The game cuts a group that is longer than its buffer, with no message. | designed-out | With no `max_bytes` there are no groups (C11). The value of `tinymux` is 3000 bytes, under half of the limit of F14, and the live test sends a group of that size. |
| R3 | The game drops lines that come too fast. | accepted | The wait is 1000 ms by default and a world sets its own (C9, C11). The owner accepted the default wait in the review row of round 3. |
| R4 | An exclude pattern is slow on a long line, and a search hangs. | designed-out | The patterns use the engine and the read limit of the line rules (P6). The search examines a limited count of rows for each call (F3). The design names the guard for a match that fails. |
| R5 | The client stops during a paced send, and the rest does not go. | accepted | The owner chose the client core in round 2 with this cost named (A2). |
| R6 | After #165, quoted groups come into the input history from the journal. | accepted | The owner chose in round 3 that this change stores no mark and that #165 decides (C15). |
| R7 | A terminal does not tell a key with Shift from the key alone. | designed-out | No entry of the change needs a Shift key (C16), and each entry can have another key. |
| R8 | A paced send gets no answer, and the typed lines wait for ever. | designed-out | A call with no answer in 30 s counts as refused (F7), a refusal ends the paced send (C14), and then the typed lines go (C13). |
| R9 | The one screen gives no overview of all matches and no search of all worlds. | accepted | The owner chose one layer after use of the view, and said that a search of all worlds can come later (C20). |
| R10 | A client layer that binds `search-worlds` becomes a bad layer. | designed-out | The name stays an entry that does nothing (C22, F18), and a test presses its key in a layer that binds it. |

## Attack

| check | looked at | found |
|---|---|---|
| premise | C6, C8, C9, C10, N1, N4, F6, F10. Each option of C9 takes for granted that a game keeps one prefix. The review step lets the player change it for one send. The heirs of `tinymux` take its values without a check of their own. | O1 |
| old-data | F4, C5, C6, N5, K5. Lines that came before a line rule existed have only the stream `main`. The exclude patterns run at the time of the search, so they cover those lines. The change adds no column and no table to the journal. For C20 to C22: a client layer of today can bind `search-worlds` (F18). | O4 |
| evidence | A1, A2, A3, C2, C5, C7, C12, C13, C14, C15, C16 against the three rounds of answers. The owner wrote `kind of 'ic'`, and the label `IC lines` is the wording of the agent. The owner asked for a range in a message between the rounds, and chose the live range and the screen of IC lines in a fourth round. C20 and C21 against the three messages of the owner after use of the view: the owner chose one layer and accepted the three keys, and the names and texts of C22 are choices of the agent. | O2 |
| cells | C4, C11, C17, C18, C19. C19 has `notice: no`: it is about a field of the API that shows nowhere. C11 has `hard: no`: a default can change before 1.0, and a world can set each value. C22 has `hard: yes` because of its entry names. | none |
| undecided | Walkthrough steps 1 to 9, the parts, R1 to R8. The entry `quote` with no world in focus, and a quote for a world that has no `line_break` but has `max_bytes`. | O3 |
| unasked | The parts against the question. The entry `send-stop` and the progress in the top row serve the paced send, which the owner asked for. No part is outside the question. | none |
| prior-art | P1 to P6 and their pages. P1 shows a wait of 1 second in an example, and its own default is a variable, so the reason says `example` and not `default`. | none |
| contradiction | C13 against F7 and C14, C4 against C3, C8 against F6, C3 against F2. A typed line that waits and is then refused follows the rules of F7. A range in the kind `game lines` takes each line of the game. Esc with an open range drops the range and does not go back, which changes a rule of F2 for that one case. C20 against K1, F1 and C2: the one screen is the second screen of the base, so the change still builds no second view, and C2 now names the one screen. | none |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C10 | `pennmush` and `rhostmush` extend `tinymux`, so they get its prefix, escape table and size with no check, and a wrong value sends wrong text on those games. | fixed | C10 now says that a task reads the documents of each of the two games before the type keeps the values. If a check fails, that type sets an empty prefix, an empty escape table and `max_bytes = 0`, which the limits of C11 allow. | yes |
| O2 | C5 | The owner named the kind `ic`. The record must not say that the owner chose the label `IC lines`. | fixed | C5 has the decision of the owner (a fourth kind for IC lines on Tab). The label `IC lines` follows the form of `game lines` and `sent lines` (F2), and the walkthrough shows it. | yes |
| O3 | C4 | With no world in focus the search covers all worlds, and nothing says where a quote goes. With `max_bytes` and no `line_break`, a group cannot hold a line break. | fixed | C4 allows a mark only on a line of the world in focus, so with no world in focus no line can be marked, and `quote` gives the warning that `send` gives with no world. C8 joins lines only with a `line_break`, so a world with none sends each line alone. | yes |
| O4 | C22 | The first draft of the one screen removed the entry `search-worlds`. A client layer that binds it is then a bad layer, and the rule on migrations covers the configuration files. | fixed | C22 keeps the name as an entry that does nothing, so no file changes (F18). | yes |

## Not yet specified

- The built-in style of `modal-marked`, and the exact words of the notices and of the review row.
- The values of `pennmush` and `rhostmush`, which depend on the check of their documents.
- Values for `aresmush` and `evennia`, which a later change adds after a check of each game.
- How #165 tells a quoted group from a typed line in the journal.
- A group and an escape for a file or a typed block, which #142 decides for its own input.
