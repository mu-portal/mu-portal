# Spec Delta

## ADDED Requirements

### Requirement: When a line counts as seen
A client SHALL tell the core which panes show their newest row, whether its window has the focus, and each use. WHILE the window has the focus and the last use is within the idle time, the core SHALL count each line of these panes as seen. An idle time of 0 SHALL turn off the rule of the use, and `terminal-focus = false` the rule of the focus. A new core SHALL count as used, in a window with the focus.

#### Scenario: A visible pane
- **GIVEN** `alpha/aria` is the current world, and the client says that the pane of `main` shows its newest row
- **WHEN** the game of `alpha/aria` sends a line with the number 10 in the stream `main`
- **THEN** the core reports the position 10 for the stream `main` of `alpha/aria`

#### Scenario: A pane that is scrolled back
- **GIVEN** the client says that no pane shows its newest row
- **WHEN** the game of `alpha/aria` sends a line in the stream `main`
- **THEN** the core reports no position for it

#### Scenario: A window with no focus
- **GIVEN** the client says that its window has no focus, and that the pane of `main` shows its newest row
- **WHEN** the game sends a line, and the client then says that its window has the focus
- **THEN** the core reports the position of the line only after the window has the focus

#### Scenario: A client that nobody uses
- **GIVEN** the idle time is 10 minutes, and the pane of `main` shows its newest row
- **WHEN** a line comes 9 minutes after the last use, another one comes 11 minutes after it, and then the person presses a key
- **THEN** the core reports the first line when it comes, and the second line only after the key

#### Scenario: Both rules are off
- **GIVEN** the client configuration has `idle-minutes = 0` and `terminal-focus = false`, the window has no focus, and the last use is 60 minutes ago
- **WHEN** a line comes to a pane that shows its newest row
- **THEN** the core reports its position

### Requirement: The lines that a pane shows
The core SHALL count as seen only the lines that the tab in front of a pane shows. For the tab `all`, these are the lines that the output shows. For a tab of a stream, these are the lines of that stream. For a tab of persons, the core SHALL count no line as seen. A pane of an output of several worlds SHALL count for a line of each of its worlds, and SHALL NOT count for a prompt.

#### Scenario: A tab of a stream
- **GIVEN** the output `comms` with `show = ["chan-*"]` and `group = "stream"`, its pane shows its newest row, and the tab `chan-public` is in front
- **WHEN** a line comes in the stream `chan-public`, and one in the stream `chan-weather`
- **THEN** the core reports a position for `chan-public` and none for `chan-weather`

#### Scenario: A tab of persons
- **GIVEN** the output `pages` with `show = ["pages"]` and `group = "player"`, its pane shows its newest row, and the tab of `Bob` is in front
- **WHEN** a page of `Bob` comes in the stream `pages`
- **THEN** the core reports no position for `pages`

#### Scenario: A prompt and an output of all worlds
- **GIVEN** `alpha/aria` is the current world, and only the pane of the output `all` with `worlds = ["*"]` shows its newest row
- **WHEN** the game of `beta/bryn` sends the prompt `> ` in a stream that `all` shows
- **THEN** the core reports no position for `beta/bryn`

### Requirement: A read position stops before an unseen line
The core SHALL report, for each stream of a seen line, the number of the last event before the first unseen line of that stream. If none is unseen, it SHALL report the number of the last line of the stream. It SHALL report no position 0. Only a line, a prompt, a custom event, an echo of a script and a lost connection SHALL count, and only if an output shows it. A quiet stream SHALL have a position too.

#### Scenario: An older line in a hidden output
- **GIVEN** the output `main` shows the stream `main` and is visible, the output `log` shows the stream `combat` and is hidden, and line 10 has the streams `combat` and `main` with an omit of `combat` in the output `main`
- **WHEN** line 11 comes in the stream `main`
- **THEN** the core reports the position 9 for the stream `main`, and none for `combat`

#### Scenario: Each line is seen
- **GIVEN** the pane of `main` shows its newest row
- **WHEN** the lines 10 and 11 come in the stream `main`
- **THEN** the core reports the position 11 for the stream `main`

#### Scenario: A typed text
- **GIVEN** the pane of `main` shows its newest row, and the core reported the position 10
- **WHEN** a `typed` event with the number 11 comes
- **THEN** the core reports no new position

#### Scenario: A line that no output shows
- **GIVEN** no output shows the stream `chat`
- **WHEN** line 10 comes in the stream `chat`
- **THEN** the core reports no position for `chat`

### Requirement: The position of the person clears the mark
WHEN the read position of the person covers each line and each lost connection that gave a world its mark, the core SHALL remove the mark. A position SHALL cover an event if it belongs to one of the streams of the event and is not lower than its number. The order of the positions and the lines SHALL NOT matter. A text that came back SHALL keep its mark.

