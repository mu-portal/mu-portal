---
name: line-notify
mode: full
status: adopted
recall: done
---
# Exploration: line-notify

## Problem

Question: How does a line rule tell the player about a line that it matches, with a notice in the client, the bell of the terminal or a notification of the desktop?

Why: A player who does not read the pane does not learn that a word or a pattern came from a game. The mark `*` of a world tab shows only inside the client, and it does not say which line came.

If nothing is done: A player misses a page or a pose that names the character, unless the player looks at the client.

- K1: A reaction runs one time at most, only for a new line, after the view. It does not run after a change of a rule, a start of the server, a new attach of a client or a restore (decision page "The path of a line").
- K2: The text of a game is not trusted. No control character and no escape sequence of the game reaches the terminal through a notification.
- K3: The event of a notification is in the interface of the client model, because the Mac app shows it through the system later (issue 931).
- K4: The server matches the rule and holds no terminal. The client shows the notification.

## Parts

- The action in a rule: its name, its form and its checks.
- The way of the match from the server to each attached client.
- The decision of the client: show the notification or not.
- The three ways to show it in the terminal client.
- The settings of a device.
- `mu world match`.

## Facts

<!-- F1, F2. The source is a path, a command or a link -->

| id | fact | source |
|---|---|---|
| F1 | The word alert is in use: the alert bar and the command `alert-dismiss` | openspec/specs/client-notices/spec.md |
| F2 | The client model already decides whether a line counts as seen, by the visible pane, the focus of the window and the time of the last use | openspec/specs/client-model/spec.md, "When a line counts as seen" |
| F3 | The read positions of one client reach the others through the server, at most one report each second | crates/mu-client/src/presence.rs |
| F4 | `Hello.last_seq` gives the last event before the stream starts, so a client can tell a new line from an older one | crates/mu-proto/proto/mu/v1/portal.proto |
| F5 | kitty documents OSC 99 with a title, a body in Base64 and a query for support that goes before DA1 | https://sw.kovidgoyal.net/kitty/desktop-notifications/ |
| F6 | iTerm2 documents OSC 9 with one text, and uses OSC 9 ; 4 for a progress bar | https://iterm2.com/documentation-escape-codes.html |
| F7 | WezTerm documents OSC 9 and OSC 777 ; notify ; title ; body | https://wezterm.org/escape-sequences.html |
| F8 | Ghostty documents OSC 9 and OSC 777 | https://ghostty.org/docs/config/reference |
| F9 | foot documents OSC 9, OSC 99 and OSC 777 | https://manpages.debian.org/unstable/foot/foot-ctlseqs.7.en.html |
| F10 | tmux takes the bell of a pane. Its parser handles of OSC 9 only the progress bar and the directory, it knows no OSC 99 and no OSC 777, and `allow-passthrough` is off by default | https://github.com/tmux/tmux/blob/master/input.c |
| F11 | The changelog of Rex for Windows names OSC 9 and OSC 777. Its changelog for the Mac says that programs can notify, and names no sequence in the part that was read | the Rex changelog, windows/0.1.1-preview.54 and mac/0.1.0-preview.13 |
| F12 | A notice in the statusline shows only while its world is the current world, and a notice of no world shows with each world | openspec/specs/client-notices/spec.md |
| F13 | The journal sends each new event on a live channel, and a subscription reads each older event from the store. So a value that only the live event holds reaches no replay | crates/mu-core/src/journal/subscription.rs, crates/mu-core/src/journal/file.rs |
| F14 | The streams of an event are in the event and are no part of the stored event, so an event can hold a value that the journal does not store | crates/mu-core/src/event.rs |
| F15 | The line of a notice stays in the notices output of its own world | openspec/specs/client-notices/spec.md |
| F16 | The startup probe frames only CSI and APC answers, so an answer to an OSC query is input today | crates/mu-tui/src/probe.rs |
| F17 | The terminal library termina 0.4.0 has no notification sequence, and the workspace already has the crate base64 | termina-0.4.0/src/escape/osc.rs, Cargo.toml |
| F18 | The core already leaves hidden characters out of a line that it shows | openspec/specs/client-model/spec.md |

