# Spec Delta

## ADDED Requirements

### Requirement: A place changes no table
A `/place` SHALL change no table. A table SHALL stay when its output is hidden, and SHALL apply again when a line places that id. A table of an id that no line places SHALL have no effect.

#### Scenario: A move keeps the table
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as comms below main`, with `[outputs.comms]` `show = ["chan-*"]` and `all_worlds = true`
- **WHEN** the user runs `/place output as comms right of main`
- **THEN** the third line is `output as comms right of main`
- **AND** `/output comms` shows `show = ["chan-*"]` and `all_worlds = true`

#### Scenario: A hidden output keeps its table
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as comms below main`, with `[outputs.comms]` `show = ["chan-*"]` and `all_worlds = true`
- **WHEN** the user runs `/pane hide comms` and then `/place output as comms right of main`
- **THEN** `/output comms` shows `show = ["chan-*"]`

#### Scenario: A table of no line
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `[outputs.gone]` with `show = ["chan-*"]`
- **WHEN** the user runs `mu layout show mine`
- **THEN** the exit status is 0, and stdout holds `[outputs.gone]`

### Requirement: A layout has a list of quiet streams
A layout SHALL have a list `quiet` of patterns, which is empty when the field is absent. A stream that one of them matches SHALL be a quiet stream of the layout. The list SHALL place no block.

#### Scenario: A layout keeps its quiet streams
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `quiet = ["sent", "chan-*"]`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stdout holds `quiet = ["sent", "chan-*"]` after the numbered lines

### Requirement: An output shows the streams of its table
The `show` of `[outputs.<id>]` SHALL set the streams of the output `<id>`. A pattern SHALL be a glob with `*` and `?`. An output SHALL show a stream that matches at least one pattern. The order SHALL NOT matter. With no `show`, the output SHALL show its default streams.

#### Scenario: One output for all channels
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\[(\w+)\] '` and `stream = "chan-$1"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as comms right of main`, with `[outputs.comms]` `show = ["chan-*", "pages"]`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user sends `[Public] one` and `[Ooc] two`
- **THEN** the pane of `comms` shows `You say, "[Public] one"` and `You say, "[Ooc] two"`
- **AND** the pane of `main` shows neither

### Requirement: A table omits the lines of a stream
An `output` SHALL NOT show a line that has a stream which its `omit` matches, also when another stream of the line matches its `show`.

#### Scenario: A page stays out of main
- **GIVEN** `global.toml` has the rule `page` with `pattern = '^You say, "page'` and `stream = ["pages", "main"]`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as pages right of main`, with `[outputs.main]` `omit = ["pages"]`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user sends `page hi`
- **THEN** the pane of `pages` shows `You say, "page hi"`, and the pane of `main` does not

#### Scenario: A channel left out of a wildcard
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\[(\w+)\] '` and `stream = "chan-$1"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as comms right of main`, with `[outputs.comms]` `show = ["chan-*"]` and `omit = ["chan-ooc"]`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user sends `[Public] one` and `[Ooc] two`
- **THEN** the pane of `comms` shows the line of `Public` and not the line of `Ooc`

#### Scenario: A line that each output omits
- **GIVEN** the layout in use holds the lines `output` and `editor below main` and no other output, with `[outputs.main]` `omit = ["pages"]`, and the world in focus is the fake world `alpha/aria`
- **WHEN** a line of `alpha/aria` with the streams `pages` and `main` comes
- **THEN** the pane of `main` does not show the line
- **AND** it shows one warning line that contains `pages`, and no warning that names the stream `main`

#### Scenario: An omitted stream that a wildcard shows
- **GIVEN** the layout in use holds the lines `output` and `editor below main`, with `[outputs.main]` `show = ["main", "notices", "chan-*"]` and `omit = ["chan-ooc"]`, and `quiet = ["sent", "chan-ooc"]`
- **WHEN** a line of `alpha/aria` with the streams `chan-ooc` and `main` comes
- **THEN** the screen shows neither the line nor a warning

