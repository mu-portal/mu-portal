# Spec Delta

## MODIFIED Requirements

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
