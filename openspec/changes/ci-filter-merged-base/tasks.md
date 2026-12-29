# Tasks

## 1. The script

- [x] 1.1 Write `scripts/test_merged_base.py` with real git repositories in `tmp_path`, and `scripts/merged_base.py`, and add the task `ci:merged-base` to `mise.toml`. The tests are `test_the_test_merge_names_its_first_parent` and `test_another_shape_of_the_commit_names_no_base`. Make sure that both pass. Then break the check of the second parent and the written parent, one at a time, and make sure that a test fails each time. Verify with `mise run test:scripts`. Covers: CI skips the Rust job for a change of only skipped paths

## 2. The workflow

- [x] 2.1 Change `decision_gaps` in `crates/mu-cli/tests/repo_config.rs`, and make sure that `ci_skips_rust_by_the_decision_only` fails on the old workflow. Then change the job `affected` in `.github/workflows/ci.yml`, and make sure that the test passes. Verify with `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_skips_rust_by_the_decision_only)'`. Covers: CI skips the Rust job for a change of only skipped paths
- [x] 2.2 Make sure that the workflow is valid and that each `run` step is a task. Verify with `mise run lint:actions && cargo nextest run -p mu-cli --test repo_config --locked`. Covers: CI skips the Rust job for a change of only skipped paths
- [x] 2.3 Give no base for an edit that changes the base branch, in `.github/workflows/ci.yml` and `decision_gaps`, and make sure that the guard passes. Verify with `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_skips_rust_by_the_decision_only)'`. Covers: CI skips the Rust job for a change of only skipped paths

## 3. The texts

- [x] 3.1 Say in `docs/src/content/docs/contributing/build.md` what a pull request is compared with, and make sure that `mise run docs:check` passes. Verify by a read of `docs/src/content/docs/contributing/build.md`: a reader learns that a later commit of the base branch does not start the Rust job. Covers: none
- [x] 3.2 Allow the one input `base` in `.coderabbit/instructions/no-rust-for-text.md`, and make sure that it still flags each other input. Verify by a read of `.coderabbit/instructions/no-rust-for-text.md`: a reviewer learns which base the filter may get. Covers: none

## Workflow follow-up

- On the pull request of the change, read the log of the job `affected`: it names the first parent as the base.
- Open one trial pull request that changes only a skipped path while `main` is ahead of its base, and one that changes code. Make sure that the first skips the job `rust` and the second runs it. Close both and delete their branches.
- After the merge, archive the change in its own pull request.