#### Scenario: The only output of the notices omits them
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `[outputs.main]` with `omit = ["notices"]`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `notices`

### Requirement: The tables of a layout are checked
A layout SHALL be bad if a key of `outputs` is no id, if a table holds a field other than `show`, `omit` and `all_worlds`, if a table names a block that the plan places and that is no `output`, or if the layout holds more than 32 tables.

#### Scenario: A table of the editor
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `[outputs.editor]` with `show = ["pages"]`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `outputs.editor`

#### Scenario: An unknown field of a table
- **GIVEN** `clients/layouts/mine.toml` holds `[outputs.main]` with `shows = ["main"]`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `shows`

#### Scenario: A table of no line has no part in a check
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output` and `editor below main`, `[outputs.main]` with `show = ["main"]`, and `[outputs.gone]` with `show = ["notices"]`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `notices`

#### Scenario: A table of no line takes no line
- **GIVEN** the layout in use holds the lines `output` and `editor below main`, with `[outputs.gone]` `show = ["pages"]`, and the world in focus is the fake world `alpha/aria`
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

### Requirement: The guide of the layouts describes the tables
The guide `docs/src/content/docs/guides/layouts.md` SHALL describe `[outputs.<id>]` and `quiet`, and SHALL list the four lines of the layout `default`. It SHALL show a table that shows the stream `sent`.

#### Scenario: The tables in the guide
- **GIVEN** the file `docs/src/content/docs/guides/layouts.md` of the repository
- **WHEN** a reader reads the guide
- **THEN** it holds `quiet = ["sent"]` with the lines of `default`, and a table that shows `sent`

## MODIFIED Requirements

### Requirement: An output shows the lines of its id
Each line of text SHALL have one or more streams. The client SHALL take the streams of a line of a world from its event. The notices of the client SHALL be in the stream `notices`. An `output` with no `show` in its table SHALL show the stream with the same name as its id. The output `main` with no `show` SHALL show the streams `main` and `notices`. It SHALL NOT show the stream `sent` of the echo.

#### Scenario: One output shows the notices too
- **GIVEN** the layout `default` is in use, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user runs the command `/focus nowhere/nobody`
- **THEN** the pane of `main` shows `Welcome, aria.` and a warning line

#### Scenario: An output for the notices
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **AND** the world in focus is the fake world `alpha/aria`
- **WHEN** the user runs the command `/focus nowhere/nobody`
- **THEN** the pane of `notices` shows a warning line
- **AND** the pane of `main` shows `Welcome, aria.` and no notice line

#### Scenario: An output with no stream yet
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as channels right of main`
- **WHEN** the client draws the screen
- **THEN** the pane of `channels` shows its title row and no other line

#### Scenario: The main output shows no echo
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the pane of `main` shows no row that starts with `> `

### Requirement: One output is the main output
Each layout SHALL hold exactly one `output` with the id `main`. A line `output` with no `as` SHALL make the block `main`, so each other `output` SHALL set its own id with `as`. The id `main` SHALL give the block no other role than its default `show`.

#### Scenario: The main output is not the first output line
- **GIVEN** a layout holds the lines `editor`, `output as notices above editor` and `output left of notices`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]` and `quiet = ["sent"]`
- **WHEN** a world sends the line `A line.`, and the user runs the command `/focus nowhere/nobody`
- **THEN** the pane of `main` shows `A line.`, and the pane of `notices` shows a warning line

#### Scenario: No main output
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `output as side above editor`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `main`

### Requirement: A line stays in the output where it arrived
At the arrival of a line, the client SHALL put it into each `output` that shows one of its streams at that time. The client SHALL use the outputs for the world of the line. A later change of the layout SHALL NOT move the line. A notice SHALL be a line of the stream `notices` for the world in focus. The notice of a line that the server refused SHALL be a line of the stream `notices` for the world of that line, and SHALL come back after a Reset.

#### Scenario: A refused line goes to the notices
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor`, `output as notices right of main, 30%` and `alpha/aria` has the focus
- **AND** the layout also has the table `outputs.main` with `show = ["main"]` and `quiet = ["sent"]`
- **WHEN** the user sends the line `hi`, and the server refuses it with the reason `down`
- **THEN** the last line of the pane of `notices` is the warning line `down`
- **AND** the pane of `main` shows no notice line

