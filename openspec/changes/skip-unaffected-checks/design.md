# Design

## Context

See proposal.md for the motivation. These facts shape the approach. The sources are the code of this repository at `eb10636a`, the source of `hk` 2.16.0 and of `dorny/paths-filter` 4.0.3, and the documentation of GitHub.

- These checks read files outside `crates/`. The search covered each use of `repo_file`, `repo_root`, `files_under`, `CARGO_MANIFEST_DIR` and `include_str!`.

| File or directory | Reader in `crates/` |
|---|---|
| `docs/src/content/docs/decisions/` | `mu-cli/tests/spike_records.rs` |
| `docs/src/content/docs/guides/client.md` | `mu-tui/tests/keymap.rs` |
| `docs/src/content/docs/contributing/spikes.md`, `openspec/config.yaml` | `mu-cli/tests/repo_config.rs` |
| `mise.toml`, `hk.pkl`, `deny.toml`, `renovate.json`, `rust-toolchain.toml`, `.config/nextest.toml`, `.github/workflows/`, `.github/rulesets/main.json`, `Cargo.lock` | `mu-cli/tests/repo_config.rs`. `mu-cli/tests/client_task.rs` and `mu-cli/tests/support/mod.rs` read `mise.toml` too |
| `CHANGELOG.md`, `.changes/`, `.changie.yaml`, `.github/pull_request_template.md` | `mu-cli/tests/changelog.rs` |
| `spikes/` | `mu-cli/tests/spike_records.rs`, `mu-cli/tests/workspace_boundary.rs` |

- A check of the list: `mise run test` ran in a tree without the skipped files of D1, and with the read files. All 4,411 tests passed, and the doc tests passed too.
- `hk` gives a step the files of a push that still exist. An `exclude` then skips the step for a push that only deletes a Rust file, for a push that moves a Rust file to a skipped path, and for a push that changes a binary file.
- The step `docs:check` and the job `docs` already cover `docs/` and `architecture/`. The step `specs` and the job `hooks` already cover `openspec/`.
- `alls-green` takes a list of the jobs that can be skipped. It refuses each skip of a job that is not on the list.
- With a token, `paths-filter` reads the live list of files of a pull request from the API of GitHub. With no token, it compares two commits with Git.
- For a branch that the remote does not have, `hk` takes the tracking branch of the checked-out branch as the base, if one exists. Only then it takes the default branch.
- A pull request restores a cache of its own or of `main`, and of no other pull request.

## Goals / Non-Goals

**Goals:**

- A wrong or missing decision runs the full check or fails `ci-ok`. It never skips a check.
- A new test that reads a skipped file fails before it lands on `main`.
- #623 can add an output to the job `affected` and change nothing else of this design.

**Non-Goals:**

- The change does not make the check faster for a change of Rust code.
- The jobs `docs`, `hooks` and `commits` always run as they do today. They take less than a minute.

## Decisions

### D1: The list has skipped paths and read paths

Skipped: `openspec/changes/**`, `openspec/specs/**`, `architecture/**`, `docs/**`.

Read, so not skipped: `docs/src/content/docs/decisions/**`, `docs/src/content/docs/guides/client.md`, `docs/src/content/docs/contributing/spikes.md`.

CI and the hook use the same list, because the same tests run in both. The count of the 282 commits on `main` from 2026-11-01 to 2026-12-17:

| List | Commits that skip the check |
|---|---|
| The two OpenSpec directories | 79 |
| The list above | 91 |
| The list above, the Markdown files in the root, `.agents/` and `.claude/` | 95 |

The third list adds 4 commits, and #467 does not ask for the skills. The files in the root stay out, because `CHANGELOG.md` is one of them, and none of the 4 commits changed only such a file.

Alternative: only the two OpenSpec directories. The list is then two lines with no read paths, but the 12 commits of documentation still run the check, and #467 asks for them.

