---
name: bound-editor
mode: full
status: adopted
recall: done
---
# Exploration: bound-editor

## Problem

Question: How does a player type in an editor below a pane and send to the conversation that the pane shows, without the command and the names?

Why: A player who holds a page conversation in its own pane must type `/pane-tab-send` before each reply, and an editor placed below the pane still sends to the current world.

If nothing is done: The reply stays a command, and a text typed into the editor below a pane goes to the current world as typed.

- K1: The decision page `decisions/surfaces.md` says that an editor has a target, the default is the current world, and the target can be an output with the group `player`; the text then goes to the persons of the pane tab in front, in its world, wrapped as `pane-tab-send` does.
- K2: The input history is one list for each world, shared by all editors (recall ahe19v50yf).

## Parts

- How a layout binds an editor to a pane
- What a bound editor sends
- How the editor shows its target
- What stays of `pane-tab-send`

## Facts

<!-- F1, F2. The source is a path, a command or a link -->

| id | fact | source |
|---|---|---|
| F1 | A plan line places a block with `as`, a side, an edge or `with`, and a size. No word links two blocks. Outputs have a table `[outputs.<name>]` with `show`, `omit`, `worlds` and `group`; editors have no table. | crates/mu-config/src/layout/step.rs, table.rs |
| F2 | `pane-tab-send` takes the one pane on the screen whose block in front has `group = "player"`, writes the page form `names.reply` of the world of the tab, and sends it as typed text. It refuses the tab `all`, no page form, a gone world, and two such panes, and the text stays in the editor. | openspec/specs/client-model/spec.md, crates/mu-model/src/tab_commands.rs |
| F3 | A text that starts with `/` is a client command, and `//` sends one `/`. No command sends a raw line to the world. | crates/mu-model/src/commands.rs, openspec/specs/input-history/spec.md |
| F4 | The history records a text exactly as the editor held it, also a command. | openspec/specs/input-history/spec.md |
| F5 | A game type has a page form `names.reply`. It has no reply form for a stream such as a channel. | crates/mu-config/src/reply_form.rs, docs guides/configuration.md |
| F6 | An editor has no title row. Its counts sit at the right end of the divider line below it. | openspec/specs/editor-counts/spec.md |
| F7 | The hooks run before the journal. A gagged line makes no event, a replaced line is recorded as replaced, and a gagged player line does not reach the game. | openspec/specs/world-sessions/spec.md |
| F8 | The change `older-streams` (issue 984, not pushed) removes the hook on game lines, so the journal holds each game line as sent with the password masked. It adds journal format 5 with a `metadata` field on each event, keys `mu.` reserved, not yet sent to clients. Player line hooks and the kinds `input` and `typed` stay. | brief of the session that builds it, 2026-12-31 |

## Assumptions

