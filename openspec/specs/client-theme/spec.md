# client-theme Specification

## Purpose

Defines how the terminal client styles its chrome: the parts of the chrome and the style of each part. It also covers the table `[theme]`, the built-in theme, and 24-bit colors on a terminal without them.

## Requirements

### Requirement: Each part of the chrome has a style
The client SHALL draw each part of the chrome with the style of that part in the theme. The parts SHALL be `tab`, `tab-focus`, `tab-unseen`, `rule`, `rule-active`, `title`, `title-front`, `statusline`, `hint`, `notice-info`, `notice-warning`, `notice-error`, `system`, `modal`, `modal-frame`, `modal-title` and `modal-backdrop`. The style of a part SHALL apply to the cells of that part only. A line of a game SHALL keep its styles, and only a line rule, `modal-backdrop` and `link` add to them.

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

#### Scenario: A line rule colors a name
- **GIVEN** `global.toml` has the rule `me` with `pattern = 'Aria'` and `style = { fg = "#e5c07b", bold = true }`, the current world is the fake world `alpha/aria`, and `COLORTERM` is `truecolor`
- **WHEN** the world sends the line `Hi Aria`
- **THEN** the cells of `Aria` are bold, with the foreground color red 229, green 192 and blue 123
- **AND** the cells of `Hi` have the default foreground color, and are not bold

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
- **GIVEN** `clients/global.toml` holds `[theme.tab-focus]` with `fg = "green"`, and `clients/devices/<id of laptop>.toml` holds `[theme.tab-focus]` with `bold = false`
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.tab-focus.fg = "green"` with the source `clients/global.toml`
- **AND** stdout holds `theme.tab-focus.bold = false` with the source `clients/devices/<id of laptop>.toml`

#### Scenario: The client draws the merged style
- **GIVEN** `clients/global.toml` holds `[theme.tab-focus]` with `fg = "green"` and `underline = true`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` on the device `laptop`
- **THEN** the cells of `[alpha/aria]` are bold and underlined, with the foreground color green

### Requirement: The values of a color
A color SHALL be one of these values:

- `default`: the color of the terminal
- a name of the 16 colors: `black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan` and `white`, and each of these with the prefix `bright-`
- an integer from 0 to 255: that index of the 256-color table
- `#` and six hexadecimal digits, in either case: a 24-bit color

#### Scenario: An index
- **GIVEN** `clients/global.toml` holds `[theme.tab]` with `fg = 244`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client`
- **THEN** the cells of `beta/bryn` have the foreground color of index 244

#### Scenario: Upper-case digits
- **GIVEN** `clients/global.toml` holds `[theme.tab]` with `fg = "#7F848E"`, and `COLORTERM` is `truecolor`
- **WHEN** the user starts `mu client` with the fake worlds `alpha/aria` and `beta/bryn`
- **THEN** the cells of `beta/bryn` have the foreground color red 127, green 132 and blue 142

#### Scenario: The default color
- **GIVEN** `clients/global.toml` holds `[theme.tab-focus]` with `fg = "default"`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** the cells of `[alpha/aria]` have the default foreground color, and are bold

### Requirement: A bad theme makes its layer bad
IF the table `[theme]` of a layer holds an unknown part, an unknown field, a bad color or an attribute that is not a boolean, THEN the layer SHALL be bad. The notice SHALL name the file of the layer and the path of the field.

#### Scenario: An unknown part
- **GIVEN** `clients/global.toml` holds `[theme.banner]` with `fg = "red"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `theme.banner`

#### Scenario: An unknown field of a theme
- **GIVEN** `clients/global.toml` holds `[theme.tab]` with `blink = true`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `theme.tab.blink`

#### Scenario: A bad color
- **GIVEN** `clients/global.toml` holds `[theme.rule]` with `fg = "#12345"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `theme.rule.fg`

#### Scenario: An index out of range
- **GIVEN** `clients/global.toml` holds `[theme.rule]` with `fg = 256`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `theme.rule.fg`

#### Scenario: An attribute that is not a boolean
- **GIVEN** `clients/global.toml` holds `[theme.rule]` with `bold = "yes"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `theme.rule.bold`

### Requirement: A terminal without 24-bit color gets the closest indexed color
WHERE `COLORTERM` is neither `truecolor` nor `24bit`, the client SHALL draw each 24-bit theme color as the closest color of the 256-color table. A name, an index and `default` SHALL stay as they are.

