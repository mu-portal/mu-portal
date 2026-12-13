# Spec Delta

## ADDED Requirements

### Requirement: The telnet framer takes new settings on an open connection
WHEN the telnet framer gets a new character set, it SHALL decode and encode in that set from then on, and keep its unfinished line. WHEN it gets a new window size and NAWS is on, it SHALL send the new size. The same values SHALL send nothing.

#### Scenario: A new character set
- **GIVEN** a telnet framer in UTF-8 that read `caf`
- **WHEN** it gets ISO-8859-1 and then reads the byte 233 and LF
- **THEN** it gives the line `café`

#### Scenario: A new window size
- **GIVEN** a telnet framer with NAWS on
- **WHEN** it gets a width of 100 and a height of 40
- **THEN** it gives the bytes `IAC SB NAWS 0 100 0 40 IAC SE`

#### Scenario: The same values
- **GIVEN** a telnet framer with NAWS and CHARSET on
- **WHEN** it gets the character set and the window size that it has
- **THEN** it gives no byte

#### Scenario: NAWS is off
- **GIVEN** a telnet framer with NAWS off
- **WHEN** it gets a width of 100 and a height of 40, and then reads `IAC DO NAWS`
- **THEN** the change gives no byte, and the reply to `DO NAWS` holds `IAC SB NAWS 0 100 0 40 IAC SE`

### Requirement: The telnet framer asks the game for a new character set
WHEN the character set changes and the client side of CHARSET is on, the framer SHALL send one CHARSET request with that set. It SHALL keep at most one request open, and SHALL send the latest set after the answer. A rejection SHALL keep the set and give one `telnet` message. A game request that the framer accepts SHALL close its own request.

#### Scenario: The request
- **GIVEN** a telnet framer that sent `WILL CHARSET` and got `DO CHARSET`
- **WHEN** it gets ISO-8859-1
- **THEN** it gives `IAC SB CHARSET REQUEST ;ISO-8859-1 IAC SE`

#### Scenario: CHARSET is off on the client side
- **GIVEN** a telnet framer whose game sent only `WILL CHARSET`
- **WHEN** it gets ISO-8859-1
- **THEN** it gives no byte, and encodes in ISO-8859-1

#### Scenario: The game rejects
- **GIVEN** a telnet framer with an open request for ISO-8859-1
- **WHEN** it reads `REJECTED`
- **THEN** it gives one `telnet` message that names ISO-8859-1, and encodes in ISO-8859-1

#### Scenario: A change while a request is open
- **GIVEN** a telnet framer with an open request for ISO-8859-1
- **WHEN** it gets UTF-8, and then reads `ACCEPTED ISO-8859-1`
- **THEN** it sends no request before the answer, and then one request for `UTF-8`

#### Scenario: Both sides ask
- **GIVEN** a telnet framer with an open request for ISO-8859-1
- **WHEN** it reads a game request for `;ISO-8859-1`, and then `REJECTED`
- **THEN** it replies `ACCEPTED ISO-8859-1`, and gives no `telnet` message

#### Scenario: A rejection while a newer set waits
- **GIVEN** a telnet framer with an open request for ISO-8859-1
- **WHEN** it gets UTF-8, and then reads `REJECTED`
- **THEN** it gives one `telnet` message that names ISO-8859-1, and one request for `UTF-8`
