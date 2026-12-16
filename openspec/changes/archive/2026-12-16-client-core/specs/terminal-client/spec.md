# Spec Delta

## ADDED Requirements

### Requirement: A lost stream gives a notice with its cause
WHEN the event stream ends, the client SHALL add one notice of the level error, `the client lost the server: <cause>`. The cause SHALL be `the server closed the stream` for an end with no error, and else the text of the error. WHILE the top row shows `disconnected`, the client SHALL add no second notice of a loss.

#### Scenario: A lost stream through a relay
- **GIVEN** the client shows `alpha/aria`, and reads the stream through a relay
- **WHEN** the relay cuts the connection and holds
- **THEN** the top row shows `disconnected`, and the alert bar shows the notice of the loss
- **AND** after the user presses Esc, the screen shows exactly one line that contains `the client lost the server: `

#### Scenario: The cause of an end with no error
- **GIVEN** the client follows a server, and the top row does not show `disconnected`
- **WHEN** the event stream ends with no error
- **THEN** the notices hold the error line `the client lost the server: the server closed the stream`

#### Scenario: The cause of an error
- **GIVEN** the client follows a server, and the top row does not show `disconnected`
- **WHEN** the event stream ends with the error `unavailable: connection reset`
- **THEN** the notices hold the error line `the client lost the server: unavailable: connection reset`

#### Scenario: A second loss before the stream is back
- **GIVEN** the event stream ended, and the top row shows `disconnected`
- **WHEN** the event stream ends once more before it resumes or starts again
- **THEN** the notices hold exactly one line that contains `the client lost the server: `

#### Scenario: A loss after a resume
- **GIVEN** the event stream ended and resumed, and the notices hold one line of the loss
- **WHEN** the event stream ends once more
- **THEN** the notices hold two lines that contain `the client lost the server: `

#### Scenario: The notice stays after the server starts again
- **GIVEN** the notices hold one line of a loss, and the server starts again with a new journal
- **WHEN** the client reads the events of the new journal
- **THEN** the notices still hold the line of the loss
- **AND** after the user presses Esc, the outputs that show the stream `notices` still show the line

### Requirement: The terminal client limits each call
The terminal client SHALL run each call to the server under the default time limit of `mu-client`, which is 30 seconds.

#### Scenario: The limit of the terminal client
- **WHEN** a test reads the limit of the client that the verb `mu client` gives to the terminal client
- **THEN** the limit is 30 seconds

## MODIFIED Requirements

### Requirement: The sends to a world go in order
The client SHALL send the texts of a world to the server in the order of the keys, from Enter, Alt+Enter and Ctrl+Enter alike. It SHALL send a text of a world only after the server answered the text of that world before it. A key that sends SHALL clear the editor also while an earlier text waits. A text that waits for one world SHALL NOT delay a text for another world. The queue of the sends of `mu-client` SHALL give this order.

#### Scenario: Two sends of Enter
- **GIVEN** the user typed `one` and pressed Enter in `alpha/aria`, and the server did not answer yet
- **WHEN** the user types `two` and presses Enter
- **THEN** the editor is empty, and the client did not send `two` yet
- **AND** after the server answers `one`, the client sends `two`

#### Scenario: A send while lines wait
- **GIVEN** the user pressed Alt+Enter on the lines `one` and `two`, and the server did not answer `one` yet
- **WHEN** the user types `next` and presses Enter or Alt+Enter
- **THEN** the editor is empty
- **AND** the server gets `one`, `two` and `next` in this order, each after the answer for the one before

#### Scenario: A send of each line while a send waits
- **GIVEN** the user typed `one` and pressed Enter in `alpha/aria`, and the server did not answer yet
- **WHEN** the user types `one`, Ctrl+J and `two`, and presses Alt+Enter
- **THEN** the server gets `one`, `one` and `two` in this order, each after the answer for the one before

#### Scenario: A send to another world
- **GIVEN** the user typed `before` and pressed Enter in `alpha/aria`, and the server did not answer yet
- **WHEN** the user presses Ctrl+N, types `one` and presses Enter
- **THEN** the client sends `one` to `beta/bryn` at once

#### Scenario: An answer names its send
- **GIVEN** the user typed `one` and pressed Enter two times in `alpha/aria`, and the server did not answer yet
- **WHEN** the server answers the first send
- **THEN** the client sends the second `one`
- **AND** a second answer for the first send sends nothing
