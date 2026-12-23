---
verdict: approve
phase: plan
reviewed_at: 2026-12-23T13:13:14+00:00
head: e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5
round: 2
next_id: 16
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
| a tag builds an archive for each target | goal | A release holds one archive for each platform; A pushed tag starts a release |
| and publishes them as a GitHub release | goal | A release holds one archive for each platform; A pushed tag starts a release; The release workflow follows its settings |
| The tool `dist` builds `mu` for macOS on Apple silicon, for Linux on x86-64 and for Linux on arm64. It packs one archive for each and publishes them, with checksums and the notes of the version, as a GitHub release. | what-changes | A release holds one archive for each platform; Release builds run on the machines of GitHub; The release workflow follows its settings; Each action of a release has a fixed commit; CI runs the tasks |
| A pushed tag `v<version>` starts a release. The button "Run workflow" of GitHub Actions starts one too, or a dry run that publishes nothing. | what-changes | A pushed tag starts a release; A button starts a release or a dry run |
| A pull request that changes a release file starts a dry run. | what-changes | A change of a release file starts a dry run |
| A final version is refused, unless its commit is on `main` and its check `ci-ok` passed. | what-changes | A final version comes from a checked commit of main |
| Before a release is published, the workflow runs each binary on its own platform. | what-changes | Each binary runs before a release is published |
| The version policy gets a rule for test versions, such as `v0.2.0-rc.1`. A test version lives on a branch that never merges. | what-changes | task 4.1 |
| The Contributing page of the changelog tells how to make a dry run, a test version and a final version, and how to update the generated workflow. A new decision page records the choice of the tool and of the platforms. | what-changes | task 4.1; task 4.2 |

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
| 1 | plan | pass | 5c2f35f088c49da8478e67e22e3d8a9672f958da | 77ca432916bf52e1299679f52e505258f5bdf49bf0fcb3c4eba3cef5e73094ed | 397ffee1550b | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | a544d10f6480dceeb6d2799c64e1433abc36d91c4fbffa3fceb4068feb09405c | d73816cb5481 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | false-test | ["artifact",["specs/release/spec.md","Scenario: Two releases of dist"],"**THEN** the test reports the difference"] | fixed | e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  |  | The THEN step of the scenario Two releases of dist says what a test reports, so only a test of that test can decide it. |
| R-2 | 1 | 1 | blocker | in-change | false-test | ["artifact",["specs/release/spec.md","Scenario: An action with a tag"],"**THEN** the test reports the action"] | fixed | e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  |  | The THEN step of the scenario An action with a tag says what a test reports, so only a test of that test can decide it. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D6: Each binary runs on its own platform"],"A commit with `-dirty` is no start of the commit, so it fails."] | fixed | e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  |  | pap-1: D6 and task 1.4 look for `-dirty` in `mu version --verbose`, but that output marks a dirty build as `<commit> (dirty)`. Only plain `mu version` prints `-dirty`. So the check of task 1.4 passes for a dirty build. A script that reads the first word after `commit:` accepts a dirty build too, while a stand-in that prints `-dirty` keeps its test green.; ped-4: The dirty case of the check uses a mark that `mu version --verbose` never prints: it prints the commit and then ` (dirty)`. A script that reads the first word accepts a dirty build, and the planned test stays green. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: A small workflow starts dist"],"`dist-workspace.toml`, `crates/mu-cli/dist.toml`, `crates/mu-cli/build.rs`, `.cargo/config.toml`"] | fixed | e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  |  | The list of paths names `crates/mu-cli/build.rs` only. The build script compiles a second file, `crates/mu-cli/build/commit_inputs.rs`, so a pull request that changes that part starts no dry run. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Reuse"],"a rule is a function over the text of a file, and one test runs it on the real file and on bad ones"] | fixed | e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  |  | The plan runs each rule function of release_config.rs on bad texts too, which tests the test helper and no scenario needs beyond the two of ped-1 and ped-2. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: Each binary runs on its own platform"],"Each call has `--server unix://<directory>/s.sock` and a home directory in the new directory."] | fixed | e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  |  | A home directory in the temporary directory does not isolate the started server. MU_JOURNAL_FILE and XDG_DATA_HOME win over HOME, so a run by hand with one of them set opens the real journal of the user with the new build. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/release/spec.md","Requirement: A final version comes from a checked commit of main"],"THEN the release SHALL stop, unless its commit is on `main` and the check `ci-ok` of that commit passed."] | fixed | e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  | severity? blocker 0.76 | The gate checks the commit of the run and never the commit of an existing tag. If `v0.2.0` already names a commit outside `main` and the owner presses the button on `main`, the gate passes and the final release is attached to the bad tag, because `gh release create` uses its target commit only for a new tag. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["explore.md","Facts"],"the publishing job counts a skipped build as good"] | fixed | e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  | severity? blocker 0.62 | The publishing job of dist counts a skipped job as good, and I3 rules out only jobs of the kind `plan-jobs`. A job condition or `continue-on-error` in release-verify.yml then lets a release out with no gate or no run of the binaries, and no planned test sees it. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D6: Each binary runs on its own platform"],"A static binary has none, so a name is a failure."] | fixed | e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  |  | Step 4 of the check refuses a Linux binary that names a program loader, but no scenario holds this case, and task 3.1 plans one test for each scenario only. The refusal can break with every test green. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D5: The gate"],"If the answer is not `identical` or `behind`, the commit is not on `main`, and it fails."] | fixed | e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  |  | The gate compares the answer of GitHub with `identical` or `behind`, and the plan names no test of each answer. One test with `identical` and one with `diverged` stay green for a gate that refuses an older commit of `main` or accepts `ahead`, a commit on top of `main` that never merged. |
| R-11 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"follow the pattern of `crates/mu-cli/tests/repo_config.rs`: a rule is a function over the text of a file"] | fixed | e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  |  | release_config.rs copies the style of repo_config.rs but cannot call its private readers of mise tasks, hk steps, workflows, Renovate managers and commit ids. The plan names no shared home, so they get written again. |
| R-12 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D5: The gate"],"It asks for the newest check runs with the name `ci-ok` of the commit."] | fixed | e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  |  | The gate states the required check name ci-ok again, and nothing ties it to the ruleset of main. After a rename, the gate refuses each final version while the stand-in tests still pass. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D9: The documentation"],"That stays true, so the page needs no edit."] | fixed | e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  | severity? should-fix 0.83 | D9 says that contributing/build.md needs no edit, and it looks only at the sentence on ci.yml. The same page lists the checks of the hook before a commit, and D2 adds the step `lint:release` to that hook. So the list is incomplete after the change. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D9: The documentation"],"`README.md`: the sentence on the binaries says that the project publishes test versions only."] | fixed | e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  | severity? should-fix 0.68 | D9 names README.md as the place of the sentence on the binaries, but the first page of the site and SECURITY.md hold the same sentence, and no task changes them. After the first test version both are wrong. The support rule of SECURITY.md also ends when the project publishes a binary, and it names no rule for that time. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D6: Each binary runs on its own platform"],"On Linux, it looks for the name of a program loader in the binary. A static binary has none"] | fixed | e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  | severity? should-fix 0.68 | The static-link check searches the binary for a loader name. readelf reports the program interpreter header of an ELF file directly, and D6 does not name it. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/release-tooling/.openspec.yaml | 69f29c368a97377cf152b5364babdb14286305c0 |  |
| openspec/changes/release-tooling/clarify.md | 7eff5c32381b4ba2e22f800889f1e78b2c8c2313 |  |
| openspec/changes/release-tooling/design.md | 688b976c877a52f5a163e84c3630541d88bebe55 |  |
| openspec/changes/release-tooling/explore.md | 2776c88cd5774ac6aab768211e1bc9a481311aaf |  |
| openspec/changes/release-tooling/proposal.md | 68a62c7fa02caf53f2adb4ea807279ffab47fd3d |  |
| openspec/changes/release-tooling/specs/developer-workflow/spec.md | 6ae1a34554d1d64663f4f6196064bb563df3fb8b |  |
| openspec/changes/release-tooling/specs/release/spec.md | 0b0c07fddc9d9d44efd23f37b2205639e54e8e84 |  |
| openspec/changes/release-tooling/tasks.md | sha256:50d97a062a5dbd7dab8621682e6a6b22d6cd8fe00df9b55b8e9b974c0323460c |  |
