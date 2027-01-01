# Spec Delta

## ADDED Requirements

### Requirement: The release workflow matches its settings
The workflow that builds and publishes a release SHALL be the output of the tool `dist` for the release settings. IF the workflow and the settings differ, THEN a check of the project SHALL fail.

#### Scenario: A task compares the two
- **WHEN** a reader reads the task `lint:release` in `mise.toml`
- **THEN** it runs the generator of `dist` in its check mode, and it writes no file
- **AND** the release settings hold no `allow-dirty`, which turns that check off

#### Scenario: CI runs the task
- **WHEN** a reader reads the job `hooks` in `.github/workflows/ci.yml`
- **THEN** one step runs `mise run lint:release`, and the step has no condition

#### Scenario: One release of dist
- **WHEN** a reader compares the release of `dist` in `mise.toml` with the one in the release settings
- **THEN** the two are the same

## REMOVED Requirements

### Requirement: The release workflow follows its settings
**Reason**: One of its scenarios asks for a hook step that goes away.
**Migration**: The requirement "The release workflow matches its settings" takes its place, with the same rule. CI runs the check.
