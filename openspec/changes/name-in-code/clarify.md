# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: The key `name` of `mu layout block-list --json` gets another meaning. Do the keys switch at once, or does the old key `id` stay for one release?

**Answer:** They switch at once. From this change on, the output holds `name` for the name of the block and `kind` for its kind, and no key `id`. The change note says that a script which reads `id` or `name` must change.

### Q2: The code also says `id` for the name of a line rule and of a script. Do those identifiers change too?

**Answer:** Yes. The fields of `Rule`, `Script`, `Entry`, `ScriptFile` and `Loaded` and their helpers say name. After the change, no identifier and no comment of the code says id for a chosen name.
