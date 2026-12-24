# Clarify

The ask is the `goal` of `.openspec.yaml`. The words of the owner in the issue are: "Unless I'm very mistaken there should be NO good reason to do a rust build of ANY sort for a text content change." The issue also holds the decisions of the owner on the four tests that read a page. The owner answered these questions on 2026-12-23. explore.md holds each choice.

## Questions

### Q1: Which files count as text content?

**Answer:** The four directories that CI skips now, `.changes/`, and each Markdown file of the repository.

### Q2: Does a push to `main` skip the Rust check too, and may a later push still cancel the run of an earlier one?

**Answer:** It skips the check, and no push cancels the run of another commit on `main`.

### Q3: Where do the default keys come from, if the tables of the guide are generated?

**Answer:** From one data file that the client and a Node script read. The owner first asked if a Rust generator exists. The repository has none, and one would need a check in the Rust job.

### Q4: What happens to the tests that run Changie on the settings of the project?

**Answer:** They go away. The owner asked: "why are we testing changie at all? shouldn't a review verify our settings and just .. be done?"

### Q5: Does the change cover an edit of the title or the description of a pull request, which also starts the Rust job?

**Answer:** No. Issue #812 holds it.

### Q6: A release commit usually changes only the changelog and the notes, so CI skips the Rust check for it. How does a final release make sure that the check passed?

**Answer:** The task `release:gate` goes back to the newest commit of `main` that ran the job `rust`, and refuses the release unless that commit passed. The new part is a Python script that `uv` runs.
