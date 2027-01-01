# line-notifications Specification

## Purpose

Tells the player about a line of the game that a line rule with `notify` matched. The spec covers which line notifies, when a client shows the notification, its text, and the three ways to show it: a notice in the client, the bell of the terminal and a notification of the desktop.

## Requirements

### Requirement: Only a new line has ways
WHEN the game sends a line to which a rule with `notify` applies, the server SHALL send the ways of the line with its event to each client that is connected at that time. An event that a client reads from the journal SHALL have no way. This holds for the first read of a client, for a read after a lost connection and for a read after a change of the rules.

#### Scenario: A new line and a later read
- **GIVEN** the connected world `alpha/aria` with the rule `me` with `pattern = 'Aria'` and `notify = ["bell", "desktop"]`, and a client that reads the live events
- **WHEN** the game sends `Hi Aria`, and after it a second client reads the events from the first one
- **THEN** the event `Hi Aria` of the first client has the ways `bell` and `desktop`
- **AND** the event `Hi Aria` of the second client has no way

#### Scenario: A rule that comes after the line
- **GIVEN** the connected world `alpha/aria` with no rule that has `notify`, a client that reads the live events, and the game sent `Hi Aria`
- **WHEN** the user adds the rule `me` with `pattern = 'Aria'`, `notify = "bell"` and `stream = "me"`, and runs `mu config reload`
- **THEN** the client reads `Hi Aria` again in the stream `me`, and the event has no way

#### Scenario: A line during a lost connection
- **GIVEN** the connected world `alpha/aria` with the rule `me` with `pattern = 'Aria'` and `notify = "bell"`, and a client that lost its connection to the server
- **WHEN** the game sends `Hi Aria`, and the client then connects again
- **THEN** the pane of `main` shows `Hi Aria`, and the client rings no bell

### Requirement: A line waits two seconds before it notifies
A client SHALL wait 2 seconds after it got a line with a way, by its own clock. IF the line counts as seen at the end of the wait, THEN the client SHALL NOT notify about it. A line counts as seen by the rules of client-model, when this client showed it to the player or a read position of another client covers it. While a journal loads, no line SHALL notify, and the wait SHALL last at least until the load ends.

#### Scenario: Nobody sees the line
- **GIVEN** the window of the client has no focus, and no other client is connected
- **WHEN** the client gets a line of `alpha/aria` with the way `bell` at the time 0 of its clock
- **THEN** the client rings no bell up to the time 1999 milliseconds, and it rings one bell at the time 2000

#### Scenario: The player looks at the pane
- **GIVEN** the window of the client has the focus, the player pressed a key 1 minute ago, and the pane of `main` of `alpha/aria` shows its newest row
- **WHEN** the client gets a line of `alpha/aria` in the stream `main` with the way `bell`
- **THEN** the client rings no bell for the line

#### Scenario: The player comes back in time
- **GIVEN** the window of the client has no focus, and the pane of `main` of `alpha/aria` shows its newest row
- **WHEN** the client gets a line of `alpha/aria` in the stream `main` with the way `bell` at the time 0 of its clock, and the window gets the focus at the time 1500
- **THEN** the client rings no bell for the line

#### Scenario: Another client shows the line
- **GIVEN** the window of the client has no focus
- **WHEN** the client gets the event 10 of `alpha/aria` in the stream `main` with the way `bell` at the time 0 of its clock, and at the time 1200 the server tells it that the player read the stream `main` of `alpha/aria` up to the event 10
- **THEN** the client rings no bell for the line

#### Scenario: A line during a load
- **GIVEN** the window of the client has no focus, and a journal loads
- **WHEN** the client gets a new line of `alpha/aria` with the way `bell` at the time 0 of its clock, and the load ends at the time 5000 milliseconds
- **THEN** the client rings no bell before the time 5000, and it rings one bell at the time 5000

### Requirement: A world notifies one time in ten seconds
After a notification of a world, a client SHALL show the next one of that world 10 seconds later at the earliest, by its own clock. A notification SHALL stand for each line of the world that ended its wait, that does not count as seen and that no earlier notification stood for. It SHALL show the text of the newest of these lines, and it SHALL have the ways of all of them. Each world SHALL have its own time.

#### Scenario: Five lines in a short time
- **GIVEN** the window of the client has no focus
- **WHEN** the client gets the lines `L1`, `L2`, `L3`, `L4` and `L5` of `alpha/aria`, each with the way `bell`, at the times 0, 3000, 4000, 5000 and 6000 milliseconds of its clock
- **THEN** the client shows one notification with the text `L1` at the time 2000
- **AND** it shows one notification with the text `L5 (+3 more)` at the time 12000, and no other one

