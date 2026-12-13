# Spec Delta

## ADDED Requirements

### Requirement: A world describes the list of its game
The table `names.who` of a layer SHALL set `command`, the line that asks the game for its list; `first`, `row` and `last`, the patterns of the first line, of a row (group 1 is the name) and of the last line; and `auto`, whether mu sends the command after a connect, with the default `true`. A world that sets some of `command`, `first`, `row` and `last`, but not all four, SHALL be a configuration error that names the missing field. A pattern SHALL compile, and `row` SHALL have a group 1.

#### Scenario: A part of the table
- **GIVEN** a game of a type of the user with no base, which sets only `names.who.command = "WHO"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `names.who.first` and the exit status is 1

#### Scenario: A row with no group
- **GIVEN** a game of the type `tinymux` that sets `names.who.row = "x"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `names.who.row` and the exit status is 1

#### Scenario: A layer changes one field
- **GIVEN** a game of the type `tinymux` that sets `names.who.auto = false`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** the table `names` on stdout shows `who.auto = false` and the `who.command` of `tinymux`

### Requirement: mu asks for the list after a connect
WHEN a world with a stored login and a `names.who` with `auto` connects, the server SHALL send `command` once, after the login line. The line SHALL be recorded as an input of the system, so the client shows it in the stream `sent` and marks no world for it. A world with no stored login, or with `auto = false`, SHALL get no command on connect.

#### Scenario: A connect with a login
- **GIVEN** a configured world with a login and a `names.who`
- **WHEN** the world connects
- **THEN** the game receives the login line and then `command`, once

#### Scenario: A connect with no login
- **GIVEN** a configured world with a `names.who` and no login
- **WHEN** the world connects
- **THEN** the game receives no `command`

#### Scenario: Turned off
- **GIVEN** a configured world with a login, a `names.who` and `names.who.auto = false`
- **WHEN** the world connects
- **THEN** the game receives no `command`

### Requirement: The reply of a hidden command goes to an internal stream
WHILE a command that mu sent waits for its reply, the server SHALL give each line from the first line to the last line of the reply the one stream `__player_names`, and SHALL run no line rule and no line hook on it. Lines before the first line SHALL keep their streams. The lines SHALL stay in the journal. A `WHO` that the user types SHALL keep its streams.

#### Scenario: A hidden reply between other lines
- **GIVEN** a game that answers the hidden command with a line `before`, a reply and a line `after`
- **WHEN** a client reads the stream
- **THEN** each line of the reply has the one stream `__player_names`
- **AND** `before` and `after` have the stream `main`

#### Scenario: A rule that matches a row
- **GIVEN** a rule with `pattern = "Bob"` and `stream = "friends"`, and a hidden reply with a row of `Bob`
- **WHEN** a client reads the stream
- **THEN** the row has the one stream `__player_names`

#### Scenario: A reply that the user typed
- **GIVEN** a world whose hidden reply ended
- **WHEN** the user sends `command` and the game answers with a reply
- **THEN** each line of that reply has the stream `main`

### Requirement: A reply has limits
A reply SHALL end at its last line, at its 500th line (the first line is line 1), or at a line that comes more than 10 seconds after its first line. A command whose first line does not come in 10 seconds SHALL wait no more, also with no line from the game. After the end, a line SHALL show as normal. A disconnect SHALL end the wait.

#### Scenario: No last line
- **GIVEN** a hidden command whose game sends a first line and 600 other lines
- **WHEN** a client reads the stream
- **THEN** the 500th line of the reply has the stream `__player_names` and the 501st has `main`

#### Scenario: A late reply
- **GIVEN** a hidden command whose game sends nothing for more than 10 seconds and then a reply
- **WHEN** a client reads the stream
- **THEN** each line of the reply has the stream `main`

#### Scenario: A drop in a reply
- **GIVEN** a hidden command whose game sends a first line and one row and then drops
- **WHEN** the world connects again and the game sends a line in the form of a row
- **THEN** that line has the stream `main`

