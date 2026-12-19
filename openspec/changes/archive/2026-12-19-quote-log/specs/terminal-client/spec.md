# Spec Delta

## MODIFIED Requirements

### Requirement: The top row counts the sends that wait
For each world with texts that wait behind the text with the server, the top row SHALL show their count as `(N waiting)` after the world. The count SHALL also hold each typed text that waits for the end of a paced send. It SHALL NOT hold a text of a paced send. For a world with a paced send, the count SHALL come after the mark of the paced send.

#### Scenario: Two lines wait
- **GIVEN** the user pressed Alt+Enter in `alpha/aria` on the lines `one`, `two` and `three`, and the server did not answer `one` yet
- **THEN** the top row shows `[alpha/aria] (2 waiting)`
- **WHEN** the server answers `one` and `two`
- **THEN** the top row shows `[alpha/aria]` with no count

#### Scenario: A typed line behind a paced send
- **GIVEN** a quote of two texts goes to `alpha/aria`, and the server did not answer the first text yet
- **WHEN** the user types `look` and presses Enter
- **THEN** the top row shows `[alpha/aria] (sending 1/2) (1 waiting)`, and the editor is empty
- **AND** after the server takes both texts and `look`, the top row shows `[alpha/aria]` with no count

## ADDED Requirements

### Requirement: The top row shows a paced send
For each world with a paced send, the top row SHALL show `(sending K/N)` after the world, where N is the count of the texts of the paced send and K is the number of the text that is with the server or goes next. WHEN the paced send ends, the top row SHALL show the world with no such mark.

#### Scenario: The steps of a quote of two texts
- **GIVEN** a quote of two texts goes to `alpha/aria`, and the server did not answer the first text yet
- **THEN** the top row shows `[alpha/aria] (sending 1/2)`
- **WHEN** the server takes the first text
- **THEN** the top row shows `[alpha/aria] (sending 2/2)`
- **WHEN** the server takes the second text
- **THEN** the top row shows `[alpha/aria]` with no mark

#### Scenario: A world that is not in focus
- **GIVEN** the client shows the fake worlds `alpha/aria` and `beta/bryn`, a quote of two texts goes to `alpha/aria`, and the server did not answer the first text yet
- **WHEN** the user presses Alt+Right
- **THEN** the top row shows `alpha/aria (sending 1/2)` and `[beta/bryn]`
