# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: Which built-in world types ship a default for the `WHO` list?

**Answer:** All five: TinyMUX, RhostMUSH, PennMUSH, Evennia (account names) and the stock layout of AresMUSH.

### Q2: Keep the proposed defaults of the issue (hidden `WHO` on connect only with a stored login, `WHO` names after pages and whispers, the command in `sent`)?

**Answer:** Keep them, but allow the configuration to turn the hidden `WHO` off.

### Q3: What is the name of the client command that asks for a new `WHO`?

**Answer:** `/refresh-player-names`.

### Q4: Do line rules and Lua line hooks run on the lines of a hidden reply?

**Answer:** No. Rules and hooks skip them.
