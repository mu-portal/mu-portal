# Spec Delta

## MODIFIED Requirements

### Requirement: The layout files
A layout file SHALL be `clients/layouts/<name>.toml`, where the name follows the rule of a device name. It SHALL hold the field `place`, a list of placement sentences, and can hold `quiet` and the tables `[outputs.<id>]`, and no other field. The server SHALL check each layout file at start and at reload. A bad layout file SHALL be skipped, with one notice that names the file and the reason. A file with the name of a built-in layout SHALL be bad.

#### Scenario: A layout file in use
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output` and `editor below main`
- **AND** `clients/global.toml` holds `layout = "mine"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `layout = "mine"` with the source `clients/global.toml`
- **AND** stderr is empty

#### Scenario: A bad layout file at start
- **GIVEN** `<dir>/clients/layouts/mine.toml` holds `place` with the one line `output`
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `editor`
- **AND** the server serves

#### Scenario: A file with a built-in name
- **GIVEN** `<dir>/clients/layouts/default.toml` holds `place` with the one line `editor`
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds one line that contains `clients/layouts/default.toml` and `built-in`

#### Scenario: An unknown field of a layout file
- **GIVEN** `<dir>/clients/layouts/mine.toml` holds `place = ["editor"]` and `colour = "red"`
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `colour`

### Requirement: The layout field names the layout in use
The field `layout` of a client layer SHALL name a built-in layout or a layout file. It SHALL merge as any other field, and its default SHALL be `default`. `GetClientConfig` SHALL return the name, the lines, the quiet streams and the tables of that layout, and the source of the field. If the name is of no good layout, the reply SHALL hold `default` and a notice that names the layer and the layout.

#### Scenario: The device names another layout
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, `clients/global.toml` holds `layout = "default"`, and `clients/devices/laptop.toml` holds `layout = "bare"`
- **AND** a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `layout = "bare"` with the source `clients/devices/laptop.toml`

