---
name: input-history
mode: short
status: adopted
recall: done
---
# Exploration: input-history

## Problem

Question: How does the input history of each world stay filled across each start of the client, each new journal and each other client, with the journal of the server as the one store?

Why: The history (Up, Down, Ctrl+R, and Ctrl+P and Ctrl+N in the panes) is a list in the memory of the client. It is empty after each start of the client, and a text that the player sent from another client never appears in it. The owner hit this twice. Issue #165 tracks it, and it is the first open item of the Phase 2 plan (#549).

If nothing is done: Each start of the client loses the history, and two clients of one player keep two histories.

- K1: Each world has one history of texts, first in and first out, for all editors and all surfaces (engram ahe19v50yf, design D18 of the change `client-model`). The owner said in round 2 that the decision was made for the game history and that the input history can have other needs, and left the choice open. This change keeps one history for each world, and a later change can add a filter by device (C1).
- K2: The client fills the history from the journal through `SearchLines` with an empty query. The client keeps no file of its own (engram ahe19v50yf). The first direction named the kind `sent`. In round 3 the owner chose a kind of its own for the typed texts (C4).
- K3: The history belongs to `mu-model`, behind the one interface of snapshot, pages and listener. The terminal client only draws (engram k8z6psssy9).
- K4: A typed text that is not sent yet is not part of this change (#378).
- K5: A sent line is never treated as a possible password. The change adds no mask and no filter (engram zvtgrwe9b3).
- K6: From 0.1.0, each change to the format of stored data ships a migration (rule emdksk4pxe).
- K7: #296 will give each API call a scope. A new call must be easy to place in that table.
- K8: Reuse an existing part of the project or a library first (rule 5rk42v8qs1). The paging of the search is the first place to look.

## Facts

| id | fact | source |
|---|---|---|
| F1 | `History` holds at most 1000 entries, oldest first. A push drops an empty text and a text equal to the newest entry, and ends an open walk. | crates/mu-model/src/history.rs |
| F2 | `record` (a send or a client command) and `take_back` (texts of sends that did not go) are the only code that adds to a history. A paced send, and so each quote group, adds nothing. | crates/mu-model/src/state/session.rs, crates/mu-model/src/texts.rs, crates/mu-model/src/commands.rs |
| F3 | `SearchLines` gives events newest first, at most 200 for each call and at most 20,000 examined lines, with `next` to go on. `LINE_KIND_SENT` is an event of the kind `input` from the player. A world that the server does not have is `not_found`. | crates/mu-proto/proto/mu/v1/portal.proto, openspec/specs/line-search/spec.md |
| F4 | The core makes at most one call of `SearchLines` at a time for the search, the lines around a line and the find, with a queue of the requests that wait. It converts the line break of the world to LF in a sent line. | crates/mu-model/src/state/search.rs |
| F5 | `Subscribe` with no position replays the journal from its oldest event, and then gives each new event. A client that resumes on the same journal gets the events after its last one. The journal keeps its id across a restart of the server. A new journal gives a Reset. | openspec/specs/client-connection/spec.md, crates/mu-client/src/events.rs, crates/mu-proto/proto/mu/v1/portal.proto |
| F6 | The answer to a send holds the number of its event in the journal. If a hook dropped the line, it holds none. The sends of one world go one at a time. | crates/mu-client/src/sends.rs, crates/mu-model/src/server.rs |
| F7 | `Send` replaces each LF with the `line_break` of the world, and the journal holds that text. A send in the mode `EachLine` makes one event for each line. A hook can change the text, and the journal holds the changed text (engram yvhm6wzqaj). | openspec/specs/terminal-client/spec.md, crates/mu-model/src/texts.rs |
| F8 | A typed `//x` goes to the game as `/x`, and the history holds `//x`. A text of one line that starts with one `/` is a client command. | crates/mu-model/src/command.rs, crates/mu-model/src/texts.rs |
| F9 | The journal stores the kind and the source of an event as text names, and the hash chain covers them. A changed name breaks the chain of each file. | crates/mu-core/src/event.rs, crates/mu-core/src/journal/migrate.rs |
| F10 | The anti-idle line is an `input` event of the source `system`, so `LINE_KIND_SENT` does not give it. The login line has its own kind. | crates/mu-model/src/server.rs, crates/mu-proto/proto/mu/v1/portal.proto |
| F11 | No client command takes a password or a secret. Passwords live in the secret stores. | openspec/specs/client-commands/spec.md, docs/src/content/docs/contributing/stored-data.md |
| F12 | The terminal client reads the whole history of the world in focus for Ctrl+R, and it reads it again only after returned texts came. No part of a change names the history. | crates/mu-tui/src/model.rs, crates/mu-model/src/edge.rs |

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | A new event kind name in the existing text column needs no migration, because the rows of an old journal do not change and a new build reads them as before. | The change needs a migration of the journal. | tested | F9: `kind` is a `TEXT NOT NULL` column with no check of its values. Rule emdksk4pxe asks that a new build opens the data of an older one, with no downgrade support. | none: the design records this fact, and the migration page holds the rule |
| A2 | A restart of the server and a reconnect of a world do not lose a sent line for a client that runs, because the stream resumes on the same journal. | The history misses the lines of the gap, and the fill must run after each resume. | tested | F5: the journal keeps its id across a restart, and a resume gives each event after the last one of the client. | none: a fact of the code that the spec client-connection holds |
| A3 | The client can tell its own sends from the sends of other clients by the event number in the answer of each `RecordTyped`. | A text of this client comes in twice, or a text of another client never comes in. | tested | F6: each answer holds the number of the event. While a write of a world waits for its answer, the design holds each new event of that world, and the answer decides it. | none: a design fact that the design holds |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Is there one history for each world, or one for each device or pane? | One for each world in this change, as K1 records. The owner asked in round 2 why not one for each device or pane with a search across them, said that the input history can differ from the game history, and left the choice open. A later change can store the device of each sent line once pairing (#572) gives a device an id, and add a filter by device to Ctrl+R, as P2 does. | agent | no | yes | yes |
| C2 | When does the fill run? | When the client starts, after each Reset of a new journal, and for a world when the list of the worlds first gives it. A resume needs no fill, because the stream gives each missed line (A2). | operator | no | yes | yes |
| C3 | How does a text of another client reach a client that runs, and where does it land? | As soon as the stream gives a sent line or a command that this client did not write, it joins the history as the newest entry. An open walk stays on its entry, so Down reaches the new text before the draft. | operator | no | yes | yes |
| C4 | Which texts does the journal keep for the history, and how? | Each text that the player sends or runs as a client command, exactly as the editor held it. The client writes it with the new call `RecordTyped`, and the server writes an event of the new kind `typed` from the player. The game never gets it and no pane shows it. `SearchLines` gets the kind of line `typed`, and the fill reads that kind. The owner chose a kind for commands in round 2, and widened it in round 3 to each typed text, so the history keeps the original input. | operator | yes | yes | yes |
| C5 | How does the history tell a quote group from a typed line? | A quote group is a paced send and no typed text, so it never gets a `typed` event and never enters the history. The fallback of C16 cannot tell them, so after it a group of an old journal is an entry like a typed line. No follow-up issue is needed. | operator | no | yes | yes |
| C6 | What does the player see after a fill that fails? | One warning line with the world and the reason. The history keeps the entries that it has, and the fill runs again after the next resume or Reset. | operator | no | yes | yes |
| C7 | What does the player see while the fill runs? | Up and Ctrl+R give the entries that the history has. The fill lands in one step, older than each entry that the history has. An open walk stays on its entry, and an open Ctrl+R reads the history again and keeps its selected text. No row says that a fill runs. | agent | no | yes | yes |
| C8 | How does a text with line breaks, `//` or a hook come back? | As the editor held it, because the `typed` event holds that text: one entry with its line breaks, `//x` as `//x`, and the text before each hook. | operator | no | yes | yes |
| C9 | Which texts that the history holds today stay in the memory of the client? | The draft that a send during a walk pushes, and the texts of `take_back`. A draft is a text that did not go (#378), and the sent texts of `take_back` got their `typed` event when the player sent them. | agent | no | yes | yes |
| C10 | What does the conversion of the fallback do? | It replaces each `line_break` of the world with LF, as the search does (F4), and gives a sent line of one line that starts with `/` a second `/` (F8). A send in the mode `EachLine` gives one entry for each line, and a line that a hook changed gives the changed text. | agent | no | yes | yes |
| C11 | How do the rule of no repeat and the limit apply in the fill? | The fill reads the newest first and keeps at most 1000 entries. It drops an empty text and a text equal to the next older one, so the result holds what 1000 pushes in journal order hold. It stops at 1000 kept entries or the oldest line. | agent | no | no | yes |
| C12 | How does no text come in twice? | The answer of each `RecordTyped` gives the number of its event. An event with such a number is skipped, from the fill and from the stream. While a `RecordTyped` of a world waits for its answer, the core holds the fill answer and the `typed` events of that world. The fill reads only up to the last event that the core read when it started, and each later event comes live (C3). The entries that the client added before the fill landed stay the newest. | agent | no | no | yes |
| C13 | What happens to the history at a Reset of a new journal? | The history of each world drops its entries and its walk, the texts that the Reset gives back join it, and the fill runs for the new journal. | agent | no | yes | yes |
| C14 | How does the fill share the one call of the search? | The fill is one more user of the call slot of F4. A request of the search view goes before a step of the fill. The worlds fill one after the other. | agent | no | no | yes |
| C16 | What does the fill do with a journal from before this change? | A world with no `typed` event gets its sent lines one time, with the conversion of C10. A world with one `typed` event or more reads only the `typed` events, so the sent lines before its first one are not in the history. | operator | no | yes | yes |
| C15 | What does the change leave out? | A typed text that is not sent yet (#378). A history for each device or pane (C1). A mark of a quoted send, which C4 makes unnecessary for the history. The jump of a pane to a line (#428) and the selection of lines to send again (#504). Any mask or filter for passwords (K5). The open follow-ups #660, #674 and #675. | operator | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | yes | The journal stores the new kind name `typed` (F9). |
| adds | yes | A new API call, a new event kind and the fill in the core. |
| hard | yes | A stored kind name is hard to change (F9). |
| visible | yes | The history survives a restart, and texts of other clients appear. |
| breaks | no | No behavior of today goes away. The history only gains entries. The panes and the search do not show the new kind. |

## Options

| choice | option | depends on | source |
|---|---|---|---|
| C4 | A new event kind `typed` in the journal for each typed text, written by a new call. | A1 | round 3 of the owner |
| C4 | A new event kind `command` for client commands only, and the sent lines for the rest. | A1 | round 2 of the owner, which round 3 replaced |
| C4 | A separate store on the server for the commands, with its own read call. | none | round 2, the option that the owner did not choose. It is a second store with its own rules of migration. |
| C4 | Commands stay in the memory of the client and are gone after a restart. | none | round 1, the recommendation that the owner did not choose |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The kind name `typed` in the column `kind` of the journal | not supported: the hash chain covers the name, so a rename needs a migration that writes a new file, as the journal format 2 did. | A journal file that moves keeps its rows. | A copied journal holds the same rows, and a backup restores them. | Does not apply: two journals do not merge. | A new journal starts with no `typed` event, and the fill gives the history of that journal. |
| N2 | The API names `RecordTyped`, `EVENT_KIND_TYPED` and `LINE_KIND_TYPED` | A field or value keeps its number, and a new name changes only generated code. Before 1.0 the API can change in a minor release. | Does not apply. | Does not apply. | Does not apply. | Does not apply. |

## Prior art

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | Share one command history between sessions that run at the same time | borrow | shell option share history between running sessions | https://zsh.sourceforge.io/Doc/Release/Options.html | `SHARE_HISTORY` imports the new commands of other sessions and appends the typed ones, and the history movement visits both. C3 takes this form, with the journal as the file. |
| P2 | One stored history with the origin of each entry, and a filter by origin in the search | borrow | shell history tool filter search by host or session | https://docs.atuin.sh/configuration/config/ | Atuin keeps one history and filters the search by `global`, `host` or `session`, and the Up key can use another filter than Ctrl+R. This supports C1: one history now, and a filter by device later. |
| P3 | Read the sent lines of a world in pages, newest first | not-searched | none | none | The repository has this part (F4): the call slot, the pages and the conversion of the line break in `crates/mu-model/src/state/search.rs`. |

## Walkthrough

1. The player starts `mu` in a terminal. The stream gives the Reset and the replay. The list of the worlds gives `alpha/aria`, and the fill of `alpha/aria` starts. It reads the `typed` events up to the last event that the core read.
2. Before the fill lands, the player presses Up. The editor does not change, because the history is still empty.
3. The fill lands. Up now gives `pose waves at Bob.`, the newest text sent yesterday, and the next Up gives `/search dragon`.
4. On a laptop, the player sends `+who` to `alpha/aria` with a second client. In the terminal the player is in a walk on `pose waves at Bob.`. The walk stays. Down gives `+who`, and the next Down gives the draft.
5. The server restarts. The stream resumes on the same journal, and nothing changes in the history.
6. A fill that fails shows this line in the pane of notices:

   ```
   ⚠ the input history of alpha/aria did not load: the server did not answer
   ```

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A client command holds a secret, and the journal now keeps it. | designed-out | F11: no client command takes a secret. K5 adds no mask for a sent text. |
| R5 | The journal holds each sent text twice, as the `input` event and as the `typed` event, so it grows faster. | accepted | A typed text is short next to the lines of the game. The owner chose the original input in round 3. |
| R2 | A text of this client comes in twice, because its event comes before the answer of its send. | designed-out | A3: the event waits for the answer of the write of its world. |
| R3 | A world with many game lines and few sent lines needs many calls, because each call examines at most 20,000 lines. | accepted | F3. The fill stops at 1000 entries or the oldest line, and it goes behind each request of the search view (C14). The design names the count of calls as a span attribute. |
| R4 | A `RecordTyped` fails, for example while the client lost the server, and the text is gone from the history after the next restart. | accepted | The text stays in the history while the client runs. A failed record gives no warning, because the send or the command itself ran or gave its own warning. |

## Attack

| check | looked at | found |
|---|---|---|
| premise | C2, C3, C12, A2, A3, F5, F6. C12 takes for granted that the fill knows the last event of the replay, which the Reset gives as `last_seq`. A world that joins later has no replay bound of its own. | O1 |
| old-data | A1, N1, F9, K6. An old journal has no command event, so its fill gives sent lines only. | none |
| evidence | C1 to C6 against the two rounds. The owner did not answer C1 with a choice, so C1 says `agent` and records the words of the owner. C3 came from the yes of round 2 to "each sent line and command of any client joins the history live". | none |
| cells | C4 is hard (N1). C11, C12 and C14 have `notice: no`: they change no screen that the player reads. | none |
| undecided | Walkthrough steps 1 to 6, R1 to R4. A command typed while no world has the focus. | O2 |
| unasked | The new call and kind serve C4, which the owner chose. | none |
| prior-art | P1 and P2 against their pages. | none |
| contradiction | C5 against C3 and C16. A quote group never gets a `typed` event. Only the fallback of an old journal gives groups. C12 against C2: the bound of the fill and the held events cover the same events. | none |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C12 | A world that the list first gives after the load ended has no bound, so its fill and its live lines can overlap. | fixed | At the start of each fill, the core takes as its bound the number of the last event that it read. A live line of that world with a higher number joins at once, and the fill reads only below the bound. | yes |
| O2 | C4 | A command with no world in focus has no world for the journal. | fixed | Today such a command goes into no history (F2). It stays so, and the client records no `typed` event for it. | yes |

## Not yet specified

None.
