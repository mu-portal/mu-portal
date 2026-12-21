# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

The exploration in `explore.md` holds every choice, C1 to C11, with who made it. The owner answered these questions in three rounds before the proposal.

## Questions

### Q1: Where does a prompt with no visible text stop, and what does it do to a visible prompt before it?

**Answer:** The server drops it and records no event. The visible prompt stays. Only a prompt with visible text or a new line replaces it.

### Q2: What does "no visible text" mean?

**Answer:** The rule of the change activity-mark: after the escape codes go, only white space or nothing is left. One shared definition holds it.

### Q3: What happens to the prompts of this kind that a journal or a backup holds already?

**Answer:** The change removes them from the journal, and a restore removes them too. On the new journal id and the new numbers, the owner said: "we have no users but me, I'm fine with a breaking one time offline migration here. It just needs to be safely done once."

### Q4: Does the dropped prompt leave a trace?

**Answer:** Yes, because a bug in the rule must be noticeable: a counter for each world, `mu.prompts.dropped`. There is no warning line and no log line. No raw log of a world exists, and no script gets a prompt today.

### Q5: Does the change also repair a visible prompt that comes again after a keepalive with no GA?

**Answer:** No, only the empty prompts. The proposal names it as a known limit.
