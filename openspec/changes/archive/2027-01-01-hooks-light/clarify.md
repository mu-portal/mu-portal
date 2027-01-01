# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: Which check does the branch of a test version get, after the hook before a push is gone?

**Answer:** The page on versions asks the owner to run `mise run check` on the branch before the tag.

### Q2: Is less macOS coverage acceptable? Today a push from a Mac runs the Rust check on macOS, and CI runs it there only for some changes.

**Answer:** Yes. The line `Check on macOS: yes` covers such a change.
