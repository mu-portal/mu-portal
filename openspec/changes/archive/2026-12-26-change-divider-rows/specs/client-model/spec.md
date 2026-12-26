# Spec Delta

## ADDED Requirements

### Requirement: A line names a new date above it
WHEN a line of an event comes to a pane, and the last line of an event in that pane has another date, the line SHALL carry the time of its event as a new date. It SHALL also say whether the year differs. The date SHALL be the one in the time zone that the client gives at the start of the core. The first line of an event in a pane SHALL carry no new date.

#### Scenario: A line of the next day
- **GIVEN** the time zone is UTC, and the pane of `main` holds a line with the time 2026-12-25 23:59 UTC
- **WHEN** a line with the time 2026-12-26 00:01 UTC comes
- **THEN** the second line carries a new date with that time and the same year
- **AND** the first line carries no new date

#### Scenario: Two lines of one day
- **GIVEN** the time zone is UTC, and the pane of `main` holds a line with the time 2026-12-26 00:01 UTC
- **WHEN** a line with the time 2026-12-26 23:59 UTC comes
- **THEN** the second line carries no new date

#### Scenario: The time zone of the client decides
- **GIVEN** the time zone is 5 hours behind UTC, and the pane of `main` holds a line with the time 2026-12-26 04:00 UTC
- **WHEN** lines with the times 2026-12-26 04:59 UTC and 2026-12-26 05:01 UTC come
- **THEN** only the line of 05:01 carries a new date

#### Scenario: A new year
- **GIVEN** the time zone is UTC, and the pane of `main` holds a line with the time 2026-12-31 23:59 UTC
- **WHEN** a line with the time 2027-01-01 00:01 UTC comes
- **THEN** the second line carries a new date and says that the year differs

#### Scenario: A time that no calendar holds
- **GIVEN** the pane of `main` holds a line of 2026-12-26
- **WHEN** a line comes whose time is the highest number of the format, and then another line of 2026-12-26
- **THEN** neither line carries a new date

### Requirement: A line names a reconnect above it
WHEN a line of a world comes to a pane, and the world was away for 5 minutes or more in all since the last line of that world in that pane, the line SHALL carry a reconnect. The reconnect SHALL hold the time of the last connect, whether that day is not the day of the line, and the time away. The first line of a world in a pane SHALL carry no reconnect.

#### Scenario: A night away
- **GIVEN** the pane of `main` holds a line of the game, and the world lost its connection at 20:41
- **WHEN** the world connects at 09:41 on the next day
- **THEN** the line `connected` carries a reconnect with the time 09:41 and 13 hours away
- **AND** no other line carries a reconnect

#### Scenario: A stream with no line of the system
- **GIVEN** an output shows only the stream `pages` and holds one page, and the world was then away from 20:41 to 09:41
- **WHEN** a page comes at 10:02
- **THEN** the second page carries a reconnect with the time 09:41 and 13 hours away

#### Scenario: Less than 5 minutes
- **GIVEN** the pane of `main` holds a line of the game
- **WHEN** the world loses its connection and connects 299,999 milliseconds later
- **THEN** no line carries a reconnect

#### Scenario: Exactly 5 minutes
- **GIVEN** the pane of `main` holds a line of the game
- **WHEN** the world loses its connection and connects 300,000 milliseconds later
- **THEN** the line `connected` carries a reconnect with 5 minutes away

#### Scenario: Two short losses between two lines
- **GIVEN** an output shows only the stream `pages` and holds one page, and the world was then away two times for 3 minutes
- **WHEN** the next page comes
- **THEN** it carries a reconnect with the time of the second connect and 6 minutes away

#### Scenario: Two short losses with a line between them
- **GIVEN** an output shows only the stream `pages` and holds one page
- **WHEN** the world is away for 3 minutes, a page comes, the world is away for 3 minutes again, and a page comes
- **THEN** no page carries a reconnect

#### Scenario: A failed attempt
- **GIVEN** the pane of `main` holds a line of the game, and the world lost its connection at 20:00
- **WHEN** an attempt fails at 20:04, and the world connects at 20:06
- **THEN** the line `connected` carries a reconnect with 6 minutes away

#### Scenario: The first connect of a world
- **GIVEN** the journal holds no connect of the world
- **WHEN** an attempt fails at 20:00, and the world connects at 21:00
- **THEN** no line carries a reconnect

#### Scenario: A connect with no loss in the journal
- **GIVEN** the world is connected, its last line came at 20:00, and the server stopped with no event for the loss
- **WHEN** the world connects at 22:00
- **THEN** the line `connected` carries a reconnect with 2 hours away

