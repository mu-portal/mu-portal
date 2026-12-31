# Spec Delta

## ADDED Requirements

### Requirement: The rows of the streams take arrange parts
`arrange-row` SHALL also be the style of the row of the unshown streams, and `arrange-key` SHALL add to it for its key name. The rows `shows` and `omits` SHALL have `arrange-badge` over the part of their pane.

#### Scenario: The row of the unshown streams
- **GIVEN** the layout `default` is in use, `COLORTERM` is `truecolor`, and the client got a line of the stream `chan-public` alone
- **WHEN** the user presses Alt+L
- **THEN** the cells of `No pane shows` have the foreground color red 157, green 165, blue 180
