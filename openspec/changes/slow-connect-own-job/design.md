# Design

## Context

See `proposal.md` for the reason, and `explore.md` for the facts and the choices of the owner.

The job `rust` in `.github/workflows/ci.yml` has a matrix with one key, `os`. Its last two steps run only on `ubuntu-latest`: `mise run ci:free-disk` and `mise run test:slow-connect`. Three places depend on the shape of the job:

- The job `ci-ok` needs each job id of the workflow.
- `scripts/earlier_rust.py` reads the checks of a commit. It counts each check whose name starts with `rust (`, and it knows the name of a skipped job, which has no value of the matrix filled in.
- `scripts/rust_check.py`, the release gate, counts each check whose name starts with `rust (`.

## Goals / Non-Goals

**Goals:**

- The run with a slow connect starts at the same time as the Linux check.
- `ci-ok`, the skip for an edit and the release gate need a pass of that run, with no new logic.

**Non-Goals:**

- No change of when the run happens, and no change of the task or of the tests.
- No change of the runner profile of Namespace.

## Decisions

### D1: The run is a third entry of the matrix

The matrix gets the key `slow` with the one value `false`, and one `include` entry with `os: ubuntu-latest` and `slow: true`. The `include` entry sets another value for `slow`, so GitHub makes a new entry and does not add its keys to the Linux entry. The name of the job becomes `rust (${{ matrix.os }}${{ matrix.slow && ', slow-connect' || '' }})`. The checks are `rust (ubuntu-latest)`, `rust (macos-latest)` and `rust (ubuntu-latest, slow-connect)`.

The expression that chooses the runner reads `matrix.os`, so the new entry runs on the runner of `LINUX_RUNNER`, as the Linux check does.

Alternative: a job with an id of its own. It needs a copy of the setup steps, a second place for the list of the skipped paths, a new id in `ci-ok`, and new logic in both scripts. The owner chose the entry of the matrix on 2026-12-31.

### D2: Each entry makes one build

The steps `mise run check` and `mise run build` get the condition `${{ !matrix.slow }}`. The step `mise run test:slow-connect` gets the condition `matrix.slow`. The step `mise run ci:free-disk` and its task go away: the step made room for a second build in one job, and no job makes two builds now.

Each setup step stays with no condition on `slow`, so the new entry has the same checkout, tools and caches.

### D3: Only the entry of a system saves the Rust cache of GitHub

The key of `Swatinem/rust-cache` holds the id of the job and not the values of the matrix. So both Linux entries have one key, and the entry that ends first saves the cache. The feature `slow-connect` changes no dependency, so the new entry needs only a part of what the Linux check builds. The step gets `save-if: ${{ !matrix.slow }}`: the new entry reads the cache and does not save it.

This holds only on a runner with no cache volume. With a volume, the job uses no cache of GitHub.

### D4: The scripts count the new entry by its name

The name of the new check starts with `rust (`. So `scripts/earlier_rust.py` takes it for one more result that must pass, and `scripts/rust_check.py` refuses a release whose new check did not pass. The logic of both scripts stays.

One thing changes: how `scripts/earlier_rust.py` knows a skipped job. Before, `UNSTARTED` held the whole name, which was the text of `name` in the workflow. GitHub does not show that text for the new name. It prints each expression again, with brackets around each `&&` and `||`, so the name of a skipped job is `rust (${{ matrix.os }}${{ ((matrix.slow && ', slow-connect') || '') }})`. A skipped job of another repository with a name of the same form shows this, and the suite review of this change found it. So `UNSTARTED` becomes the start `rust (${{`, and the script knows a skipped job by that start. The name of a job that started holds no expression, so it never starts this way. The rule also holds for a job that an earlier run skipped under the old name.

Alternative: the text of `name` in the form that GitHub prints, in the workflow and in the script. It depends on how GitHub prints an expression, which no test of this repository can read.

A test compares the start with the `name` in the workflow. A step of the workflow follow-up in `tasks.md` reads the real name on the pull request that archives the change.

### D5: The entry of the slow connect writes the cache volume

On a push to `main`, each of the two Linux jobs gets a copy of the cache volume of Namespace, and the job that ends last wins. The change adds no setting for it. The owner accepted this on 2026-12-31.

### What enforces each rule

