# Spec Delta

## ADDED Requirements

### Requirement: The client reads the focus of its window
The client SHALL ask the terminal to report the focus of its window, and SHALL end the request when it leaves the terminal. A window that reported nothing SHALL count as a window with the focus. The start of the focus SHALL count as a use, as a key, a mouse action and a paste do.

#### Scenario: The mode of the terminal
- **WHEN** the client starts in a terminal, and the user then quits it
- **THEN** the terminal got `ESC [ ? 1004 h` at the start and `ESC [ ? 1004 l` at the end

#### Scenario: A window with no focus
- **GIVEN** two clients, `desk` with the current world `alpha/aria` and `laptop` with `beta/bryn`, and the terminal of `desk` sent `ESC [ O`
- **WHEN** the game of `alpha/aria` sends a line
- **THEN** the top row of `laptop` shows `alpha/aria*`
- **AND** after the terminal of `desk` sent `ESC [ I`, the top row of `laptop` shows `alpha/aria` with no `*`

#### Scenario: A terminal that reports nothing
- **GIVEN** two clients, `desk` with the current world `alpha/aria` and `laptop` with `beta/bryn`, and no terminal reported its focus
- **WHEN** the user presses a key in `desk`, and the game of `alpha/aria` sends a line
- **THEN** the top row of `laptop` shows `alpha/aria` with no `*`

### Requirement: Only a drawn pane at its newest row counts
The client SHALL count a pane as visible for the read positions only if the last frame drew the pane, and the pane was not scrolled back.

#### Scenario: A pane that is scrolled back
- **GIVEN** two clients, `desk` with the current world `alpha/aria` and `laptop` with `beta/bryn`, and the user scrolled back the pane of `desk`
- **WHEN** the game of `alpha/aria` sends a line
- **THEN** the top row of `laptop` shows `alpha/aria*`
- **AND** after the user scrolled `desk` to the newest line, the top row of `laptop` shows `alpha/aria` with no `*`

#### Scenario: A pane behind another one of its stack
- **GIVEN** two clients, `desk` with the current world `alpha/aria` and `laptop` with `beta/bryn`, and the pane of the output `chat` is behind another pane of its stack in `desk`
- **WHEN** the game of `alpha/aria` sends a line that only the output `chat` shows
- **THEN** the top row of `laptop` shows `alpha/aria*`

## MODIFIED Requirements

### Requirement: The tab of a world marks unseen news
WHILE a world is not the current world and has news that the user did not see, the client SHALL show `*` after its id in the top row. The core decides which events are news, as the capability client-model states. An anti-idle line and the echo of a send SHALL NOT give that mark, whatever the layout shows. WHEN that world becomes the current world, the mark SHALL go.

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
- **GIVEN** two clients with the device names `desk` and `laptop`, both with the current world `alpha/aria`, and both show `beta/bryn*`
- **WHEN** the user presses Alt+Right in `laptop`, and its pane shows the lines of `beta/bryn`
- **THEN** the top row of `desk` shows `beta/bryn` with no `*`

#### Scenario: A client that starts again
- **GIVEN** the user read each line of `beta/bryn` in a client, made `alpha/aria` the current world and left the client
- **WHEN** the user starts a client with the current world `alpha/aria`
- **THEN** the top row shows `beta/bryn` with no `*` after the load
