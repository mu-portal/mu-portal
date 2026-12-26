## MODIFIED Requirements

### Requirement: A reconnect names its world in a pane of many worlds
WHERE the lines of a pane name their owner, the words of a reconnect SHALL start with the name of its world and one space.

#### Scenario: A row that names its world
- **GIVEN** an output with `worlds = ["*"]`, and `alpha/aria` was away for 13 hours up to 09:41
- **WHEN** the next line of `alpha/aria` comes to the output on the day of the line before it
- **THEN** the row above it starts with `── alpha/aria reconnected 09:41, away 13 h ─`
