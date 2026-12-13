# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: A reload changes `charset` on an open connection, and the game rejects the new CHARSET request or never answers. Which set does mu use?

**Answer:** mu keeps the new set of the configuration. A rejection adds one line to the journal.

### Q2: New line rules apply from the next line. What happens to a capture of several lines that is open at the reload?

**Answer:** It ends. A change of the rules ends the open captures and turns the slow rules on again, as a reconnect does.
