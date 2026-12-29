# Spec Delta

## MODIFIED Requirements

### Requirement: The entry pane-tab-next shows the next tab
WHEN the user runs `pane-tab-next` with no name, the client SHALL show the next tab of the pane that has the scroll keys, if its block in front has a `group`. In each other case it SHALL take the first pane whose block in front has a `group`, in the order of the lines of the plan. After the last tab SHALL come the tab `all`. WHILE no pane of the layout in use has a block in front with a `group`, the entry SHALL change nothing and give a warning that contains `no tabs`.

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

#### Scenario: The pane with the scroll keys
- **GIVEN** the current world is the fake world `alpha/aria` with the layout "chat and dm": the lines `output`, `editor below main`, `output as chat right of main` and `output as dm below chat`, with `[outputs.chat]` `show = ["chan-*"]` and `group = "stream"`, and `[outputs.dm]` `show = ["pages"]` and `group = "player"`, and the game sent `[Public] Bob: hi`, `[Weather] Rain`, `Bob pages: hi` and `Carol pages: yo`
- **WHEN** the user presses Alt+S two times and runs `/pane-tab-next`
- **THEN** the title row of `dm` shows `[dm] | all [Bob] Carol`, and the title row of `chat` shows `[chat] | [all] chan-public chan-weather`

#### Scenario: The pane with the scroll keys has no tabs
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys", and `main` has the scroll keys
- **WHEN** the user runs `/pane-tab-next`
- **THEN** the title row of `chat` shows `[chat] | all [chan-public] chan-weather`, and the title row of `dm` shows `[dm] | [all] Bob Carol`

## ADDED Requirements

### Requirement: The entry pane-tab-prev shows the tab before
WHEN the user runs `pane-tab-prev` with no name, the client SHALL take the pane that `pane-tab-next` takes with no name. It SHALL show the tab before the tab in front, and before the tab `all` the last tab. WHILE no pane of the layout in use has a block in front with a `group`, the entry SHALL change nothing and give a warning that contains `no tabs` and `/pane-tab-prev`.

#### Scenario: Step back through the tabs
- **GIVEN** the current world is the fake world `alpha/aria`, its layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`, and the game sent `[Public] Bob: hi` and `[Weather] Rain`
- **WHEN** the user runs `/pane-tab-prev` three times
- **THEN** the title row of `comms` shows `[comms] | all chan-public [chan-weather]`, then `[comms] | all [chan-public] chan-weather`, then `[comms] | [all] chan-public chan-weather`

#### Scenario: A step back in the pane with the scroll keys
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys"
- **WHEN** the user presses Alt+S two times and runs `/pane-tab-prev`
- **THEN** the title row of `dm` shows `[dm] | all Bob [Carol]`, and the title row of `chat` shows `[chat] | [all] chan-public chan-weather`

#### Scenario: A step back with only the tab all
- **GIVEN** the current world is the fake world `alpha/aria`, its layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`, and the game sent no line of a channel
- **WHEN** the user runs `/pane-tab-prev`
- **THEN** the title row of `comms` shows `[comms] | [all]`

#### Scenario: A step back with no pane with a group
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/pane-tab-prev`
- **THEN** the screen shows a warning line that contains `no tabs` and `/pane-tab-prev`

### Requirement: A tab step takes the name of a pane
WHEN the user runs `pane-tab-next` or `pane-tab-prev` with the name of the block in front of a pane, and that block has a `group`, the client SHALL step the tabs of that pane and of no other one. The step SHALL NOT change which pane has the scroll keys.

#### Scenario: A step of the second pane
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys", and `main` has the scroll keys
- **WHEN** the user runs `/pane-tab-next dm`
- **THEN** the title row of `dm` shows `[dm] | all [Bob] Carol`, and the title row of `chat` shows `[chat] | [all] chan-public chan-weather`

#### Scenario: A step back of the second pane
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys", and `main` has the scroll keys
- **WHEN** the user runs `/pane-tab-prev dm`
- **THEN** the title row of `dm` shows `[dm] | all Bob [Carol]`

#### Scenario: Another pane has the scroll keys
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys", and `dm` has the scroll keys
- **WHEN** the user runs `/pane-tab-next chat`
- **THEN** the title row of `chat` shows `[chat] | all [chan-public] chan-weather`, the title row of `dm` shows `[dm] | [all] Bob Carol`, and the name `[dm]` still shows in reverse

#### Scenario: A pair of keys for each pane
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys", and `clients/global.toml` holds `[keys]` with `"alt+n" = "pane-tab-next dm"` and `"alt+p" = "pane-tab-prev dm"`
- **WHEN** the user presses Alt+N, then Alt+P two times
- **THEN** the title row of `dm` shows `[dm] | all [Bob] Carol`, then `[dm] | [all] Bob Carol`, then `[dm] | all Bob [Carol]`

#### Scenario: The name in capital letters
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys"
- **WHEN** the user runs `/pane-tab-next DM`
- **THEN** the title row of `dm` shows `[dm] | all [Bob] Carol`

### Requirement: A tab step with a name that has no tabs in front gives a warning
IF the user runs `pane-tab-next` or `pane-tab-prev` with a name, and no pane of the layout in use has a block in front with that name and a `group`, THEN the entry SHALL change nothing and give a warning. The warning SHALL hold the name, the entry, and one of the three reasons: no block has the name, the block is behind another one, or the block has no tabs.

#### Scenario: No block has the name
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys"
- **WHEN** the user runs `/pane-tab-next notes`
- **THEN** the alert bar shows `no block on the screen is named notes, so /pane-tab-next changed nothing`, and no tab changes

#### Scenario: The block is behind another one
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `output as chat right of main` and `output as dm with chat`, `chat` and `dm` each have a `group`, and `chat` is in front of the stack
- **WHEN** the user runs `/pane-tab-next dm`
- **THEN** the alert bar shows `dm is behind another block, so /pane-tab-next changed nothing`, and `chat` stays in front with the tab `all`

#### Scenario: The block has no group
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys"
- **WHEN** the user runs `/pane-tab-prev main`
- **THEN** the alert bar shows `main has no tabs, so /pane-tab-prev changed nothing`, and no tab changes

#### Scenario: A text that is no name of a block
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys"
- **WHEN** the user runs `/pane-tab-next 2`
- **THEN** the alert bar shows `no block on the screen is named 2, so /pane-tab-next changed nothing`, and no tab changes

### Requirement: The single keys of the tab step
By default, Alt+period SHALL run `pane-tab-next` with no name, and Alt+comma SHALL run `pane-tab-prev` with no name. A client layer SHALL change these keys as it changes each other key.

#### Scenario: Forward and back with the default keys
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys", and `main` has the scroll keys
- **WHEN** the user presses Alt+period two times, and then Alt+comma one time
- **THEN** the title row of `chat` shows `[chat] | all [chan-public] chan-weather`, then `[chat] | all chan-public [chan-weather]`, then `[chat] | all [chan-public] chan-weather`
- **AND** the editor is empty

#### Scenario: A layer turns a default key off
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys", and `clients/global.toml` holds `[keys]` with `"alt+period" = "none"`
- **WHEN** the user presses Alt+period, and then Alt+comma
- **THEN** the title row of `chat` shows `[chat] | [all] chan-public chan-weather`, and then `[chat] | all chan-public [chan-weather]`
