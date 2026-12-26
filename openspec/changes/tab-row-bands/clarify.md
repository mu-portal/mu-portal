# Clarify

The ask is the `goal` of `.openspec.yaml`, in the words of the task. The owner answered these questions on 2026-12-26, before the proposal. explore.md holds each choice.

## Questions

### Q1: What are the names of the two rows and of their parts?

**Answer:** World tab row with `world-tab-row`, and pane tab row with `pane-tab-row`. The owner proposed these names, so that the tabs themselves can get parts of their own later.

### Q2: Does the built-in theme get a band, and in which colors?

**Answer:** Yes. The band is `#342c42`, and the names `tab` and `title` get `#a89d8d`. The other colors wait for #485.

### Q3: Which form does the outline have?

**Answer:** A faint underline on the pane tab rows only, in the color of the rules. The world tab row has a rule under it, and an underline there makes a double line.

### Q4: Does the statusline get the same treatment?

**Answer:** It gets the same background in its part `statusline`, and no new part. The hole behind a notice goes. #222 keeps the styles of the segments.

### Q5: Which style wins in arrange mode?

**Answer:** The band is always the lowest layer. The parts of arrange mode draw on top of it.
