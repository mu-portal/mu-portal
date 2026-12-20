# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: The entry send-stop ends the paced send of the world in focus`
- TO: `### Requirement: The entry editor-send-stop ends the paced send of the current world`

## MODIFIED Requirements

### Requirement: A text of a paced send is no command and no history
The core SHALL give each text of a paced send to the server as it is. A text that starts with `/` SHALL NOT run as a command. The history of the world SHALL NOT take a text of a paced send.

#### Scenario: A text that starts with a slash
- **WHEN** the core starts a paced send to `alpha/aria` with the one text `/world-switch beta/bryn`
- **THEN** the server gets `/world-switch beta/bryn` for `alpha/aria`, and `alpha/aria` is still the current world

#### Scenario: The history
- **GIVEN** the history of `alpha/aria` ends with `look`
- **WHEN** a paced send to `alpha/aria` with the texts `one` and `two` ends
- **THEN** the history of `alpha/aria` still ends with `look`

### Requirement: A typed text waits for the end of a paced send
WHILE a paced send to a world runs, the core SHALL take a typed text for that world and keep it. WHEN the paced send ends, the core SHALL send the kept texts in the order of their typing, by the rules of a typed text. A typed text for another world SHALL go at once. A command SHALL run at once.

#### Scenario: A typed line during a paced send
- **GIVEN** a paced send to `alpha/aria` has the texts `one` and `two`, and the server did not answer `one` yet
- **WHEN** the client gives the text `look` for `alpha/aria`, and the server then takes `one` and `two`
- **THEN** the core took `look`, and the history of `alpha/aria` ends with `look`
- **AND** the server gets `one`, `two` and `look`, in this order

#### Scenario: Another world
- **GIVEN** a paced send to `alpha/aria` waits for the answer to its first text
- **WHEN** the client gives the text `look` for `beta/bryn`
- **THEN** the server gets `look` for `beta/bryn` before it answers the text of `alpha/aria`

#### Scenario: A command during a paced send
- **GIVEN** a paced send to `alpha/aria` runs, and `alpha/aria` is the current world
- **WHEN** the client gives the text `/world-switch beta/bryn`
- **THEN** `beta/bryn` is the current world, and the paced send still runs

### Requirement: The entry editor-send-stop ends the paced send of the current world
The registry SHALL hold the entry `editor-send-stop` in the group `Editor`. It SHALL take no argument, and it SHALL run as a command. WHEN it runs, the core SHALL end the paced send of the current world and drop the texts that did not go to the server, with a notice that holds the count of the texts that went and the count of all texts. The kept typed texts SHALL then go. IF no paced send of that world runs, THEN the entry SHALL give a warning.

#### Scenario: A stop between two texts
- **GIVEN** a paced send to `alpha/aria`, which is the current world, has the texts `one`, `two` and `three`, and the server took `one`
- **WHEN** the client gives the text `/editor-send-stop` before the wait passed
- **THEN** a notice has the text `the send stopped: 1 of 3 sent`, and the server gets no `two`

#### Scenario: A stop with a text at the server
- **GIVEN** a paced send to `alpha/aria`, which is the current world, has the texts `one` and `two`, and the server did not answer `one` yet
- **WHEN** the client gives the text `/editor-send-stop`, and the server then takes `one`
- **THEN** the notice has the text `the send stopped: 1 of 2 sent`, and the server gets no `two`

#### Scenario: No paced send
- **GIVEN** `alpha/aria` is the current world, and no paced send runs
- **WHEN** the client gives the text `/editor-send-stop`
- **THEN** a warning has the text `no send runs for alpha/aria`

#### Scenario: The paced send of another world goes on
- **GIVEN** a paced send to `alpha/aria` runs, and `beta/bryn` is the current world
- **WHEN** the client gives the text `/editor-send-stop`
- **THEN** the paced send to `alpha/aria` still runs
