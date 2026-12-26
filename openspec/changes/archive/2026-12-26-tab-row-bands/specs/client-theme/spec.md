# Spec Delta

## ADDED Requirements

### Requirement: The tab rows have a style
The client SHALL draw each cell of the world tab row, which lists the worlds, with the part `world-tab-row`. It SHALL draw each cell of a pane tab row, which is the first row of an output pane and names its blocks, with the part `pane-tab-row`. A row SHALL go from the first column of its pane to the last. A layer SHALL set the two parts in `[theme]`, as it sets each other part.

#### Scenario: The whole world tab row
- **GIVEN** the client runs with the built-in theme and the layout `default`, `COLORTERM` is `truecolor`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the client draws the screen in a terminal of 80 columns and 24 rows
- **THEN** each of the 80 cells of row 1 has the background color red 52, green 44 and blue 66
- **AND** no cell of row 1 is underlined

#### Scenario: Two pane tab rows beside a rule
- **GIVEN** the client runs with the built-in theme, `COLORTERM` is `truecolor`, and the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`
- **WHEN** the client draws the screen in a terminal of 80 columns and 24 rows
- **THEN** each cell of row 3 but the one of the rule is underlined and has the background color red 52, green 44 and blue 66
- **AND** the cell of the rule in row 3 has the foreground color red 92, green 99 and blue 112 and the default background color, and is not underlined

#### Scenario: The column of the scroll bar
- **GIVEN** the client of the scenario "Two pane tab rows beside a rule", and `main` holds more lines than its pane shows
- **WHEN** the client draws the screen
- **THEN** the last cell of the pane tab row of `main` has the background color red 52, green 44 and blue 66
- **AND** the cell of the scroll bar below it has the default background color

#### Scenario: The sign before the tabs of a group
- **GIVEN** the client runs with the built-in theme, `COLORTERM` is `truecolor`, and the pane tab row of `comms` shows `[comms] | [all]`
- **WHEN** the client draws the screen
- **THEN** the cell of `|` in that row has the foreground color red 168, green 157 and blue 141 and the background color red 52, green 44 and blue 66

#### Scenario: A layer sets one row
- **GIVEN** `clients/global.toml` holds `[theme.world-tab-row]` with `bg = "blue"`, `COLORTERM` is `truecolor`, and the layout in use holds two outputs beside each other
- **WHEN** the client draws the screen
- **THEN** each cell of the world tab row has the background color blue
- **AND** each cell of the two pane tab rows has the background color red 52, green 44 and blue 66

#### Scenario: A screen under the minimum has no band
- **GIVEN** the client runs with the built-in theme
- **WHEN** the client draws the screen in a terminal of 39 columns and 7 rows
- **THEN** no cell of the screen has a background color

### Requirement: The built-in styles of the tab rows
The built-in theme SHALL also set these values:
- `world-tab-row`: `fg = "#a89d8d"`, `bg = "#342c42"`
- `pane-tab-row`: `fg = "#a89d8d"`, `bg = "#342c42"`, `underline = true`, `underline-color = "#5c6370"`

#### Scenario: The defaults of the tab rows
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.world-tab-row.bg = "#342c42"` with the source `default`
- **AND** stdout holds `theme.pane-tab-row.underline = true` and `theme.pane-tab-row.underline-color = "#5c6370"`, each with the source `default`

### Requirement: A row is under each thing that it shows
The style of a world tab row, a pane tab row and a statusline SHALL be under each name, mark and notice in that row. A field that the part of such a thing sets SHALL replace the field of the row in the cells of that thing. For a field that the part does not set, the field of the row SHALL show. The marks and the touch points of arrange mode in such a row are things in that row too.

#### Scenario: A name with a background of its own
- **GIVEN** `clients/global.toml` holds `[theme.tab]` with `bg = "red"`, `COLORTERM` is `truecolor`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client`
- **THEN** the cells of `beta/bryn` have the background color red
- **AND** the cells of `[alpha/aria]` and the cell between the two names have the background color red 52, green 44 and blue 66

#### Scenario: A name with the background of the terminal
- **GIVEN** `clients/global.toml` holds `[theme.tab]` with `bg = "default"`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client`
- **THEN** the cells of `beta/bryn` have the default background color

