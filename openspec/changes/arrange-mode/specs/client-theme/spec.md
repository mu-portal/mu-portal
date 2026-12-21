# Spec Delta

## ADDED Requirements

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
