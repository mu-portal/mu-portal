# Design

## Context

The job `affected` of `.github/workflows/ci.yml` lists the changed files with `dorny/paths-filter` and says if the job `rust` runs. The job has a static matrix of two systems. See proposal.md for the reason of the change.

These facts are checked:

| Fact | Source |
|---|---|
| `jobs.<id>.if` is evaluated before the matrix, so it cannot leave out one system | GitHub documentation, workflow syntax |
| A matrix can come from an expression with `fromJSON` and `needs` | GitHub documentation, expressions |
| `needs.<id>.result` is one value for the whole job: `success`, `failure`, `cancelled` or `skipped` | GitHub documentation, contexts. It does not say how the legs of a matrix combine |
| A cancelled macOS leg beside a passed Linux leg fails `ci-ok` | Runs 52660719774 and 52656722164 of this repository |
| `labeled` is an activity of its own, and `edited` is another one | GitHub documentation, events |
| With `list-files: json`, the filter action gives the matched files, also the deleted ones, and a moved file as two files | The README and `src/git.ts` at the pinned commit |

## Goals / Non-Goals

**Goals:**

- The macOS runner gets a pull request only if its result can differ from the one of Linux.
- Each doubt runs both systems.

**Non-Goals:**

- No change to the files that decide if the job `rust` runs at all.
- No finer rule, such as one for the changed lines of a file.

## Decisions

### D1: The matrix leaves the system out, and no leg is skipped

The matrix of the job `rust` is `fromJSON(needs.affected.outputs.macos == 'false' && '["ubuntu-latest"]' || '["ubuntu-latest", "macos-latest"]')`. Both lists are literals of the workflow, so the matrix is never empty, and a missing answer gives both systems.

A system that is not needed has no job. So `needs.rust.result` covers exactly the jobs that ran, and `ci-ok` keeps its rule: it permits a skip of `rust` only after the decision of `affected`. A leg that failed or was cancelled still fails `ci-ok`. For this reason the requirement "The main branch requires the checks" does not change, although the issue expected it.

Alternatives: a second job for macOS needs one more allowed skip in `ci-ok` and a copy of each step. A condition on each step of the macOS leg still takes the runner, and it shows a green macOS check that checked nothing.

Enforced by: `ci_runs_the_build_task`, `ci_skips_rust_by_the_decision_only` and `ci_ok_covers_every_job`.

### D2: A script searches for the conditions at the time of the run

The task `ci:rust-systems` runs `scripts/rust_systems.py`. The script gets the list of files from the filter, so it holds no copy of the skipped paths. It gets the base from the output of the step `merge`, which `scripts/merged_base.py` writes after its check of the second parent. The script finds no base of its own, and an empty base needs macOS. It asks `git grep` for the Rust files with a platform condition, in the checked-out commit and in the base. A changed file in one of the two answers needs macOS. The option `-z` keeps git from writing a name outside ASCII in another form than the filter does.

| Form | How it goes stale | What catches it |
|---|---|---|
| A list of paths in the workflow | A new file gets a `cfg`, or a file moves. This happens in ordinary work | Nothing, unless a test compares the list with the code. That test is the scan |
| A scan at the time of the run | Somebody writes a condition in a form that the pattern does not know | The run of `main`, after the merge |

The scan is the choice, because ordinary work does not make it stale. The pattern knows `target_os`, `target_vendor`, `target_family`, `target_env`, `target_arch`, `target_feature`, `target_has_atomic`, `unix` and `windows` in a `cfg`, `consts::OS`, `consts::FAMILY`, `consts::ARCH` and `env::consts`, also in a grouped import such as `env::{self, consts}`. It holds no `\b`, because the git of a Mac then misses `cfg(unix)` and gives no error. On the commit 1dedb50c it finds the 18 files of the issue under `crates/`. It also finds one under `spikes/`, which the Rust check does not build, so that one does not count. A match in a comment or a string counts too, which only runs macOS once more.

Enforced by: `scripts/test_rust_systems.py`.

### D3: Each other file needs macOS, unless its folder is known

A fixed list of build files goes stale in the unsafe direction: the list of the issue does not hold `rust-toolchain.toml`. So the script holds the opposite list, the places whose files cannot differ by platform: `crates/` without each `Cargo.toml`, each `build.rs` and the folder `build/` of a crate, `spikes/`, `.agents/`, `openspec/` and `renovate.json`. A file anywhere else needs macOS. If this list goes stale, macOS runs without need.

Of the 255 commits of December that needed the job, 161 need macOS with this list and 157 with the list of the issue.

Enforced by: `scripts/test_rust_systems.py`.

### D4: A line in the description asks for macOS

The line is `Check on macOS: yes`. An edit of the description already starts CI, and the event holds the new text. The line `Changelog: none, <reason>` works in the same way. Spaces, a bullet or a quote mark can stand before the line, its letter case does not matter, and a reason can follow `yes`. A description from the web form has Windows line ends, which change nothing.

The line does not start the job `rust`. A pull request of only skipped paths skips the job on both systems as today, also with the line, because the skipped paths decide first.

Alternative: a label. The workflow does not run for a new label, so a label counts only at the next push. With the trigger `labeled`, each label starts a run and cancels the one in progress, also the label `review-ready`.

Enforced by: `scripts/test_rust_systems.py`.

### D5: An earlier result counts only for the systems that are needed

