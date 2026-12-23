# Spec Delta

## MODIFIED Requirements

### Requirement: CI runs the tasks
Each command step of each workflow in `.github/workflows/` SHALL be one `mise` task that `mise.toml` defines. A workflow SHALL NOT state a check command that a task already holds. A workflow SHALL NOT state the release of a tool that a pin file holds. The workflow `release.yml` is the one exception, because `dist` generates it.

#### Scenario: Workflow steps
- **WHEN** a reader lists the `run` steps of each workflow in `.github/workflows/`, except `release.yml`
- **THEN** each step is exactly `mise run` and one task name
- **AND** `mise.toml` defines that task

#### Scenario: No tool release in the workflow
- **WHEN** a reader searches each workflow in `.github/workflows/`, except `release.yml`, for the release of each tool in `mise.toml` and for the Rust release in `rust-toolchain.toml`
- **THEN** the search finds none of them, in the full form or in the form with no patch number
- **AND** a release that is part of a longer number does not count as a match