#### Scenario: No COLORTERM
- **GIVEN** the configuration directory of the server holds no `clients` directory, `COLORTERM` is not set, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** the cells of `[alpha/aria]` have the foreground color of index 75

#### Scenario: 24bit
- **GIVEN** the configuration directory of the server holds no `clients` directory, `COLORTERM` is `24bit`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** the cells of `[alpha/aria]` have the foreground color red 97, green 175 and blue 239

#### Scenario: A name stays a name
- **GIVEN** `clients/global.toml` holds `[theme.tab-focus]` with `fg = "cyan"`, `COLORTERM` is not set, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** the cells of `[alpha/aria]` have the foreground color cyan

### Requirement: The client applies a new theme live
WHEN an attached client gets a configuration with another theme, the client SHALL draw the new theme at the next draw.

#### Scenario: A reload changes a color
- **GIVEN** a client shows the fake world `alpha/aria` with the built-in theme
- **WHEN** the user writes `[theme.tab-focus]` with `fg = "magenta"` to `clients/global.toml`, and runs `mu config reload`
- **THEN** the cells of `[alpha/aria]` have the foreground color magenta

### Requirement: The built-in styles of the notice parts
The built-in theme SHALL also set these values, with no background color:

- `notice-info`: `fg = "#61afef"`, `leader = "💬"`
- `notice-warning`: `fg = "#e5c07b"`, `leader = "🔶"`
- `notice-error`: `fg = "#e06c75"`, `bold = true`, `leader = "⛔"`
- `system`: `fg = "#7f848e"`, `leader = "🔌"`

#### Scenario: The leader defaults with their source
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.notice-error.leader = "⛔"` and `theme.notice-error.bold = true`, each with the source `default`
- **AND** stdout holds `theme.system.fg = "#7f848e"` with the source `default`

### Requirement: The leader of a part
A `leader` SHALL be a string of at most 4 graphemes with no control character. It SHALL merge as any other field of a client layer. IF a layer sets `leader` on a part other than `notice-info`, `notice-warning`, `notice-error` and `system`, THEN the layer SHALL be bad. IF a leader is too long, holds a control character or is not a string, THEN the layer SHALL be bad. The notice SHALL name the file of the layer and the path of the field.

#### Scenario: A leader of the user
- **GIVEN** `clients/global.toml` holds `[theme.notice-warning]` with `leader = "!!"`, and the current world is the fake world `alpha/aria`
- **WHEN** the user runs the command `/nosuch`
- **THEN** the pane of `main` shows a line that starts with `!! ` and contains `unknown command`

#### Scenario: A leader on another part
- **GIVEN** `clients/global.toml` holds `[theme.tab]` with `leader = "x"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `theme.tab.leader`

#### Scenario: A leader that is too long
- **GIVEN** `clients/global.toml` holds `[theme.system]` with `leader = "abcde"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `theme.system.leader`

#### Scenario: A leader with a control character
- **GIVEN** `clients/global.toml` holds `[theme.system]` with `leader = "\u001b"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `theme.system.leader`

#### Scenario: Four flags
- **GIVEN** `clients/global.toml` holds `[theme.system]` with `leader = "🇺🇸🇺🇸🇺🇸🇺🇸"`, eight chars and four graphemes
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.system.leader` with the source `clients/global.toml`

#### Scenario: Five flags
- **GIVEN** `clients/global.toml` holds `[theme.system]` with `leader = "🇺🇸🇺🇸🇺🇸🇺🇸🇺🇸"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `theme.system.leader`

