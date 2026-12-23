# Tasks

## 1. The page

- [x] 1.1 Read the effective CodeRabbit settings of the repository, and compare them with the choices of the proposal. Write `docs/src/content/docs/contributing/review.md` with the parts of D1, the rules of D2, D3 and D4, and the guideline mapping of D6. If a review ran after the guidelines were set, read its review details, and report each page of D6 that they do not list. The page names no issue, no pull request, no version and no state of the CodeRabbit account. Make sure that the site builds. Verify with `mise run docs:check`. Verify by a read of `docs/src/content/docs/contributing/review.md`: an agent learns which pull request gets a review, when to add the label, how to prove that the review ran, what to do with each kind of finding and at the limit, which settings the rules need, and which pages CodeRabbit reads for which files. Covers: none

## 2. The pointers

- [x] 2.1 Add the entry of D5 at the end of `operations.apply.guidance`. Make sure that the tests of the repository configuration pass. Verify with `cargo nextest run -p mu-cli --test repo_config --locked`. Verify by a read of `openspec/config.yaml`: after the pull request of a change opens, the agent follows the page on review and merge, and adds the label as the last step. Covers: none
- [x] 2.2 Add the line of D5 to `AGENTS.md` and to `CONTRIBUTING.md`. Make sure that each line points to the page and restates no rule. Verify by a read of `AGENTS.md`: an agent learns that the page decides when a pull request gets the label. Verify by a read of `CONTRIBUTING.md`: a reader finds the page in the list. Covers: none

## 3. The checks

- [x] 3.1 Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none

## Workflow follow-up

- Run the implementation review and the suite review, and fix or triage each finding. Then open the pull request with `Closes #759`.
- When everything else passed, add `review-ready`, and follow the new page for the result and the findings.
- After the merge, archive the change in its own pull request with `Part of #759`, and run the skill `tracking-audit`.
