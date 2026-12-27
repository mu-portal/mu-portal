# Spec Delta

## ADDED Requirements

### Requirement: An editor beside another block takes a width
WHERE a line places an editor left or right of its anchor, or at the left or the right edge, the line SHALL take a width after a comma: a percent from `10%` to `90%` of the split, or a whole count of columns from 1. The line SHALL also take a width and a `max` together, with the width first. An editor there with no width SHALL share the rest of its split. A block that a line places left or right of an editor SHALL take its size by the same rules as beside an output.

#### Scenario: A width on a second editor
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor, 37%`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** the pane of `editor` takes columns 1 to 50 of row 24, and the pane of `scratch` takes columns 52 to 80

#### Scenario: A count of columns on an editor
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch left of editor, 20`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** the pane of `scratch` takes columns 1 to 20 of row 24, and the pane of `editor` takes columns 22 to 80

#### Scenario: An editor along the left edge
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch at left, 25%`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** the pane of `scratch` takes columns 1 to 20 of rows 1 to 24

#### Scenario: A width and a max together
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor, 37%, max 3`, and `scratch` has the input focus
- **WHEN** the user types five lines with Ctrl+J between them, in a terminal of 80 columns and 24 rows
- **THEN** the pane of `scratch` takes columns 52 to 80 of rows 22 to 24

#### Scenario: Both sizes read back
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `editor as scratch right of editor,37%,max 3`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stdout holds `3. editor as scratch right of editor, 37%, max 3`

#### Scenario: The max before the width
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `editor as scratch right of editor, max 3, 37%`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 3`, `37%` and `before`

#### Scenario: Two sizes on an output
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as side right of main, 30%, max 3`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 3`, `max 3` and `editor`

#### Scenario: A width out of range
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `editor as scratch right of editor, 95%`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 3` and `95%`

### Requirement: An editor takes rows only from its own split
WHEN an editor grows, it SHALL take the rows from the parts of its split of rows that share the rest, until each has its smallest size. A part with a size, another editor, `tabs` or `statusline` after the editor SHALL give rows next. Such a part before the editor SHALL keep its rows, and the editor SHALL stop at the rows that are left. If a part that gives rows holds columns, each column SHALL get shorter. A pane outside that split SHALL keep its rows.

#### Scenario: A column beside the editor keeps its rows
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as chat right of main and editor, 37%`, in a terminal of 80 columns and 24 rows
- **WHEN** the user types eight lines with Ctrl+J between them
- **THEN** the pane of `main` takes rows 1 to 15, and the editor takes rows 17 to 24
- **AND** the pane of `chat` takes rows 1 to 24, as before

#### Scenario: Two columns above the editor
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as chat right of main, 37%`, in a terminal of 80 columns and 24 rows
- **WHEN** the user types eight lines with Ctrl+J between them
- **THEN** the pane of `main` and the pane of `chat` each take rows 1 to 15

#### Scenario: A part with a size above the editor
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as log above main, 25%`, in a terminal of 80 columns and 24 rows
- **WHEN** the user types eight lines with Ctrl+J between them
- **THEN** the pane of `log` takes rows 1 to 6, as before, and the pane of `main` takes rows 8 to 15

#### Scenario: A large part with a size above the editor
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as log above main, 60%`, in a terminal of 80 columns and 24 rows
- **WHEN** the user types eight lines with Ctrl+J between them
- **THEN** the pane of `log` takes rows 1 to 14, as before, and the pane of `main` takes rows 16 to 17
- **AND** the editor takes rows 19 to 24

#### Scenario: Editors one above the other
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `editor as notes below editor` and `editor as scratch below notes`, in a terminal of 80 columns and 24 rows
- **WHEN** the user types eight lines with Ctrl+J between them in `editor`, then in `notes`, then in `scratch`
- **THEN** the pane of `editor` takes rows 4 to 11, and the pane of `notes` takes rows 13 to 20
- **AND** the pane of `scratch` takes rows 22 to 24, and the pane of `main` takes rows 1 to 2

## MODIFIED Requirements

### Requirement: The size of a block
A line that places a block SHALL take a size after a comma: a percent from `10%` to `90%` of the split, or a whole count of cells from 1. A placed block with no size SHALL share the rest of its split in equal parts with its anchor side and the other such blocks. The first line SHALL take no size. `tabs` and `statusline` SHALL take 1 row, and SHALL refuse a size. The requirements "The editor grows with its text" and "An editor beside another block takes a width" hold the sizes of an editor.

#### Scenario: A percent
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main, 25%`
- **AND** a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** the divider is in column 60

#### Scenario: A count of cells
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices below main, 5`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** the pane of `notices` takes 5 rows, its title row included

