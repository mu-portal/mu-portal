# Clarify

The ask is the `goal` of `.openspec.yaml`. It holds the part "Ask" of issue #546. The record `explore.md` holds the choices that the owner made in the exploration, and this file does not ask them again.

## Questions

### Q1: Does each list of the client take the match rule of the search, or only Ctrl+R?

The list of commands, the help view and the completion of a command rank their names with a loose match today, so `fn` finds `focus-next`.

**Answer:** Each list takes the one rule. The owner chose one rule for Ctrl+R first. For the other lists the owner said "seems like that's the right way", and then asked for a recommendation that ignores what mu does today. The session recommended one rule in each list and went on with it. The owner did not say yes in words, so the proposal lists this under "What you notice".

### Q2: What does "the index has to point back to the original lines" mean?

**Answer:** The owner: "I want to be able to go from 'search result' -> 'original line/content'". So each result of a search is the event of the journal itself, with its number, its id and its text with the colors. The index holds no copy of a line, only the number of the event.
