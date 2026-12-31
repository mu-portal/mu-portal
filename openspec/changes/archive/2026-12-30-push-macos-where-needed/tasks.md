# Tasks

## 1. The decision for a push

- [x] 1.1 Write `test_a_push_gets_the_decision_of_a_pull_request` in `scripts/test_config.py`: the two steps of the job `affected` that install `uv` and run `ci:rust-systems` have no condition, `BASE_COMMIT` is `github.event.before` for a push only, and `PR_BODY` comes from the pull request, so it is empty for a push. The test also holds what the list of the changed files comes from: the filter has the base of the step `merge` and no `ref`, the step `merge` runs for a pull request only, and `CHANGED_FILES` is the list of the filter. It holds the expression of the matrix of the job `rust` too. Make sure that it fails on the old workflow. Then change `.github/workflows/ci.yml` and the comments there and in `scripts/rust_systems.py` and `scripts/rust_check.py`, and make sure that the test passes. `test_ci_skips_rust_by_the_decision_only` still covers the output that the matrix reads. The tests in `scripts/test_rust_systems.py` still cover each answer of the script, with the earlier commit of only zeros and a changed `mise.toml`. Review alone covers the scenario of the build step. Verify with `mise run test:config`. Covers: The Rust check runs on macOS only where the platform can matter; A pull request can ask for the macOS check; One task builds mu for use
- [x] 1.2 Make sure that the workflow is valid. Verify with `mise run lint:actions`. Covers: The Rust check runs on macOS only where the platform can matter
- [x] 1.3 State the rule for a push in `docs/src/content/docs/contributing/build.md`, and make sure that no sentence there says that each push runs both systems. Verify by a read of `docs/src/content/docs/contributing/build.md`: a reader learns when a push to `main` runs macOS, and where a difference with no condition shows. Covers: none

## 2. The development version

- [x] 2.1 Write `test_the_version_is_a_release_or_a_development_version` in `scripts/test_change_notes.py`, with the cases of the five scenarios. Make sure that the refused versions fail the test on the old task. Then add the check to `lint:changes` in `mise.toml`, and add `Cargo.toml` to the globs of the step `changes` in `hk.pkl`. Make sure that the test passes. Verify with `mise run test:scripts`. Covers: The version between two releases is a development version
- [x] 2.2 Set `0.2.0-dev` in `Cargo.toml`, and write `Cargo.lock` with `cargo update --workspace`. Write `spikes/Cargo.lock` in the same way, because one spike uses the crates by path and builds with `--locked`. Make sure that no crate from another source changes in the two files. Verify with `mise run lint:changes`. Covers: The version between two releases is a development version
- [x] 2.3 Add `Cargo.toml` to the cases of `test_a_build_file_needs_macos` in `scripts/test_rust_systems.py`, beside `Cargo.lock`. These are the two files of a release commit that are outside the skipped paths. Make sure that the case fails after `Cargo.toml` goes into the known places. Verify with `mise run test:scripts`. Covers: A release commit gets the Rust check on both systems
- [x] 2.4 State the policy and the steps in `docs/src/content/docs/contributing/changelog.md`: the notes decide the number, the version between two releases, the command for the next development version, and why the release commit runs both systems. Make sure that no step there tells to set the version of the next release. Verify by a read of `docs/src/content/docs/contributing/changelog.md`: the kinds of the change notes decide the number of a release, the owner can give another number, and the owner can make a release and set the next development version with no other source. Covers: none

## 3. The whole

- [x] 3.1 Make sure that every check passes. Verify with `mise run check && mise run docs:check`. Covers: none
- [x] 3.2 Make sure that `dist` accepts a development version for a dry run. Verify with `mise exec -- dist plan`. Covers: none

## Workflow follow-up

- On the pull request of the change, make sure that both systems ran, because it changes a workflow and `Cargo.toml`.
- After the merge, read the log of the job `affected` for the push, and make sure that it names a reason. Then read the first push to `main` with only Rust files and no condition, and make sure that it has no job `rust (macos-latest)` and a green `ci-ok`.
- After the merge, archive the change in its own pull request.
