# release Specification

## Purpose

Defines how a version of mu becomes a GitHub release: which archives it holds, what starts it, and which checks stop it.

## Requirements

### Requirement: A release holds one archive for each platform
A release SHALL hold one `.tar.gz` archive with a SHA-256 checksum for each of three targets: `aarch64-apple-darwin`, `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`. The name of an archive SHALL be `mu-portal-<target>.tar.gz`. A release SHALL hold no install script.

#### Scenario: The settings name the archives
- **WHEN** a reader reads the release settings of the repository
- **THEN** the targets are exactly the three
- **AND** the name is `mu-portal`, the format is `.tar.gz` and the checksum is SHA-256
- **AND** the list of the installers holds exactly the macOS package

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

### Requirement: The release workflow follows its settings
The workflow that builds and publishes a release SHALL be the output of the tool `dist` for the release settings. IF the workflow and the settings differ, THEN a check of the project SHALL fail.

#### Scenario: A task compares the two
- **WHEN** a reader reads the task `lint:release` in `mise.toml`
- **THEN** it runs the generator of `dist` in its check mode, and it writes no file
- **AND** the release settings hold no `allow-dirty`, which turns that check off

#### Scenario: A hook step runs the task
- **WHEN** a reader reads `hk.pkl`
- **THEN** a top-level step calls `mise run lint:release`, with globs for the release settings and the generated workflow

#### Scenario: One release of dist
- **WHEN** a reader compares the release of `dist` in `mise.toml` with the one in the release settings
- **THEN** the two are the same

### Requirement: Each action of a release has a fixed commit
Each third-party action that a workflow of a release uses SHALL be named by a full commit. The file that holds that commit SHALL be one that Renovate reads.

#### Scenario: The actions of the workflows
- **WHEN** a reader lists each `uses` of the workflows of a release
- **THEN** each one is a file of the repository or names a commit of 40 hexadecimal digits

#### Scenario: Renovate reads the settings
- **WHEN** a reader reads `renovate.json`
- **THEN** it holds a rule that reads the commits of the actions in the release settings, and one that reads the release of `dist` there
- **AND** it does not read the generated workflow

### Requirement: A pushed tag starts a release
WHEN a tag that starts with `v` is pushed, the project SHALL start the release workflow for that tag, and SHALL wait for its result. IF the release workflow fails, does not start or builds another commit, THEN the waiting run SHALL fail too.

#### Scenario: A tag starts the workflow
- **GIVEN** the script of the task `release:start`, with stand-ins for its tools
- **WHEN** it runs for the tag `v0.2.0-rc.1`
- **THEN** it starts `release.yml` one time, on that tag and with that tag as the version
- **AND** it waits for the run that it started

#### Scenario: The release workflow fails
- **GIVEN** the same script and stand-ins
- **WHEN** the run that it started fails
- **THEN** the script fails

#### Scenario: No run to wait for
- **GIVEN** the same script and stand-ins
- **WHEN** the start fails, or it names no run
- **THEN** the script fails and waits for no run

#### Scenario: A run of another commit
- **GIVEN** the same script and stand-ins
- **WHEN** the run that it started passed for another commit than the one of the release, or GitHub names no commit for it
- **THEN** the script fails

### Requirement: A button starts a release or a dry run
The release workflow SHALL offer a start by hand that asks for a tag. The default SHALL be a dry run, which builds and checks each binary and publishes nothing.

#### Scenario: The start by hand
- **WHEN** a reader reads the triggers of the release workflow
- **THEN** the only one is the start by hand, and its default tag is `dry-run`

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

### Requirement: A final version comes from a checked commit of main
IF the tag of a release has no pre-release part, THEN the release SHALL stop, unless its commit is on `main` and the check `ci-ok` of that commit passed. IF the tag exists and names another commit than the release, THEN the release SHALL stop. The check SHALL run before the release workflow starts for a tag, and again after each binary ran, before the release is published.

