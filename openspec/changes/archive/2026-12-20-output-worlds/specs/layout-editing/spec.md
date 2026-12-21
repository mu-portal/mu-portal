# Spec Delta

## MODIFIED Requirements

### Requirement: The output-set command changes the table of an output
`/output-set <id> show <patterns>`, `omit <patterns>` and `worlds <value>` SHALL change one field of the table of `<id>`, show the result at once and save it as `/block-place` does. `/output-set <id>` SHALL print the table. `show` with no pattern SHALL give the default, and `omit` with none SHALL empty the list. A change that the layout rules refuse, or an id with no output on the screen and no table, SHALL change nothing and give a warning.

#### Scenario: Name the streams of a new pane
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/block-place output as comms right of main` and `/output-set comms show chan-*, pages`
- **THEN** `/output-set comms` shows `show = ["chan-*", "pages"]`
- **AND** the layout of the device holds that table

#### Scenario: Back to the default
- **GIVEN** the table `comms` has `show = ["chan-*"]` and `omit = ["chan-ooc"]`, and `comms` is on the screen
- **WHEN** the user runs `/output-set comms show` and `/output-set comms omit`
- **THEN** the layout holds no table `comms`

#### Scenario: An id with no output
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/output-set comm show chan-*`
- **THEN** the screen shows a warning line that contains `comm`
- **AND** the layout does not change

#### Scenario: A mistyped id from the command line
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor below main`, and a server serves that directory
- **WHEN** the user runs `mu layout output-set mine comm --show 'chan-*'`
- **THEN** the exit status is 1, and stderr contains `comm`
- **AND** the file holds no table

#### Scenario: A refused change
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/output-set main omit notices`
- **THEN** the screen shows a warning line that contains `notices`
- **AND** the layout does not change

#### Scenario: A bad pattern
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/output-set main omit !pages`
- **THEN** the screen shows a warning line that contains `!pages`
- **AND** the layout does not change

#### Scenario: A list of worlds for main
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/output-set main worlds all`
- **THEN** the screen shows a warning line that contains `worlds`
- **AND** the layout does not change

#### Scenario: A bad world pattern
- **GIVEN** the layout `default` is in use, and `comms` is on the screen
- **WHEN** the user runs `/output-set comms worlds alpha`
- **THEN** the screen shows a warning line that contains `alpha`
- **AND** the layout does not change

## ADDED Requirements

### Requirement: The output-set command takes a list of worlds
The value of `/output-set <id> worlds` SHALL be a list of patterns, split by spaces or commas, `all` for the list `["*"]`, or `current`, which removes the field. With no value, the command SHALL change nothing and give a warning that names `worlds`.

#### Scenario: A list of worlds
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/block-place output as comms right of main` and `/output-set comms worlds alpha/*, beta/bryn`
- **THEN** `/output-set comms` shows `worlds = ["alpha/*", "beta/bryn"]`
- **AND** the layout of the device holds that table

#### Scenario: Every world by a word
- **GIVEN** the layout `default` is in use, and `comms` is on the screen
- **WHEN** the user runs `/output-set comms worlds all`
- **THEN** `/output-set comms` shows `worlds = ["*"]`

#### Scenario: Back to the current world
- **GIVEN** the table `comms` has `show = ["chan-*"]` and `worlds = ["*"]`, and `comms` is on the screen
- **WHEN** the user runs `/output-set comms worlds current`
- **THEN** `/output-set comms` shows `show = ["chan-*"]` and no `worlds`

#### Scenario: Worlds with no value
- **GIVEN** the layout `default` is in use, and `comms` is on the screen
- **WHEN** the user runs `/output-set comms worlds`
- **THEN** the screen shows a warning line that contains `worlds`
- **AND** the layout does not change
