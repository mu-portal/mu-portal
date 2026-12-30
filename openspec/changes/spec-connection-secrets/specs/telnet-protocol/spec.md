# Spec Delta

## MODIFIED Requirements

### Requirement: The telnet framer asks the game for a new character set
WHEN the character set changes and the client side of CHARSET is on, the framer SHALL send one CHARSET request with that set. It SHALL keep at most one request open, and SHALL send the latest set after the answer. A rejection SHALL keep the set and give one `telnet` message, which says that mu still uses the set unless a newer set waits. A game request that the framer accepts SHALL close its own request, and a late answer to that request SHALL give no message.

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
- **THEN** it gives one `telnet` message with the text `charset-refused the game refused the character set ISO-8859-1, and mu still uses it`
- **AND** it still encodes text in ISO-8859-1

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
- **THEN** it gives one `telnet` message with the text `charset-refused the game refused the character set ISO-8859-1`, and one request for `UTF-8`

#### Scenario: A late answer to a closed request, and then a rejection
- **GIVEN** a telnet framer that sent a request for ISO-8859-1, then accepted a game request for `;ISO-8859-1`, and then got UTF-8 and sent a request for `UTF-8`
- **WHEN** it reads `ACCEPTED ISO-8859-1`, and then `REJECTED`
- **THEN** it gives no message after `ACCEPTED ISO-8859-1`
- **AND** after `REJECTED`, it gives one `telnet` message with the text `charset-refused the game refused the character set UTF-8, and mu still uses it`