#### Scenario: A refused line of a world that lost the focus
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor`, `output as notices right of main, 30%` and `alpha/aria` has the focus
- **AND** the layout also has the table `outputs.main` with `show = ["main"]` and `quiet = ["sent"]`
- **WHEN** the user sends the line `hi`, runs the command `/focus beta/bryn`, and the server then refuses the line with the reason `down`
- **THEN** no pane shows a notice line
- **AND** after the command `/focus alpha/aria`, the last line of the pane of `notices` is the warning line `down`

#### Scenario: A refused line after a Reset
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor`, `output as notices right of main, 30%` and `alpha/aria` has the focus
- **AND** the layout also has the table `outputs.main` with `show = ["main"]` and `quiet = ["sent"]`
- **WHEN** the server refuses a line of `alpha/aria` with the reason `down`, and then sends a Reset
- **THEN** the pane of `notices` shows the warning line `down` one time

#### Scenario: A line with no world goes to the notices
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, and the server has no world
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user types `hi` and presses Enter
- **THEN** the pane of `notices` shows a warning line, and the pane of `main` shows none

#### Scenario: A notice shows under the world in focus only
- **GIVEN** the layout `default` is in use, a server has the fake worlds `alpha/aria` and `beta/bryn`, and `alpha/aria` has the focus
- **WHEN** the user runs the command `/focus nowhere/nobody`, and then the entry `focus-next`
- **THEN** the pane of `main` shows `Welcome, bryn.` and no line that contains `nowhere/nobody`

#### Scenario: An output that comes later starts with new lines
- **GIVEN** the layout `default` is in use, the world in focus is the fake world `alpha/aria`, and the user ran the command `/focus nowhere/nobody`
- **WHEN** the user runs the command `/place output as notices right of main`
- **THEN** the pane of `notices` shows its title row and no other line
- **AND** the pane of `main` shows a warning line that contains `nowhere/nobody`

### Requirement: A layout is a plan of numbered lines
A layout SHALL be a plan: a list of 1 to 32 lines in order. mu SHALL show each line with its number, from 1, and each error about a line SHALL name its number. Each line SHALL place one block. The first line SHALL be one block, which takes the whole screen. Each later block line SHALL place one new block next to an anchor, a block of an earlier line: `<block> above <anchor>`, `below`, `left of` or `right of`. The new block SHALL take a part of the pane of the anchor, on that side.

#### Scenario: The output above the tabs
- **GIVEN** the layout in use holds the lines `output`, `tabs below main` and `editor below tabs`
- **AND** a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 22 shows `[alpha/aria]`, and `Welcome, aria.` shows above it

