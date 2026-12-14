# Spec Delta

## ADDED Requirements

### Requirement: Each frame is one synchronized update
WHEN the client draws a frame, it SHALL first write ESC `[?2026h` and send it to the terminal. It SHALL then write the frame and place or hide the cursor. After that, it SHALL write ESC `[?2026l`, also when the begin or the frame failed. After the panic hook ran, the client SHALL write no ESC `[?2026h`.

#### Scenario: A line that scrolls the pane
- **GIVEN** the client shows the greeting of the fake world `alpha/aria`, and the pane is full
- **WHEN** the world sends a line, so the pane scrolls
- **THEN** each cursor move and each show of the cursor in the output of the client comes between an ESC `[?2026h` and the next ESC `[?2026l`

#### Scenario: The end comes after the cursor
- **WHEN** the client draws a frame with the cursor in the editor
- **THEN** it writes ESC `[?2026h` and flushes it before any cell of the frame
- **AND** it writes ESC `[?2026l` after the move of the cursor to the editor

#### Scenario: A frame that fails
- **GIVEN** a terminal that refuses the cells of the frame
- **WHEN** the client draws a frame
- **THEN** the frame ends with the error of the terminal
- **AND** the client writes ESC `[?2026l` after ESC `[?2026h`

#### Scenario: A begin that fails
- **GIVEN** a terminal that refuses each flush
- **WHEN** the client draws a frame
- **THEN** the frame ends with the error of the terminal, and draws no cell
- **AND** the client writes ESC `[?2026l` after ESC `[?2026h`

#### Scenario: No frame after the panic hook
- **GIVEN** the panic hook of the client ran
- **WHEN** the client comes to draw its next frame
- **THEN** it writes no byte, and no ESC `[?2026h`

## MODIFIED Requirements

### Requirement: The client restores the terminal
The client SHALL turn on mouse capture and bracketed paste at the start. When it exits, it SHALL first turn off mode 2026. Then it SHALL turn off mouse capture, bracketed paste and each mode that it turned on, mode 2027 included. If it pushed kitty keyboard flags, it SHALL pop them. Then it SHALL leave the alternate screen. The panic hook SHALL restore the terminal in the same way.

#### Scenario: The modes at exit
- **GIVEN** a terminal that reports mode 2027 as known and off, so the client turned on mouse capture and mode 2027
- **WHEN** the user presses Ctrl+C two times
- **THEN** the client writes the sequences that turn off mouse capture and mode 2027 before it exits

#### Scenario: Mode 2027 was already on
- **GIVEN** a terminal that reports mode 2027 as on
- **WHEN** the user presses Ctrl+C two times
- **THEN** the client writes the sequence that turns off mouse capture
- **AND** the client writes no sequence that turns off mode 2027

#### Scenario: Bracketed paste at the start and at exit
- **WHEN** the user starts `mu client` and presses Ctrl+C two times
- **THEN** the client writes ESC `[?2004h` before its first frame
- **AND** the client writes ESC `[?2004l` before it exits

#### Scenario: Mode 2026 at exit
- **WHEN** the user presses Ctrl+C two times
- **THEN** the client writes ESC `[?2026l` after its last frame, before the sequences that turn off mouse capture

#### Scenario: A panic in the middle of a frame
- **GIVEN** the client wrote ESC `[?2026h` and did not end the frame
- **WHEN** the panic hook restores the terminal
- **THEN** it writes ESC `[?2026l` first, before the sequence that leaves the alternate screen
