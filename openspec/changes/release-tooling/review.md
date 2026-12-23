---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-23T15:02:05+00:00
head: 007d8175656aab58d8500a6312b75aced7040020
round: 3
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
| R-16 | verify | blocker | in-change | ver-1.1: Task 3.4 is not done. It is the proof on GitHub, before the merge, that the three builds and the four jobs of the check pass, and it is not under the Post-merge heading.; ver-2.2: Task 3.4, the proof of the workflow on GitHub before the merge, is not done: its box is open, and it is not under the Post-merge heading. | tasks.md > 3. The start and the check of the binaries — "- [ ] 3.4 Prove the workflow on GitHub before the merge." | ver-1.1: Confirm that the proof run passed its three builds and four check jobs, and that no new release or tag exists. Then run `mise run lint:release` and tick task 3.4. If the run did not pass, repair the cause and repeat the proof.; ver-2.2: Confirm that the three builds and the four jobs of the check passed in the proof run and that no release and no tag exists after it. Then run `mise run lint:release` and tick task 3.4. |  |  | unmet-requirement |
| R-17 | verify | blocker | in-change | release:verify lists only the files inside the directory mu-portal-<target> of the unpacked archive. An archive with another file at its root, such as install.sh beside that directory, passes the check and can be published. | mise.toml:334 — "files="$(cd "$work" && find "$name" ! -type d \| LC_ALL=C sort)"" | Unpack into an empty directory of its own under $work and list every file there, or compare the list of `tar -tzf`. Add a case to a_bad_archive with a file beside the directory mu-portal-<target>. |  |  | unmet-requirement |
| R-18 | verify | blocker | in-change | the requirement 'Each binary runs before a release is published' is PARTIAL: The scenario A bad archive says: "WHEN the checksum differs, a file is missing or another file is in the archive THEN the script fails and names the reason". An archive with install.sh at its root, beside the directory mu-portal-<target>, exits with status 0, because the script lists only the files under that directory. The test puts its other file inside the directory only. Each other scenario holds in the code and in its test. | review > requirement — "Each binary runs before a release is published" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 5c2f35f088c49da8478e67e22e3d8a9672f958da | 77ca432916bf52e1299679f52e505258f5bdf49bf0fcb3c4eba3cef5e73094ed | 397ffee1550b | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | a544d10f6480dceeb6d2799c64e1433abc36d91c4fbffa3fceb4068feb09405c | d73816cb5481 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 007d8175656aab58d8500a6312b75aced7040020 | 2ce73d34d72a66e64e6cb3e9360d3422245cbf746ca0e8539f832245e1f60dc3 | d73816cb5481 | changes-requested | 3 | 0 | 0 | 15 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| CI runs the tasks | MET | .github/workflows/release-start.yml:42 — "- run: mise run release:start"; .github/workflows/release-verify.yml:31 — "- run: mise run release:gate"; .github/workflows/release-verify.yml:60 — "- run: mise run release:verify"; crates/mu-cli/tests/repo_config.rs:866 — "files.filter(\|(name, _)\| name != GENERATED_WORKFLOW)"; crates/mu-cli/tests/repo_config.rs:878 — "assert_eq!(steps_that_are_not_tasks(&workflow, &mise), none, "{name}");"; crates/mu-cli/tests/repo_config.rs:907 — "assert_eq!(releases_in_workflow(&workflow, &releases), none, "{name}");" |  | 3 |
| A release holds one archive for each platform | MET | dist-workspace.toml:11 — "targets = ["aarch64-apple-darwin", "x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl"]"; crates/mu-cli/dist.toml:3 — "name = "mu-portal""; crates/mu-cli/tests/repo_config.rs:2628 — "assert_eq!(settings["unix-archive"].as_str(), Some(".tar.gz"));"; crates/mu-cli/tests/repo_config.rs:2630 — "assert_eq!(settings["installers"].as_array().map(Vec::len), Some(0));" |  | 3 |
| Release builds run on the machines of GitHub | MET | dist-workspace.toml:25 — "global = "ubuntu-24.04""; .github/workflows/release-verify.yml:46 — "runner: macos-15"; .github/workflows/release.yml:53 — "runs-on: "ubuntu-24.04""; crates/mu-cli/tests/repo_config.rs:2695 — "(runner.starts_with("ubuntu-") \|\| runner.starts_with("macos-"))" |  | 3 |
| The release workflow follows its settings | MET | mise.toml:195 — "run = "dist generate --check""; hk.pkl:44 — "check = "mise run lint:release""; .github/workflows/ci.yml:99 — "- run: mise run hooks:check"; crates/mu-cli/tests/repo_config.rs:2638 — "assert_eq!(commands, ["dist generate --check"]);"; crates/mu-cli/tests/repo_config.rs:2648 — "assert!(step.contains("check = \\"mise run lint:release\\""), "{step}");"; crates/mu-cli/tests/repo_config.rs:2663 — "release_settings()["cargo-dist-version"]," |  | 3 |
| Each action of a release has a fixed commit | MET | dist-workspace.toml:39 — "[dist.github-action-commits]"; renovate.json:67 — "(?<currentDigest>[0-9a-f]{40})"; crates/mu-cli/tests/repo_config.rs:2731 — "None => used.split_once('@').is_some_and(\|(_, at)\| is_commit(at)),"; crates/mu-cli/tests/repo_config.rs:2780 — "assert!(ignored.iter().any(\|path\| path == RELEASE_WORKFLOW));" |  | 3 |
| A pushed tag starts a release | MET | .github/workflows/release-start.yml:9 — "tags: ["v*"]"; mise.toml:295 — "address="$(gh workflow run release.yml --ref="$RELEASE_REF" -f tag="$RELEASE_TAG")""; mise.toml:302 — "gh run watch "$run" --exit-status --compact --interval 30"; crates/mu-cli/tests/release_tasks.rs:224 — "assert_eq!(calls[1][..4], ["run", "watch", "4217", "--exit-status"]);"; crates/mu-cli/tests/release_tasks.rs:230 — "assert!(!output.status.success(), "{output:?}");"; crates/mu-cli/tests/release_tasks.rs:243 — "assert_eq!(tools.calls("gh").len(), 1, "{answer}: no wait");" |  | 3 |
| A button starts a release or a dry run | MET | .github/workflows/release.yml:47 — "default: dry-run"; .github/workflows/release.yml:58 — "publishing: ${{ inputs.tag && inputs.tag != 'dry-run' }}"; crates/mu-cli/tests/repo_config.rs:2672 — "assert_eq!(on.keys().collect::<Vec<_>>(), ["workflow_dispatch"]);"; crates/mu-cli/tests/repo_config.rs:2674 — "assert_eq!(tag["default"], "dry-run");" |  | 3 |
| A change of a release file starts a dry run | MET | .github/workflows/release-start.yml:12 — "- dist-workspace.toml"; .github/workflows/release-start.yml:35 — "if: github.event_name == 'push' \|\| github.event.pull_request.head.repo.full_name == github.repository"; crates/mu-cli/tests/repo_config.rs:2864 — "assert_eq!(paths, expected);"; crates/mu-cli/tests/repo_config.rs:2882 — ""${{ github.event_name == 'push' && github.ref_name \|\| 'dry-run' }}"" |  | 3 |
| A final version comes from a checked commit of main | MET | mise.toml:265 — "[ "$tagged" = "$RELEASE_COMMIT" ] \|\| refuse"; mise.toml:276 — "identical \| behind) ;;"; mise.toml:284 — "[ "$result" = success ] \|\| refuse "The check ci-ok of $RELEASE_COMMIT did not pass: $result""; .github/workflows/release-verify.yml:31 — "- run: mise run release:gate"; crates/mu-cli/tests/release_tasks.rs:73 — "fails_naming(&output, &["A final version comes from main"]);"; crates/mu-cli/tests/release_tasks.rs:87 — "fails_naming(&output, &["ci-ok"]);"; crates/mu-cli/tests/release_tasks.rs:153 — "fails_naming(&output, &[tag, OTHER_COMMIT]);"; crates/mu-cli/tests/repo_config.rs:2813 — "assert_eq!(strings(&start["depends"]), ["release:gate"]);" |  | 3 |
| Each binary runs before a release is published | PARTIAL | mise.toml:334 — "files="$(cd "$work" && find "$name" ! -type d \| LC_ALL=C sort)""; mise.toml:369 — "alone server start --server "$socket" --config "$work/config""; crates/mu-cli/tests/release_tasks.rs:361 — "assert_eq!(archive.server_verbs(), ["start", "status", "stop"]);"; crates/mu-cli/tests/release_tasks.rs:380 — "fails_naming(&more.pack().verify(&[]), &["other files", "install.sh"]);" | The scenario A bad archive says: "WHEN the checksum differs, a file is missing or another file is in the archive THEN the script fails and names the reason". An archive with install.sh at its root, beside the directory mu-portal-<target>, exits with status 0, because the script lists only the files under that directory. The test puts its other file inside the directory only. Each other scenario holds in the code and in its test. | 3 |

