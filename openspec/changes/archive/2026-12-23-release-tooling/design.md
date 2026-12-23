# Design

## Context

See `proposal.md` for the reason, and `explore.md` for the choices of the owner and the facts, which this file names as F1 to F32. Four of them shape the design:

- `dist` generates the workflow `release.yml` from its settings. The file belongs to `dist`, so nobody edits it by hand.
- `dist` starts from a tag or from the button, and not from both (F16).
- A failed job of the kind `plan-jobs` does not stop the publishing (F18). A failed job of the kind `global-artifacts-jobs` stops it.
- `openspec/specs/developer-workflow/spec.md` and `crates/mu-cli/tests/repo_config.rs` hold rules for each workflow, and the generated one breaks two of them (F29).

## Goals / Non-Goals

**Goals:**

- One set of settings decides the targets, the names and the checks of a release.
- A mistake stops the release before it is public, because a published final release cannot change.
- Stage 2 and stage 3 add settings and jobs, and change no name of this stage.

**Non-Goals:**

- A build that gives the same bytes two times.
- A second source for the version. `Cargo.toml` holds it, and Changie writes it.

## Decisions

### D1: The settings of dist

`dist-workspace.toml` in the root holds the settings of the release:

```toml
[workspace]
members = ["cargo:."]

[dist]
cargo-dist-version = "0.34.0"
ci = "github"
installers = []
targets = ["aarch64-apple-darwin", "x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl"]
unix-archive = ".tar.gz"
checksum = "sha256"
source-tarball = false
dispatch-releases = true
pr-run-mode = "skip"
github-build-setup = "../build-setup.yml"
global-artifacts-jobs = ["./release-verify"]
github-custom-job-permissions = { "release-verify" = { contents = "read", checks = "read" } }

[dist.github-custom-runners]
global = "ubuntu-24.04"
aarch64-apple-darwin = "seattle-macos"

[dist.github-custom-runners.x86_64-unknown-linux-musl]
runner = "ubuntu-24.04-arm"
host = "aarch64-unknown-linux-gnu"

[dist.github-custom-runners.aarch64-unknown-linux-musl]
runner = "ubuntu-24.04"
host = "x86_64-unknown-linux-gnu"

[dist.github-action-commits]
"actions/checkout" = "3d3c42e5aac5ba805825da76410c181273ba90b1" # v7.0.1
"actions/upload-artifact" = "cf430e030ddbb5b0abf93d22962f4752f3646cd9" # v7.0.2
"actions/download-artifact" = "9000827ccba6bdab643e8b6fd33ac0654aef8333" # v8.0.2
```

`crates/mu-cli/dist.toml` holds the name of the archives, and turns the release on for a crate with `publish = false` (F8):

```toml
[package]
name = "mu-portal"

[dist]
dist = true
```

`.cargo/config.toml` holds the profile that `dist` builds with (F10). It is the release profile with no change:

```toml
[profile.dist]
inherits = "release"
```

`dist init` writes the last two parts to `Cargo.toml` and to `crates/mu-cli/Cargo.toml`. The change `device-pairing` edits both files, so this change uses the other two places that Cargo and `dist` read. A build of the macOS archive with this layout works (F11).

GoReleaser and a workflow of the project were the alternatives. explore.md holds the comparison (P1), and the owner chose `dist`.

### D2: The generated workflow is an exception, and a check guards it

`mise run release:generate` runs `dist generate`, which writes `.github/workflows/release.yml`. `mise run lint:release` runs `dist generate --check`. If the file and the settings differ, it fails (F15). A step of `hk.pkl` calls the check, so CI runs it in the job `hooks`. Its globs are `dist-workspace.toml`, `crates/mu-cli/dist.toml`, `.github/build-setup.yml` and `.github/workflows/release.yml`.

The tests `ci_steps_are_tasks` and `ci_states_no_tool_release` skip `release.yml` by its name. Each other workflow of a release follows both rules. `.github/actionlint.yaml` holds an ignore list for `release.yml` alone, with two entries: the notes of shellcheck, and the path form `$/`. It also names the label `seattle-macos`, so actionlint still reports each other unknown label.

`mise.toml` pins `dist`, because the two tasks run it. The settings pin it too, because the generated workflow installs that release. A test compares the two, as `hk_pins_match` does for `hk`.

### D3: A static Linux binary is built on the other processor type