#### Scenario: A block beside another
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main` and `output as notices right of main`
- **AND** a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 1 shows `[alpha/aria]` over the whole width
- **AND** `Welcome, aria.` shows in the left half of the rows between

#### Scenario: The numbers of the lines
- **GIVEN** a server serves `<dir>`
- **WHEN** the user runs `mu layout show default`
- **THEN** stdout holds `1. output`, `2. tabs above main`, `3. editor below main` and `4. statusline below editor`

#### Scenario: A quiet line is no line
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `quiet sent`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `line 3` and `quiet`

#### Scenario: A sentence names no stream
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `output as comms showing chan-* above editor`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `line 2` and `showing`

### Requirement: A bad sentence makes its layout bad
A layout SHALL be bad in each of these cases, and its notice SHALL name the line number and the word:

- an unknown block, an unknown form, or a bad size
- a block or an id that an earlier line placed
- an anchor that is not on an earlier line
- no `editor`
- no `output` with the id `main`, or no `output` that shows the stream `notices`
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

### Requirement: A plan that mu writes again gives the same screen
When mu writes a plan again from a screen, the new plan SHALL give the same screen at each terminal size. It SHALL keep the id of each block, and the quiet streams and the tables of the layout.

#### Scenario: Any layout reads back
- **GIVEN** any valid layout, with or without quiet streams and tables
- **WHEN** mu writes a plan from it and reads that plan
- **THEN** the second layout equals the first, and each block has the same id
- **AND** the second layout has the same quiet streams and tables as the first

### Requirement: The built-in layouts
mu SHALL have one built-in layout, `default`, with the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `quiet = ["sent"]`, and no table. It SHALL be the default layout.

#### Scenario: The default layout
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `layout = "default"` with the source `default`

#### Scenario: The default screen
- **GIVEN** the configuration directory of the server holds no `clients` directory, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 1 shows `[alpha/aria]`, and rows 2, 21 and 23 are rules
- **AND** row 22 is the editor, and row 24 is the statusline

#### Scenario: The sidebar layout
- **GIVEN** `clients/layouts/sidebar.toml` holds `place` with the lines `output`, `tabs above main`, `editor below main`, `statusline below editor`, `output as notices right of main, 30%` and `clients/global.toml` holds `layout = "sidebar"`, and a server has the fake world `alpha/aria`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]` and `quiet = ["sent"]`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 1 shows `[alpha/aria]`, row 24 is the statusline, and a divider shows in column 56

#### Scenario: The sidebar keeps notices out of main
- **GIVEN** the layout of the scenario "The sidebar layout", and the world in focus is the fake world `alpha/aria`
- **WHEN** the user runs the command `/focus nowhere/nobody`
- **THEN** the pane of `notices` shows a warning line, and the pane of `main` shows none

#### Scenario: One built-in layout
- **GIVEN** the configuration directory of the server holds no `clients` directory, and a server serves it
- **WHEN** the user runs `mu layout list`
- **THEN** stdout names `default` and no other layout

#### Scenario: An old built-in name
- **GIVEN** `clients/global.toml` holds `layout = "classic"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds the lines of `default`, and stderr holds one line that contains `clients/global.toml` and `classic`

### Requirement: The client draws dividers and title rows
Between two panes, the client SHALL draw a rule. A pane of `output` SHALL show a title row in two cases: its pane is a stack, or the layout holds more than one `output`. The title row SHALL show the id of each block of the pane. The title row SHALL be the first row of the pane.

#### Scenario: Two text panes
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the client draws the screen
- **THEN** the first row of the left pane shows `[main]`, and the first row of the right pane shows `[notices]`

#### Scenario: One text pane has no title row
- **GIVEN** the layout `default` is in use, and a server has the fake world `alpha/aria`
- **WHEN** the client draws the screen
- **THEN** no row shows `[main]`

### Requirement: The client checks the layout that it gets
The client SHALL check the lines, the quiet streams and the tables of each layout that it gets with the same rules as the server. If the check fails, the client SHALL keep its layout and show a notice that names `layout`.

#### Scenario: A layout with no editor from the server
- **GIVEN** a client with the layout `default`
- **WHEN** it gets a configuration whose layout holds the one line `output`
- **THEN** the client keeps the layout `default`
- **AND** the screen shows an error line that contains `layout`

#### Scenario: A bad table from the server
- **GIVEN** a client with the layout `default`
- **WHEN** it gets a configuration whose layout has a `show` with the pattern `!chan`
- **THEN** the client keeps the layout `default`
- **AND** the screen shows an error line that contains `layout`

### Requirement: A bad list of patterns is refused
A list `show`, `omit` or `quiet` SHALL hold at most 32 patterns of at most 64 characters, and `show` at least 1. A pattern that is empty, starts with `!`, `re:`, `/` or a digit, is a word of the sentences, or holds a character other than those of a stream name, `*` and `?`, SHALL be bad. The error SHALL name the field.

#### Scenario: Only exclusions
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `show = ["chan-*", "!chan-ooc"]`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `outputs.side.show`, `!chan-ooc` and `omit`

#### Scenario: An empty list of patterns
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `show = []`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `outputs.side.show`

#### Scenario: A reserved pattern
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `omit = ["re:chan"]`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `outputs.side.omit` and `re:chan`

#### Scenario: A pattern that is a word
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `output as side right of main`, and the field `quiet = ["at"]`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `quiet` and `at`

#### Scenario: A pattern that starts with a digit
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `show = ["30"]`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `outputs.side.show` and `30`

#### Scenario: A list at both limits
- **GIVEN** a layout file whose `quiet` holds 32 patterns, one of them of 64 letters
- **WHEN** mu reads it
- **THEN** mu takes the layout

#### Scenario: A list of 33 patterns
- **GIVEN** a layout file whose `quiet` holds 33 patterns
- **WHEN** mu reads it
- **THEN** the error names `quiet` and holds `32`

#### Scenario: A pattern of 65 characters
- **GIVEN** a layout file whose `quiet` holds one pattern of 65 letters
- **WHEN** mu reads it
- **THEN** the error names `quiet` and holds `64`

### Requirement: A line shows in each output that matches it
A line SHALL show in each `output` that shows it. An output SHALL show a line if one of its streams matches the `show` of the output and none matches its `omit`. One output SHALL show a line one time.

#### Scenario: Two outputs show main
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as log right of main`, with `[outputs.log]` `show = ["main"]`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the client draws the screen
- **THEN** the panes of `main` and `log` each show `Welcome, aria.`

