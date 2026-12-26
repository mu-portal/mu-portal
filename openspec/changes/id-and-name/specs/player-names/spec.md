## MODIFIED Requirements

### Requirement: The own character gives no name
The server SHALL leave out of `player_names` each name that equals the login name of the world without double quotes around it, or the character part of its name, in any case. `mu world match --names` SHALL still print such a name.

#### Scenario: A login name with a space
- **GIVEN** the configured world `alpha/jo-ann` of the type `tinymux` with the login name `Jo Ann`, or the same name in double quotes, whose game sent `Jo Ann pages: a` and `Bob pages: b`
- **WHEN** a client reads the stream
- **THEN** the event `Jo Ann pages: a` has no player name, and the event `Bob pages: b` has the one player name `Bob`

#### Scenario: The character part of the id
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user sends `@line Aria pages: a`, types `page ` and presses Ctrl+Space
- **THEN** the completion menu shows `no match`