#### Scenario: A checked commit of main
- **GIVEN** the script of the task `release:gate`, with stand-ins for its tools
- **WHEN** it runs for `v0.2.0` and the newest or an older commit of `main` whose `ci-ok` passed
- **THEN** it exits with status 0

#### Scenario: A commit outside main
- **GIVEN** the same script and stand-ins
- **WHEN** the commit is ahead of `main`, or `main` and the commit have different histories
- **THEN** it fails and says that a final version comes from `main`

#### Scenario: A check that did not pass
- **GIVEN** the same script and stand-ins
- **WHEN** `ci-ok` failed, was cancelled, still runs or does not exist
- **THEN** it fails and names `ci-ok`

#### Scenario: GitHub gives no answer
- **GIVEN** the same script and stand-ins
- **WHEN** a question to GitHub fails, or its answer is empty
- **THEN** it fails

#### Scenario: A dry run
- **GIVEN** the same script and stand-ins
- **WHEN** it runs for `dry-run`
- **THEN** it exits with status 0 and asks GitHub nothing

#### Scenario: A test version
- **GIVEN** the same script and stand-ins
- **WHEN** it runs for `v0.2.0-rc.1` and a commit outside `main`
- **THEN** it exits with status 0

#### Scenario: A tag on another commit
- **GIVEN** the same script and stand-ins
- **WHEN** the tag `v0.2.0` or `v0.2.0-rc.1` exists on another commit than the one of the release
- **THEN** it fails and names the tag

#### Scenario: A tag that is no version
- **GIVEN** the same script and stand-ins
- **WHEN** it runs for `v2`, `0.2.0`, `v0.2.0-`, `v0.2.0+1` or an empty tag
- **THEN** it fails and names the form `v<version>`

#### Scenario: The gate runs two times
- **WHEN** a reader reads the task `release:start` and the workflow that verifies a release
- **THEN** each of them runs the task `release:gate`
- **AND** the workflow runs it after the runs of the binaries
- **AND** the release settings name the verifying workflow as a job that the publishing waits for
- **AND** no job and no step of that workflow has a condition or can fail without an effect

### Requirement: Each binary runs before a release is published
Before a release is published, the project SHALL run each binary on a machine of its own target. IF the archive, the version, the commit, the target or a start of the server is wrong, THEN nothing SHALL be published.

#### Scenario: One run for each target
- **WHEN** a reader compares the workflow that verifies a release with the release settings
- **THEN** the workflow has one run for each target of the settings and no other

#### Scenario: A good archive
- **GIVEN** the script of the task `release:verify`, and an archive with a stand-in for `mu`
- **WHEN** the archive is good
- **THEN** the script starts a server, asks for its status, stops it and exits with status 0

#### Scenario: A bad archive
- **GIVEN** the same script and stand-in
- **WHEN** the checksum differs or names another file, a file is missing or empty, or another file is in the archive
- **THEN** the script fails and names the reason

#### Scenario: A wrong build
- **GIVEN** the same script and stand-in
- **WHEN** `mu` reports another version, another commit, a commit with the mark `(dirty)`, no commit, another target, another profile than `release` or another builder than `ci`
- **THEN** the script fails and names the wrong field

#### Scenario: A Linux binary that is not static
- **GIVEN** the same script and stand-in
- **WHEN** the binary for a Linux target names a program interpreter
- **THEN** the script fails and says that the binary is not static
- **AND** it also fails if the tool that reads the binary fails or prints nothing

#### Scenario: A server that does not work
- **GIVEN** the same script and stand-in
- **WHEN** the start, the status or the stop of the server fails, or the server is gone before the stop
- **THEN** the script fails
- **AND** its output holds the log of the server, if there is one

