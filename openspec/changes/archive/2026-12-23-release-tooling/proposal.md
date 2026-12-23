# Proposal

## Why

Issue #19 tracks this work. The project has a changelog, a version policy and a tag, but it publishes no binary. Only a person with the Rust tools can use `mu`.

The work has three stages, and each one is a change of its own. This change is the first stage: a tag builds an archive for each platform and publishes them as a GitHub release. The later stages are the signatures and the SBOM (#257, #421), and the install with Homebrew and mise. #19 stays open until the last stage merges.

## What Changes

- The tool `dist` builds `mu` for macOS on Apple silicon, for Linux on x86-64 and for Linux on arm64. It packs one archive for each and publishes them, with checksums and the notes of the version, as a GitHub release.
- A pushed tag `v<version>` starts a release. The button "Run workflow" of GitHub Actions starts one too, or a dry run that publishes nothing.
- A pull request that changes a release file starts a dry run.
- A final version is refused, unless its commit is on `main` and its check `ci-ok` passed. A tag that exists on another commit is refused too.
- Before a release is published, the workflow runs each binary on its own platform.
- The version policy gets a rule for test versions, such as `v0.2.0-rc.1`. A test version lives on a branch that never merges.
- The Contributing page of the changelog tells how to make a dry run, a test version and a final version, and how to update the generated workflow. A new decision page records the choice of the tool and of the platforms.

Not in this change:

- A signature of any kind, the notarization by Apple, the SBOM, the attestations and the license texts of the crates. Stage 2 adds them, and no final version goes out before it.
- A Homebrew tap and the test of the install with mise. Stage 3 adds them.
- A binary for Windows (#655) or for a Mac with an Intel processor.
- Container images (#780).
- A release on crates.io. Each crate keeps `publish = false`, so the two `publish` rules of the boundary test stay as they are.
- The fix of the dirty mark (#540). A release build starts from a new checkout, so the bug cannot reach it. The check of the binary refuses a build with that mark in any case.

## Capabilities

### New Capabilities

- `release`: how a version becomes archives in a GitHub release, what starts it, and what stops it.

### Modified Capabilities

- `developer-workflow`: the rules on the steps and the tool releases of a workflow get one exception, for the workflow that `dist` generates.

## Impact

- New files: `dist-workspace.toml`, `crates/mu-cli/dist.toml`, `.cargo/config.toml`, `.github/build-setup.yml`, `.github/actionlint.yaml`, the workflows `release.yml`, `release-start.yml` and `release-verify.yml`, the test file `release_tasks.rs` of `mu-cli`, and the page `decisions/releases.md`.
- Edited files: `mise.toml`, `hk.pkl`, `renovate.json`, `crates/mu-cli/tests/repo_config.rs`, `contributing/changelog.md`, `contributing/build.md`, `index.md` of the documentation, `README.md`, `SECURITY.md`.
- No Rust code of `mu` changes. No crate enters the workspace.
- New tools in `mise.toml`: `dist`, `zig` and `cargo-zigbuild`.
- The change `device-pairing` is in progress. Both changes edit one file, `contributing/build.md`, in different parts. This change leaves `Cargo.toml` and `crates/mu-cli/Cargo.toml` alone, and design.md says what replaces each edit.

## Choices the owner will notice

- The release files have the names `mu-portal-aarch64-apple-darwin.tar.gz`, `mu-portal-x86_64-unknown-linux-musl.tar.gz` and `mu-portal-aarch64-unknown-linux-musl.tar.gz`. The program inside is `mu`.
- Each archive holds `mu`, `README.md`, `CHANGELOG.md` and `LICENSE`. There is no install script and no source archive, because GitHub adds one.
- The macOS binary needs macOS 11 or later. The Linux binaries are static, so they run on each distribution.
- A static binary finds a host name with the DNS only. A name that needs a plug-in of the system, such as a `.local` name, can fail on Linux.
- A test version on macOS is not signed. macOS warns about it, and it cannot read the passwords that a signed `mu` stored.
- A test version comes from a branch, and nothing asks for a review of that branch. The release has the mark "Pre-release".
- A pushed tag starts two workflows. "Start a release" checks the tag, starts "Release" and waits for it.
- The button accepts a branch and a tag name. Its default is a dry run.
- A final version is refused while `ci-ok` still runs. The owner then runs the workflow again after the check passed.
- The macOS binary is built and checked on the macOS machine of the owner, `seattle-macos`. Each job gets a new virtual machine there. Each other job runs on the machines of GitHub. If that machine is off, a release waits.
- A pull request of Renovate that updates a tool in `mise.toml` starts a dry run by itself. That run uses the new tool with a token that can write to the repository, before a person reads the update.
- When Renovate updates `dist` or an action of the release, the pull request fails until a person or an agent runs `mise run release:generate` on its branch.
- `mise install` gets three more tools.
- The owner turns immutable releases off for the test versions, and on again before the first final version. No file of the repository holds that setting.
- Untested until the first dry run on GitHub: the setup steps of each build.

## Where this differs from the convention of the field

- Most projects that use `dist` start it from a tag alone. Here `dist` has the button, and a small workflow of the project starts it for a tag, so both ways work.
- Most projects make a test version on the main branch.
- Most Rust programs publish a glibc binary for Linux too. This project publishes the static one only.
