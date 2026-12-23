# Design

## Context

See proposal.md for the reason. The rules of `main` need the check `ci-ok` and each thread resolved, and they need no approval. The apply guidance of `openspec/config.yaml` ends with the suite review before the pull request opens. No page says what happens after that.

The CodeRabbit settings are in its web settings: automatic review off, the label `review-ready`, incremental review on, approvals on from the severity Major, and the path filters, the code guidelines and the review details of the proposal.

## Goals / Non-Goals

**Goals:**

- One page owns the rules, and the files that agents read point to it.
- An agent can follow the page with no question to the owner in the normal case.

**Non-Goals:**

- A tool that enforces the order of the steps.

## Decisions

### D1: A new page owns the rules

`contributing/review.md` with the title "Review and merge" has these parts:

1. The order of the steps, from the local checks to the merge by the owner.
2. Which pull request gets a CodeRabbit review.
3. When the label goes on, and what counts as one more review: a push, a force-push, a rebase, the button "Update branch" and the comment `@coderabbitai review`. After the label, an agent does none of these without a reason.
4. How to read the result (D2).
5. The findings (D3).
6. The limit (D4).
7. The settings, as a table with the reason of each one.

A pull request from a fork gets a review only when the owner asks, even if it implements a change. Its author is not a member of the project, and the standing yes of D3 must not cover pushes to that branch. The suite review of this change raised the point, and the agent made the choice.

Alternative: a part of the page on OpenSpec. Rejected, because that page owns the status of the work, and the rules also hold for a pull request with no change.

### D2: The review status is the proof, not the check

The CodeRabbit check also passes for a review that the limit stopped and for a pull request with no file to review. So the agent makes sure of two things: the review is completed, and its commit is the head of the pull request. The CodeRabbit MCP server gives both. Without the server, the summary comment of CodeRabbit names the range of commits that it read.

### D3: The page gives the standing yes for confirmed fixes

The agent runs the skill `pr-triage`. That skill asks before it publishes a fix, if `pr-watch` started the pass. The page says that the owner already accepted the push of each confirmed fix on a pull request with the label. All fixes go in one push, because each push is one more review.

The yes covers only the findings of the CodeRabbit account, and never a pull request from a fork. The repository is public, so anyone can comment on a pull request, and `pr-triage` reads each comment. For a comment of anyone else, the agent asks before it pushes a fix. For the same reason, only a comment of that account counts as a summary or as a notice of the limit.

A fix can change a file that the implementation review approved. Then the agent runs the next round of that review before the push, so that its `review.md` is in the same push.

### D4: One comment starts a review that did not start

The label started a review of pull request 760 within seconds. The CodeRabbit documentation says that a repository with few stars can need a manual start. So the agent waits for 10 minutes, and then writes one comment. At the limit it waits for an hour at most and asks one more time. After that it reports to the owner, who decides.

### D5: The other files point to the page

- `openspec/config.yaml`: one new entry at the end of `operations.apply.guidance`. It says that after the pull request of the change opens, the agent follows the page, and that `review-ready` is the last step.
- `AGENTS.md`: one line under "Tracking duties", so that an agent with no OpenSpec work also learns that it adds no label without the owner.
- `CONTRIBUTING.md`: one line in the list of pages.

### D6: CodeRabbit reads the pages that own the rules

CodeRabbit finds `AGENTS.md` by itself. That file names the Contributing pages as plain paths, and the documentation of CodeRabbit describes only Markdown links as followed. So the setting `code_guidelines.filePatterns` names the pages, and `applyTo` maps each one to the files that it governs:

| Pages | Files |
|---|---|
| `contributing/workspace.md`, `contributing/stored-data.md`, `contributing/build.md`, `decisions/telemetry.md` | `crates/**` |
| `contributing/tui-style.md` | `crates/mu-tui/**` |
| `contributing/brand.md`, `contributing/diagrams.md` | `docs/**` |

Review details are on, because only they list the guidelines that a review used. The settings table of the new page names this mapping. It also says that somebody who moves or adds a rule page updates the setting.

Alternative: instruction documents in `.coderabbit/instructions/`. Rejected, because they would be a second copy of the rules.

### What enforces each rule

| Rule | Enforcement |
|---|---|
| The order of the steps, the label, the findings and the limit | Review alone. The steps are in GitHub and CodeRabbit, and no code of the project runs them |
| The settings | Review alone. They are outside the repository |
| `openspec/config.yaml` stays valid | The existing tests in `crates/mu-cli/tests/repo_config.rs` read the file |
| The page builds | `mise run docs:check` in CI |

### Facts about third-party tools

Checked on 2026-12-22 against the CodeRabbit documentation: the label, incremental review and its pause, what counts as a review, the passing check at the limit, the conditions of an approval, the path filters, and the code guidelines with their scope. Not checked: the exact limits of the plan, so the page names no number for them.

### Work outside this repository

- `seanb4t/agent-skills`: `pr-triage` can read a standing yes of a repository, so that it does not ask on a pass that `pr-watch` started. Until then, the page gives the yes.
- The dotfiles of the owner set the variable `SB_AGENT_SKILLS_REVIEW_BOT` to an older review bot. The comments of CodeRabbit get the normal triage with that value, so nothing breaks.

## Risks / Trade-offs

- [An agent adds the label too early] → The page gives the conditions as a list, and the guidance names the label as the last step.
- [A change request stays while the limit holds the second review] → All fixes go in one push. After an hour the owner decides.
- [Somebody changes a web setting, and the page is then wrong] → The page says how to read the effective settings.
- [Somebody moves a rule page, and CodeRabbit silently loses it] → The new page says to update the setting, and the review details show which guidelines a review used.
- [CodeRabbit has a limit on guideline text, and it leaves out general rules first] → Each page applies only to the files that it governs, and the review details name what was left out.
- [CodeRabbit does not see the plan of a change, because the filters skip `openspec/changes/`] → The implementation review compares the code with the plan.

## Requirement map

None. The change has no delta spec.

## Reuse

- `docs/src/content/docs/contributing/review.md` (new) follows the form of `docs/src/content/docs/contributing/changelog.md`.
- The guidance entry follows the entries of `openspec/config.yaml` that point to a page.

## Invariants

None. The change has no code.

## Not covered

- A pull request that has the label before its other checks pass. No tool stops it.
- A review of `hk.pkl`. The default list of CodeRabbit skips `*.pkl`, and the suite review reads the file.
- A pull request with more files than the limit of the plan. The filters lower the count, and the agent reports a review that did not run.
