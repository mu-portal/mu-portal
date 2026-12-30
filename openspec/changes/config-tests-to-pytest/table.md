# The approved table of the 187 tests

The owner approved this table with one row for each test. The group says what happens to the test: DROP, PYTEST (it moves), TOOL (an existing check takes its place) or RUST (it stays).

In the column "Scenario", the letter names the spec: D is `developer-workflow`, R is `release`, G is `live-games` and C is `client-connection`. The number is the line of the scenario in the commit 9b3d5e5b.

## repo_config.rs

| # | Test | Reads | Rule | Scenario | Group | Reason |
|---|---|---|---|---|---|---|
| 1 | ci_steps_are_tasks | workflows, mise.toml | each run step of a workflow is a mise task | D76 | DROP | an inline command is plain in the diff |
| 2 | ci_states_no_tool_release | workflows | no workflow states a tool release | D81 | DROP | a copied release is plain in the diff |
| 3 | cargo_tasks_use_locked | mise.toml | each cargo task has --locked | none | DROP | restates the tasks |
| 4 | check_runs_every_task | mise.toml | check runs fmt, lint, test, doc, deny | D11 | DROP | restates one line |
| 5 | hk_pins_match_mise | hk.pkl, mise.toml | hk.pkl and mise.toml pin one hk | none | PYTEST | Renovate merges a bump with no person, two files must agree |
| 6 | check_tasks_fail_on_warnings | mise.toml | lint and doc fail on a warning | D15 | DROP | restates the flags |
| 7 | test_task_runs_the_doc_tests | mise.toml | test runs the doc tests | D20 | DROP | restates one command |
| 8 | mise_names_no_identity | mise.toml | no certificate name or hash in mise.toml | D212 D217 | PYTEST | public repo, a pasted identity cannot be taken back |
| 9 | checks_sign_nothing | mise.toml | check and test sign nothing | D225 | DROP | a new depends on build is plain in the diff |
| 10 | ci_runs_the_build_task | ci.yml | job rust runs build, fixed job name and matrix | D160 D714 | DROP | a renamed job makes the release gate refuse, so it is loud |
| 11 | dependency_policy_holds | deny.toml | the policy stays strict | D28 | DROP | restates deny.toml |
| 12 | hooks_call_the_tasks | hk.pkl | the hooks call the tasks, push hook condition | D38 D44 D51 D562 D578 D585 D589 D593 | DROP | restates hk.pkl |
| 13 | one_path_list_decides_the_skip | hk.pkl, ci.yml | the 3 lists of skipped paths are equal | D509 D569 | PYTEST | a path in one list only skips the Rust check with no sign |
| 14 | ci_skips_rust_by_the_decision_only | ci.yml | Rust is skipped only on a clear "no" | D103 D525 D531 D624 | PYTEST | a wrong default merges unchecked code, keep only that rule |
| 15 | each_commit_on_main_keeps_its_run | ci.yml | a push to main cancels no earlier run | D517 D601 | DROP | restates a block that its own comment explains |
| 16 | pr_title_reaches_the_check_as_a_file | mise.toml | the title goes to the check as a file | D63 | DROP | restates the task |
| 17 | ci_checks_the_pr_title | ci.yml | CI checks the title, also after an edit | D68 | DROP | restates the step |
| 18 | ci_requires_a_change_note | ci.yml | CI runs the change note check | D314 | DROP | restates the step |
| 19 | ruleset_requires_ci_ok | rulesets/main.json | squash only, ci-ok is the required check | D89 | DROP | the file is a copy, a wrong name blocks each PR loudly |
| 20 | ci_ok_covers_every_job | ci.yml | ci-ok needs every job, skips only a decided one | D93 D98 | PYTEST | a new job left out of needs can fail and still merge |
| 21 | specs_task_validates_the_specs | mise.toml | lint:specs validates | D329 | DROP | restates one command |
| 22 | scripts_task_runs_the_tests | mise.toml | test:scripts runs pytest | none | DROP | restates one command |
| 23 | audit_task_runs_the_tests | mise.toml | test:audit runs the tests | D341 | DROP | restates one command |
| 24 | gitleaks_is_pinned | mise.toml | gitleaks has a release | D349 | DROP | restates one line |
| 25 | textarea_comes_from_the_fork | Cargo.lock | ratatui-textarea comes from the fork | none | TOOL | cargo-deny sources.unused-allowed-source="deny", tried: an unused allowed source fails |
| 26 | ratatui_crates_come_from_the_fork | Cargo.lock | all 6 ratatui crates come from the fork | none | PYTEST | that cargo-deny check misses one crate of six on crates.io |
| 27 | termina_comes_from_the_fork | Cargo.lock | termina comes from the fork | none | TOOL | as the textarea row |
| 28 | game_images_pin_their_releases | game Dockerfiles | digest and Renovate comment on each pin | G16 | DROP | Renovate's preset pins digests, a new image gets a review |
| 29 | tinymux_image_follows_master | renovate.json | TinyMUX follows master, automerge off | G21 | DROP | restates renovate.json |
| 30 | renovate_reads_game_images | renovate.json | no ignore pattern hides a game image | G28 G33 | DROP | the rule is written beside the key, harm is a late update |
| 31 | ci_runs_the_tests_with_a_slow_connect | ci.yml, mise.toml | CI runs the slow connect tests | none | DROP | restates the steps |
| 32 | games_task_runs_the_live_tests | mise.toml | test:games runs the ignored live tests | G52 | DROP | restates one command |
| 33 | games_profile_has_the_longer_bound | nextest.toml | 30 min bound for live tests | G56 | DROP | restates the profile |
| 34 | games_workflow_triggers | games.yml, tree | the workflow runs for these paths, each exists | G109 | PYTEST | a renamed file stops the trigger with no sign, keep "each path exists" |
| 35 | games_workflow_runs_on_linux | games.yml | Linux, runs test:games | G115 | DROP | restates the workflow |
| 36 | games_report_follows_the_games_workflow | games-report.yml, games.yml | the report names the games workflow | none | PYTEST | a rename in one file stops the report with no error |
| 37 | games_workflow_is_not_required | games.yml, ruleset | no games job is required | G119 | DROP | restates the ruleset |
| 38 | settings_name_the_archives | dist-workspace.toml, dist.toml | targets, archive and checksum form | R12 R383 | DROP | restates the settings |
| 39 | lint_release_compares_the_workflow_with_the_settings | mise.toml | lint:release runs dist generate --check | R36 | DROP | restates one command |
| 40 | a_hook_step_checks_the_release_workflow | hk.pkl | a hook step runs lint:release | R41 | DROP | restates the step |
| 41 | cargo_and_renovate_wait_the_same_time | .cargo/config.toml, renovate.json | one minimum age for a crate release | none | DROP | a mismatch fails the Renovate PR loudly |
| 42 | one_release_of_dist | dist-workspace.toml, mise.toml | one dist release in both | R45 | TOOL | dist generate --check (lint:release), tried: it refuses another release |
| 43 | the_button_starts_a_dry_run_by_default | release.yml | start by hand only, default dry-run | R88 | TOOL | dist generate --check, dist writes release.yml |
| 44 | the_runners_of_a_release | settings | which machine builds what | R21 | DROP | restates the settings |
| 45 | one_build_for_each_target | release-build.yml, settings | a build for each target | R28 | DROP | a missing build fails the proof step loudly |
| 46 | one_policy_for_the_licenses | deny.toml, about.toml | both files accept the same licenses | R387 | DROP | release:licenses fails on a license it does not accept |
| 47 | the_permissions_of_a_release | release workflows, settings | the exact permissions of each job | none | DROP | a permission line is what a review looks at |
| 48 | each_action_of_a_release_has_a_commit | release workflows | each action is pinned by commit | R52 | TOOL | zizmor unpinned-uses (new tool) |
| 49 | renovate_reads_the_release_settings | renovate.json, settings | Renovate reads the pins of dist | R56 | DROP | restates the match strings |
| 50 | each_target_has_one_run | release-verify.yml, settings | each target is verified | R158 | PYTEST | a new target with no run ships unverified with no sign |
| 51 | the_gate_runs_two_times | mise.toml, release-verify.yml | the gate runs at start and before publishing | R148 | PYTEST | a release with no passed Rust check |
| 52 | a_run_gets_the_facts_of_the_release | release-verify.yml | env of the verify run | none | DROP | a missing value fails the task |
| 53 | the_publishing_waits_for_the_checks | settings, release.yml | a failed check stops the publishing | R148 | PYTEST | a skipped or ignored check publishes anyway |
| 54 | the_publishing_waits_for_the_builds | settings, release.yml | a failed build stops the publishing | none | PYTEST | same risk for the builds |
| 55 | one_job_names_the_secrets | release workflows | one step sees the signing secrets | R293 | PYTEST | a second step with secrets looks harmless in a diff |
| 56 | no_job_of_a_release_reads_the_cache | release workflows | no release job reads a cache | none | PYTEST | a default of an action lets a poisoned cache into a signed file |
| 57 | each_job_of_a_release_pins_mise | release workflows | each job states the mise release | none | PYTEST | an absent line takes the newest mise into the signing job |
| 58 | the_signing_job_builds_nothing | release-build.yml, mise.toml | the job with the key runs no build code | R299 | PYTEST | build code would reach the certificate |
| 59 | one_step_names_the_key_of_the_app | release workflows | one step sees the app key | R529 | PYTEST | the key writes to the tap |
| 60 | the_limits_of_the_token | release-tap.yml | the token writes contents of the tap only | R534 | TOOL | zizmor github-app (new tool): no repository or permission limit fails |
| 61 | the_push_job_starts_nothing_of_the_release | release-tap.yml, mise.toml | the job with the token runs no release file | R538 | PYTEST | a release program would get a write token |
| 62 | the_push_gets_the_whole_tap | release-tap.yml | checkout of the tap with all history | none | DROP | without it the task fails loudly |
| 63 | the_push_waits_for_the_install | release-tap.yml | push only after the install test | R486 | PYTEST | users would get a cask that nobody installed |
| 64 | the_tap_gets_each_version_of_a_release | settings, release.yml | the tap job runs for each version | R522 | DROP | restates two settings |
| 65 | the_unsigned_files_are_not_published | release-build.yml | unsigned uploads have another name | R319 | PYTEST | a rename publishes unsigned files |
| 66 | the_layout_of_the_package | distribution.xml, settings | arm64 only, one identifier | R250 | DROP | restates the layout |
| 67 | the_attestation_of_the_files | settings, release.yml | files are attested before publishing | R346 | DROP | dist writes it from one setting |
| 68 | the_attestation_of_the_sboms | release-build.yml | each target attests its SBOM | R351 | DROP | restates the steps |
| 69 | the_other_jobs_get_the_facts_of_the_release | release-build.yml | env of build and prove | none | DROP | a missing value fails the task |
| 70 | start_workflow_is_not_required | release-start.yml, ruleset | the start job is not required | none | DROP | restates the ruleset |
| 71 | a_version_tag_starts_a_release | release-start.yml | a v tag starts it | R95 | DROP | restates the trigger |
| 72 | a_release_file_starts_a_dry_run | release-start.yml, tree | release files start a dry run, each exists | R95 | PYTEST | a renamed file stops the dry run with no sign, keep "each path exists" |
| 73 | a_pull_request_is_a_dry_run | release-start.yml | a PR gives dry-run, a fork runs nothing | R100 | PYTEST | a PR could publish |