#### Scenario: A name takes off an attribute of its row
- **GIVEN** `clients/global.toml` holds `[theme.world-tab-row]` with `italic = true` and `[theme.tab]` with `italic = false`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client`
- **THEN** the cells of `[alpha/aria]` are italic, and the cells of `beta/bryn` are not

#### Scenario: The mark of unseen lines on the band
- **GIVEN** the client runs with the built-in theme, `COLORTERM` is `truecolor`, and `alpha/aria` is the current world
- **WHEN** the fake world `beta/bryn` sends a line
- **THEN** the cell of `*` after `beta/bryn` has the foreground color red 229, green 192 and blue 123 and the background color red 52, green 44 and blue 66

#### Scenario: The name of the pane with the scroll keys
- **GIVEN** the client runs with the built-in theme, `COLORTERM` is `truecolor`, and the layout in use holds the outputs `main` and `notices` beside each other
- **WHEN** the user presses Alt+S
- **THEN** the cells of `[notices]` are in reverse and underlined, with the foreground color red 97, green 175 and blue 239 and the background color red 52, green 44 and blue 66

#### Scenario: A notice on the band of the statusline
- **GIVEN** the client runs with the built-in theme and the default segments, and `COLORTERM` is `truecolor`
- **WHEN** an info notice that is not a reply comes
- **THEN** the cells of the notice in the statusline have the foreground color red 97, green 175 and blue 239 and the background color red 52, green 44 and blue 66

#### Scenario: A badge on the world tab row
- **GIVEN** `clients/global.toml` holds `[theme.arrange-badge]` with `reverse = false`, the layout `default` is in use, and `COLORTERM` is `truecolor`
- **WHEN** the user presses Alt+L
- **THEN** the cells of the badge of the tabs have the background color red 52, green 44 and blue 66

#### Scenario: A touch point on the world tab row
- **GIVEN** the layout `default` is in use, arrange mode is on, and `COLORTERM` is `truecolor`
- **WHEN** the user presses `b`
- **THEN** the cell of each touch point in row 1 has the background color red 52, green 44 and blue 66

#### Scenario: A badge in a pane tab row
- **GIVEN** `clients/global.toml` holds `[theme.arrange-badge]` with `reverse = false`, the layout in use holds the lines `output`, `output as notices with main` and `editor below main`, and `COLORTERM` is `truecolor`
- **WHEN** the user presses Alt+L
- **THEN** the cells of the marks `A` and `B` in row 1 have the background color red 52, green 44 and blue 66

#### Scenario: Arrange mode on a tabs pane of many rows
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `tabs right of main`, in a terminal of 80 columns and 24 rows, and `COLORTERM` is `truecolor`
- **WHEN** the user presses Alt+L
- **THEN** each cell of the first row of the pane of the tabs has the background color red 52, green 44 and blue 66
- **AND** each cell of the other rows of that pane has the default background color

### Requirement: An underline can have a color of its own
The field `underline-color` of a part SHALL take the values of a color. WHILE a cell is underlined, its underline SHALL have that color. IF no part of the cell sets the field, THEN the underline SHALL have the color of the text. The field SHALL turn on no underline.

#### Scenario: One color under names of two colors
- **GIVEN** the client runs with the built-in theme, `COLORTERM` is `truecolor`, and a pane tab row shows `[main] notices`
- **WHEN** the client draws the screen
- **THEN** each cell of that row has the underline color red 92, green 99 and blue 112
- **AND** the bytes that the client writes hold `58:2::92:99:112`

#### Scenario: A color with no underline
- **GIVEN** `clients/global.toml` holds `[theme.world-tab-row]` with `underline-color = "red"`
- **WHEN** the client draws the screen
- **THEN** no cell of the world tab row is underlined

#### Scenario: An underline with no color
- **GIVEN** `clients/global.toml` holds `[theme.tab-focus]` with `underline = true`, and a server has the fake world `alpha/aria`
- **WHEN** the client draws the screen
- **THEN** the cells of `[alpha/aria]` are underlined, and have no underline color of their own

#### Scenario: A name with the line in the color of its text
- **GIVEN** `clients/global.toml` holds `[theme.title]` with `underline-color = "default"`, and a pane tab row shows `[main] notices`
- **WHEN** the client draws the screen
- **THEN** the cells of `notices` are underlined, and have no underline color of their own
- **AND** the cells of `[main]` have the underline color of the row

#### Scenario: An underline color without 24-bit color
- **GIVEN** `clients/global.toml` holds `[theme.pane-tab-row]` with `underline-color = "#ff8700"`, and `COLORTERM` is not set
- **WHEN** the client draws a pane tab row
- **THEN** its cells have the underline color of index 208

#### Scenario: A bad underline color
- **GIVEN** `clients/global.toml` holds `[theme.rule]` with `underline-color = "#12345"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `theme.rule.underline-color`

## MODIFIED Requirements

### Requirement: Each part of the chrome has a style
The client SHALL draw each part of the chrome with the style of that part in the theme. The parts SHALL be `tab`, `tab-focus`, `tab-unseen`, `rule`, `rule-active`, `title`, `title-front`, `statusline`, `hint`, `notice-info`, `notice-warning`, `notice-error`, `system`, `modal`, `modal-frame`, `modal-title` and `modal-backdrop`. The style of a part SHALL apply to the cells of that part only. The lines of a game SHALL keep their own styles, and only `modal-backdrop` adds to them.

