## MODIFIED Requirements

### Requirement: At most one output is the main output
A layout SHALL hold at most one `output` with the name `main`, and a layout with none SHALL be good. A line `output` with no `as` SHALL make the block `main`, so each other `output` SHALL set its own name with `as`. The name `main` SHALL give the block no other role than its default `show`, and than the pane of a world that the requirement "The pane of a world" gives it.

#### Scenario: The main output is not the first output line
- **GIVEN** a layout holds the lines `editor`, `output as notices above editor` and `output left of notices`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]` and `quiet = ["sent"]`
- **WHEN** a world sends the line `A line.`, and the user runs the command `/world-switch nowhere/nobody`
- **THEN** the pane of `main` shows `A line.`, and the pane of `notices` shows a warning line

#### Scenario: No main output
- **GIVEN** `clients/layouts/side.toml` holds `place` with the lines `output as side` and `editor below side`, and `[outputs.side]` with `show = ["pages", "chan-*", "notices"]`
- **WHEN** the user runs `mu layout plan-show side`
- **THEN** the exit status is 0, and stdout holds `1. output as side` and `2. editor below side`

#### Scenario: No main output and no output of the notices
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `output as side above editor`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `notices`

#### Scenario: A second main output
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as main right of editor`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 3` and `main`

#### Scenario: A second screen with no main
- **GIVEN** `clients/layouts/side.toml` holds `place` with the lines `output as side` and `editor below side`, `quiet = ["*"]`, and `[outputs.side]` with `show = ["pages", "chan-*", "notices"]`
- **AND** `clients/devices/<id of side>.toml` holds `layout = "side"`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` on the device `side` in a terminal of 80 columns and 24 rows, the world `alpha/aria` sends `Welcome, aria.` in the stream `main`, and then the line `Hi there.` in the stream `pages`
- **THEN** the pane of `side` shows `Hi there.`
- **AND** no row shows `Welcome, aria.`, and no row shows a warning line
- **AND** row 24 is the editor

#### Scenario: The default layout keeps main
- **GIVEN** the configuration directory of the server holds no `clients` directory, and a server serves it
- **WHEN** the user runs `mu layout plan-show default`
- **THEN** stdout holds `1. output`, `2. tabs above main`, `3. editor below main` and `4. statusline below editor`, and `quiet = ["sent"]`

#### Scenario: The table of main with all worlds in a layout with no main
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output as notices` and `editor below notices`, and `[outputs.main]` with `worlds = ["*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.main` and `worlds`

### Requirement: The client draws the layout of the current world
The client SHALL draw the layout of the current world. That SHALL be the layout of the `[world-layouts]` entry of its world name. With no such entry, it SHALL be the layout of the entry of its game. With neither, and with no current world, it SHALL be the layout of the field `layout`. The entry or the field that gives the layout on the screen is the choice in use.

#### Scenario: A world with its own layout
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 1 is not the tab row, and row 24 is the editor

#### Scenario: The focus moves to a world with no entry
- **GIVEN** the client of the scenario "A world with its own layout"
- **WHEN** the user runs the entry `world-next`
- **THEN** the tab of `beta/bryn` is the current world, and row 24 is the statusline

#### Scenario: A layout for a game
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `alpha = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client`
- **THEN** row 1 shows no tab

#### Scenario: The world entry comes before the game entry
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `alpha = "bare"` and `"alpha/aria" = "default"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** row 1 shows `[alpha/aria]`

#### Scenario: No world in focus
- **GIVEN** `clients/global.toml` holds `layout = "default"` and `[world-layouts]` with `alpha = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server with no world
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 24 is the statusline

#### Scenario: A world keeps its text across a change of layout
- **GIVEN** the client of the scenario "A world with its own layout", and the user typed `draft`
- **WHEN** the user runs the entry `world-next`, and then the entry `world-prev`
- **THEN** the editor holds `draft`, and row 24 is the editor

#### Scenario: A world entry of the global layer beats the layout of a device
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `alpha = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, `clients/devices/<id of side>.toml` holds `layout = "side"`, and `clients/layouts/side.toml` holds `place` with the lines `output as side` and `editor below side`, and `[outputs.side]` with `show = ["pages", "notices"]`
- **AND** a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` on the device `side`, and the current world is `alpha/aria`
- **THEN** the layout on the screen is `bare`
- **WHEN** the user runs the command `/layout-use-world side`
- **THEN** the layout on the screen is `side`, and `mu config show --device side` holds `world-layouts."alpha/aria" = "side"` with the source `clients/devices/<id of side>.toml`
