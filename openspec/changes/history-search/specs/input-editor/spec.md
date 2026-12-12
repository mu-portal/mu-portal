# Spec Delta

## MODIFIED Requirements

### Requirement: The editing keys follow readline
Ctrl+U SHALL delete the text from the start of the line to the cursor. At the start of a line, Ctrl+U SHALL NOT change the editor. Ctrl+Z SHALL undo the last edit. If the terminal reports the Shift modifier, Ctrl+Shift+Z SHALL bring back the edit that the last undo removed. Ctrl+R SHALL open the history search, and SHALL NOT bring back an edit.

#### Scenario: Ctrl+U deletes to the start of the line
- **WHEN** the user types `one two`, presses Left 3 times and presses Ctrl+U
- **THEN** the editor holds `two`

#### Scenario: Ctrl+U at the start of a line
- **WHEN** the user types `one`, Ctrl+J and `two`, presses Home and presses Ctrl+U
- **THEN** the editor still holds the 2 lines `one` and `two`

#### Scenario: Undo and redo
- **GIVEN** the terminal sent a bracketed paste of `one` to an empty editor
- **WHEN** the user presses Ctrl+Z, and the client then gets the key event of Ctrl+Shift+Z
- **THEN** after the Ctrl+Z, the editor is empty
- **AND** after the Ctrl+Shift+Z, the editor holds `one`

#### Scenario: Ctrl+R changes nothing
- **GIVEN** the terminal sent a bracketed paste of `one` to an empty editor, and the user pressed Ctrl+Z
- **WHEN** the user presses Ctrl+R and then Esc
- **THEN** the editor is empty