#### Scenario: The tab in focus
- **GIVEN** the configuration directory of the server holds no `clients` directory, `COLORTERM` is `truecolor`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client`
- **THEN** the cells of `[alpha/aria]` are bold, with the foreground color red 97, green 175 and blue 239
- **AND** the cells of `beta/bryn` are not bold, with the foreground color red 168, green 157 and blue 141

#### Scenario: The rules and the statusline
- **GIVEN** the configuration directory of the server holds no `clients` directory, `COLORTERM` is `truecolor`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** the cells of row 2 have the foreground color red 92, green 99 and blue 112
- **AND** the cells of `alpha/aria` in row 24 have the foreground color red 157, green 165 and blue 180

#### Scenario: A title row
- **GIVEN** the layout in use holds the lines `output`, `output as notices with main` and `editor below main`, `COLORTERM` is `truecolor`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** the cells of `[main]` are bold, with the foreground color red 97, green 175 and blue 239
- **AND** the cells of `notices` in the pane tab row have the foreground color red 168, green 157 and blue 141

#### Scenario: A game line keeps its colors
- **GIVEN** `clients/global.toml` holds `[theme.title]` with `bg = "blue"` and `italic = true`, the current world is the fake world `alpha/aria`, and `COLORTERM` is `truecolor`
- **WHEN** the world sends a line whose text is red by an SGR sequence, and then a line with no SGR sequence
- **THEN** the cells of the first line have the foreground color red, and not a color of the theme
- **AND** the cells of the second line have the default foreground and background colors, and are not italic

### Requirement: The built-in theme
The built-in theme SHALL set these values. Of these parts, only `statusline` SHALL have a background color:

- `tab`: `fg = "#a89d8d"`
- `tab-focus`: `fg = "#61afef"`, `bold = true`
- `tab-unseen`: `fg = "#e5c07b"`, `bold = true`
- `rule`: `fg = "#5c6370"`
- `rule-active`: `fg = "#61afef"`, `bold = true`
- `title`: `fg = "#a89d8d"`
- `title-front`: `fg = "#61afef"`, `bold = true`
- `statusline`: `fg = "#9da5b4"`, `bg = "#342c42"`
- `hint`: `fg = "#7f848e"`, `italic = true`

#### Scenario: The defaults with their source
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.tab-focus.fg = "#61afef"` and `theme.tab-focus.bold = true`, each with the source `default`
- **AND** stdout holds `theme.hint.italic = true` with the source `default`
- **AND** stdout holds `theme.statusline.bg = "#342c42"` with the source `default`

#### Scenario: No background
- **GIVEN** the configuration directory of the server holds no `clients` directory, `COLORTERM` is `truecolor`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** each cell of row 1 and of row 24 has the background color red 52, green 44 and blue 66
- **AND** each cell of the other rows that is not part of a game line has the default background color

### Requirement: The theme table sets each field of a style
The table `[theme]` of a client layer SHALL hold one table for each part that it sets. The table of a part SHALL hold any of the fields `fg`, `bg`, `bold`, `dim`, `italic`, `underline`, `underline-color` and `reverse`. The table of `notice-info`, `notice-warning`, `notice-error` or `system` SHALL also hold the field `leader`. Each field SHALL merge as any other field of a client layer, so a later layer SHALL change only the fields that it names.

#### Scenario: A device changes one field
- **GIVEN** `clients/global.toml` holds `[theme.tab-focus]` with `fg = "green"`, and `clients/devices/laptop.toml` holds `[theme.tab-focus]` with `bold = false`
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.tab-focus.fg = "green"` with the source `clients/global.toml`
- **AND** stdout holds `theme.tab-focus.bold = false` with the source `clients/devices/laptop.toml`

#### Scenario: The client draws the merged style
- **GIVEN** `clients/global.toml` holds `[theme.tab-focus]` with `fg = "green"` and `underline = true`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client --device laptop`
- **THEN** the cells of `[alpha/aria]` are bold and underlined, with the foreground color green

### Requirement: The built-in styles of the arrange parts
The built-in theme SHALL also set these values, with no background color:
- `arrange-pane-1` to `arrange-pane-6`: `fg` of `#61afef`, `#e5c07b`, `#c678dd`, `#98c379`, `#56b6c2` and `#e06c75`
- `arrange-badge`, `arrange-picked` and `arrange-touch-active`: `bold = true`, `reverse = true`
- `arrange-touch`: `bold = true`
- `arrange-content`: `dim = true`
- `arrange-drop`: `reverse = true`
- `arrange-row`: `fg = "#9da5b4"`
- `arrange-key`: `fg = "#e5c07b"`

#### Scenario: No background in arrange mode
- **GIVEN** the configuration directory of the server holds no `clients` directory, and `COLORTERM` is `truecolor`
- **WHEN** the user starts `mu client` and presses Alt+L, and then `b`
- **THEN** each cell of the rows 1 and 23 has the background color red 52, green 44 and blue 66
- **AND** no other cell of the screen has a background color

#### Scenario: A touch point
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 24 rows, arrange mode is on, and `COLORTERM` is `truecolor`
- **WHEN** the user presses `a`
- **THEN** the cell of `▲` in row 3 is bold and not reversed, with the foreground color red 229, green 192 and blue 123

#### Scenario: The large mark of the picked block
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 24 rows, arrange mode is on, and `COLORTERM` is `truecolor`
- **WHEN** the user presses `b`
- **THEN** each cell of the rows 9 to 12 in the columns 37 to 44 is bold and reversed, with the foreground color red 229, green 192 and blue 123