#### Scenario: A line in two streams of one output
- **GIVEN** `global.toml` has the rule `page` with `pattern = '^You say, "page'` and `stream = ["pages", "main"]`
- **AND** the layout `default` is in use with `[outputs.main]` `show = ["main", "notices", "pages"]`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user sends `page hi`
- **THEN** the pane of `main` shows `You say, "page hi"` one time

### Requirement: A stream with no output gets one notice
IF no output of the layout of its world shows a line, THEN the client SHALL show one warning, as a line of `notices` of that world, for each stream of the line that no `show` matches, or, if each is matched, for each that an `omit` matches, except a quiet one. It SHALL name the stream and the world. It SHALL show none again for that pair until it starts again or 256 newer pairs got one. A Reset SHALL make it forget each pair. The line SHALL stay in the journal.

#### Scenario: A channel with no output
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\[(\w+)\] '` and `stream = "chan-$1"`
- **AND** the layout `default` is in use, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user sends `[Public] one` and `[Public] two`
- **THEN** the pane of `main` shows one warning line that contains `chan-public` and `alpha/aria`
- **AND** the pane of `main` shows neither `You say, "[Public] one"` nor `You say, "[Public] two"`

#### Scenario: The notice of a stream comes back after a Reset
- **GIVEN** the layout `default` is in use, and a line of the stream `chan-public` of `alpha/aria` gave the notice of a stream with no output
- **WHEN** the server sends a Reset, and the replay of the journal sends that line again
- **THEN** the pane of `main` shows one line that contains `chan-public`

#### Scenario: The notice of a stream goes to the world of the line
- **GIVEN** the layout `default` is in use, the fake worlds `alpha/aria` and `beta/bob` exist, and `beta/bob` has the focus
- **WHEN** a line of the stream `chan-public` of `alpha/aria` comes
- **THEN** the pane of `main` of `beta/bob` shows no line that contains `chan-public`
- **AND** after the command `/focus alpha/aria`, the pane of `main` shows one line that contains `chan-public`

#### Scenario: The notice comes back after 256 newer pairs
- **GIVEN** the client showed the notice of the stream `chan-public` of `alpha/aria`
- **WHEN** lines of 256 other streams with no output come for `alpha/aria`
- **AND** a line of `chan-public` comes for `alpha/aria` again
- **THEN** the client shows the notice of `chan-public` a second time

#### Scenario: The echo with no quiet line
- **GIVEN** the layout in use holds the lines `output` and `editor below main` and no quiet stream, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user sends `one` and `two`
- **THEN** the pane of `main` shows one warning line that contains `sent` and `alpha/aria`

