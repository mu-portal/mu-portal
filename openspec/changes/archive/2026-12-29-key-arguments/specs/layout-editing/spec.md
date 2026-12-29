# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: The entry tab-next shows the next tab`
- TO: `### Requirement: The entry pane-tab-next shows the next tab`

## MODIFIED Requirements

### Requirement: The entry pane-tab-next shows the next tab
The entry `pane-tab-next` SHALL show the next tab of the first pane on the screen whose block in front has a `group`, in the order of the lines of the plan, and after the last tab the tab `all`. WHILE no pane on the screen has a block in front with a `group`, `pane-tab-next` SHALL change nothing and give a warning that contains `no tabs`.

#### Scenario: Step through the tabs
- **GIVEN** the current world is the fake world `alpha/aria`, its layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`, and the game sent `[Public] Bob: hi` and `[Weather] Rain`
- **WHEN** the user runs `/pane-tab-next` three times
- **THEN** the title row of `comms` shows `[comms] | all [chan-public] chan-weather`, then `[comms] | all chan-public [chan-weather]`, then `[comms] | [all] chan-public chan-weather`

#### Scenario: Two panes with a group
- **GIVEN** the current world is the fake world `alpha/aria`, and its layout holds the lines `output`, `editor below main`, `output as comms right of main` and `output as pages below comms`, with `[outputs.comms]` `show = ["chan-*"]` and `group = "stream"`, and `[outputs.pages]` `show = ["pages"]` and `group = "player"`, and the game sent `[Public] Bob: hi` and `Bob pages: hi`
- **WHEN** the user runs `/pane-tab-next`
- **THEN** the title row of `comms` shows `[comms] | all [chan-public]`, and the title row of `pages` shows `[pages] | [all] Bob`

#### Scenario: No pane with a group
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/pane-tab-next`
- **THEN** the screen shows a warning line that contains `no tabs`