#### Scenario: A layout that does not exist
- **GIVEN** `clients/global.toml` holds `layout = "gone"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `gone`
- **AND** stdout holds the lines of `default`

#### Scenario: A change to a layout file changes the revision
- **GIVEN** `clients/global.toml` holds `layout = "mine"`, and the user ran `mu config show --device laptop`
- **WHEN** the user adds a line to `clients/layouts/mine.toml`, runs `mu config reload`, and runs the same `mu config show` again
- **THEN** the two first lines differ

### Requirement: ListLayouts gives every layout
The call `ListLayouts` SHALL return each built-in layout and each good layout file: its name, its lines, its quiet streams, its tables, and whether it is built in. The order SHALL be by name. The reply SHALL also hold the notice of each bad layout file.

#### Scenario: The list with one player layout
- **GIVEN** `clients/layouts/mine.toml` is a good layout file, and a server serves that directory
- **WHEN** the user runs `mu layout list`
- **THEN** stdout names `default` and `mine` in that order
- **AND** `default` has the mark `built-in`, and `mine` has none

#### Scenario: The list with a bad layout file
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the one line `output`, and a server serves that directory
- **WHEN** the user runs `mu layout list`
- **THEN** stdout does not name `mine`
- **AND** stderr holds one line that contains `clients/layouts/mine.toml` and `editor`

### Requirement: SaveLayout writes a layout file
The call `SaveLayout` SHALL take a name, the lines, quiet streams and tables of a layout, and an optional device name. The server SHALL check the name and the layout with the rules of a layout file. If the check passes, it SHALL write `clients/layouts/<name>.toml` as a whole, so that a reader never sees a part of it. It SHALL then read the directory again, as a reload does. A failed check SHALL be an error that names the reason, and SHALL write nothing.

#### Scenario: A save writes the file
- **GIVEN** a server serves `<dir>`, which holds no `clients` directory
- **WHEN** a client calls `SaveLayout` with the name `mine` and the lines `output` and `editor below main`
- **THEN** `<dir>/clients/layouts/mine.toml` holds those two lines in `place`
- **AND** `mu layout list` names `mine`

#### Scenario: A save of a bad layout
- **GIVEN** a server serves `<dir>`
- **WHEN** a client calls `SaveLayout` with the name `mine` and the one line `output`
- **THEN** the call fails, and its error contains `editor`
- **AND** no file `<dir>/clients/layouts/mine.toml` exists

#### Scenario: A save with a built-in name
- **GIVEN** a server serves `<dir>`
- **WHEN** a client calls `SaveLayout` with the name `default` and the line `editor`
- **THEN** the call fails, and its error contains `default`

#### Scenario: A save with a bad name
- **GIVEN** a server serves `<dir>`
- **WHEN** a client calls `SaveLayout` with the name `../x` and the line `editor`
- **THEN** the call fails, and no file is written outside `<dir>/clients/layouts`

#### Scenario: A save with the name of two dots
- **GIVEN** a server serves `<dir>`
- **WHEN** a client calls `SaveLayout` with the name `..` and the lines `output` and `editor below main`
- **THEN** the call fails, and its error contains `..`
- **AND** `<dir>/clients` holds no file

#### Scenario: A save writes the tables
- **GIVEN** a server serves `<dir>`
- **WHEN** a client calls `SaveLayout` with the name `mine`, the lines `output` and `editor below main`, the quiet stream `sent` and a table of `main` with `omit` `pages`
- **THEN** `<dir>/clients/layouts/mine.toml` holds `quiet = ["sent"]` and `[outputs.main]` with `omit = ["pages"]`

### Requirement: mu layout prints layouts
`mu layout list` SHALL print each layout of `ListLayouts` with a picture of its panes, each pane with the name of its block. `mu layout show <name>` SHALL print the numbered lines of one layout, its `quiet` and tables as a layout file writes them, and its picture. If the name is of a bad layout file, it SHALL write the notice of the file to stderr and exit with status 1.

#### Scenario: The picture of classic
- **GIVEN** `<dir>/clients/layouts/classic.toml` holds `place` with the lines `output`, `tabs above main` and `editor below main`, and a server serves `<dir>`
- **WHEN** the user runs `mu layout show classic`
- **THEN** stdout holds the three lines of `classic`
- **AND** stdout holds a picture with the words `tabs`, `main` and `editor` from top to bottom

#### Scenario: The picture of default
- **GIVEN** a server serves `<dir>`
- **WHEN** the user runs `mu layout show default`
- **THEN** stdout holds the four lines of `default` and `quiet = ["sent"]`
- **AND** stdout holds a picture with the words `tabs`, `main`, `editor` and `statusline` from top to bottom

### Requirement: EditLayout changes one line of a layout
The call `EditLayout` SHALL take the name of a layout, one change, and an optional device name. A change SHALL be one of these: place, hide or size a block, insert, replace or delete a line, set a table, or set `quiet`. The server SHALL apply the change with the rules of the client commands of the same names, and save the result as `SaveLayout` does. The reply SHALL hold the new layout, and SHALL say whether mu wrote the whole plan again.

#### Scenario: An edit places a block
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor below main`, and a server serves that directory
- **WHEN** the user runs `mu layout place mine "output as notices right of main, 30%"`
- **THEN** `mu layout show mine` holds three lines, and the last is `3. output as notices right of main, 30%`

#### Scenario: An edit gives the same file as the command
- **GIVEN** two servers, each with the layout file `mine` of the lines `output`, `tabs above main` and `editor below main`
- **WHEN** a client of the first server runs the command `/pane hide tabs`, and the user runs `mu layout hide mine tabs` on the second server
- **THEN** the two files `clients/layouts/mine.toml` hold the same lines

#### Scenario: An insert from the command line
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor below main`, and a server serves that directory
- **WHEN** the user runs `mu layout insert mine 2 "output as notices right of main"`
- **THEN** `mu layout show mine` holds `2. output as notices right of main` and `3. editor below main`

#### Scenario: A delete by id
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as side right of main`
- **WHEN** the user runs `mu layout delete mine side`
- **THEN** `mu layout show mine` holds two lines

