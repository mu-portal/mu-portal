# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words. The owner answered these questions on 2026-12-22 and 2026-12-23. explore.md holds each choice.

## Questions

### Q1: Which tool builds and publishes the binaries?

**Answer:** `dist`. The owner asked for a tool that is more idiomatic for Rust than GoReleaser, and why the project would build its own.

### Q2: What starts a release: a pushed tag, or a button in GitHub Actions?

**Answer:** "1 and 2?" The agent took this as both, and said so to the owner before the plan.

### Q3: How is the pipeline tested before the end of the phase?

**Answer:** With a dry run and with test versions. Immutable releases are off for the tests, and on again before the first final version.

### Q4: Where does a test version live?

**Answer:** On a branch that never merges.

### Q5: When do the archives get the license texts of the crates?

**Answer:** In stage 2, with the SBOM.
