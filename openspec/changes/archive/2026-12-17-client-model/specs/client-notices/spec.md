# Spec Delta

## ADDED Requirements

### Requirement: An older line takes the theme in use
WHEN the client applies a configuration with another theme, each notice line and each system line of a pane SHALL take its leader and its style. This SHALL also hold for a line that came before. The text and the colors that a game sent SHALL NOT change.

#### Scenario: A change of the theme changes an older line
- **GIVEN** a client shows the fake world `alpha/aria` with the built-in theme, and the pane of `main` shows the warning line of the command `/nosuch`
- **WHEN** the client applies a configuration with the leader `!!` and the color magenta for `notice-warning`
- **THEN** that line starts with `!! `, and its cells have the foreground color magenta

#### Scenario: A change of the theme leaves the text of a game
- **GIVEN** the pane of `main` shows a line of a game in red
- **WHEN** the client applies a configuration with another theme
- **THEN** the cells of that line keep the foreground color red

#### Scenario: A longer leader wraps an older line again
- **GIVEN** the pane of `main` shows a warning line that fills its row exactly
- **WHEN** the client applies a configuration with a leader for `notice-warning` that is two cells longer
- **THEN** the pane shows that line on two rows

## MODIFIED Requirements

### Requirement: The alert bar and the statusline notice do not come back
A Reset SHALL replay the kept notices into the outputs. Each SHALL keep its level. A Reset SHALL NOT show a replayed notice in the alert bar or the statusline again. A new notice that the Reset makes SHALL show as any other notice. An error of a call to the server SHALL be kept.

#### Scenario: A Reset after a dismiss
- **GIVEN** the server refused a line of `alpha/aria` with the reason `down`, and the user dismissed the alert bar
- **WHEN** the server sends a Reset
- **THEN** the pane of `main` shows the warning line `down` one time
- **AND** the top row of the pane of `main` shows no alert bar

#### Scenario: A Reset while lines wait
- **GIVEN** the user pressed Alt+Enter on the lines `one`, `two` and `three`, and the server did not answer `one` yet
- **WHEN** the server sends a Reset
- **THEN** the alert bar shows an error that contains `2 lines that waited`

#### Scenario: A failed connect after a Reset
- **GIVEN** a connect of `alpha/aria` failed with the reason `boom`, and the user dismissed the alert bar
- **WHEN** the server sends a Reset
- **THEN** the pane of `main` shows the error line `alpha/aria: boom` one time
