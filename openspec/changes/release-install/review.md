---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-25T13:45:14+00:00
head: 06b16233b8e2ebc5f13ed6fded14faf4f9b55f6c
round: 5
next_id: 19
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: ok
  second-opinion: not-applicable
---
# Review

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-16 | verify | blocker | in-change | the requirement 'Each release updates the cask of Homebrew' is PARTIAL: The code breaks "IF the tap changed after the workflow read its cask, THEN the push SHALL be refused." Input: a test version, and a commit on `main` of the tap after the job `push` checked out the tap and before its push. The lease names only `test`, so the push succeeds. A final version with a commit on `test` in that window is the same (ver-1). All else holds, and each scenario has a test that passed. Either the sentence is too wide or the push checks too little. | review > requirement — "Each release updates the cask of Homebrew" | change the code or the test so that the requirement is met, or change the delta spec | regression |  | unmet-requirement |
| R-18 | verify | blocker | in-change | The push protects only the branch that it writes to. If the other branch of the tap changes after the checkout of the tap and before the push, the push succeeds, although the requirement refuses it. Example: a test version runs while a final version reaches `main`. The task compares the commits of both branches, but only in the local checkout. No commit is lost, but `test` then holds a cask that lacks the change on `main`. | mise.toml:771 — "git push --force-with-lease="refs/heads/test:$old" origin HEAD:refs/heads/test" | Choose one. If the result is acceptable, narrow the sentence of the requirement: a change of either branch before the checkout, or of the branch that gets the cask after it, refuses the push. Otherwise, make the push depend on both branches, for example with one atomic push that also expects the known commit of the other branch, and add the crossed cases to `test_the_branch_changes_during_the_push`. |  | severity? should-fix 0.66 | unmet-requirement |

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
| 4 | implementation | pass | 1065f7a4eb820a8e70bcdcded55b217ec13eec6d | 10b6bc2c8226c000cc753c8b853e5a6a477890211926ffeb1d3ee239b54e104c | d5c4520c1cbb | changes-requested | 4 | 0 | 0 | 13 |  |
| 5 | implementation | retry | 06b16233b8e2ebc5f13ed6fded14faf4f9b55f6c | 3b4e4213a2237d2657e068f4c2eb0eb0fa59aef0e70b1e8ecf8da5819fe57113 | d5c4520c1cbb | changes-requested | 1 | 0 | 1 | 3 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Each release updates the cask of Homebrew | PARTIAL | mise.toml:771 — "git push --force-with-lease="refs/heads/test:$old" origin HEAD:refs/heads/test"; mise.toml:761 — "[ "$now" = "$commits" ] \|\| refuse "The tap changed after the job cask read it. Start the job cask again""; scripts/homebrew_cask.py:142 — "run(brew, "bump-cask-pr", "--write-only", "--no-audit", "--no-style", "--version", version, CASK)"; scripts/test_homebrew_cask.py:198 — "assert updates.updated.read_text() == cask(VERSION, SUMS, more="  # A line of the owner")"; scripts/test_release_tap.py:226 — "answer = tap.push(version, meanwhile=lambda: tap.commit(branch, CASK, changed))" | The code breaks "IF the tap changed after the workflow read its cask, THEN the push SHALL be refused." Input: a test version, and a commit on `main` of the tap after the job `push` checked out the tap and before its push. The lease names only `test`, so the push succeeds. A final version with a commit on `test` in that window is the same (ver-1). All else holds, and each scenario has a test that passed. Either the sentence is too wide or the push checks too little. | 5 |
| The cask is installed before the push | MET | scripts/homebrew_cask.py:157 — "run(brew, "install", "--cask", CASK)"; scripts/homebrew_cask.py:161 — "run("codesign", "--verify", "--strict", "--test-requirement", SIGNED, program.resolve())"; .github/workflows/release-tap.yml:79 — "needs: install"; scripts/test_homebrew_cask.py:408 — "assert "mu-portal/tap/mu-portal ended with the status 1" in capsys.readouterr().err"; scripts/test_homebrew_cask.py:393 — "assert f"says 'mu {other} (" in capsys.readouterr().err"; scripts/test_homebrew_cask.py:421 — "assert run(monkeypatch, "install") == status"; crates/mu-cli/tests/repo_config.rs:3084 — "assert_eq!(workflow["jobs"]["push"]["needs"], "install");" |  | 5 |
| A test version stays away from the users of Homebrew | MET | mise.toml:736 — "*-*) branch=test ;;"; mise.toml:745 — "[ "$newest" = "$version" ] \|\| refuse "The tap has the version $old, and $version is older""; scripts/test_release_tap.py:147 — "assert tap.branches()["main"] == before["main"]"; scripts/test_release_tap.py:164 — "assert "0.9.0" in answer.stderr and "0.10.0" in answer.stderr"; crates/mu-cli/tests/repo_config.rs:3135 — "assert_eq!(settings["publish-prereleases"].as_bool(), Some(true));" |  | 4 |
| Only the push to the tap gets the key of the app | MET | .github/workflows/release-tap.yml:102 — "private-key: ${{ secrets.TAP_APP_PRIVATE_KEY }}"; .github/workflows/release-tap.yml:104 — "permission-contents: write"; crates/mu-cli/tests/repo_config.rs:2998 — "assert_eq!(id, "push");"; crates/mu-cli/tests/repo_config.rs:3019 — ""repositories": "homebrew-tap","; crates/mu-cli/tests/repo_config.rs:3049 — "starts_none_of("release:tap", &["brew", "mise", "mu", "uv"]);" |  | 4 |
| Each job of a release has a fixed machine | MET | .github/workflows/release-tap.yml:57 — "runner: macos-15"; .github/workflows/release-build.yml:68 — "runs-on: seattle-macos"; crates/mu-cli/tests/repo_config.rs:2511 — "assert_eq!(runner, machine, "{path}: {name}");"; crates/mu-cli/tests/repo_config.rs:2546 — "assert_eq!(builds, expected);" |  | 4 |
| Only the signing job gets the certificate | MET | .github/workflows/release-build.yml:71 — "name: ${{ github.event.inputs.tag == 'dry-run' && 'dry-run' \|\| 'release' }}"; mise.toml:538 — "trap clean_up EXIT"; crates/mu-cli/tests/repo_config.rs:2915 — "assert_eq!(step["run"], "mise run release:sign");"; crates/mu-cli/tests/repo_config.rs:2974 — "starts_none_of("release:sign", &["cargo", "dist", "mise", "mu"]);"; crates/mu-cli/tests/release_tasks.rs:1879 — "signing.left_nothing();" |  | 4 |