### Requirement: A reply with no last line is named
If a hidden reply that started ends with no last line, by the count of lines or by the time, the server SHALL record one script error that names `names.who.last`, at its 500th line, or with the next line or request after the time. It SHALL record no other such error until the world connects again.

#### Scenario: A reply with no last line is named
- **GIVEN** a hidden command whose game sends a first line, waits more than 10 seconds and sends a line, two times
- **WHEN** a client reads the events
- **THEN** there is one script error, and its text contains `names.who.last`

### Requirement: A pattern of the list that is off stays off
A pattern of the list that is off SHALL stay off until the world connects again, also for a later request.

#### Scenario: A pattern stays off
- **GIVEN** a list whose `first` passes the backtrack limit on a line of the game
- **WHEN** the client asks again and the game sends such a line again
- **THEN** there is one script error for that pattern

### Requirement: The client can ask for the list again
The client command `/refresh-player-names` SHALL ask the server to send `command` to the world in focus, or to the world of its argument, also with no stored login and with `auto = false`. It SHALL give an error for a world that is not connected, and for a world with no `names.who`. While a command waits for its reply, a new request SHALL send nothing.

#### Scenario: A request
- **GIVEN** a connected world with a `names.who` and no login
- **WHEN** the user sends `/refresh-player-names`
- **THEN** the game receives `command`, and its reply is hidden

#### Scenario: A world with no list
- **GIVEN** a connected world with no `names.who`
- **WHEN** the user sends `/refresh-player-names`
- **THEN** the client shows an error that names the world, and the game receives nothing

#### Scenario: A second request
- **GIVEN** a command that waits for its reply
- **WHEN** the user sends `/refresh-player-names`
- **THEN** the game receives no second `command`

#### Scenario: A request after a silent game
- **GIVEN** a command that got no reply and no other line for more than 10 seconds
- **WHEN** the user sends `/refresh-player-names`
- **THEN** the game receives `command` again

### Requirement: The rows of a list give names
For each reply of the list, hidden or typed, the server SHALL take group 1 of `row` from each line between the first line and the last line as a name, under the rules of the form of a name and of the own character. The event SHALL carry it apart from the names of pages, whispers and typed lists. The limits of a reply SHALL apply. `mu world match --names` SHALL print the name of a row too.

#### Scenario: A typed list
- **GIVEN** the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with a `WHO` reply of TinyMUX on stdin
- **THEN** each row prints its player name, and the first line and the last line print no name

#### Scenario: A row outside a list
- **GIVEN** the same world
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with one row and no first line
- **THEN** it prints no name

### Requirement: Names of a list rank after met names
The client SHALL offer the names of pages, whispers and typed lists first, then the names that only a list of the game gave. A name of both kinds SHALL count as the first kind. The words of a known name rule SHALL hold for both kinds. The two kinds together SHALL hold at most 1000 names; the oldest name that only a list gave SHALL go first.

#### Scenario: The order of completion
- **GIVEN** a world where `Cid` paged the player, after which the `WHO` list gave `Ann` and `Bob`
- **WHEN** the user types `page ` and presses Ctrl+Space
- **THEN** `Cid` is the first row, before `Ann` and `Bob`

#### Scenario: A person before the first page
- **GIVEN** a world whose hidden reply holds `Bob`
- **WHEN** the user types `page bo` and presses Tab
- **THEN** the editor holds `page Bob`

### Requirement: The built-in types describe their lists
The built-in types `tinymux`, `rhostmush`, `pennmush`, `aresmush` and `evennia` SHALL set `names.who` so that the stock reply of their server gives the name of each row.

#### Scenario: The stock reply of each type
- **GIVEN** a world of each of the five types
- **WHEN** the user runs `mu world match <world> --names --config <dir>` with the stock reply of that server on stdin
- **THEN** each row prints its player name, and no other line prints a name
