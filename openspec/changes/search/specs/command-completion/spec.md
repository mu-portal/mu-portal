## MODIFIED Requirements

### Requirement: Completion offers names and then values
IF the cursor is in the name of a command, THEN the word under the cursor SHALL be the name. Otherwise it SHALL be the argument. A name SHALL match the entries that run as a command. An argument SHALL match the values of the argument of the named entry: the worlds, the block ids of the layout in use, or the layout names. The client SHALL match them by the rule of `text-match`, and rank them as the palette ranks names.

#### Scenario: Names that run as a command
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/und` and presses Ctrl+Space
- **THEN** the completion menu shows `no match`, because `undo` does not run as a command

#### Scenario: The values of a world argument
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user types `/focus be` and presses Tab
- **THEN** the editor holds `/focus beta/bryn`

#### Scenario: The values of a block argument
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor`
- **WHEN** the user types `/pane-hide scr` and presses Tab
- **THEN** the editor holds `/pane-hide scratch`

#### Scenario: A whole name ranks first
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/focus` and presses Tab
- **THEN** the editor holds `/focus ` with one trailing space, and not `/focus-1`

#### Scenario: A prefix ranks first
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/disc` and presses Ctrl+Space
- **THEN** the first row of the completion menu holds `disconnect`

#### Scenario: No loose match of a name
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/fon` and presses Ctrl+Space
- **THEN** the completion menu shows `no match`

### Requirement: The ghost text shows the best match
WHEN no key came for 250 ms in a command, the editor SHALL show the best match after the cursor in the style of `completion-ghost`. This needs the cursor at the end of the text and at least 2 characters in the word. If the match starts with the word, the ghost text SHALL be the rest of the match. Otherwise it SHALL be ` → ` and the match. The ghost text SHALL NOT be part of the text of the editor.

#### Scenario: The rest of a name
- **GIVEN** the client runs with the fake world `alpha/aria`, on a screen of 80 columns and 24 rows
- **WHEN** the user types `/disc` and no key comes for 250 ms
- **THEN** the editor row shows `/disc` and then `onnect`, and the cells of `onnect` have the style of `completion-ghost`
- **AND** the editor holds `/disc`
- **AND** the terminal cursor is on the cell after `/disc`

#### Scenario: A match that is not a prefix
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/isconn` and no key comes for 250 ms
- **THEN** the editor row shows `/isconn → disconnect`

#### Scenario: The rest of a value
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user types `/focus be` and no key comes for 250 ms
- **THEN** the editor row shows `/focus be` and then `ta/bryn`

### Requirement: Complete accepts the best match
WHEN `complete` runs in a command, the client SHALL put the best match in place of the word under the cursor. It SHALL do so at once, with or without a ghost text. The name SHALL have at least 1 character. After a name whose entry takes an argument, it SHALL add one space. For an empty argument, it SHALL take the first value. IF nothing matches, THEN `complete` SHALL leave the text as it is.

#### Scenario: Tab before the pause
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/disc` and presses Tab at once
- **THEN** the editor holds `/disconnect ` with one trailing space

#### Scenario: A space after a name with an argument
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/conn` and presses Tab
- **THEN** the editor holds `/connect ` with one trailing space

#### Scenario: A match that is not a prefix
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/isconn` and presses Tab
- **THEN** the editor holds `/disconnect ` with one trailing space
- **AND** one Ctrl+Z gives back `/isconn`

#### Scenario: An empty argument
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user types `/focus ` and presses Tab
- **THEN** the editor holds `/focus alpha/aria`

#### Scenario: No match
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/zzz` and presses Tab
- **THEN** the editor holds `/zzz`
- **AND** the server records no player event
