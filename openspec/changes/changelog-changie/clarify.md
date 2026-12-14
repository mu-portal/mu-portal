# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: Does a release run `changie batch auto`, or does it state the version?

**Answer:** It states the version, `changie batch v<version>`, which the phase rule of the version policy gives. `changie batch auto` is not a release step, because its number can differ from that rule. The author of the change decided this, not the requester.
