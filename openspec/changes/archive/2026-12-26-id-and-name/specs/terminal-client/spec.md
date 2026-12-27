## MODIFIED Requirements

### Requirement: The top row is the tabs block
In this spec, the top row SHALL be the block `tabs` of the layout. With the layout `default`, it SHALL be the first row of the screen. The text of each world in it SHALL be the tab label of the world, which is the world name by default.

#### Scenario: The default layout puts the tabs first
- **GIVEN** the configuration directory of the server holds no `clients` directory, and the server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 1 of the screen shows `[alpha/aria]`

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
- **GIVEN** two clients with the device names `desk` and `laptop`, both with the current world `alpha/aria`, and both show `beta/bryn*`
- **WHEN** the user presses Alt+Right in `laptop`, and its pane shows the lines of `beta/bryn`
- **THEN** the top row of `desk` shows `beta/bryn` with no `*`

#### Scenario: A client that starts again
- **GIVEN** the user read each line of `beta/bryn` in a client, made `alpha/aria` the current world and left the client
- **WHEN** the user starts a client with the current world `alpha/aria`
- **THEN** the top row shows `beta/bryn` with no `*` after the load

### Requirement: The choice of a pane for the scroll keys ends
WHEN `scroll-next` comes to the default pane, the client SHALL end the choice, so the scroll keys then follow the default pane when it changes. WHEN a rename gives the name of the chosen block to another block, the client SHALL end the choice too.

#### Scenario: Another block takes the name
- **GIVEN** the layout of the scenario "The wheel over another pane", and the pane of `chat` has the scroll keys
- **WHEN** the user runs `/block-hide chat`, and then `/block-rename dm chat`
- **THEN** no cell of a title row is in reverse

#### Scenario: The choice of the default pane
- **GIVEN** the screen shows the output panes `chat` and `dm` and has no room for `main`, and `chat` has the scroll keys by default
- **WHEN** the user presses Alt+S two times, the screen grows so that it shows `main`, and the user scrolls to the top
- **THEN** the pane of `main` shows older lines, and the pane of `chat` shows the newest line on its last row