#### Scenario: No other server is touched
- **GIVEN** the same script and stand-in
- **WHEN** the script runs
- **THEN** each `mu server` call names a socket in a new temporary directory
- **AND** the start names a configuration directory there, and the home directory of the call is there too
- **AND** no variable of the caller that names a journal, a data directory or a configuration reaches the call

### Requirement: The macOS program of a release has a signature
The signature of each macOS program that a release holds SHALL have the identifier `io.github.mu-portal.mu-portal`, a certificate of the kind Developer ID Application, a trusted timestamp and the hardened runtime with no entitlement. IF the signature fails, THEN nothing SHALL be published.

#### Scenario: A release signs the program
- **GIVEN** the script of the task `release:sign`, with stand-ins for its tools
- **WHEN** it runs for `v0.2.0-rc.2` on the tag of that name
- **THEN** it calls `codesign` one time for `mu`, with the identity `Developer ID Application`, the identifier, `--options runtime` and `--timestamp`
- **AND** the call names no entitlement
- **AND** each secret comes from a variable, and `mise.toml` holds no name of a person, no team id and no certificate hash

#### Scenario: A dry run signs with no certificate
- **GIVEN** the same script and stand-ins
- **WHEN** it runs for `dry-run`
- **THEN** it signs `mu` with the identity `-`, the same identifier and the hardened runtime
- **AND** it exits with status 0 with no secret in the environment
- **AND** with all five secrets in the environment, it does the same: it makes no keychain, imports no certificate and sends nothing to Apple

#### Scenario: A secret is missing
- **GIVEN** the same script and stand-ins
- **WHEN** it runs for a version and one of the five secrets is empty or not set
- **THEN** it fails, names the variable and signs nothing

#### Scenario: A release from a branch
- **GIVEN** the same script and stand-ins
- **WHEN** it runs for a version on a branch, or on a tag with another name
- **THEN** it fails, says that a release needs its tag, and signs nothing

#### Scenario: A signature that fails
- **GIVEN** the same script and stand-ins
- **WHEN** the import of the certificate, `codesign` or the tool that signs the package fails
- **THEN** the script fails and leaves no signed file in the place of the upload

#### Scenario: The check refuses a wrong signature
- **GIVEN** the script of the task `release:verify`, with stand-ins for its tools
- **WHEN** it runs for a version, and one check of the program or of the package fails alone
- **THEN** the script fails and names the file
- **AND** the checks are the signature, the identifier, the hardened runtime, the kind of the certificate and the ticket of the program, and the signature, the ticket and the assessment of the package
- **AND** for `dry-run`, the script asks for the signature, the identifier and the hardened runtime of the program only

#### Scenario: The check gets no tag
- **GIVEN** the same script and stand-ins
- **WHEN** `RELEASE_TAG` is empty, not set, or `Dry-Run`
- **THEN** the script does not take the run for a dry run, and it fails

### Requirement: A release has an installer package for macOS
A release SHALL hold the package `mu-portal-aarch64-apple-darwin.pkg` with a SHA-256 checksum. The package SHALL put the program at `/usr/local/bin/mu`, and the license, the readme, the changelog and the license texts of the crates into `/usr/local/share/doc/mu-portal`. The program SHALL be the same as the one in the archive.

#### Scenario: The content of the package
- **GIVEN** the script of the task `release:sign`, with stand-ins for its tools
- **WHEN** it makes the package
- **THEN** the directory that it packs holds exactly the program and the four texts at these paths
- **AND** the program there has the same bytes as the one in the archive
- **AND** the package gets the version of the release with no `v`, in a dry run too

#### Scenario: The layout of the package
- **WHEN** a reader reads the layout file of the package and the release settings
- **THEN** the layout allows the processor type `arm64` only
- **AND** the identifier of the package is `io.github.mu-portal.mu-portal.pkg` in both, and in the call of the tool that makes the package

#### Scenario: The package holds another program
- **GIVEN** the script of the task `release:verify`, with stand-ins for its tools
- **WHEN** the program in the package differs from the one in the archive or cannot be started, or the package holds another file
- **THEN** the script fails and names the package

