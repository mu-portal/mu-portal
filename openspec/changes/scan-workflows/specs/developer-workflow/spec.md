# Spec Delta

## ADDED Requirements

### Requirement: The workflows are scanned for security faults

The task `lint:actions` SHALL scan each workflow in `.github/workflows/` with `zizmor`, and `mise.toml` SHALL pin `zizmor`. The scan SHALL need no network. Each finding that the project ignores SHALL have its reason beside it.

#### Scenario: The task scans the workflows

- **WHEN** a reader reads the task `lint:actions` in `mise.toml`
- **THEN** it runs `actionlint`, and `zizmor` with `--offline` on `.github/workflows/`
- **AND** `[tools]` pins `zizmor`
- **AND** each ignored finding, in the settings of `zizmor` or in a workflow, has a comment that gives the reason
