# Spec Delta

## ADDED Requirements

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
