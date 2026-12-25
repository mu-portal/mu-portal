# Delta for release

## ADDED Requirements

### Requirement: Each release updates the cask of Homebrew
After a release is on GitHub, the workflow SHALL make a cask for the tap of the project with the version of the release and the SHA-256 checksums of its three archives. It SHALL change the cask that the tap holds already, and SHALL keep its other text. IF the branch `main` or `test` of the tap changed between the read of the cask and the checkout for the push, or the branch that gets the cask changed after this checkout, THEN the push SHALL be refused.

#### Scenario: A new version
- **GIVEN** the script of the task `release:cask`, with stand-ins for its tools, and a tap with a cask of an older version
- **WHEN** it runs for a version
- **THEN** it sets the version of its copy of the cask to `0.0.0`, and then calls the update tool of Homebrew with the version of the release and with no `v`
- **AND** it writes the updated cask for the next jobs

#### Scenario: The first cask
- **GIVEN** the same script and stand-ins, and a tap with a cask on the branch `test` only
- **WHEN** it runs for a version
- **THEN** it updates the cask of the branch `test`
- **AND** without a cask on both branches, it fails and names the tap

#### Scenario: Another checksum
- **GIVEN** the same script and stand-ins
- **WHEN** a checksum in the updated cask differs from the checksum file of that archive, or a checksum file is missing
- **THEN** the script fails and names the archive
- **AND** it also fails if the cask has a checksum for another system

#### Scenario: The same version again
- **GIVEN** the same script and stand-ins, and a cask that has the version of the release already, with the same or with other checksums
- **WHEN** it runs
- **THEN** it updates the cask in the same way as for a new version

#### Scenario: The update fails
- **GIVEN** the same script and stand-ins
- **WHEN** the update tool fails
- **THEN** the script fails, and it writes no cask

#### Scenario: The tap changed
- **GIVEN** the script of the task `release:tap`, with a local repository as the tap, and a cask that the workflow made before the last commit of the tap
- **WHEN** it runs, also in a second run of the failed jobs
- **THEN** it fails, says to start the job `cask` again and pushes nothing

### Requirement: The cask is installed before the push
The workflow SHALL install the updated cask on macOS with Apple silicon and on Linux with x86-64 before it pushes the cask. IF an install or a check of the installed program fails, THEN nothing SHALL reach the tap.

#### Scenario: The installed program is the one of the release
- **GIVEN** the script of the task `release:cask-install`, with stand-ins for its tools
- **WHEN** it runs for a version
- **THEN** it installs the updated cask, and it runs `mu version` through the link that Homebrew made
- **AND** with another version or a failed install, the script fails

#### Scenario: The signature after the install
- **GIVEN** the same script and stand-ins, on macOS
- **WHEN** the check of the signature of the installed program fails
- **THEN** the script fails
- **AND** the check asks for the identifier of `mu` and a certificate of Apple, so an ad-hoc signature fails

#### Scenario: The push waits
- **WHEN** a reader reads the workflow for the tap
- **THEN** the job that pushes needs the job that installs
- **AND** no job and no step has a condition or goes on after an error
- **AND** the job that installs has one run on macOS and one on Linux

### Requirement: A test version stays away from the users of Homebrew
A final version SHALL change the main branch of the tap only. A test version SHALL change the branch `test` only. IF a final version is older than the one on the main branch, THEN the push SHALL be refused.

#### Scenario: A final version
- **GIVEN** the script of the task `release:tap`, with a local repository as the tap
- **WHEN** it runs for a final version
- **THEN** the main branch holds the new cask in one new commit that names the version
- **AND** the branch `test` did not change

#### Scenario: The first final version
- **GIVEN** the same script, and a tap whose main branch has no cask
- **WHEN** it runs for a final version
- **THEN** the main branch holds the cask in one new commit

#### Scenario: A test version
- **GIVEN** the same script, and a tap with or without a branch `test`
- **WHEN** it runs for a version with a part after a hyphen
- **THEN** the branch `test` holds the new cask
- **AND** the main branch did not change

#### Scenario: An older version
- **GIVEN** the same script, and a tap whose main branch has a newer cask
- **WHEN** it runs for a final version
- **THEN** it fails, names both versions and pushes nothing

#### Scenario: Nothing to push
- **GIVEN** the same script, and a tap whose branch holds the same cask already
- **WHEN** it runs
- **THEN** it ends with status 0 and makes no commit

#### Scenario: The versions of a release
- **WHEN** a reader reads the release settings
- **THEN** the job for the tap runs for a test version too

### Requirement: Only the push to the tap gets the key of the app
The key of the GitHub App SHALL reach one step of one job only. That job SHALL install no package and SHALL start no program of the release. The token of the app SHALL be limited to the tap and to the permission to write its contents.

#### Scenario: One step names the key
- **WHEN** a reader reads each workflow of a release
- **THEN** exactly one step names the secret of the app, and it is the action that makes the token
- **AND** the job of that step is the only one that names the environment `tap`

#### Scenario: The limits of the token
- **WHEN** a reader reads that step
- **THEN** it names the repository `homebrew-tap` only, and the permission to write contents only

#### Scenario: The push job starts nothing of the release
- **WHEN** a reader reads that job and the task `release:tap`
- **THEN** the job has only the actions for the checkouts, for `mise`, for the cask and for the token, and installs no tool of `mise.toml`
- **AND** the task does not run `brew` or `mu`

## MODIFIED Requirements

### Requirement: Each job of a release has a fixed machine
The build, the signature and the run of the macOS binary before the release SHALL use the macOS machine of the project, which has the label `seattle-macos`. Each other job of a release SHALL run on a machine that GitHub hosts, also the install of the cask on macOS. No job SHALL take its machine from a variable of the repository.

#### Scenario: The runners of a release
- **WHEN** a reader reads each workflow of a release and the release settings
- **THEN** the build, the signature and the run for `aarch64-apple-darwin` name `seattle-macos`
- **AND** the install of the cask on macOS names `macos-15`
- **AND** each other runner is a label of GitHub that starts with `ubuntu-`
- **AND** none of them names a variable of the repository

#### Scenario: One build for each target
- **WHEN** a reader compares the workflow that builds a release with the release settings
- **THEN** the workflow has one build for each target of the settings and no other
- **AND** the runner of each build is the one that the settings name for its target

### Requirement: Only the signing job gets the certificate
The secrets of the signature SHALL reach one step of one job only. That job SHALL build no code. In a dry run, the job SHALL name an environment that holds no secret. The script SHALL delete the keychain and each file with a secret at each of its exits.

#### Scenario: One job names the secrets
- **WHEN** a reader reads each workflow of a release
- **THEN** exactly one step names a secret of the signature, and it runs `mise run release:sign`
- **AND** the job of that step is the only one that names the environment `release` or `dry-run`
- **AND** its environment is `dry-run` for the tag `dry-run`, and `release` for each other tag

#### Scenario: The signing job builds nothing
- **WHEN** a reader reads the signing job and the task `release:sign`
- **THEN** the job installs no tool of `mise.toml`, and the task does not run `cargo`, `dist` or `mu`

#### Scenario: Nothing stays behind
- **GIVEN** the script of the task `release:sign`, with stand-ins for its tools
- **WHEN** it ends with success, or any of its tools fails
- **THEN** the keychain that it made is deleted
- **AND** no file with the certificate or the key is left
