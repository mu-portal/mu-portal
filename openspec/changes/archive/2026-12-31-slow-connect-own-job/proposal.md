# Proposal

## Why

The Linux job `rust` of CI runs `mise run test:slow-connect` as its last step. The step needs no result of the steps before it, but it waits for them, so the Linux result comes about two minutes later than it can. The issue #1179 tracks the change, and `explore.md` holds the numbers.

## What Changes

- The run with a slow connect becomes an entry of its own in the matrix of the job `rust` in `.github/workflows/ci.yml`. It starts at the same time as the entry of each system, and it runs on Linux.
- The entry of each system no longer runs `mise run test:slow-connect`. The Linux entry ends after `mise run build`.
- The new entry runs neither `mise run check` nor `mise run build`. So these two steps get a condition that leaves out the new entry.
- The step and the task `ci:free-disk` go away, because no entry makes two builds.
- On a runner with no cache volume, only the entry of a system saves the Rust cache of GitHub. The new entry reads it.
- `scripts/earlier_rust.py` knows a skipped job `rust` by the start of its name, `rust (${{`. GitHub prints the expressions of the new name in a form of its own, so the script cannot compare the whole name.
- The page `docs/src/content/docs/contributing/build.md` states the new entry.

What the owner will notice:

- A pull request shows one more check, `rust (ubuntu-latest, slow-connect)`.
- A skipped job `rust` shows a check name that starts with `rust (${{ matrix.os }}`. GitHub prints the second expression again with brackets around each `&&` and `||`.
- `ci-ok` needs a pass of the new check, as it needed the step before. An edit of the text of a pull request skips the Rust check only after a pass of the new check. The release gate counts the new check too.
- The step `mise run build` of the job `rust` had no `if`. It now has one condition, which only leaves out the new entry.
- On a push to `main`, two Linux jobs write the one cache volume of Namespace, and the job that ends last wins. The owner accepted this on 2026-12-31.
- No test proves the conditions of GitHub Actions in a real run before the merge. The pull request of the change shows the three checks.

Not in the change:

- The run keeps its conditions: each change that runs the Rust check, on Linux only. A move to pushes of `main` only, or to a run by the clock, is other work.
- The task `test:slow-connect`, the feature `slow-connect` and the tests do not change.
- The runner profile of Namespace does not change.

The change follows the convention of GitHub Actions for a job with variations, a matrix with an `include` entry. It differs in one place: the name of the job is a text of its own, because the scripts find the entries by the start `rust (` of the name.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `developer-workflow`: the requirements "CI runs the tasks" and "One task builds mu for use" state the entry of the slow connect and the condition of the two steps. The requirements "An edit reuses a passed Rust result" and "A doubt runs the Rust check" count the new entry.

## Impact

- `.github/workflows/ci.yml`: the name, the matrix and the steps of the job `rust`.
- `mise.toml`: the task `ci:free-disk` goes away.
- `scripts/earlier_rust.py`: the start of the name of a skipped job.
- `scripts/test_config.py`, `scripts/test_ci_cache.py`, `scripts/test_earlier_rust.py` and `scripts/test_rust_check.py`: new cases, and the name that GitHub shows for a skipped job.
- `docs/src/content/docs/contributing/build.md`: the parts about the slow connect, the edit, the runners and the caches.
- No code of `mu` changes, and a user sees nothing new.