#### Scenario: A line that one output shows
- **GIVEN** the layout `default` is in use, and the world in focus is the fake world `alpha/aria`
- **WHEN** a line of `alpha/aria` with the streams `pages` and `main` comes
- **THEN** the pane of `main` shows the line one time
- **AND** the screen shows no warning that contains `pages`

#### Scenario: A stream alone after a line that showed
- **GIVEN** the layout `default` is in use, and a line of `alpha/aria` with the streams `pages` and `main` came
- **WHEN** a line of `alpha/aria` with the one stream `pages` comes
- **THEN** the pane of `main` shows one warning line that contains `pages` and `alpha/aria`

### Requirement: A layout always keeps main and the notices
A change can leave the layout with no `main`, or with no output that shows `notices`. Then the client SHALL refuse the change, also from a command, the mouse or arrange mode. The refusal SHALL change nothing, and SHALL show a notice with the reason.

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

### Requirement: An output can show the streams of all worlds
An `output` whose table has `all_worlds = true` SHALL show its streams for every world, in one pane. If the focus moves, it SHALL keep its lines. The table of `main` SHALL NOT set `all_worlds`.

#### Scenario: A page from another world
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as chat right of main`, with `[outputs.chat]` `all_worlds = true`, and the server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user runs `/focus beta/bryn`, types `[Public] hi`, presses Enter, and runs `/focus alpha/aria`
- **THEN** the pane of `chat` shows `beta/bryn: You say, "[Public] hi"`
- **AND** the pane of `main` shows `Welcome, aria.`

#### Scenario: Patterns of all worlds
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as comms right of main` and `[outputs.comms]` with `show = ["chan-*", "pages"]` and `all_worlds = true`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stdout holds `[outputs.comms]`, `show = ["chan-*", "pages"]` and `all_worlds = true`

#### Scenario: The main output of all worlds
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `[outputs.main]` with `all_worlds = true`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `outputs.main` and `all_worlds`

#### Scenario: The id all
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as all right of main`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stdout holds the line `3. output as all right of main`

#### Scenario: The scope after the place
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as chat of all worlds right of main`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `line 3` and `of`

#### Scenario: A place command with the scope
- **GIVEN** the layout `default` is in use, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user runs `/place output as notices right of main`, `/output notices worlds all` and then `/focus nowhere/nobody`
- **THEN** the pane of `notices` shows a line that starts with `alpha/aria: 🔶 ` and contains `nowhere/nobody`

### Requirement: A prompt goes to the outputs that show its streams
A prompt of a world SHALL be the unfinished line of each `output` of that world that shows it. An `output` of all worlds SHALL show no prompt, because its pane is shared.

#### Scenario: A prompt in two outputs
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `output as log right of main` and `output as chat below log`, with `[outputs.log]` `show = ["main"]` and `[outputs.chat]` `show = ["chan-*"]`
- **WHEN** the world `alpha/aria` sends the prompt `HP 10>` in the stream `main`
- **THEN** the panes of `main` and `log` show `HP 10>` as their unfinished line, and the pane of `chat` does not

#### Scenario: No prompt in an output of all worlds
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as log right of main`, with `[outputs.log]` `show = ["main"]` and `all_worlds = true`
- **WHEN** the world `alpha/aria` sends the prompt `HP 10>` in the stream `main`
- **THEN** the pane of `log` does not show `HP 10>`

### Requirement: A line in an output of all worlds names its owner
In an output of all worlds, each line SHALL start with its owner and `: `. The owner of a line of a world SHALL be the id of the world. The owner of a notice of the client SHALL be the world that the notice belongs to. A notice that belongs to no world SHALL have the owner `client`. The prefix SHALL be dim.

#### Scenario: Two worlds in one pane
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as chat right of main`, with `[outputs.chat]` `all_worlds = true`, and the server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user sends `[Public] one` to `alpha/aria`, runs `/focus beta/bryn`, and sends `[Public] two`
- **THEN** the pane of `chat` shows `alpha/aria: You say, "[Public] one"` above `beta/bryn: You say, "[Public] two"`

