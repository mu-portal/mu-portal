# Design

## Context

See `proposal.md` for the reason and the terms, and `explore.md` for the choices C1 to C15 and the facts A1 to A5. These facts shape the design:

- `Line` in `crates/mu-model/src/edge.rs` has no time. Each event has `time_ms`, and `on_event` in `crates/mu-model/src/server.rs` takes the events of a load and of a live stream alike, in the order of the journal.
- A pane of the core keeps its lines in chunks (`crates/mu-model/src/state/lines.rs`) and gives them in pages. Each tab of an output with a group is a pane of its own.
- The server records a disconnect also for a failed attempt, and none for a loss that a crash hides.
- The terminal client copies lines of the core into a window and draws them (`crates/mu-tui/src/window.rs`). A change of the look clears the window, and it loads its lines again.
- `rows_of` in `crates/mu-tui/src/pane.rs` gives the rows of a line. The scroll, the question whether all rows fit and the drawing all use it.

## Goals / Non-Goals

**Goals:**

- One place finds a boundary, for each client and for each size of a page.
- A time divider takes part in each count of rows with no second rule for the scroll.

**Non-Goals:**

- A time on each line of the interface. Nothing in this change needs one.
- A change of the journal, of its format or of the events of the API.

## Decisions

### D1: The core finds each boundary when the line comes

The core compares the new line with the state that it keeps for the pane, and keeps the boundary with the line. The new file `crates/mu-model/src/state/dividers.rs` holds the rule.

If each client found the boundaries, each one would need the time and the world of each line, the connect events, and a rule for the first line of a page. That is a second copy of the rule in the Mac app. If the core found them at the read of a page, it would have to read the lines above the page, and it would need the losses of each world at that time.

So a page boundary has no effect, and a line that a client loads late has the same boundary as in the change that announced it.

A line of an event gets a `Stamp`: its time, its date, its world, and the losses of the world up to then. An event with a time outside the range of `jiff` gets no stamp, and neither does a notice. A line with no stamp neither changes the state of the pane nor gets a boundary. The lines of one event have the same stamp, so only the first of them can carry a boundary. An image line always follows a text line of its event, so it carries none.

### D2: The boundary is a field of the line

`Line` gets `divider: Option<Divider>`, with only owned values, as the rule of the interface asks:

- `Divider { day: Option<NewDay>, reconnect: Option<Reconnect> }`. One of the two is always there.
- `NewDay { time_ms: i64, other_year: bool }`, with the time of the line.
- `Reconnect { connected_ms: i64, other_day: bool, away_ms: i64 }`. It holds no world, because `Line::owner` names the world of the line in a shared pane, and only there. A client takes the name from the owner.

The core gives times and facts, and no words. A client formats a time in its own way, so the Mac app can use the format of the system. The flags `other_year` and `other_day` are in the interface because they compare two lines, or a line with an event, that a client does not have.

The line store keeps the boundaries in a `BTreeMap` from the number of the line, beside its chunks. A boundary is rare, so a field in each record would cost memory for each of 100,000 lines. The store drops the entries of a line that it drops. The row of the oldest line that is left stays, because the boundary was true when the line came.

Alternative: a kind of line for a boundary, as a notice has. Then it takes a number, and search, copy, the scroll bar and the count of the capacity must each skip it.

### D3: The program gives the time zone one time

`Setup` gets `zone: jiff::tz::TimeZone`, and `Setup::new` sets UTC. `mu client` reads the zone of the system one time and gives it to the core and to `mu_tui::run`, which has read it alone until now. So the date in a time divider and the date in the search view cannot disagree. A zone that the system does not know becomes UTC, as today.

Alternative: the core gives its zone to the client, so that `run` needs no argument. The interface of the core then holds a type of `jiff`, and a generated binding for the Mac app cannot carry it. The test of the built client in task 3.4 fails if one of the two does not get the zone.

`jiff` becomes a dependency of `mu-model`. It is in the workspace, and `crates/mu-cli/tests/workspace_boundary.rs` gets it in the list of `mu-model`. `on_event` works out the date one time for each event, with `TimeZone::to_datetime`. An event with a time outside the range of `jiff` changes neither the date of a pane nor the losses of its world, and its line carries no boundary.

### D4: The losses of a world are a sum

The core keeps for each world the state of its connection, only from its events: unknown, up, or down since a time. It does not use the state in `World`, because the list of the worlds can change that one.

