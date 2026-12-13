# Spec Delta

## ADDED Requirements

### Requirement: The client draws the replay of the journal once
WHEN a Reset comes with a last sequence number of 1 or more, the client SHALL start a catch-up. The start of the client begins with a Reset. WHILE the catch-up runs, the client SHALL draw no line of the replay. The catch-up SHALL end at the event with that number. The client SHALL then draw its layout with each pane at its bottom.

#### Scenario: The replay at the start
- **GIVEN** a server with the fake world `alpha/aria`, whose journal holds the lines `You say, "line-001"` to `You say, "line-200"`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** the screen shows `You say, "line-200"`
- **AND** the client never wrote `line-001` to the terminal

#### Scenario: The scrollback is whole
- **GIVEN** the client of the scenario "The replay at the start" shows `You say, "line-200"`
- **WHEN** the user presses Alt+Home
- **THEN** the screen shows `You say, "line-001"`

#### Scenario: A Reset in the middle of a session
- **GIVEN** the client shows its layout, and the editor of `alpha/aria` holds `draft`
- **WHEN** a Reset comes with the last sequence number 3, and then the events 1 and 2
- **THEN** the client draws no frame after any of them
- **WHEN** the event 3 comes
- **THEN** the client draws its layout, the pane shows the lines of the events 1 to 3, and the editor holds `draft`

#### Scenario: A world sends a line during the catch-up
- **GIVEN** a Reset came with the last sequence number 3
- **WHEN** the events 1 to 3 come, and then the event 4, which a world sent during the catch-up
- **THEN** the catch-up ends at the event 3
- **AND** the client draws a frame after the event 4, as after each live event

#### Scenario: A journal with no event
- **GIVEN** a server with no world, and a journal that holds no event
- **WHEN** the user starts `mu client`
- **THEN** the top row shows `no worlds`, and a typed `x` goes into the editor

#### Scenario: A Reset to an empty journal during a catch-up
- **GIVEN** a Reset came with the last sequence number 3, and the client read the event 1
- **WHEN** a second Reset comes with the last sequence number 0
- **THEN** the catch-up ends, and the pane of `alpha/aria` shows no line of the first journal

### Requirement: A box shows the progress of a catch-up
WHEN a catch-up runs for 100 milliseconds, the client SHALL draw a framed box in the middle of an empty screen. It SHALL draw the box again every 100 milliseconds. The box SHALL show the title `loading the journal`, a progress bar and `<read> of <all> events`. `<all>` SHALL count the numbers from the oldest to the last sequence number of the catch-up, and `<read>` the ones up to the last event read. Before the box, the screen SHALL keep its last frame.

#### Scenario: The box
- **GIVEN** the client reads a journal with the last sequence number 200 and the oldest sequence number 1, in a terminal of 80 columns and 24 rows
- **WHEN** the stream stops after the event 50, and 100 milliseconds pass
- **THEN** the screen shows a frame with `loading the journal`, and `50 of 200 events` inside it
- **AND** a quarter of the progress bar is full
- **AND** the screen shows no tab, no editor and no statusline, and the terminal cursor is hidden

#### Scenario: The box before the first event
- **GIVEN** a Reset came with the oldest sequence number 901 and the last sequence number 1000
- **WHEN** 100 milliseconds pass with no event
- **THEN** the box shows `0 of 100 events`, and the progress bar is empty

#### Scenario: A short catch-up shows no box
- **GIVEN** a Reset came with the last sequence number 3
- **WHEN** the events 1 to 3 come before 100 milliseconds pass
- **THEN** the first frame after the Reset shows the layout

#### Scenario: A journal that dropped its oldest events
- **GIVEN** a Reset came with the oldest sequence number 901 and the last sequence number 1000
- **WHEN** the client read the event 925, and the box shows
- **THEN** the box shows `25 of 100 events`

#### Scenario: A reply does not draw the layout
- **GIVEN** a catch-up runs, and the box does not show yet
- **WHEN** the reply to the list of the worlds comes
- **THEN** the client draws no frame after it

#### Scenario: The first list ends during a catch-up
- **GIVEN** the client opened the screen, its first list of the worlds did not end yet, and a Reset came with the last sequence number 3
- **WHEN** the list ends with the world `alpha/aria`, and the events 1 to 3 come before 100 milliseconds pass
- **THEN** the first frame after the Reset shows `[alpha/aria]` in the top row

