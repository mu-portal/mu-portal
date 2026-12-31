# Spec Delta

## MODIFIED Requirements

### Requirement: An arrange part adds to the style under it
`arrange-badge` SHALL add to the part of the pane for a badge, `arrange-picked` for the mark of the picked block, and `arrange-touch` and `arrange-touch-active` for a touch point. `arrange-content` and `arrange-drop` SHALL add to the style of each cell that they cover. `arrange-row` SHALL be the style of the last row of arrange mode and of the row of the unshown streams, and `arrange-key` SHALL add to it for each key name in those rows. The label of the row SHALL have `arrange-badge` over `arrange-row`, or over the part of the pane of the pick. The rows `shows` and `omits` SHALL have `arrange-badge` over the part of their pane.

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

#### Scenario: The row of the unshown streams
- **GIVEN** the layout `default` is in use, `COLORTERM` is `truecolor`, and the client got a line of the stream `chan-public` alone
- **WHEN** the user presses Alt+L
- **THEN** the cells of `No pane shows` have the foreground color red 157, green 165, blue 180
