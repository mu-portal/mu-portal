# Design

## Context

See proposal.md, part Why. `crates/mu-cli/src/build_info.rs` builds the version line from `env!("CARGO_PKG_VERSION")`. `changie next auto` fails with no unreleased note: `no unreleased changes found for automatic bumping`. explore.md holds the choices of the owner and the tests behind them.

## Goals / Non-Goals

**Goals:** the number comes from `changie next`, and a release shows its plain version.

**Non-Goals:** see proposal.md, part Not in this change.

## Decisions

### D1: The entry is in the `env` of the task `build`

mise evaluates the `env` of a task only when that task runs. Tested with mise 2026.12.23: with a bad note, `mise run` of another task passed. So no other command or CI job needs Changie, and no release job sets the variable. An `[env]` entry was the other choice. mise evaluates it for each command, so about ten CI jobs that install few tools or none would need Changie, among them the signing job. It also needs a watched path to stay current in a shell. A build script that computes the number would copy the rule of Changie. direnv with mise is unsupported by mise.

### D2: The command asks only whether a note exists

If `.changes/unreleased/` holds a `.yaml` file, hidden or not, the command runs `changie next auto --prerelease dev`. Otherwise it runs `changie next patch --prerelease dev`. A failure of either stops the task. A fallback from `auto` to `patch` on each failure was the other choice, and it hides a bad note. A match on the error text of Changie would break with a new release of Changie. The shell removes the `v`.

### D3: One function gives the version of the build

`build_info` gets a public function that returns the value of `option_env!("MU_VERSION")`, or `env!("CARGO_PKG_VERSION")` with no value or an empty one. It uses the helper `recorded`. The version line and the verbose text call it. The test of the built binary calls it too, so the test passes with and without the variable. Cargo builds `mu-cli` again when the variable changes, which a probe crate showed, so `build.rs` needs no change.

### D4: `lint:changes` checks no version

The owner removed the check. `changie merge` writes the version, and `dist` refuses a tag that differs from `Cargo.toml`. The rule that only a release commit changes the version is enforced by review alone.

### D5: The four points of the issue

1. A shell keeps no old value, because the task computes it at each run.
2. A build with no `mise run build` shows the version of `Cargo.toml`. The owner says that this is enough, and the build page states it.
3. A release commit still changes `Cargo.toml`, from the last version to the new one. `scripts/rust_systems.py` counts that file, so CI runs macOS.
4. The test of the version line takes its expected value from the function of D3.

Enforcement: a unit test holds the choice of D3. The task of D2 depends on Changie and mise, so review alone enforces its scenarios, with one run by hand in the pull request.

## Risks / Trade-offs

- [A release shows `-dev`] → Only `build` sets the variable, and `release:verify` compares `mu version --verbose` with the tag.
- [A wrong hand edit of `Cargo.toml` reaches `main`] → `dist` refuses the tag. Accepted by the owner.

## Requirement map

| Requirement | Decision |
|---|---|
| Cargo.toml holds the released version | D4 |
| A release commit gets the Rust check on both systems | D5 |
| The version of a build | D3 |
| Version output | D3 |
| Verbose version output | D3 |
| The build task gives the development version | D1, D2 |

## Reuse

- The version function follows the helper `recorded` in `crates/mu-cli/src/build_info.rs`.
- The entry follows the `env` of the task `lint:specs` in `mise.toml`, with the `exec` function of mise.

## Invariants

- I1: With no `MU_VERSION`, or an empty one, the version is the version of `Cargo.toml`. Enforced: `crates/mu-cli/src/build_info.rs`. Test: `version_without_a_value`.
- I2: The version line, the flag and the verbose text show the same version. Enforced: `crates/mu-cli/src/build_info.rs`. Test: `version_verb`, `version_flag_matches_verb`.
- I3: Only the task `build` sets `MU_VERSION`. Enforced: `mise.toml`. Test: none: a test would read the setting back, and `release:verify` stops a release with another version.

## Not covered

- A shell that exports `MU_VERSION` by hand: a `cargo` command in it takes that value, by design of D3.
- A note whose name does not end in `.yaml`: Changie does not read it, and `lint:changes` refuses it.
- The branch of a test version: a `mise run build` there shows a number after the test version. No rule asks for one.
