# Tasks

## 1. The scripts

- [x] 1.1 Move the git helper and the isolation of git from `scripts/test_merged_base.py` into `scripts/conftest.py`, and make sure that the old tests still pass. Verify with `mise run test:scripts`. Covers: none
- [x] 1.2 Write `scripts/test_rust_systems.py` with real git repositories in `tmp_path`, then `scripts/rust_systems.py`, and add the task `ci:rust-systems` to `mise.toml`. The tests cover each scenario of the two new requirements but the one of the matrix. The cases hold each form of the pattern and the near miss `std::os::unix`, each known folder and the other side of its limit, and a file name outside ASCII. For the line they hold Windows line ends, an empty description, each prefix, another letter case and text after `yes`. `test_a_doubt_needs_macos` covers the uncertain answers. Make sure that each test fails after a break of the rule that it covers. Verify with `mise run test:scripts`. Covers: A pull request runs the Rust check on macOS only where the platform can matter; A pull request can ask for the macOS check
- [x] 1.3 Give `scripts/earlier_rust.py` the need for macOS, and add the cases "only Linux ran, and macOS is not needed", "macOS is needed and did not run" and "an empty answer" to `scripts/test_earlier_rust.py`. Make sure that the last two cases fail on the old script. Verify with `mise run test:scripts`. Covers: An edit reuses a passed Rust result; A doubt runs the Rust check
- [x] 1.4 Require a passed macOS job in `scripts/rust_check.py`, and add `test_a_check_with_no_macos_job` to `scripts/test_rust_check.py`. Make sure that it fails on the old script. Verify with `mise run test:scripts`. Covers: A final version needs a passed Rust check

## 2. The workflow

- [x] 2.1 Change `build_job_gaps` and `decision_gaps` in `crates/mu-cli/tests/repo_config.rs` for the matrix, the output `macos`, the new step, its place before the step `earlier` and the variable that gives its answer to that step, and make sure that both tests fail on the old workflow. Then change `.github/workflows/ci.yml`, and make sure that they pass and that `ci_ok_covers_every_job` passes with no edit. Verify with `cargo nextest run -p mu-cli --test repo_config --locked`. Covers: A pull request runs the Rust check on macOS only where the platform can matter; One task builds mu for use; An edit reuses a passed Rust result; A doubt runs the Rust check
- [x] 2.2 Make sure that the workflow is valid. Verify with `mise run lint:actions`. Covers: A pull request runs the Rust check on macOS only where the platform can matter

## 3. The texts

- [x] 3.1 State the rule, the line and the cost in `docs/src/content/docs/contributing/build.md`, and make sure that `mise run docs:check` passes. Verify by a read of `docs/src/content/docs/contributing/build.md`: a reader learns when a pull request runs macOS, how to ask for it, and where a difference shows otherwise. Covers: none
- [x] 3.2 State in `docs/src/content/docs/contributing/changelog.md` that the Rust check of a release includes macOS, and make sure that `mise run docs:check` passes. Verify by a read of `docs/src/content/docs/contributing/changelog.md`: a reader learns that a check with no macOS job stops a release. Covers: none
- [x] 3.3 Name the line in a comment of `.github/pull_request_template.md`, and make sure that the comment does not count as a request. Verify by a read of `.github/pull_request_template.md`: an author learns how to ask for the macOS check. Covers: none

## 4. The whole

- [x] 4.1 Make sure that every check passes. Verify with `mise run check && mise run test:scripts`. Covers: none

## Workflow follow-up

- On the pull request of the change, make sure that both systems ran, because it changes a workflow.
- Open one trial pull request that changes a Rust file with no condition. Make sure that it runs Linux only and that `ci-ok` passes. Edit its title, make sure that the job `rust` is skipped, and read the name of the skipped job: it starts with `rust (`. Add the line to its description, and make sure that macOS runs. Then close it and delete its branch.
- After the merge, archive the change in its own pull request.
