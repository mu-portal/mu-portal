---
name: change-divider-rows
mode: short
status: adopted
recall: done
---
# Exploration: change-divider-rows

## Problem

Question: How does the client draw a divider row between two adjacent lines of an output when the date changed or the connection to the game was lost between them?

Why: The owner asks for it from daily use (#890). A person who comes back to an output sees the lines of yesterday and of today with no sign between them, and a gap of many hours looks like no gap.

If nothing is done: The person reads old lines as new ones, and has to open the search view to learn the time of a line.

- K1: A divider row is no line. The journal does not store it, search, quote and selection do not see it, and it has no number.
- K2: The format of the stored data does not change.
- K3: The terminal client and the later Mac app use one interface of the client model, and no client finds a boundary a second time.
- K4: Each new setting goes through the client layers.
- K5: The dates come from `jiff`, which the workspace has. There is no date arithmetic by hand.
- K6: The unseen lines (#887), a color for old lines and a time column are not part of the change.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | Each event of a world has its time and comes to the client in the order of the journal, also in a load of the journal | A boundary shows at a wrong place | tested | `on_event` in `crates/mu-model/src/server.rs` takes each event with `time_ms` and `seq`, and a load uses the same function | none: the code holds it |
| A2 | A failed attempt also records a disconnect | The time away can count from the first disconnect with no more care | tested | `on_failed_read` and `end_attempts` in `crates/mu-core/src/session.rs` record a disconnect with no connection before it | none: the code holds it |
| A3 | A server that crashed records no disconnect for its connections | A connect after a connect cannot happen | tested | Only a running session records a disconnect (`record_once` in `crates/mu-core/src/session.rs`), and the next connect records its own event | none: the code holds it |
| A4 | A new table and a new theme part make no old configuration file bad | The change needs a migration step | tested | `ClientLayer` in `crates/mu-config/src/layer.rs` refuses only a field that it does not know, and no name goes away | none: the design holds it |
| A5 | The rows of a pane come from one function | The scroll, the bar and the drawing can disagree about a divider row | tested | `rows_of` in `crates/mu-tui/src/pane.rs` is the only caller of `wrap` for a line, and each count uses it | none: the code holds it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Which words and which form does a row have? | One row over the width of the pane, such as `── Sat 26 Dec ───` and `── reconnected 09:41, away 13 h ───`, with the source bar in the status column. Times have 24 hours. The time away is one unit, rounded down. The year shows only if it changed. A reconnect on another day than the line below names its day | operator | no | yes | yes |
| C2 | How does a person turn the rows off? | The table `[time-dividers]` of a client layer with `date` and `reconnect`, both true by default. A change also applies to the lines on the screen | operator | no | yes | yes |
| C3 | Which time zone decides the date? | The local zone of the client, read one time at the start, as the search view does | operator | no | yes | yes |
| C4 | What shows if both boundaries are between the same two lines? | One row with both, such as `── Sat 26 Dec · reconnected 09:41, away 13 h ───`. In a narrow pane the time away goes first, then the reconnect | operator | no | yes | yes |
| C5 | Does a short loss give a row? | Only from 5 minutes away, with no setting. The time counts from the first loss, so a failed attempt does not start it again. Several losses between the same two lines add up | operator | no | yes | yes |
| C6 | What happens in an output with tabs by player? | Each tab finds its own boundaries, and so does the tab `all` | operator | no | yes | yes |
| C7 | Do the rows show in the scrollback, and who finds them? | Yes. The core finds each boundary one time when the line comes, and keeps it with the line in memory | operator | no | yes | yes |
| C8 | Which theme part has a row? | `time-divider`, with `#7f848e`, for both kinds | operator | no | yes | yes |
| C9 | Does the first line of a pane get a row? | No. A pane with only lines of yesterday shows no date | agent | no | yes | yes |
| C10 | Do the notices of the client count? | No. A notice gets no row, and it is no neighbor | agent | no | yes | yes |
| C11 | What happens in an output with `worlds`? | The date compares lines of any world. A reconnect row waits for the next line of its own world and names the world | agent | no | yes | yes |
| C12 | From when does the time away count after a crash of the server? | From the last event of that world | agent | no | yes | yes |
| C13 | What does the mouse do on a row? | A click selects nothing. A drag over the row copies only the lines | agent | no | yes | yes |
| C14 | How does a row scroll? | As any other row. The scroll bar still counts lines only | agent | no | yes | yes |
| C15 | When do the pages of the docs change? | After #889 merges, because it edits the same pages. The plan and the code do not wait | agent | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | yes | A layer in the configuration directory holds the name of the table, of its fields and of the theme part |
| adds | yes | A pane has no row today that belongs to no line |
| hard | no | The boundaries are only in memory, and a later rename of a name in a layer is one step in `STEPS` of `crates/mu-server/src/migrate.rs` |
| visible | yes | The owner sees the rows |
| breaks | no | Each old layer stays valid, and no name goes away |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The table `time-dividers` with `date` and `reconnect`, and the theme part `time-divider`, in a client layer | One step in `STEPS` of `crates/mu-server/src/migrate.rs` writes the new name into the layers | not supported: each has one place in a layer | A copy of a layer holds the same names and works | Each field merges apart, and the later layer wins | A layer that is deleted and written again works, because the names point at no other data |

## Prior art

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | A sign for a new date between two lines of a scrollback that is no line itself | borrow | day change message between messages of a chat buffer; date separator in the backlog of an IRC client | https://weechat.org/files/doc/weechat/ReleaseNotes-4.2.0.html and https://nightly.halloy.chat/configuration/buffer | WeeChat stored the message as a line at first, and since 0.4.2 it shows it dynamically and stores no line. Halloy has a table of settings for its date separators. Neither page describes a row for a reconnect with the time away |
| P2 | The date of a time in a time zone | adopt | Timestamp to a civil date in a time zone; strftime of a date | https://github.com/burntsushi/jiff/blob/master/crates/jiff/src/civil/date.rs | The workspace has `jiff` already, and the search view uses it. The source was read through Context7 |

## Walkthrough

- The owner starts `mu client` in the morning. The output `main` of `alpha/aria` holds the lines of last evening, a disconnect at 20:41 and a connect at 09:41.
- Directly above the line `🔌 connected` stands one row over the width of the pane: `▎── Sat 26 Dec · reconnected 09:41, away 13 h ─────`. The row is gray.
- The owner scrolls back two days. Above the first line of Friday stands `▎── Fri 25 Dec ─────`.
- An output `pages` with `worlds = ["*"]` shows a page of `beta/bryn` of today under a page of `alpha/aria` of last evening. The row between them has only the date. The next page of `alpha/aria` has a row above it: `▎── alpha/aria reconnected 09:41, away 13 h ─────`.
- The owner drags from the last line of Friday to the first line of Saturday. The copy holds the two lines and no row.
- The owner makes the pane narrow. The row loses `, away 13 h` first, and then the reconnect.
- The network goes away for two minutes. The lines for the disconnect and the connect show, and no row.
- The owner writes `[time-dividers]` with `date = false` into a layer and runs `mu config reload`. The dates go from the lines on the screen too, and the reconnect rows stay.

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A5, C5, C7, C12, N1 | O1 |
| old-data | A4, K2, N1, `crates/mu-config/src/layer.rs` | none |
| evidence | A2, A3, C1 to C15 and the answer of the owner | none |
| cells | C1 to C15 | none |
| undecided | Walkthrough, C2, C3, C4 | O2 |
| unasked | C2, C8, K6 | none |
| prior-art | P1, P2 | none |
| contradiction | C5 against C12, C7 against C2, C9 against C11 | none |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C12 | If the first attempt after a crash fails, its disconnect looks like the loss, so the time away is too short | accepted | The journal holds nothing that tells this disconnect from a real loss, and a sign for it changes the stored data, which K2 forbids. The design lists the case under Not covered | no |
| O2 | C7 | If the client filters the boundaries by the settings and the core finds them, a second client can filter in another way | refuted | The core gives the two parts of a boundary apart, each as a field that is there or not. The setting is one field for each part, so a client only leaves the field out | no |

## Not yet specified

None.