#### Scenario: A line that is too young
- **GIVEN** the window of the client has no focus, and the client showed a notification of `alpha/aria` at the time 2000 milliseconds of its clock
- **WHEN** the client gets the line `L2` of `alpha/aria` at the time 9000 and the line `L3` at the time 11000, each with the way `bell`
- **THEN** the client shows one notification with the text `L2` at the time 12000, and one with the text `L3` at the time 22000

#### Scenario: Two worlds
- **GIVEN** the window of the client has no focus
- **WHEN** the client gets a line of `alpha/aria` at the time 0 of its clock and a line of `beta/bryn` at the time 500 milliseconds, each with the way `bell`
- **THEN** the client shows a notification of `alpha/aria` at the time 2000 and one of `beta/bryn` at the time 2500

#### Scenario: The ways of several lines
- **GIVEN** the window of the client has no focus, and the client showed a notification of `alpha/aria` at the time 2000 milliseconds of its clock
- **WHEN** the client gets the line `L2` of `alpha/aria` with the way `bell` at the time 3000, and the line `L3` with the way `desktop` at the time 4000
- **THEN** the notification at the time 12000 has the text `L3 (+1 more)` and the ways `bell` and `desktop`

### Requirement: A way that is off does not count
A client SHALL take the ways that its table `[notify]` turns off out of each line. A line with no way left SHALL NOT notify, and it SHALL NOT count in the number of the other lines.

#### Scenario: Only the bell is off
- **GIVEN** the window of the client has no focus, and its configuration has `notify.bell = false`
- **WHEN** the client gets the line `L1` of `alpha/aria` with the way `bell` and the line `L2` with the ways `bell` and `notice` at the time 0 of its clock
- **THEN** at the time 2000 milliseconds the client shows a notification with the text `L2` and the one way `notice`

### Requirement: A waiting line follows its world
IF a world leaves the list of the worlds, or the client gets another journal, THEN the client SHALL drop the lines of that world, or of each world, that still wait. A notification SHALL hold the name that the world has when the client shows it. A change of the rules SHALL NOT drop a line that waits.

#### Scenario: A world goes
- **GIVEN** the window of the client has no focus, and the client got a line of `alpha/aria` with the way `bell` 1 second ago
- **WHEN** the list of the worlds no longer holds `alpha/aria`
- **THEN** the client shows no notification for the line

#### Scenario: A world gets another name
- **GIVEN** the window of the client has no focus, and the client got the line `Hi` of `alpha/aria` with the way `desktop` 1 second ago
- **WHEN** the world gets the name `alpha/bryn`, and 1 more second passes
- **THEN** the client shows a notification of `alpha/bryn` with the text `Hi`

#### Scenario: A change of the rules during the wait
- **GIVEN** the window of the client has no focus, and the client got the line `Hi` of `alpha/aria` with the way `bell` 1 second ago
- **WHEN** a change of a line rule makes the client read its lines again, and 1 more second passes
- **THEN** the client rings one bell

### Requirement: The text of a notification is safe and short
The text of a notification SHALL be the text of the line with no color, with a space for each tab, and without each other control character and each hidden character. IF it is longer than 200 characters, THEN the client SHALL cut it and end it with `…`, so that it has 200 characters at most. IF the notification stands for more lines, THEN ` (+<count> more)` SHALL follow the text.

#### Scenario: Colors and control characters
- **GIVEN** the window of the client has no focus
- **WHEN** the client gets the line ESC `[31mHi` ESC `[0m` BEL ` Aria` with the way `desktop`
- **THEN** the text of the notification is `Hi Aria`

#### Scenario: The longest text
- **GIVEN** the window of the client has no focus
- **WHEN** the client gets a line of 200 `a` characters of `alpha/aria` and a line of 201 `a` characters of `beta/bryn`, each with the way `desktop`
- **THEN** the text of the first notification is the 200 `a` characters
- **AND** the text of the second one is 199 `a` characters and then `…`

#### Scenario: A hidden character
- **GIVEN** the window of the client has no focus
- **WHEN** the client gets the line `Hi`, the character U+202E and ` Aria` with the way `desktop`
- **THEN** the text of the notification is `Hi Aria`

### Requirement: The way notice shows in the statusline
A notification with the way `notice` SHALL show `<world>: <text>` as an info notice in the segment `notice` of the statusline for 5 seconds, whichever world is the current one. A newer info notice SHALL replace it.

#### Scenario: A notice of another world
- **GIVEN** `[statusline]` holds `left = ["notice"]` and `right = []`, and `beta/bryn` is the current world
- **WHEN** the client shows a notification of `alpha/aria` with the text `Bob pages: hi` and the way `notice` at the time 2000 milliseconds of its clock
- **THEN** the row of the statusline holds `alpha/aria: Bob pages: hi` up to the time 6999, and no text of it at the time 7000

