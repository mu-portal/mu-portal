## ADDED Requirements

### Requirement: A change of the streams keeps what was read
WHEN the streams of a line that was read change, the server SHALL set the position of each new stream of the line to the number of the line, if the position is lower. It SHALL do so for the person and for each device. A line was read if one of its old streams had a position that was not lower than its number. The server SHALL NOT lower a position. A change of the rules while the server is stopped SHALL have the same effect at the next start.

#### Scenario: A line that was read moves
- **GIVEN** the person has the position 50 for the stream `main` of `alpha/aria` and no other one, and line 40 is `Bob beeps you.` with the one stream `main`
- **WHEN** a new rule gives line 40 the one stream `pages`
- **THEN** the person has the position 40 for the stream `pages`, and no client shows `alpha/aria` with a `*`

#### Scenario: A line that was not read moves
- **GIVEN** the person has the position 50 for the stream `main` of `alpha/aria` and no other one, and line 60 is `Bob beeps you.` with the one stream `main`
- **WHEN** a new rule gives line 60 the one stream `pages`
- **THEN** the person has no position for the stream `pages`

#### Scenario: A line moves below a line that was read
- **GIVEN** the person has the position 50 for the stream `main` and 70 for the stream `pages` of `alpha/aria`, and line 60 has the one stream `main`
- **WHEN** a new rule gives line 60 the one stream `pages`
- **THEN** the person has the position 70 for the stream `pages`, so line 60 counts as read

#### Scenario: An unread line that the change does not touch
- **GIVEN** the person has the position 50 for the stream `main` of `alpha/aria` and no other one, line 30 has the one stream `pages`, line 40 has the streams `pages` and `main`, and line 45 is `Bob beeps you.` with the one stream `main`
- **WHEN** a new rule gives line 45 the one stream `beeps`
- **THEN** the person has the position 45 for the stream `beeps` and no position for the stream `pages`, so line 30 stays unread

#### Scenario: A change while the server is stopped
- **GIVEN** the person has the position 50 for the stream `main` of `alpha/aria` and no other one, line 40 is `Bob beeps you.` with the one stream `main`, and the server stopped
- **WHEN** the user adds the rule `beep` with `pattern = 'beeps you'` and `stream = "pages"`, and the server starts
- **THEN** the person has the position 40 for the stream `pages`
