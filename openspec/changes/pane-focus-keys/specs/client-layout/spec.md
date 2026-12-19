# Spec Delta

## MODIFIED Requirements

### Requirement: The blocks of the screen
The blocks SHALL be `tabs`, `output`, `editor` and `statusline`. `tabs` shows the row of world tabs. `output` shows lines of text. `editor` takes typed text. A layout SHALL hold `editor` one to four times, `output` one to eight times, and each other block at most once. A block that the layout does not hold SHALL NOT show, and the keys and commands SHALL work the same without it.

#### Scenario: No tabs
- **GIVEN** the layout in use holds the lines `output` and `editor below main`
- **AND** a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client`, presses Alt+Right, types `hi` and presses Enter
- **THEN** the screen shows no row with `alpha/aria`
- **AND** the server records a player event `hi` for `beta/bryn`

#### Scenario: The editor alone
- **GIVEN** `clients/layouts/mine.toml` holds the line `editor`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `main`

#### Scenario: Nine outputs
- **GIVEN** `clients/layouts/mine.toml` holds `editor` and nine lines that each place an `output` with its own id
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `output`

### Requirement: A layout can hold several editors
Each `editor` after the first SHALL set its own id with `as`. Each editor SHALL keep its own text for each world, and one more text while no world has the focus. A key that sends SHALL send the text of the editor with the input focus to the world in focus, and SHALL clear only that editor. The editors of a world SHALL share the input history of that world.

#### Scenario: Two editors keep two texts
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor`
- **AND** the world in focus is the fake world `alpha/aria`
- **WHEN** the user types `one`, presses Alt+E, and types `two`
- **THEN** the left editor holds `one`, and the right editor holds `two`

#### Scenario: Enter sends the editor with the input focus
- **GIVEN** the layout of the scenario "Two editors keep two texts", the editor `editor` holds `one`, and `scratch` holds `two` and has the input focus
- **WHEN** the user presses Enter
- **THEN** the server records a player event `two` for `alpha/aria`
- **AND** the left editor still holds `one`, and the right editor is empty

#### Scenario: One text for each world
- **GIVEN** the layout of the scenario "Two editors keep two texts", the fake worlds `alpha/aria` and `beta/bryn`, and `scratch` holds `two` for `alpha/aria`
- **WHEN** the user presses Alt+Right
- **THEN** the editor `scratch` is empty
- **WHEN** the user presses Alt+Left
- **THEN** the editor `scratch` holds `two`

#### Scenario: A second editor with no id
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `editor above editor`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `line 2` and `editor`

#### Scenario: Five editors
- **GIVEN** `clients/layouts/mine.toml` holds `editor` and four more lines that each place an editor with its own id
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `editor`
