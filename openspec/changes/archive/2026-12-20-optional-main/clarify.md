# Clarify

The ask is the `goal` of `.openspec.yaml`, in the words of the owner. The owner asked these questions in the exploration, and `explore.md` records the answers as the choices C1 to C4. The parts "What Changes" and "Not in this change" of the proposal were decided before, so no question asks about them.

## Questions

### Q1: In a layout with no `main`, which output is the pane of a world: the pane of the alert bar, of the scroll keys, of the return to the bottom after a send, and of the hint with no world?

**Answer:** The output on the lowest-numbered line of the plan. If that output is behind another output in a stack, the output in front. It stays the pane of the world when it shows no line of that world, and when it shows all worlds.

### Q2: In a layout that leaves out `main`, how often does the notice of the stream `main` come, and what does it say?

**Answer:** No change. It has the same text, and it comes one time for each world until the client starts again, a Reset comes or 256 newer pairs got the notice. The guide of the layouts shows a second screen with `quiet`.

### Q3: Does a change that removes `main` ask for a confirmation, as a save over a taken layout name does?

**Answer:** No. Undo and Esc in arrange mode, and `/place output`, bring `main` back.

### Q4: A `[world-layouts]` entry of `global.toml` beats the field `layout` of a device layer, so a second screen draws the layout of that entry. Does that rule change?

**Answer:** No. The guide of the layouts shows the setup of a second screen with `/layout here side` for each game or world that has its own entry. The owner chose this after the agent gave the reasons: the device layer also holds the saves of the main screen, and one rule of precedence is easier to predict.
