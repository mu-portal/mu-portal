# Clarify

The ask is the `goal` of `.openspec.yaml`. It holds the title and the part "Ask" of issue #626.

## Questions

### Q1: What happens if a change of a built-in layout makes a layout whose name is taken?

A change of `default` on the device `laptop` saves the layout `laptop`. Today it replaces a layout `laptop` from before with no word.

**Answer:** The save is refused, and the user confirms. The owner chose the refusal first, and asked why the client does not just ask for a confirmation. The same change again is now the confirmation, as a second Ctrl+C is for a quit. The design leaves room for a question on the screen, which the owner can ask for later.

### Q2: What happens if `/layout save evening` finds another layout named `evening`?

**Answer:** The first run is refused with a warning, and the same command again replaces the layout. It is the same rule as in Q1.

### Q3: Does a change by a line number need a version in `mu layout`?

**Answer:** No. The server reads the file before it applies the change, the command prints the new plan, and a line can be named by the id of its block.

### Q4: What does `mu layout hide default tabs` do if the layout `laptop` exists?

**Answer:** It fails with exit status 1 and names the layout. The new flag `--replace` replaces it.
