# Clarify

The ask is the `goal` of `.openspec.yaml`, the first sentence of #459. The owner made the decisions of that issue on 2026-12-12 in the exploration of #410. The issue leaves five points to the design. The owner answered one of them, the set of ids, in Q2. The other four are the file order in TOML, the limit of streams, two captures at one time, and a bad name beside a good one. The design decides them in D1, D7, D6 and D8, and proposal.md lists what the owner will notice.

## Questions

### Q1: How does a user turn off a rule of a built-in type from `global.toml`?

The first plan used an empty table `[rules.<id>]`.

**Answer:** The owner refused the empty table on 2026-12-12 and agreed to the proposal of Claude: `disable` in `global.toml` also names the rules and the scripts of the built-in types.

### Q2: Do rules and scripts still share one set of ids?

**Answer:** No. The owner said on 2026-12-12: "now I think we need to namespace rule vs script ids". Claude chose the form, a table `disable` with the lists `rules` and `scripts`.
