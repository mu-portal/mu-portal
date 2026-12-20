# paced-send Specification

## Purpose

A paced send gives several texts to one world, one after the other, with a wait between two texts. The client core runs it, so each client and each later input, such as a file, uses the same send.

## Requirements

### Requirement: A paced send gives its texts in order with a wait
WHEN the core starts a paced send with a world, texts and a wait, it SHALL send the first text to that world. It SHALL send each next text after the server took the text before it and the wait passed since that answer. With a wait of 0, the next text SHALL go at the answer.

#### Scenario: The wait after the answer
- **WHEN** the core starts a paced send to `alpha/aria` with the texts `one` and `two` and the wait 1000 ms
- **THEN** the server gets `one` for `alpha/aria`, and it gets no `two` before its answer to `one`
- **AND** 999 ms after that answer the server still has no `two`, and 1000 ms after it the server gets `two`

#### Scenario: No wait
- **WHEN** the core starts a paced send to `alpha/aria` with the texts `one` and `two` and the wait 0, and the server takes `one`
- **THEN** the server gets `two` with no time between

#### Scenario: The focus moves
- **GIVEN** a paced send to `alpha/aria` has the texts `one` and `two`, and the server did not answer `one` yet
- **WHEN** the focus moves to `beta/bryn`, and the server takes `one`
- **THEN** the server gets `two` for `alpha/aria` after the wait

### Requirement: A paced send has limits
A paced send SHALL take 1 to 10,000 texts and a wait of 0 to 60,000 ms. IF a paced send breaks one of these limits, THEN the core SHALL NOT start it, and it SHALL send nothing.

#### Scenario: The edges of the count
- **WHEN** the core gets a paced send with no text, with 10,000 texts, and with 10,001 texts, each for another world
- **THEN** only the paced send with 10,000 texts starts

#### Scenario: The edges of the wait
- **WHEN** the core gets a paced send with the wait 60,000 ms, and one with the wait 60,001 ms, each for another world
- **THEN** only the first paced send starts

### Requirement: A world has one paced send at a time
IF a paced send to a world runs, or the server did not answer a text of that world yet, THEN the core SHALL NOT start a paced send to that world, and it SHALL give a warning that names the world. A paced send to another world SHALL start. A text of a paced send SHALL NOT wait behind another text of its world.

#### Scenario: A second paced send to the same world
- **GIVEN** a paced send to `alpha/aria` runs
- **WHEN** the core gets a paced send to `alpha/aria`, and one to `beta/bryn`
- **THEN** the paced send to `beta/bryn` starts, and the second one to `alpha/aria` does not
- **AND** a warning has the text `a send to alpha/aria still runs`

#### Scenario: A typed text with no answer
- **GIVEN** the client gave the text `look` for `alpha/aria`, and the server did not answer it yet
- **WHEN** the core gets a paced send to `alpha/aria` with the texts `one` and `two`
- **THEN** the paced send does not start, and a warning has the text `a send to alpha/aria still runs`
- **AND** the server then takes `look`, and it gets no `one`

### Requirement: A paced send needs a connected world
IF the world of a paced send is not in the state `connected`, or the core does not have that world, THEN the core SHALL NOT start the paced send, and it SHALL give a warning that names the world. It SHALL send nothing.

#### Scenario: A world that is down
- **GIVEN** the world `alpha/aria` is in the state `disconnected`
- **WHEN** the core gets a paced send to `alpha/aria`
- **THEN** the paced send does not start, and the server gets no call of `Send`
- **AND** a warning has the text `alpha/aria is not connected`

#### Scenario: A world that the core does not have
- **WHEN** the core gets a paced send to `gamma/gil`, which the server does not list
- **THEN** the paced send does not start, and the server gets no call of `Send`
- **AND** a warning has the text `no world is named gamma/gil`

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

### Requirement: A refusal ends a paced send
IF the server refuses a text of a paced send, THEN the core SHALL end the paced send and drop its other texts. It SHALL give a warning with the count of the texts that the server took, the count of all texts, and the reason of the server. No text of the paced send SHALL wait for the client or go into the history. The kept typed texts SHALL then go.

#### Scenario: The server refuses the second text
- **GIVEN** a paced send to `alpha/aria` has the texts `one`, `two` and `three`, the client gave the text `look`, and the server took `one`
- **WHEN** the server refuses `two` with the reason `down`
- **THEN** a warning has the text `the send stopped: 1 of 3 sent (down)`
- **AND** the server gets no `three`, it gets `look`, and no world has a returned text

#### Scenario: No answer in time
- **GIVEN** a paced send to `alpha/aria` has the texts `one` and `two`
- **WHEN** the server gives no answer to `one` for 30 s
- **THEN** a warning starts with `the send stopped: 0 of 2 sent`, and the server gets no `two`

### Requirement: The end of the stream ends a paced send
WHEN the stream of the server ends while a paced send runs, the core SHALL end the paced send and drop its texts, with a warning that holds the counts. The kept typed texts SHALL wait for the client, by the rules of a send that waited. No text of the paced send SHALL wait for the client, also a text whose answer comes after the end of the stream.

#### Scenario: The server stops
- **GIVEN** a paced send to `alpha/aria` has the texts `one` and `two`, the server took `one`, and the client gave the text `look`
- **WHEN** the stream of the server ends
- **THEN** a warning starts with `the send stopped: 1 of 2 sent`
- **AND** the snapshot names `alpha/aria` as a world with a returned text, and the client gets `look` for its editor

#### Scenario: The stream ends with a text at the server
- **GIVEN** a paced send to `alpha/aria` has the texts `one` and `two`, the server did not answer `one` yet, and the client gave the text `look`
- **WHEN** the stream of the server ends, and the call of `one` then fails
- **THEN** a warning starts with `the send stopped: 0 of 2 sent`
- **AND** the client gets `look` for its editor and no other text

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

### Requirement: A paced send that ends by itself gives no notice
WHEN the server took the last text of a paced send, the core SHALL end the paced send with no notice, and the kept typed texts SHALL go.

#### Scenario: The last text
- **WHEN** the server takes the one text of a paced send to `alpha/aria`
- **THEN** no notice comes, and the snapshot names no paced send

### Requirement: A snapshot names each paced send
A snapshot SHALL name each world with a paced send, with the count of its texts and the number of the text that is with the server or goes next. WHEN a paced send starts, moves to its next text or ends, the core SHALL give the listener a change that names the sends of that world.

#### Scenario: The second of three texts
- **GIVEN** a paced send to `alpha/aria` has 3 texts, and the server took the first one
- **WHEN** the client takes a snapshot
- **THEN** the snapshot names `alpha/aria` with a paced send at text 2 of 3

#### Scenario: A change for each step
- **WHEN** a paced send to `alpha/aria` with 2 texts starts, and the server takes both texts
- **THEN** the listener gets a change that names the sends of `alpha/aria` at the start, at the second text and at the end
