# Spec Delta

## ADDED Requirements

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
