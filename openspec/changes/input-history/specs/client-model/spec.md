# Spec Delta

## MODIFIED Requirements

### Requirement: Each other change names its parts
WHEN something other than a new line changes, the core SHALL give the listener one change with the names of the parts that changed. The parts SHALL be the worlds, the focus, the layout, the edit of the layout and the notices that show. They SHALL also be the load of the journal, the configuration of the client, the returned texts, the pictures that wait for the client, the search, the lines around a line, the history of the worlds, and one pane.

#### Scenario: The focus moves
- **GIVEN** the worlds `alpha/aria` and `beta/bryn`, where `beta/bryn` is unseen
- **WHEN** the focus moves from `alpha/aria` to `beta/bryn`
- **THEN** the change names the focus and the worlds, and it names no pane

#### Scenario: A prompt changes
- **WHEN** the game sends a prompt
- **THEN** the change names the pane that shows the prompt

#### Scenario: The theme changes
- **WHEN** the core applies a configuration with another theme
- **THEN** the change names the configuration of the client

#### Scenario: A notice goes after its time
- **GIVEN** a warning shows, and its time ends after 10 seconds
- **WHEN** 10 seconds pass
- **THEN** the change names the notices, and a new snapshot holds no warning

#### Scenario: A notice shows until its time
- **GIVEN** a warning shows, and its time ends after 10 seconds
- **WHEN** 1 millisecond less than 10 seconds pass
- **THEN** the listener gets no change, and a new snapshot holds the warning

#### Scenario: A picture comes
- **GIVEN** the client asked for a picture
- **WHEN** the server answers with it
- **THEN** the change names the pictures, and it names no pane

#### Scenario: The lines of a search come
- **GIVEN** the client started a search
- **WHEN** the server answers with a line
- **THEN** the change names the search, and it names no pane

#### Scenario: The fill of a history ends
- **GIVEN** the core reads the `typed` events of `alpha/aria`
- **WHEN** the last answer of the fill comes
- **THEN** the change names the history, and it names no pane

#### Scenario: A typed text of another client comes
- **GIVEN** the fill of `alpha/aria` ended
- **WHEN** the stream gives a `typed` event of another client for `alpha/aria`
- **THEN** the change names the history, and it names no pane

#### Scenario: A Reset empties a history
- **GIVEN** the history of `alpha/aria` holds `old`
- **WHEN** a Reset to another journal comes, and that journal holds no typed or sent event of `alpha/aria`
- **THEN** the change names the history, and the history of `alpha/aria` is empty
