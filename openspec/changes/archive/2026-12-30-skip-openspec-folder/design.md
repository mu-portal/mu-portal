# Design

## Context

See proposal.md for the reason. Three places hold the list of skipped paths: `skippedPaths` in `hk.pkl`, the filter `rust` of the job `affected`, and the sparse checkout of the job `rust`. The test `one_path_list_decides_the_skip` compares the two places in the workflow with `hk.pkl`.

Facts, and how each one was checked:

- No Rust test opens a file under `openspec/`. A search of `crates/` for `openspec` finds only comments, commit titles, and text that a test expects in `hk.pkl` or `mise.toml`. A search for paths built from parts (`"openspec"`, `"specs"`, `"changes"`, `config.yaml`) finds no read below the repository root. The tests that walk folders start in `crates/`, in `.github/workflows/`, in the folder of the game tests or in a temporary folder. The two build scripts of the workspace are under `crates/` and read nothing under `openspec/`. Commit `ae1d5998` removed the test that read `openspec/config.yaml`.
- `dorny/paths-filter` with `some-with-excludes` drops a file that matches a negated pattern, and it matches hidden files (`dot: true`). Source: its README and `src/filter.ts`, read through Context7.
- `actions/checkout` with `sparse-checkout-cone-mode: false` writes the patterns to `info/sparse-checkout`, which git reads. Source: its source and its table of inputs, read through Context7. A local clone with the five new patterns held no file under `openspec/`.
- A job that its `if` skips does not block a required check, and a job that needs it is skipped unless its condition says otherwise. Source: the GitHub documentation on job conditions and `needs`, read through Context7. `ci-ok` runs with `always()`, and it allows the skip of `rust` only on the decision of `affected`.
- `scripts/rust_check.py` and `scripts/earlier_rust.py` read job names and results, and no path. A commit that skipped `rust` reads as before: `rust_check.py` goes to the first parent, and `earlier_rust.py` leaves out the check with the unstarted name.

## Goals / Non-Goals

**Goals:**

- The three places hold `openspec/**` in place of the two narrower entries.

**Non-Goals:**

- A change to how the decision is made.
- A change to the hook step `specs` or to the job `hooks`.

## Decisions

### D1: One pattern, `openspec/**`, replaces two

The pattern has the form of `docs/**`, so the filter, git and the hook read it in the way that they read the others. The alternative was to add `openspec/config.yaml` alone. With that, each new file in the folder starts the Rust job again.

### D2: The test states the five patterns

The scenario "The copies of the list are equal" names the patterns. The test `one_path_list_decides_the_skip` compares the two places in the workflow with `hk.pkl`, and it gets one more assertion: `skippedPaths` holds exactly these five patterns. The alternative was review alone. With review alone, a pattern that leaves all three places at one time passes the tests.

### D3: `openspec/` leaves the known folders of `rust_systems.py`

The workflow gives the script only the files that the filter matched, so no path under `openspec/` reaches it. The entry is dead, so it goes, with its case in `scripts/test_rust_systems.py`. If such a path reaches the script, the answer is that macOS is needed, which is the safe answer.

### D4: The new scenarios for CI and for the hook rest on the list

No new test runs GitHub Actions or `hk`, because the project owns neither. The test of D2 holds the patterns. The tests `ci_skips_rust_by_the_decision_only` and `ci_ok_covers_every_job` hold the decision and `ci-ok`, and the tests of the push condition hold that it reads `skippedPaths`. Review covers that the tools apply the pattern.

## Risks / Trade-offs

- [A later Rust test opens a file under `openspec/`] → The job `rust` does not check that file out, so the test fails in CI on the first change that runs the job.
- [A broken `openspec/config.yaml` passes with no Rust job] → The job `hooks` parses each YAML file and runs `openspec validate` on the specs.
- [This change cannot show the skip on its own pull request] → It changes the workflow, so it runs the job `rust`.

## Migration Plan

Merge. To undo, revert the commit.

## Requirement map

| Requirement | Decision |
|---|---|
| One list of paths has no exceptions | D1, D2 |
| CI skips the Rust job for a change of only skipped paths | D1, D4 |
| The push hook skips the Rust check for a push of only skipped paths | D1, D4 |
| A pull request runs the Rust check on macOS only where the platform can matter | D3 |

## Reuse

None. The change adds no component.

## Invariants

- I1: The three places hold the same skipped paths. Enforced: `.github/workflows/ci.yml`. Test: `one_path_list_decides_the_skip`.
- I2: A skipped job `rust` gives a green `ci-ok` only on the decision of the job `affected`. Enforced: `.github/workflows/ci.yml`. Test: `ci_skips_rust_by_the_decision_only` and `ci_ok_covers_every_job`.

## Not covered

- A change of only the title or the description of a pull request follows the rule for an edit, as before.
- A new commit that changes only files under `openspec/`, in a pull request that changes code in an earlier commit: the filter compares the whole pull request, so the job runs.
- A test that only lists a folder under `openspec/` can pass in CI with the files missing. A review covers it.
- A file outside the list, such as `LICENSE`, still starts the job `rust`.
