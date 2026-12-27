## RENAMED Requirements

- FROM: `### Requirement: An output shows the lines of its id`
- TO: `### Requirement: An output shows the lines of its name`

- FROM: `### Requirement: Each block has a stable id`
- TO: `### Requirement: Each block has a stable name`

- FROM: `### Requirement: Ids and stream names are lower case`
- TO: `### Requirement: Block names and stream names are lower case`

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
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `notices`

#### Scenario: Nine outputs
- **GIVEN** `clients/layouts/mine.toml` holds `editor` and nine lines that each place an `output` with its own name
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `output`

### Requirement: An output shows the lines of its name
Each line of text SHALL have one or more streams. The client SHALL take the streams of a line of a world from its event. The notices of the client SHALL be in the stream `notices`. An `output` with no `show` in its table SHALL show the stream with the same name as its name. The output `main` with no `show` SHALL show the streams `main` and `notices`. It SHALL NOT show the stream `sent` of the echo.

#### Scenario: One output shows the notices too
- **GIVEN** the layout `default` is in use, and the current world is the fake world `alpha/aria`
- **WHEN** the user runs the command `/world-switch nowhere/nobody`
- **THEN** the pane of `main` shows `Welcome, aria.` and a warning line

#### Scenario: An output for the notices
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **AND** the current world is the fake world `alpha/aria`
- **WHEN** the user runs the command `/world-switch nowhere/nobody`
- **THEN** the pane of `notices` shows a warning line
- **AND** the pane of `main` shows `Welcome, aria.` and no notice line

#### Scenario: An output with no stream yet
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as channels right of main`
- **WHEN** the client draws the screen
- **THEN** the pane of `channels` shows its title row and no other line

#### Scenario: The main output shows no echo
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`, and the current world is the fake world `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the pane of `main` shows no row that starts with `> `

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
- **AND** `clients/devices/side.toml` holds `layout = "side"`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client --device side` in a terminal of 80 columns and 24 rows, the world `alpha/aria` sends `Welcome, aria.` in the stream `main`, and then the line `Hi there.` in the stream `pages`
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

### Requirement: A layout can hold several editors
Each `editor` after the first SHALL set its own name with `as`. Each editor SHALL keep its own text for each world, and one more text while there is no current world. A key that sends SHALL send the text of the editor with the input focus to the current world, and SHALL clear only that editor. The editors of a world SHALL share the input history of that world.

#### Scenario: Two editors keep two texts
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor`
- **AND** the current world is the fake world `alpha/aria`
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
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 2` and `editor`

#### Scenario: Five editors
- **GIVEN** `clients/layouts/mine.toml` holds `editor` and four more lines that each place an editor with its own name
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `editor`

### Requirement: Each block has a stable name
Each block of a layout SHALL have a name that is unique in the layout. The default name SHALL be the kind of the block, but `main` for an `output`. A line SHALL set another name with `as`, such as `output as side right of main`. A name SHALL be 1 to 64 characters from `a` to `z`, `0` to `9`, `-` and `_`. It SHALL start with a letter, and SHALL NOT be a word of the sentences. An anchor, a command and a call SHALL name a block by its name. No change to another line SHALL change a name.

#### Scenario: An id in a later line
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `output as side right of main` and `tabs above side`
- **AND** a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 1 shows `[alpha/aria]` from column 42, and shows `[main]` from column 1

#### Scenario: An id twice
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor`, `output as main above editor` and `output as main at right`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 3` and `main`

#### Scenario: An id that is a word of the sentences
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `output as above above editor`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 2` and `above`

#### Scenario: The length of an id
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as <block> right of main`
- **WHEN** the user runs `mu layout plan-show mine` with a `<block>` of 64 letters `a`, and then with one of 65 letters `a`
- **THEN** the first run has the exit status 0
- **AND** the stderr of the second run holds one line that contains `line 3` and `64`

