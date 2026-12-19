# Spec Delta

## ADDED Requirements

### Requirement: A search can ask for the IC lines
A client SHALL be able to start a search for the IC lines, in place of a search for kinds of line. The core SHALL then call the server with the field `ic` set and no kind, for the first call and for each later call for more lines. A page of such a search SHALL give lines of the game only.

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

### Requirement: The lines around a line have kinds
WHEN a client opens the lines around a line, it SHALL name their kinds: both kinds of line, the lines of the game, the sent lines or the IC lines. Each call for these lines SHALL carry those kinds: the first calls, each call for older or newer lines, and each call of a find. For the IC lines, a call SHALL set `ic` and name no kind. A page of the IC lines SHALL give lines of the game only.

#### Scenario: The IC lines around an event
- **WHEN** the client opens the IC lines around the event 50 of `alpha/aria`
- **THEN** the server gets a call with an empty query, `ic` set, no kind, `before` equal to 51 and the limit 100
- **AND** after its answer, the server gets a call with `ic` set, `after` equal to 50 and the limit 100

#### Scenario: Older IC lines
- **GIVEN** the client opened the IC lines around an event, and they hold the events 40 to 60
- **WHEN** the client asks for older lines
- **THEN** the server gets a call with `ic` set and `before` equal to 40

#### Scenario: The sent lines around an event
- **WHEN** the client opens the sent lines around the event 50 of `alpha/aria`
- **THEN** the server gets a call with the kind of the sent lines, no `ic` and `before` equal to 51

### Requirement: The core opens the newest lines of a world
WHEN a client opens the lines of a world with no event, the core SHALL call the server for the 100 newest lines of the kinds, with an empty query and no start. These lines SHALL be the lines around a line of the core, and each rule of the lines around a line SHALL hold for them. IF the world does not show, THEN the core SHALL make no call.

#### Scenario: The newest lines
- **WHEN** the client opens the newest lines of `alpha/aria` with both kinds
- **THEN** the server gets one call for `alpha/aria` with an empty query, no `before`, no `after` and the limit 100
- **AND** after an answer with the events 9, 8 and 7, a page gives the lines of the events 7, 8 and 9, in this order

#### Scenario: Newer lines after the newest
- **GIVEN** the client opened the newest lines of `alpha/aria`, and they hold the events 1 to 50
- **WHEN** the client asks for newer lines
- **THEN** the server gets a call with `after` equal to 50

#### Scenario: The newest lines of a world that does not show
- **GIVEN** the server no longer lists `beta/bryn`
- **WHEN** the client opens the newest lines of `beta/bryn`
- **THEN** the server gets no call

### Requirement: The lines around a line take a search text
A client SHALL be able to give the open lines around a line a search text, and to change it. The core SHALL make no call for it, and it SHALL give a change that names the lines around a line. Each line of a page SHALL then hold the characters that match the text, by the match rule of a search. A line that does not match SHALL hold none. With an empty text, no line SHALL hold a matched character.

#### Scenario: The matched characters of a held line
- **GIVEN** the lines around a line hold the lines `a dragon` and `two`
- **WHEN** the client gives them the search text `dragon`
- **THEN** the server gets no call, and the listener gets a change that names the lines around a line
- **AND** a page gives the line `a dragon` with the characters 3 to 8 as matched, and the line `two` with no matched character

#### Scenario: An empty search text
- **GIVEN** the lines around a line hold the line `a dragon`, with the search text `dragon`
- **WHEN** the client gives them an empty search text
- **THEN** a page gives the line `a dragon` with no matched character

#### Scenario: The text stays for new lines
- **GIVEN** the lines around a line have the search text `dragon`
- **WHEN** the client asks for older lines, and the server answers with the line `two dragons`
- **THEN** a page gives the line `two dragons` with the characters of `dragon` as matched

### Requirement: The core finds the next line that matches
A find from an event toward older or newer lines SHALL call `SearchLines` with the search text of the lines around a line as the query, their kinds, `before` or `after` equal to that event, and the limit 1. A find with no event SHALL have no start. IF the core does not hold the line of the answer, THEN it SHALL open the lines around it, with the same kinds and text. It SHALL then say which event the find gave, or that it gave none. With an empty search text, a find SHALL make no call.

#### Scenario: A find toward older lines
- **GIVEN** the lines around a line of `alpha/aria` hold the events 40 to 60, with the search text `dragon`
- **WHEN** the client asks for a find from the event 50 toward older lines
- **THEN** the server gets one call for `alpha/aria` with the query `dragon`, `before` equal to 50 and the limit 1

#### Scenario: A find that gives a held line
- **GIVEN** the same lines and the same find
- **WHEN** the server answers with the event 45
- **THEN** the server gets no further call, and the snapshot says that the find gave the event 45

#### Scenario: A find that gives a line far away
- **GIVEN** the same lines and the same find
- **WHEN** the server answers with the event 7
- **THEN** the server gets a call with an empty query, `before` equal to 8 and the limit 100, and after its answer a call with `after` equal to 7
- **AND** after these answers, the snapshot says that the find gave the event 7, and a page gives the line of the event 7 with its matched characters

#### Scenario: A find toward newer lines
- **GIVEN** the lines around a line hold the events 40 to 60, with the search text `dragon`
- **WHEN** the client asks for a find from the event 50 toward newer lines
- **THEN** the server gets one call with the query `dragon`, `after` equal to 50 and the limit 1