`scripts/earlier_rust.py` finds each job by the start `rust (`, and not by the name of a system. It requires a pass of each system that it finds. For a commit that ran Linux only it finds one job. So it must know if macOS is needed: the step gets the answer of D2, and then a missing `rust (macos-latest)` is a doubt. Only the answer `false` means that macOS is not needed, so an empty answer needs it. The new step stands before the step `earlier`, and `decision_gaps` pins this link.

The output `macos` is also true if the step `earlier` answered `passed=false`. A step that did not run gives no answer, and that is no doubt. So the first run of a new commit follows D2, and an edit after a doubt runs both systems. So if somebody takes back the request of D4 after the macOS job failed, the new run checks macOS again.

Enforced by: `scripts/test_earlier_rust.py` and `ci_skips_rust_by_the_decision_only`.

### D6: The release gate asks for a macOS job

`scripts/rust_check.py` also finds the jobs by the start `rust (`. It reads only the runs of a push to `main`, so a pull request that ran Linux only does not count there. Until now a passed job `rust` always included macOS, because the matrix was static. Now the script requires a passed `rust (macos-latest)` itself. It holds this name in one constant, and `scripts/earlier_rust.py` imports it.

Enforced by: `scripts/test_rust_check.py`.

## Risks / Trade-offs

- [A platform difference with no condition, such as a pseudo-terminal, the file system or time, shows on `main` after the merge] → the run of `main` fails, the release gate refuses, and a new pull request repairs it. The hook before a push runs `mise run check` on the machine of the author, so a push from a Mac with the hooks checks macOS before the pull request. A push from Linux, a cloud session or Renovate does not. The line of D4 is for a change where the author expects a difference.
- [The saving is small in a week with many build files] → accepted. Of the 161 commits of December that need macOS, 97 changed a build file and no Rust file with a condition.
- [The list of files reaches the script in one variable, which Linux limits to 128 KiB] → the paths of all 758 files outside the skipped paths need 28 KiB. Above the limit the step fails, and `ci-ok` fails with it.

## Requirement map

| Requirement | Decision |
|---|---|
| A pull request runs the Rust check on macOS only where the platform can matter | D1, D2, D3 |
| A pull request can ask for the macOS check | D4 |
| One task builds mu for use | D1 |
| An edit reuses a passed Rust result | D5 |
| A doubt runs the Rust check | D5 |
| A final version needs a passed Rust check | D6 |

## Reuse

- `scripts/rust_systems.py` (new) follows `scripts/merged_base.py`, a script of the same job that writes to the output of its step.
- The base commit comes from `scripts/merged_base.py`.
- `scripts/conftest.py` (new) gets the git helper and the isolation of git from `scripts/test_merged_base.py`, and that test and `scripts/test_rust_systems.py` (new) both use it.
- `scripts/earlier_rust.py` imports the name of the macOS job from `scripts/rust_check.py`, as it imports `gh` and `Refused`.
- The task `ci:rust-systems` in `mise.toml` follows the task `ci:merged-base`.
- The guards in `crates/mu-cli/tests/repo_config.rs` get the new facts of the workflow. No new test reads the workflow.
- The search for the line follows the task `lint:change-note` in `mise.toml`.

## Invariants

- I1: The job `rust` leaves macOS out only after an answer that is false. Enforced: `.github/workflows/ci.yml`. Test: `ci_skips_rust_by_the_decision_only`.
- I2: An answer that macOS is not needed has a base commit, a list of files and two answers of git. Enforced: `scripts/rust_systems.py` (new). Test: `scripts/test_rust_systems.py::test_a_doubt_needs_macos`.
- I3: The check `ci-ok` permits no other skip than today. Enforced: `.github/workflows/ci.yml`. Test: `ci_ok_covers_every_job`.
- I4: A release never passes on a Rust check with no macOS job. Enforced: `scripts/rust_check.py`. Test: `scripts/test_rust_check.py::test_a_check_with_no_macos_job`.

## Not covered

- A Rust file with no condition of its own whose module is under a condition in another file. None exists today: the one such module stands inside `keychain.rs`. The run of `main` catches a later one.
- A Rust file whose code differs by platform at the time of the run, with no condition, such as a call of `uname`. The run of `main` catches it.
- A pull request that somebody closes after a requested macOS job failed, edits to remove the line, and opens again. The new run then decides from the files.
- No test of the project can show how GitHub names a job that it skips before it reads the matrix. If the name changes, `scripts/earlier_rust.py` sees a doubt and runs both systems. If the name also loses the start `rust (`, `scripts/rust_check.py` refuses each release after a commit of only text. A trial pull request shows the name before the merge.
- A difference that no form of the pattern names: a direct use of `std::os::linux`, a `cfg` name that a build script sets, a file under `crates/` that is not Rust and that a test runs, or a changed file whose name is not UTF-8. The author can ask for macOS, and the run of `main` catches it.
- A person who runs an older run again, after an edit asked for macOS. That run holds the older description, so it can end with a green `ci-ok` on Linux only. The Contributing page says so.
- A merge between an edit that asks for macOS and the start of its run. The green `ci-ok` of the earlier run is still valid then. The Contributing page says so.
- A `cfg` over several lines with `unix` or `windows` on a line of its own, because `git grep` reads one line at a time. Both names have the same value on Linux and on macOS.
- A grouped import of `consts` over several lines, for the same reason. The run of `main` catches it.
- A `target_pointer_width` or a `target_endian`. Each has the same value on the Linux and the macOS machines of the check.
- The whole request line inside a comment of several lines. It counts as a request, so macOS runs without need.
- A list of files or a description above the limit of 128 KiB for one variable. The job `affected` then fails, and `ci-ok` fails with it. Nothing is skipped.