Alternative: move the tests that read pages out of the Rust workspace. Then `docs/**` needs no read paths. That is a larger change of the tests.

### D2: The job `affected` decides with `dorny/paths-filter`

```yaml
affected:
  name: affected
  runs-on: ubuntu-latest
  outputs:
    rust: ${{ steps.filter.outputs.other != 'false' || steps.filter.outputs.read != 'false' }}
  steps:
    - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
    - uses: dorny/paths-filter@ceb8a2b8f2d89434be7ff52d3de7ec3738c5cc9d # v4.0.3
      id: filter
      if: github.event_name == 'pull_request'
      with:
        token: ''
        predicate-quantifier: some-with-excludes
        filters: |
          other:
            - '**'
            - '!openspec/changes/**'
            - '!openspec/specs/**'
            - '!architecture/**'
            - '!docs/**'
          read:
            - docs/src/content/docs/decisions/**
            - docs/src/content/docs/guides/client.md
            - docs/src/content/docs/contributing/spikes.md
```

`other` is true if a file outside the skipped paths changed. `read` is true if a file under the read paths changed. The token is empty, so the action compares the checked-out merge commit with the base of the pull request. Both commits are fixed for the run. If no Rust file differs between them, the merge commit has the Rust code of a commit of `main`. The live list of the API can be of a later commit, and it ends at 3,000 files. The action counts a moved file as one deleted and one added file. So a Rust file that moves to `docs/` gives true.

The output compares with `!= 'false'`. A missing answer is the empty text, so it gives true. The job has no `continue-on-error`. An error of Git fails the step, the job and then `ci-ok`.

Alternative: `paths-ignore` of the workflow. The whole workflow then does not start, and `ci-ok` blocks the merge.

Alternative: the action `tj-actions/changed-files`. It does the same work with more options. Attackers changed its tags in 2025.

Alternative: `git diff` in a `mise` task. It needs the history, the base commit and a write to `GITHUB_OUTPUT`, and that is a script of our own.

### D3: The job `rust` runs unless the output is false

`rust` gets `needs: affected` and `if: needs.affected.outputs.rust != 'false'`. GitHub adds an implicit `success()` to that condition. So if `affected` fails, `rust` is skipped, and D4 makes `ci-ok` fail.

The requirement "One task builds mu for use" says today that the job has no `if`, so that nothing can skip the build. The change permits this one condition. The step that runs `mise run build` still has no `if`.

### D4: `ci-ok` accepts the skip that the job decided

`ci-ok` needs `affected` too, and gives this list to `alls-green`:

```yaml
allowed-skips: commits${{ needs.affected.outputs.rust == 'false' && ', rust' || '' }}
```

| `affected` | Output | `rust` | `ci-ok` |
|---|---|---|---|
| succeeds | `false` | skipped | passes |
| succeeds | `true` | succeeds | passes |
| succeeds | `true` | skipped or fails | fails |
| fails | any | skipped | fails, because `affected` is on no list |

`always()` stays, so `ci-ok` always runs.

### D5: A push to `main` always runs the job `rust`

The filter step runs for a pull request only. For a push, its answers are empty, so the output is true.

- The caches that each pull request restores come from the runs on `main`.
- The workflow cancels the older run of a branch when a new push comes. With a skip on `main`, an archive that merges just after a Rust change cancels the Rust check of that change, and no later run repeats it until the next Rust change.
- The run on `main` covers a wrong entry of the list, and two pull requests that pass alone and fail together.
- Nobody waits for that run.

Alternative: skip on `main` too. It saves the two `rust` jobs of each such merge, 7 minutes on Linux and 9.5 minutes on macOS for the last archive, and it needs another rule for the canceled run.

### D6: The checkout of `rust` leaves the skipped files out

