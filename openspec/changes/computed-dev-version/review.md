---
verdict: changes-requested
phase: plan
reviewed_at: 2027-01-01T23:29:22+00:00
head: cdd682fe77f4500f34136a9f66d509ca37efcc7d
round: 1
next_id: 7
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| `Cargo.toml` always holds the last released version. | goal | Cargo.toml holds the released version; A release commit gets the Rust check on both systems |
| The build gets the development version from an environment variable that mise computes with Changie. | goal | The build task gives the development version; The version of a build |
| A build of `main` prints `0.2.1-dev` while no unreleased note raises the minor number, and `0.3.0-dev` after the first note that raises it. | goal | The build task gives the development version; The version of a build; Version output; Verbose version output |
| A release prints its plain version. | goal | The version of a build; Version output; Verbose version output |
| The task `build` of `mise.toml` builds `mu` with the variable `MU_VERSION`, which holds the number of the next release from `changie next`, with `-dev` at its end. | what-changes | The build task gives the development version |
| `mu` takes its version from `MU_VERSION` at compile time. With no value, it takes the version of `Cargo.toml`. | what-changes | The version of a build; Version output; Verbose version output |
| `Cargo.toml` holds the version of the last release. Only a release commit changes it. | what-changes | Cargo.toml holds the released version; A release commit gets the Rust check on both systems |
| **BREAKING** for contributors: the task `lint:changes` no longer checks the version in `Cargo.toml`. | what-changes | Cargo.toml holds the released version |
| The page `contributing/changelog` loses the steps for the development version. The page `contributing/build` states which builds show `-dev`. | what-changes | task 4.1; task 4.2 |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | The CI job rust runs `mise run build` in a checkout that leaves out `.changie.yaml` and `.changes/`. Changie has no settings and no version files there, so the task cannot give the next version and the job fails. D1 says that no CI job needs Changie, and no decision or task changes ci.yml. | specs/developer-workflow/spec.md > Requirement: The build task gives the development version — "IF Changie fails, THEN the task SHALL fail with the message of Changie." | Correct D1, and add a decision and a task that give the job rust `.changie.yaml` and `.changes/` before `mise run build`. State the effect on the list of the skipped paths: its two copies must be equal by the developer-workflow spec and by test_one_path_list_decides_the_skip, so change those with it. |  |  | unmet-requirement |
| R-2 | plan-edges | blocker | in-change | CI job `rust` runs `mise run build` in a checkout without `.changie.yaml` and `.changes/`. Changie refuses that tree, so the task and the job fail on each pull request that runs the job. D1 says that no CI job needs Changie. | specs/developer-workflow/spec.md > Requirement: The build task gives the development version — "With no unreleased note, the number SHALL be the next patch version." | Add a task and a part of D1 for the job `rust`: its checkout must hold `.changie.yaml`, `.changes/unreleased/` and the version files `.changes/v*.md`, which the last pattern `!**/*.md` also removes. `scripts/test_config.py:77` asserts that the checkout list equals the filter list, so the task changes that assertion too, and the list in the build page. Or state another way for CI to run the build. Name the green job `rust` of the pull request as the proof. |  |  | wrong-behaviour |
| R-3 | plan-edges | should-fix | in-change | I2 says that the verbose text shows the same version, but neither named test reads it, and `version_verbose_labels` skips its first line. If `verbose()` keeps `CARGO_PKG_VERSION`, all tests pass and a development build shows two versions. | design.md > Invariants — "I2: The version line, the flag and the verbose text show the same version." | In task 1.1, make `version_verbose_labels` in `crates/mu-cli/tests/cli.rs` also assert that the first line is `mu ` and the version from the new function. Name that test in I2. Task 1.2 already runs the tests with `MU_VERSION` set, which is the run that fails without the change. |  |  | false-test |
| R-4 | plan-edges | should-fix | in-change | Task 3.2 verifies the released version in `Cargo.toml` with `lint:changes`, but task 3.1 deletes the version check of that task. The command passes with any version, such as `0.2.1-dev`, and it does not run the macOS test that 3.2 names. | tasks.md > 3. The version in Cargo.toml — "Delete the version check of `lint:changes` and its test in `scripts/test_change_notes.py`." | Verify 3.2 by a read of `Cargo.toml`, `Cargo.lock` and `spikes/Cargo.lock`: each holds the version that `changie latest` prints, without the `v`. Add `pytest scripts/test_rust_systems.py` as the command for the macOS scenario. |  |  | unmet-requirement |
| R-5 | plan-edges | should-fix | in-change | D3 plans one function with no input that reads `option_env!` at compile time. In one build, the two unit tests cannot pass it a value, an empty value and no value, so the empty edge of I1 has no test that can reach it. | design.md > D3: One function gives the version of the build — "`build_info` gets a public function that returns the value of `option_env!("MU_VERSION")`, or `env!("CARGO_PKG_VERSION")" | State in D3 a private function that takes the value as `Option<&str>` and holds the choice, as `recorded` does. The public function gives it `option_env!("MU_VERSION")`. Say in task 1.1 that `version_without_a_value` passes `None` and `Some("")`, and `version_with_a_value` passes `Some("0.3.0-dev")`. |  |  | false-test |
| R-6 | plan-fit | suggestion | deviates-design | The Reuse row names a static `env` entry, but the closest pattern is the `run` script of `build`, which already computes values and has a stand-in test harness. D1 gives no reason against it. | design.md > Reuse — "The entry follows the `env` of the task `lint:specs` in `mise.toml`, with the `exec` function of mise."; scope basis: design.md > D1: The entry is in the `env` of the task `build` — "mise evaluates the `env` of a task only when that task runs." | Compute MU_VERSION in the `run` script of `build` before `cargo build`, and test the auto/patch choice in build_task.rs with a `changie` stand-in. This changes choice C4, so ask the owner, or name the `run` script in D1 as rejected, with the reason. |  |  |  |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-6 | suggestion | accepted | The owner keeps the computation in the env of the task build; design D1 records why the run script was rejected. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | cdd682fe77f4500f34136a9f66d509ca37efcc7d | e3427133ecee9535504000102326397e443d5832eb8c8fe217845991914e69d7 | c3df51b89c32 | changes-requested | 6 | 0 | 0 | 0 |  |