## release_tasks.rs

| # | Test | Reads | Rule | Scenario | Group | Reason |
|---|---|---|---|---|---|---|
| 74 | a_checked_commit_of_main | mise.toml release:gate | a checked commit of main passes | R108 | PYTEST | control of the refusals below |
| 75 | a_commit_outside_main | mise.toml release:gate | a final version comes from main | R113 | PYTEST | releases code that is not on main |
| 76 | the_gate_needs_the_rust_check | mise.toml release:gate | ci-ok must have passed | R118 | PYTEST | releases unchecked code |
| 77 | gate_fails_with_no_answer | mise.toml release:gate | no GitHub answer means refuse | R123 | PYTEST | a shell script passes on empty output with no sign |
| 78 | a_dry_run | mise.toml release:gate | a dry run asks GitHub nothing | R128 | DROP | a break fails the next PR dry run loudly |
| 79 | a_test_version | mise.toml release:gate | a test version may leave main | R133 | DROP | a break refuses, so it is loud |
| 80 | a_tag_on_another_commit | mise.toml release:gate | an old tag is not reused | R138 | PYTEST | publishes under a tag of other code |
| 81 | a_tag_that_is_no_version | mise.toml release:gate | only v<version> passes | R143 | PYTEST | a loose pattern publishes a wrong tag |
| 82 | a_tag_starts_the_workflow | mise.toml release:start | one start on the tag, then wait | R64 | PYTEST | control of release:start |
| 83 | a_run_of_another_commit | mise.toml release:start | the run is of this commit | R80 | PYTEST | reports success for other code |
| 84 | the_release_workflow_fails | mise.toml release:start | a failed run fails the task | R70 | PYTEST | shell loses an exit status easily |
| 85 | a_wait_that_breaks_off | mise.toml release:start | wait again, never start again | none | PYTEST | a second start publishes twice |
| 86 | github_does_not_answer | mise.toml release:start | no answer is a failure with a warning | none | PYTEST | silent success |
| 87 | no_run_to_wait_for | mise.toml release:start | no run address, no wait | R75 | PYTEST | would wait for another run |
| 88 | a_good_archive | mise.toml release:verify | a good archive passes | R162 | PYTEST | control of the refusals below |
| 89 | a_bad_archive | mise.toml release:verify | checksum and file list are checked | R167 R397 | PYTEST | publishes a bad archive |
| 90 | a_wrong_build | mise.toml release:verify | mu reports version, commit, target | R172 | PYTEST | publishes the wrong build |
| 91 | a_linux_binary_that_is_not_static | mise.toml release:verify | Linux binary is static | R177 | PYTEST | fails only on a user's machine |
| 92 | a_server_that_does_not_work | mise.toml release:verify | start, status, stop work | R183 | PYTEST | publishes a broken server |
| 93 | verify_names_its_own_server | mise.toml release:verify | touches no other server | R189 | PYTEST | would stop a developer's server |
| 94 | the_crates_of_the_program | mise.toml release:crates | the list of shipped crates | none | PYTEST | a crate drops out of SBOM and licenses |
| 95 | the_license_texts_hold_each_part | mise.toml release:licenses | each bundled part has a text | none | DROP | verify refuses a missing part (the_texts_name_the_bundled_code) |
| 96 | the_license_texts_hold_the_files_of_the_crates | mise.toml release:licenses | notices of crates are in the file | none | PYTEST | a lost notice breaks a license |
| 97 | the_build_uploads_its_files | mise.toml release:build | the build uploads its files | none | DROP | release:prove fails on a missing file |
| 98 | a_crate_with_no_license_text | mise.toml release:licenses | a crate with no text fails | R392 | PYTEST | ships a crate with no license text |
| 99 | only_the_crates_of_the_binary | mise.toml release:sbom, filter.jq | SBOM holds shipped crates only | R359 R364 | PYTEST | wrong published SBOM |
| 100 | a_crate_is_missing_from_the_sbom | mise.toml release:sbom | a missing crate fails | R369 | PYTEST | incomplete SBOM |
| 101 | no_path_of_the_machine | mise.toml release:sbom, filter.jq | no local path in the SBOM | R374 | PYTEST | publishes a path |
| 102 | the_check_refuses_a_wrong_signature | mise.toml release:verify | each signature check can fail | R228 | PYTEST | publishes a wrong signature |
| 103 | verify_refuses_an_unsigned_release | mise.toml release:verify | unsigned is refused | R228 | PYTEST | codesign accepts it without the requirement |
| 104 | the_check_gets_no_tag | mise.toml release:verify | no tag is not a dry run | R235 | PYTEST | skips checks with no sign |
| 105 | the_package_holds_another_program | mise.toml release:verify | package and archive hold one program | R255 | PYTEST | the package was never checked |
| 106 | the_checksum_of_the_package_is_wrong | mise.toml release:verify | package checksum is checked | R260 | PYTEST | publishes a bad checksum |
| 107 | the_texts_name_the_bundled_code | mise.toml release:verify | texts name Luau, std, musl, C++ | R402 | PYTEST | a license breach |
| 108 | a_release_signs_the_program | mise.toml release:sign | identity, identifier, hardened runtime | R199 | PYTEST | a wrong flag signs a bad release |
| 109 | a_dry_run_signs_with_no_certificate | mise.toml release:sign | a dry run uses no secret | R206 | PYTEST | a PR would use the certificate |
| 110 | a_link_in_the_files_of_the_build | mise.toml release:sign | a link in build files is refused | none | PYTEST | build code could publish a secret file |
| 111 | a_secret_is_missing | mise.toml release:sign | an empty secret stops signing | R213 | PYTEST | a release with no real signature |
| 112 | a_secret_in_the_wrong_form | mise.toml release:sign | a bad base64 secret is named | none | DROP | the import fails loudly later |
| 113 | a_release_from_a_branch | mise.toml release:sign | a version needs its tag | R218 | PYTEST | signs from a branch |
| 114 | a_signature_that_fails | mise.toml release:sign | a failure leaves no signed file | R223 | PYTEST | an unsigned file is uploaded as signed |
| 115 | one_certificate_of_each_kind | mise.toml release:sign | one identity each, no name in the log | none | PYTEST | signs as the wrong person, or prints a name |
| 116 | a_certificate_that_macos_accepts_late | mise.toml release:sign | waits for macOS to trust it | none | DROP | a break fails the release loudly |
| 117 | a_certificate_that_macos_never_accepts | mise.toml release:sign | gives up after 29 waits | none | DROP | loud |
| 118 | the_content_of_the_package | mise.toml release:sign | the package holds program and four texts | R243 | PYTEST | ships extra or missing files |
| 119 | apple_accepts | mise.toml release:sign | send, staple, then checksum | R268 | PYTEST | a wrong order gives a wrong checksum |
| 120 | apple_refuses | mise.toml release:sign | a refusal fails | R274 | PYTEST | Apple's tool exits 0 on a refusal |
| 121 | no_answer_from_apple | mise.toml release:sign | no status fails | R279 | PYTEST | silent success |
| 122 | a_dry_run_asks_for_the_tools_only | mise.toml release:sign | a dry run checks two tools | R284 | DROP | a missing tool fails the release loudly |
| 123 | the_signing_leaves_nothing_behind | mise.toml release:sign | keychain and key are deleted | R303 | PYTEST | a key stays on the machine |
| 124 | new_checksums | mise.toml release:sign | checksums match the signed files | R312 | PYTEST | users see a checksum mismatch |
| 125 | each_file_gets_a_signature | mise.toml release:prove | each file is signed and checked | R327 | PYTEST | a file ships with no proof |
| 126 | no_proof_for_a_dry_run_on_a_tag | mise.toml release:prove | a dry run never signs a tag ref | none | PYTEST | a proof that users trust for unreleased files |
| 127 | a_proof_that_fails | mise.toml release:prove | a failed proof fails | R333 | PYTEST | silent success |
| 128 | a_file_is_missing | mise.toml release:prove | a missing file fails | R338 | PYTEST | an incomplete release |
| 129 | a_file_in_the_wrong_upload | mise.toml release:prove | a file only in its own upload | none | PYTEST | one upload replaces a signed file |