#### Scenario: A table from the command line
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as comms right of main`, and a server serves that directory
- **WHEN** the user runs `mu layout output mine comms --show 'chan-*,pages' --omit chan-ooc --worlds all`
- **THEN** `mu layout show mine` holds `show = ["chan-*", "pages"]`, `omit = ["chan-ooc"]` and `all_worlds = true`

#### Scenario: A field that the verb does not name stays
- **GIVEN** a layout file `mine` whose output `comms` has `show = ["chan-*"]`, and a server serves it
- **WHEN** the user runs `mu layout output mine comms --omit chan-ooc`
- **THEN** `mu layout show mine` holds `show = ["chan-*"]` and `omit = ["chan-ooc"]`

#### Scenario: An empty value resets a field
- **GIVEN** a layout file `mine` whose output `comms` has `show = ["chan-*"]` and `omit = ["chan-ooc"]`, and a server serves it
- **WHEN** the user runs `mu layout output mine comms --show ''`
- **THEN** `mu layout show mine` holds `omit = ["chan-ooc"]` and no `show`

#### Scenario: An output verb with no field
- **GIVEN** a server serves `<dir>` with the layout file `mine`
- **WHEN** the user runs `mu layout output mine main`
- **THEN** the exit status is not 0, and stderr contains `--show`

#### Scenario: The quiet streams from the command line
- **GIVEN** `clients/layouts/mine.toml` is a good layout file, and a server serves that directory
- **WHEN** the user runs `mu layout quiet mine sent 'chan-*'`
- **THEN** `mu layout show mine` holds `quiet = ["sent", "chan-*"]`

### Requirement: EditLayout refuses what it cannot save
For a built-in layout, `EditLayout` SHALL need the device name, and SHALL save under that name. A change that the layout rules refuse SHALL be an error with the reason, and SHALL write nothing.

#### Scenario: An edit of a built-in layout
- **GIVEN** a server serves `<dir>`, which holds no `clients` directory
- **WHEN** the user runs `mu layout hide default tabs --device laptop`
- **THEN** `<dir>/clients/layouts/laptop.toml` holds the lines `output`, `editor below main`, `statusline below editor` and `quiet = ["sent"]`
- **AND** `mu config show --device laptop` holds `layout = "laptop"`

#### Scenario: A bad edit
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor below main`, and a server serves that directory
- **WHEN** the user runs `mu layout hide mine editor`
- **THEN** the exit status is 1, and stderr contains `editor`
- **AND** the file still holds two lines

### Requirement: DescribeLayout gives the panes of a layout
The call `DescribeLayout` SHALL take the name of a layout, a width and a height. It SHALL return one entry for each block of the layout: its id, its name, the number of its line, the rectangle that it takes on a screen of that size, whether it is in front of its stack, and a text that names its data source. `mu layout describe <name>` SHALL print the entries, and with `--json` it SHALL print them as one JSON document.

#### Scenario: Describe gives each block
- **GIVEN** `clients/layouts/side.toml` holds `place` with the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, and a server serves `<dir>`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user runs `mu layout describe side --width 80 --height 24 --json`
- **THEN** stdout is JSON with five entries, one for each of `tabs`, `output`, `notices`, `editor` and `statusline`
- **AND** each entry has an id and a line number
- **AND** the entry of `notices` has the width 24, and the entry of `tabs` has the width 80 and the height 1

#### Scenario: Describe of an unknown layout
- **GIVEN** a server serves `<dir>`
- **WHEN** the user runs `mu layout describe gone`
- **THEN** the exit status is 1, and stderr contains `gone`

#### Scenario: The data source of a table
- **GIVEN** a layout file `mine` whose `[outputs.main]` has `omit = ["pages"]`
- **WHEN** the user runs `mu layout describe mine`
- **THEN** the line of `main` contains `without` and `pages`
