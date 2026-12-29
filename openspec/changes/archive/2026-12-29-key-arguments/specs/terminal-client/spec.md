# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Alt and a digit switch to a world`
- TO: `### Requirement: The leader, W and a digit switch to a world`

## MODIFIED Requirements

### Requirement: The leader, W and a digit switch to a world
By default, the key sequences `leader w 1` to `leader w 9` SHALL make the world at that place in the top row the current world. If no world is at that place, the sequence SHALL do nothing. By default, Alt+1 to Alt+9 SHALL run no entry.

#### Scenario: The second world
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user presses Ctrl+G, W and 2
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: No world at that place
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user presses Ctrl+G, W and 3
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: Back to the first world
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `beta/bryn`
- **WHEN** the user presses Ctrl+G, W and 1
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: Alt and a digit run nothing
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user presses Alt+2
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: A layer binds Alt and a digit again
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+2" = "world-switch 2"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses Alt+2
- **THEN** the top row shows `[beta/bryn]`

### Requirement: The top row shows the first list
The client SHALL open the screen before its first list of the worlds for the screen. Before that, `mu client` can list the worlds once to decide whether to start a server, and it gets its client configuration from the server. Until that list ends, the top row SHALL show `listing worlds`, and no world SHALL be the current world, also if events of a world arrive. Keys typed in that time SHALL edit an editor of no world, and a key that sends SHALL show that there is no current world.

#### Scenario: Before the first list
- **GIVEN** the client opened the screen, and its first list of the worlds did not end yet
- **WHEN** the client draws the screen
- **THEN** the top row shows `listing worlds`
- **WHEN** the list ends with the world `alpha/aria`
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: A send before the first list
- **GIVEN** the client opened the screen, and its first list of the worlds did not end yet
- **WHEN** the user types `hi` and presses Enter
- **THEN** the screen shows a warning line that contains `no current world`
- **AND** the server records no player event, and the editor holds `hi`

#### Scenario: Text typed before the first list
- **GIVEN** the client opened the screen, and its first list of the worlds did not end yet
- **WHEN** the user types `hi`, and the list ends with the world `alpha/aria`
- **THEN** the editor holds `hi`
- **WHEN** the user presses Enter
- **THEN** the server records a player event `hi` for `alpha/aria`

#### Scenario: An event before the first list
- **GIVEN** the client opened the screen, and its first list of the worlds did not end yet
- **WHEN** an event of `alpha/aria` arrives, and the user types `hi` and presses Enter
- **THEN** the screen shows a warning line that contains `no current world`
- **AND** the server records no player event for `alpha/aria`

#### Scenario: A focus key before the first list
- **GIVEN** the client opened the screen, its first list of the worlds did not end yet, and an event of `alpha/aria` arrived
- **WHEN** the user presses Ctrl+G, W and 1, types `hi` and presses Enter
- **THEN** the screen shows a warning line that contains `no current world`

#### Scenario: A failed first list after an event
- **GIVEN** the client opened the screen, its first list of the worlds did not end yet, and an event of `alpha/aria` arrived
- **WHEN** the reply to the list is the error `boom`
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: A notice before the first list
- **GIVEN** the terminal does not answer the probe of its width, and the first list of the worlds did not end yet
- **WHEN** the list ends with the world `alpha/aria`
- **THEN** the pane of `alpha/aria` shows a warning line that contains `the terminal gave no character widths`

#### Scenario: The first list fails
- **GIVEN** the client opened the screen, and its first list of the worlds did not end yet
- **WHEN** the reply to the list is the error `boom`
- **THEN** the top row shows `no worlds`, not `listing worlds`
- **AND** the screen shows an error line that contains `boom`
