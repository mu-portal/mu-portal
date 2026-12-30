---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-30T23:03:13+00:00
head: a06f90ec49f058fd3320c0e17da73f44b1c063d5
round: 1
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
| R-1 | plan-approach | blocker | in-change | No requirement and no read check states that the change notes decide the number of a release. D4 leaves the rule to the changelog page, and the read check of task 2.4 also holds for a page that keeps the rule of the phases. | proposal.md > What Changes — "The change notes decide the number of a release, with `changie next auto`." | Extend the read check of task 2.4: the reader also learns that the kinds of the change notes decide the number of a release, and that the owner can give another number. |  |  | unmet-requirement |
| R-2 | plan-edges | should-fix | deviates-design | The requirement says that Cargo.toml holds a development version between two releases, but the check accepts the released version for all of that time. If the owner forgets the pull request after v0.2.0, every later commit passes with 0.2.0, and `mu version` of a build from main shows a released number. | specs/release/spec.md > Requirement: The version between two releases is a development version — "Between two releases, `Cargo.toml` SHALL hold a development version"; scope basis: design.md > D3: The task `lint:changes` refuses another version — "It allows the answer of `changie latest`" | In task 2.1, let lint:changes also refuse a version equal to a final newest release while .changes/unreleased/ holds a note, and add that case to test_the_version_is_a_release_or_a_development_version. Exempt a newest version with a hyphen, because a test version keeps its notes. If the owner does not want this, say in the requirement and in ## Not covered that review alone enforces the step after a release. |  | scope? in-change 0.70 | wrong-behaviour |
| R-3 | plan-edges | should-fix | in-change | No case tests a development version one past the allowed steps. A task that accepts each later version with `-dev` passes all four scenarios, although the requirement refuses 0.3.0-dev or 0.1.2-dev after v0.1.0. | specs/release/spec.md > Requirement: The version between two releases is a development version — "nor the next patch, minor or major version after it with `-dev`, THEN the task `lint:changes` SHALL fail" | Add the refused versions 0.1.2-dev, 0.3.0-dev and 2.0.0-dev with the newest file v0.1.0.md to a scenario of the requirement and to test_the_version_is_a_release_or_a_development_version in task 2.1. |  |  | false-test |
| R-4 | plan-edges | should-fix | in-change | The scenario of a push of several commits needs the filter to compare A with C. Task 1.1 asserts only BASE_COMMIT, which the script uses for the platform conditions. The list of changed files comes from the filter, and no test holds its base empty for a push. If the filter compares only the last commit, mise.toml is missed and the test still passes. | specs/developer-workflow/spec.md > Scenario: A push of several commits — "it compares A with C, so the job `rust` runs on Linux and on macOS" | In task 1.1, let test_a_push_gets_the_decision_of_a_pull_request also assert that the filter step has the base steps.merge.outputs.base and no ref, that the step merge runs for a pull request only, and that CHANGED_FILES is steps.filter.outputs.rust_files. |  |  | false-test |
| R-5 | plan-edges | should-fix | in-change | The THEN of a push with no platform difference is a run with rust (ubuntu-latest), no rust (macos-latest) and a green ci-ok. The named tests stop at the output of the job affected, and none reads the matrix. The only proof on a real run is a plain bullet under Workflow follow-up, which no task tracks. | specs/developer-workflow/spec.md > Scenario: A push of only files with no platform difference — "the run has the job `rust (ubuntu-latest)` and no job `rust (macos-latest)`" | Move that bullet to a task under ## Post-merge with one gh command that checks the jobs of such a push run, and with Covers: The Rust check runs on macOS only where the platform can matter. Also assert the expression of strategy.matrix.os in scripts/test_config.py in task 1.1. |  |  | false-test |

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

## Judge

judge: 10 questions, 0.000 USD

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