## workspace_boundary.rs

| # | Test | Reads | Rule | Scenario | Group | Reason |
|---|---|---|---|---|---|---|
| 130 | real_workspace_has_no_violation | Cargo manifests, sources | the dependency rules hold | C327 | RUST | this is the rule itself, a change to its inputs runs the Rust check |
| 131 | allowed_edges_have_no_violation | fixture copy | allowed edges pass | none | DROP | a false alarm shows on the real workspace |
| 132 | optional_tui_to_core_fails | fixture copy | optional counts | none | DROP | cargo metadata lists it |
| 133 | build_tui_to_core_fails | fixture copy | build dependency counts | none | DROP | cargo metadata lists it |
| 134 | dev_tui_to_core_fails | fixture copy | a dev edge is not free | none | RUST | own branch of the checker |
| 135 | renamed_tui_to_core_fails | fixture copy | a rename counts | none | DROP | cargo metadata gives the real name |
| 136 | target_tui_to_core_fails | fixture copy | target table counts | none | DROP | cargo metadata lists it |
| 137 | git_tui_to_core_fails | fixture copy | a git source of a member counts | none | DROP | nobody depends on an own crate by git |
| 138 | local_dependency_version_fails | fixture copy | version comes from the workspace | none | DROP | renamed_local covers it |
| 139 | local_dev_dependency_version_fails | fixture copy | same, dev table | none | RUST | own walk of the tables |
| 140 | local_target_dependency_version_fails | fixture copy | same, target table | none | RUST | own walk of the tables |
| 141 | renamed_local_dependency_version_fails | fixture copy | same, with rename | none | RUST | own code reads the package key |
| 142 | dev_edge_allows_dev_dependency | fixture copy | a listed dev edge passes | none | DROP | a false alarm is loud |
| 143 | dev_edge_refuses_normal_dependency | fixture copy | a dev edge allows dev only | none | RUST | own branch of the checker |
| 144 | tui_to_client_fails | fixture copy | tui must not name client | D491 | DROP | restates the allowlist |
| 145 | a_test_of_the_tui_names_the_client | fixture copy | a tui test may name client | D496 | DROP | restates the allowlist |
| 146 | core_to_tui_fails | fixture copy | core must not name tui | none | DROP | restates the allowlist |
| 147 | core_to_proto_fails | fixture copy | core must not name proto | none | DROP | restates the allowlist |
| 148 | core_to_buffa_fails | fixture copy | core must not name buffa | none | DROP | restates the allowlist |
| 149 | only_mu_core_names_mlua | fixture copy | only core names mlua | none | DROP | restates the allowlist |
| 150 | tui_to_connectrpc_fails | fixture copy | tui must not name connectrpc | none | DROP | restates the allowlist |
| 151 | client_to_rustls_fails | fixture copy | client must not name rustls | C322 | DROP | restates the allowlist |
| 152 | client_to_core_fails | fixture copy | client must not name core | none | DROP | restates the allowlist |
| 153 | model_to_tui_fails | fixture copy | model must not name tui | D501 | DROP | restates the allowlist |
| 154 | model_to_ratatui_fails | fixture copy | model must not name ratatui | D479 | DROP | restates the allowlist |
| 155 | tui_to_server_fails | fixture copy | tui must not name server | none | DROP | restates the allowlist |
| 156 | proto_dependency_fails | fixture copy | proto names no member | none | DROP | restates the allowlist |
| 157 | spike_link_fails | fixture copy | no link into spikes/ | none | RUST | own walk, a miss has no other sign |
| 158 | link_outside_spikes_passes | fixture copy | other links pass | none | DROP | a false alarm is loud |
| 159 | spike_include_fails | fixture copy | no include from spikes/ | D111 | RUST | own token reader with many forms |
| 160 | spike_dependency_fails | fixture copy | no dependency on a spike | none | RUST | own branch |
| 161 | spike_named_like_member_fails | fixture copy | the path decides before the name | none | RUST | a wrong order hides it |
| 162 | outside_path_dependency_fails | fixture copy | no path outside the workspace | none | RUST | own branch |
| 163 | unlisted_member_fails | fixture copy | each member is in the allowlist | none | RUST | a new crate escapes the rules |
| 164 | missing_license_fails | fixture copy | each crate has the license | none | RUST | own comparison |
| 165 | wrong_license_fails | fixture copy | same, other license | none | DROP | same branch |
| 166 | missing_lints_fails | fixture copy | lints inherited | none | DROP | same branch as local_lints |
| 167 | local_lints_fail | fixture copy | local lints are refused | none | RUST | own reader of the manifest |
| 168 | missing_rust_version_fails | fixture copy | rust-version inherited | none | DROP | same branch |
| 169 | local_rust_version_fails | fixture copy | rust-version inherited | none | DROP | same branch |
| 170 | missing_publish_fails | fixture copy | publish inherited | none | DROP | same branch |
| 171 | local_publish_fails | fixture copy | publish inherited | none | DROP | same branch |
| 172 | publishable_workspace_fails | fixture copy | the workspace is not published | none | RUST | own function, a miss allows cargo publish |
| 173 | mu_links_no_ring | real resolved graph | mu links no ring | none | RUST | walks the graph of cargo metadata |
| 174 | mu_model_links_no_terminal | real resolved graph | model links no terminal crate | D484 | RUST | same walk |
| 175 | mu_client_links_no_network_transport | real resolved graph | client links no transport | C336 | RUST | same walk |
| 176 | tls_through_another_crate_is_a_link | made-up graph | a transitive link counts | C331 | DROP | ring_through_a_normal_edge covers it |
| 177 | ring_through_a_dev_edge_passes | made-up graph | dev edges do not count | none | DROP | a false alarm shows in mu_links_no_ring |
| 178 | ring_through_a_normal_edge_fails | made-up graph | normal and build edges count | none | RUST | own walk, a miss is silent |
| 179 | ring_that_no_feature_turns_on_passes | made-up graph | an optional edge counts when a feature turns it on | none | RUST | own feature logic |

