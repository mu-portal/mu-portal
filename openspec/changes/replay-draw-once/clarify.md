# Clarify

The ask is the `goal` of `.openspec.yaml`, in the words of the title of #416. The owner answered the open questions of the issue in its comment of 2026-12-11. The questions below are the ones that the comment leaves open. The owner answered them on 2026-12-12.

## Questions

### Q1: The decision names only keys. What happens to a mouse report or a pasted text during the catch-up?

**Answer:** Both do nothing. The client reads and drops them, as it does on a screen under the minimum.

### Q2: Where does the `loading` row show?

**Answer:** Alone on the screen, with no tabs, no editor and no statusline. It must be prettier and more obvious than one row.

### Q3: Which look does the view have?

**Answer:** A framed box in the middle of the screen, like the frame of the list of commands, in the colors of the theme. It has the title `loading the journal`, a progress bar, the count such as `1500 of 5658 events`, and a row for the hint of a quit.

Claude made the other choices of the proposal without a question. Examples are the wait of 100 milliseconds before the box shows, and the box that stays while the server is lost.
