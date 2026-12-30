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

### Requirement: The client restores the terminal
The client SHALL turn on mouse capture and bracketed paste at the start. When it exits, it SHALL first turn off mode 2026. Then it SHALL turn off mouse capture, bracketed paste and each mode that it turned on, mode 2027 included. If it pushed kitty keyboard flags, it SHALL pop them. Then it SHALL leave the alternate screen. The panic hook SHALL restore the terminal in the same way.

#### Scenario: The modes at exit
- **GIVEN** a terminal that reports mode 2027 as known and off, so the client turned on mouse capture and mode 2027
- **WHEN** the user presses Ctrl+C and then Enter
- **THEN** the client writes the sequences that turn off mouse capture and mode 2027 before it exits

#### Scenario: Mode 2027 was already on
- **GIVEN** a terminal that reports mode 2027 as on
- **WHEN** the user presses Ctrl+C and then Enter
- **THEN** the client writes the sequence that turns off mouse capture
- **AND** the client writes no sequence that turns off mode 2027

#### Scenario: Bracketed paste at the start and at exit
- **WHEN** the user starts `mu client` and presses Ctrl+C and then Enter
- **THEN** the client writes ESC `[?2004h` before its first frame
- **AND** the client writes ESC `[?2004l` before it exits

#### Scenario: Mode 2026 at exit
- **WHEN** the user presses Ctrl+C and then Enter
- **THEN** the client writes ESC `[?2026l` after its last frame, before the sequences that turn off mouse capture

#### Scenario: A panic in the middle of a frame
- **GIVEN** the client wrote ESC `[?2026h` and did not end the frame
- **WHEN** the panic hook restores the terminal
- **THEN** it writes ESC `[?2026l` first, before the sequence that leaves the alternate screen

### Requirement: The client turns on the kitty keyboard protocol
The startup probe SHALL ask the terminal for its kitty keyboard flags, before the device attributes query. If the terminal answers, the client SHALL push the flag that disambiguates escape codes before its first frame. If the terminal does not answer before the probe stops, the client SHALL push no flag. A late answer SHALL NOT reach the editor.

#### Scenario: A terminal with the protocol
- **GIVEN** a terminal that answers the kitty keyboard query with ESC `[?0u`
- **WHEN** the user starts `mu client` and presses Ctrl+C and then Enter
- **THEN** the client writes ESC `[>1u` before its first frame
- **AND** the client writes ESC `[<1u` before it exits

#### Scenario: A terminal without the protocol
- **GIVEN** a terminal that answers the device attributes query and not the kitty keyboard query
- **WHEN** the user starts `mu client` and presses Ctrl+C and then Enter
- **THEN** the client writes no ESC `[>1u` and no ESC `[<1u`

#### Scenario: Shift+Enter with the protocol
- **GIVEN** the client pushed the kitty keyboard flag, and the editor holds `a`
- **WHEN** the terminal sends ESC `[13;2u` and the user types `b`
- **THEN** the editor holds `a` and `b` on 2 rows
- **AND** the server records no event

#### Scenario: A late answer of the kitty keyboard query
- **GIVEN** a terminal that answers the queries only after the client draws its first frame
- **WHEN** the answers arrive, the kitty keyboard answer among them
- **THEN** the input line stays empty
- **AND** the client writes no ESC `[>1u`

### Requirement: A notice says that a catch-up dropped text
WHEN a catch-up that dropped text ends, the client SHALL show a warning that says that typed text was dropped. Dropped text is a paste with at least one character, or a key that would type a character and runs no entry and no step of a key sequence. A catch-up that a second Reset replaces SHALL pass its dropped text on.

#### Scenario: A line typed across the live point
- **GIVEN** a catch-up runs, and the user typed `page bob=`
- **WHEN** the catch-up ends, and the user then types `secret`
- **THEN** the editor holds `secret`
- **AND** a notice contains `typed text was dropped`

#### Scenario: A dropped paste
- **GIVEN** a catch-up runs, and the user pasted `hello`
- **WHEN** the catch-up ends
- **THEN** a notice contains `typed text was dropped`

#### Scenario: A second Reset
- **GIVEN** a catch-up runs, and the user typed `x`
- **WHEN** a second Reset comes, and its catch-up ends
- **THEN** a notice contains `typed text was dropped`

#### Scenario: A Reset to an empty journal
- **GIVEN** a catch-up runs, and the user typed `x`
- **WHEN** a second Reset comes with the last sequence number 0
- **THEN** a notice contains `typed text was dropped`

#### Scenario: Keys that type no text
- **GIVEN** a catch-up runs, and the user pressed Ctrl+C, Up, Esc, Enter and Ctrl+G, and turned the mouse wheel
- **WHEN** the catch-up ends
- **THEN** no notice contains `typed text was dropped`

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
