## ADDED Requirements

### Requirement: A catch-up takes only a quit and its answer
WHILE a catch-up runs, only a key or a key sequence of `client-quit`, and then a key of the confirm context, SHALL act. Each other key SHALL only end a key sequence that waits. Each paste and each mouse event SHALL run nothing. This SHALL hold also before the first list of the worlds ends. A key that would type a character and that runs no entry SHALL count as dropped text, also while a quit waits for its answer.

#### Scenario: Quit during a catch-up
- **GIVEN** `mu client` runs with the built-in keys, and its stream stopped in the middle of the replay
- **WHEN** the user presses Ctrl+C, and then Enter
- **THEN** after the Ctrl+C the box of the catch-up shows `leave? enter yes, esc no`
- **AND** after the Enter the client exits with status 0

#### Scenario: Keys, a paste and the mouse do nothing
- **GIVEN** `mu client` runs, and its stream stopped in the middle of the replay
- **WHEN** the user types `hi`, presses Enter, pastes `hello` and turns the mouse wheel, and then the stream goes on to the live point
- **THEN** the editor is empty, and the pane is at its bottom
- **AND** the server records no player event for `hi` or `hello`

#### Scenario: A key sequence of quit
- **GIVEN** `clients/global.toml` holds `[keys]` with `"leader q" = "client-quit"`, Ctrl+G is the leader key, and a catch-up runs
- **WHEN** the user presses Ctrl+G, Q and Enter
- **THEN** the client exits with status 0

#### Scenario: Esc keeps the client
- **GIVEN** a catch-up runs, the server is not lost, and the user pressed Ctrl+C
- **WHEN** the user presses Esc
- **THEN** the box of the catch-up shows no `leave?`, and the catch-up goes on

#### Scenario: A letter while the quit waits
- **GIVEN** a catch-up runs, and the user pressed Ctrl+C
- **WHEN** the user types `x` and presses Esc, and then the catch-up ends
- **THEN** the client still runs, the editor is empty, and a notice contains `typed text was dropped`

#### Scenario: Keys act after the live point
- **GIVEN** a Reset came with the last sequence number 3
- **WHEN** the event 3 comes, and the user then types `hi`
- **THEN** the editor holds `hi`

### Requirement: No input of a catch-up acts after it
WHILE a catch-up runs, the client SHALL read each key, each paste and each mouse report from the terminal when it arrives. No input of the catch-up SHALL act after the live point, with two exceptions. Dropped text sets the notice and the held send of the two requirements on dropped text. A quit that waits for its answer stays open. WHEN a catch-up starts or ends, the client SHALL end a key sequence that waits.

#### Scenario: A key sequence does not cross the live point
- **GIVEN** a catch-up runs, and the user pressed Ctrl+G
- **WHEN** the catch-up ends, and the user then types `hi`
- **THEN** the editor holds `hi`

#### Scenario: A quit crosses the live point
- **GIVEN** the client runs with the built-in keys, a catch-up runs, and the user pressed Ctrl+C
- **WHEN** the catch-up ends, and the user presses Ctrl+C again
- **THEN** the client still runs, and a box with the title `leave the client?` shows

#### Scenario: More mouse reports than the terminal holds
- **GIVEN** `mu client` runs with the built-in keys, and its stream stopped in the middle of the replay
- **WHEN** the terminal sends 1,000 reports of the mouse wheel, Ctrl+C and Esc, and then the stream goes on to the live point
- **THEN** after the Ctrl+C the box of the catch-up shows `leave? enter yes, esc no`
- **AND** after the live point the editor is empty, and the pane is at its bottom

## MODIFIED Requirements

### Requirement: A catch-up goes on after a lost stream
IF the event stream ends during a catch-up, THEN the catch-up SHALL go on, and the box SHALL show `disconnected` until the resume. The question of a quit that waits for its answer SHALL show in place of it. After the resume, the catch-up SHALL end at the last sequence number that the new stream gives.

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

#### Scenario: A quit while the stream is lost
- **GIVEN** the client runs with the built-in keys, a catch-up runs, the stream ended, and the box of the catch-up shows `disconnected`
- **WHEN** the user presses Ctrl+C, and then Esc
- **THEN** after the Ctrl+C the box shows `leave? enter yes, esc no` and no `disconnected`
- **AND** after the Esc the box shows `disconnected` again

## REMOVED Requirements

### Requirement: Ctrl+C quits the client only
**Reason**: One press of a key opens a confirm box, and no second press ends the client.
**Migration**: The capability `client-quit` holds the new behavior. A person presses Ctrl+C and then Enter or Space.

### Requirement: The first press of a quit shows a hint
**Reason**: The confirm box takes the place of the hint in the alert bar.
**Migration**: The requirements "The confirm box names the lines that the quit drops" and "The confirm box names its keys" of `client-quit` say what shows.

### Requirement: Only quit acts during a catch-up
**Reason**: A quit asks for an answer and has no two presses.
**Migration**: The requirement "A catch-up takes only a quit and its answer" replaces it.

### Requirement: The client reads its input during a catch-up
**Reason**: A quit that waits for its answer now stays open at the start and at the end of a catch-up.
**Migration**: The requirement "No input of a catch-up acts after it" replaces it.
