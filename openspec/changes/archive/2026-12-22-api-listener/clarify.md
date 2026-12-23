# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words. The owner answered these questions on 2026-12-22. explore.md holds each choice with its options.

## Questions

### Q1: Which scope does each call need?

**Answer:** The table of the spec `api-access`. The three layout writes and `ReloadConfig` are at `play`. `read` sees the whole history with no filter.

### Q2: Does `PortalService` split, so that a scope maps to a service?

**Answer:** Yes, now, before the first real release. Six services with one scope each. A new `mu` does nothing special for a server of the old build. The change is a breaking change, and its note says so.

### Q3: What decides if a caller may make a call?

**Answer:** Cedar, in this change. The policy is part of the binary, and no player can edit it yet.

### Q4: What does a caller with a scope that is too low get?

**Answer:** The code `permission_denied` and one sentence with both scopes. The terminal client shows a warning with the sentence alone. The server writes a span and a warning in its log.

### Q5: Which form does the listener have, and when does the server check the scope of a stream?

**Answer:** The trait `Listener` of `axum`, with no trait of the project. The owner asked why the plan should not take it, and no reason held. The server checks the scope once, at the start of the call. A later change that removes a device closes its connections.
