# client-theme Specification

## Purpose

Defines how the terminal client styles its chrome: the parts of the chrome and the style of each part. It also covers the table `[theme]`, the built-in theme, and 24-bit colors on a terminal without them.

## Requirements

### Requirement: Each part of the chrome has a style
The client SHALL draw each part of the chrome with the style of that part in the theme. The parts SHALL be `tab`, `tab-focus`, `tab-unseen`, `rule`, `rule-active`, `title`, `title-front`, `statusline`, `hint`, `notice-info`, `notice-warning`, `notice-error`, `system`, `modal`, `modal-frame`, `modal-title` and `modal-backdrop`. The style of a part SHALL apply to the cells of that part only. The lines of a game SHALL keep their own styles, and only `modal-backdrop` adds to them.

#### Scenario: The tab in focus
- **GIVEN** the configuration directory of the server holds no `clients` directory, `COLORTERM` is `truecolor`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client`
- **THEN** the cells of `[alpha/aria]` are bold, with the foreground color red 97, green 175 and blue 239
- **AND** the cells of `beta/bryn` are not bold, with the foreground color red 127, green 132 and blue 142

#### Scenario: The rules and the statusline
- **GIVEN** the configuration directory of the server holds no `clients` directory, `COLORTERM` is `truecolor`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** the cells of row 2 have the foreground color red 92, green 99 and blue 112
- **AND** the cells of `alpha/aria` in row 24 have the foreground color red 157, green 165 and blue 180

#### Scenario: A title row
- **GIVEN** the layout in use holds the lines `output`, `output as notices with main` and `editor below main`, `COLORTERM` is `truecolor`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** the cells of `[main]` are bold, with the foreground color red 97, green 175 and blue 239
- **AND** the cells of `notices` in the title row have the foreground color red 127, green 132 and blue 142

#### Scenario: A game line keeps its colors
- **GIVEN** `clients/global.toml` holds `[theme.title]` with `bg = "blue"` and `italic = true`, the current world is the fake world `alpha/aria`, and `COLORTERM` is `truecolor`
- **WHEN** the world sends a line whose text is red by an SGR sequence, and then a line with no SGR sequence
- **THEN** the cells of the first line have the foreground color red, and not a color of the theme
- **AND** the cells of the second line have the default foreground and background colors, and are not italic

### Requirement: The built-in theme
The built-in theme SHALL set these values, and no part SHALL have a background color:

- `tab`: `fg = "#7f848e"`
- `tab-focus`: `fg = "#61afef"`, `bold = true`
- `tab-unseen`: `fg = "#e5c07b"`, `bold = true`
- `rule`: `fg = "#5c6370"`
- `rule-active`: `fg = "#61afef"`, `bold = true`
- `title`: `fg = "#7f848e"`
- `title-front`: `fg = "#61afef"`, `bold = true`
- `statusline`: `fg = "#9da5b4"`
- `hint`: `fg = "#7f848e"`, `italic = true`

#### Scenario: The defaults with their source
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.tab-focus.fg = "#61afef"` and `theme.tab-focus.bold = true`, each with the source `default`
- **AND** stdout holds `theme.hint.italic = true` with the source `default`

#### Scenario: No background
- **GIVEN** the configuration directory of the server holds no `clients` directory, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** each cell of the screen that is not part of a game line has the default background color

### Requirement: The theme table sets each field of a style
The table `[theme]` of a client layer SHALL hold one table for each part that it sets. The table of a part SHALL hold any of the fields `fg`, `bg`, `bold`, `dim`, `italic`, `underline` and `reverse`. The table of `notice-info`, `notice-warning`, `notice-error` or `system` SHALL also hold the field `leader`. Each field SHALL merge as any other field of a client layer, so a later layer SHALL change only the fields that it names.

#### Scenario: A device changes one field
- **GIVEN** `clients/global.toml` holds `[theme.tab-focus]` with `fg = "green"`, and `clients/devices/laptop.toml` holds `[theme.tab-focus]` with `bold = false`
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.tab-focus.fg = "green"` with the source `clients/global.toml`
- **AND** stdout holds `theme.tab-focus.bold = false` with the source `clients/devices/laptop.toml`

#### Scenario: The client draws the merged style
- **GIVEN** `clients/global.toml` holds `[theme.tab-focus]` with `fg = "green"` and `underline = true`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client --device laptop`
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
- **THEN** no cell of the screen has a background color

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