## Post-merge proofs

| task | requirements | reviewed | ran | exit | commit |
|---|---|---|---|---|---|
| 6.1 | A pushed tag starts a release; A release holds one archive for each platform; Each binary runs before a release is published | gh release view v0.2.0-rc.1 --json isPrerelease,assets --jq '.isPrerelease and ([.assets[].name \| select(endswith(".tar.gz"))] \| length == 3)' \| grep -qx true |  |  |  |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Workflow steps | crates/mu-cli/tests/repo_config.rs: ci_steps_are_tasks | covered | pass | 3 |
| No tool release in the workflow | crates/mu-cli/tests/repo_config.rs: ci_states_no_tool_release | covered | pass | 3 |
| The settings name the archives | crates/mu-cli/tests/repo_config.rs: settings_name_the_archives | covered | pass | 3 |
| The runners of a release | crates/mu-cli/tests/repo_config.rs: release_runs_on_the_machines_of_github | covered | pass | 3 |
| A task compares the two | crates/mu-cli/tests/repo_config.rs: lint_release_compares_the_workflow_with_the_settings | covered | pass | 3 |
| A hook step runs the task | crates/mu-cli/tests/repo_config.rs: a_hook_step_checks_the_release_workflow | covered | pass | 3 |
| One release of dist | crates/mu-cli/tests/repo_config.rs: one_release_of_dist | covered | pass | 3 |
| The actions of the workflows | crates/mu-cli/tests/repo_config.rs: each_action_of_a_release_has_a_commit | covered | pass | 3 |
| Renovate reads the settings | crates/mu-cli/tests/repo_config.rs: renovate_reads_the_release_settings | covered | pass | 3 |
| A tag starts the workflow | crates/mu-cli/tests/release_tasks.rs: a_tag_starts_the_workflow | covered | pass | 3 |
| The release workflow fails | crates/mu-cli/tests/release_tasks.rs: the_release_workflow_fails | covered | pass | 3 |
| No run to wait for | crates/mu-cli/tests/release_tasks.rs: no_run_to_wait_for | covered | pass | 3 |
| The start by hand | crates/mu-cli/tests/repo_config.rs: the_button_starts_a_dry_run_by_default | covered | pass | 3 |
| The files that start a dry run | crates/mu-cli/tests/repo_config.rs: a_release_file_starts_a_dry_run | covered | pass | 3 |
| A pull request publishes nothing | crates/mu-cli/tests/repo_config.rs: a_pull_request_is_a_dry_run | covered | pass | 3 |
| A checked commit of main | crates/mu-cli/tests/release_tasks.rs: a_checked_commit_of_main | covered | pass | 3 |
| A commit outside main | crates/mu-cli/tests/release_tasks.rs: a_commit_outside_main | covered | pass | 3 |
| A check that did not pass | crates/mu-cli/tests/release_tasks.rs: a_check_that_did_not_pass | covered | pass | 3 |
| GitHub gives no answer | crates/mu-cli/tests/release_tasks.rs: gate_fails_with_no_answer | covered | pass | 3 |
| A dry run | crates/mu-cli/tests/release_tasks.rs: a_dry_run | covered | pass | 3 |
| A test version | crates/mu-cli/tests/release_tasks.rs: a_test_version | covered | pass | 3 |
| A tag on another commit | crates/mu-cli/tests/release_tasks.rs: a_tag_on_another_commit | covered | pass | 3 |
| A tag that is no version | crates/mu-cli/tests/release_tasks.rs: a_tag_that_is_no_version | covered | pass | 3 |
| The gate runs two times | crates/mu-cli/tests/repo_config.rs: the_gate_runs_two_times, the_publishing_waits_for_the_checks | covered | pass | 3 |
| One run for each target | crates/mu-cli/tests/repo_config.rs: each_target_has_one_run | covered | pass | 3 |
| A good archive | crates/mu-cli/tests/release_tasks.rs: a_good_archive | covered | pass | 3 |
| A bad archive | crates/mu-cli/tests/release_tasks.rs: a_bad_archive | partial | pass | 3 |
| A wrong build | crates/mu-cli/tests/release_tasks.rs: a_wrong_build | covered | pass | 3 |
| A Linux binary that is not static | crates/mu-cli/tests/release_tasks.rs: a_linux_binary_that_is_not_static | covered | pass | 3 |
| A server that does not work | crates/mu-cli/tests/release_tasks.rs: a_server_that_does_not_work | covered | pass | 3 |
| No other server is touched | crates/mu-cli/tests/release_tasks.rs: verify_names_its_own_server | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `mise run lint:release` (round 3)
- exit 0: `mise run lint:actions && cargo nextest run -p mu-cli --test repo_config --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked` (round 3)
- exit 0: `mise exec -- dist plan` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked --no-run` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked && mise run lint:actions` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked && mise run lint:actions` (round 3)
- exit 0: `PR_TITLE="feat: publish binaries with each release" mise run lint:change-note` (round 3)
- exit 0: `mise run docs:check` (round 3)
- exit 0: `mise run check && mise run hooks:check` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=settings_name_the_archives)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=lint_release_compares_the_workflow_with_the_settings)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=a_hook_step_checks_the_release_workflow)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=one_release_of_dist)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=the_button_starts_a_dry_run_by_default)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=release_runs_on_the_machines_of_github)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=each_action_of_a_release_has_a_commit)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=renovate_reads_the_release_settings)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=the_gate_asks_for_the_required_check)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=each_target_has_one_run)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=the_gate_runs_two_times)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=the_publishing_waits_for_the_checks)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=a_release_file_starts_a_dry_run)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=a_pull_request_is_a_dry_run)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_steps_are_tasks)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_states_no_tool_release)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_checked_commit_of_main)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_commit_outside_main)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_check_that_did_not_pass)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=gate_fails_with_no_answer)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_dry_run)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_test_version)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_tag_on_another_commit)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_tag_that_is_no_version)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_tag_starts_the_workflow)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=the_release_workflow_fails)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=no_run_to_wait_for)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_good_archive)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_bad_archive)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_wrong_build)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_linux_binary_that_is_not_static)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_server_that_does_not_work)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=verify_names_its_own_server)'` (round 3)

