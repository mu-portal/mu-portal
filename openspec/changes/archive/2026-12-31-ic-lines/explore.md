---
name: ic-lines
mode: full
status: adopted
recall: done
---
# Exploration: ic-lines

## Problem

Question: Which lines of the game does a search for the IC lines give, so that they are the lines of the scene with no work for the common cases?

Why: The owner opened the search view on the IC lines of one world and saw the list of the players, the answer of a command, connect notices and OOC talk. A quote starts in that view.

If nothing is done: A player must write exclude patterns for each game, and no pattern can tell the answer to a command from a pose.

- K1: The kind `game lines` still shows each line of the game, so a line that is no IC line is never lost.
- K2: mu does not guess the speaker of a line, as the decision page Surfaces says.
- K3: The definition also covers the lines that the journal holds already.

## Parts

- The text around a login
- The answer to a command
- The known forms of a game type, and how a layer adds to them
- Empty lines
- The guide, the glossary and the spec of the search

## Facts

<!-- F1, F2. The source is a path, a command or a link -->

| id | fact | source |
|---|---|---|
| F1 | Today an IC line is a line of the game with the one stream `main` that no pattern of `quote.exclude` matches | crates/mu-core/src/journal.rs, crates/mu-core/src/rules.rs |
| F2 | The server applies the definition at the search and stores nothing for it | crates/mu-server/src/service.rs, search_page |
| F3 | The schema of a built-in type refuses `quote.exclude`, and a later layer replaces the whole list | crates/mu-core/src/world/layer.rs, openspec/specs/world-config/spec.md |
| F4 | Line rules accumulate over the layers, and `disable.rules` removes one by its name | docs/src/content/docs/decisions/world-type-profiles.md |
| F5 | The journal holds each sent line with its time and its source, and each connect and disconnect | crates/mu-core/src/event.rs |
| F6 | The server records `connected` after it wrote the login line, so the login screen comes before that event | crates/mu-core/src/session.rs, logged_in |
| F7 | Measured on three worlds, 19,282 lines of `main` with text: 7,166 login screen, 3,842 within 2 s of the login, 4,917 within 1 s of a command, 272 `<OOC>`, `<FS3>` or `<FS3Combat>`, 276 connect notices, 900 old pages and channel lines, 1,909 other | a read-only count on a journal copy of the owner from 2026-12-21 |
| F8 | In the second before a command, about 17 lines came for 539 commands. That is the rate of lines that the time rule drops by mistake | the same count |
| F9 | 2,465 of 3,210 empty lines do not stand between two lines that stay | the same count |
| F10 | A line that mu sent by itself more than 2 s after a login gave no line of `main` within 1 s, in the same three worlds | the same count |
| F11 | A rule with `style` takes no `until`, because a style looks at one line alone | openspec/specs/line-rules/spec.md |
| F12 | TinyMUX and RhostMUSH write `<name> has connected.`, `has reconnected.`, `has disconnected.` and `has partially disconnected.` in the room. PennMUSH adds `has partially HIDDEN-disconnected.` in a hidden case. AresMUSH writes `has connected.`, `has disconnected.` and both with ` here.`. Evennia writes `has entered the game.` and `has left the game<reason>.` | the source of each server: TinyMUX mux/modules/engine/engine_com.cpp, RhostMUSH netcommon.c, PennMUSH bsd.c, AresMUSH plugins/login/locales/locale_en.yml, Evennia evennia/objects/objects.py |
| F13 | AresMUSH reads `"`, `:`, `;` and `\\` as talk or a pose, and `'` and `>` as OOC talk. Evennia reads `"` and `'` as `say`, and `:` and `emote` as `pose` | plugins/scenes/commands/pose_catcher_cmd.rb, evennia/commands/default/general.py |
| F17 | TinyMUX, RhostMUSH and PennMUSH each have `@oemit` in the table of the commands. None of the three has `emit` with no `@`. The key of the command of Evennia is `emit` | TinyMUX mux/modules/engine/command.cpp, RhostMUSH command.c, PennMUSH command.c, Evennia evennia/commands/default/admin.py |
| F14 | The session writes a sent line, records it, and only then reads the next bytes of the game. So the event of a sent line comes before the event of its answer | crates/mu-core/src/session.rs, handle and on_bytes |
| F15 | The journal finds the events of one world by their number with the index `events_world`. No index holds the kind of an event | crates/mu-core/src/journal/migrate.rs |
| F16 | The game lines of the scenarios of `line-search` come directly after a connect, so the rule of the login changes what these scenarios give | openspec/specs/line-search/spec.md |

