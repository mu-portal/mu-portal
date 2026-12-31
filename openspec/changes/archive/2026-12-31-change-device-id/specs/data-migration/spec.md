## MODIFIED Requirements

### Requirement: A step of the configuration finds an old form by the content of a file
Each migration of a configuration file SHALL be a named step in one ordered list. A step SHALL name the kind of file that it reads, and SHALL find an old form by the content of the file, with no version key. A file that a step does not match SHALL stay as it is. The steps SHALL run in the order of the list.

#### Scenario: A file in an old form
- **GIVEN** the list of steps holds the step `echo-mode`, which writes `echo` in place of `echo_mode` in a client layer
- **AND** `<dir>/clients/global.toml` holds `echo_mode = "hide"`, and `<dir>/clients/devices/<id of laptop>.toml` holds `echo = "show"`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** `clients/global.toml` holds `echo = "hide"` and no `echo_mode`
- **AND** `clients/devices/<id of laptop>.toml` holds the same bytes as before

#### Scenario: Two steps on one file
- **GIVEN** the list holds the step `echo-mode` and then the step `echo-show`, which writes `"show"` in place of the value `"visible"` of `echo`
- **AND** `<dir>/clients/global.toml` holds `echo_mode = "visible"`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** `clients/global.toml` holds `echo = "show"`
- **AND** `clients/global.toml.before-echo-mode` and `clients/global.toml.before-echo-show` exist

#### Scenario: A file of another kind
- **GIVEN** the list of steps holds the step `echo-mode`, which reads client layers, and `<dir>/server.toml` holds `echo_mode = "hide"`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** `server.toml` holds the same bytes as before, and no file `server.toml.before-echo-mode` exists

### Requirement: A failed run puts back each file that it changed
A migration of the configuration SHALL take the files in the order of their paths. IF it fails at a file, THEN it SHALL put back each file that the run changed, in the reverse order, and remove each copy that the run made. A copy that existed before the run SHALL stay. The directory SHALL then hold the bytes that it held before the run. The error SHALL name the file where the run failed.

#### Scenario: A failure at the second file
- **GIVEN** the list of steps holds the step `echo-mode`, `<dir>/clients/devices/<id of laptop>.toml` holds `echo_mode = "show"`, and `<dir>/clients/global.toml` holds `echo_mode = "hide"`
- **AND** the directory `<dir>/clients` has the mode 0500, so no new file can go into it, and the test runs as a user that is not root
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** the run fails, and its error holds `clients/global.toml`
- **AND** `clients/devices/<id of laptop>.toml` holds `echo_mode = "show"`, and no file `clients/devices/<id of laptop>.toml.before-echo-mode` exists

#### Scenario: A failed run keeps an earlier copy
- **GIVEN** the files and the mode of the scenario before, and `<dir>/clients/devices/<id of laptop>.toml.before-echo-mode` already holds `echo_mode = "show"`
- **WHEN** the migration of the configuration runs on `<dir>` with the apply
- **THEN** the run fails
- **AND** `clients/devices/<id of laptop>.toml.before-echo-mode` exists and holds `echo_mode = "show"`
