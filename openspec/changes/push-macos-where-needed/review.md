---
verdict: approve
phase: plan
reviewed_at: 2026-12-30T23:07:01+00:00
head: 15a5a189e32b21e3889c5c825f227020faf41301
round: 2
next_id: 6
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
| A push to `main` gets the same decision as a pull request: the changed files of the push decide if the job `rust` runs on macOS. | goal | The Rust check runs on macOS only where the platform can matter; One task builds mu for use |
| Each doubt runs both systems. | goal | The Rust check runs on macOS only where the platform can matter |
| A push to `main` gets the same decision about macOS as a pull request. The changed files of the whole push decide, and each doubt runs both systems. | what-changes | The Rust check runs on macOS only where the platform can matter; One task builds mu for use |
| `Cargo.toml` holds a development version between two releases, such as `0.2.0-dev`. A release commit always replaces it, so it always changes `Cargo.toml`. That is a build file, so the Rust check runs on both systems, with no rule of its own for a release. | what-changes | The version between two releases is a development version; A release commit gets the Rust check on both systems |
| The task `lint:changes` refuses a version in `Cargo.toml` that is neither the newest released version nor a development version after it. | what-changes | The version between two releases is a development version |
| The change notes decide the number of a release, with `changie next auto`. The owner can still give another number. | what-changes | none |
| The version in `Cargo.toml` changes from `0.2.0` to `0.2.0-dev`. | what-changes | The version between two releases is a development version |
| `mu version` of a build from `main` shows `0.2.0-dev`. | what-changes | The version between two releases is a development version |
| A note of the kind `Added`, `Changed`, `Deprecated` or `Removed` raises the minor number, and a release with only `Fixed` and `Security` notes raises the patch number. Until now, the end of a phase raised the minor number. | what-changes | none |
| After a release, a pull request sets the next development version. It replaces the pull request of today that sets the next version. `changie next patch -p dev` gives the number, because `auto` fails with no notes. | what-changes | task 2.4 |
| A push does not read the line `Check on macOS: yes` of its pull request. | what-changes | A pull request can ask for the macOS check |
| A platform difference that no condition in the text shows can reach `main`. It shows at the next push or pull request that runs macOS, and at the latest in the pull request of the release. | what-changes | The Rust check runs on macOS only where the platform can matter; A release commit gets the Rust check on both systems |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-2 | should-fix | accepted | The owner accepted the gap. A check that refuses the released version beside a new note can fail the release commit itself. design.md states the gap under Not covered. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | a06f90ec49f058fd3320c0e17da73f44b1c063d5 | d9170eeb26bbaf8af9d1012dc6bf19df1421cac2dea68e3f336657a04c2ff40b | 3e448215664f | changes-requested | 5 | 0 | 0 | 0 |  |
| 2 | plan | check | 15a5a189e32b21e3889c5c825f227020faf41301 | d38fec458ca9591bb6ffb35d3d6fd7155e08b0c4e33f4e8643bbce09b924c2f7 | 62548eb3d037 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The change notes decide the number of a release, with `changie next auto`."] | fixed | a4c476a4717cd6fc616013316dcdc9d50e38d741 | 1 |  |  | No requirement and no read check states that the change notes decide the number of a release. D4 leaves the rule to the changelog page, and the read check of task 2.4 also holds for a page that keeps the rule of the phases. |
| R-2 | 1 | 1 | should-fix | deviates-design | wrong-behaviour | ["artifact",["specs/release/spec.md","Requirement: The version between two releases is a development version"],"Between two releases, `Cargo.toml` SHALL hold a development version"] | accepted | ticket: none; reason: The owner accepted the gap. A check that refuses the released version beside a new note can fail the release commit itself. design.md states the gap under Not covered. |  |  | scope? in-change 0.70 | The requirement says that Cargo.toml holds a development version between two releases, but the check accepts the released version for all of that time. If the owner forgets the pull request after v0.2.0, every later commit passes with 0.2.0, and `mu version` of a build from main shows a released number. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/release/spec.md","Requirement: The version between two releases is a development version"],"nor the next patch, minor or major version after it with `-dev`, THEN the task `lint:changes` SHALL fail"] | fixed | a4c476a4717cd6fc616013316dcdc9d50e38d741 | 1 |  |  | No case tests a development version one past the allowed steps. A task that accepts each later version with `-dev` passes all four scenarios, although the requirement refuses 0.3.0-dev or 0.1.2-dev after v0.1.0. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Scenario: A push of several commits"],"it compares A with C, so the job `rust` runs on Linux and on macOS"] | fixed | a4c476a4717cd6fc616013316dcdc9d50e38d741 | 1 |  |  | The scenario of a push of several commits needs the filter to compare A with C. Task 1.1 asserts only BASE_COMMIT, which the script uses for the platform conditions. The list of changed files comes from the filter, and no test holds its base empty for a push. If the filter compares only the last commit, mise.toml is missed and the test still passes. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Scenario: A push of only files with no platform difference"],"the run has the job `rust (ubuntu-latest)` and no job `rust (macos-latest)`"] | fixed | a4c476a4717cd6fc616013316dcdc9d50e38d741 | 1 |  |  | The THEN of a push with no platform difference is a run with rust (ubuntu-latest), no rust (macos-latest) and a green ci-ok. The named tests stop at the output of the job affected, and none reads the matrix. The only proof on a real run is a plain bullet under Workflow follow-up, which no task tracks. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/push-macos-where-needed/.openspec.yaml | bec667d4c9cc9386f902cd69655913794777d834 |  |
| openspec/changes/push-macos-where-needed/clarify.md | 700ac26c7a3f57e33bc03177d27d6d49fff866bd |  |
| openspec/changes/push-macos-where-needed/design.md | 3407e01557fef87d91e51d3c703c6297960af821 |  |
| openspec/changes/push-macos-where-needed/explore.md | 2050981e504c98aefee0b73a5ff84176c57d20db |  |
| openspec/changes/push-macos-where-needed/proposal.md | 035418d33c6343fb194f764f00dcc46ea0db719a |  |
| openspec/changes/push-macos-where-needed/specs/developer-workflow/spec.md | fd7224d52fa262c472b13b08ad119256d0881bf3 |  |
| openspec/changes/push-macos-where-needed/specs/release/spec.md | 005b4f0d719e8f89075f8069f09a72500a0f91c0 |  |
| openspec/changes/push-macos-where-needed/tasks.md | sha256:6da2234cf899dee96d391cc2c04aa2250e73e7550906cf28b405049206b314f4 |  |