If the host and the target have different processor types, `dist` builds with `cargo-zigbuild`. On the same type, it calls plain Cargo, and the C++ parts of `mu` then need a C++ compiler for musl (F12). The setup of `dist` installs none. So the x86-64 binary is built on an arm64 machine, and the arm64 binary on an x86-64 machine. A build of the x86-64 archive in this way works, and its binary runs on Alpine.

`.github/build-setup.yml` holds one setup step before each build. It runs `jdx/mise-action` with `install_args: rust protoc zig cargo-zigbuild`. The macOS machine has no Rust of its own. So `mise.toml` pins these tools too, and the step of `dist` that installs `cargo-zigbuild` with no version finds one and does nothing. The file is not in `.github/workflows/`, because GitHub reads each file there as a workflow.

A build in a container image that has the compiler was the alternative. It adds an image to pin and to trust.

### D4: A small workflow starts dist

`.github/workflows/release-start.yml` has two triggers: a pushed tag `v*`, and a pull request that changes one of these paths: `dist-workspace.toml`, `crates/mu-cli/dist.toml`, `crates/mu-cli/build.rs`, `crates/mu-cli/build/**`, `.cargo/config.toml`, `.github/build-setup.yml`, `.github/workflows/release*.yml`, `rust-toolchain.toml` and `mise.toml`.

Its one job runs `mise run release:start` with these values, and with the permissions `actions: write`, `checks: read` and `contents: read`:

| Variable | For a tag | For a pull request |
|---|---|---|
| `RELEASE_TAG` | the tag | `dry-run` |
| `RELEASE_REF` | the tag | the branch |
| `RELEASE_COMMIT` | the commit of the tag | the head commit of the branch |

The task depends on `release:gate`, so a bad tag fails in seconds. Then it calls `gh workflow run release.yml --ref="$RELEASE_REF" -f tag="$RELEASE_TAG"`, takes the id of the run from the address that `gh` prints, and calls `gh run watch <id> --exit-status`. If `gh` prints no address, or the wait ends with a failure, the task fails. After the wait, it asks for the commit of the run with `gh run view <id> --json headSha`. If that is not `RELEASE_COMMIT`, it fails too, because GitHub starts a run on the name of a branch or a tag, and the name can move before that. After a failure of the start or the wait, it says that the release can still go out, because the run does not depend on the task. The name of a branch is text from the pull request, so it reaches the script only as a variable in quotes.

The job has the condition that the head repository of a pull request is this repository. A workflow can start another one with its own token (F17).

The setting `pr-run-mode = "upload"` of `dist` was the alternative. It builds three archives for each pull request, whatever it changes.

### D5: The gate

`mise run release:gate` reads `RELEASE_TAG`, `RELEASE_COMMIT` and `GITHUB_REPOSITORY`:

1. For `dry-run`, it exits with status 0.
2. If the tag does not have the form `v<major>.<minor>.<patch>`, with an optional `-` and a pre-release part, it fails.
3. It asks the remote for the tag with `git ls-remote`, which also gives the commit of a tag that is an object of its own. `git` also answers with a longer name that ends in the same way, so the task uses the exact name only. If the tag exists and names another commit than `RELEASE_COMMIT`, it fails. `gh release create` uses its target commit only for a new tag, so a release from the button would land on the old one.
4. For a tag with a pre-release part, it exits with status 0.
5. It asks GitHub to compare `main` with the commit. The answers `identical` and `behind` mean that the commit is on `main`. For each other answer, such as `ahead`, `diverged` or an empty one, it fails.
6. It asks for the newest check runs with the name `ci-ok` of the commit. If there is none, or one has another conclusion than `success`, it fails.

Each question is a command of its own, so a failed question ends the task. The task needs no clone with the history.

`dist` compares the tag with the version in `Cargo.toml` (F9), so the gate does not.

The ruleset `.github/rulesets/main.json` also names the check `ci-ok`. A test compares the two names, so a new name of the check cannot leave the gate behind.

The gate runs in `release:start` and in the workflow `release-verify.yml`. The second run covers the button. It comes after the runs of the binaries, so the time between the last look at the tag and the publishing is short. The workflow is not a job of the kind `plan-jobs`, because such a job does not stop the publishing. The publishing also counts a skipped job as a good one, so no job and no step of `release-verify.yml` has an `if` or a `continue-on-error`.

### D6: Each binary runs on its own platform

`.github/workflows/release-verify.yml` is a reusable workflow that `dist` calls after the builds. It has two jobs with read permissions only:

