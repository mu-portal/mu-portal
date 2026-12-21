# Clarify

The ask is the `goal` of `.openspec.yaml`, in the words of the owner. The parts "What Changes" and "Not in this change" of the draft proposal are the wish of the owner, so no question asks about them, except where a later change decided another way. The owner answered each question on 2026-12-20. `explore.md` records the answers as the choices C3, C4, C5, C6, C7 and C8, with the choices that the owner accepted from a list after the questions.

## Questions

### Q1: An output can set `worlds` and `group` together. What is one tab of such a pane, and how does the title row name it?

**Answer:** A tab always belongs to one world: one tab for each world and stream, or for each world and set of persons. A reply goes to the world of its tab. In a pane of an output with `worlds`, the title row writes the character part of the world id first, such as `aria:Bob` or `aria:chan-public`. An output with no `worlds` keeps the short names, such as `Bob` and `chan-public`.

### Q2: Which names do the new commands, the tab and the new keys take?

**Answer:** The word "tab" names each clickable name of a row: a world of the `tabs` block, a block of a stack and a part of an output with a group. The glossary gets one entry for it. The noun `tab` joins the group Blocks, and the new entries are `tab-next` and `tab-send <text>`, with the verbs `next` and `send` of the dictionary. `pane-next` keeps its meaning and steps only the blocks of a stack. The table `names` of a world gets `names.reply`, the page form with `{names}` and `{text}`, and `names.pages`, the patterns that find the other persons of a page.

### Q3: Does a whisper share the tab of its person?

**Answer:** No. A whisper keeps its place in the log, as the draft says. A tab of a person holds only pages.

### Q4: Do `tab-send` and `tab-next` carry the tab that the client showed?

**Answer:** Yes. `Seen` holds the shown tab of each pane with a group. If the core has another tab in front, `tab-next` changes nothing and gives no notice, and `tab-send` sends nothing, gives a warning and keeps the text in the editor.

### Q5: Two panes with a group can be on the screen, and a key takes no argument. Which pane do `tab-next` and `tab-send` act on?

**Answer:** `tab-next` steps the first pane with a group in the order of the plan, as `pane-next` steps the first stack. `tab-send` goes to the one pane with `group = "player"`. With two such panes on the screen, it is refused with a reason that names them. A click on a name always acts on its own pane.
