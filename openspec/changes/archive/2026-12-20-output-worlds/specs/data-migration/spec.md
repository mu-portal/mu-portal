# Spec Delta

## ADDED Requirements

### Requirement: The step output-worlds moves all_worlds to worlds
The list of configuration steps SHALL hold the step `output-worlds`, after the step `command-names`. It SHALL read layout files, and find a file with a table of `outputs` whose `all_worlds` is a boolean. In each such table, it SHALL write `worlds = ["*"]` in place of `all_worlds = true`, and drop `all_worlds = false`. It SHALL drop `all_worlds` from the table `main`, and keep a `worlds` that a table already has.

#### Scenario: Every world becomes a list
- **GIVEN** `<dir>/clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as chat right of main`, and `[outputs.chat]` with `show = ["chat"]` and `all_worlds = true`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** the table `chat` holds `show = ["chat"]` and `worlds = ["*"]`, and no `all_worlds`
- **AND** the layout `mine` loads

#### Scenario: The current world loses the line
- **GIVEN** `<dir>/clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as chat right of main`, and `[outputs.chat]` with `show = ["chat"]` and `all_worlds = false`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** the table `chat` holds `show = ["chat"]`, and neither `all_worlds` nor `worlds`

#### Scenario: A comment stays beside the new key
- **GIVEN** `<dir>/clients/layouts/mine.toml` holds the line `# chat of all games` above `[outputs.chat]`, and the line `all_worlds = true  # everywhere`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** the file holds `# chat of all games` and `worlds = ["*"]  # everywhere`

#### Scenario: The table main
- **GIVEN** `<dir>/clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as chat right of main`, `[outputs.main]` with `all_worlds = false`, and `[outputs.chat]` with `all_worlds = true`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** the table `main` holds no `all_worlds` and no `worlds`, and the table `chat` holds `worlds = ["*"]`

#### Scenario: The table main with every world
- **GIVEN** `<dir>/clients/layouts/mine.toml` holds the lines `output` and `editor below main`, and `[outputs.main]` with `all_worlds = true`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** the table `main` holds no `all_worlds` and no `worlds`
- **AND** mu takes the layout `mine`

#### Scenario: An inline table of outputs
- **GIVEN** `<dir>/clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as chat right of main`, and an `[outputs]` table with `chat = { show = ["chat"], all_worlds = true }`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** the inline table `chat` holds `show = ["chat"]` and `worlds = ["*"]`, and no `all_worlds`
- **AND** mu takes the layout `mine`

#### Scenario: A table with both keys
- **GIVEN** `<dir>/clients/layouts/mine.toml` holds `[outputs.chat]` with `all_worlds = true` and `worlds = ["alpha/*"]`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** the table `chat` holds `worlds = ["alpha/*"]` and no `all_worlds`

#### Scenario: A value that is no boolean
- **GIVEN** `<dir>/clients/layouts/mine.toml` holds `[outputs.chat]` with `all_worlds = "yes"`
- **WHEN** the migration of the configuration runs on `<dir>` with no apply
- **THEN** the plan does not name `clients/layouts/mine.toml`

#### Scenario: A client layer with the key
- **GIVEN** `<dir>/clients/global.toml` holds a table `[outputs.chat]` with `all_worlds = true`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** `clients/global.toml` holds the same bytes as before, and no file `clients/global.toml.before-output-worlds` exists

### Requirement: The built binary migrates an old layout file
WHEN the user runs `mu migrate` on a configuration directory with a layout file that holds `all_worlds`, the binary SHALL list the file and the step `output-worlds`, and write nothing. With `--apply`, it SHALL write the new file and the copy `<file>.before-output-worlds`. With `--restore --apply`, it SHALL put the old bytes back. `mu doctor` SHALL report the old form before the run and no problem of the file after it.

#### Scenario: The plan of the step
- **GIVEN** `<dir>/clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as chat right of main`, and `[outputs.chat]` with `all_worlds = true`, and no server serves `<dir>/s.sock`
- **WHEN** the user runs `mu migrate --server unix://<dir>/s.sock` with the configuration directory `<dir>`
- **THEN** stdout holds a line with `clients/layouts/mine.toml` and `output-worlds`, and a line with `nothing written` and `mu migrate --apply`
- **AND** the file holds the same bytes as before

#### Scenario: The apply of the step
- **GIVEN** the directory of the scenario "The plan of the step"
- **WHEN** the user runs `mu migrate --apply --server unix://<dir>/s.sock` with the configuration directory `<dir>`
- **THEN** the exit status is 0, and `clients/layouts/mine.toml` holds `worlds = ["*"]` and no `all_worlds`
- **AND** `clients/layouts/mine.toml.before-output-worlds` holds the old bytes

#### Scenario: The restore of the step
- **GIVEN** the directory after the scenario "The apply of the step"
- **WHEN** the user runs `mu migrate --restore --apply --server unix://<dir>/s.sock` with the configuration directory `<dir>`
- **THEN** the exit status is 0, and `clients/layouts/mine.toml` holds the old bytes

#### Scenario: mu doctor before and after the step
- **GIVEN** the directory of the scenario "The plan of the step"
- **WHEN** the user runs `mu doctor` with the configuration directory `<dir>`
- **THEN** a line holds `configuration`, `problem`, `clients/layouts/mine.toml`, `output-worlds` and `mu migrate --apply`
- **WHEN** the user runs `mu migrate --apply` and then `mu doctor` with the same directory
- **THEN** no line holds `clients/layouts/mine.toml`
