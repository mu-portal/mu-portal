# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

The owner answered the questions of the exploration in `explore.md`. The plan review gave the three questions below. For each one, the owner accepted the recommendation of the agent with "yes".

### Q1: A person types a text while no world exists, and quits. Does the box count that text as lost?

**Answer:** Yes. Such a text has no draft, so the quit loses it.

### Q2: The save of one draft failed, and each text that is left is saved. Does `/client-quit` ask?

**Answer:** No. The client compares each editor with its own draft, so it asks only about a real loss.

### Q3: Can a layer bind Ctrl+C to the answer that confirms, which brings back the two presses?

**Answer:** Yes. A person writes that binding on purpose, so the client does not refuse it, and a requirement says so.
