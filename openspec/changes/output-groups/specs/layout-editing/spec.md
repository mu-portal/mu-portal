# Spec Delta

## MODIFIED Requirements

### Requirement: A key or a click picks the block of a stack
The entry `pane-next` SHALL show the next block of the stack of `output`, and after the last block the first. It SHALL NOT change a tab. A click on the id of a block in a title row SHALL show that block. A click on the name of a tab in a title row SHALL show that tab.

#### Scenario: A click on a title
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices with main`
- **WHEN** the user clicks `notices` in the title row
- **THEN** the title row shows `main [notices]`

#### Scenario: A click on a tab
- **GIVEN** the current world is the fake world `alpha/aria`, its layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`, and the game sent `[Public] Bob: hi` and `[Weather] Rain`
- **WHEN** the user clicks `chan-weather` in the title row of `comms`
- **THEN** the title row shows `[comms] | all chan-public [chan-weather]`
- **AND** the pane shows `[Weather] Rain` and not `[Public] Bob: hi`

#### Scenario: pane-next leaves the tab
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices with main`, with `[outputs.main]` `show = ["main", "chan-*"]` and `group = "stream"`, and the tab `chan-public` of `main` is in front
- **WHEN** the user runs the entry `pane-next` two times
- **THEN** the title row shows `main [notices]` after the first run, and `[main] notices | all [chan-public]` after the second

## ADDED Requirements

### Requirement: The output-set command sets the group
`/output-set <id> group <value>` SHALL change the field `group` of the table of `<id>`, show the result at once and save it as `/block-place` does. The value SHALL be `stream`, `player` or `none`, and `none` SHALL remove the field. IF the value is missing or another text, THEN the command SHALL change nothing and give a warning that contains `group`.

#### Scenario: Set and remove a group
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/output-set main group player`, and then `/output-set main`
- **THEN** the screen shows `group = "player"`, and the title row of `main` shows `[main] | [all]`
- **AND** after `/output-set main group none`, the layout holds no table `main`

#### Scenario: A bad group
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/output-set main group world` or `/output-set main group`
- **THEN** the screen shows a warning line that contains `group`
- **AND** the layout does not change

### Requirement: The entry tab-next shows the next tab
The entry `tab-next` SHALL show the next tab of the first pane on the screen whose block in front has a `group`, in the order of the lines of the plan, and after the last tab the tab `all`. WHILE no pane on the screen has a block in front with a `group`, `tab-next` SHALL change nothing and give a warning that contains `no tabs`.

#### Scenario: Step through the tabs
- **GIVEN** the current world is the fake world `alpha/aria`, its layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`, and the game sent `[Public] Bob: hi` and `[Weather] Rain`
- **WHEN** the user runs `/tab-next` three times
- **THEN** the title row of `comms` shows `[comms] | all [chan-public] chan-weather`, then `[comms] | all chan-public [chan-weather]`, then `[comms] | [all] chan-public chan-weather`

#### Scenario: Two panes with a group
- **GIVEN** the current world is the fake world `alpha/aria`, and its layout holds the lines `output`, `editor below main`, `output as comms right of main` and `output as pages below comms`, with `[outputs.comms]` `show = ["chan-*"]` and `group = "stream"`, and `[outputs.pages]` `show = ["pages"]` and `group = "player"`, and the game sent `[Public] Bob: hi` and `Bob pages: hi`
- **WHEN** the user runs `/tab-next`
- **THEN** the title row of `comms` shows `[comms] | all [chan-public]`, and the title row of `pages` shows `[pages] | [all] Bob`

#### Scenario: No pane with a group
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/tab-next`
- **THEN** the screen shows a warning line that contains `no tabs`