### Requirement: A bad sentence makes its layout bad
A layout SHALL be bad in each of these cases, and its notice SHALL name the line number and the word:

- an unknown block, an unknown form, or a bad size
- a block or a name that an earlier line placed
- an anchor that is not on an earlier line
- no `editor`
- no `output` that shows the stream `notices`
- more than 32 lines, or more than 8 levels of splits

#### Scenario: An unknown block
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `spawns above editor`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml`, `line 2` and `spawns`

#### Scenario: A block twice
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor`, `output above editor` and `output at top`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 3`, `main` and `as`

#### Scenario: A block that is not placed yet
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `tabs above main`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 2` and `main`

#### Scenario: No editor
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `tabs above main`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `editor`

#### Scenario: No output for the notices
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `[outputs.main]` with `show = ["main", "chan-*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `notices`

#### Scenario: A percent out of range
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `output above editor, 95%`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 2` and `95%`

#### Scenario: Too many lines
- **GIVEN** `clients/layouts/mine.toml` holds 33 lines
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `32`

### Requirement: A plan that mu writes again gives the same screen
When mu writes a plan again from a screen, the new plan SHALL give the same screen at each terminal size. It SHALL keep the name of each block, and the quiet streams and the tables of the layout.

#### Scenario: Any layout reads back
- **GIVEN** any valid layout, with or without quiet streams and tables
- **WHEN** mu writes a plan from it and reads that plan
- **THEN** the second layout equals the first, and each block has the same name
- **AND** the second layout has the same quiet streams and tables as the first

### Requirement: The client draws dividers and title rows
Between two panes, the client SHALL draw a rule. A pane of `output` SHALL show a title row in two cases: its pane is a stack, or the layout holds more than one `output`. The title row SHALL show the name of each block of the pane. The title row SHALL be the first row of the pane.

#### Scenario: Two text panes
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the client draws the screen
- **THEN** the first row of the left pane shows `[main]`, and the first row of the right pane shows `[notices]`

#### Scenario: One text pane has no title row
- **GIVEN** the layout `default` is in use, and a server has the fake world `alpha/aria`
- **WHEN** the client draws the screen
- **THEN** no row shows `[main]`

### Requirement: The tab label
The table `[tabs]` SHALL hold `label`, a template of 1 to 64 characters. Its default SHALL be `{world}`. The tab SHALL show the label in place of the world name. The marks of the focus, of unseen lines and of the sends that wait SHALL stay around it.

#### Scenario: A label with the number
- **GIVEN** `clients/global.toml` holds `[tabs]` with `label = "{number}:{character}"`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client`
- **THEN** the top row shows `[1:aria] 2:bryn`

#### Scenario: A label keeps the unseen mark
- **GIVEN** `clients/global.toml` holds `[tabs]` with `label = "{character}"`, the focus is on `alpha/aria`, and the fake world `beta/bryn` sent a line
- **WHEN** the client draws the screen
- **THEN** the top row shows `bryn*`

### Requirement: The fields of a tab label
The label SHALL replace each field with its value. `{{` SHALL give `{`, and `}}` SHALL give `}`. The fields SHALL be these:

- `{world}`: the world name
- `{game}`: the part of the name before the first `/`
- `{character}`: the part of the name after the first `/`
- `{number}`: the place of the world in the tabs, from 1

#### Scenario: The game and the character
- **GIVEN** `clients/global.toml` holds `[tabs]` with `label = "{character}@{game}"`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** the top row shows `[aria@alpha]`

#### Scenario: Braces
- **GIVEN** `clients/global.toml` holds `[tabs]` with `label = "{{{character}}}"`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** the top row shows `[{aria}]`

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
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `alpha = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, `clients/devices/side.toml` holds `layout = "side"`, and `clients/layouts/side.toml` holds `place` with the lines `output as side` and `editor below side`, and `[outputs.side]` with `show = ["pages", "notices"]`
- **AND** a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client --device side`, and the current world is `alpha/aria`
- **THEN** the layout on the screen is `bare`
- **WHEN** the user runs the command `/layout-use-world side`
- **THEN** the layout on the screen is `side`, and `mu config show --device side` holds `world-layouts."alpha/aria" = "side"` with the source `clients/devices/side.toml`

### Requirement: An output can show the streams of a set of worlds
An `output` whose table has `worlds` SHALL show its streams for each world that one of its patterns matches, in one pane. If the current world changes, it SHALL keep its lines. A pattern SHALL be a glob with `*` and `?` that matches the whole name of a world, and `*` SHALL also match `/`. A pattern that matches no world SHALL be no error. The table of `main` SHALL NOT set `worlds`.

#### Scenario: A page from another world
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as chat right of main`, with `[outputs.chat]` `worlds = ["*"]`, and the server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user runs `/world-switch beta/bryn`, types `[Public] hi`, presses Enter, and runs `/world-switch alpha/aria`
- **THEN** the pane of `chat` shows `beta/bryn: You say, "[Public] hi"`
- **AND** the pane of `main` shows `Welcome, aria.`

