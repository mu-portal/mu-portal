# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: One output is the main output`
- TO: `### Requirement: At most one output is the main output`
- FROM: `### Requirement: A layout always keeps main and the notices`
- TO: `### Requirement: A layout always keeps an output of the notices`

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
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `notices`

#### Scenario: Nine outputs
- **GIVEN** `clients/layouts/mine.toml` holds `editor` and nine lines that each place an `output` with its own id
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `output`

### Requirement: At most one output is the main output
A layout SHALL hold at most one `output` with the id `main`, and a layout with none SHALL be good. A line `output` with no `as` SHALL make the block `main`, so each other `output` SHALL set its own id with `as`. The id `main` SHALL give the block no other role than its default `show`, and than the pane of a world that the requirement "The pane of a world" gives it.

#### Scenario: The main output is not the first output line
- **GIVEN** a layout holds the lines `editor`, `output as notices above editor` and `output left of notices`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]` and `quiet = ["sent"]`
- **WHEN** a world sends the line `A line.`, and the user runs the command `/focus nowhere/nobody`
- **THEN** the pane of `main` shows `A line.`, and the pane of `notices` shows a warning line

#### Scenario: No main output
- **GIVEN** `clients/layouts/side.toml` holds `place` with the lines `output as side` and `editor below side`, and `[outputs.side]` with `show = ["pages", "chan-*", "notices"]`
- **WHEN** the user runs `mu layout show side`
- **THEN** the exit status is 0, and stdout holds `1. output as side` and `2. editor below side`

#### Scenario: No main output and no output of the notices
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `output as side above editor`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `notices`

#### Scenario: A second main output
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as main right of editor`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `line 3` and `main`

#### Scenario: A second screen with no main
- **GIVEN** `clients/layouts/side.toml` holds `place` with the lines `output as side` and `editor below side`, `quiet = ["*"]`, and `[outputs.side]` with `show = ["pages", "chan-*", "notices"]`
- **AND** `clients/devices/side.toml` holds `layout = "side"`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client --device side` in a terminal of 80 columns and 24 rows, the world `alpha/aria` sends `Welcome, aria.` in the stream `main`, and then the line `Hi there.` in the stream `pages`
- **THEN** the pane of `side` shows `Hi there.`
- **AND** no row shows `Welcome, aria.`, and no row shows a warning line
- **AND** row 24 is the editor

#### Scenario: The default layout keeps main
- **GIVEN** the configuration directory of the server holds no `clients` directory, and a server serves it
- **WHEN** the user runs `mu layout show default`
- **THEN** stdout holds `1. output`, `2. tabs above main`, `3. editor below main` and `4. statusline below editor`, and `quiet = ["sent"]`

#### Scenario: The table of main with all worlds in a layout with no main
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output as notices` and `editor below notices`, and `[outputs.main]` with `all_worlds = true`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `outputs.main` and `all_worlds`

### Requirement: A bad sentence makes its layout bad
A layout SHALL be bad in each of these cases, and its notice SHALL name the line number and the word:

- an unknown block, an unknown form, or a bad size
- a block or an id that an earlier line placed
- an anchor that is not on an earlier line
- no `editor`
- no `output` that shows the stream `notices`
- more than 32 lines, or more than 8 levels of splits

#### Scenario: An unknown block
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `spawns above editor`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml`, `line 2` and `spawns`

#### Scenario: A block twice
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor`, `output above editor` and `output at top`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `line 3`, `main` and `as`

#### Scenario: A block that is not placed yet
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `tabs above main`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `line 2` and `main`

#### Scenario: No editor
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `tabs above main`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `editor`

#### Scenario: No output for the notices
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `[outputs.main]` with `show = ["main", "chan-*"]`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `notices`

#### Scenario: A percent out of range
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `output above editor, 95%`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `line 2` and `95%`

#### Scenario: Too many lines
- **GIVEN** `clients/layouts/mine.toml` holds 33 lines
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `32`

### Requirement: The client draws the layout of the world in focus
The client SHALL draw the layout of the world in focus. That SHALL be the layout of the `[world-layouts]` entry of its world id. With no such entry, it SHALL be the layout of the entry of its game. With neither, and with no world in focus, it SHALL be the layout of the field `layout`. The entry or the field that gives the layout on the screen is the choice in use.

#### Scenario: A world with its own layout
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 1 is not the tab row, and row 24 is the editor

#### Scenario: The focus moves to a world with no entry
- **GIVEN** the client of the scenario "A world with its own layout"
- **WHEN** the user runs the entry `focus-next`
- **THEN** the tab of `beta/bryn` has the focus, and row 24 is the statusline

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
- **WHEN** the user runs the entry `focus-next`, and then the entry `focus-prev`
- **THEN** the editor holds `draft`, and row 24 is the editor

#### Scenario: A world entry of the global layer beats the layout of a device
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `alpha = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, `clients/devices/side.toml` holds `layout = "side"`, and `clients/layouts/side.toml` holds `place` with the lines `output as side` and `editor below side`, and `[outputs.side]` with `show = ["pages", "notices"]`
- **AND** a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client --device side`, and the world in focus is `alpha/aria`
- **THEN** the layout on the screen is `bare`
- **WHEN** the user runs the command `/layout here side`
- **THEN** the layout on the screen is `side`, and `mu config show --device side` holds `world-layouts."alpha/aria" = "side"` with the source `clients/devices/side.toml`