#### Scenario: Four wide graphemes
- **GIVEN** `clients/global.toml` holds `[theme.notice-info]` with `leader = "🔵🔵🔵🔵"`
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.notice-info.leader = "🔵🔵🔵🔵"` with the source `clients/global.toml`

### Requirement: The built-in styles of the modal parts
The built-in theme SHALL set these values, with no background color:
- `modal`: `fg = "#9da5b4"`
- `modal-frame`: `fg = "#61afef"`
- `modal-title`: `fg = "#61afef"`, `bold = true`
- `modal-backdrop`: no field

The style of `modal-backdrop` SHALL apply to each cell outside an open modal, on top of the style of that cell.

#### Scenario: The built-in backdrop changes no cell
- **GIVEN** the client runs with the built-in theme, and `main` shows a line of a game in red
- **WHEN** the user presses F1
- **THEN** each cell of that line outside the modal keeps its red color and has no `dim`

#### Scenario: A backdrop that dims
- **GIVEN** `clients/global.toml` holds `[theme.modal-backdrop]` with `dim = true`
- **WHEN** the user presses F1
- **THEN** each cell outside the modal has the attribute `dim`
- **AND** after Esc no cell has the attribute `dim`

### Requirement: The entry view parts have a style
The client SHALL draw the entry view with eight more parts of the chrome: `modal-heading`, `modal-key`, `modal-match`, `modal-selected`, `modal-filter`, `modal-name`, `modal-argument` and `modal-description`. A layer SHALL set them in `[theme]`, as it sets each other part.

#### Scenario: The parts show with their source
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.modal-selected.reverse = true` with the source `default`
- **AND** stdout holds `theme.modal-key.fg = "#e5c07b"` with the source `default`
- **AND** stdout holds `theme.modal-name.fg = "#abb2bf"` with the source `default`

#### Scenario: A layer sets a new part
- **GIVEN** `clients/global.toml` holds `[theme.modal-description]` with `fg = "green"`
- **WHEN** the user presses F1
- **THEN** the cells of the description of `editor-send` have the color green

### Requirement: The built-in styles of the entry view parts
The built-in theme SHALL also set these values, with no background color:
- `modal-heading`: `fg = "#c678dd"`, `bold = true`
- `modal-key`: `fg = "#e5c07b"`
- `modal-match`: `fg = "#61afef"`, `bold = true`
- `modal-selected`: `reverse = true`
- `modal-filter`: `fg = "#5c6370"`

The style of `modal-match` and the style of `modal-selected` SHALL add to the style of the cell under them.

#### Scenario: The selected row
- **GIVEN** the client runs with the built-in theme
- **WHEN** the user presses Ctrl+Shift+P
- **THEN** each cell of the row of `editor-send` inside the padding has the attribute `reverse`
- **AND** no cell of the row of `editor-send-lines` has the attribute `reverse`

#### Scenario: A heading and a key
- **GIVEN** the client runs with the built-in theme
- **WHEN** the user presses F1
- **THEN** the cells of the heading `Editor` have the color `#c678dd` and bold
- **AND** the cells of `alt+right` in the row of `world-next` have the color `#e5c07b`

#### Scenario: A theme that changes the selection
- **GIVEN** `clients/global.toml` holds `[theme.modal-selected]` with `reverse = false` and `underline = true`
- **WHEN** the user presses Ctrl+Shift+P
- **THEN** the cells of the row of `editor-send` have the attribute `underline` and not `reverse`

### Requirement: The built-in styles of the row parts
The built-in theme SHALL also set these values, with no background color:
- `modal-name`: `fg = "#abb2bf"`, `bold = true`
- `modal-argument`: `fg = "#5c6370"`
- `modal-description`: `fg = "#7f848e"`

The style of `modal-match` and the style of `modal-selected` SHALL add to these styles.

#### Scenario: A layer sets the argument part
- **GIVEN** `clients/global.toml` holds `[theme.modal-argument]` with `fg = "green"`
- **WHEN** the user presses F1
- **THEN** the cells of `[world]` in the row of `world-connect` have the color green
- **AND** the cells of the filter hint `type to filter` keep the color `#5c6370`

#### Scenario: A match on a name
- **GIVEN** the client runs with the built-in theme
- **WHEN** the user presses Ctrl+Shift+P and types `editor-undo`
- **THEN** the cells of `editor-undo` in the row of `editor-undo` have the color `#61afef` and bold

### Requirement: The ghost text has a style
The client SHALL draw the ghost text of completion with the part `completion-ghost`. Its built-in style SHALL be `fg = "#5c6370"` and no other field, the gray of the faint parts of the built-in theme. A layer SHALL set it in `[theme]`, as it sets each other part.

#### Scenario: The built-in style
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show`
- **THEN** stdout holds `theme.completion-ghost.fg = "#5c6370"` with the source `default`

#### Scenario: A layer sets the ghost text
- **GIVEN** `clients/global.toml` holds `[theme.completion-ghost]` with `fg = "green"`, and the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/world-disc` and no key comes for 250 ms
- **THEN** the cells of `onnect` have the foreground color green

