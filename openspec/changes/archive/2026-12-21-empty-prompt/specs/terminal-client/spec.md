# Spec Delta

## ADDED Requirements

### Requirement: A prompt with no visible text changes nothing in the pane
IF a game sends a prompt with no visible text, THEN the pane of its world SHALL show the same rows as before that prompt. A visible unfinished line SHALL stay the last row.

#### Scenario: A keepalive after a line
- **GIVEN** the client shows `alpha/aria`, and the last row of the pane is the line `Bryn waves.`
- **WHEN** the game sends ESC `[0m` with no line end
- **THEN** the last row of the pane is still `Bryn waves.`

#### Scenario: A keepalive after a visible prompt
- **GIVEN** the client shows `alpha/aria`, and the last row of the pane is the prompt `HP 10> `, which GA ended
- **WHEN** the game sends ESC `[0m` and GA
- **THEN** the last row of the pane is still `HP 10> `
