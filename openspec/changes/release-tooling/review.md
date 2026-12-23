---
verdict: approve
phase: implementation
reviewed_at: 2026-12-23T18:59:07+00:00
head: 79d3189c1f19e1dcb2e9e3d232b938af61a7d615
round: 6
next_id: 21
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
| 4 | implementation | pass | e44dfa827fcf70a6d392f809d36c78b39ac663c6 | d264d0c837e2950c94ea33458f83b9526df052e19ee02b8726d9176bb584f464 | 17bdd7da9170 | approve | 0 | 0 | 0 | 3 |  |
| 5 | implementation | pass | 8bafbfc36f007f47f821c2c60b8b6df4ca3e9df0 | 9d0db09bcf974118e06395ca1d5838bb277720e6e411c08b0eb37ee624e8057e | e4f3836f815b | approve-with-notes | 2 | 0 | 0 | 0 |  |
| 6 | implementation | narrow | 79d3189c1f19e1dcb2e9e3d232b938af61a7d615 | 9d0db09bcf974118e06395ca1d5838bb277720e6e411c08b0eb37ee624e8057e | e4f3836f815b | approve | 0 | 0 | 0 | 2 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| CI runs the tasks | MET | .github/workflows/release-start.yml:43 — "- run: mise run release:start"; .github/workflows/release-verify.yml:33 — "- run: mise run release:gate"; .github/workflows/release-verify.yml:64 — "- run: mise run release:verify"; mise.toml:289 — "[tasks."release:start"]"; crates/mu-cli/tests/repo_config.rs:866 — "files.filter(\|(name, _)\| name != GENERATED_WORKFLOW)"; crates/mu-cli/tests/repo_config.rs:878 — "assert_eq!(steps_that_are_not_tasks(&workflow, &mise), none, "{name}");"; crates/mu-cli/tests/repo_config.rs:907 — "assert_eq!(releases_in_workflow(&workflow, &releases), none, "{name}");" |  | 6 |
| A release holds one archive for each platform | MET | dist-workspace.toml:11 — "targets = ["aarch64-apple-darwin", "x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl"]"; crates/mu-cli/dist.toml:3 — "name = "mu-portal""; crates/mu-cli/tests/repo_config.rs:2615 — "assert_eq!(settings["installers"].as_array().map(Vec::len), Some(0));" |  | 5 |
| Each job of a release has a fixed machine | MET | dist-workspace.toml:28 — "aarch64-apple-darwin = "seattle-macos""; .github/workflows/release-verify.yml:47 — "runner: seattle-macos"; crates/mu-cli/tests/repo_config.rs:2702 — "assert_eq!(runner, MACOS_MACHINE);" |  | 5 |
| The release workflow follows its settings | MET | mise.toml:195 — "run = "dist generate --check""; hk.pkl:44 — "check = "mise run lint:release""; dist-workspace.toml:8 — "cargo-dist-version = "0.34.0""; crates/mu-cli/tests/repo_config.rs:2623 — "assert_eq!(commands, ["dist generate --check"]);"; crates/mu-cli/tests/repo_config.rs:2625 — "assert!(!release_settings().contains_key("allow-dirty"));"; crates/mu-cli/tests/repo_config.rs:2633 — "assert!(step.contains("check = \\"mise run lint:release\\""), "{step}");"; crates/mu-cli/tests/repo_config.rs:2648 — "release_settings()["cargo-dist-version"]," |  | 6 |
| Each action of a release has a fixed commit | MET | dist-workspace.toml:41 — "[dist.github-action-commits]"; renovate.json:29 — ""/^\\\\.github/build-setup\\\\.yml$/""; crates/mu-cli/tests/repo_config.rs:2761 — "assert!(holds, "{path}: {used}");"; crates/mu-cli/tests/repo_config.rs:2808 — "assert!(ignored.iter().any(\|path\| path == RELEASE_WORKFLOW));" |  | 5 |
| A pushed tag starts a release | MET | .github/workflows/release-start.yml:10 — "tags: ["v*"]"; mise.toml:298 — "address="$(gh workflow run release.yml --ref="$RELEASE_REF" -f tag="$RELEASE_TAG")" \|\| address="""; mise.toml:305 — "gh run watch "$run" --exit-status --compact --interval 30 \|\| {"; mise.toml:312 — "if [ "$built" != "$RELEASE_COMMIT" ]; then"; crates/mu-cli/tests/release_tasks.rs:250 — "assert_eq!(calls[1][..4], ["run", "watch", "4217", "--exit-status"]);"; crates/mu-cli/tests/release_tasks.rs:263 — "fails_naming(&output, &[&other, COMMIT]);"; crates/mu-cli/tests/release_tasks.rs:273 — "fails_naming(&output, &["can still go out"]);"; crates/mu-cli/tests/release_tasks.rs:287 — "assert_eq!(tools.calls("gh").len(), 1, "{answer}: no wait");" |  | 6 |
| A button starts a release or a dry run | MET | .github/workflows/release.yml:47 — "default: dry-run"; .github/workflows/release.yml:58 — "publishing: ${{ inputs.tag && inputs.tag != 'dry-run' }}"; crates/mu-cli/tests/repo_config.rs:2659 — "assert_eq!(tag["default"], "dry-run");" |  | 5 |
| A change of a release file starts a dry run | MET | .github/workflows/release-start.yml:36 — "if: github.event_name == 'push' \|\| github.event.pull_request.head.repo.full_name == github.repository"; .github/workflows/release-start.yml:46 — "RELEASE_TAG: ${{ github.event_name == 'push' && github.ref_name \|\| 'dry-run' }}"; crates/mu-cli/tests/repo_config.rs:2945 — "assert_eq!(paths, expected);" |  | 5 |
| A final version comes from a checked commit of main | MET | mise.toml:266 — "[ "$tagged" = "$RELEASE_COMMIT" ] \|\| refuse "The tag $tag exists on the commit $tagged, not on $RELEASE_COMMIT""; mise.toml:277 — "identical \| behind) ;;"; mise.toml:285 — "[ "$result" = success ] \|\| refuse "The check ci-ok of $RELEASE_COMMIT did not pass: $result""; mise.toml:291 — "depends = ["release:gate"]"; .github/workflows/release-verify.yml:26 — "needs: run"; crates/mu-cli/tests/release_tasks.rs:79 — "fails_naming(&output, &["A final version comes from main"]);"; crates/mu-cli/tests/release_tasks.rs:93 — "fails_naming(&output, &["ci-ok"]);"; crates/mu-cli/tests/release_tasks.rs:133 — "assert_eq!(tools.calls("gh").len(), questions, "no later question");"; crates/mu-cli/tests/release_tasks.rs:173 — "fails_naming(&output, &[tag, OTHER_COMMIT]);"; crates/mu-cli/tests/release_tasks.rs:205 — "fails_naming(&output, &["v<version>"]);"; crates/mu-cli/tests/repo_config.rs:2853 — "assert_eq!(workflow["jobs"]["gate"]["needs"], "run");"; crates/mu-cli/tests/repo_config.rs:2903 — "assert!(value[key].is_null(), "{id} has {key}");" |  | 6 |
| Each binary runs before a release is published | MET | .github/workflows/release-verify.yml:64 — "- run: mise run release:verify"; mise.toml:333 — "\|\| refuse "The checksum of $name.tar.gz is wrong""; mise.toml:356 — "files="$(cd "$work/archive" && find . ! -type d)""; mise.toml:380 — "grep -Eq '^[0-9a-f]{7,40}$' \|\| refuse"; mise.toml:390 — "*INTERP*) refuse "mu is not static: it names a program interpreter" ;;"; mise.toml:398 — "alone server start --server "$socket" --config "$work/config""; crates/mu-cli/tests/repo_config.rs:2835 — "assert_eq!(runs, targets);"; crates/mu-cli/tests/release_tasks.rs:411 — "assert_eq!(archive.server_verbs(), ["start", "status", "stop"]);"; crates/mu-cli/tests/release_tasks.rs:447 — "fails_naming(&beside.pack().verify(&[]), &["exactly", "install.sh"]);"; crates/mu-cli/tests/release_tasks.rs:464 — "fails_naming(&archive.verify(&[]), &[&format!("The {field} of mu")]);"; crates/mu-cli/tests/release_tasks.rs:476 — "fails_naming(&interpreter(LINUX), &["not static"]);"; crates/mu-cli/tests/release_tasks.rs:499 — "fails_naming(&archive.verify(&[]), &["the reason"]);"; crates/mu-cli/tests/release_tasks.rs:540 — "assert!(!environment.contains("/outside"), "{environment}");" |  | 6 |