#### Scenario: The checksum of the package is wrong
- **GIVEN** the same script and stand-ins
- **WHEN** the checksum of the package differs, names another file or is missing
- **THEN** the script fails and names the package

### Requirement: Apple accepts the macOS files before a release
Before a release is published, the notary service of Apple SHALL accept the package with the program in it, and the package SHALL hold the ticket of Apple. IF Apple refuses the package or gives no answer in 30 minutes, THEN nothing SHALL be published. A dry run SHALL send nothing to Apple.

#### Scenario: Apple accepts
- **GIVEN** the script of the task `release:sign`, with stand-ins for its tools
- **WHEN** it runs for a version, and the service answers `Accepted`
- **THEN** it sent the signed package one time, with a limit of 30 minutes
- **AND** it attaches the ticket to the package before it writes the checksum

#### Scenario: Apple refuses
- **GIVEN** the same script and stand-ins
- **WHEN** the service answers with another status than `Accepted`, also with exit status 0
- **THEN** the script prints the log of the service and fails

#### Scenario: No answer from Apple
- **GIVEN** the same script and stand-ins
- **WHEN** the request fails, ends at its time limit or prints no status
- **THEN** the script fails

#### Scenario: A dry run asks for the tools only
- **GIVEN** the same script and stand-ins
- **WHEN** it runs for `dry-run`
- **THEN** it makes sure that the tools `notarytool` and `stapler` exist, and it sends nothing
- **AND** without one of the two tools, it fails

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

### Requirement: The checksums belong to the signed files
WHEN the project signs the macOS program, it SHALL pack the archive again. The checksum files and the manifest SHALL then hold the checksums of the new archive and of the finished package.

#### Scenario: New checksums
- **GIVEN** the script of the task `release:sign`, with stand-ins for its tools, and the files of a build
- **WHEN** it runs for a version or for `dry-run`
- **THEN** the archive holds the signed program, and its other files are the same as before
- **AND** the two checksum files and the two entries in the manifest are the checksums of the new files
- **AND** without an entry for one of the two files in the manifest, the script fails

#### Scenario: The unsigned files are not published
- **WHEN** a reader reads the workflow that builds a release
- **THEN** the name of the upload with the unsigned macOS files does not start with `artifacts-`, which is the start of each name that the publishing reads
- **AND** the signing job uploads the signed files with a name that starts with it

### Requirement: Each file for a user has a proof of its origin
Beside each archive, package and SBOM, a release SHALL hold a cosign signature with the name `<file>.sigstore.json`. The signature SHALL name the workflow that built the file and the tag of the release. The project SHALL check each signature before it publishes. IF a signature is missing or wrong, THEN nothing SHALL be published.

#### Scenario: Each file gets a signature
- **GIVEN** the script of the task `release:prove`, with a stand-in for `cosign`, the plan of `dist` and the files of three builds
- **WHEN** it runs
- **THEN** it signs each of the three archives, the package and the three SBOMs one time
- **AND** it checks each signature against the path of the workflow and the ref of the run

#### Scenario: A signature that fails
- **GIVEN** the same script and stand-in
- **WHEN** one signature or one check fails
- **THEN** the script fails and names the file

#### Scenario: A file is missing
- **GIVEN** the same script and stand-in
- **WHEN** one of the files that the plan of `dist` names is missing, an archive has no SBOM, or there is another archive, package or SBOM
- **THEN** the script fails and names the file

### Requirement: GitHub attests a release only
GitHub SHALL attest each file of a published release, and SHALL link each archive and the package to the SBOM of its target. A dry run SHALL make no attestation, because the simple check of an attestation names only the repository.

#### Scenario: The attestation of the files
- **WHEN** a reader reads the release settings and the generated workflow
- **THEN** the attestation covers each file of the release
- **AND** it is a step of the job that publishes, before the step that publishes

