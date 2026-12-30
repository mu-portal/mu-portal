# Spec Delta

## ADDED Requirements

### Requirement: The core finds the draft of an editor for a client
WHEN a client asks for the draft of an editor of a world, the core SHALL answer one time, with the draft or with none. The answer SHALL name the ask, so that the client finds the editor also after a rename of the editor or another id of the world. The call SHALL NOT wait for the file.

#### Scenario: A free draft
- **GIVEN** a free draft `one` of the editor `editor` of `alpha/aria`
- **WHEN** the client asks for the draft of that editor, and takes the answers after the change that names the drafts
- **THEN** it gets one answer with the number of the ask, the id of the draft and `one`
- **AND** a second take gives no answer

#### Scenario: No draft
- **WHEN** the client asks for the draft of an editor that has none
- **THEN** it gets one answer with the number of the ask and no draft

#### Scenario: A core with no file
- **GIVEN** a core that the program gave no file of the drafts
- **WHEN** the client asks for the draft of an editor
- **THEN** it gets one answer with no draft, and the core gives no warning

### Requirement: The core saves the drafts of a client
WHEN a client gives the text of an editor, the core SHALL save it as the draft with the id that the client names, or as a new draft with a new id, and SHALL give that id at once. An empty text SHALL end the draft. A text over the limit SHALL save nothing and give the id that the client named. The core SHALL run the saves in the order of the calls. WHEN the client asks for it, the core SHALL run each failed write again.

#### Scenario: A new draft and its next text
- **WHEN** the client saves `one` with no id, and then `two` with the id that it got
- **THEN** the file holds one draft with that id and the text `two`

#### Scenario: A text after a text that is too large
- **GIVEN** the client saved `one`, and then a text over the limit with the id that it got
- **WHEN** the client saves `two` with the id that the last call gave
- **THEN** the file holds one draft, with the first id and the text `two`

#### Scenario: A failed write runs again
- **GIVEN** the save of `one` failed, and the file takes writes again
- **WHEN** the client asks the core to run the failed writes again
- **THEN** the file holds the draft `one`

#### Scenario: The end of a draft
- **GIVEN** the client saved `one`
- **WHEN** the client saves an empty text with the id of that draft
- **THEN** the call gives no id, and the file holds no draft of that id

### Requirement: A snapshot counts the saves that wait
A snapshot SHALL hold the count of the saves that the core did not finish. A failed save SHALL count as finished. WHEN the last one ends, the core SHALL give a change that names the drafts, so that a client can wait for it before it quits.

#### Scenario: The last save ends
- **GIVEN** the client saved two texts, and the snapshot counts 2
- **WHEN** both saves end
- **THEN** a change names the drafts, and a new snapshot counts 0

#### Scenario: A save that fails
- **GIVEN** a file of the drafts that takes no write
- **WHEN** the client saves a text, and the save fails
- **THEN** a new snapshot counts 0, and it holds a warning

## MODIFIED Requirements

### Requirement: Each other change names its parts
WHEN something other than a new line changes, the core SHALL give the listener one change with the names of the parts that changed. The parts SHALL be the worlds, the focus, the layout, the edit of the layout and the notices that show. They SHALL also be the load of the journal, the configuration of the client, the returned texts, the pictures that wait for the client, the search, the lines around a line, the history of the worlds, the drafts, and one pane.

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

#### Scenario: A draft comes
- **GIVEN** the client asked for the draft of an editor
- **WHEN** the core found the answer
- **THEN** the change names the drafts, and it names no pane
