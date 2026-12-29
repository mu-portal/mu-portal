---
name: line-rule-style
mode: full
status: adopted
recall: done
---
# Exploration: line-rule-style

## Problem

Question: how does a line rule give a style to a line, or to the text that it matches (#930)?

Why: a player cannot make a word or a line stand out. The operator wants the name of his character in a color, in each pose of a scene, on five games of the kinds MUSH, MUX, Ares and Evennia.

If nothing is done: the player reads each pose to find his name, and other clients keep an advantage that the docs pages name.

- K1: the terminal client and the later Mac app use one interface of `mu-model`, so the style is in that interface
- K2: #931 adds an action for a notice beside this one, and #59 adds a gag and a send
- K3: no decision here binds the streams of older lines (#984) or the meaning of an IC line (#985)
- K4: a change of the stored format ships a migration

## Parts

- The action `style` in the rule tables of the world layers, and its checks
- The way of the rules from the server to each client
- The match in the client core, for the panes, the search and the lines around a line
- `mu world match`
- The docs pages and the change note

## Facts

<!-- F1, F2. The source is a path, a command or a link -->

| id | fact | source |
|---|---|---|
| F1 | The session runs the rules one time, when a line comes, after the hooks and on the masked text. The journal stores the masked text and the streams | crates/mu-core/src/session.rs, on_bytes |
| F2 | The hash chain of the journal covers the text and the streams of each event, and a backup holds the same fields | crates/mu-core/src/journal/file.rs, event_fields |
| F3 | The names of players, the names of a page and the URLs of pictures are found when the server sends an event, with the settings of that moment, and are not stored | openspec/specs/player-names/spec.md; crates/mu-server/src/service.rs, event_stream |
| F4 | `ListWorlds` gives each client settings of a world, such as the quote values. `list_changes` of `WatchConfig` makes a client ask again after a change | crates/mu-proto/proto/mu/v1/portal.proto, World and WatchConfigResponse |
| F5 | `mu-model` turns the SGR codes of a line into `StyleRun` values with one function, `convert`, for a pane, for the search and for the lines around a line | crates/mu-model/src/convert.rs; server.rs, rows; state/search.rs, line |
| F6 | A client reads lines in pages of at most 1000. The core keeps 100,000 lines for each pane | crates/mu-model/src/state/lines.rs |
| F7 | `mu-model` can depend on `mu-config` and not on `mu-core`. `mu-config` holds the theme style, its colors and `plain`, the text that a pattern sees | crates/mu-cli/tests/workspace_boundary.rs; crates/mu-config/src |
| F8 | One pattern costs 0.2 to 9 microseconds for all of its matches in a line of 400 characters. A match that passes the backtrack limit costs 16 ms | measured with fancy-regex 0.22 in release mode, 100,000 lines |
| F9 | A capture with `until` depends on the lines before it, so one line alone does not show it | crates/mu-core/src/rules.rs, RuleState::apply |
| F10 | A color of 24 bits of a game goes to the terminal as it is. Only a color of the theme becomes an indexed color on a terminal without 24-bit color | crates/mu-tui/src/theme.rs, text_style and style |
| F11 | The window of a pane keeps its copy of a line until its look or its bounds change, so a new rule needs a value in `PaneInfo` that makes the window read its lines again | crates/mu-tui/src/window.rs, set_look; model.rs, sync |
| F12 | A line in a pane holds no id of its world and does not say if a script wrote it, so the record of a line needs that fact | crates/mu-model/src/state/lines.rs, Record; server.rs, rows |
| F13 | The open pull request #1031 edits portal.proto, service.rs, crates/mu-cli/src/world.rs and the configuration guide, which this change edits too | gh pr view 1031 |

## Assumptions

<!-- A1, A2. The status is open, tested, accepted or broken. The memory is the id of the engram record, or none: <reason> -->

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | Each surface uses the client core `mu-model`, also the Mac app | A surface without the core needs its own match code | tested | docs/src/content/docs/decisions/client-layers.md: the core holds the screen rules that each client shares | none: the decision page holds it |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Where does mu find the text that a rule styles? | In the client core, at the read of a line, for each surface. The rules stay in the layers on the server, and a changed rule acts on the lines that show | operator | yes | yes | yes |
| C2 | What happens to the style of the game? | The rule can replace, add, remove or reset any part of the style | operator | no | yes | yes |
| C3 | Two rules style the same text | The earlier rule in the order of the check wins, field by field | operator | no | yes | yes |
| C4 | What happens to the parts of the style of the game that a rule does not name? | They stay. `reset = true` clears each part that the game set, and then the named fields apply. `false` and `default` remove one part | operator | no | yes | yes |
| C5 | Which part of the line gets the style? | The field `on` of the style: each match by default, `line` for the whole line, or the name of a named group in each match | operator | no | yes | yes |
| C6 | Can a rule name a part of the client theme? | No, a rule holds fields only. A text in place of the table can come later | operator | no | yes | yes |
| C7 | How does `mu world match` show the styles? | With a flag `--styles`, in place of the streams, as `--names` and `--pages` do | operator | no | yes | yes |
| C8 | Where do the styles of the rules show? | In output panes only. The search view and the lines around a line keep the colors of the game, which leaves out point 3 of the ask of #930 | operator | no | yes | yes |
| C9 | What does `style` do in a rule with `until`? | The load gives an error that names the file and the field. `until` itself does not change | operator | no | yes | yes |
| C10 | What happens when a pattern is too slow or fails in a client? | The client turns the style of that rule off, shows one warning that names the rule, and turns it on again after a change of the rules or a connect | operator | no | yes | yes |
| C11 | What does `stop` do for styles? | A rule with `stop` that matches ends the check for styles too, so the client also gets the patterns of the rules with `stop`. A rule with `stop` and `until` does this only on the line that its `pattern` matches | operator | no | yes | yes |
| C12 | Which lines get a style? | Only the lines from the game that the rules see today: no prompt, no echo of a sent line, no line of a script | operator | no | yes | yes |
| C13 | Which fields does a style hold? | `fg`, `bg`, `bold`, `dim`, `italic`, `underline`, `reverse`, `reset` and `on`. A color has the values of a theme color | operator | no | yes | yes |

## Options

<!-- Two rows or more for each choice with hard: yes. One of them does not take for granted what the others do. depends on holds assumption ids, or none -->

| choice | option | depends on | source |
|---|---|---|---|
| C1 | The server finds the style at the record and stores it with the line | none | #930 |
| C1 | The server finds the style at each send and stores nothing | none | openspec/specs/player-names/spec.md |
| C1 | Each client finds the style, in the client core, with rules that the server gives | A1 | the answer of the operator |

## Stored names

<!-- N1, N2. Each thing whose name or key is stored, and what happens for each event. "not supported: <reason>" is an answer -->

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The name of a rule and of a group in its pattern, in a TOML file of a layer | The match goes on under the new name. `on` with the old group name is an error at the load | A rule in another layer runs in the order of that layer | Two rules style the text, and the earlier one wins field by field | not supported: two rules with one name in one file are a TOML error | The rule works again, also for older lines, because no line stores a style |

## Prior art

<!-- P1, P2. The verdict is adopt, wrap, borrow, build or not-searched. A source is an https link that was opened -->

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | How other clients let a player color a match | borrow | MUD client highlight trigger color only matched text vs whole line, keep original ANSI colors, priority of overlapping highlights | https://tintin.mudhalla.net/manual/highlight.php | TinTin++ colors each occurrence of the text by default, and a wildcard takes the whole line. The default of `on` is the same |
| P2 | What goes wrong when a highlight changes the line that later rules see | borrow | same query | https://github.com/mudlet/mudlet/issues/9357 | In Mudlet, a trigger that colors a line stops later triggers that match the colors of the game. Here a style changes only what a pane draws, and no rule sees it |
| P3 | Regular expressions with the syntax of a line rule, a style and a color | adopt | none: the repository has them | https://github.com/fancy-regex/fancy-regex | `fancy-regex` runs the rules today, and `mu_config::theme` reads a color and a style |

## Walkthrough

1. The player adds `[rules.me]` to `global.toml`, with `pattern = '\b(Aria|Bryn)\b'` and `style = { fg = "#e5c07b", bold = true }`.
2. `mu world match alpha/aria --styles` with the line `Aria waves.` prints `me 0-4 fg=#e5c07b bold`, a tab and the line (C7).
3. The player reloads the configuration. The name changes its color in each output pane at once, also in the lines from before the rule (C1).
4. A line has the name in green on blue. It shows in the color of the rule and bold, on blue (C4).
5. The rule of a character sets another `fg` for the same text. That color wins, and the bold of the global rule stays (C3).
6. The search view shows the same line with the colors of the game (C8).
7. The player adds `until` to the rule. The reload fails with an error that names `global.toml` and `rules.me.style` (C9).
8. A pattern backtracks too much. The pane shows the line with no style of that rule, and one warning names the rule (C10).

## Risks

<!-- R1, R2. The outcome is tested, designed-out or accepted -->

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A pattern slows the draw of the client | designed-out | F8: 1000 lines cost at most 9 ms for one pattern. The guard of the line rules turns a pattern off after an error or after a match of more than 250 ms |
| R2 | The regex engine of the client differs from the one of the server | designed-out | Both use one module of `mu-config`. A pattern that does not compile in a client counts as a failed pattern (C10) |
| R3 | An older client or an older server | designed-out | The new fields of `World` are optional in protobuf. An older client ignores them, and an older server sends no rule |
| R4 | A color of 24 bits in a terminal with fewer colors | accepted | F10: it goes out as a color of the game does, so a rule has the same limit as the game |
| R5 | A merge conflict with #1031 | designed-out | F13: the code work starts after its merge |

## Attack

<!-- The session attacks its own record. looked at names the rows and files that you read for the check. found is none, or ids of ## Objections -->

| check | looked at | found |
|---|---|---|
| premise | C1, A1, N1, client-layers.md | none |
| old-data | F1, F2, N1: no journal, backup or file of a layer changes its form | none |
| evidence | C1 to C13 against the answers of the operator; F8 against the run of the measurement; R4 | O1 |
| cells | C1 to C13 | none |
| undecided | each step of the walkthrough, the parts, R1 to R5 | O2 |
| unasked | the parts against #930 | none |
| prior-art | P1, P2, P3 | none |
| contradiction | C5 with C8, C9 with C11, C8 with the ask of #930 | O3 |

## Objections

<!-- O1, O2. What the attack found. A point that a builder can settle alone is no objection. against is a row id. The answer is fixed, refuted or accepted. shown is yes or no -->

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | R4 | The row says that the operator uses terminals with 24-bit color, and the operator did not say so | fixed | R4 now names only the limit that a color of the game has: crates/mu-tui/src/theme.rs, text_style | no |
| O2 | C11 | A rule with `stop` and `until` stops the later streams for a whole block, and a client sees only its first line | fixed | C11 now names this case, from F9 | no |
| O3 | C8 | The ask of #930 names the search view, and C8 leaves it out | accepted | the answer of the operator to the question on the search view | yes |

## Not yet specified

None.
