# Design

## Context

See proposal.md for the motivation. These facts shape the approach. The sources are the code of this repository at `eb10636a`, the source of `hk` 2.16.0 and of `dorny/paths-filter` 4.0.3, and the documentation of GitHub.

- These checks read files outside `crates/`. The search covered each use of `repo_file`, `repo_root`, `files_under`, `CARGO_MANIFEST_DIR` and `include_str!`.

| File or directory | Reader in `crates/` |
|---|---|
| `docs/src/content/docs/decisions/` | `mu-cli/tests/spike_records.rs` |
| `docs/src/content/docs/guides/client.md` | `mu-tui/tests/keymap.rs` |
| `docs/src/content/docs/contributing/spikes.md`, `openspec/config.yaml` | `mu-cli/tests/repo_config.rs` |
| `mise.toml`, `hk.pkl`, `deny.toml`, `renovate.json`, `rust-toolchain.toml`, `.config/nextest.toml`, `.github/workflows/`, `.github/rulesets/main.json`, `Cargo.lock` | `mu-cli/tests/repo_config.rs` |
| `CHANGELOG.md`, `.changes/`, `.changie.yaml`, `.github/pull_request_template.md` | `mu-cli/tests/changelog.rs` |
| `spikes/` | `mu-cli/tests/spike_records.rs`, `mu-cli/tests/workspace_boundary.rs` |

- A check of the list: `mise run test` ran in a tree without the skipped files of D1, and with the read files. All 4,411 tests passed, and the doc tests passed too.
- `hk` gives a step the files of a push that still exist. An `exclude` then skips the step for a push that only deletes a Rust file, for a push that moves a Rust file to a skipped path, and for a push that changes a binary file.
- The step `docs:check` and the job `docs` already cover `docs/` and `architecture/`. The step `specs` and the job `hooks` already cover `openspec/`.
- `alls-green` takes a list of the jobs that can be skipped. It refuses each skip of a job that is not on the list.
- GitHub lists at most 3,000 files of a pull request. `paths-filter` reads that list.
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
  permissions:
    pull-requests: read
  outputs:
    rust: >-
      ${{ steps.filter.outputs.other != 'false'
      || steps.filter.outputs.read != 'false'
      || github.event.pull_request.changed_files >= 3000 }}
  steps:
    - uses: dorny/paths-filter@ceb8a2b8f2d89434be7ff52d3de7ec3738c5cc9d # v4.0.3
      id: filter
      if: github.event_name == 'pull_request'
      with:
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

`other` is true if a file outside the skipped paths changed. `read` is true if a file under the read paths changed. The job needs no checkout, because the action asks the API of GitHub for the files. The action counts a moved file as one deleted and one added file. So a Rust file that moves to `docs/` gives true.

The output compares with `!= 'false'`. A missing answer is the empty text, so it gives true. The job has no `continue-on-error`. An error of the API fails the step, the job and then `ci-ok`.

Alternative: `paths-ignore` of the workflow. The whole workflow then does not start, and `ci-ok` blocks the merge.

Alternative: the action `tj-actions/changed-files`. It does the same work with more options. Attackers changed its tags in 2025.

Alternative: `git diff` in a `mise` task. It needs the history, the base commit and a write to `GITHUB_OUTPUT`, and that is a script of our own.

### D3: The job `rust` runs unless the output is false

`rust` gets `needs: affected` and `if: needs.affected.outputs.rust != 'false'`. GitHub adds an implicit `success()` to that condition. So if `affected` fails, `rust` is skipped, and D4 makes `ci-ok` fail.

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

Alternative: skip on `main` too. It saves about 6 minutes of a runner for each such merge, and it needs another rule for the canceled run.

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

This is how a new test stays covered. A pull request with a new test changes a Rust file, so the job `rust` runs. If the test reads a skipped file, the file does not exist there, and the test fails. The author then adds the file to the read paths. This holds for each way to read a file: a path in a test, `include_str!`, a build script or a task. A pull request that makes the skipped paths longer changes `ci.yml`, so it runs the job with the new list too.

On the machine of the author the file exists, so the test passes there. A comment in the workflow and the page `contributing/build.md` name this cause.

Alternative: a test that searches the Rust source for paths. It does not see a path that the code builds from parts, as `spike_records.rs` does.

### D7: A condition in `hk.pkl` asks git

The step `check` gets a `step_condition`. `hk` gives it `from_ref`, `to_ref` and `hook_stdin`.

```pkl
local skipped = List("openspec/changes/**", "openspec/specs/**", "architecture/**", "docs/**")
local read = List(
    "docs/src/content/docs/decisions/**",
    "docs/src/content/docs/guides/client.md",
    "docs/src/content/docs/contributing/spikes.md"
)
```

The condition is true, and the step runs, in each of these cases:

1. `hook_stdin` holds more than one line. `hk` gives the condition the range of the first ref only.
2. `git diff --quiet --no-renames <from>...<to>` with the pathspec `.` and one `:(exclude,glob)` for each skipped path does not exit with 0.
3. The same command with one `:(glob)` for each read path does not exit with 0.

`git diff --quiet` exits with 1 for a difference and with 128 for an error. So an unknown commit runs the check. A trial with `hk` 2.16.0 in a scratch repository, with the two OpenSpec directories as the list, gave these results:

