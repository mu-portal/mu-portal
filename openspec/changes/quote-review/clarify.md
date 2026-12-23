# Clarify

The ask is the `goal` of `.openspec.yaml`, in the words of the owner. The record `explore.md` holds each choice.

The session showed the owner one table with each open decision of #756 and #757, a recommendation and its alternative. The owner answered "just go ahead", which accepts each recommendation.

## Questions

### Q1: What happens when the player removes the last line in the review step?

**Answer:** The review step closes, and the search view shows its lines again. This is the recommendation that the owner accepted.

### Q2: What are the names of the two fields, and does the escape table apply to them?

**Answer:** `header` and `footer`. The escape table does not apply, as for `prefix`. This is the recommendation that the owner accepted.

### Q3: Can the player change or turn off the two texts for one quote?

**Answer:** Each text is a row of the review step, and Ctrl+T on that row drops it for this quote. The text cannot be edited there. This is the recommendation that the owner accepted.

### Q4: With `max_bytes` above 0, does a header or a footer join a group of lines? Can it hold a value, such as the count of the lines?

**Answer:** Each one is a send of its own, and it is a fixed text with no value. This is the recommendation that the owner accepted.

### Q5: The change `device-pairing` (#653) also edits `portal.proto` and the client guide. Does this change wait for it?

**Answer:** The owner: "just go ahead, we'll deal with the merge conflicts if they arise".
