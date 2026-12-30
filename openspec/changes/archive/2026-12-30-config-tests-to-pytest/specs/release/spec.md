# Spec Delta

## MODIFIED Requirements

### Requirement: A change of a release file starts a dry run
WHEN a pull request of a branch of this repository changes a file that shapes a release, the project SHALL start a dry run for the branch and SHALL wait for its result. A pull request from a fork SHALL start none, because its token cannot start a workflow.

#### Scenario: The files that start a dry run
- **WHEN** a reader reads the triggers of the workflow that starts a release
- **THEN** a pushed tag starts it only if the tag starts with `v`
- **AND** its list of paths holds the release settings, the files of the package, the license texts and the SBOM, each workflow of a release, each file of the build script of `mu-cli`, the build profile, `rust-toolchain.toml` and `mise.toml`
- **AND** each path in that list names a file or a directory of the repository

#### Scenario: A pull request publishes nothing
- **WHEN** a reader reads the job of that workflow
- **THEN** a pull request always gives the tag `dry-run`
- **AND** the job does not run for a pull request from a fork
