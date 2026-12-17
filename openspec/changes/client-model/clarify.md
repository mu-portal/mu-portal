# Clarify

The ask is the `goal` of `.openspec.yaml`. It holds the words of the parts "Ask" and "The contract" of issue #570.

## Questions

### Q1: Does the terminal client use the snapshot, the pages of lines and the listener, or does it read the state of the crate directly?

**Answer:** It uses the same interface as the native app. There is one path for both clients. The binding for Swift comes later, with the Mac app.

### Q2: Which part of the state of the view moves into the crate: the scroll position, the selection or the typed text?

**Answer:** None of the three. All three stay in each client. If the server refuses a send, the crate hands the text back, and the client puts it into its editor. The history of the sends and the matches of the completion move into the crate.

### Q3: Do the commands move into the crate, or only the state that they change?

**Answer:** The shared commands move with their texts and their refusals: the commands of the worlds, the focus, the panes and the layouts. Arrange mode, the scroll, the modals and the editor keys stay in the terminal client.

### Q4: Does the change land as one pull request or as several?

**Answer:** One pull request, with one commit group for each part. It gets one plan review and one implementation review.