## Post-merge proofs

| task | requirements | reviewed | ran | exit | commit |
|---|---|---|---|---|---|
| 5.1 | Each release updates the cask of Homebrew; The cask is installed before the push; A test version stays away from the users of Homebrew; Only the push to the tap gets the key of the app | gh api -H 'Accept: application/vnd.github.raw' 'repos/mu-portal/homebrew-tap/contents/Casks/mu-portal.rb?ref=test' \| grep -qx ' version "0.2.0-rc.3"' && gh api 'repos/mu-portal/homebrew-tap/contents/Casks/mu-portal.rb?ref=main' 2>&1 \| grep -q 'HTTP 404' |  |  |  |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A final version | scripts/test_release_tap.py: test_a_final_version | covered | pass | 4 |
| The first final version | scripts/test_release_tap.py: test_the_first_final_version | covered | pass | 4 |
| A test version | scripts/test_release_tap.py: test_a_test_version_goes_to_the_test_branch, test_a_test_version_makes_the_test_branch | covered | pass | 4 |
| An older version | scripts/test_release_tap.py: test_an_older_version_is_refused | covered | pass | 4 |
| Nothing to push | scripts/test_release_tap.py: test_nothing_to_push | covered | pass | 4 |
| The versions of a release | crates/mu-cli/tests/repo_config.rs: the_tap_gets_each_version_of_a_release | covered | pass | 4 |
| One step names the key | crates/mu-cli/tests/repo_config.rs: one_step_names_the_key_of_the_app | covered | pass | 4 |
| The limits of the token | crates/mu-cli/tests/repo_config.rs: the_limits_of_the_token | covered | pass | 4 |
| The push job starts nothing of the release | crates/mu-cli/tests/repo_config.rs: the_push_job_starts_nothing_of_the_release | covered | pass | 4 |
| The runners of a release | crates/mu-cli/tests/repo_config.rs: the_runners_of_a_release | covered | pass | 4 |
| One build for each target | crates/mu-cli/tests/repo_config.rs: one_build_for_each_target | covered | pass | 4 |
| One job names the secrets | crates/mu-cli/tests/repo_config.rs: one_job_names_the_secrets | covered | pass | 4 |
| The signing job builds nothing | crates/mu-cli/tests/repo_config.rs: the_signing_job_builds_nothing | covered | pass | 4 |
| Nothing stays behind | crates/mu-cli/tests/release_tasks.rs: the_signing_leaves_nothing_behind | covered | pass | 4 |
| A new version | scripts/test_homebrew_cask.py: test_a_new_version | covered | pass | 5 |
| The first cask | scripts/test_homebrew_cask.py: test_the_first_cask, test_no_cask_on_both_branches | covered | pass | 5 |
| Another checksum | scripts/test_homebrew_cask.py: test_another_checksum_in_the_cask, test_no_checksum_file, test_a_checksum_for_another_system | covered | pass | 5 |
| The same version again | scripts/test_homebrew_cask.py: test_the_same_version_again | covered | pass | 5 |
| The update fails | scripts/test_homebrew_cask.py: test_the_update_fails | covered | pass | 5 |
| The tap changed | scripts/test_release_tap.py: test_the_tap_changed_after_the_update | covered | pass | 5 |
| The installed program is the one of the release | scripts/test_homebrew_cask.py: test_the_installed_program_is_the_one_of_the_release, test_the_installed_program_has_another_version, test_a_failed_install | covered | pass | 5 |
| The signature after the install | scripts/test_homebrew_cask.py: test_the_signature_after_the_install | covered | pass | 5 |
| The push waits | crates/mu-cli/tests/repo_config.rs: the_push_waits_for_the_install | covered | pass | 5 |