## Assumptions

<!-- A1, A2. The status is open, tested, accepted or broken. The memory is the id of the engram record, or none: <reason> -->

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The answer to a command comes within 1 second | Its later lines stay IC, and the player sets a longer `ic.answer_ms` | tested | F7: 4,917 lines came within 1 s, and an earlier count of the same journal found 442 more lines with text between 1 and 10 s after a command, answers and other lines together | none: the journal copy shows it |
| A2 | A login screen is short, so a bounded read from a line finds the connect after it | A very long screen has IC lines | tested | in the world with the most login screens, 120 runs of more than 50 lines hold 6,600 lines together, so a screen has about 55 lines there | none: a limit in the design holds it |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Is the text around a login IC? | No: not the login screen, and not a line in the first 2 seconds after the login | operator | no | yes | yes |
| C2 | Is the answer to a command IC? | No: not a line within 1 second after a sent line, unless the sent line was a scene command such as a pose or a `say` | operator | no | yes | yes |
| C3 | How does a game type name lines that are not IC? | With a field on a line rule. The types name `<OOC>` and the connect notices. `<FS3>` and `<FS3Combat>` stay IC. `quote.exclude` stays as it is | operator | no | yes | yes |
| C4 | Is an empty line IC? | Only between two IC lines | operator | no | yes | yes |
| C5 | When does the definition apply? | At each search, so it covers older lines and changes no stored data | operator | no | yes | yes |
| C6 | Does the kind get another name? | No, the name `IC lines` stays | operator | no | yes | yes |
| C7 | What are the names in the configuration? | `ic` with `true` or `false` on a line rule, and the table `ic` with `commands`, `answer_ms` and `login_ms` | operator | yes | yes | yes |
| C8 | Which values do the times take? | 0 to 10000 milliseconds. The default of `answer_ms` is 1000 and of `login_ms` 2000, and 0 turns the rule off | operator | no | yes | yes |
| C9 | How do the lists of `ic.commands` join? | They add up over the layers. Nothing removes a command of a type | operator | no | yes | yes |
| C10 | Which commands does each built-in type list? | The table of the second round: the talk, the poses and the emits of each server, with the OOC marks of `aresmush`. After the plan review, `@oemit` is in the list of `tinymux` (F17). `emit` with no `@` stays in that list, because it does no harm. None of the three servers has it | operator | no | yes | yes |
| C11 | What holds for a world with no scene command? | The rule of the answers is off | operator | no | yes | yes |
| C12 | Which sent line decides? | The last line of the player before the line. A line that mu sends by itself does not count | agent | no | yes | yes |
| C13 | What if several rules with `ic` match? | The first one in the order of the check decides, and `stop` ends the check as it does for `style` | agent | no | yes | yes |
| C14 | Can a rule have `ic` and `until`? | No, the load gives an error, as for `style` | agent | no | yes | yes |
| C15 | Which connect notices do the types name? | The exact texts of each server, of F12 | agent | no | yes | yes |
| C16 | What about a line that separates poses? | No type names it. A world adds a rule with `ic = false`, and the rule covers older lines too | operator | no | yes | yes |
| C17 | What is not in the change? | The streams of older lines (#984), an action for a match (#931) and a flag of `mu world match` for `ic` | agent | no | no | no |

## Options

<!-- Two rows or more for each choice with hard: yes. One of them does not take for granted what the others do. depends on holds assumption ids, or none -->

| choice | option | depends on | source |
|---|---|---|---|
| C7 | A field `ic` on a line rule, and a table `ic` | none | the answer of the operator |
| C7 | The types fill `quote.exclude`, and the list adds up over the layers | none | the first round, and #985 candidate 1 |

## Stored names

<!-- N1, N2. Each thing whose name or key is stored, and what happens for each event. "not supported: <reason>" is an answer -->

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | A rule with `ic`, in a file of a layer | `disable.rules` with the old name no longer turns it off, as for each rule | It runs in the order of its new layer | The first copy that matches decides | not supported: two rules with one name in one file are a TOML error | It acts again, also on older lines, because no line stores the result |
| N2 | A command in `ic.commands` | The answers to the old name are IC only while the list has it | No change, because the lists add up | No change, a command counts one time | The lists of two layers join | It acts again, also on older lines |

## Prior art

<!-- P1, P2. The verdict is adopt, wrap, borrow, build or not-searched. A source is an https link that was opened -->

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | How others take the lines of a scene out of a log | borrow | MUSH client roleplay log cleaner that removes OOC lines, connect messages and command output from a scene log | https://arescentral.aresmush.com/logcleaner, https://championsmush.miraheze.org/wiki/Preparing_RP_Logs | The cleaners take out pages, channels, OOC talk and coming and going messages by pattern, and they add blank lines between poses. The second one says that room descriptions stay, because no text marks their ends. So a pattern does not find each answer, and the time of the sent line is needed |
| P2 | How others find the answer to a command | borrow | MUD client distinguish command output from asynchronous game text by time window after sent command, trigger gag response | https://gammon.com.au/forum/?id=9964, https://luggage.gg/docs/desktop/plugins-cookbook.php | A client sees no mark that joins an answer to its command. The usual way is a pattern for the first line and a pattern or a timer for the end. A pattern for each command is work for the player, so this change uses the timer alone |

## Walkthrough

1. The player connects to a game of the type `aresmush` and gets the login screen and the text after the login.
2. A scene goes on. The player types `who`, and later `:nods.`. Another player poses, talks with `<OOC>` and disconnects.
3. The player presses Ctrl+G, S, Q. The view with `IC lines` in its top row shows the poses, also `nods.` of the player. It does not show the login text (C1), the list of the players (C2), the `<OOC>` line and the notice (C3).
4. The empty line between the two paragraphs of a pose shows. The empty lines around the list of the players do not (C4).
5. The game draws a line of `-` between poses. The player adds a rule with `pattern = '^[-=~]{5,}$'` and `ic = false`, and runs `mu config reload`. The next search leaves out each such line, also the ones of last week (C5, C16).
6. The game has its own command `+spose` for a pose. The player adds `ic.commands = ["+spose"]` to the game file, and the commands of the type stay (C9). The poses of last week that the player sent with it now show.
7. The player wants the rolls out too, and adds a rule for `<FS3>` with `ic = false`.
8. A line that the player misses is in the kind `game lines`, one Tab away (K1).

## Risks

<!-- R1, R2. The outcome is tested, designed-out or accepted -->

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A pose of another player comes in the second after a command and is no IC line | accepted | F8: about 17 lines for 539 commands. The operator accepted it in the first round, and `game lines` shows the line |
| R2 | A pose in the first 2 seconds after a login is no IC line | accepted | The operator accepted it in the first round |
| R3 | A pose by a command that no list has is no IC line | accepted | The operator accepted it in the first round. One line in a file corrects it for older lines too |
| R4 | The search reads more rows, to find the sent line, the connect and the lines around an empty line | designed-out | F15: the design bounds each read, and the example `ic_search_cost` measures the calls again |
| R5 | The clock of the computer goes back between a sent line and its answer | designed-out | F14: the order of the events decides which line came later, and a negative time counts as 0 |

## Attack

<!-- The session attacks its own record. looked at names the rows and files that you read for the check. found is none, or ids of ## Objections -->

| check | looked at | found |
|---|---|---|
| premise | C1 to C16, A1, A2, N1, N2, F14 | none |
| old-data | F9, F15, C5: no journal, backup or file changes its form. A world that the configuration no longer has gets the default times and no list | none |
| evidence | C1 to C16 against the two rounds; F7 and F8 against the output of the counts; A2 | O1 |
| cells | C7 to C17 | none |
| undecided | each step of the walkthrough, the parts, R1 to R5 | O2 |
| unasked | the parts against #985 | O3 |
| prior-art | P1, P2 and their sources | none |
| contradiction | C2 with C11, C4 with C16, C3 with C10 for the OOC marks, K3 with C5 | none |

## Objections

<!-- O1, O2. What the attack found. A point that a builder can settle alone is no objection. against is a row id. The answer is fixed, refuted or accepted. shown is yes or no -->

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | F7 | The class of a sent line in the count used a list of scene commands of the agent, not the lists of C10 | accepted | The operator decided each value after the count and knows the lists of C10. The count is an estimate, and no value depends on its exact numbers | no |
| O2 | C4 | No row says which lines count as the neighbors of an empty line | fixed | The neighbors are the nearest lines with text whose one stream is `main`. A page between two paragraphs does not count | no |
| O3 | C1 | The issue does not name the text of a login | refuted | The issue asks for the lines of the scene with no work, and the operator accepted C1 after the count | yes |

## Not yet specified

None.