#### Scenario: The attestation of the SBOMs
- **WHEN** a reader reads the workflow that builds a release
- **THEN** it has one attestation for each target, which names the files and the SBOM of that target
- **AND** the only condition of these steps is that the tag is not `dry-run`

### Requirement: Each binary has a list of its crates
A release SHALL hold one SBOM in the CycloneDX JSON format for each target, with the name `mu-portal-<target>.cdx.json`. The SBOM SHALL list each crate whose code is in the binary, with its version and its license, and no other crate. A macro that runs only in the compiler is no such crate. The SBOM SHALL hold no path of the machine that built it.

#### Scenario: Only the crates of the binary
- **GIVEN** the script of the task `release:sbom`, with stand-ins for `cargo`
- **WHEN** the SBOM tool lists a crate that is not in the tree of the target, or another version of a crate that is
- **THEN** the SBOM of the release has no entry for it, and no dependency names it

#### Scenario: A crate with C or C++ sources
- **GIVEN** the same script and stand-ins
- **WHEN** the tree of the target has a build dependency with a name that ends in `-src`
- **THEN** the SBOM has an entry for it, and for no other build dependency

#### Scenario: A crate is missing
- **GIVEN** the same script and stand-ins
- **WHEN** the SBOM tool does not list a crate of the tree, or an entry has no license
- **THEN** the script fails and names the crate

#### Scenario: No path of the machine
- **GIVEN** the same script and stand-ins
- **WHEN** the SBOM tool writes the path of the checkout into the reference of the root, the reference or the address of a crate, or an entry of the dependencies
- **THEN** the SBOM of the release does not hold that path
- **AND** if the path stays in another place, the script fails

### Requirement: Each archive holds the license texts of its crates
Each archive SHALL hold the file `THIRD-PARTY-LICENSES.txt` with the license text of each crate in the binary, and of each part of the binary that is no crate. IF a crate has a license that the policy in `deny.toml` does not allow, or a license with no text, THEN the build SHALL fail.

#### Scenario: The settings of the archive
- **WHEN** a reader reads the release settings
- **THEN** they put `THIRD-PARTY-LICENSES.txt` into each archive

#### Scenario: One policy for the licenses
- **WHEN** a reader compares the licenses that the settings of the license texts accept with those of `deny.toml`
- **THEN** the first list holds exactly the allowed licenses
- **AND** each exception names the same crate and the same licenses in both files

#### Scenario: A crate with no license text
- **GIVEN** the script of the task `release:licenses`, with a stand-in for `cargo`
- **WHEN** the tool for the texts cannot read or accept the license of a crate, or its file leaves out a crate of the binary or holds an empty text
- **THEN** the script fails, and it names the crate that the file leaves out

#### Scenario: The file is missing or empty
- **GIVEN** the script of the task `release:verify`, and an archive with a stand-in for `mu`
- **WHEN** the archive has no `THIRD-PARTY-LICENSES.txt`, or the file is empty
- **THEN** the script fails and names the file

#### Scenario: The texts name the bundled code
- **GIVEN** the same script and an archive whose file of the license texts leaves out one part
- **WHEN** the part is `luau0-src` or the standard library of Rust, or for a Linux target musl or the C++ library
- **THEN** the script fails and names the part

### Requirement: A final version needs a passed Rust check
IF the tag of a release has no pre-release part and CI skipped the Rust check for its commit, THEN the release SHALL stop, unless the Rust check passed for the newest earlier commit of `main` that needed it. A Rust check SHALL count as passed only if each job of it passed and one of them ran on macOS. The task `release:gate` SHALL ask this question each time it runs.

#### Scenario: Only text changed after a checked commit
- **GIVEN** a release commit whose run skipped the job `rust`, and an earlier commit of `main` whose job `rust` passed
- **WHEN** each commit between them skipped the job too, by the decision of the job `affected`
- **THEN** the gate lets the release through

