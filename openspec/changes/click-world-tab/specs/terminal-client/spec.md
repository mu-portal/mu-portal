# Spec Delta

## ADDED Requirements

### Requirement: A click on a world tab switches to its world
WHEN the user presses the left button on the tab of a world in the top row and releases it on the tab of the same world, the client SHALL make that world the current world, as the entry `world-switch` does with its name. The label, its square brackets, the mark `*` and the counts of a world SHALL be its tab. The press alone SHALL switch no world.

#### Scenario: A click on a world tab
- **GIVEN** the top row shows `[alpha/aria] beta/bryn`
- **WHEN** the user presses the left button on the first cell of `beta/bryn`
- **THEN** the top row still shows `[alpha/aria] beta/bryn`
- **WHEN** the user releases the button on the last cell of `beta/bryn`
- **THEN** the top row shows `alpha/aria [beta/bryn]`, and the pane of the world shows the lines of `beta/bryn`

#### Scenario: A click on the mark of a tab
- **GIVEN** the top row shows `[alpha/aria] beta/bryn* gamma/cy`
- **WHEN** the user clicks the `*`
- **THEN** `beta/bryn` is the current world

#### Scenario: A click on a tab after a tab with a count
- **GIVEN** the top row shows `[alpha/aria] (1 waiting) beta/bryn`
- **WHEN** the user clicks the first cell of `beta/bryn`
- **THEN** `beta/bryn` is the current world

#### Scenario: A click on a tab after a label of wide characters
- **GIVEN** the label of each world tab is `日{world}`, and the worlds are `alpha/aria` and `beta/bryn`
- **WHEN** the user clicks the first cell of the tab of `beta/bryn`
- **THEN** `beta/bryn` is the current world

#### Scenario: A click on a tab after a label with a voicing mark
- **GIVEN** the label of each world tab is `ｶﾞ{world}`, and the worlds are `alpha/aria` and `beta/bryn`
- **WHEN** the user clicks the first cell and the last cell of the name `beta/bryn`, each time with `alpha/aria` as the current world
- **THEN** `beta/bryn` is the current world after each click

#### Scenario: A click on the tab of the current world
- **GIVEN** the top row shows `[alpha/aria] beta/bryn`
- **WHEN** the user clicks `[alpha/aria]`
- **THEN** the top row still shows `[alpha/aria] beta/bryn`

#### Scenario: A tabs block to the right of another block
- **GIVEN** a layout whose block `tabs` starts at a column after the first one
- **WHEN** the user clicks the tab of `beta/bryn`
- **THEN** `beta/bryn` is the current world

#### Scenario: A change of the world between the press and the release
- **GIVEN** the top row shows `[alpha/aria] beta/bryn gamma/cy`, and the user pressed the left button on the first cell of `gamma/cy`
- **WHEN** the user switches to `beta/bryn` with a key and releases the button on the same cell
- **THEN** `gamma/cy` is the current world

### Requirement: Any other click in the top row switches no world
IF the press and the release of the left button are not on the tab of the same world, THEN the client SHALL keep the current world. A cell of the block `tabs` outside each tab SHALL belong to no world. WHILE a modal is open, a click on a tab SHALL switch no world.

#### Scenario: A release on another tab
- **GIVEN** the top row shows `[alpha/aria] beta/bryn gamma/cy`
- **WHEN** the user presses the left button on `beta/bryn`, moves the mouse to `gamma/cy` with the button down, and releases it there
- **THEN** `alpha/aria` is the current world

#### Scenario: A release below the row
- **GIVEN** the top row shows `[alpha/aria] beta/bryn`
- **WHEN** the user presses the left button on `beta/bryn` and releases it in the output pane
- **THEN** `alpha/aria` is the current world

#### Scenario: A press outside the row
- **GIVEN** the top row shows `[alpha/aria] beta/bryn`
- **WHEN** the user presses the left button in the output pane and releases it on `beta/bryn`
- **THEN** `alpha/aria` is the current world

#### Scenario: A click beside the tabs
- **GIVEN** the top row shows `[alpha/aria] beta/bryn`
- **WHEN** the user clicks the space between the two tabs, and then the cell after `beta/bryn`
- **THEN** `alpha/aria` is the current world after each click

#### Scenario: A tab that moves under the mouse
- **GIVEN** the top row shows `[alpha/aria] beta/bryn gamma/cy`, and the user pressed the left button on the first cell of `gamma/cy`
- **WHEN** a line of `beta/bryn` comes, so that the row shows `[alpha/aria] beta/bryn* gamma/cy`, and the user releases the button on the same cell
- **THEN** `alpha/aria` is the current world

#### Scenario: A click below the row of a tall block
- **GIVEN** a layout that gives the block `tabs` more than one row, and its first row shows `[alpha/aria] beta/bryn`
- **WHEN** the user clicks the cell under `beta/bryn` in the second row of the block
- **THEN** `alpha/aria` is the current world

#### Scenario: A click with a modal open
- **GIVEN** the top row shows `[alpha/aria] beta/bryn`, and the help is open
- **WHEN** the user clicks `beta/bryn`
- **THEN** `alpha/aria` is the current world, and the help is still open

#### Scenario: A second press with a modal open
- **GIVEN** the user pressed the left button on `beta/bryn`, opened the help with a key and released the button
- **WHEN** the user presses the button in the output pane, closes the help with a key and releases the button on `beta/bryn`
- **THEN** `alpha/aria` is the current world

#### Scenario: A small screen between the press and the release
- **GIVEN** the user pressed the left button on `beta/bryn`
- **WHEN** the screen gets too small for the client and then big enough again, and the user releases the button on `beta/bryn`
- **THEN** `alpha/aria` is the current world
