# Clarify

The ask is the `goal` of `.openspec.yaml`, the title of the issue #418. The issue holds the first shape of the change and three open questions. The owner answered those three in the comment of 2026-12-11 on the issue. The owner answered the other two in the planning session of 2026-12-12. The owner then read the plan and made two more decisions, which the last section gives.

## Questions

### Q1: Does Enter send the selected text, or only put it in the editor?

**Answer:** Enter puts the selected entry in the editor and closes the search. It does not send the text.

### Q2: How does the search show an entry of several lines?

**Answer:** In one row. Each line break shows as a dim `⏎`. A long row ends with `…`. The match covers the whole text.

### Q3: Does the search cover the history of all worlds?

**Answer:** No. It covers only the history of the world in focus. A switch to all worlds can come with #165.

### Q4: In which direction does the list run?

**Answer:** The newest entry is at the bottom, next to the search row.

### Q5: Does text that is already in the editor start the search?

**Answer:** Yes, if it is one line. A text of several lines starts an empty search. Esc keeps the text of the editor.

Claude made the other choices of the proposal without a question. Examples are the size of the box, one row for a repeated text, and the cursor at the end after Enter. The plan review can question them.

## Decisions after the first plan

On 2026-12-12 the owner read the plan and decided two points:

- Ctrl+R has no default binding in a place where a search has no use. So the help and the list of commands do not bind it.
- The history of the server comes in a second step, with #165. This change searches only the history that the client holds.
