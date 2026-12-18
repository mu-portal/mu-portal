## ADDED Requirements

### Requirement: The core searches the journal for a client
WHEN a client starts a search with a scope, a search text and the kinds of line, the core SHALL call `SearchLines` of the server. The scope SHALL be one world or all worlds. The core SHALL keep the lines of the answer, and it SHALL give the listener a change that names the search. The core SHALL hold one search, and a new search SHALL replace it.

#### Scenario: A search
- **WHEN** the client starts a search for `alpha/aria` with the text `dragon`
- **THEN** the server gets one call of `SearchLines` for `alpha/aria` with the query `dragon` and the limit 100
- **AND** after the answer, the listener gets a change that names the search

#### Scenario: A search of all worlds
- **WHEN** the client starts a search of all worlds with the text `dragon`
- **THEN** the server gets one call of `SearchLines` with no world

#### Scenario: A new search replaces the one before it
- **GIVEN** a search with the text `dragon` holds the line `a dragon`
- **WHEN** the client starts a search with the text `cave`, and the server answers with no line
- **THEN** a page of the search gives no line


### Requirement: A page gives the lines of a search
A client SHALL read the lines of a search in pages, with the newest line last. Each line SHALL hold the sequence number of its event, its world, its time, whether the player sent it, its text with no code of a color, the runs of its colors, and the matched characters. The text of a line that the player sent SHALL hold a line feed in place of each line break of its world.

#### Scenario: The fields of a line
- **WHEN** the client starts a search for `alpha/aria` with the text `dragon`, and the server answers with the line `a dragon` of the game
- **THEN** a page of the search gives one line with the text `a dragon`, the world `alpha/aria`, the sequence number and the time of the event
- **AND** the line has the characters 3 to 8 as matched, and it says that the game sent it

#### Scenario: The newest line last
- **WHEN** the client starts a search, and the server answers with the events 9, 7 and 4, in this order
- **THEN** a page of the search gives the lines of the events 4, 7 and 9, in this order

#### Scenario: A sent line
- **WHEN** the client starts a search, and the server answers with an event of the kind `input` from the player
- **THEN** the line of the page says that the player sent it

#### Scenario: A line with a color
- **WHEN** the client starts a search, and the server answers with a line that holds the code for red and the text `a dragon`
- **THEN** the text of the line of the page is `a dragon`, and its runs give red for each character

#### Scenario: A sent text of two lines
- **GIVEN** the world `alpha/aria` has the line break `%r`
- **WHEN** the client starts a search with the text `sits`, and the server answers with an event of the kind `input` from the player with the text `Aria waves.%rShe sits down.`
- **THEN** the text of the line of the page is `Aria waves.`, a line feed and `She sits down.`
- **AND** the matched characters are the characters of `sits`

### Requirement: The newest search wins
The core SHALL have at most one call of a search open. WHEN a client starts a search while a call runs, the core SHALL make no second call. WHEN that call ends, the core SHALL drop its answer, and it SHALL call the server for the newest search only.

#### Scenario: Three quick texts
- **WHEN** the client starts a search with the text `d`, then with `dr`, and then with `dra`, before the first answer
- **THEN** the server gets one call, with the query `d`
- **AND** after the answer to it, the server gets one call with the query `dra`, and no call with the query `dr`
- **AND** no page of the search holds a line of the answer for `d`

### Requirement: A search reads on to 100 lines
A search SHALL ask the server for 100 lines. IF an answer says that the read did not reach the end, and the search holds fewer than 100 lines of this step, THEN the core SHALL call again from the place that the answer names, with the count of lines that the step still needs as the limit. After each answer the core SHALL give a change. The search SHALL say whether it still reads, whether older lines can match, and the time of the oldest line that it read.

#### Scenario: A read in two calls
- **WHEN** the client starts a search, and the server answers with no line, the next number 7 and a time
- **THEN** the server gets a second call with `before` equal to 7
- **AND** the search says that it still reads, and it gives that time

#### Scenario: A step in two calls asks for the rest
- **WHEN** the client starts a search, and the server answers with 30 lines and the next number 7
- **THEN** the server gets a second call with `before` equal to 7 and the limit 70

#### Scenario: The end of the journal
- **WHEN** the client starts a search, and the server answers with 3 lines and the next number 0
- **THEN** the search says that it does not read, and that no older line can match


### Requirement: A client asks for more lines of a search
WHEN the client asks for more lines of a search, the core SHALL read 100 more lines in the same way. A search SHALL hold at most 1000 lines. A call SHALL ask for no more lines than the search can still hold, and a request for more with 1000 lines SHALL make no call.

#### Scenario: More lines
- **GIVEN** a search holds 100 lines, and the last answer named the next number 40
- **WHEN** the client asks for more lines
- **THEN** the server gets one call with `before` equal to 40 and the limit 100

#### Scenario: More lines near the limit
- **GIVEN** a search holds 950 lines, and the last answer named the next number 40
- **WHEN** the client asks for more lines
- **THEN** the server gets one call with `before` equal to 40 and the limit 50

