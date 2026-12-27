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

### Requirement: The entry tab-send refuses with a reason
IF `tab-send` has no text, if no pane on the screen has a block in front with `group = "player"`, if two such panes are on the screen, if the tab `all` is in front, if the world of the tab left the list of the worlds, or if that world has no page form, THEN the core SHALL send nothing and give a warning that names the reason, and the text SHALL stay in the editor.

#### Scenario: The tab all
- **GIVEN** a configured world `alpha/aria` of the type `tinymux`, whose layout has the output `pages` with `show = ["pages"]` and `group = "player"`, and the tab `all` is in front
- **WHEN** the user types `/tab-send hi` and presses Enter
- **THEN** a warning line contains `all`, the server records no player event, and the editor holds `/tab-send hi`

#### Scenario: No pane of persons
- **GIVEN** the layout `default` is in use with the fake world `alpha/aria`
- **WHEN** the user types `/tab-send hi` and presses Enter
- **THEN** a warning line contains `group = "player"`, and the editor holds `/tab-send hi`

#### Scenario: Two panes of persons
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose layout holds the outputs `pages` and `talk`, each with `show = ["pages"]` and `group = "player"`
- **WHEN** the user types `/tab-send hi` and presses Enter
- **THEN** a warning line contains `pages` and `talk`, and the server records no player event

#### Scenario: A world with no page form
- **GIVEN** a configured world `alpha/aria` of the type `tinymux` whose game `alpha` sets `names.reply = ""`, whose layout has the output `pages` with `show = ["pages"]` and `group = "player"`, whose game sent `Bob pages: hi`, and the tab `Bob` is in front
- **WHEN** the user types `/tab-send hi` and presses Enter
- **THEN** a warning line contains `names.reply`, and the server records no player event

#### Scenario: No text
- **GIVEN** the tab `Bob` of a pane with `group = "player"` is in front
- **WHEN** the user types `/tab-send` and presses Enter
- **THEN** a warning line contains `tab-send`, and the server records no player event

#### Scenario: The world of the tab left the list
- **GIVEN** the current world is `beta/bryn`, the tab `bryn:Bob` is in front of a pane with `worlds = ["*"]` and `group = "player"`, and then a list of the worlds without `beta/bryn` makes `alpha/aria` the current world
- **WHEN** the client gives the text `/tab-send hi`, with what it showed before that list or after it
- **THEN** the core did not take the text, makes no call to send, and gives a warning that contains `beta/bryn`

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
