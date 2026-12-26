# Clarify

The ask is the `goal` of `.openspec.yaml`, in the words of the issue. The owner got six questions in one round on 2026-12-24. The owner asked for a check against the conventions of the field and accepted the recommendations. explore.md holds each choice and the result of the check.

## Questions

### Q1: Which pane do the scroll keys move?

**Answer:** A new entry `scroll-next` moves them between the output panes. The scroll entries get no argument.

### Q2: Does the wheel binding stay a keymap entry?

**Answer:** Yes. A scroll entry acts on the pane under the pointer, and each other entry keeps its meaning.

### Q3: Does a sent line return the other scrolled panes to the bottom?

**Answer:** No, only the pane of the world.

### Q4: Does a scrolled pane show that newer lines wait below?

**Answer:** Yes, by a mark in the last cell of the scroll bar. The check changed the sign from `▼` to `↓`.

### Q5: What does the wheel do over a stack, and over a cell of no output pane?

**Answer:** Over a stack, it scrolls the block in front. Over a cell of no output pane, it moves the pane of the world. A title row belongs to its pane.
