---
id: no-rust-for-text
name: No Rust build for a change of skipped paths
paths:
  - ".github/workflows/**"
  - "hk.pkl"
---

Apply the part "Changes that skip the Rust check" of `docs/src/content/docs/contributing/build.md`. A change of only `skippedPaths` of `hk.pkl`, such as a page, a script or a workflow of a release, starts no Rust build. Flag a change that does one of these things:

- It adds an exception to `skippedPaths`, or changes one of the three copies of the list and not the others.
- It adds a job, a step, a workflow or a trigger path that starts a Rust build for a change of only `skippedPaths`.
- It lets the job `affected` skip the job `rust` for an answer that is missing or uncertain.
- It gives the filter step an input `ref`, an input `base` other than the output of the step that runs `mise run ci:merged-base`, or a condition that leaves out a push to `main`.
- It lets `scripts/merged_base.py` name a base for a commit whose second parent is not the head of the pull request.
- It lets a later push to `main` cancel or replace the run of an earlier commit.

Do not ask to run the Rust check for a change of only `skippedPaths` to be safe. Do not flag a trigger that starts a release workflow for a tag or for a change of the release files.