| Push | `exclude` | Condition |
|---|---|---|
| Only a file under `openspec/changes/` | skips | skips |
| A changed Rust file, or `openspec/config.yaml` | runs | runs |
| A deleted Rust file | skips | runs |
| A Rust file that moves to `openspec/changes/` | skips | runs |
| A binary file | skips | runs |
| Two refs, the second one with a Rust file | not tried | runs |
| A remote commit that git does not know | not tried | runs |
| A deleted branch | not tried | runs |
| A new branch with only a file under `openspec/changes/` | not tried | skips |
| A new branch with a Rust file too | not tried | runs |

Alternative: `exclude` of the step. #592 asks if `hk` can state the list as an exclusion. It can, but the table shows three pushes that it skips and must not skip.

### D8: No tool for the warm build of a new worktree in this change

The proposal is to add neither `sccache` nor a copy of `target/` with this change. The measurement has one result so far, on a Mac with 16 cores, at `eb10636a`:

| Build | Time | Load average at the start and the end | Size of `target/` |
|---|---|---|---|
| A cold `mise run check` | 230 s | 32 and 61 | 9.6 GB |
| A copy of `target/` through `wt step copy-ignored`, then the check | not measured | | |
| `sccache` 0.21.0 | not measured | | |

In the cold run, the build of the tests took 177 s and the tests took 47 s. So a warm build can save 3 minutes at most. The 15 minutes of #592 came from a machine with a load average above 100.

Two facts count against each option, whatever its time is:

- Both are configuration of a machine. `sccache` needs `RUSTC_WRAPPER`, and its one server needs the root of each checkout in `SCCACHE_BASEDIRS`. The copy is a hook of worktrunk, and the hooks of this machine are in the configuration of its user.
- With `SCCACHE_BASEDIRS`, a hit can hold the value of `CARGO_MANIFEST_DIR` from another checkout. The documentation of `sccache` says so. Our tests find the files of the repository with that variable, so a hit can make a test read the files of another branch.

The page `contributing/build.md` says that the first check of a new worktree is a cold build. Task 3.2 writes the reason into #592. If the owner chooses an option after the two other measurements, the owner gets a follow-up issue for it, because it changes no file of CI or of the hook.

### D9: What enforces each rule

| Rule | Enforced by |
|---|---|
| The three copies of the list are equal | Test in `repo_config.rs` |
| The output, the condition of `rust` and the allowed skips have the form of D2, D3 and D4 | Test in `repo_config.rs` |
| No Rust test reads a skipped file | The job `rust`, through D6 |
| The step `check` has the condition of D7 | Test in `repo_config.rs` |
| The page states the rule | Review alone |
| GitHub and `hk` act on the configuration as the tables of D4 and D7 say | Tasks 2.3 and 4.1, by hand |

The change adds no entry point, no exit point and no seam of the program. So it adds no span and no metric.

## Risks / Trade-offs

- [A third-party action decides a skip] → It has only the permission to read pull requests, it runs with no checkout, and its commit is pinned. Renovate updates the pin, as it does for the other actions.
- [The new job delays the start of `rust`] → The job has one step and no checkout. Task 4.1 records its time.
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

## Reuse

- The job `affected` in `.github/workflows/ci.yml` uses the action paths-filter of D2, in the form of the example "Execute job in a workflow only if some file in a subfolder is changed" of its documentation.
- The allowed skips extend the step with the action alls-green of `.github/workflows/ci.yml`.
- The condition in `hk.pkl` uses `exec_ok` of `hk` and `git diff`.
- The new tests in `crates/mu-cli/tests/repo_config.rs` follow `hk_pins_match` for two files that must agree, and `aggregate_gaps` and `hook_gaps` for a list of gaps with a text that breaks each rule.

## Invariants

- I1: The three copies of the list hold the same skipped paths and the same read paths. Enforced: `crates/mu-cli/tests/repo_config.rs`. Test: `one_path_list_decides_the_skip`.
- I2: The output of `affected` is false only for a pull request with two answers that are false and fewer than 3,000 files. Enforced: `.github/workflows/ci.yml`. Test: `ci_skips_rust_by_the_decision_only`.
- I3: `ci-ok` accepts a skip of `rust` only if that output is false, and accepts no skip and no failure of `affected`. Enforced: `.github/workflows/ci.yml`. Test: `ci_ok_covers_every_job`.
- I4: The step `check` runs if git cannot compare the commits, or if the push has more than one ref. Enforced: `hk.pkl`. Test: `hooks_call_the_tasks`.

## Not covered

- A run of the job `rust` on the machine of an author with a test that reads a skipped file. The file exists there, so the test passes, and CI reports it.
- A skipped file whose change breaks a Rust check that does not read it through a path. No such check exists.
- A push from a working tree that holds uncommitted changes. The check reads the working tree, and the condition reads the commits. This is so today.
- A branch on the remote with a shell command in its name. `hk` puts the name of the ref into the command only for a branch that git has no remote commit for, and only a person with write access can make that name.
- A pull request whose list of files changes while the job runs. The new push starts a new run, and the concurrency group cancels the older one.