```yaml
sparse-checkout-cone-mode: false
sparse-checkout: |
  /*
  !openspec/changes/**
  !openspec/specs/**
  !architecture/**
  !docs/**
  docs/src/content/docs/decisions/**
  docs/src/content/docs/guides/client.md
  docs/src/content/docs/contributing/spikes.md
```

This is how a new test stays covered. A pull request with a new test changes a Rust file, so the job `rust` runs. If the test reads a skipped file, the file does not exist there, and the test fails. The author then adds the file to the read paths. This holds for each way to open a file by its path: a test, `include_str!`, a build script or a task.

It does not hold for a test that lists a directory and reads what it finds. Such a test sees only the read files of that directory, and passes. No test does this today outside the read paths. The comment in the workflow and the page say that the author of such a test adds the directory to the read paths. A pull request that makes the skipped paths longer changes `ci.yml`, so it runs the job with the new list too.

On the machine of the author the file exists, so the test passes there. A comment in the workflow and the page `contributing/build.md` name this cause.

Alternative: a test that searches the Rust source for paths. It does not see a path that the code builds from parts, as `spike_records.rs` does.

### D7: A condition in `hk.pkl` asks git

The step `check` gets a `step_condition`. `hk` gives it `from_ref`, `to_ref` and `hook_stdin`.

```pkl
local skippedPaths = List("openspec/changes/**", "openspec/specs/**", "architecture/**", "docs/**")
local readPaths = List(
    "docs/src/content/docs/decisions/**",
    "docs/src/content/docs/guides/client.md",
    "docs/src/content/docs/contributing/spikes.md"
)
```

The names are not `skipped` and `read`, because `read` is a keyword of Pkl. The condition is true, and the step runs, in each of these cases:

1. `hook_stdin` holds more than one line. `hk` gives the condition the range of the first ref only.
2. `git diff --quiet --no-renames <range>` with the pathspec `.` and one `:(exclude,glob)` for each skipped path does not exit with 0.
3. The same command with one `:(glob)` for each read path does not exit with 0.

The range is `<from>..<to>` if the line in `hook_stdin` ends with `from_ref`, which is then the commit that the remote branch has now. So a forced push that drops a Rust commit counts as a change of Rust. Else the branch is new, and the range is `refs/remotes/origin/main...<to>`. So newer commits on `main` do not count. The condition does not use `from_ref` there, because `hk` can give an old tracking branch, and then the older commits of the branch do not count. Also, no name of a branch goes into the shell command.

The setting `display_skip_reasons` makes the hook name the step that the condition skipped.

`git diff --quiet` exits with 1 for a difference and with 128 for an error. So an unknown commit runs the check. A trial with `hk` 2.16.0 in a scratch repository, with the list of D1, gave these results. The trial of `exclude` had only the two OpenSpec directories as its list.

| Push | `exclude` | Condition |
|---|---|---|
| Only a file under `openspec/changes/`, `openspec/specs/` or `architecture/`, another guide, or `docs/package.json` | skips | skips |
| A decision page, `guides/client.md` or `contributing/spikes.md` | not tried | runs |
| A changed Rust file, or `openspec/config.yaml` | runs | runs |
| A deleted Rust file | skips | runs |
| A Rust file that moves to `openspec/changes/` | skips | runs |
| A binary file | skips | runs |
| Two refs, the second one with a Rust file | not tried | runs |
| A forced push that drops a Rust commit, also with a new OpenSpec commit | not tried | runs |
| A forced push that drops an OpenSpec commit | not tried | skips |
| A remote commit that git does not know | not tried | runs |
| A deleted branch | not tried | runs |
| A new branch with only a file under `openspec/changes/`, also if `main` has newer Rust commits | not tried | skips |
| A new branch with a Rust file too | not tried | runs |
| A new branch whose Rust commit is in an old tracking branch | not tried | runs |

Alternative: `exclude` of the step. #592 asks if `hk` can state the list as an exclusion. It can, but the table shows three pushes that it skips and must not skip.