## Dropped

None.

## Lens notes

- verify: Each read check of tasks 4.1, 4.2 and 4.3 holds: changelog.md, releases.md, README.md, index.md, SECURITY.md and build.md make their statements.
- verify: At head, dist-workspace.toml has pr-run-mode = "skip" and no cache-builds, and release.yml has the start by hand as its only trigger. So the two values of the proof of task 3.4 are taken back. The review read no record of the result of the run.
- verify: The two numbers of task 3.5 go into the pull request, which this review did not read.
- verify: The tests of the settings and the workflows in repo_config.rs read files that GitHub, dist, hk or Renovate execute. This review counts those files as code of the project, as the rule on tests in openspec/config.yaml does, and raises no not-our-code finding for them.
- verify: The new tests start no background work and use no wait helper, so there is no wait to prove.
- verify: The tests of repo_config.rs that read dist-workspace.toml, renovate.json, hk.pkl and the workflows got no not-our-code finding. These files are what the change builds, their scenarios state what they hold, and the OpenSpec context of the project lists its configuration as a subject of its tests.
- verify: release_runs_on_the_machines_of_github does not read release.yml itself. A runner edited there by hand fails lint:release, and a runner from the settings fails the test.
- verify: unlisted-edge: a pushed tag with a slash, such as v0/x, does not match the pattern v* of release-start.yml, so no run reports it. The gate refuses such a tag in any case.
- verify: No test reads the trigger push.tags of release-start.yml, or the values RELEASE_TAG and RELEASE_COMMIT of the gate job in release-verify.yml. No scenario asks for them, and the values at head are right.
- verify: The stand-in for gh prints the answers after the --jq filter, so no test runs the two filters of release:gate. Task 2.2, which is ticked, runs them by hand with the real gh.
- verify: Batch 1 reads the read checks of tasks.md, so this batch did not judge them.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | false-test | ["artifact",["specs/release/spec.md","Scenario: Two releases of dist"],"**THEN** the test reports the difference"] | resolved | resolved in round 3 from fixed e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  |  | The THEN step of the scenario Two releases of dist says what a test reports, so only a test of that test can decide it. |
| R-2 | 1 | 3 | blocker | in-change | false-test | ["artifact",["specs/release/spec.md","Scenario: An action with a tag"],"**THEN** the test reports the action"] | resolved | resolved in round 3 from fixed e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  |  | The THEN step of the scenario An action with a tag says what a test reports, so only a test of that test can decide it. |
| R-3 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D6: Each binary runs on its own platform"],"A commit with `-dirty` is no start of the commit, so it fails."] | resolved | resolved in round 3 from fixed e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  |  | pap-1: D6 and task 1.4 look for `-dirty` in `mu version --verbose`, but that output marks a dirty build as `<commit> (dirty)`. Only plain `mu version` prints `-dirty`. So the check of task 1.4 passes for a dirty build. A script that reads the first word after `commit:` accepts a dirty build too, while a stand-in that prints `-dirty` keeps its test green.; ped-4: The dirty case of the check uses a mark that `mu version --verbose` never prints: it prints the commit and then ` (dirty)`. A script that reads the first word accepts a dirty build, and the planned test stays green. |
| R-4 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: A small workflow starts dist"],"`dist-workspace.toml`, `crates/mu-cli/dist.toml`, `crates/mu-cli/build.rs`, `.cargo/config.toml`"] | resolved | resolved in round 3 from fixed e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  |  | The list of paths names `crates/mu-cli/build.rs` only. The build script compiles a second file, `crates/mu-cli/build/commit_inputs.rs`, so a pull request that changes that part starts no dry run. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Reuse"],"a rule is a function over the text of a file, and one test runs it on the real file and on bad ones"] | resolved | resolved in round 3 from fixed e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  |  | The plan runs each rule function of release_config.rs on bad texts too, which tests the test helper and no scenario needs beyond the two of ped-1 and ped-2. |
| R-6 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: Each binary runs on its own platform"],"Each call has `--server unix://<directory>/s.sock` and a home directory in the new directory."] | resolved | resolved in round 3 from fixed e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  |  | A home directory in the temporary directory does not isolate the started server. MU_JOURNAL_FILE and XDG_DATA_HOME win over HOME, so a run by hand with one of them set opens the real journal of the user with the new build. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/release/spec.md","Requirement: A final version comes from a checked commit of main"],"THEN the release SHALL stop, unless its commit is on `main` and the check `ci-ok` of that commit passed."] | resolved | resolved in round 3 from fixed e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  | severity? blocker 0.76 | The gate checks the commit of the run and never the commit of an existing tag. If `v0.2.0` already names a commit outside `main` and the owner presses the button on `main`, the gate passes and the final release is attached to the bad tag, because `gh release create` uses its target commit only for a new tag. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["explore.md","Facts"],"the publishing job counts a skipped build as good"] | resolved | resolved in round 3 from fixed e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  | severity? blocker 0.62 | The publishing job of dist counts a skipped job as good, and I3 rules out only jobs of the kind `plan-jobs`. A job condition or `continue-on-error` in release-verify.yml then lets a release out with no gate or no run of the binaries, and no planned test sees it. |
| R-9 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D6: Each binary runs on its own platform"],"A static binary has none, so a name is a failure."] | resolved | resolved in round 3 from fixed e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  |  | Step 4 of the check refuses a Linux binary that names a program loader, but no scenario holds this case, and task 3.1 plans one test for each scenario only. The refusal can break with every test green. |
| R-10 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D5: The gate"],"If the answer is not `identical` or `behind`, the commit is not on `main`, and it fails."] | resolved | resolved in round 3 from fixed e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  |  | The gate compares the answer of GitHub with `identical` or `behind`, and the plan names no test of each answer. One test with `identical` and one with `diverged` stay green for a gate that refuses an older commit of `main` or accepts `ahead`, a commit on top of `main` that never merged. |
| R-11 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"follow the pattern of `crates/mu-cli/tests/repo_config.rs`: a rule is a function over the text of a file"] | resolved | resolved in round 3 from fixed e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  |  | release_config.rs copies the style of repo_config.rs but cannot call its private readers of mise tasks, hk steps, workflows, Renovate managers and commit ids. The plan names no shared home, so they get written again. |
| R-12 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D5: The gate"],"It asks for the newest check runs with the name `ci-ok` of the commit."] | resolved | resolved in round 3 from fixed e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  |  | The gate states the required check name ci-ok again, and nothing ties it to the ruleset of main. After a rename, the gate refuses each final version while the stand-in tests still pass. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D9: The documentation"],"That stays true, so the page needs no edit."] | resolved | resolved in round 3 from fixed e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  | severity? should-fix 0.83 | D9 says that contributing/build.md needs no edit, and it looks only at the sentence on ci.yml. The same page lists the checks of the hook before a commit, and D2 adds the step `lint:release` to that hook. So the list is incomplete after the change. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D9: The documentation"],"`README.md`: the sentence on the binaries says that the project publishes test versions only."] | resolved | resolved in round 3 from fixed e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  | severity? should-fix 0.68 | D9 names README.md as the place of the sentence on the binaries, but the first page of the site and SECURITY.md hold the same sentence, and no task changes them. After the first test version both are wrong. The support rule of SECURITY.md also ends when the project publishes a binary, and it names no rule for that time. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D6: Each binary runs on its own platform"],"On Linux, it looks for the name of a program loader in the binary. A static binary has none"] | resolved | resolved in round 3 from fixed e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5 | 1 |  | severity? should-fix 0.68 | The static-link check searches the binary for a loader name. readelf reports the program interpreter header of an ELF file directly, and D6 does not name it. |
| R-16 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","3. The start and the check of the binaries"],"- [ ] 3.4 Prove the workflow on GitHub before the merge."] | fixed | 9a24ae4e3d574507a0e5bc96c8f43acf39e05fae | 3 |  |  | ver-1.1: Task 3.4 is not done. It is the proof on GitHub, before the merge, that the three builds and the four jobs of the check pass, and it is not under the Post-merge heading.; ver-2.2: Task 3.4, the proof of the workflow on GitHub before the merge, is not done: its box is open, and it is not under the Post-merge heading. |
| R-17 | 3 | 3 | blocker | in-change | unmet-requirement | ["path","mise.toml",334] | fixed | fc2dfe2a24c41e25477832d605392abd0e95e3ae | 3 |  |  | release:verify lists only the files inside the directory mu-portal-<target> of the unpacked archive. An archive with another file at its root, such as install.sh beside that directory, passes the check and can be published. |
| R-18 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Each binary runs before a release is published"] | fixed | fc2dfe2a24c41e25477832d605392abd0e95e3ae | 3 |  |  | the requirement 'Each binary runs before a release is published' is PARTIAL: The scenario A bad archive says: "WHEN the checksum differs, a file is missing or another file is in the archive THEN the script fails and names the reason". An archive with install.sh at its root, beside the directory mu-portal-<target>, exits with status 0, because the script lists only the files under that directory. The test puts its other file inside the directory only. Each other scenario holds in the code and in its test. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .cargo/config.toml | 866ee4a1b530c268c9259e644692a5cb42d13b51 | sha256:0676e2ed31ffae3138ae631ac2760d93fdac54bd3ad7eb9a32ab60e032aec2e1 |
| .changes/unreleased/Added-20261223-092654.893.yaml | 81f1f3d57b6f9639514928a4a465e6b456be9413 | sha256:3283214a6bddec471faf93abc3a667b33e91b83fb4bbf680b4c201e556f7b512 |
| .github/actionlint.yaml | a92c1eca23aceb06ca6126225cf2f0e83e53b2de | sha256:68406ed7ed22c8cc390e1b7c7d61c38df1f77c87bd621f3e33776d75f2699db1 |
| .github/build-setup.yml | 980d608775ae747f8fe05effb43f2679f948d17f | sha256:9ce4b4948ea5670f9aef7343b10655912eb9ba6b7f2b0b456cf9743c8234f635 |
| .github/workflows/release-start.yml | 8c24eca814df7635fa65d207b665d3a950b30fd7 | sha256:68fd5d71412034f46455e5e828528e4c75c86155d6b509a64c6580adf77d8722 |
| .github/workflows/release-verify.yml | 1fbec60132dee859f973f3900a06a37f223e0c29 | sha256:d2904794ed47f50c442e1ff8a68d5ad158f87450b1aee44d3a0ab4efe3eca205 |
| .github/workflows/release.yml | c6333f51bfc7b89d58c9e382bda9fa21c75301e7 | sha256:52cf796738d369fea3d4e96736652e2c4709e14883cb561727a4c679e3758787 |
| README.md | 8a0ffdee6589e2d073451b422abd9486c3a45ad3 | sha256:868ec9dc26128b5cdc67e6ef0fe3bd08c120f5211d34dd133044ccca22a39c23 |
| SECURITY.md | 3963cfc27d81c0f92885a1a197d35ad9bb822bee | sha256:81fc57785e011b9998574b5ad493fff70aed7d282abb0f52765f63d1183a3bcc |
| crates/mu-cli/dist.toml | b78a46e9d387fb88fe968822ea5b9a715510d73c | sha256:b48a9292c7b94c09ab2ff30a72df474296411ba56e0f3f512b3107848120409c |
| crates/mu-cli/tests/release_tasks.rs | cbccfc5730a17534664e26f39af1ebf5cfc061e5 | sha256:8b6edcb2d6faf7defaece06ad9ca95613d038c5e37041104c6a60e7e07b21da3 |
| crates/mu-cli/tests/repo_config.rs | d1b4e4ad0b03d92e09e4856c78874926ff58f3b2 | sha256:88c462e9f403a533a6159f86c019973828ab6074f5dda8f471643854d66e03a1 |
| dist-workspace.toml | 6c9664d791b94cd30d77c461d2495acad6bb5b78 | sha256:cb11a2b9c8e2c468468c3e54e28722c8d8ff295bc169e9d60f7b90adf54d1dc0 |
| docs/src/content/docs/contributing/build.md | 8b937d180ce4e295ef8487f1b8de05c91ea4b9d1 | sha256:5541599015423985577a0429eeab93afb6a332558667bdbaaa459c147ff8fe65 |
| docs/src/content/docs/contributing/changelog.md | 4e3d2500a6a06406f0e26ac4b0c33301601d6fd1 | sha256:3b50a39e6ba48606dae4be8d8ebf0f474e449b06d3d8347b7e85b16ca5136129 |
| docs/src/content/docs/decisions/releases.md | 9acbb653383e0883f3f8bd0accd9a68d74a097a3 | sha256:cb0802594a48e69551f2bbc1eb5a7846398506588c2dd0fefec135d5bad7114f |
| docs/src/content/docs/index.md | 33155ef8328f8f34ab929b1243e376e45ef3e427 | sha256:b005ad31801a17906ded2f7158ebd716c756fb163c0c0ffaa0dfbdc52a95079b |
| hk.pkl | b2e49cf819436f2222d9e220c4774955af5f007d | sha256:74f920e19eaba42f9815ee684323ac19d5a70e7032d4f7152fa7b04539d2e3ed |
| mise.toml | 498bb7a99e2e342329a80ccdbd21366450405b0c | sha256:efc1b6ec0c0e77c5d5832875ecadd14fb5bf08cede6082ac9492cb8ef07c93a0 |
| openspec/changes/release-tooling/.openspec.yaml | 69f29c368a97377cf152b5364babdb14286305c0 |  |
| openspec/changes/release-tooling/clarify.md | 7eff5c32381b4ba2e22f800889f1e78b2c8c2313 |  |
| openspec/changes/release-tooling/design.md | 688b976c877a52f5a163e84c3630541d88bebe55 |  |
| openspec/changes/release-tooling/explore.md | 2776c88cd5774ac6aab768211e1bc9a481311aaf |  |
| openspec/changes/release-tooling/proposal.md | 68a62c7fa02caf53f2adb4ea807279ffab47fd3d |  |
| openspec/changes/release-tooling/specs/developer-workflow/spec.md | 6ae1a34554d1d64663f4f6196064bb563df3fb8b |  |
| openspec/changes/release-tooling/specs/release/spec.md | 0b0c07fddc9d9d44efd23f37b2205639e54e8e84 |  |
| openspec/changes/release-tooling/tasks.md | sha256:50d97a062a5dbd7dab8621682e6a6b22d6cd8fe00df9b55b8e9b974c0323460c |  |
| openspec/review.json | absent |  |
| renovate.json | 016cdfc367472aaf42557af927fbbb4ca393b60f | sha256:f49a5940e8ff7774b50d1bcf44e95088b8cd96b3ec01f68d4fc4c98f9582e668 |

## Plan review (2026-12-23)

Verdict approve at head e75c7c9e71168ecb421d3b930f9a0ecfae87bfd5.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
