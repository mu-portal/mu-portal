# Design

## Context

See proposal.md, part Why. `crates/mu-cli/src/build_info.rs` builds the version line from `env!("CARGO_PKG_VERSION")`. `changie next auto` fails with no unreleased note: `no unreleased changes found for automatic bumping`. explore.md holds the choices of the owner and the tests behind them.

## Goals / Non-Goals

**Goals:** the number comes from `changie next`, a release shows its plain version, and the job `rust` can run the build.

**Non-Goals:** see proposal.md, part Not in this change.

## Decisions

### D1: The entry is in the `env` of the task `build`

mise evaluates the `env` of a task only when that task runs. Tested with mise 2026.12.23: with a bad note, `mise run` of another task passed. So no other command needs Changie, and no release job sets the variable. Of the CI jobs, only `rust` runs the task, and D6 gives it the files of Changie. An `[env]` entry was the other choice. mise evaluates it for each command, so about ten CI jobs that install few tools or none would need Changie, among them the signing job. It also needs a watched path to stay current in a shell. A computation in the `run` script of the task was the other choice. A test of it with a stand-in for `changie` would only read the command back, and the `env` stops the task before `cargo` runs. A build script that computes the number would copy the rule of Changie. direnv with mise is unsupported by mise.

### D2: The command asks only whether a note exists

If `.changes/unreleased/` holds a `.yaml` file, hidden or not, the command runs `changie next auto --prerelease dev`. Otherwise it runs `changie next patch --prerelease dev`. A failure of either stops the task. A fallback from `auto` to `patch` on each failure was the other choice, and it hides a bad note. A match on the error text of Changie would break with a new release of Changie. The shell removes the `v`.

### D3: One function gives the version of the build

`build_info` gets a private function that takes the value as `Option<&str>` and returns it, or `env!("CARGO_PKG_VERSION")` with no value or an empty one. It uses the helper `recorded`, and the unit tests pass it each case. A public function gives it `option_env!("MU_VERSION")`. The version line and the verbose text call the public function. The test of the built binary calls it too, so the test passes with and without the variable. Cargo builds `mu-cli` again when the variable changes, which a probe crate showed, so `build.rs` needs no change.

### D4: `lint:changes` checks no version

The owner removed the check. `changie merge` writes the version, and `dist` refuses a tag that differs from `Cargo.toml`. The rule that only a release commit changes the version is enforced by review alone.

### D5: The four points of the issue

1. A shell keeps no old value, because the task computes it at each run.
2. A build with no `mise run build` shows the version of `Cargo.toml`. The owner says that this is enough, and the build page states it.
3. A release commit still changes `Cargo.toml`, from the last version to the new one. `scripts/rust_systems.py` counts that file, so CI runs macOS.
4. The test of the version line takes its expected value from the function of D3.

Enforcement: a unit test holds the choice of D3. The task of D2 depends on Changie and mise, so review alone enforces its scenarios, with one run by hand in the pull request.

### D6: The job `rust` checks out the whole repository

The build needs `.changie.yaml` and `.changes/`, which the filtered checkout left out. An empty `MU_VERSION` where Changie has no settings was one other choice, and it hides a failure. Two lines that add those files back were the other, and they keep a second list that breaks when a step needs another file. The skip decision of the job `affected` stays.

### D7: Only `ci.yml` names the skipped paths

The filter `rust` holds the paths, and the spec names the filter. The filter keeps the files of Changie, although the build of the job reads them. Without them there, each pull request with only change notes would run the Rust jobs. A setting that breaks only `changie next` shows at the next build, and no release depends on it. Accepted by the owner. The test `test_one_path_list_decides_the_skip` compares the two lists, so it goes with the second list. The page `contributing/build` points to `ci.yml`.

## Risks / Trade-offs

- [A release shows `-dev`] → Only `build` sets the variable, and `release:verify` compares `mu version --verbose` with the tag.
- [A wrong hand edit of `Cargo.toml` reaches `main`] → `dist` refuses the tag. Accepted by the owner.
- [A Rust test reads a file under a skipped path] → The page `contributing/build` keeps the rule, and a review agent of Entire flags such a test. Accepted by the owner.

## Requirement map

| Requirement | Decision |
|---|---|
| Cargo.toml holds the released version | D4 |
| A release commit gets the Rust check on both systems | D5 |
| The version of a build | D3 |
| Version output | D3 |
| Verbose version output | D3 |
| The build task gives the development version | D1, D2 |
| CI skips the Rust job for a change of only skipped paths | D6, D7 |

## Reuse

- The version function follows the helper `recorded` in `crates/mu-cli/src/build_info.rs`.
- The entry follows the `env` of the task `lint:specs` in `mise.toml`, with the `exec` function of mise.

## Invariants

- I1: With no `MU_VERSION`, or an empty one, the version is the version of `Cargo.toml`. Enforced: `crates/mu-cli/src/build_info.rs`. Test: `version_without_a_value`.
- I2: The version line, the flag and the verbose text show the same version. Enforced: `crates/mu-cli/src/build_info.rs`. Test: `version_flag_matches_verb` for the flag. None for the verbose text: a test run sets no `MU_VERSION`, so it cannot tell the two versions apart. `release:verify` compares that text with the tag of each release.
- I3: Only the task `build` sets `MU_VERSION`. Enforced: `mise.toml`. Test: none: a test would read the setting back, and `release:verify` stops a release with another version.

## Not covered

- A shell that exports `MU_VERSION` by hand: a `cargo` command in it takes that value, by design of D3.
- A note whose name does not end in `.yaml`: Changie does not read it, and `lint:changes` refuses it.
- The branch of a test version: a `mise run build` there shows a number after the test version. No rule asks for one.