### Requirement: A marked row of the search view has a style
The client SHALL draw each marked row of the search view with the part `modal-marked` of the chrome. A layer SHALL set it in `[theme]`, as it sets each other part. The built-in theme SHALL set `modal-marked` to `fg = "#e5c07b"` and `bold = true`, with no background color. The style of `modal-marked` SHALL add to the style of the cell under it, and the style of `modal-selected` SHALL add to both.

#### Scenario: The part shows with its source
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.modal-marked.fg = "#e5c07b"` and `theme.modal-marked.bold = true`, each with the source `default`

#### Scenario: A marked row and the selected row
- **GIVEN** the client runs with the built-in theme, `COLORTERM` is `truecolor`, and the search view shows the rows of `one`, `two` and `three` of the game for `alpha/aria`, with the row of `three` selected
- **WHEN** the user presses Ctrl+T, and then Up
- **THEN** the cells of the row of `three` are bold, with the foreground color red 229, green 192 and blue 123, and they have no `reverse`
- **AND** the cells of the row of `two` have the attribute `reverse` and are not bold

#### Scenario: A marked row that is selected
- **GIVEN** the client runs with the built-in theme, and the search view shows the row of `three` selected
- **WHEN** the user presses Ctrl+T
- **THEN** the cells of the row of `three` are bold and have the attribute `reverse`

#### Scenario: A layer sets the part
- **GIVEN** `clients/global.toml` holds `[theme.modal-marked]` with `bold = false` and `underline = true`, and the search view shows the row of `three` selected
- **WHEN** the user presses Ctrl+T, and then Up
- **THEN** the cells of the row of `three` have the attribute `underline` and are not bold

### Requirement: Arrange mode has theme parts
The theme SHALL also hold the parts `arrange-pane-1` to `arrange-pane-6`, `arrange-badge`, `arrange-picked`, `arrange-content`, `arrange-drop`, `arrange-touch`, `arrange-touch-active`, `arrange-row` and `arrange-key`. A layer SHALL set each of them in `[theme]` as it sets each other part. The client SHALL draw the frame and the mark of a pane in arrange mode with the part of that pane.

#### Scenario: A layer sets the part of a pane
- **GIVEN** `clients/global.toml` holds `[theme.arrange-pane-1]` with `fg = "green"`, the layout `default` is in use, and `COLORTERM` is `truecolor`
- **WHEN** the user presses Alt+L
- **THEN** the cells of the badge of the tabs have the color green
- **AND** the frame of the output has the foreground color red 229, green 192 and blue 123

#### Scenario: A layer changes one field of a part
- **GIVEN** `clients/global.toml` holds `[theme.arrange-pane-2]` with `italic = true`, the layout `default` is in use, and `COLORTERM` is `truecolor`
- **WHEN** the user presses Alt+L
- **THEN** the cells of the frame of the output are italic, with the foreground color red 229, green 192 and blue 123

### Requirement: An arrange part adds to the style under it
`arrange-badge` SHALL add to the part of the pane for a badge, `arrange-picked` for the mark of the picked block, and `arrange-touch` and `arrange-touch-active` for a touch point. `arrange-content` and `arrange-drop` SHALL add to the style of each cell that they cover. `arrange-row` SHALL be the style of the last row of arrange mode, and `arrange-key` SHALL add to it for each key name. The label of the row SHALL have `arrange-badge` over `arrange-row`, or over the part of the pane of the pick.

#### Scenario: A layer changes the badge
- **GIVEN** `clients/global.toml` holds `[theme.arrange-badge]` with `reverse = false` and `underline = true`, the layout `default` is in use, and `COLORTERM` is `truecolor`
- **WHEN** the user presses Alt+L
- **THEN** the cells of the badge of the tabs are underlined and not reversed, with the foreground color red 97, green 175 and blue 239

#### Scenario: A key name of the last row
- **GIVEN** the layout `default` is in use, and `COLORTERM` is `truecolor`
- **WHEN** the user presses Alt+L
- **THEN** the cells of `enter` in the last row have the foreground color red 229, green 192 and blue 123
- **AND** the cells of `save` in the last row have the foreground color red 157, green 165 and blue 180

#### Scenario: The label of the last row
- **GIVEN** the layout `default` is in use, and `COLORTERM` is `truecolor`
- **WHEN** the user presses Alt+L
- **THEN** the cells of `ARRANGE` in the last row are bold and reversed, with the foreground color red 157, green 165 and blue 180
- **WHEN** the user presses `a`
- **THEN** the cell of `A` in the last row is bold and reversed, with the foreground color red 97, green 175 and blue 239

#### Scenario: The text of a game keeps its color
- **GIVEN** the layout `default` is in use, `COLORTERM` is `truecolor`, and the fake world `alpha/aria` sent the lines `one`, a line whose text is red by an SGR sequence, and `three`
- **WHEN** the user presses Alt+L
- **THEN** the cells of the second line are dim, with the foreground color red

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

### Requirement: The scroll parts have a style
The theme SHALL have the part `title-scroll`, for the name in the title row of a pane that has the scroll keys, and the part `scroll-unseen`, for the mark of newer lines in the scroll bar.

#### Scenario: The theme sets the scroll parts
- **GIVEN** `clients/global.toml` holds `[theme.title-scroll]` with `fg = "green"` and `[theme.scroll-unseen]` with `fg = "red"`
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.title-scroll.fg = "green"` and `theme.scroll-unseen.fg = "red"`, each with the source `clients/global.toml`

