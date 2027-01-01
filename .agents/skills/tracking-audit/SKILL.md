---
name: tracking-audit
description: Audit and repair the tracking state of mu-portal, so that it agrees with the code. The state is the Project board, the labels, the milestones, the phase plans and the OpenSpec change folders. Use it after an archive, at the end of a phase, and before you choose the next item. Also use it for a request to triage, sync or clean up the issues, the board or the changes.
---

# Tracking audit

The rules are on the page `docs/src/content/docs/contributing/openspec.md`. This skill finds where the tracking state breaks them and repairs it with your consent.

## 1. Run the audit

```bash
.agents/skills/tracking-audit/audit.py
```

The script runs with `uv run --script` and needs `gh`. It is read-only. It prints one line for each gap, or `no gaps`. Exit status 1 means that it found a gap.

| Gap | Repair |
|---|---|
| `not-on-board` | `gh project item-add 1 --owner mu-portal --url <issue url>`. The Project workflow sets Parked |
| `closed-not-done`, `open-but-done`, `no-status` | Set the Status field with `gh project item-edit` |
| `no-label` | Add one kind or type label. The page lists them |
| `change-no-milestone` | Set the milestone of the phase that the change served |
| `duplicate-body` | Close the newer issue as a duplicate of the older one, and add the `duplicate` label |
| `pr-closes-no-issue` (a body with `Part of #n`, `Refs #n` or `Closes: none` passes) | If the issue of that work is still open, close it by hand. Otherwise edit the body to name the issue it belongs to. Older pull requests are history only |
| `pr-links-no-issue` | The body names a number that is no issue, such as a pull request. Edit the body |
| `change-without-proposal` | An empty folder in `openspec/changes/`. Look at it, then delete it |
| `change-names-no-issue`, `change-issue-status` | Name the issue in the proposal, or set its status to In progress |
| `draft-change-issue-not-open` | A draft change is a folder with a proposal and no other artifact. Its issue is closed or missing. Open the issue again, or delete the folder |
| `archived-change-issue-open` | If the change is merged, close the issue |
| `change-not-in-plan` | Add the change as a sub-issue of one plan of its milestone that holds fewer than 100 sub-issues, at its place in the order. If each plan is full, open a further one, as the page states. The calls are `gh api -X POST repos/mu-portal/mu-portal/issues/<plan>/sub_issues -F sub_issue_id=<id>`, then `gh api -X PATCH repos/mu-portal/mu-portal/issues/<plan>/sub_issues/priority -F sub_issue_id=<id> -F after_id=<id of the change before it>`. For the first place in a plan, use `before_id` in place of `after_id`. The id is the `id` field of `gh api repos/mu-portal/mu-portal/issues/<n>`, not the number |
| `next-out-of-order` | Ask the owner which change is next. Then move the other change back to Parked, or change the order in a plan or the blockers: `gh api -X POST repos/mu-portal/mu-portal/issues/<n>/dependencies/blocked_by -F issue_id=<id of the blocker>` |

## 2. Check what the script cannot check

- Each blocker of a change in a plan matches what the change needs first.
- Each `kind:followup` issue either has a parent issue or is Parked. At the end of a phase, group the follow-up issues into themed parent issues with sub-issues, so that no review row is lost.
- Each issue at Next, and each themed parent issue, has a Priority.
- Each sub-issue has the milestone of its parent.
- At the end of a phase, follow the part "The end of a phase" of the Contributing page.

## 3. Repair

Show the gaps and the planned repairs to the owner first. Ask once for all of them. Close an issue only with a comment that gives the evidence: a commit, a file and line, or the duplicate issue. Run the script again afterward and report its output.
