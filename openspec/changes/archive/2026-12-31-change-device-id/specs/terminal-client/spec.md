## MODIFIED Requirements

### Requirement: The tab of a world marks unseen news
WHILE a world is not the current world and has news that the user did not see, the client SHALL show `*` after its name in the top row. The core decides which events are news, as the capability client-model states. An anti-idle line and the echo of a send SHALL NOT give that mark, whatever the layout shows. WHEN that world becomes the current world, the mark SHALL go.

#### Scenario: Activity mark
- **GIVEN** the current world is `alpha/aria`
- **WHEN** a test sends `ping` to `beta/bryn` through the API, and the fake world answers `You say, "ping"`
- **THEN** the top row shows `beta/bryn*`
- **AND** after Alt+Right the top row shows `[beta/bryn]` with no `*`

#### Scenario: An anti-idle line gives no mark
- **GIVEN** the current world is `alpha/aria`, and the top row shows `beta/bryn` with no `*`
- **WHEN** the server sends an `input` event of `beta/bryn` with the source `system` and the text `@@`
- **THEN** the top row shows `beta/bryn` with no `*`

#### Scenario: An anti-idle line in an output of all worlds gives no mark
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main` and `output as sent right of main` with `[outputs.sent]` `worlds = ["*"]`, the current world is `alpha/aria`, and the tab of `beta/bryn` has no `*`
- **WHEN** the server sends an `input` event of `beta/bryn` with the source `system` and the text `@@`
- **THEN** the pane of `sent` shows `beta/bryn: > @@`
- **AND** the tab of `beta/bryn` has no `*`

#### Scenario: The reply to an anti-idle line gives a mark
- **GIVEN** the current world is `alpha/aria`, and the top row shows `beta/bryn` with no `*`
- **WHEN** the server sends an `input` event of `beta/bryn` with the source `system` and the text `IDLE`, and then the game line `Huh?` of `beta/bryn`
- **THEN** the top row shows `beta/bryn*`

#### Scenario: An anti-idle line keeps a mark
- **GIVEN** the current world is `alpha/aria`, and the top row shows `beta/bryn*`
- **WHEN** the server sends an `input` event of `beta/bryn` with the source `system` and the text `@@`
- **THEN** the top row shows `beta/bryn*`

#### Scenario: A hidden echo gives no mark
- **GIVEN** the client has `echo = "hide"`, the current world is `alpha/aria`, and the top row shows `beta/bryn` with no `*`
- **WHEN** the server sends a player event of `beta/bryn` with the text `hello`
- **THEN** the top row shows `beta/bryn` with no `*`

#### Scenario: A second screen
- **GIVEN** two clients on the devices `desk` and `laptop`, both with the current world `alpha/aria`, and both show `beta/bryn*`
- **WHEN** the user presses Alt+Right in `laptop`, and its pane shows the lines of `beta/bryn`
- **THEN** the top row of `desk` shows `beta/bryn` with no `*`

#### Scenario: A client that starts again
- **GIVEN** the user read each line of `beta/bryn` in a client, made `alpha/aria` the current world and left the client
- **WHEN** the user starts a client with the current world `alpha/aria`
- **THEN** the top row shows `beta/bryn` with no `*` after the load
