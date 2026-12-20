# Clarify

The ask is the `goal` of `.openspec.yaml`, in the words of the owner. The parts "What Changes" and "Not in this change" of the draft proposal were decided before, so no question asks about them. The first three questions come from the comment of 2026-12-20 on #543. The owner answered each question on 2026-12-20. `explore.md` records these answers as the choices C1 to C4 and C7, and two more answers of the same rounds: the step name `output-worlds` (C5), and the rule that a pattern with no wildcard is a world id (C6).

## Questions

### Q1: What does the migration step do with `all_worlds = false` in a layout file?

**Answer:** It drops the line and writes nothing in its place. The output then follows the current world, as it does today.

### Q2: Which value form do `/output-set <id> worlds` and `mu layout output-set --worlds` take for a list of patterns, and do the words `all` and `current` stay?

**Answer:** A list of patterns, split by spaces or commas as the list of `show` is, sets the field. `current` removes the field, so the output follows the current world. `all` stays as the short form of `["*"]`.

### Q3: Is the change from `all_worlds` to `worlds` in `OutputTable` and `OutputChange` of the API BREAKING for an API caller, and does it follow the same rule of no alias?

**Answer:** Yes to both. The new fields replace the old ones, and the old field numbers and the old name are reserved. A side that does not know a field ignores it: an old client draws an output of a set of worlds as an output of the current world, and a new client on an old server loses `all_worlds`. No version check is added, because `mu doctor` already reports a server of another build.

### Q4: What does a client show for a layout file that still has `all_worlds` before the migration runs, and which layout does the screen use?

**Answer:** What doctor gives is enough. The file is bad, and the server skips it. The notice of the server, `mu layout list` and `mu doctor` name the file, the step and `mu migrate --apply`. The client shows that no good layout has that name. The screen uses the next choice: for a `[world-layouts]` entry, the entry of the game, then the field `layout`, then `default`. For the field `layout`, it uses `default`.

### Q5: An output with `worlds` can leave out the current world. Which output with `worlds` counts as the output of the notices that each layout must keep?

**Answer:** Only an output whose list holds the pattern `*`. A migrated `all_worlds = true` gives `["*"]`, so no layout that loads today becomes bad.
