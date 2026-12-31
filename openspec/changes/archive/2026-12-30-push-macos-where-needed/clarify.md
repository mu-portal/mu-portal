# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words. The owner answered these questions on 2026-12-30.

## Questions

### Q1: Does a release need a manual run of CI for its macOS check?

**Answer:** No. "why am I doing anything manually?"

### Q2: Does a release build need the full check?

**Answer:** Yes. "a release build needs to run the full compile suite and change log so that everything lines up properly"

### Q3: What decides the version of a release?

**Answer:** The change notes. "why not `changie next auto`?"

### Q4: Which version does a build between two releases show?

**Answer:** A development version from Changie. "why wouldn't dev just be `changie next auto -p`?" The agent proposed to store it in `Cargo.toml`, and the owner said yes.