### Not run

None.

## Verification runs

- exit 0: `mise exec -- pytest scripts/test_homebrew_cask.py` (round 5)
- exit 0: `mise exec -- pytest scripts/test_release_tap.py` (round 5)
- exit 0: `mise run lint:actions && mise run lint:release && cargo nextest run -p mu-cli --test repo_config --locked` (round 5)
- exit 0: `mise run docs:check` (round 5)
- exit 0: `PR_TITLE="feat: install mu with Homebrew and mise" mise run lint:change-note` (round 5)
- exit 0: `mise run check && mise run hooks:check` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked --no-tests=fail -E 'test(=the_signing_leaves_nothing_behind)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked --no-tests=fail -E 'test(=one_build_for_each_target)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked --no-tests=fail -E 'test(=one_job_names_the_secrets)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked --no-tests=fail -E 'test(=one_step_names_the_key_of_the_app)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked --no-tests=fail -E 'test(=the_limits_of_the_token)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked --no-tests=fail -E 'test(=the_push_job_starts_nothing_of_the_release)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked --no-tests=fail -E 'test(=the_push_waits_for_the_install)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked --no-tests=fail -E 'test(=the_runners_of_a_release)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked --no-tests=fail -E 'test(=the_signing_job_builds_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked --no-tests=fail -E 'test(=the_tap_gets_each_version_of_a_release)'` (round 5)
- exit 0: `mise exec -- pytest scripts/test_homebrew_cask.py::test_a_new_version` (round 5)
- exit 0: `mise exec -- pytest scripts/test_homebrew_cask.py::test_another_checksum_in_the_cask` (round 5)
- exit 0: `mise exec -- pytest scripts/test_homebrew_cask.py::test_no_checksum_file` (round 5)
- exit 0: `mise exec -- pytest scripts/test_homebrew_cask.py::test_a_checksum_for_another_system` (round 5)
- exit 0: `mise exec -- pytest scripts/test_homebrew_cask.py::test_the_first_cask` (round 5)
- exit 0: `mise exec -- pytest scripts/test_homebrew_cask.py::test_no_cask_on_both_branches` (round 5)
- exit 0: `mise exec -- pytest scripts/test_homebrew_cask.py::test_the_installed_program_is_the_one_of_the_release` (round 5)
- exit 0: `mise exec -- pytest scripts/test_homebrew_cask.py::test_the_installed_program_has_another_version` (round 5)
- exit 0: `mise exec -- pytest scripts/test_homebrew_cask.py::test_a_failed_install` (round 5)
- exit 0: `mise exec -- pytest scripts/test_homebrew_cask.py::test_the_same_version_again` (round 5)
- exit 0: `mise exec -- pytest scripts/test_homebrew_cask.py::test_the_signature_after_the_install` (round 5)
- exit 0: `mise exec -- pytest scripts/test_homebrew_cask.py::test_the_update_fails` (round 5)
- exit 0: `mise exec -- pytest scripts/test_release_tap.py::test_a_final_version` (round 5)
- exit 0: `mise exec -- pytest scripts/test_release_tap.py::test_a_test_version_goes_to_the_test_branch` (round 5)
- exit 0: `mise exec -- pytest scripts/test_release_tap.py::test_a_test_version_makes_the_test_branch` (round 5)
- exit 0: `mise exec -- pytest scripts/test_release_tap.py::test_an_older_version_is_refused` (round 5)
- exit 0: `mise exec -- pytest scripts/test_release_tap.py::test_nothing_to_push` (round 5)
- exit 0: `mise exec -- pytest scripts/test_release_tap.py::test_the_first_final_version` (round 5)
- exit 0: `mise exec -- pytest scripts/test_release_tap.py::test_the_tap_changed_after_the_update` (round 5)

