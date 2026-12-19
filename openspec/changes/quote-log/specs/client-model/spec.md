# Spec Delta

## ADDED Requirements

### Requirement: A search can ask for the IC lines
A client SHALL be able to start a search for the IC lines, in place of a search for kinds of line, and to open the IC lines around an event. The core SHALL then call the server with the field `ic` set and no kind, for the first call and for each later call for more lines. A page of such lines SHALL give lines of the game only.

#### Scenario: The call of a search for IC lines
- **WHEN** the client starts a search for `alpha/aria` with the text `dragon` and the IC lines
- **THEN** the server gets a call for `alpha/aria` with the query `dragon`, `ic` set and no kind

#### Scenario: The next page
- **GIVEN** a search for the IC lines of `alpha/aria`, whose first answer names where the next call goes on
- **WHEN** the client asks for more lines of the search
- **THEN** the server gets a call with `ic` set, from that place

#### Scenario: A search for kinds stays as it was
- **WHEN** the client starts a search for `alpha/aria` with the kind of the lines of the game
- **THEN** the server gets a call with that kind and no `ic`

#### Scenario: Older IC lines
- **GIVEN** the client opened the IC lines around an event, and they hold the events 40 to 60
- **WHEN** the client asks for older lines
- **THEN** the server gets a call with `ic` set and `before` equal to 40

## MODIFIED Requirements

### Requirement: The core reads the lines around a line
WHEN a client opens the lines around an event of a world, the core SHALL call the server for the 100 lines that end with that event, and then for the 100 lines after it. Each call SHALL have an empty query and both kinds, or the IC lines. The core SHALL give a change that names the lines around a line. The core SHALL hold the lines around one line, and they SHALL NOT end a search. IF the world does not show, THEN the core SHALL make no call and SHALL keep the lines around a line as they are.

#### Scenario: The two calls
- **WHEN** the client opens the lines around the event 50 of `alpha/aria`
- **THEN** the server gets a call for `alpha/aria` with an empty query, `before` equal to 51 and the limit 100
- **AND** after its answer, the server gets a call with `after` equal to 50 and the limit 100

#### Scenario: A world that does not show
- **GIVEN** the server no longer lists `beta/bryn`
- **WHEN** the client opens the lines around the event 50 of `beta/bryn`
- **THEN** the server gets no call, and the snapshot holds no lines around a line

#### Scenario: The search stays
- **GIVEN** a search holds 3 lines
- **WHEN** the client opens the lines around the event of one of them, and then closes them
- **THEN** a page of the search still gives the 3 lines

#### Scenario: The IC lines around an event
- **WHEN** the client opens the IC lines around the event 50 of `alpha/aria`
- **THEN** the server gets a call with an empty query, `ic` set, no kind, `before` equal to 51 and the limit 100
- **AND** after its answer, the server gets a call with `ic` set, `after` equal to 50 and the limit 100