- plan-approach: The item 'The release gate stays as it is' of What Changes asks for no change, so the intent map has no entry for it. The requirement 'A final version needs a passed Rust check' of openspec/specs/release/spec.md already holds the behaviour, and scripts/rust_check.py does it at head.
- plan-approach: The page contributing/changelog.md says at line 159 'The commit of a release is usually such a commit', which is false after this change. Task 2.4 covers the reason for both systems, but it does not name this sentence of the part 'What stops a release'.
- plan-approach: The behaviour of dorny/paths-filter and of changie comes from the tested assumptions A1 and A3 of explore.md. This review did not read the sources of these tools.
- plan-edges: I1: A push with no known earlier commit runs both systems \| enforced at scripts/rust_systems.py \| boundary test test_a_doubt_needs_macos, which has the empty base and the base of 40 zeros
- plan-edges: I2: The step of the systems has no condition, and a pull request never uses github.event.before as its base \| enforced at .github/workflows/ci.yml \| boundary test test_a_push_gets_the_decision_of_a_pull_request (planned)
- plan-edges: I3: The version of main is the newest release or a development version after it \| enforced at lint:changes in mise.toml (planned) \| boundary test test_the_version_is_a_release_or_a_development_version (planned), with no case past the allowed steps, see ped-2
- plan-edges: I4: Between two releases, Cargo.toml holds a development version \| enforced at none for the time after a release \| boundary test none, see ped-1
- plan-edges: I5: A release commit always changes Cargo.toml, so it runs both systems \| enforced at lint:changes, which refuses a -dev version beside its own release, and at is_build_file in scripts/rust_systems.py \| boundary test the scenario of a development version that is too old, and the new Cargo.toml case of test_a_build_file_needs_macos (planned)
- plan-edges: I6: The changed files of the whole push decide \| enforced at the filter step of .github/workflows/ci.yml \| boundary test none, see ped-3
- plan-edges: I7: A push never reads the request line \| enforced at PR_BODY in .github/workflows/ci.yml, which is empty for a push \| boundary test test_a_push_gets_the_decision_of_a_pull_request (planned) and the empty body in test_another_description_asks_for_nothing
- plan-edges: Probe of the pinned changie 1.27.0 in a scratch tree with no notes: after v0.1.0 the three commands give v0.1.1-dev, v0.2.0-dev and v1.0.0-dev. With v0.2.0-rc.1 as the newest file, latest gives v0.2.0-rc.1, so D3 accepts the branch of a test version.
- plan-edges: Probe of the pinned yq: a Cargo.toml with no version gives the text null, which D3 refuses.
- plan-edges: The fetch of an earlier commit outside the shallow checkout by dorny/paths-filter was not read, because its source is not in the repository. If the commit is missing, the script answers that macOS is needed.
- plan-fit: The five rows of `## Reuse` name the closest pattern: D1 keeps `scripts/rust_systems.py` and its one step in ci.yml, and D3 extends the shell task `lint:changes`, which matches the rule of contributing/scripts for a few lines that start other programs.
- plan-fit: No second reader of the workspace version and no other copy of the version rule was found in `scripts/`, `mise.toml` or the workflows.
- plan-fit: The next change, issue #1159, can call `lint:changes` and `changie next patch -p dev`; no component of this plan has to move for it.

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
| openspec/changes/push-macos-where-needed/design.md | 4cfd5fd9960bedc592cc78c7873865c1605a66a6 |  |
| openspec/changes/push-macos-where-needed/explore.md | 2050981e504c98aefee0b73a5ff84176c57d20db |  |
| openspec/changes/push-macos-where-needed/proposal.md | 035418d33c6343fb194f764f00dcc46ea0db719a |  |
| openspec/changes/push-macos-where-needed/specs/developer-workflow/spec.md | fd7224d52fa262c472b13b08ad119256d0881bf3 |  |
| openspec/changes/push-macos-where-needed/specs/release/spec.md | 470e54f96e34c07062b18b0d4e75a03701811140 |  |
| openspec/changes/push-macos-where-needed/tasks.md | sha256:2855d38581846dd7a1eb9249cbb068cb8024f29cc3327bb7e4f2dc48f8e5fc78 |  |
