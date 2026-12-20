# Spec Delta

## MODIFIED Requirements

### Requirement: The own character gives no name
The server SHALL leave out of `player_names` each name that equals the login name of the world without double quotes around it, or the character part of its id, in any case. `mu world match --names` SHALL still print such a name.

#### Scenario: A login name with a space
- **GIVEN** the configured world `alpha/jo-ann` of the type `tinymux` with the login name `Jo Ann`, or the same name in double quotes, whose game sent `Jo Ann pages: a` and `Bob pages: b`
- **WHEN** a client reads the stream
- **THEN** the event `Jo Ann pages: a` has no player name, and the event `Bob pages: b` has the one player name `Bob`

#### Scenario: The character part of the id
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user sends `@line Aria pages: a`, types `page ` and presses Ctrl+Space
- **THEN** the completion menu shows `no match`

### Requirement: The client keeps the names of each world
The client SHALL keep one list of names for each world, the newest first. A name of a new event SHALL move to the front. For an event with several names, the last one SHALL be the first in the list. Two names that differ only in case SHALL be one name, with the spelling of the last game line that gave it. The list SHALL hold at most 1000 names, and the oldest SHALL go first.

#### Scenario: The newest name comes first
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user sends `@line Bob pages: a`, `@line Ann pages: b` and `@line Bob pages: c`, types `page ` and presses Ctrl+Space
- **THEN** the rows of the completion menu are `Bob` and `Ann`

#### Scenario: The spelling of the game
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user sends `@line Bob pages: a` and `page bob=hi`, types `page ` and presses Ctrl+Space
- **THEN** the one row of the completion menu is `Bob`

#### Scenario: Two names of one line
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user sends `page Bob Ann=hi`, types `page ` and presses Ctrl+Space
- **THEN** the rows of the completion menu are `Ann` and `Bob`

#### Scenario: Two worlds
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the game of `beta/bryn` sent `Bob pages: hi`
- **WHEN** the user types `page ` in `alpha/aria` and presses Ctrl+Space
- **THEN** the completion menu shows `no match`

#### Scenario: A new client has the names
- **GIVEN** a server with the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** a second client starts, and the user types `page bo` in it and presses Tab
- **THEN** its editor holds `page Bob`

### Requirement: The words of a known name are one name
IF a list of a line of the player holds no comma and no double quote, and its words, joined with one space each, are a name that the client already holds in any case, THEN the client SHALL take them as that one name. This SHALL also hold if one word is the own character. An Evennia world needs this, because its game gets a name with a space and no mark around it.

#### Scenario: A name with a space on a second page
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user sends `@line Jo Ann pages: a` and `page jo ann=hi`, types `page ` and presses Ctrl+Space
- **THEN** the one row of the completion menu is `Jo Ann`

#### Scenario: A known name that holds the own character
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user sends `@line Jo Aria pages: a` and `page jo aria=hi`, types `page ` and presses Ctrl+Space
- **THEN** the one row of the completion menu is `Jo Aria`

### Requirement: The client can ask for the list again
The client command `/players-refresh` SHALL ask the server to send `command` to the current world, or to the world of its argument, also with no stored login and with `auto = false`. It SHALL give an error for a world that is not connected, and for a world with no `names.who`. While a command waits for its reply, a new request SHALL send nothing.

#### Scenario: A request
- **GIVEN** a connected world with a `names.who` and no login
- **WHEN** the user sends `/players-refresh`
- **THEN** the game receives `command`, and its reply is hidden

#### Scenario: A world with no list
- **GIVEN** a connected world with no `names.who`
- **WHEN** the user sends `/players-refresh`
- **THEN** the client shows an error that names the world, and the game receives nothing

#### Scenario: A second request
- **GIVEN** a command that waits for its reply
- **WHEN** the user sends `/players-refresh`
- **THEN** the game receives no second `command`

#### Scenario: A request after a silent game
- **GIVEN** a command that got no reply and no other line for more than 10 seconds
- **WHEN** the user sends `/players-refresh`
- **THEN** the game receives `command` again
