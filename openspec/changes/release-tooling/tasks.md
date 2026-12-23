# Tasks

Load the skill `rust-best-practices` before a task changes Rust code. Name each test after its scenario. No task edits a file that the change `device-pairing` edits.

## 1. The settings and the generated workflow

- [ ] 1.1 Add `dist`, `zig` and `cargo-zigbuild` to `[tools]` of `mise.toml` with their newest releases. Add the three settings files of D1, the setup step of D3, and the tasks `release:generate` and `lint:release` of D2. Compare each setting with the documentation of the pinned release of `dist`, and generate `.github/workflows/release.yml`. The setting `global-artifacts-jobs` names a workflow that task 3.2 adds, so the branch is complete only after it. Make sure that the generated file agrees with the settings. Verify with `mise run lint:release`. Covers: A release holds one archive for each platform; The release workflow follows its settings; A button starts a release or a dry run
- [ ] 1.2 Add the hook step of D2 to `hk.pkl` and the ignore list to `.github/actionlint.yaml`. Leave `release.yml` out of `ci_steps_are_tasks` and `ci_states_no_tool_release` in `crates/mu-cli/tests/repo_config.rs`, by its name and with the reason. Make sure that both tests still read each other workflow, and that actionlint still reports an unknown property in `ci.yml`. Verify with `mise run lint:actions && cargo nextest run -p mu-cli --test repo_config --locked`. Covers: CI runs the tasks
- [ ] 1.3 Add `crates/mu-cli/tests/release_config.rs` with the tests of these scenarios: The settings name the archives, A task compares the two, A hook step runs the task, One release of dist, Two releases of dist, The start by hand. Make sure that each rule also reports a bad text. Verify with `cargo nextest run -p mu-cli --test release_config --locked`. Covers: A release holds one archive for each platform; The release workflow follows its settings; A button starts a release or a dry run
- [ ] 1.4 Build the archive of the host with `dist build` in a scratch clone, and unpack it. Make sure that `mu version --verbose` of the archive names the commit with no `-dirty`. Verify with `mise exec -- dist plan`. Covers: none

## 2. The gate and the pins

- [ ] 2.1 Add the task `release:gate` of D5 to `mise.toml`. Add `crates/mu-cli/tests/release_tasks.rs` with a stand-in for `gh` and one test for each scenario of the gate, except the last scenario, which task 3.2 tests. Add `gate_fails_with_no_answer` for I1. Join a question and its check with a pipe for a moment, and make sure that this test then fails. Verify with `cargo nextest run -p mu-cli --test release_tasks --locked`. Covers: A final version comes from a checked commit of main
- [ ] 2.2 Run the script of the gate by hand with the real `gh`, which only reads. Use the newest commit of `main`, and the head of a branch that did not merge. Make sure that the first one gives the answer of its `ci-ok`, and that the second one names `main`. Verify with `cargo nextest run -p mu-cli --test release_tasks --locked`. Covers: none
- [ ] 2.3 Add the tests of these scenarios to `crates/mu-cli/tests/release_config.rs`: The actions of the workflows, An action with a tag, Renovate reads the settings. Make sure that the last one fails before task 2.4. Verify with `cargo nextest run -p mu-cli --test release_config --locked --no-run`. Covers: Each action of a release has a fixed commit
- [ ] 2.4 Read the current documentation of Renovate on custom managers, `managerFilePatterns`, `ignorePaths` and groups. Then add the rules of D8 to `renovate.json`. Make sure that a local dry run of Renovate, which writes nothing, lists the release of `dist`, each action of the settings and the action of the setup step. Verify with `cargo nextest run -p mu-cli --test release_config --test repo_config --locked`. Covers: Each action of a release has a fixed commit

## 3. The start and the check of the binaries

