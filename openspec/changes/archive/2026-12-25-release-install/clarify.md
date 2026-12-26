# Clarify

The ask is the `goal` of `.openspec.yaml`, in the words of the issue. The owner answered these questions on 2026-12-24. explore.md holds each choice.

## Questions

### Q1: Which kind of Homebrew package is `mu`, a formula or a cask?

**Answer:** A cask. The owner calls it the right, current and idiomatic way.

### Q2: What happens if a user already has the mail tool `mu` from Homebrew?

**Answer:** The owner expected an error of Homebrew. The trial showed none. Then the owner agreed to a hint in the cask, which shows only in this case and gives the two commands that solve it.

### Q3: How does the release workflow write to the tap?

**Answer:** With a GitHub App. The owner first chose a deploy key. The organization has deploy keys turned off, and the owner then chose the app.

### Q4: What does a test version do with the tap?

**Answer:** Its cask goes to a test branch of the tap.

### Q5: Where does the cask live, and in which order does the install page name the ways?

**Answer:** The cask lives in the tap. For each release, the job updates it, installs it once as a test, and then pushes it. The page names Homebrew, mise, the macOS package and the archives, then the build from the source.
