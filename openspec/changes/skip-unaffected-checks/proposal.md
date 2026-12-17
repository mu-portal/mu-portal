# Proposal

## Why

A change of only OpenSpec files or documentation waits for the full Rust check, in CI and before a push. The last archive changed only files under `openspec/`. Its `rust` jobs took 7 minutes on Linux and 9.5 minutes on macOS. Its other checks took 38 seconds at most. Of the 282 commits on `main` since 2026-11-01, 91 changed only files that no Rust check reads.

The change is tracked by issues #467 and #592. It closes both.

## What Changes

- A new CI job, `affected`, decides if a pull request can break the Rust check. If it cannot, CI skips the job `rust` on Linux and on macOS.
- `ci-ok` accepts a skip of `rust` only if the job `affected` decided it. If `affected` fails, `ci-ok` fails.
- A push to `main` always runs the job `rust`.
- The step `check` of the hook before a push does not run for a push that cannot break the Rust check.
- CI and the hook use one list of paths. The list has two parts, the skipped paths and the read paths. A test compares the copies of the list.
- The job `rust` checks out the repository without the skipped paths. So a new test that opens a skipped file fails in CI, in the pull request that adds the test.
- A new file, `.config/wt.toml`, makes worktrunk copy `target/debug/` of the main checkout into each new worktree. If the main checkout has a current build, the first check of the worktree compiles only our own crates.
- The page `contributing/build.md` states the rule, the list, and what to do when a new test reads a skipped file. It also says how a new worktree gets a warm build.

What you notice:

- These paths are skipped: `openspec/changes/**`, `openspec/specs/**`, `architecture/**` and `docs/**`.
- These paths run the full check, although they are under `docs/`, because a Rust test reads them: `docs/src/content/docs/decisions/**`, `docs/src/content/docs/guides/client.md` and `docs/src/content/docs/contributing/spikes.md`.
- Each other path runs the full check. Examples are `openspec/config.yaml`, `README.md`, `.agents/**`, `mise.toml` and each workflow.
- A push of two or more branches or tags at once runs the full check.
- The output of the hook names a step that its condition skipped.
- A skipped `rust` job shows as one skipped check in the pull request, and not as one for each system.
- Each run of CI has one job more. The job `rust` starts after it.
- Worktrunk asks each person once to approve the hook of `.config/wt.toml`. Until you approve it, worktrunk runs none of its hooks for that worktree, also none of your own.

Differs from the issues:

- #592 names only the two OpenSpec directories for the hook. The hook gets the list of CI, so that one rule holds in both places.
- #592 names `sccache` and a copy of `target/` for the warm build. The change takes the copy. Design D8 gives the measurements and the reasons.

Differs from the convention of the field: a path filter usually lists the paths that run a job. This one lists the paths that skip it, so a new directory runs the full check until a person adds it to the list.

Not in this change:

- A check of only the crates that a Rust change affects, #623. That change can add an output to the job `affected`.
- The check of the issue line in a pull request, #197. It adds a job beside `commits`, and both changes edit the `needs` list of `ci-ok`.
- The step `docs` of the hook before a push. It has a `glob`, and `hk` gives that glob no deleted file and no binary file. So a push that only deletes a page or only changes a picture does not run `docs:check`. CI still runs it.
- The ruleset of `main`. It stays as it is.

Not tested: no test runs GitHub Actions or `hk`. Tasks 4.1 and 2.3 show both by hand.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `developer-workflow`: the hook before a push and the CI workflow skip the Rust check for a change that cannot break it, and the aggregate check accepts that skip and no other.

## Impact

- `.github/workflows/ci.yml`: the job `affected`, the condition and the checkout of `rust`, and the job `ci-ok`.
- `hk.pkl`: the condition of the step `check`.
- `.config/wt.toml`: a new file.
- `crates/mu-cli/tests/repo_config.rs`: the tests of the list, the decision and the aggregate check.
- `docs/src/content/docs/contributing/build.md`.
- One new third-party action, `dorny/paths-filter`, pinned by its commit. Its job gets no token for the action and no new permission.
- No change note, because the change is in CI and in the hooks.