| Rule | Enforced by |
|---|---|
| The matrix holds the key `slow` with boolean values, the three build steps have their conditions, and no step removes the build output | The test `test_the_slow_connect_run_is_a_job_of_its_own` in `scripts/test_config.py`, which reads the workflow with `yaml.safe_load` |
| The task `test:slow-connect` runs the tests of `mu-cli` with the feature, and the feature delays each connect by 100 ms | Review alone, as before this change. The change edits neither the task nor the feature |
| The job `rust` and its steps for the check, the build and the slow connect have no `continue-on-error` | The same test |
| Only the entry of a system saves the Rust cache of GitHub | The test `test_only_an_entry_of_a_system_saves_the_rust_cache_of_github` in `scripts/test_ci_cache.py` |
| A failed run with a slow connect gives no skip for an edit | The case "the slow connect failed" of `test_a_doubt` in `scripts/test_earlier_rust.py` |
| A failed run with a slow connect gives no release | The case of `test_the_last_rust_check_did_not_pass` in `scripts/test_rust_check.py` |
| The step that asks for the earlier result runs only for an edit with the same base branch | The test `test_ci_skips_rust_by_the_decision_only` in `scripts/test_config.py` |
| The `name` of the job in the workflow starts with `UNSTARTED`, and the name of a job that started does not | The test `test_the_script_knows_the_start_of_the_name_of_a_skipped_job` in `scripts/test_earlier_rust.py` |
| A skipped job does not count as an entry that did not pass | The cases "a later run skipped the job" and "a later run skipped the job under its earlier name" of `test_a_passed_commit` in `scripts/test_earlier_rust.py` |
| The workflow is valid for GitHub Actions | The CI step `mise run lint:actions` |
| The three checks start, and each one runs its steps | Review alone: the run of the pull request of this change shows them |

The facts about GitHub Actions, `Swatinem/rust-cache` and Namespace were read in their current documentation on 2026-12-31. `explore.md` names each page.

## Risks / Trade-offs

- [An edit removes the key `slow`, the `include` entry joins the Linux entry, and no entry runs the check on Linux] → The test of D1 and D2 states the matrix and the conditions.
- [An edit writes a value of `slow` as a text, GitHub takes the text `false` for true, and no entry runs the check] → The same test reads the workflow with a loader that keeps the type of each value.
- [The job with a slow connect ends last on a push that changes dependencies, and the volume lacks the Clippy and doc output of the new dependencies] → Accepted. The Linux check takes longer, so it usually ends last. The cost is build time in later runs.
- [The volume holds two builds of `mu-server` and `mu-cli`, and it grows past its size] → Accepted. Namespace then starts the next job with an empty volume, which costs one slow run.
- [GitHub prints the name of a skipped job in another form than the tests hold] → The script reads only the start of the name, up to the first expression. If that start differs too, `scripts/earlier_rust.py` answers no, and the changed files decide.
- [One more Linux runner starts for each Rust check] → Accepted. The setup takes some seconds, and the two jobs together run about as long as the one job before.

## Requirement map

| Requirement | Decision |
|---|---|
| CI runs the tasks | D1, D2, D3 |
| One task builds mu for use | D2 |
| An edit reuses a passed Rust result | D4 |
| A doubt runs the Rust check | D4 |

## Reuse

- The test of the matrix follows `test_ci_skips_rust_by_the_decision_only` in `scripts/test_config.py`. It reads the workflow with `yaml.safe_load` of the library that the file imports, because the fixture `workflow` gives each value as a text.
- The test of the cache follows `test_the_rust_cache_of_github_keys_on_the_system` in `scripts/test_ci_cache.py`.
- The new cases of the scripts use the helpers of `scripts/test_earlier_rust.py` and `scripts/test_rust_check.py`, and the fixture `workflow` of `scripts/conftest.py`.
- The change adds no file and removes no file.

### Source files

- `.github/workflows/ci.yml`
- `mise.toml`
- `scripts/earlier_rust.py`
- `scripts/rust_check.py`
- `docs/src/content/docs/contributing/build.md`

## Invariants

- I1: Each entry of a system runs `mise run check` and `mise run build`, the entry of the slow connect runs `mise run test:slow-connect`, and no entry runs both builds. Enforced: `.github/workflows/ci.yml`. Test: `test_the_slow_connect_run_is_a_job_of_its_own`.
- I2: If a commit has a check of the run with a slow connect, and that check did not pass, the commit gets no skip of the Rust check for an edit, and no release. Enforced: `scripts/earlier_rust.py` and `scripts/rust_check.py`. Test: `test_a_doubt` and `test_the_last_rust_check_did_not_pass`.
- I3: The `name` of the job `rust` in the workflow starts with the text by which `scripts/earlier_rust.py` knows a skipped job, and the name of a job that started does not. Enforced: `scripts/earlier_rust.py`. Test: `test_the_script_knows_the_start_of_the_name_of_a_skipped_job`.

## Not covered

- A real run of GitHub Actions. No test of this repository starts one. The pull request of the change shows the three checks and their steps.
- Which Linux job writes the cache volume last, and how large the volume gets. The runner profile is outside the repository.
- A commit that has no check of the run with a slow connect. Both scripts accept it if each system passed. The workflow before this change gives such a commit. Its Linux job ran the step with a slow connect, so the pass of that job is the proof. The scripts do not require the new name, because the release gate would then refuse each older commit.
- The name that GitHub shows for a skipped job with the new text of `name`. No test of this repository reads it. The tests hold the form that GitHub shows for a name of the same form in another repository. The pull request that archives the change shows the real name.
- The first run on a runner of GitHub with no saved cache. The entry of the slow connect then builds the dependencies itself.
