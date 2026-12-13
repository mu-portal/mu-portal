# Spec Delta

## ADDED Requirements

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
- **GIVEN** a catch-up runs, and the user pressed Ctrl+C, Enter, Up and Ctrl+G, and turned the mouse wheel
- **WHEN** the catch-up ends
- **THEN** no notice contains `typed text was dropped`

### Requirement: The first send after dropped text is held
WHEN the user first sends the editor that had the focus at the end of a catch-up that dropped text, the client SHALL send nothing and keep the editor and the history. A warning SHALL say that the line was not sent and how to send it. The next send SHALL go. A command and a send of another editor SHALL run as usual and leave the hold. With no world in focus at that end, the first send of any editor SHALL be held.

#### Scenario: The first Enter
- **GIVEN** a catch-up dropped `page bob=`, and the editor holds `secret`
- **WHEN** the user presses Enter
- **THEN** no text goes to a world, and the editor holds `secret`
- **AND** a warning contains `not sent` and `press enter again`
- **WHEN** the user presses Enter again
- **THEN** `secret` goes to the world in focus

#### Scenario: Send as lines
- **GIVEN** a catch-up dropped text, and the editor holds two lines
- **WHEN** the user runs `send-lines`
- **THEN** no line goes to a world, and the editor holds the two lines

#### Scenario: A command before the send
- **GIVEN** a catch-up dropped text
- **WHEN** the user runs a command, and then types `look` and presses Enter
- **THEN** the command runs, and `look` does not go to a world

#### Scenario: A send in another world
- **GIVEN** a catch-up dropped text with `alpha/aria` in focus, and its editor holds `secret`
- **WHEN** the user moves the focus to `beta/bryn` and sends `hi`
- **THEN** `hi` goes to `beta/bryn`
- **AND** the first Enter after the focus is back on `alpha/aria` sends nothing

#### Scenario: A catch-up with no world in focus
- **GIVEN** the first list of the worlds did not end, and a catch-up dropped text
- **WHEN** the list ends, and the user types `look` and presses Enter
- **THEN** no text goes to a world

#### Scenario: A catch-up that dropped nothing
- **GIVEN** a catch-up ended, and the user typed nothing during it
- **WHEN** the user types `look` and presses Enter
- **THEN** `look` goes to the world in focus

## MODIFIED Requirements

### Requirement: The client reads its input during a catch-up
WHILE a catch-up runs, the client SHALL read each key, each paste and each mouse report from the terminal when it arrives. No input of the catch-up SHALL act after the live point. Dropped text only sets the notice and the held send of the two requirements on dropped text. WHEN a catch-up starts or ends, the client SHALL end a key sequence that waits and cancel an armed quit.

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

### Requirement: Only quit acts during a catch-up
WHILE a catch-up runs, a key or a key sequence of the entry `quit` SHALL run it with its two presses. Each other key SHALL only cancel an armed quit, and end a key sequence that waits. Each paste and each mouse event SHALL run nothing. This SHALL hold also before the first list of the worlds ends. In place of the alert bar, the box SHALL show the hint `press <key> again to quit`. If texts wait for the server, the hint SHALL be `<count> unsent; <key> again quits`.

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
