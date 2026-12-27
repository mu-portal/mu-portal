# Tasks

## 1. The check of the earlier result

- [x] 1.1 Write `scripts/earlier_rust.py` and `scripts/test_earlier_rust.py`, with one test for each scenario about the answer. It reads `GITHUB_REPOSITORY`, `GITHUB_RUN_ID` and `HEAD_COMMIT`, and writes `passed=true` or `passed=false` to `GITHUB_OUTPUT`. Add the task `ci:earlier-rust` to `mise.toml`. Make sure that the tests pass. Verify with `mise run test:scripts`. Covers: An edit reuses a passed Rust result; A doubt runs the Rust check

## 2. The workflow

- [x] 2.1 Change `.github/workflows/ci.yml`: the concurrency, the permissions and the steps of `affected`, and its output. Change the rules in `crates/mu-cli/tests/repo_config.rs` to match. Make sure that the tests pass. Verify with `cargo nextest run -p mu-cli --test repo_config --locked`. Covers: An edit of a pull request keeps the run in progress; An edit reuses a passed Rust result
- [x] 2.2 Say on the build page what an edit of a pull request does. Make sure that the page is true. Verify by a read of `docs/src/content/docs/contributing/build.md`: an edit waits for the run in progress, and it runs the Rust check again unless the commit passed it. Covers: none

## 3. The proof on GitHub

- [x] 3.1 Open a draft trial pull request from a branch with this change. After a green run, edit its title, and make sure that the new run skips `rust` with a green `ci-ok`. Then push a Rust file that fails the lint, and edit the title while that run is in progress. Make sure that the run goes on, that the run of the edit waits and then runs `rust`, and that its `ci-ok` is red. Close the pull request and delete its branch. Verify with `gh run view 52151224812 --json jobs --jq '[.jobs[] | select(.name == "ci-ok") | .conclusion] == ["failure"]' --exit-status`. Covers: An edit of a pull request keeps the run in progress; A doubt runs the Rust check
