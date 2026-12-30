# Spec Delta

## MODIFIED Requirements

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