- `gate` runs `mise run release:gate` on `ubuntu-24.04`. Its tag is the tag of the start by hand, which is the only start of `release.yml`. If that tag is empty, the gate fails. It needs the job `run`, so it is the last check.
- `run` has one entry for each target, on `seattle-macos`, `ubuntu-24.04` and `ubuntu-24.04-arm`. It gets the artifact `artifacts-build-local-<target>` and runs `mise run release:verify`.

Both jobs turn off the install of the tools by mise, because the tasks need only the shell and `gh`. The checkout of `run` keeps no token, because that job runs the new binary.

The macOS machine belongs to the owner. In the first dry runs, GitHub had a free Mac for one of five jobs, and it cancels a job that waits 15 minutes. The jobs of CI use the same machine, and it gives each job a new virtual machine. The settings name its label, and not the variable `MACOS_RUNNER`, because `dist` puts the label into its plan. A test compares the label in the two files. If the machine is gone for a long time, a pull request puts a label of GitHub there.

The task reads `RELEASE_TARGET`, `RELEASE_COMMIT` and `RELEASE_VERSION`. The version comes from the plan that `dist` gives the workflow. The task does this:

1. It compares the checksum of the archive with the file beside it, and makes sure that this file names the archive.
2. It unpacks the archive into a new directory under `/tmp`, and compares the list of files with `mu`, `README.md`, `CHANGELOG.md` and `LICENSE`. Each one is a file with content, and no link. The path under `/tmp` is short, because a socket path has a limit of about 100 characters.
3. It reads `mu version --verbose`. The version is `RELEASE_VERSION` with no `v`, the commit is the start of `RELEASE_COMMIT`, the target is `RELEASE_TARGET`, the profile is `release` and the builder is `ci`. The script compares the whole value after `commit:`. A commit has 7 to 40 hexadecimal digits. A changed build prints `<commit> (dirty)` there, so it fails.
4. For a Linux target, it reads the program headers of the binary with `readelf`. A static binary has no header `INTERP`, so one is a failure. A failed `readelf` is a failure too, and so is one that shows no header `LOAD`.
5. It runs `mu server start`, `status` and `stop`. Each call has `--server unix://<directory>/s.sock` and a home directory in the new directory. The start has `--config` with an empty directory there. The server verbs do not read `MU_SOCKET`, so the option is what keeps them away from a server that runs on the machine. Each call starts with `env -i` and gets `HOME` and `PATH` only, because `MU_JOURNAL_FILE` and `XDG_DATA_HOME` win over the home directory. `mu server stop` also passes if no server answers, so the script reads its words. A trap stops the started server at each exit of the script. After a failure, it prints the log of the server before it removes the directory.

The static binary for arm64 passed step 5 in a container.

### D7: Test versions and immutable releases

A test version has a pre-release part, such as `-rc.1`. `dist` marks its release as a pre-release (F22). The branch gets the version with `changie batch v<version> --keep` and `changie merge`, so the notes stay unreleased (F21). The branch never merges, so `main` keeps its version, its notes and its changelog. The page gives the branch another name than the tag, because `gh workflow run` takes a branch or a tag by its short name.

The owner turns immutable releases off before the first test version, and on before the first final version. While the setting is off, the owner can delete a test release and its tag, and use the same version again. No code reads the setting.

`gh release create` makes a draft, uploads the files and then publishes (F3), so the workflow works with the setting on and off.

### D8: The pins that Renovate reads

`renovate.json` gets:

- a custom manager for the release of `dist` in `dist-workspace.toml`
- a custom manager for the commits and the releases of the actions in `dist-workspace.toml`
- the pattern of `.github/build-setup.yml` for the manager `github-actions`
- the path of `release.yml` in `ignorePaths`, because `dist` writes the commits there
- one group for `dist-workspace.toml`, `.github/build-setup.yml` and the pin of `dist` in `mise.toml`, so that a failed update of these files holds no other update back

Renovate cannot run `dist generate`. So the pull request of this group fails in `lint:release`, until somebody runs `mise run release:generate` on its branch. A failed check stops the automatic merge.

### D9: The documentation

