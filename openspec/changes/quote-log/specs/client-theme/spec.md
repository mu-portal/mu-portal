# Spec Delta

## ADDED Requirements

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
