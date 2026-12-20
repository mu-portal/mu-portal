# Spec Delta

## MODIFIED Requirements

### Requirement: Keys and the mouse scroll the pane
PageUp SHALL scroll the pane of the world in focus back by its height less one row, which the requirement "The pane of a world" of the capability client-layout gives, and PageDown SHALL scroll it forward by the same amount. The step SHALL be at least one row. Each step of the mouse wheel SHALL scroll it by 3 rows. If the user presses Enter, the pane of the world in focus SHALL return to the bottom.

#### Scenario: Back and forward
- **GIVEN** the client shows `alpha/aria`, and the world has more lines than the pane shows
- **WHEN** the user presses PageUp
- **THEN** the pane shows older lines, and the newest line is not on the screen
- **WHEN** the user presses PageDown
- **THEN** the pane shows the newest line on its last row

#### Scenario: A new line while scrolled back
- **GIVEN** the pane of `alpha/aria` is scrolled back
- **WHEN** a test sends `ping` to `alpha/aria` through the API
- **THEN** the rows of the pane do not change

#### Scenario: Enter returns to the bottom
- **GIVEN** the pane of `alpha/aria` is scrolled back
- **WHEN** the user types `hi` and presses Enter
- **THEN** the pane shows `You say, "hi"` on its last row

#### Scenario: The mouse wheel
- **GIVEN** the client shows `alpha/aria`, and the world has more lines than the pane shows
- **WHEN** the user turns the mouse wheel up by one step
- **THEN** the pane shows the rows 3 rows older

#### Scenario: A pane of one row
- **GIVEN** a terminal of 80 columns and 3 rows, and the world `alpha/aria` has 30 lines
- **WHEN** the user presses PageUp, and then the terminal becomes 80 columns and 24 rows
- **THEN** the pane of `alpha/aria` shows the newest line on its last row

#### Scenario: A pane of no rows
- **GIVEN** a terminal of 80 columns and 2 rows
- **WHEN** the user presses PageUp and then PageDown
- **THEN** row 1 shows `need 40x8, have 80x2`, and the client is still running

#### Scenario: PageUp in a layout with no main
- **GIVEN** the layout in use holds the lines `output as side`, `editor below side` and `output as chat right of side`, with `[outputs.side]` `show = ["main", "notices"]` and `[outputs.chat]` `show = ["main"]`
- **AND** the client shows `alpha/aria`, and the world has more lines than each pane shows
- **WHEN** the user presses PageUp
- **THEN** the pane of `side` shows older lines, and the pane of `chat` shows the newest line on its last row

#### Scenario: Enter returns the pane of the world to the bottom in a layout with no main
- **GIVEN** the layout of the scenario "PageUp in a layout with no main", and the pane of `side` is scrolled back
- **WHEN** the user types `hi` and presses Enter
- **THEN** the pane of `side` shows `You say, "hi"` on its last row

### Requirement: Keys scroll the pane to its ends
Alt+Home SHALL scroll the pane of the world in focus, which the requirement "The pane of a world" of the capability client-layout gives, to its oldest line, and Alt+End SHALL return it to the bottom.

#### Scenario: Top and bottom
- **GIVEN** the client shows `alpha/aria`, and the world has more lines than the pane shows
- **WHEN** the user presses Alt+Home
- **THEN** the pane shows the oldest line of the world on its first row
- **WHEN** the user presses Alt+End
- **THEN** the pane shows the newest line on its last row

#### Scenario: Top in a layout with no main
- **GIVEN** the layout of the scenario "PageUp in a layout with no main", and the world has more lines than each pane shows
- **WHEN** the user presses Alt+Home
- **THEN** the pane of `side` shows the oldest line of the world on its first row

### Requirement: A hint with no world
WHILE the server has no world, the pane of no world, which the requirement "The pane of a world" of the capability client-layout gives, SHALL show a hint in the style `hint` of the theme. The hint SHALL say that the server has no worlds, how to add one, and that `/help` lists the commands. After the first world arrives, the hint SHALL go.

#### Scenario: The hint
- **GIVEN** a server with no world, and `COLORTERM` is `truecolor`
- **WHEN** the user starts `mu client`
- **THEN** the main output shows a row that contains `No worlds yet` and a row that contains `/help`
- **AND** the cells of those rows are italic, with the foreground color red 127, green 132 and blue 142

#### Scenario: The hint goes
- **GIVEN** a model with no world, whose screen shows the hint
- **WHEN** the model gets a list of worlds that holds `alpha/aria`
- **THEN** the screen shows no row that contains `No worlds yet`

#### Scenario: The hint in a layout with no main
- **GIVEN** a server with no world, and the field `layout` names a layout with the lines `output as side`, `editor below side` and `output as chat right of side`, with `[outputs.side]` `show = ["pages", "notices"]`
- **WHEN** the user starts `mu client`
- **THEN** the pane of `side` shows a row that contains `No worlds yet`, and the pane of `chat` does not