- The first disconnect after a connect starts a loss. A further disconnect changes nothing, so a failed attempt does not start the time again.
- A connect ends the loss, adds its length to the sum of the world, and becomes the last connect.
- Some kinds of event come only with a connection to the game: a connect, a login, a line, a prompt, a message and an input. The core keeps the time of the last one. The server records the other kinds also with no connection: a typed text, an echo, a custom event and a script error. They do not move that time.
- A connect while the world is up means that the journal holds no sign of the loss. The loss then starts at the time of the last event of a connected world.
- The server waits with the login, for 10 seconds at most, and the write of the login can take 10 seconds more. It records the connect after that, so the welcome text of the game comes before the connect in the journal. So the core also keeps the last silence of more than 20 seconds. If that silence ended 20 seconds or less before a connect with no sign of the loss, the loss starts where the silence starts.
- An event of a connected world in the state unknown means up, because the journal can start in the middle of a connection. A disconnect in the state unknown is a failed attempt of a world that was never up, so it starts no loss.
- A clock that went back gives a loss of 0, so the sum never gets smaller. The core then also forgets the last silence.

A pane keeps for each world the sum at its last line. A line whose world has a sum that is 5 minutes or more higher carries the reconnect. So several short losses between two lines add up, and a line between them starts the count again. The pane also keeps the last date of all its worlds.

Each pane state and each world state goes with a Reset of the journal, before the lines come again. A rename of a block keeps the pane, and with it the state.

### D5: The settings are in the configuration, and the client leaves a part out

`[time-dividers]` follows `[seen]` through `mu-config`, the API, `mu-model` and `mu config show`. The API gets the message `TimeDividers` with `date` and `reconnect`, as the field 22 `time_dividers` of the reply. A reply without it keeps the last values, as for `seen`. `Configuration` in the snapshot gets `dividers: TimeDividers`, the type of `mu-config`.

The core always gives the whole boundary. The client leaves out the part that is off. The setting is one of the look, as the theme is, and the client loads its lines again after each change of the look. So the new value applies to the lines on the screen with no change of the lines themselves.

Alternative: the core leaves the part out in a page. Then the same line reads different before and after a reload, and the core must tell the client to read each pane again.

### D6: A time divider is the first row of its line

`rows_of` gives a list of `LineRow`: `Divider`, or `Text` with the row of the text. A line with a boundary that the settings leave in has `Divider` first. So the scroll, the bottom of the pane and the question whether all rows fit count it with no new code. The scroll bar counts lines and does not change.

The scroll position is a line and a byte, and a time divider has no byte. The pane keeps a flag beside the position, which says that the top row is the time divider of that line. The flag stays with the position when new lines come and when the look changes. A position that moves to the oldest live line, because its own line is gone, loses the flag. `to_top` sets the flag if the oldest line has a time divider. If the line of the position has no time divider any more, the flag does nothing, and the first text row is on top. The method `anchor` gives the position as today.

`Drawn` gets the variant `Divider`. `position` gives none for it, as for a cell of the scroll bar. The code of the mouse then does what the spec asks: a press with no position clears the selection, and a drag with no position does nothing. `copy_text` reads the lines, so it needs no change. `statuses` gives the source bar for it.

A window line, `Shown`, holds the words of its time divider in each length, from the longest to the shortest. The new file `crates/mu-tui/src/time_divider.rs` makes the words and picks the first that fit, because the width is known only at the drawing.

`rule` in `crates/mu-tui/src/entry_view.rs` draws the same form for the help. It measures a label with `unicode-width` and gives a line that can be wider than the area. A pane has the measured widths of the terminal, and its row must end at the last column. So the pane draws the row with `draw_text`, and both take the signs from the same constants.

### D7: The theme part, and no migration

`Part` gets `TimeDivider` with the name `time-divider`, after `SourceBar`. It has no leader, because its words start with `── `.

A client layer is stored data, and the part "Migrations" of the page contributing/stored-data asks for a migration for each change to its format. This change adds one table and one name of a part. Each file that loads today still loads and keeps its meaning, so there is no old form that a step could find. `STEPS` in `crates/mu-server/src/migrate.rs` gets no step.

### What enforces each rule

The tests of the scenarios enforce each requirement. The property test of I1 enforces that pages and changes agree, and the one of I2 that the row stands at its place. `crates/mu-cli/tests/source_rules.rs` enforces that the interface holds only owned values. Review alone enforces that no client finds a boundary, and the text of the docs.

### Telemetry, seams and diagrams

The change adds no entry point, no exit point, no seam and no planned part of the architecture. So it needs no span, no metric, no contract test and no diagram.