## changelog.rs

| # | Test | Reads | Rule | Scenario | Group | Reason |
|---|---|---|---|---|---|---|
| 180 | the_notes_check_takes_a_good_tree | lint:changes, .changie.yaml | a good tree passes | D251 | PYTEST | control of the next row, one parametrized test |
| 181 | the_notes_check_refuses_a_bad_tree | lint:changes, .changie.yaml | a lost or empty note fails | D255 D259 D267 | PYTEST | Changie drops these with no error |
| 182 | a_change_that_a_user_sees_needs_a_note | lint:change-note | which title needs a note | D278 D282 D286 D290 D294 D298 D302 D306 D310 | PYTEST | long shell pattern, a wrong edit lets a change in with no note |

## client_task.rs

| # | Test | Reads | Rule | Scenario | Group | Reason |
|---|---|---|---|---|---|---|
| 183 | client_task_depends_on_build | mise.toml | client builds first | D356 | DROP | restates one line |
| 184 | client_task_warns_about_an_older_server | mise.toml | warns if the server is an older build | D361 | PYTEST | a broken match drops the warning with no sign |
| 185 | client_task_is_quiet_otherwise | mise.toml | no warning otherwise | D367 | DROP | a false warning is loud |
| 186 | client_task_passes_the_arguments | mise.toml | arguments reach mu client | D372 | DROP | seen at the first use |
| 187 | client_task_reports_a_failed_status | mise.toml | a failed status is shown, client starts | none | DROP | seen when it happens |
