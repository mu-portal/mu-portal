# client-theme

## MODIFIED Requirements

### Requirement: Each part of the chrome has a style
The client SHALL draw each part of the chrome with the style of that part in the theme. The parts SHALL be `tab`, `tab-focus`, `tab-unseen`, `rule`, `rule-active`, `title`, `title-front`, `statusline`, `hint`, `notice-info`, `notice-warning`, `notice-error`, `system`, `modal`, `modal-frame`, `modal-title` and `modal-backdrop`. The style of a part SHALL apply to the cells of that part only. The lines of a game SHALL keep their own styles, and only `modal-backdrop` and `link` add to them.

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

## ADDED Requirements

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
