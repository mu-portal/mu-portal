---
verdict: approve
phase: plan
reviewed_at: 2026-12-24T17:34:06+00:00
head: ded42633aec9b1d7ebf7219b41cc6be69805b266
round: 3
next_id: 14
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
| A user installs mu with Homebrew | goal | Each release updates the cask of Homebrew; The cask is installed before the push; A test version stays away from the users of Homebrew |
| A user installs mu with mise | goal | task 3.1 |
| A user gets a later version with Homebrew | goal | Each release updates the cask of Homebrew; A test version stays away from the users of Homebrew |
| A user gets a later version with mise | goal | task 3.1 |
| The project gets a tap, which is a repository with packages for Homebrew: `mu-portal/homebrew-tap`. It holds one cask, `mu-portal`, for macOS on Apple silicon and for Linux. | what-changes | Each release updates the cask of Homebrew; The cask is installed before the push |
| Each release updates the cask with the version and the checksums of its archives. | what-changes | Each release updates the cask of Homebrew |
| A job installs the updated cask on macOS and on Linux before another job pushes it. | what-changes | The cask is installed before the push |
| A final version goes to the main branch of the tap. A test version goes to the branch `test`, which no user gets. | what-changes | A test version stays away from the users of Homebrew |
| A GitHub App gives the workflow the access to the tap. Its key reaches one step of one job. | what-changes | Only the push to the tap gets the key of the app; Only the signing job gets the certificate |
| The install page tells how to install, update and remove `mu` with Homebrew and with mise. | what-changes | task 3.1 |
| A new Contributing page tells the owner how to make the tap and the app. | what-changes | task 3.1 |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | e50b4331df3425b457d119f29419d31b64cad1f4 | a593e5a599913c512015a32dd28adb28cbc0032a871c754fcfd9337ef67e2547 | fe30457bc641 | changes-requested | 13 | 0 | 0 | 0 |  |
| 2 | plan | check | 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 8a0b6b01fb619bf5a9585448033eceaf60f72fc4ed6e8b9eeb11af601a902c3a | 26e5216dd790 | approve | 0 | 0 | 0 | 0 |  |
| 3 | plan | check | ded42633aec9b1d7ebf7219b41cc6be69805b266 | cbd95be083045c84b7d77e7aec4bfab13667ff83d0b35fdeca7497e839a7264f | 26e5216dd790 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/release/spec.md","Requirement: The cask is installed before the push"],"The workflow SHALL install the updated cask on macOS with Apple silicon and on Linux with x86-64 before it pushes the cask."] | fixed | 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  |  | The install job runs the macOS program on macos-15. The standing requirement 'Each job of a release has a fixed machine' allows only seattle-macos or an ubuntu- label, and the delta does not modify it. |
| R-2 | 1 | 1 | blocker | deviates-design | unmet-requirement | ["artifact",["specs/release/spec.md","Scenario: The same version again"],"it does not call the update tool, and it compares the checksums as before"] | fixed | 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  | scope? in-change 0.89 | A test version whose tag is used again gets no cask: the branch `test` already has that version with the old checksums, so the script skips the update tool and then fails on the comparison. |
| R-3 | 1 | 1 | blocker | in-change | drift | ["artifact",["specs/release/spec.md","Requirement: Only the push to the tap gets the key of the app"],"**WHEN** a reader reads each workflow of a release"] | fixed | 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  |  | The list of release workflows is already written out in several tests of repo_config.rs. The new key test must read each workflow, and the Reuse row names no shared list, so the plan adds one more copy. |
| R-4 | 1 | 1 | blocker | in-change | drift | ["artifact",["specs/release/spec.md","Requirement: A test version stays away from the users of Homebrew"],"**GIVEN** the script of the task `release:tap`, with a local repository as the tap"] | fixed | 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  |  | The release:tap tests need a git command cut off from the developer's configuration. Two test files already have their own, and the plan names neither, so release_tasks.rs gets a third. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The install with mise"],"`mise use -g github:mu-portal/mu-portal` finds the right archive with no option (F12)."] | fixed | 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  |  | D6 cites F12 for the mise command with no version, but F12 tried it with a named test version. Only test versions exist and mise hides them, so the command finds nothing yet, and the planned note covers Homebrew only. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The job `push` writes to one branch"],"For `main`, the script reads the version of the cask there."] | fixed | 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  |  | No test runs `release:tap` for a final version while the main branch has no cask, which is the null case of I2 and the state of the first final version. The proof after the merge does not reach it, because it uses a test version. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D3: The job `install` tries the cask on two systems"],"The job has two runs, on `macos-15` and on `ubuntu-24.04`."] | fixed | 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  | severity? blocker 0.67 | The job `install` runs the macOS program on `macos-15`, but the existing requirement gives the run of the macOS binary to `seattle-macos` and each other job to an `ubuntu-` label. The delta does not modify that requirement, and its test does not read the new workflow, so nothing shows the break. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/repo_config.rs",2827] | fixed | 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  |  | The test that each action of a release names a full commit has a fixed list of four workflows, and no task adds release-tap.yml. So a tag in place of a commit for the action that reads the key of the app passes. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/repo_config.rs",3132] | fixed | 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  |  | No job of a release may read the cache of mise, because each other job can write programs into it. The test of this rule has a fixed list of three workflows, and no task adds release-tap.yml, whose job `push` holds the token of the app. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/release/spec.md","Scenario: The push waits"],"the job that pushes needs the job that installs, and has no condition"] | fixed | 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  |  | The scenario for I5 checks a condition on the push job only. A `continue-on-error` on the job `install` or on one of its steps makes a failed install count as a good one, and the planned test still passes. |
| R-11 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D2: The job `cask` updates the cask of the tap"],"It adds the tap `mu-portal/tap`."] | fixed | 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  | severity? suggestion 0.61 | The tasks release:cask and release:cask-install each set up Homebrew on a runner: find brew, which Ubuntu has off the PATH, add the tap mu-portal/tap and trust the cask. The design names no shared place. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"[The macOS machines of GitHub are busy] \\u2192 Only the cask comes later. The release is out already."] | fixed | 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  | severity? should-fix 0.63 | The mitigation for busy macOS machines says that the cask only comes later. The decision page says that a job that waits too long fails, so the cask does not come until the owner starts the job again. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: The job `push` writes to one branch"],"With no difference to the branch, it ends with status 0."] | fixed | 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  | severity? should-fix 0.62 | No scenario and no line of `Not covered` says what `release:tap` does for a test version if the tap has no branch `test`, for example after the owner deleted it. The comparison with the branch can then fail in place of making it. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/release-install/.openspec.yaml | c0209471d4190fc3be60444d815e6a0aca5469ad |  |
| openspec/changes/release-install/clarify.md | 56462f46988d1fc8fee3cb1b38ca093d3dec357f |  |
| openspec/changes/release-install/design.md | 70421080781acaae6582625a1162dcc96c4f309d |  |
| openspec/changes/release-install/explore.md | a6c7ed278960e5de137f5cdf8c643f2bcff1f13b |  |
| openspec/changes/release-install/proposal.md | 67ee604c5ae5b4e9df0b8ed7e64e8ec4d75098ca |  |
| openspec/changes/release-install/specs/release/spec.md | aa23e761d4698df98f7e9e8751ec3a01947e8930 |  |
| openspec/changes/release-install/tasks.md | sha256:505b75f18c860c3a890114dd36fe40341153cc1dabbdbab67905009871365e12 |  |
