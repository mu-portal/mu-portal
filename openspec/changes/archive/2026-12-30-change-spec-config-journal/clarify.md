# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: Do the 20 numbered rows of old and new spec text hold, one row for each changed requirement or scenario?

**Answer:** Yes, each row as written.

### Q2: Does `mu` keep ignoring a link to nothing in the place of a layer directory under `scripts`, and not make it an error?

**Answer:** Yes. The approved rows state the behavior of today as intended.

### Q3: Does the requirement "Each character file makes one world" say that its error does not cover a link to nothing under `scripts`?

**Answer:** Yes. The text does not call it the only exception, because `mu` also ignores such a link at `server.toml` and at `clients`.