### D8: Worktrunk copies the build of the main checkout into a new worktree

The repository gets the file `.config/wt.toml`:

```toml
[step.copy-ignored]
include = ["/target/debug/"]
reflink-only = true

[pre-start]
target = "wt step copy-ignored"
```

Worktrunk then copies `target/debug/` of the main checkout before a new worktree is ready. The measurements, on a Mac with 16 cores, one after another, with `mise run check`:

| Build | Time | Load average at the start, the highest, at the end | Size of `target/` |
|---|---|---|---|
| Cold, first run | 230 s | 32, 87, 61 | 9.6 GB |
| Cold, second run | 122 s | 6, 36, 29 | 9.6 GB |
| Again in the same worktree | 47 s | 12, 15, 15 | 9.5 GB |
| A new worktree with a copy | 78 s: 4 s for the copy and 74 s for the check | 17, 36, 28 | 12 GB, shared with the source |
| A new worktree with a copy from the main checkout, through `.config/wt.toml` | 118 s: 3 s for the copy and 115 s for the check | 10, 23, 20 | 19 GB, the most of it shared with the source |
| `sccache` 0.21.0 with an empty cache | 121 s | 27, 47, 37 | 9.6 GB, and 0.7 GB for the cache |
| A new worktree with a filled `sccache` | 88 s | 37, 37, 29 | 8.8 GB, and 0.8 GB for the cache |

Other agents used the machine, so the load was not equal. The first cold run had almost twice the time of the second one, because of the load. The second cold run had the lowest load at its start, so it is the careful number to compare with. The first copy then saves about 45 s of 122 s, and `sccache` about 35 s. The first copy had its best case, because its source was a worktree at the same commit with a current build. It also copied the other ignored files of that worktree, and not only `target/debug/`.

The copy from the main checkout saved almost nothing. Its last build was 4 days old, and `Cargo.lock` changed after that build. So cargo compiled 253 crates again, of the 476 of a cold build. The copy is as useful as the build of the main checkout is current.

The gain is small on a free machine. It is the proposal all the same, because it costs one small file, it removes most of the compile work of a new worktree, and compile work is what becomes slow under load.

- After the copy, cargo compiled the nine crates of the workspace again and no dependency. The cold build compiled 476 crates. So the new worktree uses no build of our own crates from another checkout.
- The file is in the repository, so it needs no change of the machine. A person with no worktrunk gets a cold build, as today.
- `reflink-only` shares the blocks on the disk with the source. On a file system that cannot do this, worktrunk copies nothing.
- The copy leaves out `target/local/`, so a new worktree does not hold the `mu` of another branch. It also leaves out `docs/node_modules/` and each `.env` file.
- The hook blocks, so no build starts in the new worktree before the copy ends. `post-start` is the usual place, but it runs in the background.
- Worktrunk asks each person once to approve a hook of a repository. Until then, it runs no hook for that operation. So the owner approves it once on the machine with `wt config approvals add`.
- If the main checkout has no build, the step copies nothing and succeeds. If its build is old, cargo compiles the dependencies that changed, and each crate that uses them. So a person who wants the gain runs `mise run check` in the main checkout after a change of `Cargo.lock` or of the Rust release. The page says this.

Alternative: `sccache`. It saves less than the copy here, because it does not keep the crates that link, such as our test programs and the macros. It also needs configuration of the machine: an installed tool, `RUSTC_WRAPPER`, and the root of each checkout in `SCCACHE_BASEDIRS` of its server. With that last setting, a hit can hold the value of `CARGO_MANIFEST_DIR` from another checkout, as the documentation of `sccache` says. Our tests find the files of the repository with that variable, so a test can read the files of another branch.

Alternative: neither. Then #592 records the reason, and each new worktree costs one cold build of 2 minutes on a free machine.

### D9: What enforces each rule

