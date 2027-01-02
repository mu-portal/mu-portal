# cli-entrypoint Specification

## Purpose
Defines the command grammar of the single `mu` binary, so that every function of the product is reached through one program with verbs.

## Requirements

### Requirement: One binary with verbs
The product SHALL ship as one executable named `mu`. Each function of the product SHALL be a verb of that executable. The verbs in this capability are `client`, `config`, `doctor`, `journal`, `layout`, `migrate`, `secret`, `server`, `version` and `world`. Each verb SHALL have a one-line description in the help output.

#### Scenario: Help lists the verbs
- **WHEN** the user runs `mu --help`
- **THEN** stdout contains a line that starts with `Usage: mu`
- **AND** the commands section of stdout lists exactly ten verbs: `client`, `config`, `doctor`, `journal`, `layout`, `migrate`, `secret`, `server`, `version` and `world`
- **AND** the exit status is 0

#### Scenario: Help for one verb
- **WHEN** the user runs `mu server --help`
- **THEN** stdout contains the text `Usage: mu server`
- **AND** stdout contains the one-line description of the `server` verb that `mu --help` shows
- **AND** the exit status is 0

### Requirement: The client is the default verb
If the user gives no verb, `mu` SHALL behave exactly as `mu client` behaves.

#### Scenario: No verb
- **WHEN** the user runs `mu` with no arguments
- **THEN** stdout, stderr and the exit status are the same as those of `mu client`

### Requirement: Version output
`mu` SHALL report its name and version through the `version` verb and through the `--version` flag. Both SHALL write the same single line to stdout. The line SHALL be `mu`, one space, the version of the build, one space, and the build in parentheses. The build SHALL be the short commit id and the commit date. `-dirty` SHALL follow the id of a build with uncommitted changes. A build without git data SHALL show `unknown`, and never a placeholder of the build script.

#### Scenario: Version verb
- **WHEN** the user runs `mu version`
- **THEN** stdout is exactly one line: `mu`, one space, the version of the build, one space, and the build in parentheses
- **AND** the exit status is 0

#### Scenario: Version flag
- **WHEN** the user runs `mu --version`
- **THEN** stdout is byte for byte the same as the stdout of `mu version`
- **AND** the exit status is 0

#### Scenario: A build with uncommitted changes
- **WHEN** the version line renders a short commit id with the dirty mark set
- **THEN** the line holds the id followed by `-dirty`

#### Scenario: A build without git data
- **WHEN** the version line renders with no commit, an empty commit or a placeholder of the build script
- **THEN** the line ends with `(unknown)`

### Requirement: Unknown verb is a usage error
If the user gives a verb that does not exist, `mu` SHALL write an error to stderr that names the verb. The exit status SHALL be 2. Nothing SHALL be written to stdout.

#### Scenario: Unknown verb
- **WHEN** the user runs `mu frobnicate`
- **THEN** stderr contains the text `frobnicate`
- **AND** stdout is empty
- **AND** the exit status is 2

### Requirement: Verbose version output
`mu version --verbose` SHALL write the name and the version of the build, then one labelled line each for the commit, the commit date, the build time, who built it, the profile, the target and the compiler. A value that the build did not record SHALL show `unknown`. Who built it SHALL be `ci` if `CI` was set at the build, else `local`.

#### Scenario: The verbose lines
- **WHEN** the user runs `mu version --verbose`
- **THEN** stdout holds the labels `commit`, `commit date`, `built`, `by`, `profile`, `target` and `rustc`
- **AND** the exit status is 0

#### Scenario: A CI build
- **WHEN** a build runs with `CI` set, and the user runs `mu version --verbose`
- **THEN** the line `by` holds `ci`
- **AND** it holds `local` for a build without `CI`

### Requirement: The version of a build
The version of the build SHALL be the value that `MU_VERSION` had when `mu` was built. IF it was not set or was empty, THEN the version SHALL be the version in `Cargo.toml`.

#### Scenario: A development build
- **GIVEN** `0.2.0` in `Cargo.toml`, and `mu` built with `MU_VERSION` set to `0.3.0-dev`
- **WHEN** the user runs `mu version`
- **THEN** the line starts with `mu 0.3.0-dev (`

#### Scenario: A build with no value
- **GIVEN** `0.2.0` in `Cargo.toml`, and `mu` built with `MU_VERSION` not set or empty
- **WHEN** the user runs `mu version`
- **THEN** the line starts with `mu 0.2.0 (`
