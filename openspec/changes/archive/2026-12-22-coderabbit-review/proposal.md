# Proposal

## Why

CodeRabbit is installed on the organization, but no rule says when a pull request gets its review, who asks for it, and who answers its comments. A review can cost money or use up a limit, so it must come last, and only for a significant pull request. Issue #759 tracks the change.

## What Changes

- A new Contributing page, "Review and merge", owns the rules for the last steps of a pull request: which pull request gets a CodeRabbit review, when the label `review-ready` goes on, how to read the result, what to do with the findings and at the limit, and that the owner merges.
- The same page lists the CodeRabbit settings that the rules depend on, because no file of the repository holds them.
- The apply guidance of `openspec/config.yaml` gets one entry that points to the page. It is the step after the pull request opens.
- `AGENTS.md` and `CONTRIBUTING.md` point to the page.

Choices that the owner notices in use:

| Choice | Value |
|---|---|
| A pull request that gets a review | The one that implements an OpenSpec change, so it closes a `kind:change` issue |
| Any other pull request | No review, unless the owner asks. This holds for plans, archives, documentation, spikes and dependency updates, and for each pull request from a fork |
| Who adds `review-ready` | The agent that works on the pull request |
| When | Last: `ci-ok` is green, the implementation review and the suite review are done, their findings are handled, and no push is planned |
| Later pushes | Each one gets a review while the label stays |
| To stop these reviews | Remove the label. There is no `hold` label |
| The label starts no review in 10 minutes | The agent writes one comment, `@coderabbitai review` |
| The limit is reached | The agent waits for an hour at most, asks one more time, and then reports to the owner. It never pays |
| Proof of a review | A completed review of the latest commit. The CodeRabbit check alone is no proof, because it also passes with no review |
| Confirmed findings of CodeRabbit | The agent publishes all fixes in one push without a question, replies, and resolves the threads |
| Other findings, and comments of anyone else | One question to the owner for all of them |
| A finding of the severity Major or Critical | CodeRabbit requests changes, and approves after a second review. This is allowed |
| Files that CodeRabbit skips | `openspec/changes/`, `.changes/`, `CHANGELOG.md`, `docs/src/assets/diagrams/` and the generated `openspec*` skills, beside its own default list |
| Rules that CodeRabbit reads | For `crates/`: the pages on the workspace, stored data and build, and the telemetry decision page. For `crates/mu-tui/`, also the TUI style page. For `docs/`: the brand and diagram pages. It finds `AGENTS.md`, `CLAUDE.md` and the project skills by itself |
| Review details | On. Each review names the guidelines that it used |
| Settings | In the web settings of CodeRabbit. There is no `.coderabbit.yaml` |
| Untested | All of it. The change has no code, and review alone covers it |

The issue asked for one review at most, and for no review after a later push. The owner relaxed both on 2026-12-22: the first review waits for all other checks, and later ones are fine.

Where the change differs from the convention of the field: most projects let the review bot run on each pull request from its first push, and keep its settings in a `.coderabbit.yaml`. This project starts the review last, by a label, and keeps the settings in the web settings.

Not in the change:

- A change of the rules of `main`. The approval of CodeRabbit does not become a rule.
- A workflow or a script that adds the label or checks the settings.
- An edit of the skills `pr-triage`, `pr-watch` and `suite-review`, which live in another repository.
- A change of a CodeRabbit setting. The owner approved the changes during the plan, and they are done: the value `max_security_risk` is gone, and the path filters, the code guidelines and the review details are set.
- Path instructions and custom checks of CodeRabbit. They would be a second copy of the rules.
- A change of the linters that CodeRabbit runs. The findings of the first reviews show if one is too noisy.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None. No requirement changes, so `.openspec.yaml` sets `skip_specs: true`.

## Impact

- `docs/src/content/docs/contributing/review.md` (new), `CONTRIBUTING.md`, `AGENTS.md` and `openspec/config.yaml`.
- No code, no crate, no workflow and no change note, because no user of `mu` can see the change.
