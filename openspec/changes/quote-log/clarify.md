# Clarify

The ask is the `goal` of `.openspec.yaml`, in the words of the owner. The record `explore.md` holds each choice that the owner made in the exploration, and this file does not ask them again. The questions below are the ones whose answer the owner gave in own words, so the specs can follow those words.

## Questions

### Q1: Which lines does a quote offer first, and how does the user change that?

The session recommended a filter for lines with no stream other than `main`, with no new setting.

**Answer:** The owner: "1 + configurable set of patterns to exclude (regex)". So the filter keeps a line of the game with only the stream `main`, and a world has a list of regular expressions that drop a line. In a later round the owner chose that the filter is a fourth kind on Tab, and named it: "1: kind of 'ic'". The label `IC lines` follows the form of `game lines` and `sent lines`.

### Q2: How does a line go to the game, and where does the prefix come from?

**Answer:** The owner chose a world setting for the prefix, and added: "ideally the replay/emit should batch them so it's a group of emits within a certain size limit, not one per log line". A group needs a line break inside one command. On a MUSH the game must evaluate the text for that, so the text must be escaped. The session showed this cost, and the owner chose "Escape and batch": one table of world settings with the prefix, an escape table, a size limit and a wait.

### Q3: How does the player select a range?

**Answer:** The owner: "Need to be able to specify a range as well. Think of the typical ux: find a point in time and mark a line somewhere nearby, then go back .. 5-20 poses to provide 'context', and quote that in". The owner then chose the live range: one key starts a range at the selected line, each line between the start and the selection shows as marked while the player moves, the same key keeps the range as marks, and Esc drops an open range first. The entries of an earlier round that mark with Shift and a move key are not in the change, because the live range does their work.

### Q4: Does the search view keep its two screens?

The change `search` built a list with one cut row for each line that matches, and behind Enter the lines around one row in full text. The first plan of this change put the marks on both screens.

**Answer:** The owner, after use of the view: "i wonder if we didn't over complicate the full screen search with the two different layers. Why wouldn't we want to just keep the second layer?" And then: "yup, one layer. we can add an 'all worlds' search later - in fact if there's api there we should leave it, mcp probably will want it". So the view is one screen with the lines of one world in full text. The search text finds and marks, and it hides no line. The view has no search of all worlds, and `SearchLines` and the search of the core keep theirs. The owner accepted Enter, Ctrl+P and Ctrl+N as the keys of the next match, and noted that the keys of the panes for the focus between worlds can move to another key later. This change does not move them. An earlier answer holds on the one screen: in the kind `IC lines` the view shows only IC lines, so a range takes the lines that the player sees.

### Q5: What happens to a line that the player types while a paced send runs?

The session recommended that the typed line goes at once, between two groups.

**Answer:** The owner chose "Waits for the end". The typed line waits until the paced send ends, and then it goes. The owner also chose that a refusal, a lost connection or the stop entry ends a paced send with a report, that the rest is dropped, that a second quote to the same world is refused, and that a quoted group stays out of the input history.