### Requirement: The line of the notice goes to an output for the notices
A notification with the way `notice` SHALL also add its text as an info line, with no name of the world, to each output of the world of the line whose table `show` names the stream `notices`, or which has the name `notices` and no `show`. A pattern such as `*` SHALL NOT count as the name. An output `main` with no `show` SHALL NOT get this line. The line SHALL come back after a Reset.

#### Scenario: A layout with an output for the notices
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`, and `beta/bryn` is the current world
- **WHEN** the client shows a notification of `alpha/aria` with the text `Bob pages: hi` and the way `notice`, and the user then runs the command `/world-switch alpha/aria`
- **THEN** the last line of the pane of `notices` is the info line `Bob pages: hi`

#### Scenario: A layout with no output for the notices
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `statusline below editor`, the table of `main` has no `show`, and `alpha/aria` is the current world
- **WHEN** the client shows a notification of `alpha/aria` with the text `Bob pages: hi` and the way `notice`
- **THEN** the pane of `main` shows no info line with `Bob pages: hi`
- **AND** the row of the statusline holds `alpha/aria: Bob pages: hi`

#### Scenario: An output that shows each stream
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `statusline below editor`, the table of `main` has `show = ["*"]`, and `alpha/aria` is the current world
- **WHEN** the client shows a notification of `alpha/aria` with the text `Bob pages: hi` and the way `notice`
- **THEN** the pane of `main` shows no info line with `Bob pages: hi`
- **AND** the row of the statusline holds `alpha/aria: Bob pages: hi`

### Requirement: The way bell rings the terminal
A notification with the way `bell` SHALL write one BEL, the byte 7, to the terminal. The terminal decides what the player hears or sees.

#### Scenario: One bell for several lines
- **GIVEN** the terminal client runs, and its window has no focus
- **WHEN** the client shows a notification of `alpha/aria` that stands for 4 lines with the way `bell`
- **THEN** the client writes exactly one byte 7 to the terminal

### Requirement: The client asks the terminal for OSC 99
Before its first frame, the terminal client SHALL write the query ESC `]99;i=mu:p=?;` ESC `\`, before its device attributes query. IF the whole answer, which starts with ESC `]99;i=mu:p=?;`, comes before the answer to the device attributes query and within 500 milliseconds of the query, THEN the client SHALL use OSC 99 for the way `desktop`, and else OSC 9. No byte of the answer SHALL reach the editor.

#### Scenario: A terminal with OSC 99
- **GIVEN** a terminal that answers the query with ESC `]99;i=mu:p=?;p=title,body` ESC `\` and then answers the device attributes query
- **WHEN** the client starts and draws its first frame
- **THEN** the editor is empty, and the next notification with the way `desktop` uses OSC 99

#### Scenario: A terminal with no answer
- **GIVEN** a terminal that answers only the device attributes query
- **WHEN** the client shows a notification with the way `desktop`
- **THEN** the client writes a sequence that starts with ESC `]9;`, and none that starts with ESC `]99;` after its first frame

### Requirement: The way desktop writes one notification
With OSC 99, a notification with the way `desktop` SHALL write the name of the world as the title and the text as the body, both in Base64, under one id that no other notification of this client has. The name and the text that it writes SHALL hold no control character and no hidden character. With OSC 9, it SHALL write ESC `]9;<world>: <text>` ESC `\`, where `<world>: <text>` starts at its first ASCII letter.

#### Scenario: The sequence OSC 99
- **GIVEN** a terminal client that uses OSC 99 and showed no notification before
- **WHEN** it shows a notification of `alpha/aria` with the text `Hi Aria` and the way `desktop`
- **THEN** it writes ESC `]99;i=mu1:d=0:e=1:p=title;YWxwaGEvYXJpYQ==` ESC `\` and then ESC `]99;i=mu1:d=1:e=1:p=body;SGkgQXJpYQ==` ESC `\`

#### Scenario: The sequence OSC 9
- **GIVEN** a terminal client that uses OSC 9
- **WHEN** it shows a notification of `alpha/aria` with the text `4;1;50` and the way `desktop`
- **THEN** it writes ESC `]9;alpha/aria: 4;1;50` ESC `\`

### Requirement: The client core gives each notification one time
The core that the surfaces share SHALL decide when a notification shows, and SHALL give it to its client with the id and the name of the world, the text, the count of the other lines and the ways. A client SHALL get each notification one time. The core SHALL hold no sequence of a terminal.

#### Scenario: A client takes a notification
- **GIVEN** a core whose client says that its window has no focus, and that got the line `Hi Aria` of `alpha/aria` with the way `desktop` 2 seconds ago
- **WHEN** the client takes the notifications two times
- **THEN** the first take gives one notification with the world `alpha/aria`, the text `Hi Aria`, the count 0 and the way `desktop`
- **AND** the second take gives none