| Rule | Enforced by |
|---|---|
| The three copies of the list are equal | Test in `repo_config.rs` |
| The output, the condition of `rust` and the allowed skips have the form of D2, D3 and D4 | Test in `repo_config.rs` |
| No Rust test reads a skipped file | The job `rust`, through D6 |
| The step `check` has the condition of D7 | Test in `repo_config.rs` |
| The page states the rule | Review alone |
| A new worktree gets a copy of the build | `.config/wt.toml`. Review alone, because only worktrunk reads the file |
| GitHub and `hk` act on the configuration as the tables of D4 and D7 say | Tasks 2.3 and 4.1, by hand |

The change adds no entry point, no exit point and no seam of the program. So it adds no span and no metric.

## Risks / Trade-offs

- [A third-party action decides a skip] → It gets no token, the job can only read the content of this public repository, and its commit is pinned. Renovate updates the pin, as it does for the other actions.
- [The new job delays the start of `rust`] → The job has one checkout and one step. Task 4.1 records its time.
- [A page under `docs/` changes the read paths and a person forgets one copy] → The test compares the three copies.
- [The check of a pull request passes, and `main` changes before the merge] → The ruleset does not ask for a branch that is up to date. This is so today for each job.

## Migration Plan

The change lands in one pull request. That pull request changes `ci.yml`, so it runs the full check itself. To go back, revert the commit. The ruleset does not change.

## Requirement map

| Requirement | Decision |
|---|---|
| One list of paths decides the skip of the Rust check | D1, D2, D6, D7 |
| CI skips the Rust job for a change that cannot break it | D2, D3, D5 |
| The Rust job has no skipped file | D6 |
| The push hook skips the Rust check for a push that cannot break it | D7 |
| Hooks call the tasks | D7 |
| The main branch requires the checks | D4 |
| One task builds mu for use | D3 |

## Reuse

- The job `affected` in `.github/workflows/ci.yml` uses the action paths-filter of D2, in the form of the example "Execute job in a workflow only if some file in a subfolder is changed" of its documentation.
- The allowed skips extend the step with the action alls-green of `.github/workflows/ci.yml`.
- The condition in `hk.pkl` uses `exec_ok` of `hk` and `git diff`.
- The file `.config/wt.toml` (new) uses `wt step copy-ignored` of worktrunk.
- The new tests in `crates/mu-cli/tests/repo_config.rs` follow `hk_pins_match` for two files that must agree, and `aggregate_gaps` and `hook_gaps` for a list of gaps with a text that breaks each rule.

## Invariants

- I1: The three copies of the list hold the same skipped paths and the same read paths. Enforced: `crates/mu-cli/tests/repo_config.rs`. Test: `one_path_list_decides_the_skip`.
- I2: The output of `affected` is false only for a pull request with two answers that are false, for two fixed commits. Enforced: `.github/workflows/ci.yml`. Test: `ci_skips_rust_by_the_decision_only`.
- I3: `ci-ok` accepts a skip of `rust` only if that output is false, and accepts no skip and no failure of `affected`. Enforced: `.github/workflows/ci.yml`. Test: `ci_ok_covers_every_job`.
- I4: The step `check` runs if git cannot compare the commits, or if the push has more than one ref. Enforced: `hk.pkl`. Test: `hooks_call_the_tasks`.

## Not covered

- A run of the job `rust` on the machine of an author with a test that reads a skipped file. The file exists there, so the test passes, and CI reports it.
- A test that lists a directory under a skipped path and reads what it finds. D6 says what its author does.
- A build that writes to `target/debug/` of the main checkout while worktrunk copies it. Cargo then builds the parts again that it does not accept.
- A skipped file whose change breaks a Rust check that does not read it through a path. No such check exists.
- A push from a working tree that holds uncommitted changes. The check reads the working tree, and the condition reads the commits. This is so today.
- A clone whose remote for this repository is not `origin`. The comparison of a new branch then fails, and the check runs.