## Risks / Trade-offs

- [The date of each event makes the load of a long journal slower] → The core works it out one time for each event, and not for each pane. Task 2.4 measures a load of 100,000 events before and after.
- [The first attempt after a crash fails, so its disconnect looks like the loss, and the time away is too short] → The journal holds no sign that tells the two apart. Not covered.
- [After a crash, the last event of a quiet world can be hours before the real loss, so the time away is too long] → The owner accepted this in C12.
- [An older server sends no `time_dividers`] → The client keeps both kinds on.

## Migration Plan

None, as D7 says. A return to an older build needs a layer with no `[time-dividers]` and no `time-divider`.

## Requirement map

| Requirement | Decision |
|---|---|
| A line names a new date above it | D1, D2, D3 |
| A line names a reconnect above it | D1, D2, D4 |
| Each pane finds its own boundaries | D1, D4 |
| A boundary is a part of its line | D2, D5 |
| A time divider stands above a line with a boundary | D6 |
| The words of a time divider | D2, D6 |
| A reconnect names its world in a pane of many worlds | D2, D6 |
| A narrow pane shortens a time divider | D6 |
| A time divider scrolls as a row and counts as no line | D6 |
| A time divider holds no text to select | D6 |
| The table time-dividers turns each kind of time divider off | D5, D7 |
| The fields of a client layer | D5 |
| The time divider has a style | D7 |

## Reuse

- `crates/mu-model/src/state/dividers.rs` (new) follows the small state files beside it, such as `crates/mu-model/src/state/sight.rs`.
- `crates/mu-tui/src/time_divider.rs` (new) follows `rule` in `crates/mu-tui/src/entry_view.rs` for the form, and `crates/mu-tui/src/search_view.rs` for the format of a time with `jiff`.
- The drawing of the row: `draw_text` in `crates/mu-tui/src/pane.rs`, and `Profile::cut` in `crates/mu-tui/src/width.rs`.
- The table `[time-dividers]`: `Seen` and `SeenRules` in `crates/mu-config/src/layer.rs`, `seen_rules_of` in `crates/mu-model/src/configure.rs`, `SeenRules` in `crates/mu-proto/proto/mu/v1/portal.proto`, and `field_value` in `crates/mu-cli/src/config_verb.rs`.
- The theme part: `SourceBar` in `crates/mu-config/src/theme.rs`.
- The time zone: `crates/mu-tui/src/run.rs`, whose read moves to `crates/mu-cli/src/client.rs`.
- The dates and the units: `jiff`, with `TimeZone::to_datetime`, `strftime` and `SignedDuration`.
- `crates/mu-model/tests/dividers.rs` (new) uses `Rig` of `crates/mu-model/tests/support/mod.rs`, as `crates/mu-model/tests/lines.rs` does.

## Invariants

- I1: For any order of events and any size of a page, the lines of the pages hold the same boundaries as the changes, and their numbers have no gap. Enforced: `crates/mu-model/src/state/lines.rs`. Test: `pages_and_changes_hold_the_same_boundaries`.
- I2: For any lines, width, height and scroll, each time divider on the screen is directly above the first row of its line or is the last row of the screen, and no cell of it has a position. Each line with a boundary whose first row is on the screen below the top row has its time divider directly above. A scroll back by some rows and forward by as many gives the same top row, if the pane reached no end. Enforced: `crates/mu-tui/src/pane.rs`. Test: `a_time_divider_is_at_its_line_for_any_size`.
- I3: A time divider takes one row and draws no cell outside the text area, for any width. Enforced: `crates/mu-tui/src/pane.rs`. Test: `a_time_divider_stays_in_its_row`.

## Not covered

- A crash of the server whose first new attempt fails. The time away then counts from that attempt, because the journal holds no other sign.
- A crash of the server 20 seconds or less after a silence, with a connect in the same 20 seconds. The silence then counts as the time away.
- A first attempt of a world that gets the welcome text and then fails. In the journal it looks like a connection that was lost, so the first connect can carry a reconnect.
- A reconnect in another year than its line. The row shows the day and the month with no year.
- A time zone that changes while the client runs. The client reads it one time, as the search view does.
- A clock of the server that goes back over midnight. Two lines then have dates that go back, and each change of the date gives a row.
- A prompt of a new day with no line after it. A prompt is no line, so the row comes with the next line.
- The oldest line of a pane after the core dropped the lines above it. Its row stays, with no line above.
- A terminal that draws `─` with two cells. The rules between the panes have the same limit.