## Post-merge proofs

| task | requirements | reviewed | ran | exit | commit |
|---|---|---|---|---|---|
| 6.1 | A pushed tag starts a release; A release holds one archive for each platform; Each binary runs before a release is published | gh release view v0.2.0-rc.1 --json isPrerelease,assets --jq '.isPrerelease and ([.assets[].name \| select(endswith(".tar.gz"))] \| length == 3)' \| grep -qx true | gh release view v0.2.0-rc.1 --json isPrerelease,assets --jq '.isPrerelease and ([.assets[].name \| select(endswith(".tar.gz"))] \| length == 3)' \| grep -qx true | 0 | 1eac7a8ed726328a50d8c184c6a81b83d6c2885d |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The settings name the archives | crates/mu-cli/tests/repo_config.rs: settings_name_the_archives | covered | pass | 5 |
| The runners of a release | crates/mu-cli/tests/repo_config.rs: the_runners_of_a_release | covered | pass | 5 |
| The actions of the workflows | crates/mu-cli/tests/repo_config.rs: each_action_of_a_release_has_a_commit | covered | pass | 5 |
| Renovate reads the settings | crates/mu-cli/tests/repo_config.rs: renovate_reads_the_release_settings | covered | pass | 5 |
| The start by hand | crates/mu-cli/tests/repo_config.rs: the_button_starts_a_dry_run_by_default | covered | pass | 5 |
| The files that start a dry run | crates/mu-cli/tests/repo_config.rs: a_release_file_starts_a_dry_run | covered | pass | 5 |
| A pull request publishes nothing | crates/mu-cli/tests/repo_config.rs: a_pull_request_is_a_dry_run | covered | pass | 5 |
| Workflow steps | crates/mu-cli/tests/repo_config.rs: ci_steps_are_tasks | covered | pass | 6 |
| No tool release in the workflow | crates/mu-cli/tests/repo_config.rs: ci_states_no_tool_release | covered | pass | 6 |
| A task compares the two | crates/mu-cli/tests/repo_config.rs: lint_release_compares_the_workflow_with_the_settings | covered | pass | 6 |
| A hook step runs the task | crates/mu-cli/tests/repo_config.rs: a_hook_step_checks_the_release_workflow | covered | pass | 6 |
| One release of dist | crates/mu-cli/tests/repo_config.rs: one_release_of_dist | covered | pass | 6 |
| A tag starts the workflow | crates/mu-cli/tests/release_tasks.rs: a_tag_starts_the_workflow | covered | pass | 6 |
| The release workflow fails | crates/mu-cli/tests/release_tasks.rs: the_release_workflow_fails | covered | pass | 6 |
| No run to wait for | crates/mu-cli/tests/release_tasks.rs: no_run_to_wait_for | covered | pass | 6 |
| A run of another commit | crates/mu-cli/tests/release_tasks.rs: a_run_of_another_commit | covered | pass | 6 |
| A checked commit of main | crates/mu-cli/tests/release_tasks.rs: a_checked_commit_of_main | covered | pass | 6 |
| A commit outside main | crates/mu-cli/tests/release_tasks.rs: a_commit_outside_main | covered | pass | 6 |
| A check that did not pass | crates/mu-cli/tests/release_tasks.rs: a_check_that_did_not_pass | covered | pass | 6 |
| GitHub gives no answer | crates/mu-cli/tests/release_tasks.rs: gate_fails_with_no_answer | covered | pass | 6 |
| A dry run | crates/mu-cli/tests/release_tasks.rs: a_dry_run | covered | pass | 6 |
| A test version | crates/mu-cli/tests/release_tasks.rs: a_test_version | covered | pass | 6 |
| A tag on another commit | crates/mu-cli/tests/release_tasks.rs: a_tag_on_another_commit | covered | pass | 6 |
| A tag that is no version | crates/mu-cli/tests/release_tasks.rs: a_tag_that_is_no_version | covered | pass | 6 |
| The gate runs two times | crates/mu-cli/tests/repo_config.rs: the_gate_runs_two_times | covered | pass | 6 |
| One run for each target | crates/mu-cli/tests/repo_config.rs: each_target_has_one_run | covered | pass | 6 |
| A good archive | crates/mu-cli/tests/release_tasks.rs: a_good_archive | covered | pass | 6 |
| A bad archive | crates/mu-cli/tests/release_tasks.rs: a_bad_archive | covered | pass | 6 |
| A wrong build | crates/mu-cli/tests/release_tasks.rs: a_wrong_build | covered | pass | 6 |
| A Linux binary that is not static | crates/mu-cli/tests/release_tasks.rs: a_linux_binary_that_is_not_static | covered | pass | 6 |
| A server that does not work | crates/mu-cli/tests/release_tasks.rs: a_server_that_does_not_work | covered | pass | 6 |
| No other server is touched | crates/mu-cli/tests/release_tasks.rs: verify_names_its_own_server | covered | pass | 6 |