## Judge

judge: 12 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: pap-1: that Changie fails with no `.changie.yaml` is from knowledge of the tool, not from a run. If it did not fail, it would still find no version file and could not give the version after 0.2.0.
- plan-approach: The job rust installs Changie, because its mise-action step has no install_args. Only the files are missing.
- plan-approach: The tasks `client` and `docs:pictures` of mise.toml depend on `build`, so they need Changie too and fail on a bad note.
- plan-approach: The REMOVED requirement of specs/release/spec.md also carries the item about `lint:changes`. The checker accepts no name of a removed requirement in `intent`, so the entry names only the added one.
- plan-approach: The statement that `dist` refuses a tag that differs from Cargo.toml rests on contributing/changelog.md. explore.md A4 records it as accepted and not tested.
- plan-approach: The tests of mise behind A1 and A2 of explore.md were not run again, because this reviewer runs no commands. CI pins mise v2026.12.21, and the test used 2026.12.23.
- plan-edges: I1: With no `MU_VERSION`, or an empty one, the version is the version of `Cargo.toml` \| enforced at `crates/mu-cli/src/build_info.rs` (planned) \| boundary test `version_without_a_value`, see ped-4
- plan-edges: I2: The version line, the flag and the verbose text show the same version \| enforced at `crates/mu-cli/src/build_info.rs` (planned) \| boundary test for the verb and the flag only, see ped-2
- plan-edges: I3: Only the task `build` sets `MU_VERSION` \| enforced at `mise.toml` (planned) \| boundary test none. The task `release:verify` compares the first line of `mu version --verbose` with the version of the release
- plan-edges: I4: If Changie fails, the task `build` fails with its message \| enforced at the `env` of the task `build` (planned) \| boundary test none, a run by hand in task 2.1. If the command removes the `v` with a pipe, `sh` gives the status of the last command, so the run with the bad note must also check the exit status
- plan-edges: I5: With no unreleased note the number is the next patch version, and a hidden note counts as a note \| enforced at the command of D2 (planned) \| boundary test none, a run by hand in task 2.1 that names no hidden note
- plan-edges: I6: `Cargo.toml` always holds the version of the newest release \| enforced at review alone, by the choice of the owner (C3, R3) \| boundary test none, see ped-3
- plan-edges: I7: A release commit gets the Rust check on both systems \| enforced at `scripts/rust_systems.py` \| boundary test `test_a_build_file_needs_macos` with `Cargo.toml` and `Cargo.lock`
- plan-edges: Probe of the existing script of `lint:changes` from `mise.toml`, on trees under the handoff directory: with no `.changie.yaml` and no `.changes/` it ends with status 1 and `Error: no changie config found`. With the kind `Nonsense` it ends with status 1 and `kind not found but configuration expects one: 'Nonsense'`. With the version `0.2.1-dev` in `Cargo.toml` it ends with status 0.
- plan-edges: `version_verb` takes its expected value from the function under test, so a wrong variable name in `option_env!` passes it. The runs by hand of task 2.1 show that error, so this is no finding.
- plan-fit: The D3 version function fits: it uses `recorded` and `option_env!` as build_info.rs does, and replaces both `env!("CARGO_PKG_VERSION")` calls. No other crate source reads that value.
- plan-fit: The D2 note test reads `.changes/unreleased/*.yaml`, a glob that mise.toml already spells in `lint:changes` and `lint:change-note` for other purposes. This is not reported as a duplication: no useful shared target exists.
- plan-fit: The `rust` job of ci.yml runs `mise run build` with no `install_args`, so it gets Changie with the other tools.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Requirement: The build task gives the development version"],"IF Changie fails, THEN the task SHALL fail with the message of Changie."] | fixed | 3d279faf351958ddbb16217556056a20c1159d7e | 1 |  |  | The CI job rust runs `mise run build` in a checkout that leaves out `.changie.yaml` and `.changes/`. Changie has no settings and no version files there, so the task cannot give the next version and the job fails. D1 says that no CI job needs Changie, and no decision or task changes ci.yml. |
| R-2 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/developer-workflow/spec.md","Requirement: The build task gives the development version"],"With no unreleased note, the number SHALL be the next patch version."] | fixed | 3d279faf351958ddbb16217556056a20c1159d7e | 1 |  |  | CI job `rust` runs `mise run build` in a checkout without `.changie.yaml` and `.changes/`. Changie refuses that tree, so the task and the job fail on each pull request that runs the job. D1 says that no CI job needs Changie. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I2: The version line, the flag and the verbose text show the same version."] | fixed | 3d279faf351958ddbb16217556056a20c1159d7e | 1 |  |  | I2 says that the verbose text shows the same version, but neither named test reads it, and `version_verbose_labels` skips its first line. If `verbose()` keeps `CARGO_PKG_VERSION`, all tests pass and a development build shows two versions. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["tasks.md","3. The version in Cargo.toml"],"Delete the version check of `lint:changes` and its test in `scripts/test_change_notes.py`."] | fixed | 3d279faf351958ddbb16217556056a20c1159d7e | 1 |  |  | Task 3.2 verifies the released version in `Cargo.toml` with `lint:changes`, but task 3.1 deletes the version check of that task. The command passes with any version, such as `0.2.1-dev`, and it does not run the macOS test that 3.2 names. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D3: One function gives the version of the build"],"`build_info` gets a public function that returns the value of `option_env!(\\"MU_VERSION\\")`, or `env!(\\"CARGO_PKG_VERSION\\")` with no value or an empty one."] | fixed | 3d279faf351958ddbb16217556056a20c1159d7e | 1 |  |  | D3 plans one function with no input that reads `option_env!` at compile time. In one build, the two unit tests cannot pass it a value, an empty value and no value, so the empty edge of I1 has no test that can reach it. |
| R-6 | 1 | 1 | suggestion | deviates-design |  | ["artifact",["design.md","Reuse"],"The entry follows the `env` of the task `lint:specs` in `mise.toml`, with the `exec` function of mise."] | accepted | ticket: none; reason: The owner keeps the computation in the env of the task build; design D1 records why the run script was rejected. |  |  |  | The Reuse row names a static `env` entry, but the closest pattern is the `run` script of `build`, which already computes values and has a stand-in test harness. D1 gives no reason against it. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/computed-dev-version/.openspec.yaml | 2a154f27428b35da2b8b35b1b83201e88ce23365 |  |
| openspec/changes/computed-dev-version/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/computed-dev-version/design.md | 3e7c5387a7a31605ad639af47a249175d13fa822 |  |
| openspec/changes/computed-dev-version/explore.md | f31f3b6cbf944dcbe2e50b492b2919f8d2a9a441 |  |
| openspec/changes/computed-dev-version/proposal.md | 3a23e09c52bf934187a6393b3c1e08950871558b |  |
| openspec/changes/computed-dev-version/specs/cli-entrypoint/spec.md | b890584073b37a5d0464e4fc822f1cf8dd604d2b |  |
| openspec/changes/computed-dev-version/specs/developer-workflow/spec.md | 48a1b542b71fc53a3d4ad4df5f085d926c018771 |  |
| openspec/changes/computed-dev-version/specs/release/spec.md | 601348a91a2068a41a0f40f2ab6503e92fb4c11f |  |
| openspec/changes/computed-dev-version/tasks.md | sha256:350b322fc2671d67e5a0d2ca86b8dea0418a40e1ce269c4ebb84ce0ddb8d7813 |  |
