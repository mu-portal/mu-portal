# Spec Delta

## MODIFIED Requirements

### Requirement: An internal stream belongs to mu
A stream whose name starts with `__` SHALL be internal, and only mu SHALL write it. A rule that names one SHALL be refused as a bad stream name, and a hook that names one SHALL get an error. A wildcard of `show` SHALL NOT match it; its exact name SHALL. A client SHALL show no notice for a line of an internal stream that no output shows, and SHALL NOT mark its world with `*` for it.

#### Scenario: A rule names an internal stream
- **GIVEN** the game `alpha` has the rule `chan` with `pattern = "x"` and `stream = "__player_names"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `chan` and `__player_names`
- **AND** the exit status is 1

#### Scenario: A hook or a capture names an internal stream
- **GIVEN** a line hook that sets the stream `__player_names`, or a rule with `stream = "$1"` and a line whose capture is `__player_names`
- **WHEN** the line arrives
- **THEN** it has the stream `main`, and the world gets a script error for the bad name

#### Scenario: A hidden reply after a restart
- **GIVEN** a server with a journal file that holds a hidden reply
- **WHEN** the server starts again and a client reads the stream from the first event
- **THEN** each line of the reply has the stream `__player_names`

#### Scenario: A wildcard does not match
- **GIVEN** a layout with the line `output as all right of main` and `show = ["*"]` in the table `[outputs.all]`
- **WHEN** a hidden reply arrives for a world that is not the current world, and then for the current world
- **THEN** no line of a reply shows, no notice names `__player_names`, and the world that is not the current world has no `*` mark

#### Scenario: The exact name shows the stream
- **GIVEN** a layout with the line `output as names right of main` and `show = ["__player_names"]` in the table `[outputs.names]`
- **WHEN** a hidden reply arrives for the current world
- **THEN** the lines of the reply show in `names`
