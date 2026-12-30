## MODIFIED Requirements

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
- **THEN** the editor row shows `/client-quit  leave the client; it asks first if a key runs it or a text is lost`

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