#### Scenario: The limit of a search
- **GIVEN** a search holds 1000 lines, and older lines can match
- **WHEN** the client asks for more lines
- **THEN** the server gets no call

### Requirement: The core reads the lines around a line
WHEN a client opens the lines around an event of a world, the core SHALL call the server for the 100 lines that end with that event, and then for the 100 lines after it. Each call SHALL have an empty query and both kinds of line. The core SHALL give a change that names the lines around a line. The core SHALL hold the lines around one line, and they SHALL NOT end a search. IF the world does not show, THEN the core SHALL make no call and SHALL keep the lines around a line as they are.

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


### Requirement: A page gives the lines around a line
A client SHALL read the lines around a line in pages, in the order of the journal. Each line SHALL hold what a line of a search holds, with no matched character.

#### Scenario: The order of the journal
- **WHEN** the client opens the lines around the event 50, the server answers the first call with the events 50 and 49, and the second call with the event 51
- **THEN** a page gives the lines of the events 49, 50 and 51, in this order, and no line has a matched character


### Requirement: A client asks for older or newer lines
WHEN the client asks for older or for newer lines around a line, the core SHALL read 100 more lines on that side. The core SHALL hold at most 1000 of these lines, and it SHALL drop lines of the other side past that.

#### Scenario: Newer lines
- **GIVEN** the lines around a line hold the events 1 to 50, and the last answer for the newer side held no line
- **WHEN** the client asks for newer lines
- **THEN** the server gets a call with `after` equal to 50

#### Scenario: The limit of the lines
- **GIVEN** the lines around a line hold 1000 lines
- **WHEN** the client asks for older lines, and the server answers with 100 lines
- **THEN** the lines around a line hold 1000 lines, and the 100 newest of before are gone

### Requirement: A new journal ends a search
WHEN the core loads a journal with another journal id, it SHALL close the search and the lines around a line, and the change SHALL name them. IF an answer of a search names another journal id than the one that the core holds, THEN the core SHALL drop the answer and close them too. WHEN a world leaves the list of the worlds, the core SHALL close a search of that world and the lines around a line of that world.

#### Scenario: A restored journal
- **GIVEN** a search holds 3 lines
- **WHEN** the stream gives a first message with another journal id
- **THEN** the change names the search, and a new snapshot says that no search is open

#### Scenario: An answer of another journal
- **GIVEN** a search holds 3 lines, and the client asked for more
- **WHEN** the server answers with another journal id
- **THEN** a new snapshot says that no search is open

### Requirement: A failed call of a search gives its reason
IF a call of a search or of the lines around a line fails, THEN the core SHALL keep the lines that it holds and stop the read. It SHALL give the client the reason one time. It SHALL make no call again until the client starts a search, opens the lines around a line, or asks for more.

#### Scenario: The server is gone
- **GIVEN** a search holds 3 lines
- **WHEN** the client starts a search with another text, and the call fails because the server is gone
- **THEN** the client gets a reason, and a page of the search still gives the 3 lines
- **AND** the server gets no further call

### Requirement: A snapshot says what a search holds
A snapshot SHALL say whether a search is open and whether the lines around a line are open. For each, it SHALL hold the count of its lines. It SHALL hold no text of a line.

#### Scenario: An open search
- **GIVEN** a search holds 3 lines
- **WHEN** the client takes a snapshot
- **THEN** the snapshot says that a search is open with 3 lines, and that no lines around a line are open

## MODIFIED Requirements

### Requirement: Each other change names its parts
WHEN something other than a new line changes, the core SHALL give the listener one change with the names of the parts that changed. The parts SHALL be the worlds, the focus, the layout, the edit of the layout and the notices that show. They SHALL also be the load of the journal, the configuration of the client, the returned texts, the pictures that wait for the client, the search, the lines around a line, and one pane.

#### Scenario: The focus moves
- **GIVEN** the worlds `alpha/aria` and `beta/bryn`, where `beta/bryn` is unseen
- **WHEN** the focus moves from `alpha/aria` to `beta/bryn`
- **THEN** the change names the focus and the worlds, and it names no pane

#### Scenario: A prompt changes
- **WHEN** the game sends a prompt
- **THEN** the change names the pane that shows the prompt

#### Scenario: The theme changes
- **WHEN** the core applies a configuration with another theme
- **THEN** the change names the configuration of the client

#### Scenario: A notice goes after its time
- **GIVEN** a warning shows, and its time ends after 10 seconds
- **WHEN** 10 seconds pass
- **THEN** the change names the notices, and a new snapshot holds no warning

#### Scenario: A notice shows until its time
- **GIVEN** a warning shows, and its time ends after 10 seconds
- **WHEN** 1 millisecond less than 10 seconds pass
- **THEN** the listener gets no change, and a new snapshot holds the warning

#### Scenario: A picture comes
- **GIVEN** the client asked for a picture
- **WHEN** the server answers with it
- **THEN** the change names the pictures, and it names no pane

#### Scenario: The lines of a search come
- **GIVEN** the client started a search
- **WHEN** the server answers with a line
- **THEN** the change names the search, and it names no pane
