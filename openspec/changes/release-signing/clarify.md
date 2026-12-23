# Clarify

The ask is the `goal` of `.openspec.yaml`, in the words of the two issues. The owner answered these questions on 2026-12-23. explore.md holds each choice.

## Questions

### Q1: Where may the release process use the signing certificate?

**Answer:** In a separate signing job, for version tags only. The owner first chose an approval for each release. Then the owner dropped it: "I already have to click to do a release, so .. let's take the extra ceremony out".

### Q2: Are test versions signed and notarized too?

**Answer:** Yes.

### Q3: Which certificate signs a release?

**Answer:** A new one, for the releases only.

### Q4: Is it fine that the first start of a downloaded `mu` on a Mac needs the internet?

**Answer:** The archive stays as it is, and a release also offers an installer package, which works with no internet.

### Q5: Why not sign every build?

**Answer:** The owner asked this, and kept the plan after the answer. macOS lets each signed `mu` read the saved passwords, so only a release gets the signature.
