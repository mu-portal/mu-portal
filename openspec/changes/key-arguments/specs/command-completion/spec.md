# Spec Delta

## MODIFIED Requirements

### Requirement: Completion offers names and then values
IF the cursor is in the name of a command, THEN the word under the cursor SHALL be the name. Otherwise it SHALL be the argument. A name SHALL match the entries that run as a command. An argument SHALL match the values of the argument of the named entry: the worlds, the block names of the layout in use, or the layout names. The client SHALL match them by the rule of `text-match`, and rank them as the palette ranks names.

#### Scenario: Names that run as a command
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/und` and presses Ctrl+Space
- **THEN** the completion menu shows `no match`, because `editor-undo` does not run as a command

#### Scenario: The values of a world argument
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user types `/world-switch be` and presses Tab
- **THEN** the editor holds `/world-switch beta/bryn`

#### Scenario: The values of a block argument
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor`
- **WHEN** the user types `/block-hide scr` and presses Tab
- **THEN** the editor holds `/block-hide scratch`

#### Scenario: A whole name ranks first
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/layout-use` and presses Tab
- **THEN** the editor holds `/layout-use ` with one trailing space, and not `/layout-use-world`

#### Scenario: A prefix ranks first
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/se` and presses Ctrl+Space
- **THEN** the first row of the completion menu holds `search-open`, and `editor-send-stop`, which holds `se` after a hyphen, comes later

#### Scenario: No loose match of a name
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/wcn` and presses Ctrl+Space
- **THEN** the completion menu shows `no match`