#### Scenario: The person read the line on another client
- **GIVEN** `alpha/aria` is the current world, and line 10 of `beta/bryn` in the stream `main` gave the mark
- **WHEN** the position of the person for the stream `main` of `beta/bryn` becomes 10
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: One of two lines
- **GIVEN** the lines 10 and 12 of `beta/bryn` in the stream `main` gave the mark
- **WHEN** the position of the person becomes 10
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A client that starts
- **GIVEN** the position of the person for the stream `main` of `beta/bryn` is 10, and the journal holds its line 10
- **WHEN** a new core loads the journal and then gets the positions
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: Positions that come before the journal
- **GIVEN** the position of the person for the stream `main` of `beta/bryn` is 10, and the journal holds its line 10
- **WHEN** a new core gets the positions, and then the id of the journal and the line 10
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: Positions that come between two lines of the load
- **GIVEN** the journal holds the lines 9 and 10 of `beta/bryn` in the stream `main`
- **WHEN** a new core loads line 9, gets the position 10 of the person, and then loads line 10
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A text that came back
- **GIVEN** `beta/bryn` has the mark only for a text that the server gave back
- **WHEN** the position of the person covers each event of `beta/bryn`
- **THEN** the snapshot marks `beta/bryn` as unseen

### Requirement: A visit clears the mark on one client
WHEN a world becomes the current world, the core SHALL remove its mark. IF no visible pane showed the unseen line, THEN the core SHALL report no position that covers it. The core SHALL NOT give the mark again for a line that came before the end of the visit.

#### Scenario: A line in a hidden pane
- **GIVEN** the output of the stream `chat` is hidden, line 10 of `beta/bryn` in the stream `chat` gave the mark, and `alpha/aria` is the current world
- **WHEN** the user makes `beta/bryn` and then `alpha/aria` the current world
- **THEN** the snapshot does not mark `beta/bryn` as unseen
- **AND** the core reported no position for the stream `chat` of `beta/bryn`

#### Scenario: A line during a visit that nobody saw
- **GIVEN** `beta/bryn` is the current world, and the window has no focus
- **WHEN** a line of `beta/bryn` comes, and the user then makes `alpha/aria` the current world with no visible pane of `beta/bryn` between the two
- **THEN** the snapshot does not mark `beta/bryn` as unseen, and the core reported no position for the line

### Requirement: A lost connection that no output shows
IF no output shows a disconnect event that gives the mark, THEN the core SHALL count it as seen when any pane of its world counts as seen.

#### Scenario: A layout with no line of the disconnect
- **GIVEN** the output `main` shows only the stream `chat`, and a disconnect of `beta/bryn` with the number 20 in the stream `main` gave the mark
- **WHEN** the user makes `beta/bryn` the current world, and the pane of `main` shows its newest row
- **THEN** the core reports the position 20 for the stream `main` of `beta/bryn`

### Requirement: The core reports its presence
The core SHALL report the device name, the age of the last use, the current world and each new position. The first report of a call SHALL hold each position that the core has. The core SHALL send at most one report each second. IF only the time of the last use changed, THEN it SHALL wait 10 seconds from the report before. It SHALL send nothing while nothing changes.

#### Scenario: Many lines in one second
- **GIVEN** a core that sent a report
- **WHEN** 100 seen lines come within half a second
- **THEN** the core sends one report with the last position, not earlier than one second after the report before

#### Scenario: Only keys
- **GIVEN** a core that sent a report
- **WHEN** the person presses a key each second for 9 seconds, and no line comes
- **THEN** the core sends no report in these 9 seconds
- **AND** it sends one report with the time of the last key when the report before is 10 seconds old

#### Scenario: Nothing changes
- **GIVEN** a core that sent a report
- **WHEN** no line comes and nobody uses the client for 5 minutes
- **THEN** the core sends no report in these 5 minutes

#### Scenario: A new current world
- **GIVEN** the last report of the core is 2 seconds old
- **WHEN** the user makes `beta/bryn` the current world
- **THEN** the core sends a report with `beta/bryn` at once

### Requirement: The core goes on with no presence
IF the server refuses a report for the scope of the caller, THEN the core SHALL send no more reports in its life, and SHALL show no notice. IF a call of the presence ends for another reason, THEN the core SHALL open it again with the waits of the event stream. In both cases, the marks SHALL keep working with the lines that this client saw.

#### Scenario: A device with the scope read
- **GIVEN** a client with the scope `read`
- **WHEN** its pane shows a line of `alpha/aria` that has the mark
- **THEN** its snapshot does not mark `alpha/aria`, it shows no notice, and the position of the person does not change

#### Scenario: A lost connection to the server
- **GIVEN** a core that reported the position 10, and whose connection to the server broke
- **WHEN** the pane shows line 11, and the connection comes back
- **THEN** the first report of the new call holds the position 11

### Requirement: Another journal clears the positions
WHEN the event stream gives a journal with another id, the core SHALL drop each position, each unseen line and each visit of the old one. It SHALL send no position of the old journal after that. It SHALL use a position of the person only for the journal that the position belongs to, also if the position came before that journal.

