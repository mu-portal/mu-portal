# Tasks

Load the skill `rust-best-practices` before a task changes Rust code. Name each test after its scenario. The tests of the settings and the workflows read the real files only. To see that a test can fail, break the real file for a moment. No task pushes to the tap, and no task runs `brew` or a verb of `mu server` outside a container or a runner.

## 1. The scripts

- [x] 1.1 Read the page `docs/src/content/docs/contributing/scripts.md`, and the manual page of Homebrew for `bump-cask-pr`, `tap` and `trust`. Then add `scripts/homebrew_cask.py` with the command `update` by D2, the task `release:cask` that starts it, and `scripts/test_homebrew_cask.py` with one test for each scenario of the requirement. Add `test_another_checksum_in_the_cask` for I4, and let each of the three checksums differ alone. Test the same version with the same and with other checksums. Make sure that the task also passes in the container of Homebrew with a local tap and the files of the last test version. Verify with `mise exec -- pytest scripts/test_homebrew_cask.py`. Covers: Each release updates the cask of Homebrew
- [x] 1.2 Add the command `install` by D3, the task `release:cask-install` that starts it, and the tests of these scenarios to `scripts/test_homebrew_cask.py`: The installed program is the one of the release, The signature after the install. Make sure that the task also passes in the container of Homebrew. Verify with `mise exec -- pytest scripts/test_homebrew_cask.py`. Covers: The cask is installed before the push
- [x] 1.3 Add the shell task `release:tap` by D4, and the tests of these scenarios to `scripts/test_release_tap.py`, with a local repository as the tap: The tap changed, A final version, The first final version, A test version, An older version, Nothing to push. Run the test of a test version on a tap with a branch `test` and on one without. The tests for I1, I2 and I6 are `test_a_test_version_goes_to_the_test_branch`, `test_an_older_version_is_refused` and `test_the_tap_changed_after_the_update`. Make sure that a version with two digits in one part counts as newer than one with one digit. Verify with `mise exec -- pytest scripts/test_release_tap.py`. Covers: Each release updates the cask of Homebrew; A test version stays away from the users of Homebrew

## 2. The workflow

- [x] 2.1 Read the documentation of the pinned release of `dist` for the two settings of D1, and the one of `actions/create-github-app-token` for its inputs. Then change the settings, add `.github/workflows/release-tap.yml` with its three jobs by D1 to D4, and generate `release.yml`. Add the tests of these scenarios to `crates/mu-cli/tests/repo_config.rs`: The push waits, The versions of a release, One step names the key, The limits of the token, The push job starts nothing of the release. The tests for I3 and I5 are `one_step_names_the_key_of_the_app` and `the_push_waits_for_the_install`. The second one also makes sure that `conditions` finds nothing in the new workflow. Add one constant with the workflows of a release, which holds the new one, and use it in `the_runners_of_a_release`, `each_action_of_a_release_has_a_commit`, `one_job_names_the_secrets` and `no_job_of_a_release_reads_the_cache`. Change the first and the third by the modified requirements. The test of the push job compares the inputs of `jdx/mise-action` with `cache: false` and `install: false`. The jobs `cask` and `install` install only `uv`. Make sure that the key in the job `cask` fails a test. Verify with `mise run lint:actions && mise run lint:release && cargo nextest run -p mu-cli --test repo_config --locked`. Covers: Each release updates the cask of Homebrew; The cask is installed before the push; A test version stays away from the users of Homebrew; Only the push to the tap gets the key of the app; Only the signing job gets the certificate; Each job of a release has a fixed machine

## 3. The documentation

- [x] 3.1 Write and update the pages of D7. The pages name no version of a tool, no issue and no commit. Try each command for mise in a container, also the update and the removal. Try the first cask of the page in the container of Homebrew. Make sure that each command works or that the page says what it needs. Verify with `mise run docs:check`. Verify by a read of `docs/src/content/docs/start/install.md`: the reader learns how to install, update and remove `mu` with Homebrew and with mise, what to do with the mail tool `mu`, how the running server gets the new version, and since which version the commands for Homebrew and the one for mise with no version work. Verify by a read of `docs/src/content/docs/contributing/release-tap.md`: the owner learns how to make the tap, the app and the environment, how to replace the key, and what to do after a leak. Covers: none
- [x] 3.2 Add a change note of the kind `Added` with `changie new`, which says that `mu` can be installed and updated with Homebrew and with mise. Make sure that the note passes the check. Verify with `PR_TITLE="feat: install mu with Homebrew and mise" mise run lint:change-note`. Covers: none

## 4. Checks

- [x] 4.1 Make sure that every check of the workspace and every hook step passes, and that a dry run of the branch ends with success and runs no job for the tap. Verify with `mise run check && mise run hooks:check`. Covers: none

## Post-merge

- [x] 5.1 The owner makes the tap, the app and the environment `tap` by the new page. Then the owner makes the test version `v0.2.0-rc.3`. Make sure that the three jobs for the tap passed, and that the main branch of the tap has no cask. Verify with `gh api -H 'Accept: application/vnd.github.raw' 'repos/mu-portal/homebrew-tap/contents/Casks/mu-portal.rb?ref=test' | grep -qx '  version "0.2.0-rc.3"' && gh api 'repos/mu-portal/homebrew-tap/contents/Casks/mu-portal.rb?ref=main' 2>&1 | grep -q 'HTTP 404'`. Covers: Each release updates the cask of Homebrew; The cask is installed before the push; A test version stays away from the users of Homebrew; Only the push to the tap gets the key of the app

## Workflow follow-up

- Run /sb-agent-skills:openspec-review release-install implementation, then /sb-agent-skills:suite-review with the security lane, and handle the findings.
- The pull request writes `Closes #801`.
- After `ci-ok` passes, follow the page contributing/review for the label `review-ready`.
- After the test version, archive the change, and run the `tracking-audit` skill.