## Assumptions

<!-- A1, A2. The status is open, tested, accepted or broken. The memory is the id of the engram record, or none: <reason> -->

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The read position of another client comes within the wait of 2 seconds | Both clients notify, and nothing else goes wrong | accepted | F3: a client reports at most one time each second | none: a limit of this change |
| A2 | A terminal with OSC 99 answers its query before DA1 | The client uses OSC 9, which kitty and foot also take | tested | F5, F9 | none: the documents of the terminals hold it |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | What does a rule hold? | The action `notify`: a string or a list of the ways `notice`, `bell` and `desktop` | operator | yes | yes | yes |
| C2 | Does a line that the player looks at notify? | No. The rules of the client for a seen line decide | operator | no | yes | yes |
| C3 | What do two attached clients do? | Each one notifies, after a wait of 2 seconds. If the line is seen on any client in that time, no client notifies | operator | no | yes | yes |
| C4 | What is on by default? | No built-in rule has `notify`. Each way is on in each device, and a device can turn each way off | operator | no | yes | yes |
| C5 | Does a match notify later, if no client is attached? | No (decision page "The path of a line") | operator | no | yes | yes |
| C6 | How often can matches notify? | At most one time in 10 seconds for each world on each client, for all three ways. The next one shows the newest line and the count of the others, such as `(+4 more)`. A line that is seen by then does not count | operator | no | yes | yes |
| C7 | What does a notification say? | The name of the world and the text of the line as the screen shows it, with no color and no control character, cut at 200 characters with `…` | operator | no | yes | yes |
| C8 | Where does the notice show? | In the statusline for 5 seconds with each current world, and as a line in the notices output | operator | no | yes | yes |
| C9 | Which sequence does a desktop notification use? | OSC 99 if the terminal answers the query for it at the start, else OSC 9. No list of terminal names | operator | no | yes | yes |
| C10 | What does the client do in a terminal that takes no notification, or in tmux? | It shows nothing and cannot find it out. The guide tells a user of tmux to add `bell` | operator | no | yes | yes |
| C11 | Can a rule notify about each line of a stream? | Not in this change. A follow-up issue holds it | operator | no | yes | yes |
| C12 | What do several rules do that match one line? | They give one notification with all their ways | operator | no | yes | yes |
| C13 | Which line of a capture notifies? | Only the first one | operator | no | yes | yes |
| C14 | How does a device turn a way off? | With a field of the client table `[notify]`, for example `desktop = false` | operator | no | yes | yes |
| C15 | How does `mu world match` show it? | With the flag `--notify`, as `--styles` shows the styles. The output with no flag stays | operator | no | yes | yes |
| C16 | Who matches the rule? | The server, one time for each new line. The live event names the ways, and the journal stores nothing of it | agent | no | no | no |
| C17 | In which notices output does the line of the notice stay? | In the one of the world that sent the line. A layout with no output for the notices shows the notice only in the statusline, because `main` holds the line of the game | operator | no | yes | yes |
| C18 | Which ways does a notification have that stands for several lines? | The ways of all these lines | operator | no | yes | yes |
| C19 | What happens to a line that comes while a client has no connection to the server? | That client does not notify about it, also not after it connects again | operator | no | yes | yes |

## Options

<!-- Two rows or more for each choice with hard: yes. One of them does not take for granted what the others do. depends on holds assumption ids, or none -->

| choice | option | depends on | source |
|---|---|---|---|
| C1 | A list of ways in `notify` | A1 | https://weechat.org/files/doc/weechat/stable/weechat_user.en.html |
| C1 | One field for each way, such as `bell = true` | none | https://irssi.org/documentation/settings/ |
| C1 | `notify = true`, and the device chooses the ways | none | issue 931 asks that the player chooses the way |

## Stored names

<!-- N1, N2. Each thing whose name or key is stored, and what happens for each event. "not supported: <reason>" is an answer -->

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The field `notify` and its words `notice`, `bell` and `desktop` in the files of the user | not supported: a later rename is a breaking change | the rule moves with its file | the copy is a rule of its own | the rule of the later layer replaces the other one | the new rule counts for new lines |
| N2 | The table `[notify]` in a client layer | not supported: a later rename is a breaking change | the table moves with its layer | the copy counts in its own layer | the later layer wins each field | the new table counts after a reload |