### Not run

None.

## Verification runs

- exit 0: `mise run lint:release` (round 6)
- exit 0: `mise run lint:actions && cargo nextest run -p mu-cli --test repo_config --locked` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked` (round 6)
- exit 0: `mise exec -- dist plan` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked --no-run` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked && mise run lint:actions` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked && mise run lint:actions` (round 6)
- exit 0: `PR_TITLE="feat: publish binaries with each release" mise run lint:change-note` (round 6)
- exit 0: `mise run docs:check` (round 6)
- exit 0: `mise run check && mise run hooks:check` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=settings_name_the_archives)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=lint_release_compares_the_workflow_with_the_settings)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=a_hook_step_checks_the_release_workflow)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=one_release_of_dist)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=the_button_starts_a_dry_run_by_default)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=the_runners_of_a_release)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=the_permissions_of_a_release)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=each_action_of_a_release_has_a_commit)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=renovate_reads_the_release_settings)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=the_gate_asks_for_the_required_check)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=each_target_has_one_run)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=the_gate_runs_two_times)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=a_run_gets_the_facts_of_the_release)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=the_publishing_waits_for_the_checks)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=start_workflow_is_not_required)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=a_version_tag_starts_a_release)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=a_release_file_starts_a_dry_run)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=a_pull_request_is_a_dry_run)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_steps_are_tasks)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_states_no_tool_release)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=hk_pins_match_mise)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=games_workflow_is_not_required)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_checked_commit_of_main)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_commit_outside_main)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_check_that_did_not_pass)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=gate_fails_with_no_answer)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_dry_run)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_test_version)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_tag_on_another_commit)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_tag_that_is_no_version)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_tag_starts_the_workflow)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=the_release_workflow_fails)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=no_run_to_wait_for)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_run_of_another_commit)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_good_archive)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_bad_archive)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_wrong_build)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_linux_binary_that_is_not_static)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=a_server_that_does_not_work)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked -E 'test(=verify_names_its_own_server)'` (round 6)

## Dropped

None.

## Lens notes

- verify: The rows R-19 and R-20 belong to the requirement A pushed tag starts a release, which batch 2 grades, so this batch does not judge them.
- verify: The read checks of tasks 4.1, 4.2 and 4.3 hold at head.
- verify: The one open task is 6.1, a proof task under the Post-merge heading.
- verify: R-19 and R-20 are gone: a failed `gh workflow run` now gives an empty address, so release:start prints that the release can still go out. no_run_to_wait_for asserts that message for a start that fails with and without an address.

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
| R-16 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","3. The start and the check of the binaries"],"- [ ] 3.4 Prove the workflow on GitHub before the merge."] | resolved | resolved in round 4 from fixed 9a24ae4e3d574507a0e5bc96c8f43acf39e05fae | 3 |  |  | ver-1.1: Task 3.4 is not done. It is the proof on GitHub, before the merge, that the three builds and the four jobs of the check pass, and it is not under the Post-merge heading.; ver-2.2: Task 3.4, the proof of the workflow on GitHub before the merge, is not done: its box is open, and it is not under the Post-merge heading. |
| R-17 | 3 | 4 | blocker | in-change | unmet-requirement | ["path","mise.toml",334] | resolved | resolved in round 4 from fixed fc2dfe2a24c41e25477832d605392abd0e95e3ae | 3 |  |  | release:verify lists only the files inside the directory mu-portal-<target> of the unpacked archive. An archive with another file at its root, such as install.sh beside that directory, passes the check and can be published. |
| R-18 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Each binary runs before a release is published"] | resolved | resolved in round 4 from fixed fc2dfe2a24c41e25477832d605392abd0e95e3ae | 3 |  |  | the requirement 'Each binary runs before a release is published' is PARTIAL: The scenario A bad archive says: "WHEN the checksum differs, a file is missing or another file is in the archive THEN the script fails and names the reason". An archive with install.sh at its root, beside the directory mu-portal-<target>, exits with status 0, because the script lists only the files under that directory. The test puts its other file inside the directory only. Each other scenario holds in the code and in its test. |
| R-19 | 5 | 6 | should-fix | in-change | drift | ["artifact",["design.md","D4: A small workflow starts dist"],"After a failure of the start or the wait, it says that the release can still go out, because the run does not depend on the task."] | resolved | resolved in round 6 from fixed 146166e02a580067f4165f6bbc63990904200d26 | 5 |  |  | If `gh workflow run` itself fails, `set -e` ends release:start at that line, before any message. So the task does not say that the release can still go out, as D4 states for a failure of the start. The case matters when gh starts the run and then fails, which the test no_run_to_wait_for has as an answer, but it checks only the exit status and the number of calls. |
| R-20 | 5 | 6 | should-fix | in-change | drift | ["artifact",["design.md","D4: A small workflow starts dist"],"After a failure of the start or the wait, it says that the release can still go out"] | resolved | resolved in round 6 from fixed 146166e02a580067f4165f6bbc63990904200d26 | 5 |  |  | D4 says that the task tells the reader that the release can still go out after a failure of the start. If `gh workflow run` exits with an error, `set -e` ends the script at the assignment, so that message never shows. Only an answer with no address and a failed wait print it. A start that reached GitHub and then lost its answer leaves a run with no warning. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .cargo/config.toml | d685fb7b84469cb72322afe3ed9ea26072c756d6 | sha256:d688e148f2b1dc27ea94216a218484e63d37bf689e4c74c15968bbbecf8755be |
| .changes/unreleased/Added-20261223-092654.893.yaml | 81f1f3d57b6f9639514928a4a465e6b456be9413 | sha256:3283214a6bddec471faf93abc3a667b33e91b83fb4bbf680b4c201e556f7b512 |
| .github/actionlint.yaml | f8ff8b3039bb3dbb178de2725857d968202b1538 | sha256:bbf41e76d508f76e2df4d5bd9849d4dd1554b5c127c8172673bdec980314e3f4 |
| .github/build-setup.yml | 1dfc4948a5167f2b3fd2a71c0de4f1ea8a870425 | sha256:1e80f30e9d7d716aabbcbdcce8b13f0d8ef8429f88da00dd9dfeb67b2e5984c0 |
| .github/workflows/release-start.yml | 10d049e0f2c88edb80f7659db85676830f267876 | sha256:0e9411aecc3e43ff1684b3cc6654aed33c5b47b1d7865a70f74018de17dbbb8b |
| .github/workflows/release-verify.yml | 44ccf0c16eff3bb5ddc799616dca11390c0320dc | sha256:dbfa304b552275e677886e3a7dad6b16902d281a886a6b25729a01ac5febec9d |
| .github/workflows/release.yml | f9f001da35496b8bad1902437287861e9371e0c4 | sha256:a88b42729a47d6e9a9d1f6afc07a3821fcebc493df5eacb38d71f6d2ec7ce5bc |
| README.md | 8a0ffdee6589e2d073451b422abd9486c3a45ad3 | sha256:868ec9dc26128b5cdc67e6ef0fe3bd08c120f5211d34dd133044ccca22a39c23 |
| SECURITY.md | 3963cfc27d81c0f92885a1a197d35ad9bb822bee | sha256:81fc57785e011b9998574b5ad493fff70aed7d282abb0f52765f63d1183a3bcc |
| crates/mu-cli/dist.toml | fea39e49875e12bbf5c9fb4516569149f72de847 | sha256:a0c8c7539ff1d85f8b1acd38f134690d89ef3223079cf2ff5b64b34c2e937080 |
| crates/mu-cli/tests/release_tasks.rs | 10e0ec119df6b116b1e34de5dbafd8457a6eb01c | sha256:f0c8bc9e15fbc7f201a8d390e6105c4039337383153c7f4817a196c09367e6a7 |
| crates/mu-cli/tests/repo_config.rs | 2d555f0706b1baec2a3650b758ace91f3f3bc89c | sha256:c6701639ecb637d93f86bc5565c7555582aaa793887336c2a4ab4feff3ff698a |
| dist-workspace.toml | a29f26106d8c0a06afc87f922268880c85832e3f | sha256:417fd810eb07de977b68e01e07e765efd6d8ef3b21c8f5b6924f939892b1efd7 |
| docs/src/content/docs/contributing/build.md | 2e55d70113a0fc0fedc6b1778f66fbf884f9274e | sha256:1bec32f931e091aeae6da21affc97bf4baf672bf80569bbe2dae4e8dd6fca314 |
| docs/src/content/docs/contributing/changelog.md | c73306429bdf2273e3c9e4ae2ff3ecc7a86c3135 | sha256:37c53dc525b4330be373c06521daebe341168c7d4df284b023831c50d5fca38d |
| docs/src/content/docs/decisions/releases.md | 91ab2a4349682509900a160da16c1dd4bed9ff0a | sha256:f4f629a256a65a508ab8489d09b5bc20869e63cfad421cc34bf011922f0b81b3 |
| docs/src/content/docs/index.md | 33155ef8328f8f34ab929b1243e376e45ef3e427 | sha256:b005ad31801a17906ded2f7158ebd716c756fb163c0c0ffaa0dfbdc52a95079b |
| hk.pkl | b2e49cf819436f2222d9e220c4774955af5f007d | sha256:74f920e19eaba42f9815ee684323ac19d5a70e7032d4f7152fa7b04539d2e3ed |
| mise.toml | 52830843fe40852fd18531752a397f24b4377c40 | sha256:99e560fbd0959c8eab1bee3dac184969a02cba8fa70ccd583dcd7cd4507f3632 |
| openspec/changes/release-tooling/.openspec.yaml | 69f29c368a97377cf152b5364babdb14286305c0 |  |
| openspec/changes/release-tooling/clarify.md | 7eff5c32381b4ba2e22f800889f1e78b2c8c2313 |  |
| openspec/changes/release-tooling/design.md | 71e9bdea9d3098638317621887a9c1471d1e04db |  |
| openspec/changes/release-tooling/explore.md | 73ccc3f62098afc22da79b5c797c3a77baa0f2ff |  |
| openspec/changes/release-tooling/proposal.md | 2051fb5718d2b13473c04f2b32bb83f6c2a3ca8c |  |
| openspec/changes/release-tooling/specs/developer-workflow/spec.md | 6ae1a34554d1d64663f4f6196064bb563df3fb8b |  |
| openspec/changes/release-tooling/specs/release/spec.md | d6549441e1ca22a99ef4cc74a362dca6cd058041 |  |
| openspec/changes/release-tooling/tasks.md | sha256:6ca67331c9e12d6a8a2e7ed7b711e8f9f89fce59667bae4c053a6a68b4ab0ff3 |  |
| openspec/config.yaml | b3106d9c3429b6150a0dbfff982ea4755fce8fc8 | sha256:275007a998566c56175292bbac5a2bf8b5f74f1838cf68f62deeb8c0f93dcc76 |
| openspec/review.json | absent |  |
| renovate.json | 7ff8e2fe3c03773af2b080c972258f1c53b7627e | sha256:91454f6c5d2855b5bcd74069475ba39846c5d6b74b3a7597ebac184626b5666b |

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
