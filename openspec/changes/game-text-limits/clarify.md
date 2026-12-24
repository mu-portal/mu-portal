# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words. `explore.md` holds each decision with its reason. These are the ones that shape the specs.

## Questions

### Q1: Does #836, the growing editor, stay in this change?

**Answer:** No. It gets its own small change.

### Q2: How does a line show its source, so that no game text can copy it?

**Answer:** With a column at the left of each output pane that only the client fills. A purple bar marks each row of a line that did not come from the game.

### Q3: What happens to the characters that turn the order of text around, and to hidden tag characters?

**Answer:** They go out of the text, so `g`, a hidden character, `old` shows as `gold`. A `�` in the left status column shows that the line had such characters.

### Q4: What does blink do, and does it get a setting?

**Answer:** It never blinks by default. A setting turns it on, and a change of the setting applies to new lines only.

### Q5: Which lines remove a prompt?

**Answer:** A line of the game, a new prompt, the end or the start of the connection, and also a line that the player sends. A line of mu does not remove it.
