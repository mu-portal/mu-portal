# Spec Delta

## ADDED Requirements

### Requirement: A time divider stands above a line with a boundary
WHEN a pane draws a line that carries a boundary, it SHALL draw one row, the time divider, directly above the first row of that line. The row SHALL start with `── `, the words and one space, and `─` SHALL fill the rest of the text area. The status column SHALL show the source bar on the row. A line with a new date and a reconnect SHALL have one row for both.

#### Scenario: A new date
- **GIVEN** a pane 30 columns wide holds a line of 2026-12-25 and a line of 2026-12-26
- **WHEN** the pane renders
- **THEN** the row between the two lines is `── Sat 26 Dec ` and then `─` up to the last column
- **AND** the status column of that row has `▎`

#### Scenario: A reconnect
- **GIVEN** a pane holds a line of the game, and the world was then away from 06:41 to 09:41 of the same day
- **WHEN** the world connects
- **THEN** the row above the line `connected` starts with `── reconnected 09:41, away 3 h ─`

#### Scenario: Both boundaries
- **GIVEN** a pane holds a line of 2026-12-25, and the world was then away for 13 hours up to 2026-12-26 09:41
- **WHEN** the world connects
- **THEN** one row above the line `connected` starts with `── Sat 26 Dec · reconnected 09:41, away 13 h ─`

#### Scenario: A line far back
- **GIVEN** a pane holds 5000 lines, and the line 100 carries a new date
- **WHEN** the user scrolls to the top and then forward to the line 100
- **THEN** the time divider is directly above that line

### Requirement: The words of a time divider
A new date SHALL show as the short day, the day of the month and the short month, with the year only if the year differs. A reconnect SHALL show as `reconnected`, its time with 24 hours, and `away` with one unit, rounded down: minutes under an hour, hours under a day, and days from then on. A reconnect on another day than its line SHALL show the day before the time. ` · ` SHALL stand between a date and a reconnect.

#### Scenario: A new year in the row
- **GIVEN** a pane holds a line of 2026-12-31
- **WHEN** a line of 2027-01-01 comes
- **THEN** the row above it starts with `── Fri 1 Jan 2027 ─`

#### Scenario: The units of the time away
- **GIVEN** a world that was away for 5 minutes, for 59 minutes and 59 seconds, for 60 minutes, for 23 hours and 59 minutes, for 24 hours and for 80 hours
- **WHEN** the row of each reconnect shows
- **THEN** the rows hold `away 5 min`, `away 59 min`, `away 1 h`, `away 23 h`, `away 1 d` and `away 3 d`

#### Scenario: A reconnect on another day
- **GIVEN** an output of pages, and a world that connected on 2026-12-25 20:14 after 3 hours away
- **WHEN** its next page comes on 2026-12-26
- **THEN** the row above the page starts with `── Sat 26 Dec · reconnected 25 Dec 20:14, away 3 h ─`

### Requirement: A reconnect names its world in a pane of many worlds
WHERE the lines of a pane name their owner, the words of a reconnect SHALL start with the id of its world and one space.

#### Scenario: A row that names its world
- **GIVEN** an output with `worlds = ["*"]`, and `alpha/aria` was away for 13 hours up to 09:41
- **WHEN** the next line of `alpha/aria` comes to the output on the day of the line before it
- **THEN** the row above it starts with `── alpha/aria reconnected 09:41, away 13 h ─`

### Requirement: A narrow pane shortens a time divider
IF the words of a time divider and their `── ` do not fit in the text area, THEN the pane SHALL leave out the time away. IF they still do not fit, and the row has a date, THEN it SHALL leave out the reconnect. IF the words that are left do not fit, THEN the pane SHALL cut them at the last column. The time divider SHALL always take one row.

#### Scenario: Each step of a narrow pane
- **GIVEN** a line with a new date and a reconnect, whose words are `Sat 26 Dec · reconnected 09:41, away 13 h`
- **WHEN** the text area has 44, 43, 33, 32 and 12 columns
- **THEN** the row is `── Sat 26 Dec · reconnected 09:41, away 13 h` in 44 columns
- **AND** it is `── Sat 26 Dec · reconnected 09:41 ─────────` in 43 columns, and `── Sat 26 Dec · reconnected 09:41` in 33 columns
- **AND** it is `── Sat 26 Dec ──────────────────` in 32 columns, and `── Sat 26 De` in 12 columns

#### Scenario: A reconnect alone in a narrow pane
- **GIVEN** a line that carries only a reconnect
- **WHEN** the text area has 10 columns
- **THEN** its row is `── reconne`

### Requirement: A time divider scrolls as a row and counts as no line
A time divider SHALL count as a row of the pane for each scroll, for the bottom of the pane and for the question whether all rows fit. It SHALL NOT count as a line for the scroll bar. A time divider that is the top row SHALL stay the top row after a resize and after new lines. IF a setting then removes it, THEN the first row of its line SHALL be the top row.

#### Scenario: Scroll by one row onto a time divider
- **GIVEN** a pane 3 rows high at the bottom, whose top row is the first row of a line with a time divider
- **WHEN** the user scrolls back by one row, and then forward by one row
- **THEN** the top row is first the time divider and then the first row of that line

#### Scenario: A resize with a time divider at the top
- **GIVEN** a scrolled pane whose top row is a time divider
- **WHEN** the pane gets another width
- **THEN** the top row is still that time divider

#### Scenario: New lines with a time divider at the top
- **GIVEN** a scrolled pane whose top row is a time divider
- **WHEN** the game sends new lines
- **THEN** the top row is still that time divider

#### Scenario: The oldest line has a time divider
- **GIVEN** a pane that dropped its oldest lines, and whose oldest line now carries a new date
- **WHEN** the user scrolls to the top
- **THEN** the top row is the time divider of that line

#### Scenario: A time divider that takes the last free row
- **GIVEN** a pane 3 rows high that holds 2 one-row lines
- **WHEN** a third line with a time divider comes
- **THEN** the pane shows a scroll bar, and its last row is the third line

#### Scenario: The scroll bar counts lines
- **GIVEN** a pane 10 rows high that holds 100 one-row lines, each but the first with a time divider, scrolled so that line 50 is at the top
- **WHEN** the pane renders
- **THEN** the thumb of the scroll bar is in the middle rows of the last column

#### Scenario: The setting goes off with a time divider at the top
- **GIVEN** a scrolled pane whose top row is a time divider with only a date
- **WHEN** the client gets a configuration with `date = false`
- **THEN** the top row is the first row of the line that was under the time divider

### Requirement: A time divider holds no text to select
A cell of a time divider SHALL map to no position. A press on it SHALL start no selection and SHALL remove the selection of the pane. A drag over it SHALL leave the end of the selection where it is. The text of a copy SHALL hold no part of a time divider.

#### Scenario: A click on a time divider
- **GIVEN** a pane with a selection and a time divider on the screen
- **WHEN** the user clicks on the time divider
- **THEN** the pane has no selection, and nothing goes to the clipboard

#### Scenario: A drag across a time divider
- **GIVEN** a pane with the line `one`, a time divider and the line `two` below it
- **WHEN** the user presses on the first letter of `one`, moves over the time divider and releases on the last letter of `two`
- **THEN** the clipboard gets `one`, a line break and `two`