- [ ] 3.1 Add the task `release:verify` of D6 to `mise.toml`, and one test for each scenario of its script to `crates/mu-cli/tests/release_tasks.rs`. Each test packs an archive with a stand-in for `mu`. Add `verify_names_its_own_server` for I2. Before that test passes, do not run the script on a machine with a running `mu` server. Take `--server` out of one call for a moment, and make sure that the test then fails. Verify with `cargo nextest run -p mu-cli --test release_tasks --locked`. Covers: Each binary runs before a release is published
- [ ] 3.2 Add `.github/workflows/release-verify.yml` by D6. Add the tests of the scenarios One run for each target, The gate runs two times and The runners of a release to `crates/mu-cli/tests/release_config.rs`, and `the_publishing_waits_for_the_checks` for I3. Make sure that a target that only one of the two files names fails the test. Verify with `cargo nextest run -p mu-cli --test release_config --locked && mise run lint:actions`. Covers: Each binary runs before a release is published; Release builds run on the machines of GitHub; A final version comes from a checked commit of main
- [ ] 3.3 Add the task `release:start` and `.github/workflows/release-start.yml` by D4. Test the scenarios of the pushed tag in `crates/mu-cli/tests/release_tasks.rs`, and those of the pull request in `crates/mu-cli/tests/release_config.rs`. Add `a_pull_request_is_a_dry_run` for I4. Make sure that an answer of `gh` with no address fails the script. Verify with `cargo nextest run -p mu-cli --test release_tasks --test release_config --locked && mise run lint:actions`. Covers: A pushed tag starts a release; A change of a release file starts a dry run
- [ ] 3.4 Prove the workflow on GitHub before the merge. GitHub cannot start a workflow by hand before `main` has it, so the start workflow fails on this first pull request. Set `pr-run-mode = "upload"` on the branch for this proof, generate the workflow, and open the pull request as a draft. After the run passed, set the value back and generate the workflow again. Make sure that the three builds and the four jobs of the check pass, and that no new release and no new tag exists after it. Verify with `mise run lint:release`. Covers: none
- [ ] 3.5 Compare the speed of the static build and of a glibc build by D10, in a container and never on the live server. Write the two numbers into the pull request. Make sure that the static build stays within the limit of D10, or stop and ask the owner. Verify with `mise run lint:release`. Covers: none

## 4. The documentation

- [ ] 4.1 Update `docs/src/content/docs/contributing/changelog.md` by D9. The page names no version of a tool and no issue. Make sure that each command on the page works in a scratch clone, up to the push. Verify with `mise run docs:check`. Verify by a read of `docs/src/content/docs/contributing/changelog.md`: the reader learns how to make a dry run, a test version and a final version, what the gate refuses, why a test version stays on its branch, how to repeat a test version, when immutable releases are off, that no final version goes out before the builds are signed, and how to update the generated workflow. Covers: none
- [ ] 4.2 Write `docs/src/content/docs/decisions/releases.md` by D9, and change the sentence in `README.md`. Make sure that the site builds and lists the page. Verify with `mise run docs:check`. Verify by a read of `docs/src/content/docs/decisions/releases.md`: the reader learns which tool makes a release, which platforms get a binary and which do not, why the Linux binary is static and what its limit is, what a release file is called, and what starts a release. Verify by a read of `README.md`: the reader learns that the project publishes test versions only. Covers: none
- [ ] 4.3 Add a change note of the kind `Added` with `changie new`, which says that a release now has a binary for each platform. Make sure that the note passes the check. Verify with `PR_TITLE="feat: publish binaries with each release" mise run lint:change-note`. Covers: none

## 5. Checks

- [ ] 5.1 Make sure that every check of the workspace and every hook step passes. Verify with `mise run check && mise run hooks:check`. Covers: none

## Post-merge

- [ ] 6.1 The owner turns immutable releases off, makes the branch and the tag of the first test version by the page, and pushes them. Make sure that the release has three archives, their checksums and the mark "Pre-release". Verify with `gh release view v0.2.0-rc.1 --json isPrerelease,assets --jq '.isPrerelease and ([.assets[].name | select(endswith(".tar.gz"))] | length == 3)' | grep -qx true`. Covers: A pushed tag starts a release; A release holds one archive for each platform; Each binary runs before a release is published

## Workflow follow-up

- Run /sb-agent-skills:openspec-review release-tooling implementation, then /sb-agent-skills:suite-review, and handle the findings.
- The pull request writes `Part of #19`, because the issue stays open for the later stages.
- After `ci-ok` passes, follow the page contributing/review for the label `review-ready`.
- After the first test version, archive the change, and run the `tracking-audit` skill.
- Then plan stage 2 (#257, #421).
