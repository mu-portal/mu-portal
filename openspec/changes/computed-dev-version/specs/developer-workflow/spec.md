# Spec Delta

## ADDED Requirements

### Requirement: The build task gives the development version
The task `build` SHALL build `mu` with `MU_VERSION` set to the number of the next release, as Changie gives it from the unreleased change notes, with `-dev` at its end and no `v` at its start. With no unreleased note, the number SHALL be the next patch version. IF Changie fails, THEN the task SHALL fail with the message of Changie.

#### Scenario: No note
- **GIVEN** the newest release 0.2.0 and no unreleased note
- **WHEN** a developer runs `mise run build` and then `target/local/mu version`
- **THEN** the version is `0.2.1-dev`

#### Scenario: A note that raises the minor number
- **GIVEN** the newest release 0.2.0 and one unreleased note of the kind `Added`
- **WHEN** a developer runs `mise run build` and then `target/local/mu version`
- **THEN** the version is `0.3.0-dev`

#### Scenario: A bad note
- **GIVEN** an unreleased note with a kind that Changie does not know
- **WHEN** a developer runs `mise run build`
- **THEN** the task fails, and the message names the kind
