---
verdict: approve
phase: plan
reviewed_at: 2027-01-02T00:41:51+00:00
head: 4852785f294d746b1d166453360c956a60c5c9a6
round: 2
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
| 2 | plan | check | 4852785f294d746b1d166453360c956a60c5c9a6 | 247709cad61afeea403f02ae493b2efa73f26a170f6ff4f5510fc5315c88022a | 56425015639c | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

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
| openspec/changes/computed-dev-version/design.md | 84fccbd75135aaa030cb378d3255b4cf6439a171 |  |
| openspec/changes/computed-dev-version/explore.md | f31f3b6cbf944dcbe2e50b492b2919f8d2a9a441 |  |
| openspec/changes/computed-dev-version/proposal.md | 1ec51a1fb1071bf11109cce304e4512a916c5db2 |  |
| openspec/changes/computed-dev-version/specs/cli-entrypoint/spec.md | b890584073b37a5d0464e4fc822f1cf8dd604d2b |  |
| openspec/changes/computed-dev-version/specs/developer-workflow/spec.md | 981af4e771187a10dd3c0cbbc1e18c67af18b9fe |  |
| openspec/changes/computed-dev-version/specs/release/spec.md | 601348a91a2068a41a0f40f2ab6503e92fb4c11f |  |
| openspec/changes/computed-dev-version/tasks.md | sha256:3a869aa694f849dcdcc012a8bccbbf6e52cebe5d3d1c2f2d1431ff81eb5bcff1 |  |