<!-- A1, A2. The status is open, tested, accepted or broken. The memory is the id of the engram record, or none: <reason> -->

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The change `older-streams` merges with its `metadata` field on each event | The destination needs a format change of its own | accepted | the operator chose to build after that merge, C12 | none: the change record and its specs are the home of this fact |
| A2 | A second editor for game commands is enough | A person cannot send a command from the bound editor | accepted | the operator accepted C5 | none: the change record and its specs are the home of this fact |
| A3 | A history record and its sent line can stay unlinked | The journal needs a link between the two records | accepted | the operator accepted added data beside the sent lines, C7 | none: the change record and its specs are the home of this fact |
| A4 | The page form of a game takes a list of names that a person typed | A new page to two persons does not reach both | tested | the scenario A reply to two persons in openspec/specs/client-model/spec.md | none: the change record and its specs are the home of this fact |
| A5 | The drafts file can gain a column through its migration library | The drafts of conversations need another file | tested | the migrations list in crates/mu-drafts/src/lib.rs | none: the change record and its specs are the home of this fact |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | How does a layout bind an editor to a pane? | A table of the layout file, `[editors.<name>]` with `to = "<output>"`. Not a word of the plan line, and not the place of the editor. | operator | yes | yes | yes |
| C2 | What can an editor bind to in this change? | Only an output with `group = "player"`. A stream group has no reply form. | operator | no | yes | yes |
| C3 | What does a bound editor do on the tab `all`? | A line `names=text` goes out as a new page to those names. A line with no `=` sends nothing, warns and stays. The label there has its own informational color. On the tab of a person, `=` is ordinary text. | operator | yes | yes | yes |
| C4 | Does the pane jump to the tab of a new page? | No. It stays on `all`. | operator | no | yes | yes |
| C5 | What does a bound editor send? | Each line with no leading `/` is page text. Client commands still run. A plain game command goes through an unbound editor. | operator | yes | yes | yes |
| C6 | How does the editor show its target? | A themable label at the left of the line below the editor. The operator wants to see it and can move it later. | operator | no | yes | yes |
| C7 | What is the golden record of the play? | The `input` and `line` events stay the one record of what went to and came from the game. The history can keep added data of its own. | operator | yes | no | yes |
| C8 | Which history does Up offer in a bound editor? | One history for each conversation. The unbound editor keeps its own. | operator | yes | yes | yes |
| C9 | What happens to `pane-tab-send`? | It stays. Typed in a bound editor, it uses the pane of that editor. | operator | no | yes | yes |
| C10 | What happens to unsent text when the tab in front changes? | The editor follows the tab and keeps unsent text for each conversation, saved as a draft. No second press of Enter is needed. Each text belongs to its target, so each change of the target swaps the text, also when a binding comes or goes. | operator | yes | yes | yes |
| C11 | Which pane do the pane tab keys move with the cursor in a bound editor? | The pane of that editor. | operator | no | yes | yes |
| C12 | Where does the history record keep the destination? | In the `metadata` field of the change `older-streams`. The build starts after that change merges. | operator | yes | no | yes |
| C13 | Does a tab with unsent text show a mark? | Yes. The default is `~` after the name, and the person can set another text, an emoji too. The theme styles it. `*` would mean activity, and `+` already joins the names of a group. | operator | no | yes | yes |
| C14 | What does a bound editor do while its pane is behind another one? | It keeps its conversation as the target and Enter sends. The label names the target. | operator | no | yes | yes |
| C15 | Can the person set the words of the label? | Yes, as settings beside the draft mark. | agent | no | yes | yes |
| C16 | Where is the label when no line lies under the editor? | Along the bottom in every case: mu adds a line under a bound editor that has none. The label is at the left and the counts stay at the right. | operator | no | yes | yes |
| C17 | How does the person bind an editor besides an edit of the layout file? | The command `/editor-set <editor> to <output>`, with `none` to unbind. Arrange mode does not change. | operator | no | yes | yes |
| C18 | Does this change wait for issue 907, which edits the same layout specs? | No. It goes ahead, and the change that merges second brings in the other. | operator | no | no | yes |
| C19 | What does the list of drafts do with a draft of a conversation? | Its row names the target. It goes only into an editor on that conversation, and another pull is refused. | operator | no | yes | yes |
| C20 | Can a name of a new page start with `:` or `;`? | No. A pose with `=` on the tab `all` is refused. | operator | no | yes | yes |
| C21 | Which layout changes drop the tabs of a pane? | Only a change that removes the output or changes its `group`, `show`, `omit` or `worlds`. | operator | no | yes | yes |
| C22 | What happens to a text that starts with `p <names>=` or `page <names>=`? | It goes as typed, on any tab. With Alt+Enter, each later line is a page to the same names. | operator | no | yes | yes |
| C23 | Where does a refused or lost page of a bound editor go? | Its typed text goes back to its conversation. The page line goes into no history. | operator | no | yes | yes |
| C24 | Is the harm of an older build still accepted, when its save of a layout removes the bindings? | Yes, with a release note to upgrade the server and each device first. | operator | no | yes | yes |

## Options

<!-- Two rows or more for each choice with hard: yes. One of them does not take for granted what the others do. depends on holds assumption ids, or none -->

| choice | option | depends on | source |
|---|---|---|---|
| C1 | A table `[editors.<name>]` with `to` | none | crates/mu-config/src/layout/builtin.rs |
| C1 | A word of the plan line, such as `to pages` | none | crates/mu-config/src/layout/step.rs |
| C1 | A target that the person picks at run time, with no stored binding | none | none |
| C3 | `name=text` starts a page on `all` | A4 | crates/mu-config/src/reply_form.rs |
| C3 | The editor is off on `all`, and a page starts in another editor | none | none |
| C5 | Each line with no `/` is page text | A2 | none |
| C5 | A mark at the start of a line sends it as a game command | none | none |
| C7 | The `input` and `line` events are the one record, with added history data beside them | A3 | openspec/specs/input-history/spec.md |
| C7 | The `input` event is the only record of a send, with the typed text as metadata | none | openspec/specs/world-sessions/spec.md |
| C8 | One history for each conversation | A1 | https://weechat.org/files/doc/weechat/stable/weechat_user.en.html |
| C8 | One history for all pages | none | none |
| C10 | The draft belongs to the conversation | A5 | crates/mu-drafts/src/lib.rs |
| C10 | The text stays in the editor, and Enter asks a second time after the tab changed | none | none |
| C12 | The `metadata` field of the journal format of `older-streams` | A1 | none |
| C12 | The client holds the destinations and the journal stays as it is | none | none |