#### Scenario: A find that gives no line
- **GIVEN** the same lines, and the client asked for a find from the event 50 toward older lines
- **WHEN** the server answers with no line and the next number 0
- **THEN** the snapshot says that the find toward older lines gave no line, and a page still gives the lines of the events 40 to 60

#### Scenario: A find with no event
- **GIVEN** the client opened the newest lines of `alpha/aria`, with the search text `dragon`
- **WHEN** the client asks for a find with no event toward older lines
- **THEN** the server gets one call with the query `dragon`, no `before`, no `after` and the limit 1

#### Scenario: A find with an empty search text
- **GIVEN** the lines around a line have an empty search text
- **WHEN** the client asks for a find from the event 50 toward older lines
- **THEN** the server gets no call

#### Scenario: A find for the IC lines
- **GIVEN** the client opened the IC lines around an event, with the search text `dragon`
- **WHEN** the client asks for a find from the event 50 toward older lines
- **THEN** the server gets one call with the query `dragon`, `ic` set, no kind and `before` equal to 50

### Requirement: A find reads on and the newest find wins
IF an answer of a find holds no line and says that the read did not reach the end, THEN the core SHALL call again from the place that the answer names. The core SHALL have at most one call of a find open. WHEN a client starts a find while such a call runs, the core SHALL make no second call. WHEN that call ends, the core SHALL drop its answer and call for the newest find only. WHEN the client closes the lines around a line, the core SHALL drop the find.

#### Scenario: A find in two calls
- **GIVEN** the client asked for a find from the event 50 toward older lines
- **WHEN** the server answers with no line and the next number 30
- **THEN** the server gets a second call with the same query, `before` equal to 30 and the limit 1
- **AND** the snapshot says that a find runs

#### Scenario: Three quick finds
- **WHEN** the client changes the search text to `d`, `dr` and `dra`, and asks for a find after each change, before the first answer
- **THEN** the server gets one call, with the query `d`
- **AND** after the answer to it, the server gets one call with the query `dra`, and no call with the query `dr`
- **AND** the snapshot names no event of the answer for `d`

#### Scenario: A closed view drops the find
- **GIVEN** the client asked for a find, and the server did not answer yet
- **WHEN** the client closes the lines around a line, and then the server answers with the event 7
- **THEN** the server gets no further call, and the snapshot says that no lines around a line are open

## MODIFIED Requirements

### Requirement: The core reads the lines around a line
WHEN a client opens the lines around an event of a world, the core SHALL call the server for the 100 lines that end with that event, and then for the 100 lines after it. Each call SHALL have an empty query and the kinds of these lines. The core SHALL give a change that names the lines around a line. The core SHALL hold the lines around one line, and they SHALL NOT end a search. IF the world does not show, THEN the core SHALL make no call and SHALL keep the lines around a line as they are.

#### Scenario: The two calls
- **WHEN** the client opens the lines around the event 50 of `alpha/aria` with both kinds
- **THEN** the server gets a call for `alpha/aria` with an empty query, both kinds, `before` equal to 51 and the limit 100
- **AND** after its answer, the server gets a call with `after` equal to 50 and the limit 100

#### Scenario: A world that does not show
- **GIVEN** the server no longer lists `beta/bryn`
- **WHEN** the client opens the lines around the event 50 of `beta/bryn`
- **THEN** the server gets no call, and the snapshot holds no lines around a line

#### Scenario: The search stays
- **GIVEN** a search holds 3 lines
- **WHEN** the client opens the lines around the event of one of them, and then closes them
- **THEN** a page of the search still gives the 3 lines

### Requirement: A page gives the lines around a line
A client SHALL read the lines around a line in pages, in the order of the journal. Each line SHALL hold what a line of a search holds. Its matched characters SHALL be those of the search text of the lines around a line, and with no such text it SHALL have none.

#### Scenario: The order of the journal
- **WHEN** the client opens the lines around the event 50, the server answers the first call with the events 50 and 49, and the second call with the event 51
- **THEN** a page gives the lines of the events 49, 50 and 51, in this order, and no line has a matched character

### Requirement: A failed call of a search gives its reason
IF a call of a search, of the lines around a line or of a find fails, THEN the core SHALL keep the lines that it holds and stop the read. It SHALL give the client the reason one time. It SHALL make no call again until the client starts a search, opens the lines around a line, asks for more, or asks for a find.

#### Scenario: The server is gone
- **GIVEN** a search holds 3 lines
- **WHEN** the client starts a search with another text, and the call fails because the server is gone
- **THEN** the client gets a reason, and a page of the search still gives the 3 lines
- **AND** the server gets no further call

#### Scenario: A find that fails
- **GIVEN** the lines around a line hold the events 40 to 60, with the search text `dragon`
- **WHEN** the client asks for a find, and the call fails because the server is gone
- **THEN** the client gets a reason, and a page still gives the lines of the events 40 to 60
- **AND** the snapshot says that no find runs

### Requirement: A snapshot says what a search holds
A snapshot SHALL say whether a search is open and whether the lines around a line are open. For each, it SHALL hold the count of its lines. For the lines around a line, it SHALL also say whether a find runs, and what the last find gave: the event of a line, or no line and the side of that find. It SHALL hold no text of a line.

#### Scenario: An open search
- **GIVEN** a search holds 3 lines
- **WHEN** the client takes a snapshot
- **THEN** the snapshot says that a search is open with 3 lines, and that no lines around a line are open

#### Scenario: Open lines with no find
- **GIVEN** the client opened the lines around an event, and asked for no find
- **WHEN** the client takes a snapshot
- **THEN** the snapshot says that no find runs, and it names no event and no side of a find