#### Scenario: A restored journal
- **GIVEN** a core with the position 100 for the stream `main` of `alpha/aria`
- **WHEN** the server gives the journal a new id, and line 5 comes to the visible pane
- **THEN** the next report holds the new id and the position 5

## MODIFIED Requirements

### Requirement: A shown line gives the unseen mark
WHEN a world that is not the current world gets a line of the game, a prompt with visible text, a custom event or an echo event from a script, and an output of the layout of that world shows it in a stream that is neither quiet nor a stream of mu, and nobody saw it yet, the core SHALL mark that world as unseen. An output of a set of worlds SHALL count for a line and not for a prompt.

#### Scenario: A line in main
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line in the stream `main`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A line of another shown stream
- **GIVEN** the output `main` shows the streams `main` and `chat`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line in the stream `chat`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A line that no output shows
- **GIVEN** the output `main` shows only the stream `main`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line in the stream `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A shown line of a quiet stream
- **GIVEN** the output `main` shows the streams `main` and `chat`, the layout makes `chat` quiet, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line in the stream `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A line of a quiet stream and a stream that is not quiet
- **GIVEN** the output `main` shows the streams `main` and `chat`, the layout makes `chat` quiet, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line in the streams `chat` and `main`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A line that only an output of all worlds shows
- **GIVEN** the output `main` shows the stream `main`, the output `all` shows the stream `chat` with `worlds = ["*"]`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line in the stream `chat`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A prompt with text
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends the prompt `> `
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A prompt that no output shows
- **GIVEN** the output `main` shows only the stream `main`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends the prompt `> ` in the stream `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A prompt that only an output of all worlds shows
- **GIVEN** the output `main` shows the stream `main`, the output `all` shows the stream `chat` with `worlds = ["*"]`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends the prompt `> ` in the stream `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A custom event of a script
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** a script of `beta/bryn` records a custom event in the stream `main`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A custom event that no output shows
- **GIVEN** the output `main` shows only the stream `main`, and `alpha/aria` is the current world
- **WHEN** a script of `beta/bryn` records a custom event in the stream `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: An echo event of a script
- **GIVEN** the layout `default`, and `alpha/aria` is the current world
- **WHEN** a script of `beta/bryn` records an echo event in the stream `main`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A line that a visible output of all worlds shows
- **GIVEN** the output `all` shows the stream `chat` with `worlds = ["*"]`, `alpha/aria` is the current world, and the client says that the pane of `all` shows its newest row, that its window has the focus and that it was used now
- **WHEN** the game of `beta/bryn` sends a line in the stream `chat`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

### Requirement: A lost connection gives the unseen mark
WHEN a world that is not the current world gets a disconnect event while the core holds it as connected, the core SHALL mark that world as unseen, whatever the layout shows. IF the core does not hold the world as connected, THEN a disconnect event SHALL NOT mark it. A disconnect that the person saw SHALL NOT mark it.

#### Scenario: The connection drops
- **GIVEN** `alpha/aria` is the current world, and `beta/bryn` connected
- **WHEN** the stream gives a disconnect event of `beta/bryn`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A lost connection that no output shows
- **GIVEN** the output `main` shows only the stream `chat`, `alpha/aria` is the current world, and `beta/bryn` connected
- **WHEN** the stream gives a disconnect event of `beta/bryn` in the stream `main`
- **THEN** the snapshot marks `beta/bryn` as unseen

#### Scenario: A list that is older than a connect
- **GIVEN** `alpha/aria` is the current world, `beta/bryn` disconnected and has no mark, the list of the worlds that the disconnect asked for is still with the server when `beta/bryn` connects again, and its reply says that `beta/bryn` reconnects
- **WHEN** the next list says that `beta/bryn` is connected, and then the stream gives a disconnect event of `beta/bryn`
- **THEN** the core asked for that next list after the old reply
- **AND** the snapshot marks `beta/bryn` as unseen

#### Scenario: A failed attempt to reconnect
- **GIVEN** `beta/bryn` connected and then disconnected, the user made `beta/bryn` and then `alpha/aria` the current world, and `beta/bryn` has no mark
- **WHEN** the stream gives another disconnect event of `beta/bryn`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A world that never connected
- **GIVEN** `alpha/aria` is the current world, and no connect event of `beta/bryn` came
- **WHEN** the stream gives a disconnect event of `beta/bryn`
- **THEN** the snapshot does not mark `beta/bryn` as unseen

#### Scenario: A disconnect that the person saw on another client
- **GIVEN** `alpha/aria` is the current world, `beta/bryn` connected, and a disconnect event of `beta/bryn` with the number 20 in the stream `main` gave the mark
- **WHEN** the read position of the person for the stream `main` of `beta/bryn` becomes 20
- **THEN** the snapshot does not mark `beta/bryn` as unseen