## Dropped

None.

## Lens notes

- verify: R-14 is gone: the push to `test` uses a lease on the commit of the checkout, and an empty expected value if the branch did not exist. test_the_branch_changes_during_the_push and test_the_test_branch_appears_during_the_push fail with a plain --force.
- verify: R-15 is gone: test_a_failed_install now has the right program at the link, so only the status of `brew install` makes the script fail, and the test asserts that message.
- verify: ver-1 breaks the same sentence as R-16 with another input. R-16 named a commit on the branch `test` during a test version, and that input is now refused. The remaining input is a commit on the other branch in the same short window.
- verify: The practical effect of ver-1 is small: no commit is lost, and no user gets the branch `test`. It is a blocker because the requirement as written does not hold. A narrower sentence is enough to close it.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/release/spec.md","Requirement: The cask is installed before the push"],"The workflow SHALL install the updated cask on macOS with Apple silicon and on Linux with x86-64 before it pushes the cask."] | resolved | resolved in round 4 from fixed 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  |  | The install job runs the macOS program on macos-15. The standing requirement 'Each job of a release has a fixed machine' allows only seattle-macos or an ubuntu- label, and the delta does not modify it. |
| R-2 | 1 | 4 | blocker | deviates-design | unmet-requirement | ["artifact",["specs/release/spec.md","Scenario: The same version again"],"it does not call the update tool, and it compares the checksums as before"] | resolved | resolved in round 4 from fixed 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  | scope? in-change 0.89 | A test version whose tag is used again gets no cask: the branch `test` already has that version with the old checksums, so the script skips the update tool and then fails on the comparison. |
| R-3 | 1 | 4 | blocker | in-change | drift | ["artifact",["specs/release/spec.md","Requirement: Only the push to the tap gets the key of the app"],"**WHEN** a reader reads each workflow of a release"] | resolved | resolved in round 4 from fixed 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  |  | The list of release workflows is already written out in several tests of repo_config.rs. The new key test must read each workflow, and the Reuse row names no shared list, so the plan adds one more copy. |
| R-4 | 1 | 4 | blocker | in-change | drift | ["artifact",["specs/release/spec.md","Requirement: A test version stays away from the users of Homebrew"],"**GIVEN** the script of the task `release:tap`, with a local repository as the tap"] | resolved | resolved in round 4 from fixed 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  |  | The release:tap tests need a git command cut off from the developer's configuration. Two test files already have their own, and the plan names neither, so release_tasks.rs gets a third. |
| R-5 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The install with mise"],"`mise use -g github:mu-portal/mu-portal` finds the right archive with no option (F12)."] | resolved | resolved in round 4 from fixed 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  |  | D6 cites F12 for the mise command with no version, but F12 tried it with a named test version. Only test versions exist and mise hides them, so the command finds nothing yet, and the planned note covers Homebrew only. |
| R-6 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The job `push` writes to one branch"],"For `main`, the script reads the version of the cask there."] | resolved | resolved in round 4 from fixed 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  |  | No test runs `release:tap` for a final version while the main branch has no cask, which is the null case of I2 and the state of the first final version. The proof after the merge does not reach it, because it uses a test version. |
| R-7 | 1 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D3: The job `install` tries the cask on two systems"],"The job has two runs, on `macos-15` and on `ubuntu-24.04`."] | resolved | resolved in round 4 from fixed 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  | severity? blocker 0.67 | The job `install` runs the macOS program on `macos-15`, but the existing requirement gives the run of the macOS binary to `seattle-macos` and each other job to an `ubuntu-` label. The delta does not modify that requirement, and its test does not read the new workflow, so nothing shows the break. |
| R-8 | 1 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/repo_config.rs",2827] | resolved | resolved in round 4 from fixed 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  |  | The test that each action of a release names a full commit has a fixed list of four workflows, and no task adds release-tap.yml. So a tag in place of a commit for the action that reads the key of the app passes. |
| R-9 | 1 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/repo_config.rs",3132] | resolved | resolved in round 4 from fixed 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  |  | No job of a release may read the cache of mise, because each other job can write programs into it. The test of this rule has a fixed list of three workflows, and no task adds release-tap.yml, whose job `push` holds the token of the app. |
| R-10 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/release/spec.md","Scenario: The push waits"],"the job that pushes needs the job that installs, and has no condition"] | resolved | resolved in round 4 from fixed 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  |  | The scenario for I5 checks a condition on the push job only. A `continue-on-error` on the job `install` or on one of its steps makes a failed install count as a good one, and the planned test still passes. |
| R-11 | 1 | 4 | should-fix | in-change | drift | ["artifact",["design.md","D2: The job `cask` updates the cask of the tap"],"It adds the tap `mu-portal/tap`."] | resolved | resolved in round 4 from fixed 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  | severity? suggestion 0.61 | The tasks release:cask and release:cask-install each set up Homebrew on a runner: find brew, which Ubuntu has off the PATH, add the tap mu-portal/tap and trust the cask. The design names no shared place. |
| R-12 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"[The macOS machines of GitHub are busy] \\u2192 Only the cask comes later. The release is out already."] | resolved | resolved in round 4 from fixed 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  | severity? should-fix 0.63 | The mitigation for busy macOS machines says that the cask only comes later. The decision page says that a job that waits too long fails, so the cask does not come until the owner starts the job again. |
| R-13 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","D4: The job `push` writes to one branch"],"With no difference to the branch, it ends with status 0."] | resolved | resolved in round 4 from fixed 1a3a9c82a8f9b345e4e523d1282dccb3c44829da | 1 |  | severity? should-fix 0.62 | No scenario and no line of `Not covered` says what `release:tap` does for a test version if the tap has no branch `test`, for example after the owner deleted it. The comparison with the branch can then fail in place of making it. |
| R-14 | 4 | 5 | blocker | in-change | wrong-behaviour | ["path","mise.toml",768] | resolved | resolved in round 5 from fixed c40227b3c68e09ea17d692ce61e7590aef37c6e3 | 4 |  |  | For a test version, `release:tap` pushes to `test` with a plain `--force`. The comparison of the commits reads only the local copy of the checkout. So a commit that reaches the branch `test` after the checkout of the tap and before the push is overwritten with no error, although the requirement says that the push is refused. Two runs of test versions at the same time, or a change by the owner, reach this. |
| R-15 | 4 | 5 | blocker | in-change | false-test | ["path","scripts/test_homebrew_cask.py",382] | resolved | resolved in round 5 from fixed c40227b3c68e09ea17d692ce61e7590aef37c6e3 | 4 |  | severity? should-fix 0.76 | `test_a_failed_install` still passes if `install` ignores the exit status of `brew install`. The stand-in fails before it makes the link, so the later start of `bin/mu` raises FileNotFoundError, which `main` also turns into status 1. The test asserts only the status, so an install that fails after it made the link could pass with no test to show it. |
| R-16 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Each release updates the cask of Homebrew"] | fixed | a2740b837e1ad0cd149d5561ce4abd6d890cbdc9 | 5 |  |  | the requirement 'Each release updates the cask of Homebrew' is PARTIAL: The code breaks the sentence "IF the tap changed after the workflow read its cask, THEN the push SHALL be refused." Input: a test version, and a commit on the branch `test` after the job checked out the tap and before its push. The forced push succeeds and removes that commit (ver-1). Each scenario has a test that passed. |
| R-17 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The cask is installed before the push"] | resolved | resolved in round 5 from fixed c40227b3c68e09ea17d692ce61e7590aef37c6e3 | 4 |  |  | the requirement 'The cask is installed before the push' is PARTIAL: The code holds. The part "or a failed install, the script fails" of the scenario "The installed program is the one of the release" has only test_a_failed_install, which passes without the check of the install status (ver-2). |
| R-18 | 5 | 5 | blocker | in-change | unmet-requirement | ["path","mise.toml",771] | fixed | a2740b837e1ad0cd149d5561ce4abd6d890cbdc9 | 5 |  | severity? should-fix 0.66 | The push protects only the branch that it writes to. If the other branch of the tap changes after the checkout of the tap and before the push, the push succeeds, although the requirement refuses it. Example: a test version runs while a final version reaches `main`. The task compares the commits of both branches, but only in the local checkout. No commit is lost, but `test` then holds a cask that lacks the change on `main`. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261224-124657.663.yaml | 029924a1e6cf0b2a3db00745c8ff353a979805d9 | sha256:696a5064671ed7c93af8afbd30d9bf336143161208c57f8bcae6e866f7419f2f |
| .github/workflows/release-tap.yml | 5e438e5e01d5567dc958f44daed0813598683147 | sha256:a1a8769a50cf911b1ad6467ae138fc5c7ee60aae9843ef4c85bc29a5a4c83692 |
| .github/workflows/release.yml | 8d9eab1983ff4f655c1f02e844558b8eab3a8e7b | sha256:60289451efb54aa26018bebc732d67506f4125358ca381546c916b454f96be40 |
| CONTRIBUTING.md | 7bec4899f55032a7a8d2afa9c0106ebc2ff1f633 | sha256:493735c0400f00b97825d56b819c0af67e8451305db84a83d37c4b482d1ca4b2 |
| crates/mu-cli/tests/repo_config.rs | c67fe8505a52987bae007ab5171c7ac0cb9f42b0 | sha256:12b615327cba6bb928f303c31a262a9a106af1e4dade97d94c3802460bdcf292 |
| dist-workspace.toml | 09a1c9cb7da5571076d12148b35cdcc8b39c21ab | sha256:d8810d8c9e40aad470e4ce5f32cb855e96f8624e9274b309d997710738d45271 |
| docs/src/content/docs/contributing/changelog.md | f347ce1325f483e3ecb1a4cb102fbd8892f909b3 | sha256:ca920c985ff4e1bd89403659b96569b0cf6c7382d21f7a7a9a38b56c93f25f96 |
| docs/src/content/docs/contributing/release-tap.md | 807903edaf8a09241069c65b77f40180401406e6 | sha256:f1bbb646a4a7e71f2a85c7d31f6363c5a4c9e45ddb0b64d1c4f96f53ac79e9a2 |
| docs/src/content/docs/decisions/releases.md | 9c2c4cd12db71550fedbcdaa20787976c96c1652 | sha256:7a4c8877e0b46157864607460915e3ff3cc413cfb17369d50c22f011ecb53686 |
| docs/src/content/docs/guides/check-a-download.md | 7b3fe0a785e67da3a1029e15da7c5cd6bd9a75ab | sha256:52593a052b826e05c2ee0757cbb5cfdf987478db3e93eb8d8348726dd666ceb7 |
| docs/src/content/docs/guides/server.md | a60fbe61566bf320ccaf470609655a55cec29f17 | sha256:cd70960ce3fc2ef02fb577d6c05bdeea158079cf9f18775b36efd76e5fd8b642 |
| docs/src/content/docs/index.mdx | e4280ceaf6d297c596293cf810d7a1cdcc596f32 | sha256:5c7816198800404e94e089d0f462eaf9465aeaf37bd92b7a7059d15827fc08b1 |
| docs/src/content/docs/start/install.md | 2b12e6d072e015723b59d1f7f6c2d3a2f01094ab | sha256:c6ee7e00a253c173386466e8f25f1d649ca8216205e49809a40fe53204bd13dd |
| hk.pkl | c5a7632f0b76568c5e971c81bf5170808cef16bf | sha256:8871c52d6f93fc08fd48243f34af0b54a875750c12674c9e1484a507fbac011a |
| mise.toml | 94b73c0e1c524524a044213b808d1403bd88e88e | sha256:34f92a5a5253efe0ae1b11dcc05ad5d93eaf299849704750b685dc89a90c6858 |
| openspec/changes/release-install/.openspec.yaml | c0209471d4190fc3be60444d815e6a0aca5469ad |  |
| openspec/changes/release-install/clarify.md | 56462f46988d1fc8fee3cb1b38ca093d3dec357f |  |
| openspec/changes/release-install/design.md | 6472de327a4347a252d140cacd47d63c317826f1 |  |
| openspec/changes/release-install/explore.md | a6c7ed278960e5de137f5cdf8c643f2bcff1f13b |  |
| openspec/changes/release-install/proposal.md | 67ee604c5ae5b4e9df0b8ed7e64e8ec4d75098ca |  |
| openspec/changes/release-install/specs/release/spec.md | d5f0ca07dc706443fc1a4c56b23e4112ff6be693 |  |
| openspec/changes/release-install/tasks.md | sha256:54d59c9d63d55d19b5dfbb9ec4389c1fbfb040ccfb668ce037dc1ed7058b7558 |  |
| openspec/review.json | absent |  |
| renovate.json | bb9358451579e4d54353ec043e9f52c54a3bdc97 | sha256:1fa392d1f9ce0b9a2afda9c0bb945616b6904a043360d00485ea0731e45cbb7e |
| scripts/homebrew_cask.py | 94c888d7fc990fdc8811452bc4afae0f23b43ce4 | sha256:947523925ca16be641814a04142b1eb261b422c2bbfcd4bcb97b2f28bb484044 |
| scripts/test_homebrew_cask.py | 035ae1ec1cc9f44719c74a1fe36a074bf5242a86 | sha256:e0ff2d077e9b544cffacb2658df92b51ec0a058c7b05f79597502e7024e1c87c |
| scripts/test_release_tap.py | b1acbc5b7357143fa81de762b36342ba1ff31f93 | sha256:3d8bab97e0c45a47aa838d8ecfc39f4d62cf7dc47aa0f738d9ef437f3debc467 |

## Plan review (2026-12-24)

Verdict approve at head ded42633aec9b1d7ebf7219b41cc6be69805b266.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