## Prior art

<!-- P1, P2. The verdict is adopt, wrap, borrow, build or not-searched. A source is an https link that was opened -->

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | Write a desktop notification from a terminal program | borrow | terminal desktop notification escape sequence | https://opentui.com/docs/core-concepts/notifications/, https://sw.kovidgoyal.net/kitty/desktop-notifications/ | termina has no such sequence. The pattern is a query for OSC 99 and a fallback, with the control characters removed |
| P2 | Notify on a match and stay quiet for a visible line | borrow | chat client highlight beep active window | https://irssi.org/documentation/settings/, https://weechat.org/files/doc/weechat/stable/weechat_user.en.html | irssi has a setting for the active window, and WeeChat has a condition for a displayed buffer. mu has its own rules for a seen line |
| P3 | Limit a flood of bells | borrow | beep flood protection | https://github.com/irssi/scripts.irssi.org/blob/master/scripts/beep_beep.pl | The script drops a beep within a time. mu counts the lines too |

## Walkthrough

- The player writes the rule `my-name` with `notify = ["notice", "desktop"]` into `global.toml`.
- The player runs `mu world match alpha/aria --notify` with two lines. It prints `notice,desktop` TAB `Aria waves.` and TAB `Bob waves.`
- The player runs `mu config reload`. No older line notifies.
- The player goes to another window. Bob writes a pose with the name. After 2 seconds the desktop shows `alpha/aria: Bob smiles at Aria.`
- Four more poses come in the next 8 seconds. Ten seconds after the first notification, one more shows the newest pose with `(+3 more)`.
- The player comes back. The statusline shows nothing any more, and the notices output of `alpha/aria` holds both notices.
- The player sets `desktop = false` in the table `[notify]` of the laptop and reloads. The laptop shows only the notice.

## Risks

<!-- R1, R2. The outcome is tested, designed-out or accepted -->

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | The text of a game sends a command to the terminal | designed-out | C7: no control character stays, and OSC 99 takes Base64 |
| R2 | A text of OSC 9 that starts with a number runs a command of ConEmu | designed-out | The text starts with the name of a world, and a name starts with a letter |
| R3 | A busy channel gives a notification for each line | designed-out | C6 |
| R4 | A replay of the journal notifies again | designed-out | F13, C16 |
| R5 | The text of a game shows on a locked screen | accepted | Only a rule of the player notifies, and a device can turn it off (C4, C14) |
| R6 | The answer to the query of OSC 99 arrives as typed keys | designed-out | F16: the framer of the probe learns this answer |

## Attack

<!-- The session attacks its own record. looked at names the rows and files that you read for the check. found is none, or ids of ## Objections -->

| check | looked at | found |
|---|---|---|
| premise | C1 to C19, N1, N2, and the guide on a seen line | O1 |
| old-data | F13, F14, C5, C16. The journal stores nothing new, and no older line notifies | none |
| evidence | C1 to C15 against the two rounds with the operator, A1, A2 | none |
| cells | C16 to C19 | none |
| undecided | each line of the walkthrough, R1 to R6 | O2 |
| unasked | the parts against issue 931 | none |
| prior-art | P1 to P3 and their pages | none |
| contradiction | C7 and C17, C6 and C3 | O2 |

## Objections

<!-- O1, O2. What the attack found. A point that a builder can settle alone is no objection. against is a row id. The answer is fixed, refuted or accepted. shown is yes or no -->

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C2 | A terminal that does not report its focus counts as a window with the focus. Then a line in a visible pane gives no notification until the idle time ends, 10 minutes by default. tmux reports the focus only with `focus-events on`, and Rex does not report a change to another session | accepted | docs/src/content/docs/guides/client.md, "When a line counts as seen" | yes |
| O2 | C6 | A line can come just before the limit of 10 seconds ends, so its wait of 2 seconds is not over when the next notification shows | fixed | A notification holds only lines whose wait is over. A younger line goes into the next one | no |

## Not yet specified

None.