- `docs/src/content/docs/contributing/changelog.md`: the part "Versions" gets the rule of the test versions. The part "Make a release" tells the steps of a dry run, a test version and a final version, what the gate refuses, and what the owner does with immutable releases. It says that no final version goes out until the builds are signed. A new part tells how to update the generated workflow.
- `docs/src/content/docs/decisions/releases.md` is new. It records `dist`, the three platforms, the static Linux binary with its limit for host names, the names of the files and the two starts, each with its reason.
- `README.md`, `SECURITY.md` and `docs/src/content/docs/index.md`: the sentence on the binaries says that the project publishes test versions only. In `SECURITY.md`, the rule stays that only `main` receives fixes until a final version is out.
- `docs/src/content/docs/contributing/build.md`: the row of the hook before a commit names the check of the release workflow. The change `device-pairing` adds a paragraph to another part of this page. If the two edits conflict, the change that merges second repairs it.

### D10: The speed of the static build

The memory allocator of musl can be slower than the one of glibc. Before the pull request, one measurement compares the two on the same Linux machine: a server with one world, whose game sends 200,000 lines. The measure is the processor time of the server until the journal holds each line. If the static build needs more than 1.25 times the time of a glibc 2.28 build of the same commit, the work stops, and the owner chooses between another allocator and glibc.

### What the later stages need

This stage gives them the names of the files, the path of the workflow and the place for more jobs.

- **Stage 2.** `dist` signs with `macos-sign = true`. The identifier comes from an `Info.plist` that the linker puts into the binary (F6). The notarization, the cosign signatures and one SBOM for each target are jobs of the project. The setting `github-attestations-phase = "host"` makes the attestations for a published release only. The plan of that stage decides how the secrets stay out of the Linux jobs and out of the dry runs of Renovate, because `dist` gives them to each build job and to the check of the binaries. It also decides whether the certificate goes to `seattle-macos`.
- **Stage 3.** The settings `installers = ["homebrew"]`, `tap` and `formula = "mu-portal"` make the formula. mise finds the files by the target in their names.

The owner supplies these, and nothing in this stage needs them:

| Stage | What | Exact name and form |
|---|---|---|
| 2 | The certificate Developer ID Application with its private key | Secret `CODESIGN_CERTIFICATE`, the `.p12` file in base64 |
| 2 | The password of that file | Secret `CODESIGN_CERTIFICATE_PASSWORD` |
| 2 | The name of the certificate | Secret `CODESIGN_IDENTITY` |
| 2 | The API key of App Store Connect for the notarization | Secret `MACOS_NOTARY_KEY`, the `.p8` file in base64 |
| 2 | The two ids of that key | Secrets `MACOS_NOTARY_KEY_ID` and `MACOS_NOTARY_ISSUER_ID` |
| 3 | A public repository for the formula | `mu-portal/homebrew-tap` |
| 3 | A token that can write the contents of that repository only | Secret `HOMEBREW_TAP_TOKEN` |

### What enforces each rule

| Rule | Enforced by |
|---|---|
| The settings, the pins, the triggers, the runners and the permissions of the jobs of the project | Tests in `crates/mu-cli/tests/repo_config.rs` |
| The generated workflow agrees with the settings | `lint:release`, in the hook before a commit and in CI |
| The scripts of the start, the gate and the check of a binary | Tests in `crates/mu-cli/tests/release_tasks.rs`, with stand-ins |
| The generated workflow works on GitHub | The dry run of the pull request |
| The publishing waits for the checks | Tests in `crates/mu-cli/tests/repo_config.rs`, on the settings and on the condition in the generated file |
| No final version before the signatures, a test version on a branch that never merges, and the state of immutable releases | The owner, by the page `contributing/changelog.md` |

### Facts about third-party tools

explore.md holds the facts that were checked, with their sources. These were not checked on GitHub, so task 3.4 proves them: the setup step with a part of the tools, the static build on the machines of GitHub, the build on the macOS machine, the event that a reusable workflow sees, and the address that `gh workflow run` prints with the token of a run. GitHub starts `release.yml` for the branch of a pull request, also before `main` has the file. Task 2.4 reads the documentation of Renovate before its rules are written.

### Telemetry

The change adds no entry point, exit point or seam of `mu`, so it needs no span and no metric.

## Risks / Trade-offs

