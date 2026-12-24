# Delta for release

## ADDED Requirements

### Requirement: Each release updates the cask of Homebrew
After a release is on GitHub, the workflow SHALL make a cask for the tap of the project with the version of the release and the SHA-256 checksums of its three archives. It SHALL change the cask that the tap holds already, and SHALL keep its other text.

#### Scenario: A new version
- **GIVEN** the script of the task `release:cask`, with stand-ins for its tools, and a tap with a cask of an older version
- **WHEN** it runs for a version
- **THEN** it calls the update tool of Homebrew with that version and with no `v`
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

#### Scenario: The same version again
- **GIVEN** the same script and stand-ins, and a cask that has the version of the release already
- **WHEN** it runs
- **THEN** it does not call the update tool, and it compares the checksums as before

#### Scenario: The update fails
- **GIVEN** the same script and stand-ins
- **WHEN** the update tool fails
- **THEN** the script fails, and it writes no cask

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

#### Scenario: The push waits
- **WHEN** a reader reads the workflow for the tap
- **THEN** the job that pushes needs the job that installs, and has no condition
- **AND** the job that installs has one run on macOS and one on Linux

### Requirement: A test version stays away from the users of Homebrew
A final version SHALL change the main branch of the tap only. A test version SHALL change the branch `test` only. IF a final version is older than the one on the main branch, THEN the push SHALL be refused.

#### Scenario: A final version
- **GIVEN** the script of the task `release:tap`, with a local repository as the tap
- **WHEN** it runs for a final version
- **THEN** the main branch holds the new cask in one new commit that names the version
- **AND** the branch `test` did not change

#### Scenario: A test version
- **GIVEN** the same script and tap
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
- **THEN** the job installs no tool of `mise.toml`, and the task does not run `brew` or `mu`

## MODIFIED Requirements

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