### Requirement: A layout always keeps an output of the notices
IF a change leaves the layout with no output that shows `notices`, THEN the client SHALL refuse the change, also from a command, the mouse or arrange mode. The refusal SHALL change nothing, and SHALL show a notice with the reason. A change that leaves the layout with no `main` and with an output that shows `notices` SHALL NOT be refused, and SHALL ask for no confirmation.

#### Scenario: Hide the main output
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/pane hide main`
- **THEN** the pane of `main` still shows
- **AND** the pane of `main` shows a warning line that contains `main`

#### Scenario: Hide the only output of the notices
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user runs the command `/pane hide notices`
- **THEN** the pane of `notices` still shows, and its last line is a warning line that contains `notices`

#### Scenario: Hide a second output of the notices
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`
- **WHEN** the user runs the command `/pane hide notices`
- **THEN** the screen shows no pane of `notices`

#### Scenario: Hide main while another output shows the notices
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`, with `quiet = ["sent"]`
- **WHEN** the user runs the command `/pane hide main`
- **THEN** the screen shows no pane of `main`, and the plan holds no line that places `main`
- **AND** the client asks the server to save the layout one time

#### Scenario: Hide main while no other output shows the notices
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as pages right of main`
- **WHEN** the user runs the command `/pane hide main`
- **THEN** the pane of `main` still shows, and its last line is a warning line that contains `notices`

#### Scenario: Hide main in arrange mode
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`, and arrange mode is on
- **WHEN** the user picks `main` and presses the key of `arrange-hide`
- **THEN** the screen shows no pane of `main`
- **WHEN** the user presses Esc
- **THEN** the pane of `main` shows again, and the server got no save

#### Scenario: Place main again
- **GIVEN** the layout in use holds the lines `output as notices` and `editor below notices`, with `[outputs.main]` `show = ["main"]`
- **WHEN** the user runs the command `/place output left of notices`
- **THEN** the pane of `main` shows, and its table has `show = ["main"]`

## ADDED Requirements

### Requirement: The pane of a world
The pane of a world SHALL be the pane of the output `main` of the layout of that world. IF that layout holds no `main`, THEN it SHALL be the pane of the output on the lowest-numbered output line of the plan, also when that output shows no line of the world or shows all worlds. WHILE another output is in front of the stack of that output, it SHALL be the pane of the output in front. The pane of no world SHALL follow the same rule in the layout of no world.

#### Scenario: The lowest-numbered output line
- **GIVEN** the layout of `alpha/aria` holds the lines `editor`, `output as chat above editor` and `output as side left of chat`, with `[outputs.chat]` `show = ["chan-*", "notices"]`, and `alpha/aria` has the focus
- **WHEN** the client takes a snapshot
- **THEN** the pane of the world is the pane of `chat`

#### Scenario: The main output beats the order of the lines
- **GIVEN** the layout of `alpha/aria` holds the lines `editor`, `output as side above editor` and `output left of side`, and `alpha/aria` has the focus
- **WHEN** the client takes a snapshot
- **THEN** the pane of the world is the pane of `main` of `alpha/aria`

#### Scenario: The output in front of the stack
- **GIVEN** the layout of `alpha/aria` holds the lines `output as side`, `editor below side` and `output as chat with side`, with `[outputs.side]` `show = ["pages", "notices"]`, and `alpha/aria` has the focus
- **WHEN** the user runs the entry `pane-next`, and the client takes a snapshot
- **THEN** the title row shows `side [chat]`, and the pane of the world is the pane of `chat`

#### Scenario: The first output shows all worlds
- **GIVEN** the layout of `alpha/aria` holds the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]` and `all_worlds = true`, and `alpha/aria` has the focus
- **WHEN** the client takes a snapshot
- **THEN** the pane of the world is the one pane of `side` of all worlds

#### Scenario: The pane of no world
- **GIVEN** the field `layout` names a layout with the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]`, and the server has no world
- **WHEN** the client takes a snapshot
- **THEN** the pane of the world is the pane of `side` of no world

### Requirement: The stream main of a layout with no main
WHILE no output of the layout of a world shows the stream `main`, a line of that world in the one stream `main` SHALL give the notice of a stream with no output, unless `main` is a quiet stream of that layout. The text and the count of that notice SHALL be the ones of the requirement "A stream with no output gets one notice".

#### Scenario: A layout with no main and no quiet stream
- **GIVEN** the layout of `alpha/aria` holds the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]` and no quiet stream, and `alpha/aria` has the focus
- **WHEN** the world `alpha/aria` sends `one` and `two` in the stream `main`
- **THEN** the pane of `side` shows one warning line that contains `main` and `alpha/aria`
- **AND** no pane shows `one` or `two`

#### Scenario: A second screen that is quiet
- **GIVEN** the layout of `alpha/aria` holds the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]` and `quiet = ["*"]`, and `alpha/aria` has the focus
- **WHEN** the world `alpha/aria` sends `one` in the stream `main`
- **THEN** the screen shows no warning line
