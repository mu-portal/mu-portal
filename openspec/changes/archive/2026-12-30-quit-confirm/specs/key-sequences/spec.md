## MODIFIED Requirements

### Requirement: A key that is not a next key ends the sequence
WHILE a sequence waits, a key that is not one of its next steps SHALL end the wait. That key SHALL do nothing else. This SHALL hold for Esc, for Ctrl+C, for Ctrl+D and for a printable key. So Esc SHALL end the wait and SHALL NOT dismiss the alert bar. The next key after the end SHALL act as usual.

#### Scenario: Esc ends the sequence and keeps the alert
- **GIVEN** the client runs with the built-in keys, and the alert bar shows an error
- **WHEN** the user presses Ctrl+G and Esc
- **THEN** the alert bar still shows the error
- **AND** a second Esc removes the alert bar

#### Scenario: A wrong key does nothing
- **GIVEN** the client runs with the built-in keys and the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user presses Ctrl+G, Q and then types `hi`
- **THEN** the editor holds `hi`
- **AND** the top row shows `[alpha/aria]`

#### Scenario: Ctrl+C ends the sequence and does not quit
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses Ctrl+G and Ctrl+C
- **THEN** the client still runs, and no box with the title `leave the client?` shows
- **AND** a second Ctrl+C opens that box

#### Scenario: Ctrl+D ends the sequence and does not disconnect
- **GIVEN** the client runs with the built-in keys, and `alpha/aria` is the current world and is connected
- **WHEN** the user presses Ctrl+G, W and Ctrl+D
- **THEN** the client still runs, `alpha/aria` is still connected, and no box with the title `leave the client?` shows
