# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: Does a pattern match the world id that the output prints, or the original BeipMU names of the server and the character?

**Answer:** The ids. They are what the preview prints and what each other `mu world` command
takes.

### Q2: The ids are in lowercase. Does a pattern match with no regard to case?

**Answer:** Yes. Each pattern matches with no regard to case, so `--exclude Unnamed` matches
`liberation-mush/unnamed`.

### Q3: Does an include pattern count as a match for a world that an exclude pattern then removes, for the warning of a pattern with no match?

**Answer:** Yes. A pattern matches a world when it matches its id, whatever the other patterns
do. The author chose it, from a question of the plan review.
