# Spec Delta

## REMOVED Requirements

### Requirement: The editing keys follow readline
**Reason**: One of its scenario titles says that Ctrl+R changes nothing, and Ctrl+R opens the history search. A change cannot rename one scenario, so the requirement gets a new name.
**Migration**: The requirement "The keys that delete and undo follow readline" holds the rules of the removed one, with Ctrl+U and a selection stated, and Ctrl+R with a new scenario title.

## ADDED Requirements

### Requirement: The keys that delete and undo follow readline
With the cursor at the start of a line, Ctrl+U SHALL NOT change the editor, also when text is selected. Otherwise, with a selection, Ctrl+U SHALL delete the selected text and no other text, and with no selection it SHALL delete the text from the start of the line to the cursor. Ctrl+Z SHALL undo the last edit. If the terminal reports the Shift modifier, Ctrl+Shift+Z SHALL bring back the edit that the last undo removed. Ctrl+R SHALL open the history search, and SHALL NOT bring back an edit.

#### Scenario: Ctrl+U deletes to the start of the line
- **WHEN** the user types `one two`, presses Left 3 times and presses Ctrl+U
- **THEN** the editor holds `two`

#### Scenario: Ctrl+U at the start of a line
- **WHEN** the user types `one`, Ctrl+J and `two`, presses Home and presses Ctrl+U
- **THEN** the editor still holds the 2 lines `one` and `two`

#### Scenario: Ctrl+U with a selection
- **GIVEN** the user typed `one two` into an empty editor, and then pressed Shift+Left 3 times, so `two` is selected
- **WHEN** the user presses Ctrl+U
- **THEN** the editor holds `one` and one space

#### Scenario: Ctrl+U with a selection that ends at the start of the line
- **GIVEN** the user typed `one two` into an empty editor, and then pressed Shift+Home, so all of it is selected and the cursor is at the start of the line
- **WHEN** the user presses Ctrl+U
- **THEN** the editor still holds `one two`

#### Scenario: Undo and redo
- **GIVEN** the terminal sent a bracketed paste of `one` to an empty editor
- **WHEN** the user presses Ctrl+Z, and the client then gets the key event of Ctrl+Shift+Z
- **THEN** after the Ctrl+Z, the editor is empty
- **AND** after the Ctrl+Shift+Z, the editor holds `one`

#### Scenario: Ctrl+R brings back no undone edit
- **GIVEN** the client shows `alpha/aria`, the terminal sent a bracketed paste of `one` to the empty editor, and the user pressed Ctrl+Z, so the editor is empty
- **WHEN** the user presses Ctrl+R and then Esc
- **THEN** Ctrl+R opens the history search, and Esc closes it
- **AND** the editor is empty