#### Scenario: A welcome text before the connect
- **GIVEN** the world is connected, its last line came at 20:00, and the server stopped with no event for the loss
- **WHEN** the game sends its welcome text from 21:59:40 on, and the world connects at 22:00
- **THEN** the line `connected` carries a reconnect with 2 hours away

#### Scenario: A typed command after a loss with no event
- **GIVEN** the world is connected, its last line came at 20:00, and the server stopped with no event for the loss
- **WHEN** the server records a typed text, an echo and a script error of the world at 21:59, and the world connects at 22:00
- **THEN** the line `connected` carries a reconnect with 2 hours away

#### Scenario: A journal that starts in a connection
- **GIVEN** the oldest event of the journal is a line of the game
- **WHEN** the world loses its connection and connects 5 minutes later
- **THEN** the line `connected` carries a reconnect with 5 minutes away

#### Scenario: A clock that goes back
- **GIVEN** an output shows only the stream `pages` and holds one page, and the world lost its connection at 20:00 and connected at 19:00
- **WHEN** the world is then away for 5 minutes, and the next page comes
- **THEN** the page carries a reconnect with 5 minutes away

#### Scenario: A pane of two worlds
- **GIVEN** an output with `worlds = ["*"]` holds one page of `alpha/aria` and one of `beta/bryn`, and `alpha/aria` was then away for 13 hours
- **WHEN** a page of `beta/bryn` comes, and then one of `alpha/aria`
- **THEN** the page of `beta/bryn` carries no reconnect
- **AND** the page of `alpha/aria` carries a reconnect, and its owner is `alpha/aria`

#### Scenario: A line on a later day than the connect
- **GIVEN** an output shows only the stream `pages` and holds one page, and the world was then away until 2026-12-25 20:14
- **WHEN** the next page comes on 2026-12-26
- **THEN** its reconnect says that the day of the connect is not the day of the line

### Requirement: Each pane finds its own boundaries
The core SHALL compare each line only with the earlier lines of the same pane. The pane of a tab is a pane of its own. A notice of the client SHALL carry no boundary, and the core SHALL skip it in each comparison. An unfinished line SHALL count as no line. WHEN the journal loads again, each line SHALL carry the boundary that it had after the first load.

#### Scenario: Two outputs with different streams
- **GIVEN** the output `main` shows every stream, an output `pages` shows only pages, and both hold a page of 2026-12-25
- **WHEN** a line of the game and then a page come on 2026-12-26
- **THEN** in `main`, the line of the game carries the new date, and the page carries none
- **AND** in `pages`, the page carries the new date

#### Scenario: A tab of a player
- **GIVEN** an output with `group = "player"` holds a page of Bryn and one of Cora, both of 2026-12-25
- **WHEN** a page of Bryn and then one of Cora come on 2026-12-26
- **THEN** both pages carry the new date in the tabs of the two players
- **AND** in the tab `all`, only the page of Bryn carries it

#### Scenario: A notice between two lines
- **GIVEN** the pane of `main` holds a line of 2026-12-25
- **WHEN** a notice of the client comes, and then a line of 2026-12-26
- **THEN** the notice carries no boundary, and the line carries the new date

#### Scenario: A prompt of the next day
- **GIVEN** the pane of `main` holds a line of 2026-12-25
- **WHEN** a prompt comes on 2026-12-26, and then a line
- **THEN** the line carries the new date

#### Scenario: The journal loads again
- **GIVEN** the pane of `main` holds lines of two days, with a loss of 13 hours between them
- **WHEN** the server starts again and sends its journal from the start
- **THEN** the same lines carry the same boundaries as before

### Requirement: A boundary is a part of its line
A boundary SHALL take no line number and SHALL count as no line. The core SHALL give it with its line in the change of the new line and in each page that holds the line, whatever the size of the page. The configuration SHALL hold the two settings of the time dividers, and they SHALL NOT change what a line carries.

#### Scenario: Pages of one line
- **GIVEN** a pane holds 3 lines, and the second one carries a new date
- **WHEN** the client asks for each line in a page of its own
- **THEN** the lines have the numbers 0, 1 and 2, and only the page of the second line holds a boundary

#### Scenario: A change holds the boundary
- **GIVEN** the pane of `main` holds a line of 2026-12-25
- **WHEN** a line of 2026-12-26 comes with no load of the journal
- **THEN** the change that gives the line to the listener holds the new date

#### Scenario: A server that sends no settings
- **GIVEN** the first configuration of the client holds no settings of the time dividers
- **WHEN** a configuration with `date = false` comes, and then one with no settings again
- **THEN** the snapshot has both settings on at first, and `date` off after each of the two configurations

#### Scenario: The settings are off
- **GIVEN** the configuration of the client has `date = false` in the time dividers
- **WHEN** a line of the next day comes
- **THEN** the line carries the new date, and the snapshot has the setting off