### Requirement: The built-in styles of the scroll parts
The built-in theme SHALL set `title-scroll` to `fg = "#61afef"`, `bold = true` and `reverse = true`, and `scroll-unseen` to `fg = "#e5c07b"` and `bold = true`.

#### Scenario: The defaults of the scroll parts
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.title-scroll.reverse = true` and `theme.scroll-unseen.fg = "#e5c07b"`, each with the source `default`

### Requirement: The status column has a style
The client SHALL draw the source bar and the sign of each status column with the part `source-bar` of the chrome. The built-in theme SHALL set `source-bar` to `fg = "#c678dd"` and no other field. A layer SHALL set it in `[theme]`, as it sets each other part. The style of a game SHALL NOT change a cell of the status column.

#### Scenario: The part shows with its source
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.source-bar.fg = "#c678dd"` with the source `default`

#### Scenario: The built-in color
- **GIVEN** the client runs with the built-in theme, `COLORTERM` is `truecolor`, and the client shows `alpha/aria`
- **WHEN** a notice comes, and the game sends the line `g`, U+202E, `old`
- **THEN** the cells of `▎` and of `�` in the status column have the foreground color red 198, green 120 and blue 221

#### Scenario: A layer sets the part
- **GIVEN** `clients/global.toml` holds `[theme.source-bar]` with `fg = "green"`, and the client shows `alpha/aria`
- **WHEN** a notice comes
- **THEN** the cell of `▎` in the status column has the foreground color green

#### Scenario: A game line with a background color
- **GIVEN** the client runs with the built-in theme, and the client shows `alpha/aria`
- **WHEN** the game sends a line with a red background
- **THEN** the cell of the status column in that row has the default background color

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

### Requirement: The time divider has a style
The theme SHALL have the part `time-divider`. It SHALL style each cell of a time divider in the text area, for a date and for a reconnect. The built-in value SHALL be `fg = "#7f848e"`. The part SHALL have no leader. The style SHALL apply to no cell of a line.

#### Scenario: The default of the time divider
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.time-divider.fg = "#7f848e"` with the source `default`

#### Scenario: A layer styles the time divider
- **GIVEN** a layer holds `[theme.time-divider]` with `fg = "green"` and `bold = true`, and a pane holds a time divider and a line of the game below it
- **WHEN** the pane renders
- **THEN** each cell of the time divider in the text area is bold and green
- **AND** no cell of the line of the game is bold or green

#### Scenario: A leader on the time divider
- **GIVEN** `clients/global.toml` holds `[theme.time-divider]` with `leader = "x"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `theme.time-divider.leader`

### Requirement: A link has a style
The theme SHALL have the part `link`. It SHALL style each cell of a link in the text of a line. A color that the line sets for a cell SHALL win over the color of the part, and an attribute that the line turns on SHALL stay on. The built-in value SHALL be `fg = "#56b6c2"` and `underline = true`. The part SHALL have no leader. The style SHALL apply to no picture.

#### Scenario: The default of a link
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.link.fg = "#56b6c2"` and `theme.link.underline = true`, each with the source `default`

#### Scenario: A link in a line with no style
- **GIVEN** the client runs with the built-in theme, and `COLORTERM` is `truecolor`
- **WHEN** the game sends the line `See https://example.com/map`
- **THEN** the cells of the URL are underlined, with the foreground color red 86, green 182 and blue 194
- **AND** the cells of `See ` have the default style

