# Proposal

## Why

Issue #257 tracks this work, and it closes #421 too. A release holds binaries with no signature. A user cannot check who built them, macOS can refuse to open them, and they cannot read the saved passwords. The archives also lack the license texts of the crates in the binary. No final version goes out before this is solved.

This change is the second of three stages. The first stage builds and publishes the archives (#19). The third one adds the install with Homebrew and mise (#801).

## What Changes

- Each release has a signed macOS program that Apple checked (notarization). Test versions get the same.
- Each release has an installer package for macOS, `mu-portal-aarch64-apple-darwin.pkg`. It is signed and holds the ticket of Apple, so it works with no internet.
- A signing job of its own gets the certificate, and no other job does. It runs only for a version tag.
- Each release has a list of the crates in each binary with their licenses (an SBOM in the CycloneDX format).
- Each archive, package and SBOM has a cosign signature beside it. GitHub also attests each file of a release, and links each binary to its SBOM.
- Each archive and the package hold the license texts of the crates in `THIRD-PARTY-LICENSES.txt`.
- The check before the publishing also tests the signature and the package.
- A new guide tells a user how to check a download and how to remove the package. A new Contributing page tells the owner how to make the certificates and the secrets.

Not in this change:

- The formula for Homebrew and the test of the install with mise (#801).
- A signature for a build of CI or for a build of a pull request.
- A line in `mu version` about the signature. A wrong copy of `mu` could show the same line.
- A signature for Linux programs with a key of a distribution, such as a `.deb` or `.rpm` package.
- A build that gives the same bytes two times.
- The first final version.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `release`: a release gets the package, the SBOMs, the signatures and the license texts, and the checks for them. The project builds the archives in a workflow of its own.

## Impact

- New files: the workflow `release-build.yml`, the directory `packaging/` with the layout of the package, the settings and the template of the license texts and the filter of the SBOM, and the pages `guides/check-a-download.md` and `contributing/release-signing.md`.
- Edited files: `dist-workspace.toml`, `crates/mu-cli/dist.toml`, `mise.toml`, `hk.pkl`, `renovate.json`, `release.yml` (generated), `release-start.yml`, `release-verify.yml`, `crates/mu-cli/tests/repo_config.rs`, `crates/mu-cli/tests/release_tasks.rs`, and the pages `decisions/releases.md`, `decisions/code-signature.md`, `contributing/changelog.md`, `guides/secrets.md` and `SECURITY.md`.
- Deleted file: `.github/build-setup.yml`. Its step moves into `release-build.yml`.
- No Rust code of `mu` changes. No crate enters the workspace.
- New tools in `mise.toml`: `cosign`, `cargo-about` and `cargo-cyclonedx`.
- The owner makes two certificates, one API key, the GitHub environment `release` and five secrets. The pull request needs none of them.

## Choices the owner will notice

- Nobody approves a signature. A pushed tag `v*` signs and publishes by itself, so each person or agent that can push a tag can get code signed. Such a tag brings its own copy of the workflow, so that person can also read the secrets. A rule for the tags `v*` lets only an administrator push one.
- The button makes a dry run on each branch. To publish, it must run on the version tag.
- If Apple refuses the program or gives no answer in 30 minutes, nothing is published. If the service for the cosign signatures is down, nothing is published either.
- A dry run signs with no certificate and sends nothing to Apple. So only a test version proves the real signature.
- A dry run also makes cosign signatures. Each one adds an entry to a public log, with the checksum of the file and the names of the repository, the workflow and the branch. A dry run gets no attestation of GitHub.
- A release takes longer, by the time that Apple needs. That is 5 minutes for most programs, and 15 minutes for 98 percent.
- The package puts `mu` at `/usr/local/bin/mu` for all users, and it asks for the password of an administrator. It replaces another program with that path. macOS has no tool that removes a package, so the guide gives the commands.
- The package opens only on a Mac with Apple silicon.
- The program in the archive needs the internet at its first start, because a single file cannot hold the ticket of Apple. macOS then asks Apple.
- The new file names stay as they are after the first final version, because links depend on them.
- If the certificate leaks and Apple revokes it, each released `mu` with it stops on each Mac. A new version then needs a new certificate.
- The name and the team of the certificate are visible in each released file. The repository still holds neither.
- `mise install` gets three more tools.
- Untested until the first signed test version: the certificates, the answer of Apple, the ticket in the package, and the attestations.

## Where this differs from the convention of the field

- `dist` can sign by itself. Most projects that use it do so, and each build job then gets the certificate. Here one job gets it, after the builds.
- Many projects use one proof of origin. This project gives two, a cosign signature and an attestation of GitHub, because the owner asked for both.
- An SBOM tool often lists more crates than the program holds. Here a filter removes them, and the macros that run only in the compiler too. A check compares the list with Cargo.