#### Scenario: The smallest screen
- **GIVEN** a catch-up runs in a terminal of 40 columns and 8 rows
- **WHEN** the box shows
- **THEN** the screen shows the whole frame, the title, the bar and the count

#### Scenario: A screen under the minimum
- **GIVEN** a catch-up runs in a terminal of 39 columns and 24 rows
- **WHEN** 100 milliseconds pass
- **THEN** row 1 shows `need 40x8, have 39x24`, and the screen shows no box

### Requirement: Only quit acts during a catch-up
WHILE a catch-up runs, a key or a key sequence of the entry `quit` SHALL run it with its two presses. Each other key SHALL only cancel an armed quit, and end a key sequence that waits. Each paste and each mouse event SHALL do nothing. This SHALL hold also before the first list of the worlds ends. In place of the alert bar, the box SHALL show the hint `press <key> again to quit`. If texts wait for the server, the hint SHALL be `<count> unsent; <key> again quits`.

#### Scenario: Quit during a catch-up
- **GIVEN** `mu client` runs, and its stream stopped in the middle of the replay
- **WHEN** the user presses Ctrl+C
- **THEN** the box shows `press ctrl+c again to quit`
- **WHEN** the user presses Ctrl+C again
- **THEN** the client exits with status 0

#### Scenario: Keys, a paste and the mouse do nothing
- **GIVEN** `mu client` runs, and its stream stopped in the middle of the replay
- **WHEN** the user types `hi`, presses Enter, pastes `hello` and turns the mouse wheel, and then the stream goes on to the live point
- **THEN** the editor is empty, and the pane is at its bottom
- **AND** the server records no player event for `hi` or `hello`

#### Scenario: A key sequence of quit
- **GIVEN** `clients/global.toml` holds `[keys]` with `"leader q" = "quit"`, and a catch-up runs
- **WHEN** the user presses Ctrl+G, Q, Ctrl+G and Q within 2 seconds
- **THEN** the client quits

#### Scenario: Another key cancels the quit
- **GIVEN** a catch-up runs, and the user pressed Ctrl+C
- **WHEN** the user types `x` and presses Ctrl+C
- **THEN** the client does not quit

#### Scenario: The hint with a text that waits
- **GIVEN** the user sent `one`, the server did not answer yet, and a Reset started a catch-up
- **WHEN** the user presses Ctrl+C, and the box shows
- **THEN** the box shows `1 unsent; ctrl+c again quits`

#### Scenario: Keys act after the live point
- **GIVEN** a Reset came with the last sequence number 3
- **WHEN** the event 3 comes, and the user then types `hi`
- **THEN** the editor holds `hi`

### Requirement: The client reads its input during a catch-up
WHILE a catch-up runs, the client SHALL read each key, each paste and each mouse report from the terminal when it arrives. No input of the catch-up SHALL act after the live point. WHEN a catch-up starts or ends, the client SHALL end a key sequence that waits and cancel an armed quit.

#### Scenario: A key sequence does not cross the live point
- **GIVEN** a catch-up runs, and the user pressed Ctrl+G
- **WHEN** the catch-up ends, and the user then types `hi`
- **THEN** the editor holds `hi`

#### Scenario: A quit does not cross the live point
- **GIVEN** a catch-up runs, and the user pressed Ctrl+C
- **WHEN** the catch-up ends, and the user presses Ctrl+C within 2 seconds of the first press
- **THEN** the client does not quit, and the alert bar shows `press ctrl+c again to quit`

#### Scenario: A quit armed before the Reset
- **GIVEN** the user ran `/quit` while lines wait, so the quit waits for its second run
- **WHEN** a Reset starts a catch-up, and the user presses Ctrl+C one time
- **THEN** the client does not quit

#### Scenario: More mouse reports than the terminal holds
- **GIVEN** `mu client` runs, and its stream stopped in the middle of the replay
- **WHEN** the terminal sends 1,000 reports of the mouse wheel and then Ctrl+C
- **THEN** the box shows `press ctrl+c again to quit`
- **WHEN** the stream goes on to the live point
- **THEN** the editor is empty, and the pane is at its bottom