#### Scenario: Two worlds of three
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as chat right of main`, with `[outputs.chat]` `worlds = ["alpha/*", "beta/bryn"]`, and the server has the fake worlds `alpha/aria`, `beta/bryn` and `gamma/gil`
- **WHEN** the user sends `[Public] one` to `alpha/aria`, `[Public] two` to `beta/bryn` and `[Public] three` to `gamma/gil`
- **THEN** the pane of `chat` shows `alpha/aria: You say, "[Public] one"` and `beta/bryn: You say, "[Public] two"`
- **AND** the client shows one warning line that contains `chat` and `gamma/gil`, and after that line no pane of `chat` shows `[Public] three`

#### Scenario: A list that leaves out the current world
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as chat right of main`, with `[outputs.chat]` `worlds = ["beta/*"]`, and the current world is the fake world `alpha/aria`
- **WHEN** the user sends `[Public] hi`
- **THEN** the pane of `chat` does not show `[Public] hi`
- **AND** the pane of `main` shows one warning line that contains `chat` and `alpha/aria`

#### Scenario: A pattern that matches no world
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as comms right of main` and `[outputs.comms]` with `worlds = ["zeta/*"]`, and the server has no world of the game `zeta`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** the exit status is 0, and stdout holds `worlds = ["zeta/*"]`

#### Scenario: Patterns of all worlds
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as comms right of main` and `[outputs.comms]` with `show = ["chan-*", "pages"]` and `worlds = ["*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stdout holds `[outputs.comms]`, `show = ["chan-*", "pages"]` and `worlds = ["*"]`

#### Scenario: The main output of all worlds
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `[outputs.main]` with `worlds = ["*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.main` and `worlds`

#### Scenario: The id all
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as all right of main`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stdout holds the line `3. output as all right of main`

#### Scenario: The scope after the place
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as chat of all worlds right of main`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 3` and `of`

#### Scenario: A place command with the scope
- **GIVEN** the layout `default` is in use, and the current world is the fake world `alpha/aria`
- **WHEN** the user runs `/block-place output as notices right of main`, `/output-set notices worlds all` and then `/world-switch nowhere/nobody`
- **THEN** the pane of `notices` shows a line that starts with `alpha/aria: 🔶 ` and contains `nowhere/nobody`

### Requirement: A line in an output of a set of worlds names its owner
Each line in an output with `worlds` SHALL start with its owner and `: `. This SHALL hold for a list that matches one world too. The owner of a line of a world SHALL be the name of the world. The owner of a notice of the client SHALL be the world that the notice belongs to. A notice that belongs to no world SHALL show in each output with `worlds` that shows the stream `notices`, whatever its patterns, with the owner `client`. The prefix SHALL be dim.

#### Scenario: Two worlds in one pane
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as chat right of main`, with `[outputs.chat]` `worlds = ["*"]`, and the server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user sends `[Public] one` to `alpha/aria`, runs `/world-switch beta/bryn`, and sends `[Public] two`
- **THEN** the pane of `chat` shows `alpha/aria: You say, "[Public] one"` above `beta/bryn: You say, "[Public] two"`

#### Scenario: One world in the list
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as chat right of main`, with `[outputs.chat]` `worlds = ["alpha/aria"]`, and the current world is the fake world `alpha/aria`
- **WHEN** the user sends `[Public] one`
- **THEN** the pane of `chat` shows `alpha/aria: You say, "[Public] one"`

#### Scenario: A notice in an output of all worlds
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`, with `[outputs.main]` `show = ["main"]` and `[outputs.notices]` `worlds = ["*"]`, and the server has no world
- **WHEN** the user types `hi` and presses Enter
- **THEN** the pane of `notices` shows a line that starts with `client: 🔶 `

#### Scenario: A notice of no world in a list of one game
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`, with `[outputs.notices]` `worlds = ["alpha/*"]`, and the server has no world
- **WHEN** the user types `hi` and presses Enter
- **THEN** the pane of `notices` shows a line that starts with `client: 🔶 `

### Requirement: A world sends a line by its own layout
A line of a world SHALL go to the panes that the layout of that world names for its streams. A pane of an output with `worlds` SHALL show the lines of each world whose layout has an output with that name and the same list of patterns, and that the list matches. Two outputs with the same name and different lists SHALL have two panes. If the current world changes to a world whose layout has no such output, that pane SHALL NOT show.

#### Scenario: A world with another layout
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the world `alpha/aria` has a layout with the lines `output`, `editor below main`, `output as chat right of main` and `[outputs.chat]` `worlds = ["*"]`, and the world `beta/bryn` has the layout `default`
- **WHEN** the user sends `[Public] two` to `beta/bryn`, and runs `/world-switch alpha/aria`
- **THEN** the pane of `chat` does not show `beta/bryn: You say, "[Public] two"`

#### Scenario: Two lists for one id
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the world `alpha/aria` has a layout with the lines `output`, `editor below main`, `output as chat right of main` and `[outputs.chat]` `worlds = ["alpha/*"]`
- **AND** the world `beta/bryn` has a layout with the same lines and `[outputs.chat]` `worlds = ["*"]`
- **WHEN** the user sends `[Public] two` to `beta/bryn`, and runs `/world-switch alpha/aria`
- **THEN** the pane of `chat` does not show `beta/bryn: You say, "[Public] two"`

### Requirement: Block names and stream names are lower case
The name of a block, each key of `outputs` and each pattern SHALL be lower case. Before mu checks one of them, it SHALL turn each upper-case letter to lower case. A plan SHALL show the lower-case form.

#### Scenario: An id in upper case
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as Comms right of main` and `[outputs.COMMS]` with `show = ["Chan-*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stdout holds `3. output as comms right of main`, `[outputs.comms]` and `show = ["chan-*"]`

#### Scenario: Two keys for one id
- **GIVEN** `clients/layouts/mine.toml` holds `[outputs.comms]` and `[outputs.Comms]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `comms`

### Requirement: A place changes no table
A `/block-place` SHALL change no table. A table SHALL stay when its output is hidden, and SHALL apply again when a line places that name. A table of a name that no line places SHALL have no effect.

#### Scenario: A move keeps the table
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as comms below main`, with `[outputs.comms]` `show = ["chan-*"]` and `worlds = ["*"]`
- **WHEN** the user runs `/block-place output as comms right of main`
- **THEN** the third line is `output as comms right of main`
- **AND** `/output-set comms` shows `show = ["chan-*"]` and `worlds = ["*"]`

#### Scenario: A hidden output keeps its table
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as comms below main`, with `[outputs.comms]` `show = ["chan-*"]` and `worlds = ["*"]`
- **WHEN** the user runs `/block-hide comms` and then `/block-place output as comms right of main`
- **THEN** `/output-set comms` shows `show = ["chan-*"]`

#### Scenario: A table of no line
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `[outputs.gone]` with `show = ["chan-*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** the exit status is 0, and stdout holds `[outputs.gone]`

### Requirement: An output shows the streams of its table
The `show` of `[outputs.<block>]` SHALL set the streams of the output `<block>`. A pattern SHALL be a glob with `*` and `?`. An output SHALL show a stream that matches at least one pattern. The order SHALL NOT matter. With no `show`, the output SHALL show its default streams.

#### Scenario: One output for all channels
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\[(\w+)\] '` and `stream = "chan-$1"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as comms right of main`, with `[outputs.comms]` `show = ["chan-*", "pages"]`, and the current world is the fake world `alpha/aria`
- **WHEN** the user sends `[Public] one` and `[Ooc] two`
- **THEN** the pane of `comms` shows `You say, "[Public] one"` and `You say, "[Ooc] two"`
- **AND** the pane of `main` shows neither

### Requirement: The guide of the layouts describes the tables
The guide `docs/src/content/docs/guides/layouts.md` SHALL describe `[outputs.<block>]` and `quiet`, and SHALL list the four lines of the layout `default`. It SHALL show a table that shows the stream `sent`.

#### Scenario: The tables in the guide
- **GIVEN** the file `docs/src/content/docs/guides/layouts.md` of the repository
- **WHEN** a reader reads the guide
- **THEN** it holds `quiet = ["sent"]` with the lines of `default`, and a table that shows `sent`

### Requirement: The tables of a layout are checked
A layout SHALL be bad if a key of `outputs` is no block name, if a table holds a field other than `show`, `omit` and `worlds`, if a table names a block that the plan places and that is no `output`, or if the layout holds more than 32 tables.

#### Scenario: A table of the editor
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `[outputs.editor]` with `show = ["pages"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.editor`

#### Scenario: An unknown field of a table
- **GIVEN** `clients/layouts/mine.toml` holds `[outputs.main]` with `shows = ["main"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `shows`

#### Scenario: The old field all_worlds
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `output as chat right of main`, and `[outputs.chat]` with `all_worlds = true`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml`, `all_worlds`, `output-worlds` and `mu migrate --apply`

#### Scenario: A table of no line has no part in a check
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output` and `editor below main`, `[outputs.main]` with `show = ["main"]`, and `[outputs.gone]` with `show = ["notices"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `notices`

#### Scenario: A table of no line takes no line
- **GIVEN** the layout in use holds the lines `output` and `editor below main`, with `[outputs.gone]` `show = ["pages"]`, and the current world is the fake world `alpha/aria`
- **WHEN** a line of `alpha/aria` with the one stream `pages` comes
- **THEN** the pane of `main` shows one warning line that contains `pages`

#### Scenario: Thirty-two tables
- **GIVEN** a layout file with 32 tables of `outputs`
- **WHEN** mu reads it
- **THEN** mu takes the layout

#### Scenario: Too many tables
- **GIVEN** a layout file with 33 tables of `outputs`
- **WHEN** mu reads it
- **THEN** the error holds `32`

### Requirement: A bad list of worlds is refused
IF the list `worlds` of a table is empty, holds more than 32 patterns, or holds a pattern that is empty, longer than 129 characters, or has a character other than `a` to `z`, `0` to `9`, `-`, `/`, `*` and `?`, THEN the layout SHALL be bad. A pattern with no `*` and no `?` SHALL be a world name. Before mu checks a pattern, it SHALL turn each upper-case letter to lower case. The error SHALL name the field `outputs.<block>.worlds`.

#### Scenario: An empty list of worlds
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `worlds = []`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.side.worlds`

#### Scenario: A game name with no wildcard
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `worlds = ["alpha"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.side.worlds` and `alpha`

#### Scenario: An empty pattern
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `worlds = [""]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.side.worlds`

#### Scenario: A character that no world id holds
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `worlds = ["alpha/a_b*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.side.worlds` and `alpha/a_b*`

#### Scenario: A list of worlds at both limits
- **GIVEN** a layout file whose output `side` has `worlds` with 32 patterns, one of them of 129 characters
- **WHEN** mu reads it
- **THEN** mu takes the layout

#### Scenario: A list of 33 worlds
- **GIVEN** a layout file whose output `side` has `worlds` with 33 patterns
- **WHEN** mu reads it
- **THEN** the error names `outputs.side.worlds` and holds `32`

#### Scenario: A pattern of 130 characters
- **GIVEN** a layout file whose output `side` has `worlds` with one pattern of 130 characters
- **WHEN** mu reads it
- **THEN** the error names `outputs.side.worlds` and holds `129`

#### Scenario: A pattern in upper case
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `worlds = ["Alpha/*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stdout holds `worlds = ["alpha/*"]`

### Requirement: A pane with a group shows its tabs in the title row
WHEN the block in front of a pane of `output` has a `group`, the pane SHALL show a title row, also with one output on the screen. The title row SHALL show the names of the blocks of the pane, then ` | `, then the name of each tab of that block. The name of the tab in front SHALL be in square brackets.

#### Scenario: One text pane with a group
- **GIVEN** the layout in use holds the lines `output` and `editor below main`, with `[outputs.main]` `group = "stream"`, and a server has the fake world `alpha/aria`
- **WHEN** the client draws the screen
- **THEN** the first row of the pane shows `[main] | [all]`

### Requirement: A tab of an output with worlds belongs to one world
WHERE an output has both `worlds` and `group`, the world of a line SHALL be part of the key of its tab. The name of such a tab SHALL start with the character part of the world name and `:`, such as `aria:Bob` or `aria:chan-public`. A notice of the client SHALL key no tab.

#### Scenario: A notice of the client
- **GIVEN** the layout in use holds the output `main` with `show = ["*"]`, `worlds = ["*"]` and `group = "stream"`
- **WHEN** the client core adds a notice
- **THEN** the tab `all` of `main` holds the notice, and the pane has no tab beside `all`

#### Scenario: One person in two worlds
- **GIVEN** the configured worlds `alpha/aria` and `beta/bryn` of the type `tinymux`, and the layout of each holds the output `pages` with `show = ["pages"]`, `worlds = ["*"]` and `group = "player"`
- **WHEN** the game of each world sends `Bob pages: hi`
- **THEN** the title row of `pages` shows `[pages] | [all] aria:Bob bryn:Bob`

### Requirement: A renamed block joins a shared pane
The layouts in use that have an output with the same name and the same list of `worlds` share one pane. WHEN one of these layouts renames that output, the lines of the pane SHALL move to the new name. IF another layout in use already has the new name with the same list, and that pane holds a line, THEN no lines SHALL move, and the renamed block SHALL show that pane as it is. A rename that arrange mode or a failed save takes back SHALL undo what that rename did.

#### Scenario: The same rename in two layouts
- **GIVEN** `alpha/aria` uses `mine` and `beta/bryn` uses `other`, both have the output `main-2` with `worlds = ["*"]`, and its pane holds a line
- **WHEN** the user renames `main-2` to `channels` in `mine`, and then in `other`
- **THEN** the pane of `channels` shows the line for both worlds

#### Scenario: Esc after the block joined
- **GIVEN** the same two layouts, where `mine` already has the name `channels`
- **WHEN** the user renames `main-2` to `channels` in arrange mode in `other`, and presses Esc two times
- **THEN** the pane of `channels` shows the line for `alpha/aria`
