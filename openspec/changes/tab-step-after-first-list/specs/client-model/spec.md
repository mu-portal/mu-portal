# Spec Delta

## MODIFIED Requirements

### Requirement: A step of a tab needs the shown tab
IF the layout on the screen has another id than the client showed, or if another tab is in front of a pane than the client showed, THEN the entry `tab-next` and the command that shows a named tab SHALL change nothing, with no notice. In each other case they SHALL run, also if another world is the current world in the core than the client showed.

#### Scenario: The layout changed before a step
- **GIVEN** the client showed a layout with a pane of `group = "stream"` and two tabs beside `all`, and then a configuration gave another layout
- **WHEN** the client runs `tab-next`, or the command that shows a named tab of the first pane
- **THEN** no tab changes, and the listener gets no change from the command

#### Scenario: Two steps from one snapshot
- **GIVEN** the client showed a pane of `group = "stream"` with the tab `all` in front and two tabs beside it, and the client ran `tab-next` and took no new snapshot
- **WHEN** the client runs `tab-next` again with the same shown value
- **THEN** the first tab beside `all` stays in front

#### Scenario: The first list between a command and its Enter
- **GIVEN** no world is the current world yet, a pane with `worlds = ["*"]` and `group = "player"` shows the tabs `all` and `bryn:Bob` with `all` in front, and the user typed `/tab-next`
- **WHEN** the first list of the worlds makes `alpha/aria` the current world, and the user presses Enter before the client takes that change
- **THEN** the tab `bryn:Bob` is in front, and the editor is empty

#### Scenario: A click on a tab after a change of the current world
- **GIVEN** the client showed a pane with `worlds = ["*"]` and the tab `bryn:Bob` while `alpha/aria` was the current world, and then `beta/bryn` became the current world with the same layout
- **WHEN** the client runs the command that shows the tab `bryn:Bob`, with what it showed
- **THEN** the tab `bryn:Bob` is in front

#### Scenario: The pane of another world
- **GIVEN** the client showed the pane of `alpha/aria` of an output with `group = "stream"` and no `worlds`, the pane of `beta/bryn` of that output has a tab beside `all` too, and then `beta/bryn` became the current world with the same layout
- **WHEN** the client runs `tab-next`, or the command that shows a named tab of the pane of `alpha/aria`, with what it showed
- **THEN** the tab `all` stays in front in the panes of both worlds, and the listener gets no change from the command

### Requirement: The entry tab-send needs the shown tab
IF the layout on the screen has another id than the client showed, or if another tab is in front of a pane than the client showed, THEN `tab-send` SHALL send nothing. A warning SHALL have the text `the tab on the screen changed first, so this command sent nothing`, and the core SHALL answer that it did not take the text. In each other case the entry SHALL run, also if another world is the current world in the core than the client showed.

#### Scenario: Another tab in front
- **GIVEN** the client showed the tab `Bob` in front of the pane of `group = "player"`, and then the core put the tab `Carol` in front with no new snapshot of the client
- **WHEN** the client gives the text `/tab-send hi` with what it showed
- **THEN** the core did not take the text, makes no call to send, and gives the warning

#### Scenario: A reply after a change of the current world
- **GIVEN** the client showed the tab `bryn:Bob` in front of a pane with `worlds = ["*"]` and `group = "player"` while `alpha/aria` was the current world, and then `beta/bryn` became the current world with the same layout
- **WHEN** the client gives the text `/tab-send hi` with what it showed
- **THEN** the core took the text, and it sends the page to `beta/bryn` and nothing to `alpha/aria`

#### Scenario: A reply for the pane of another world
- **GIVEN** the client showed the tab `Bob` in front of the pane of `alpha/aria` of an output with `group = "player"` and no `worlds`, the tab `Bob` is in front of the pane of `beta/bryn` too, and then `beta/bryn` became the current world with the same layout
- **WHEN** the client gives the text `/tab-send hi` with what it showed
- **THEN** the core did not take the text, makes no call to send, and gives the warning