#### Scenario: A link in a colored line
- **GIVEN** the client runs with the built-in theme
- **WHEN** the game sends the line `https://example.com/map` in bold red
- **THEN** the cells of the URL are red, bold and underlined

#### Scenario: A layer styles a link
- **GIVEN** `clients/global.toml` holds `[theme.link]` with `fg = "green"` and `underline = false`
- **WHEN** the game sends the line `https://example.com/map`
- **THEN** the cells of the URL are green and not underlined, and they are in a link

#### Scenario: A leader on a link
- **GIVEN** `clients/global.toml` holds `[theme.link]` with `leader = "x"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `theme.link.leader`

### Requirement: The rows of the streams take arrange parts
`arrange-row` SHALL also be the style of the row of the unshown streams, and `arrange-key` SHALL add to it for its key name. The rows `shows` and `omits` SHALL have `arrange-badge` over the part of their pane.

#### Scenario: The row of the unshown streams
- **GIVEN** the layout `default` is in use, `COLORTERM` is `truecolor`, and the client got a line of the stream `chan-public` alone
- **WHEN** the user presses Alt+L
- **THEN** the cells of `No pane shows` have the foreground color red 157, green 165, blue 180

### Requirement: The editor counts have a style
The theme SHALL have the part `editor-count`. The readout of an editor, with its two blank cells, SHALL have the style of the divider line under it, and each field of `editor-count` SHALL add to it. The built-in theme SHALL set no field of the part. The part SHALL have no leader.

#### Scenario: The color of the line
- **GIVEN** no layer holds `[theme]`, `COLORTERM` is `truecolor`, the layout `default` is in use, and the editor is empty
- **WHEN** the user types `one`
- **THEN** the cells of `3 chars` have the foreground color red 92, green 99 and blue 112, as each other cell of that line

#### Scenario: A layer styles the readout
- **GIVEN** `clients/global.toml` holds `[theme.editor-count]` with `fg = "green"`, and the layout `default` is in use
- **WHEN** the user types `one`
- **THEN** the cells of `3 chars` are green, and the first cell of that line is not green

### Requirement: The counts above the limit have a style
The theme SHALL have the part `editor-count-over`. A readout of a text with more than 1,048,576 bytes SHALL have, in place of the style of `editor-count`, the style of `notice-warning`, and each field of `editor-count-over` SHALL add to it. The built-in theme SHALL set no field of the part. The part SHALL have no leader.

#### Scenario: The warning color
- **GIVEN** no layer holds `[theme]`, `COLORTERM` is `truecolor`, the layout `default` is in use, and the editor is empty
- **WHEN** the user pastes 1,048,577 letters `a`
- **THEN** the cells of `over 1 MiB, not saved` have the foreground color red 229, green 192 and blue 123

#### Scenario: A layer styles the warning
- **GIVEN** `clients/global.toml` holds `[theme.editor-count-over]` with `fg = "magenta"` and `bold = true`, and the layout `default` is in use
- **WHEN** the user pastes 1,048,577 letters `a`
- **THEN** the cells of `over 1 MiB, not saved` are bold and magenta

### Requirement: The label of a bound editor has a style
The theme SHALL have the parts `editor-target` and `editor-target-open`. The label of a conversation SHALL have the style of the line with each field of `editor-target` added. The label of the tab `all` and of no target SHALL have the style of `notice-info` with each field of `editor-target-open` added. The built-in theme SHALL set no field of either part.

#### Scenario: The label of no target stands out
- **GIVEN** no layer holds `[theme]`, and an editor is bound to an output of pages whose tab `Bob` is in front
- **WHEN** the user clicks the tab `all`
- **THEN** the cells of the label have the colors of an info notice, and before the click they had the colors of the line

#### Scenario: A color for a conversation
- **GIVEN** `clients/global.toml` holds `[theme.editor-target]` with `fg = "green"`
- **WHEN** an editor bound to an output of pages shows `to Bob`
- **THEN** the cells of `to Bob` are green

### Requirement: The draft mark has a style
The theme SHALL have the part `tab-draft`. The draft mark SHALL have the style of the tab name with each field of `tab-draft` added. The built-in theme SHALL set no field of the part.

#### Scenario: A color for the mark
- **GIVEN** `clients/global.toml` holds `[theme.tab-draft]` with `fg = "magenta"`
- **WHEN** the title row holds `Bob~`
- **THEN** the cell of `~` is magenta, and the cells of `Bob` are not