- [A new release of `dist` generates another workflow] → The file is in the repository, so the pull request shows each changed line, and the dry run tests it.
- [The generated workflow gives `contents: write` to each job of `dist`] → The jobs of the project have read permissions. The start by hand and the tag need write access to the repository. A dry run also builds the branch of a pull request with that token, so only a branch of this repository starts one. A branch of Renovate is one too. So a new release of a build tool runs with that token before a person reads the update. The owner knows this and keeps it. The job of `release-start.yml` has `actions: write`, to start the workflow.
- [The macOS machine is off] → A release waits, and publishes nothing. The owner starts the machine, or a pull request names a machine of GitHub.
- [The gate comes from the commit that it checks] → It stops mistakes. It does not stop a person with write access, who can change it on a branch or make a release by hand.
- [`dist` writes the tag of the button into its scripts with no quotes] → Only a person with write access can press the button. The gate checks the form of a pushed tag before `release.yml` gets it.
- [A pull request that changes `mise.toml` waits for a dry run] → No machine costs money for a public repository, and `ci-ok` does not need the dry run.
- [A check of a final version fails because a later merge cancelled the CI run of the commit] → The gate names `ci-ok`. The owner runs CI again for the commit, and then the release.

## Migration Plan

1. The pull request merges. No release starts, because no tag is pushed.
2. The owner turns immutable releases off and makes the first test version by the page.
3. If the pipeline is wrong, a pull request reverts or corrects it. No user depends on a test version.

## Requirement map

| Requirement | Decision |
|---|---|
| A release holds one archive for each platform | D1, D3 |
| Each job of a release has a fixed machine | D1, D6 |
| The release workflow follows its settings | D2 |
| Each action of a release has a fixed commit | D1, D8 |
| A pushed tag starts a release | D4 |
| A button starts a release or a dry run | D1, D2 |
| A change of a release file starts a dry run | D4 |
| A final version comes from a checked commit of main | D5 |
| Each binary runs before a release is published | D6 |
| CI runs the tasks | D2 |

## Reuse

- The settings `dist-workspace.toml` (new), `crates/mu-cli/dist.toml` (new) and `.cargo/config.toml` (new) are files that `dist` and Cargo define.
- The setup step `.github/build-setup.yml` (new) uses the mise action as `.github/workflows/ci.yml` does.
- The workflow `.github/workflows/release.yml` (new) is the output of `dist`.
- The workflows `.github/workflows/release-start.yml` (new) and `.github/workflows/release-verify.yml` (new) follow the pattern of `.github/workflows/games.yml`: a list of paths, pinned actions and one task for each step.
- The ignore list `.github/actionlint.yaml` (new) is the settings file that actionlint defines.
- The tasks are scripts in `mise.toml`, as the task `build` is.
- The tests in `crates/mu-cli/tests/release_tasks.rs` (new) use `StandIns` and `task_script` of `crates/mu-cli/tests/support/mod.rs`, as `crates/mu-cli/tests/build_task.rs` does.
- The tests of the settings and the workflows go into `crates/mu-cli/tests/repo_config.rs`. They use its readers `commands_of`, `hook_block`, `managers_of`, `is_commit` and `required_contexts`. A file of their own would need a second copy of these readers. Each test reads the real files only.
- The page `docs/src/content/docs/decisions/releases.md` (new) follows `docs/src/content/docs/decisions/code-signature.md`.

## Invariants

- I1: A failed or missing answer of GitHub never lets a final version through. Enforced: `mise.toml`. Test: `gate_fails_with_no_answer`.
- I2: The check of a binary never reaches a server or a journal outside its temporary directory. Enforced: `mise.toml`. Test: `verify_names_its_own_server`.
- I3: A failed or skipped check never lets a release out. The settings use no job of the kind `plan-jobs`, and no job or step of the check has an `if` or a `continue-on-error`. The generated workflow also publishes after a skipped check, and it skips the check only if it has nothing to build. The settings always name three targets. Enforced: `dist-workspace.toml` and `.github/workflows/release-verify.yml`. Test: `the_publishing_waits_for_the_checks`.
- I4: A pull request never gives another tag than `dry-run`. Enforced: `.github/workflows/release-start.yml`. Test: `a_pull_request_is_a_dry_run`.

## Not covered

- Two runs for one tag at the same time. `gh` refuses a second published release with the same tag, and only the owner starts a release.
- A tag that moves between the last gate and the publishing. `dist` writes the publishing job, and it does not look at the tag again. The old run would then publish its archives under the new tag. Only the owner can move a tag of a test version, and the page tells the owner to cancel an older run first.
- A Linux system on another processor type, a Mac with an Intel processor, and Windows. They have no binary.
- A host name that needs a plug-in of the system on Linux. The new decision page states the limit.
- A proof of the whole path from the tag to the published release before the merge. The dry run stops before the publishing, and the first test version proves the rest.
- The code of a test version. No check of the project runs on its branch, unless the owner opens a pull request for it.