### Requirement: A catch-up ends an edit on the screen
WHEN a catch-up starts, the client SHALL close an open modal. It SHALL end arrange mode and a drag of a border with no save. At the live point, a notice SHALL say that the journal loaded again, so arrange mode or the drag ended. The catch-up SHALL change no editor text and no input history. The texts that wait SHALL still go back to the editor, as after each Reset.

#### Scenario: A Reset in arrange mode
- **GIVEN** the client is in arrange mode, and the user changed the layout
- **WHEN** a Reset with the last sequence number 3 and the events 1 to 3 come
- **THEN** the screen shows the layout from before arrange mode
- **AND** a notice contains `the journal loaded again, so arrange mode ended with no save`

#### Scenario: A Reset during a drag
- **GIVEN** the user holds the left button on a border and moved it
- **WHEN** a Reset starts a catch-up, the user releases the button, and the catch-up ends
- **THEN** a later move of the mouse moves no border
- **AND** a notice contains `the journal loaded again, so the drag ended with no save`

#### Scenario: A Reset with texts that wait
- **GIVEN** the user sent `one`, `two` and `three` to `alpha/aria`, and the server did not answer yet
- **WHEN** a Reset with the last sequence number 3 and the events 1 to 3 come
- **THEN** the editor holds `two`, and Up shows `three`

#### Scenario: A Reset with the list of commands open
- **GIVEN** the list of commands is open
- **WHEN** a Reset with the last sequence number 3 and the events 1 to 3 come
- **THEN** the screen shows the layout with no modal

### Requirement: A catch-up goes on after a lost stream
IF the event stream ends during a catch-up, THEN the catch-up SHALL go on, and the box SHALL show `disconnected` until the resume. The hint of an armed quit SHALL show in place of it. After the resume, the catch-up SHALL end at the last sequence number that the new stream gives.

#### Scenario: The stream ends in the middle
- **GIVEN** a Reset came with the last sequence number 6, and the client read the events 1 and 2
- **WHEN** the stream ends, and the box shows
- **THEN** the box shows `2 of 6 events` and `disconnected`
- **WHEN** the stream resumes with the last sequence number 8
- **THEN** the box shows `2 of 8 events` and no `disconnected`
- **AND** the catch-up ends at the event 8

#### Scenario: The resume has nothing to read
- **GIVEN** a Reset came with the last sequence number 6, the client read the events 1 to 4, and the stream ended
- **WHEN** the stream resumes with the last sequence number 4
- **THEN** the catch-up ends

#### Scenario: The journal dropped events before the resume
- **GIVEN** a Reset came with the last sequence number 6, the client read the events 1 and 2, and the stream ended
- **WHEN** the stream resumes with the last sequence number 9, and its first event is the event 5, because the journal dropped the events 3 and 4
- **THEN** the box shows `5 of 9 events`, and the catch-up ends at the event 9

### Requirement: A resume with no Reset starts no catch-up
WHEN the event stream resumes with no Reset and no catch-up runs, the client SHALL draw each event of the gap as it comes. Each key SHALL act in that time.

#### Scenario: A gap after a lost stream
- **GIVEN** the client read the events 1 to 6, and the stream ended
- **WHEN** the stream resumes with the last sequence number 9, and the event 7 comes
- **THEN** the client draws a frame after the event 7
- **AND** a typed `x` goes into the editor

## MODIFIED Requirements

### Requirement: The client follows the server
If the event stream ends, the client SHALL show `disconnected` in the top row and resume the stream with no gap. After the resume, the top row SHALL no longer show `disconnected`. WHILE a catch-up runs, the box of the catch-up SHALL show `disconnected` in place of the top row.

#### Scenario: A lost stream
- **GIVEN** the client shows `alpha/aria`, and reads the stream through a relay
- **WHEN** the relay cuts the connection and holds
- **THEN** the top row shows `disconnected`
- **WHEN** the relay releases, and a test sends `after the cut` to `alpha/aria` through the API
- **THEN** the screen shows `You say, "after the cut"` on exactly one row
- **AND** the top row no longer shows `disconnected`

#### Scenario: The client resumes before a new event
- **GIVEN** the top row shows `disconnected`
- **WHEN** the stream resumes on the same server, and no world gets a new event
- **THEN** the top row no longer shows `disconnected`
