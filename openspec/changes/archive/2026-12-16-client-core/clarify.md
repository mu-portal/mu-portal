# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: When the terminal client loses the event stream, where does it show the cause?

**Answer:** In a notice line, one for each loss, such as
`the client lost the server: unavailable: connection refused`. The line stays in the notices
with its time. The top row still shows `disconnected` while the loss lasts.
