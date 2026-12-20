# Spec Delta

## MODIFIED Requirements

### Requirement: Keys change the current world
Alt+Right and Alt+Down SHALL make the next world the current world, and Alt+Left and Alt+Up the one before. Ctrl+N and Ctrl+P SHALL NOT change the current world by default. Each direction SHALL wrap around at the end of the list. A world that is not the current world can have a line that the user did not see. For such a world, the client SHALL show `*` after its id. An anti-idle line SHALL NOT give that mark, whatever the layout shows. If that world becomes the current world, the mark SHALL go.

#### Scenario: Next world
- **GIVEN** the current world is `alpha/aria`, and `beta/bryn` is the next world
- **WHEN** the user presses Alt+Right
- **THEN** the top row shows `[beta/bryn]`
- **AND** the rows between show `Welcome, bryn.`

#### Scenario: The second pair
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user presses Alt+Down
- **THEN** the top row shows `[beta/bryn]`
- **WHEN** the user presses Alt+Up
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: Ctrl+N and Ctrl+P keep the focus
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user presses Ctrl+N and then Ctrl+P
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: Wrap around
- **GIVEN** the current world is `alpha/aria`, the first world
- **WHEN** the user presses Alt+Left
- **THEN** the top row shows the last world in square brackets

#### Scenario: Next world wraps at the end
- **GIVEN** the current world is `beta/bryn`, the last world
- **WHEN** the user presses Alt+Right
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: Keys with no world
- **GIVEN** a server with no world
- **WHEN** the user presses Alt+Right and then Alt+Left
- **THEN** the top row shows `no worlds`
- **AND** the client is still running

#### Scenario: One world keeps the focus
- **GIVEN** a server with the one fake world `alpha/aria`
- **WHEN** the user presses Alt+Right and then Alt+Left
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: Activity mark
- **GIVEN** the current world is `alpha/aria`
- **WHEN** a test sends `ping` to `beta/bryn` through the API, and the fake world answers `You say, "ping"`
- **THEN** the top row shows `beta/bryn*`
- **AND** after Alt+Right the top row shows `[beta/bryn]` with no `*`

#### Scenario: An anti-idle line gives no mark
- **GIVEN** the current world is `alpha/aria`, and the top row shows `beta/bryn` with no `*`
- **WHEN** the server sends an `input` event of `beta/bryn` with the source `system` and the text `@@`
- **THEN** the top row shows `beta/bryn` with no `*`

#### Scenario: An anti-idle line in a pane of all worlds gives no mark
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

#### Scenario: A hidden echo gives a mark
- **GIVEN** the client has `echo = "hide"`, the current world is `alpha/aria`, and the top row shows `beta/bryn` with no `*`
- **WHEN** the server sends a player event of `beta/bryn` with the text `hello`
- **THEN** the top row shows `beta/bryn*`

### Requirement: The echo of a send is in the stream sent
The client SHALL give the echo line of each player event the one stream `sent`, whatever streams the event carries. So the echo SHALL show only in an output that shows `sent`.

#### Scenario: The default layout shows no echo
- **GIVEN** the layout `default` is in use, and the current world is the fake world `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the pane of `main` shows `You say, "hello"`
- **AND** the screen shows no row that starts with `> `, and no line that contains `sent`

#### Scenario: An output for the echo
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`, and the current world is the fake world `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the pane of `sent` shows `> hello`
- **AND** the pane of `main` shows `You say, "hello"` and no row that starts with `> `

#### Scenario: An output for the echo of all worlds
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main` with `[outputs.sent]` `worlds = ["*"]`, and the fake worlds `alpha/aria` and `beta/bob` exist
- **WHEN** the user sends `one` to `alpha/aria` and `two` to `beta/bob`
- **THEN** the pane of `sent` shows `alpha/aria: > one` and `beta/bob: > two`