#### Scenario: The last commit with a Rust check did not pass
- **GIVEN** a release commit whose run skipped the job `rust`
- **WHEN** the job `rust` failed, was cancelled or still runs for the newest earlier commit that did not skip it
- **THEN** the gate fails and names that commit

#### Scenario: A Rust check with no macOS job
- **GIVEN** a commit of `main` whose job `rust` ran on Linux only and passed
- **WHEN** the gate comes to that commit
- **THEN** the gate fails and names that commit

#### Scenario: A commit with no decision
- **GIVEN** a release commit whose run skipped the job `rust`
- **WHEN** the gate comes to a commit that has no run, or whose job `affected` did not pass, before it finds a job `rust` that ran
- **THEN** it fails and names that commit

#### Scenario: No answer about the Rust check
- **GIVEN** a release commit whose run skipped the job `rust`
- **WHEN** a question to GitHub fails, or its answer is empty
- **THEN** the gate fails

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

### Requirement: The version between two releases is a development version
Between two releases, `Cargo.toml` SHALL hold a development version: a version that comes after the newest released version and ends in `-dev`. A release commit SHALL replace it with the version of the release. IF the version in `Cargo.toml` is neither the newest version of the version files in `.changes/` nor the next patch, minor or major version after it with `-dev`, THEN the task `lint:changes` SHALL fail.

#### Scenario: A development version passes
- **GIVEN** a tree whose newest version file is `.changes/v0.1.0.md`
- **WHEN** the task `lint:changes` runs with the version `0.1.1-dev`, `0.2.0-dev` or `1.0.0-dev` in `Cargo.toml`
- **THEN** it succeeds

#### Scenario: A release commit passes
- **GIVEN** a tree whose newest version file is `.changes/v0.2.0.md`, with a `CHANGELOG.md` that matches the version files
- **WHEN** the task `lint:changes` runs with the version `0.2.0` in `Cargo.toml`
- **THEN** it succeeds

#### Scenario: A version that is not released and has no mark
- **GIVEN** a tree whose newest version file is `.changes/v0.1.0.md`
- **WHEN** the task `lint:changes` runs with the version `0.2.0` in `Cargo.toml`
- **THEN** it fails, and it names the version `0.2.0` and the file `Cargo.toml`

#### Scenario: A development version that is too old
- **GIVEN** a tree whose newest version file is `.changes/v0.2.0.md`
- **WHEN** the task `lint:changes` runs with the version `0.2.0-dev` in `Cargo.toml`
- **THEN** it fails, and it names the version `0.2.0-dev` and the file `Cargo.toml`

#### Scenario: A development version that skips a step
- **GIVEN** a tree whose newest version file is `.changes/v0.1.0.md`
- **WHEN** the task `lint:changes` runs with the version `0.1.2-dev`, `0.3.0-dev` or `2.0.0-dev` in `Cargo.toml`
- **THEN** it fails, and it names the version and the file `Cargo.toml`

### Requirement: A release commit gets the Rust check on both systems
WHEN a pull request or a push to `main` replaces the development version in `Cargo.toml` with the version of a release, the CI workflow SHALL run the job `rust` on Linux and on macOS.

#### Scenario: The commit of a release
- **GIVEN** `main` with the version `0.2.0-dev` in `Cargo.toml`, and a commit that sets the version `0.2.0` in `Cargo.toml` and `Cargo.lock`, adds `.changes/v0.2.0.md`, deletes the notes in `.changes/unreleased/` and changes `CHANGELOG.md`, and no other file
- **WHEN** CI runs for the pull request with this commit, or for the push of this commit to `main`
- **THEN** the run has the jobs `rust (ubuntu-latest)` and `rust (macos-latest)`, and both run
- **AND** the log of the job `affected` names `Cargo.lock` or `Cargo.toml` as the reason
