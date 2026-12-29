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

### Requirement: A whole name shows its argument and description
WHEN the name of a command is the name of an entry that runs as a command, no argument is typed, and the cursor is at the end, the editor SHALL show an argument hint at once, with no pause. The hint SHALL be the argument as `<word>` or `[word]`, two spaces and the description. For an entry with no argument, it SHALL be the description. It SHALL start one column after the name, use the style `completion-ghost`, and stop at the right edge of the editor.

#### Scenario: A required argument
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/world-switch `
- **THEN** with no pause the editor row shows `/world-switch <world>  switch to a world by its name or its place`
- **AND** the cells after `/world-switch ` have the style of `completion-ghost`
- **AND** the editor holds `/world-switch `

#### Scenario: An optional argument with no space yet
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/world-connect`
- **THEN** the editor row shows `/world-connect [world]  connect a world, the current world by default`

#### Scenario: No argument
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/client-quit`
- **THEN** the editor row shows `/client-quit  leave the client; a second quit drops the lines not sent yet`

#### Scenario: A typed argument hides the hint
- **GIVEN** the client runs with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user types `/world-switch b`
- **THEN** with no pause the editor row shows `/world-switch b` and no more

#### Scenario: The hint stops at the edge
- **GIVEN** the client runs on a screen of 40 columns with the fake world `alpha/aria`
- **WHEN** the user types `/world-connect`
- **THEN** the editor row shows `/world-connect [world]  connect a world,`, cut at the last column of the editor

#### Scenario: A hint is not part of the text
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user types `/client-quit` and the editor shows its hint
- **THEN** the editor holds `/client-quit`
