# Tasks

## 1. The entry of the slow connect

- [ ] 1.1 Write `test_the_slow_connect_run_is_a_job_of_its_own` in `scripts/test_config.py`: the matrix of the job `rust` holds the key `slow` with the one value `false`, and one `include` entry with `os: ubuntu-latest` and `slow: true`. The steps `mise run check` and `mise run build` have the condition `${{ !matrix.slow }}`, the step `mise run test:slow-connect` has the condition `matrix.slow`, and no other step of the job names `matrix.slow` in an `if`. It is the test of the scenarios "CI runs the tests with a slow connect" and "CI runs the build task". Review alone covers the text of the task `test:slow-connect`, the delay of the feature, and the missing `continue-on-error`. Make sure that the test fails on the workflow before the change. Then change the name, the matrix and the steps of the job `rust` in `.github/workflows/ci.yml`, and remove the step `mise run ci:free-disk`. Make sure that the test passes. Verify with `mise exec -- pytest scripts/test_config.py`. Covers: CI runs the tasks; One task builds mu for use
- [ ] 1.2 Remove the task `ci:free-disk` from `mise.toml`. Make sure that no workflow, script or page names it. Verify with `mise run test:scripts`. Covers: none
- [ ] 1.3 Write `test_only_an_entry_of_a_system_saves_the_rust_cache_of_github` in `scripts/test_ci_cache.py`: the step of `Swatinem/rust-cache` has `save-if: ${{ !matrix.slow }}`. Make sure that the test fails before the step has the key. Then add the key. Verify with `mise exec -- pytest scripts/test_ci_cache.py`. Covers: none
- [ ] 1.4 Make sure that the workflow is valid. Verify with `mise run lint:actions`. Covers: CI runs the tasks

## 2. The scripts

- [ ] 2.1 Write `test_the_script_knows_the_name_of_a_skipped_job` in `scripts/test_earlier_rust.py`: `UNSTARTED` of `scripts/earlier_rust.py` is the `name` of the job `rust` in the workflow. Make sure that it fails with the old value. Then set the new text in the script and in the tests. Add the check `rust (ubuntu-latest, slow-connect)` to the passed runs of the tests, and add the case "the slow connect failed" to `test_a_doubt`: each system passed and the new check failed, and the script answers that the newest result of that check did not pass. The case "each system passed" of `test_a_passed_commit` is the test of the scenario "Each system passed", and the new case is the test of the scenario "The run with a slow connect failed". Each other scenario of the two requirements keeps its test, and the change does not edit it. Make sure that the logic of the script does not change. Verify with `mise exec -- pytest scripts/test_earlier_rust.py`. Covers: An edit reuses a passed Rust result; A doubt runs the Rust check
- [ ] 2.2 Add a case to `test_the_last_rust_check_did_not_pass` in `scripts/test_rust_check.py`: both systems passed and the check `rust (ubuntu-latest, slow-connect)` failed, and the gate refuses the release. Set the new name of a skipped job in the tests. Make sure that `scripts/rust_check.py` does not change. Verify with `mise exec -- pytest scripts/test_rust_check.py`. Covers: none

## 3. The page

- [ ] 3.1 State the new entry in `docs/src/content/docs/contributing/build.md`, in the parts about the slow connect, the edit of a pull request, the runners and the caches. Make sure that no sentence there names the step `ci:free-disk`. Verify by a read of `docs/src/content/docs/contributing/build.md`: a reader learns that CI runs the tests with a slow connect in a job of its own on Linux, that an edit skips the Rust check only after a pass of that job too, that both Linux jobs use the runner of `LINUX_RUNNER`, and which job saves the Rust cache of GitHub. Covers: none

## 4. The whole

- [ ] 4.1 Make sure that every check of the scripts, the workflows, the specs and the pages passes. Verify with `mise run test:scripts && mise run lint:actions && mise run lint:specs && mise run docs:check`. Covers: none

## Workflow follow-up

- On the pull request of the change, make sure that the checks `rust (ubuntu-latest)` and `rust (ubuntu-latest, slow-connect)` both ran, that the first one has no step with a slow connect, that the second one ran only that task after the setup, and that `ci-ok` is green.
- After the merge, read the first push to `main` that runs the Rust check, and make sure that it has the same checks.
- After the merge, archive the change in its own pull request.
