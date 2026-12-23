---
name: release-tooling
mode: full
status: adopted
recall: done
---
# Exploration: release-tooling

## Problem

Question: How does a tag of this repository become a signed and published `mu` binary that a user installs with Homebrew or mise?

Why: The project has a changelog, a version policy and a tag, but no GitHub release and no binary. A user must build `mu` from the source. The install page of the site (#258) waits on this work.

If nothing is done: Only a person with the Rust tools can use `mu`, and nobody can check where a binary came from.

- K1: A released macOS build has the identifier `io.github.mu-portal.mu-portal`, a Developer ID Application certificate and the hardened runtime, as the page `decisions/code-signature.md` states. Without them it cannot read the Keychain items of a local build.
- K2: The operator chose the methods before this exploration: Developer ID signing and notarization, a cosign signature of each release asset, and a signed SBOM (#257, #421).
- K3: Windows is not in scope (#655).
- K4: The change `device-pairing` is in progress. The two changes do not edit the same files.
- K5: The agent makes no tag, release, repository, secret or variable. The operator does.

## Parts

- Stage 1, the change `release-tooling`: the build for each target, the checks, the notes, the archives and the GitHub release. The test versions belong to it.
- Stage 2, signing and SBOM (#257, #421): Developer ID, notarization, cosign, the SBOM, the attestations and the license texts.
- Stage 3, distribution: the Homebrew tap and the install with mise.

## Facts

<!-- F1, F2. The source is a path, a command or a link -->

| id | fact | source |
|---|---|---|
| F1 | The only tag is `v0.1.0`. The repository has no GitHub release. `Cargo.toml` holds 0.2.0. | `git tag -l`, `gh release list`, `Cargo.toml` |
| F2 | Immutable releases are on for the repository. After a release is published, nobody can change its assets or use its tag name again. A draft can change. | `gh api repos/mu-portal/mu-portal/immutable-releases`, https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases |
| F3 | `gh release create` with files makes a draft, uploads each file and then publishes. This is the order that immutable releases need. | https://github.com/cli/cli/blob/trunk/pkg/cmd/release/create/create.go |
| F4 | release-plz builds no binaries, and its documentation says so. | https://github.com/release-plz/release-plz/blob/main/website/docs/extra/releasing-binaries.md |
| F5 | dist signs with `codesign`. It reads `CODESIGN_CERTIFICATE` (the .p12 file in base64), `CODESIGN_CERTIFICATE_PASSWORD`, `CODESIGN_IDENTITY` and `CODESIGN_OPTIONS`. It gives `codesign` no identifier and no timestamp option, and it has no notarization. dist issue 120 asks for Sigstore signatures and is open. | `cargo-dist/src/sign/macos.rs` of axodotdev/cargo-dist |
| F6 | `codesign` takes the identifier from an `Info.plist` that the linker put into the binary. An ad-hoc signature of a test program got `io.github.mu-portal.mu-portal` in this way, with the hardened runtime. | A scratch test: `rustc -C link-arg=-Wl,-sectcreate,__TEXT,__info_plist,<file>`, then `codesign --sign -` |
| F7 | GoReleaser signs a macOS binary with quill. The identifier is the file name, and GoReleaser has no setting that changes it. The import of finished binaries is a feature of the paid version. | `internal/pipe/notary/macos.go` of goreleaser/goreleaser, https://github.com/goreleaser/goreleaser/blob/main/www/content/customization/builds/builders/prebuilt.md |
| F8 | dist leaves out a crate with `publish = false`, unless its settings say `dist = true`. A file `dist.toml` beside the crate can hold this setting and the name of the archives. So this work edits neither the `publish` rules nor `crates/mu-cli/Cargo.toml`. | `dist plan` on a scratch copy |
| F9 | dist refuses a tag that differs from the version in `Cargo.toml`. | `dist plan --tag v9.9.9` on a scratch copy |
| F10 | dist builds with the Cargo profile `dist`. The profile can be in `.cargo/config.toml`, so `Cargo.toml` needs no edit. | `dist build` on a scratch clone |
| F11 | With the planned files, dist built the archive `mu-portal-aarch64-apple-darwin.tar.gz`. Its `mu version` names the commit, `by: ci` and the target. | `dist build --target aarch64-apple-darwin` on a scratch clone |
| F12 | dist built the static archive for x86-64 on an arm64 Linux host in 5 minutes or less, with `cargo-zigbuild`. The binary runs on Alpine. For a host of the same processor type, dist uses plain Cargo, which needs a C++ compiler for musl. | `dist build --target x86_64-unknown-linux-musl` in a container, `cargo-dist/src/tasks.rs` |
| F13 | The static binary for arm64 runs on AlmaLinux 8, Debian 11 and Alpine 3. The glibc 2.28 binary runs on the first two, and not on Alpine. | `docker run <image> mu version` |
| F14 | actionlint reports errors in the workflow that dist generates. With an ignore list for that one file, it passes. | `actionlint` on the generated file |
| F15 | If the generated workflow differs from the settings, `dist generate --check` fails. | A changed copy of the file |
| F16 | dist starts from a pushed tag or from the button of GitHub Actions, and not from both. With the button, the tag `dry-run` builds each target and publishes nothing. | The generated workflow, with and without `dispatch-releases` |
| F17 | A workflow can start another workflow with `workflow_dispatch` and its own token. | https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/trigger-a-workflow |
| F18 | In the generated workflow, a failed job of the kind `plan-jobs` skips the builds, and the publishing job counts a skipped build as good. A failed job of the kind `global-artifacts-jobs` stops the publishing job. | The conditions of the generated workflow |
| F19 | The setting `github-custom-job-permissions` gives a job of the project its own permissions. The setting `github-build-setup` adds steps before each build. | The generated workflow |
| F20 | The SBOM step of dist runs once on a Linux runner, and names no target. | The generated workflow |
| F21 | `changie batch v0.2.0-rc.1 --keep` and `changie merge` write 0.2.0-rc.1 to `Cargo.toml` and keep each note. | A test in a scratch copy |
| F22 | dist takes the notes of a release from the entry of the version in `CHANGELOG.md`, and marks a version such as 0.2.0-rc.1 as a pre-release. | `dist plan` on a scratch copy |
| F23 | If a source file changes between two builds in one tree, the dirty mark (#540) can be wrong. A release build starts from a new checkout with no cache of an older build, so the build script runs with the final tree. | `crates/mu-cli/build.rs`, issue 540, the generated workflow |
| F24 | mise removed the `ubi:` backend. The `github:` backend finds the asset by its name. If the asset has a GitHub attestation, the backend checks it by default. | https://github.com/jdx/mise/blob/main/release-notes/2026.11.15.md, https://github.com/jdx/mise/blob/main/docs/dev-tools/backends/github.md |
| F25 | Homebrew lists each Intel Mac as unsupported (Tier 3) since September 2026, and removes Intel in or after September 2027. | https://github.com/homebrew/brew/blob/main/docs/Support-Tiers.md |
| F26 | dist writes a Homebrew formula with the name of a setting and pushes it to a tap with the secret `HOMEBREW_TAP_TOKEN`. Its template has no line for a conflict with the formula `mu`. | `cargo-dist/templates/installer/homebrew.rb.j2`, the generated workflow |
| F27 | cargo-cyclonedx gives a license for each crate, but for the macOS binary it lists 94 crates that `cargo tree` does not list. syft reads all 733 entries of `Cargo.lock` and gives no license. | Both tools on a scratch copy |
| F28 | `actions/attest` takes an SBOM in the format SPDX or CycloneDX. The older action `actions/attest-sbom` is being deprecated. | https://github.com/actions/attest, https://github.com/actions/attest-sbom |
| F29 | The spec `developer-workflow` says that each `run` step of each workflow is one `mise` task, and that no workflow states the release of a tool. The file `crates/mu-cli/tests/repo_config.rs` tests both rules for each workflow. The generated workflow breaks both. | `openspec/specs/developer-workflow/spec.md`, `crates/mu-cli/tests/repo_config.rs` |
| F30 | `device-pairing` edits `Cargo.toml`, `Cargo.lock`, `deny.toml`, `crates/mu-cli/Cargo.toml`, `crates/mu-cli/tests/workspace_boundary.rs` and `contributing/build.md`. It edits neither `mise.toml`, `renovate.json`, `hk.pkl`, `repo_config.rs` nor `contributing/changelog.md`. | `git diff --name-only origin/main...HEAD` in its worktree |
| F31 | uv and atuin release with dist. ripgrep, bat, jj and starship release with a workflow of their own. | The workflows of these repositories |
| F32 | dist is Apache-2.0. Its last release is of 2026-11-02, and its last commit is two days old. One person made most of the newest 100 commits that no bot made. | `gh api repos/axodotdev/cargo-dist` |

## Assumptions

<!-- A1, A2. The status is open, tested, accepted or broken. The memory is the id of the engram record, or none: <reason> -->

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The static Linux build is fast enough with the memory allocator of musl. | `mu` needs another allocator on Linux, or the Linux files change to glibc. | accepted | The operator chose the static build, and the question said that the plan measures the speed before the first release. | none: a task of the change measures it |
| A2 | dist stays maintained. | The project replaces dist. The generated workflow shows each step, so its own workflow can take over. | accepted | F32. The operator chose dist, and the question named this cost. | none: no choice that is hard to undo depends on it |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | How many OpenSpec changes? | Three, one for each stage. This exploration covers all three, and only the first one is planned now. No final release goes out before the stage of the signatures. | operator | no | yes | yes |
| C2 | Do container images stay in this work? | No. They move to a later issue. | operator | no | yes | yes |
| C3 | Which tool builds and publishes? | dist. | operator | no | yes | yes |
| C4 | Which platforms get a binary? | macOS on Apple silicon, Linux on x86-64 and Linux on arm64. The Linux binaries are static (musl). | operator | no | yes | yes |
| C5 | What name do the release files get? | `mu-portal-<target>`, for example `mu-portal-aarch64-apple-darwin.tar.gz`. The program inside stays `mu`. | operator | yes | yes | yes |
| C6 | What starts a release? | A pushed tag and the button of GitHub Actions both do. The operator answered "1 and 2?", and the agent took it as both. | operator | no | yes | yes |
| C7 | How is the pipeline tested before the end of Phase 2? | With a dry run and with test versions such as v0.2.0-rc.1. The operator turns immutable releases off for the tests, and on again before the first final version. | operator | no | yes | yes |
| C8 | Where does a test version live? | On a branch that never merges. Only a final version must come from `main`. | operator | no | yes | yes |
| C9 | Which format has the SBOM, and what links it to the binary? | CycloneDX, and a GitHub attestation. The cosign signature of each file stays (K2). | operator | no | yes | yes |
| C10 | When do the archives get the license texts of the crates? | In stage 2, with the SBOM. | operator | no | yes | yes |
| C11 | When is a final version refused? | If its commit is not on `main`, or its check `ci-ok` did not pass. | agent | no | yes | yes |
| C12 | What proves a binary before it is published? | The workflow runs each binary on its own platform. It checks the version and the commit, and starts and stops a server. | agent | no | yes | yes |
| C13 | Which pull request starts a dry run? | One that changes a release file. No other pull request starts a job of the release. | agent | no | yes | yes |
| C14 | On which machines do the release builds run? | The macOS binary is built and checked on `seattle-macos`, the runner of the operator. Each other job runs on those of GitHub. The first plan used GitHub for all, and GitHub had a free Mac for one of five jobs. | operator | no | yes | yes |
| C15 | What is in a release? | One `.tar.gz` for each target with `mu`, the README, the changelog and the license, and the checksums. No install script and no archive of the source, because GitHub gives one. | agent | no | yes | yes |
| C16 | Are the test versions signed? | Not before stage 2. So macOS warns about them, and they cannot read the saved passwords. | agent | no | yes | yes |
| C17 | How does the generated workflow get an update? | Renovate updates the settings. A person or an agent then runs one task that generates the workflow again. | agent | no | yes | yes |

## Options

<!-- Two rows or more for each choice with hard: yes. One of them does not take for granted what the others do. depends on holds assumption ids, or none -->

| choice | option | depends on | source |
|---|---|---|---|
| C5 | `mu-portal-<target>`: the name of the repository and of the planned Homebrew formula. | none | F8, F11 |
| C5 | `mu-cli-<target>`: the default of dist, from the name of the crate. A new name of the crate then changes each link. | none | F8 |

## Stored names

<!-- N1, N2. Each thing whose name or key is stored, and what happens for each event. "not supported: <reason>" is an answer -->

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The name of a release file, in links, in the Homebrew formula and in the settings of mise | Old releases keep the old name. A pinned link to an old version still works. The formula and mise follow the newest release. | not supported: a file stays in its release | A copy on another host has the same checksum | not supported: each target has one file | With immutable releases on, a published file cannot be made again. A fix is a new version. |
| N2 | The tag `v<version>` | not supported: the tag is the version | After a final release, GitHub refuses it. A test version can move while immutable releases are off. | not supported: one tag has one release | not supported: a release has one tag | A test version can use its tag again while immutable releases are off. The tag of an immutable release can never be used again. |
| N3 | The path `.github/workflows/release.yml`, which each cosign signature and each attestation of stage 2 names | The command that checks a signature names the path. After a new name, older releases need the older command. dist fixes this name. | The same as a new name. The new name of the repository or of the organization also changes it. | not supported: one repository releases mu | not supported: the project has one release workflow | The same path gives the same identity |

## Prior art

<!-- P1, P2. The verdict is adopt, wrap, borrow, build or not-searched. A source is an https link that was opened -->

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | Build the binaries of a Rust program for several targets and publish them as a GitHub release | adopt | release tools for Rust binaries, their support of signing, SBOM and Homebrew, and the tools of well-known Rust programs | https://github.com/axodotdev/cargo-dist, https://github.com/release-plz/release-plz, https://github.com/goreleaser/goreleaser, https://github.com/taiki-e/upload-rust-binary-action | dist is Apache-2.0, is made for Rust and gives the archives, the checksums, the notes, the pre-releases and the Homebrew formula. release-plz builds no binaries. GoReleaser needs its paid version and cannot set the signing identifier. The action of taiki-e leaves the release, the notes and the formula to the project. |
| P2 | Start one workflow from a tag and from a button | borrow | start a workflow from another workflow with the token of the run | https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/trigger-a-workflow | dist has one start only. GitHub documents the start of a workflow with the token of the run, so a small workflow is enough. |

## Walkthrough

1. A test version: the operator makes a branch from `main`, and runs `changie batch v0.2.0-rc.1 --keep`, `changie merge` and `cargo update --workspace`. The operator commits, tags the commit `v0.2.0-rc.1` and pushes the branch and the tag.
2. The workflow "Start a release" shows in the Actions tab. It checks the tag in seconds, starts the workflow "Release" and waits for it.
3. "Release" builds three archives. It then runs each binary on its own platform.
4. The page Releases shows `v0.2.0-rc.1` with the mark "Pre-release", the entry of the changelog, a table of the downloads, three archives and their checksums.
5. The operator downloads an archive, unpacks it and runs `mu version`. It shows `mu 0.2.0-rc.1` with the commit of the tag. On macOS, the system warns about the unsigned program.
6. Something is wrong. The operator deletes the release and the tag, corrects the branch and pushes the tag again.
7. The button: the operator opens "Release" in the Actions tab, and "Run workflow" asks for a tag. The default `dry-run` builds and checks each binary and publishes nothing. With `v0.2.0-rc.1` and the branch, it makes the tag and the release.
8. A final version later: the operator merges the pull request `chore(release): v0.2.0`, waits for its check, and pushes the tag `v0.2.0`. If the commit is not on `main` or its check did not pass, "Start a release" fails and names the reason.
9. A pull request that changes a release file shows the check "Start a release", which waits for a dry run.

## Risks

<!-- R1, R2. The outcome is tested, designed-out or accepted -->

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A failed check of our own is counted as skipped, and dist publishes anyway. | designed-out | F18. The checks are a job of the kind `global-artifacts-jobs`, and the project uses no job of the kind `plan-jobs`. |
| R2 | The setup of the build for static Linux does not work on the machines of GitHub. | designed-out | F12 shows the build on the same kind of host. The dry run of the pull request proves it on GitHub before the merge. |
| R3 | A static binary on Linux finds a host name by the DNS only, and not by the plug-ins of the system, such as the one for `.local` names. | accepted | The operator chose the static build. The new decision page states the limit. |
| R4 | A broken final release cannot be repaired. | accepted | C7. The fix is a new patch version. C12 finds the most likely faults before the publishing. |
| R5 | An update of dist changes the generated workflow in a harmful way. | designed-out | F15. The generated file is in the repository, so the pull request shows each changed line. |
| R6 | A test version from a branch holds code that nobody reviewed. | accepted | C8. Only a person with write access can push a tag or press the button, and the release has the mark "Pre-release". |
| R7 | In stage 2, the signing secrets also reach the Linux build jobs of dist. | accepted | The question about the tool named this cost, and the operator chose dist. The plan of stage 2 decides how to limit it. |

## Attack

<!-- The session attacks its own record. looked at names the rows and files that you read for the check. found is none, or ids of ## Objections -->

| check | looked at | found |
|---|---|---|
| premise | C3 to C8, N1 to N3, F16, F18. Both names of C5 are free of the crate name only with the file of F8. | O1 |
| old-data | F1, N2. The tag `v0.1.0` has no release, and no trigger starts one for an old tag. No stored data of `mu` changes. | none |
| evidence | F11 and F12 test the build with the planned files. C1 to C10 against the four rounds of questions. The answer to C6 was a question, and its row says so. | none |
| cells | C3, C4, N3. A change of the tool can keep the name of the workflow. A change of the C library changes the name of the Linux files, and the formula and mise follow. | none |
| undecided | Walkthrough steps 1 to 9. Step 7 makes a tag from the button, and step 8 names the check for a pushed tag only. | O2 |
| unasked | C10, C12, C13. The license texts are new, and the operator placed them in stage 2. | none |
| prior-art | P1 and P2 against F3 to F8, F16 and F17. | none |
| contradiction | C6 against F16, C1 against C7. A test version is no final release, so C7 agrees with C1. | none |

## Objections

<!-- O1, O2. What the attack found. A point that a builder can settle alone is no objection. against is a row id. The answer is fixed, refuted or accepted. shown is yes or no -->

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C6 | dist has one start only, so a builder who turns on the tag start loses the button and the dry run. | fixed | F16 and F17. dist uses the button, and a small workflow starts it for a tag. | yes |
| O2 | C11 | A final version from the button could skip the checks of the tag. | fixed | The same check runs again in the release workflow before the publishing, for both starts. | no |

## Not yet specified

- For stage 2: the operator adds these Actions secrets, and never writes a value in the chat. `CODESIGN_CERTIFICATE` is the Developer ID Application certificate with its key, as a .p12 file in base64. `CODESIGN_CERTIFICATE_PASSWORD` is the password of that file. `CODESIGN_IDENTITY` is the name of the certificate. `MACOS_NOTARY_KEY` is the App Store Connect API key, the .p8 file in base64. `MACOS_NOTARY_KEY_ID` and `MACOS_NOTARY_ISSUER_ID` are its two ids.
- For stage 2: whether the default of `codesign` adds the secure timestamp, how the identifier gets into the binary (F6), how the secrets stay out of the Linux jobs (R7), and which tool lists exactly the crates of each binary (F27).
- For stage 3: the operator makes the public repository `mu-portal/homebrew-tap`, and adds the Actions secret `HOMEBREW_TAP_TOKEN`, a token that can write the contents of that repository only.
- For stage 3: the conflict of the formula `mu-portal` with the formula `mu` (F26), and a test that mise picks the static file on a Linux system with glibc.