## Stored names

<!-- N1, N2. Each thing whose name or key is stored, and what happens for each event. "not supported: <reason>" is an answer -->

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | `to = "<output>"` in `[editors.<name>]` | A rename of the output rewrites `to`, and a rename of the editor moves the table | The binding goes with its layout file | A copy of the layout file holds the same binding | not supported: two outputs never merge | An output placed again with the same name is bound again |
| N2 | The draft of a conversation: world id, editor, names of the conversation | A world rename keeps the id. An editor rename moves the draft. not supported: a rename of a person in the game, so the draft stays under the old names | not supported: a draft has no move | not supported: a draft has no copy | not supported: two conversations never merge | A conversation with the same names shows the draft again, and only Enter sends it |
| N3 | The destination of a history record: the names of the conversation | A world rename keeps the id. not supported: a rename of a person in the game, so older lines stay under the old names | The record stays in its journal | A backup holds it | not supported: two conversations never merge | A conversation with the same names offers the lines again |

## Prior art

<!-- P1, P2. The verdict is adopt, wrap, borrow, build or not-searched. A source is an https link that was opened -->

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | Input text and input history for each conversation in one client | borrow | per buffer input line and command history of a chat client | https://weechat.org/files/doc/weechat/stable/weechat_user.en.html | Each buffer keeps its own history and, by default, its own input text. mu takes the pattern and writes its own code. |

## Walkthrough

- The player runs `/block-place editor as reply below pages` and binds `reply` to `pages`.
- The line below `reply` reads `to Bob`. A click on another tab changes the line to `to Joe`, and the text in `reply` is now the text left for Joe.
- The player types `yes, one moment` and presses Enter. The game gets `page Bob=yes, one moment`, and Up in `reply` brings back `yes, one moment` while Bob's tab is in front.
- The player goes to Joe with Alt+. and leaves half a line for Bob. The tab reads `Bob~`.
- On the tab `all` the line reads `no target · name=text starts a page`, in an informational color. `Jo=meet at the inn` pages Jo, and the pane stays on `all`.
- The player puts another pane in front of `pages`. `reply` still reads `to Bob`, and Enter still pages Bob.
- The player removes `pages`. The line reads `no target`, and Enter sends nothing.

## Risks

<!-- R1, R2. The outcome is tested, designed-out or accepted -->

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A recalled or waiting private line goes to another audience | designed-out | C8 and C10 |
| R2 | An older build does not open the drafts file of the new format | accepted | the project supports no downgrade |
| R3 | The change `older-streams` changes its metadata field before it merges | designed-out | C12: the build starts after the merge |
| R4 | An older build on another device ignores a binding, so its plain editor sends to the world and its Up offers bound lines | accepted | the operator accepted it: the release note says to upgrade each device first |

## Attack

<!-- The session attacks its own record. looked at names the rows and files that you read for the check. found is none, or ids of ## Objections -->

| check | looked at | found |
|---|---|---|
| premise | Options, Stored names, C1, C8, C10, C12, crates/mu-config/src/layout/builtin.rs | O2 |
| old-data | N1, N2, N3, the drafts table in crates/mu-drafts/src/lib.rs, the typed events of today | O1 |
| evidence | C1 to C18 against the replies of the operator, A4 and A5 against their sources | none |
| cells | the hard and notice cells of C1 to C18 | none |
| undecided | Walkthrough, Parts, Risks | none |
| unasked | Problem, Parts, C13, C15, C17 | none |
| prior-art | P1 and the WeeChat user guide | none |
| contradiction | C3 against C5, C7 against C12, C8 against C10 | none |

## Objections

<!-- O1, O2. What the attack found. A point that a builder can settle alone is no objection. against is a row id. The answer is fixed, refuted or accepted. shown is yes or no -->

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C10 | Unsent page text stays in an editor whose binding goes, and Enter sends it to the world | fixed | C10 now says that each text belongs to its target | yes |
| O2 | C1 | An older build ignores a binding and sends a private line to the world | accepted | R4 | yes |

## Not yet specified

<!-- What is still open, as a list. None. when nothing is -->

- A send of several lines from a bound editor: each send key behaves as it does today, with each line or the whole text as page text.
- A long list of names in the label is shortened so that the number of other persons still shows.
- The core sends to the tab that the client showed.
- A saved draft of a conversation shows again only when its tab exists.
