# Proposal

## Why

An output shows old lines and new lines with no sign of the time between them. After the client loads the journal, a page of a minute ago sits directly under pages of the day before. In an output that shows only pages, nothing tells the person that the last page came today.

Issue #890 tracks this change, in Phase 2. The change closes no other issue.

## Terms

The issue calls the new row a divider row. In this project, the word "divider" already names the border between two panes. So the new row is a time divider here, in the settings and in the theme. A boundary is the reason for a time divider: a new date or a reconnect.

## What Changes

- The client model finds each boundary between two lines of a pane one time, when the lower line comes. It gives the boundary to the client as a part of that line.
- The terminal client draws a time divider directly above that line: one row over the width of the pane, with the date, the reconnect or both.
- A new table `[time-dividers]` of a client layer turns each kind off.
- A new theme part `time-divider` styles the row.

## Choices that the owner notices

The words and the form:

- A new date shows as `── Sat 26 Dec ─────`. The year shows only if it changed, as in `── Fri 1 Jan 2027 ─────`.
- A reconnect shows as `── reconnected 09:41, away 13 h ─────`. The time has 24 hours. The time away has one unit, rounded down: `45 min`, `13 h` or `3 d`.
- If the reconnect was on another day than the line below it, the row names that day: `reconnected 25 Dec 20:14`.
- Both boundaries take one row: `── Sat 26 Dec · reconnected 09:41, away 13 h ─────`.
- In a narrow pane, the time away goes first, and then the reconnect if the row also has a date.
- The names of the days and of the months are English, as every text of the client is.
- The status column shows the source bar on the row, because the game did not send it.
- The row is gray, `#7f848e`, as a line of the system is.

When a row shows:

- The date is the one in the local time zone of the client, which the client reads one time at its start.
- A reconnect shows only if the world was away for 5 minutes or more. There is no setting for this limit.
- The time away counts from the first loss, so a failed attempt does not start it again. Several losses between the same two lines add up.
- The server can stop without a sign of the loss in the journal, such as in a crash. The time away then counts from the last thing that the server recorded while the world was connected, such as a line of the game or a sent text.
- The first line of a pane has no row. A pane with only lines of yesterday shows no date.
- A notice of the client gets no row, and the search for a boundary skips it.
- In `main`, the row of a reconnect is directly above the line `🔌 connected`.
- In an output with `worlds`, the date compares lines of any world. The row of a reconnect waits for the next line of its own world and names the world: `alpha/aria reconnected 09:41, away 13 h`.
- Each tab of an output with a group finds its own boundaries, and so does the tab `all`.
- The rows also show in the scrollback.

How a row behaves:

- It scrolls as any other row. The scroll bar still counts lines only.
- A click on it selects nothing. A drag over it copies only the lines.
- `[time-dividers]` holds `date` and `reconnect`, both `true` by default. A change also applies to the lines on the screen.

Not tested: a real loss of many hours, because the tests give the times of the events.

## Differences from the convention of the field

- WeeChat shows a message for a new day and stores no line for it. This change does the same. The message of WeeChat holds a format that the person can set, and here the form is fixed.
- WeeChat also shows the date at the start of a buffer. Here the first line of a pane has no row.
- The heading form `── words ─────` is the one that the help of the client has.
- No client was found that shows a reconnect with the time away as such a row. An IRC client writes lines for it.

## Not in this change

- A row for lines that the person did not see yet. Issue #887 holds it.
- Another color for old lines.
- A column with the time of each line, or the time of a line in the statusline.
- A setting for the 5 minutes, for the format of the date or for the language.
- The Mac app. It gets the boundaries through the same interface later.

## Documentation

The guide `guides/client.md` gets the rows, the table and the theme part. The page `contributing/tui-style.md` gets the new row in its rules, and `glossary.md` gets the entry "time divider" with a line that tells it from the divider between two panes. The guide `guides/layouts.md` gets one sentence for an output with `worlds`. Pull request #889 edits the same pages, so these edits come after it merges.

No command and no `mu` verb changes. The command reference, the decision page Command names and the dictionary in code get no new word.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `client-model`: a line carries the boundary above it, and the core finds it for each pane.
- `output-pane`: the time divider, its words, its place, its scroll and the mouse.
- `client-config`: the table `[time-dividers]`.
- `client-theme`: the part `time-divider`.

## Impact

`mu-config` (the table and the theme part), `mu-proto` and `mu-server` (the table in the reply of the client configuration), `mu-model` (the boundaries, the interface and the time zone), `mu-tui` (the row), `mu-cli` (the time zone and `mu config show`), the tests, the docs and a change note. `mu-model` gets the dependency `jiff`, which the workspace has. The journal and its format do not change.