#### Scenario: A notice in an output of all worlds
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`, with `[outputs.main]` `show = ["main"]` and `[outputs.notices]` `all_worlds = true`, and the server has no world
- **WHEN** the user types `hi` and presses Enter
- **THEN** the pane of `notices` shows a line that starts with `client: 🔶 `

### Requirement: A world sends a line by its own layout
A line of a world SHALL go to the panes that the layout of that world names for its streams. A pane of all worlds SHALL show the lines of each world whose layout has an output of all worlds with that id. If the focus moves to a world whose layout has no such output, that pane SHALL NOT show.

#### Scenario: A world with another layout
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the world `alpha/aria` has a layout with the lines `output`, `editor below main`, `output as chat right of main` and `[outputs.chat]` `all_worlds = true`, and the world `beta/bryn` has the layout `default`
- **WHEN** the user sends `[Public] two` to `beta/bryn`, and runs `/focus alpha/aria`
- **THEN** the pane of `chat` does not show `beta/bryn: You say, "[Public] two"`

### Requirement: Ids and stream names are lower case
The id of a block, each key of `outputs` and each pattern SHALL be lower case. Before mu checks one of them, it SHALL turn each upper-case letter to lower case. A plan SHALL show the lower-case form.

#### Scenario: An id in upper case
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as Comms right of main` and `[outputs.COMMS]` with `show = ["Chan-*"]`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stdout holds `3. output as comms right of main`, `[outputs.comms]` and `show = ["chan-*"]`

#### Scenario: Two keys for one id
- **GIVEN** `clients/layouts/mine.toml` holds `[outputs.comms]` and `[outputs.Comms]`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `comms`

### Requirement: A quiet stream gets no notice
A quiet stream of the layout of its world SHALL give no notice of a stream with no output. The client SHALL NOT remember its pair in the memory of those notices.

#### Scenario: A quiet stream by a glob
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\[(\w+)\] '` and `stream = "chan-$1"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `quiet = ["sent", "chan-*"]`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user sends `[Public] one`
- **THEN** the screen shows no line that contains `chan-public`, and no line that contains `sent`

#### Scenario: An exclusion keeps the notice
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\[(\w+)\] '` and `stream = "chan-$1"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `quiet = ["sent", "chan-public"]`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user sends `[Public] one` and `[Ooc] two`
- **THEN** the pane of `main` shows one warning line that contains `chan-ooc`, and no line that contains `chan-public`

#### Scenario: A quiet stream does not fill the memory of the notices
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `quiet = ["sent", "chan-*"]`
- **AND** the client showed the notice of the stream `other` of `alpha/aria`
- **WHEN** lines of `alpha/aria` come in the streams `chan-0` to `chan-299`, one stream for each line
- **AND** a line of `other` comes for `alpha/aria` again
- **THEN** the client shows no second notice of `other`

#### Scenario: The quiet streams of the layout of the world of the line
- **GIVEN** the layout `default` is in use for `alpha/aria`, and `beta/bob` has a world layout with the lines `output` and `editor below main`
- **AND** `alpha/aria` has the focus
- **WHEN** a player event of `beta/bob` and a player event of `alpha/aria` come
- **THEN** the pane of `main` of `alpha/aria` shows no line that contains `sent`
- **AND** after the command `/focus beta/bob`, the pane of `main` shows one warning line that contains `sent` and `beta/bob`

## REMOVED Requirements

### Requirement: A place keeps the streams of an output
**Reason**: A sentence names no stream. "A place changes no table" replaces it.
**Migration**: Set the streams with `/output`.

### Requirement: A layout names its quiet streams
**Reason**: `quiet` is no line of a plan. "A layout has a list of quiet streams" replaces it.
**Migration**: Write the field `quiet` of the layout file.

### Requirement: An output shows the streams that its patterns match
**Reason**: A sentence names no stream. "An output shows the streams of its table" replaces it.
**Migration**: Move each `showing` list to `show` and `omit` of `[outputs.<id>]`.

### Requirement: The guide of the layouts describes the quiet line
**Reason**: The `quiet` line is gone.
**Migration**: "The guide of the layouts describes the tables" replaces it.