#### Scenario: A size on the tabs
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `tabs above editor, 3`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml`, `line 2` and `tabs`

#### Scenario: A size on the first line
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output, 50%` and `editor below main`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 1`

### Requirement: The editor grows with its text
WHILE its split has the rows, an editor SHALL take one row for each wrapped row of its text: at least 1, at most its `max`, and at most half the rows of its split. If no part of the split shares the rest, the last part SHALL also take the rows left over. `max N` after a comma SHALL set the `max`, from 1 to 100. The default SHALL be 8. An editor above or below its anchor, or at the top or the bottom edge, SHALL refuse another size, and the error SHALL say where an editor takes a width.

#### Scenario: The editor stops at its max
- **GIVEN** the layout in use holds the lines `output` and `editor below main, max 3`, and the current world is the fake world `alpha/aria`
- **WHEN** the user types five lines with Ctrl+J between them, in a terminal of 80 columns and 24 rows
- **THEN** the editor takes the bottom 3 rows

#### Scenario: The default max
- **GIVEN** the layout `default` is in use, and the current world is the fake world `alpha/aria`
- **WHEN** the user types twelve lines with Ctrl+J between them, in a terminal of 80 columns and 24 rows
- **THEN** the editor takes the 8 rows above the rule over the statusline

#### Scenario: An editor takes the rows left over
- **GIVEN** the layout in use holds the lines `tabs`, `output below tabs, 50%` and `editor below main`
- **WHEN** the client draws the layout with an empty editor, in a terminal of 80 columns and 24 rows
- **THEN** the pane of `main` takes rows 3 to 14, and the editor takes rows 16 to 24

#### Scenario: A count of rows on an editor
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor below main, 5`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 2`, `5`, `max` and `right`

#### Scenario: A percent on an editor at the bottom edge
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `editor as scratch at bottom, 20%`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 3` and `20%`

### Requirement: Editors side by side take the same rows
A part of the screen that holds only editors side by side SHALL take the rows of its tallest editor. Each editor SHALL count its rows at its own width, and up to its own `max`.

#### Scenario: Two editors side by side
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor`, and the current world is the fake world `alpha/aria`
- **WHEN** the user types three lines with Ctrl+J between them, in a terminal of 80 columns and 24 rows
- **THEN** the pane of `editor` and the pane of `scratch` each take rows 22 to 24

#### Scenario: The shorter max does not stop the taller editor
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor, max 2`, and the current world is the fake world `alpha/aria`
- **WHEN** the user types three lines with Ctrl+J between them, in a terminal of 80 columns and 24 rows
- **THEN** the pane of `editor` and the pane of `scratch` each take rows 22 to 24

#### Scenario: An editor counts its rows at its width
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor, 37%`, and `scratch` has the input focus
- **WHEN** the user types 60 letters `x` with no space, in a terminal of 80 columns and 24 rows
- **THEN** the pane of `editor` and the pane of `scratch` each take rows 22 to 24

### Requirement: A small terminal keeps each pane usable
A pane of `output` SHALL keep at least 2 rows and 10 columns while the terminal has room for each pane at that size. An editor whose line gives a width SHALL keep at least 10 columns by the same rule, and each other editor SHALL keep at least 1 column. The client SHALL NOT stop in a terminal with less room.

#### Scenario: A percent in a narrow terminal
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main, 10%`
- **WHEN** the user starts `mu client` in a terminal of 40 columns
- **THEN** the pane of `notices` is 10 columns wide

#### Scenario: The width of an editor in a narrow terminal
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor, 10%`
- **WHEN** the user starts `mu client` in a terminal of 40 columns
- **THEN** the pane of `scratch` is 10 columns wide

#### Scenario: The width of an editor inside a narrow column
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `editor as scratch right of editor, 10%` and `output as chat right of main and editor, 90%`
- **WHEN** the user starts `mu client` in a terminal of 40 columns
- **THEN** the pane of `editor` is 1 column wide, the pane of `scratch` is 10 columns wide, and the pane of `chat` is 27 columns wide

#### Scenario: An editor with no width in a narrow terminal
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as side right of editor, 90%`
- **WHEN** the user starts `mu client` in a terminal of 40 columns
- **THEN** the pane of `editor` is 3 columns wide

### Requirement: The tables of a layout are checked
A layout SHALL be bad if a key of `outputs` is no block name, if a table holds a field other than `show`, `omit`, `worlds` and `group`, if a table names a block that the plan places and that is no `output`, or if the layout holds more than 32 tables.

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

#### Scenario: Each field of a table
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `output as side right of main`, and `[outputs.side]` with `show = ["pages"]`, `omit = ["chan-*"]`, `worlds = ["*"]` and `group = "player"`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** the exit status is 0, and stderr is empty

## REMOVED Requirements

### Requirement: The guide of the layouts describes the tables
**Reason**: It is a requirement about the text of a page. The project writes no such requirement, and no test can decide its scenario.
**Migration**: None. The guide keeps its text, and the review of a change to the guide covers it.
