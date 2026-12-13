# Clarify

The ask is the `goal` of `.openspec.yaml`. #460 holds the decisions of the owner under "Decided".

## Questions

### Q1: A sentence names the streams of an output today. How do you name them after this change?

**Answer:** With a second command. `/place` only places. `/output <id> show …`, `omit …` and `worlds all|focus` set the table, and `mu layout output <layout> <id> --show … --omit …` does it from the shell.

### Q2: `omit` drops each line of a listed stream. Does `!` go away?

**Answer:** Yes, everywhere. `show`, `omit` and `quiet` are lists of plain globs, so `quiet` can no longer exclude a stream from a wildcard.

### Q3: What happens to `[outputs.<name>]` when the output is hidden?

**Answer:** It stays. A later `/place` of that id gets the same streams. A file can hold a table for an output that `place` does not place, and it has no effect.

### Q4: How do you change the quiet streams, now that `quiet` is no line?

**Answer:** With a new command. `/quiet <patterns>` sets the list and `/quiet` shows it. `mu layout quiet <layout> <patterns>` does it from the shell.
